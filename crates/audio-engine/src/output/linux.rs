use std::ffi::{c_char, c_int, c_long, c_uint, c_ulong, c_void, CStr, CString};
use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use libloading::Library;
use tracing::{debug, info, warn};
use ytm_core::{AudioOutputDevice, YtmError};

use super::{drain_ring_consumer, GainSmoother, PlaybackClock};
use crate::telemetry::{AudioTelemetry, PcmAnalyzer};

// PulseAudio simple API ABI constants (<pulse/sample.h>, <pulse/def.h>)
const PA_STREAM_PLAYBACK: c_int = 1;
const PA_SAMPLE_FLOAT32LE: c_int = 5;

#[repr(C)]
struct PaSampleSpec {
    format: c_int,
    rate: u32,
    channels: u8,
}

#[repr(C)]
struct PaBufferAttr {
    maxlength: u32,
    tlength: u32,
    prebuf: u32,
    minreq: u32,
    fragsize: u32,
}

type PaSimpleNewFn = unsafe extern "C" fn(
    server: *const c_char,
    name: *const c_char,
    dir: c_int,
    dev: *const c_char,
    stream_name: *const c_char,
    ss: *const PaSampleSpec,
    map: *const c_void,
    attr: *const PaBufferAttr,
    error: *mut c_int,
) -> *mut c_void;

type PaSimpleWriteFn = unsafe extern "C" fn(
    s: *mut c_void,
    data: *const c_void,
    bytes: usize,
    error: *mut c_int,
) -> c_int;

type PaSimpleFlushFn = unsafe extern "C" fn(s: *mut c_void, error: *mut c_int) -> c_int;
type PaSimpleDrainFn = unsafe extern "C" fn(s: *mut c_void, error: *mut c_int) -> c_int;
type PaSimpleFreeFn = unsafe extern "C" fn(s: *mut c_void);

struct PulseSimpleBackend {
    handle: *mut c_void,
    pa_simple_write: PaSimpleWriteFn,
    pa_simple_flush: PaSimpleFlushFn,
    pa_simple_drain: PaSimpleDrainFn,
    pa_simple_free: PaSimpleFreeFn,
    // Kept alive for the entire lifetime of `handle` and function pointers; dropped after `Drop::drop`.
    _lib: Library,
}

impl PulseSimpleBackend {
    fn open(sample_rate: u32, dev: Option<&str>) -> Result<Self, PulseOpenError> {
        let lib = load_first_library(&[
            "libpulse-simple.so.0",
            "/lib64/libpulse-simple.so.0",
            "/usr/lib/x86_64-linux-gnu/libpulse-simple.so.0",
        ])
        .map_err(PulseOpenError::Unavailable)?;

        let dev_cstr = match dev {
            Some(name) if !name.is_empty() => Some(
                CString::new(name)
                    .map_err(|_| PulseOpenError::DeviceFailed(format!("invalid device name: {name}")))?,
            ),
            _ => None,
        };
        let dev_ptr = dev_cstr.as_ref().map_or(ptr::null(), |s| s.as_ptr());

        unsafe {
            let pa_simple_new: PaSimpleNewFn = *lib
                .get::<PaSimpleNewFn>(b"pa_simple_new\0")
                .map_err(|e| PulseOpenError::Unavailable(format!("missing pa_simple_new: {e}")))?;
            let pa_simple_write: PaSimpleWriteFn = *lib
                .get::<PaSimpleWriteFn>(b"pa_simple_write\0")
                .map_err(|e| PulseOpenError::Unavailable(format!("missing pa_simple_write: {e}")))?;
            let pa_simple_flush: PaSimpleFlushFn = *lib
                .get::<PaSimpleFlushFn>(b"pa_simple_flush\0")
                .map_err(|e| PulseOpenError::Unavailable(format!("missing pa_simple_flush: {e}")))?;
            let pa_simple_drain: PaSimpleDrainFn = *lib
                .get::<PaSimpleDrainFn>(b"pa_simple_drain\0")
                .map_err(|e| PulseOpenError::Unavailable(format!("missing pa_simple_drain: {e}")))?;
            let pa_simple_free: PaSimpleFreeFn = *lib
                .get::<PaSimpleFreeFn>(b"pa_simple_free\0")
                .map_err(|e| PulseOpenError::Unavailable(format!("missing pa_simple_free: {e}")))?;

            let spec = PaSampleSpec {
                format: PA_SAMPLE_FLOAT32LE,
                rate: sample_rate,
                channels: 2,
            };

            // ~80ms target buffer length (stereo f32 = 8 bytes/frame).
            let tlength = ((sample_rate as usize * 8 * 80) / 1000).max(4096) as u32;
            let attr = PaBufferAttr {
                maxlength: u32::MAX,
                tlength,
                prebuf: u32::MAX,
                minreq: u32::MAX,
                fragsize: u32::MAX,
            };

            let mut err: c_int = 0;
            let handle = pa_simple_new(
                ptr::null(),
                c"Resona".as_ptr(),
                PA_STREAM_PLAYBACK,
                dev_ptr,
                c"Playback".as_ptr(),
                &spec,
                ptr::null(),
                &attr,
                &mut err,
            );

            if handle.is_null() {
                let msg = format!("pa_simple_new failed with error code {err}");
                return Err(if dev_cstr.is_some() {
                    PulseOpenError::DeviceFailed(msg)
                } else {
                    PulseOpenError::Unavailable(msg)
                });
            }

            info!(sample_rate, device = ?dev, "opened Linux PulseAudio/PipeWire simple output");
            Ok(Self {
                handle,
                pa_simple_write,
                pa_simple_flush,
                pa_simple_drain,
                pa_simple_free,
                _lib: lib,
            })
        }
    }

