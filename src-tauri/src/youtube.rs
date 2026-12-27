//! Downloads a YouTube video into `02_Files\Media\YouTube` with yt-dlp (1080p at most, H.264 + AAC in an MP4), one at a time, in the background.
//! The download runs in a temp folder first, so a cancel or a crash leaves no half file in the library.
//! The MP4 index (moov) goes at the front (`+faststart`), so the player starts and seeks without stopping to read the file's end.

use crate::channels::logic::{self, Link};
use crate::channels::{clean::NO_ROOM, work};
use crate::convert;
use crate::library::{mtime, text};
use serde::Serialize;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, Instant};
use std::{fs, thread};

type R<T> = Result<T, String>;
const NO_WINDOW: u32 = 0x0800_0000;
/// What `fetch` gives when `go_on` said no.
pub(crate) const STOPPED: &str = "Stopped";
pub(crate) const OLD: &str = "yt-dlp is too old for YouTube. Update it in PC, Apps.";
pub(crate) const MISSING: &str = "yt-dlp is not installed on this machine. Install it with: winget install yt-dlp.yt-dlp";

#[derive(Debug, PartialEq, Clone, Default)]
pub struct Prog { pub pct: f32, pub speed: String, pub eta: String }

/// `[download]  45.3% of ~ 150.00MiB at    2.50MiB/s ETA 00:35 (frag 1/3)` gives 45.3, `2.50MiB/s` and `00:35`.
pub fn progress(line: &str) -> Option<Prog> {
    let t: Vec<&str> = line.strip_prefix("[download]")?.split_whitespace().collect();
    let pct: f32 = t.first()?.strip_suffix('%')?.parse().ok()?;
    let after = |k: &str| t.iter().position(|x| *x == k).and_then(|i| t.get(i + 1)).filter(|v| !v.starts_with("Unknown")).map(|v| v.to_string()).unwrap_or_default();
    Some(Prog { pct, speed: after("at"), eta: after("ETA") })
}

/// How many streams yt-dlp will download, from `[info] x: Downloading 1 format(s): 299+140` (video and audio are two).
pub fn streams(line: &str) -> Option<usize> {
    line.contains("format(s):").then(|| line.rsplit(':').next().map_or(1, |f| f.trim().split('+').count().max(1)))
}

/// The share of the whole download done, when `idx` of `total` streams is at `pct`.
pub fn overall(pct: f32, idx: usize, total: usize) -> f32 { ((idx.saturating_sub(1) as f32 + pct / 100.0) / total.max(1) as f32 * 100.0).min(100.0) }

/// The name of the video in a `[download] Destination: ...\Title.f137.mp4` line.
pub fn title_of(line: &str) -> Option<String> {
    let p = line.strip_prefix("[download] Destination:")?.trim();
    let s = Path::new(p).file_stem()?.to_string_lossy().into_owned();
    // an intermediate stream is `Title.f137`
    Some(match s.rsplit_once(".f") { Some((a, n)) if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) => a.to_string(), _ => s })
}

/// What a call to YouTube failed on, and so what helps.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Fault {
    /// No internet, or no answer: soon again.
    Offline,
    /// YouTube wants a rest from this computer.
    Bot,
    /// It is not over, or did not start: later again.
    Live,
    /// Only with an account, or gone: never again by itself.
    Closed,
    /// yt-dlp is too old for YouTube of today.
    Old,
    /// The disk is full.
    Full,
    Other,
}

pub fn fault(err: &str) -> Fault {
    let low = err.to_lowercase().replace('\u{2019}', "'");
    let has = |keys: &[&str]| keys.iter().any(|k| low.contains(k));
    if has(&["not a bot", "error 429", "too many requests", "rate-limited", "try again later"]) { Fault::Bot }
    else if has(&["premieres in", "live event will begin", "this is live"]) { Fault::Live }
    else if has(&["private video", "members-only", "channel's members", "confirm your age", "age-restricted", "video unavailable", "has been removed", "account associated", "requires payment", "not available in your country", "is not available"]) && !has(&["requested format"]) { Fault::Closed }
    else if has(&["getaddrinfo", "failed to resolve", "name or service", "network is unreachable", "timed out", "no route", "connection refused", "connection reset"]) { Fault::Offline }
    else if has(&["no space left", "errno 28", "no room for more videos"]) { Fault::Full }
    else if has(&["latest version", "requested format", "error 403", "signature extraction", "unable to extract"]) { Fault::Old }
    else { Fault::Other }
}

