//! Offline preview recorder (`--demo-record`): plays a WAV through the real audio analyzer on a
//! virtual clock and pipes every rendered frame into ffmpeg. Slow machines get the same smooth
//! video as fast ones, because time only advances once a frame has been captured.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use audio_engine::{AudioSpectrum, AudioTelemetrySnapshot, OfflineAnalyzer, SongLoudness, SongLoudnessStatus};

/// Simulation step; output frames are whole multiples of it.
const STEPS_PER_SEC: f64 = 60.0;
/// Song length shown while `--demo-seek` is used.
const PRETEND_SECS: f64 = 220.0;

#[derive(Debug, Clone, Default)]
pub struct RecordOptions {
    /// Video file, or an image pattern such as `frames/%03d.png`.
    pub out: PathBuf,
    pub audio: PathBuf,
    pub from_secs: f64,
    pub to_secs: Option<f64>,
    pub fps: Option<f64>,
    /// Pretend the audio is the part of a longer song that starts at this fraction of it.
    pub seek: Option<f64>,
    /// The same number always gives the same story.
    pub seed: f64,
}

/// One simulation step's worth of input.
#[derive(Debug, Clone, Copy)]
pub struct RecordStep {
    pub now: Instant,
    pub secs: f64,
    pub snap: AudioTelemetrySnapshot,
    pub spectrum: AudioSpectrum,
}

pub struct Recorder {
    opts: RecordOptions,
    pcm: Vec<f32>,
    rate: u32,
    analyzer: OfflineAnalyzer,
    pub loudness: SongLoudnessStatus,
    epoch: Instant,
    step: u64,
    encoder: Option<Child>,
    frame_pending: bool,
    pub finished: bool,
    /// Size of the window, and for how many frames it has been the same.
    view: egui::Vec2,
    same: u8,
}