    fn write(&mut self, samples: &[f32]) -> Result<(), String> {
        let mut err: c_int = 0;
        let bytes = std::mem::size_of_val(samples);
        let rc = unsafe {
            (self.pa_simple_write)(self.handle, samples.as_ptr().cast(), bytes, &mut err)
        };
        if rc < 0 {
            Err(format!("pa_simple_write failed with error code {err}"))
        } else {
            Ok(())
        }
    }

    fn flush(&mut self) {
        let mut err: c_int = 0;
        unsafe {
            let _ = (self.pa_simple_flush)(self.handle, &mut err);
        }
    }

    fn drain(&mut self) {
        let mut err: c_int = 0;
        unsafe {
            let _ = (self.pa_simple_drain)(self.handle, &mut err);
        }
    }
}

impl Drop for PulseSimpleBackend {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe {
                (self.pa_simple_free)(self.handle);
            }
            self.handle = ptr::null_mut();
        }
    }
}

enum PulseOpenError {
    Unavailable(String),
    DeviceFailed(String),
}

// PulseAudio mainloop/introspection C ABI (frozen since PA 0.9.x, also provided by pipewire-pulse).
const PA_CONTEXT_READY: c_int = 4;
const PA_CONTEXT_FAILED: c_int = 5;
const PA_OPERATION_RUNNING: c_int = 0;

#[repr(C)]
struct PaSinkInfoPrefix {
    name: *const c_char,
    index: u32,
    description: *const c_char,
}

#[repr(C)]
struct PaServerInfoPrefix {
    user_name: *const c_char,
    host_name: *const c_char,
    server_version: *const c_char,
    server_name: *const c_char,
    sample_spec: PaSampleSpec,
    default_sink_name: *const c_char,
}

type PaSinkInfoCb = unsafe extern "C" fn(*mut c_void, *const PaSinkInfoPrefix, c_int, *mut c_void);
type PaServerInfoCb = unsafe extern "C" fn(*mut c_void, *const PaServerInfoPrefix, *mut c_void);

#[derive(Default)]
struct PulseEnumState {
    default_sink: Option<String>,
    sinks: Vec<(String, String)>,
    server_done: bool,
    sinks_done: bool,
}

unsafe extern "C" fn on_pa_server_info(
    _ctx: *mut c_void,
    info: *const PaServerInfoPrefix,
    userdata: *mut c_void,
) {
    let state = unsafe { &mut *(userdata as *mut PulseEnumState) };
    if !info.is_null() {
        let ptr = unsafe { (*info).default_sink_name };
        if !ptr.is_null() {
            let name = unsafe { CStr::from_ptr(ptr) }.to_string_lossy().into_owned();
            if !name.is_empty() {
                state.default_sink = Some(name);
            }
        }
    }
    state.server_done = true;
}

unsafe extern "C" fn on_pa_sink_info(
    _ctx: *mut c_void,
    info: *const PaSinkInfoPrefix,
    eol: c_int,
    userdata: *mut c_void,
) {
    let state = unsafe { &mut *(userdata as *mut PulseEnumState) };
    if eol != 0 || info.is_null() {
        state.sinks_done = true;
        return;
    }
    let name_ptr = unsafe { (*info).name };
    if name_ptr.is_null() {
        return;
    }
    let id = unsafe { CStr::from_ptr(name_ptr) }.to_string_lossy().into_owned();
    if id.is_empty() {
        return;
    }
    let desc_ptr = unsafe { (*info).description };
    let label = if !desc_ptr.is_null() {
        let d = unsafe { CStr::from_ptr(desc_ptr) }.to_string_lossy().trim().to_owned();
        if d.is_empty() { id.clone() } else { d }
    } else {
        id.clone()
    };
    state.sinks.push((id, label));
}

