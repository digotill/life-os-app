//! The screen recorder: one ffmpeg child grabs the main screen (`ddagrab`), encodes on the graphics chip when it can,
//! and writes MPEG-TS to us. The last seconds stay in memory (`ring`); a recording also goes to a file.
//! The child sits in a job that ends it with this process, so no ffmpeg is ever left running.

use super::ring::Ring;
use super::sound::{self, Input};
use crate::convert::{tool, NO_WINDOW};
use std::collections::VecDeque;
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

const ABOVE_NORMAL: u32 = 0x0000_8000;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Quality {
    /// Height in pixels, 0 for the screen's own; never above the screen's.
    pub height: u32,
    pub fps: u32,
    /// How much of the usual bit rate, in per cent: 50, 100 or 200.
    pub rate: u32,
}
impl Quality {
    fn kbps(self, w: u32, h: u32, fps: u32) -> u32 { kbps(w, h, fps) * self.rate / 100 }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Encoder { Amf, MediaFoundation, X264 }

/// The main screen in real pixels, and its refresh rate.
fn screen() -> (u32, u32, u32) {
    use windows_sys::Win32::Graphics::Gdi::{EnumDisplaySettingsW, DEVMODEW, ENUM_CURRENT_SETTINGS};
    let mut m: DEVMODEW = unsafe { std::mem::zeroed() };
    m.dmSize = size_of::<DEVMODEW>() as u16;
    let ok = unsafe { EnumDisplaySettingsW(std::ptr::null(), ENUM_CURRENT_SETTINGS, &mut m) };
    if ok == 0 { (1920, 1080, 60) } else { (m.dmPelsWidth, m.dmPelsHeight, m.dmDisplayFrequency.max(30)) }
}

/// The clip's width, height and frame rate on a screen of `sw` x `sh` at `hz`. Never enlarged, both sides even.
pub fn size(q: Quality, sw: u32, sh: u32, hz: u32) -> (u32, u32, u32) {
    let h = if q.height == 0 || q.height >= sh { sh } else { q.height };
    let w = if h == sh { sw } else { (u64::from(sw) * u64::from(h) / u64::from(sh)) as u32 };
    (w & !1, h & !1, q.fps.min(hz).max(1))
}

/// The average bit rate: 8 Mbps at least, 0.1 bit a pixel for a big fast picture, 80 Mbps at most.
pub fn kbps(w: u32, h: u32, fps: u32) -> u32 {
    (u64::from(w) * u64::from(h) * u64::from(fps) / 10_000).clamp(8000, 80_000) as u32
}

/// The lowest H.264 level that fits. AMD's encoder picks too low a level above 1080p, so it is told.
fn level(w: u32, h: u32, fps: u32, peak: u32) -> Option<u32> {
    let blocks = w.div_ceil(16) * h.div_ceil(16);
    // Level, blocks a second, blocks a frame, kbps at High profile.
    [(40, 245_760, 8192, 25_000), (41, 245_760, 8192, 62_500), (42, 522_240, 8704, 62_500), (50, 589_824, 22_080, 168_750), (51, 983_040, 36_864, 300_000), (52, 2_073_600, 36_864, 300_000)]
        .into_iter().find(|&(_, per_s, per_frame, rate)| blocks * fps <= per_s && blocks <= per_frame && peak <= rate).map(|l| l.0)
}

/// The capture and its scaling, as one lavfi source.
fn source(e: Encoder, w: u32, h: u32, fps: u32) -> String {
    let grab = format!("ddagrab=output_idx=0:framerate={fps}");
    match e {
        Encoder::Amf => format!("{grab},vpp_amf=w={w}:h={h}:format=nv12:color_profile=1:out_color_range=1:out_primaries=1:out_trc=1"),
        _ => format!("{grab},hwdownload,format=bgra,scale=w={w}:h={h}:flags=bilinear:out_color_matrix=bt709:out_range=tv,format=nv12"),
    }
}

fn codec(e: Encoder, w: u32, h: u32, fps: u32, rate: u32) -> Vec<String> {
    let peak = rate * 3 / 2;
    let head = match e {
        Encoder::Amf => "-c:v h264_amf -usage transcoding -quality speed -rc vbr_peak",
        Encoder::MediaFoundation => "-c:v h264_mf -rate_control pc_vbr",
        Encoder::X264 => "-c:v libx264 -preset veryfast -tune zerolatency",
    };
    let mut a = format!("{head} -b:v {rate}k -maxrate {peak}k -bufsize {}k -g {}", rate * 2, fps * 2);
    if e == Encoder::Amf && let Some(l) = level(w, h, fps, peak) { a += &format!(" -level {l}"); }
    a.split(' ').map(String::from).collect()
}

/// Every argument of the recorder. The video is mapped first, so it is the stream's PID 0x100 (`ring` counts on it).
pub fn args(e: Encoder, q: Quality, screen: (u32, u32, u32), inputs: &[Input]) -> Vec<String> {
    let (w, h, fps) = size(q, screen.0, screen.1, screen.2);
    // "-xerror": when Windows takes the screen away (lock, a yes to an app, another screen mode) ffmpeg ends, and the engine
    // starts a new one. Without it the sound goes on alone and nobody notices that the picture is gone.
    let mut a: Vec<String> = ["-hide_banner", "-loglevel", "error", "-nostdin", "-xerror", "-y", "-f", "lavfi", "-i"].map(String::from).to_vec();
    a.push(source(e, w, h, fps));
    for i in inputs {
        a.extend(["-f".into(), i.format.into(), "-ar".into(), i.rate.to_string(), "-ac".into(), i.channels.to_string(), "-i".into(), i.pipe.clone()]);
    }
    let push = |a: &mut Vec<String>, s: &[&str]| a.extend(s.iter().map(|s| s.to_string()));
    match inputs.len() {
        0 => push(&mut a, &["-map", "0:v"]),
        1 => push(&mut a, &["-map", "0:v", "-map", "1:a"]),
        _ => push(&mut a, &["-filter_complex", "[1:a]aresample=48000[s];[2:a]aresample=48000,highpass=f=80[m];[s][m]amix=inputs=2:duration=first:dropout_transition=0:normalize=0,alimiter=limit=0.97:level=0[a]", "-map", "0:v", "-map", "[a]"]),
    }
    push(&mut a, &["-fps_mode", "cfr", "-r", &fps.to_string()]);
    a.extend(codec(e, w, h, fps, q.kbps(w, h, fps)));
    push(&mut a, &["-bsf:v", "h264_metadata=video_full_range_flag=0:colour_primaries=1:transfer_characteristics=1:matrix_coefficients=1"]);
    if !inputs.is_empty() { push(&mut a, &["-c:a", "aac", "-b:a", "160k", "-ar", "48000", "-ac", "2"]); }
    // Room for packets while the muxer waits on the live sound: with the default the capture stalls and frames repeat.
    push(&mut a, &["-thread_queue_size", "512", "-f", "mpegts", "-flush_packets", "1", "pipe:1"]);
    a
}

/// Puts the child in a job that Windows ends when this process ends, however it ends.
fn contain(child: &Child) {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::System::JobObjects::*;
    static JOB: OnceLock<usize> = OnceLock::new();
    let job = *JOB.get_or_init(|| unsafe {
        let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        SetInformationJobObject(job, JobObjectExtendedLimitInformation, &info as *const _ as *const _, size_of_val(&info) as u32);
        job as usize
    });
    unsafe { AssignProcessToJobObject(job as _, child.as_raw_handle() as _) };
}

fn ffmpeg() -> Result<PathBuf, String> {
    tool("ffmpeg").ok_or_else(|| "ffmpeg is not installed, so the screen cannot be recorded".into())
}

/// Waits for a child up to `limit`, then ends it. True when it ended well by itself.
fn wait(child: &mut Child, limit: Duration) -> bool {
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(s)) => return s.success(),
            Ok(None) if start.elapsed() < limit => std::thread::sleep(Duration::from_millis(50)),
            _ => { let _ = child.kill(); let _ = child.wait(); return false; }
        }
    }
}

