//! An edited photo or screenshot. The page makes the finished picture and sends it; it is saved beside the original as
//! `<name> (edited).jpg`, or `.png` for a picture without loss, or in the place of the original, which goes to the bin first and comes
//! back with Undo. The original itself is never written.
//! What is saved keeps the date and the place: the file gets the same time, and the facts in the picture (EXIF) are written anew, without
//! the small preview in there, which would still show what was cut away, and without the turn, which is done.

use crate::library::{claim, clip, free_name, move_file, onedrive, stem, thumbs_dir, trash_many, Clip, Kid};
use crate::notes::saving;
use crate::recycle::restore_many;
use std::path::{Path, PathBuf};
use std::{fs, io::Write};

type R<T> = Result<T, String>;

const MOST: usize = 200 << 20; // bytes of one picture

// ---- The facts in a picture: EXIF, which is a small TIFF ----

struct Tag { id: u16, kind: u16, n: u32, val: Vec<u8> }

/// The numbers of a TIFF, in its own byte order. Every read stays inside the bytes.
struct Tiff<'a> { b: &'a [u8], little: bool }

impl Tiff<'_> {
    fn u16(&self, at: usize) -> Option<u16> { let x = self.b.get(at..at.checked_add(2)?)?.try_into().ok()?; Some(if self.little { u16::from_le_bytes(x) } else { u16::from_be_bytes(x) }) }
    fn u32(&self, at: usize) -> Option<u32> { let x = self.b.get(at..at.checked_add(4)?)?.try_into().ok()?; Some(if self.little { u32::from_le_bytes(x) } else { u32::from_be_bytes(x) }) }

    /// The tags of one list that `want` asks for. A tag that points outside, or is far too long for a date or a place, is left out.
    fn list(&self, at: usize, want: impl Fn(u16) -> bool) -> Vec<Tag> {
        let n = self.u16(at).unwrap_or(0) as usize;
        (0..n).filter_map(|i| {
            let e = at + 2 + i * 12;
            let (id, kind, n) = (self.u16(e)?, self.u16(e + 2)?, self.u32(e + 4)?);
            let one = *[0usize, 1, 1, 2, 4, 8, 1, 1, 2, 4, 8, 4, 8].get(kind as usize)?;
            let size = one.checked_mul(n as usize)?;
            if !want(id) || size == 0 || size > 1024 { return None; }
            let from = if size <= 4 { e + 8 } else { self.u32(e + 8)? as usize };
            Some(Tag { id, kind, n, val: self.b.get(from..from.checked_add(size)?)?.to_vec() })
        }).collect()
    }
    fn put16(&self, out: &mut Vec<u8>, x: u16) { out.extend(if self.little { x.to_le_bytes() } else { x.to_be_bytes() }); }
    fn put32(&self, out: &mut Vec<u8>, x: u32) { out.extend(if self.little { x.to_le_bytes() } else { x.to_be_bytes() }); }

    /// Writes one list at the end of `out` and says where it begins.
    fn write(&self, out: &mut Vec<u8>, mut tags: Vec<Tag>) -> u32 {
        tags.sort_by_key(|t| t.id);
        let at = out.len();
        let mut far = at + 2 + tags.len() * 12 + 4; // the long values stand behind the list
        self.put16(out, tags.len() as u16);
        let mut rest = vec![];
        for t in &tags {
            self.put16(out, t.id); self.put16(out, t.kind); self.put32(out, t.n);
            if t.val.len() <= 4 { out.extend(&t.val); out.extend(std::iter::repeat_n(0, 4 - t.val.len())); continue; }
            self.put32(out, far as u32);
            rest.extend(&t.val);
            if t.val.len() % 2 == 1 { rest.push(0); }
            far = at + 2 + tags.len() * 12 + 4 + rest.len();
        }
        self.put32(out, 0); // no next list: that would be the small preview
        out.extend(rest);
        at as u32
    }
}

const TIMES: [u16; 11] = [0x0132, 0x9000, 0x9003, 0x9004, 0x9010, 0x9011, 0x9012, 0x9290, 0x9291, 0x9292, 0x010F];

