//! Push to talk: the default microphone, down-mixed to mono and resampled to
//! the 24 kHz PCM16 the brain takes, in small chunks (~40 ms) with tail flush
//! on stop and explicit stream-error reporting.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

pub const RATE: u32 = 24_000;

/// Diagnostics for one recording session, shared with the agent worker so
/// stream errors or dead microphones are never disguised as `audio_empty`.
#[derive(Default)]
pub struct CaptureStatus {
    device: Mutex<Option<String>>,
    error: Mutex<Option<String>>,
    callbacks: AtomicU64,
    bytes_sent: AtomicU64,
}

impl CaptureStatus {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn set_device(&self, name: impl Into<String>) {
        if let Ok(mut d) = self.device.lock() {
            *d = Some(name.into());
        }
    }

    pub fn device(&self) -> Option<String> {
        self.device.lock().ok().and_then(|d| d.clone())
    }

    pub fn set_error(&self, err: impl Into<String>) {
        if let Ok(mut e) = self.error.lock()
            && e.is_none()
        {
            *e = Some(err.into());
        }
    }

    pub fn error(&self) -> Option<String> {
        self.error.lock().ok().and_then(|e| e.clone())
    }

    pub fn note_callback(&self) {
        self.callbacks.fetch_add(1, Ordering::Relaxed);
    }

    pub fn note_bytes(&self, n: usize) {
        self.bytes_sent.fetch_add(n as u64, Ordering::Relaxed);
    }

    pub fn callbacks(&self) -> u64 {
        self.callbacks.load(Ordering::Relaxed)
    }

    pub fn bytes_sent(&self) -> u64 {
        self.bytes_sent.load(Ordering::Relaxed)
    }
}

/// Linear-interpolating resampler from any rate to 24 kHz, mono in, kept
/// across chunks so there are no seams.
pub struct Resampler {
    from: u32,
    /// Position of the next output sample, in input samples, relative to
    /// the first sample of `pending`.
    pos: f64,
    pending: Vec<f32>,
}

impl Resampler {
    pub fn new(from: u32) -> Self {
        Resampler {
            from: from.max(1),
            pos: 0.0,
            pending: Vec::new(),
        }
    }

    pub fn push(&mut self, mono: &[f32]) -> Vec<i16> {
        self.pending.extend_from_slice(mono);
        let step = self.from as f64 / RATE as f64;
        let mut out = Vec::new();
        while self.pos + 1.0 < self.pending.len() as f64 {
            let i = self.pos.floor() as usize;
            let frac = (self.pos - i as f64) as f32;
            let s = self.pending[i] * (1.0 - frac) + self.pending[i + 1] * frac;
            out.push(f32_to_i16(s));
            self.pos += step;
        }
        let used = (self.pos.floor() as usize).min(self.pending.len());
        self.pending.drain(..used);
        self.pos -= used as f64;
        out
    }

    /// Emit any final buffered sample when recording stops so very short holds
    /// are never dropped to zero bytes.
    pub fn flush(&mut self) -> Vec<i16> {
        let mut out = Vec::new();
        let i = self.pos.floor() as usize;
        if let Some(&s) = self.pending.get(i) {
            out.push(f32_to_i16(s));
        }
        self.pending.clear();
        self.pos = 0.0;
        out
    }
}

fn f32_to_i16(s: f32) -> i16 {
    (s.clamp(-1.0, 1.0) * i16::MAX as f32).round() as i16
}

pub fn to_bytes(samples: &[i16]) -> Vec<u8> {
    samples.iter().flat_map(|s| s.to_le_bytes()).collect()
}

/// Average the channels of interleaved frames.
pub fn downmix(data: &[f32], channels: usize) -> Vec<f32> {
    let channels = channels.max(1);
    data.chunks(channels)
        .map(|f| f.iter().sum::<f32>() / f.len() as f32)
        .collect()
}

/// A recording in progress. Dropping it (or `stop`) closes the microphone and
/// flushes any remaining buffered samples before closing the channel.
pub struct Recorder {
    stop: Arc<AtomicBool>,
    status: Arc<CaptureStatus>,
    thread: Option<JoinHandle<()>>,
}

