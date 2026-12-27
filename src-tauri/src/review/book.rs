//! What the review knows of each thing: `review.jsonl` in the waiting folder, one line for each, only ever added to. So nothing is lost when
//! the app ends in the middle, and a press on Keep or Delete writes nothing here: a thing waits as long as its file lies in the folder,
//! and it waits again when Undo or the bin brings the file back. The line of a file stays after that too, so the same picture from
//! another zip is not asked twice.

use super::prints::Look;
use crate::library::{claim, kids, mtime, stem, text};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::{fs, io};

/// One file of a zip: its own number, its content (the first 16 bytes of the SHA-256), its size and its CRC.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Part { pub id: String, pub sum: String, pub size: u64, pub crc: u32 }

/// One of the library that is the same picture, by its path in there. Not `sure`: it only looks the same.
/// `larger`: the new one has clearly more pixels than that one.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Twin { pub rel: String, pub sure: bool, pub larger: bool }

/// A picture or a film that waits. `rel` is its place in the waiting folder, `film` that of the film of a live photo.
/// `from` is the number of its folder and name in the zips, `at` when it was taken, in seconds since 1970. Not `dated`: nobody knows.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Thing {
    pub rel: String, #[serde(default, skip_serializing_if = "String::is_empty")] pub film: String, pub from: String, pub at: i64, pub dated: bool,
    pub look: Look, #[serde(default, skip_serializing_if = "Option::is_none")] pub twin: Option<Twin>, pub parts: Vec<Part>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(tag = "is", rename_all = "lowercase")]
