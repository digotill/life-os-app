//! Photos, clips and screenshots sent from a paired phone, in pieces. Each file waits in
//! `%LOCALAPPDATA%\LifeOSDesktop\link\upload` until it is whole, then lands in the folder its page reads.
//! Nothing that is there is ever replaced. Photos go to `Photos\YYYY\YYYY-MM` by the day they were taken.

use crate::library::{claim, free_name, same_file, IMAGE, VIDEO};
use crate::pill::{self, Kind, Note, Open};
use chrono::{Datelike, NaiveDateTime};
use serde_json::{json, Value};
use std::{collections::{HashMap, VecDeque}, fs, io::{ErrorKind, Seek, SeekFrom, Write}, os::windows::ffi::OsStrExt, path::{Path, PathBuf}, sync::Mutex, time::{Duration, Instant}};

pub const PIECE: usize = 4 << 20;
const FILE_MAX: u64 = 4 << 30;
const OPEN: usize = 8;
/// Never fills the laptop: this much stays free.
pub(crate) const SPARE: u64 = 5 << 30;
const STALE: Duration = Duration::from_secs(60 * 60);
/// A file that got no piece for so long broke off: it keeps its place for `STALE`, but gives it up when a new one needs it.
const QUIET: Duration = Duration::from_secs(120);
/// So many answers to a finished file are remembered, for a phone that did not hear them.
const HEARD: usize = 64;

type R<T> = Result<T, String>;

struct Up { phone: String, name: String, kind: String, game: String, modified: i64, size: u64, got: u64, touched: Instant }

pub struct Uploads {
    tmp: PathBuf, live: Mutex<HashMap<String, Up>>, came: Mutex<Came>,
    /// The upload, its phone and the answer it got, the newest last. It is held while a file is put away, so a phone that asks
    /// again waits for that answer.
    ended: Mutex<VecDeque<(String, String, R<Value>)>>,
}

/// The pill waits this long after the last piece, so files sent together are one note.
const QUIET_MS: u64 = 10_000;

/// The files that arrived and were not told yet, and when the pill tells them.
#[derive(Default)]
struct Came { photos: u32, clips: u32, shots: u32, tell: u64 }

impl Came {
    /// A file arrived, or with None a piece of the next one. Gives the note that takes the place of the planned one.
    fn more(&mut self, kind: Option<&str>, now: u64) -> Option<Note> {
        if now >= self.tell { *self = Came::default(); }
        match kind { Some("photos") => self.photos += 1, Some("clips") => self.clips += 1, Some(_) => self.shots += 1, None => {} }
        let all = self.photos + self.clips + self.shots;
        if all == 0 { return None; }
        self.tell = now + QUIET_MS;
        let (word, page) = match all {
            n if n == self.photos => ("photo", "/photos"),
            n if n == self.clips => ("clip", "/photos/clips"),
            n if n == self.shots => ("screenshot", "/photos/screenshots"),
            _ => ("file", "/photos"),
        };
        let title = format!("{all} {word}{} from your phone", if all == 1 { "" } else { "s" });
        Some(Note { open: Open::Page(page.into()), at: Some(self.tell), ..Note::new(Kind::Phone, "phone", title) })
    }
}

fn types(kind: &str) -> R<&'static [&'static str]> {
    match kind { "photos" => Ok(crate::photos::KINDS), "clips" => Ok(VIDEO), "shots" => Ok(IMAGE), _ => Err("Add films and shows on the laptop.".into()) }
}

