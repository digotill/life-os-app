//! The faces in his photos, for the page People. It all happens on this computer: `models.rs` gets two small models once, `pic.rs` opens a
//! photo, `find.rs` finds the faces in it, `group.rs` puts the faces of one person together, `book.rs` keeps it with the names he gives,
//! `run.rs` does the work in the background.
//!
//! - A face is private. What is known about it stands in `%LOCALAPPDATA%\LifeOSDesktop\faces`, never in OneDrive, and one button deletes it.
//! - A photo behind the PIN is never looked at, and hiding one takes its faces away (hide.rs calls `forget`).
//! - The birthday, the gifts and the note of a person are not here but in people.md, see life.rs. The name ties the two together.

mod book;
pub(crate) use book::rekey;
pub(crate) mod find;
mod group;
pub(crate) mod models;
pub(crate) mod pic;
pub(crate) mod run;

pub use run::start;
pub(crate) use run::{scan, tidy};

use crate::library::{key_ok, text, thumbs_dir, with_thumbs, Clip};
use book::Book;
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::fs;

type R<T> = Result<T, String>;

/// A stranger is shown from so many photos on, and so many of them at once.
const SHOWN: (usize, usize) = (3, 60);

pub(crate) fn dir() -> PathBuf { thumbs_dir().with_file_name("faces") }