/// Enumerates PulseAudio / PipeWire playback sinks using `libpulse.so.0` via `libloading`.
pub fn list_output_devices() -> Vec<AudioOutputDevice> {
    let Ok(lib) = load_first_library(&[
        "libpulse.so.0",
        "/lib64/libpulse.so.0",
        "/usr/lib/x86_64-linux-gnu/libpulse.so.0",
    ]) else {
        return Vec::new();
    };

    unsafe {
        let Ok(ml_new) = lib.get::<unsafe extern "C" fn() -> *mut c_void>(b"pa_mainloop_new\0") else { return Vec::new(); };
        let Ok(ml_get_api) = lib.get::<unsafe extern "C" fn(*mut c_void) -> *mut c_void>(b"pa_mainloop_get_api\0") else { return Vec::new(); };
        let Ok(ml_prepare) = lib.get::<unsafe extern "C" fn(*mut c_void, c_int) -> c_int>(b"pa_mainloop_prepare\0") else { return Vec::new(); };
        let Ok(ml_poll) = lib.get::<unsafe extern "C" fn(*mut c_void) -> c_int>(b"pa_mainloop_poll\0") else { return Vec::new(); };
        let Ok(ml_dispatch) = lib.get::<unsafe extern "C" fn(*mut c_void) -> c_int>(b"pa_mainloop_dispatch\0") else { return Vec::new(); };
        let Ok(ml_free) = lib.get::<unsafe extern "C" fn(*mut c_void)>(b"pa_mainloop_free\0") else { return Vec::new(); };
        let Ok(ctx_new) = lib.get::<unsafe extern "C" fn(*mut c_void, *const c_char) -> *mut c_void>(b"pa_context_new\0") else { return Vec::new(); };
        let Ok(ctx_connect) = lib.get::<unsafe extern "C" fn(*mut c_void, *const c_char, c_int, *const c_void) -> c_int>(b"pa_context_connect\0") else { return Vec::new(); };
        let Ok(ctx_state) = lib.get::<unsafe extern "C" fn(*mut c_void) -> c_int>(b"pa_context_get_state\0") else { return Vec::new(); };
        let Ok(ctx_disconnect) = lib.get::<unsafe extern "C" fn(*mut c_void)>(b"pa_context_disconnect\0") else { return Vec::new(); };
        let Ok(ctx_unref) = lib.get::<unsafe extern "C" fn(*mut c_void)>(b"pa_context_unref\0") else { return Vec::new(); };
        let Ok(get_server) = lib.get::<unsafe extern "C" fn(*mut c_void, PaServerInfoCb, *mut c_void) -> *mut c_void>(b"pa_context_get_server_info\0") else { return Vec::new(); };
        let Ok(get_sinks) = lib.get::<unsafe extern "C" fn(*mut c_void, PaSinkInfoCb, *mut c_void) -> *mut c_void>(b"pa_context_get_sink_info_list\0") else { return Vec::new(); };
        let Ok(op_state) = lib.get::<unsafe extern "C" fn(*mut c_void) -> c_int>(b"pa_operation_get_state\0") else { return Vec::new(); };
        let Ok(op_cancel) = lib.get::<unsafe extern "C" fn(*mut c_void)>(b"pa_operation_cancel\0") else { return Vec::new(); };
        let Ok(op_unref) = lib.get::<unsafe extern "C" fn(*mut c_void)>(b"pa_operation_unref\0") else { return Vec::new(); };

        let ml = ml_new();
        if ml.is_null() {
            return Vec::new();
        }
        let api = ml_get_api(ml);
        let ctx = ctx_new(api, c"Resona-Enum".as_ptr());
        if ctx.is_null() {
            ml_free(ml);
            return Vec::new();
        }

        if ctx_connect(ctx, ptr::null(), 0, ptr::null()) < 0 {
            ctx_unref(ctx);
            ml_free(ml);
            return Vec::new();
        }

        let deadline = Instant::now() + Duration::from_millis(1500);
        let step = || -> bool {
            if ml_prepare(ml, 50_000) < 0 {
                return false;
            }
            if ml_poll(ml) < 0 {
                return false;
            }
            ml_dispatch(ml) >= 0
        };

        let mut ready = false;
        while Instant::now() < deadline {
            let st = ctx_state(ctx);
            if st == PA_CONTEXT_READY {
                ready = true;
                break;
            }
            if st >= PA_CONTEXT_FAILED || !step() {
                break;
            }
        }

        let mut state = Box::new(PulseEnumState::default());
        if ready {
            let ud = (&mut *state as *mut PulseEnumState).cast::<c_void>();
            let op_srv = get_server(ctx, on_pa_server_info, ud);
            let op_snk = get_sinks(ctx, on_pa_sink_info, ud);

            if !op_srv.is_null() && !op_snk.is_null() {
                while Instant::now() < deadline {
                    let srv_running = op_state(op_srv) == PA_OPERATION_RUNNING && !state.server_done;
                    let snk_running = op_state(op_snk) == PA_OPERATION_RUNNING && !state.sinks_done;
                    if !srv_running && !snk_running {
                        break;
                    }
                    if ctx_state(ctx) >= PA_CONTEXT_FAILED || !step() {
                        break;
                    }
                }
            }
            if !op_srv.is_null() {
                if op_state(op_srv) == PA_OPERATION_RUNNING {
                    op_cancel(op_srv);
                }
                op_unref(op_srv);
            }
            if !op_snk.is_null() {
                if op_state(op_snk) == PA_OPERATION_RUNNING {
                    op_cancel(op_snk);
                }
                op_unref(op_snk);
            }
        }

        ctx_disconnect(ctx);
        ctx_unref(ctx);
        ml_free(ml);

        let default_sink = state.default_sink.as_deref();
        let mut devices: Vec<AudioOutputDevice> = state
            .sinks
            .into_iter()
            .map(|(id, name)| AudioOutputDevice {
                is_default: default_sink == Some(id.as_str()),
                id,
                name,
            })
            .collect();
        devices.sort_by(|a, b| {
            b.is_default
                .cmp(&a.is_default)
                .then_with(|| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()))
        });
        devices
    }
}

