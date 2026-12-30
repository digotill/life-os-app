//! Photos sorted from the Google Takeout export, in 02_Files\Pictures\Photos\YYYY\YYYY-MM.
//! Flagged files wait in Photos\_review\<reason>, listed in review.md as `- <reason>/<file> · <target path>`.
//! "Keep" moves a file to its target path; "Recycle" sends it to the Windows Recycle Bin. Nothing is hard deleted.

use crate::library::{clip, kids, Clip, Kid, cloud_only, free_name, inside, keep_parts, key_ok, title_of, move_file, mtime, rel, stem, text, thumb_key, thumbs_dir, with_thumbs};
use crate::previews::{part_of, patient, put, there, SIDE};
use crate::convert::{tool, NO_WINDOW, ONE_FILE};
use crate::notes::{item, read, root, saving, write_atomic};
use serde::{Deserialize, Serialize};
use std::process::{Command, Stdio};
use std::os::windows::process::CommandExt;
use std::path::{Component, Path, PathBuf};
use std::{fs, io::Write};
use tauri::Manager;

type R<T> = Result<T, String>;

pub(crate) const KINDS: &[&str] = &["jpg", "jpeg", "png", "webp", "gif", "avif", "bmp", "heic", "heif", "mp4", "m4v", "mov", "webm"];

/// A flagged file: `rel` is `<reason>/<file>`, `clip.game` the reason.
#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct Flagged { #[serde(flatten)] pub clip: Clip, pub rel: String, pub target: String }

/// `library` is newest month first, `clip.game` the month `YYYY-MM`. `mark` names just this list: the page sends it back,
/// and hears "same" as long as the folder still gives the same one. The saved scan has none, it is made from its bytes.
#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct Photos { pub root: String, pub library: Vec<Clip>, pub review: Vec<Flagged>, #[serde(default, skip_serializing_if = "String::is_empty")] pub mark: String }

pub(crate) fn photos_dir() -> PathBuf { root().ancestors().nth(2).map(Path::to_path_buf).unwrap_or_default().join(r"02_Files\Pictures\Photos") }

fn photo(game: &str, k: &Kid) -> Option<Clip> {
    let ext = k.path.extension()?.to_str()?.to_lowercase();
    (k.md.is_file() && KINDS.contains(&ext.as_str())).then(|| clip(game.into(), k))
}

/// Every photo and video under `YYYY\YYYY-MM`, newest month first. `_review` is not part of the library.
pub fn scan_library(dir: &Path) -> Vec<Clip> {
    let mut out = vec![];
    let folders = |d: &Path| kids(d).into_iter().rev().filter(|k| k.md.is_dir()).map(|k| k.path);
    for y in folders(dir).filter(|y| y.file_name().is_some_and(|n| n.len() == 4 && n.to_string_lossy().bytes().all(|b| b.is_ascii_digit()))) {
        for m in folders(&y) {
            let month = m.file_name().unwrap_or_default().to_string_lossy().into_owned();
            out.extend(kids(&m).iter().filter_map(|f| photo(&month, f)));
        }
    }
    out
}

/// How many folders the months are, and when one of them last got or lost a file. It costs one look at each folder, none at a file.
pub(crate) fn stamp() -> (usize, Option<std::time::SystemTime>) {
    let years = fs::read_dir(photos_dir()).into_iter().flatten().flatten().filter(|y| y.file_name().len() == 4 && y.path().is_dir());
    let months = years.flat_map(|y| fs::read_dir(y.path()).into_iter().flatten().flatten().map(|m| m.path()));
    months.filter_map(|m| fs::metadata(m).ok().filter(fs::Metadata::is_dir)?.modified().ok()).fold((0, None), |(n, last), t| (n + 1, last.max(Some(t))))
}

/// `(reason/file, target)` for each line of review.md.
pub fn parse_review(text: &str) -> Vec<(String, String)> {
    text.lines().filter_map(|l| { let (rel, target) = item(l)?.split_once(" · ")?; Some((rel.trim().to_string(), target.trim().to_string())) }).collect()
}

/// The flagged files that are still in `_review`, in review.md order.
pub fn scan_review(dir: &Path, md: &str) -> Vec<Flagged> {
    parse_review(md).into_iter().filter_map(|(rel, target)| {
        let reason = rel.split_once('/')?.0.to_string();
        let path = safe_review(dir, &rel)?;
        Some(Flagged { clip: photo(&reason, &Kid { md: fs::metadata(&path).ok()?, path })?, rel, target })
    }).collect()
}

/// `_review\<reason>\<file>` for a `reason/file` key, only when it is a real file and has no `..` or drive.
fn safe_review(dir: &Path, rel: &str) -> Option<PathBuf> {
    let (a, b) = rel.split_once('/')?;
    let ok = |s: &str| !s.is_empty() && s != "." && !s.contains(['/', '\\', ':']) && s != "..";
    let p = dir.join("_review").join(a).join(b);
    (ok(a) && ok(b) && p.is_file()).then_some(p)
}

/// A target from review.md may go only inside Photos, never into `_review`.
fn safe_target(dir: &Path, t: &str) -> R<PathBuf> {
    let (p, n) = (PathBuf::from(t), |p: &Path| text(p).to_lowercase()); // Windows paths ignore case
    let (here, review) = (n(dir) + "/", n(&dir.join("_review")) + "/");
    if p.components().any(|c| matches!(c, Component::ParentDir)) || !n(&p).starts_with(&here) || n(&p).starts_with(&review) || p.file_name().is_none() {
        return Err(format!("That path is not inside Photos: {t}"));
    }
    Ok(p)
}

/// Keeps each `reason/file`: it moves to its target. Returns review.md without the lines of those that moved, how many
/// did and the first error. One that goes to the bin keeps its line, so it shows again when it comes back from there.
pub fn act(dir: &Path, md: &str, rels: &[String]) -> (String, usize, Option<String>) {
    let lines = parse_review(md);
    let (mut done, mut first_err, mut n) = (vec![], None, 0);
    for rel in rels {
        let r = (|| {
            let p = safe_review(dir, rel).ok_or_else(|| format!("Not a flagged file: {rel}"))?;
            let target = lines.iter().find(|(r, _)| r == rel).map(|(_, t)| safe_target(dir, t)).ok_or("No target in review.md")??;
            let to_dir = target.parent().ok_or("No folder")?;
            fs::create_dir_all(to_dir).map_err(|e| e.to_string())?;
            let to = free_name(to_dir, &target.file_name().unwrap_or_default().to_string_lossy());
            move_file(&p, &to).map_err(|e| format!("Could not move it: {e}"))
        })();
        match r { Ok(()) => { n += 1; done.push(rel.as_str()) } Err(e) => { first_err.get_or_insert(e); } }
    }
    let left: Vec<&str> = md.lines().filter(|l| !item(l).and_then(|i| i.split_once(" · ")).is_some_and(|(r, _)| done.contains(&r.trim()))).collect();
    let mut s = left.join("\n");
    s.push('\n');
    (s, n, first_err)
}

pub(crate) fn cache_file() -> PathBuf { thumbs_dir().with_file_name("photos-scan.json") }
fn save_cache(f: &Path, p: &Photos) {
    if let Ok(j) = serde_json::to_vec(p) { let _ = crate::notes::write_whole(f, |to| to.write_all(&j).map_err(|e| e.to_string())); }
}

fn mark(json: &[u8]) -> String {
    use std::hash::Hasher;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    h.write(json);
    format!("{:016x}", h.finish())
}

/// What a page hears of a new scan: all of it, or only what is not as in the list it has. To read 10 MB holds the window for
/// a quarter of a second, and after a deleted photo one line of them is another one.
#[derive(Serialize, Debug, PartialEq)]
#[serde(untagged)]
pub enum News { All(Photos), Few(Few) }
/// First `gone` leaves the old list, then each of `came` goes to its place in the new one.
#[derive(Serialize, Debug, PartialEq)]
pub struct Few { pub mark: String, pub gone: Vec<String>, pub came: Vec<(usize, Clip)>, pub review: Vec<Flagged> }

/// None when most of it changed, or when what stayed stands in another order.
fn few(old: &[Clip], new: &[Clip]) -> Option<(Vec<String>, Vec<(usize, Clip)>)> {
    let by = |l: &'_ [Clip]| l.iter().map(|c| (c.path.clone(), c.clone())).collect::<std::collections::HashMap<_, _>>();
    let (was, now) = (by(old), by(new));
    let (stays, stands) = (|c: &&Clip| now.get(&c.path) == Some(*c), |c: &&Clip| was.get(&c.path) == Some(*c));
    let gone: Vec<String> = old.iter().filter(|c| !stays(c)).map(|c| c.path.clone()).collect();
    let came: Vec<(usize, Clip)> = new.iter().enumerate().filter(|(_, c)| !stands(c)).map(|(i, c)| (i, c.clone())).collect();
    (gone.len() + came.len() <= 2000 && old.iter().filter(stays).map(|c| &c.path).eq(new.iter().filter(stands).map(|c| &c.path))).then_some((gone, came))
}