/// The first encoder that makes one frame of the real capture on this machine. Kept once found; a failure is
/// not kept, as the screen may only be locked.
pub fn encoder() -> Result<Encoder, String> {
    static FOUND: Mutex<Option<Encoder>> = Mutex::new(None);
    let mut found = FOUND.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(e) = *found { return Ok(e); }
    let exe = ffmpeg()?;
    for e in [Encoder::Amf, Encoder::MediaFoundation, Encoder::X264] {
        let child = Command::new(&exe).args(["-hide_banner", "-loglevel", "error", "-nostdin", "-f", "lavfi", "-i", &source(e, 1280, 720, 30), "-frames:v", "1"])
            .args(codec(e, 1280, 720, 30, 8000)).args(["-f", "null", "-"]).creation_flags(NO_WINDOW).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
        let Ok(mut child) = child else { continue };
        contain(&child);
        if wait(&mut child, Duration::from_secs(20)) { *found = Some(e); return Ok(e); }
    }
    Err("The screen cannot be recorded right now".into())
}

struct Recording {
    file: File,
    path: PathBuf,
    error: Option<String>,
}

struct Shared {
    ring: Mutex<Ring>,
    rec: Mutex<Option<Recording>>,
    /// Bytes read so far (wraps), only to know that the picture still arrives.
    read: AtomicU32,
}