// ALSA PCM C ABI constants (<alsa/pcm.h>)
const SND_PCM_STREAM_PLAYBACK: c_int = 0;
const SND_PCM_ACCESS_RW_INTERLEAVED: c_int = 3;
const SND_PCM_FORMAT_S16_LE: c_int = 2;
const SND_PCM_FORMAT_FLOAT_LE: c_int = 14;

type SndPcmOpenFn = unsafe extern "C" fn(
    pcmp: *mut *mut c_void,
    name: *const c_char,
    stream: c_int,
    mode: c_int,
) -> c_int;

type SndPcmSetParamsFn = unsafe extern "C" fn(
    pcm: *mut c_void,
    format: c_int,
    access: c_int,
    channels: c_uint,
    rate: c_uint,
    soft_resample: c_int,
    latency: c_uint,
) -> c_int;

type SndPcmWriteiFn =
    unsafe extern "C" fn(pcm: *mut c_void, buffer: *const c_void, size: c_ulong) -> c_long;
type SndPcmRecoverFn = unsafe extern "C" fn(pcm: *mut c_void, err: c_int, silent: c_int) -> c_int;
type SndPcmDropFn = unsafe extern "C" fn(pcm: *mut c_void) -> c_int;
type SndPcmPrepareFn = unsafe extern "C" fn(pcm: *mut c_void) -> c_int;
type SndPcmDrainFn = unsafe extern "C" fn(pcm: *mut c_void) -> c_int;
type SndPcmCloseFn = unsafe extern "C" fn(pcm: *mut c_void) -> c_int;

struct AlsaBackend {
    handle: *mut c_void,
    use_s16: bool,
    needs_prepare: bool,
    s16_scratch: Vec<i16>,
    snd_pcm_writei: SndPcmWriteiFn,
    snd_pcm_recover: SndPcmRecoverFn,
    snd_pcm_drop: SndPcmDropFn,
    snd_pcm_prepare: SndPcmPrepareFn,
    snd_pcm_drain: SndPcmDrainFn,
    snd_pcm_close: SndPcmCloseFn,
    _lib: Library,
}

