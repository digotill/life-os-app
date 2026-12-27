//! Makes Movies and Series files play in the app. The page's video element plays MP4, M4V, MOV and WEBM with H.264, VP9 or AV1 video and AAC, MP3 or Opus audio, nothing else.
//! `bad` names what stops a file (read with ffprobe, cached like the previews); `convert_start` runs ffmpeg in the background, one file at a time.
//! Only ever creates `<name>.mp4` next to the original, through `<name>.mp4.part`, and `<name>.vtt` with its subtitles. The original stays.
//! ffmpeg ends with the window. What was not done then is kept in this PC's app data, and goes on when Watch opens again.

use crate::library::{claim, files, move_place, stem, subs_name, text, thumb_key};
use crate::youtube::Leash;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};
use std::io::{BufRead, BufReader, Read};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{atomic::{AtomicBool, Ordering::Relaxed}, Mutex};
use std::time::{Duration, Instant};
use std::{fs, thread};

type R<T> = Result<T, String>;
pub(crate) const NO_WINDOW: u32 = 0x0800_0000;
const PLAYABLE_EXT: &[&str] = &["mp4", "m4v", "mov", "webm"];
const VIDEO: &[&str] = &["mkv", "avi", "ogv", "mp4", "m4v", "mov", "webm"];
const SHELVES: [&str; 4] = ["Movies", "Series", "Anime", "YouTube"];
const TEXT_SUBS: &[&str] = &["subrip", "srt", "ass", "ssa", "mov_text", "webvtt", "text"];
const CANCELLED: &str = "Cancelled";

/// What ffprobe says about a file: the first video, audio and subtitle stream.
#[derive(Serialize, Deserialize, Debug, Default, Clone, PartialEq)]
pub struct Probe { pub container: String, pub video: String, pub pix: String, pub audio: String, pub sub: String, pub secs: f64 }

pub fn parse_probe(json: &str) -> Option<Probe> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    let first = |kind: &str, key: &str| v["streams"].as_array().and_then(|s| s.iter().find(|x| x["codec_type"] == kind)).and_then(|x| x[key].as_str()).unwrap_or("").to_string();
    Some(Probe {
        container: v["format"]["format_name"].as_str()?.to_string(),
        video: first("video", "codec_name"), pix: first("video", "pix_fmt"), audio: first("audio", "codec_name"), sub: first("subtitle", "codec_name"),
        secs: v["format"]["duration"].as_str().and_then(|d| d.parse().ok()).unwrap_or(0.0),
    })
}

fn ext(p: &Path) -> String { p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase() }
pub(crate) fn video_ok(p: &Probe) -> bool { match p.video.as_str() { "h264" => matches!(p.pix.as_str(), "" | "yuv420p" | "yuvj420p"), "vp9" | "av1" => true, _ => false } }
pub(crate) fn audio_ok(p: &Probe) -> bool { matches!(p.audio.as_str(), "" | "aac" | "mp3" | "opus") }
fn container_ok(ext: &str, p: &Probe) -> bool { match ext { "mp4" | "m4v" | "mov" => p.container.contains("mp4"), "webm" => p.container.contains("webm"), _ => false } }

/// What stops the file playing, like `MKV container, HEVC video`; empty when it plays. Without a probe only the extension counts.
pub fn why_not(ext: &str, p: Option<&Probe>) -> String {
    let mut w = vec![];
    match p {
        None if !PLAYABLE_EXT.contains(&ext) => w.push(format!("{} container", ext.to_uppercase())),
        Some(p) => {
            if !container_ok(ext, p) { w.push(format!("{} container", ext.to_uppercase())); }
            if p.video.is_empty() { w.push("no video".into()); } else if !video_ok(p) { w.push(format!("{} video", p.video.to_uppercase())); }
            if !audio_ok(p) { w.push(format!("{} audio", p.audio.to_uppercase())); }
        }
        None => {}
    }
    w.join(", ")
}

// ---- Tools and the probe cache ----

