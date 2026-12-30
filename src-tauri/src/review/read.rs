//! Getting a Google Takeout ready: the zips in Downloads are read one after another, and what is new goes into the waiting folder on this
//! computer, with its day. First the lists of all zips are read, and all the small files with facts, because a zip can hold the picture
//! while another one holds its facts or its film. Then file after file, a piece at a time: a zip is never in memory as a whole, and never
//! changed. A name in a zip is only a name here: its folder says nothing about where the file goes, so no path leads out of the folder.
//!
//! Three questions stop a double, the cheap one first:
//! 1. The same size and the same bytes as one of the library or one that came before. It is not even unpacked.
//! 2. The same second and the same fingerprint. Then it is sure when the names are alike, or when a messenger saved one of the two. Two of
//!    one second with other names may be two photos: that is said, and he decides.
//! 3. Only the same fingerprint: not sure.

use super::book::{rel_of, Book, Line, Part, Thing, Twin, PARTS};
use super::google::{edited, parts, place, series, Facts};
use super::prints::{self, Look, Prints, NEAR};
use super::{film, Dirs, UNDATED};
use crate::library::{claim, cloud_only, files, kids, mtime, rel, stem, text, thumb_key, Clip};
use crate::photoadd::{date_it, kind, likely, taken_or, takes, Taken, JFIF};
use chrono::{Datelike, Local, NaiveDateTime, TimeZone};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::{fs, io};
use zip::ZipArchive;

/// So much stays free on the disk.
pub const SPARE: u64 = 20 << 30;
/// So many are unpacked before they are looked at together, on more than one thread.
const AT_ONCE: usize = 16;

pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> { m.lock().unwrap_or_else(|e| e.into_inner()) }

/// How it ended. `Room`: so many bytes must be free that are not.
#[derive(Debug, PartialEq)]
pub enum End { Done, Stopped, Room(u64), Failed(String) }

/// How far it is: zip `zip` of `of`, and `done` of `all` photos and films. `all` is 0 while the lists are read.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Step { pub zip: usize, pub of: usize, pub done: usize, pub all: usize }

pub struct Zip { pub path: PathBuf, pub name: String, pub size: u64, pub key: String }

/// The zips of Google in `dir`, in the order of their numbers. An empty one is still being downloaded.
pub fn zips(dir: &Path) -> Vec<Zip> {
    kids(dir).into_iter().filter(|k| k.md.is_file() && k.md.len() > 0).filter_map(|k| {
        let name = k.path.file_name()?.to_string_lossy().into_owned();
        let low = name.to_lowercase();
        (low.starts_with("takeout-") && low.ends_with(".zip")).then(|| Zip { key: format!("{name}|{}|{}", k.md.len(), mtime(&k.md)), size: k.md.len(), path: k.path, name })
    }).collect()
}

/// One picture or film in a zip: the zip, its place in there, its Takeout with its folder, and its name.
/// `path`: it is a file of a folder and in no zip.
pub struct File { zip: usize, at: usize, folder: String, name: String, size: u64, crc: u32, day: Option<NaiveDateTime>, path: Option<PathBuf>, pub cloud: bool }
impl File {
    pub fn id(&self) -> String { thumb_key(&format!("{}/{}", self.folder, self.name), self.size, self.crc.into()) }
    fn part(&self) -> Part { Part { id: self.id(), sum: String::new(), size: self.size, crc: 0 } }
    /// A picture of the phone's screen, by its name or its folder.
    fn shot(&self) -> bool { !film(&self.name) && (self.name.to_lowercase().starts_with("screenshot") || self.folder.to_lowercase().contains("screenshot")) }
}
/// The photos and films of the Camera Roll with all its folders.
pub fn rolled(dir: &Path) -> Vec<File> {
    let mut all = vec![];
    files(dir, 6, |p| takes(p) || kind(p) == JFIF, &mut all);
    all.into_iter().filter(|k| k.md.len() > 0).enumerate().filter_map(|(at, k)| Some(File {
        zip: 0, at, folder: format!("camera roll/{}", rel(dir, k.path.parent()?)), name: k.path.file_name()?.to_string_lossy().into_owned(), size: k.md.len(), crc: 0,
        day: Some(date((mtime(&k.md) / 1000) as i64)), cloud: cloud_only(&k.md), path: Some(k.path),
    })).collect()
}
/// Name and size of all in the library, hidden ones too, and in the bin. The file times of the Camera Roll differ from those in Photos, so
/// they say nothing. A number that Windows or Life OS put behind a name does not count.
fn gone(d: &Dirs) -> HashSet<(String, u64)> {
    let mut all: HashSet<(String, u64)> = [d.home.photos.clone(), d.home.private()].iter().flat_map(|p| crate::photos::scan_library(p)).map(|c| (plain(&c.name), c.size)).collect();
    all.extend(binned(d));
    all
}
fn binned(d: &Dirs) -> HashSet<(String, u64)> {
    let mut bin = vec![];
    files(&d.trash, 12, |p| takes(p) || kind(p) == JFIF, &mut bin);
    bin.iter().map(|k| (plain(&stem(&k.path)), k.md.len())).collect()
}
/// Says in the book what of the Camera Roll lies in the bin, also while its photos do not come in by themselves: once the bin is
/// empty nobody knows any more that he deleted them.
pub fn remember(d: &Dirs, book: &Mutex<Book>) -> io::Result<()> {
    let bin = binned(d);
    if bin.is_empty() { return Ok(()); }
    let had: Vec<File> = { let b = lock(book); rolled(&d.roll).into_iter().filter(|f| bin.contains(&(plain(parts(&f.name).0), f.size)) && !b.is_done(&f.id())).collect() };
    if had.is_empty() { Ok(()) } else { lock(book).add(Line::With { parts: had.iter().map(File::part).collect() }) }
}