impl AlsaBackend {
    fn open(sample_rate: u32, dev: Option<&str>) -> Result<Self, String> {
        let lib = load_first_library(&[
            "libasound.so.2",
            "/lib64/libasound.so.2",
            "/usr/lib/x86_64-linux-gnu/libasound.so.2",
        ])?;

        unsafe {
            let snd_pcm_open: SndPcmOpenFn = *lib
                .get::<SndPcmOpenFn>(b"snd_pcm_open\0")
                .map_err(|e| format!("missing snd_pcm_open: {e}"))?;
            let snd_pcm_set_params: SndPcmSetParamsFn = *lib
                .get::<SndPcmSetParamsFn>(b"snd_pcm_set_params\0")
                .map_err(|e| format!("missing snd_pcm_set_params: {e}"))?;
            let snd_pcm_writei: SndPcmWriteiFn = *lib
                .get::<SndPcmWriteiFn>(b"snd_pcm_writei\0")
                .map_err(|e| format!("missing snd_pcm_writei: {e}"))?;
            let snd_pcm_recover: SndPcmRecoverFn = *lib
                .get::<SndPcmRecoverFn>(b"snd_pcm_recover\0")
                .map_err(|e| format!("missing snd_pcm_recover: {e}"))?;
            let snd_pcm_drop: SndPcmDropFn = *lib
                .get::<SndPcmDropFn>(b"snd_pcm_drop\0")
                .map_err(|e| format!("missing snd_pcm_drop: {e}"))?;
            let snd_pcm_prepare: SndPcmPrepareFn = *lib
                .get::<SndPcmPrepareFn>(b"snd_pcm_prepare\0")
                .map_err(|e| format!("missing snd_pcm_prepare: {e}"))?;
            let snd_pcm_drain: SndPcmDrainFn = *lib
                .get::<SndPcmDrainFn>(b"snd_pcm_drain\0")
                .map_err(|e| format!("missing snd_pcm_drain: {e}"))?;
            let snd_pcm_close: SndPcmCloseFn = *lib
                .get::<SndPcmCloseFn>(b"snd_pcm_close\0")
                .map_err(|e| format!("missing snd_pcm_close: {e}"))?;

            let mut handle: *mut c_void = ptr::null_mut();
            let dev_cstr = dev
                .filter(|s| !s.is_empty())
                .and_then(|s| CString::new(s).ok());
            let dev_ptr = dev_cstr.as_ref().map_or(c"default".as_ptr(), |s| s.as_ptr());
            let rc = snd_pcm_open(&mut handle, dev_ptr, SND_PCM_STREAM_PLAYBACK, 0);
            if rc < 0 || handle.is_null() {
                return Err(format!("snd_pcm_open failed with error {rc}"));
            }

            // Try FLOAT_LE first, fallback to S16_LE.
            let mut use_s16 = false;
            let mut set_rc = snd_pcm_set_params(
                handle,
                SND_PCM_FORMAT_FLOAT_LE,
                SND_PCM_ACCESS_RW_INTERLEAVED,
                2,
                sample_rate,
                1,
                80_000,
            );
            if set_rc < 0 {
                use_s16 = true;
                set_rc = snd_pcm_set_params(
                    handle,
                    SND_PCM_FORMAT_S16_LE,
                    SND_PCM_ACCESS_RW_INTERLEAVED,
                    2,
                    sample_rate,
                    1,
                    80_000,
                );
            }
            if set_rc < 0 {
                let _ = snd_pcm_close(handle);
                return Err(format!("snd_pcm_set_params failed with error {set_rc}"));
            }

            info!(sample_rate, use_s16, "opened Linux ALSA fallback output");
            Ok(Self {
                handle,
                use_s16,
                needs_prepare: false,
                s16_scratch: Vec::new(),
                snd_pcm_writei,
                snd_pcm_recover,
                snd_pcm_drop,
                snd_pcm_prepare,
                snd_pcm_drain,
                snd_pcm_close,
                _lib: lib,
            })
        }
    }

    fn write(&mut self, samples: &[f32]) -> Result<(), String> {
        if self.needs_prepare {
            unsafe {
                let _ = (self.snd_pcm_prepare)(self.handle);
            }
            self.needs_prepare = false;
        }

        let total_frames = samples.len() / 2;
        if total_frames == 0 {
            return Ok(());
        }

        if self.use_s16 {
            self.s16_scratch.clear();
            self.s16_scratch.reserve(samples.len());
            for &s in samples {
                let clamped = s.clamp(-1.0, 1.0);
                self.s16_scratch.push((clamped * i16::MAX as f32) as i16);
            }
        }

        let mut written_frames = 0usize;
        while written_frames < total_frames {
            let remaining = (total_frames - written_frames) as c_ulong;
            let rc = unsafe {
                let ptr = if self.use_s16 {
                    self.s16_scratch[written_frames * 2..].as_ptr().cast()
                } else {
                    samples[written_frames * 2..].as_ptr().cast()
                };
                (self.snd_pcm_writei)(self.handle, ptr, remaining)
            };

            if rc < 0 {
                let recovered = unsafe { (self.snd_pcm_recover)(self.handle, rc as c_int, 1) };
                if recovered < 0 {
                    return Err(format!("snd_pcm_writei failed with unrecoverable error {rc}"));
                }
                continue;
            }
            if rc == 0 {
                break;
            }
            written_frames += rc as usize;
        }

        Ok(())
    }

    fn flush(&mut self) {
        unsafe {
            let _ = (self.snd_pcm_drop)(self.handle);
        }
        self.needs_prepare = true;
    }

    fn drain(&mut self) {
        unsafe {
            let _ = (self.snd_pcm_drain)(self.handle);
        }
        self.needs_prepare = true;
    }
}

impl Drop for AlsaBackend {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe {
                let _ = (self.snd_pcm_drop)(self.handle);
                let _ = (self.snd_pcm_close)(self.handle);
            }
            self.handle = ptr::null_mut();
        }
    }
}

enum LinuxBackend {
    Pulse(PulseSimpleBackend),
    Alsa(AlsaBackend),
}