/// The block with the facts of a picture. JPEG, HEIC, PNG and WebP each put the same one in the file, behind one of three marks.
fn block(file: &[u8]) -> Option<Tiff<'_>> {
    let marked = |i: usize| { let p = &file[..i]; p.ends_with(b"Exif\0\0") || p.ends_with(b"eXIf") || (i >= 8 && &p[i - 8..i - 4] == b"EXIF") };
    let at = (0..file.len().saturating_sub(8)).find(|&i| matches!(&file[i..i + 4], b"II*\0" | b"MM\0*") && marked(i))?;
    Some(Tiff { b: &file[at..], little: file[at] == b'I' })
}

/// A picture with three bytes for each place, turned the way the camera held it (`turned`), with its new width and height.
pub(crate) fn upright(b: Vec<u8>, (w, h): (usize, usize), n: u16) -> (Vec<u8>, usize, usize) {
    if !(2..=8).contains(&n) { return (b, w, h); }
    let (wide, high) = if n > 4 { (h, w) } else { (w, h) };
    let mut out = Vec::with_capacity(b.len());
    for y in 0..high {
        for x in 0..wide {
            let (i, j) = match n { 2 => (w - 1 - x, y), 3 => (w - 1 - x, h - 1 - y), 4 => (x, h - 1 - y), 5 => (y, x), 6 => (y, h - 1 - x), 7 => (w - 1 - y, h - 1 - x), _ => (w - 1 - y, x) };
            out.extend_from_slice(&b[(j * w + i) * 3..][..3]);
        }
    }
    (out, wide, high)
}

/// How a camera held the picture, 1 to 8, as it says itself. 1: upright, or it does not say.
pub(crate) fn turned(file: &[u8]) -> u16 {
    let Some(t) = block(file) else { return 1 };
    t.list(t.u32(4).unwrap_or(0) as usize, |x| x == 0x0112).pop().and_then(|x| Tiff { b: &x.val, little: t.little }.u16(0)).filter(|n| (1..=8).contains(n)).unwrap_or(1)
}

/// The dates that a picture says of itself, as they are written there: when it was taken, when it became a file, when it was changed.
pub(crate) fn dates(file: &[u8]) -> [Option<String>; 3] {
    let Some(t) = block(file) else { return [None, None, None] };
    let first = t.u32(4).unwrap_or(0) as usize;
    let say = |at: usize, id: u16| t.list(at, |x| x == id).pop().map(|x| String::from_utf8_lossy(&x.val).trim_matches(['\0', ' ']).to_string());
    let below = t.list(first, |x| x == 0x8769).pop().filter(|x| x.val.len() == 4).and_then(|x| Tiff { b: &x.val, little: t.little }.u32(0)).map(|at| at as usize);
    [below.and_then(|at| say(at, 0x9003)), below.and_then(|at| say(at, 0x9004)), say(first, 0x0132)]
}

/// When the camera took it, in ms and by its own clock, 0 when it does not say. `fine`: it says the ms too. `place`: it says where.
#[derive(Debug, PartialEq)]
pub(crate) struct Shot { pub at: i64, pub fine: bool, pub place: bool }
pub(crate) fn taken(file: &[u8]) -> Shot {
    let mut s = Shot { at: 0, fine: false, place: false };
    let Some(t) = block(file) else { return s };
    let first = t.u32(4).unwrap_or(0) as usize;
    let below = |id: u16| t.list(first, |x| x == id).pop().filter(|x| x.val.len() == 4).and_then(|x| Tiff { b: &x.val, little: t.little }.u32(0)).map(|at| at as usize);
    s.place = below(0x8825).is_some_and(|at| t.list(at, |x| x == 2).pop().is_some_and(|x| x.val.iter().any(|b| *b != 0)));
    let say = |id: u16| below(0x8769).and_then(|at| t.list(at, |x| x == id).pop()).map(|x| String::from_utf8_lossy(&x.val).trim_matches(['\0', ' ']).to_string());
    let Some(at) = say(0x9003).and_then(|d| chrono::NaiveDateTime::parse_from_str(&d, "%Y:%m:%d %H:%M:%S").ok()).filter(|d| chrono::Datelike::year(d) > 1980) else { return s };
    let ms = say(0x9291).filter(|m| !m.is_empty() && m.bytes().all(|b| b.is_ascii_digit())).and_then(|m| format!("{m:0<3}")[..3].parse::<i64>().ok());
    (s.at, s.fine) = (at.and_utc().timestamp_millis() + ms.unwrap_or(0), ms.is_some());
    s
}