#[derive(Serialize)]
pub struct State { on: bool, #[serde(flatten)] now: run::Now }

/// Somebody in the photos. `name` is empty for a stranger.
#[derive(Serialize, Debug, PartialEq, Clone)]
pub struct Who { pub id: u32, pub name: String, pub photos: usize, /** the face that shows best */ pub face: String }

#[derive(Serialize, Debug, PartialEq)]
pub struct Page { pub people: Vec<Who>, /** nobody said who they are */ pub strangers: Vec<Who>, /** "is this the same person?", the likeliest first */ pub ask: Vec<(Who, Who)>, pub hidden: Vec<Who> }

/// Every group with its best face, the one with the most photos first.
fn everyone(b: &Book, seen: &HashMap<String, Vec<book::Kept>>) -> Vec<Who> {
    let mut all: HashMap<u32, (HashSet<&str>, f32, &str)> = HashMap::new();
    for (face, id) in &b.groups.of {
        let key = book::key_of(face);
        let Some(f) = face[key.len()..].strip_prefix(':').and_then(|n| n.parse::<usize>().ok()).and_then(|n| seen.get(key)?.get(n)) else { continue };
        let one = all.entry(*id).or_insert_with(|| (HashSet::new(), -1.0, ""));
        one.0.insert(key);
        if f.g > one.1 || (f.g == one.1 && face.as_str() < one.2) { (one.1, one.2) = (f.g, face); }
    }
    let mut out: Vec<Who> = all.into_iter().map(|(id, (keys, _, face))| Who { id, name: b.said.names.get(&id).cloned().unwrap_or_default(), photos: keys.len(), face: face.into() }).collect();
    out.sort_by(|a, b| b.photos.cmp(&a.photos).then(a.id.cmp(&b.id)));
    out
}

fn page(dir: &Path) -> R<Page> {
    let b = Book::open(dir)?;
    let everyone = everyone(&b, &book::seen(dir));
    let by: HashMap<u32, &Who> = everyone.iter().map(|w| (w.id, w)).collect();
    let who = |id: u32| by.get(&id).map(|w| (*w).clone());
    let named = |id: &u32| b.said.names.contains_key(id);
    let ask = b.groups.ask.iter().filter(|(x, y, _)| named(x) != named(y) && !b.said.hidden.contains(x) && !b.said.hidden.contains(y))
        .filter_map(|(x, y, _)| { let (x, y) = if named(x) { (x, y) } else { (y, x) }; Some((who(*x)?, who(*y)?)) }).filter(|(_, y)| y.photos > 1).take(6).collect();
    let (hidden, rest): (Vec<_>, Vec<_>) = everyone.into_iter().partition(|w| b.said.hidden.contains(&w.id));
    let (people, mut strangers): (Vec<_>, Vec<_>) = rest.into_iter().partition(|w| !w.name.is_empty());
    strangers.retain(|w| w.photos >= SHOWN.0);
    strangers.truncate(SHOWN.1);
    Ok(Page { people, strangers, ask, hidden })
}

/// The photos of everyone with a name, by their keys, for the search of Photos. Somebody hidden is left out.
#[derive(Serialize, Debug, PartialEq)]
pub struct Named { #[serde(flatten)] who: Who, keys: Vec<String> }

fn named(dir: &Path) -> R<Vec<Named>> {
    let (people, b) = (page(dir)?.people, Book::open(dir)?);
    let mut by: HashMap<u32, HashSet<&str>> = HashMap::new();
    for (face, id) in &b.groups.of { by.entry(*id).or_default().insert(book::key_of(face)); }
    Ok(people.into_iter().map(|who| { let mut keys: Vec<String> = by.get(&who.id).into_iter().flatten().map(|k| (*k).into()).collect(); keys.sort(); Named { who, keys } }).collect())
}

/// The photos that show somebody, and nobody with a name. `looked` photos were looked at, `named` people have a name.
#[derive(Serialize, Debug, PartialEq)]
pub struct Strangers { on: bool, looked: usize, named: usize, keys: Vec<String> }

fn strangers(dir: &Path) -> R<Strangers> {
    let (b, seen) = (Book::open(dir)?, book::seen(dir));
    let known: HashSet<&str> = b.groups.of.iter().filter(|(_, id)| b.said.names.contains_key(id)).map(|(face, _)| book::key_of(face)).collect();
    let mut keys: Vec<String> = seen.iter().filter(|(k, f)| !f.is_empty() && !known.contains(k.as_str())).map(|(k, _)| k.clone()).collect();
    keys.sort();
    Ok(Strangers { on: run::on(dir), looked: seen.len(), named: b.said.names.len(), keys })
}

/// Somebody in one photo. `name` is empty for a stranger.
#[derive(Serialize, Debug, PartialEq)]
pub struct Here { id: u32, name: String, face: String }

/// Who is in a photo, the largest face first. Somebody hidden is left out, and a face that nobody could tell.
fn here(b: &Book, key: &str) -> Vec<Here> {
    let mut had = HashSet::new();
    (0..200).map(|n| format!("{key}:{n}")).filter_map(|face| Some((*b.groups.of.get(&face)?, face))).filter(|(id, _)| !b.said.hidden.contains(id) && had.insert(*id))
        .map(|(id, face)| Here { id, name: b.said.names.get(&id).cloned().unwrap_or_default(), face }).collect()
}

/// Changes the book with its lock held. Gives the count it has then: Undo works as long as it is still that one.
fn change<T>(dir: &Path, f: impl FnOnce(&mut Book) -> R<T>) -> R<(T, u32)> {
    let _one = book::lock(dir)?;
    let mut b = Book::open(dir)?;
    let was = (b.said.clone(), b.groups.clone());
    let done = f(&mut b)?;
    b.save(dir)?;
    *BACK.lock().unwrap_or_else(|e| e.into_inner()) = Some((b.said.rev, was.0, was.1));
    Ok((done, b.said.rev))
}
static BACK: Mutex<Option<(u32, book::Said, book::Groups)>> = Mutex::new(None);

/// These photos have another key now. Undo knows only the old ones, and would take away what was said of them: it ends.
fn other_keys(pairs: &[(String, String)]) {
    let mut last = BACK.lock().unwrap_or_else(|e| e.into_inner());
    let old: HashSet<&str> = pairs.iter().map(|p| p.0.as_str()).collect();
    if last.as_ref().is_some_and(|(_, s, g)| s.is.keys().chain(s.not.keys()).chain(g.of.keys()).any(|f| old.contains(book::key_of(f)))) { *last = None; }
}

fn back(dir: &Path, rev: u32) -> R<()> {
    const LATE: &str = "Something else changed since. Nothing was taken back.";
    let _one = book::lock(dir)?;
    let mut b = Book::open(dir)?;
    let mut last = BACK.lock().unwrap_or_else(|e| e.into_inner());
    if b.said.rev != rev || last.as_ref().is_none_or(|l| l.0 != rev) { return Err(LATE.into()); }
    let (_, said, groups) = last.take().ok_or(LATE)?;
    // Photos that were hidden meanwhile do not come back with it.
    let seen = book::seen(dir);
    let there = |f: &String| seen.contains_key(book::key_of(f));
    b = Book { said, groups };
    b.said.is.retain(|f, _| there(f));
    b.said.not.retain(|f, _| there(f));
    b.groups.of.retain(|f, _| there(f));
    b.said.rev = rev;
    b.save(dir)
}

/// Photos were hidden or went: their faces go too. `thumbs` stands beside the folder of the faces.
pub(crate) fn forget(thumbs: &Path, keys: &HashSet<&str>) {
    let d = thumbs.with_file_name("faces");
    if !d.is_dir() { return; }
    let _one = book::lock(&d);
    let _ = book::only(&d, &|k| !keys.contains(k));
    // Undo must not know them any more either.
    if let Some((_, s, g)) = BACK.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        let there = |f: &String| !keys.contains(book::key_of(f));
        s.is.retain(|f, _| there(f));
        s.not.retain(|f, _| there(f));
        g.of.retain(|f, _| there(f));
    }
}

/// A person has a new name in people.md.
pub(crate) fn renamed(old: &str, new: &str) {
    let d = dir();
    if !d.join("said.json").is_file() || old == new { return; }
    if Book::open(&d).is_ok_and(|mut b| b.rename(old, new)) { let _ = change(&d, |b| { b.rename(old, new); Ok(()) }); }
}

/// The small picture of a face: made when it is asked for, beside the small copies of the photos and under the key of its photo.
fn face_file(dir: &Path, thumbs: &Path, face: &str, library: &dyn Fn(&str) -> Option<Clip>) -> R<PathBuf> {
    let (key, n) = face.split_once(':').filter(|(k, n)| key_ok(k) && n.len() < 4 && n.bytes().all(|b| b.is_ascii_digit())).ok_or("Bad face")?;
    let out = thumbs.join(format!("{key}-face-{n}.jpg"));
    if out.is_file() { return Ok(out); }
    const GONE: &str = "That photo is not there any more";
    let at = book::seen_in(dir, key).and_then(|f| f.get(n.parse::<usize>().ok()?).map(|f| f.b)).ok_or(GONE)?;
    let c = library(key).ok_or(GONE)?;
    let part = crate::previews::part_of(&out);
    let half = part.with_extension("look.jpg");
    let jpg = crate::review::with_com(|| pic::open(&c, thumbs, &half).and_then(|p| pic::cut(&p, at))).ok_or("That photo cannot be opened")?;
    fs::write(&part, jpg).map_err(|e| e.to_string())?;
    crate::previews::put(&part, &out)?;
    // Hidden while it was made: it goes too.
    if !Path::new(&c.path).is_file() { let _ = fs::remove_file(&out); return Err(GONE.into()); }
    crate::hide::kept(key, &out)?;
    Ok(out)
}

/// Deletes all that is known about faces. The two models stay, there is nothing of him in them.
fn clear(dir: &Path, thumbs: &Path) -> R<()> {
    *BACK.lock().unwrap_or_else(|e| e.into_inner()) = None;
    if dir.is_dir() {
        let _one = book::lock(dir)?;
        let _ = fs::remove_file(dir.join("on")); // the work stops
        for e in fs::read_dir(dir).map_err(|e| e.to_string())?.flatten() { crate::previews::patient(|| fs::remove_file(e.path())).map_err(|e| format!("Not all of it could be deleted. {e}"))?; }
        let _ = fs::remove_dir(dir);
    }
    no_pictures(thumbs);
    Ok(())
}
fn no_pictures(thumbs: &Path) {
    for e in fs::read_dir(thumbs).into_iter().flatten().flatten() {
        if e.file_name().to_string_lossy().get(16..).is_some_and(|n| n.starts_with("-face-")) { let _ = fs::remove_file(e.path()); }
    }
}

/// This finder has looked at photos here.
fn begun(dir: &Path) -> bool { fs::read_to_string(dir.join("model")).is_ok_and(|m| m == models::name()) && dir.join("seen.jsonl").is_file() }
/// The photos that this finder looked at. Only the first letters of each line are read: the file has some 30 MB.
pub(crate) fn keys(dir: &Path) -> HashSet<String> {
    if !begun(dir) { return HashSet::new(); }
    fs::read_to_string(dir.join("seen.jsonl")).unwrap_or_default().lines().filter(|l| l.ends_with('}')).filter_map(|l| Some(l.strip_prefix("{\"k\":\"")?.get(..16)?.into())).collect()
}

#[tauri::command(async)]
pub fn faces_state() -> State { let d = dir(); State { on: run::on(&d), now: run::now(&d) } }

#[tauri::command(async)]
pub fn faces_clear() -> R<()> { clear(&dir(), &thumbs_dir()) }

#[tauri::command(async)]
pub fn faces_page() -> R<Page> { page(&dir()) }

#[tauri::command(async)]
pub fn faces_photos(app: tauri::AppHandle, id: u32) -> R<Vec<Clip>> {
    let b = Book::open(&dir())?;
    let faces = b.faces(id);
    let keys: HashSet<&str> = faces.iter().map(|f| book::key_of(f)).collect();
    let list = crate::photos::kept_library(false).ok_or("Your photos could not be read.")?;
    crate::photos::allow(&app);
    let t = thumbs_dir();
    Ok(with_thumbs(list.into_iter().filter(|c| keys.contains(c.key.as_str())).collect(), &t, &crate::previews::there(&t)))
}

#[tauri::command(async)]
pub fn faces_in(key: String) -> R<Vec<Here>> { Ok(here(&Book::open(&dir())?, &key)) }
/// One group, also when it is too small for the page: he pressed its face on a photo.
#[tauri::command(async)]
pub fn faces_who(id: u32) -> R<Option<Who>> { let d = dir(); Ok(everyone(&Book::open(&d)?, &book::seen(&d)).into_iter().find(|w| w.id == id)) }

/// Where the small picture of a face is.
#[tauri::command(async)]
pub fn faces_face(app: tauri::AppHandle, face: String) -> R<String> {
    let t = thumbs_dir();
    // The faces of a page are asked for at once: they share one list, which goes with the last of them.
    static LIST: Mutex<std::sync::Weak<Vec<Clip>>> = Mutex::new(std::sync::Weak::new());
    let list = std::cell::OnceCell::new();
    let f = face_file(&dir(), &t, &face, &|k| {
        let all = list.get_or_init(|| {
            let mut last = LIST.lock().unwrap_or_else(|e| e.into_inner());
            let all = last.upgrade().unwrap_or_else(|| std::sync::Arc::new(crate::photos::kept_library(false).unwrap_or_default()));
            *last = std::sync::Arc::downgrade(&all);
            all
        });
        all.iter().find(|c| c.key == k).cloned()
    })?;
    let _ = tauri::Manager::asset_protocol_scope(&app).allow_file(&f);
    Ok(text(&f))
}

/// He says who it is. Somebody new gets a line in people.md first. Gives the number of the group and the count for Undo.
#[tauri::command(async)]
pub fn faces_name(id: u32, name: String) -> R<(u32, u32)> {
    Book::open(&dir())?.there(id)?; // before a new line in people.md
    let name = crate::life::known_as(&name)?;
    change(&dir(), |b| b.name(id, &name))
}
#[tauri::command(async)]
pub fn faces_same(a: u32, b: u32, yes: bool) -> R<u32> { change(&dir(), |x| x.same(a, b, yes)).map(|x| x.1) }
/// These photos do not show this person.
#[tauri::command(async)]
pub fn faces_not(id: u32, keys: Vec<String>) -> R<u32> { change(&dir(), |b| { b.not(id, &keys.into_iter().collect()); Ok(()) }).map(|x| x.1) }
#[tauri::command(async)]
pub fn faces_hide(id: u32, on: bool) -> R<u32> { change(&dir(), |b| b.hide(id, on)).map(|x| x.1) }
/// The person was deleted: the faces are strangers again.
#[tauri::command(async)]
pub fn faces_unname(name: String) -> R<u32> { change(&dir(), |b| { b.unname(&name); Ok(()) }).map(|x| x.1) }
#[tauri::command(async)]
pub fn faces_back(rev: u32) -> R<()> { back(&dir(), rev) }
#[tauri::command(async)]
pub fn faces_named() -> R<Vec<Named>> { named(&dir()) }
#[tauri::command(async)]
pub fn faces_strangers() -> R<Strangers> { strangers(&dir()) }

#[cfg(test)]
mod tests {
    use super::*;
    use book::tests::{kept, tmp};