/// Ten seconds of looks, two a second. Counted in looks and not in time, as a sleeping computer takes none.
const STILL: u32 = 20;

/// Hears whether bytes still come.
#[derive(Default)]
struct Pulse { read: u32, still: u32 }

impl Pulse {
    /// True once nothing came for `STILL` looks after something did.
    fn stopped(&mut self, read: u32) -> bool {
        self.still = if read == self.read { self.still + 1 } else { 0 };
        self.read = read;
        read > 0 && self.still >= STILL
    }
}

pub struct Session {
    child: Child,
    pulse: Pulse,
    shared: Arc<Shared>,
    stop: Arc<AtomicBool>,
    threads: Vec<JoinHandle<()>>,
    pipes: Vec<String>,
    errors: Arc<Mutex<VecDeque<String>>>,
    pub started: Instant,
    pub quality: Quality,
    pub seconds: u32,
    /// The screen it records: a change needs a new session.
    screen: (u32, u32, u32),
}

/// What the buffer holds at these settings, with room for peaks and the stream's own overhead.
fn ring_bytes(kbps: u32, seconds: u32) -> usize {
    ((u64::from(kbps) + 160) * 125 * u64::from(seconds + 10) * 5 / 4) as usize
}

/// MB of a file of so many seconds.
fn weight_on(screen: (u32, u32, u32), q: Quality, seconds: u32) -> u64 {
    let (w, h, fps) = size(q, screen.0, screen.1, screen.2);
    ((u64::from(q.kbps(w, h, fps)) + 160) * 125 * u64::from(seconds)) >> 20
}
pub fn weight(q: Quality, seconds: u32) -> u64 { weight_on(screen(), q, seconds) }

/// MB of memory while clips are ready, and MB more while one is saved, in tens. ffmpeg itself took about 200 at 1080p.
fn cost_on(screen: (u32, u32, u32), q: Quality, seconds: u32) -> [u64; 2] {
    let (w, h, fps) = size(q, screen.0, screen.1, screen.2);
    let rate = q.kbps(w, h, fps);
    let tens = |bytes: u64| ((bytes >> 20) + 5) / 10 * 10;
    [200 + tens(ring_bytes(rate, seconds) as u64), tens((u64::from(rate) + 160) * 125 * u64::from(seconds))]
}
pub fn cost(q: Quality, seconds: u32) -> [u64; 2] { cost_on(screen(), q, seconds) }

fn other_screen(q: Quality, was: (u32, u32, u32), is: (u32, u32, u32)) -> bool {
    (was.0, was.1) != (is.0, is.1) || size(q, was.0, was.1, was.2) != size(q, is.0, is.1, is.2)
}