/// A friendly line for what yt-dlp printed on stderr.
pub fn explain(err: &str) -> String {
    let low = err.to_lowercase();
    match fault(err) {
        Fault::Offline => return "No internet connection, or YouTube cannot be reached. Check the connection and try again.".into(),
        Fault::Bot => return "YouTube wants a rest from this computer. Try again in 6 hours.".into(),
        Fault::Live => return "It is live now, or did not start yet. Try again when it is over.".into(),
        Fault::Closed if low.contains("private") => return "This video is private.".into(),
        Fault::Closed if low.contains("confirm your age") || low.contains("age-restricted") => return "YouTube asks for an age check. Life OS uses no account, so this one cannot come.".into(),
        Fault::Closed if low.contains("members") || low.contains("payment") => return "Only for members of the channel. Life OS uses no account, so this one cannot come.".into(),
        Fault::Old => return OLD.into(),
        Fault::Full if err.starts_with(NO_ROOM) => return err.into(),
        Fault::Full => return "The disk is full.".into(),
        Fault::Closed | Fault::Other => {}
    }
    let l = err.lines().rev().find(|l| l.contains("ERROR:")).or_else(|| err.lines().rev().find(|l| !l.trim().is_empty())).unwrap_or("yt-dlp failed");
    l.replace("ERROR:", "").trim().chars().take(200).collect()
}

/// A test start never asks YouTube: its feeds are files in this folder, and a stand-in there plays yt-dlp.
pub(crate) fn fake() -> Option<PathBuf> {
    std::env::var_os("LIFEOS_CALENDAR_MOCK").map(|_| PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join("youtube-fake"))
}

/// In front of every call. No settings file, no cookies, no account, no other program, and no waiting for a stream to start.
const ALWAYS: &[&str] = &["--ignore-config", "--no-cookies", "--no-cookies-from-browser", "--no-exec", "--no-wait-for-video", "--no-colors", "--socket-timeout", "20", "--retries", "3"];

/// yt-dlp with no window. `calm` is Windows' lowest priority, for all that nobody waits for. ffmpeg, which it starts, gets the same.
pub(crate) fn program(exe: &Path, calm: bool) -> Command {
    const IDLE: u32 = 0x40; // IDLE_PRIORITY_CLASS
    let mut c = Command::new(exe);
    c.creation_flags(if calm { NO_WINDOW | IDLE } else { NO_WINDOW }).stdin(Stdio::null()).args(ALWAYS);
    c
}

/// Holds a program and all it started. It ends them when it goes, so also when Life OS ends.
pub(crate) struct Leash(windows_sys::Win32::Foundation::HANDLE);
impl Leash {
    pub(crate) fn on(child: &std::process::Child) -> Leash {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::System::JobObjects::*;
        unsafe {
            let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            SetInformationJobObject(job, JobObjectExtendedLimitInformation, (&raw const info).cast(), size_of_val(&info) as u32);
            AssignProcessToJobObject(job, child.as_raw_handle() as _);
            Leash(job)
        }
    }
    pub(crate) fn end(&self) { unsafe { windows_sys::Win32::System::JobObjects::TerminateJobObject(self.0, 1); } }
}
// A handle of Windows may be used from any thread.
unsafe impl Sync for Leash {}
impl Drop for Leash { fn drop(&mut self) { unsafe { windows_sys::Win32::Foundation::CloseHandle(self.0); } } }

/// Asks yt-dlp one thing and gives what it printed, or its error. `link` comes from `logic`, never as it was pasted.
pub(crate) fn ask(args: &[&str], link: &str, calm: bool, limit: Duration) -> R<String> {
    let exe = ytdlp().ok_or(MISSING)?;
    let mut child = program(&exe, calm).args(["--no-warnings"]).args(args).args(["--", link]).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| e.to_string())?;
    let leash = Leash::on(&child);
    let read = |s: Option<Box<dyn Read + Send>>| thread::spawn(move || { let mut b = Vec::new(); if let Some(s) = s { let _ = s.take(32 << 20).read_to_end(&mut b); } String::from_utf8_lossy(&b).into_owned() });
    let (out, err) = (read(child.stdout.take().map(|s| Box::new(s) as _)), read(child.stderr.take().map(|s| Box::new(s) as _)));
    let since = Instant::now();
    let ok = loop {
        if let Some(s) = child.try_wait().map_err(|e| e.to_string())? { break s.success(); }
        if since.elapsed() > limit { leash.end(); let _ = child.wait(); return Err("YouTube took too long to answer. Try again later.".into()); }
        thread::sleep(Duration::from_millis(100));
    };
    let (out, err) = (out.join().unwrap_or_default(), err.join().unwrap_or_default());
    if ok { Ok(out) } else { Err(err) }
}