impl LinuxBackend {
    fn open(sample_rate: u32, dev: Option<&str>) -> Result<Self, YtmError> {
        match PulseSimpleBackend::open(sample_rate, dev) {
            Ok(pulse) => Ok(Self::Pulse(pulse)),
            Err(PulseOpenError::DeviceFailed(err)) => {
                // PulseAudio/PipeWire is present, but the requested sink could not be opened.
                // Do not pass a Pulse sink name to ALSA; let the engine fall back to System Default.
                Err(YtmError::Audio(format!(
                    "audio output device unavailable ({err})"
                )))
            }
            Err(PulseOpenError::Unavailable(pulse_err)) => {
                debug!(
                    error = %pulse_err,
                    "libpulse-simple unavailable; falling back to libasound.so.2"
                );
                match AlsaBackend::open(sample_rate, dev) {
                    Ok(alsa) => Ok(Self::Alsa(alsa)),
                    Err(alsa_err) => Err(YtmError::Audio(format!(
                        "no Linux audio backend available (pulse: {pulse_err}; alsa: {alsa_err})"
                    ))),
                }
            }
        }
    }

    fn write(&mut self, samples: &[f32]) -> Result<(), String> {
        match self {
            Self::Pulse(p) => p.write(samples),
            Self::Alsa(a) => a.write(samples),
        }
    }

    fn flush(&mut self) {
        match self {
            Self::Pulse(p) => p.flush(),
            Self::Alsa(a) => a.flush(),
        }
    }

    fn drain(&mut self) {
        match self {
            Self::Pulse(p) => p.drain(),
            Self::Alsa(a) => a.drain(),
        }
    }
}

fn load_first_library(candidates: &[&str]) -> Result<Library, String> {
    let mut last_err = String::new();
    for path in candidates {
        match unsafe { Library::new(*path) } {
            Ok(lib) => return Ok(lib),
            Err(e) => last_err = format!("{path}: {e}"),
        }
    }
    Err(last_err)
}

type PendingDeviceSwitch = (Option<String>, mpsc::SyncSender<Result<(), YtmError>>);

struct LinuxSlotState {
    pending_attach: Option<(rtrb::Consumer<f32>, Arc<PlaybackClock>)>,
    pending_switch: Option<PendingDeviceSwitch>,
    shutdown: bool,
}

struct LinuxOutputSlot {
    state: Mutex<LinuxSlotState>,
    cv: Condvar,
    alive: AtomicBool,
    switch_requested: AtomicBool,
}

pub struct LinuxOutput {
    sample_rate: u32,
    device_id: Option<String>,
    shared: Arc<PlaybackClock>,
    slot: Arc<LinuxOutputSlot>,
    thread: Option<JoinHandle<()>>,
}

fn process_pending_switch(
    sample_rate: u32,
    backend: &mut LinuxBackend,
    slot: &LinuxOutputSlot,
) {
    if !slot.switch_requested.swap(false, Ordering::AcqRel) {
        return;
    }
    let req = {
        let mut guard = slot.state.lock().unwrap_or_else(|e| e.into_inner());
        guard.pending_switch.take()
    };
    if let Some((target_dev, reply_tx)) = req {
        match LinuxBackend::open(sample_rate, target_dev.as_deref()) {
            Ok(new_backend) => {
                backend.flush();
                *backend = new_backend;
                let _ = reply_tx.send(Ok(()));
            }
            Err(err) => {
                warn!(error = %err, device = ?target_dev, "failed switching Linux audio output");
                let _ = reply_tx.send(Err(err));
            }
        }
    }
}

