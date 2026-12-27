//! What was found and what he said about it, in `%LOCALAPPDATA%\LifeOSDesktop\faces`: on this computer only, never in OneDrive.
//!   seen.jsonl    one line for each photo that was looked at: `{"k":"<key>","f":[...]}`, its faces with their numbers
//!   groups.json   which face belongs to which group, made anew by the program in the background (run.rs)
//!   said.json     the names, who is hidden, "not this person" and "the same person". Only the window writes it
//! A face is called `<key of the photo>:<its place in the line>`. All three are written with the lock of this folder held.

use super::find::{Face, LEN};
use super::group::{self, One};
use crate::notes::{lock_named, take, write_atomic, Saving};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::io::Write;
use std::path::Path;
use std::sync::Mutex;
use std::fs;

type R<T> = Result<T, String>;

/// The lock of a folder, opened once: nothing closes it before the program ends.
fn opened(dir: &Path) -> usize {
    static OPEN: Mutex<BTreeMap<String, usize>> = Mutex::new(BTreeMap::new());
    let name = format!("Local\\LifeOSDesktop-faces-{}", dir.to_string_lossy().replace('\\', "/").to_lowercase());
    *OPEN.lock().unwrap_or_else(|e| e.into_inner()).entry(name).or_insert_with_key(|n| lock_named(n) as usize)
}

/// Held while one of the files changes: the window and the program in the background both write.
pub fn lock(dir: &Path) -> R<Saving> {
    take(opened(dir) as _, 20_000).ok_or("The faces are busy. Try again in a moment.".into())
}

// ---- What was seen ----

/// A face as it stands in the file.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Kept { /** its box */ pub b: [f32; 4], pub g: f32, #[serde(default)] w: String }

#[derive(Serialize, Deserialize)]
struct Line { k: String, f: Vec<Kept> }

impl Kept {
    pub fn who(&self) -> Vec<i8> { B64.decode(&self.w).ok().filter(|b| b.len() == LEN).map(|b| b.iter().map(|x| *x as i8).collect()).unwrap_or_else(|| vec![0; LEN]) }
}
impl From<&Face> for Kept {
    fn from(f: &Face) -> Self { let r = |x: f32| (x * 1e4).round() / 1e4; Self { b: f.at.map(r), g: r(f.good), w: B64.encode(f.who.iter().map(|x| *x as u8).collect::<Vec<_>>()) } }
}

/// The faces of each photo that was looked at, by its key. A line that was cut off by a power cut is left out: that photo comes again.
pub fn seen(dir: &Path) -> HashMap<String, Vec<Kept>> {
    fs::read_to_string(dir.join("seen.jsonl")).unwrap_or_default().lines().filter_map(|l| serde_json::from_str::<Line>(l).ok()).map(|l| (l.k, l.f)).collect()
}

/// Adds photos that were looked at.
pub fn add(dir: &Path, new: &[(String, Vec<Kept>)]) -> R<()> {
    if new.is_empty() { return Ok(()); }
    let mut s = String::new();
    // After a line that was cut off a new one must not go on in it.
    let f = dir.join("seen.jsonl");
    if fs::read(&f).is_ok_and(|b| b.last().is_some_and(|c| *c != b'\n')) { s.push('\n'); }
    for (k, f) in new { s += &serde_json::to_string(&Line { k: k.clone(), f: f.clone() }).map_err(|e| e.to_string())?; s.push('\n'); }
    fs::OpenOptions::new().append(true).create(true).open(f).and_then(|mut f| f.write_all(s.as_bytes())).map_err(|e| e.to_string())
}