/// yt-dlp: on PATH, else the WinGet links folder, else the WinGet package folder (the link is missing when winget could not make it).
pub(crate) fn ytdlp() -> Option<PathBuf> {
    if let Some(d) = fake() { return Some(d.join("yt-dlp.exe")).filter(|f| f.is_file()); }
    convert::tool("yt-dlp").or_else(|| {
        let bases = [std::env::var_os("LOCALAPPDATA").map(PathBuf::from), std::env::var_os("USERPROFILE").map(|u| PathBuf::from(u).join(r"AppData\Local"))];
        bases.into_iter().flatten().map(|b| b.join(r"Microsoft\WinGet")).find_map(|w| {
            let link = w.join(r"Links\yt-dlp.exe");
            if link.is_file() { return Some(link); }
            fs::read_dir(w.join("Packages")).ok()?.flatten().filter(|d| d.file_name().to_string_lossy().starts_with("yt-dlp.yt-dlp")).map(|d| d.path().join("yt-dlp.exe")).find(|f| f.is_file())
        })
    })
}

fn temp_dir() -> PathBuf { PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join(r"LifeOS\yt-tmp") }

/// 1080p at most, H.264 and AAC, so the player in the app plays it.
const BEST: [&str; 2] = ["-S", "res:1080,vcodec:h264,acodec:m4a"];

/// One download. `own` names the file by the id, for the videos of channels and playlists; else it gets the title and its picture beside it.
pub struct Get<'a> { pub id: &'a str, pub out: &'a Path, pub own: bool, pub calm: bool }

/// yt-dlp arguments. `temp` holds the unfinished files.
pub fn args(g: &Get, link: &str, temp: &str, ffmpeg: Option<&str>) -> Vec<String> {
    let (out, t, name) = (text(g.out), format!("temp:{temp}"), format!("{}.%(ext)s", g.id));
    let mut a: Vec<&str> = vec!["--no-playlist", "--newline", "--no-mtime", "--windows-filenames"];
    a.extend(BEST);
    a.extend(["--merge-output-format", "mp4", "-P", &out, "-P", &t]);
    a.extend(["-o", if g.own { &name } else { "%(title)s.%(ext)s" }, "--no-quiet", "--print", "after_move:filepath"]);
    a.extend(["--match-filters", "!is_live"]); // a stream that runs now would never end
    a.extend(["--postprocessor-args", "Merger+ffmpeg_o:-movflags +faststart"]); // ffmpeg's merge writes the index first
    if !g.calm { a.extend(["-N", "4"]); } // four pieces at a time: YouTube slows down one stream
    if !g.own { a.extend(["--write-thumbnail", "--convert-thumbnails", "jpg"]); } // <title>.jpg next to the video, shown on its tile
    if let Some(f) = ffmpeg { a.extend(["--ffmpeg-location", f]); }
    a.extend(["--", link]);
    a.into_iter().map(String::from).collect()
}

/// Length, size and state of one video, as JSON for `logic::facts`. It downloads nothing.
pub(crate) fn facts(id: &str, calm: bool) -> R<String> {
    let link = logic::watch_url(id).ok_or("That is not a YouTube video.")?;
    ask(&["--no-playlist", BEST[0], BEST[1], "--print", "%(.{id,duration,live_status,filesize,filesize_approx})j"], &link, calm, Duration::from_secs(120))
}

/// True when an MP4's index (moov box) comes before its media (mdat box), or there is no mdat. Reads only the top level box headers.
pub fn fast_start(mut f: impl Read + Seek) -> std::io::Result<bool> {
    let end = f.seek(SeekFrom::End(0))?;
    let mut at = 0u64;
    while at + 8 <= end {
        f.seek(SeekFrom::Start(at))?;
        let mut h = [0u8; 16];
        f.read_exact(&mut h[..8])?;
        let mut size = u64::from(u32::from_be_bytes([h[0], h[1], h[2], h[3]]));
        match &h[4..8] { b"moov" => return Ok(true), b"mdat" => return Ok(false), _ => {} }
        if size == 1 { f.read_exact(&mut h[8..16])?; size = u64::from_be_bytes(h[8..16].try_into().unwrap_or_default()); }
        else if size == 0 { break; } // runs to the end of the file
        if size < 8 { break; }
        at += size;
    }
    Ok(true)
}

