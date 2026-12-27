//! Sound for a clip: what the speakers play (WASAPI loopback) and, when he asks for it, the microphone.
//! Each goes to ffmpeg through a named pipe. Both are only read: no device and no volume is ever changed.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Data, SampleFormat};
use std::collections::VecDeque;
use std::io::Write;
use std::os::windows::io::FromRawHandle;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// One input ffmpeg reads: its raw format and the pipe it comes through.
pub struct Input {
    pub format: &'static str,
    pub rate: u32,
    pub channels: u16,
    pub pipe: String,
    mic: bool,
}

impl Input {
    /// Bytes of one frame: every channel once.
    fn block(&self) -> usize { self.channels.max(1) as usize * if self.format == "s16le" { 2 } else { 4 } }

    #[cfg(test)]
    pub fn test(pipe: &str) -> Input { Input { format: "f32le", rate: 48000, channels: 2, pipe: pipe.into(), mic: false } }
}

/// The device and its format. A Bluetooth microphone is passed over: opening it drops the headphones to call quality.
fn device(mic: bool) -> Option<(cpal::Device, cpal::SupportedStreamConfig)> {
    let host = cpal::default_host();
    if !mic {
        let d = host.default_output_device()?;
        let c = d.default_output_config().ok()?;
        return Some((d, c));
    }
    // Not cpal's `description()`: that one ends the whole app when the device goes away in that moment.
    let wired = |d: &cpal::Device| d.id().is_ok_and(|id| !crate::devices::bluetooth(id.id()));
    let d = host.default_input_device().filter(&wired).or_else(|| host.input_devices().ok()?.find(|d| wired(d)))?;
    let c = d.default_input_config().ok()?;
    Some((d, c))
}

/// Windows' name for the default device, empty for none. When it changes, the sound is opened again.
fn default_id(mic: bool) -> String {
    let host = cpal::default_host();
    let d = if mic { host.default_input_device() } else { host.default_output_device() };
    d.and_then(|d| d.id().ok()).map(|id| id.id().to_string()).unwrap_or_default()
}

/// What ffmpeg must be told about the speakers or the microphone. With no device now, one that comes later is brought to this.
/// A sound service that does not answer in 3 seconds counts as no device: the keys wait on this.
pub fn input(mic: bool, pipe: String) -> Input {
    let (tell, told) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let known = device(mic).and_then(|(_, c)| {
            let format = match c.sample_format() { SampleFormat::F32 => "f32le", SampleFormat::I16 => "s16le", SampleFormat::I32 => "s32le", _ => return None };
            Some((format, c.sample_rate(), c.channels()))
        });
        let _ = tell.send(known);
    });
    let (format, rate, channels) = told.recv_timeout(Duration::from_secs(3)).ok().flatten().unwrap_or(("f32le", 48000, 2));
    Input { format, rate, channels, pipe, mic }
}

/// Brings sound of a device that came later to the format ffmpeg was told, with straight lines between samples.
struct Fit {
    /// Where the next frame lies between two frames of the source, carried from block to block.
    at: f64,
    last: Vec<f32>,
}

impl Fit {
    fn new() -> Fit { Fit { at: 1.0, last: vec![] } }

