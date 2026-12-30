//! The user's own media files, read only. This module never renames or deletes anything in them, and moves one thing: a show between Series and Anime, when he picks its kind.
//!   02_Files\Media\Movies   one video per film
//!   02_Files\Media\Series, Anime   a folder per show, optional season folders
//!   02_Files\Media\Manga, Comics   a folder per series; a chapter is a .cbz or a folder of images
//!   03_Gaming\Clips, Screenshots   a folder per game, or loose files named `Game 2026-11-30 ...`; their other folders are in captures.rs
//! Where he stopped is the one thing written: Life OS\media\progress.md, one line per file: `- Movies/Heat.mp4 · 734 · done`.
//! The one other change: `clips_recycle` moves chosen clips or screenshots to the bin, `OneDrive\_trash`, where he can restore them.
//! `convert.rs` marks videos that will not play (`Entry.bad`) and writes the playable copy next to the original; the original stays and is hidden here once a playable copy exists.

pub(crate) use crate::notes::claim;
use crate::convert;
use crate::notes::{item, read, root, saving, write_atomic};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::{fs, io, time::UNIX_EPOCH};
use tauri::Manager;

type R<T> = Result<T, String>;

pub(crate) const VIDEO: &[&str] = &["mp4", "m4v", "webm", "mkv", "mov", "avi", "ogv"];
pub(crate) const IMAGE: &[&str] = &["jpg", "jpeg", "png", "webp", "gif", "avif", "bmp"];

/// One file or one image folder. `rel` is the path under the library root with `/`, the key in progress.md.
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Entry {
    pub name: String, pub sub: String, pub rel: String, pub path: String, pub size: u64, pub mtime: u64,
    /// The lower-case extension, or `dir` for a folder of images.
    pub kind: String,
    /// Why a video will not play in the app, like `MKV container, HEVC video`; empty when it plays.
    pub bad: String,
    /// A picture saved next to a video with the same name (`<name>.jpg`, `.webp` or `.png`), like a YouTube thumbnail; empty if none.
    pub art: String,
    /// For a video as in `Clip`: the name of its small picture, the picture when it is there, and whether the file is only in the cloud.
    pub key: String, pub thumb: String, pub cloud: bool,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Group { pub name: String, pub items: Vec<Entry> }

#[derive(Serialize, Debug, Default, PartialEq)]
pub struct Library { pub root: String, pub movies: Vec<Entry>, pub youtube: Vec<Entry>, pub series: Vec<Group>, pub anime: Vec<Group>, pub manga: Vec<Group>, pub comics: Vec<Group> }

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct Clip { pub game: String, pub name: String, pub path: String, pub size: u64, pub mtime: u64, pub key: String, pub thumb: String, pub cloud: bool, /** Its name in an album, for one of the other folders of clips and screenshots (captures.rs). */ #[serde(default, skip_serializing_if = "String::is_empty")] pub named: String, /** Its preview is one of the small ones from before. */ #[serde(default, skip_serializing_if = "std::ops::Not::not")] pub small: bool }

#[derive(Serialize, Debug, PartialEq)]
pub struct Prog { pub rel: String, pub pos: u64, pub done: bool }

// ---- Small helpers ----

/// Compares text with digit runs as numbers, ignoring case: `ch 2` before `ch 10`.
pub fn natural(a: &str, b: &str) -> Ordering {
    let (mut a, mut b) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (a.peek().copied(), b.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, _) => return Ordering::Less,
            (_, None) => return Ordering::Greater,
            (Some(x), Some(y)) if x.is_ascii_digit() && y.is_ascii_digit() => {
                let run = |it: &mut std::iter::Peekable<std::str::Chars>| {
                    let mut s = String::new();
                    while let Some(c) = it.next_if(char::is_ascii_digit) { s.push(c); }
                    s.trim_start_matches('0').to_string()
                };
                let (n, m) = (run(&mut a), run(&mut b));
                match n.len().cmp(&m.len()).then_with(|| n.cmp(&m)) { Ordering::Equal => {}, o => return o }
            }
            (Some(x), Some(y)) => {
                match x.to_lowercase().cmp(y.to_lowercase()) { Ordering::Equal => { a.next(); b.next(); }, o => return o }
            }
        }
    }
}

fn ext(p: &Path) -> String { p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase() }
fn has(p: &Path, list: &[&str]) -> bool { list.contains(&ext(p).as_str()) }
fn is_video(p: &Path) -> bool { has(p, VIDEO) }
pub(crate) fn is_image(p: &Path) -> bool { has(p, IMAGE) }
pub(crate) fn text(p: &Path) -> String { p.to_string_lossy().replace('\\', "/") }
pub(crate) fn rel(base: &Path, p: &Path) -> String { text(p.strip_prefix(base).unwrap_or(p)) }
pub(crate) fn stem(p: &Path) -> String { p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default() }
pub(crate) fn mtime(md: &fs::Metadata) -> u64 { md.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_millis() as u64) }

/// One thing in a folder, with what the folder's own list says about it. Windows gives kind, size and time with each
/// name; asking for them again opens the file, and 30,000 photos were opened three times on each look at the page.
pub(crate) struct Kid { pub path: PathBuf, pub md: fs::Metadata }

/// The children of a folder in natural order; empty when the folder is missing.
pub(crate) fn kids(dir: &Path) -> Vec<Kid> {
    let mut v: Vec<(String, Kid)> = fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| {
        let (path, md) = (e.path(), e.metadata().ok()?);
        let md = if md.is_symlink() { fs::metadata(&path).ok()? } else { md };
        Some((e.file_name().to_string_lossy().into_owned(), Kid { path, md }))
    }).collect();
    if crate::vault::secret(dir) { // a locked file goes by the name it had
        for (n, k) in &mut v { if k.md.is_file() && let Some(p) = crate::vault::bare(&k.path) { *n = p.file_name().unwrap_or_default().to_string_lossy().into_owned(); k.path = p; } }
        v.sort_by(|a, b| a.0.cmp(&b.0));
        v.dedup_by(|a, b| a.0 == b.0); // both are there for a moment
    }
    v.sort_by(|a, b| natural(&a.0, &b.0));
    v.into_iter().map(|x| x.1).collect()
}

/// Every file under `dir` (at most `depth` folders down) that `keep` accepts.
pub(crate) fn files(dir: &Path, depth: u8, keep: fn(&Path) -> bool, out: &mut Vec<Kid>) {
    for k in kids(dir) {
        if k.md.is_dir() { if depth > 0 { files(&k.path, depth - 1, keep, out); } } else if keep(&k.path) { out.push(k); }
    }
}

fn entry(root: &Path, series: &Path, k: &Kid, kind: &str) -> Option<Entry> {
    let (p, md) = (k.path.as_path(), &k.md);
    let sub = p.parent().filter(|d| *d != series).map(|d| rel(series, d)).unwrap_or_default();
    let name = if kind == "dir" { p.file_name()?.to_string_lossy().into_owned() } else { stem(p) };
    Some(Entry { name, sub, rel: rel(root, p), path: text(p), size: if kind == "dir" { 0 } else { md.len() }, mtime: mtime(md), kind: kind.into(), bad: String::new(), art: String::new(), key: String::new(), thumb: String::new(), cloud: false })
}

/// The entries of video files, with `bad` filled in. An original is hidden when a playable `<name>.mp4` or `<name> (playable).mp4` sits next to it.
fn videos(root: &Path, base: &Path, list: &[Kid]) -> Vec<Entry> {
    let mut v: Vec<Entry> = list.iter().filter_map(|k| {
        let mut e = entry(root, base, k, &ext(&k.path))?;
        e.cloud = cloud_only(&k.md);
        e.key = thumb_key(&e.path, e.size, e.mtime);
        e.bad = convert::bad(&k.path, e.size, e.mtime, e.cloud);
        e.art = art(&k.path);
        Some(e)
    }).collect();
    hide_originals(&mut v);
    for e in &mut v { if let Some(n) = e.name.strip_suffix(" (playable)") { e.name = n.to_string(); } }
    v
}

/// The picture next to a video with its name, if there is one.
fn art(video: &Path) -> String {
    ["jpg", "webp", "png"].iter().map(|x| video.with_extension(x)).find(|p| p.is_file()).map(|p| text(&p)).unwrap_or_default()
}

fn hide_originals(v: &mut Vec<Entry>) {
    let copies: Vec<(PathBuf, String)> = v.iter().filter(|e| e.kind == "mp4" && e.bad.is_empty()).map(|e| (PathBuf::from(&e.path), stem(Path::new(&e.path)))).collect();
    v.retain(|e| {
        let (p, s) = (Path::new(&e.path), stem(Path::new(&e.path)));
        !copies.iter().any(|(cp, cs)| cp != p && cp.parent() == p.parent() && (*cs == s || *cs == format!("{s} (playable)")))
    });
}

fn by_rel(v: &mut [Entry]) { v.sort_by(|a, b| natural(&a.rel, &b.rel)); }

/// The pictures of a chapter that is a folder, in reading order.
fn pages_of(dir: &Path) -> Vec<String> { kids(dir).iter().filter(|f| f.md.is_file() && is_image(&f.path)).map(|f| text(&f.path)).collect() }