/// ffmpeg or ffprobe: on PATH, else in the WinGet package folder (`Gyan.FFmpeg*\<build>\bin`).
pub(crate) fn tool(name: &str) -> Option<PathBuf> {
    let exe = format!("{name}.exe");
    if let Some(f) = std::env::var_os("PATH").and_then(|p| std::env::split_paths(&p).filter(|d| d.is_absolute()).map(|d| d.join(&exe)).find(|f| f.is_file())) { return Some(f); }
    let bases = [std::env::var_os("LOCALAPPDATA").map(PathBuf::from), std::env::var_os("USERPROFILE").map(|u| PathBuf::from(u).join(r"AppData\Local"))];
    bases.into_iter().flatten().flat_map(|b| fs::read_dir(b.join(r"Microsoft\WinGet\Packages")).into_iter().flatten().flatten())
        .filter(|d| d.file_name().to_string_lossy().starts_with("Gyan.FFmpeg"))
        .flat_map(|d| fs::read_dir(d.path()).into_iter().flatten().flatten())
        .map(|b| b.path().join("bin").join(&exe)).find(|f| f.is_file())
}

/// Before every `-i` of a library file: ffmpeg may read that one file, as a picture or a film. A playlist
/// (concat, DASH, HLS) with a film's name would otherwise make it open the files it names, private ones too.
/// `jpeg_mpf` is a phone's HDR photo, a JPEG with a second picture inside.
pub(crate) const ONE_FILE: [&str; 4] = ["-protocol_whitelist", "file", "-format_whitelist", "mov,matroska,avi,ogg,gif,image2,jpeg_pipe,jpeg_mpf,mjpeg,png_pipe,apng,webp_pipe,webp_anim,bmp_pipe,mpegts,mpeg,flv,asf"];

fn probe_dir() -> PathBuf { PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join(r"LifeOSDesktop\probe") }

/// What a program printed, None when it failed. After `limit` it is ended: `Err`.
fn within(mut c: Command, limit: Duration) -> Result<Option<Vec<u8>>, ()> {
    let Ok(mut child) = c.creation_flags(NO_WINDOW).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn() else { return Ok(None) };
    let leash = Leash::on(&child);
    let out = child.stdout.take().map(|mut s| thread::spawn(move || { let mut b = vec![]; let _ = s.read_to_end(&mut b); b }));
    let since = Instant::now();
    let ok = loop {
        match child.try_wait() { Ok(Some(s)) => break s.success(), Ok(None) => {} Err(_) => break false }
        if since.elapsed() > limit { leash.end(); let _ = child.wait(); return Err(()); }
        thread::sleep(Duration::from_millis(10));
    };
    Ok(out.and_then(|h| h.join().ok()).filter(|_| ok))
}

/// `Err` when ffprobe gave no answer in time.
pub(crate) fn run_probe(path: &Path) -> Result<Option<Probe>, ()> {
    let Some(exe) = tool("ffprobe") else { return Ok(None) };
    let mut c = Command::new(exe);
    c.args(ONE_FILE).args(["-v", "error", "-show_entries", "format=format_name,duration:stream=codec_type,codec_name,pix_fmt", "-of", "json"]).arg(path);
    Ok(within(c, Duration::from_secs(20))?.and_then(|o| parse_probe(&String::from_utf8_lossy(&o))))
}

/// How long a film is. None when nothing here can say it.
pub(crate) fn seconds(path: &Path) -> Option<f64> { run_probe(path).ok().flatten().map(|p| p.secs) }

/// The probe of a file, kept under its path, size and time: in memory, and in a small file for the next start. A file
/// that ffprobe cannot read is kept as `null`, else a broken one is tried again each time he comes back to the page.
fn probe(path: &Path, size: u64, time: u64) -> Option<Probe> {
    static KNOWN: Mutex<BTreeMap<String, Option<Probe>>> = Mutex::new(BTreeMap::new());
    let key = thumb_key(&text(path), size, time);
    if let Some(p) = KNOWN.lock().unwrap_or_else(|e| e.into_inner()).get(&key) { return p.clone(); }
    let f = probe_dir().join(format!("{key}.json"));
    let p = match fs::read_to_string(&f).ok().and_then(|t| serde_json::from_str::<Option<Probe>>(&t).ok()) {
        Some(p) => p,
        None => {
            tool("ffprobe")?; // without it nothing is known, and it may be installed later
            let (p, late) = run_probe(path).map_or((None, true), |p| (p, false));
            if p.is_none() && !late && fs::File::open(path).is_err() { return None; } // another program holds it now: ask again
            // One that was too slow is asked again after the next start, not each time he comes to the page.
            if !late && fs::create_dir_all(probe_dir()).is_ok() { let _ = fs::write(&f, serde_json::to_string(&p).unwrap_or_default()); }
            p
        }
    };
    KNOWN.lock().unwrap_or_else(|e| e.into_inner()).insert(key, p.clone());
    p
}

