//! Photos that are there twice. It looks at every photo once in the background (`run.rs`), from its small copy and the first bytes of the
//! file, and downloads nothing. `look.rs` says whether two are the same picture, `sort.rs` makes the groups and picks the best one.
//!
//! - The same picture: one stays, the others can go with one press. The press for all takes only those where nothing at all is lost.
//! - The same shot in other colours, such as black and white: shown beside each other, nothing is chosen, and the press for all leaves them.
//! - Nearly the same, such as a burst: shown beside each other, and nothing is chosen.
//! - Nothing goes without his press, all goes to the bin of Life OS, and Undo brings it back.
//!
//! What is known stands in `%LOCALAPPDATA%\LifeOSDesktop\doubles`, by the key of a photo and never with its name:
//!   looks.jsonl  what each photo says of itself
//!   pairs.jsonl  what a closer look at two of them said
//!   groups4.json the groups. The 4: what may go by itself is another rule since 19.2.1, so older lists do not count. A photo that is gone falls out when they are read
//!   no.json      groups he wants to keep as they are
//! A photo behind the PIN is never looked at, and hiding one takes it out of all four (hide.rs calls `forget`).

mod look;
mod run;
mod sort;

pub use run::start;

use crate::faces::run::{now, Now};
use crate::library::{mtime, rel, text, thumb_key, thumbs_dir, with_thumbs, Clip};
use crate::notes::{lock_named, take, write_atomic, Saving};
use look::{Is, Seen};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use sort::Groups;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

type R<T> = Result<T, String>;

const LOOKS: &str = "looks.jsonl";
const PAIRS: &str = "pairs.jsonl";
const GROUPS: &str = "groups4.json";

pub(crate) fn dir() -> PathBuf { thumbs_dir().with_file_name("doubles") }

fn lock(dir: &Path) -> R<Saving> {
    take(lock_named(&format!("Local\\LifeOSDesktop-doubles-{}", dir.to_string_lossy().replace('\\', "/").to_lowercase())), 20_000).ok_or("The search for doubles is busy. Try again in a moment.".into())
}