/// Saves the scan, gives it its mark, and says what is new to a page that has the list `known`. None: it has just this one. 30,000
/// photos are 10 MB, so an unchanged list is not sent again, and not written again either.
fn news(mut p: Photos, cache: &Path, known: Option<&str>) -> Option<News> {
    let Ok(json) = serde_json::to_vec(&p) else { return Some(News::All(p)) };
    let was = fs::read(cache).unwrap_or_default();
    if was != json { let _ = crate::notes::write_whole(cache, |to| to.write_all(&json).map_err(|e| e.to_string())); }
    p.mark = mark(&json);
    if known == Some(p.mark.as_str()) { return None; }
    let old = known.filter(|k| *k == mark(&was)).and_then(|_| serde_json::from_slice::<Photos>(&was).ok()).filter(|o| o.root == p.root);
    match old.and_then(|o| few(&o.library, &p.library)) {
        Some((gone, came)) => Some(News::Few(Few { mark: p.mark, gone, came, review: p.review })),
        None => Some(News::All(p)),
    }
}

/// The page may load the library, `_review` and the previews, never `_private`: hidden photos are allowed one by one while it is open.
pub(crate) fn allow(app: &tauri::AppHandle) {
    let s = app.asset_protocol_scope();
    for d in fs::read_dir(photos_dir()).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir() && p.file_name().is_some_and(|n| n != "_private")) {
        let _ = s.allow_directory(&d, true);
    }
    if thumbs_dir().is_dir() { let _ = s.allow_directory(thumbs_dir(), true); }
}

/// Files inside Photos but not in `_private`, so no command but the PIN-checked ones can reach a hidden photo.
pub(crate) fn library_files(paths: &[String]) -> R<Vec<PathBuf>> {
    let dir = photos_dir();
    let files = inside(&dir, paths)?;
    // Windows paths ignore case, so `_PRIVATE` is the same folder
    if files.iter().any(|f| text(f.strip_prefix(&dir).unwrap_or(f)).to_lowercase().starts_with("_private/")) { return Err("That photo is in the private folder".into()); }
    Ok(files)
}


/// Drops photos from the scan saved beside `thumbs`, so a hidden photo's name does not wait there for the next scan.
pub(crate) fn forget_cached(thumbs: &Path, files: &[PathBuf]) {
    let f = thumbs.with_file_name("photos-scan.json");
    let Some(mut p) = fs::read(&f).ok().and_then(|b| serde_json::from_slice::<Photos>(&b).ok()) else { return };
    let gone: std::collections::HashSet<String> = files.iter().map(|p| text(p)).collect();
    p.library.retain(|c| !gone.contains(&c.path));
    p.review.retain(|f| !gone.contains(&f.clip.path));
    save_cache(&f, &p);
}

/// Takes photos out of a list that wait in `_private` at the same place, maybe with a number behind the name: hidden on
/// the other PC since the list was saved, or while it was made. Their files are gone from here, but the small copies on
/// this PC would still show them until the next scan is done.
fn drop_hidden(library: &mut Vec<Clip>, dir: &Path) {
    let at = |base: &Path, c: &Clip| {
        let (p, folder) = (PathBuf::from(rel(base, Path::new(&c.path)).to_lowercase()), |p: &Path| p.parent().map(text).unwrap_or_default());
        let (name, ext) = (crate::library::stem(&p), p.extension().unwrap_or_default().to_string_lossy().into_owned());
        let bare = name.strip_suffix(')').and_then(|n| n.rsplit_once(" (")).filter(|(_, n)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())).map_or(name.as_str(), |x| x.0);
        format!("{}/{bare}.{ext}", folder(&p))
    };
    let private = dir.join("_private");
    let hidden: std::collections::HashSet<String> = scan_library(&private).iter().map(|c| at(&private, c)).collect();
    if !hidden.is_empty() { library.retain(|c| !hidden.contains(&at(dir, c)) || Path::new(&c.path).is_file()); }
}

/// The last scan, read from disk in a moment, so the page can show something while a fresh scan runs. None before the first scan.
#[tauri::command(async)]
pub fn photos_cached(app: tauri::AppHandle) -> Option<Photos> {
    let json = fs::read(cache_file()).ok()?;
    let mut p: Photos = serde_json::from_slice(&json).ok()?;
    let (n, clean) = (p.library.len(), grey_gone().is_file());
    if !clean { drop_grey(&mut p, &thumbs_dir()); }
    drop_hidden(&mut p.library, &photos_dir());
    if clean && p.library.len() == n { p.mark = mark(&json); } // else it is not the list of the last scan any more
    allow(&app);
    Some(p)
}

/// The same in pieces, for the moment after the start: 30,000 photos in one answer held the window for 300 ms.
/// `first` reads the file, and that piece has the rest of the answer too. The piece that is not full is the last one. None: nothing is held.
#[tauri::command(async)]
pub fn photos_ready(app: tauri::AppHandle, first: bool) -> Option<Photos> {
    static HELD: std::sync::Mutex<Option<Photos>> = std::sync::Mutex::new(None);
    let mut held = HELD.lock().unwrap_or_else(|e| e.into_inner());
    if first { *held = photos_cached(app); }
    let part = piece(held.as_mut()?);
    if part.library.len() < PIECE { *held = None; }
    Some(part)
}
/// The page counts on the same number (readyPhotos in library.ts).
const PIECE: usize = 400;
/// Takes the next photos off the front of the list.
fn piece(p: &mut Photos) -> Photos {
    let library = p.library.drain(..PIECE.min(p.library.len())).collect();
    Photos { root: p.root.clone(), library, review: std::mem::take(&mut p.review), mark: p.mark.clone() }
}
/// The photos of the last scan, without the hidden ones. `fresh`: looks at the folder itself, as before the first scan.
pub(crate) fn kept_library(fresh: bool) -> Option<Vec<Clip>> {
    let saved = if fresh { None } else { fs::read(cache_file()).ok().and_then(|b| serde_json::from_slice::<Photos>(&b).ok()).map(|p| p.library) };
    let dir = photos_dir();
    let mut list = match saved { Some(l) => l, None if dir.is_dir() => scan_library(&dir), None => return None };
    drop_hidden(&mut list, &dir);
    Some(list)
}

/// Says that the first scan with the right previews is done, so they are not looked through again.
fn grey_gone() -> PathBuf { thumbs_dir().with_file_name("photos-grey.done") }

/// Older versions made the preview of some HEIC photos from a depth map. Takes those away, before a page can show and keep
/// them: it makes them again like any that is missing. False when one stayed, or with no photos, as when the folder is away.
fn drop_grey(p: &mut Photos, dir: &Path) -> bool {
    let (mut any, mut all) = (false, true);
    for c in p.library.iter_mut().chain(p.review.iter_mut().map(|f| &mut f.clip)) {
        any = true;
        if c.thumb.is_empty() || !heic(Path::new(&c.path)) { continue; }
        let f = dir.join(format!("{}.jpg", c.key));
        if fs::read(&f).is_ok_and(|b| !from_grey(&b)) { continue; }
        let _ = fs::remove_file(&f);
        all &= !f.exists();
        c.thumb.clear();
    }
    any && all
}

/// The key a preview file is named after; None for any other file.
fn preview_key(name: &str) -> Option<&str> { name.strip_suffix(".jpg").map(|n| n.split_once('-').filter(|(_, of)| *of == "full" || of.starts_with("face-")).map_or(n, |x| x.0)).filter(|k| key_ok(k)) }

/// Takes away the previews no picture, clip or video of the library has any more. One of a photo that was hidden on the other machine, or
/// moved before it was hidden, would else stay readable here. What went to the bin keeps its own for an hour. A half made one goes when it is an hour old.
fn sweep_previews(made: &[PathBuf], keys: &std::collections::HashSet<&str>) {
    let half = |f: &Path, n: &str| n.ends_with(".part.jpg") && fs::metadata(f).and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|e| e.as_secs() > 3600));
    let undo = crate::library::binned();
    for f in made {
        let Some(n) = f.file_name().and_then(|n| n.to_str()) else { continue };
        if preview_key(n).is_some_and(|k| !keys.contains(k) && !undo.contains(k)) || half(f, n) { let _ = fs::remove_file(f); }
    }
}

/// `mark`: of the list the page has. None: it is still the same one.
#[tauri::command(async)]
pub fn photos_scan(app: tauri::AppHandle, mark: Option<String>) -> Option<News> {
    crate::hide::recover(&crate::hide::Home::here());
    let dir = photos_dir();
    let t = thumbs_dir();
    let _ = fs::create_dir_all(&t);
    // Listed before the scan, so a preview made while it runs is not taken for an old one.
    let made: Vec<PathBuf> = fs::read_dir(&t).into_iter().flatten().flatten().map(|e| e.path()).collect();
    allow(&app);
    let there = there(&t);
    let review = read(&dir.join(r"_review\review.md")).unwrap_or_default();
    let (library, review) = (with_thumbs(scan_library(&dir), &t, &there), scan_review(&dir, &review));
    let mut p = Photos { root: text(&dir), review: review.into_iter().map(|mut f| { f.clip = with_thumbs(vec![f.clip], &t, &there).remove(0); f }).collect(), library, mark: String::new() };
    if !grey_gone().is_file() && drop_grey(&mut p, &t) { let _ = fs::write(grey_gone(), ""); }
    let keys: Vec<String> = p.library.iter().chain(p.review.iter().map(|f| &f.clip)).map(|c| c.key.clone()).collect();
    let news = {
        // One hidden while this ran, here or in the program with the window, goes out. A hide holds the same lock.
        let _saving = saving();
        drop_hidden(&mut p.library, &dir);
        news(p, &cache_file(), mark.as_deref())
    };
    if dir.is_dir() {
        let clips: Vec<Clip> = ["clips", "shots"].iter().flat_map(|k| crate::captures::all(k).unwrap_or_default().into_iter().flat_map(|f| f.scan(*k == "shots"))).collect();
        let videos = crate::library::video_keys(&crate::library::media_dir());
        sweep_previews(&made, &keys.iter().chain(&videos).map(String::as_str).chain(clips.iter().map(|c| c.key.as_str())).collect());
    }
    news
}

