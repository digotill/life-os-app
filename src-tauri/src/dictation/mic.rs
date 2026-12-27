//! The default mic through cpal (WASAPI shared). The stream is built ahead, stopped, and only started on key down:
//! nothing is captured while idle, and key down saves the ~55 ms the build takes (~110 ms the first time).
//! The callback gives the level to who asked for it, and mono samples to the thread that listens.
//!
//! Measured on the laptop's mic array: after start the device gives about 400 ms of exact zeros while it powers up,
//! every time, even 50 ms after the last use. Only a stream left running avoids that, which shows the mic-in-use icon.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Data, SampleFormat};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Shared with the callback: when the key went down, and how long after it the first sound came.
#[derive(Default)]
struct Live {
    since: Option<Instant>,
    heard: Option<Duration>,
}

/// The next mic's id.
static NEXT_ID: AtomicU32 = AtomicU32::new(0);

pub struct Mic {
    stream: cpal::Stream,
    pub rate: u32,
    /// Sent with its audio and its errors, so a replaced stream's late messages are told apart.
    pub id: u32,
    live: Arc<Mutex<Live>>,
    /// Held from start until the mic is dropped, which every stop, cancel and loss does.
    mark: Mutex<Option<Recording>>,
}

/// A named lock that exists while the mic records. The window is another process: it looks for the name, and keeps its click sounds quiet.
struct Recording(isize);
const RECORDING: &str = "Local\\LifeOSDesktop.Recording\0";

impl Recording {
    fn new(name: &str) -> Recording {
        let name: Vec<u16> = name.encode_utf16().collect();
        Recording(unsafe { windows_sys::Win32::System::Threading::CreateMutexW(std::ptr::null(), 0, name.as_ptr()) } as isize)
    }
}

impl Drop for Recording {
    fn drop(&mut self) {
        unsafe { windows_sys::Win32::Foundation::CloseHandle(self.0 as _) };
    }
}

/// True while a microphone of Life OS is on: a dictation, or a talk with Jarvis.
#[tauri::command]
pub fn dictation_recording() -> bool {
    crate::settings::lock_exists(RECORDING)
}

impl Mic {
    /// Starts capture for a key press at `at`.
    pub fn start(&self, at: Instant) -> Result<(), String> {
        *self.live.lock().unwrap() = Live { since: Some(at), heard: None };
        self.stream.play().map_err(|e| format!("microphone: {e}"))?;
        *self.mark.lock().unwrap() = Some(Recording::new(RECORDING));
        Ok(())
    }

    /// Time from key down to the first non-zero sample, once there was one.
    pub fn heard_after(&self) -> Option<Duration> {
        self.live.lock().unwrap().heard
    }
}

