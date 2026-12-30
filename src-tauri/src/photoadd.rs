//! "Add photos": copies pictures and films into Photos\YYYY\YYYY-MM by the day they were taken, so nobody has to know a date.
//! The day comes from the picture itself, else from its name, else from a scan, a change, the world time of a film or the oldest date of
//! the file. Those last ones count as not sure, and so does a day that the name contradicts. The copy gets that time as its own, which
//! is the date the wall shows. An original is only read. A picture that is in the library already, by its content, is not copied again.
//! With the private part open the copies go straight into `_private`, and no list, log or progress of this module ever has a name in it.

use crate::hide::Home;
use crate::library::{claim, free_name, kids, mtime, natural, stem, text, thumb_key};
use crate::link::upload::{free_space, SPARE};
use crate::notes::saving;
use crate::photos::KINDS;
use crate::vault::{disk, sealed, there as here};
use chrono::{Datelike, Local, NaiveDate, NaiveDateTime, NaiveTime, TimeZone};
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{atomic::{AtomicBool, Ordering}, Mutex};
use std::time::{Duration, SystemTime};
use std::{fs, io};
use tauri::Emitter;

type R<T> = Result<T, String>;

// ---- When a picture was taken ----

/// `sure` is false when the day may be another one. `own` is false when only the file had a date.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Taken { pub at: NaiveDateTime, pub sure: bool, pub own: bool }

/// A camera or a disk without a clock writes the first day of 1980 or of 1970, no picture is from tomorrow, and the wall counts from 1970.
pub(crate) fn likely(t: NaiveDateTime) -> Option<NaiveDateTime> { (t.year() >= 1970 && ![(1970, 1), (1980, 1)].contains(&(t.year(), t.ordinal())) && t < Local::now().naive_local() + chrono::Duration::days(1)).then_some(t) }

/// `2024:03:05 14:07:09`, `2024-03-05T14:07:09+01:00` and the like. The hour is the one where the picture was taken, so a zone is left out.
fn stamp(s: &str) -> Option<NaiveDateTime> {
    let n: Vec<u32> = s.split(|c: char| !c.is_ascii_digit()).filter(|x| !x.is_empty()).take(6).map(|x| x.parse().unwrap_or(0)).collect();
    let g = |i: usize| n.get(i).copied().unwrap_or(0);
    likely(NaiveDate::from_ymd_opt(g(0) as i32, g(1), g(2))?.and_hms_opt(g(3), g(4), g(5).min(59))?)
}

fn find(hay: &[u8], needle: &[u8]) -> Option<usize> { hay.windows(needle.len()).position(|w| w == needle) }

/// The date in the text block that photo programs write (XMP). False: it says only when the file was made.
fn text_date(b: &[u8]) -> Option<(NaiveDateTime, bool)> {
    let b = &b[find(b, b"<x:xmpmeta")?..];
    [(&b"exif:DateTimeOriginal"[..], true), (&b"photoshop:DateCreated"[..], true), (&b"xmp:CreateDate"[..], false)].iter().find_map(|(k, taken)| {
        let at = find(b, k)? + k.len();
        Some((stamp(std::str::from_utf8(b.get(at..at + 21)?).ok()?.trim_start_matches(['=', '"', '\'', '>']))?, *taken))
    })
}

/// The date in a picture. False: it says only when it was scanned or changed.
fn picture_date(b: &[u8]) -> Option<(NaiveDateTime, bool)> {
    let [taken, made, changed] = crate::cut::dates(b);
    let read = |s: Option<String>| s.and_then(|s| stamp(&s));
    if let Some(t) = read(taken) { return Some((t, true)); }
    let text = text_date(b);
    text.filter(|t| t.1).or_else(|| read(made).or_else(|| read(changed)).map(|t| (t, false))).or(text)
}

/// The first `most` bytes of the block `moov`, in which MP4 and MOV say what they hold. It is at the start of the file or at its end.
fn moov(f: &mut fs::File, most: u64) -> Option<Vec<u8>> {
    let (end, mut at) = (f.metadata().ok()?.len(), 0u64);
    while at + 8 <= end {
        let mut h = [0u8; 16];
        f.seek(SeekFrom::Start(at)).ok()?;
        let got = f.read(&mut h).ok()?;
        let size = match u64::from(u32::from_be_bytes(h[..4].try_into().ok()?)) { 0 => end - at, 1 if got == 16 => u64::from_be_bytes(h[8..].try_into().ok()?), n => n };
        if size < 8 { return None; }
        if &h[4..8] == b"moov" {
            let mut b = vec![];
            f.seek(SeekFrom::Start(at)).ok()?;
            f.take(size.min(most)).read_to_end(&mut b).ok()?;
            return Some(b);
        }
        at = at.checked_add(size)?;
    }
    None
}

/// The date in a film. False: it is in world time, so where it was taken it may have been another day.
fn film_date(f: &mut fs::File) -> Option<(NaiveDateTime, bool)> {
    let b = moov(f, 64 << 20)?;
    // An iPhone writes the hour of the place too. The other one is in world time.
    if let Some(i) = find(&b, b"com.apple.quicktime.creationdate") {
        let own = b[i..].windows(19).find(|w| w[4] == b'-' && w[7] == b'-' && w[10] == b'T' && w[13] == b':' && w[..4].iter().all(u8::is_ascii_digit));
        if let Some(t) = own.and_then(|w| stamp(std::str::from_utf8(w).ok()?)) { return Some((t, true)); }
    }
    let v = &b[find(&b, b"mvhd")? + 4..];
    let secs = if *v.first()? == 1 { u64::from_be_bytes(v.get(4..12)?.try_into().ok()?) } else { u64::from(u32::from_be_bytes(v.get(4..8)?.try_into().ok()?)) };
    likely(Local.timestamp_opt(i64::try_from(secs).ok()?.checked_sub(2_082_844_800)?, 0).single()?.naive_local()).map(|t| (t, false)) // it counts from 1904
}

/// How many seconds a film runs. It is said right at the start of `moov`, so little of the file is read.
pub(crate) fn film_secs(p: &Path) -> Option<u32> {
    let b = moov(&mut fs::File::open(p).ok()?, 4096)?;
    let v = &b[find(&b, b"mvhd")? + 4..];
    let four = |at: usize| Some(u32::from_be_bytes(v.get(at..at + 4)?.try_into().ok()?));
    let (scale, long) = if *v.first()? == 1 { (four(20)?, u64::from_be_bytes(v.get(24..32)?.try_into().ok()?)) } else { (four(12)?, u64::from(four(16)?)) };
    u32::try_from(long.checked_div(u64::from(scale))?).ok()
}

/// The day in a file name, and the time when there is one: `IMG_20240305_140709`, `2024-03-05 14.07.09`, `IMG-20240305-WA0007`,
/// `WhatsApp Image 2024-03-05 at 14.07.09`, `FB_IMG_1709647629000`.
fn name_date(name: &str) -> Option<(NaiveDate, Option<NaiveTime>)> {
    let b = name.as_bytes();
    let run = |at: usize| b[at.min(b.len())..].iter().take_while(|c| c.is_ascii_digit()).count();
    let n = |at: usize, len: usize| b.get(at..at + len).filter(|x| x.iter().all(u8::is_ascii_digit)).and_then(|x| std::str::from_utf8(x).ok()?.parse::<u32>().ok());
    // A time: six digits, or pairs with the same sign between them.
    let time = |at: usize| -> Option<NaiveTime> {
        if run(at) >= 6 { return NaiveTime::from_hms_opt(n(at, 2)?, n(at + 2, 2)?, n(at + 4, 2)?); }
        let sign = *b.get(at + 2)?;
        if run(at) != 2 || !b"-._:h".contains(&sign) || run(at + 3) != 2 { return None; }
        NaiveTime::from_hms_opt(n(at, 2)?, n(at + 3, 2)?, if b.get(at + 5) == Some(&sign) { n(at + 6, 2).unwrap_or(0) } else { 0 })
    };
    let after = |at: usize| -> Option<NaiveTime> { let rest = b.get(at..)?; if rest.starts_with(b" at ") { return time(at + 4); } time(at + rest.iter().take(3).take_while(|c| b" _-.T,".contains(c)).count()) };
    // Any eight digits can look like a day, so a name counts from 1990.
    let day = |y: u32, m: u32, d: u32| likely(NaiveDate::from_ymd_opt(y as i32, m, d)?.and_time(NaiveTime::MIN)).filter(|_| y >= 1990).map(|t| t.date());
    for i in (0..b.len()).filter(|&i| b[i].is_ascii_digit() && (i == 0 || !b[i - 1].is_ascii_digit())) {
        let got = match run(i) {
            len @ (8 | 14..=17) => day(n(i, 4)?, n(i + 4, 2)?, n(i + 6, 2)?).map(|d| (d, if len == 8 { after(i + 8) } else { time(i + 8) })),
            // Milliseconds since 1970, as Facebook writes them. From 2001 on they start with a 1, a phone number does not.
            13 if b[i] == b'1' => std::str::from_utf8(&b[i..i + 13]).ok().and_then(|s| Local.timestamp_millis_opt(s.parse().ok()?).single()).and_then(|t| likely(t.naive_local())).map(|t| (t.date(), Some(t.time()))),
            4 if b.get(i + 4).is_some_and(|c| b"-._ ".contains(c)) && b.get(i + 7) == b.get(i + 4) && run(i + 5) == 2 && run(i + 8) == 2 => day(n(i, 4)?, n(i + 5, 2)?, n(i + 8, 2)?).map(|d| (d, after(i + 10))),
            _ => None,
        };
        if got.is_some() { return got; }
    }
    None
}

pub(crate) fn film(p: &Path) -> bool { p.extension().is_some_and(|e| ["mp4", "m4v", "mov", "webm"].iter().any(|k| e.eq_ignore_ascii_case(k))) }
fn local(t: io::Result<SystemTime>) -> Option<NaiveDateTime> { likely(chrono::DateTime::<Local>::from(t.ok()?).naive_local()) }