/// How long the films in Photos run, in seconds, by their key. Each is read once, and what was read is kept. One that is only in the cloud
/// is left out: to read it would download it.
#[tauri::command(async)]
pub fn photos_long() -> Vec<(String, u32)> { lengths(&kept_library(false).unwrap_or_default(), &thumbs_dir().with_file_name("film-lengths.json")) }
fn lengths(library: &[Clip], cache: &Path) -> Vec<(String, u32)> {
    let had: std::collections::HashMap<String, u32> = fs::read(cache).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    let now: std::collections::BTreeMap<&str, u32> = library.iter().filter(|c| crate::photoadd::film(Path::new(&c.path)))
        .filter_map(|c| Some((c.key.as_str(), match had.get(&c.key) { Some(n) => *n, None if c.cloud => return None, None => crate::photoadd::film_secs(Path::new(&c.path)).unwrap_or(0) }))).collect();
    if now.len() != had.len() || now.keys().any(|k| !had.contains_key(*k)) { if let Ok(j) = serde_json::to_vec(&now) { let _ = crate::notes::write_whole(cache, |to| to.write_all(&j).map_err(|e| e.to_string())); } }
    now.into_iter().filter(|x| x.1 > 0).map(|(k, n)| (k.to_string(), n)).collect()
}

/// Moves library photos to the bin. Every path must be a file inside Photos, else nothing moves. Returns their bin keys.
#[tauri::command(async)]
pub fn photos_recycle(paths: Vec<String>) -> R<Vec<String>> {
    crate::library::bin_shown(&photos_dir(), &library_files(&paths)?, "deleted in Life OS photos")
}

// ---- Previews: small JPEGs made by ffmpeg, cached under the thumbs folder ----

#[derive(Serialize)]
pub struct Preview { pub path: String, pub w: u32, pub h: u32 }

/// Where the first SOF marker of a JPEG stands.
fn frame_at(b: &[u8]) -> Option<usize> {
    let mut i = 2;
    while i + 9 < b.len() {
        if b[i] != 0xFF { i += 1; continue; }
        let m = b[i + 1];
        if (0xC0..=0xCF).contains(&m) && ![0xC4, 0xC8, 0xCC].contains(&m) {
            return Some(i);
        }
        match m {
            0xFF => i += 1,
            0x01 | 0xD0..=0xD8 => i += 2,
            _ => i += 2 + (usize::from(b[i + 2]) << 8 | usize::from(b[i + 3])),
        }
    }
    None
}

/// Width and height of a JPEG.
pub fn jpeg_size(b: &[u8]) -> Option<(u32, u32)> {
    let i = frame_at(b)?;
    Some((u32::from(b[i + 7]) << 8 | u32::from(b[i + 8]), u32::from(b[i + 5]) << 8 | u32::from(b[i + 6])))
}

/// Whether ffmpeg made this JPEG from a grey stream: its colour then has as many points as its light. From an iPhone's
/// colour picture, also of a black and white photo, it has a quarter of them.
fn from_grey(b: &[u8]) -> bool { frame_at(b).is_some_and(|i| b.get(i + 14).is_some_and(|colour| *colour == b[i + 11])) }

fn heic(p: &Path) -> bool { p.extension().is_some_and(|e| e.eq_ignore_ascii_case("heic") || e.eq_ignore_ascii_case("heif")) }

/// The pictures in a HEIC, from ffmpeg's file listing: the number, the size and whether it is grey, and whether it is the photo.
/// Without the tiles, which all have one size.
fn heic_streams(listing: &str) -> Vec<(u32, (u32, u32, bool), bool)> {
    let all: Vec<_> = listing.lines().filter_map(|l| {
        let l = l.trim_start();
        let n: u32 = l.strip_prefix("Stream #0:")?.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()?;
        if !l.contains("Video:") || l.contains("(dependent)") { return None; } // a tile, when ffmpeg names them
        let (w, h) = l.split(|c: char| c == ' ' || c == ',').filter_map(|t| { let (a, b) = t.split_once('x')?; Some((a.parse::<u32>().ok()?, b.split(|c: char| !c.is_ascii_digit()).next()?.parse::<u32>().ok()?)) }).find(|(w, h)| *w >= 16 && *h >= 16 && *h < 100_000)?; // not the 0x... of a codec tag
        Some((n, (w, h, l.split([' ', ',']).any(|t| t.starts_with("gray"))), l.contains("(default)")))
    }).collect();
    all.iter().filter(|a| all.iter().filter(|b| b.1 == a.1).count() == 1).copied().collect()
}

/// The photo itself, when it is one stream. None: it is a grid of tiles. A grey stream beside it is a depth map or a mask.
fn heic_whole(listing: &str) -> Option<u32> { heic_streams(listing).iter().find(|x| x.2).map(|x| x.0) }

/// The stream for a preview when the photo itself cannot be read: the small colour picture inside, else the photo when it is
/// one stream. It has 320 pixels.
pub fn heic_embedded(listing: &str) -> Option<u32> {
    heic_streams(listing).iter().filter(|(_, (w, h, grey), _)| !grey && *w <= 1000 && *h <= 1000).min_by_key(|x| x.1.0 * x.1.1).map(|x| x.0).or_else(|| heic_whole(listing))
}

/// Which grid of tiles is the photo: a grey helper picture can be a grid too.
fn heic_grid(listing: &str) -> usize { listing.lines().filter(|l| l.trim_start().starts_with("Stream group #0:")).position(|l| l.contains("(default)")).unwrap_or(0) }

/// `calm`: with the least priority Windows has, for work that nobody waits for.
fn ffmpeg(ff: &Path, args: &[&str], src: &Path, out: &Path, calm: bool) -> R<()> {
    let o = Command::new(ff).args(["-v", "error", "-nostdin", "-y"]).args(&args[..args.iter().position(|a| *a == "@in").unwrap_or(0)])
        .args(ONE_FILE).arg("-i").arg(src).args(&args[args.iter().position(|a| *a == "@in").map_or(0, |i| i + 1)..]).arg(out)
        .creation_flags(NO_WINDOW | if calm { 0x40 } else { 0x4000 }).stdin(Stdio::null()).output().map_err(|e| e.to_string())?; // IDLE_PRIORITY_CLASS, or BELOW_NORMAL: the page that scrolls goes first
    if o.status.success() && out.is_file() { Ok(()) } else { Err(format!("ffmpeg: {}", String::from_utf8_lossy(&o.stderr).lines().last().unwrap_or("failed"))) }
}

/// The preview, never larger than the picture, or with `full` the whole picture as a JPEG.
pub(crate) fn make_preview(src: &Path, out: &Path, full: bool, calm: bool) -> R<()> {
    let ext = src.extension().and_then(|e| e.to_str()).unwrap_or_default().to_lowercase();
    let part = part_of(out);
    if !full && ["png", "jpg", "jpeg"].contains(&ext.as_str()) && let Some(b) = crate::review::small(src, SIDE) { return fs::write(&part, b).map_err(|e| e.to_string()).and_then(|()| put(&part, out)); }
    let ff = tool("ffmpeg").ok_or("ffmpeg was not found. Install it with: winget install Gyan.FFmpeg")?;
    let fit = format!("scale='min({SIDE},iw)':'min({SIDE},ih)':force_original_aspect_ratio=decrease");
    let run = |args: &[&str]| ffmpeg(&ff, args, src, &part, calm);
    let r = if full {
        run(&["@in", "-frames:v", "1", "-q:v", "3"])
    } else if heic(src) {
        let listing = Command::new(&ff).arg("-hide_banner").args(ONE_FILE).arg("-i").arg(src).creation_flags(NO_WINDOW).stdin(Stdio::null()).output().map(|o| String::from_utf8_lossy(&o.stderr).into_owned()).unwrap_or_default();
        let stream = |n: u32| run(&["@in", "-map", &format!("0:{n}"), "-frames:v", "1", "-vf", &fit, "-q:v", "5"]);
        match heic_whole(&listing) {
            Some(n) => stream(n),
            None => run(&["@in", "-filter_complex", &format!("[0:g:{}]{fit}[o]", heic_grid(&listing)), "-map", "[o]", "-frames:v", "1", "-q:v", "5"]),
        }.or_else(|e| heic_embedded(&listing).map_or(Err(e), stream))
    } else if ["mp4", "m4v", "mov", "webm"].contains(&ext.as_str()) {
        run(&["-ss", "0.5", "@in", "-frames:v", "1", "-vf", &fit, "-q:v", "5"])
    } else {
        run(&["@in", "-frames:v", "1", "-vf", &fit, "-q:v", "5"])
    };
    if let Err(e) = r { let _ = fs::remove_file(&part); return Err(e); }
    put(&part, out)
}

