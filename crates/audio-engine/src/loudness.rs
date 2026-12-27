//! Loudness of a whole song, known before it is played.
//!
//! No public service offers this any more (Spotify's audio analysis is closed, YouTube only publishes
//! one average per track), so the song's own stream is decoded once in the background. It reads
//! through the chunk cache of the running playback, which means a normal song is not downloaded twice.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use tokio::runtime::Handle;
use tracing::{debug, info};
use ytm_core::{StreamResolver, YtmError};

use crate::decoder::AudioDecoder;
use crate::spectral::{Weighting, SILENCE_DB};
use crate::stream::{build_stream_http_client, ChunkedHttpSource, StreamTap};

/// Resolution of the curve.
const HOP_SECS: f32 = 0.05;
/// Songs whose curve is remembered (~20 KB each).
const REMEMBERED: usize = 24;
/// Longer files (hour-long mixes) are not worth a second download.
const MAX_OWN_DOWNLOAD: u64 = 24 * 1024 * 1024;
/// How long to wait for playback to open the stream before opening one ourselves.
const TAP_PATIENCE: Duration = Duration::from_secs(4);

/// Perceptual loudness over time, on the same scale as `AudioTelemetrySnapshot::loudness_db`.
#[derive(Debug, Clone, PartialEq)]
pub struct SongLoudness {
    pub hop_secs: f32,
    /// One value per hop in dBFS.
    pub db: Vec<f32>,
}

impl SongLoudness {
    /// Measures interleaved stereo PCM.
    pub fn measure(pcm: &[f32], sample_rate: u32) -> Self {
        let mut meter = Meter::new(sample_rate);
        meter.push(pcm);
        meter.finish()
    }

    pub fn duration_secs(&self) -> f32 {
        self.db.len() as f32 * self.hop_secs
    }

    /// Mean loudness between two moments, averaged as power.
    pub fn mean_db(&self, from: f32, to: f32) -> f32 {
        let at = |t: f32| ((t / self.hop_secs).max(0.0) as usize).min(self.db.len());
        let part = &self.db[at(from)..at(to).max(at(from))];
        if part.is_empty() {
            return SILENCE_DB;
        }
        let power = part.iter().map(|d| 10f32.powf(d / 10.0)).sum::<f32>() / part.len() as f32;
        (10.0 * power.max(1e-9).log10()).max(SILENCE_DB)
    }

    /// Level of the song's loud parts: 95 % of its seconds are quieter.
    pub fn loud_db(&self) -> f32 {
        let mut secs: Vec<f32> = (0..self.duration_secs() as usize).map(|s| self.mean_db(s as f32, s as f32 + 1.0)).collect();
        if secs.is_empty() {
            return SILENCE_DB;
        }
        secs.sort_by(f32::total_cmp);
        secs[(secs.len() - 1) * 95 / 100]
    }
}

#[derive(Debug, Clone)]
pub enum SongLoudnessStatus {
    Measuring,
    Ready(Arc<SongLoudness>),
    /// The stream could not be read, or is far too long.
    Unavailable,
}

struct Meter {
    weighting: Weighting,
    hop: usize,
    count: usize,
    power: f32,
    db: Vec<f32>,
}

impl Meter {
    fn new(sample_rate: u32) -> Self {
        let sr = sample_rate.max(8_000) as f32;
        Self { weighting: Weighting::new(sr), hop: (sr * HOP_SECS) as usize, count: 0, power: 0.0, db: Vec::with_capacity(5_000) }
    }

    fn push(&mut self, stereo: &[f32]) {
        for frame in stereo.as_chunks::<2>().0 {
            let mono = (frame[0] + frame[1]) * 0.5;
            let w = self.weighting.apply(if mono.is_finite() { mono } else { 0.0 });
            self.power += w * w;
            self.count += 1;
            if self.count == self.hop {
                self.db.push((10.0 * (self.power / self.hop as f32).max(1e-9).log10()).max(SILENCE_DB));
                (self.count, self.power) = (0, 0.0);
            }
        }
    }

    fn finish(self) -> SongLoudness {
        SongLoudness { hop_secs: HOP_SECS, db: self.db }
    }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Streams opened by the player, newest last.
#[derive(Clone, Default)]
pub(crate) struct StreamTaps(Arc<Mutex<Vec<(String, StreamTap)>>>);

impl StreamTaps {
    pub fn remember(&self, video_id: &str, tap: StreamTap) {
        let mut taps = lock(&self.0);
        taps.retain(|(id, t)| id != video_id && t.is_alive());
        taps.push((video_id.to_owned(), tap));
    }

