//! A shorter or smaller copy of a clip, made by ffmpeg. It is saved beside the original as `<name> (edited).mp4`, with the time of the
//! original, which is only read. The copy is made in this PC's app data first, so a stop or a crash leaves nothing among the clips.

use crate::convert::{audio_ok, percent, run_probe, tool, video_ok, Probe, NO_WINDOW, ONE_FILE};
use crate::library::{claim, free_name, move_file, stem, text, thumbs_dir};
use crate::youtube::Leash;
use serde::Deserialize;
use std::io::{BufRead, BufReader, Read};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering::Relaxed};
use std::sync::Mutex;
use std::{fs, thread};

type R<T> = Result<T, String>;
/// A game that runs meanwhile keeps the processor.
const BELOW_NORMAL: u32 = 0x0000_4000;
const LEAST: f64 = 0.5; // seconds

/// `side`: the short side of the picture in pixels at most, 0 for as it is. `frame`: x, y, width and height of what stays, 0 to 1.
#[derive(Deserialize, Debug, Clone, Default)]
pub struct Want { from: f64, to: f64, side: u32, frame: Option<[f64; 4]> }

/// The part of the clip that is asked for, inside its real length.
fn part(w: &Want, secs: f64) -> R<(f64, f64)> {
    if !w.from.is_finite() || !w.to.is_finite() { return Err("Choose where the clip starts and ends.".into()); }
    let (from, to) = (w.from.max(0.0), if secs > 0.0 { w.to.min(secs) } else { w.to });
    if to - from < LEAST { return Err("Keep at least half a second.".into()); }
    Ok((from, to))
}

/// Every argument for ffmpeg. The picture is only copied when nothing but the end goes: a copy can start at a key picture alone, up to
/// two seconds beside the place he chose.
fn args(p: &Probe, w: &Want, (from, to): (f64, f64), input: &str, out: &str) -> Vec<String> {
    let mut a: Vec<String> = ["-nostdin", "-v", "error", "-y"].iter().chain(&ONE_FILE).map(|s| s.to_string()).collect();
    let mut add = |s: &[&str]| a.extend(s.iter().map(|s| s.to_string()));
    if from > 0.05 { add(&["-ss", &format!("{from:.3}")]); }
    add(&["-i", input, "-t", &format!("{:.3}", to - if from > 0.05 { from } else { 0.0 }), "-map", "0:v:0", "-map", "0:a?"]);
    let mut change = vec![];
    if let Some([x, y, fw, fh]) = w.frame { change.push(format!("crop=w='trunc(iw*{fw:.5}/2)*2':h='trunc(ih*{fh:.5}/2)*2':x='iw*{x:.5}':y='ih*{y:.5}'")); }
    // Never larger than it is, and both sides even: H.264 takes no other.
    if w.side > 0 { let s = w.side; change.push(format!("scale=w='if(gte(iw,ih),-2,trunc(min(iw,{s})/2)*2)':h='if(gte(iw,ih),trunc(min(ih,{s})/2)*2,-2)'")); }
    if from <= 0.05 && change.is_empty() && video_ok(p) { add(&["-c:v", "copy"]); }
    else {
        change.push("scale=trunc(iw/2)*2:trunc(ih/2)*2".into());
        add(&["-vf", &change.join(","), "-c:v", "libx264", "-crf", "19", "-preset", "veryfast", "-pix_fmt", "yuv420p"]);
    }
    if from <= 0.05 && audio_ok(p) { add(&["-c:a", "copy"]); } else { add(&["-c:a", "aac", "-b:a", "192k"]); }
    add(&["-map_metadata", "0", "-movflags", "+faststart", "-f", "mp4", "-progress", "pipe:1", "-nostats", out]);
    a
}

fn fair(f: &Option<[f64; 4]>) -> bool { f.is_none_or(|[x, y, w, h]| [x, y, w, h].iter().all(|n| (0.0..=1.0).contains(n)) && w >= 0.02 && h >= 0.02 && x + w <= 1.001 && y + h <= 1.001) }

static ONE: Mutex<()> = Mutex::new(());
static STOP: AtomicBool = AtomicBool::new(false);
static PCT: AtomicU8 = AtomicU8::new(0);