/// The date, the place and the camera of a picture as a new, small TIFF. None when it says neither a date nor a place.
fn facts(file: &[u8]) -> Option<Vec<u8>> {
    let t = block(file)?;
    let first = t.u32(4)? as usize;
    let below = |id: u16| t.list(first, |x| x == id).first().filter(|x| x.val.len() == 4).map(|x| Tiff { b: &x.val, little: t.little }.u32(0).unwrap_or(0) as usize);
    let kept = |id: u16| TIMES.contains(&id) || id == 0x0110;
    let place = below(0x8825).map(|at| t.list(at, |_| true)).unwrap_or_default();
    let taken = below(0x8769).map(|at| t.list(at, kept)).unwrap_or_default();
    let mut top = t.list(first, kept);
    let dated = top.iter().chain(&taken).any(|x| [0x0132, 0x9003, 0x9004].contains(&x.id));
    if !dated && place.is_empty() { return None; }
    let mut out = t.b[..4].to_vec();
    t.put32(&mut out, 0);
    for (id, tags) in [(0x8769, taken), (0x8825, place)] {
        if tags.is_empty() { continue; }
        let mut val = vec![];
        let began = t.write(&mut out, tags);
        t.put32(&mut val, began);
        top.push(Tag { id, kind: 4, n: 1, val });
    }
    let mut start = vec![];
    let began = t.write(&mut out, top);
    t.put32(&mut start, began);
    out[4..8].copy_from_slice(&start);
    Some(out)
}

fn crc(b: &[u8]) -> u32 { !b.iter().fold(!0u32, |c, x| (0..8).fold(c ^ u32::from(*x), |c, _| if c & 1 == 1 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 })) }

/// The finished picture with the facts in it, and the ending its file gets. Err: these bytes are no picture the page makes.
fn with_facts(pic: &[u8], facts: Option<Vec<u8>>) -> R<(Vec<u8>, &'static str)> {
    let (at, ext) = if pic.starts_with(&[0xFF, 0xD8, 0xFF]) { (2, "jpg") } else if pic.starts_with(b"\x89PNG\r\n\x1a\n") && pic.len() > 33 { (33, "png") } else { return Err("That is not a finished picture.".into()) };
    let block = match (&facts, ext) {
        (Some(f), "jpg") if f.len() < 60_000 => [&[0xFF, 0xE1][..], &((f.len() + 8) as u16).to_be_bytes(), b"Exif\0\0", f].concat(),
        (Some(f), "png") => { let body = [b"eXIf", &f[..]].concat(); [&(f.len() as u32).to_be_bytes()[..], &body, &crc(&body).to_be_bytes()].concat() }
        _ => vec![],
    };
    Ok(([&pic[..at], &block, &pic[at..]].concat(), ext))
}

// ---- The file ----

fn words(e: std::io::Error) -> String { format!("The photo was not saved: {e}") }