/// Moves the index of a downloaded MP4 to the front, when yt-dlp's merge did not. The file is replaced only once the copy is whole.
fn make_fast(file: &Path, ffmpeg: Option<&Path>) {
    let Some(ff) = ffmpeg else { return };
    if fs::File::open(file).and_then(fast_start).unwrap_or(true) { return; }
    let part = file.with_extension("faststart.part");
    let ok = Command::new(ff).args(["-nostdin", "-v", "error", "-y", "-i"]).arg(file).args(["-map", "0", "-c", "copy", "-movflags", "+faststart", "-f", "mp4"]).arg(&part)
        .creation_flags(NO_WINDOW).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success());
    if ok && fs::File::open(&part).and_then(fast_start).unwrap_or(false) && fs::rename(&part, file).is_ok() { return; }
    let _ = fs::remove_file(&part); // the download stays as it was
}

/// How far a download is.
#[derive(Default, Clone)]
pub struct Step { pub title: String, pub pct: f32, pub speed: String, pub eta: String }

/// Downloads one video and gives its file. `go_on` is asked a few times a second; after a no the program ends and the
/// pieces stay in the temp folder, where the next try goes on. The caller holds the turn: one download over both processes.
pub(crate) fn fetch(g: &Get, mut tell: impl FnMut(&Step), go_on: impl Fn() -> bool + Sync) -> R<PathBuf> {
    let exe = ytdlp().ok_or(MISSING)?;
    let link = logic::watch_url(g.id).ok_or("That is not a YouTube video.")?;
    fs::create_dir_all(g.out).map_err(|e| format!("Could not make the folder for videos: {e}"))?;
    let temp = temp_dir().join(g.id);
    let ff = convert::tool("ffmpeg");
    let ff_dir = ff.as_deref().and_then(Path::parent).map(text);
    let mut child = program(&exe, true).args(args(g, &link, &text(&temp), ff_dir.as_deref()))
        .stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| e.to_string())?;
    let leash = Leash::on(&child);
    let err = child.stderr.take().map(|mut s| thread::spawn(move || { let mut b = Vec::new(); let _ = s.read_to_end(&mut b); String::from_utf8_lossy(&b).into_owned() }));
    let out = child.stdout.take().ok_or("No yt-dlp output")?;
    let (over, stopped) = (AtomicBool::new(false), AtomicBool::new(false));
    let (mut file, mut live) = (None, false);
    thread::scope(|s| {
        s.spawn(|| while !over.load(Relaxed) {
            if !go_on() { stopped.store(true, Relaxed); leash.end(); return; }
            thread::sleep(Duration::from_millis(300));
        });
        let (mut now, mut total, mut idx) = (Step::default(), 1, 0);
        for line in BufReader::new(out).split(b'\n').map_while(Result::ok).map(|b| String::from_utf8_lossy(&b).trim().to_string()) {
            if let Some(p) = progress(&line) { now.pct = overall(p.pct, idx, total); now.speed = p.speed; now.eta = p.eta; tell(&now); }
            else if let Some(t) = title_of(&line) { idx += 1; now.title = t; tell(&now); }
            else if let Some(n) = streams(&line) { total = n; }
            else if line.contains("does not pass filter") { live = true; }
            else if Path::new(&line).is_absolute() && line.to_lowercase().ends_with(".mp4") { file = Some(PathBuf::from(&line)); }
        }
        over.store(true, Relaxed);
    });
    let ok = child.wait().map(|s| s.success()).unwrap_or(false);
    let msg = err.and_then(|h| h.join().ok()).unwrap_or_default();
    if stopped.load(Relaxed) { return Err(STOPPED.into()); }
    if !ok { return Err(if msg.trim().is_empty() { "yt-dlp stopped without a word.".into() } else { msg }); }
    let f = file.filter(|f| f.is_file()).ok_or(if live { "This is live now." } else { "yt-dlp finished but the file was not found" })?;
    make_fast(&f, ff.as_deref());
    let _ = fs::remove_dir_all(&temp);
    Ok(f)
}