/// A name Windows takes, from whatever the phone calls the file. The extension must fit the kind.
pub(crate) fn name_of(typed: &str, kind: &str) -> R<String> {
    let base = typed.rsplit(['/', '\\']).next().unwrap_or("");
    let (stem, ext) = base.rsplit_once('.').ok_or("That file has no type.")?;
    let ext = ext.to_ascii_lowercase();
    if !types(kind)?.contains(&ext.as_str()) { return Err(format!("A .{} file cannot be added here.", ext.chars().take(8).collect::<String>())); }
    let safe: String = stem.chars().map(|c| if "<>:\"/\\|?*".contains(c) || c.is_control() { '_' } else { c }).take(100).collect();
    let stem = crate::photos::clean_name(safe.trim_matches(['.', ' ']), &ext).unwrap_or_else(|_| "photo".into());
    Ok(format!("{stem}.{ext}"))
}

/// Is it a picture or a film by its first bytes? A text file named x.mp4 could send ffmpeg to another file.
pub(crate) fn is_media(head: &[u8]) -> bool {
    let at = |i: usize, b: &[u8]| head.get(i..i + b.len()) == Some(b);
    at(0, b"\xFF\xD8\xFF") || at(0, b"\x89PNG") || at(0, b"GIF8") || at(0, b"BM") || at(0, b"\x1A\x45\xDF\xA3") || at(0, b"OggS")
        || (at(0, b"RIFF") && (at(8, b"WEBP") || at(8, b"AVI ")))
        || [&b"ftyp"[..], b"moov", b"mdat", b"wide", b"free", b"skip"].iter().any(|k| at(4, k))
}

/// Bytes free for this user on the disk that holds `dir`.
pub(crate) fn free_space(dir: &Path) -> Option<u64> {
    let wide: Vec<u16> = dir.as_os_str().encode_wide().chain([0]).collect();
    let mut free = 0u64;
    let ok = unsafe { windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(wide.as_ptr(), &mut free, std::ptr::null_mut(), std::ptr::null_mut()) };
    (ok != 0).then_some(free)
}

/// The folder a finished file goes to, by the time it was taken.
fn folder(up: &Up, at: NaiveDateTime) -> R<PathBuf> {
    if up.kind != "photos" {
        let game = crate::plan::file_stem(&up.game);
        let base = crate::captures::new_files(&up.kind)?;
        return Ok(if game.is_empty() { base } else { base.join(game) });
    }
    Ok(crate::photos::photos_dir().join(format!("{:04}", at.year())).join(format!("{:04}-{:02}", at.year(), at.month())))
}

/// Puts `from` into `dir` as `name`, or as `name (2)` and so on, with the time it was taken. False when this very file is there already.
fn place(from: &Path, dir: &Path, name: &str, at: NaiveDateTime) -> R<bool> {
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    if same_file(from, &dir.join(name)) { return Ok(false); }
    // Beside the target under a temp name first, so a half-copied file never shows on the page.
    let part = dir.join(format!("{}.part", from.file_name().unwrap_or_default().to_string_lossy()));
    // On the disk before the phone hears that it arrived: he may delete it there.
    let moved = fs::rename(from, &part).or_else(|_| fs::copy(from, &part).map(|_| ())).and_then(|_| {
        let f = fs::OpenOptions::new().write(true).open(&part)?;
        let _ = crate::photoadd::date_it(&f, at); // the walls sort by it. No reason to refuse the file
        f.sync_all()
    });
    if let Err(e) = moved { let _ = fs::remove_file(&part); return Err(format!("Could not copy it: {e}")); }
    for _ in 0..50 {
        if claim(&part, &free_name(dir, name)).is_ok() { return Ok(true); }
    }
    let _ = fs::remove_file(&part);
    Err("Could not save the file.".into())
}

impl Uploads {
    /// `tmp` holds only files on their way; what a stopped run left there goes.
    pub fn new(tmp: PathBuf) -> Self {
        for e in fs::read_dir(&tmp).into_iter().flatten().flatten() { let _ = fs::remove_file(e.path()); }
        Self { tmp, live: Default::default(), came: Default::default(), ended: Default::default() }
    }

    fn tell(&self, kind: Option<&str>) {
        if let Some(n) = self.came.lock().unwrap_or_else(|e| e.into_inner()).more(kind, pill::unix_ms()) { pill::note(n); }
    }