impl LinuxOutput {
    pub fn start(
        sample_rate: u32,
        consumer: rtrb::Consumer<f32>,
        shared: Arc<PlaybackClock>,
        device_id: Option<&str>,
        telemetry: Arc<AudioTelemetry>,
    ) -> Result<Self, YtmError> {
        let (init_tx, init_rx) = mpsc::sync_channel::<Result<(), YtmError>>(1);
        let initial_device = device_id.filter(|s| !s.is_empty()).map(str::to_owned);
        let thread_device = initial_device.clone();
        let slot = Arc::new(LinuxOutputSlot {
            state: Mutex::new(LinuxSlotState {
                pending_attach: Some((consumer, Arc::clone(&shared))),
                pending_switch: None,
                shutdown: false,
            }),
            cv: Condvar::new(),
            alive: AtomicBool::new(true),
            switch_requested: AtomicBool::new(false),
        });
        let thread_slot = Arc::clone(&slot);

        let thread = thread::Builder::new()
            .name("ytm-audio-linux".to_string())
            .spawn(move || {
                let mut backend = match LinuxBackend::open(sample_rate, thread_device.as_deref()) {
                    Ok(b) => {
                        let _ = init_tx.send(Ok(()));
                        b
                    }
                    Err(err) => {
                        thread_slot.alive.store(false, Ordering::Release);
                        let _ = init_tx.send(Err(err));
                        return;
                    }
                };

                // 1024 stereo frames (~21.3ms at 48 kHz).
                let mut buf = vec![0.0f32; 1024 * 2];
                let mut analyzer = PcmAnalyzer::new(sample_rate);

                'outer: loop {
                    let (mut consumer, thread_shared) = {
                        let mut guard = thread_slot
                            .state
                            .lock()
                            .unwrap_or_else(|e| e.into_inner());
                        loop {
                            if guard.shutdown {
                                analyzer.mark_silent(&telemetry);
                                break 'outer;
                            }
                            if let Some((target_dev, reply_tx)) = guard.pending_switch.take() {
                                thread_slot.switch_requested.store(false, Ordering::Release);
                                drop(guard);
                                match LinuxBackend::open(sample_rate, target_dev.as_deref()) {
                                    Ok(new_backend) => {
                                        backend.flush();
                                        backend = new_backend;
                                        let _ = reply_tx.send(Ok(()));
                                    }
                                    Err(err) => {
                                        let _ = reply_tx.send(Err(err));
                                    }
                                }
                                guard = thread_slot
                                    .state
                                    .lock()
                                    .unwrap_or_else(|e| e.into_inner());
                                continue;
                            }
                            if let Some(pair) = guard.pending_attach.take() {
                                break pair;
                            }
                            analyzer.mark_silent(&telemetry);
                            guard = thread_slot
                                .cv
                                .wait(guard)
                                .unwrap_or_else(|e| e.into_inner());
                        }
                    };

                    let mut smoother =
                        GainSmoother::new(sample_rate, thread_shared.target_gain());
                    let mut was_paused = false;
                    analyzer.reset();

                    loop {
                        if thread_shared.stopped.load(Ordering::Acquire) {
                            analyzer.mark_silent(&telemetry);
                            backend.flush();
                            break;
                        }

                        process_pending_switch(sample_rate, &mut backend, &thread_slot);

                        if thread_shared.flush_pending.swap(false, Ordering::AcqRel) {
                            drain_ring_consumer(&mut consumer);
                            backend.flush();
                            analyzer.reset();
                            thread_shared.notify_decoder();
                        }

                        if thread_shared.paused.load(Ordering::Acquire) {
                            if !was_paused {
                                analyzer.mark_silent(&telemetry);
                                backend.flush();
                                was_paused = true;
                            }
                            let guard = thread_shared
                                .wake_lock
                                .lock()
                                .unwrap_or_else(|e| e.into_inner());
                            if thread_shared.paused.load(Ordering::Acquire)
                                && !thread_shared.stopped.load(Ordering::Acquire)
                                && !thread_shared.flush_pending.load(Ordering::Acquire)
                                && !thread_slot.switch_requested.load(Ordering::Acquire)
                            {
                                drop(thread_shared.wake_cv.wait(guard));
                            }
                            continue;
                        }
                        was_paused = false;

                        let avail = consumer.slots();
                        let to_read = (avail & !1).min(buf.len());
                        if to_read == 0 {
                            if thread_shared.decoder_eof.load(Ordering::Acquire) {
                                analyzer.mark_silent(&telemetry);
                                backend.drain();
                                if !thread_shared.stopped.load(Ordering::Acquire) {
                                    thread_shared.output_finished.store(true, Ordering::Release);
                                    thread_shared.finished_notify.notify_one();
                                }
                                break;
                            }
                            let guard = thread_shared
                                .wake_lock
                                .lock()
                                .unwrap_or_else(|e| e.into_inner());
                            if !thread_shared.stopped.load(Ordering::Acquire)
                                && !thread_shared.paused.load(Ordering::Acquire)
                                && !thread_shared.flush_pending.load(Ordering::Acquire)
                                && !thread_slot.switch_requested.load(Ordering::Acquire)
                                && consumer.slots() < 2
                            {
                                let _ = thread_shared
                                    .wake_cv
                                    .wait_timeout(guard, Duration::from_millis(5));
                            }
                            continue;
                        }

                        let copied = match consumer.read_chunk(to_read) {
                            Ok(chunk) => {
                                let (s1, s2) = chunk.as_slices();
                                buf[..s1.len()].copy_from_slice(s1);
                                buf[s1.len()..s1.len() + s2.len()].copy_from_slice(s2);
                                let total = s1.len() + s2.len();
                                chunk.commit_all();
                                total
                            }
                            Err(_) => 0,
                        };

                        thread_shared.notify_decoder();

                        if copied >= 2 {
                            // Analyze pre-gain PCM (skipped in 1 atomic load when telemetry is disabled).
                            analyzer.process_interleaved(
                                &buf[..copied],
                                thread_shared.is_muted(),
                                &telemetry,
                            );

                            let target = thread_shared.target_gain();
                            for frame in buf[..copied].as_chunks_mut::<2>().0 {
                                let g = smoother.next_gain(target);
                                frame[0] = (frame[0] * g).clamp(-1.0, 1.0);
                                frame[1] = (frame[1] * g).clamp(-1.0, 1.0);
                            }

                            if let Err(err) = backend.write(&buf[..copied]) {
                                warn!(error = %err, "Linux audio write error");
                                analyzer.mark_silent(&telemetry);
                                break 'outer;
                            }
                            thread_shared.advance_frames((copied / 2) as u64);
                        }
                    }
                }

                analyzer.mark_silent(&telemetry);
                thread_slot.alive.store(false, Ordering::Release);
            })
            .map_err(|e| YtmError::Audio(format!("failed to spawn Linux audio thread: {e}")))?;