/// Forgets photos: hidden behind the PIN, deleted or changed. `stays` says which keys stay. Their names go from every file here.
pub fn only(dir: &Path, stays: &dyn Fn(&str) -> bool) -> R<()> {
    let f = dir.join("seen.jsonl");
    let Ok(text) = fs::read_to_string(&f) else { return Ok(()) };
    let kept: String = text.lines().filter(|l| serde_json::from_str::<Line>(l).is_ok_and(|l| stays(&l.k))).flat_map(|l| [l, "\n"]).collect();
    if kept.len() == text.len() { return Ok(()); }
    write_atomic(&f, &kept)?;
    let of = |face: &String| stays(key_of(face));
    let mut g = groups(dir);
    g.of.retain(|k, _| of(k));
    save(dir, "groups.json", &g)?;
    // What he said of a photo stays when it only has another name now? It cannot be known, so it goes.
    let mut s = said(dir)?;
    let n = s.is.len() + s.not.len();
    s.is.retain(|k, _| of(k));
    s.not.retain(|k, _| of(k));
    if s.is.len() + s.not.len() != n { save(dir, "said.json", &s)?; }
    Ok(())
}

/// Photos that got another key, as a better file took their place: what was found and said stays. Each pair is the old key and the new one.
pub fn rekey(dir: &Path, pairs: &[(String, String)]) -> R<()> {
    if pairs.is_empty() || !dir.join("seen.jsonl").is_file() { return Ok(()); }
    let _held = lock(dir)?;
    for name in ["seen.jsonl", "groups.json", "said.json"] {
        let Ok(old) = fs::read_to_string(dir.join(name)) else { continue };
        let new = pairs.iter().fold(old.clone(), |t, (a, b)| if t.contains(a.as_str()) { t.replace(a.as_str(), b) } else { t });
        if new != old { write_atomic(&dir.join(name), &new)?; }
    }
    Ok(())
}

pub fn key_of(face: &str) -> &str { face.split(':').next().unwrap_or(face) }