impl Session {
    pub fn start(quality: Quality, mic: bool, seconds: u32) -> Result<Session, String> {
        static RUN: AtomicU32 = AtomicU32::new(0);
        let (exe, enc, screen) = (ffmpeg()?, encoder()?, screen());
        let name = format!(r"\\.\pipe\lifeos-rec-{}-{}", std::process::id(), RUN.fetch_add(1, Relaxed));
        let (w, h, fps) = size(quality, screen.0, screen.1, screen.2);
        let ring = Ring::new(ring_bytes(quality.kbps(w, h, fps), seconds)).ok_or("Not enough memory for a clip this long. Pick a shorter one or a smaller picture")?;
        let inputs: Vec<Input> = [false, true].into_iter().filter(|&m| !m || mic).map(|m| sound::input(m, format!("{name}-{}", u8::from(m)))).collect();
        let pipes = inputs.iter().map(|i| sound::pipe(&i.pipe)).collect::<Result<Vec<_>, _>>()?;
        let mut child = Command::new(exe).args(args(enc, quality, screen, &inputs)).creation_flags(NO_WINDOW | ABOVE_NORMAL)
            .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| format!("ffmpeg did not start: {e}"))?;
        contain(&child);
        let shared = Arc::new(Shared { ring: Mutex::new(ring), rec: Mutex::new(None), read: AtomicU32::new(0) });
        let stop = Arc::new(AtomicBool::new(false));
        let errors = Arc::new(Mutex::new(VecDeque::new()));
        let mut threads = vec![];
        let names: Vec<String> = inputs.iter().map(|i| i.pipe.clone()).collect();
        for (input, pipe) in inputs.into_iter().zip(pipes) {
            let stop = stop.clone();
            threads.push(std::thread::spawn(move || sound::serve(&input, pipe, stop)));
        }
        let (mut out, into) = (child.stdout.take().ok_or("No picture from ffmpeg")?, shared.clone());
        threads.push(std::thread::spawn(move || {
            let mut buf = vec![0u8; 1 << 16];
            while let Ok(n) = out.read(&mut buf) {
                if n == 0 { break; }
                // One lock order, ring then recording, so a new recording misses no byte.
                let mut ring = into.ring.lock().unwrap_or_else(|e| e.into_inner());
                ring.push(&buf[..n], Instant::now());
                if let Some(r) = into.rec.lock().unwrap_or_else(|e| e.into_inner()).as_mut() && r.error.is_none() {
                    r.error = r.file.write_all(&buf[..n]).err().map(|e| e.to_string());
                }
                into.read.fetch_add(n as u32, Relaxed);
            }
        }));
        if let Some(err) = child.stderr.take() {
            let into = errors.clone();
            threads.push(std::thread::spawn(move || {
                for line in BufReader::new(err).lines().map_while(Result::ok) {
                    let mut q = into.lock().unwrap_or_else(|e| e.into_inner());
                    q.push_back(line);
                    if q.len() > 4 { q.pop_front(); }
                }
            }));
        }
        Ok(Session { child, pulse: Pulse::default(), shared, stop, threads, pipes: names, errors, started: Instant::now(), quality, seconds, screen })
    }

    /// False once ffmpeg has ended.
    pub fn alive(&mut self) -> bool { matches!(self.child.try_wait(), Ok(None)) }

    /// True when ffmpeg runs and has stopped giving a picture. Asked at every look of the engine.
    pub fn stuck(&mut self) -> bool { self.pulse.stopped(self.shared.read.load(Relaxed)) }

    /// True when the main screen is not the one this session started with. Another refresh rate counts only when it changes the video.
    pub fn stale(&self) -> bool { other_screen(self.quality, self.screen, screen()) }

    pub fn has_picture(&self) -> bool { self.shared.read.load(Relaxed) > 0 }

    /// ffmpeg's last lines: the first of them usually names the cause.
    pub fn last_error(&self) -> String {
        self.errors.lock().unwrap_or_else(|e| e.into_inner()).iter().map(String::as_str).collect::<Vec<_>>().join(" | ")
    }

    /// CPU time used so far, and the memory of the ffmpeg child and of the seconds kept here.
    pub fn usage(&self) -> Option<(Duration, u64)> {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::{Foundation::FILETIME, System::ProcessStatus::*, System::Threading::GetProcessTimes};
        let h = self.child.as_raw_handle() as _;
        let zero = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
        let (mut a, mut b, mut kernel, mut user) = (zero, zero, zero, zero);
        let mut memory: PROCESS_MEMORY_COUNTERS = unsafe { std::mem::zeroed() };
        unsafe {
            if GetProcessTimes(h, &mut a, &mut b, &mut kernel, &mut user) == 0 { return None; }
            if K32GetProcessMemoryInfo(h, &mut memory, size_of::<PROCESS_MEMORY_COUNTERS>() as u32) == 0 { return None; }
        }
        let t = |f: FILETIME| (u64::from(f.dwHighDateTime) << 32 | u64::from(f.dwLowDateTime)) * 100;
        Some((Duration::from_nanos(t(kernel) + t(user)), memory.WorkingSetSize as u64 + self.shared.ring.lock().unwrap_or_else(|e| e.into_inner()).held()))
    }

    /// The last `seconds`, as MPEG-TS.
    pub fn clip(&self, seconds: u32) -> Result<Vec<u8>, String> {
        self.shared.ring.lock().unwrap_or_else(|e| e.into_inner()).last(seconds, Instant::now()).ok_or_else(|| "Nothing to save yet, or too little memory for it. Try again in a few seconds".into())
    }

    /// Starts writing to `path`: from the last keyframe held, or from the very start of a new session.
    pub fn record(&self, path: &Path) -> Result<(), String> {
        let ring = self.shared.ring.lock().unwrap_or_else(|e| e.into_inner());
        let mut file = File::options().write(true).create_new(true).open(path).map_err(|e| format!("Cannot record: {e}"))?;
        // The last packet may have come by half: its other half is the first thing the recording gets.
        if let Some(head) = ring.last(0, Instant::now()) { file.write_all(&head).and_then(|()| file.write_all(ring.half())).map_err(|e| format!("Cannot record: {e}"))?; }
        *self.shared.rec.lock().unwrap_or_else(|e| e.into_inner()) = Some(Recording { file, path: path.into(), error: None });
        Ok(())
    }

    /// Why the recording file stopped taking data, when it did.
    pub fn record_error(&self) -> Option<String> {
        self.shared.rec.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|r| r.error.clone())
    }

    /// Ends the recording and gives its file.
    pub fn record_stop(&self) -> Option<PathBuf> {
        self.shared.rec.lock().unwrap_or_else(|e| e.into_inner()).take().map(|r| r.path)
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.stop.store(true, Relaxed);
        let _ = self.child.kill();
        let _ = self.child.wait();
        for p in &self.pipes { sound::release(p); }
        // A sound service that hangs must not hold up the keys: its thread is left behind.
        let limit = Instant::now() + Duration::from_secs(2);
        for t in self.threads.drain(..) {
            while !t.is_finished() && Instant::now() < limit { std::thread::sleep(Duration::from_millis(5)); }
            if t.is_finished() { let _ = t.join(); }
        }
    }
}