impl Recorder {
    /// Open the default microphone; PCM16 bytes go to `out` until stopped.
    /// Returns once the stream runs, or the reason it could not open.
    pub fn start(out: Sender<Vec<u8>>) -> Result<Recorder, String> {
        let stop = Arc::new(AtomicBool::new(false));
        let status = CaptureStatus::new();
        let (ready_tx, ready_rx) = channel::<Result<(), String>>();
        let flag = stop.clone();
        let status_bg = status.clone();
        // cpal streams are not Send on every OS: the stream lives on its own thread.
        let thread = std::thread::Builder::new()
            .name("freefall-mic".into())
            .spawn(move || {
                let (stream, state, out_flush) = match open(out, status_bg.clone()) {
                    Ok(opened) => {
                        let _ = ready_tx.send(Ok(()));
                        opened
                    }
                    Err(e) => {
                        let _ = ready_tx.send(Err(e));
                        return;
                    }
                };
                while !flag.load(Ordering::Relaxed) {
                    std::thread::sleep(Duration::from_millis(15));
                }
                // Drop the stream first so cpal joins its callback thread and
                // stops writing to `state`, then flush any trailing samples.
                drop(stream);
                if let Ok(mut st) = state.lock() {
                    let (rs, buf) = &mut *st;
                    buf.extend(rs.flush());
                    if !buf.is_empty() {
                        let bytes = to_bytes(buf);
                        status_bg.note_bytes(bytes.len());
                        let _ = out_flush.send(bytes);
                        buf.clear();
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        match ready_rx.recv_timeout(Duration::from_secs(5)) {
            Ok(Ok(())) => Ok(Recorder {
                stop,
                status,
                thread: Some(thread),
            }),
            Ok(Err(e)) => Err(e),
            Err(_) => {
                stop.store(true, Ordering::Relaxed);
                Err("麦克风没有响应".into())
            }
        }
    }

    pub fn status(&self) -> Arc<CaptureStatus> {
        self.status.clone()
    }

    pub fn stop(mut self) {
        self.finish();
    }

    fn finish(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

impl Drop for Recorder {
    fn drop(&mut self) {
        self.finish();
    }
}

type StreamState = Arc<Mutex<(Resampler, Vec<i16>)>>;

fn open(
    out: Sender<Vec<u8>>,
    status: Arc<CaptureStatus>,
) -> Result<(cpal::Stream, StreamState, Sender<Vec<u8>>), String> {
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    let host = cpal::default_host();
    let device = host
        .default_input_device()
        .or_else(|| host.input_devices().ok().and_then(|mut ds| ds.next()))
        .ok_or("没有找到麦克风（Windows 设置 > 隐私和安全性 > 麦克风 里允许桌面应用使用）")?;
    if let Ok(name) = device.name()
        && !name.trim().is_empty()
    {
        status.set_device(name);
    }
    let config = device.default_input_config().map_err(|e| format!("麦克风: {e}"))?;
    let channels = config.channels() as usize;
    let rate = config.sample_rate().0;
    let format = config.sample_format();
    let stream_config: cpal::StreamConfig = config.into();
    let state: StreamState = Arc::new(Mutex::new((Resampler::new(rate), Vec::<i16>::new())));
    let state_cb = state.clone();
    let out_cb = out.clone();
    let status_cb = status.clone();
    // ~40 ms per chunk so short utterances start flowing immediately; any
    // remainder under CHUNK is flushed when the stream stops.
    const CHUNK: usize = (RATE / 25) as usize;
    let feed = move |mono: Vec<f32>| {
        status_cb.note_callback();
        let Ok(mut st) = state_cb.lock() else { return };
        let (rs, buf) = &mut *st;
        let samples = rs.push(&mono);
        buf.extend(samples);
        while buf.len() >= CHUNK {
            let chunk: Vec<i16> = buf.drain(..CHUNK).collect();
            let bytes = to_bytes(&chunk);
            status_cb.note_bytes(bytes.len());
            let _ = out_cb.send(bytes);
        }
    };
    let err = move |e: cpal::StreamError| {
        let msg = e.to_string();
        eprintln!("microphone: {msg}");
        status.set_error(msg);
    };
    let stream = match format {
        cpal::SampleFormat::F32 => device.build_input_stream(
            &stream_config,
            move |d: &[f32], _: &_| feed(downmix(d, channels)),
            err,
            None,
        ),
        cpal::SampleFormat::I16 => device.build_input_stream(
            &stream_config,
            move |d: &[i16], _: &_| {
                let f: Vec<f32> = d.iter().map(|s| *s as f32 / 32768.0).collect();
                feed(downmix(&f, channels))
            },
            err,
            None,
        ),
        cpal::SampleFormat::U16 => device.build_input_stream(
            &stream_config,
            move |d: &[u16], _: &_| {
                let f: Vec<f32> = d.iter().map(|s| (*s as f32 - 32768.0) / 32768.0).collect();
                feed(downmix(&f, channels))
            },
            err,
            None,
        ),
        cpal::SampleFormat::I32 => device.build_input_stream(
            &stream_config,
            move |d: &[i32], _: &_| {
                let f: Vec<f32> = d.iter().map(|s| (*s as f64 / 2_147_483_648.0) as f32).collect();
                feed(downmix(&f, channels))
            },
            err,
            None,
        ),
        cpal::SampleFormat::I8 => device.build_input_stream(
            &stream_config,
            move |d: &[i8], _: &_| {
                let f: Vec<f32> = d.iter().map(|s| *s as f32 / 128.0).collect();
                feed(downmix(&f, channels))
            },
            err,
            None,
        ),
        cpal::SampleFormat::U8 => device.build_input_stream(
            &stream_config,
            move |d: &[u8], _: &_| {
                let f: Vec<f32> = d.iter().map(|s| (*s as f32 - 128.0) / 128.0).collect();
                feed(downmix(&f, channels))
            },
            err,
            None,
        ),
        other => return Err(format!("麦克风格式 {other:?} 暂不支持")),
    }
    .map_err(|e| format!("打开麦克风失败: {e}"))?;
    stream.play().map_err(|e| format!("打开麦克风失败: {e}"))?;
    Ok((stream, state, out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resamples_48k_to_24k_without_seams() {
        let tone: Vec<f32> = (0..4800).map(|i| ((i as f32) * 0.01).sin() * 0.5).collect();
        let mut whole = Resampler::new(48_000);
        let all = whole.push(&tone);
        let mut parts = Resampler::new(48_000);
        let mut split = Vec::new();
        for c in tone.chunks(333) {
            split.extend(parts.push(c));
        }
        assert_eq!(all, split, "chunking changes nothing");
        assert!((all.len() as i64 - 2400).abs() <= 1, "{}", all.len());
    }

    #[test]
    fn upsamples_16k_and_downmixes() {
        let mut r = Resampler::new(16_000);
        let out = r.push(&vec![0.25; 1600]);
        assert!((out.len() as i64 - 2400).abs() <= 2, "{}", out.len());
        assert!(out.iter().all(|s| (*s - 8192).abs() <= 1));
        assert_eq!(downmix(&[1.0, 0.0, 0.5, 0.5], 2), vec![0.5, 0.5]);
        assert_eq!(to_bytes(&[1, -1]), vec![1, 0, 255, 255]);
    }

    #[test]
    fn flush_emits_trailing_sample_and_status_keeps_first_error() {
        let mut r = Resampler::new(48_000);
        assert!(r.push(&[0.5]).is_empty());
        assert_eq!(r.flush(), vec![16384]);
        assert!(r.flush().is_empty());

        let st = CaptureStatus::new();
        st.set_device("Rear Mic");
        st.set_error("device invalidated");
        st.set_error("second error ignored");
        st.note_callback();
        st.note_bytes(960);
        assert_eq!(st.device().as_deref(), Some("Rear Mic"));
        assert_eq!(st.error().as_deref(), Some("device invalidated"));
        assert_eq!(st.callbacks(), 1);
        assert_eq!(st.bytes_sent(), 960);
    }
}