/// Chapters under a series folder: each .cbz or .cbr, and each folder that holds images. A look stops at the first image: the
/// pages are read when the chapter opens (`library_pages`), not for every chapter there is.
fn chapters(root: &Path, series: &Path, dir: &Path, depth: u8, out: &mut Vec<Entry>) {
    for k in kids(dir) {
        if k.md.is_dir() {
            let holds = fs::read_dir(&k.path).into_iter().flatten().flatten().any(|f| is_image(&f.path()) && f.file_type().is_ok_and(|t| !t.is_dir()));
            if holds { out.extend(entry(root, series, &k, "dir")); }
            else if depth > 0 { chapters(root, series, &k.path, depth - 1, out); }
        } else if matches!(ext(&k.path).as_str(), "cbz" | "cbr") {
            out.extend(entry(root, series, &k, &ext(&k.path)));
        }
    }
}

fn groups(root: &Path, dir: &Path, comic: bool) -> Vec<Group> {
    kids(dir).into_iter().filter(|d| d.md.is_dir()).map(|d| d.path).filter_map(|d| {
        let mut items = vec![];
        if comic { chapters(root, &d, &d, 3, &mut items); }
        else {
            let mut fs = vec![];
            files(&d, 3, is_video, &mut fs);
            items = videos(root, &d, &fs);
        }
        by_rel(&mut items);
        (!items.is_empty()).then(|| Group { name: d.file_name().unwrap_or_default().to_string_lossy().into_owned(), items })
    }).collect()
}

/// `part`: "read" is the manga and comics, "watch" the videos, anything else is all. Read must not wait for the videos: ffprobe opens
/// each new one, about 0.1 s a file, before the list is told.
pub fn scan_library(media: &Path, part: &str) -> Library {
    let mut l = Library { root: media.to_string_lossy().into_owned(), ..Library::default() };
    if part != "watch" { (l.manga, l.comics) = (groups(media, &media.join("Manga"), true), groups(media, &media.join("Comics"), true)); }
    if part == "read" { return l; }
    let mut fs = vec![];
    files(&media.join("Movies"), 2, is_video, &mut fs);
    l.movies = videos(media, &media.join("Movies"), &fs);
    by_rel(&mut l.movies);
    let mut yt = vec![];
    files(&media.join("YouTube"), 1, is_video, &mut yt);
    l.youtube = videos(media, &media.join("YouTube"), &yt);
    l.youtube.sort_by(|a, b| b.mtime.cmp(&a.mtime).then_with(|| natural(&a.name, &b.name))); // newest first
    (l.series, l.anime) = (groups(media, &media.join("Series"), false), groups(media, &media.join("Anime"), false));
    l
}

/// The keys of all videos in the library, so their small pictures are kept (photos.rs). It opens no file, it only lists the folders.
pub(crate) fn video_keys(media: &Path) -> Vec<String> {
    let mut all = vec![];
    // A show's folder is one more level than in `groups`.
    for (dir, depth) in [("Movies", 2), ("YouTube", 1), ("Series", 4), ("Anime", 4)] { files(&media.join(dir), depth, is_video, &mut all); }
    all.iter().map(|k| thumb_key(&text(&k.path), k.md.len(), mtime(&k.md))).collect()
}

/// Moves a show's folder between `Series` and `Anime`. Refused when the other folder has that name already.
pub fn move_show(media: &Path, name: &str, anime: bool) -> R<()> {
    let one = matches!(Path::new(name).components().collect::<Vec<_>>()[..], [std::path::Component::Normal(_)]);
    let (from, to) = if anime { ("Series", "Anime") } else { ("Anime", "Series") };
    let (src, dst) = (media.join(from).join(name), media.join(to).join(name));
    if !one || !src.is_dir() { return Err("That show is not in its folder any more".into()); }
    if dst.exists() { return Err(format!("{to} already has a folder called {name}")); }
    fs::create_dir_all(media.join(to)).map_err(|e| e.to_string())?;
    fs::rename(&src, &dst).map_err(|e| format!("Could not move {name}. Close the video if it is playing. ({e})"))
}

/// progress.md after that move: where he stopped follows the files.
pub fn move_progress(text: &str, name: &str, anime: bool) -> String {
    let (from, to) = if anime { ("Series", "Anime") } else { ("Anime", "Series") };
    text.replace(&format!("- {from}/{name}/"), &format!("- {to}/{name}/"))
}

/// The first date at or after char `from`, `2026-11-30` or `11_30_2026`, as (start, end).
fn date_at(c: &[char], from: usize) -> Option<(usize, usize)> {
    let run = |i: usize, n: usize| (i..i + n).all(|k| c.get(k).is_some_and(char::is_ascii_digit));
    let exact = |i: usize, n: usize| run(i, n) && !run(i + n, 1);
    let sep = |i: usize| c.get(i).is_some_and(|x| matches!(x, '-' | '.' | '_'));
    (from..c.len()).filter(|&i| i == 0 || !c[i - 1].is_alphanumeric()).find_map(|i| {
        if exact(i, 4) && sep(i + 4) && run(i + 5, 2) {
            let day = sep(i + 7) && run(i + 8, 2);
            return Some((i, i + if day { 10 } else { 7 }));
        }
        (1..=2).find_map(|n| (1..=2).find(|&m| exact(i, n) && sep(i + n) && exact(i + n + 1, m) && sep(i + n + 1 + m) && exact(i + n + 2 + m, 4)).map(|m| (i, i + n + m + 6)))
    })
}

/// The end of the time written after a date (`22-10-05`, `10_05 PM`), or `from` when there is none.
fn time_end(c: &[char], from: usize) -> usize {
    let digits = |i: usize| c[i.min(c.len())..].iter().take_while(|x| x.is_ascii_digit()).count();
    let two = |i: usize| digits(i) == 2;
    let sep = |i: usize| c.get(i).is_some_and(|x| matches!(x, '-' | '.' | '_' | ':'));
    let mut i = from;
    while c.get(i).is_some_and(|x| matches!(x, ' ' | '_' | '-' | 'T')) { i += 1; }
    if digits(i) == 6 { return i + 6; } // `Screenshot 2026-11-30 221005`, as Windows writes it
    if !(two(i) && sep(i + 2) && two(i + 3)) { return from; }
    i += 5;
    while sep(i) && two(i + 1) { i += 3; }
    let tail: String = c[i..].iter().take(4).collect();
    if tail == ".DVR" { i + 4 } else if (tail.starts_with(" AM") || tail.starts_with(" PM")) && !c.get(i + 3).is_some_and(|x| x.is_alphanumeric()) { i + 3 } else { i }
}

/// The game in a loose file name: the text before the first date, `Elden Ring 2026-11-30 22-10-05` or `Valheim 11_30_2026`.
fn game_of(stem: &str) -> String {
    let c: Vec<char> = stem.chars().collect();
    let Some((i, _)) = date_at(&c, 1) else { return "Other".into() };
    let name: String = c[..i].iter().collect();
    let name = name.trim_matches(|x| " -_.".contains(x));
    if name.is_empty() { "Other".into() } else { name.into() }
}

/// The part of a clip's name that says its game or its date, so a rename must keep it. A loose file: from the start
/// through the date. A file in a game folder: only the date and time the page reads (`clipDate`), with the word that
/// marks a recording. (start, end) in chars.
fn kept_part(c: &[char], loose: bool) -> Option<(usize, usize)> {
    let stamp = (0..c.len()).find_map(|i| {
        let (at, end) = date_at(c, i)?;
        let time = time_end(c, end);
        (at == i && end - at == 10 && c[at + 4] == '-' && c[at + 7] == '-' && time >= end + 7).then_some((at, time))
    }).map(|(at, end)| {
        let before: String = c[..at].iter().collect();
        let word = ["Screen Recording ", "Recording "].into_iter().find(|w| before.strip_suffix(w).is_some_and(|b| b.is_empty() || b.ends_with(' ')));
        (at - word.map_or(0, str::len), end)
    });
    let game = if loose { date_at(c, 1).map(|(_, end)| (0, time_end(c, end))) } else { None };
    match (game, stamp) {
        (Some((_, a)), Some((_, b))) => Some((0, a.max(b))),
        (Some(g), None) => Some(g),
        (None, s) => s,
    }
}

/// The part of the name the user may change: all of it, less what `kept_part` holds back.
pub(crate) fn title_of(stem: &str, loose: bool) -> String {
    let c: Vec<char> = stem.chars().collect();
    let Some((a, b)) = kept_part(&c, loose) else { return stem.into() };
    let trim = |s: &[char]| s.iter().collect::<String>().trim_matches(|x| " -_.".contains(x)).to_string();
    format!("{} {}", trim(&c[..a]), trim(&c[b..])).trim().to_string()
}

/// The new name of a clip or screenshot: the typed title with the game and date parts of the old name.
/// A typed name that still holds them (Undo gives the whole old name) is taken as it is.
pub(crate) fn keep_parts(stem: &str, loose: bool, typed: &str) -> String {
    let c: Vec<char> = stem.chars().collect();
    let Some((a, b)) = kept_part(&c, loose) else { return typed.into() };
    let kept: String = c[a..b].iter().collect();
    // The old name may have no "Recording": then that word is one the user typed.
    let day = kept.strip_prefix("Screen ").unwrap_or(&kept).trim_start_matches("Recording ");
    if (a == 0 && typed.starts_with(&kept)) || (a > 0 && typed.contains(day)) { typed.into() }
    else if typed == title_of(stem, loose) { stem.into() }
    else if a == 0 { format!("{kept} {typed}") }
    else { format!("{typed} {kept}") }
}