/// `Entry.bad` for a video file. A OneDrive file that is not on the disk is never read (that would download it), so it counts as fine.
pub fn bad(path: &Path, size: u64, time: u64, cloud: bool) -> String {
    let e = ext(path);
    if cloud { return String::new(); }
    why_not(&e, probe(path, size, time).as_ref())
}

// ---- The ffmpeg job ----

/// The file ffmpeg writes: `<name>.mp4`; `<name> (playable).mp4` when that would be the original or a different file already holds the name.
pub fn out_path(src: &Path) -> PathBuf {
    let (dir, s) = (src.parent().unwrap_or(Path::new("")), stem(src));
    let plain = dir.join(format!("{s}.mp4"));
    if ext(src) == "mp4" || plain.exists() { dir.join(format!("{s} (playable).mp4")) } else { plain }
}

/// ffmpeg arguments. Each stream is copied when it already fits and re-encoded when not. A text subtitle stays as mov_text for other
/// players, and goes to `vtt` for ours: the web view shows none that is inside an MP4. Progress goes to stdout.
pub fn args(p: &Probe, input: &str, out: &str, vtt: Option<&str>) -> Vec<String> {
    let mut a: Vec<&str> = vec!["-nostdin", "-v", "error", "-y"];
    a.extend(ONE_FILE);
    a.extend(["-i", input, "-map", "0:v:0", "-map", "0:a:0?"]);
    let words = TEXT_SUBS.contains(&p.sub.as_str());
    if words { a.extend(["-map", "0:s:0", "-c:s", "mov_text"]); }
    a.extend(if video_ok(p) { vec!["-c:v", "copy"] } else { vec!["-c:v", "libx264", "-crf", "20", "-preset", "veryfast", "-pix_fmt", "yuv420p"] });
    a.extend(if audio_ok(p) { vec!["-c:a", "copy"] } else { vec!["-c:a", "aac", "-b:a", "192k"] });
    a.extend(["-movflags", "+faststart", "-f", "mp4", "-progress", "pipe:1", "-nostats", out]);
    if let Some(v) = vtt.filter(|_| words) { a.extend(["-map", "0:s:0", "-c:s", "webvtt", "-f", "webvtt", v]); }
    a.into_iter().map(String::from).collect()
}

/// 0 to 99 from an `out_time_us=` progress line.
pub fn percent(line: &str, secs: f64) -> Option<u8> {
    let us: f64 = line.strip_prefix("out_time_us=")?.trim().parse().ok()?;
    Some(if secs > 0.0 { (us / 1e6 / secs * 100.0).clamp(0.0, 99.0) as u8 } else { 0 })
}

#[derive(Serialize, Default, Debug)]
pub struct Status { pub busy: bool, pub current: String, pub pct: u8, pub queued: Vec<String>, pub failed: Vec<(String, String)>, pub done: Vec<(String, String)> }

struct Q { queue: VecDeque<PathBuf>, cur: Option<(String, u8)>, running: bool, cancel: bool, failed: Vec<(String, String)>, done: Vec<(String, String)> }
static Q: Mutex<Q> = Mutex::new(Q { queue: VecDeque::new(), cur: None, running: false, cancel: false, failed: Vec::new(), done: Vec::new() });
fn q() -> std::sync::MutexGuard<'static, Q> { Q.lock().unwrap_or_else(|e| e.into_inner()) }

fn part_of(p: &Path) -> PathBuf { PathBuf::from(format!("{}.part", text(p))) }