/// The preview of a photo (`full` false), made when it is missing and again when it is one of the small ones from before, or a full size JPEG (`full` true, for a viewer that cannot show HEIC), made once. `key` is the photo's key from the scan; the copy is filed under the key of the file itself, so hiding the photo finds it.
/// The page asks for it by `previews::photo_preview`.
pub fn photo_preview(path: String, key: String, full: bool) -> R<Preview> {
    if !key_ok(&key) { return Err("Bad preview key".into()); }
    // Of a photo, or of a screenshot.
    let one = [path];
    let src = match library_files(&one) { Ok(mut f) => f.remove(0), Err(e) => crate::captures::find("shots", &one).map_err(|_| e)?.remove(0).1 };
    fs::create_dir_all(thumbs_dir()).map_err(|e| e.to_string())?;
    let out = if full {
        let md = fs::metadata(&src).map_err(|e| e.to_string())?;
        let out = thumbs_dir().join(format!("{}-full.jpg", thumb_key(&text(&src), md.len(), mtime(&md))));
        if !out.is_file() { make_preview(&src, &out, true, false)?; }
        // Hidden while the copy was being made: the copy goes too.
        if !src.is_file() { let _ = fs::remove_file(&out); return Err("That photo is not there any more".into()); }
        out
    } else { crate::previews::asked(&src, &key)? };
    let (w, h) = jpeg_size(&fs::read(&out).map_err(|e| e.to_string())?).unwrap_or((0, 0));
    Ok(Preview { path: text(&out), w, h })
}

/// `keep` moves the files back to their target, otherwise they go to the bin. Returns the bin keys, for Undo.
#[tauri::command(async)]
pub fn photos_review(rels: Vec<String>, keep: bool) -> R<Vec<String>> {
    let _saving = saving();
    let (dir, f) = (photos_dir(), photos_dir().join(r"_review\review.md"));
    // To the bin all in one go: the log of the bin was read and written again for each of them.
    if !keep { return crate::library::bin_files(&dir, &rels.iter().map(|r| safe_review(&dir, r).ok_or_else(|| format!("Not a flagged file: {r}"))).collect::<R<Vec<_>>>()?, "deleted in Life OS photo review"); }
    let (s, _, err) = act(&dir, &read(&f)?, &rels);
    write_atomic(&f, &s)?; // written even after an error, so the files that moved leave the list
    err.map_or(Ok(vec![]), Err)
}

// ---- Rename and copy, for photos, clips and screenshots ----

/// The one file a command may work on: inside Photos (never `_private`), or in a folder of clips or screenshots. With that folder.
pub(crate) fn own_file(kind: &str, path: &str) -> R<(PathBuf, PathBuf)> {
    let paths = [path.to_string()];
    let (dir, file) = if kind == "photos" { (photos_dir(), library_files(&paths)?.remove(0)) } else { let (f, file) = crate::captures::find(kind, &paths)?.remove(0); (f.dir, file) };
    if !media(&file) { return Err("That is not a picture or a video".into()); }
    Ok((dir, file))
}

/// The file of a photo that stands in a month, not one that waits in a folder with `_`.
pub(crate) fn in_months(dir: &Path, path: &str) -> Option<PathBuf> {
    let f = inside(dir, &[path.to_string()]).ok()?.pop()?;
    let ok = media(&f) && f.is_file() && f.strip_prefix(dir).is_ok_and(|r| !r.components().any(|c| c.as_os_str().to_string_lossy().starts_with('_')));
    ok.then_some(f)
}

fn media(p: &Path) -> bool { p.extension().and_then(|e| e.to_str()).is_some_and(|e| KINDS.iter().chain(&["mkv", "avi", "ogv"]).any(|k| e.eq_ignore_ascii_case(k))) }

/// Files that describe a picture or video and carry its name: `a.json`, `a.xmp`, and Google's `a.jpg.json`. A `.jxr` is the
/// same screenshot once more, with the light of an HDR screen.
const SIDECARS: &[&str] = &["json", "xmp", "aae", "txt", "vtt", "jxr"];

/// The name the user typed, without the extension if he typed that too. Refused when Windows cannot hold it.
pub fn clean_name(typed: &str, ext: &str) -> R<String> {
    let mut n = typed.trim();
    if let Some(at) = n.len().checked_sub(ext.len() + 1) {
        if n.get(at..).is_some_and(|t| t.eq_ignore_ascii_case(&format!(".{ext}"))) { n = n[..at].trim_end(); }
    }
    if n.is_empty() { return Err("Type a name.".into()); }
    if n.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|']) || n.chars().any(char::is_control) { return Err("A name cannot have \\ / : * ? \" < > |".into()); }
    let base = n.split('.').next().unwrap_or("").trim().to_ascii_uppercase();
    let device = ["CON", "PRN", "AUX", "NUL"].contains(&base.as_str()) || (base.len() == 4 && (base.starts_with("COM") || base.starts_with("LPT")) && base.ends_with(|c: char| c.is_ascii_digit()));
    if device || n.starts_with('.') || n.ends_with('.') || n.encode_utf16().count() > 150 { return Err("Windows does not take that name.".into()); }
    Ok(n.to_string())
}

/// The files that go where a picture goes: each one, and what follows the picture's stem in its name.
pub(crate) fn sidecars(file: &Path) -> Vec<(PathBuf, String)> { sidecars_but(file, &std::collections::HashSet::new()) }

/// The same when the pictures in `gone` go too: the last of them takes what they share.
pub(crate) fn sidecars_but(file: &Path, gone: &std::collections::HashSet<PathBuf>) -> Vec<(PathBuf, String)> {
    let (Some(dir), Some(ext)) = (file.parent(), file.extension().and_then(|e| e.to_str())) else { return vec![] };
    let (old, full) = (stem(file), file.file_name().unwrap_or_default().to_string_lossy().into_owned());
    let mut sides: Vec<(PathBuf, String)> = vec![];
    for x in SIDECARS {
        sides.push((dir.join(format!("{old}.{x}")), format!(".{x}")));
        sides.push((dir.join(format!("{full}.{x}")), format!(".{ext}.{x}")));
    }
    sides.retain(|(p, _)| p.is_file() || crate::vault::secret(p) && crate::vault::there(p));
    // another picture with the same name (a.jpg next to a.heic) keeps the shared sidecar
    if sides.iter().any(|(_, t)| t.matches('.').count() == 1) && kids(dir).iter().any(|f| f.path != file && !gone.contains(&f.path) && media(&f.path) && stem(&f.path).eq_ignore_ascii_case(&old)) { sides.retain(|(_, t)| t.matches('.').count() > 1); }
    sides
}

/// Renames `file` in its own folder. The extension stays, a taken name gets " (2)", sidecars with the same name move too.
pub fn rename_file(file: &Path, typed: &str) -> R<PathBuf> {
    let ext = file.extension().and_then(|e| e.to_str()).ok_or("No file extension")?;
    let (dir, old) = (file.parent().ok_or("No folder")?, stem(file));
    let new = clean_name(typed, ext)?;
    if new == old { return Ok(file.to_path_buf()); }
    let sides = sidecars(file);
    let case_only = new.to_lowercase() == old.to_lowercase();
    let stem_new = (1..1000).map(|n| if n == 1 { new.clone() } else { format!("{new} ({n})") })
        .find(|s| case_only || (!dir.join(format!("{s}.{ext}")).exists() && sides.iter().all(|(_, tail)| !dir.join(format!("{s}{tail}")).exists())))
        .ok_or("That name is taken")?;
    let to = dir.join(format!("{stem_new}.{ext}"));
    patient(|| fs::rename(file, &to)).map_err(|e| format!("Could not rename it: {e}"))?;
    for (p, tail) in sides { let _ = fs::rename(p, dir.join(format!("{stem_new}{tail}"))); }
    Ok(to)
}

/// review.md with the line of `rel` pointing at the new file name, in `_review` and in the month it would go back to.
pub fn rename_review(md: &str, rel: &str, name: &str) -> String {
    let mut s = String::new();
    for l in md.lines() {
        match item(l).and_then(|i| i.split_once(" · ")).filter(|(r, _)| r.trim() == rel) {
            Some((_, target)) => {
                let reason = rel.split_once('/').map_or("", |x| x.0);
                let target = target.trim();
                let folder = &target[..target.rfind(['\\', '/']).map_or(0, |i| i + 1)];
                s.push_str(&format!("- {reason}/{name} · {folder}{name}"));
            }
            None => s.push_str(l),
        }
        s.push('\n');
    }
    s
}

#[derive(Serialize)]
pub struct Renamed { pub path: String, pub name: String, pub key: String, pub thumb: String, pub rel: String, pub target: String }

/// What the name box starts with: a clip or screenshot keeps its game and date, so only the title shows.
#[tauri::command(async)]
pub fn media_title(kind: String, path: String) -> R<String> {
    let (dir, file) = own_file(&kind, &path)?;
    Ok(if kind == "photos" { stem(&file) } else { title_of(&stem(&file), file.parent() == Some(dir.as_path())) })
}

/// `typed` with the parts of the old name a clip or screenshot must not lose. A photo's date comes from its file time and folder, not its name.
fn full_name(kind: &str, dir: &Path, file: &Path, typed: &str) -> R<String> {
    if kind == "photos" { return Ok(typed.into()); }
    let typed = clean_name(typed, file.extension().and_then(|e| e.to_str()).unwrap_or_default())?;
    Ok(keep_parts(&stem(file), file.parent() == Some(dir), &typed))
}