// ---- The groups ----

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
pub struct Groups { /** face > group */ pub of: HashMap<String, u32>, /** two groups that may be one person */ pub ask: Vec<(u32, u32, f32)>, /** the count of `said` they were made with */ #[serde(default)] pub rev: u32 }

pub fn groups(dir: &Path) -> Groups { fs::read(dir.join("groups.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }

// ---- What he said ----

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Said {
    /// Goes up with each change.
    pub rev: u32,
    /// The next number for a group that he says something about.
    pub next: u32,
    pub names: BTreeMap<u32, String>,
    pub hidden: BTreeSet<u32>,
    /// Faces that belong to a group with a name, whatever the numbers say.
    pub is: BTreeMap<String, u32>,
    pub not: BTreeMap<String, Vec<u32>>,
    pub apart: BTreeSet<(u32, u32)>,
}

/// Fails when the file is there and cannot be read: a write after that would lose every name.
pub fn said(dir: &Path) -> R<Said> {
    let f = dir.join("said.json");
    match fs::read(&f) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Said::default()),
        Err(e) => Err(format!("The names of the faces could not be read: {e}")),
        Ok(b) => serde_json::from_slice(&b).map_err(|_| "The names of the faces could not be read.".into()),
    }
}

fn save<T: Serialize>(dir: &Path, name: &str, v: &T) -> R<()> { write_atomic(&dir.join(name), &serde_json::to_string(v).map_err(|e| e.to_string())?) }

/// Groups with less than this are numbers that he spoke about, the others are made anew each time.
const FREE: u32 = 1_000_000;

pub fn same_name(a: &str, b: &str) -> bool { let f = |s: &str| crate::plan::file_stem(s).to_lowercase(); f(a) == f(b) }

/// The two files as one thing, for a change by the page.
pub struct Book { pub said: Said, pub groups: Groups }

impl Book {
    pub fn open(dir: &Path) -> R<Self> { Ok(Self { said: said(dir)?, groups: groups(dir) }) }
    pub fn save(&mut self, dir: &Path) -> R<()> { self.said.rev += 1; save(dir, "said.json", &self.said)?; save(dir, "groups.json", &self.groups) }

    pub fn faces(&self, id: u32) -> Vec<String> { let mut v: Vec<String> = self.groups.of.iter().filter(|(_, g)| **g == id).map(|(f, _)| f.clone()).collect(); v.sort(); v }
    fn known(&self, id: u32) -> bool { self.said.names.contains_key(&id) || self.said.hidden.contains(&id) }
    fn there(&self, id: u32) -> R<()> { if self.known(id) || self.groups.of.values().any(|g| *g == id) { Ok(()) } else { Err("These faces were sorted anew. Look again.".into()) } }

    /// The group gets a number that stays, and all its faces with it.
    fn keep(&mut self, id: u32) -> R<u32> {
        self.there(id)?;
        let to = if self.known(id) { id } else { self.said.next = (self.said.next + 1).max(1); self.said.next };
        self.move_all(id, to);
        Ok(to)
    }
    fn move_all(&mut self, from: u32, to: u32) {
        for f in self.faces(from) { self.groups.of.insert(f.clone(), to); self.said.is.insert(f, to); }
        for (a, b, _) in &mut self.groups.ask { for x in [a, b] { if *x == from { *x = to; } } }
        self.groups.ask.retain(|(a, b, _)| a != b);
        if from == to { return; }
        for v in self.said.not.values_mut() { for g in v { if *g == from { *g = to; } } }
        self.said.apart = std::mem::take(&mut self.said.apart).into_iter().map(|(a, b)| { let m = |x| if x == from { to } else { x }; (m(a).min(m(b)), m(a).max(m(b))) }).filter(|(a, b)| a != b).collect();
        for g in self.said.is.values_mut() { if *g == from { *g = to; } }
    }

    /// Gives a group its name. Another group with that name is the same person then. Gives the number it has now.
    pub fn name(&mut self, id: u32, name: &str) -> R<u32> {
        let id = self.keep(id)?;
        let other = self.said.names.iter().find(|(g, n)| **g != id && same_name(n, name)).map(|x| *x.0);
        self.said.hidden.remove(&id);
        if let Some(o) = other { self.keep(o)?; self.move_all(id, o); self.said.names.remove(&id); return Ok(o); }
        self.said.names.insert(id, name.into());
        Ok(id)
    }
    /// Takes the name away: the faces are strangers again.
    pub fn unname(&mut self, name: &str) {
        let ids: Vec<u32> = self.said.names.iter().filter(|(_, n)| same_name(n, name)).map(|x| *x.0).collect();
        for id in ids { self.said.names.remove(&id); self.said.is.retain(|_, g| *g != id); }
    }
    pub fn rename(&mut self, old: &str, new: &str) -> bool {
        let mut any = false;
        for n in self.said.names.values_mut() { if same_name(n, old) && n != new { *n = new.into(); any = true; } }
        any
    }
    /// `b` is the same person as `a`, or is not.
    pub fn same(&mut self, a: u32, b: u32, yes: bool) -> R<()> {
        self.there(b)?;
        let a = self.keep(a)?;
        if yes {
            let b = self.keep(b)?;
            self.said.hidden.remove(&b);
            self.said.names.remove(&b);
            self.move_all(b, a);
        } else {
            let b = self.keep(b)?;
            // It has no name, and it must stay the group it is, or the question would come again.
            self.said.apart.insert((a.min(b), a.max(b)));
            self.groups.ask.retain(|(x, y, _)| (*x.min(y), *x.max(y)) != (a.min(b), a.max(b)));
        }
        Ok(())
    }
    /// These photos do not show this person.
    pub fn not(&mut self, id: u32, keys: &HashSet<String>) {
        for f in self.faces(id) {
            if !keys.contains(key_of(&f)) { continue; }
            self.groups.of.remove(&f);
            self.said.is.remove(&f);
            let v = self.said.not.entry(f).or_default();
            if !v.contains(&id) { v.push(id); }
        }
    }
    pub fn hide(&mut self, id: u32, on: bool) -> R<()> {
        let id = self.keep(id)?;
        if on { self.said.hidden.insert(id); } else { self.said.hidden.remove(&id); }
        Ok(())
    }
}

// ---- Sorting them anew ----

/// Puts every face into its group, with what he said in mind. A group of strangers keeps its number as long as most of it is the same.
pub fn sort(seen: &HashMap<String, Vec<Kept>>, said: &Said, was: &Groups) -> Groups {
    let mut names: Vec<(String, &Kept)> = seen.iter().flat_map(|(k, f)| f.iter().enumerate().map(move |(n, f)| (format!("{k}:{n}"), f))).collect();
    names.sort_by(|a, b| a.0.cmp(&b.0));
    let who: Vec<Vec<i8>> = names.iter().map(|x| x.1.who()).collect();
    let ones: Vec<One> = names.iter().zip(&who).map(|((n, f), w)| One { who: w, good: f.g, is: said.is.get(n).copied(), not: said.not.get(n).map_or(&[], |v| v) }).collect();
    let known: HashSet<u32> = said.names.keys().chain(&said.hidden).copied().chain(said.apart.iter().flat_map(|(a, b)| [*a, *b])).collect();
    let g = group::group(&ones, &known, &said.apart.iter().copied().collect(), FREE);
    // The numbers from before, for the groups that nobody spoke about: the largest share wins.
    let mut share: HashMap<(u32, u32), usize> = HashMap::new();
    for ((n, _), new) in names.iter().zip(&g.of) { if let (Some(new), Some(old)) = (new, was.of.get(n)) && *new >= FREE && *old >= FREE { *share.entry((*new, *old)).or_default() += 1; } }
    let mut share: Vec<_> = share.into_iter().collect();
    share.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let (mut to, mut used) = (HashMap::new(), HashSet::new());
    for ((new, old), _) in share { if !to.contains_key(&new) && used.insert(old) { to.insert(new, old); } }
    let mut next = was.of.values().copied().max().unwrap_or(0).max(FREE);
    let mut num = |g: u32| if g < FREE { g } else { *to.entry(g).or_insert_with(|| { next += 1; next }) };
    Groups { of: names.iter().zip(&g.of).filter_map(|((n, _), g)| Some((n.clone(), num((*g)?)))).collect(), ask: g.ask.iter().map(|(a, b, l)| (num(*a), num(*b), *l)).collect(), rev: said.rev }
}

/// Saves new groups, unless he said something while they were made.
pub fn keep_groups(dir: &Path, g: &Groups) -> R<bool> {
    let _one = lock(dir)?;
    if said(dir)?.rev != g.rev { return Ok(false); }
    save(dir, "groups.json", g)?;
    Ok(true)
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn tmp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("life-os-faces-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }
    /// A made-up face of person `p`.
    pub fn kept(p: u32, n: u32) -> Kept {
        let rnd = |k: u32| (((k.wrapping_mul(0x9E37_79B9) ^ (k >> 7).wrapping_mul(0x85EB_CA6B)).wrapping_mul(0xC2B2_AE35)) >> 24) as f32 - 127.5;
        let v: Vec<f32> = (0..LEN as u32).map(|i| rnd(p * 1000 + i) + 0.6 * rnd(p * 1000 + 77_000 + n * 131 + i)).collect();
        Kept::from(&Face { at: [0.1, 0.1, 0.2, 0.2], good: 0.7, who: super::super::find::small(&v) })
    }
    fn key(n: u32) -> String { format!("{n:016x}") }
    /// Nine photos: three people, one after another.
    fn nine() -> Vec<(String, Vec<Kept>)> { (0..9).map(|n| (key(n), vec![kept(n % 3, n)])).collect() }
    fn book(d: &Path) -> Book { let s = said(d).unwrap(); let g = sort(&seen(d), &s, &groups(d)); assert!(keep_groups(d, &g).unwrap()); Book::open(d).unwrap() }
    fn of(b: &Book, n: u32) -> u32 { b.groups.of[&format!("{}:0", key(n))] }

    #[test]
    fn the_lock_of_a_folder_is_opened_once() {
        let (a, b) = (tmp("lock"), tmp("lock-2"));
        drop(lock(&a).unwrap());
        assert_eq!(opened(&a), opened(&a), "the background asks every few seconds, for days");
        assert_ne!(opened(&a), opened(&b));
    }

    #[test]
    fn a_name_stays_with_its_faces() {
        let d = tmp("name");
        add(&d, &nine()).unwrap();
        let mut b = book(&d);
        let mum = b.name(of(&b, 0), "Mum").unwrap();
        b.save(&d).unwrap();
        // More photos come, and all is sorted anew.
        add(&d, &(9..15).map(|n| (key(n), vec![kept(n % 3, n)])).collect::<Vec<_>>()).unwrap();
        let mut b = book(&d);
        assert_eq!((b.faces(mum).len(), b.said.names[&mum].as_str()), (5, "Mum"));
        // "Not this person" takes one out, for good.
        b.not(mum, &HashSet::from([key(3)]));
        b.save(&d).unwrap();
        let mut b = book(&d);
        assert!(b.faces(mum).len() == 4 && b.groups.of.get(&format!("{}:0", key(3))) != Some(&mum));
        // The same name for another group: one person.
        let two = of(&b, 1);
        assert_eq!(b.name(two, "mum").unwrap(), mum);
        b.save(&d).unwrap();
        assert_eq!(book(&d).faces(mum).len(), 9);
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn strangers_keep_their_number_and_the_hidden_stay_hidden() {
        let d = tmp("numbers");
        add(&d, &nine()).unwrap();
        let b = book(&d);
        let was = [0, 1, 2].map(|n| of(&b, n));
        add(&d, &[(key(20), vec![kept(1, 20)])]).unwrap();
        let mut b = book(&d);
        assert_eq!([0, 1, 2].map(|n| of(&b, n)), was);
        b.hide(was[1], true).unwrap();
        b.save(&d).unwrap();
        let b = book(&d);
        assert!(b.said.hidden.contains(&of(&b, 20)) && b.said.hidden.len() == 1);
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn two_groups_are_one_person_or_two_for_good() {
        let d = tmp("same");
        add(&d, &nine()).unwrap();
        let mut b = book(&d);
        let (x, y, z) = (of(&b, 0), of(&b, 1), of(&b, 2));
        let sam = b.name(x, "Sam").unwrap();
        b.same(sam, y, true).unwrap();
        b.same(sam, z, false).unwrap();
        b.save(&d).unwrap();
        let b = book(&d);
        assert_eq!((of(&b, 1), b.faces(sam).len()), (sam, 6));
        assert!(b.said.apart.len() == 1 && of(&b, 2) != sam);
        assert!(Book::open(&d).unwrap().same(sam, 424_242, true).is_err(), "a group that is gone");
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_hidden_photo_leaves_no_trace() {
        let d = tmp("trace");
        add(&d, &nine()).unwrap();
        let mut b = book(&d);
        b.name(of(&b, 0), "Mum").unwrap();
        b.not(1, &HashSet::from([key(3)]));
        b.save(&d).unwrap();
        only(&d, &|k| k != key(0) && k != key(3)).unwrap();
        for f in ["seen.jsonl", "groups.json", "said.json"] { let t = fs::read_to_string(d.join(f)).unwrap(); assert!(!t.contains(&key(0)) && !t.contains(&key(3)) && t.contains(&key(6)), "{f}"); }
        assert_eq!(seen(&d).len(), 7);
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_line_cut_off_by_a_power_cut_costs_one_photo() {
        let d = tmp("cut");
        add(&d, &nine()[..2]).unwrap();
        let f = d.join("seen.jsonl");
        let t = fs::read_to_string(&f).unwrap();
        fs::write(&f, &t[..t.len() - 20]).unwrap();
        add(&d, &nine()[2..3]).unwrap();
        assert_eq!(seen(&d).len(), 2);
        // Names that cannot be read are never written over.
        fs::write(d.join("said.json"), "{broken").unwrap();
        assert!(Book::open(&d).is_err() && only(&d, &|_| false).is_err());
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn what_he_said_while_they_were_sorted_is_not_lost() {
        let d = tmp("while");
        add(&d, &nine()).unwrap();
        let mut b = book(&d);
        let late = sort(&seen(&d), &b.said, &b.groups);
        let mum = b.name(of(&b, 0), "Mum").unwrap();
        b.save(&d).unwrap();
        assert!(!keep_groups(&d, &late).unwrap());
        assert_eq!(Book::open(&d).unwrap().faces(mum).len(), 3);
        // Without the name they are strangers again.
        let mut b = Book::open(&d).unwrap();
        b.unname("mum");
        b.save(&d).unwrap();
        assert!(b.said.is.is_empty() && of(&book(&d), 0) >= FREE);
        fs::remove_dir_all(&d).unwrap();
    }
}