/// The game of a file by its name in an album, without `clips/`. A file in a folder belongs to that folder's game. What another program
/// saved is no game's (`~Windows/2026-09/a.png`, see captures.rs), unless it lies in the folder of one.
pub(crate) fn game_at(rel: &str, stem: &str) -> String {
    const DESKTOP: &str = "Desktop";
    let Some((top, rest)) = rel.split_once('/') else { return game_of(stem) };
    let Some(place) = top.strip_prefix('~') else { return top.into() };
    let month = |g: &str| g.len() == 7 && g.char_indices().all(|(i, c)| if i == 4 { c == '-' } else { c.is_ascii_digit() });
    match rest.split_once('/') {
        Some((g, _)) if place != "Clipchamp" && !month(g) => g.into(),
        None if !["Windows", "Screen Recordings"].contains(&place) => match game_of(stem) { g if ["Screenshot", "Screen Recording", "Recording", "Clip"].contains(&g.as_str()) => DESKTOP.into(), g => g },
        _ => DESKTOP.into(),
    }
}

/// Clips or screenshots, newest first.
pub fn scan_clips(dir: &Path, shots: bool) -> Vec<Clip> { scan_under(dir, "", shots) }
/// The same for a folder whose files have `mark` before their names in an album.
pub(crate) fn scan_under(dir: &Path, mark: &str, shots: bool) -> Vec<Clip> {
    let mut all = vec![];
    files(dir, 5, if shots { is_image } else { is_video }, &mut all);
    let mut v: Vec<Clip> = all.iter().map(|k| clip(game_at(&format!("{mark}{}", rel(dir, &k.path)), &stem(&k.path)), k)).collect();
    newest(&mut v);
    v
}
pub(crate) fn newest(v: &mut [Clip]) {
    v.sort_by(|a, b| b.mtime.cmp(&a.mtime).then_with(|| natural(&a.name, &b.name)));
}

/// A picture or video as the pages know it.
pub(crate) fn clip(game: String, k: &Kid) -> Clip {
    let (path, size, mtime) = (text(&k.path), k.md.len(), mtime(&k.md));
    Clip { game, name: stem(&k.path), key: thumb_key(&path, size, mtime), path, size, mtime, thumb: String::new(), cloud: cloud_only(&k.md), named: String::new(), small: false }
}

// ---- Thumbnails ----

/// Names a cached preview by path, size and time, so a changed file gets a new one.
pub fn thumb_key(path: &str, size: u64, mtime: u64) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in format!("{path}|{size}|{mtime}").bytes() { h = (h ^ b as u64).wrapping_mul(0x100000001b3); }
    format!("{h:016x}")
}

/// A OneDrive file that is not on this disk. Reading it would download it, so no preview is made from it.
#[cfg(windows)]
pub(crate) fn cloud_only(md: &fs::Metadata) -> bool { use std::os::windows::fs::MetadataExt; md.file_attributes() & 0x0044_1000 != 0 } // RECALL_ON_DATA_ACCESS | RECALL_ON_OPEN | OFFLINE
#[cfg(not(windows))]
pub(crate) fn cloud_only(_: &fs::Metadata) -> bool { false }

pub(crate) fn thumbs_dir() -> PathBuf { PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join(r"LifeOSDesktop\thumbs") }

/// Fills in `thumb` with the cached file when there is one. `there` is what previews.rs found in the folder.
pub(crate) fn with_thumbs(mut v: Vec<Clip>, dir: &Path, there: &std::collections::HashMap<String, bool>) -> Vec<Clip> {
    let base = text(dir);
    for c in &mut v { let f = format!("{}.jpg", c.key); if let Some(small) = there.get(&f) { c.thumb = format!("{base}/{f}"); c.small = *small; } }
    v
}

/// The same for the videos of the library.
fn video_thumbs(l: &mut Library, dir: &Path, there: &HashMap<String, bool>) {
    let base = text(dir);
    for e in l.movies.iter_mut().chain(&mut l.youtube).chain(l.series.iter_mut().chain(&mut l.anime).flat_map(|g| &mut g.items)) {
        let f = format!("{}.jpg", e.key);
        if there.contains_key(&f) { e.thumb = format!("{base}/{f}"); }
    }
}

pub(crate) fn key_ok(k: &str) -> bool { k.len() == 16 && k.bytes().all(|b| b.is_ascii_hexdigit()) }

// ---- Progress ----

const PROGRESS_START: &str = "# Media progress\n\nOne line per file: path under 02_Files\\Media, seconds (video) or page (comic), and done once finished.\n\n";

/// `- Movies/Heat.mp4 · 734 · done`; the number and `done` are both optional.
pub fn parse_progress(text: &str) -> Vec<Prog> {
    text.lines().filter_map(|l| {
        let all = item(l)?.trim();
        let (rest, done) = all.strip_suffix(" · done").map_or((all, false), |r| (r.trim_end(), true));
        let (rel, pos) = rest.rsplit_once(" · ").and_then(|(r, n)| Some((r, n.trim().parse().ok()?))).unwrap_or((rest, 0));
        let rel = rel.trim().to_string(); // the name itself may hold a ` · `
        (!rel.is_empty()).then_some(Prog { rel, pos, done })
    }).collect()
}

/// Writes the line of `rel` at the end, so the last line is what he opened last. Every other line stays as written.
pub fn set_progress(text: &str, rel: &str, pos: u64, done: bool) -> R<String> {
    if rel.trim().is_empty() || rel.contains(['\n', '\r']) { return Err("Bad file name".into()); }
    let new = format!("- {rel} · {pos}{}", if done { " · done" } else { "" });
    let mut lines: Vec<String> = if text.trim().is_empty() { PROGRESS_START.lines().map(String::from).collect() } else { text.lines().map(String::from).collect() };
    if let Some(i) = lines.iter().position(|l| parse_progress(l).first().is_some_and(|p| p.rel == rel)) { lines.remove(i); }
    lines.push(new);
    let mut s = lines.join("\n");
    s.push('\n');
    Ok(s)
}

/// The line that a file had, and which line of the text it was.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stood { line: usize, raw: String }
/// What `seen` changed: these files, and the lines of those that had one.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Seen { rels: Vec<String>, was: Vec<Stood> }

/// Notes files as seen, all in one write. One that is done already stays as it is.
pub fn seen(text: &str, mut rels: Vec<String>) -> R<(String, Seen)> {
    let done: HashSet<String> = parse_progress(text).into_iter().filter(|p| p.done).map(|p| p.rel).collect();
    rels.retain(|r| !done.contains(r));
    let was = text.lines().enumerate().filter(|(_, l)| parse_progress(l).pop().is_some_and(|p| rels.contains(&p.rel))).map(|(line, l)| Stood { line, raw: l.into() }).collect();
    let mut t = text.to_string();
    for rel in &rels { t = set_progress(&t, rel, 0, true)?; }
    Ok((t, Seen { rels, was }))
}

/// Takes `seen` back: each file has the line it had, where it stood. One that he opened since then keeps its new place.
pub fn unseen(text: &str, Seen { rels, was }: &Seen) -> String {
    let of = |l: &str| parse_progress(l).pop();
    let gone: HashSet<String> = parse_progress(text).into_iter().filter(|p| p.done && p.pos == 0 && rels.contains(&p.rel)).map(|p| p.rel).collect();
    let mut v: Vec<String> = text.lines().filter(|l| of(l).is_none_or(|p| !gone.contains(&p.rel))).map(String::from).collect();
    for s in was { if of(&s.raw).is_some_and(|p| gone.contains(&p.rel)) { v.insert(s.line.min(v.len()), s.raw.clone()); } }
    if v.is_empty() { String::new() } else { v.join("\n") + "\n" }
}

/// The place of a file that got another one: a film that was made playable is watched on where he stopped. Its line stays where it is.
pub fn place_moved(text: &str, from: &str, to: &str) -> String {
    let of = |l: &str| parse_progress(l).pop().map(|p| p.rel);
    if !text.lines().any(|l| of(l).as_deref() == Some(from)) { return text.into(); }
    text.split_inclusive('\n').filter(|l| of(l).as_deref() != Some(to)).map(|l| if of(l).as_deref() == Some(from) { l.replacen(from, to, 1) } else { l.into() }).collect()
}

// ---- Commands ----

pub(crate) fn onedrive() -> PathBuf { root().ancestors().nth(2).map(Path::to_path_buf).unwrap_or_default() } // or the folder he chose in its place (homedir.rs)
pub(crate) fn media_dir() -> PathBuf { onedrive().join(r"02_Files\Media") }
pub(crate) fn gaming(kind: &str) -> R<PathBuf> {
    match kind { "clips" => Ok(onedrive().join(r"03_Gaming\Clips")), "shots" => Ok(onedrive().join(r"03_Gaming\Screenshots")), _ => Err(format!("Unknown folder: {kind}")) }
}
fn progress_path() -> PathBuf { root().join("media").join("progress.md") }