#[tauri::command(async)]
pub fn media_rename(kind: String, path: String, name: String) -> R<Renamed> {
    let _saving = saving();
    let (dir, file) = own_file(&kind, &path)?;
    // read first, so a review.md that cannot be read stops the rename before it happens
    let review = dir.join(r"_review\review.md");
    let old_rel = (kind == "photos").then(|| file.strip_prefix(dir.join("_review")).ok().map(text)).flatten();
    let md = match &old_rel { Some(_) => read(&review)?, None => String::new() };
    let key_of = |p: &Path| fs::metadata(p).map(|m| thumb_key(&text(p), m.len(), mtime(&m))).map_err(|e| e.to_string());
    let (old_path, old_key) = (text(&file), key_of(&file)?);
    let head = if kind == "photos" { String::new() } else { crate::captures::find(&kind, &[path])?.remove(0).0.head };
    let album_rel = |p: &Path| format!("{head}{}", text(p.strip_prefix(&dir).unwrap_or(p)));
    let old_album_rel = album_rel(&file);
    let to = rename_file(&file, &full_name(&kind, &dir, &file, &name)?)?;
    let (new_path, key) = (text(&to), key_of(&to)?);
    let t = thumbs_dir();
    for tail in [".jpg", "-full.jpg"] { let _ = fs::rename(t.join(format!("{old_key}{tail}")), t.join(format!("{key}{tail}"))); }
    let thumb = Some(t.join(format!("{key}.jpg"))).filter(|f| f.is_file()).map(|f| text(&f)).unwrap_or_default();
    let (mut rel, mut target) = (String::new(), String::new());
    if let Some(r) = &old_rel {
        let file_name = to.file_name().unwrap_or_default().to_string_lossy();
        let new_md = rename_review(&md, r, &file_name);
        rel = r.split_once('/').map_or(String::new(), |(a, _)| format!("{a}/{file_name}"));
        target = parse_review(&new_md).into_iter().find(|(x, _)| *x == rel).map(|x| x.1).unwrap_or_default();
        write_atomic(&review, &new_md)?;
    }
    let renamed = Renamed { path: new_path, name: stem(&to), key, thumb, rel, target };
    if kind == "photos" {
        rename_cached(&old_path, &renamed);
        let keys = [(old_key, renamed.key.clone())];
        crate::things::rekey(&crate::things::dir(), &keys);
        let _ = crate::faces::rekey(&crate::faces::dir(), &keys); // else a name and a "not Mum" on it would be gone
    }
    if old_rel.is_none() { crate::albums::renamed(&old_album_rel, &album_rel(&to)); }
    Ok(renamed)
}

/// The name of a file that goes to another game. One that begins with the old game begins with the new one.
fn for_game(stem: &str, old: &str, new: &str) -> String {
    match stem.get(..old.len()).filter(|s| !old.is_empty() && s.eq_ignore_ascii_case(old)) {
        Some(_) if !stem[old.len()..].starts_with(char::is_alphanumeric) => format!("{new}{}", &stem[old.len()..]),
        _ => stem.into(),
    }
}

/// A clip or a screenshot under another game: it goes into the folder of that game, and stays in its albums.
#[tauri::command(async)]
pub fn media_game(kind: String, path: String, game: String) -> R<Renamed> {
    let _saving = saving();
    if kind == "photos" { return Err("Only clips and screenshots have a game".into()); }
    let (f, file) = crate::captures::find(&kind, std::slice::from_ref(&path))?.remove(0);
    if !media(&file) { return Err("That is not a picture or a video".into()); }
    let game = crate::plan::file_stem(&game);
    if game.is_empty() || game.starts_with(['.', '_', '~']) { return Err("Type the name of the game.".into()); }
    let new = crate::captures::all(&kind)?.swap_remove(0);
    let rel = |f: &crate::captures::Folder, p: &Path| format!("{}{}", f.head, text(p.strip_prefix(&f.dir).unwrap_or(p)));
    let key_of = |p: &Path| fs::metadata(p).map(|m| thumb_key(&text(p), m.len(), mtime(&m))).map_err(|e| e.to_string());
    let (old_rel, old_key, sides) = (rel(&f, &file), key_of(&file)?, sidecars(&file));
    let (ext, dir) = (file.extension().unwrap_or_default().to_string_lossy().into_owned(), new.dir.join(&game));
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let to = crate::library::free_name(&dir, &format!("{}.{ext}", for_game(&stem(&file), &crate::library::game_at(&old_rel, &stem(&file)), &game)));
    patient(|| crate::library::claim(&file, &to)).map_err(|e| format!("Could not move it: {e}"))?;
    for (p, tail) in sides { let _ = crate::library::claim(&p, &dir.join(format!("{}{tail}", stem(&to)))); }
    let (key, t) = (key_of(&to)?, thumbs_dir());
    for tail in [".jpg", "-full.jpg"] { let _ = fs::rename(t.join(format!("{old_key}{tail}")), t.join(format!("{key}{tail}"))); }
    let thumb = Some(t.join(format!("{key}.jpg"))).filter(|f| f.is_file()).map(|f| text(&f)).unwrap_or_default();
    crate::albums::renamed(&old_rel, &rel(&new, &to));
    if let Some(d) = file.parent().filter(|d| *d != f.dir) { let _ = fs::remove_dir(d); } // the folder of a game with nothing left in it
    Ok(Renamed { path: text(&to), name: stem(&to), key, thumb, rel: String::new(), target: String::new() })
}

/// Keeps the saved scan true, so the next open does not show the old name.
pub(crate) fn rename_cached(old: &str, r: &Renamed) {
    let Some(mut p) = fs::read(cache_file()).ok().and_then(|b| serde_json::from_slice::<Photos>(&b).ok()) else { return };
    let set = |c: &mut Clip| { c.path = r.path.clone(); c.name = r.name.clone(); c.key = r.key.clone(); c.thumb = r.thumb.clone(); };
    if let Some(c) = p.library.iter_mut().find(|c| c.path == old) { set(c); }
    if let Some(f) = p.review.iter_mut().find(|f| f.clip.path == old) { set(&mut f.clip); f.rel = r.rel.clone(); f.target = r.target.clone(); }
    save_cache(&cache_file(), &p);
}

/// The CF_HDROP block for these files, what File Explorer and chat apps read as "copied files".
pub fn hdrop(paths: &[String]) -> Vec<u8> {
    let mut b = vec![0u8; 20]; // DROPFILES: offset of the names, a point, two flags
    b[0] = 20;
    b[16] = 1; // the names are UTF-16
    for p in paths { b.extend(p.replace('/', "\\").encode_utf16().chain([0]).flat_map(u16::to_le_bytes)); }
    b.extend([0, 0]); // an empty name ends the list
    b
}

/// The files that such a block names.
fn dropped(b: &[u8]) -> Vec<String> {
    let at = b.get(..4).map_or(usize::MAX, |a| u32::from_le_bytes([a[0], a[1], a[2], a[3]]) as usize);
    if b.get(16).is_none_or(|wide| *wide == 0) { return vec![]; } // names in the old letters: no program of today writes them
    let words: Vec<u16> = b.get(at..).unwrap_or_default().as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect();
    words.split(|w| *w == 0).take_while(|n| !n.is_empty()).map(String::from_utf16_lossy).collect()
}

/// Empties the clipboard when it holds one of these files, or when `picture` says that it still holds the last screenshot.
pub(crate) fn forget_copied(files: &[PathBuf], picture: bool) {
    use windows_sys::Win32::System::DataExchange::{CloseClipboard, GetClipboardData, OpenClipboard};
    use windows_sys::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
    let mut names = vec![];
    unsafe {
        if OpenClipboard(std::ptr::null_mut()) != 0 {
            let h = GetClipboardData(15); // CF_HDROP
            let p = if h.is_null() { std::ptr::null_mut() } else { GlobalLock(h.cast()) };
            if !p.is_null() {
                names = dropped(std::slice::from_raw_parts(p.cast::<u8>(), GlobalSize(h.cast())));
                GlobalUnlock(h.cast());
            }
            CloseClipboard();
        }
    }
    let same = |n: &String| files.iter().any(|f| text(f).eq_ignore_ascii_case(&n.replace('\\', "/")));
    if picture || names.iter().any(same) { let _ = set_clipboard(&[]); }
}

/// The picture as a CF_DIB block: a BMP from ffmpeg without its 14 byte file header.
pub(crate) fn dib(src: &Path) -> Option<Vec<u8>> {
    let o = Command::new(tool("ffmpeg")?).args(["-v", "error", "-nostdin"]).args(ONE_FILE).arg("-i").arg(src)
        .args(["-frames:v", "1", "-f", "image2pipe", "-c:v", "bmp", "-pix_fmt", "bgr24", "-"])
        .creation_flags(NO_WINDOW).stdin(Stdio::null()).output().ok()?;
    (o.status.success() && o.stdout.starts_with(b"BM") && o.stdout.len() > 54).then(|| o.stdout[14..].to_vec())
}

pub(crate) fn set_clipboard(items: &[(u32, Vec<u8>)]) -> R<()> {
    use windows_sys::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData};
    use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
    use windows_sys::Win32::Foundation::GlobalFree;
    // another app can hold the clipboard for a moment
    let open = (0..20).any(|_| unsafe { OpenClipboard(std::ptr::null_mut()) } != 0 || { std::thread::sleep(std::time::Duration::from_millis(10)); false });
    if !open { return Err("The clipboard is busy. Try again.".into()); }
    let mut all = true;
    unsafe {
        EmptyClipboard();
        for (format, bytes) in items {
            let h = GlobalAlloc(GMEM_MOVEABLE, bytes.len());
            let p = if h.is_null() { std::ptr::null_mut() } else { GlobalLock(h) };
            if !p.is_null() {
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), p.cast::<u8>(), bytes.len());
                GlobalUnlock(h);
                if !SetClipboardData(*format, h.cast()).is_null() { continue; } // it is Windows' now
            }
            if !h.is_null() { GlobalFree(h); }
            all = false;
        }
        CloseClipboard();
    }
    if all { Ok(()) } else { Err("Could not copy".into()) }
}