/// Reads when it was taken. An error: the file cannot be read, or it is no picture and no film.
fn taken(p: &Path) -> io::Result<Taken> { taken_or(p, &stem(p), None) }
/// When a file from the phone was taken. It waits at `p` and gets the name `name`. `given` is the time that the phone has for it, in ms,
/// and counts as the file's own.
pub(crate) fn sent(p: &Path, name: &str, given: i64) -> io::Result<NaiveDateTime> {
    if let Some(t) = Local.timestamp_millis_opt(given).single().filter(|_| given > 0) { date_it(&fs::OpenOptions::new().write(true).open(p)?, t.naive_local())?; }
    let name = Path::new(name);
    Ok(taken_as(p, film(name), &stem(name), None)?.at)
}
/// The same with the `name` it had before, and with what is written beside it, as Google does (review/google.rs): that comes before the date
/// of the file, and makes a scan, a change or the world time of a film sure when both say the same.
pub(crate) fn taken_or(p: &Path, name: &str, said: Option<NaiveDateTime>) -> io::Result<Taken> { taken_as(p, film(p), name, said) }
fn taken_as(p: &Path, film: bool, name: &str, said: Option<NaiveDateTime>) -> io::Result<Taken> {
    let said = said.and_then(likely);
    let mut f = fs::File::open(p)?;
    let md = f.metadata()?;
    let mut b = vec![];
    Read::take(&mut f, if film { 64 } else { 64 << 20 }).read_to_end(&mut b)?;
    if !crate::link::upload::is_media(&b) { return Err(io::Error::from(io::ErrorKind::InvalidData)); }
    let (own, name) = (if film { film_date(&mut f) } else { picture_date(&b) }, name_date(name));
    let file = said.or_else(|| [md.created(), md.modified()].into_iter().filter_map(local).min()).unwrap_or_else(|| Local::now().naive_local());
    // Some phones write world time in the name, so up to 14 hours are a time zone and not another day.
    let agrees = |at: NaiveDateTime| name.is_none_or(|(d, t)| t.map_or(d == at.date(), |t| (d.and_time(t) - at).abs() <= chrono::Duration::hours(14)));
    Ok(match (own, name) {
        (Some((at, true)), _) if !film || name.is_none() => Taken { at, sure: agrees(at), own: true },
        // The name comes before the hour of a film, of a scan and of a change. When it has only a day, the hour is the other one of that day.
        (_, Some((d, t))) => {
            let near = own.map_or(file, |o| o.0);
            Taken { at: d.and_time(t.unwrap_or_else(|| if near.date() == d { near.time() } else { noon() })), sure: own.is_none_or(|o| agrees(o.0)), own: true }
        }
        (Some((at, _)), None) => Taken { at, sure: said.is_some_and(|t| (t - at).abs() <= chrono::Duration::hours(14)), own: true },
        (None, None) => Taken { at: file, sure: said.is_some(), own: said.is_some() },
    })
}
fn noon() -> NaiveTime { NaiveTime::from_hms_opt(12, 0, 0).unwrap_or_default() }

/// Writes the time as the file's own. An hour that the clock skipped in spring is the one after it.
pub(crate) fn date_it(f: &fs::File, at: NaiveDateTime) -> io::Result<()> {
    let t = Local.from_local_datetime(&at).earliest().or_else(|| Local.from_local_datetime(&(at + chrono::Duration::hours(1))).earliest()).map(SystemTime::from).ok_or_else(|| io::Error::other("no such hour"))?;
    let times = fs::FileTimes::new().set_modified(t).set_accessed(t);
    #[cfg(windows)]
    let times = std::os::windows::fs::FileTimesExt::set_created(times, t);
    f.set_times(times)
}

// ---- What was picked or dropped ----

/// Pictures and films that the walls cannot show. They stay out and the line counts them: he may wipe the card after it.
const OTHER: &[&str] = &[
    "3gp", "3g2", "avi", "mts", "m2ts", "m2t", "ts", "mpg", "mpeg", "mpe", "m2v", "wmv", "asf", "flv", "f4v", "mkv", "vob", "ogv", "mod", "tod", "dv", "divx", "mxf", "insv", "360",
    "tif", "tiff", "dng", "cr2", "cr3", "crw", "nef", "nrw", "arw", "srf", "sr2", "raf", "orf", "rw2", "rwl", "pef", "srw", "x3f", "3fr", "iiq", "erf", "mrw", "kdc", "dcr", "mef", "mos", "gpr", "raw",
    "psd", "psb", "jpe", "jxl", "jxr", "jp2", "hif", "heics", "heifs", "tga", "svg", "insp",
];
/// A JPEG under another name: its copy is a `.jpg`, which everything can show.
pub(crate) const JFIF: &str = "jfif";

pub(crate) fn kind(p: &Path) -> String { p.extension().unwrap_or_default().to_string_lossy().to_lowercase() }
pub(crate) fn takes(p: &Path) -> bool { KINDS.contains(&kind(p).as_str()) }

/// All pictures and films in what was picked, folders with what is in them, and an answer that counts what stays out. The library itself
/// is not walked: what is in it is there already, and what is hidden in it stays unread. `go` is asked at every file and folder.
fn walk(from: &[PathBuf], photos: &Path, go: &dyn Fn() -> bool) -> io::Result<(Vec<PathBuf>, Added)> {
    // Where a path really leads: a link, a drive letter of `subst` or a short name is only another text for a folder.
    let real = |p: &Path| fs::canonicalize(p).map(|p| text(&p).trim_end_matches('/').to_lowercase() + "/");
    let there = |p: &Path| match real(p) { Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None), r => r.map(Some) };
    let (own, private) = (there(photos)?, there(&photos.join("_private"))?);
    let within = |at: &str, dir: &Option<String>| dir.as_ref().is_some_and(|d| at.starts_with(d.as_str()));
    let (mut files, mut out) = (vec![], Added::default());
    let mut todo: Vec<(PathBuf, usize, bool)> = from.iter().rev().map(|p| (p.clone(), 0, p.is_dir())).collect();
    while let Some((p, deep, dir)) = todo.pop() {
        if !go() { return Err(halted()); }
        // A file in a folder is no link, so it lies where its folder does.
        if dir || deep == 0 {
            let at = match real(&p) { Ok(at) => at, Err(e) => { if deep == 0 { out.no(&e); } else { out.folders += 1; } continue; } };
            // A network path to this PC keeps its own text, so there the name of the folder counts.
            if within(&at, &private) || (at.starts_with("//?/unc/") && at.contains("/_private/")) { out.no(&io::Error::from(io::ErrorKind::InvalidData)); continue; }
            if dir && within(&at, &own) { continue; }
        }
        if !dir {
            let kind = kind(&p);
            if takes(&p) || kind == JFIF { files.push(p); }
            else if OTHER.contains(&kind.as_str()) { out.others += 1; if !out.kinds.contains(&kind) { out.kinds.push(kind); } }
            else if deep == 0 { out.no(&io::Error::from(io::ErrorKind::InvalidData)); } // a text file inside a folder is not worth a word
            continue;
        }
        let Some(Ok(list)) = (deep < 24).then(|| fs::read_dir(&p)) else { out.folders += 1; continue; };
        let mut next = vec![];
        for e in list {
            // A list that breaks off, as of a card that is pulled out, would break off again and again.
            let Ok(e) = e else { out.folders += 1; break; };
            let name = e.file_name();
            if name.eq_ignore_ascii_case("System Volume Information") { continue; } // Windows has one on each disk and lets nobody in
            match e.file_type() {
                Ok(t) if t.is_symlink() => out.links += 1,
                t => next.push((name.to_string_lossy().into_owned(), e.path(), t.is_ok_and(|t| t.is_dir()))),
            }
        }
        next.sort_by(|a, b| natural(&b.0, &a.0)); // the last one on the pile is the first to go
        todo.extend(next.into_iter().map(|(_, p, dir)| (p, deep + 1, dir)));
    }
    Ok((files, out))
}

// ---- Adding ----

/// One copy. `day` is `YYYY-MM-DD`.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Put { pub path: String, pub day: String, pub sure: bool }

/// `same`: they are in the library already. `left`: they could not be added, `why` says it of the first one, without its name.
/// `others`: pictures and films of `kinds` that cannot be shown. `links` and `folders` were not opened.
/// `both`: those of a private add that are in the open library too. An open add never says it: that would tell what is hidden.
#[derive(Serialize, Default, Debug)]
pub struct Added { pub files: Vec<Put>, pub same: usize, pub both: usize, pub left: usize, pub why: String, pub others: usize, pub kinds: Vec<String>, pub links: usize, pub folders: usize, pub stopped: bool, pub undo: usize, /** Of the same ones, how many came into the open album now. */ pub joined: usize }

impl Added {
    fn no(&mut self, e: &io::Error) {
        self.left += 1;
        if self.why.is_empty() { self.why = why(e); }
    }
}

/// What is said only inside Private, after the next PIN: numbers and no name, in memory and never on the disk.
/// `cut`: a private add that the lock ended, how many came and how many there were, 0 when it still looked for them.
/// `twice`: hidden ones that came into the open library too.
#[derive(Serialize, Default, Debug, PartialEq)]
pub struct Later { pub cut: Option<(usize, usize)>, pub twice: usize }
static CUT: Mutex<Option<(usize, usize)>> = Mutex::new(None);
fn cut<T>(f: impl FnOnce(&mut Option<(usize, usize)>) -> T) -> T { f(&mut CUT.lock().unwrap_or_else(|e| e.into_inner())) }
pub(crate) fn later() -> Later { Later { cut: cut(|c| *c), twice: past(|p| p.iter().map(|p| p.twice).sum()) } }
fn heard() { cut(|c| *c = None); past(|p| p.iter_mut().for_each(|p| p.twice = 0)); }

/// What one press added, for Undo and for a date that is given later. `twice` as in `Later`: with Undo it goes too.
#[derive(Default)]
struct Past { secret: bool, album: String, copies: Vec<(PathBuf, PathBuf)>, lines: Vec<String>, twice: usize }

static STOP: AtomicBool = AtomicBool::new(false);
static BUSY: AtomicBool = AtomicBool::new(false);
static PAST: Mutex<Vec<Past>> = Mutex::new(vec![]);
fn past<T>(f: impl FnOnce(&mut Vec<Past>) -> T) -> T { f(&mut PAST.lock().unwrap_or_else(|e| e.into_inner())) }

const PART: &str = "lifeos-add-";
fn halted() -> io::Error { io::Error::from(io::ErrorKind::Interrupted) }

/// Whether both hold the same, byte for byte: he may wipe the card after it. `go` is asked at every piece.
fn same_bytes(a: &Path, b: &Path, go: &dyn Fn() -> bool) -> io::Result<bool> {
    let ((mut a, n), (mut b, m)) = (crate::vault::open(a)?, crate::vault::open(b)?);
    if n != m { return Ok(false); }
    let (mut x, mut y) = (vec![], vec![]);
    loop {
        if !go() { return Err(halted()); }
        x.clear();
        y.clear();
        Read::take(&mut a, 1 << 20).read_to_end(&mut x)?;
        Read::take(&mut b, 1 << 20).read_to_end(&mut y)?;
        if x != y { return Ok(false); }
        if x.is_empty() { return Ok(true); }
    }
}