/// Clears the pieces of downloads that nobody waits for any more. Only the folder that Life OS fills with them.
pub(crate) fn tidy(waiting: impl Fn(&str) -> bool) {
    for d in fs::read_dir(temp_dir()).into_iter().flatten().flatten() {
        if !waiting(&d.file_name().to_string_lossy()) { let _ = fs::remove_dir_all(d.path()); }
    }
}

#[derive(Serialize, Default, Debug)]
pub struct Status { pub busy: bool, pub current: String, pub title: String, pub pct: f32, pub speed: String, pub eta: String, pub queued: Vec<String>, pub failed: Vec<(String, String)>, pub done: Vec<(String, String)> }

/// Whether videos and channels can be downloaded. It is off here.
pub(crate) const DOWNLOADS: bool = false;
pub(crate) fn may() -> R<()> { if DOWNLOADS || cfg!(test) { Ok(()) } else { Err("This copy of Life OS downloads no videos.".into()) } }

/// Adds a link to the queue. Fails at once for a bad link or when yt-dlp is missing.
#[tauri::command(async)]
pub fn yt_start(link: String) -> R<()> {
    may()?;
    let Link::Video(id) = logic::link(&link)? else { return Err("That is a channel or a playlist, not one video.".into()) };
    ytdlp().ok_or(MISSING)?;
    work::change(|b| {
        if b.links.is_empty() { b.failed.clear(); b.done.clear(); }
        b.failed.retain(|f| f.0 != id);
        if !b.links.contains(&id) { b.links.push(id); }
    })?;
    work::wake();
    Ok(())
}

/// Drops the pasted links. The one that comes now stops within a second.
#[tauri::command(async)]
pub fn yt_cancel() -> R<()> { work::change(|b| b.links.clear()) }

/// Takes a link that failed off the list: he has seen it, or it is tried again.
#[tauri::command(async)]
pub fn yt_forget(link: String) -> R<()> { work::change(|b| b.failed.retain(|(id, _)| logic::watch_url(id).as_deref() != Some(link.as_str()))) }

#[tauri::command(async)]
pub fn yt_status() -> R<Status> {
    let (b, d) = (work::book()?, work::doing());
    let url = |id: &String| logic::watch_url(id).unwrap_or_default();
    let now = Some(&d).filter(|d| d.link && b.links.contains(&d.id));
    Ok(Status {
        busy: !b.links.is_empty(), current: now.map(|d| url(&d.id)).unwrap_or_default(), title: now.map(|d| d.title.clone()).unwrap_or_default(), pct: now.map_or(0.0, |d| d.pct),
        speed: now.map(|d| d.speed.clone()).unwrap_or_default(), eta: now.map(|d| d.eta.clone()).unwrap_or_default(),
        queued: b.links.iter().filter(|l| now.is_none_or(|d| d.id != **l)).map(url).collect(),
        failed: b.failed.iter().map(|(i, e)| (url(i), e.clone())).collect(), done: b.done.iter().map(|(i, f)| (url(i), f.clone())).collect(),
    })
}

/// What stops a finished file playing in the app, empty when it plays.
#[tauri::command(async)]
pub fn yt_check(path: String) -> String {
    let p = Path::new(&path);
    let Ok(md) = fs::metadata(p) else { return String::new() };
    convert::bad(p, md.len(), mtime(&md), false)
}

/// What YouTube is asked for. Only the title and its kind go out.
fn trailer_words(title: &str, kind: &str) -> String {
    let kind = match kind { "movie" => "film ", "series" => "series ", "anime" => "anime ", _ => "" };
    format!("ytsearch1:{} {kind}trailer", title.chars().take(100).collect::<String>())
}