/// A closer look at two photos. The last line about two of them counts. `asked`: also whether one is the other with a filter.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
struct Pair { a: String, b: String, is: Is, #[serde(default)] asked: bool }

// ---- The files ----

/// One thing in each line. A line that a power cut left half written is skipped.
fn lines<T: DeserializeOwned>(f: &Path) -> Vec<T> { fs::read(f).map(|b| b.split(|c| *c == b'\n').filter_map(|l| serde_json::from_slice(l).ok()).collect()).unwrap_or_default() }
fn json<T: Serialize>(l: &[T]) -> R<Vec<u8>> { let mut b = vec![]; for x in l { serde_json::to_writer(&mut b, x).map_err(|e| e.to_string())?; b.push(b'\n'); } Ok(b) }
/// Adds lines at the end. The empty one first ends a line that was cut off. The lock is held.
fn add<T: Serialize>(f: &Path, l: &[T]) -> R<()> {
    if l.is_empty() { return Ok(()); }
    let b = [b"\n".to_vec(), json(l)?].concat();
    fs::OpenOptions::new().append(true).create(true).open(f).and_then(|mut f| f.write_all(&b)).map_err(|e| e.to_string())
}
fn whole<T: Serialize>(f: &Path, l: &[T]) -> R<()> { let b = json(l)?; crate::notes::write_whole(f, |to| to.write_all(&b).map_err(|e| e.to_string())) }

fn read<T: DeserializeOwned + Default>(f: &Path) -> T { fs::read(f).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }
fn groups(dir: &Path) -> Groups { read(&dir.join(GROUPS)) }
fn save_groups(dir: &Path, g: &Groups) -> R<()> { write_atomic(&dir.join(GROUPS), &serde_json::to_string(g).map_err(|e| e.to_string())?) }
fn wanted(dir: &Path) -> Vec<Vec<String>> { read(&dir.join("no.json")) }

/// Forgets photos: `there` says which stay. The lock is held.
fn only(dir: &Path, there: &dyn Fn(&str) -> bool) -> R<()> {
    let (mut l, mut p): (Vec<Seen>, Vec<Pair>) = (lines(&dir.join(LOOKS)), lines(&dir.join(PAIRS)));
    let was = (l.len(), p.len());
    l.retain(|s| there(&s.k));
    p.retain(|p| there(&p.a) && there(&p.b));
    if l.len() != was.0 { whole(&dir.join(LOOKS), &l)?; }
    if p.len() != was.1 { whole(&dir.join(PAIRS), &p)?; }
    let mut g = groups(dir);
    if g.only(there) { save_groups(dir, &g)?; }
    let mut no = wanted(dir);
    let had = no.clone();
    for n in &mut no { n.retain(|k| there(k)); }
    no.retain(|n| n.len() > 1);
    if no != had { write_atomic(&dir.join("no.json"), &serde_json::to_string(&no).map_err(|e| e.to_string())?)?; }
    Ok(())
}

/// Photos were hidden. `thumbs` stands beside the folder of this.
pub(crate) fn forget(thumbs: &Path, keys: &HashSet<&str>) {
    let d = thumbs.with_file_name("doubles");
    if !d.is_dir() { return; }
    let _one = lock(&d);
    let _ = only(&d, &|k| !keys.contains(k));
}

// ---- What the page shows ----

/// One photo of a group. `film` is the moving part of a live photo. `stays`: a clean of the whole part leaves it.
#[derive(Serialize, Clone, Debug)]
pub struct Item { #[serde(flatten)] pub clip: Clip, pub w: u32, pub h: u32, pub film: String, pub stays: bool }
/// The best one comes first. `sure`: nothing is lost when the others go. Else `loses` says what only another one has: "film", "day",
/// "place", "part" when a small part is another one, "edit" when one is an edited copy, "size" when one lies in the cloud and its size
/// is not known, "first" when a HEIC would go for another kind, or "more" when a copy is the larger file.
#[derive(Serialize, Clone, Debug)]
pub struct Same { pub items: Vec<Item>, pub sure: bool, pub loses: String }
#[derive(Serialize, Default, Debug)]
pub struct List { pub same: Vec<Same>, pub near: Vec<Vec<Item>>, pub colour: Vec<Vec<Item>> }

/// The folders all this works in. A test has its own.
struct Here { dir: PathBuf, home: crate::hide::Home, od: PathBuf }
impl Here { fn now() -> Self { Self { dir: dir(), home: crate::hide::Home::here(), od: crate::library::onedrive() } } }

/// The photos of these keys that are still there as they were, each with its film.
fn there(library: &[Clip], keys: &HashSet<&str>) -> HashMap<String, (Clip, Option<Clip>)> {
    let same = |c: &Clip| fs::metadata(&c.path).is_ok_and(|m| thumb_key(&text(Path::new(&c.path)), m.len(), mtime(&m)) == c.key);
    sort::things(library).into_iter().filter(|(c, _)| keys.contains(c.key.as_str()) && same(c)).map(|(c, f)| (c.key.clone(), (c.clone(), f.filter(|f| Path::new(&f.path).is_file()).cloned()))).collect()
}

fn list(h: &Here, library: &[Clip]) -> List {
    let g = groups(&h.dir);
    let keys: HashSet<&str> = g.keys().collect();
    if keys.is_empty() { return List::default(); }
    let there = there(library, &keys);
    let has = crate::previews::there(&h.home.thumbs);
    let seen: HashMap<String, Seen> = lines::<Seen>(&h.dir.join(LOOKS)).into_iter().filter(|s| keys.contains(s.k.as_str())).map(|s| (s.k.clone(), s)).collect();
    let albums: HashSet<String> = crate::albums::list_in(&h.home.albums).into_iter().flat_map(|a| a.items).map(|i| i.to_lowercase()).collect();
    let own = |c: &Clip| albums.contains(&rel(&h.home.photos, Path::new(&c.path)).to_lowercase());
    let none = Seen::default();
    let no: Vec<HashSet<String>> = wanted(&h.dir).into_iter().map(|n| n.into_iter().collect()).collect();
    let kept = |l: &[String]| no.iter().any(|n| l.iter().all(|k| n.contains(k)));
    let items = |l: &[String], part: Part| -> Vec<Item> {
        let clips: Vec<(Clip, Option<Clip>)> = l.iter().filter_map(|k| there.get(k).cloned()).collect();
        let all: Vec<_> = clips.iter().map(|c| (&c.0, c.1.as_ref(), seen.get(&c.0.key).unwrap_or(&none))).collect();
        let stays = match part { Part::Same => (0..all.len()).map(|i| i == 0).collect(), Part::Colour => all.iter().enumerate().map(|(i, x)| i == 0 || own(x.0)).collect(), Part::Near => sort::stay(&all, &own) };
        let films: Vec<String> = clips.iter().map(|c| c.1.as_ref().map_or(String::new(), |f| f.path.clone())).collect();
        with_thumbs(clips.into_iter().map(|c| c.0).collect(), &h.home.thumbs, &has).into_iter().zip(films).zip(stays).map(|((clip, film), stays)| { let (w, h) = seen.get(&clip.key).map_or((0, 0), |s| (s.w, s.h)); Item { clip, w, h, film, stays } }).collect()
    };
    let same = g.same.iter().filter(|s| !kept(&s.keys)).filter_map(|s| {
        let l = items(&s.keys, Part::Same);
        // The best one went meanwhile: then the next look says which of the others is best.
        (l.len() > 1 && l[0].clip.key == s.keys[0]).then(|| Same { items: l, sure: s.loses.is_empty(), loses: s.loses.clone() })
    }).collect();
    let [near, colour] = [(&g.near, Part::Near), (&g.colour, Part::Colour)].map(|(g, part)| g.iter().filter(|n| !kept(n)).map(|n| items(n, part)).filter(|l| l.len() > 1).collect());
    List { same, near, colour }
}

/// `on` is false while he holds it.
#[derive(Serialize)]
pub struct State { on: bool, #[serde(flatten)] now: Now }

#[tauri::command(async)]
pub fn doubles_state() -> State { let d = dir(); State { on: !run::held(&d), now: now(&d) } }

#[tauri::command(async)]
pub fn doubles_hold(on: bool) -> R<()> {
    let d = dir();
    let f = d.join("held");
    if on { return fs::create_dir_all(&d).and_then(|()| fs::write(f, "")).map_err(|e| e.to_string()); }
    match fs::remove_file(f) { Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()), _ => Ok(()) }
}

#[tauri::command(async)]
pub fn doubles_list() -> R<List> { crate::fault::safe(|| Ok(list(&Here::now(), &crate::photos::kept_library(false).unwrap_or_default()))) }

/// The shots of one moment, only their keys: the wall of Photos shows each lot as one tile. It reads one file, so it is there before the photos.
#[tauri::command(async)]
pub fn doubles_moments() -> Vec<Vec<String>> { groups(&dir()).near }

/// How many can go at once with nothing lost, their bytes, and all groups there are to look at: the card on Photos > Review.
#[tauri::command(async)]
pub fn doubles_count() -> R<(usize, u64, usize)> {
    let l = doubles_list()?;
    let spare = || l.same.iter().filter(|s| s.sure).flat_map(|s| &s.items[1..]);
    Ok((spare().count(), spare().map(|i| i.clip.size).sum(), l.same.len() + l.near.len() + l.colour.len()))
}

/// He wants all of these. `undo` takes that back.
#[tauri::command(async)]
pub fn doubles_keep(keys: Vec<String>, undo: bool) -> R<()> { let d = dir(); let _one = lock(&d)?; keep(&d, keys, undo) }
fn keep(dir: &Path, mut keys: Vec<String>, undo: bool) -> R<()> {
    keys.sort();
    let mut no: Vec<Vec<String>> = crate::notes::listed(&dir.join("no.json"))?;
    no.retain(|n| *n != keys);
    if !undo { no.push(keys); }
    write_atomic(&dir.join("no.json"), &serde_json::to_string(&no).map_err(|e| e.to_string())?)
}

// ---- One press ----

/// Which list a press is about. Of the same picture the one that stays takes the place in the albums; the others are different to the eye, so there
/// it does not.
#[derive(Deserialize, Debug, Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Part { Same, Colour, Near }

#[derive(Deserialize, Debug)]
pub struct Pick { pub keep: String, pub go: Vec<String> }
/// What went. `kept` are the keys in the bin, `added` the albums in which the best one took the place of one that went, and `n` the photos.
#[derive(Serialize, Default, Debug)]
pub struct Cleaned { pub kept: Vec<String>, pub added: Vec<(String, String)>, pub n: usize, pub stayed: usize }

/// Each `go` goes to the bin, when it is in one group with `keep` in that list, and `keep` still lies there.
#[tauri::command(async)]
pub fn doubles_clean(picks: Vec<Pick>, part: Part) -> R<Cleaned> {
    let now = chrono::Local::now();
    clean(&Here::now(), &crate::photos::kept_library(false).unwrap_or_default(), &picks, part, &now.format("%Y-%m-%d").to_string(), &now.format("%H:%M").to_string())
}

fn clean(h: &Here, library: &[Clip], picks: &[Pick], part: Part, day: &str, time: &str) -> R<Cleaned> {
    let _saving = crate::notes::saving();
    let g = groups(&h.dir);
    let lists: Vec<&Vec<String>> = match part { Part::Same => g.same.iter().map(|s| &s.keys).collect(), Part::Colour => g.colour.iter().collect(), Part::Near => g.near.iter().collect() };
    let of: HashMap<&str, usize> = lists.iter().enumerate().flat_map(|(i, l)| l.iter().map(move |k| (k.as_str(), i))).collect();
    let there = there(library, &picks.iter().flat_map(|p| p.go.iter().chain([&p.keep])).map(String::as_str).collect());
    let (mut files, mut heirs, mut done) = (vec![], vec![], Cleaned::default());
    let mut gone: HashSet<&str> = HashSet::new();
    for p in picks {
        let best = there.get(&p.keep).filter(|_| !gone.contains(p.keep.as_str()));
        for k in &p.go {
            let one = there.get(k).filter(|_| *k != p.keep && of.contains_key(k.as_str()) && of.get(k.as_str()) == of.get(p.keep.as_str()));
            // Never the last one: through a link in Photos one file has two paths.
            let Some((best, one)) = best.zip(one).filter(|(a, b)| two_files(Path::new(&a.0.path), Path::new(&b.0.path))) else { done.stayed += 1; continue };
            if !gone.insert(k) { continue; }
            done.n += 1;
            files.extend([Some(&one.0), one.1.as_ref()].into_iter().flatten().map(|c| PathBuf::from(&c.path)));
            if part == Part::Same { heirs.push((rel(&h.home.photos, Path::new(&one.0.path)), rel(&h.home.photos, Path::new(&best.0.path)))); }
        }
    }
    if files.is_empty() { return Err("These photos changed meanwhile. Nothing was deleted.".into()); }
    // An album that shows one of them shows the best one from now on. First that, so no album is ever without the picture.
    let to: HashMap<String, &String> = heirs.iter().map(|(a, b)| (a.to_lowercase(), b)).collect();
    for a in crate::albums::list_in(&h.home.albums) {
        let has: HashSet<String> = a.items.iter().map(|i| i.to_lowercase()).collect();
        let mut new: Vec<String> = a.items.iter().filter_map(|i| to.get(&i.to_lowercase())).filter(|b| !has.contains(&b.to_lowercase())).map(|b| (*b).clone()).collect();
        new.sort();
        new.dedup();
        if new.is_empty() { continue; }
        crate::albums::add_in(&h.home.albums, &a.name, &new)?;
        done.added.extend(new.into_iter().map(|r| (a.name.clone(), r)));
    }
    match crate::library::bin_shown_in(&h.od, &h.home, &h.home.photos, &files, day, time, match part { Part::Same => "deleted in Life OS photos, there twice", Part::Colour => "deleted in Life OS photos, there in other colours", Part::Near => "deleted in Life OS photos, nearly the same as another" }) {
        Ok(kept) => { done.stayed += files.iter().filter(|f| f.is_file()).count(); done.kept = kept; Ok(done) }
        Err(e) => { take_out(&h.home.albums, &done.added)?; Err(e) }
    }
}
/// Whether these are two files, and not one by two paths. When Windows does not say, nothing goes.
fn two_files(a: &Path, b: &Path) -> bool { matches!((fs::canonicalize(a), fs::canonicalize(b)), (Ok(a), Ok(b)) if a != b) }
fn take_out(albums: &Path, added: &[(String, String)]) -> R<()> {
    let mut by: HashMap<&str, Vec<String>> = HashMap::new();
    for (a, r) in added { by.entry(a).or_default().push(r.clone()); }
    by.into_iter().fold(Ok(()), |all, (a, r)| all.and(if albums.join(format!("{a}.md")).is_file() { crate::albums::take_in(albums, a, &r) } else { Ok(()) }))
}

/// Undo of a clean: all of it comes back, and stands in its albums as before. Gives how many stayed in the bin.
#[tauri::command(async)]
pub fn doubles_back(kept: Vec<String>, added: Vec<(String, String)>) -> R<usize> {
    let stayed = crate::recycle::bin_restore_many(kept)?;
    if stayed == 0 { let _saving = crate::notes::saving(); take_out(&crate::albums::albums_dir(), &added)?; }
    Ok(stayed)
}

#[cfg(test)]
mod tests;