/// The library while something is added: its files by size, and the names in each month that is used.
pub(crate) struct Wall { dir: PathBuf, sizes: HashMap<u64, Vec<PathBuf>>, names: HashMap<PathBuf, HashSet<String>> }

impl Wall {
    /// Only for its months and its names: nothing is read.
    pub(crate) fn bare(dir: PathBuf) -> Self { Self { dir, sizes: HashMap::new(), names: HashMap::new() } }
    fn read(dir: PathBuf) -> Self {
        let mut sizes: HashMap<u64, Vec<PathBuf>> = HashMap::new();
        for m in kids(&dir).into_iter().filter(|y| y.md.is_dir() && stem(&y.path).len() == 4 && stem(&y.path).bytes().all(|b| b.is_ascii_digit())).flat_map(|y| kids(&y.path)).filter(|m| m.md.is_dir()) {
            for k in kids(&m.path) {
                // What a run that was cut off left behind. It is a copy of ours and no picture yet.
                if stem(&k.path).starts_with(PART) && k.path.extension().is_some_and(|e| e == "part") && k.md.modified().is_ok_and(|t| t.elapsed().is_ok_and(|e| e > Duration::from_secs(3600))) { let _ = fs::remove_file(&k.path); }
                else if takes(&k.path) { sizes.entry(if crate::vault::secret(&dir) { crate::vault::len(&k.path).unwrap_or(0) } else { k.md.len() }).or_default().push(k.path); }
            }
        }
        Self { dir, sizes, names: HashMap::new() }
    }
    pub(crate) fn month(&self, t: NaiveDateTime) -> PathBuf { self.dir.join(format!("{:04}", t.year())).join(format!("{:04}-{:02}", t.year(), t.month())) }
    /// The file with the same content. Of thousands only those of the same size are opened. One that cannot be read counts as another one.
    fn same(&self, p: &Path, go: &dyn Fn() -> bool) -> io::Result<Option<PathBuf>> {
        for x in self.sizes.get(&fs::metadata(p)?.len()).into_iter().flatten() {
            match same_bytes(p, x, go) {
                Ok(true) => return Ok(Some(x.clone())),
                Err(e) if e.kind() == io::ErrorKind::Interrupted => return Err(e),
                _ => {}
            }
        }
        Ok(None)
    }
    /// The name for files that belong together, such as a picture and the film of a live photo: `IMG_1`, else `IMG_1 (2)`.
    pub(crate) fn free(&mut self, dir: &Path, name: &str) -> String {
        let all = self.names.entry(dir.to_path_buf()).or_insert_with(|| kids(dir).iter().map(|k| stem(&k.path).to_lowercase()).collect());
        let to = (1..).map(|n| if n == 1 { name.to_string() } else { format!("{name} ({n})") }).find(|s| !all.contains(&s.to_lowercase())).unwrap_or_default();
        all.insert(to.to_lowercase());
        to
    }
}