fn convert_one(src: &Path) -> R<PathBuf> {
    let ffmpeg = tool("ffmpeg").ok_or("ffmpeg was not found. Install it with: winget install Gyan.FFmpeg")?;
    let p = run_probe(src).map_err(|()| "Reading this file took too long")?.ok_or("ffprobe could not read this file")?;
    if p.video.is_empty() { return Err("This file has no video".into()); }
    let out = out_path(src);
    if out.exists() { return Err(format!("{} already exists", out.file_name().unwrap_or_default().to_string_lossy())); }
    let part = part_of(&out);
    // A leftover of ours goes. When it cannot, an ffmpeg still writes it, and two in one file give a broken film.
    if fs::remove_file(&part).is_err() && part.exists() { return Err("Something still writes this film. Try again later.".into()); }
    let vtt = Some(subs_name(&out)).filter(|v| !v.exists());
    let vtt_part = vtt.as_deref().map(part_of);
    let clear = || { let _ = fs::remove_file(&part); if let Some(v) = &vtt_part { let _ = fs::remove_file(v); } };
    let mut child = Command::new(ffmpeg).args(args(&p, &text(src), &text(&part), vtt_part.as_deref().map(text).as_deref())).creation_flags(NO_WINDOW).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| e.to_string())?;
    let _leash = Leash::on(&child); // it ends with the window
    let err = child.stderr.take().map(|mut s| thread::spawn(move || { let mut b = String::new(); let _ = s.read_to_string(&mut b); b }));
    for line in BufReader::new(child.stdout.take().ok_or("No ffmpeg output")?).lines().map_while(Result::ok) {
        let mut g = q();
        if g.cancel { let _ = child.kill(); break; }
        if let Some(n) = percent(&line, p.secs) { if let Some(c) = g.cur.as_mut() { c.1 = n; } }
    }
    let ok = child.wait().map(|s| s.success()).unwrap_or(false);
    let msg = err.and_then(|h| h.join().ok()).unwrap_or_default();
    if q().cancel { clear(); return Err(CANCELLED.into()); }
    if !ok {
        clear();
        return Err(msg.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("ffmpeg failed").chars().take(200).collect());
    }
    claim(&part, &out).map_err(|e| { clear(); format!("Could not save the file: {e}") })?;
    if let (Some(p), Some(v)) = (&vtt_part, &vtt) && p.exists() && claim(p, v).is_err() { let _ = fs::remove_file(p); }
    Ok(out)
}

fn worker() {
    loop {
        let src = {
            let mut g = q();
            match g.queue.pop_front() {
                Some(s) => { g.cancel = false; g.cur = Some((text(&s), 0)); s }
                None => { g.running = false; g.cur = None; g.cancel = false; keep(&g); return; }
            }
        };
        let r = convert_one(&src);
        if let Ok(o) = &r { move_place(&src, o); } // before the page hears of the new file
        let mut g = q();
        g.cur = None;
        match r { Ok(o) => g.done.push((text(&src), text(&o))), Err(e) if e == CANCELLED => {}, Err(e) => g.failed.push((text(&src), e)) }
        keep(&g);
    }
}

// ---- What is not done yet, for the next start ----

fn waiting_file() -> PathBuf { PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join(r"LifeOSDesktop\convert.json") }

fn keep(g: &Q) {
    let all: Vec<String> = g.cur.iter().map(|c| c.0.clone()).chain(g.queue.iter().map(|p| text(p))).collect();
    if all.is_empty() { let _ = fs::remove_file(waiting_file()); } else if let Ok(t) = serde_json::to_string(&all) { let _ = crate::notes::write_atomic(&waiting_file(), &t); }
}

/// The films of a list that still need the work: they are in the library, and have no copy yet.
fn undone(media: &Path, list: &str) -> Vec<PathBuf> {
    serde_json::from_str::<Vec<String>>(list).unwrap_or_default().iter().filter_map(|p| allowed(media, p).ok())
        .filter(|f| !f.with_file_name(format!("{} (playable).mp4", stem(f))).exists() && (ext(f) == "mp4" || !f.with_extension("mp4").exists())).collect()
}

/// Goes on with what was not done when the window closed. Once in each start.
pub fn go_on(media: &Path) {
    static ONCE: AtomicBool = AtomicBool::new(false);
    if ONCE.swap(true, Relaxed) { return; }
    let list = undone(media, &fs::read_to_string(waiting_file()).unwrap_or_default());
    if !list.is_empty() { add(list); }
}