/// What has one name in one folder: a picture, or a live photo with its film.
struct Set { from: String, files: Vec<File> }
impl Set {
    /// The zip that it is read with: the one of its picture.
    fn zip(&self) -> usize { self.files.first().map_or(0, |f| f.zip) }
}

fn halted() -> io::Error { io::Error::from(io::ErrorKind::Interrupted) }
/// Whose fault it is. What Windows could not read this time, as on a disk that was pulled out, it can read another time, so that error stays
/// as it is. 23 and 1392: the file itself is damaged. All else is the fault of the zip, and that one stays so.
pub fn fault(e: io::Error) -> io::Error { if e.raw_os_error().is_some_and(|n| n != 23 && n != 1392) { e } else { io::Error::new(io::ErrorKind::InvalidData, e) } }
fn zip_fault(e: zip::result::ZipError) -> io::Error { match e { zip::result::ZipError::Io(e) => fault(e), e => fault(io::Error::other(e)) } }
fn date(secs: i64) -> NaiveDateTime { Local.timestamp_opt(secs, 0).earliest().unwrap_or_default().naive_local() }
fn seconds(at: NaiveDateTime) -> i64 { Local.from_local_datetime(&at).earliest().or_else(|| Local.from_local_datetime(&(at + chrono::Duration::hours(1))).earliest()).map_or(0, |t| t.timestamp()) }

const SMALL: usize = 8 << 10;
const LARGE: usize = 256 << 10;
/// Reads little after a jump and more and more while it reads on. A zip is read with a jump to each file in it, and `BufReader` throws
/// away what it has at each jump and reads all of its room again: 256 KB for a note of 1 KB.
pub struct Calm<R> { from: R, buf: Vec<u8>, start: u64, at: u64, step: usize, of: u64 }
impl<R: Read + Seek> Calm<R> {
    pub fn new(mut from: R) -> io::Result<Self> { let of = from.seek(SeekFrom::End(0))?; Ok(Calm { from, buf: vec![], start: 0, at: 0, step: SMALL, of }) }
}
impl<R: Read + Seek> Read for Calm<R> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        let end = self.start + self.buf.len() as u64;
        if !(self.start..end).contains(&self.at) {
            self.step = if self.at == end && end > 0 { (self.step * 2).min(LARGE) } else { SMALL };
            self.from.seek(SeekFrom::Start(self.at))?;
            self.start = self.at;
            // Nothing half read may stay if this fails.
            self.buf.clear();
            let mut b = vec![0; self.step.max(out.len().min(LARGE))];
            let n = self.from.read(&mut b)?;
            b.truncate(n);
            self.buf = b;
        }
        let have = self.buf.get((self.at - self.start) as usize..).unwrap_or_default();
        let n = have.len().min(out.len());
        out[..n].copy_from_slice(&have[..n]);
        self.at += n as u64;
        Ok(n)
    }
}
impl<R: Read + Seek> Seek for Calm<R> {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        let to = match to { SeekFrom::Start(n) => Some(n), SeekFrom::End(n) => self.of.checked_add_signed(n), SeekFrom::Current(n) => self.at.checked_add_signed(n) };
        self.at = to.ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?;
        Ok(self.at)
    }
}

/// The zips, of which a few stay open: a film can lie in another one than its picture, and to open one again reads its whole list again.
struct Zips { files: Vec<PathBuf>, open: Vec<(usize, ZipArchive<Calm<fs::File>>)> }

impl Zips {
    fn get(&mut self, n: usize) -> io::Result<&mut ZipArchive<Calm<fs::File>>> {
        if let Some(i) = self.open.iter().position(|x| x.0 == n) { let x = self.open.remove(i); self.open.push(x); }
        else {
            let z = ZipArchive::new(Calm::new(fs::File::open(&self.files[n])?)?).map_err(zip_fault)?;
            if self.open.len() > 7 { self.open.remove(0); }
            self.open.push((n, z));
        }
        self.open.last_mut().map(|x| &mut x.1).ok_or_else(|| io::Error::other("no zip"))
    }

    /// The pictures and films in one zip, how many others there are and of which kinds. Whatever does not come is counted there, except for
    /// the facts and Google's own page. The facts go into `facts`, and `of` is the Takeout that the zip belongs to.
    fn list(&mut self, n: usize, of: &str, facts: &mut Facts, go: &dyn Fn() -> bool) -> io::Result<(Vec<File>, usize, Vec<String>)> {
        let z = self.get(n)?;
        let (mut files, mut others, mut kinds) = (vec![], 0, vec![]);
        let mut other = |k: String| { let k = if k.is_empty() { "no ending".into() } else { k }; others += 1; if !kinds.contains(&k) { kinds.push(k); } };
        for at in 0..z.len() {
            let Ok(e) = z.by_index_data(at) else { other(String::new()); continue };
            let Ok(whole) = e.name().map(|n| n.replace('\\', "/")) else { other(String::new()); continue };
            if e.is_dir() || whole.ends_with('/') { continue; }
            let (size, crc) = (e.size(), e.crc32());
            let day = e.last_modified().and_then(|t| chrono::NaiveDate::from_ymd_opt(t.year().into(), t.month().into(), t.day().into())?.and_hms_opt(t.hour().into(), t.minute().into(), t.second().into()));
            let (folder, name) = whole.rsplit_once('/').unwrap_or(("", whole.as_str()));
            let (folder, name) = (format!("{of}/{folder}"), name.to_string());
            let p = Path::new(&name);
            if kind(p) == "json" {
                if !go() { return Err(halted()); }
                let mut b = vec![];
                if size < 256 << 10 && z.by_index(at).is_ok_and(|f| f.take(256 << 10).read_to_end(&mut b).is_ok()) { facts.add(&folder, &name, &b); }
            } else if takes(p) || kind(p) == JFIF { files.push(File { zip: n, at, folder, name, size, crc, day, path: None, cloud: false }); }
            else if !["html", "htm"].contains(&kind(p).as_str()) { other(kind(p)); }
        }
        Ok((files, others, kinds))
    }