/// Copies one file under its own name for the time being, then gives it its place. `go` is asked at every piece, so a long film stops too.
pub(crate) fn copy(from: &Path, dir: &Path, name: &str, at: NaiveDateTime, go: &dyn Fn() -> bool) -> io::Result<PathBuf> {
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    fs::create_dir_all(dir)?;
    let part = dir.join(format!("{PART}{}-{}.part", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
    let run = || -> io::Result<PathBuf> {
        let (mut r, mut w) = (fs::File::open(from)?, fs::File::create(&part)?);
        let size = r.metadata()?.len();
        let (mut b, mut all) = (vec![0u8; 1 << 20], 0u64);
        loop {
            if !go() { return Err(halted()); }
            let n = r.read(&mut b)?;
            if n == 0 { break; }
            w.write_all(&b[..n])?;
            all += n as u64;
        }
        if all != size { return Err(io::Error::other("it changed meanwhile")); }
        date_it(&w, at)?;
        w.sync_all()?;
        drop(w);
        // Another program may take the free name in this moment: then the next one.
        for _ in 0..20 { let to = free_name(dir, name); match claim(&part, &to) { Ok(()) => return Ok(to), Err(e) if !to.exists() => return Err(e), Err(_) => {} } }
        Err(io::Error::other("no free name"))
    };
    run().inspect_err(|_| { let _ = fs::remove_file(&part); })
}

/// The same into the private folder: only the locked one is ever written there (vault.rs).
fn copy_locked(from: &Path, dir: &Path, name: &str, at: NaiveDateTime, go: &dyn Fn() -> bool) -> io::Result<PathBuf> {
    fs::create_dir_all(dir)?;
    let part = dir.join(format!("{PART}{}-locked.part", std::process::id()));
    crate::vault::lock_into(from, &part, go, &|f| date_it(f, at))?;
    for _ in 0..20 { let to = free_name(dir, name); if claim(&part, &sealed(&to)).is_ok() { return Ok(to); } }
    let _ = fs::remove_file(&part);
    Err(io::Error::other("no free name"))
}

/// Why a file was not added, without its name.
pub(crate) fn why(e: &io::Error) -> String {
    match e.kind() {
        io::ErrorKind::InvalidData => "Only pictures and films can be added".into(),
        io::ErrorKind::StorageFull => "The disk is full".into(),
        io::ErrorKind::NotFound => "It is not there any more".into(),
        _ if matches!(e.raw_os_error(), Some(32 | 33)) => "Another program has it open".into(),
        _ => "It could not be read or copied".into(),
    }
}

/// Whether `need` bytes go on a disk with `free`. As much stays free as when the phone sends.
fn room(need: u64, free: Option<u64>) -> R<()> {
    if need == 0 || free.is_none_or(|f| f >= need + SPARE) { return Ok(()); }
    Err(format!("The laptop's disk is nearly full. Nothing was added. Make {} GB free first.", (need + SPARE - free.unwrap_or(0)).div_ceil(1 << 30)))
}

/// Copies all of `from` in. `open` is asked before each piece: false ends it, as Stop does. `tell` hears how many are done.
fn add(home: &Home, from: &[PathBuf], album: &str, secret: bool, open: &dyn Fn() -> bool, tell: &dyn Fn(usize, usize)) -> R<Added> {
    let go = || !STOP.load(Ordering::Relaxed) && open();
    let (files, mut out) = match walk(from, &home.photos, &go) {
        Err(e) if e.kind() == io::ErrorKind::Interrupted => return Ok(Added { stopped: true, ..Added::default() }),
        r => r.map_err(|e| why(&e))?,
    };
    if files.is_empty() { return Ok(out); }
    tell(0, files.len());
    let (root, other) = if secret { (home.private(), home.photos.clone()) } else { (home.photos.clone(), home.private()) };
    let (mut wall, other, mut both) = (Wall::read(root.clone()), Wall::read(other), 0); // `other`: the part that these do not go to
    // One as long as a file of the library is most likely there already. The folder may not be there yet, so the disk is that of one above it.
    let need: u64 = files.iter().filter_map(|f| fs::metadata(f).ok()).map(|m| m.len()).filter(|n| !wall.sizes.contains_key(n)).sum();
    room(need, root.ancestors().find_map(free_space))?;
    let locks = secret && crate::vault::on();
    // What has one name in one folder belongs together.
    let mut sets: Vec<Vec<&PathBuf>> = vec![];
    let mut at: HashMap<(PathBuf, String), usize> = HashMap::new();
    for f in &files { let n = *at.entry((f.parent().map(Path::to_path_buf).unwrap_or_default(), stem(f).to_lowercase())).or_insert_with(|| { sets.push(vec![]); sets.len() - 1 }); sets[n].push(f); }
    let (mut done, mut copies, mut rels) = (0, vec![], vec![]);
    let rel = |p: &Path| p.strip_prefix(&root).map(text).unwrap_or_default();
    'all: for set in &sets {
        let mut each: Vec<(&PathBuf, io::Result<Taken>, bool)> = set.iter().map(|f| (*f, taken(f), false)).collect();
        each.sort_by_key(|x| film(x.0));
        // The film of a live photo goes where its picture goes. It may end after midnight, or say no date at all.
        if let Some(lead) = each.iter().filter(|x| !film(x.0)).find_map(|x| x.1.as_ref().ok().copied()) {
            for (f, t, follows) in &mut each { if let Ok(t) = t && film(f) && (!t.own || (t.at - lead.at).abs() < chrono::Duration::days(1)) { (*t, *follows) = (lead, true); } }
        }
        let mut place: Option<(PathBuf, String)> = None; // where the first of them went, or is
        for (f, t, follows) in each {
            if !go() { out.stopped = true; break 'all; }
            let put = t.and_then(|t| {
                if let Some(old) = wall.same(f, &go)? { return Ok((old, None)); }
                let ext = if kind(f) == JFIF { "jpg".into() } else { f.extension().unwrap_or_default().to_string_lossy().into_owned() };
                let dir = place.as_ref().filter(|_| follows).map_or_else(|| wall.month(t.at), |p| p.0.clone());
                let name = match &place { Some((d, n)) if *d == dir && !dir.join(format!("{n}.{ext}")).exists() => n.clone(), _ => wall.free(&dir, &stem(f)) };
                (if locks { copy_locked } else { copy })(f, &dir, &format!("{name}.{ext}"), t.at, &go).map(|to| (to, Some(t)))
            });
            match put {
                Ok((to, new)) => {
                    if (secret || new.is_some()) && other.same(f, &go).is_ok_and(|x| x.is_some()) { both += 1; }
                    place.get_or_insert_with(|| (to.parent().map(Path::to_path_buf).unwrap_or_default(), stem(&to)));
                    rels.push(rel(&to));
                    if let Some(t) = new {
                        if let Some(n) = crate::vault::len(&to) { wall.sizes.entry(n).or_default().push(to.clone()); }
                        out.files.push(Put { path: text(&to), day: t.at.format("%Y-%m-%d").to_string(), sure: t.sure });
                        copies.push((to, f.clone()));
                    } else { out.same += 1; }
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => { out.stopped = true; break 'all; }
                Err(e) => {
                    out.no(&e);
                    if e.kind() == io::ErrorKind::StorageFull { out.left += files.len() - done - 1; break 'all; }
                }
            }
            done += 1;
            tell(done, files.len());
        }
    }
    let mut lines = vec![];
    if !album.is_empty() && !rels.is_empty() {
        let _saving = saving();
        let dir = if secret { home.private_albums() } else { home.albums.clone() };
        let had: HashSet<String> = crate::albums::list_in(&dir).into_iter().filter(|a| a.name.eq_ignore_ascii_case(album)).flat_map(|a| a.items).collect();
        let mut seen = HashSet::new();
        rels.retain(|r| !had.contains(r) && seen.insert(r.clone()));
        match crate::albums::add_in(&dir, album, &rels) { Ok(()) => lines = rels, Err(e) => out.why = format!("They are added, but not to the album: {e}") }
    }
    out.joined = lines.len().saturating_sub(out.files.len());
    let twice = if secret { out.both = both; 0 } else { both };
    out.undo = past(|p| { p.push(Past { secret, album: album.into(), copies, lines, twice }); p.len() });
    Ok(out)
}

/// One press. When Private locks on the way, the page hears no more than that, and the two numbers wait for the next PIN.
fn press(home: &Home, from: &[PathBuf], album: &str, secret: bool, open: &dyn Fn() -> bool, tell: &dyn Fn(usize, usize)) -> R<Added> {
    if !open() { return Err(LOCKED.into()); }
    let all = std::cell::Cell::new(0);
    let got = add(home, from, album, secret, open, &|done, n| { all.set(n); tell(done, n); })?;
    if open() { return Ok(got); }
    if got.undo > 0 { past(|p| p.truncate(got.undo - 1)); } // no name of it stays, not even for Undo
    cut(|c| *c = Some((got.files.len() + got.same, all.get())));
    Err(LOCKED.into())
}
const LOCKED: &str = "Locked. Enter the PIN.";

/// Takes back what press `n` added: out of the album, and the copies go. Into the bin, but a hidden one would show its name there: such
/// a copy goes for good, and only while its original is still there with the same content.
fn take_back(home: &Home, n: usize, bin: &dyn Fn(&[PathBuf]) -> R<usize>) -> R<()> {
    let _hands = crate::vault::hands()?;
    let _saving = saving();
    let Some(p) = past(|p| p.get_mut(n.wrapping_sub(1)).map(std::mem::take)) else { return Err("There is nothing to undo".into()) };
    let run = || -> R<()> {
        let dir = if p.secret { home.private_albums() } else { home.albums.clone() };
        if !p.lines.is_empty() && crate::albums::file(&dir, &p.album)?.is_file() { crate::albums::take_in(&dir, &p.album, &p.lines)?; }
        let there: Vec<&(PathBuf, PathBuf)> = p.copies.iter().filter(|(c, _)| here(c)).collect();
        if there.is_empty() { return Ok(()); }
        let went = if p.secret { there.iter().filter(|(c, o)| same_bytes(c, o, &|| true).unwrap_or(false) && fs::remove_file(disk(c)).is_ok()).count() } else { bin(&there.iter().map(|x| x.0.clone()).collect::<Vec<_>>())? };
        let left = there.len() - went;
        if left > 0 { return Err(format!("{left} of them stayed. {}", if p.secret { "The original is gone, or another program has it open" } else { "Another program has it open" })); }
        Ok(())
    };
    let done = run();
    if done.is_err() { past(|all| if let Some(x) = all.get_mut(n.wrapping_sub(1)) { *x = p; }); } // Undo can be pressed once more
    done
}

/// `files` has one place for each path that was asked for: none where it did not work, and `why` says it of the first of those.
#[derive(Serialize, Debug)]
pub struct Dated { pub files: Vec<Option<Put>>, pub why: String }

/// Gives copies of press `n` their day. Each goes to that month, keeps its hour and stays in its albums.
fn set_day(home: &Home, n: usize, paths: &[String], day: NaiveDate) -> R<Dated> {
    let _hands = crate::vault::hands()?;
    let _saving = saving();
    let (secret, mine) = past(|p| p.get(n.wrapping_sub(1)).map(|p| (p.secret, p.copies.iter().map(|c| c.0.clone()).collect::<Vec<_>>()))).ok_or("They are not there any more")?;
    days(home, secret, paths, day, &|p| mine.iter().find(|m| text(m) == *p && here(m)).cloned())
}
/// `mine` gives the file of a path, when it may be changed.
fn days(home: &Home, secret: bool, paths: &[String], day: NaiveDate, mine: &dyn Fn(&String) -> Option<PathBuf>) -> R<Dated> {
    likely(day.and_time(NaiveTime::MIN)).ok_or("Pick a day from 1970 to today")?;
    let mut out = Dated { files: vec![], why: String::new() };
    for p in paths {
        let one = mine(p).ok_or_else(|| "One of them is not there any more".to_string()).and_then(|f| to_day(home, secret, &f, day, None));
        out.files.push(match one { Ok(x) => Some(x), Err(e) => { if out.why.is_empty() { out.why = e; } None } });
    }
    Ok(out)
}
/// `back` is the place it had before, for Undo: the folder of a photo is not always the month of its date.
fn to_day(home: &Home, secret: bool, from: &Path, day: NaiveDate, back: Option<&Path>) -> R<Put> {
    let (root, albums) = if secret { (home.private(), home.private_albums()) } else { (home.photos.clone(), home.albums.clone()) };
    let dir = back.and_then(Path::parent).map_or_else(|| root.join(format!("{:04}", day.year())).join(format!("{:04}-{:02}", day.year(), day.month())), Path::to_path_buf);
    let old = fs::metadata(disk(from)).map_err(|e| why(&e))?;
    let at = day.and_time(local(old.modified()).map_or_else(noon, |t| t.time()));
    fs::create_dir_all(&dir).map_err(|e| why(&e))?;
    let sides = crate::photos::sidecars(from);
    let to = if from.parent() == Some(&dir) { from.to_path_buf() } else { free_name(&dir, &back.unwrap_or(from).file_name().unwrap_or_default().to_string_lossy()) };
    if to != *from {
        let f = disk(from);
        claim(&f, &if f != *from { sealed(&to) } else { to.clone() }).map_err(|e| why(&e))?;
        for (p, tail) in sides { let (f, new) = (disk(&p), dir.join(format!("{}{tail}", crate::library::stem(&to)))); let _ = claim(&f, &if f != p { sealed(&new) } else { new }); }
    }
    // From here on it has its new place, whatever else goes wrong.
    let (a, b) = (from.strip_prefix(&root).map(text).unwrap_or_default(), to.strip_prefix(&root).map(text).unwrap_or_default());
    past(|all| for x in all.iter_mut().filter(|x| x.secret == secret) { for c in &mut x.copies { if c.0 == *from { c.0 = to.clone(); } } for l in &mut x.lines { if *l == a { *l = b.clone(); } } });
    if a != b { crate::albums::each_in(&albums, &|r| Some(if r == a { b.clone() } else { r.to_string() }))?; }
    fs::OpenOptions::new().write(true).open(disk(&to)).and_then(|f| date_it(&f, at)).map_err(|e| why(&e))?;
    // Its small picture goes along, so it is not made again.
    if !secret && let Ok(new) = fs::metadata(&to) {
        let (was, now) = (thumb_key(&text(from), old.len(), mtime(&old)), thumb_key(&text(&to), new.len(), mtime(&new)));
        for tail in [".jpg", "-full.jpg"] { let _ = fs::rename(home.thumbs.join(format!("{was}{tail}")), home.thumbs.join(format!("{now}{tail}"))); }
        let keys = [(was, now)];
        crate::things::rekey(&home.thumbs.with_file_name("things"), &keys);
        let _ = crate::faces::rekey(&home.thumbs.with_file_name("faces"), &keys);
    }
    Ok(Put { path: text(&to), day: day.format("%Y-%m-%d").to_string(), sure: true })
}
/// The same for photos that are in the library. The ones that wait in Review keep theirs, as their line names a month.
fn redate(home: &Home, paths: &[String], day: NaiveDate, back: &str) -> R<Dated> {
    let _saving = saving();
    if !back.is_empty() {
        let [p] = paths else { return Err("One at a time".into()) };
        // A path that stood in a month: Photos, the year, the month, the name, and nothing that climbs out.
        let rel = Path::new(back).strip_prefix(&home.photos).ok().filter(|r| r.components().count() == 3 && r.components().all(|c| matches!(c, std::path::Component::Normal(n) if !n.to_string_lossy().starts_with('_')))).ok_or("It was not there before")?;
        let f = crate::photos::in_months(&home.photos, p).filter(|f| f.extension() == rel.extension()).ok_or("It is not there any more")?;
        return Ok(Dated { files: vec![Some(to_day(home, false, &f, day, Some(&home.photos.join(rel)))?)], why: String::new() });
    }
    days(home, false, paths, day, &|p| crate::photos::in_months(&home.photos, p))
}

// ---- The commands. None is on the list for the phone (link/table.rs), which sends its own photos another way ----

/// The Windows picker for pictures and films, or for whole folders; empty when you cancel.
#[tauri::command(async)]
pub fn photos_add_pick(window: tauri::WebviewWindow, folders: bool) -> R<Vec<String>> {
    let types: Vec<&str> = KINDS.iter().chain(&[JFIF]).chain(OTHER).copied().collect(); // one that cannot be added shows too, and is counted
    let got = crate::picker::pick(&window, crate::picker::Pick { folders, many: true, title: if folders { "Choose folders with photos" } else { "Choose photos to add" }, types: &types })?;
    Ok(got.iter().map(|p| text(p)).collect())
}

/// Copies files and folders in. `album` is the open album or empty, `secret` says that the private part is open and they stay hidden.
#[tauri::command(async)]
pub fn photos_add(app: tauri::AppHandle, paths: Vec<String>, album: String, secret: bool) -> R<Added> {
    // A PIN that is typed while this runs opens another time: the page knows nothing of this one any more.
    let since = crate::private::open_since();
    let open = || !secret || (since.is_some() && crate::private::open_since() == since);
    if BUSY.swap(true, Ordering::SeqCst) { return Err("Photos are being added already".into()); }
    struct Free;
    impl Drop for Free { fn drop(&mut self) { BUSY.store(false, Ordering::SeqCst); } }
    let _free = Free;
    STOP.store(false, Ordering::SeqCst);
    let last = std::cell::Cell::new(None::<std::time::Instant>);
    press(&Home::here(), &paths.iter().map(PathBuf::from).collect::<Vec<_>>(), &album, secret, &open, &|done, all| {
        if done < all && last.get().is_some_and(|t| t.elapsed() < Duration::from_millis(80)) { return; }
        last.set(Some(std::time::Instant::now()));
        let _ = app.emit("photos-add", serde_json::json!({ "done": done, "all": all }));
    })
}

#[tauri::command]
pub fn photos_add_stop() { STOP.store(true, Ordering::SeqCst); }

/// He read what waited inside Private.
#[tauri::command(async)]
pub fn photos_add_heard() -> R<()> { if !crate::private::is_open() { return Err(LOCKED.into()); } heard(); Ok(()) }

fn may(n: usize) -> R<()> { if past(|p| p.get(n.wrapping_sub(1)).is_some_and(|p| p.secret)) && !crate::private::is_open() { Err(LOCKED.into()) } else { Ok(()) } }

#[tauri::command(async)]
pub fn photos_add_undo(undo: usize) -> R<()> {
    may(undo)?;
    take_back(&Home::here(), undo, &|files| crate::library::bin_files(&crate::photos::photos_dir(), files, "added and taken back in Life OS photos").map(|k| k.len()))
}

/// `day` is `YYYY-MM-DD`.
#[tauri::command(async)]
pub fn photos_add_date(undo: usize, paths: Vec<String>, day: String) -> R<Dated> {
    may(undo)?;
    set_day(&Home::here(), undo, &paths, NaiveDate::parse_from_str(&day, "%Y-%m-%d").map_err(|_| "That is not a day")?)
}

/// Another day for photos in the library. `files` has their new paths, in the order they came. `back` is empty, or for Undo
/// the path that the one photo had.
#[tauri::command(async)]
pub fn photos_day(paths: Vec<String>, day: String, back: String) -> R<Dated> {
    redate(&Home::here(), &paths, NaiveDate::parse_from_str(&day, "%Y-%m-%d").map_err(|_| "That is not a day")?, &back)
}

/// How wide each picture is for its height, from its small copy, so a wall of thousands is laid out right before one of them is drawn.
/// 0: there is no small copy yet.
#[tauri::command(async)]
pub fn preview_shapes(keys: Vec<String>) -> Vec<f32> { shapes(&crate::library::thumbs_dir(), &keys) }
fn shapes(dir: &Path, keys: &[String]) -> Vec<f32> {
    let one = |k: &String| -> Option<f32> {
        if !crate::library::key_ok(k) { return None; }
        let mut b = vec![];
        fs::File::open(dir.join(format!("{k}.jpg"))).ok()?.take(4096).read_to_end(&mut b).ok()?;
        crate::photos::jpeg_size(&b).filter(|(_, h)| *h > 0).map(|(w, h)| w as f32 / h as f32)
    };
    keys.iter().map(|k| one(k).unwrap_or(0.0)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("life-os-photoadd-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }
    /// A made-up library beside a made-up folder of a camera.
    fn home(name: &str) -> (Home, PathBuf) {
        let d = tmp(name);
        let h = Home { photos: d.join("Photos"), clips: d.join("Clips"), shots: d.join("Shots"), others: vec![], albums: d.join("albums"), thumbs: d.join("LifeOSDesktop").join("thumbs") };
        for f in [&h.photos, &h.albums, &h.thumbs, &d.join("cam")] { fs::create_dir_all(f).unwrap(); }
        (h, d.join("cam"))
    }
    /// A JPEG in name only: its facts say the date `tag`, and `more` makes its content its own.
    fn jpeg(date: &str, tag: u16, more: &str) -> Vec<u8> {
        let word = format!("{date}\0");
        let mut t = b"II*\0\x08\0\0\0".to_vec();
        let list = |t: &mut Vec<u8>, id: u16, kind: u16, n: u32, at: u32| { t.extend(1u16.to_le_bytes()); t.extend(id.to_le_bytes()); t.extend(kind.to_le_bytes()); t.extend(n.to_le_bytes()); t.extend(at.to_le_bytes()); t.extend([0u8; 4]); };
        if tag != 0x0132 { list(&mut t, 0x8769, 4, 1, 26); }
        let at = t.len() as u32 + 18;
        list(&mut t, tag, 2, word.len() as u32, at);
        t.extend(word.bytes());
        [&b"\xFF\xD8\xFF\xE1\0\0Exif\0\0"[..], &t, more.as_bytes()].concat()
    }
    fn plain(more: &str) -> Vec<u8> { [&b"\xFF\xD8\xFF"[..], more.as_bytes()].concat() }
    fn film_of(secs: u32, more: &str) -> Vec<u8> {
        let mvhd = [&[0u8, 0, 0, 20][..], b"mvhd", &[0; 4], &secs.to_be_bytes(), more.as_bytes()].concat();
        [&[0u8, 0, 0, 12][..], b"ftypqt  ", &[0, 0, 0, 16], b"mdat", b"frames..", &((mvhd.len() + 8) as u32).to_be_bytes(), b"moov", &mvhd].concat()
    }
    #[test]
    fn a_film_says_how_long_it_runs() {
        let f = std::env::temp_dir().join(format!("life-os-film-secs-{}.mov", std::process::id()));
        let film = |mvhd: &[u8]| [&[0u8, 0, 0, 16][..], b"mdat", b"frames..", &((mvhd.len() + 16) as u32).to_be_bytes(), b"moov", &((mvhd.len() + 8) as u32).to_be_bytes(), b"mvhd", mvhd].concat();
        let (short, long) = ([&[0u8; 12][..], &600u32.to_be_bytes(), &(600u32 * 95).to_be_bytes()].concat(), [&[1u8, 0, 0, 0][..], &[0; 16], &1000u32.to_be_bytes(), &7_200_000u64.to_be_bytes()].concat());
        for (b, want) in [(film(&short), Some(95)), (film(&long), Some(7200)), (film(&[0; 20]), None), (b"no film at all".to_vec(), None)] {
            fs::write(&f, b).unwrap();
            assert_eq!(film_secs(&f), want);
        }
        fs::remove_file(&f).unwrap();
    }
    fn at(s: &str) -> NaiveDateTime { stamp(s).unwrap() }
    fn age(p: &Path, s: &str) { date_it(&fs::OpenOptions::new().write(true).open(p).unwrap(), at(s)).unwrap(); }
    fn run(h: &Home, from: &[&Path], album: &str) -> Added { STOP.store(false, Ordering::SeqCst); add(h, &from.iter().map(|p| p.to_path_buf()).collect::<Vec<_>>(), album, false, &|| true, &|_, _| {}).unwrap() }
    /// Every file under a folder, by its place.
    fn tree(d: &Path) -> Vec<String> {
        fn go(d: &Path, base: &Path, out: &mut Vec<String>) { for k in kids(d) { if k.md.is_dir() { go(&k.path, base, out) } else { out.push(text(k.path.strip_prefix(base).unwrap())) } } }
        let mut out = vec![];
        go(d, d, &mut out);
        out.sort();
        out
    }
    /// Another way into a folder. It needs no admin.
    fn door(at: &Path, to: &Path) { assert!(std::process::Command::new("cmd").args(["/c", "mklink", "/J"]).args([at, to]).output().unwrap().status.success()); }
    /// Stop is one for the whole program, so the tests that add run one after another.
    static ONE: Mutex<()> = Mutex::new(());
    fn alone() -> std::sync::MutexGuard<'static, ()> { ONE.lock().unwrap_or_else(|e| e.into_inner()) }

    #[test]
    fn what_google_says_comes_after_the_picture_and_before_the_file() {
        let (_, d) = home("said");
        let put = |n: &str, b: &[u8]| { let p = d.join(n); fs::write(&p, b).unwrap(); age(&p, "2026-01-02 03:04:05"); p };
        let of = |p: &Path, said: &str| { let t = taken_or(p, &stem(p), stamp(said)).unwrap(); (t.at.to_string(), t.sure) };
        let bare = put("bare.jpg", &plain("a"));
        assert_eq!(of(&bare, "2019-07-01 10:00:00"), ("2019-07-01 10:00:00".into(), true));
        assert_eq!((of(&bare, "").1, of(&bare, "1970-01-01 00:00:00").1), (false, false), "no day, or one that nobody took a photo on");
        // The picture itself wins, and its name too.
        assert_eq!(of(&put("own.jpg", &jpeg("2020:05:06 07:08:09", 0x9003, "b")), "2019-07-01 10:00:00").0, "2020-05-06 07:08:09");
        assert_eq!(of(&put("IMG_20210304_050607.jpg", &plain("c")), "2019-07-01 10:00:00").0, "2021-03-04 05:06:07");
        // A name with only a day takes the hour that Google says of that day.
        assert_eq!(of(&put("IMG-20190701-WA0003.jpg", &plain("d")), "2019-07-01 18:30:00").0, "2019-07-01 18:30:00");
        // The day of a change is not sure, unless both say the same.
        let scan = put("scan.jpg", &jpeg("2019:07:01 12:00:00", 0x0132, "e"));
        assert_eq!((of(&scan, "").1, of(&scan, "2019-07-01 10:00:00").1, of(&scan, "2012-07-01 10:00:00").1), (false, true, false));
    }

    #[test]
    fn a_name_tells_its_day() {
        let say = |n: &str| name_date(n).map(|(d, t)| format!("{d}{}", t.map_or(String::new(), |t| format!(" {t}"))));
        for (name, want) in [
            ("IMG_20240305_140709", "2024-03-05 14:07:09"), ("PXL_20240305_140709123", "2024-03-05 14:07:09"), ("20240305140709", "2024-03-05 14:07:09"),
            ("Screenshot 2024-03-05 140709", "2024-03-05 14:07:09"), ("2024-03-05 14.07.09", "2024-03-05 14:07:09"), ("signal-2024-03-05-14-07-09-120", "2024-03-05 14:07:09"),
            ("WhatsApp Image 2024-03-05 at 14.07.09 (1)", "2024-03-05 14:07:09"), ("IMG-20240305-WA0007", "2024-03-05"), ("trip 2024_03_05", "2024-03-05"), ("2024-03-05 14.07", "2024-03-05 14:07:00"),
        ] { assert_eq!(say(name).as_deref(), Some(want), "{name}"); }
        for name in ["IMG_0412", "DSC00231", "2024", "20241399", "IMG_19750612", "0031612345678", "19240305", "holiday 12-05", "123456789012345678901", "99990101", ""] { assert_eq!(say(name), None, "{name}"); }
        let ms = Local.with_ymd_and_hms(2024, 3, 5, 14, 7, 9).unwrap().timestamp_millis();
        assert_eq!(say(&format!("FB_IMG_{ms}")).as_deref(), Some("2024-03-05 14:07:09"));
    }

    #[test]
    fn the_picture_comes_before_its_name_and_the_name_before_the_file() {
        let d = tmp("taken");
        let put = |n: &str, b: Vec<u8>, file: &str| { let p = d.join(n); fs::write(&p, b).unwrap(); age(&p, file); taken(&p).unwrap() };
        let (yes, no) = (|s: &str| Taken { at: at(s), sure: true, own: true }, |s: &str| Taken { at: at(s), sure: false, own: true });
        assert_eq!(put("a.jpg", jpeg("2024:03:05 14:07:09", 0x9003, "a"), "2025-01-01 10:00:00"), yes("2024-03-05 14:07:09"));
        // The name says another day. Up to 14 hours are no other day: a Pixel writes world time there.
        assert_eq!(put("IMG_20200101_000000.jpg", jpeg("2024:03:05 14:07:09", 0x9003, "a"), "2025-01-01 10:00:00"), no("2024-03-05 14:07:09"));
        assert_eq!(put("PXL_20240306_013000123.jpg", jpeg("2024:03:05 22:30:00", 0x9003, "a"), "2025-01-01 10:00:00"), yes("2024-03-05 22:30:00"));
        // The day of a scan or of a change, alone and with a name that knows better.
        assert_eq!(put("b.jpg", jpeg("2024:03:06 14:07:09", 0x9004, "b"), "2025-01-01 10:00:00"), no("2024-03-06 14:07:09"));
        assert_eq!(put("c.jpg", jpeg("2024:03:07 14:07:09", 0x0132, "c"), "2025-01-01 10:00:00"), no("2024-03-07 14:07:09"));
        assert_eq!(put("c2.jpg", jpeg("2024:03:07 14:07:09", 0x0132, "<x:xmpmeta> exif:DateTimeOriginal=\"2019-08-09T08:09:10\""), "2025-01-01 10:00:00"), yes("2019-08-09 08:09:10"));
        assert_eq!(put("IMG_20190809_101112.jpg", jpeg("2024:03:07 14:07:09", 0x0132, "c"), "2025-01-01 10:00:00"), no("2019-08-09 10:11:12"));
        assert_eq!(put("IMG_20240307_140710.jpg", jpeg("2024:03:07 14:07:09", 0x0132, "c"), "2025-01-01 10:00:00"), yes("2024-03-07 14:07:10"));
        assert_eq!(put("IMG_20240308_010203.jpg", jpeg("0000:00:00 00:00:00", 0x9003, "d"), "2025-01-01 10:00:00"), yes("2024-03-08 01:02:03"));
        assert_eq!(put("e.jpg", plain("<x:xmpmeta> <rdf exif:DateTimeOriginal=\"2024-03-09T08:09:10+02:00\"/>"), "2025-01-01 10:00:00"), yes("2024-03-09 08:09:10"));
        assert_eq!(put("IMG-20240310-WA0001.jpg", plain("f"), "2025-01-01 10:00:00"), yes("2024-03-10 12:00:00"));
        assert_eq!(put("IMG-20240310-WA0002.jpg", plain("f"), "2024-03-10 09:30:00"), yes("2024-03-10 09:30:00"));
        assert_eq!(put("DSC_0001.jpg", plain("g"), "2023-02-01 10:00:00"), Taken { at: at("2023-02-01 10:00:00"), sure: false, own: false });
        // Films: world time, the name that comes before it, and the hour of the place that an iPhone adds.
        let secs = (Local.with_ymd_and_hms(2024, 3, 11, 5, 6, 7).unwrap().timestamp() + 2_082_844_800) as u32;
        assert_eq!(put("h.mp4", film_of(secs, ""), "2025-01-01 10:00:00"), no("2024-03-11 05:06:07"));
        assert_eq!(put("20240310_230607.mp4", film_of(secs, ""), "2025-01-01 10:00:00"), yes("2024-03-10 23:06:07"));
        assert_eq!(put("VID_20190809_101112.mp4", film_of(secs, ""), "2025-01-01 10:00:00"), no("2019-08-09 10:11:12"));
        assert_eq!(put("i.mov", film_of(secs, "com.apple.quicktime.creationdate....2024-03-12T23:59:00+0900"), "2025-01-01 10:00:00"), yes("2024-03-12 23:59:00"));
        assert_eq!(put("j.mp4", film_of(0, ""), "2023-02-01 10:00:00"), Taken { at: at("2023-02-01 10:00:00"), sure: false, own: false });
        fs::write(d.join("k.jpg"), "only words").unwrap();
        assert!(taken(&d.join("k.jpg")).is_err());
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn what_stays_out_is_counted() {
        let _one = alone();
        let (h, cam) = home("others");
        for n in ["a.jpg", "b.jfif"] { fs::write(cam.join(n), jpeg("2024:03:05 14:07:09", 0x9003, n)).unwrap(); }
        for n in ["c.AVI", "d.mts", "e.avi", "notes.txt"] { fs::write(cam.join(n), "x").unwrap(); }
        door(&cam.join("door"), &h.albums);
        let deep = (0..24).fold(cam.clone(), |d, _| d.join("in"));
        fs::create_dir_all(&deep).unwrap();
        fs::write(deep.join("far.jpg"), jpeg("2024:03:05 14:07:09", 0x9003, "far")).unwrap();
        let got = run(&h, &[&cam], "");
        assert_eq!(tree(&h.photos), ["2024/2024-03/a.jpg", "2024/2024-03/b.jpg"]);
        assert_eq!((got.others, got.kinds.join(" "), got.links, got.folders, got.left), (3, "avi mts".into(), 1, 1, 0), "{got:?}");
        assert_eq!((run(&h, &[&cam.join("c.AVI")], "").others, run(&h, &[&cam.join("b.jfif")], "").same), (1, 1));
        fs::remove_dir_all(h.photos.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_film_of_another_year_does_not_follow_a_picture() {
        let _one = alone();
        let (h, cam) = home("counter"); // the numbers of a camera begin again
        fs::write(cam.join("IMG_0001.jpg"), jpeg("2024:03:05 14:07:09", 0x9003, "new")).unwrap();
        fs::write(cam.join("IMG_0001.mp4"), film_of((Local.with_ymd_and_hms(2019, 8, 9, 5, 6, 7).unwrap().timestamp() + 2_082_844_800) as u32, "")).unwrap();
        let got = run(&h, &[&cam], "");
        assert_eq!(tree(&h.photos), ["2019/2019-08/IMG_0001.mp4", "2024/2024-03/IMG_0001.jpg"]);
        assert_eq!(got.files.iter().map(|f| f.sure).collect::<Vec<_>>(), [true, false]);
        fs::remove_dir_all(h.photos.parent().unwrap()).unwrap();
    }

    /// A panic closes the whole app, so no broken file may cause one. What can be read at all goes in as it is.
    #[test]
    fn broken_files_never_stop_the_others() {
        let _one = alone();
        let (h, cam) = home("broken");
        let (picture, movie) = (jpeg("2024:03:05 14:07:09", 0x9003, "whole"), film_of(3_800_000_000, "whole"));
        let mut n = 0;
        // Each kind of file cut at every place, and with a run of wrong bytes at every place.
        for (ext, b) in [("jpg", &picture), ("heic", &picture), ("png", &picture), ("mp4", &movie), ("mov", &movie)] {
            for at in 0..=b.len() {
                let mut wrong = b.clone();
                wrong[at..(at + 4).min(b.len())].fill(0xFF);
                for (kind, bytes) in [("cut", &b[..at]), ("wrong", &wrong[..])] { fs::write(cam.join(format!("{kind} {ext} {at}.{ext}")), bytes).unwrap(); n += 1; }
            }
        }
        fs::create_dir_all(cam.join("a folder.jpg")).unwrap();
        let got = run(&h, &[&cam], "");
        assert_eq!(got.files.len() + got.same + got.left, n, "{} {} {} {}", got.files.len(), got.same, got.left, got.why);
        assert!(got.files.iter().any(|f| f.sure && f.day == "2024-03-05"));
        let list = crate::photos::scan_library(&h.photos);
        assert_eq!(list.len(), tree(&h.photos).len());
        for c in &list { film_secs(Path::new(&c.path)); }
        fs::remove_dir_all(h.photos.parent().unwrap()).unwrap();
    }
    /// `cargo test thousands_are_added -- --ignored --nocapture`: how long many take, also the second time, when all are there.
    #[test]
    #[ignore]
    fn thousands_are_added() {
        let _one = alone();
        let (h, cam) = home("thousands");
        let n = std::env::var("PHOTOS").ok().and_then(|n| n.parse().ok()).unwrap_or(20_000);
        for i in 0..n {
            let d = cam.join(format!("{}", i / 1000));
            if i % 1000 == 0 { fs::create_dir_all(&d).unwrap(); }
            fs::write(d.join(format!("IMG_{:04}.jpg", i % 1000)), jpeg(&format!("{}:{:02}:05 14:07:09", 2005 + i % 20, 1 + i % 12), 0x9003, &format!("{i:08}{}", " ".repeat(i % 9973)))).unwrap(); // as good as no two photos are of one size
        }
        for (what, new) in [("added", n), ("added again", 0)] {
            let began = std::time::Instant::now();
            assert_eq!(run(&h, &[&cam], "").files.len(), new);
            println!("{n} {what} in {:?}", began.elapsed());
        }
        let began = std::time::Instant::now();
        assert_eq!(crate::photos::scan_library(&h.photos).len(), n);
        println!("{n} listed in {:?}", began.elapsed());
        fs::remove_dir_all(h.photos.parent().unwrap()).unwrap();
    }

    #[test]
    fn photos_find_their_month_and_the_originals_stay() {
        let _one = alone();
        let (h, cam) = home("add");
        let deep = cam.join("trip").join("day two");
        fs::create_dir_all(&deep).unwrap();
        for (p, b) in [
            (cam.join("IMG_0001.jpg"), jpeg("2024:03:05 14:07:09", 0x9003, "one")), (deep.join("IMG_0001.jpg"), jpeg("2024:03:20 10:00:00", 0x9003, "another one")), (cam.join("z again.jpg"), jpeg("2024:03:05 14:07:09", 0x9003, "one")),
            (cam.join("IMG_0002.HEIC"), [&[0u8, 0, 0, 12][..], b"ftypheic", &jpeg("2024:04:30 23:59:58", 0x9003, "live")].concat()), (cam.join("IMG_0002.MOV"), film_of(0, "live")), (cam.join("old.png"), b"\x89PNG no date".to_vec()),
        ] { fs::write(p, b).unwrap(); }
        fs::write(cam.join("notes.txt"), "words").unwrap();
        age(&cam.join("old.png"), "2022-07-08 09:10:11");
        let before: Vec<(String, u64)> = tree(&cam).iter().map(|f| (fs::read(cam.join(f)).map(|b| format!("{f}{b:?}")).unwrap(), mtime(&fs::metadata(cam.join(f)).unwrap()))).collect();
        let told = Mutex::new(vec![]);
        STOP.store(false, Ordering::SeqCst);
        let got = add(&h, std::slice::from_ref(&cam), "", false, &|| true, &|a, b| told.lock().unwrap().push((a, b))).unwrap();
        assert_eq!(tree(&h.photos), ["2022/2022-07/old.png", "2024/2024-03/IMG_0001 (2).jpg", "2024/2024-03/IMG_0001.jpg", "2024/2024-04/IMG_0002.HEIC", "2024/2024-04/IMG_0002.MOV"]);
        assert_eq!((got.files.len(), got.same, got.left, got.stopped), (5, 1, 0, false), "{got:?}");
        assert_eq!(got.files.iter().filter(|f| !f.sure).map(|f| f.day.as_str()).collect::<Vec<_>>(), ["2022-07-08"]);
        assert_eq!(told.lock().unwrap().last(), Some(&(6, 6)));
        // The date the wall shows is the one it was taken.
        for (f, t) in [("2024/2024-03/IMG_0001.jpg", "2024-03-05 14:07:09"), ("2024/2024-04/IMG_0002.MOV", "2024-04-30 23:59:58"), ("2022/2022-07/old.png", "2022-07-08 09:10:11")] { assert_eq!(local(fs::metadata(h.photos.join(f)).unwrap().modified()), Some(at(t)), "{f}"); }
        let after: Vec<(String, u64)> = tree(&cam).iter().map(|f| (fs::read(cam.join(f)).map(|b| format!("{f}{b:?}")).unwrap(), mtime(&fs::metadata(cam.join(f)).unwrap()))).collect();
        assert!(before == after, "an original was changed");
        // Once more, under any name: nothing new. A text file that he picks himself is told.
        let two = run(&h, &[&cam, &cam.join("notes.txt")], "");
        assert_eq!((two.files.len(), two.same, two.left, two.why.as_str()), (0, 6, 1, "Only pictures and films can be added"));
        // The library in its own folder is not copied into itself.
        assert_eq!(run(&h, &[&h.photos.clone()], "").files.len(), 0);
        fs::remove_dir_all(h.photos.parent().unwrap()).unwrap();
    }

    #[test]
    fn an_album_gets_them_and_undo_takes_all_back() {
        let _one = alone();
        let (h, cam) = home("album");
        for (n, d) in [("a.jpg", "2024:03:05 14:07:09"), ("b.jpg", "2024:03:06 14:07:09"), ("c.jpg", "2024:03:07 14:07:09")] { fs::write(cam.join(n), jpeg(d, 0x9003, n)).unwrap(); }
        run(&h, &[&cam.join("a.jpg")], "");
        crate::albums::add_in(&h.albums, "Sea", &["clips/Game/x.mp4".into()]).unwrap();
        let got = run(&h, &[&cam], "Sea");
        let items = || crate::albums::list_in(&h.albums).remove(0).items;
        assert_eq!(items(), ["clips/Game/x.mp4", "2024/2024-03/a.jpg", "2024/2024-03/b.jpg", "2024/2024-03/c.jpg"], "one that was in the library goes in the album too");
        assert_eq!((got.files.len(), got.same, got.joined), (2, 1, 1));
        let gone = Mutex::new(vec![]);
        take_back(&h, got.undo, &|l| { gone.lock().unwrap().extend(l.iter().map(|p| stem(p))); for p in l { fs::remove_file(p).unwrap(); } Ok(l.len()) }).unwrap();
        assert_eq!((items(), gone.into_inner().unwrap(), tree(&h.photos)), (vec!["clips/Game/x.mp4".to_string()], vec!["b".to_string(), "c".into()], vec!["2024/2024-03/a.jpg".to_string()]));
        take_back(&h, got.undo, &|_| panic!("a second Undo has nothing to do")).unwrap();
        fs::remove_dir_all(h.photos.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_nearly_full_disk_takes_nothing() {
        assert!(room(9, Some(SPARE + 9)).is_ok() && room(0, Some(0)).is_ok() && room(9, None).is_ok());
        assert!(room(9, Some(SPARE)).unwrap_err().ends_with("Make 1 GB free first."));
    }

    #[test]
    fn stop_leaves_whole_files_only() {
        let _one = alone();
        let (h, cam) = home("stop");
        for i in 0..5 { fs::write(cam.join(format!("{i}.jpg")), jpeg("2024:03:05 14:07:09", 0x9003, &format!("{i}"))).unwrap(); }
        // Two whole ones and a piece of the next: it ends in the middle of the third.
        let got = add(&h, std::slice::from_ref(&cam), "", false, &|| tree(&h.photos).len() < 3, &|_, _| {}).unwrap();
        assert!(got.stopped && got.files.len() == 2, "{got:?}");
        // Also while it still looks for them.
        let asked = std::cell::Cell::new(0);
        let got = add(&h, std::slice::from_ref(&cam), "", false, &|| { asked.set(asked.get() + 1); asked.get() < 3 }, &|_, _| panic!("nothing is counted yet")).unwrap();
        assert!(got.stopped && got.files.is_empty(), "{got:?}");
        assert_eq!(tree(&h.photos), ["2024/2024-03/0.jpg", "2024/2024-03/1.jpg"], "no half file");
        // What a run that was cut off left behind goes with the next one, a fresh one stays: it may be of the other window.
        for (n, day) in [("lifeos-add-1-1.part", "2024-03-05 14:07:09"), ("other.part", "2024-03-05 14:07:09")] { let p = h.photos.join("2024/2024-03").join(n); fs::write(&p, "half").unwrap(); age(&p, day); }
        fs::write(h.photos.join("2024/2024-03/lifeos-add-2-1.part"), "half").unwrap();
        run(&h, &[&cam], "");
        assert_eq!(tree(&h.photos).into_iter().filter(|f| f.ends_with(".part")).collect::<Vec<_>>(), ["2024/2024-03/lifeos-add-2-1.part", "2024/2024-03/other.part"]);
        fs::remove_dir_all(h.photos.parent().unwrap()).unwrap();
    }

    #[test]
    fn one_other_byte_in_the_middle_is_another_film() {
        let _one = alone();
        let (h, cam) = home("bytes");
        let mut film = film_of(0, "");
        film.resize(9 << 20, 7);
        fs::write(cam.join("a.mp4"), &film).unwrap();
        assert_eq!(run(&h, &[&cam], "").files.len(), 1);
        film[9 << 19] = 8;
        fs::write(cam.join("b.mp4"), &film).unwrap();
        let got = run(&h, &[&cam], "");
        assert_eq!((got.files.len(), got.same), (1, 1), "{got:?}");
        assert_eq!(run(&h, &[&cam], "").same, 2);
        fs::remove_dir_all(h.photos.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_private_one_goes_in_locked() {
        let _one = alone();
        let (h, cam) = home("locked");
        crate::vault::tests::vault_in(h.photos.parent().unwrap());
        for n in ["ann.jpg", "bea.jpg"] { fs::write(cam.join(n), jpeg("2024:03:05 14:07:09", 0x9003, n)).unwrap(); }
        STOP.store(false, Ordering::SeqCst);
        let go = || add(&h, std::slice::from_ref(&cam), "Us", true, &|| true, &|_, _| {}).unwrap();
        let got = go();
        assert_eq!((got.files.len(), got.left, crate::vault::still_open(&h.private())), (2, 0, vec![]));
        let ann = PathBuf::from(&got.files[0].path);
        assert_eq!((crate::vault::read(&ann).unwrap(), fs::metadata(disk(&ann)).unwrap().modified().unwrap()), (fs::read(cam.join("ann.jpg")).unwrap(), SystemTime::from(Local.from_local_datetime(&at("2024:03:05 14:07:09")).unwrap())));
        assert_eq!((go().same, crate::albums::list_in(&h.private_albums())[0].items.len()), (2, 2), "it knows them when they are locked");
        // Another day, then Undo: the copies go, the originals stay.
        let day = set_day(&h, got.undo, &[got.files[0].path.clone()], NaiveDate::from_ymd_opt(2023, 1, 2).unwrap()).unwrap();
        assert!(day.files[0].as_ref().unwrap().path.contains("2023-01/ann") && !here(&ann) && here(Path::new(&day.files[0].as_ref().unwrap().path)));
        take_back(&h, got.undo, &|_| panic!("a private one never goes to the bin")).unwrap();
        assert!(crate::photos::scan_library(&h.private()).is_empty() && cam.join("ann.jpg").is_file());
        // Stopped on the way: no half stays.
        let asked = std::cell::Cell::new(0);
        let cut = add(&h, std::slice::from_ref(&cam), "", true, &|| { asked.set(asked.get() + 1); asked.get() < 9 }, &|_, _| {}).unwrap();
        assert!(cut.stopped && !tree(&h.private()).iter().any(|p| p.ends_with(".part")));
    }

    #[test]
    fn a_private_one_is_never_outside() {
        let _one = alone();
        let (h, cam) = home("secret");
        for n in ["ann.jpg", "bea.jpg", "cat.jpg"] { fs::write(cam.join(n), jpeg("2024:03:05 14:07:09", 0x9003, n)).unwrap(); }
        STOP.store(false, Ordering::SeqCst);
        let got = add(&h, std::slice::from_ref(&cam), "Us", true, &|| true, &|_, _| {}).unwrap();
        assert_eq!(tree(&h.photos), ["_private/2024/2024-03/ann.jpg", "_private/2024/2024-03/bea.jpg", "_private/2024/2024-03/cat.jpg", "_private/albums/Us.md"]);
        assert!(crate::albums::list_in(&h.albums).is_empty() && tree(h.thumbs.parent().unwrap()).is_empty(), "no list outside names one");
        // The same picture added to the open library: it says nothing about a hidden one. Only after the PIN there is a number, until Undo.
        heard();
        let open = run(&h, &[&cam.join("ann.jpg")], "");
        assert_eq!((open.files.len(), open.same, open.both, later().twice), (1, 0, 0, 1));
        take_back(&h, open.undo, &|l| { for p in l { fs::remove_file(p).unwrap(); } Ok(l.len()) }).unwrap();
        assert_eq!(later().twice, 0);
        run(&h, &[&cam.join("ann.jpg")], "");
        // A private add says it itself.
        let again = add(&h, std::slice::from_ref(&cam), "Us", true, &|| true, &|_, _| {}).unwrap();
        assert_eq!((again.files.len(), again.same, again.both, later().twice), (0, 3, 1, 1));
        heard();
        assert_eq!(later().twice, 0);
        // Hidden pictures cannot be dropped back out of their folder.
        let out = run(&h, &[&h.private(), &h.private().join("2024/2024-03/bea.jpg")], "");
        assert_eq!((out.files.len(), out.same, out.left), (0, 0, 2));
        // Nor through another way in: to the private folder, to the library, or to a folder around it.
        let d = h.photos.parent().unwrap();
        for (at, to) in [("a", h.private()), ("b", h.photos.clone()), ("c", d.to_path_buf())] { door(&d.join(at), &to); }
        for (way, left) in [("a", 1), ("a/2024/2024-03/bea.jpg", 1), ("b", 0), ("b/_private", 1), ("b/_PRIVATE./2024", 1), ("c/Photos", 0), ("c/Photos/_private/2024/2024-03", 1), ("gone", 1)] {
            let out = run(&h, &[&d.join(way)], "");
            assert_eq!((out.files.len(), out.same, out.left), (0, 0, left), "{way}");
        }
        let around = run(&h, &[&d.join("c")], "");
        assert_eq!((around.files.len(), around.same, around.links), (2, 1, 3), "the camera beside it, nothing of the library: {around:?}");
        // Undo: no bin, as that would show the names. One whose original is gone stays.
        fs::remove_file(cam.join("cat.jpg")).unwrap();
        assert!(take_back(&h, got.undo, &|_| panic!("the bin")).unwrap_err().starts_with("1 of them stayed."));
        assert_eq!(tree(&h.private()), ["2024/2024-03/cat.jpg", "albums/Us.md"]);
        // Once more, with the original back: now it goes.
        fs::write(cam.join("cat.jpg"), jpeg("2024:03:05 14:07:09", 0x9003, "cat.jpg")).unwrap();
        take_back(&h, got.undo, &|_| panic!("the bin")).unwrap();
        assert_eq!(tree(&h.private()), ["albums/Us.md"]);
        // It is locked on the way: nothing more goes in.
        let left = std::cell::Cell::new(4);
        let shut = add(&h, std::slice::from_ref(&cam), "Us", true, &|| { left.set(left.get() - 1); left.get() > 0 }, &|_, _| {}).unwrap();
        assert!(shut.stopped && shut.files.len() < 2, "{shut:?}");
        fs::remove_dir_all(h.photos.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_pick_for_private_goes_nowhere_when_it_locked_meanwhile() {
        let _one = alone();
        let (h, cam) = home("late");
        fs::write(cam.join("ann.jpg"), jpeg("2024:03:05 14:07:09", 0x9003, "ann")).unwrap();
        STOP.store(false, Ordering::SeqCst);
        let got = add(&h, std::slice::from_ref(&cam), "Us", true, &|| false, &|_, _| {}).unwrap();
        assert!(got.stopped && got.files.is_empty() && tree(&h.photos).is_empty() && tree(&h.albums).is_empty(), "{got:?}");
        fs::remove_dir_all(h.photos.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_lock_in_the_middle_leaves_two_numbers() {
        let _one = alone();
        heard();
        let (h, cam) = home("cut");
        for i in 0..5 { fs::write(cam.join(format!("{i}.jpg")), jpeg("2024:03:05 14:07:09", 0x9003, &format!("{i}"))).unwrap(); }
        STOP.store(false, Ordering::SeqCst);
        let from = std::slice::from_ref(&cam);
        assert!(press(&h, from, "", true, &|| true, &|_, _| {}).is_ok() && later() == Later::default(), "a whole one leaves nothing");
        for f in ["2", "3", "4"] { fs::remove_file(h.private().join(format!("2024/2024-03/{f}.jpg"))).unwrap(); }
        let kept = past(|p| p.len());
        // It locks while the fourth is copied, and stays locked.
        let shut = std::cell::Cell::new(false);
        let open = || { if tree(&h.private()).len() > 3 { shut.set(true); } !shut.get() };
        assert_eq!(press(&h, from, "", true, &open, &|_, _| {}).unwrap_err(), LOCKED);
        assert_eq!((later().cut, tree(&h.private()).len(), tree(&h.photos).len()), (Some((3, 5)), 3, 3));
        assert_eq!(past(|p| p.len()), kept, "no name is kept");
        // It was locked before it began: nothing new to say.
        assert_eq!(press(&h, from, "", true, &|| false, &|_, _| {}).unwrap_err(), LOCKED);
        assert_eq!(later().cut, Some((3, 5)));
        heard();
        assert_eq!(later(), Later::default());
        fs::remove_dir_all(h.photos.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_day_that_is_given_moves_the_picture_and_its_album() {
        let _one = alone();
        let (h, cam) = home("day");
        fs::write(cam.join("scan.jpg"), plain("a scan")).unwrap();
        age(&cam.join("scan.jpg"), "2025-06-07 08:09:10");
        let got = run(&h, &[&cam], "Old days");
        assert!(!got.files[0].sure && got.files[0].day == "2025-06-07");
        let key = |p: &str| { let m = fs::metadata(p).unwrap(); h.thumbs.join(format!("{}.jpg", thumb_key(p, m.len(), mtime(&m)))) };
        fs::write(key(&got.files[0].path), "small").unwrap();
        let faces = h.thumbs.with_file_name("faces").join("seen.jsonl");
        fs::create_dir_all(faces.parent().unwrap()).unwrap();
        let line = |p: &str| format!("{{\"k\":\"{}\",\"f\":[]}}\n", key(p).file_stem().unwrap().to_string_lossy());
        fs::write(&faces, line(&got.files[0].path)).unwrap();
        let may = |y| NaiveDate::from_ymd_opt(y, 5, 6).unwrap();
        // One that this press did not add is told, and the other one goes all the same.
        let dated = set_day(&h, got.undo, &[text(&cam.join("scan.jpg")), got.files[0].path.clone()], may(1994)).unwrap();
        assert!(dated.files[0].is_none() && dated.why == "One of them is not there any more" && cam.join("scan.jpg").is_file());
        let put = [dated.files[1].clone().unwrap()];
        assert!(key(&put[0].path).is_file(), "the small picture went along");
        assert_eq!(fs::read_to_string(&faces).unwrap(), line(&put[0].path), "and who is in it");
        assert_eq!((tree(&h.photos), put[0].day.as_str()), (vec!["1994/1994-05/scan.jpg".to_string()], "1994-05-06"));
        assert_eq!(local(fs::metadata(&put[0].path).unwrap().modified()), Some(at("1994-05-06 08:09:10")));
        assert_eq!(crate::albums::list_in(&h.albums)[0].items, ["1994/1994-05/scan.jpg"]);
        assert!(set_day(&h, got.undo, &[put[0].path.clone()], may(2990)).is_err());
        take_back(&h, got.undo, &|l| { for p in l { fs::remove_file(p).unwrap(); } Ok(l.len()) }).unwrap();
        assert!(tree(&h.photos).is_empty() && crate::albums::list_in(&h.albums)[0].items.is_empty());
        fs::remove_dir_all(h.photos.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_photo_of_the_library_gets_another_day() {
        let _one = alone();
        let (h, _) = home("redate");
        let put = |rel: &str| { let f = h.photos.join(rel); fs::create_dir_all(f.parent().unwrap()).unwrap(); fs::write(&f, plain(rel)).unwrap(); age(&f, "2025-06-07 08:09:10"); text(&f) };
        let (mine, taken) = (put("2025/2025-06/beach.jpg"), put("1994/1994-05/beach.jpg"));
        let shut = [put("_review/blurry/one.jpg"), put("_private/2025/2025-06/two.jpg")];
        crate::albums::add_in(&h.albums, "By the sea", &["2025/2025-06/beach.jpg".into()]).unwrap();
        let day = |y| NaiveDate::from_ymd_opt(y, 5, 6).unwrap();
        let got = redate(&h, &[mine.clone(), shut[0].clone(), shut[1].clone(), text(&h.photos.join("2025/2025-06/../../_private/2025/2025-06/two.jpg"))], day(1994), "").unwrap();
        assert!(got.files[1..].iter().all(Option::is_none) && !got.why.is_empty() && shut.iter().all(|p| Path::new(p).is_file()));
        let new = got.files[0].clone().unwrap().path;
        assert!(new != taken && Path::new(&new).is_file() && !Path::new(&mine).exists(), "the one that has its name there stays: {new}");
        assert_eq!(fs::read(&taken).unwrap(), plain("1994/1994-05/beach.jpg"));
        assert_eq!(local(fs::metadata(&new).unwrap().modified()), Some(at("1994-05-06 08:09:10")));
        assert_eq!(crate::albums::list_in(&h.albums)[0].items, [text(Path::new(&new).strip_prefix(&h.photos).unwrap())]);
        assert!(redate(&h, &[new.clone()], day(2990), "").is_err());
        // Undo: the folder and the name it had, also where they do not fit the date.
        for bad in [&shut[1], &text(&h.photos.join("2025/../../x.jpg")), &text(&h.photos.join("2025/2025-06/a.png"))] { assert!(redate(&h, &[new.clone()], day(2001), bad).is_err(), "{bad}"); }
        assert_eq!(redate(&h, &[new], day(2001), &mine).unwrap().files[0].as_ref().unwrap().path, mine);
        assert_eq!((crate::albums::list_in(&h.albums)[0].items[0].as_str(), local(fs::metadata(&mine).unwrap().modified())), ("2025/2025-06/beach.jpg", Some(at("2001-05-06 08:09:10"))));
        fs::remove_dir_all(h.photos.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_small_copy_tells_its_shape() {
        let d = tmp("shapes");
        let frame = |w: u16, h: u16| [&b"\xFF\xD8\xFF\xC0\0\x11\x08"[..], &h.to_be_bytes(), &w.to_be_bytes(), &[3, 1, 0x22, 0, 2, 0x11, 1, 3, 0x11, 1]].concat();
        fs::write(d.join("00000000000000aa.jpg"), frame(400, 200)).unwrap();
        assert_eq!(shapes(&d, &["00000000000000aa".into(), "00000000000000bb".into(), "../00000000000aa".into()]), [2.0, 0.0, 0.0]);
        fs::remove_dir_all(&d).unwrap();
    }
}

/// For fuzz.rs: the day of a photo and of a film.
#[cfg(test)]
pub(crate) fn shake_bytes(g: &mut crate::fuzz::Gen, b: &[u8], file: &Path) {
    g.run("picture_date", || picture_date(b));
    fs::write(file, b).unwrap();
    g.run("film_date", || film_date(&mut fs::File::open(file).unwrap()));
}