/// The page may load files only from these folders.
pub(crate) fn allow(app: &tauri::AppHandle, dir: &Path) { if dir.is_dir() { let _ = app.asset_protocol_scope().allow_directory(dir, true); } }

/// Focus beats saved for offline play, `<Life OS>\focus\beats\<YouTube id>.m4a`: id -> path.
pub fn beats_in(dir: &Path) -> std::collections::HashMap<String, String> {
    let ok = |p: &Path| p.extension().is_some_and(|x| x == "m4a") && !p.to_string_lossy().ends_with(".part.m4a");
    fs::read_dir(dir).map(|rd| rd.flatten().map(|e| e.path()).filter(|p| ok(p)).filter_map(|p| Some((p.file_stem()?.to_str()?.to_string(), p.to_string_lossy().into_owned()))).collect()).unwrap_or_default()
}

#[tauri::command(async)]
pub fn focus_beats(app: tauri::AppHandle) -> std::collections::HashMap<String, String> { let d = root().join(r"focus\beats"); allow(&app, &d); beats_in(&d) }

#[tauri::command(async)]
pub fn library_scan(app: tauri::AppHandle, part: Option<String>) -> Library {
    let d = media_dir();
    allow(&app, &d);
    let part = part.unwrap_or_default();
    if part != "read" && crate::in_window() { convert::clean_parts(&d); convert::go_on(&d); } // the window is where a conversion runs
    let mut l = scan_library(&d, &part);
    if part != "read" {
        let t = thumbs_dir();
        let _ = fs::create_dir_all(&t);
        allow(&app, &t);
        video_thumbs(&mut l, &t, &crate::previews::there(&t));
    }
    l
}

/// The pages of a chapter that is a folder of images, read when it opens.
#[tauri::command(async)]
pub fn library_pages(path: String) -> R<Vec<String>> { pages_in(&media_dir(), &path) }
fn pages_in(media: &Path, path: &str) -> R<Vec<String>> {
    let dir = Path::new(path);
    if !dir.starts_with(media) { return Err(format!("Not a folder in the library: {path}")); }
    let pages = pages_of(dir);
    inside(media, &pages)?; // the same rule as for every file the page names
    Ok(pages)
}

#[tauri::command(async)]
pub fn clips_scan(app: tauri::AppHandle, kind: String) -> R<Vec<Clip>> {
    let all = crate::captures::all(&kind)?;
    for f in &all { allow(&app, &f.dir); }
    let t = thumbs_dir();
    let _ = fs::create_dir_all(&t);
    allow(&app, &t);
    let mut v: Vec<Clip> = all.iter().flat_map(|f| {
        let shots = f.scan(kind == "shots");
        // The page knows by itself what those of 03_Gaming are called in an album.
        shots.into_iter().map(|mut c| { if f.head.contains('~') { c.named = format!("{}{}", f.head, rel(&f.dir, Path::new(&c.path))); } c })
    }).collect();
    newest(&mut v);
    Ok(with_thumbs(v, &t, &crate::previews::there(&t)))
}

/// Saves a finished preview (JPEG bytes in the body). The key header must be a key from `clips_scan` or `library_scan`.
#[tauri::command(async)]
pub fn thumb_save(req: tauri::ipc::Request<'_>) -> R<String> {
    let key = req.headers().get("key").and_then(|v| v.to_str().ok()).unwrap_or_default().to_string();
    if !key_ok(&key) { return Err("Bad preview key".into()); }
    let tauri::ipc::InvokeBody::Raw(bytes) = req.body() else { return Err("No image data".into()) };
    let f = thumbs_dir().join(format!("{key}.jpg"));
    fs::create_dir_all(thumbs_dir()).map_err(|e| e.to_string())?;
    let part = crate::previews::part_of(&f);
    fs::write(&part, bytes).map_err(|e| e.to_string())?;
    crate::previews::put(&part, &f)?;
    crate::hide::kept(&key, &f)?;
    Ok(text(&f))
}

#[tauri::command(async)]
pub fn progress_list() -> R<Vec<Prog>> { Ok(parse_progress(&read(&progress_path())?)) }

#[tauri::command(async)]
pub fn progress_set(rel: String, pos: u64, done: bool) -> R<()> {
    let _saving = saving();
    let p = progress_path();
    write_atomic(&p, &set_progress(&read(&p)?, &rel, pos, done)?)
}

#[tauri::command(async)]
pub fn progress_seen(rels: Vec<String>) -> R<Seen> {
    let _saving = saving();
    let p = progress_path();
    let (new, was) = seen(&read(&p)?, rels)?;
    write_atomic(&p, &new)?;
    Ok(was)
}

#[tauri::command(async)]
pub fn progress_unseen(seen: Seen) -> R<()> {
    let _saving = saving();
    let p = progress_path();
    write_atomic(&p, &unseen(&read(&p)?, &seen))
}

pub(crate) fn move_place(from: &Path, to: &Path) {
    let (media, p, _saving) = (media_dir(), progress_path(), saving());
    let Ok(old) = read(&p) else { return };
    let new = place_moved(&old, &rel(&media, from), &rel(&media, to));
    if new != old { let _ = write_atomic(&p, &new); }
}

#[tauri::command(async)]
pub fn show_kind(name: String, anime: bool) -> R<()> {
    let _saving = saving();
    let p = progress_path();
    let old = read(&p)?;
    move_show(&media_dir(), &name, anime)?;
    let new = move_progress(&old, &name, anime);
    // Without its new place in progress.md the show would start from zero, so then the folder goes back.
    if new == old { Ok(()) } else { write_atomic(&p, &new).inspect_err(|_| { let _ = move_show(&media_dir(), &name, !anime); }) }
}

// ---- Delete (a move to the trash) ----

/// A free name in `dir`: `a.mp4`, then `a (2).mp4`, `a (3).mp4`.
pub(crate) fn free_name(dir: &Path, name: &str) -> PathBuf { free_but(dir, name, &HashSet::new()) }

/// The same, and none of `taken`: names in small letters that other files of this move get.
fn free_but(dir: &Path, name: &str, taken: &HashSet<String>) -> PathBuf {
    let (first, free) = (dir.join(name), |p: &Path| !p.exists() && !(crate::vault::secret(p) && crate::vault::taken(p)) && !taken.contains(&text(p).to_lowercase()));
    if free(&first) { return first; }
    let (stem, ext) = name.rsplit_once('.').map_or((name, String::new()), |(s, e)| (s, format!(".{e}")));
    (2..).map(|n| dir.join(format!("{stem} ({n}){ext}"))).find(|p| free(p)).unwrap_or(first)
}

/// Moves a file and never replaces one. To another disk it is copied; if the old one then cannot go, because he has it
/// open, the copy goes again. One in use on the same disk is not copied first: that took minutes for a long recording.
pub(crate) fn move_file(from: &Path, to: &Path) -> io::Result<()> {
    const OTHER_DISK: i32 = 17; // ERROR_NOT_SAME_DEVICE
    let Err(e) = claim(from, to) else { return Ok(()) };
    if e.raw_os_error() != Some(OTHER_DISK) || to.exists() || !from.is_file() { return Err(e); }
    carry(from, to)
}
/// Copies under another name first: a stop half way leaves no half photo under its own name.
fn carry(from: &Path, to: &Path) -> io::Result<()> {
    let mut part = to.as_os_str().to_owned();
    part.push(".part");
    let part = PathBuf::from(part);
    // On the disk before the first one goes: else a power cut could take both.
    let down = |_| fs::OpenOptions::new().write(true).open(&part).map_or(Ok(()), |f| f.sync_all()); // one marked read-only opens for no write
    fs::copy(from, &part).and_then(down).and_then(|()| claim(&part, to)).inspect_err(|_| { let _ = fs::remove_file(&part); })?;
    fs::remove_file(from).inspect_err(|_| { let _ = fs::remove_file(to); })
}

/// The same size, and the same first and last 4 MB: a whole photo, and enough of a film that nobody waits for 10 GB.
pub(crate) fn same_file(a: &Path, b: &Path) -> bool {
    use std::io::{Read, Seek, SeekFrom};
    const PART: u64 = 4 << 20;
    let read = || -> std::io::Result<bool> {
        let (mut a, mut b) = (fs::File::open(a)?, fs::File::open(b)?);
        let size = a.metadata()?.len();
        if size != b.metadata()?.len() { return Ok(false); }
        for at in [0, size.saturating_sub(PART)] {
            let part = |f: &mut fs::File| -> std::io::Result<Vec<u8>> { f.seek(SeekFrom::Start(at))?; let mut v = vec![]; f.take(PART).read_to_end(&mut v)?; Ok(v) };
            if part(&mut a)? != part(&mut b)? { return Ok(false); }
        }
        Ok(true)
    };
    read().unwrap_or(false)
}

/// The manifest text; only a missing file is empty. Any other read error stops the move, so a rewrite never wipes the log.
pub(crate) fn read_manifest(p: &Path) -> R<String> {
    match fs::read_to_string(p) { Ok(t) => Ok(t), Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()), Err(e) => Err(format!("Could not read the trash log: {e}")) }
}