/// Copies the file, and for a picture the image too. An online-only file is not read, so it goes as a file only.
/// Returns the line the page shows.
#[tauri::command(async)]
pub fn media_copy(kind: String, path: String) -> R<String> {
    const CF_DIB: u32 = 8;
    const CF_HDROP: u32 = 15;
    let (_, file) = own_file(&kind, &path)?;
    let cloud = fs::metadata(&file).is_ok_and(|m| cloud_only(&m));
    let video = file.extension().and_then(|e| e.to_str()).is_some_and(|e| ["mp4", "m4v", "mov", "webm", "mkv", "avi", "ogv"].iter().any(|k| e.eq_ignore_ascii_case(k)));
    let image = if cloud || video { None } else { dib(&file) };
    let said = if cloud { "Copied the file. It is online only." } else if video || image.is_some() { "Copied" } else { "Copied the file only" };
    let mut items = vec![(CF_HDROP, hdrop(&[text(&file)]))];
    if let Some(d) = image { items.push((CF_DIB, d)); }
    set_clipboard(&items)?;
    Ok(said.into())
}

/// Copies many files, so they paste together into a chat or a folder. `by`: the paths of each kind. One that is not his, or is gone, stops all.
#[tauri::command(async)]
pub fn media_copy_many(by: std::collections::BTreeMap<String, Vec<String>>) -> R<()> {
    let mut files = vec![];
    for (kind, paths) in by.iter().filter(|(_, l)| !l.is_empty()) {
        if kind == "photos" { files.extend(library_files(paths)?); } else { files.extend(crate::captures::find(kind, paths)?.into_iter().map(|(_, f)| f)); }
    }
    if files.is_empty() || files.iter().any(|f| !media(f)) { return Err("That is not a picture or a video".into()); }
    set_clipboard(&[(15, hdrop(&files.iter().map(|f| text(f)).collect::<Vec<_>>()))]) // CF_HDROP
}