    fn find(&self, video_id: &str) -> Option<StreamTap> {
        lock(&self.0).iter().rev().find(|(id, t)| id == video_id && t.is_alive()).map(|(_, t)| t.clone())
    }
}

struct Job {
    video_id: String,
    status: SongLoudnessStatus,
    cancel: Arc<AtomicBool>,
}

/// Measures songs one at a time and remembers the results.
#[derive(Clone)]
pub(crate) struct LoudnessScout {
    rt: Handle,
    resolver: Arc<dyn StreamResolver>,
    taps: StreamTaps,
    jobs: Arc<Mutex<VecDeque<Job>>>,
}

impl LoudnessScout {
    pub fn new(rt: Handle, resolver: Arc<dyn StreamResolver>, taps: StreamTaps) -> Self {
        Self { rt, resolver, taps, jobs: Arc::default() }
    }

    pub fn poll(&self, video_id: &str) -> SongLoudnessStatus {
        let mut jobs = lock(&self.jobs);
        if let Some(job) = jobs.iter().find(|j| j.video_id == video_id) {
            return job.status.clone();
        }
        // The listener moved on: whatever is still being measured has become pointless.
        jobs.retain(|j| {
            let running = matches!(j.status, SongLoudnessStatus::Measuring);
            if running {
                j.cancel.store(true, Ordering::Release);
            }
            !running
        });
        while jobs.len() >= REMEMBERED {
            jobs.pop_front();
        }
        let cancel = Arc::new(AtomicBool::new(false));
        jobs.push_back(Job { video_id: video_id.to_owned(), status: SongLoudnessStatus::Measuring, cancel: Arc::clone(&cancel) });
        drop(jobs);

        let (me, id) = (self.clone(), video_id.to_owned());
        self.rt.spawn(async move {
            let started = Instant::now();
            let result = me.measure(&id, Arc::clone(&cancel)).await;
            let mut jobs = lock(&me.jobs);
            let Some(at) = jobs.iter().position(|j| j.video_id == id && Arc::ptr_eq(&j.cancel, &cancel)) else { return };
            jobs[at].status = match result {
                Ok(curve) => {
                    info!(video_id = %id, secs = curve.duration_secs(), took_ms = started.elapsed().as_millis() as u64, "measured song loudness");
                    SongLoudnessStatus::Ready(Arc::new(curve))
                }
                Err(err) => {
                    debug!(video_id = %id, error = %err, "song loudness is unavailable");
                    SongLoudnessStatus::Unavailable
                }
            };
        });
        SongLoudnessStatus::Measuring
    }

    async fn measure(&self, video_id: &str, cancel: Arc<AtomicBool>) -> Result<SongLoudness, YtmError> {
        // Usually the player has just opened this very song.
        let t0 = Instant::now();
        let tap = loop {
            match self.taps.find(video_id) {
                Some(tap) => break Some(tap),
                None if t0.elapsed() > TAP_PATIENCE => break None,
                None => tokio::time::sleep(Duration::from_millis(100)).await,
            }
        };
        let info = self.resolver.resolve_stream(video_id, false).await?;
        let mime = (!info.mime_type.is_empty()).then(|| info.mime_type.clone());
        let expected = info.duration_ms.unwrap_or(0) as f32 / 1000.0;
        if let Some(shared) = tap.and_then(|t| t.open()) {
            match self.decode(shared, mime.clone(), expected, Arc::clone(&cancel)).await {
                Ok(curve) => return Ok(curve),
                // The player closed its stream (skipped, stopped, or simply finished buffering).
                Err(err) if !cancel.load(Ordering::Acquire) => debug!(error = %err, "shared stream went away, opening another one"),
                Err(err) => return Err(err),
            }
        }
        if info.content_length.is_some_and(|n| n > MAX_OWN_DOWNLOAD) {
            return Err(YtmError::StreamUnavailable("too long to measure".into()));
        }
        let own = ChunkedHttpSource::new(
            self.rt.clone(),
            build_stream_http_client(),
            Arc::clone(&self.resolver),
            video_id.to_owned(),
            info,
            Arc::new(AtomicUsize::new(0)),
            Arc::clone(&cancel),
        );
        self.decode(own, mime, expected, cancel).await
    }