    fn file(&self, id: &str) -> PathBuf { self.tmp.join(format!("{id}.upload")) }

    pub fn start(&self, phone: &str, a: &Value) -> R<Value> {
        let text = |k: &str| a.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        let kind = text("kind");
        let name = name_of(&text("name"), &kind)?;
        let size = a.get("size").and_then(Value::as_u64).filter(|n| (1..=FILE_MAX).contains(n)).ok_or("That file is empty or over 4 GB.")?;
        let modified = a.get("modified").and_then(Value::as_i64).unwrap_or(0);
        let id = super::store::hex(&super::store::random::<8>()?);
        let mut live = self.live.lock().unwrap_or_else(|e| e.into_inner());
        live.retain(|id, u| { let keep = u.touched.elapsed() < STALE; if !keep { let _ = fs::remove_file(self.file(id)); } keep });
        fs::create_dir_all(&self.tmp).map_err(|e| e.to_string())?;
        let room = |live: &HashMap<String, Up>| -> R<()> {
            if live.len() >= OPEN { return Err("Too many files at once. Try again in a moment.".into()); }
            let coming: u64 = live.values().map(|u| u.size - u.got).sum();
            if free_space(&self.tmp).is_none_or(|free| free < size + coming + SPARE) { return Err("The laptop's disk is nearly full.".into()); }
            Ok(())
        };
        while let Err(e) = room(&live) {
            let quiet = live.iter().filter(|(_, u)| u.touched.elapsed() >= QUIET).min_by_key(|(_, u)| u.touched).map(|(id, _)| id.clone()).ok_or(e)?;
            live.remove(&quiet);
            let _ = fs::remove_file(self.file(&quiet));
        }
        fs::File::create(self.file(&id)).map_err(|e| e.to_string())?;
        live.insert(id.clone(), Up { phone: phone.into(), name, kind, game: text("game"), modified, size, got: 0, touched: Instant::now() });
        Ok(json!({ "id": id, "piece": PIECE }))
    }

    pub fn piece(&self, phone: &str, id: &str, offset: u64, bytes: &[u8]) -> R<Value> {
        let mut live = self.live.lock().unwrap_or_else(|e| e.into_inner());
        let up = live.get_mut(id).filter(|u| u.phone == phone).ok_or("That upload is gone. Add the file again.")?;
        // A piece sent twice is answered with what is there, so the phone goes on from the right place.
        if offset != up.got { return Ok(json!({ "got": up.got })); }
        if bytes.len() > PIECE || up.got + bytes.len() as u64 > up.size { return Err("The file is larger than it said.".into()); }
        // At its place, not at the end: a piece that broke off halfway (a full disk) is written over when it comes again.
        fs::OpenOptions::new().write(true).open(self.file(id)).and_then(|mut f| { f.seek(SeekFrom::Start(offset))?; f.write_all(bytes) }).map_err(|e| e.to_string())?;
        (up.got, up.touched) = (up.got + bytes.len() as u64, Instant::now());
        self.tell(None);
        Ok(json!({ "got": up.got }))
    }