    /// Reads one file a piece at a time and gives its content's number. An error that says `InvalidData` is the fault of the zip (`fault`).
    fn read(&mut self, f: &File, mut to: Option<&mut fs::File>, go: &dyn Fn() -> bool) -> io::Result<String> {
        let path = f.path.as_ref().unwrap_or(&self.files[f.zip]).clone();
        let own = |e: io::Error| if path.is_file() { fault(e) } else { io::Error::other("A file is not there any more") };
        let mut r: Box<dyn Read> = if f.path.is_some() { Box::new(fs::File::open(&path)?) } else { Box::new(self.get(f.zip)?.by_index(f.at).map_err(zip_fault)?) };
        let (mut b, mut all, mut sum) = (vec![0u8; 1 << 18], 0u64, Sha256::new());
        loop {
            if !go() { return Err(halted()); }
            let n = r.read(&mut b).map_err(own)?;
            if n == 0 { break; }
            all += n as u64;
            // The list of the zip says how long it is. One that goes on and on is no picture.
            if all > f.size { return Err(own(io::Error::other("longer than it says"))); }
            sum.update(&b[..n]);
            if let Some(w) = to.as_mut() { w.write_all(&b[..n])?; }
        }
        if all != f.size { return Err(own(io::Error::other("shorter than it says"))); }
        Ok(short(sum))
    }
}
fn short(sum: Sha256) -> String { sum.finalize()[..16].iter().map(|b| format!("{b:02x}")).collect() }
fn sum_of(p: &Path, go: &dyn Fn() -> bool) -> io::Result<String> {
    let (mut f, mut b, mut sum) = (fs::File::open(p)?, vec![0u8; 1 << 20], Sha256::new());
    loop { if !go() { return Err(halted()); } let n = f.read(&mut b)?; if n == 0 { return Ok(short(sum)); } sum.update(&b[..n]); }
}

// ---- The library ----

/// The library while something is compared with it.
struct Lib<'a> { d: &'a Dirs, list: Vec<Clip>, sizes: HashMap<u64, Vec<usize>>, secs: HashMap<i64, Vec<usize>>, keys: HashMap<String, usize>, sums: HashMap<usize, String>, prints: &'a Mutex<Prints> }

/// A picture that a messenger saved has a name of its own, and is a copy of something.
fn messenger(stem: &str) -> bool {
    let s = stem.to_lowercase();
    s.split_once("-wa").is_some_and(|x| x.1.starts_with(|c: char| c.is_ascii_digit())) || ["signal-", "received_", "fb_img", "photo_20"].iter().any(|w| s.starts_with(w)) || ["whatsapp", "telegram", "messenger"].iter().any(|w| s.contains(w))
}
/// `IMG_1` for `IMG_1 (2)`, in small letters: that number comes from Windows or from Life OS when the name was in use. One without a space
/// belongs to the name: a camera writes `(0)` and `(1)` for two shots of one second, and Google for two pictures with one name.
fn plain(stem: &str) -> String { let s = stem.to_lowercase(); s.strip_suffix(')').and_then(|x| x.rsplit_once(" (")).filter(|x| !x.0.is_empty() && x.1.bytes().all(|b| b.is_ascii_digit())).map_or(s.clone(), |x| x.0.to_string()) }
/// Two files of one second that look the same are the same picture: their names are alike. A changed copy is none, nor a GIF that Google
/// made of a few shots.
fn alike(a: &str, b: &str) -> bool { own(a, b) && plain(parts(a).0) == plain(parts(b).0) }
/// Or a messenger saved one of the two. Two of a messenger have only a day, so all of that day would be of one second.
fn passed_on(a: &str, b: &str) -> bool { own(a, b) && messenger(parts(a).0) != messenger(parts(b).0) }
fn own(a: &str, b: &str) -> bool { let gif = |n: &str| kind(Path::new(n)) == "gif"; gif(a) == gif(b) && [a, b].iter().all(|n| edited(parts(n).0).is_none()) }
/// Without the pixels of the old one, as it lies only in the cloud or is a film, the bytes say whether the new one is larger.
fn more(new: Option<Look>, size: u64, old: Option<u64>, old_size: u64) -> bool { match new.zip(old) { Some((l, old)) => l.pixels() * 2 >= old * 3, None => size * 10 >= old_size * 11 } }