fn parse_wav(bytes: &[u8]) -> Result<(u32, Vec<f32>), String> {
    let u16_at = |o: usize| bytes.get(o..o + 2).map(|b| u16::from_le_bytes([b[0], b[1]]));
    let u32_at = |o: usize| bytes.get(o..o + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    if bytes.get(..4) != Some(b"RIFF".as_slice()) || bytes.get(8..12) != Some(b"WAVE".as_slice()) {
        return Err("not a RIFF/WAVE file".into());
    }
    let (mut at, mut format) = (12usize, None);
    while let (Some(id), Some(len)) = (bytes.get(at..at + 4), u32_at(at + 4)) {
        let (body, len) = (at + 8, len as usize);
        if id == b"fmt " {
            format = Some((u16_at(body), u16_at(body + 2), u32_at(body + 4), u16_at(body + 14)));
        } else if id == b"data" {
            let Some((Some(1 | 0xFFFE), Some(ch @ 1..=2), Some(rate), Some(16))) = format else {
                return Err("only 16-bit PCM mono/stereo WAV is supported".into());
            };
            let data = &bytes[body..(body + len).min(bytes.len())];
            let mono = data.as_chunks::<2>().0.iter().map(|b| f32::from(i16::from_le_bytes(*b)) / 32_768.0);
            return Ok((rate, if ch == 1 { mono.flat_map(|s| [s, s]).collect() } else { mono.collect() }));
        }
        at = body + len + (len & 1);
    }
    Err("no audio data found".into())
}

impl Recorder {
    pub fn new(opts: RecordOptions) -> Result<Self, String> {
        let bytes = std::fs::read(&opts.audio).map_err(|e| format!("{}: {e}", opts.audio.display()))?;
        let (rate, pcm) = parse_wav(&bytes).map_err(|e| format!("{}: {e}", opts.audio.display()))?;
        Ok(Self {
            opts,
            loudness: SongLoudnessStatus::Ready(Arc::new(SongLoudness::measure(&pcm, rate))),
            pcm,
            rate,
            analyzer: OfflineAnalyzer::new(rate),
            epoch: Instant::now(),
            step: 0,
            encoder: None,
            frame_pending: false,
            finished: false,
            view: egui::Vec2::ZERO,
            same: 0,
        })
    }

    pub fn duration_secs(&self) -> f64 {
        self.pcm.len() as f64 / 2.0 / f64::from(self.rate)
    }

    pub fn secs(&self) -> f64 {
        self.step as f64 / STEPS_PER_SEC
    }

    /// Length the progress bar should show.
    pub fn shown_duration_secs(&self) -> f64 {
        match self.opts.seek {
            Some(_) => self.duration_secs().max(PRETEND_SECS),
            None => self.duration_secs(),
        }
    }

    /// Position the progress bar should show after `secs` of audio.
    pub fn shown_secs(&self, secs: f64) -> f64 {
        self.opts.seek.unwrap_or(0.0).clamp(0.0, 1.0) * self.shown_duration_secs() + secs
    }

    pub fn now(&self) -> Instant {
        self.epoch + Duration::from_secs_f64(self.secs())
    }

    pub fn seed(&self) -> f32 {
        self.opts.seed as f32
    }

    /// `forged_in_fire.wav` → `Forged In Fire`.
    pub fn title(&self) -> String {
        let stem = self.opts.audio.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        stem.split(['_', '-', ' '])
            .filter(|w| !w.is_empty())
            .map(|w| w[..1].to_uppercase() + &w[1..])
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn end_secs(&self) -> f64 {
        self.opts.to_secs.unwrap_or(f64::MAX).min(self.duration_secs())
    }

    fn fps(&self) -> f64 {
        self.opts.fps.unwrap_or(30.0).clamp(0.05, STEPS_PER_SEC)
    }

    /// Advances to the next output frame and returns the simulation steps in between. The first call
    /// also covers everything before `--demo-from`.
    pub fn advance(&mut self) -> Vec<RecordStep> {
        let count = if self.step == 0 && self.opts.from_secs > 0.0 {
            (self.opts.from_secs * STEPS_PER_SEC) as u64
        } else {
            (STEPS_PER_SEC / self.fps()).round().max(1.0) as u64
        };
        (0..count)
            .map(|_| {
                let at = |s: u64| ((s as f64 / STEPS_PER_SEC * f64::from(self.rate)) as usize * 2).min(self.pcm.len());
                let snap = self.analyzer.feed(&self.pcm[at(self.step)..at(self.step + 1)]);
                self.step += 1;
                RecordStep { now: self.now(), secs: self.secs(), snap, spectrum: self.analyzer.spectrum() }
            })
            .collect()
    }

    /// Marks that the frame being drawn now has to be captured.
    pub fn expect_frame(&mut self) {
        self.frame_pending = true;
    }

    /// True once the window has found its size; a story would begin anew when that changes.
    pub fn settled(&mut self, view: egui::Vec2) -> bool {
        self.same = if self.view == view { self.same.saturating_add(1) } else { 0 };
        self.view = view;
        self.same >= 4
    }

    pub fn is_waiting_for_frame(&self) -> bool {
        self.frame_pending
    }

    pub fn push_frame(&mut self, image: &egui::ColorImage) -> Result<(), String> {
        self.frame_pending = false;
        if self.encoder.is_none() {
            self.encoder = Some(self.spawn_encoder(image.size)?);
        }
        let pipe = self.encoder.as_mut().and_then(|c| c.stdin.as_mut()).ok_or("ffmpeg has no input")?;
        pipe.write_all(image.as_raw()).map_err(|e| format!("ffmpeg stopped: {e}"))?;
        if self.secs() + 0.5 / STEPS_PER_SEC >= self.end_secs() {
            self.finish()?;
        }
        Ok(())
    }

    fn spawn_encoder(&self, size: [usize; 2]) -> Result<Child, String> {
        if let Some(dir) = self.opts.out.parent().filter(|d| !d.as_os_str().is_empty()) {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let mut cmd = Command::new("ffmpeg");
        cmd.args(["-hide_banner", "-loglevel", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgba"]);
        cmd.args(["-s", &format!("{}x{}", size[0], size[1]), "-r", &self.fps().to_string(), "-i", "-"]);
        if is_video(&self.opts.out) {
            cmd.args(["-ss", &self.opts.from_secs.to_string(), "-i"]).arg(&self.opts.audio);
            cmd.args(["-map", "0:v", "-map", "1:a", "-shortest", "-pix_fmt", "yuv420p", "-b:v", "14M", "-b:a", "192k"]);
            if !self.opts.out.extension().is_some_and(|e| e.eq_ignore_ascii_case("webm")) {
                cmd.args(h264_encoder().map(|name| ["-c:v", name]).iter().flatten());
                cmd.args(["-movflags", "+faststart"]);
            }
        }
        cmd.arg(&self.opts.out)
            .stdin(Stdio::piped())
            .spawn()
            .map_err(|e| format!("could not start ffmpeg (is it installed?): {e}"))
    }

    fn finish(&mut self) -> Result<(), String> {
        self.finished = true;
        let Some(mut child) = self.encoder.take() else { return Ok(()) };
        drop(child.stdin.take());
        let status = child.wait().map_err(|e| e.to_string())?;
        if status.success() { Ok(()) } else { Err(format!("ffmpeg failed: {status}")) }
    }
}

/// The ffmpeg of some Linux distributions comes without x264.
fn h264_encoder() -> Option<&'static str> {
    let list = Command::new("ffmpeg").args(["-hide_banner", "-encoders"]).output().ok()?;
    let list = String::from_utf8_lossy(&list.stdout).into_owned();
    ["libx264", "libopenh264"].into_iter().find(|name| list.split_whitespace().any(|word| word == *name))
}

fn is_video(path: &Path) -> bool {
    path.extension().is_some_and(|e| ["mp4", "mkv", "mov", "webm"].iter().any(|v| e.eq_ignore_ascii_case(v)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wav(samples: &[i16], channels: u16) -> Vec<u8> {
        let data: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
        let mut w = b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0\x01\0".to_vec();
        w.extend(channels.to_le_bytes());
        w.extend(48_000u32.to_le_bytes());
        w.extend((48_000 * 2 * u32::from(channels)).to_le_bytes());
        w.extend((2 * channels).to_le_bytes());
        w.extend(16u16.to_le_bytes());
        w.extend(b"data");
        w.extend((data.len() as u32).to_le_bytes());
        w.extend(data);
        w
    }

    #[test]
    fn reads_mono_and_stereo_and_rejects_junk() {
        let (rate, pcm) = parse_wav(&wav(&[0, 16_384, -32_768, 0], 2)).unwrap();
        assert_eq!((rate, pcm), (48_000, vec![0.0, 0.5, -1.0, 0.0]));
        assert_eq!(parse_wav(&wav(&[16_384], 1)).unwrap().1, vec![0.5, 0.5]);
        assert!(parse_wav(b"RIFF").is_err() && parse_wav(b"not audio at all, sorry").is_err());
    }

    #[test]
    fn steps_cover_the_whole_song_at_any_frame_rate() {
        let path = std::env::temp_dir().join(format!("resona_rec_test_{}.wav", std::process::id()));
        std::fs::write(&path, wav(&vec![0; 48_000 * 2 * 2], 2)).unwrap();
        let mut rec = Recorder::new(RecordOptions {
            audio: path.clone(), from_secs: 1.0, fps: Some(20.0), ..Default::default()
        }).unwrap();
        let _ = std::fs::remove_file(&path);
        assert!((rec.duration_secs() - 2.0).abs() < 1e-9);
        assert_eq!(rec.advance().len(), 60);
        assert_eq!(rec.advance().len(), 3);
        assert!((rec.secs() - 1.05).abs() < 1e-9);
    }
}