/// Makes the copy and says where it stands. `tmp` holds it until it is whole.
fn make(file: &Path, w: &Want, tmp: &Path) -> R<PathBuf> {
    if !fair(&w.frame) { return Err("Choose a part of the picture.".into()); }
    let ff = tool("ffmpeg").ok_or("ffmpeg was not found. Install it with: winget install Gyan.FFmpeg")?;
    let p = run_probe(file).map_err(|()| "Reading this clip took too long. Try again.")?.filter(|p| !p.video.is_empty()).ok_or("This clip cannot be read.")?;
    let span = part(w, p.secs)?;
    let words = |e: std::io::Error| format!("The clip was not saved: {e}");
    let md = fs::metadata(file).map_err(words)?;
    let dir = file.parent().ok_or("No folder")?;
    fs::create_dir_all(tmp).map_err(words)?;
    let half = tmp.join("clip-edit.part"); // one job at a time, and what a crash left is written over
    let mut child = Command::new(ff).args(args(&p, w, span, &text(file), &text(&half))).creation_flags(NO_WINDOW | BELOW_NORMAL)
        .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| format!("ffmpeg did not start: {e}"))?;
    let _leash = Leash::on(&child); // it ends with Life OS
    let err = child.stderr.take().map(|mut s| thread::spawn(move || { let mut b = String::new(); let _ = s.read_to_string(&mut b); b }));
    for line in BufReader::new(child.stdout.take().ok_or("No answer from ffmpeg")?).lines().map_while(Result::ok) {
        if STOP.load(Relaxed) { let _ = child.kill(); break; }
        if let Some(n) = percent(&line, span.1 - span.0) { PCT.store(n, Relaxed); }
    }
    let ok = child.wait().is_ok_and(|s| s.success());
    let said = err.and_then(|h| h.join().ok()).unwrap_or_default();
    let go = || -> R<PathBuf> {
        if STOP.load(Relaxed) { return Err("Stopped".into()); }
        if !ok { return Err(format!("The clip was not saved. {}", said.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or_default().chars().take(200).collect::<String>())); }
        let f = fs::File::options().write(true).open(&half).map_err(words)?;
        f.set_times(crate::cut::times(&md)).and_then(|()| f.sync_all()).map_err(words)?;
        drop(f);
        let name = format!("{} (edited).mp4", plain(&stem(file)));
        for _ in 0..20 {
            let to = free_name(dir, &name);
            match if tmp == dir { claim(&half, &to) } else { move_file(&half, &to) } { Ok(()) => return Ok(to), Err(_) if to.exists() => {} Err(e) => return Err(words(e)) }
        }
        Err("The clip was not saved: no free name".into())
    };
    go().inspect_err(|_| { let _ = fs::remove_file(&half); })
}

/// The name without the mark of an earlier edit: `a (edited) (2)` is `a`.
fn plain(name: &str) -> &str {
    let bare = name.strip_suffix(')').and_then(|n| n.rsplit_once(" (")).filter(|(_, n)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())).map_or(name, |(n, _)| n);
    bare.strip_suffix(" (edited)").unwrap_or(name)
}