/// Puts films in the queue and sees to it that somebody works on it.
fn add(list: Vec<PathBuf>) {
    let mut g = q();
    if !g.running { g.failed.clear(); g.done.clear(); }
    for f in list { if !g.queue.contains(&f) && g.cur.as_ref().map(|c| c.0.as_str()) != Some(text(&f).as_str()) { g.queue.push_back(f); } }
    keep(&g);
    if !g.running && !g.queue.is_empty() { g.running = true; thread::spawn(worker); }
}

/// Only a video file under Movies, Series or YouTube may be converted.
pub(crate) fn allowed(media: &Path, p: &str) -> R<PathBuf> {
    let f = Path::new(p);
    let ok = !f.components().any(|c| matches!(c, std::path::Component::ParentDir)) && f.is_file() && VIDEO.contains(&ext(f).as_str())
        && SHELVES.iter().any(|d| f.starts_with(media.join(d)));
    if ok { Ok(f.to_path_buf()) } else { Err(format!("Not a video in the library: {p}")) }
}

/// Removes the `.part` files an earlier run left behind, unless a job is running. Only ours: `<name>.mp4.part` or `<name>.vtt.part`
/// next to the video it was made from. Any other `.part` (a browser download) is not this app's to delete.
pub fn clean_parts(media: &Path) {
    if q().running { return; }
    fn ours(p: &Path) -> bool {
        let t = text(p);
        let Some(name) = t.strip_suffix(".mp4.part").or_else(|| t.strip_suffix(".vtt.part")) else { return false };
        let of = name.strip_suffix(" (playable)");
        fs::read_dir(p.parent().unwrap_or(p)).into_iter().flatten().flatten().any(|e| {
            let q = e.path();
            let is = |n: &str| q.file_stem().is_some_and(|s| text(&p.with_file_name(s)) == n);
            // An MP4 gets its copy under the other name, so a plain `.mp4.part` beside it is a download.
            VIDEO.contains(&ext(&q).as_str()) && (of.is_some_and(is) || (is(name) && ext(&q) != "mp4"))
        })
    }
    let mut v = vec![];
    for d in SHELVES { files(&media.join(d), 3, ours, &mut v); }
    for k in v { let _ = fs::remove_file(k.path); }
}

#[tauri::command(async)]
pub fn convert_start(paths: Vec<String>) -> R<()> {
    let media = crate::library::media_dir();
    add(paths.iter().map(|p| allowed(&media, p)).collect::<R<Vec<_>>>()?);
    Ok(())
}

/// Stops one film, or takes it out of the line. All of them without a `path`.
#[tauri::command(async)]
pub fn convert_cancel(path: Option<String>) { let mut g = q(); drop_from(&mut g, path.as_deref()); keep(&g); }
fn drop_from(g: &mut Q, path: Option<&str>) {
    g.queue.retain(|f| path.is_some_and(|p| text(f) != p));
    if path.is_none_or(|p| g.cur.as_ref().is_some_and(|c| c.0 == p)) { g.cancel = true; }
}