#[cfg(test)]
mod tests {
    use super::*;


    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("life-os-photos-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }
    fn touch(d: &Path, rel: &str) { let p = d.join(rel); fs::create_dir_all(p.parent().unwrap()).unwrap(); fs::write(p, b"x").unwrap(); }

    #[test]
    fn a_file_of_another_game_begins_with_its_name() {
        for (stem, old, new, to) in [("Valheim 2026-11-30", "Valheim", "Hades II", "Hades II 2026-11-30"), ("Valheimer 1", "Valheim", "Hades", "Valheimer 1"), ("boss fight", "Valheim", "Hades", "boss fight"), ("Ä 1", "Valheim", "Hades", "Ä 1")] {
            assert_eq!(for_game(stem, old, new), to);
        }
    }

    #[test]
    fn a_preview_without_its_picture_goes() {
        let d = std::env::temp_dir().join(format!("life-os-sweep-{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        let (kept, gone) = ("0123456789abcdef", "fedcba9876543210");
        let names = [format!("{kept}.jpg"), format!("{kept}-full.jpg"), format!("{gone}.jpg"), format!("{gone}-full.jpg"), format!("{gone}-face-2.jpg"), "notes.jpg".into(), format!("{gone}.part.jpg")];
        for n in &names { fs::write(d.join(n), "x").unwrap(); }
        sweep_previews(&names.iter().map(|n| d.join(n)).collect::<Vec<_>>(), &[kept].into());
        assert_eq!(names.iter().map(|n| d.join(n).exists()).collect::<Vec<_>>(), [true, true, false, false, false, true, true]);
        let half = d.join(&names[6]);
        fs::File::options().write(true).open(&half).unwrap().set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(4000)).unwrap();
        sweep_previews(std::slice::from_ref(&half), &[kept].into());
        assert!(!half.exists(), "a half made one is left from a crash");
        // What went to the bin just now has its own still: Undo shows it at once.
        let (od, pic) = (d.join("od"), d.join("od/Photos/a.jpg"));
        fs::create_dir_all(pic.parent().unwrap()).unwrap();
        fs::write(&pic, "x").unwrap();
        let md = fs::metadata(&pic).unwrap();
        let copy = d.join(format!("{}.jpg", thumb_key(&text(&pic), md.len(), mtime(&md))));
        fs::write(&copy, "x").unwrap();
        let h = crate::hide::Home { photos: od.join("Photos"), clips: od.join("Clips"), shots: od.join("Shots"), others: vec![], albums: od.join("albums"), thumbs: d.clone() };
        crate::library::bin_shown_in(&od, &h, &h.photos, std::slice::from_ref(&pic), "2026-12-25", "10:00", "x").unwrap();
        sweep_previews(std::slice::from_ref(&copy), &[kept].into());
        assert!(!pic.exists() && copy.exists());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_playlist_with_a_films_name_opens_no_other_file() {
        let Some(ff) = tool("ffmpeg") else { return };
        let d = std::env::temp_dir().join(format!("life-os-playlist-{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        let make = |name: &str| assert!(Command::new(&ff).args(["-v", "error", "-nostdin", "-y", "-f", "lavfi", "-i", "testsrc=size=64x48:rate=5:duration=1", "-frames:v", "1"]).arg(d.join(name)).creation_flags(NO_WINDOW).output().unwrap().status.success(), "{name}");
        make("secret.ts");
        fs::write(d.join("x.mp4"), "ffconcat version 1.0\nfile secret.ts\n").unwrap();
        assert!(make_preview(&d.join("x.mp4"), &d.join("x.jpg"), true, false).is_err() && !d.join("x.jpg").exists());
        // A phone's HDR photo: a JPEG that holds a second one, listed in an MPF block.
        make("a.jpg");
        let jpg = fs::read(d.join("a.jpg")).unwrap();
        let (len, whole) = (jpg.len() as u32, jpg.len() as u32 + 90);
        let mut mpf = b"\xFF\xD8\xFF\xE2\0\x58MPF\0MM\0\x2A\0\0\0\x08\0\x03\xB0\0\0\x07\0\0\0\x040100\xB0\x01\0\x04\0\0\0\x01\0\0\0\x02\xB0\x02\0\x07\0\0\0\x20\0\0\0\x32\0\0\0\0".to_vec();
        for n in [0x2003_0000, whole, 0, 0, 0, len, whole - 10, 0] { mpf.extend(n.to_be_bytes()); }
        mpf.extend(&jpg[2..]);
        mpf.extend(&jpg);
        fs::write(d.join("hdr.jpg"), mpf).unwrap();
        assert!(Command::new(&ff).args(["-v", "error", "-nostdin", "-y", "-f", "lavfi", "-i", "testsrc=size=64x48:rate=5:duration=1", "-f", "apng"]).arg(d.join("moves.png")).creation_flags(NO_WINDOW).output().unwrap().status.success());
        for (f, kind) in [("hdr.jpg", "jpeg_mpf"), ("moves.png", "apng")] {
            let o = Command::new(&ff).args(["-hide_banner", "-i"]).arg(d.join(f)).creation_flags(NO_WINDOW).output().unwrap();
            assert!(String::from_utf8_lossy(&o.stderr).contains(&format!("Input #0, {kind}")), "{f} is not what this tests");
            assert!(make_preview(&d.join(f), &d.join("small.jpg"), false, false).is_ok() && dib(&d.join(f)).is_some(), "{f}");
        }
        for real in ["a.webm", "a.mov", "a.png"] {
            make(real);
            assert!(make_preview(&d.join(real), &d.join("real.jpg"), true, false).is_ok(), "{real}");
        }
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn library_is_newest_month_first_and_skips_review() {
        let d = tmp("lib");
        for f in ["2019/2019-05/a.jpg", "2024/2024-01/b.heic", "2024/2024-03/c.mp4", "2024/2024-03/notes.txt", "_review/blurry/d.jpg", "stray/2025-01/e.jpg"] { touch(&d, f); }
        let v: Vec<(String, String)> = scan_library(&d).into_iter().map(|c| (c.game, c.name)).collect();
        assert_eq!(v, [("2024-03", "c"), ("2024-01", "b"), ("2019-05", "a")].map(|(a, b)| (a.to_string(), b.to_string())));
    }

    #[test]
    fn review_lines_parse_and_missing_files_drop_out() {
        let d = tmp("scan");
        touch(&d, "_review/blurry/a.jpg");
        let md = "# Review\n- blurry/a.jpg · C:\\x\\2024\\2024-03\\a.jpg\n- blurry/gone.jpg · C:\\x\\b.jpg\n- ../evil.jpg · C:\\x\\c.jpg\n";
        let v = scan_review(&d, md);
        assert_eq!(v.len(), 1);
        assert_eq!((v[0].rel.as_str(), v[0].clip.game.as_str(), v[0].target.as_str()), ("blurry/a.jpg", "blurry", "C:\\x\\2024\\2024-03\\a.jpg"));
    }

    #[test]
    fn keep_moves_back_and_bad_paths_stop() {
        let d = tmp("act");
        for f in ["_review/blurry/a.jpg", "_review/blurry/b.jpg", "_review/tiny/c.jpg", "2024/2024-03/a.jpg"] { touch(&d, f); }
        let t = |r: &str| d.join(r).to_string_lossy().into_owned();
        let md = format!("- blurry/a.jpg · {}\n- blurry/b.jpg · {}\n- tiny/c.jpg · {}\n", t("2024/2024-03/a.jpg"), t("2024/2024-04/b.jpg"), t("..\\outside\\c.jpg"));

        let all: Vec<String> = ["blurry/a.jpg", "blurry/b.jpg", "tiny/c.jpg", "tiny/../../x.jpg"].map(String::from).to_vec();
        let (left, n, err) = act(&d, &md, &all);
        assert_eq!(n, 2);
        assert!(err.is_some());
        assert!(d.join("2024/2024-03/a (2).jpg").is_file() && d.join("2024/2024-04/b.jpg").is_file()); // a clash gets " (2)"
        assert!(!d.join("_review/blurry/a.jpg").exists() && d.join("_review/tiny/c.jpg").is_file());
        assert_eq!(left.trim(), format!("- tiny/c.jpg · {}", t("..\\outside\\c.jpg")));
    }

    #[test]
    fn a_photo_hidden_on_the_other_pc_leaves_the_saved_list() {
        let d = tmp("other");
        for f in ["2024/2024-03/a.jpg", "2024/2024-03/b.jpg", "2024/2024-04/a.jpg"] { touch(&d, f); }
        let mut saved = scan_library(&d);
        fs::create_dir_all(d.join("_private/2024/2024-03")).unwrap();
        fs::rename(d.join("2024/2024-03/a.jpg"), d.join("_private/2024/2024-03/A (2).jpg")).unwrap(); // hidden there, where an a.jpg was already
        fs::write(d.join("_private/2024/2024-03/b.jpg"), "another one").unwrap(); // the b.jpg of the library is still in its place
        drop_hidden(&mut saved, &d);
        assert_eq!(saved.iter().map(|c| (c.game.as_str(), c.name.as_str())).collect::<Vec<_>>(), [("2024-04", "a"), ("2024-03", "b")]);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn an_unchanged_list_is_neither_sent_nor_written_again() {
        let d = tmp("same");
        for f in ["2024/2024-03/a.jpg", "2024/2024-03/b.jpg"] { touch(&d, f); }
        let cache = d.join("photos-scan.json");
        let list = || Photos { root: text(&d), library: scan_library(&d), review: vec![], mark: String::new() };
        let Some(News::All(first)) = news(list(), &cache, None) else { panic!("a page with no list gets it") };
        assert_eq!(first.mark.len(), 16);
        // The saved scan has the look it always had, so an older program still reads it, and it gives the same mark.
        let json = fs::read(&cache).unwrap();
        assert!(!String::from_utf8_lossy(&json).contains("mark") && mark(&json) == first.mark);
        let old = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_600_000_000);
        fs::File::options().write(true).open(&cache).unwrap().set_modified(old).unwrap();
        let written = || fs::metadata(&cache).unwrap().modified().unwrap() != old;
        assert!(news(list(), &cache, Some(&first.mark)).is_none() && !written());
        assert!(matches!(news(list(), &cache, Some("another")), Some(News::All(_))) && !written());
        // One photo more, one less, one with other bytes: only that is sent, and the list of the page is the new one after it.
        let (mut marks, mut page) = (vec![first.mark], first.library);
        for (change, gone, came) in [(((|d: &Path| touch(d, "2024/2024-03/c.jpg")) as fn(&Path)), 0, 1), (|d: &Path| fs::remove_file(d.join("2024/2024-03/a.jpg")).unwrap(), 1, 0), (|d: &Path| fs::write(d.join("2024/2024-03/b.jpg"), "longer than before").unwrap(), 1, 1)] {
            change(&d);
            let Some(News::Few(f)) = news(list(), &cache, marks.last().map(String::as_str)) else { panic!("not all of it") };
            assert_eq!((f.gone.len(), f.came.len()), (gone, came));
            page.retain(|c| !f.gone.contains(&c.path));
            for (i, c) in f.came { page.insert(i, c); }
            assert!(page == list().library && !marks.contains(&f.mark));
            marks.push(f.mark);
        }
        // What stands in another order cannot be told that way.
        page.reverse();
        assert!(few(&page, &list().library).is_none());
        assert!(written());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn rename_keeps_the_extension_numbers_a_taken_name_and_moves_sidecars() {
        let d = tmp("ren");
        for f in ["a.jpg", "a.xmp", "a.jpg.json", "b.jpg", "c.jpg", "c.heic", "c.json"] { touch(&d, f); }
        let name = |p: PathBuf| p.file_name().unwrap().to_string_lossy().into_owned();
        assert_eq!(name(rename_file(&d.join("a.jpg"), " b.JPG ").unwrap()), "b (2).jpg");
        assert!(d.join("b (2).xmp").is_file() && d.join("b (2).jpg.json").is_file() && !d.join("a.xmp").exists() && d.join("b.jpg").is_file());
        assert_eq!(name(rename_file(&d.join("b.jpg"), "B").unwrap()), "B.jpg", "only the case changes: no number");
        rename_file(&d.join("c.jpg"), "e").unwrap();
        assert!(d.join("c.json").is_file(), "the other picture keeps the shared sidecar");
        for bad in ["", "  ", "..", "x/y", "x\\y", "x:y", "..\\up", "CON", "com1.old", "end.", "a?b", ".jpg"] { assert!(rename_file(&d.join("e.jpg"), bad).is_err(), "{bad:?} was taken"); }
        assert!(d.join("e.jpg").is_file());
        assert!(clean_name(&"ж".repeat(150), "jpg").is_ok() && clean_name(&"ж".repeat(151), "jpg").is_err(), "letters count, not bytes");
    }

    #[test]
    fn a_rename_keeps_the_game_and_the_date() {
        let d = tmp("keep");
        let go = |rel: &str, typed: &str| {
            touch(&d, rel);
            let f = d.join(rel);
            let to = rename_file(&f, &full_name("clips", &d, &f, typed).unwrap()).unwrap();
            stem(&to)
        };
        // loose: the game and the date both come from the name
        assert_eq!(go("Elden Ring 2026-11-30 22-10-05.mp4", "Boss"), "Elden Ring 2026-11-30 22-10-05 Boss");
        assert_eq!(go("Valheim 11_30_2026 10_05_07 PM.mp4", "Troll"), "Valheim 11_30_2026 10_05_07 PM Troll");
        assert_eq!(title_of("Elden Ring 2026-11-30 22-10-05 Boss", true), "Boss");
        assert_eq!(keep_parts("Elden Ring 2026-11-30 22-10-05 Boss", true, "100 kills"), "Elden Ring 2026-11-30 22-10-05 100 kills");
        assert_eq!(keep_parts("Elden Ring 2026-11-30 22-10-05 Boss", true, "Elden Ring 2026-11-30 22-10-05"), "Elden Ring 2026-11-30 22-10-05", "Undo gives the old name back");
        let first = keep_parts("Siege 2026-07-01 09-08-07", false, "First Recording");
        assert_eq!((first.as_str(), keep_parts(&first, false, "Siege 2026-07-01 09-08-07").as_str()), ("First Recording 2026-07-01 09-08-07", "Siege 2026-07-01 09-08-07"), "Undo of a name with the word Recording");
        // dated, in a game folder: the date stays, before or after the title
        assert_eq!(go("Tiny/2026-11-30 20-00-00.mp4", "Win"), "2026-11-30 20-00-00 Win");
        assert_eq!(go("Tiny/Jump 2026-11-30 21-00-00.mp4", "Fall"), "Fall 2026-11-30 21-00-00");
        assert_eq!(title_of("Jump 2026-11-30 21-00-00", false), "Jump");
        // a recording stays one
        assert_eq!(go("Tiny/Tiny Recording 2026-11-30 22-00-00.mp4", "Fall"), "Fall Recording 2026-11-30 22-00-00");
        assert_eq!(go("Desktop/Screen Recording 2026-11-30 22-00-00.mp4", "Fall"), "Screen Recording 2026-11-30 22-00-00 Fall");
        assert_eq!(title_of("Fall Recording 2026-11-30 22-00-00", false), "Fall");
        // in a folder with no date in the name: the typed name is the name
        assert_eq!(go("Tiny/clip one.mp4", "clip best"), "clip best");
        assert!(full_name("clips", &d, &d.join("Elden Ring 2026-11-30.mp4"), "  ").is_err());
    }

    #[test]
    fn review_line_follows_a_rename() {
        let md = "# Review\n- blurry/a.jpg · C:\\p\\2024\\2024-03\\a.jpg\n- blurry/b.jpg · C:\\p\\b.jpg\n";
        assert_eq!(rename_review(md, "blurry/a.jpg", "sea.jpg"), "# Review\n- blurry/sea.jpg · C:\\p\\2024\\2024-03\\sea.jpg\n- blurry/b.jpg · C:\\p\\b.jpg\n");
    }

    #[test]
    fn hdrop_holds_many_files_and_each_comes_back() {
        let b = hdrop(&["C:/x/a.png".into(), "D:/ä ö/b (2).jpg".into(), "C:/x/c.mp4".into()]);
        assert_eq!(dropped(&b), ["C:\\x\\a.png", "D:\\ä ö\\b (2).jpg", "C:\\x\\c.mp4"]);
        assert_eq!(b[b.len() - 4..], [0; 4], "two ends: of the last name and of the list");
    }

    #[test]
    fn hdrop_names_the_file_with_backslashes() {
        let b = hdrop(&["C:/x/a.png".into()]);
        assert_eq!((b[0], b[16]), (20, 1));
        let w: Vec<u16> = b[20..].chunks(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        assert_eq!(String::from_utf16(&w).unwrap(), "C:\\x\\a.png\0\0");
        assert_eq!(dropped(&b), ["C:\\x\\a.png"]);
        assert!(dropped(&[]).is_empty() && dropped(&b[..18]).is_empty() && dropped(&[255; 40]).is_empty());
    }

    #[test]
    fn jpeg_size_reads_the_frame_header() {
        // SOI, APP0 (length 4), SOF0 for 300 wide by 200 high
        let b = [0xFF, 0xD8, 0xFF, 0xE0, 0, 4, 1, 2, 0xFF, 0xC0, 0, 11, 8, 0, 200, 1, 44, 1, 1, 0x11, 0];
        assert_eq!(jpeg_size(&b), Some((300, 200)));
        assert_eq!(jpeg_size(&[0xFF, 0xD8, 1, 2, 3]), None);
    }

    #[test]
    fn heic_picks_the_embedded_preview_not_the_tiles() {
        let l = "Input #0, mov,mp4\n  Stream group #0:0[0x24]: Tile Grid: hevc (Main Still Picture), yuvj420p, 3088x2316 (default)\n  Stream #0:35[0x25]: Video: hevc (Main Still Picture) (hvc1 / 0x31637668), yuvj420p(pc, smpte170m), 320x240, 1 fps, 1 tbr, 1 tbn\n";
        assert_eq!(heic_embedded(l), Some(35));
        assert_eq!(heic_embedded("Stream group #0:0: Tile Grid: 3088x2316\n"), None);
    }

    #[test]
    fn heic_never_takes_a_grey_helper_or_one_tile() {
        let line = |n: u32, what: &str| format!("  Stream #0:{n}[0x{:x}]: Video: hevc (Rext) (hvc1 / 0x31637668), {what}, 1 fps, 1 tbr, 1 tbn\n", n + 1);
        let tiles: String = (0..48).map(|n| line(n, "yuvj420p(pc, smpte170m/smpte432/bt709), 512x512")).collect();
        let grey = line(48, "gray(pc), 2016x1512") + &line(53, "gray(pc), 768x576") + &line(54, "gray10le(tv), 320x240");
        let small = line(50, "yuvj420p(pc, smpte170m/smpte432/bt709), 320x240");
        assert_eq!(heic_embedded(&grey), None, "grey only");
        assert_eq!(heic_embedded(&tiles), None, "tiles only");
        assert_eq!(heic_embedded(&format!("{tiles}{grey}")), None, "a portrait photo");
        assert_eq!(heic_embedded(&format!("{grey}{small}")), Some(50), "grey beside colour");
        assert_eq!(heic_embedded(&format!("{tiles}{small}{grey}")), Some(50), "a normal photo");
        assert_eq!(heic_embedded(&line(0, "yuvj420p(pc), 512x512").replace("1 tbn", "1 tbn (dependent)")), None, "the one tile of a grid");
        for bad in ["", "Stream #0:", "Stream #0:x: Video: gray", "Stream #0:1: Video: hevc, yuvj420p, x240", "Stream #0:99999999999: Video: 320x240", "Stream #0:2: Audio: 320x240", "\u{fffd}x\u{fffd}, 9x"] { assert_eq!(heic_embedded(bad), None, "{bad:?}"); }
        // One stream is the whole photo: a black and white one, or one over 1000 pixels, with no small picture.
        for whole in ["gray(pc), 800x600", "yuvj420p(pc), 3000x2000"] { assert_eq!(heic_embedded(&(line(0, whole).replace("1 tbn", "1 tbn (default)") + &line(1, "gray(pc), 768x576"))), Some(0), "{whole}"); }
    }

    #[test]
    fn a_portrait_heic_gets_a_colour_preview() {
        if tool("ffmpeg").is_none() { return }
        let (d, src) = (tmp("portrait"), Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/fixtures/portrait.heic")); // two tiles and a depth map, turned
        for (full, size) in [(false, (64, 128)), (true, (64, 128))] {
            make_preview(&src, &d.join("p.jpg"), full, true).unwrap();
            let b = fs::read(d.join("p.jpg")).unwrap();
            assert_eq!((jpeg_size(&b), from_grey(&b)), (Some(size), false), "full: {full}");
        }
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_heic_preview_is_made_from_the_photo_itself() {
        let line = |n: u32, what: &str, end: &str| format!("  Stream #0:{n}[0x{:x}]: Video: hevc (hvc1 / 0x31637668), {what}, 1 fps, 1 tbr, 1 tbn{end}\n", n + 1);
        let (small, grey) = (line(48, "yuvj420p(pc), 320x240", ""), line(49, "gray(pc), 768x576", ""));
        let one = line(0, "yuvj420p(pc), 3000x2000", " (default)");
        assert_eq!((heic_whole(&format!("{one}{small}{grey}")), heic_embedded(&format!("{one}{small}{grey}"))), (Some(0), Some(48)), "the small picture inside is for when that fails");
        assert_eq!(heic_whole(&format!("  Stream group #0:0[0x31]: Tile Grid: hevc, yuvj420p(pc), 4032x3024 (default)\n{small}{grey}")), None, "a grid");
    }

    #[test]
    fn heic_takes_the_grid_that_is_the_photo() {
        let (grey, photo) = ("  Stream group #0:0[0x5]: Tile Grid: hevc (Rext), gray(pc), 1024x1024\n", "  Stream group #0:1[0x12]: Tile Grid: hevc, yuvj420p(pc), 4032x3024 (default)\n");
        assert_eq!([heic_grid(&format!("{grey}{photo}")), heic_grid(&format!("{photo}{grey}")), heic_grid("")], [1, 0, 0]);
    }

    #[test]
    fn a_grey_preview_of_a_heic_goes_and_the_rest_stays() {
        let d = tmp("grey");
        // SOI, then a frame of 320 by 240 whose three parts have these sizes
        let jpeg = |parts: [u8; 3]| [&[0xFF, 0xD8, 0xFF, 0xC0, 0, 17, 8, 0, 240, 1, 64, 3, 1, parts[0], 0, 2, parts[1], 1, 3, parts[2], 1][..], &[0xFF, 0xDA]].concat();
        let (grey, colour) = (jpeg([0x12, 0x12, 0x12]), jpeg([0x22, 0x11, 0x11]));
        assert!(from_grey(&grey) && !from_grey(&colour) && !from_grey(b"") && !from_grey(&grey[..15]));
        let photo = |k: u8, name: &str, bytes: &[u8]| {
            let (key, path) = (format!("{k:016x}"), d.join(name));
            fs::write(&path, "the photo").unwrap();
            fs::write(d.join(format!("{key}-full.jpg")), &grey).unwrap();
            if !bytes.is_empty() { fs::write(d.join(format!("{key}.jpg")), bytes).unwrap(); }
            with_thumbs(vec![Clip { game: "2024-03".into(), name: stem(&path), key, path: text(&path), size: 9, mtime: 0, thumb: String::new(), cloud: false, named: String::new(), small: false }], &d, &there(&d)).remove(0)
        };
        let library = vec![photo(1, "ghost.HEIC", &grey), photo(2, "good.heic", &colour), photo(3, "mono.jpg", &grey), photo(4, "none.heic", b"")];
        let review = vec![Flagged { clip: photo(5, "odd.heif", &grey), rel: String::new(), target: String::new() }];
        let mut p = Photos { root: String::new(), library, review, mark: String::new() };
        let mut old = serde_json::from_slice::<Photos>(&serde_json::to_vec(&p).unwrap()).unwrap();
        for list in [&mut p, &mut old] { // the second one still names what the first took away
            assert!(drop_grey(list, &d));
            assert_eq!(list.library.iter().chain([&list.review[0].clip]).map(|c| !c.thumb.is_empty()).collect::<Vec<_>>(), [false, true, true, false, false]);
        }
        assert_eq!((1..=5).map(|k| d.join(format!("{k:016x}.jpg")).exists()).collect::<Vec<_>>(), [false, true, true, false, false]);
        assert!((1..=5).all(|k| d.join(format!("{k:016x}-full.jpg")).exists()), "the full size copies were always right");
        assert!(["ghost.HEIC", "good.heic", "mono.jpg", "none.heic", "odd.heif"].iter().all(|f| fs::read(d.join(f)).unwrap() == b"the photo"));
        assert!(!drop_grey(&mut Photos { root: String::new(), library: vec![], review: vec![], mark: String::new() }, &d), "no photos: look again next time");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn the_saved_list_comes_in_pieces_and_loses_none() {
        let one = |n: usize| Clip { named: String::new(), game: "2024-03".into(), name: n.to_string(), key: String::new(), path: String::new(), size: n as u64, mtime: 0, thumb: String::new(), cloud: false, small: false };
        for n in [0, 1, PIECE, PIECE * 2 + 3] {
            let mut p = Photos { root: "r".into(), library: (0..n).map(one).collect(), review: vec![Flagged { clip: one(9), rel: String::new(), target: String::new() }], mark: "m".into() };
            let first = piece(&mut p);
            assert_eq!((first.review.len(), first.mark.as_str()), (1, "m"));
            let (mut all, mut last) = (first.library, 0);
            if all.len() == PIECE { loop { let next = piece(&mut p); last = next.library.len(); assert!(next.review.is_empty()); all.extend(next.library); if last < PIECE { break; } } }
            assert!(last < PIECE);
            assert!(all.iter().enumerate().all(|(i, c)| c.size == i as u64) && all.len() == n);
        }
    }
}

/// For fuzz.rs: the first bytes of a picture, and the files of the clipboard.
#[cfg(test)]
pub(crate) fn shake_bytes(g: &mut crate::fuzz::Gen, b: &[u8]) {
    g.run("jpeg_size", || jpeg_size(b));
    g.run("from_grey", || from_grey(b));
    g.run("mark", || drop(mark(b)));
    g.run("dropped", || drop(dropped(b)));
}