/// Saves a shorter or smaller copy of a clip and gives its path. It takes as long as ffmpeg needs; `clip_edit_pct` says how far it is.
#[tauri::command(async)]
pub fn clip_edit(path: String, want: Want) -> R<String> {
    let file = crate::captures::find("clips", &[path])?.remove(0).1;
    let _one = ONE.try_lock().map_err(|_| "Another clip is being saved. Wait until it is done.")?;
    STOP.store(false, Relaxed);
    PCT.store(0, Relaxed);
    make(&file, &want, &thumbs_dir()).map(|p| text(&p))
}
#[tauri::command]
pub fn clip_edit_pct() -> u8 { PCT.load(Relaxed) }
#[tauri::command]
pub fn clip_edit_stop() { STOP.store(true, Relaxed); }

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, SystemTime};

    fn h264() -> Probe { Probe { container: "mov,mp4".into(), video: "h264".into(), pix: "yuv420p".into(), audio: "aac".into(), sub: String::new(), secs: 30.0 } }
    fn said(w: &Want) -> String { args(&h264(), w, part(w, 30.0).unwrap(), "in.mp4", "out.part").join(" ") }

    #[test]
    fn only_a_new_end_is_copied_and_all_else_is_made_anew() {
        let end = said(&Want { from: 0.0, to: 12.0, ..Default::default() });
        assert!(end.contains("-t 12.000") && end.contains("-c:v copy") && end.contains("-c:a copy") && !end.contains("-ss"), "{end}");
        let both = said(&Want { from: 3.5, to: 99.0, ..Default::default() });
        assert!(both.contains("-ss 3.500 -i in.mp4 -t 26.500") && both.contains("libx264") && both.contains("-c:a aac"), "{both}");
        let small = said(&Want { from: 0.0, to: 30.0, side: 720, frame: Some([0.25, 0.0, 0.5, 1.0]) });
        assert!(small.contains("crop=") && small.contains("min(ih,720)") && small.contains("-c:a copy"), "{small}");
        assert!(part(&Want { from: 5.0, to: 5.2, ..Default::default() }, 30.0).is_err() && part(&Want { from: f64::NAN, to: 5.0, ..Default::default() }, 30.0).is_err());
        assert!(fair(&None) && fair(&Some([0.2, 0.0, 0.8, 1.0])) && !fair(&Some([0.5, 0.0, 0.8, 1.0])) && !fair(&Some([0.0, 0.0, f64::NAN, 1.0])));
        assert_eq!((plain("a"), plain("a (edited)"), plain("a (edited) (3)"), plain("a (2)")), ("a", "a", "a", "a (2)"));
    }

    /// With a made-up film. Skipped where ffmpeg is missing.
    #[test]
    fn the_copy_has_the_length_and_the_shape_and_the_original_stays() {
        let Some(ff) = tool("ffmpeg") else { return };
        let d = std::env::temp_dir().join(format!("lifeos-clipedit-{}", std::process::id()));
        fs::create_dir_all(d.join("tmp")).unwrap();
        let a = d.join("Tiny Game 2026-11-30 20-00-00.mp4");
        let made = Command::new(ff).args(["-v", "error", "-nostdin", "-f", "lavfi", "-i", "testsrc=size=640x360:rate=30:duration=4", "-f", "lavfi", "-i", "sine=duration=4", "-c:v", "libx264", "-pix_fmt", "yuv420p", "-g", "60", "-c:a", "aac"]).arg(&a).creation_flags(NO_WINDOW).status();
        assert!(made.is_ok_and(|s| s.success()));
        let then = SystemTime::UNIX_EPOCH + Duration::from_secs(1_600_000_000);
        fs::File::options().write(true).open(&a).unwrap().set_modified(then).unwrap();
        let was = fs::read(&a).unwrap();
        let size = |f: &Path| { let o = Command::new(tool("ffprobe").unwrap()).args(["-v", "error", "-select_streams", "v", "-show_entries", "stream=width,height", "-of", "csv=p=0"]).arg(f).output().unwrap(); String::from_utf8_lossy(&o.stdout).trim().to_string() };
        let go = |w: Want| make(&a, &w, &d.join("tmp")).unwrap();
        let one = go(Want { from: 1.0, to: 2.5, side: 180, frame: None });
        assert_eq!((one.file_name().unwrap().to_string_lossy().as_ref(), size(&one).as_str()), ("Tiny Game 2026-11-30 20-00-00 (edited).mp4", "320,180"));
        assert!((crate::convert::seconds(&one).unwrap() - 1.5).abs() < 0.15);
        // upright, a third of the width, and not made larger than it is
        let two = go(Want { from: 0.0, to: 4.0, side: 1080, frame: Some([0.34, 0.0, 0.3164, 1.0]) });
        assert_eq!(size(&two), "202,360");
        let three = go(Want { from: 0.0, to: 2.0, side: 0, frame: None });
        assert!((crate::convert::seconds(&three).unwrap() - 2.0).abs() < 0.15 && size(&three) == "640,360");
        assert_eq!((fs::read(&a).unwrap(), fs::metadata(&three).unwrap().modified().unwrap()), (was, then));
        assert!(three.to_string_lossy().ends_with("(edited) (3).mp4"));
        assert_eq!(fs::read_dir(d.join("tmp")).unwrap().count(), 0);
        let _ = fs::remove_dir_all(&d);
    }
}