/// Moves `file` to `<onedrive>\_trash\<day>\<path under onedrive>` and logs it in `manifest.md`. Only a file inside `folder` may move.
pub fn trash_move(onedrive: &Path, folder: &Path, file: &Path, day: &str, time: &str, why: &str) -> R<String> {
    let (mut kept, err) = trash_many(onedrive, folder, &[file.to_path_buf()], day, time, why);
    kept.pop().ok_or_else(|| err.unwrap_or_default())
}

/// The same for many files, with one write of the log. A file that cannot move stays and the others go on. Returns the
/// bin keys of what moved, and the first thing that went wrong. The log is written before the moves: if the computer
/// stops in between, a line without a file is skipped, but a file without a line would be lost in the bin.
pub fn trash_many(onedrive: &Path, folder: &Path, files: &[PathBuf], day: &str, time: &str, why: &str) -> (Vec<String>, Option<String>) {
    let (went, err) = trash_each(onedrive, folder, files, day, time, why);
    (went.into_iter().map(|w| w.1).collect(), err)
}
/// The same, with the file of each key.
pub(crate) fn trash_each(onedrive: &Path, folder: &Path, files: &[PathBuf], day: &str, time: &str, why: &str) -> (Vec<(PathBuf, String)>, Option<String>) {
    let _saving = saving();
    let (trash, mut err) = (onedrive.join("_trash"), None);
    let manifest = trash.join("manifest.md");
    let mut taken = HashSet::new();
    let mut plan: Vec<(&PathBuf, PathBuf)> = vec![];
    for f in files {
        let to = (|| {
            if f.components().any(|c| matches!(c, std::path::Component::ParentDir)) || !f.starts_with(folder) || !f.is_file() { return Err("That file is not in its folder any more".to_string()); }
            let rel_path = f.strip_prefix(onedrive).map_err(|_| "That file is not in the folder of your files".to_string())?;
            let dir = trash.join(day).join(rel_path.parent().unwrap_or(Path::new("")));
            fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            Ok(free_but(&dir, &f.file_name().unwrap_or_default().to_string_lossy(), &taken))
        })();
        match to { Ok(t) => { taken.insert(text(&t).to_lowercase()); plan.push((f, t)); } Err(e) => { err.get_or_insert(e); } }
    }
    if plan.is_empty() { return (vec![], err); }
    let line = |f: &Path, to: &Path| format!("{day} {time} | move | {} | {} | {why} | \n", text(f), rel(&trash, to));
    let logged = read_manifest(&manifest).and_then(|mut m| {
        if !m.is_empty() && !m.ends_with('\n') { m.push('\n'); }
        plan.iter().for_each(|(f, to)| m += &line(f, to));
        write_atomic(&manifest, &m)
    });
    if let Err(e) = logged { return (vec![], Some(e)); }
    let mut stayed = HashSet::new();
    plan.retain(|(f, to)| match move_file(f, to) { Ok(()) => true, Err(e) => { err.get_or_insert(format!("Could not move it: {e}")); stayed.insert(line(f, to)); false } });
    // Only the lines of those that stayed go out, from the log as it is now: another program may have added its own meanwhile.
    if !stayed.is_empty() { let _ = read_manifest(&manifest).and_then(|m| write_atomic(&manifest, &m.split_inclusive('\n').filter(|l| !stayed.contains(*l)).collect::<String>())); }
    (plan.iter().map(|(f, to)| (f.to_path_buf(), rel(&trash, to))).collect(), err)
}

/// Moves a YouTube download, and its subtitles next to it, to the OneDrive trash folder.
#[tauri::command(async)]
pub fn youtube_delete(path: String) -> R<Vec<String>> {
    let (od, folder) = (onedrive(), media_dir().join("YouTube"));
    let now = chrono::Local::now();
    let (day, time) = (now.format("%Y-%m-%d").to_string(), now.format("%H:%M").to_string());
    let file = Path::new(&path);
    let mut kept = vec![trash_move(&od, &folder, file, &day, &time, "deleted in Life OS watch")?];
    for ext in ["vtt", "jpg", "webp"] {
        let side = file.with_extension(ext);
        if side.is_file() { kept.extend(trash_move(&od, &folder, &side, &day, &time, "deleted in Life OS watch")); }
    }
    Ok(kept)
}

/// Moves checked files into the bin (`OneDrive\_trash`). Returns the bin keys of those that moved, for Undo: fewer keys
/// than files means that some stayed. An error only when none moved.
pub(crate) fn bin_files(folder: &Path, files: &[PathBuf], why: &str) -> R<Vec<String>> {
    let now = chrono::Local::now();
    let (kept, err) = trash_many(&onedrive(), folder, files, &now.format("%Y-%m-%d").to_string(), &now.format("%H:%M").to_string(), why);
    match err { Some(e) if kept.is_empty() => Err(e), _ => Ok(kept) }
}

/// The small copies of what went to the bin in the last hour, by their keys: Undo finds them again. The scan right after a delete took
/// them away, and a photo that came back stood grey until its copy was made once more.
static BINNED: std::sync::Mutex<Vec<(String, std::time::Instant)>> = std::sync::Mutex::new(Vec::new());
pub(crate) fn binned() -> std::collections::HashSet<String> {
    let mut l = BINNED.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    l.retain(|(_, at)| at.elapsed().as_secs() < 3600);
    l.iter().map(|(k, _)| k.clone()).collect()
}

/// The same for photos, clips and screenshots: what goes leaves its albums too, and finds them again when it comes back.
pub(crate) fn bin_shown(folder: &Path, files: &[PathBuf], why: &str) -> R<Vec<String>> {
    let now = chrono::Local::now();
    bin_shown_in(&onedrive(), &crate::hide::Home::here(), folder, files, &now.format("%Y-%m-%d").to_string(), &now.format("%H:%M").to_string(), why)
}
pub(crate) fn bin_shown_in(od: &Path, home: &crate::hide::Home, folder: &Path, files: &[PathBuf], day: &str, time: &str, why: &str) -> R<Vec<String>> {
    let _saving = saving();
    let names: HashMap<&PathBuf, String> = files.iter().filter_map(|f| Some((f, home.rel(&text(f), false)?))).collect();
    let keys: Vec<_> = files.iter().filter_map(|f| fs::metadata(f).ok().map(|m| (thumb_key(&text(f), m.len(), mtime(&m)), std::time::Instant::now()))).collect();
    BINNED.lock().unwrap_or_else(std::sync::PoisonError::into_inner).extend(keys); // before they go: a scan may run just now
    let (went, err) = trash_each(od, folder, files, day, time, why);
    crate::albums::deleted(&home.albums, &went.iter().filter_map(|(f, k)| Some((names.get(f)?.clone(), od.join("_trash").join(k)))).collect::<Vec<_>>());
    match err { Some(e) if went.is_empty() => Err(e), _ => Ok(went.into_iter().map(|w| w.1).collect()) }
}
/// `kept` is back from the bin and stands at `to` now.
pub(crate) fn back_in_albums(od: &Path, home: &crate::hide::Home, kept: &str, to: &str) -> R<()> {
    home.rel(to, false).map_or(Ok(()), |rel| crate::albums::came_back(&home.albums, &od.join("_trash").join(kept), &rel))
}

/// Every path must be an existing file inside `folder`, else nothing is returned.
pub(crate) fn inside(folder: &Path, paths: &[String]) -> R<Vec<PathBuf>> {
    paths.iter().map(|p| {
        let f = Path::new(p);
        // Windows drops a dot or space at a name's end, and reads `:` as a stream: `_private.` would be `_private`.
        let odd = f.strip_prefix(folder).is_ok_and(|r| r.components().any(|c| { let n = c.as_os_str().to_string_lossy(); n.contains(':') || n.ends_with(['.', ' ']) }));
        if odd || f.components().any(|c| matches!(c, std::path::Component::ParentDir)) || !f.starts_with(folder) || !f.is_file() { Err(format!("Not a file in the library: {p}")) } else { Ok(f.to_path_buf()) }
    }).collect()
}

/// Moves the chosen files to the bin (never a hard delete). All paths are checked first; one bad path moves nothing.
#[tauri::command(async)]
pub fn clips_recycle(kind: String, paths: Vec<String>) -> R<Vec<String>> {
    let files: Vec<PathBuf> = crate::captures::find(&kind, &paths)?.into_iter().map(|f| f.1).collect();
    bin_shown(&onedrive(), &files, "deleted in Life OS clips")
}

/// One clip or screenshot. The page asks `clips_recycle` now; a phone that still has the old page asks this.
#[tauri::command(async)]
pub fn clip_delete(kind: String, path: String, key: String) -> R<String> { let _ = key; Ok(clips_recycle(kind, vec![path])?.remove(0)) }

/// The subtitles saved next to a video as `<name>.vtt`; a playable copy `<name> (playable).mp4` uses its original's.
pub fn subs_for(video: &Path) -> Option<PathBuf> { Some(subs_name(video)).filter(|p| p.is_file()) }
pub(crate) fn subs_name(video: &Path) -> PathBuf {
    let s = stem(video);
    video.with_file_name(format!("{}.vtt", s.strip_suffix(" (playable)").unwrap_or(&s)))
}

/// The WebVTT text for a library video, or None when it has no subtitles.
#[tauri::command(async)]
pub fn library_subs(path: String) -> R<Option<String>> {
    let f = inside(&media_dir(), &[path])?.remove(0);
    Ok(subs_for(&f).and_then(|p| fs::read_to_string(p).ok()))
}