impl<'a> Lib<'a> {
    fn read(d: &'a Dirs, prints: &'a Mutex<Prints>) -> Self {
        let list = crate::photos::scan_library(&d.home.photos);
        let (mut sizes, mut secs, mut keys): (HashMap<u64, Vec<usize>>, HashMap<i64, Vec<usize>>, _) = (HashMap::new(), HashMap::new(), HashMap::new());
        for (i, c) in list.iter().enumerate() { sizes.entry(c.size).or_default().push(i); secs.entry((c.mtime / 1000) as i64).or_default().push(i); keys.insert(c.key.clone(), i); }
        Self { d, list, sizes, secs, keys, sums: HashMap::new(), prints }
    }
    fn rel(&self, i: usize) -> String { rel_of(&self.d.home.photos, &self.list[i].path) }
    /// One with the same bytes. One that lies only in the cloud is not opened.
    fn same(&mut self, size: u64, sum: &str, go: &dyn Fn() -> bool) -> io::Result<Option<String>> {
        for i in self.sizes.get(&size).cloned().unwrap_or_default() {
            let p = Path::new(&self.list[i].path);
            if !fs::metadata(p).is_ok_and(|m| !cloud_only(&m)) { continue; }
            if !self.sums.contains_key(&i) { match sum_of(p, go) { Ok(s) => { self.sums.insert(i, s); } Err(e) if e.kind() == io::ErrorKind::Interrupted => return Err(e), Err(_) => continue } }
            if self.sums[&i] == sum { return Ok(Some(self.rel(i))); }
        }
        Ok(None)
    }
    fn look(&self, i: usize) -> Option<Look> {
        let c = &self.list[i];
        if let Some(l) = lock(self.prints).get(&c.key) { return Some(*l); }
        let l = prints::with_com(|| prints::of_library(c, &self.d.home.thumbs))?;
        lock(self.prints).put(&c.key, l);
        Some(l)
    }

    /// The same picture in the library as the file `name`.
    fn twin(&self, name: &str, size: u64, t: &Taken, look: &dyn Fn() -> Option<Look>) -> Option<Twin> {
        let (mut maybe, mut own, is_film) = (None, None::<Option<Look>>, film(name));
        if t.own {
            let at = seconds(t.at);
            // The clock of the library's file may be that of another time zone.
            for i in std::iter::once(0).chain((1..=56).flat_map(|q| [q * 900, -q * 900])).filter_map(|by| self.secs.get(&(at + by))).flatten().copied() {
                let c = &self.list[i];
                if film(&c.path) != is_film { continue; }
                let mine = *own.get_or_insert_with(look);
                let (old_name, theirs) = (c.path.rsplit('/').next().unwrap_or_default(), self.look(i));
                match mine.zip(theirs).and_then(|(a, b)| a.far(&b)) {
                    Some(n) if n <= NEAR => {
                        let old = if is_film { None } else { prints::pixels(c) };
                        // How many pixels a HEIC in the cloud has against a JPEG here, its bytes do not say.
                        let fair = old.is_some() || kind(Path::new(name)) == kind(Path::new(old_name));
                        let sure = alike(name, old_name) && fair || passed_on(name, old_name);
                        let twin = Twin { rel: self.rel(i), sure, larger: more(mine, size, old, c.size) };
                        if sure { return Some(twin); }
                        maybe.get_or_insert(twin);
                    }
                    // One that cannot be compared, as it lies only in the cloud, or the same one with something cut off.
                    None if plain(parts(name).0) == plain(&c.name) || c.size == size => { maybe.get_or_insert(Twin { rel: self.rel(i), sure: false, larger: false }); }
                    _ => {}
                }
            }
        }
        if maybe.is_some() || is_film { return maybe; }
        let mine = own.unwrap_or_else(look)?;
        let near = lock(self.prints).near(&mine).filter_map(|(k, n)| Some((n, *self.keys.get(k)?))).min()?.1;
        let c = &self.list[near];
        Some(Twin { rel: self.rel(near), sure: false, larger: more(Some(mine), size, prints::pixels(c), c.size) })
    }
}

/// Marks those that wait and look the same as this one of the library, now that its print is known. This runs once for each picture of the
/// library, so the cheapest question comes first, and the file is not read while a press waits for the book.
pub fn marks(book: &Mutex<Book>, c: &Clip, l: &Look, photos: &Path) -> io::Result<()> {
    let near: Vec<(String, Look, u64)> = { let b = lock(book); b.things.iter().filter(|t| t.twin.is_none() && t.look.far(l).is_some_and(|n| n <= NEAR) && !film(&t.rel)).filter_map(|t| Some((t.rel.clone(), t.look, b.file(&t.rel)?.0))).collect() };
    if near.is_empty() { return Ok(()); }
    let old = prints::pixels(c);
    let mut b = lock(book);
    for (rel, look, size) in near { if b.file(&rel).is_some() { b.add(Line::Mark { rel, twin: Twin { rel: rel_of(photos, &c.path), sure: false, larger: more(Some(look), size, old, c.size) } })?; } }
    Ok(())
}

// ---- One after another ----

/// One that is unpacked. `small` is a small copy that was made to look at it.
struct Got { part: PathBuf, sum: Part, taken: Taken, look: Option<Look>, small: Option<PathBuf> }
enum Was { New(Got), Have(String, Part), Twice(Part), Bad(Part) }
/// Where the picture of a set went: it waits here, or the library has it, or nobody knows where it is by now. With its day.
enum Lead { Waits(String, NaiveDateTime), Have(String, Option<NaiveDateTime>), Gone(Option<NaiveDateTime>) }

