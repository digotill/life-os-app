//! Skip the intro. Episodes of one season start with the same music: the sound of this episode and of the one beside it is
//! compared here, on this computer. ffmpeg gives a fingerprint of the first ten minutes, about eight numbers a second, and the
//! longest part that both have is the intro. Nothing leaves the computer and no video is changed.

use crate::convert::{allowed, tool, NO_WINDOW, ONE_FILE};
use crate::library::{cloud_only, kids, media_dir, mtime, stem, text, thumb_key};
use std::collections::{HashMap, HashSet};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::{cmp::Reverse, fs};

const STEP: f64 = 4096.0 / 3.0 / 11025.0; // seconds from one number of a fingerprint to the next
const BELOW_NORMAL: u32 = 0x4000; // the video that plays goes first

/// The fingerprint of the first ten minutes. None without ffmpeg, without sound, and with an ffmpeg that cannot make one.
fn print(p: &Path) -> Option<Vec<u32>> {
    let o = Command::new(tool("ffmpeg")?).args(["-v", "error", "-t", "600"]).args(ONE_FILE).arg("-i").arg(p).args(["-map", "0:a:0", "-f", "chromaprint", "-fp_format", "raw", "-"])
        .creation_flags(NO_WINDOW | BELOW_NORMAL).stdin(Stdio::null()).output().ok()?;
    (o.status.success() && !o.stdout.is_empty()).then(|| o.stdout.chunks_exact(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect())
}

/// Steady noise in both episodes fits here and there. At its two ends a part must fit at least two times out of three.
fn ends(mut run: &[usize]) -> &[usize] {
    while run.len() > 16 && run[16] - run[0] > 24 { run = &run[1..]; }
    while run.len() > 16 && run[run.len() - 1] - run[run.len() - 17] > 24 { run = &run[..run.len() - 1]; }
    run
}

/// The longest part of `a` that `b` has too, in seconds of `a`: 15 seconds to two and a half minutes. Shorter is a jingle, longer is the same film.
fn shared(a: &[u32], b: &[u32]) -> Option<(f64, f64)> {
    let mut at: HashMap<u32, Vec<usize>> = HashMap::new();
    for (j, v) in b.iter().enumerate() { at.entry(*v).or_default().push(j); }
    // Equal numbers vote for how far the one lies behind the other. A number that is everywhere, such as silence, has no vote.
    let mut votes: HashMap<isize, usize> = HashMap::new();
    for (i, v) in a.iter().enumerate() {
        for j in at.get(v).filter(|l| l.len() <= 20).into_iter().flatten() { *votes.entry(i as isize - *j as isize).or_default() += 1; }
    }
    let mut shifts: Vec<_> = votes.into_iter().collect();
    shifts.sort_by_key(|(s, n)| (Reverse(*n), *s));
    let good = |run: &[usize]| {
        let (s, e) = (*run.first()?, *run.last()?);
        let secs = (e - s) as f64 * STEP;
        let kinds = run.iter().map(|i| a[*i]).collect::<HashSet<_>>().len();
        ((15.0..=150.0).contains(&secs) && run.len() * 10 >= (e - s) * 6 && kinds * 4 >= run.len()).then_some((s, e))
    };
    let mut best: Option<(usize, usize)> = None;
    for (shift, _) in shifts.into_iter().take(5) {
        let mut run: Vec<usize> = vec![];
        let mut runs = vec![];
        for i in 0..a.len() {
            let Some(v) = i.checked_add_signed(-shift).and_then(|j| b.get(j)) else { continue };
            if (a[i] ^ v).count_ones() > 4 { continue; } // the same sound in another file: 32 bits, a few of them other
            if run.last().is_some_and(|l| i - l > 28) { runs.push(std::mem::take(&mut run)); } // 3.5 seconds of something else
            run.push(i);
        }
        runs.push(run);
        for (s, e) in runs.iter().filter_map(|r| good(ends(r))) { if best.is_none_or(|(x, y)| e - s > y - x) { best = Some((s, e)); } }
    }
    best.map(|(s, e)| (s as f64 * STEP, e as f64 * STEP))
}

/// The episodes to compare with: the next one, then the one before, in the same folder. One that is only in the cloud is
/// left alone, and so is the playable copy of this same episode.
fn beside(p: &Path) -> Vec<PathBuf> {
    let name = |f: &Path| stem(f).trim_end_matches(" (playable)").to_lowercase();
    let video = |f: &Path| f.extension().and_then(|e| e.to_str()).is_some_and(|e| ["mkv", "mp4", "m4v", "webm", "avi", "mov"].contains(&e.to_lowercase().as_str()));
    let v: Vec<PathBuf> = kids(p.parent().unwrap_or(p)).into_iter().filter(|k| k.md.is_file() && video(&k.path) && !cloud_only(&k.md)).map(|k| k.path).collect();
    let mine = name(p);
    let Some(i) = v.iter().position(|f| name(f) == mine) else { return vec![] };
    [v[i..].iter().find(|f| name(f) != mine), v[..i].last()].into_iter().flatten().cloned().collect()
}

/// Where the intro of an episode starts and ends, in seconds. Kept in a small file, so the sound is read once for each episode.
#[tauri::command(async)]
pub fn intro_find(path: String) -> Result<Option<(f64, f64)>, String> {
    let (media, p) = (media_dir(), PathBuf::from(&path));
    let p = allowed(&media, &text(&p))?;
    if !["Series", "Anime"].iter().any(|d| p.starts_with(media.join(d))) { return Ok(None); }
    let md = fs::metadata(&p).map_err(|e| e.to_string())?;
    let near = beside(&p);
    if near.is_empty() || cloud_only(&md) || tool("ffmpeg").is_none() { return Ok(None); }
    static ONE: Mutex<()> = Mutex::new(()); // one at a time, also when he runs through the episodes
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let dir = PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join(r"LifeOSDesktop\intro");
    let names: Vec<String> = std::iter::once(&p).chain(&near).map(|f| text(f)).collect();
    let kept = dir.join(format!("{}.json", thumb_key(&names.join("|"), md.len(), mtime(&md)))); // a new episode beside it asks again
    if let Some(v) = fs::read_to_string(&kept).ok().and_then(|t| serde_json::from_str(&t).ok()) { return Ok(v); }
    if crate::apps::win::saver() { return Ok(None); } // battery saver: the next time it opens
    let Some(mine) = print(&p) else { return Ok(None) };
    let found = near.iter().find_map(|f| shared(&mine, &print(f)?));
    if fs::create_dir_all(&dir).is_ok() { let _ = fs::write(&kept, serde_json::to_string(&found).unwrap_or_default()); }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Numbers that look like sound: always the same for one seed.
    fn sound(seed: u32, n: usize) -> Vec<u32> {
        let mut x = seed.wrapping_mul(2_654_435_761) | 1;
        (0..n).map(|_| { x ^= x << 13; x ^= x >> 17; x ^= x << 5; x }).collect()
    }
    fn near(got: Option<(f64, f64)>, s: usize, e: usize) -> bool { got.is_some_and(|g| (g.0 - s as f64 * STEP).abs() < 1.0 && (g.1 - e as f64 * STEP).abs() < 1.0) }

    #[test]
    fn the_same_music_is_found_at_its_own_place_in_each_episode() {
        let song = sound(7, 700);
        let a = [sound(1, 500), song.clone(), sound(2, 900)].concat();
        let b = [sound(3, 90), song.iter().map(|v| v ^ 0b101).collect(), sound(4, 1500)].concat(); // another file: not the same to the bit
        let exact = [sound(3, 90), song, sound(4, 1500)].concat();
        assert!(near(shared(&a, &exact), 500, 1199), "{:?}", shared(&a, &exact));
        assert!(near(shared(&exact, &a), 90, 789), "{:?}", shared(&exact, &a));
        assert!(shared(&a, &b).is_none_or(|g| (g.0 - 500.0 * STEP).abs() < 1.0));
    }

    #[test]
    fn no_intro_silence_and_the_same_film_give_no_button() {
        assert_eq!(shared(&sound(1, 2000), &sound(2, 2000)), None);
        assert_eq!(shared(&[vec![9; 400], sound(1, 900)].concat(), &[vec![9; 500], sound(2, 900)].concat()), None, "silence");
        assert_eq!(shared(&sound(1, 2000), &sound(1, 2000)), None, "the same film twice");
        assert_eq!(shared(&[sound(5, 60), sound(1, 900)].concat(), &[sound(5, 60), sound(2, 900)].concat()), None, "a jingle of 7 seconds");
        assert_eq!(shared(&[], &sound(1, 9)), None);
    }

    /// With real sound, when ffmpeg is on this computer: the same tune at 40 and at 10 seconds, with other noise around it.
    #[test]
    fn ffmpeg_gives_a_fingerprint_that_fits() {
        let Some(ff) = tool("ffmpeg") else { return };
        let d = std::env::temp_dir().join(format!("lifeos-intro-{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        let tune = "aevalsrc='0.3*sin(2*PI*t*(220+40*mod(floor(t*2)*7,13)))+0.2*sin(2*PI*t*(330+30*mod(floor(t*3)*5,17)))':s=22050:d=30";
        let make = |name: &str, before: u32, seed: u32| {
            let p = d.join(name);
            let noise = |secs: u32, s: u32| format!("anoisesrc=d={secs}:r=22050:a=0.3:c=pink:s={s}");
            let ok = Command::new(&ff).args(["-v", "error", "-y", "-f", "lavfi", "-i", &noise(before, seed), "-f", "lavfi", "-i", tune, "-f", "lavfi", "-i", &noise(60, seed + 1), "-filter_complex", "[0][1][2]concat=n=3:v=0:a=1", "-c:a", "aac"]).arg(&p)
                .creation_flags(NO_WINDOW).stdin(Stdio::null()).status().unwrap().success();
            assert!(ok);
            p
        };
        let (a, b) = (make("E1.mp4", 40, 1), make("E2.mp4", 10, 5));
        let Some(pa) = print(&a) else { return }; // an ffmpeg that cannot make fingerprints
        let got = shared(&pa, &print(&b).unwrap());
        assert!(got.is_some_and(|(s, e)| (s - 40.0).abs() < 4.0 && (e - 70.0).abs() < 4.0), "{got:?}");
        fs::write(d.join("E1.mkv"), "").unwrap(); // the file E1.mp4 was made from
        fs::write(d.join("E1.vtt"), "").unwrap();
        assert_eq!(beside(&a), vec![d.join("E2.mp4")]);
        assert_eq!(beside(&b), vec![d.join("E1.mp4")]);
        let _ = fs::remove_dir_all(&d);
    }
}