#[cfg(test)]
mod tests {
    #[test]
    fn beats_skip_unfinished_files() {
        let d = std::env::temp_dir().join(format!("lo-beats-{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        for f in ["abc.m4a", "def.part.m4a", "ghi.txt"] { fs::write(d.join(f), b"x").unwrap(); }
        let b = beats_in(&d);
        assert_eq!(b.keys().collect::<Vec<_>>(), ["abc"]);
        let _ = fs::remove_dir_all(&d);
    }

    use super::*;

    #[test]
    fn subs_sit_next_to_the_video() {
        let d = tmp("subs");
        for f in ["Ep 1.mp4", "Ep 1.vtt", "Ep 2 (playable).mp4", "Ep 2.vtt", "Ep 3.mp4"] { fs::write(d.join(f), "x").unwrap(); }
        assert_eq!(subs_for(&d.join("Ep 1.mp4")), Some(d.join("Ep 1.vtt")));
        assert_eq!(subs_for(&d.join("Ep 2 (playable).mp4")), Some(d.join("Ep 2.vtt")));
        assert_eq!(subs_for(&d.join("Ep 3.mp4")), None);
    }

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("life-os-lib-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }
    fn touch(d: &Path, rel: &str) { let p = d.join(rel); fs::create_dir_all(p.parent().unwrap()).unwrap(); fs::write(p, b"x").unwrap(); }

    #[test]
    fn youtube_tiles_get_the_thumbnail_next_to_them() {
        let d = tmp("art");
        touch(&d, "YouTube/Talk.mp4"); touch(&d, "YouTube/Talk.jpg"); touch(&d, "YouTube/Old.mp4");
        let lib = scan_library(&d, "watch");
        let by = |n: &str| lib.youtube.iter().find(|e| e.name == n).unwrap().art.clone();
        assert!(by("Talk").ends_with("Talk.jpg") && by("Old").is_empty());
        assert_eq!(lib.youtube.len(), 2, "the jpg is not a video");
    }

    #[test]
    fn manifest_read_error_is_not_empty() {
        let d = tmp("manifest");
        assert_eq!(read_manifest(&d.join("none.md")).unwrap(), "");
        assert!(read_manifest(&d).is_err()); // a folder cannot be read as text: an error, not ""
        fs::write(d.join("m.md"), "a\n").unwrap();
        assert_eq!(read_manifest(&d.join("m.md")).unwrap(), "a\n");
    }

    #[test]
    fn recycle_only_inside_folder() {
        let d = tmp("recycle");
        touch(&d, "Clips/G/a.mp4"); touch(&d, "Other/b.mp4");
        let c = d.join("Clips");
        let s = |p: PathBuf| p.to_string_lossy().to_string();
        assert_eq!(inside(&c, &[s(c.join("G/a.mp4"))]).unwrap().len(), 1);
        assert!(inside(&c, &[s(c.join("G/a.mp4")), s(d.join("Other/b.mp4"))]).is_err());
        assert!(inside(&c, &[s(c.join("G/../../Other/b.mp4"))]).is_err());
        assert!(inside(&c, &[s(c.join("G"))]).is_err());
        assert!(inside(&c, &[s(c.join("G/none.mp4"))]).is_err());
    }

    #[test]
    fn original_is_hidden_by_a_playable_copy() {
        let e = |p: &str, bad: &str| Entry { name: stem(Path::new(p)), sub: String::new(), rel: p.into(), path: format!("/m/{p}"), size: 1, mtime: 1, kind: ext(Path::new(p)), bad: bad.into(), art: String::new(), key: String::new(), thumb: String::new(), cloud: false };
        let mut v = vec![e("a.mkv", "MKV container"), e("a.mp4", ""), e("b.mkv", "MKV container"), e("b.mp4", "HEVC video"), e("c.mp4", "HEVC video"), e("c (playable).mp4", ""), e("S1/a.mkv", "MKV container")];
        hide_originals(&mut v);
        assert_eq!(v.iter().map(|x| x.rel.as_str()).collect::<Vec<_>>(), ["a.mp4", "b.mkv", "b.mp4", "c (playable).mp4", "S1/a.mkv"]);
    }

    #[test]
    fn natural_order() {
        let mut v = vec!["Ch 10", "ch 2", "Ch 1", "Ch 02a", "Season 1/E10", "Season 1/E9"];
        v.sort_by(|a, b| natural(a, b));
        assert_eq!(v, ["Ch 1", "ch 2", "Ch 02a", "Ch 10", "Season 1/E9", "Season 1/E10"]);
    }

    #[test]
    fn library_is_listed_in_order() {
        let d = tmp("lib");
        for f in ["Movies/Heat.mp4", "Movies/Arrival.mkv", "Movies/notes.txt", "Series/Show/Season 2/E1.mp4", "Series/Show/Season 1/E10.mp4", "Series/Show/Season 1/E2.mp4", "Series/Empty/readme.txt",
            "Manga/One/Ch 10.cbz", "Manga/One/Ch 2.cbz", "Manga/One/Old.cbr", "Manga/One/Ch 3/10.jpg", "Manga/One/Ch 3/9.jpg", "Manga/One/Ch 3/x.txt", "Comics/Two/Vol 1/Issue 1.cbz"] { touch(&d, f); }
        let l = scan_library(&d, "");
        assert_eq!(l.movies.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), ["Arrival", "Heat"]);
        assert_eq!(l.movies[1].rel, "Movies/Heat.mp4");
        assert_eq!(l.series.len(), 1);
        let eps: Vec<_> = l.series[0].items.iter().map(|e| (e.sub.as_str(), e.name.as_str())).collect();
        assert_eq!(eps, [("Season 1", "E2"), ("Season 1", "E10"), ("Season 2", "E1")]);
        let ch: Vec<_> = l.manga[0].items.iter().map(|e| (e.name.as_str(), e.kind.as_str())).collect();
        assert_eq!(ch, [("Ch 2", "cbz"), ("Ch 3", "dir"), ("Ch 10", "cbz"), ("Old", "cbr")]);
        let dir = &l.manga[0].items[1];
        let pages = pages_in(&d, &dir.path).unwrap();
        assert!(pages.len() == 2 && pages[0].ends_with("Ch 3/9.jpg") && pages[1].ends_with("Ch 3/10.jpg"));
        assert!(pages_in(&d.join("Manga/One"), &text(&d.join("Movies"))).is_err() && pages_in(&d.join("Manga"), &format!("{}/Manga/../Manga/One/Ch 3", text(&d))).is_err());
        let (read, watch) = (scan_library(&d, "read"), scan_library(&d, "watch"));
        let names = |g: &[Group]| g.iter().flat_map(|g| &g.items).map(|e| (e.rel.clone(), e.kind.clone(), e.size)).collect::<Vec<_>>();
        assert!(read.movies.is_empty() && read.series.is_empty() && watch.manga.is_empty() && watch.comics.is_empty(), "each page gets its own part");
        // Windows writes the time of a new folder a moment later, so the chapter that is a folder is compared by its name.
        assert_eq!((names(&read.manga), &read.comics, &watch.movies, &watch.series), (names(&l.manga), &l.comics, &l.movies, &l.series));
        assert_eq!((l.comics[0].items[0].sub.as_str(), l.comics[0].items[0].rel.as_str()), ("Vol 1", "Comics/Two/Vol 1/Issue 1.cbz"));
        assert!(scan_library(&d.join("nowhere"), "").movies.is_empty());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn episodes_find_their_small_pictures() {
        let d = tmp("small");
        for f in ["Movies/Set/Part/Heat.mp4", "Series/Show/A/B/C/E1.mp4", "Anime/Two/E1.mp4", "YouTube/Ch/Talk.mp4", "Manga/One/Ch 1.cbz"] { touch(&d, f); }
        let t = d.join("thumbs");
        let mut l = scan_library(&d, "");
        let ep = l.series[0].items[0].clone();
        let md = fs::metadata(&ep.path).unwrap();
        assert_eq!((ep.key.as_str(), ep.thumb.as_str(), ep.cloud), (thumb_key(&ep.path, md.len(), mtime(&md)).as_str(), "", false));
        assert!(key_ok(&ep.key) && l.manga[0].items[0].key.is_empty(), "only a video gets one");
        touch(&t, &format!("{}.jpg", ep.key)); // where thumb_save puts it
        video_thumbs(&mut l, &t, &crate::previews::there(&t));
        assert_eq!(l.series[0].items[0].thumb, format!("{}/{}.jpg", text(&t), ep.key));
        assert!(l.movies[0].thumb.is_empty() && l.manga[0].items[0].thumb.is_empty());
        let mut kept = video_keys(&d);
        let mut shown: Vec<_> = l.movies.iter().chain(&l.youtube).chain(l.series.iter().chain(&l.anime).flat_map(|g| &g.items)).map(|e| e.key.clone()).collect();
        kept.sort(); shown.sort();
        assert_eq!((kept.len(), kept), (4, shown), "the cleaner knows each video on the page");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_show_moves_to_anime_and_keeps_its_progress() {
        let d = tmp("anime");
        for f in ["Series/Show/Season 1/E1.mp4", "Series/Two/E1.mp4", "Anime/Two/E1.mp4"] { touch(&d, f); }
        move_show(&d, "Show", true).unwrap();
        let l = scan_library(&d, "watch");
        assert_eq!((l.series.len(), l.anime.len()), (1, 2));
        assert_eq!(l.anime[0].items[0].rel, "Anime/Show/Season 1/E1.mp4");
        assert!(move_show(&d, "Two", true).is_err() && d.join("Series/Two/E1.mp4").is_file(), "a taken name moves nothing");
        for bad in ["", "..", "../x", "a/b", "Nope"] { assert!(move_show(&d, bad, true).is_err(), "{bad}"); }
        assert_eq!(move_progress("- Series/Show/Season 1/E1.mp4 · 9 · done\n- Series/Show 2/E1.mp4 · 3\n", "Show", true), "- Anime/Show/Season 1/E1.mp4 · 9 · done\n- Series/Show 2/E1.mp4 · 3\n");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn game_names() {
        for (s, g) in [("Elden Ring 2026-11-30 22-10-05", "Elden Ring"), ("Valheim_11_30_2026_10_10_05_PM", "Valheim"), ("Left 4 Dead 2 2026.01.02", "Left 4 Dead 2"),
            ("2026-11-30 22-10-05", "Other"), ("Screenshot 12", "Other"), ("Hades II - 2026-01-02", "Hades II")] { assert_eq!(game_of(s), g, "{s}"); }
    }

    #[test]
    fn clips_newest_first_with_games() {
        let d = tmp("clips");
        touch(&d, "Valheim/a.mp4");
        touch(&d, "Valheim/old.jxr");
        std::thread::sleep(std::time::Duration::from_millis(30));
        touch(&d, "Celeste 2026-11-30 20-00-00.mp4");
        std::thread::sleep(std::time::Duration::from_millis(30));
        touch(&d, "Hades/z.mp4");
        let v = scan_clips(&d, false);
        assert_eq!(v.iter().map(|c| (c.game.as_str(), c.name.as_str())).collect::<Vec<_>>(), [("Hades", "z"), ("Celeste", "Celeste 2026-11-30 20-00-00"), ("Valheim", "a")]);
        assert!(scan_clips(&d, true).is_empty(), "no image here, and .jxr is hidden");
        touch(&d, "Valheim/s.png");
        assert_eq!(scan_clips(&d, true).len(), 1);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_name_windows_would_change_is_not_a_library_file() {
        let d = tmp("odd");
        fs::create_dir_all(d.join("_private")).unwrap();
        fs::write(d.join("_private").join("a.jpg"), b"x").unwrap();
        for odd in ["_private./a.jpg", "_private /a.jpg", "_private::$INDEX_ALLOCATION/a.jpg", "_private/a.jpg."] {
            assert!(inside(&d, &[d.join(odd).to_string_lossy().into_owned()]).is_err(), "{odd}");
        }
        assert!(inside(&d, &[d.join("_private/a.jpg").to_string_lossy().into_owned()]).is_ok());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn thumb_keys_follow_the_file() {
        let a = thumb_key("C:/x/a.mp4", 10, 5);
        assert_eq!(a.len(), 16);
        assert!(key_ok(&a) && !key_ok("../../evil") && !key_ok(&a[1..]));
        assert_eq!(a, thumb_key("C:/x/a.mp4", 10, 5));
        assert_ne!(a, thumb_key("C:/x/a.mp4", 11, 5));
        assert_ne!(a, thumb_key("C:/x/a.mp4", 10, 6));
        let d = tmp("thumbs");
        fs::write(d.join(format!("{a}.jpg")), b"j").unwrap();
        let c = |k: &str| Clip { game: String::new(), name: String::new(), path: String::new(), size: 0, mtime: 0, key: k.into(), thumb: String::new(), cloud: false, named: String::new(), small: false };
        let v = with_thumbs(vec![c(&a), c("0000000000000000")], &d, &crate::previews::there(&d));
        assert!(v[0].thumb.ends_with(&format!("{a}.jpg")) && v[1].thumb.is_empty());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_series_marked_as_seen_goes_back_to_the_letter() {
        let t = "# Media progress\n\n- Series/A/1.mp4 · 0 · done\n- Series/A/2.mp4 · 734\nmy own words\n- Series/A/3 · x.mp4 · 5\n- Movies/Heat.mp4 · 9\n";
        let all: Vec<String> = ["1.mp4", "2.mp4", "3 · x.mp4", "4.mp4"].iter().map(|n| format!("Series/A/{n}")).collect();
        let (new, was) = seen(t, all.clone()).unwrap();
        assert!(all.iter().all(|r| parse_progress(&new).iter().any(|p| p.rel == *r && p.done)) && new.contains("my own words\n- Movies/Heat.mp4 · 9\n"));
        assert_eq!(unseen(&new, &was), t);
        let on = set_progress(&new, "Series/A/2.mp4", 40, false).unwrap();
        let back = unseen(&on, &was);
        assert!(back.ends_with("- Series/A/2.mp4 · 40\n") && back.contains("x.mp4 · 5\n") && !back.contains("734"), "opened since: its new place stays: {back}");
        let (same, none) = seen(&new, all).unwrap();
        assert_eq!((same.as_str(), none.rels.len()), (new.as_str(), 0), "twice changes nothing");
        assert_eq!(unseen(&new, &none), new);
        assert!(seen(t, vec!["a\nb".into()]).is_err());
    }

    #[test]
    fn progress_keeps_other_lines() {
        let t = "# My notes\n\n- Movies/Heat.mp4 · 734 · done\n- Manga/One/Ch 2.cbz · 5\nhand note\n- Series/S/E1.mp4 · done\n";
        let p = parse_progress(t);
        assert_eq!(p, vec![Prog { rel: "Movies/Heat.mp4".into(), pos: 734, done: true }, Prog { rel: "Manga/One/Ch 2.cbz".into(), pos: 5, done: false }, Prog { rel: "Series/S/E1.mp4".into(), pos: 0, done: true }]);
        let out = set_progress(t, "Manga/One/Ch 2.cbz", 9, true).unwrap();
        assert_eq!(out, t.replace("- Manga/One/Ch 2.cbz · 5\n", "") + "- Manga/One/Ch 2.cbz · 9 · done\n");
        assert_eq!(set_progress(t, "New.mp4", 3, false).unwrap(), format!("{t}- New.mp4 · 3\n"));
        let fresh = set_progress("", "A.mp4", 1, false).unwrap();
        assert!(fresh.starts_with("# Media progress") && fresh.ends_with("- A.mp4 · 1\n"));
        assert!(set_progress(t, "a\nb", 1, false).is_err() && set_progress(t, "", 1, false).is_err());
    }

    #[test]
    fn a_playable_copy_takes_the_place_along() {
        let t = "# Media progress\n\n- Movies/Heat.mp4 · 5\n- Movies/Heat.mkv · 734 · done\n- Movies/Alien.mkv · 9\n";
        assert_eq!(place_moved(t, "Movies/Heat.mkv", "Movies/Heat.mp4"), "# Media progress\n\n- Movies/Heat.mp4 · 734 · done\n- Movies/Alien.mkv · 9\n");
        assert_eq!(place_moved(t, "Movies/Up.mkv", "Movies/Heat.mp4"), t, "never opened: nothing changes");
    }

    #[test]
    fn a_bin_that_cannot_write_its_log_takes_nothing() {
        use std::os::windows::fs::OpenOptionsExt;
        let od = tmp("held-log");
        let clips = od.join("03_Gaming").join("Clips");
        touch(&clips, "Game/a.mp4");
        let a = clips.join("Game/a.mp4");
        touch(&od, "_trash/manifest.md");
        let held = fs::OpenOptions::new().read(true).share_mode(1).open(od.join("_trash/manifest.md")).unwrap();
        assert!(trash_move(&od, &clips, &a, "2026-12-19", "10:30", "deleted in Life OS clips").is_err());
        assert!(a.is_file(), "still where it was");
        drop(held);
        // Many at once: each one has its line.
        for i in 0..12 { touch(&clips, &format!("Game/{i}.mp4")); }
        std::thread::scope(|s| for i in 0..12 { let (od, clips) = (&od, &clips); s.spawn(move || trash_move(od, clips, &clips.join(format!("Game/{i}.mp4")), "2026-12-19", "10:30", "x").unwrap()); });
        assert_eq!(crate::recycle::list_in(&od).len(), 12);
    }

    #[test]
    fn an_album_belongs_to_the_photo_and_not_to_its_name() {
        let od = tmp("albums");
        let h = crate::hide::Home { photos: od.join("Photos"), clips: od.join("Clips"), shots: od.join("Shots"), others: vec![], albums: od.join("albums"), thumbs: od.join("t") };
        for f in ["Photos/2024/2024-03/a.jpg", "Photos/2024/2024-03/b.jpg", "Photos/2024/2024-03/c.jpg", "Photos/2024/2024-03/d.jpg", "Clips/Halo/e.mp4"] { touch(&od, f); }
        let sea = "# Sea\n\nCover: 2024/2024-03/b.jpg\n\n- 2024/2024-03/a.jpg\n- 2024/2024-03/b.jpg\nby hand\n- 2024/2024-03/c.jpg\n- clips/Halo/e.mp4\n- 2024/2024-03/d.jpg\n";
        let top = "# Top\n\n- 2024/2024-03/B.jpg\n- 2024/2024-03/d.jpg\n";
        let put = |n: &str, t: &str| { fs::create_dir_all(&h.albums).unwrap(); fs::write(h.albums.join(n), t).unwrap() };
        let read = |n: &str| fs::read_to_string(h.albums.join(n)).unwrap();
        let day = |n: &str| h.photos.join("2024/2024-03").join(n);
        let bin = |f: &[PathBuf]| bin_shown_in(&od, &h, &h.photos, f, "2026-12-25", "10:00", "x").unwrap();
        let back = |k: &str| { let to = crate::recycle::restore_in(&od, k, "2026-12-25", "10:01").unwrap(); back_in_albums(&od, &h, k, &to).unwrap(); to };
        let set = || { put("Sea.md", sea); put("Top.md", top); };
        let small = |s: &str| s.to_lowercase();
        // A run of them, put back in any order: every line stands where it stood, and nothing is left beside the bin.
        for order in [[0, 1, 2], [2, 1, 0], [1, 0, 2]] {
            set();
            let k = bin(&[day("a.jpg"), day("b.jpg"), day("c.jpg")]);
            assert_eq!((read("Sea.md").as_str(), read("Top.md").as_str()), ("# Sea\n\n\nby hand\n- clips/Halo/e.mp4\n- 2024/2024-03/d.jpg\n", "# Top\n\n- 2024/2024-03/d.jpg\n"), "no album names what is gone");
            for i in order { back(&k[i]); }
            assert_eq!((crate::albums::parse("".into(), &read("Sea.md")), small(&read("Top.md"))), (crate::albums::parse("".into(), sea), small(top)), "{order:?}");
            assert!(!od.join("_trash").join(format!("{}.albums.json", k[1])).exists());
        }
        // One alone comes back to the letter.
        set();
        back(&bin(&[day("b.jpg")])[0]);
        assert_eq!((read("Sea.md").as_str(), small(&read("Top.md"))), (sea, small(top)));
        // A new photo with the same name is in no album. The old one comes back beside it, and is the one that the albums show.
        let k = bin(&[day("b.jpg")]);
        fs::write(day("b.jpg"), "new").unwrap();
        assert!(!read("Sea.md").contains("b.jpg") && small(&read("Top.md")) == "# top\n\n- 2024/2024-03/d.jpg\n");
        assert!(back(&k[0]).ends_with("b (2).jpg"));
        assert_eq!((read("Sea.md"), read("Top.md")), (sea.replace("b.jpg", "b (2).jpg"), top.replace("B.jpg", "b (2).jpg")));
        // Meanwhile one album got another cover and its neighbours went, and the other is gone. The new one with that name was in none.
        set();
        let k = bin(&[day("b.jpg")]);
        put("Sea.md", "# Sea\n\nCover: 2024/2024-03/d.jpg\n\n- 2024/2024-03/d.jpg\n");
        fs::remove_file(h.albums.join("Top.md")).unwrap();
        fs::write(day("b.jpg"), "new").unwrap();
        let k2 = bin(&[day("b.jpg")]);
        back(&k[0]);
        assert!(read("Sea.md") == "# Sea\n\nCover: 2024/2024-03/d.jpg\n\n- 2024/2024-03/d.jpg\n- 2024/2024-03/b.jpg\n" && !h.albums.join("Top.md").exists());
        back(&k2[0]);
        assert_eq!(crate::albums::parse("".into(), &read("Sea.md")).items.len(), 2, "that one was in no album");
        // A film has its name with the folder of its game.
        set();
        let k = bin_shown_in(&od, &h, &h.clips, &[h.clips.join("Halo/e.mp4")], "2026-12-25", "10:00", "x").unwrap();
        assert!(!read("Sea.md").contains("e.mp4"));
        back(&k[0]);
        assert_eq!(read("Sea.md"), sea);
    }

    #[test]
    fn a_name_with_a_dot_in_it_keeps_its_place() {
        let mut t = set_progress("", "YouTube/Song · Live · 5.mp4", 12, false).unwrap();
        assert_eq!(parse_progress(&t), vec![Prog { rel: "YouTube/Song · Live · 5.mp4".into(), pos: 12, done: false }]);
        t = set_progress(&t, "YouTube/Song · Live · 5.mp4", 40, true).unwrap();
        assert_eq!(parse_progress(&t), vec![Prog { rel: "YouTube/Song · Live · 5.mp4".into(), pos: 40, done: true }], "one line, not two");
    }

    #[test]
    fn many_files_go_to_the_bin_and_one_in_use_stays() {
        let od = tmp("many");
        let dir = od.join("Clips");
        for f in ["a.mp4", "a (2).mp4", "b.mp4", "c.mp4"] { touch(&dir, f); }
        touch(&od, "_trash/2026-12-19/Clips/a.mp4");
        fs::write(od.join("_trash/manifest.md"), "an old line").unwrap();
        let held = { use std::os::windows::fs::OpenOptionsExt; fs::OpenOptions::new().read(true).share_mode(1).open(dir.join("b.mp4")).unwrap() }; // a player holds it: others may read it, not move it
        let list: Vec<PathBuf> = ["a.mp4", "a (2).mp4", "b.mp4", "c.mp4", "gone.mp4"].iter().map(|f| dir.join(f)).collect();
        let (kept, err) = trash_many(&od, &dir, &list, "2026-12-19", "10:30", "test");
        drop(held);
        assert_eq!(kept, ["a (2).mp4", "a (2) (2).mp4", "c.mp4"].map(|n| format!("2026-12-19/Clips/{n}")), "two files never get one name");
        assert!(err.is_some() && dir.join("b.mp4").is_file() && !od.join("_trash/2026-12-19/Clips/b.mp4").exists(), "the one in use stays, with no copy in the bin");
        let m = fs::read_to_string(od.join("_trash/manifest.md")).unwrap();
        assert!(m.starts_with("an old line\n") && m.lines().count() == 4 && !m.contains("b.mp4"), "{m}");
        let _ = fs::remove_dir_all(&od);
    }

    #[test]
    fn a_move_to_another_disk_shows_the_file_when_it_is_whole() {
        let d = tmp("disk");
        fs::write(d.join("a"), "a").unwrap();
        fs::write(d.join("b"), "b").unwrap();
        assert!(carry(&d.join("a"), &d.join("b")).is_err());
        assert_eq!((fs::read_to_string(d.join("a")).unwrap(), fs::read_to_string(d.join("b")).unwrap()), ("a".into(), "b".into()));
        fs::write(d.join("c.part"), "half of a move that was cut off").unwrap();
        carry(&d.join("a"), &d.join("c")).unwrap();
        assert_eq!((fs::read_to_string(d.join("c")).unwrap(), fs::read_dir(&d).unwrap().count()), ("a".into(), 2), "no half one stays");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_move_never_replaces_a_file() {
        let d = tmp("claim");
        fs::write(d.join("a"), "a").unwrap();
        fs::write(d.join("b"), "b").unwrap();
        assert!(move_file(&d.join("a"), &d.join("b")).is_err());
        assert_eq!((fs::read_to_string(d.join("a")).unwrap(), fs::read_to_string(d.join("b")).unwrap()), ("a".into(), "b".into()));
        let deep = d.join("x".repeat(120)).join("y".repeat(120));
        fs::create_dir_all(&deep).unwrap();
        move_file(&d.join("a"), &deep.join("a long way down")).unwrap();
        assert!(deep.join("a long way down").is_file());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn trash_move_keeps_folders_logs_and_stays_inside() {
        let od = tmp("trash");
        let clips = od.join("03_Gaming").join("Clips");
        touch(&clips, "Game/a.mp4");
        touch(&od, "02_Files/other.mp4");
        let a = clips.join("Game/a.mp4");
        assert_eq!(trash_move(&od, &clips, &a, "2026-12-19", "10:30", "deleted in Life OS clips").unwrap(), "2026-12-19/03_Gaming/Clips/Game/a.mp4");
        assert!(!a.exists() && od.join("_trash/2026-12-19/03_Gaming/Clips/Game/a.mp4").is_file());
        touch(&clips, "Game/a.mp4");
        assert!(trash_move(&od, &clips, &a, "2026-12-19", "10:31", "deleted in Life OS clips").unwrap().ends_with("a (2).mp4"));
        let m = fs::read_to_string(od.join("_trash/manifest.md")).unwrap();
        assert_eq!(m.lines().count(), 2);
        assert!(m.lines().next().unwrap().starts_with("2026-12-19 10:30 | move | ") && m.contains("/03_Gaming/Clips/Game/a.mp4 | 2026-12-19/03_Gaming/Clips/Game/a.mp4 | deleted in Life OS clips | \n"));
        assert!(trash_move(&od, &clips, &od.join("02_Files/other.mp4"), "2026-12-19", "10:32", "deleted in Life OS clips").is_err());
        assert!(trash_move(&od, &clips, &clips.join("Game/../../../02_Files/other.mp4"), "2026-12-19", "10:32", "deleted in Life OS clips").is_err());
        assert!(od.join("02_Files/other.mp4").is_file());
    }
}