pub struct Run<'a> { pub d: &'a Dirs, pub book: &'a Mutex<Book>, pub prints: &'a Mutex<Prints>, pub go: &'a dyn Fn() -> bool, pub tell: &'a dyn Fn(Step), pub free: &'a dyn Fn(&Path) -> Option<u64> }

impl Run<'_> {
    pub fn all(&self) -> End { match self.each() { Ok(end) => end, Err(e) if e.kind() == io::ErrorKind::Interrupted => End::Stopped, Err(e) if e.kind() == io::ErrorKind::StorageFull => End::Room(SPARE), Err(e) => End::Failed(why(&e)) } }

    fn each(&self) -> io::Result<End> {
        let mut new: Vec<Zip> = { let b = lock(self.book); zips(&self.d.zips).into_iter().filter(|z| !b.zips.contains_key(&z.key)).collect() };
        // The Camera Roll comes last: what is in a zip too has its day there.
        let roll: Vec<File> = if self.d.phone { let b = lock(self.book); rolled(&self.d.roll).into_iter().filter(|f| !b.is_done(&f.id())).collect() } else { vec![] };
        if !roll.is_empty() { new.push(Zip { path: self.d.roll.clone(), name: String::new(), size: 0, key: String::new() }); }
        let mut z = Zips { files: new.iter().map(|z| z.path.clone()).collect(), open: vec![] };
        let kept = self.d.wait.join("facts.json");
        let (mut facts, mut sets, mut at) = (Facts::load(&kept), Vec::<Set>::new(), HashMap::<String, usize>::new());
        let (mut others, mut held) = (vec![(0, vec![]); new.len()], false);
        let mut skip = HashSet::new();
        let mut set = |f: File| {
            let from = place(&f.folder, parts(&f.name).0);
            let i = *at.entry(from.clone()).or_insert_with(|| { sets.push(Set { from, files: vec![] }); sets.len() - 1 });
            sets[i].files.push(f);
        };
        for (n, one) in new.iter().enumerate().filter(|x| !x.1.key.is_empty()) {
            (self.tell)(Step { zip: n + 1, of: new.len(), ..Step::default() });
            if !(self.go)() { return Ok(End::Stopped); }
            match z.list(n, &series(&one.name), &mut facts, self.go) {
                Ok((files, many, kinds)) => {
                    others[n] = (many, kinds);
                    files.into_iter().for_each(&mut set);
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => return Err(e),
                Err(e) => {
                    skip.insert(n);
                    // One that another program holds is not broken. It is tried again with the next press.
                    if e.kind() == io::ErrorKind::InvalidData || e.kind() == io::ErrorKind::UnexpectedEof { self.zip(one, true, (0, vec![]))?; } else { held = true; }
                }
            }
        }
        if !roll.is_empty() {
            let gone = gone(self.d);
            let (had, fresh): (Vec<File>, Vec<File>) = roll.into_iter().partition(|f| gone.contains(&(plain(parts(&f.name).0), f.size)));
            // Said in the book too: the bin is emptied one day, and what he deleted must not come back then.
            if !had.is_empty() { lock(self.book).add(Line::With { parts: had.iter().map(File::part).collect() })?; }
            let n = new.len() - 1;
            let fresh = self.fetched(fresh, n + 1, new.len())?;
            let (shots, fresh): (Vec<File>, Vec<File>) = fresh.into_iter().partition(File::shot);
            self.shots(&shots)?;
            fresh.into_iter().for_each(|f| set(File { zip: n, ..f }));
        }
        facts.save(&kept)?;
        {
            // A picture that came without a day gets it when its facts come later.
            let mut b = lock(self.book);
            let late: Vec<Line> = b.waiting().filter(|t| !t.dated).filter_map(|t| Some(Line::Day { rel: t.rel.clone(), at: facts.when(&t.from).filter(|at| likely(date(*at)).is_some())? })).collect();
            for l in late { b.add(l)?; }
        }
        { let b = lock(self.book); for s in &mut sets { s.files.retain(|f| !b.is_done(&f.id())); s.files.sort_by_key(|f| (film(&f.name), f.zip, f.at)); } }
        sets.retain(|s| !s.files.is_empty());
        sets.sort_by_key(|s| (s.zip(), s.files[0].at));
        let mut lib = Lib::read(self.d, self.prints);
        let mut step = Step { zip: 0, of: new.len(), done: 0, all: sets.len() };
        for (n, one) in new.iter().enumerate().filter(|x| !skip.contains(&x.0)) {
            step.zip = n + 1;
            (self.tell)(step);
            let own = &sets[sets.partition_point(|s| s.zip() < n)..sets.partition_point(|s| s.zip() <= n)];
            let need: u64 = own.iter().flat_map(|s| &s.files).map(|f| f.size).sum();
            if need > 0 && let Some(short) = (self.free)(&self.d.wait).and_then(|free| (need + SPARE).checked_sub(free)).filter(|n| *n > 0) { return Ok(End::Room(short)); }
            for some in own.chunks(AT_ONCE) {
                self.some(&mut z, &mut lib, &facts, some)?;
                step.done += some.len();
                (self.tell)(step);
            }
            self.zip(one, false, std::mem::take(&mut others[n]))?;
            lock(self.prints).save(&self.d.prints);
        }
        Ok(if held { End::Failed("Another program has a zip file open. Close it and try again.".into()) } else { End::Done })
    }
    /// Brings those that lie only in the cloud onto this computer, by reading them. One that does not come, as without the internet, waits for
    /// the next time and keeps no other one.
    fn fetched(&self, l: Vec<File>, zip: usize, of: usize) -> io::Result<Vec<File>> {
        let (cloud, mut here): (Vec<File>, Vec<File>) = l.into_iter().partition(|f| f.cloud);
        let need: u64 = cloud.iter().map(|f| f.size).sum();
        if need > 0 && (self.free)(&self.d.roll).is_some_and(|free| free < need + SPARE) { return Err(io::Error::from(io::ErrorKind::StorageFull)); }
        for f in cloud {
            (self.tell)(Step { zip, of, ..Step::default() });
            let (Some(p), mut b) = (&f.path, vec![0u8; 1 << 20]) else { continue };
            let Ok(mut r) = fs::File::open(p) else { continue };
            let all = loop { if !(self.go)() { return Err(io::Error::from(io::ErrorKind::Interrupted)); } match r.read(&mut b) { Ok(0) => break true, Ok(_) => {} Err(_) => break false } };
            if all { here.push(f); }
        }
        Ok(here)
    }
    /// Screenshots of the phone go to Screenshots, as the game "Phone". One that stands there already, by name and size, is only noted.
    fn shots(&self, l: &[File]) -> io::Result<()> {
        let dir = self.d.home.shots.join("Phone");
        let mut there = vec![];
        files(&dir, 2, |_| true, &mut there);
        let there: HashSet<(String, u64)> = there.iter().map(|k| (plain(&stem(&k.path)), k.md.len())).collect();
        for f in l {
            let Some(p) = &f.path else { continue };
            if !there.contains(&(plain(parts(&f.name).0), f.size)) {
                let at = match taken_or(p, &stem(p), None) { Ok(t) => t.at, Err(e) if e.kind() == io::ErrorKind::InvalidData => { lock(self.book).add(Line::Bad { parts: vec![f.part()] })?; continue; } Err(_) => continue };
                crate::photoadd::copy(p, &dir, &f.name, at, self.go)?;
            }
            lock(self.book).add(Line::With { parts: vec![f.part()] })?;
        }
        Ok(())
    }
    fn zip(&self, z: &Zip, bad: bool, others: (usize, Vec<String>)) -> io::Result<()> { if z.key.is_empty() { return Ok(()); } lock(self.book).add(Line::Zip { key: z.key.clone(), name: z.name.clone(), size: z.size, bad, others: others.0, kinds: others.1 }) }

    /// Unpacks a few, looks at them together, and puts each where it belongs.
    fn some(&self, z: &mut Zips, lib: &mut Lib, facts: &Facts, sets: &[Set]) -> io::Result<()> {
        let mut seen = HashMap::new();
        let mut all: Vec<Vec<Was>> = vec![];
        for s in sets { all.push(s.files.iter().map(|f| self.unpack(z, lib, facts, f, &mut seen)).collect::<io::Result<_>>()?); }
        let mut got: Vec<&mut Got> = all.iter_mut().flatten().filter_map(|w| if let Was::New(g) = w && !film(&text(&g.part)) { Some(g) } else { None }).collect();
        // What Windows cannot read, as a photo of an iPhone, comes from a small copy. That one is needed for the wall anyway.
        let small = |g: &&mut Got| g.part.with_extension("small.jpg");
        let looks = prints::many(&got, |g| prints::look(&g.part).or_else(|| {
            crate::photos::make_preview(&g.part, &small(g), false, false).ok()?;
            let l = prints::look(&small(g))?;
            Some(whole(&g.part).map_or(l, |(w, h)| if (w > h) == (l.w > l.h) { Look { w, h, ..l } } else { Look { w: h, h: w, ..l } }))
        }));
        for (g, l) in got.iter_mut().zip(looks) { let s = small(g); g.look = l; g.small = s.is_file().then_some(s); }
        for (s, was) in sets.iter().zip(all) { self.settle(lib, facts, s, was)?; }
        Ok(())
    }

    fn unpack(&self, z: &mut Zips, lib: &mut Lib, facts: &Facts, f: &File, seen: &mut HashMap<String, (u64, u32)>) -> io::Result<Was> {
        let mut sum = Part { id: f.id(), sum: String::new(), size: f.size, crc: f.crc };
        let bad = |e: io::Error, sum: Part| if e.kind() == io::ErrorKind::InvalidData { Ok(Was::Bad(sum)) } else { Err(e) };
        if f.size == 0 { return Ok(Was::Bad(sum)); }
        // One that may be there already is read once without writing it.
        if f.path.is_some() || lib.sizes.contains_key(&f.size) || seen.values().any(|x| *x == (f.size, f.crc)) || lock(self.book).may_know(f.size, f.crc) {
            match z.read(f, None, self.go) { Ok(s) => sum.sum = s, Err(e) => return bad(e, sum) }
            if seen.contains_key(&sum.sum) || lock(self.book).knows(&sum.sum) { return Ok(Was::Twice(sum)); }
            if let Some(rel) = lib.same(f.size, &sum.sum, self.go)? { return Ok(Was::Have(rel, sum)); }
        }
        let dir = self.d.wait.join(PARTS);
        fs::create_dir_all(&dir)?;
        let ext = match kind(Path::new(&f.name)) { k if k == JFIF => "jpg".into(), k => k };
        let part = dir.join(format!("{}.{ext}", sum.id));
        let mut run = || -> io::Result<(String, Taken)> {
            let mut w = fs::File::create(&part)?;
            let s = z.read(f, Some(&mut w), self.go)?;
            if let Some(day) = f.day { date_it(&w, day)?; }
            // Its line in the book must not be on the disk before the file is, or a power cut leaves an empty one that counts as done.
            w.sync_data()?;
            drop(w);
            let said = facts.of(&f.folder, &f.name).map(date);
            Ok((s, taken_or(&part, parts(&f.name).0, said)?))
        };
        match run() {
            Ok((s, taken)) => { sum.sum = s; seen.insert(sum.sum.clone(), (f.size, f.crc)); Ok(Was::New(Got { part, sum, taken, look: None, small: None })) }
            Err(e) => { let _ = fs::remove_file(&part); bad(e, sum) }
        }
    }

    /// Says of each file what it is, the picture first.
    fn settle(&self, lib: &Lib, facts: &Facts, s: &Set, was: Vec<Was>) -> io::Result<()> {
        let from = s.from.clone();
        let photos = &self.d.home.photos;
        let have = |rel: &str| Lead::Have(rel.into(), fs::metadata(photos.join(rel)).ok().map(|m| date((mtime(&m) / 1000) as i64)));
        let waits = |t: &Thing| Lead::Waits(t.rel.clone(), date(t.at));
        let mut lead = { let b = lock(self.book); b.from(&from).map(waits).or_else(|| b.known(&from).map(|rel| if rel.is_empty() { Lead::Gone(None) } else { have(rel) })) };
        for (f, w) in s.files.iter().zip(was) {
            let is_film = film(&f.name);
            let mut g = match w {
                Was::Bad(p) => { lock(self.book).add(Line::Bad { parts: vec![p] })?; continue; }
                Was::Have(rel, p) => { if !is_film { lead.get_or_insert_with(|| have(&rel)); } lock(self.book).add(Line::Have { rel, from: from.clone(), parts: vec![p] })?; continue; }
                Was::Twice(p) => {
                    let mut b = lock(self.book);
                    if !is_film && lead.is_none() { lead = Some(b.holds(&p.sum).map_or(Lead::Gone(None), waits)); }
                    b.add(Line::Twice { from: from.clone(), parts: vec![p] })?;
                    continue;
                }
                Was::New(g) => g,
            };
            // The film of a live photo has no facts of its own. One of another day only has the same number.
            let follows = |of: NaiveDateTime| !g.taken.own || (g.taken.at - of).abs() < chrono::Duration::days(1);
            if is_film && !facts.has(&f.folder, &f.name) {
                match &lead {
                    // The library has both halves. With only the picture there, the film is new.
                    Some(Lead::Have(rel, at)) if at.is_none_or(follows) && ["mp4", "mov", "m4v"].iter().any(|e| photos.join(rel).with_extension(e).is_file()) => { let l = Line::With { parts: vec![g.sum.clone()] }; lock(self.book).add(l)?; clean(&g); continue; }
                    Some(Lead::Waits(rel, at)) if follows(*at) && lock(self.book).get(rel).is_some_and(|t| t.film.is_empty()) => { self.join(rel, *at, &g)?; continue; }
                    Some(Lead::Waits(_, at) | Lead::Have(_, Some(at)) | Lead::Gone(Some(at))) if !g.taken.own => g.taken = Taken { at: *at, sure: true, own: true },
                    _ => {}
                }
            }
            let look = || g.look.or_else(|| { let small = g.part.with_extension("small.jpg"); crate::photos::make_preview(&g.part, &small, false, false).ok()?; prints::with_com(|| prints::look(&small)) });
            let twin = lib.twin(&f.name, f.size, &g.taken, &look);
            let at = g.taken.at;
            // A smaller one of those that came before.
            let less = |t: &&Thing| { let name = t.rel.rsplit('/').next().unwrap_or_default(); t.dated && g.look.is_some_and(|l| t.look.far(&l).is_some_and(|n| n <= NEAR) && l.pixels() * 10 < t.look.pixels() * 9) && (alike(&f.name, name) || passed_on(&f.name, name)) };
            let known = if let Some(t) = twin.as_ref().filter(|t| t.sure && !t.larger) { Some((Line::Have { rel: t.rel.clone(), from: from.clone(), parts: vec![g.sum.clone()] }, Lead::Have(t.rel.clone(), Some(at)))) }
                else {
                    let b = lock(self.book);
                    let first = b.of_second(seconds(at)).find(|t| g.taken.own && less(t)).map(|t| if b.file(&t.rel).is_some() { waits(t) } else { Lead::Gone(Some(at)) });
                    first.map(|to| (Line::Twice { from: from.clone(), parts: vec![g.sum.clone()] }, to))
                };
            if let Some((l, to)) = known { lock(self.book).add(l)?; clean(&g); if !is_film { lead.get_or_insert(to); } continue; }
            let rel = self.place(f, &g, twin, &from)?;
            if !is_film { lead.get_or_insert(Lead::Waits(rel, at)); }
        }
        Ok(())
    }

    /// Gives a new one its place: its day, its line, then the file.
    fn place(&self, f: &File, g: &Got, twin: Option<Twin>, from: &str) -> io::Result<String> {
        let ext = kind(&g.part);
        let name = crate::link::upload::name_of(&format!("{}.{ext}", parts(&f.name).0), "photos").unwrap_or_else(|_| format!("photo.{ext}"));
        let at = g.taken.at;
        let dir = if g.taken.own { format!("{:04}/{:04}-{:02}", at.year(), at.year(), at.month()) } else { UNDATED.into() };
        date_it(&fs::OpenOptions::new().write(true).open(&g.part)?, at)?;
        let mut b = lock(self.book);
        let mut rel;
        loop {
            rel = format!("{dir}/{}.{ext}", b.free(&dir, parts(&name).0));
            // After a power cut the folder can have a file that no line knows. The same one gets its line now, another one keeps its name.
            if !self.d.wait.join(&rel).exists() || self.lies(g, &rel) { break; }
            b.taken(&rel);
        }
        b.add(Line::Thing(Thing { rel: rel.clone(), film: String::new(), from: from.into(), at: seconds(at), dated: g.taken.own, look: g.look.unwrap_or_default(), twin, parts: vec![g.sum.clone()] }))?;
        self.put(&mut b, g, &rel)?;
        Ok(rel)
    }
    /// The film goes beside its picture, under the same name.
    fn join(&self, rel: &str, at: NaiveDateTime, g: &Got) -> io::Result<()> {
        date_it(&fs::OpenOptions::new().write(true).open(&g.part)?, at)?;
        let film = format!("{}.{}", parts(rel).0, kind(&g.part));
        let mut b = lock(self.book);
        b.add(Line::Film { rel: rel.into(), film: film.clone(), parts: vec![g.sum.clone()] })?;
        self.put(&mut b, g, &film)
    }
    /// This very file lies there already.
    fn lies(&self, g: &Got, rel: &str) -> bool { let to = self.d.wait.join(rel); fs::metadata(&to).is_ok_and(|m| m.len() == g.sum.size) && sum_of(&to, self.go).is_ok_and(|s| s == g.sum.sum) }
    fn put(&self, b: &mut Book, g: &Got, rel: &str) -> io::Result<()> {
        let to = self.d.wait.join(rel);
        fs::create_dir_all(to.parent().unwrap_or(&self.d.wait))?;
        if to.exists() && self.lies(g, rel) { let _ = fs::remove_file(&g.part); } else { claim(&g.part, &to)?; }
        b.came(rel);
        let small = g.part.with_extension("small.jpg");
        if small.is_file() && let Some((size, mtime)) = b.file(rel) {
            let _ = fs::create_dir_all(&self.d.small);
            if fs::rename(&small, self.d.small.join(format!("{}.jpg", thumb_key(&text(&to), size, mtime)))).is_err() { let _ = fs::remove_file(&small); }
        }
        Ok(())
    }
}