    /// `data` holds frames of `from` = (format, rate, channels). Empty for a format it cannot read.
    fn fit(&mut self, data: &[u8], from: (SampleFormat, u32, u16), to: &Input) -> Vec<u8> {
        let samples: Vec<f32> = match from.0 {
            SampleFormat::F32 => data.as_chunks().0.iter().map(|b| f32::from_le_bytes(*b)).collect(),
            SampleFormat::I16 => data.as_chunks().0.iter().map(|b| i16::from_le_bytes(*b) as f32 / 32768.0).collect(),
            SampleFormat::I32 => data.as_chunks().0.iter().map(|b| i32::from_le_bytes(*b) as f32 / 2_147_483_648.0).collect(),
            _ => return vec![],
        };
        let mut frames = samples.chunks_exact(from.2.max(1) as usize);
        let mut out = vec![];
        let step = from.1 as f64 / to.rate.max(1) as f64;
        if self.last.is_empty() { self.last = frames.next().map(<[f32]>::to_vec).unwrap_or_default(); }
        for next in frames {
            while self.at <= 1.0 {
                for c in 0..to.channels as usize {
                    // One channel goes to both sides; a channel the source lacks stays silent.
                    let c = if from.2 == 1 && c < 2 { 0 } else { c };
                    let v = match (self.last.get(c), next.get(c)) { (Some(a), Some(b)) => a + (b - a) * self.at as f32, _ => 0.0 };
                    match to.format {
                        "s16le" => out.extend(((v * 32767.0) as i16).to_le_bytes()),
                        "s32le" => out.extend(((v as f64 * 2_147_483_647.0) as i32).to_le_bytes()),
                        _ => out.extend(v.to_le_bytes()),
                    }
                }
                self.at += step;
            }
            self.at -= 1.0;
            self.last.copy_from_slice(next);
        }
        out
    }
}

/// An open device that fills the queue, until it is dropped.
struct Ear {
    _stream: cpal::Stream,
    gone: Arc<AtomicBool>,
}

fn listen(input: &Input, queue: &Arc<Mutex<VecDeque<u8>>>) -> Option<Ear> {
    let (d, c) = device(input.mic)?;
    let (into, gone, format) = (queue.clone(), Arc::new(AtomicBool::new(false)), c.sample_format());
    let (from, to) = ((format, c.sample_rate(), c.channels()), Input { format: input.format, rate: input.rate, channels: input.channels, pipe: String::new(), mic: input.mic });
    let same = matches!((format, input.format), (SampleFormat::F32, "f32le") | (SampleFormat::I16, "s16le") | (SampleFormat::I32, "s32le")) && (from.1, from.2) == (to.rate, to.channels);
    let mut fit = Fit::new();
    let broken = gone.clone();
    let stream = d.build_input_stream_raw(c.config(), format, move |data: &Data, _| {
        let mut q = into.lock().unwrap_or_else(|e| e.into_inner());
        if same { q.extend(data.bytes()); } else { q.extend(fit.fit(data.bytes(), from, &to)); }
        // Never more than 2 s behind, if ffmpeg stops reading. Whole frames, or the sides would swap.
        let cap = 2 * to.rate as usize * to.block();
        if q.len() > cap { let n = (q.len() - cap).next_multiple_of(to.block()).min(q.len()); q.drain(..n); }
    }, move |e| if e.kind() != cpal::ErrorKind::Xrun { broken.store(true, Relaxed) }, None).ok()?; // an overrun is only a glitch
    stream.play().ok()?;
    Some(Ear { _stream: stream, gone })
}

/// The pipe's writing end. It waits in `serve` until ffmpeg opens the other end.
pub fn pipe(name: &str) -> Result<std::fs::File, String> {
    use windows_sys::Win32::{Foundation::INVALID_HANDLE_VALUE, Storage::FileSystem::{FILE_FLAG_FIRST_PIPE_INSTANCE, PIPE_ACCESS_OUTBOUND}, System::Pipes::*};
    let wide: Vec<u16> = name.encode_utf16().chain([0]).collect();
    // Only our own pipe under this name, and only for this computer.
    let h = unsafe { CreateNamedPipeW(wide.as_ptr(), PIPE_ACCESS_OUTBOUND | FILE_FLAG_FIRST_PIPE_INSTANCE, PIPE_TYPE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS, 1, 1 << 20, 0, 0, std::ptr::null()) };
    if h == INVALID_HANDLE_VALUE { return Err(format!("No sound pipe: {}", std::io::Error::last_os_error())); }
    Ok(unsafe { std::fs::File::from_raw_handle(h as _) })
}