/// The first line of yt-dlp's answer that is a video id.
fn video_id(out: &str) -> Option<String> {
    out.lines().map(str::trim).find(|l| l.len() == 11 && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')).map(String::from)
}

/// The video of a title's trailer, for the player in the app. None without yt-dlp, a connection or a hit.
#[tauri::command(async)]
pub fn trailer_find(title: String, kind: String) -> Option<String> {
    let out = program(&ytdlp()?, false).args(["--flat-playlist", "--print", "id", "--no-warnings", "--socket-timeout", "8", "--retries", "1", "--", &trailer_words(&title, &kind)]).output().ok()?;
    video_id(&String::from_utf8_lossy(&out.stdout))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_trailer_is_asked_by_title_and_kind_and_answered_by_an_id() {
        assert_eq!(trailer_words("Heat", "movie"), "ytsearch1:Heat film trailer");
        assert_eq!(trailer_words("Shogun", "watch"), "ytsearch1:Shogun trailer");
        assert_eq!(video_id("WARNING: x\naqz-KE-bpKQ\n").as_deref(), Some("aqz-KE-bpKQ"));
        assert_eq!(video_id("not an id\n"), None);
    }

    #[test]
    fn no_call_reads_an_account_or_a_settings_file() {
        for a in ["--ignore-config", "--no-cookies", "--no-cookies-from-browser", "--no-exec"] { assert!(ALWAYS.contains(&a), "{a}"); }
        let me = include_str!("youtube.rs");
        let me = &me[..me.find("mod tests").unwrap()];
        assert!(!me.contains("\"--cookies") && !me.contains("--username") && !me.contains("--netrc"));
        // Every start goes through `program`, which puts ALWAYS in front.
        assert_eq!(me.matches("Command::new(").count(), 2, "program and ffmpeg");
    }

    #[test]
    fn progress_lines() {
        assert_eq!(progress("[download]  45.3% of ~ 150.00MiB at    2.50MiB/s ETA 00:35 (frag 1/3)"), Some(Prog { pct: 45.3, speed: "2.50MiB/s".into(), eta: "00:35".into() }));
        assert_eq!(progress("[download] 100% of 12.34MiB in 00:00:05 at 2.4MiB/s"), Some(Prog { pct: 100.0, speed: "2.4MiB/s".into(), eta: String::new() }));
        assert_eq!(progress("[download]   0.0% of   12.00MiB at  Unknown B/s ETA Unknown"), Some(Prog { pct: 0.0, speed: String::new(), eta: String::new() }));
        assert_eq!(progress("[download] Destination: a.mp4"), None);
        assert_eq!(progress("[Merger] Merging formats"), None);
    }

    #[test]
    fn names_and_messages() {
        assert_eq!(title_of(r"[download] Destination: C:\t\Big Buck Bunny.f137.mp4").as_deref(), Some("Big Buck Bunny"));
        assert_eq!(title_of("[download] Destination: C:/t/Song.f251.webm").as_deref(), Some("Song"));
        assert_eq!(title_of("[download] Destination: C:/t/Why f1.mp4").as_deref(), Some("Why f1"));
        assert_eq!(title_of("[info] x"), None);
        assert!(explain("ERROR: [youtube] x: Unable to download webpage: <urlopen error [Errno 11001] getaddrinfo failed>").starts_with("No internet"));
        assert_eq!(explain("WARNING: x\nERROR: [youtube] x: Video unavailable"), "[youtube] x: Video unavailable");
    }

    #[test]
    fn what_yt_dlp_says_is_sorted_by_what_helps() {
        for (said, what, told) in [
            ("ERROR: [youtube] x: Sign in to confirm you\u{2019}re not a bot. Use --cookies-from-browser or --cookies for the authentication.", Fault::Bot, "6 hours"),
            ("ERROR: [youtube] x: Unable to download API page: HTTP Error 429: Too Many Requests", Fault::Bot, "6 hours"),
            ("ERROR: [youtube] x: Video unavailable. This content isn\u{2019}t available, try again later. The current session has been rate-limited by YouTube for up to an hour.", Fault::Bot, "6 hours"),
            ("ERROR: [youtube] x: Premieres in 3 hours", Fault::Live, "when it is over"),
            ("ERROR: [youtube] x: This live event will begin in 20 minutes.", Fault::Live, "when it is over"),
            ("ERROR: [youtube] x: Private video. Sign in if you've been granted access to this video.", Fault::Closed, "private"),
            ("ERROR: [youtube] x: Sign in to confirm your age. This video may be inappropriate for some users.", Fault::Closed, "age"),
            ("ERROR: [youtube] x: Join this channel to get access to members-only content like this video, and other exclusive perks.", Fault::Closed, "members"),
            ("ERROR: [youtube] x: Video unavailable. This video has been removed by the uploader", Fault::Closed, "removed"),
            ("ERROR: [youtube] x: Unable to extract yt initial data; please report this issue on GitHub. Confirm you are on the latest version using  yt-dlp -U", Fault::Old, "PC, Apps"),
            ("ERROR: unable to download video data: HTTP Error 403: Forbidden", Fault::Old, "PC, Apps"),
            ("ERROR: [youtube] x: Requested format is not available. Use --list-formats for a list of available formats", Fault::Old, "PC, Apps"),
            ("ERROR: unable to write data: [Errno 28] No space left on device", Fault::Full, "full"),
            ("ERROR: [youtube] x: Unable to download webpage: The read operation timed out", Fault::Offline, "No internet"),
            ("ERROR: something new", Fault::Other, "something new"),
        ] {
            assert_eq!(fault(said), what, "{said}");
            assert!(explain(said).contains(told), "{said}: {}", explain(said));
        }
    }

    #[test]
    fn one_bar_for_video_and_audio() {
        assert_eq!(streams("[info] aqz-KE-bpKQ: Downloading 1 format(s): 299+140"), Some(2));
        assert_eq!(streams("[info] x: Downloading 1 format(s): 18"), Some(1));
        assert_eq!(streams("[download] 5% of 3MiB"), None);
        assert_eq!(overall(50.0, 1, 2), 25.0);
        assert_eq!(overall(50.0, 2, 2), 75.0);
        assert_eq!(overall(100.0, 2, 2), 100.0);
        assert_eq!(overall(40.0, 1, 1), 40.0);
    }

    #[test]
    fn arguments() {
        let link = "https://www.youtube.com/watch?v=aqz-KE-bpKQ";
        let a = args(&Get { id: "aqz-KE-bpKQ", out: Path::new("C:/m/YouTube"), own: false, calm: false }, link, "C:/t", Some("C:/ff"));
        let has = |a: &[String], k: &str, v: &str| a.windows(2).any(|w| w[0] == k && w[1] == v);
        assert!(has(&a, "-S", "res:1080,vcodec:h264,acodec:m4a") && has(&a, "--merge-output-format", "mp4") && has(&a, "-P", "temp:C:/t") && has(&a, "-P", "C:/m/YouTube") && has(&a, "--ffmpeg-location", "C:/ff"));
        assert!(a.contains(&"--no-playlist".to_string()) && a.contains(&"--windows-filenames".to_string()) && !a.contains(&"--restrict-filenames".to_string()));
        assert_eq!(&a[a.len() - 2..], ["--", link], "the link is never read as an option");
        assert!(has(&a, "--postprocessor-args", "Merger+ffmpeg_o:-movflags +faststart") && has(&a, "--match-filters", "!is_live"));
        assert!(has(&a, "-N", "4") && has(&a, "--convert-thumbnails", "jpg") && a.contains(&"--write-thumbnail".to_string()) && has(&a, "-o", "%(title)s.%(ext)s"));
        // A video of a channel is named by its id, never by its title, and takes one connection.
        let o = args(&Get { id: "-qz-KE-bpKQ", out: Path::new("C:/own"), own: true, calm: true }, link, "C:/t", None);
        assert!(has(&o, "-o", "-qz-KE-bpKQ.%(ext)s") && has(&o, "-P", "C:/own") && !o.iter().any(|x| x.contains("title") || x == "-N" || x == "--write-thumbnail"));
        assert_eq!(&o[o.len() - 2..], ["--", link]);
    }

    #[test]
    fn index_position() {
        let b = |size: u32, kind: &[u8; 4], body: usize| { let mut v = size.to_be_bytes().to_vec(); v.extend_from_slice(kind); v.extend(vec![0u8; body]); v };
        let c = |v: Vec<u8>| fast_start(std::io::Cursor::new(v)).unwrap();
        assert!(c([b(16, b"ftyp", 8), b(16, b"moov", 8), b(24, b"mdat", 16)].concat()));
        assert!(!c([b(16, b"ftyp", 8), b(24, b"mdat", 16), b(16, b"moov", 8)].concat()));
        let mut big = 1u32.to_be_bytes().to_vec(); big.extend_from_slice(b"free"); big.extend(32u64.to_be_bytes()); big.extend(vec![0u8; 16]);
        assert!(!c([b(16, b"ftyp", 8), big, b(8, b"mdat", 0), b(8, b"moov", 0)].concat()), "a 64-bit size is followed");
        assert!(c(vec![0, 0, 0]), "too short to tell: leave it alone");
    }
}