    /// The same answer the window's Add files gives. Asked twice, it is the same one: the network can break just before the phone hears it.
    pub fn finish(&self, phone: &str, id: &str) -> R<Value> { self.finish_in(phone, id, &folder) }
    fn finish_in(&self, phone: &str, id: &str, folder: &dyn Fn(&Up, NaiveDateTime) -> R<PathBuf>) -> R<Value> {
        let mut ended = self.ended.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((_, _, said)) = ended.iter().find(|(i, p, _)| i == id && p == phone) { return said.clone(); }
        let up = {
            let mut live = self.live.lock().unwrap_or_else(|e| e.into_inner());
            if !live.get(id).is_some_and(|u| u.phone == phone && u.got == u.size) { return Err("The file did not arrive whole. Add it again.".into()); }
            live.remove(id).ok_or("That upload is gone.")?
        };
        let file = self.file(id);
        let when = crate::photoadd::sent(&file, &up.name, up.modified).map_err(|e| if e.kind() == ErrorKind::InvalidData { "That is not a picture or a film.".into() } else { e.to_string() });
        let done = when.and_then(|at| { let dir = folder(&up, at)?; Ok((place(&file, &dir, &up.name, at)?, dir)) });
        let _ = fs::remove_file(&file);
        let said = done.map(|(new, dir)| {
            if new { self.tell(Some(&up.kind)); }
            json!({ "copied": u32::from(new), "skipped": u32::from(!new), "into": dir.to_string_lossy() })
        });
        if ended.len() >= HEARD { ended.pop_front(); }
        ended.push_back((id.into(), phone.into(), said.clone()));
        said
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp() -> PathBuf {
        let d = std::env::temp_dir().join(format!("life-os-up-{}-{}", std::process::id(), super::super::store::hex(&super::super::store::random::<4>().unwrap())));
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn a_name_from_the_phone_cannot_leave_its_folder() {
        assert_eq!(name_of("IMG_0007.HEIC", "photos").unwrap(), "IMG_0007.heic");
        assert_eq!(name_of(r"..\..\evil.jpg", "photos").unwrap(), "evil.jpg");
        assert_eq!(name_of("/etc/a:b.png", "shots").unwrap(), "a_b.png");
        assert_eq!(name_of("...jpg", "photos").unwrap(), "photo.jpg");
        assert_eq!(name_of("CON.jpg", "photos").unwrap(), "photo.jpg");
        for bad in ["run.exe", "page.html", "x.svg", "noext", "a.jpg.lnk", "desktop.ini"] { assert!(name_of(bad, "photos").is_err(), "{bad}"); }
        assert!(name_of("a.mp4", "movies").is_err() && name_of("a.jpg", "clips").is_err());
    }

    #[test]
    fn a_text_file_with_a_film_name_is_not_taken() {
        let up = Uploads::new(tmp());
        for text in ["#EXTM3U\n#EXTINF:2,\nC:/x/secret.ts\n", "ffconcat version 1.0\nfile secret.ts\n", "<?xml version=\"1.0\"?><MPD profiles=\"dash:profile\">", "", "RIFF1234WAVE"] {
            let id = up.start("p", &json!({ "name": "x.mp4", "size": text.len().max(1), "kind": "photos" })).unwrap()["id"].as_str().unwrap().to_string();
            up.piece("p", &id, 0, if text.is_empty() { b"x" } else { text.as_bytes() }).unwrap();
            assert_eq!(up.finish("p", &id).unwrap_err(), "That is not a picture or a film.", "{text}");
            assert!(!up.file(&id).exists());
        }
        for ok in [&b"\xFF\xD8\xFF\xE1"[..], b"\0\0\0\x18ftypheic", b"\0\0\0\x18ftypmp42", b"RIFF1234WEBP", b"\x89PNG\r\n"] { assert!(is_media(ok)); }
    }

    #[test]
    fn files_sent_together_are_one_note() {
        let mut c = Came::default();
        let said = |n: Option<Note>| n.map(|n| (n.title, n.at, n.open));
        let page = |p: &str| Open::Page(p.into());
        let t = 1_000_000;
        assert_eq!(said(c.more(None, t)), None, "nothing arrived yet");
        assert_eq!(said(c.more(Some("photos"), t)), Some(("1 photo from your phone".into(), Some(t + QUIET_MS), page("/photos"))));
        // A long film is still on its way: the note waits for it.
        assert_eq!(said(c.more(None, t + 9000)), Some(("1 photo from your phone".into(), Some(t + 9000 + QUIET_MS), page("/photos"))));
        assert_eq!(c.more(Some("photos"), t + 18_000).unwrap().title, "2 photos from your phone");
        assert_eq!(c.more(Some("clips"), t + 19_000).unwrap().title, "3 files from your phone");
        // Told by now: the count starts again.
        assert_eq!(said(c.more(None, t + 40_000)), None);
        assert_eq!(said(c.more(Some("shots"), t + 41_000)), Some(("1 screenshot from your phone".into(), Some(t + 41_000 + QUIET_MS), page("/photos/screenshots"))));
    }

    #[test]
    fn a_full_disk_is_seen() {
        assert!(free_space(&std::env::temp_dir()).unwrap() > 0);
        assert_eq!(free_space(Path::new(r"Q:\not\there")), None);
    }

    /// Sends a whole file from the phone "p", into the folder `out` by its month. Gives its upload and the answer.
    fn send(up: &Uploads, out: &Path, name: &str, kind: &str, modified: i64, bytes: &[u8]) -> (String, R<Value>) {
        let id = up.start("p", &json!({ "name": name, "size": bytes.len(), "kind": kind, "modified": modified })).unwrap()["id"].as_str().unwrap().to_string();
        up.piece("p", &id, 0, bytes).unwrap();
        let said = up.finish_in("p", &id, &|_, at| Ok(out.join(format!("{:04}-{:02}", at.year(), at.month()))));
        (id, said)
    }

    #[test]
    fn a_photo_keeps_the_day_it_was_taken() {
        let (up, out) = (Uploads::new(tmp()), tmp());
        let day = |p: &str| chrono::DateTime::<chrono::Local>::from(fs::metadata(out.join(p)).unwrap().modified().unwrap()).format("%Y-%m-%d %H:%M").to_string();
        let ms = |s: &str| chrono::TimeZone::from_local_datetime(&chrono::Local, &NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M").unwrap()).unwrap().timestamp_millis();
        // Its own date comes first, then the one in its name, then the one of the phone. A clip and a screenshot follow the same rule.
        let own = b"\xFF\xD8\xFF\xE1\0\0Exif\0\0II*\0\x08\0\0\0\x01\0\x69\x87\x04\0\x01\0\0\0\x1a\0\0\0\0\0\0\0\x01\0\x03\x90\x02\0\x14\0\0\0\x2c\0\0\0\0\0\0\02024:03:05 14:07:09\0";
        for (name, kind, bytes, want) in [("a.jpg", "photos", &own[..], "2024-03-05 14:07"), ("IMG_20240306_101112.jpg", "photos", b"\xFF\xD8\xFFb", "2024-03-06 10:11"), ("c.jpg", "photos", b"\xFF\xD8\xFFc", "2023-05-04 09:30"),
            ("d.png", "shots", b"\x89PNG", "2023-05-04 09:30"), ("e.mp4", "clips", b"\0\0\0\x18ftypmp42", "2023-05-04 09:30")] {
            assert_eq!(send(&up, &out, name, kind, ms("2023-05-04 09:30"), bytes).1.unwrap()["copied"], 1, "{name}");
            assert_eq!(day(&format!("{}/{name}", &want[..7])), want, "{name}");
        }
    }

    #[test]
    fn a_file_that_arrived_is_said_so_twice() {
        let (up, out) = (Uploads::new(tmp()), tmp());
        let (id, first) = send(&up, &out, "a.jpg", "photos", 0, b"\xFF\xD8\xFFa");
        assert_eq!(first.as_ref().unwrap()["copied"], 1);
        // The answer never reached the phone, so it asks again. Another phone gets nothing of it.
        assert_eq!(up.finish("p", &id), first);
        assert!(up.finish("q", &id).is_err());
        let (id, no) = send(&up, &out, "b.jpg", "photos", 0, b"text");
        assert_eq!((up.finish("p", &id), no.is_err()), (no, true), "a refusal too");
        for n in 0..HEARD { let _ = send(&up, &out, "c.jpg", "photos", 0, format!("{n}").as_bytes()); }
        assert_eq!(up.ended.lock().unwrap().len(), HEARD);
    }

    #[test]
    fn a_file_that_broke_off_gives_its_place_to_the_next_one() {
        let up = Uploads::new(tmp());
        let start = |phone: &str| up.start(phone, &json!({ "name": "a.jpg", "size": 6, "kind": "photos" })).map(|v| v["id"].as_str().unwrap().to_string());
        let all: Vec<String> = (0..OPEN).map(|_| start("p").unwrap()).collect();
        assert_eq!(start("p").unwrap_err(), "Too many files at once. Try again in a moment.", "all of them are on their way");
        let rest = |id: &str, secs: u64| up.live.lock().unwrap().get_mut(id).unwrap().touched = Instant::now().checked_sub(Duration::from_secs(secs)).unwrap();
        rest(&all[2], QUIET.as_secs() + 1);
        rest(&all[5], QUIET.as_secs() + 9);
        rest(&all[6], QUIET.as_secs() - 9);
        // The quietest goes first, and only as many as it takes. Another phone waits no longer than this one.
        let new = start("p").unwrap();
        assert!(up.piece("p", &all[5], 0, b"abc").is_err() && !up.file(&all[5]).exists() && up.file(&all[2]).exists());
        start("q").unwrap();
        assert!(!up.file(&all[2]).exists() && start("p").is_err(), "one that got a piece a moment ago keeps its place");
        assert_eq!((up.piece("p", &all[6], 0, b"abc").unwrap()["got"].as_u64(), up.piece("p", &new, 0, b"abc").unwrap()["got"].as_u64()), (Some(3), Some(3)));
    }

    #[test]
    fn nothing_is_ever_replaced() {
        let (d, out) = (tmp(), tmp().join("2026-07"));
        let put = |name: &str, text: &str| { let f = d.join("x.upload"); fs::write(&f, text).unwrap(); place(&f, &out, name, chrono::Local::now().naive_local()).unwrap() };
        assert!(put("a.jpg", "one"));
        assert!(!put("a.jpg", "one"), "there already");
        assert!(put("a.jpg", "two"), "as long as the first one, but another photo");
        assert_eq!(fs::read_to_string(out.join("a.jpg")).unwrap(), "one");
        assert_eq!(fs::read_to_string(out.join("a (2).jpg")).unwrap(), "two");
        fs::write(d.join("y"), "new").unwrap();
        assert!(claim(&d.join("y"), &out.join("a.jpg")).is_err(), "Windows refuses to replace");
        assert_eq!(fs::read_to_string(out.join("a.jpg")).unwrap(), "one");
        assert!(!fs::read_dir(&out).unwrap().flatten().any(|e| e.file_name().to_string_lossy().ends_with(".part")));
    }

    #[test]
    fn pieces_arrive_in_order_and_only_from_their_phone() {
        let up = Uploads::new(tmp());
        let id = up.start("p1", &json!({ "name": "a.jpg", "size": 6, "kind": "photos" })).unwrap()["id"].as_str().unwrap().to_string();
        assert_eq!(up.piece("p1", &id, 0, b"abc").unwrap()["got"], 3);
        assert_eq!(up.piece("p1", &id, 0, b"abc").unwrap()["got"], 3, "sent twice");
        assert!(up.piece("p2", &id, 3, b"def").is_err());
        assert!(up.finish("p1", &id).is_err(), "not whole");
        assert!(up.piece("p1", &id, 3, b"defg").is_err(), "more than it said");
        assert!(up.start("p1", &json!({ "name": "a.jpg", "size": FILE_MAX + 1, "kind": "photos" })).is_err());
        // The disk was full in the middle of a piece: half of it stands in the file, and the phone sends the piece again.
        fs::write(up.file(&id), b"abcd").unwrap();
        assert_eq!(up.piece("p1", &id, 3, b"def").unwrap()["got"], 6);
        assert_eq!(fs::read(up.file(&id)).unwrap(), b"abcdef");
    }
}