#[tauri::command(async)]
pub fn convert_status() -> Status {
    let g = q();
    Status { busy: g.running, current: g.cur.as_ref().map(|c| c.0.clone()).unwrap_or_default(), pct: g.cur.as_ref().map_or(0, |c| c.1), queued: g.queue.iter().map(|p| text(p)).collect(), failed: g.failed.clone(), done: g.done.clone() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pr(c: &str, v: &str, a: &str) -> Probe { Probe { container: c.into(), video: v.into(), pix: "yuv420p".into(), audio: a.into(), sub: String::new(), secs: 100.0 } }
    const MP4: &str = "mov,mp4,m4a,3gp,3g2,mj2";
    const MKV: &str = "matroska,webm";

    #[test]
    fn playable_rules() {
        assert_eq!(why_not("mp4", Some(&pr(MP4, "h264", "aac"))), "");
        assert_eq!(why_not("m4v", Some(&pr(MP4, "av1", "mp3"))), "");
        assert_eq!(why_not("mov", Some(&pr(MP4, "h264", ""))), "");
        assert_eq!(why_not("webm", Some(&pr(MKV, "vp9", "opus"))), "");
        assert_eq!(why_not("mkv", Some(&pr(MKV, "h264", "aac"))), "MKV container");
        assert_eq!(why_not("mp4", Some(&pr(MP4, "hevc", "aac"))), "HEVC video");
        assert_eq!(why_not("mp4", Some(&pr(MP4, "h264", "ac3"))), "AC3 audio");
        assert_eq!(why_not("mkv", Some(&pr(MKV, "hevc", "dts"))), "MKV container, HEVC video, DTS audio");
        assert_eq!(why_not("webm", Some(&pr(MP4, "vp9", "opus"))), "WEBM container");
        assert_eq!(why_not("mp4", Some(&Probe { pix: "yuv420p10le".into(), ..pr(MP4, "h264", "aac") })), "H264 video");
        assert_eq!(why_not("mp4", Some(&pr(MP4, "", "aac"))), "no video");
        // without ffprobe only the extension counts
        assert_eq!(why_not("mp4", None), "");
        assert_eq!(why_not("avi", None), "AVI container");
    }

    #[test]
    fn probe_is_read_from_ffprobe_json() {
        let j = r#"{"streams":[{"codec_name":"hevc","codec_type":"video","pix_fmt":"yuv420p10le"},{"codec_name":"ac3","codec_type":"audio"},{"codec_name":"subrip","codec_type":"subtitle"}],"format":{"format_name":"matroska,webm","duration":"3.006000"}}"#;
        assert_eq!(parse_probe(j), Some(Probe { container: MKV.into(), video: "hevc".into(), pix: "yuv420p10le".into(), audio: "ac3".into(), sub: "subrip".into(), secs: 3.006 }));
        assert_eq!(parse_probe("not json"), None);
    }

    #[test]
    fn ffmpeg_arguments() {
        let has = |a: &[String], s: &str| a.iter().any(|x| x == s);
        let pair = |a: &[String], k: &str, v: &str| a.windows(2).any(|w| w[0] == k && w[1] == v);
        let remux = args(&pr(MKV, "h264", "aac"), "in.mkv", "out.mp4.part", None);
        assert!(pair(&remux, "-c:v", "copy") && pair(&remux, "-c:a", "copy") && !has(&remux, "libx264") && !has(&remux, "-c:s"));
        let t = args(&pr(MKV, "hevc", "ac3"), "in.mkv", "out.mp4.part", None);
        assert!(pair(&t, "-c:v", "libx264") && pair(&t, "-crf", "20") && pair(&t, "-preset", "veryfast") && pair(&t, "-c:a", "aac") && pair(&t, "-i", "in.mkv"));
        assert_eq!(t.last().unwrap(), "out.mp4.part");
        assert!(pair(&t, "-f", "mp4") && pair(&t, "-progress", "pipe:1"));
        let mixed = args(&pr(MKV, "h264", "dts"), "in.mkv", "o", None);
        assert!(pair(&mixed, "-c:v", "copy") && pair(&mixed, "-c:a", "aac"), "only the audio is re-encoded");
        let s = args(&Probe { sub: "subrip".into(), ..pr(MKV, "h264", "aac") }, "in.mkv", "o", None);
        assert!(pair(&s, "-c:s", "mov_text") && pair(&s, "-map", "0:s:0"));
        let v = args(&Probe { sub: "ass".into(), ..pr(MKV, "h264", "aac") }, "in.mkv", "o", Some("w.vtt.part"));
        assert!(pair(&v, "-f", "webvtt") && v.last().unwrap() == "w.vtt.part", "the player reads its subtitles from a file beside the film");
        assert_eq!(args(&pr(MKV, "h264", "aac"), "in.mkv", "o", Some("w.vtt.part")).last().unwrap(), "o", "no words, no file");
        assert!(!has(&args(&Probe { sub: "hdmv_pgs_subtitle".into(), ..pr(MKV, "h264", "aac") }, "in.mkv", "o", None), "-c:s"), "a picture subtitle cannot be mov_text");
    }

    #[test]
    fn progress_lines() {
        assert_eq!(percent("out_time_us=5000000", 10.0), Some(50));
        assert_eq!(percent("out_time_us=99000000", 10.0), Some(99));
        assert_eq!(percent("out_time_us=N/A", 10.0), None);
        assert_eq!(percent("frame=3", 10.0), None);
        assert_eq!(percent("out_time_us=5000000", 0.0), Some(0));
    }

    #[test]
    fn output_names_never_hit_the_original() {
        let d = std::env::temp_dir().join(format!("life-os-conv-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        assert_eq!(out_path(&d.join("Heat.mkv")), d.join("Heat.mp4"));
        assert_eq!(out_path(&d.join("Heat.mp4")), d.join("Heat (playable).mp4"));
        fs::write(d.join("Heat.mp4"), b"x").unwrap();
        assert_eq!(out_path(&d.join("Heat.mov")), d.join("Heat (playable).mp4"));
        assert!(allowed(&d, &text(&d.join("Heat.mp4"))).is_err(), "outside Movies and Series");
        fs::create_dir_all(d.join("Movies")).unwrap();
        fs::write(d.join("Movies/a.mkv"), b"x").unwrap();
        fs::write(d.join("Movies/b.txt"), b"x").unwrap();
        assert!(allowed(&d, &text(&d.join("Movies/a.mkv"))).is_ok());
        assert!(allowed(&d, &text(&d.join("Movies/b.txt"))).is_err());
        assert!(allowed(&d, &text(&d.join("Movies/../Heat.mp4"))).is_err());
        fs::write(d.join("Movies/a.mp4.part"), b"x").unwrap();
        fs::write(d.join("Movies/c.mp4.part"), b"x").unwrap(); // not made from a video here: a download, kept
        clean_parts(&d);
        assert!(!d.join("Movies/a.mp4.part").exists() && d.join("Movies/a.mkv").exists() && d.join("Movies/c.mp4.part").exists());
        // The copy of an MP4, and of a video from YouTube, is found too; a download of yt-dlp stays.
        fs::create_dir_all(d.join("YouTube")).unwrap();
        for f in ["Movies/m.mp4", "Movies/m (playable).mp4.part", "Movies/a.vtt.part", "YouTube/y.webm", "YouTube/y.mp4.part", "YouTube/z.webp", "YouTube/z.mp4.part", "Movies/m.mp4.part"] { fs::write(d.join(f), b"x").unwrap(); }
        clean_parts(&d);
        for (f, stays) in [("Movies/m (playable).mp4.part", false), ("Movies/a.vtt.part", false), ("YouTube/y.mp4.part", false), ("YouTube/z.mp4.part", true), ("Movies/m.mp4.part", true), ("Movies/m.mp4", true), ("YouTube/y.webm", true)] { assert_eq!(d.join(f).exists(), stays, "{f}"); }
        // The next start goes on with those that are not done.
        fs::write(d.join("Movies/done.mkv"), b"x").unwrap();
        fs::write(d.join("Movies/done.mp4"), b"x").unwrap();
        let list = serde_json::to_string(&["Movies/a.mkv", "Movies/done.mkv", "Movies/m.mp4", "Movies/gone.mkv", "b.mkv"].map(|f| text(&d.join(f)))).unwrap();
        assert_eq!(undone(&d, &list).iter().map(|f| stem(f)).collect::<Vec<_>>(), ["a", "m"]);
        assert!(undone(&d, "not a list").is_empty());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn cancel_takes_one_or_all() {
        let made = || Q { queue: ["b", "c"].map(PathBuf::from).into(), cur: Some(("a".into(), 5)), running: true, cancel: false, failed: vec![], done: vec![] };
        for (path, left, stops) in [(Some("a"), 2, true), (Some("b"), 1, false), (None, 0, true)] {
            let mut g = made();
            drop_from(&mut g, path);
            assert_eq!((g.queue.len(), g.cancel), (left, stops), "{path:?}");
        }
    }

    #[test]
    fn a_reader_that_hangs_is_ended() {
        let run = |line: &str, ms: u64| { let mut c = Command::new("cmd"); c.args(["/c", line]); within(c, Duration::from_millis(ms)) };
        assert_eq!(run("echo hi", 20_000).unwrap().map(|b| String::from_utf8_lossy(&b).trim().to_string()), Some("hi".into()));
        let t = Instant::now();
        assert_eq!(run("for /L %i in (0,0,1) do @rem", 300), Err(()));
        assert!(t.elapsed() < Duration::from_secs(10));
    }
}