pub enum Line {
    Thing(Thing),
    /// The film of a live photo whose picture came before it, from another zip.
    Film { rel: String, film: String, parts: Vec<Part> },
    /// It is in the library: `rel` in there.
    Have { rel: String, from: String, parts: Vec<Part> },
    /// It stood in the zips before, in an album or in an older Takeout.
    Twice { from: String, parts: Vec<Part> },
    /// The film of a live photo that came before or is in the library. It goes where its picture went and is not counted.
    With { parts: Vec<Part> },
    /// It is broken, or no picture and no film.
    Bad { parts: Vec<Part> },
    /// The library got its fingerprint later, and one looks the same.
    Mark { rel: String, twin: Twin },
    /// Looked at closely, it is not surely the one of the library that it was taken for.
    Doubt { rel: String },
    /// Its facts came later, in another zip.
    Day { rel: String, at: i64 },
    /// A zip that is done, by name, size and time. `bad`: it could not be read.
    /// `others` of them are of `kinds` that Life OS cannot show.
    Zip { key: String, name: String, size: u64, bad: bool, #[serde(default)] others: usize, #[serde(default)] kinds: Vec<String> },
}

#[derive(Default)]
pub struct Book {
    pub dir: PathBuf,
    pub things: Vec<Thing>,
    /// Films of live photos whose picture is not here, by the path of that picture. Each is a thing of its own until it comes back.
    lone: Vec<(String, Thing)>,
    /// Which of them has this path, in small letters.
    at: HashMap<String, usize>,
    /// The paths that are in the folder now, with size and time.
    there: HashMap<String, (u64, u64)>,
    secs: HashMap<i64, Vec<usize>>,
    from: HashMap<String, usize>,
    /// Files of the zips that are done.
    done: HashSet<String>,
    /// What was seen, and which thing it is when it is one.
    sums: HashMap<String, Option<usize>>,
    sized: HashSet<(u64, u32)>,
    /// Folders and names whose picture is in the library, with its path in there, or came before, with none.
    known: HashMap<String, String>,
    /// The folder and the name without its ending of all things there ever were, in small letters.
    stems: HashSet<String>,
    pub have: Vec<String>,
    pub twice: usize,
    pub bad: usize,
    pub others: usize,
    pub kinds: Vec<String>,
    /// Name, size and whether it was bad.
    pub zips: HashMap<String, (String, u64, bool)>,
}

const FILE: &str = "review.jsonl";
pub const PARTS: &str = "parts";

impl Book {
    /// Reads the lines and what lies in the folder. A last line that was cut off is left out.
    pub fn open(dir: &Path) -> io::Result<Self> {
        let mut b = Self { dir: dir.to_path_buf(), ..Self::default() };
        match lines(dir) {
            Ok(t) => t.lines().filter_map(|l| serde_json::from_str(l).ok()).for_each(|l| b.hear(l)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
        b.mend();
        b.look();
        Ok(b)
    }

    /// The app may have ended between the line of a file and its last step: then the file gets its place now. What no line knows is half of a
    /// file that was being unpacked, and the zip still has it.
    fn mend(&mut self) {
        let parts: Vec<PathBuf> = kids(&self.dir.join(PARTS)).into_iter().filter(|k| k.md.is_file()).map(|k| k.path).collect();
        if parts.is_empty() { return; }
        let places: HashMap<&str, &str> = self.things.iter().flat_map(|t| t.parts.iter().zip([t.rel.as_str(), t.film.as_str()]).map(|(p, rel)| (p.id.as_str(), rel))).collect();
        for p in parts {
            match places.get(stem(&p).as_str()).filter(|r| !r.is_empty()) {
                Some(rel) => { let to = self.dir.join(rel); let _ = to.parent().map(fs::create_dir_all); let _ = claim(&p, &to); }
                None => { let _ = fs::remove_file(&p); }
            }
        }
    }

    /// Looks at the folder again.
    pub fn look(&mut self) {
        self.there.clear();
        for y in kids(&self.dir).into_iter().filter(|y| y.md.is_dir() && stem(&y.path) != "_trash" && stem(&y.path) != PARTS) {
            for m in kids(&y.path) {
                let mut add = |k: &crate::library::Kid| { self.there.insert(crate::library::rel(&self.dir, &k.path).to_lowercase(), (k.md.len(), mtime(&k.md))); };
                if m.md.is_dir() { kids(&m.path).iter().for_each(add); } else { add(&m); }
            }
        }
        self.lone = self.things.iter().filter(|t| !t.film.is_empty() && self.file(&t.rel).is_none() && self.file(&t.film).is_some())
            .map(|t| (t.rel.clone(), Thing { rel: t.film.clone(), film: String::new(), look: Look::default(), twin: None, parts: vec![], ..t.clone() })).collect();
    }
    pub fn file(&self, rel: &str) -> Option<(u64, u64)> { self.there.get(&rel.to_lowercase()).copied() }
    pub fn came(&mut self, rel: &str) { if let Ok(m) = fs::metadata(self.dir.join(rel)) { self.there.insert(rel.to_lowercase(), (m.len(), mtime(&m))); } }
    pub fn went(&mut self, rel: &str) { self.there.remove(&rel.to_lowercase()); }

    /// All that wait.
    pub fn waiting(&self) -> impl Iterator<Item = &Thing> {
        let lone = self.lone.iter().filter(|(pic, t)| self.file(&t.rel).is_some() && self.file(pic).is_none()).map(|x| &x.1);
        self.things.iter().filter(|t| self.file(&t.rel).is_some()).chain(lone)
    }
    pub fn get(&self, rel: &str) -> Option<&Thing> {
        let low = rel.to_lowercase();
        self.at.get(&low).and_then(|i| self.things.get(*i)).or_else(|| self.lone.iter().map(|x| &x.1).find(|t| t.rel.to_lowercase() == low))
    }
    /// A name in `dir` that no thing ever had, so the film of a live photo has the name of its picture: `IMG_1`, else `IMG_1 (2)`.
    pub fn free(&self, dir: &str, stem: &str) -> String {
        (1..).map(|n| if n == 1 { stem.to_string() } else { format!("{stem} ({n})") }).find(|s| !self.stems.contains(&format!("{dir}/{s}").to_lowercase())).unwrap_or_default()
    }
    pub fn is_done(&self, id: &str) -> bool { self.done.contains(id) }
    /// One with this size and CRC came before. Then its content is compared.
    /// One that was no file of a zip has no CRC.
    pub fn may_know(&self, size: u64, crc: u32) -> bool { self.sized.contains(&(size, crc)) || self.sized.contains(&(size, 0)) }
    pub fn knows(&self, sum: &str) -> bool { self.sums.contains_key(sum) }
    /// The one that waits with this content.
    pub fn holds(&self, sum: &str) -> Option<&Thing> { self.sums.get(sum).copied().flatten().and_then(|i| self.things.get(i)).filter(|t| self.file(&t.rel).is_some()) }
    pub fn known(&self, from: &str) -> Option<&String> { self.known.get(from) }
    /// Another file has this name here, one that no line knows.
    pub fn taken(&mut self, rel: &str) { self.stems.insert(bare(rel)); }
    pub fn from(&self, from: &str) -> Option<&Thing> { self.from.get(from).and_then(|i| self.things.get(*i)).filter(|t| self.file(&t.rel).is_some()) }
    /// All of this second, whether they still wait or not.
    pub fn of_second(&self, at: i64) -> impl Iterator<Item = &Thing> { self.secs.get(&at).into_iter().flatten().filter_map(|i| self.things.get(*i)).filter(move |t| t.at == at) }

    fn hear(&mut self, l: Line) {
        let mut own = |parts: &[Part], seen: bool| for p in parts { self.done.insert(p.id.clone()); if seen { self.sums.entry(p.sum.clone()).or_default(); self.sized.insert((p.size, p.crc)); } };
        match l {
            Line::Thing(t) => {
                own(&t.parts, true);
                let i = self.things.len();
                self.at.insert(t.rel.to_lowercase(), i);
                self.stems.insert(bare(&t.rel));
                self.secs.entry(t.at).or_default().push(i);
                self.from.insert(t.from.clone(), i);
                for p in &t.parts { self.sums.insert(p.sum.clone(), Some(i)); }
                self.things.push(t);
            }
            Line::Film { rel, film, parts } => { own(&parts, true); if let Some(t) = self.at.get(&rel.to_lowercase()).and_then(|i| self.things.get_mut(*i)) { t.film = film; t.parts.extend(parts); } }
            Line::Have { rel, from, parts } => { own(&parts, true); self.known.insert(from, rel.clone()); self.have.push(rel); }
            Line::Twice { from, parts } => { own(&parts, true); self.twice += 1; self.known.entry(from).or_default(); }
            Line::Bad { parts } => { own(&parts, false); self.bad += parts.len(); }
            Line::Mark { rel, twin } => if let Some(t) = self.at.get(&rel.to_lowercase()).and_then(|i| self.things.get_mut(*i)) { t.twin.get_or_insert(twin); },
            Line::Doubt { rel } => if let Some(w) = self.at.get(&rel.to_lowercase()).and_then(|i| self.things.get_mut(*i)).and_then(|t| t.twin.as_mut()) { w.sure = false; },
            Line::Day { rel, at } => if let Some(i) = self.at.get(&rel.to_lowercase()).copied() { if let Some(t) = self.things.get_mut(i) { (t.at, t.dated) = (at, true); } self.secs.entry(at).or_default().push(i); },
            Line::With { parts } => own(&parts, true),
            Line::Zip { key, name, size, bad, others, kinds } => {
                if self.zips.insert(key, (name, size, bad)).is_none() { self.others += others; for k in kinds { if !self.kinds.contains(&k) { self.kinds.push(k); } } }
            }
        }
    }

    /// Takes the names of these out of the file, for ones that went behind the PIN. That their pictures came by stays known. Gives what
    /// was known of them, for Undo.
    pub fn forget(&mut self, rels: &[String]) -> io::Result<Vec<Thing>> {
        let gone: HashSet<String> = rels.iter().map(|r| r.to_lowercase()).collect();
        let is = |rel: &str| gone.contains(&rel.to_lowercase());
        let text: String = lines(&self.dir)?.lines().filter_map(|l| match serde_json::from_str(l).ok()? {
            Line::Thing(t) if is(&t.rel) => serde_json::to_string(&Line::With { parts: t.parts }).ok(),
            Line::Thing(t) if is(&t.film) => serde_json::to_string(&Line::Thing(Thing { film: String::new(), ..t })).ok(),
            Line::Film { rel, film, parts } if is(&rel) || is(&film) => serde_json::to_string(&Line::With { parts }).ok(),
            Line::Mark { rel, .. } | Line::Day { rel, .. } | Line::Doubt { rel } if is(&rel) => None,
            _ => Some(l.to_string()),
        }).map(|l| l + "\n").collect();
        crate::notes::write_atomic(&self.dir.join(FILE), &text).map_err(io::Error::other)?;
        let was = self.things.iter().chain(self.lone.iter().map(|x| &x.1)).filter(|t| is(&t.rel)).cloned().collect();
        let there = std::mem::take(&mut self.there);
        *self = Self { dir: std::mem::take(&mut self.dir), there, ..Self::default() };
        text.lines().filter_map(|l| serde_json::from_str(l).ok()).for_each(|l| self.hear(l));
        Ok(was)
    }

    /// As if its line and its file were there.
    #[cfg(test)]
    pub fn know(&mut self, l: Line) { if let Line::Thing(t) = &l { self.there.insert(t.rel.to_lowercase(), (1, 1)); } self.hear(l); }

    /// Writes one line, then knows it.
    pub fn add(&mut self, l: Line) -> io::Result<()> {
        fs::create_dir_all(&self.dir)?;
        let mut f = fs::OpenOptions::new().read(true).append(true).create(true).open(self.dir.join(FILE))?;
        let mut line = serde_json::to_vec(&l)?;
        line.push(b'\n');
        if cut_off(&mut f)? { line.insert(0, b'\n'); }
        f.write_all(&line)?;
        // After this one the page may say that the zip can go.
        if matches!(l, Line::Zip { .. }) { f.sync_data()?; }
        self.hear(l);
        Ok(())
    }
}

/// All lines. Where the power went in the middle of a letter that one is cut, and the others count.
fn lines(dir: &Path) -> io::Result<String> { fs::read(dir.join(FILE)).map(|b| String::from_utf8_lossy(&b).into_owned()) }

/// `2019/2019-07/IMG_1` for `2019/2019-07/IMG_1.jpg`, in small letters.
pub fn bare(rel: &str) -> String { let low = rel.to_lowercase(); low.rfind('.').map_or(low.clone(), |i| low[..i].to_string()) }

/// The last line has no end: the power went while it was written.
fn cut_off(f: &mut fs::File) -> io::Result<bool> {
    use std::io::{Read, Seek, SeekFrom};
    if f.seek(SeekFrom::End(0))? == 0 { return Ok(false); }
    let mut last = [0u8];
    f.seek(SeekFrom::End(-1))?;
    f.read_exact(&mut last)?;
    Ok(last != *b"\n")
}

/// Whether a path is one of a thing: `2019/2019-07/a.jpg` or `No date/a.jpg`, and nothing that leads elsewhere.
pub fn is_rel(rel: &str) -> bool {
    let p: Vec<&str> = rel.split('/').collect();
    (2..=3).contains(&p.len()) && !p[0].starts_with('_') && p.iter().all(|x| !x.is_empty() && !x.starts_with('.') && !x.ends_with(['.', ' ']) && !x.contains(['\\', ':']))
}

/// The path of a library file in the library.
pub fn rel_of(photos: &Path, path: &str) -> String { Path::new(path).strip_prefix(photos).map_or_else(|_| path.to_string(), text) }

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("life-os-book-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }
    fn part(id: &str) -> Part { Part { id: id.into(), sum: format!("sum-{id}"), size: 3, crc: 7 } }
    fn thing(rel: &str, id: &str) -> Thing { Thing { rel: rel.into(), film: String::new(), from: format!("from-{id}"), at: 1000, dated: true, look: Look { print: Some(u64::MAX), w: 4, h: 3, sharp: 9 }, twin: None, parts: vec![part(id)] } }
    fn put(d: &Path, rel: &str) { let p = d.join(rel); fs::create_dir_all(p.parent().unwrap()).unwrap(); fs::write(p, "abc").unwrap(); }

    #[test]
    fn a_thing_waits_while_its_file_is_there() {
        let d = tmp("waits");
        let mut b = Book::open(&d).unwrap();
        b.add(Line::Thing(thing("2019/2019-07/a.jpg", "1"))).unwrap();
        b.add(Line::Thing(thing("No date/b.jpg", "2"))).unwrap();
        b.add(Line::Have { rel: "2018/2018-01/x.jpg".into(), from: "f".into(), parts: vec![part("3")] }).unwrap();
        b.add(Line::Mark { rel: "No date/b.jpg".into(), twin: Twin { rel: "2018/2018-01/y.jpg".into(), sure: false, larger: false } }).unwrap();
        assert_eq!(b.waiting().count(), 0);
        for r in ["2019/2019-07/a.jpg", "No date/b.jpg", "_trash/2026-01-01/c.jpg"] { put(&d, r); }
        // The same after a restart, and with a last line that was cut off.
        fs::OpenOptions::new().append(true).open(d.join(FILE)).unwrap().write_all(br#"{"is":"twi"#).unwrap();
        let mut b = Book::open(&d).unwrap();
        assert_eq!((b.waiting().count(), b.have.len(), b.things[0].look.print), (2, 1, Some(u64::MAX)));
        assert!(b.get("no date/B.jpg").unwrap().twin.is_some() && b.is_done("3") && b.knows("sum-2") && !b.knows("sum-9"));
        assert_eq!((b.free("2019/2019-07", "A"), b.free("2019/2019-08", "a")), ("A (2)".into(), "a".into()));
        b.went("2019/2019-07/a.jpg");
        assert_eq!(b.waiting().count(), 1);
        b.add(Line::Twice { from: "f".into(), parts: vec![part("4")] }).unwrap();
        assert_eq!(Book::open(&d).unwrap().twice, 1, "a line after the cut off one is read");
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn what_was_cut_off_gets_its_place() {
        let d = tmp("mend");
        let mut b = Book::open(&d).unwrap();
        b.add(Line::Thing(Thing { film: "2019/2019-07/a.mp4".into(), parts: vec![part("1"), part("2")], ..thing("2019/2019-07/a.jpg", "1") })).unwrap();
        for p in ["parts/1.jpg", "parts/2.mp4", "parts/9.jpg"] { put(&d, p); }
        let b = Book::open(&d).unwrap();
        assert_eq!(b.waiting().count(), 1);
        assert!(d.join("2019/2019-07/a.mp4").is_file() && !d.join("parts/9.jpg").exists());
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_path_of_a_thing_leads_nowhere_else() {
        for ok in ["2019/2019-07/_DSC0001.jpg", "No date/a (2).jpg"] { assert!(is_rel(ok), "{ok}"); }
        for no in ["a.jpg", "../a.jpg", "2019/../a.jpg", "_trash/2026-01-01/a.jpg", "C:/a/b.jpg", "2019\\a/b.jpg", "2019//a.jpg", "/2019/a.jpg", "2019/2019-07/a.jpg.", "2019/2019-07/x/a.jpg", ""] { assert!(!is_rel(no), "{no}"); }
    }
}