    async fn decode(&self, source: ChunkedHttpSource, mime: Option<String>, expected: f32, cancel: Arc<AtomicBool>) -> Result<SongLoudness, YtmError> {
        let work = move || {
            let mut decoder = AudioDecoder::open(Box::new(source), mime.as_deref())?;
            let mut meter = Meter::new(decoder.sample_rate());
            let mut packet = Vec::with_capacity(4096);
            while decoder.decode_next_stereo(&mut packet)? {
                if cancel.load(Ordering::Acquire) {
                    return Err(YtmError::Audio("cancelled".into()));
                }
                meter.push(&packet);
                packet.clear();
            }
            let curve = meter.finish();
            // A stream that breaks off early must not pass as a complete song.
            let expected = decoder.duration_ms().map_or(expected, |ms| ms as f32 / 1000.0);
            if curve.db.is_empty() || curve.duration_secs() < expected * 0.9 {
                return Err(YtmError::Audio(format!("only {:.0} of {expected:.0} s decoded", curve.duration_secs())));
            }
            Ok(curve)
        };
        tokio::task::spawn_blocking(work).await.map_err(|e| YtmError::Audio(e.to_string()))?
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::OfflineAnalyzer;
    use std::future::Future;
    use std::pin::Pin;
    use ytm_core::AudioStreamInfo;

    fn tone(secs: f32, amp: f32) -> Vec<f32> {
        (0..(48_000.0 * secs) as usize)
            .flat_map(|i| [(std::f32::consts::TAU * 440.0 * i as f32 / 48_000.0).sin() * amp; 2])
            .collect()
    }

    #[test]
    fn curve_matches_the_live_analyzer() {
        let pcm = [tone(3.0, 0.05), tone(3.0, 0.8)].concat();
        let curve = SongLoudness::measure(&pcm, 48_000);
        assert!((curve.duration_secs() - 6.0).abs() < 0.1);
        let mut live = OfflineAnalyzer::new(48_000);
        let quiet = live.feed(&pcm[..pcm.len() / 2]).loudness_db;
        let loud = live.feed(&pcm[pcm.len() / 2..]).loudness_db;
        assert!((curve.mean_db(1.0, 2.9) - quiet).abs() < 0.5, "{} vs {quiet}", curve.mean_db(1.0, 2.9));
        assert!((curve.mean_db(4.0, 5.9) - loud).abs() < 0.5);
        assert!((curve.loud_db() - loud).abs() < 0.5);
    }

    #[test]
    fn empty_and_out_of_range_reads_are_silence() {
        let curve = SongLoudness::measure(&[], 44_100);
        assert_eq!((curve.loud_db(), curve.mean_db(0.0, 5.0)), (SILENCE_DB, SILENCE_DB));
        assert_eq!(SongLoudness::measure(&tone(1.0, 0.5), 48_000).mean_db(8.0, 9.0), SILENCE_DB);
    }

    struct Fixed(AudioStreamInfo);

    impl StreamResolver for Fixed {
        fn resolve_stream<'a>(&'a self, _: &'a str, _: bool) -> Pin<Box<dyn Future<Output = Result<AudioStreamInfo, YtmError>> + Send + 'a>> {
            let info = self.0.clone();
            Box::pin(async move { Ok(info) })
        }
    }

    async fn wait(scout: &LoudnessScout, id: &str) -> SongLoudnessStatus {
        for _ in 0..500 {
            match scout.poll(id) {
                SongLoudnessStatus::Measuring => tokio::time::sleep(Duration::from_millis(20)).await,
                done => return done,
            }
        }
        panic!("still measuring");
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn measures_through_the_playback_stream_without_a_second_download() {
        // Quiet second, loud second.
        let frames: Vec<[i16; 2]> = (0..88_200)
            .map(|i| {
                let amp = if i < 44_100 { 600.0 } else { 20_000.0 };
                [((std::f32::consts::TAU * 440.0 * i as f32 / 44_100.0).sin() * amp) as i16; 2]
            })
            .collect();
        let file = Arc::new(crate::decoder::tests::build_pcm16_mp4(44_100, 2, &frames));
        let chunks = file.len().div_ceil(crate::stream::CHUNK_SIZE);
        let server = crate::stream::tests::spawn_mock_range_server(Arc::clone(&file)).await;
        let info = AudioStreamInfo {
            url: format!("{}/song", server.base_url),
            user_agent: "Test/1.0".into(),
            mime_type: "audio/mp4".into(),
            itag: 140,
            content_length: Some(file.len() as u64),
            duration_ms: Some(2_000),
            bitrate: None,
            init_range: None,
            index_range: None,
            client_name: "TEST".into(),
        };
        let resolver: Arc<dyn StreamResolver> = Arc::new(Fixed(info.clone()));
        let player = ChunkedHttpSource::new(
            Handle::current(),
            build_stream_http_client(),
            Arc::clone(&resolver),
            "song".into(),
            info,
            Arc::new(AtomicUsize::new(0)),
            Arc::new(AtomicBool::new(false)),
        );
        let taps = StreamTaps::default();
        taps.remember("song", player.tap());
        let scout = LoudnessScout::new(Handle::current(), resolver, taps.clone());

        let SongLoudnessStatus::Ready(curve) = wait(&scout, "song").await else { panic!("unavailable") };
        assert!((curve.duration_secs() - 2.0).abs() < 0.1);
        assert!(curve.mean_db(1.2, 1.9) - curve.mean_db(0.2, 0.9) > 25.0);
        assert_eq!(server.request_count.load(Ordering::SeqCst), chunks, "the song was downloaded twice");
        assert!(player.tap().is_alive(), "measuring must not stop playback");

        // Once playback let go of the stream, the scout fetches its own copy; repeats are free.
        drop(player);
        assert!(taps.find("song").is_none());
        assert!(matches!(wait(&scout, "again").await, SongLoudnessStatus::Ready(_)));
        let requests = server.request_count.load(Ordering::SeqCst);
        assert!(requests > chunks);
        assert!(matches!(scout.poll("song"), SongLoudnessStatus::Ready(_)));
        assert_eq!(server.request_count.load(Ordering::SeqCst), requests);
    }
}