    /// Not the keys of the tests in book.rs: a photo that gets another key there ends the one Undo.
    fn key(n: u32) -> String { format!("{:016x}", 0xface_0000 + n) }
    /// Twelve photos: three people with four each. Sorted.
    fn filled(name: &str) -> PathBuf {
        let d = tmp(name).join("faces");
        fs::create_dir_all(&d).unwrap();
        book::add(&d, &(0..12).map(|n| (key(n), vec![kept(n % 3, n)])).collect::<Vec<_>>()).unwrap();
        run::sort(&d).unwrap();
        d
    }

    /// One test: Undo is one for the whole program.
    #[test]
    fn a_name_can_be_taken_back_and_a_hidden_photo_never_returns() {
        let d = filled("page");
        let p = page(&d).unwrap();
        assert!(p.people.is_empty() && p.strangers.len() == 3 && p.strangers.iter().all(|w| w.photos == 4 && w.name.is_empty()));
        let (mum, _) = change(&d, |b| b.name(p.strangers[0].id, "Mum")).unwrap();
        let n = named(&d).unwrap();
        assert!(n.len() == 1 && n[0].who.name == "Mum" && n[0].keys.len() == 4 && n[0].keys.iter().all(|k| !k.contains(':')), "{n:?}");
        let b = Book::open(&d).unwrap();
        let (hers, his) = (here(&b, &n[0].keys[0]), here(&b, book::key_of(&b.faces(p.strangers[1].id)[0])));
        assert!(hers.len() == 1 && hers[0].id == mum && hers[0].name == "Mum" && his.len() == 1 && his[0].name.is_empty(), "{hers:?} {his:?}");
        assert!(here(&b, "ffffffffffffffff").is_empty());
        let s = strangers(&d).unwrap();
        assert!(s.named == 1 && s.looked > s.keys.len() && s.keys.len() >= 8 && n[0].keys.iter().all(|k| !s.keys.contains(k)), "{s:?}");
        let q = page(&d).unwrap();
        assert_eq!((q.people[0].name.as_str(), q.people[0].id, q.strangers.len()), ("Mum", mum, 2));
        let (_, rev) = change(&d, |b| { let k = b.faces(mum).iter().map(|f| book::key_of(f).to_string()).take(2).collect(); b.not(mum, &k); Ok(()) }).unwrap();
        assert_eq!(page(&d).unwrap().people[0].photos, 2);
        // A photo of hers goes behind the PIN, then he presses Undo.
        let gone = book::key_of(&Book::open(&d).unwrap().faces(mum)[0]).to_string();
        forget(&d.with_file_name("thumbs"), &HashSet::from([gone.as_str()]));
        back(&d, rev).unwrap();
        assert_eq!(page(&d).unwrap().people[0].photos, 3);
        for e in fs::read_dir(&d).unwrap().flatten() { assert!(!fs::read_to_string(e.path()).unwrap().contains(&gone)); }
        assert!(back(&d, rev).is_err(), "only once");
        // Somebody he does not want to see, and all of it deleted.
        let (_, rev) = change(&d, |b| b.hide(q.strangers[0].id, true)).unwrap();
        assert_eq!((page(&d).unwrap().strangers.len(), page(&d).unwrap().hidden.len()), (1, 1));
        let b = Book::open(&d).unwrap();
        assert!(here(&b, book::key_of(&q.strangers[0].face)).is_empty(), "hidden, so not under the photo");
        let t = d.with_file_name("thumbs");
        fs::create_dir_all(&t).unwrap();
        for f in [format!("{}-face-0.jpg", key(1)), format!("{}.jpg", key(1))] { fs::write(t.join(f), "x").unwrap(); }
        clear(&d, &t).unwrap();
        run::tell(&d, &run::Now::default()); // the look that ran just then says how far it is
        assert!(!d.exists() && fs::read_dir(&t).unwrap().count() == 1 && back(&d, rev).is_err());
        assert!(page(&d).unwrap().strangers.is_empty());
        fs::remove_dir_all(d.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_face_has_a_small_picture_under_the_key_of_its_photo() {
        let d = filled("face");
        let t = d.with_file_name("thumbs");
        fs::create_dir_all(&t).unwrap();
        let f = t.join("photo.jpg");
        fs::write(&f, crate::review::with_com(|| crate::pc::bin::jpeg(&vec![90; 300 * 200 * 3], 300, 200).unwrap())).unwrap();
        let clip = |k: &str| (k == key(4)).then(|| Clip { named: String::new(), game: String::new(), name: String::new(), path: text(&f), size: 0, mtime: 0, key: k.into(), thumb: String::new(), cloud: false, small: false });
        let made = face_file(&d, &t, &format!("{}:0", key(4)), &clip).unwrap();
        assert_eq!(made, t.join(format!("{}-face-0.jpg", key(4))));
        assert!(crate::photos::jpeg_size(&fs::read(&made).unwrap()).is_some());
        for bad in [format!("{}:0", key(5)), format!("{}:9", key(4)), r"..\..\x:0".into(), key(4)] { assert!(face_file(&d, &t, &bad, &clip).is_err(), "{bad}"); }
        assert_eq!(fs::read_dir(&t).unwrap().count(), 3, "the photo, the face and the mark of previews.rs, no half one");
        fs::remove_dir_all(d.parent().unwrap()).unwrap();
    }
}
