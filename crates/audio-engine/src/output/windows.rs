use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, Stream, StreamConfig};
use tracing::{info, warn};
use ytm_core::{AudioOutputDevice, YtmError};

use super::{drain_ring_consumer, GainSmoother, LinearResampler, PlaybackClock};
use crate::telemetry::{AudioTelemetry, PcmAnalyzer};

enum WinCmd {
    Play,
    Pause,
    Attach {
        start_paused: bool,
    },
    Detach,
    SwitchDevice {
        device_id: Option<String>,
        reply_tx: mpsc::SyncSender<Result<(), YtmError>>,
    },
    Stop,
}

struct ActiveStreamInput {
    track_sample_rate: u32,
    consumer: rtrb::Consumer<f32>,
    clock: Arc<PlaybackClock>,
    resampler: LinearResampler,
    smoother: GainSmoother,
    analyzer: PcmAnalyzer,
    device_rate: u32,
}

/// Enumerates Windows WASAPI audio output devices (default first).
pub fn list_output_devices() -> Vec<AudioOutputDevice> {
    let host = cpal::default_host();
    let default_name = host.default_output_device().and_then(|d| d.name().ok());
    let Ok(iter) = host.output_devices() else {
        return Vec::new();
    };
    let mut seen = HashSet::new();
    let mut devices = Vec::new();
    for dev in iter {
        if let Ok(name) = dev.name() {
            let trimmed = name.trim();
            if trimmed.is_empty() || !seen.insert(trimmed.to_owned()) {
                continue;
            }
            devices.push(AudioOutputDevice {
                is_default: default_name.as_deref() == Some(trimmed),
                id: trimmed.to_owned(),
                name: trimmed.to_owned(),
            });
        }
    }
    devices.sort_by(|a, b| {
        b.is_default
            .cmp(&a.is_default)
            .then_with(|| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()))
    });
    devices
}

enum WinPendingSwap {
    Attach {
        track_sample_rate: u32,
        consumer: rtrb::Consumer<f32>,
        clock: Arc<PlaybackClock>,
    },
    Detach,
}

trait OutputSample: cpal::SizedSample {
    fn from_f32_clamped(sample: f32) -> Self;
}

impl OutputSample for f32 {
    #[inline]
    fn from_f32_clamped(sample: f32) -> Self {
        sample.clamp(-1.0, 1.0)
    }
}

impl OutputSample for i16 {
    #[inline]
    fn from_f32_clamped(sample: f32) -> Self {
        let clamped = sample.clamp(-1.0, 1.0);
        (clamped * i16::MAX as f32) as i16
    }
}

impl OutputSample for u16 {
    #[inline]
    fn from_f32_clamped(sample: f32) -> Self {
        let clamped = sample.clamp(-1.0, 1.0);
        ((clamped * 0.5 + 0.5) * u16::MAX as f32) as u16
    }
}