/// Mic level 0..1 from the RMS of a buffer, on a -50..-10 dB scale.
pub fn level(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let rms = (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt();
    ((20.0 * rms.max(1e-6).log10() + 50.0) / 40.0).clamp(0.0, 1.0)
}

/// Builds the default mic's stream, stopped. A lost or changed mic sends `Msg::MicLost` with its id.
pub fn open(tx: Sender<super::Msg>, loud: impl Fn(f32) + Send + 'static) -> Result<Mic, String> {
    let dev = cpal::default_host().default_input_device().ok_or("no microphone")?;
    let sup = dev.default_input_config().map_err(|e| format!("microphone: {e}"))?;
    let format = sup.sample_format();
    if !matches!(format, SampleFormat::F32 | SampleFormat::I16) {
        return Err(format!("microphone format {format} is not supported"));
    }
    let config = sup.config();
    let (ch, rate) = (config.channels as usize, config.sample_rate);
    let id = NEXT_ID.fetch_add(1, Relaxed);
    let mut last = Instant::now();
    let mut peak_buf: Vec<f32> = Vec::new();
    let live = Arc::new(Mutex::new(Live::default()));
    let shared = live.clone();
    let lost = tx.clone();
    let stream = dev
        .build_input_stream_raw(
            config,
            format,
            move |data: &Data, info: &cpal::InputCallbackInfo| {
                let mono: Vec<f32> = match format {
                    SampleFormat::F32 => data.as_slice::<f32>().map(|s| s.chunks(ch).map(|f| f.iter().sum::<f32>() / ch as f32).collect()),
                    SampleFormat::I16 => data
                        .as_slice::<i16>()
                        .map(|s| s.chunks(ch).map(|f| f.iter().map(|&x| x as f32 / 32768.0).sum::<f32>() / ch as f32).collect()),
                    _ => None,
                }
                .unwrap_or_default();
                if let Ok(mut l) = shared.lock() {
                    if let (Some(since), None, Some(i)) = (l.since, l.heard, mono.iter().position(|x| *x != 0.0)) {
                        // When this buffer's first sample was captured, from the stream's own clock.
                        let ts = info.timestamp();
                        let first = Instant::now().checked_sub(ts.callback.duration_since(ts.capture)).unwrap_or(since);
                        l.heard = Some((first + Duration::from_secs_f64(i as f64 / rate as f64)).saturating_duration_since(since));
                    }
                }
                // About 30 level updates a second.
                peak_buf.extend_from_slice(&mono);
                if last.elapsed().as_millis() >= 33 {
                    loud(level(&peak_buf));
                    peak_buf.clear();
                    last = Instant::now();
                }
                let _ = tx.send(super::Msg::Audio(id, mono));
            },
            move |e| {
                // An overrun is only a glitch, and WASAPI flags one on most starts.
                if e.kind() != cpal::ErrorKind::Xrun {
                    super::log(&format!("microphone: {e}"));
                    let _ = lost.send(super::Msg::MicLost(id));
                }
            },
            None,
        )
        .map_err(|e| format!("microphone: {e}"))?;
    Ok(Mic { stream, rate, id, live, mark: Mutex::new(None) })
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_recording_mark_goes_with_the_mic() {
        let name = format!("Local\\LifeOSDesktop.Test.Rec.{}\0", std::process::id());
        assert!(!crate::settings::lock_exists(&name));
        let mark = super::Recording::new(&name);
        assert!(crate::settings::lock_exists(&name));
        drop(mark);
        assert!(!crate::settings::lock_exists(&name));
    }

    #[test]
    fn level_scale() {
        assert_eq!(super::level(&[]), 0.0);
        assert_eq!(super::level(&[0.0; 100]), 0.0);
        assert!((super::level(&[0.1; 100]) - 0.75).abs() < 0.01); // -20 dB
        assert_eq!(super::level(&[1.0; 100]), 1.0);
    }

    /// Opens the real default mic: `cargo test first_sound -- --ignored --nocapture`.
    /// Prints how long after "key down" the first sound came, opening at key down and with the stream built ahead.
    #[test]
    #[ignore]
    fn first_sound_delay() {
        use std::time::{Duration, Instant};
        let wait = |m: &super::Mic| {
            let t = Instant::now();
            while m.heard_after().is_none() && t.elapsed() < Duration::from_secs(3) {
                std::thread::sleep(Duration::from_millis(5));
            }
            m.heard_after().map_or("none".into(), |d| format!("{} ms", d.as_millis()))
        };
        for _ in 0..3 {
            let (tx, _rx) = std::sync::mpsc::channel();
            let at = Instant::now();
            let m = super::open(tx, |_| {}).unwrap();
            m.start(at).unwrap();
            println!("opened at key down: first sound {}", wait(&m));
            drop(m);
            std::thread::sleep(Duration::from_millis(500));
        }
        for _ in 0..3 {
            let (tx, _rx) = std::sync::mpsc::channel();
            let m = super::open(tx, |_| {}).unwrap();
            std::thread::sleep(Duration::from_millis(500));
            m.start(Instant::now()).unwrap();
            println!("built ahead:        first sound {}", wait(&m));
        }
    }
}