        match init_rx.recv() {
            Ok(Ok(())) => Ok(Self {
                sample_rate,
                device_id: initial_device,
                shared,
                slot,
                thread: Some(thread),
            }),
            Ok(Err(err)) => {
                let _ = thread.join();
                Err(err)
            }
            Err(_) => {
                let _ = thread.join();
                Err(YtmError::Audio(
                    "Linux audio thread terminated during initialization".to_string(),
                ))
            }
        }
    }

    pub fn device_id(&self) -> Option<&str> {
        self.device_id.as_deref()
    }

    /// Reuses the already-open PulseAudio/PipeWire/ALSA backend if `sample_rate` and `device_id`
    /// match and the output thread is healthy, avoiding device teardown/reopen latency on switches.
    pub fn try_reuse(
        &mut self,
        sample_rate: u32,
        consumer: rtrb::Consumer<f32>,
        shared: Arc<PlaybackClock>,
        device_id: Option<&str>,
    ) -> bool {
        let normalized = device_id.filter(|s| !s.is_empty());
        if sample_rate != self.sample_rate
            || normalized != self.device_id.as_deref()
            || !self.slot.alive.load(Ordering::Acquire)
        {
            return false;
        }
        self.shared.request_stop();
        let mut guard = self.slot.state.lock().unwrap_or_else(|e| e.into_inner());
        if guard.shutdown {
            return false;
        }
        guard.pending_attach = Some((consumer, Arc::clone(&shared)));
        drop(guard);
        self.shared = shared;
        self.slot.cv.notify_all();
        true
    }

    /// Live-switches the active output device while preserving the decoded stream and clock.
    pub fn switch_device(&mut self, device_id: Option<&str>) -> Result<(), YtmError> {
        let normalized = device_id.filter(|s| !s.is_empty()).map(str::to_owned);
        if normalized == self.device_id {
            return Ok(());
        }
        if !self.slot.alive.load(Ordering::Acquire) {
            return Err(YtmError::Audio("audio output thread is not running".to_string()));
        }
        let (reply_tx, reply_rx) = mpsc::sync_channel::<Result<(), YtmError>>(1);
        {
            let mut guard = self.slot.state.lock().unwrap_or_else(|e| e.into_inner());
            if guard.shutdown {
                return Err(YtmError::Audio("audio output is shutting down".to_string()));
            }
            guard.pending_switch = Some((normalized.clone(), reply_tx));
            self.slot.switch_requested.store(true, Ordering::Release);
        }
        self.shared.notify_output();
        self.slot.cv.notify_all();

        match reply_rx.recv_timeout(Duration::from_secs(3)) {
            Ok(Ok(())) => {
                self.device_id = normalized;
                Ok(())
            }
            Ok(Err(err)) => Err(err),
            Err(_) => Err(YtmError::Audio(
                "timed out switching Linux audio output device".to_string(),
            )),
        }
    }

    /// Detaches the current track's playback clock and flushes hardware buffers while keeping
    /// the audio device warm and parked at 0% CPU for the upcoming track.
    pub fn detach(&mut self) {
        self.shared.request_stop();
        let mut guard = self.slot.state.lock().unwrap_or_else(|e| e.into_inner());
        guard.pending_attach = None;
    }

    pub fn pause(&self) {
        self.shared.set_paused(true);
    }

    pub fn resume(&self) {
        self.shared.set_paused(false);
    }

    pub fn stop(mut self) {
        self.shutdown_inner();
    }

    fn shutdown_inner(&mut self) {
        {
            let mut guard = self.slot.state.lock().unwrap_or_else(|e| e.into_inner());
            guard.shutdown = true;
            guard.pending_attach = None;
        }
        self.shared.request_stop();
        self.slot.cv.notify_all();
        if let Some(handle) = self.thread.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for LinuxOutput {
    fn drop(&mut self) {
        self.shutdown_inner();
    }
}