pub struct WindowsOutput {
    cmd_tx: mpsc::Sender<WinCmd>,
    device_id: Option<String>,
    shared: Arc<PlaybackClock>,
    pending_swap: Arc<Mutex<Option<WinPendingSwap>>>,
    alive: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl WindowsOutput {
    pub fn start(
        track_sample_rate: u32,
        consumer: rtrb::Consumer<f32>,
        shared: Arc<PlaybackClock>,
        device_id: Option<&str>,
        telemetry: Arc<AudioTelemetry>,
    ) -> Result<Self, YtmError> {
        let (init_tx, init_rx) = mpsc::sync_channel::<Result<(), YtmError>>(1);
        let (cmd_tx, cmd_rx) = mpsc::channel::<WinCmd>();
        let initial_device = device_id.filter(|s| !s.is_empty()).map(str::to_owned);
        let mut current_device = initial_device.clone();
        let thread_shared = Arc::clone(&shared);
        let pending_swap = Arc::new(Mutex::new(Some(WinPendingSwap::Attach {
            track_sample_rate,
            consumer,
            clock: Arc::clone(&thread_shared),
        })));
        let active_input: Arc<Mutex<Option<ActiveStreamInput>>> = Arc::new(Mutex::new(None));
        let alive = Arc::new(AtomicBool::new(true));
        let thread_swap = Arc::clone(&pending_swap);
        let thread_input = Arc::clone(&active_input);
        let thread_alive = Arc::clone(&alive);

        let thread = thread::Builder::new()
            .name("ytm-audio-wasapi".to_string())
            .spawn(move || {
                let mut stream = match create_wasapi_stream(
                    current_device.as_deref(),
                    Arc::clone(&thread_input),
                    Arc::clone(&thread_swap),
                    Arc::clone(&thread_alive),
                    Arc::clone(&telemetry),
                ) {
                    Ok(s) => s,
                    Err(err) => {
                        thread_alive.store(false, Ordering::Release);
                        let _ = init_tx.send(Err(err));
                        return;
                    }
                };

                if !thread_shared.paused.load(Ordering::Acquire) {
                    if let Err(err) = stream.play() {
                        thread_alive.store(false, Ordering::Release);
                        let _ = init_tx.send(Err(YtmError::Audio(format!(
                            "failed to start WASAPI stream: {err}"
                        ))));
                        return;
                    }
                } else {
                    let _ = stream.pause();
                }

                let _ = init_tx.send(Ok(()));

                // Blocks with ~0% CPU until Play / Pause / Attach / Detach / SwitchDevice / Stop arrive.
                while let Ok(cmd) = cmd_rx.recv() {
                    match cmd {
                        WinCmd::Play => {
                            if let Err(err) = stream.play() {
                                warn!(error = %err, "WASAPI stream.play() failed");
                            }
                        }
                        WinCmd::Pause | WinCmd::Detach => {
                            if let Err(err) = stream.pause() {
                                warn!(error = %err, "WASAPI stream.pause() failed");
                            }
                            telemetry.clear_levels();
                        }
                        WinCmd::Attach { start_paused } => {
                            if start_paused {
                                let _ = stream.pause();
                                telemetry.clear_levels();
                            } else if let Err(err) = stream.play() {
                                warn!(error = %err, "WASAPI stream.play() failed on reuse");
                            }
                        }
                        WinCmd::SwitchDevice {
                            device_id: target,
                            reply_tx,
                        } => {
                            let _ = stream.pause();
                            let was_paused = thread_input
                                .lock()
                                .unwrap_or_else(|e| e.into_inner())
                                .as_ref()
                                .map(|inp| inp.clock.paused.load(Ordering::Acquire))
                                .or_else(|| {
                                    thread_swap
                                        .lock()
                                        .unwrap_or_else(|e| e.into_inner())
                                        .as_ref()
                                        .map(|sw| match sw {
                                            WinPendingSwap::Attach { clock, .. } => {
                                                clock.paused.load(Ordering::Acquire)
                                            }
                                            WinPendingSwap::Detach => true,
                                        })
                                })
                                .unwrap_or(true);
                            drop(stream);

                            match create_wasapi_stream(
                                target.as_deref(),
                                Arc::clone(&thread_input),
                                Arc::clone(&thread_swap),
                                Arc::clone(&thread_alive),
                                Arc::clone(&telemetry),
                            ) {
                                Ok(new_stream) => {
                                    current_device = target;
                                    if !was_paused {
                                        let _ = new_stream.play();
                                    }
                                    stream = new_stream;
                                    let _ = reply_tx.send(Ok(()));
                                }
                                Err(err) => {
                                    warn!(error = %err, "failed switching WASAPI device; restoring previous");
                                    match create_wasapi_stream(
                                        current_device.as_deref(),
                                        Arc::clone(&thread_input),
                                        Arc::clone(&thread_swap),
                                        Arc::clone(&thread_alive),
                                        Arc::clone(&telemetry),
                                    ) {
                                        Ok(prev_stream) => {
                                            if !was_paused {
                                                let _ = prev_stream.play();
                                            }
                                            stream = prev_stream;
                                            let _ = reply_tx.send(Err(err));
                                        }
                                        Err(restore_err) => {
                                            warn!(error = %restore_err, "failed restoring previous WASAPI stream");
                                            thread_alive.store(false, Ordering::Release);
                                            let _ = reply_tx.send(Err(err));
                                            return;
                                        }
                                    }
                                }
                            }
                        }
                        WinCmd::Stop => {
                            let _ = stream.pause();
                            telemetry.clear_levels();
                            break;
                        }
                    }
                }
                thread_alive.store(false, Ordering::Release);
                telemetry.clear_levels();
                drop(stream);
            })
            .map_err(|e| YtmError::Audio(format!("failed to spawn WASAPI thread: {e}")))?;

        match init_rx.recv() {
            Ok(Ok(())) => Ok(Self {
                cmd_tx,
                device_id: initial_device,
                shared,
                pending_swap,
                alive,
                thread: Some(thread),
            }),
            Ok(Err(err)) => {
                let _ = thread.join();
                Err(err)
            }
            Err(_) => {
                let _ = thread.join();
                Err(YtmError::Audio(
                    "WASAPI output thread exited during initialization".to_string(),
                ))
            }
        }
    }

    pub fn device_id(&self) -> Option<&str> {
        self.device_id.as_deref()
    }

    /// Reuses the already-open WASAPI output stream if the device matches and the thread is alive.
    pub fn try_reuse(
        &mut self,
        track_sample_rate: u32,
        consumer: rtrb::Consumer<f32>,
        shared: Arc<PlaybackClock>,
        device_id: Option<&str>,
    ) -> bool {
        let normalized = device_id.filter(|s| !s.is_empty());
        if normalized != self.device_id.as_deref() || !self.alive.load(Ordering::Acquire) {
            return false;
        }
        self.shared.request_stop();
        let start_paused = shared.paused.load(Ordering::Acquire);
        {
            let mut guard = self
                .pending_swap
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            *guard = Some(WinPendingSwap::Attach {
                track_sample_rate,
                consumer,
                clock: Arc::clone(&shared),
            });
        }
        self.shared = shared;
        self.cmd_tx.send(WinCmd::Attach { start_paused }).is_ok()
    }

    /// Live-switches the active WASAPI output device while preserving consumer & clock.
    pub fn switch_device(&mut self, device_id: Option<&str>) -> Result<(), YtmError> {
        let normalized = device_id.filter(|s| !s.is_empty()).map(str::to_owned);
        if normalized == self.device_id {
            return Ok(());
        }
        if !self.alive.load(Ordering::Acquire) {
            return Err(YtmError::Audio("WASAPI output thread is not running".to_string()));
        }
        let (reply_tx, reply_rx) = mpsc::sync_channel::<Result<(), YtmError>>(1);
        self.cmd_tx
            .send(WinCmd::SwitchDevice {
                device_id: normalized.clone(),
                reply_tx,
            })
            .map_err(|_| YtmError::Audio("WASAPI output thread closed".to_string()))?;
        match reply_rx.recv_timeout(Duration::from_secs(3)) {
            Ok(Ok(())) => {
                self.device_id = normalized;
                Ok(())
            }
            Ok(Err(err)) => Err(err),
            Err(_) => Err(YtmError::Audio(
                "timed out switching Windows audio output device".to_string(),
            )),
        }
    }

    /// Pauses and detaches the current track while keeping the WASAPI stream warm for track switch.
    pub fn detach(&mut self) {
        self.shared.request_stop();
        {
            let mut guard = self
                .pending_swap
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            *guard = Some(WinPendingSwap::Detach);
        }
        let _ = self.cmd_tx.send(WinCmd::Detach);
    }

    pub fn pause(&self) {
        self.shared.set_paused(true);
        let _ = self.cmd_tx.send(WinCmd::Pause);
    }

    pub fn resume(&self) {
        self.shared.set_paused(false);
        let _ = self.cmd_tx.send(WinCmd::Play);
    }

    pub fn stop(mut self) {
        self.shutdown_inner();
    }

    fn shutdown_inner(&mut self) {
        self.shared.request_stop();
        {
            let mut guard = self
                .pending_swap
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            *guard = Some(WinPendingSwap::Detach);
        }
        let _ = self.cmd_tx.send(WinCmd::Stop);
        if let Some(handle) = self.thread.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for WindowsOutput {
    fn drop(&mut self) {
        self.shutdown_inner();
    }
}

fn create_wasapi_stream(
    device_id: Option<&str>,
    active_input: Arc<Mutex<Option<ActiveStreamInput>>>,
    pending_swap: Arc<Mutex<Option<WinPendingSwap>>>,
    alive: Arc<AtomicBool>,
    telemetry: Arc<AudioTelemetry>,
) -> Result<Stream, YtmError> {
    let host = cpal::default_host();
    let device = match device_id.filter(|s| !s.is_empty()) {
        Some(target_name) => host
            .output_devices()
            .map_err(|e| YtmError::Audio(format!("failed to enumerate WASAPI devices: {e}")))?
            .find(|d| d.name().ok().as_deref() == Some(target_name))
            .ok_or_else(|| {
                YtmError::Audio(format!("audio output device not found: {target_name}"))
            })?,
        None => host.default_output_device().ok_or_else(|| {
            YtmError::Audio("no default Windows audio output device".to_string())
        })?,
    };

    let default_cfg = device
        .default_output_config()
        .map_err(|e| YtmError::Audio(format!("failed to query WASAPI default config: {e}")))?;

    let sample_format = default_cfg.sample_format();
    let stream_cfg: StreamConfig = default_cfg.into();
    let device_rate = stream_cfg.sample_rate.0;
    let device_channels = stream_cfg.channels as usize;

    info!(
        device = ?device_id,
        device_rate,
        device_channels,
        ?sample_format,
        "opening Windows WASAPI output stream"
    );

    match sample_format {
        SampleFormat::F32 => build_typed_stream::<f32>(
            &device,
            &stream_cfg,
            device_rate,
            device_channels,
            active_input,
            pending_swap,
            alive,
            telemetry,
        ),
        SampleFormat::I16 => build_typed_stream::<i16>(
            &device,
            &stream_cfg,
            device_rate,
            device_channels,
            active_input,
            pending_swap,
            alive,
            telemetry,
        ),
        SampleFormat::U16 => build_typed_stream::<u16>(
            &device,
            &stream_cfg,
            device_rate,
            device_channels,
            active_input,
            pending_swap,
            alive,
            telemetry,
        ),
        other => Err(YtmError::Audio(format!(
            "unsupported WASAPI sample format: {other:?}"
        ))),
    }
}

#[allow(clippy::too_many_arguments)]
fn build_typed_stream<T: OutputSample>(
    device: &cpal::Device,
    config: &StreamConfig,
    device_rate: u32,
    device_channels: usize,
    active_input: Arc<Mutex<Option<ActiveStreamInput>>>,
    pending_swap: Arc<Mutex<Option<WinPendingSwap>>>,
    alive: Arc<AtomicBool>,
    telemetry: Arc<AudioTelemetry>,
) -> Result<Stream, YtmError> {
    let err_fn = move |err| {
        warn!(error = %err, "WASAPI audio stream error; will reopen on next track");
        alive.store(false, Ordering::Release);
    };

    let stream = device
        .build_output_stream(
            config,
            move |output: &mut [T], _| {
                let Ok(mut slot_guard) = active_input.try_lock() else {
                    output.fill(T::from_f32_clamped(0.0));
                    return;
                };

                // Non-blocking swap check so real-time audio callbacks never contend.
                if let Ok(mut guard) = pending_swap.try_lock() {
                    if let Some(swap) = guard.take() {
                        match swap {
                            WinPendingSwap::Attach {
                                track_sample_rate: new_rate,
                                consumer: new_consumer,
                                clock: new_clock,
                            } => {
                                let initial_gain = new_clock.target_gain();
                                *slot_guard = Some(ActiveStreamInput {
                                    track_sample_rate: new_rate,
                                    consumer: new_consumer,
                                    clock: new_clock,
                                    resampler: LinearResampler::new(new_rate, device_rate),
                                    smoother: GainSmoother::new(device_rate, initial_gain),
                                    analyzer: PcmAnalyzer::new(device_rate),
                                    device_rate,
                                });
                            }
                            WinPendingSwap::Detach => {
                                *slot_guard = None;
                                telemetry.clear_levels();
                            }
                        }
                    }
                }

                if let Some(inp) = slot_guard.as_mut() {
                    if inp.device_rate != device_rate {
                        inp.resampler = LinearResampler::new(inp.track_sample_rate, device_rate);
                        inp.smoother = GainSmoother::new(device_rate, inp.clock.target_gain());
                        inp.analyzer.configure_rate(device_rate);
                        inp.device_rate = device_rate;
                    }
                    let needs_resample = inp.track_sample_rate != device_rate;
                    render_callback(
                        output,
                        device_channels,
                        needs_resample,
                        &mut inp.resampler,
                        &mut inp.smoother,
                        &mut inp.analyzer,
                        &mut inp.consumer,
                        &inp.clock,
                        &telemetry,
                    );
                } else {
                    output.fill(T::from_f32_clamped(0.0));
                }
            },
            err_fn,
            None,
        )
        .map_err(|e| YtmError::Audio(format!("failed to build WASAPI output stream: {e}")))?;

    Ok(stream)
}

fn pop_stereo_frame(consumer: &mut rtrb::Consumer<f32>) -> Option<[f32; 2]> {
    if consumer.slots() < 2 {
        return None;
    }
    let l = consumer.pop().ok()?;
    let r = consumer.pop().ok()?;
    Some([l, r])
}

#[allow(clippy::too_many_arguments)]
fn render_callback<T: OutputSample>(
    output: &mut [T],
    device_channels: usize,
    needs_resample: bool,
    resampler: &mut LinearResampler,
    smoother: &mut GainSmoother,
    analyzer: &mut PcmAnalyzer,
    consumer: &mut rtrb::Consumer<f32>,
    shared: &Arc<PlaybackClock>,
    telemetry: &AudioTelemetry,
) {
    if shared.flush_pending.swap(false, Ordering::AcqRel) {
        drain_ring_consumer(consumer);
        resampler.reset();
        analyzer.reset();
        shared.try_notify_decoder();
    }

    if shared.stopped.load(Ordering::Acquire) || shared.paused.load(Ordering::Acquire) {
        analyzer.mark_silent(telemetry);
        let zero = T::from_f32_clamped(0.0);
        output.fill(zero);
        return;
    }

    let channels = device_channels.max(1);
    let target_gain = shared.target_gain();
    let analyze_now = !shared.is_muted() && telemetry.is_enabled();
    if !analyze_now {
        analyzer.mark_silent(telemetry);
    }
    let mut consumed_src_frames = 0u64;
    let mut underran = false;

    for frame in output.chunks_exact_mut(channels) {
        let stereo = if needs_resample {
            match resampler.next_frame(|| pop_stereo_frame(consumer)) {
                Some((s, consumed)) => {
                    consumed_src_frames += consumed;
                    Some(s)
                }
                None => None,
            }
        } else {
            match pop_stereo_frame(consumer) {
                Some(s) => {
                    consumed_src_frames += 1;
                    Some(s)
                }
                None => None,
            }
        };

        let [l, r] = match stereo {
            Some([raw_l, raw_r]) => {
                if analyze_now {
                    analyzer.push_stereo_frame(raw_l, raw_r);
                }
                let g = smoother.next_gain(target_gain);
                [raw_l * g, raw_r * g]
            }
            None => {
                underran = true;
                [0.0, 0.0]
            }
        };

        match channels {
            1 => {
                frame[0] = T::from_f32_clamped((l + r) * 0.5);
            }
            2 => {
                frame[0] = T::from_f32_clamped(l);
                frame[1] = T::from_f32_clamped(r);
            }
            _ => {
                frame[0] = T::from_f32_clamped(l);
                frame[1] = T::from_f32_clamped(r);
                let zero = T::from_f32_clamped(0.0);
                for ch in &mut frame[2..] {
                    *ch = zero;
                }
            }
        }
    }

    if analyze_now {
        analyzer.finish_chunk(telemetry);
    }

    if consumed_src_frames > 0 {
        shared.advance_frames(consumed_src_frames);
        shared.try_notify_decoder();
    }

    if underran
        && shared.decoder_eof.load(Ordering::Acquire)
        && consumer.slots() < 2
        && !shared.output_finished.swap(true, Ordering::AcqRel)
    {
        shared.finished_notify.notify_one();
    }
}