/// What was unpacked and is not needed: the zip has it still.
fn clean(g: &Got) { for p in [g.part.clone(), g.part.with_extension("small.jpg")] { let _ = fs::remove_file(p); } }

/// How large a photo of an iPhone is. Its small copy does not say it.
pub fn whole(p: &Path) -> Option<(u32, u32)> {
    let mut b = vec![];
    fs::File::open(p).ok()?.take(256 << 10).read_to_end(&mut b).ok()?;
    let n = |i: usize| Some(u32::from_be_bytes(b.get(i..i + 4)?.try_into().ok()?));
    b.windows(4).enumerate().filter(|(_, w)| *w == b"ispe").filter_map(|(i, _)| Some((n(i + 8)?, n(i + 12)?))).filter(|(w, h)| (1..=60_000).contains(w) && (1..=60_000).contains(h)).max_by_key(|(w, h)| u64::from(*w) * u64::from(*h))
}

/// Why it ended, without a name.
fn why(e: &io::Error) -> String { match e.kind() { io::ErrorKind::Other if e.to_string().starts_with("A zip") => e.to_string(), _ => crate::photoadd::why(e) } }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_say_whether_two_are_one() {
        for (a, b) in [("IMG_1.jpg", "img_1.JPG"), ("IMG_1.HEIC", "IMG_1 (2).jpg"), ("a (3).mp4", "a.mov")] { assert!(alike(a, b) && alike(b, a), "{a} {b}"); }
        for (a, b) in [("20180815_142211(0).jpg", "20180815_142211.jpg"), ("IMG_1(1).jpg", "IMG_1 (1).jpg"), ("IMG_1-edited.jpg", "IMG_1-edited.jpg"), ("IMG_1.gif", "IMG_1.jpg"), ("IMG_1~2.jpg", "IMG_1.jpg")] { assert!(!alike(a, b) && !alike(b, a), "{a} {b}"); }
        for (a, b) in [("IMG-20190703-WA0001.jpg", "IMG_3.jpg"), ("received_12.jpeg", "IMG_3.jpg"), ("photo_2019-07-01_10-00-00.jpg", "IMG_3.jpg")] { assert!(passed_on(a, b) && passed_on(b, a), "{a} {b}"); }
        for (a, b) in [("IMG-20190703-WA0001.jpg", "IMG-20190703-WA0002.jpg"), ("car-wash.jpg", "IMG_3.jpg"), ("my photo_20.jpg", "IMG_3.jpg"), ("IMG-20190703-WA0001.jpg", "IMG_3-edited.jpg")] { assert!(!passed_on(a, b) && !passed_on(b, a), "{a} {b}"); }
    }

    #[test]
    fn the_bytes_say_which_is_larger_when_the_pixels_are_not_known() {
        let l = Some(Look { print: None, w: 4000, h: 3000, sharp: 1 });
        assert!(more(l, 1, Some(2_000_000), 9) && !more(l, 9, Some(12_000_000), 1));
        // Only in the cloud, or a film.
        assert!(more(l, 5_000_000, None, 3_000_000) && more(None, 5_000_000, None, 3_000_000) && !more(None, 3_000_000, None, 3_000_000) && !more(l, 2_000_000, None, 3_000_000));
    }
}