/// How long a file of `bytes` may take to copy: 5 minutes, and a second more for each 20 MB. A slow disk writes it twice.
fn copy_time(bytes: u64) -> Duration { Duration::from_secs(300 + bytes / 20_000_000) }

/// MPEG-TS (from memory or from a recording's file) into an mp4, with no new encode.
pub fn remux(from: Result<&[u8], &Path>, to: &Path) -> Result<(), String> {
    let mut c = Command::new(ffmpeg()?);
    let limit = copy_time(match from { Ok(b) => b.len() as u64, Err(p) => p.metadata().map_or(0, |m| m.len()) });
    c.args(["-hide_banner", "-loglevel", "error", "-y", "-f", "mpegts", "-i"]);
    match from { Ok(_) => c.arg("pipe:0"), Err(path) => c.arg(path) };
    // Under another name until it is whole: Quit in the middle leaves a file that `recover` knows as broken.
    let part = to.with_extension("part");
    c.args(["-map", "0", "-c", "copy", "-movflags", "+faststart", "-f", "mp4"]).arg(&part).creation_flags(NO_WINDOW).stdout(Stdio::null()).stderr(Stdio::piped());
    c.stdin(if from.is_ok() { Stdio::piped() } else { Stdio::null() });
    let mut child = c.spawn().map_err(|e| format!("ffmpeg did not start: {e}"))?;
    contain(&child);
    let (into, err) = (child.stdin.take(), child.stderr.take());
    // Both pipes on threads of their own: the time limit then also ends an ffmpeg that stops reading.
    let (ok, said) = std::thread::scope(|s| {
        if let (Ok(bytes), Some(mut into)) = (from, into) { s.spawn(move || { let _ = into.write_all(bytes); }); }
        let said = s.spawn(move || { let mut t = String::new(); if let Some(mut e) = err { let _ = e.read_to_string(&mut t); } t });
        (wait(&mut child, limit), said.join().unwrap_or_default())
    });
    if ok && std::fs::rename(&part, to).is_ok() { return Ok(()); }
    let _ = std::fs::remove_file(&part); // our own half-written temp file
    Err(format!("The video could not be written. {}", said.lines().last().unwrap_or_default()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_rates_and_levels() {
        let q = |height, fps| Quality { height, fps, rate: 100 };
        assert_eq!(size(q(1080, 30), 2880, 1800, 120), (1728, 1080, 30));
        assert_eq!(size(q(0, 60), 2560, 1440, 240), (2560, 1440, 60));
        assert_eq!(size(q(1440, 60), 1920, 1080, 60), (1920, 1080, 60));
        assert_eq!(kbps(1728, 1080, 30), 8000);
        assert_eq!(kbps(2880, 1800, 60), 31104);
        assert_eq!(cost_on((2880, 1800, 120), q(1080, 30), 30), [250, 30]);
        assert_eq!(cost_on((2880, 1800, 120), q(0, 60), 120), [810, 450]);
        // Twice the bit rate is twice the file, near enough.
        let of = |rate| weight_on((2880, 1800, 120), Quality { rate, ..q(1080, 30) }, 60);
        assert_eq!((of(50), of(100), of(200)), (29, 58, 115));
        assert_eq!(level(1728, 1080, 30, 12_000), Some(40));
        assert_eq!(level(2880, 1800, 60, 46_000), Some(52));
    }

    #[test]
    fn a_recorder_that_hangs_is_noticed_after_ten_seconds_of_looks() {
        let mut p = Pulse::default();
        assert!((0..100).all(|_| !p.stopped(0)), "no picture yet: the engine has its own limit for that");
        assert!((1..100).all(|n| !p.stopped(n)));
        assert_eq!((0..STILL).position(|_| p.stopped(99)), Some(STILL as usize - 1));
        assert!(!p.stopped(100));
    }

    /// With a made-up picture, not the screen. Skipped where ffmpeg is missing.
    #[test]
    fn a_video_gets_its_name_only_when_it_is_whole() {
        let Ok(exe) = ffmpeg() else { return };
        let d = std::env::temp_dir().join(format!("lifeos-remux-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let (raw, bad) = (d.join("a.ts"), d.join("bad.ts"));
        let made = Command::new(exe).args(["-hide_banner", "-loglevel", "error", "-nostdin", "-f", "lavfi", "-i", "testsrc=size=160x90:rate=10:duration=1", "-c:v", "libx264", "-f", "mpegts"]).arg(&raw).creation_flags(NO_WINDOW).status();
        assert!(made.is_ok_and(|s| s.success()));
        std::fs::write(&bad, [7u8; 4000]).unwrap();
        let bytes = std::fs::read(&raw).unwrap();
        assert_eq!(remux(Err(&raw), &d.join("file.mp4")), Ok(()));
        assert_eq!(remux(Ok(&bytes), &d.join("memory.mp4")), Ok(()));
        assert!(remux(Err(&bad), &d.join("broken.mp4")).is_err());
        let mut names: Vec<String> = std::fs::read_dir(&d).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        names.sort();
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(names, ["a.ts", "bad.ts", "file.mp4", "memory.mp4"]);
    }

    #[test]
    fn a_big_recording_gets_more_time() {
        assert_eq!(copy_time(0).as_secs(), 300);
        assert_eq!(copy_time(60_000_000_000).as_secs(), 3300);
    }

    #[test]
    fn the_video_is_mapped_first_and_sound_only_when_there_is_some() {
        let input = |pipe: &str| Input::test(pipe);
        let q = Quality { height: 720, fps: 30, rate: 100 };
        let none = args(Encoder::Amf, q, (1920, 1080, 60), &[]).join(" ");
        assert!(none.contains(" -xerror "), "a lost picture ends the recorder");
        assert!(!other_screen(q, (2880, 1800, 120), (2880, 1800, 60)) && other_screen(q, (2880, 1800, 120), (1920, 1200, 120)));
        assert!(none.contains("-map 0:v") && !none.contains("-c:a") && none.contains("vpp_amf=w=1280:h=720"), "{none}");
        let two = args(Encoder::X264, q, (1920, 1080, 60), &[input("a"), input("b")]).join(" ");
        assert!(two.contains("amix=inputs=2") && two.contains("libx264") && two.ends_with("pipe:1"), "{two}");
    }
}