/// Writes the finished picture whole into `tmp`, with the facts and the time of `file`, and says the ending it gets.
fn part_of(file: &Path, pic: &[u8], tmp: &Path) -> R<(PathBuf, &'static str)> {
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let md = fs::metadata(file).map_err(words)?;
    let (whole, ext) = with_facts(pic, facts(&fs::read(file).map_err(words)?))?;
    fs::create_dir_all(tmp).map_err(words)?;
    let part = tmp.join(format!("cut-{}-{}.part", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    let go = || -> std::io::Result<()> {
        let mut f = fs::File::create(&part)?;
        f.write_all(&whole)?;
        f.set_times(times(&md))?;
        f.sync_all()
    };
    go().map_err(|e| { let _ = fs::remove_file(&part); words(e) })?;
    Ok((part, ext))
}

/// Saves the finished picture beside `file`, under a name nothing has. `tmp` holds it until it is whole.
fn save_beside(file: &Path, pic: &[u8], tmp: &Path) -> R<PathBuf> {
    let dir = file.parent().ok_or("No folder")?;
    let (part, ext) = part_of(file, pic, tmp)?;
    let go = || -> std::io::Result<PathBuf> {
        // Two saves at once see the same free name: the second one takes the next.
        let name = format!("{} (edited).{ext}", stem(file).trim_end_matches(" (edited)"));
        let mut last = None;
        for _ in 0..20 {
            let to = free_name(dir, &name);
            match if tmp == dir { claim(&part, &to) } else { move_file(&part, &to) } { Ok(()) => return Ok(to), Err(e) if to.exists() => last = Some(e), Err(e) => return Err(e) }
        }
        Err(last.unwrap_or_else(|| std::io::Error::other("no free name")))
    };
    let to = go().map_err(|e| { let _ = fs::remove_file(&part); words(e) })?;
    // A photo from Google has its date and place in a file beside it. The copy gets one too.
    for (side, tail) in crate::photos::sidecars(file) {
        let Some(x) = [".json", ".xmp"].into_iter().find(|x| tail.ends_with(x)) else { continue };
        let own = if tail == x { to.with_file_name(format!("{}{x}", stem(&to))) } else { to.with_file_name(format!("{}.{ext}{x}", stem(&to))) };
        if !own.exists() { let _ = fs::copy(side, own); }
    }
    Ok(to)
}

/// Saves the finished picture in the place of `file`, which goes to the bin first. Another ending, as of a HEIC, gives another name.
/// Returns the file and the name of the old one in the bin. When it fails, the old one is back in its place.
fn save_over(od: &Path, file: &Path, pic: &[u8], tmp: &Path, day: &str, time: &str) -> R<(PathBuf, String)> {
    let (part, ext) = part_of(file, pic, tmp)?;
    let was = crate::photoadd::kind(file);
    let to = if was == ext || (ext == "jpg" && was == "jpeg") { file.to_path_buf() } else { free_name(file.parent().ok_or("No folder")?, &format!("{}.{ext}", stem(file))) };
    let (kept, err) = trash_many(od, od, &[file.to_path_buf()], day, time, "the one before an edit in Life OS photos");
    let Some(kept) = kept.into_iter().next() else { let _ = fs::remove_file(&part); return Err(err.unwrap_or_else(|| "The photo was not saved: the old one did not go to the bin.".into())) };
    if let Err(e) = move_file(&part, &to) {
        let _ = fs::remove_file(&part);
        let _ = restore_many(od, &[kept], day, time);
        return Err(words(e));
    }
    Ok((to, kept))
}

/// Undo of that: the edited one goes to the bin, and the one before it comes back. When it cannot come, the edited one stays.
fn save_back(od: &Path, file: &Path, kept: &str, day: &str, time: &str) -> R<PathBuf> {
    let gone = || "The photo before the edit is not in the bin any more.".to_string();
    if !od.join("_trash").join(kept).is_file() { return Err(gone()); } // asked first: the edited one could get that very name in the bin
    let (edited, err) = trash_many(od, od, &[file.to_path_buf()], day, time, "an edit taken back in Life OS photos");
    if edited.is_empty() { return Err(err.unwrap_or_else(|| "That did not go back.".into())); }
    match restore_many(od, &[kept.to_string()], day, time).map(|mut v| v.pop().flatten()) {
        Ok(Some(p)) => Ok(p),
        _ => { let _ = restore_many(od, &edited, day, time); Err(gone()) }
    }
}

/// A picture took the place of another one: albums, and with `same` also the faces and things found in it, go along.
fn follow(kind: &str, dir: &Path, old: &Clip, new: &Clip, same: bool) {
    let rel = |p: &str| {
        let head = if kind == "photos" { String::new() } else { crate::captures::find(kind, &[p.to_string()]).ok().and_then(|mut v| v.pop()).map(|f| f.0.head).unwrap_or_default() };
        format!("{head}{}", crate::library::text(Path::new(p).strip_prefix(dir).unwrap_or(Path::new(p))))
    };
    if old.path != new.path {
        let to = rel(&new.path); // the old file is gone, so its folder is told by the new one
        let from = Path::new(&to).with_file_name(Path::new(&old.path).file_name().unwrap_or_default());
        crate::albums::renamed(&crate::library::text(&from), &to);
    }
    if kind == "photos" { crate::photos::rename_cached(&old.path, &crate::photos::Renamed { path: new.path.clone(), name: new.name.clone(), key: new.key.clone(), thumb: String::new(), rel: String::new(), target: String::new() }); }
    if same && old.key != new.key {
        let keys = [(old.key.clone(), new.key.clone())];
        crate::things::rekey(&crate::things::dir(), &keys);
        let _ = crate::faces::rekey(&crate::faces::dir(), &keys);
    }
}

/// The time of the original, also when it was made: Windows shows both.
pub(crate) fn times(md: &fs::Metadata) -> fs::FileTimes {
    let mut t = fs::FileTimes::new();
    if let Ok(m) = md.modified() { t = t.set_modified(m).set_accessed(m); }
    #[cfg(windows)]
    if let Ok(c) = md.created() { t = std::os::windows::fs::FileTimesExt::set_created(t, c); }
    t
}

/// The saved picture. `kept`: the one before it in the bin, when it took its place.
#[derive(serde::Serialize)]
pub struct Cut { #[serde(flatten)] clip: Clip, kept: String }

fn clip_of(p: PathBuf) -> R<Clip> { let md = fs::metadata(&p).map_err(|e| e.to_string())?; Ok(clip(String::new(), &Kid { path: p, md })) }
fn now() -> (String, String) { let n = chrono::Local::now(); (n.format("%Y-%m-%d").to_string(), n.format("%H:%M").to_string()) }

/// Saves an edited photo or screenshot: the picture is the body, `kind` and `path` are headers. It stands beside the original, or with
/// the header `over` in its place. `same`: nothing of it was cut or turned, so what was found in it still lies where it was.
#[tauri::command(async)]
pub fn media_cut(req: tauri::ipc::Request<'_>) -> R<Cut> {
    let _saving = saving();
    let h = |k: &str| req.headers().get(k).and_then(|v| v.to_str().ok()).map(crate::covers::percent_decode).unwrap_or_default();
    let tauri::ipc::InvokeBody::Raw(pic) = req.body() else { return Err("No picture data".into()) };
    if pic.len() > MOST { return Err("That picture is too big.".into()); }
    let (dir, file) = crate::photos::own_file(&h("kind"), &h("path"))?;
    if file.starts_with(dir.join("_review")) { return Err("Press Keep first, then edit it.".into()); }
    let film = file.extension().and_then(|e| e.to_str()).is_some_and(|e| ["mp4", "m4v", "mov", "webm", "mkv", "avi", "ogv", "gif"].iter().any(|k| e.eq_ignore_ascii_case(k)));
    if film { return Err("Only a photo can be edited.".into()); }
    if h("over") != "1" { return Ok(Cut { clip: clip_of(save_beside(&file, pic, &thumbs_dir())?)?, kept: String::new() }); }
    let (old, (day, time)) = (clip_of(file.clone())?, now());
    let (to, kept) = save_over(&onedrive(), &file, pic, &thumbs_dir(), &day, &time)?;
    let clip = clip_of(to)?;
    follow(&h("kind"), &dir, &old, &clip, h("same") == "1");
    Ok(Cut { clip, kept })
}

/// Undo of a save over the original: `path` is the edited one, `kept` the one before it in the bin.
#[tauri::command(async)]
pub fn media_uncut(kind: String, path: String, kept: String, same: bool) -> R<Clip> {
    let _saving = saving();
    let (dir, file) = crate::photos::own_file(&kind, &path)?;
    let (old, (day, time)) = (clip_of(file.clone())?, now());
    let clip = clip_of(save_back(&onedrive(), &file, &kept, &day, &time)?)?;
    follow(&kind, &dir, &old, &clip, same);
    Ok(clip)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, SystemTime};

    /// A photo as a phone writes it: a turn, a date, a camera, a place, a long maker's block and a small preview behind it.
    pub(super) fn phone_exif() -> Vec<u8> {
        let t = Tiff { b: &[], little: false };
        let tag = |id, kind, n, val: &[u8]| Tag { id, kind, n, val: val.to_vec() };
        let mut b = b"MM\0*\0\0\0\0".to_vec();
        let exif = t.write(&mut b, vec![tag(0x9003, 2, 20, b"2024:03:09 14:05:06\0"), tag(0x927C, 7, 900, &[7; 900]), tag(0xA002, 4, 1, &4032u32.to_be_bytes())]);
        let gps = t.write(&mut b, vec![tag(1, 2, 2, b"N\0"), tag(2, 5, 3, &[0, 0, 0, 51, 0, 0, 0, 1, 0, 0, 0, 30, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1])]);
        let top = t.write(&mut b, vec![tag(0x0110, 2, 9, b"Phone 12\0"), tag(0x0112, 3, 1, &6u16.to_be_bytes()), tag(0x8769, 4, 1, &exif.to_be_bytes()), tag(0x8825, 4, 1, &gps.to_be_bytes())]);
        b[4..8].copy_from_slice(&top.to_be_bytes());
        b.extend(b"SMALL PREVIEW");
        b
    }
    pub(super) fn jpeg(exif: &[u8]) -> Vec<u8> { [&[0xFF, 0xD8, 0xFF, 0xE1][..], &((exif.len() + 8) as u16).to_be_bytes(), b"Exif\0\0", exif, &[0xFF, 0xD9]].concat() }
    const PAGE: &[u8] = &[0xFF, 0xD8, 0xFF, 0xE0, 0, 4, 1, 1, 0xFF, 0xD9];

    #[test]
    fn the_small_copy_of_a_photo_that_was_held_on_its_side_stands_up() {
        let (w, h) = (80usize, 40usize); // red on the left and blue on the right, blue first in the bytes
        let px: Vec<u8> = (0..w * h).flat_map(|i| if i % w < w / 2 { [0, 0, 255] } else { [255, 0, 0] }).collect();
        let j = crate::review::with_com(|| crate::pc::bin::jpeg(&px, w, h)).unwrap();
        let exif = phone_exif(); // held with the left side up
        let f = std::env::temp_dir().join(format!("life-os-turned-{}.jpg", std::process::id()));
        std::fs::write(&f, [&j[..2], &[0xFF, 0xE1], &((exif.len() + 8) as u16).to_be_bytes(), b"Exif\0\0", &exif, &j[2..]].concat()).unwrap();
        std::fs::write(&f, crate::review::small(&f, 640).unwrap()).unwrap();
        let (b, w, h) = crate::review::with_com(|| crate::review::colours(&f, 640)).unwrap();
        let _ = std::fs::remove_file(&f);
        assert_eq!((w, h), (40, 80));
        let at = |x: usize, y: usize| { let p = &b[(y * w + x) * 3..][..3]; (p[2] > 150 && p[0] < 100, p[0] > 150 && p[2] < 100) };
        assert_eq!((at(20, 10), at(20, 70)), ((true, false), (false, true)));
    }

    #[test]
    fn date_and_place_stay_and_the_turn_and_the_preview_go() {
        let (out, ext) = with_facts(PAGE, facts(&jpeg(&phone_exif()))).unwrap();
        assert_eq!(ext, "jpg");
        assert!(out.starts_with(&[0xFF, 0xD8, 0xFF, 0xE1]) && out.ends_with(&PAGE[2..]));
        let has = |w: &[u8]| out.windows(w.len()).any(|x| x == w);
        assert!(has(b"2024:03:09 14:05:06\0") && has(b"Phone 12\0") && !has(b"SMALL PREVIEW") && !has(&[7; 900]));
        // read again, as another program would
        let f = facts(&out).unwrap();
        let t = Tiff { b: &f, little: false };
        let top = t.list(t.u32(4).unwrap() as usize, |_| true);
        assert_eq!(top.iter().map(|x| x.id).collect::<Vec<_>>(), [0x0110, 0x8769, 0x8825]);
        let gps = t.list(u32::from_be_bytes(top[2].val[..].try_into().unwrap()) as usize, |_| true);
        assert_eq!((gps.len(), gps[0].val.as_slice(), gps[1].val[3], gps[1].val[11]), (2, &b"N\0"[..], 51, 30));
    }

    #[test]
    fn a_picture_says_how_the_camera_was_held() {
        assert_eq!(turned(&jpeg(&phone_exif())), 6);
        let shot = taken(&jpeg(&phone_exif()));
        assert!(shot.at == 1_709_993_106_000 && !shot.fine && shot.place, "{shot:?}");
        assert_eq!(taken(PAGE), Shot { at: 0, fine: false, place: false });
        let good = phone_exif();
        for cut in 0..good.len() { assert!((1..=8).contains(&turned(&jpeg(&good[..cut])))); }
        let as_said = |n: u16| { let t = Tiff { b: &[], little: false }; let mut b = b"MM\0*\0\0\0\0".to_vec(); let top = t.write(&mut b, vec![Tag { id: 0x0112, kind: 3, n: 1, val: n.to_be_bytes().to_vec() }]); b[4..8].copy_from_slice(&top.to_be_bytes()); turned(&jpeg(&b)) };
        assert_eq!((as_said(8), as_said(1), as_said(0), as_said(99), turned(PAGE), turned(b"no picture")), (8, 1, 1, 1, 1, 1));
    }

    #[test]
    fn broken_facts_are_left_out_and_a_png_takes_them_too() {
        let good = phone_exif();
        for cut in 0..good.len() { let _ = facts(&jpeg(&good[..cut])); } // never outside the bytes
        assert!(facts(b"no facts at all").is_none() && facts(&jpeg(b"MM\0*\0\0\0\x08\0\0")).is_none());
        let mut round = good.clone();
        round[4..8].copy_from_slice(&u32::MAX.to_be_bytes());
        assert!(facts(&jpeg(&round)).is_none());
        let png = [b"\x89PNG\r\n\x1a\n", &[0u8; 25][..], b"rest"].concat();
        let (out, ext) = with_facts(&png, facts(&jpeg(&good))).unwrap();
        assert_eq!((ext, &out[37..41]), ("png", &b"eXIf"[..]));
        assert!(out.ends_with(b"rest") && facts(&out).is_some());
        assert_eq!(crc(b"123456789"), 0xCBF4_3926);
        assert!(with_facts(b"<svg>", None).is_err());
    }

    #[test]
    fn the_copy_stands_beside_the_original_with_its_time() {
        let d = std::env::temp_dir().join(format!("life-os-cut-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("tmp")).unwrap();
        let (a, was) = (d.join("IMG_1.heic"), jpeg(&phone_exif()));
        fs::write(&a, &was).unwrap();
        fs::write(d.join("IMG_1.heic.json"), "{}").unwrap();
        fs::write(d.join("IMG_1.aae"), "x").unwrap();
        let then = SystemTime::UNIX_EPOCH + Duration::from_secs(1_600_000_000);
        fs::File::options().write(true).open(&a).unwrap().set_modified(then).unwrap();
        let one = save_beside(&a, PAGE, &d.join("tmp")).unwrap();
        assert_eq!(one, d.join("IMG_1 (edited).jpg"));
        assert_eq!((fs::read(&a).unwrap(), fs::metadata(&one).unwrap().modified().unwrap()), (was, then));
        assert!(d.join("IMG_1 (edited).jpg.json").is_file() && !d.join("IMG_1 (edited).aae").exists());
        // once more, and an edit of the edit: nothing is ever replaced
        assert_eq!(save_beside(&a, PAGE, &d.join("tmp")).unwrap(), d.join("IMG_1 (edited) (2).jpg"));
        assert_eq!(save_beside(&one, PAGE, &d.join("tmp")).unwrap(), d.join("IMG_1 (edited) (3).jpg"));
        assert!(save_beside(&a, b"<svg>", &d.join("tmp")).is_err());
        assert_eq!(fs::read_dir(d.join("tmp")).unwrap().count(), 0);
        let _ = fs::remove_dir_all(&d);
    }
    #[test]
    fn a_save_over_the_photo_keeps_the_one_before_it() {
        let od = std::env::temp_dir().join(format!("life-os-over-{}", std::process::id()));
        let _ = fs::remove_dir_all(&od);
        let (dir, tmp) = (od.join("Photos"), od.join("tmp"));
        fs::create_dir_all(&dir).unwrap();
        let (a, h, was) = (dir.join("IMG_1.JPEG"), dir.join("IMG_2.heic"), jpeg(&phone_exif()));
        for f in [&a, &h] { fs::write(f, &was).unwrap(); }
        let then = SystemTime::UNIX_EPOCH + Duration::from_secs(1_600_000_000);
        fs::File::options().write(true).open(&a).unwrap().set_modified(then).unwrap();
        // the same name and day, and the old one whole in the bin
        let (to, kept) = save_over(&od, &a, PAGE, &tmp, "2026-12-27", "10:00").unwrap();
        assert_eq!((&to, fs::metadata(&to).unwrap().modified().unwrap()), (&a, then));
        assert!(fs::read(&a).unwrap() != was && facts(&fs::read(&a).unwrap()).is_some());
        assert_eq!(fs::read(od.join("_trash").join(&kept)).unwrap(), was);
        // Undo
        assert_eq!(save_back(&od, &a, &kept, "2026-12-27", "10:01").unwrap(), a);
        assert_eq!(fs::read(&a).unwrap(), was);
        // once more: it is not in the bin, so the photo stays as it is
        assert!(save_back(&od, &a, &kept, "2026-12-27", "10:02").is_err());
        assert_eq!(fs::read(&a).unwrap(), was);
        // a HEIC becomes a JPEG, and never takes the place of another file
        fs::write(dir.join("IMG_2.jpg"), "another").unwrap();
        let (to, kept) = save_over(&od, &h, PAGE, &tmp, "2026-12-27", "10:03").unwrap();
        assert_eq!((to.clone(), h.exists(), fs::read(dir.join("IMG_2.jpg")).unwrap()), (dir.join("IMG_2 (2).jpg"), false, b"another".to_vec()));
        assert_eq!(save_back(&od, &to, &kept, "2026-12-27", "10:04").unwrap(), h);
        assert!(!to.exists());
        // no picture: nothing moves
        assert!(save_over(&od, &a, b"<svg>", &tmp, "2026-12-27", "10:05").is_err());
        assert_eq!((fs::read(&a).unwrap(), fs::read_dir(&tmp).unwrap().count()), (was, 0));
        let _ = fs::remove_dir_all(&od);
    }
}

/// For fuzz.rs: a photo as a phone writes it, and what reads one.
#[cfg(test)]
pub(crate) fn photo_made() -> Vec<u8> { tests::jpeg(&tests::phone_exif()) }
#[cfg(test)]
pub(crate) fn shake_bytes(g: &mut crate::fuzz::Gen, b: &[u8]) {
    g.run("photo facts", || { turned(b); drop(dates(b)); drop(taken(b)); });
    g.run("photo with_facts", || drop(with_facts(&photo_made(), facts(b))));
    g.run("photo with_facts of it", || drop(with_facts(b, facts(&photo_made()))));
}