/// Lets a `serve` that still waits for ffmpeg go: ffmpeg died before it opened the pipe.
pub fn release(name: &str) {
    let _ = std::fs::File::open(name);
}

/// Waits for ffmpeg, then writes the sound in step with the clock until `stop` or the pipe breaks.
/// Silence fills gaps: a loopback sends nothing while nothing plays, and ffmpeg must not wait for it.
/// Headphones that come or go while it runs are followed. `hush` closes the device, and silence goes on.
pub fn serve(input: &Input, mut pipe: std::fs::File, stop: Arc<AtomicBool>, hush: Arc<AtomicBool>) {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::{Foundation::{GetLastError, ERROR_PIPE_CONNECTED}, System::Pipes::ConnectNamedPipe};
    let connected = unsafe { ConnectNamedPipe(pipe.as_raw_handle() as _, std::ptr::null_mut()) != 0 || GetLastError() == ERROR_PIPE_CONNECTED };
    if !connected || stop.load(Relaxed) { return; }
    let block = input.block();
    let queue = Arc::new(Mutex::new(VecDeque::<u8>::new()));
    let mut ear: Option<Ear> = None;
    let mut looked: Option<Instant> = None;
    let mut default = String::new();
    let start = Instant::now();
    let mut written = 0u64;
    let rate = input.rate as u64;
    while !stop.load(Relaxed) {
        let quiet = hush.load(Relaxed);
        if quiet && ear.take().is_some() { queue.lock().unwrap_or_else(|e| e.into_inner()).clear(); }
        if !quiet && looked.is_none_or(|t| t.elapsed() > Duration::from_secs(1)) {
            looked = Some(Instant::now());
            let now = default_id(input.mic);
            if ear.as_ref().is_none_or(|e| e.gone.load(Relaxed)) || default != now {
                default = now;
                // The old device first: one program cannot always open two at once.
                drop(ear.take());
                ear = listen(input, &queue);
            }
        }
        std::thread::sleep(Duration::from_millis(40));
        let due = start.elapsed().as_micros() as u64 * rate / 1_000_000;
        let mut out = vec![];
        {
            let mut q = queue.lock().unwrap_or_else(|e| e.into_inner());
            let have = (q.len() / block) as u64;
            // Sound that runs ahead of the clock is left out, so it never drifts from the picture.
            let ahead = (written + have).saturating_sub(due + rate / 10);
            let skip = ahead.min(have) as usize * block;
            q.drain(..skip);
            let n = q.len() / block * block;
            out.extend(q.drain(..n));
        }
        written += (out.len() / block) as u64;
        if due.saturating_sub(written) > rate / 20 {
            let gap = (due - written).min(rate);
            out.resize(out.len() + gap as usize * block, 0);
            written += gap;
        }
        if pipe.write_all(&out).is_err() { return; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_device_is_brought_to_the_format_ffmpeg_was_told() {
        let to = Input::test(""); // f32, 48000, 2 channels
        // One channel at 24000: twice the frames, on both sides, over two blocks with no step between them.
        let ramp: Vec<u8> = (0..100i16).flat_map(|n| (n * 100).to_le_bytes()).collect();
        let mut fit = Fit::new();
        let mut out = fit.fit(&ramp[..80], (SampleFormat::I16, 24000, 1), &to);
        out.extend(fit.fit(&ramp[80..], (SampleFormat::I16, 24000, 1), &to));
        let v: Vec<f32> = out.as_chunks().0.iter().map(|b| f32::from_le_bytes(*b)).collect();
        assert!((v.len() as i32 / 2 - 198).abs() <= 2, "{}", v.len());
        assert!(v.chunks(2).all(|f| f[0] == f[1]));
        assert!(v.chunks(2).zip(v.chunks(2).skip(1)).all(|(a, b)| (b[0] - a[0] - 50.0 / 32768.0).abs() < 1e-4), "an even ramp");
        assert!(fit.fit(&ramp, (SampleFormat::U8, 24000, 1), &to).is_empty());
    }
}
