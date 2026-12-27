pub mod decoder;
pub mod detail;
pub mod engine;
pub mod loudness;
pub mod media_controls;
pub mod output;
pub mod spectral;
pub mod stream;
pub mod telemetry;

pub use detail::{AudioSpectrum, DETAIL_BANDS, DETAIL_NOTES, PIANO_KEYS, SPECTRUM_BANDS, WAVE_POINTS};
pub use loudness::{SongLoudness, SongLoudnessStatus};
pub use output::list_output_devices;
pub use telemetry::{AudioTelemetryHandle, AudioTelemetrySnapshot, OfflineAnalyzer};

use std::sync::Arc;

use raw_window_handle::RawWindowHandle;
use tokio::runtime::Handle;
use tokio::sync::{broadcast, mpsc, watch};
use ytm_core::{AudioCommand, AudioEvent, PlaybackSnapshot, StreamResolver, YtmError};

use crate::engine::EngineActor;
use crate::loudness::{LoudnessScout, StreamTaps};
use crate::media_controls::OsMediaControls;
use crate::telemetry::AudioTelemetry;

/// Cloneable handle to the background audio playback engine actor.
#[derive(Clone)]
pub struct AudioEngineHandle {
    cmd_tx: mpsc::UnboundedSender<AudioCommand>,
    snapshot_rx: watch::Receiver<PlaybackSnapshot>,
    telemetry: AudioTelemetryHandle,
    scout: LoudnessScout,
}

impl AudioEngineHandle {
    pub fn spawn(
        rt_handle: Handle,
        resolver: Arc<dyn StreamResolver>,
        window_handle: Option<RawWindowHandle>,
    ) -> Result<
        (
            Self,
            watch::Receiver<PlaybackSnapshot>,
            broadcast::Receiver<AudioEvent>,
        ),
        YtmError,
    > {
        let (cmd_tx, cmd_rx) = mpsc::unbounded_channel();
        let (snapshot_tx, snapshot_rx) = watch::channel(PlaybackSnapshot::default());
        let (event_tx, event_rx) = broadcast::channel(64);

        // Initialize OS media controls on caller thread (required on Windows for HWND/SMTC).
        let media_controls =
            OsMediaControls::new(window_handle, cmd_tx.clone(), snapshot_rx.clone());

        let telemetry_arc = Arc::new(AudioTelemetry::new());
        let taps = StreamTaps::default();
        let scout = LoudnessScout::new(rt_handle.clone(), Arc::clone(&resolver), taps.clone());
        let actor = EngineActor::new(
            rt_handle.clone(),
            resolver,
            cmd_rx,
            snapshot_tx,
            event_tx,
            media_controls,
            Arc::clone(&telemetry_arc),
            taps,
        );

        rt_handle.spawn(actor.run());

        let handle = Self {
            cmd_tx,
            snapshot_rx: snapshot_rx.clone(),
            telemetry: AudioTelemetryHandle::from_arc(telemetry_arc),
            scout,
        };
        Ok((handle, snapshot_rx, event_rx))
    }

    pub fn send(&self, cmd: AudioCommand) {
        let _ = self.cmd_tx.send(cmd);
    }

    pub fn snapshot(&self) -> PlaybackSnapshot {
        self.snapshot_rx.borrow().clone()
    }

    pub fn telemetry(&self) -> AudioTelemetryHandle {
        self.telemetry.clone()
    }

    /// Loudness curve of a whole song. The first call starts measuring in the background, later
    /// calls are cheap polls; finished songs stay in a small cache.
    pub fn song_loudness(&self, video_id: &str) -> SongLoudnessStatus {
        self.scout.poll(video_id)
    }
}

/// Human-readable summary of the native audio output backend and decoder pipeline.
pub fn audio_backend_summary() -> &'static str {
    #[cfg(target_os = "linux")]
    {
        "PipeWire / PulseAudio (ALSA fallback) · Symphonia"
    }
    #[cfg(target_os = "windows")]
    {
        "WASAPI (Shared Mode) · Symphonia"
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    {
        "Symphonia Pure-Rust Audio Pipeline"
    }
}
