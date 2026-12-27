//! The review of new photos (the page Photos, Review): what a Google Takeout holds waits in `<user folder>\Life OS Desktop review`, on this computer and
//! outside of OneDrive, until he keeps or deletes it. `read.rs` gets the zips ready, `google.rs` knows Google's names, `prints.rs` makes the
//! fingerprints, `book.rs` remembers each thing, `moves.rs` keeps, deletes and hides.
//!
//! The old Camera Roll of OneDrive comes the same way: its photos are copied here, and the folder itself is only read.
//!
//! - What waits here is nowhere else: no command of this module is on the list for the phone (link/table.rs), no file of the folder is served
//!   to one (link/routes.rs), and Search, the assistant and the picture of the day read the library and the data folder, never this one.
//! - No name goes into a log or an error.

mod book;
mod google;
mod moves;
mod prints;
mod read;
mod swap;
#[cfg(test)]
mod tests;

use crate::hide::Home;
use crate::library::{kids, text, thumb_key, thumbs_dir, with_thumbs, Clip};
use crate::photos::Preview;
use book::{is_rel, Book, Thing};
use moves::{Pasts, Undone, Went};
use prints::Prints;
use read::{lock, End, Run, Step};
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Mutex, OnceLock};
use std::thread;
use std::time::Duration;

pub(crate) use prints::{calm, small, with_com};

type R<T> = Result<T, String>;

/// The folder of those whose day nobody knows.
pub const UNDATED: &str = "No date";
/// The name of the waiting folder. A phone gets no file of it.
pub(crate) const FOLDER: &str = "Life OS Desktop review";

/// The folders all this works in. A test has its own.
/// `roll` is the old Camera Roll and `trash` the bin of OneDrive, where what he deleted before may still lie.
pub struct Dirs { wait: PathBuf, zips: PathBuf, roll: PathBuf, trash: PathBuf, small: PathBuf, prints: PathBuf, home: Home }

/// The user's folder, and whether this is a window on a copy of the data (scripts/e2e/launch.sh): its LOCALAPPDATA is not the one of the
/// user. Such a window gets the `home` beside it, so a test never sees the real Downloads or what really waits.
fn home_of(profile: &str, local: &str) -> (PathBuf, bool) {
    let low = |s: &str| format!("{}\\", s.to_lowercase().replace('/', "\\").trim_end_matches('\\'));
    if local.is_empty() || low(local) == low(&format!("{profile}/AppData/Local")) { return (profile.into(), false); }
    (Path::new(local).with_file_name("home"), true)
}

impl Dirs {
    fn here() -> Self {
        let var = |n: &str| std::env::var(n).unwrap_or_default();
        let (profile, copy) = home_of(&var("USERPROFILE"), &var("LOCALAPPDATA"));
        let known = if copy { String::new() } else { crate::pc::storage::places::folder(&windows_sys::Win32::UI::Shell::FOLDERID_Downloads) };
        Self { wait: profile.join(FOLDER), zips: if known.is_empty() { profile.join("Downloads") } else { known.into() }, roll: roll(), trash: crate::library::onedrive().join("_trash"), small: thumbs_dir().with_file_name("review"), prints: prints::file(), home: Home::here() }
    }
}

/// Where phones of before saved their photos. Nothing goes there any more, and nothing in it is ever changed.
pub(crate) fn roll() -> PathBuf { crate::library::onedrive().join(r"02_Files\Pictures\Camera Roll") }

/// A test build that serves its pages without a window (`--link-test`). Only there the commands answer to a page that comes over the link.
static TRIAL: AtomicBool = AtomicBool::new(false);
pub(crate) fn start_test() { TRIAL.store(true, SeqCst); }
pub(crate) fn trial() -> bool { TRIAL.load(SeqCst) }

fn film(path: &str) -> bool { crate::photoadd::film(Path::new(path)) }

/// Files came back from the bin on another page, so the folder is looked at again.
static CHANGED: AtomicBool = AtomicBool::new(false);
pub(crate) fn changed() { CHANGED.store(true, SeqCst); }
pub(crate) fn folder() -> PathBuf { Dirs::here().wait }
pub(crate) fn downloads() -> PathBuf { Dirs::here().zips }

static GOING: AtomicBool = AtomicBool::new(false);
static STOP: AtomicBool = AtomicBool::new(false);
/// How far it is, and why it ended when it did not come to the end.
static STEP: Mutex<(Step, String)> = Mutex::new((Step { zip: 0, of: 0, done: 0, all: 0 }, String::new()));
static PAST: Mutex<Option<Pasts>> = Mutex::new(None);

fn book(d: &Dirs) -> R<&'static Mutex<Book>> {
    static BOOK: OnceLock<Mutex<Book>> = OnceLock::new();
    static OPENING: Mutex<()> = Mutex::new(());
    let _one = lock(&OPENING);
    if let Some(b) = BOOK.get() { return Ok(b); }
    let b = Book::open(&d.wait).map_err(|e| format!("The review could not be read: {}", crate::photoadd::why(&e)))?;
    Ok(BOOK.get_or_init(|| Mutex::new(b)))
}
fn prints_here(d: &Dirs) -> &'static Mutex<Prints> {
    static PRINTS: OnceLock<Mutex<Prints>> = OnceLock::new();
    PRINTS.get_or_init(|| Mutex::new(Prints::load(&d.prints)))
}

// ---- What the page shows ----

/// `zips` files of Google with `bytes` lie in Downloads and were not read yet, `spent` were. `waiting` things wait, `larger` more are in the
/// library already in a smaller size, `have` are there and are not shown, `twice` stood in the zips more than once.
#[derive(Serialize, Default, Debug, PartialEq)]
pub struct State {
    /// Of the old Camera Roll: how many were not looked at yet, and how many of them lie only in the cloud. Those are never downloaded.
    pub roll: usize, pub cloud: usize, /** nothing of it was looked at yet */ pub roll_new: bool,
    pub zips: usize, pub bytes: u64, pub spent: usize, pub freed: u64, pub waiting: usize, pub larger: usize, pub marks: usize, pub have: usize, pub twice: usize, pub bad: usize,
    /// Zips that could not be read, by name.
    pub broken: Vec<String>,
    pub others: usize, pub kinds: Vec<String>, pub going: bool, pub zip: usize, pub of: usize, pub done: usize, pub all: usize, pub why: String,
}

fn state_of(b: &Book, zips: &[read::Zip]) -> State {
    let mut s = State { have: b.have.len(), twice: b.twice, bad: b.bad, others: b.others, kinds: b.kinds.clone(), ..State::default() };
    for z in zips {
        match b.zips.get(&z.key) { None => { s.zips += 1; s.bytes += z.size; } Some((name, _, true)) => s.broken.push(name.clone()), Some(_) => { s.spent += 1; s.freed += z.size; } }
    }
    for t in b.waiting() { match &t.twin { Some(w) if w.sure => s.larger += 1, w => { s.waiting += 1; s.marks += usize::from(w.is_some()); } } }
    s
}

#[tauri::command(async)]
pub fn review_state() -> R<State> {
    let d = Dirs::here();
    let (zips, roll) = (read::zips(&d.zips), read::rolled(&d.roll));
    if zips.is_empty() && roll.is_empty() && !d.wait.is_dir() { return Ok(State::default()); }
    let b = book(&d)?;
    let mut s = { let mut b = lock(b); if CHANGED.swap(false, SeqCst) { b.look(); } State { cloud: roll.iter().filter(|f| f.cloud && !b.is_done(&f.id())).count(), roll: roll.iter().filter(|f| !f.cloud && !b.is_done(&f.id())).count(), roll_new: !roll.iter().any(|f| b.is_done(&f.id())), ..state_of(&b, &zips) } };
    // It was at work when the app was closed.
    if !GOING.load(SeqCst) && d.wait.join(NOTE).is_file() { begin(); }
    s.going = GOING.load(SeqCst);
    let (step, why) = lock(&STEP).clone();
    (s.zip, s.of, s.done, s.all, s.why) = (step.zip, step.of, step.done, step.all, why);
    if s.zips + s.waiting > 0 || s.going { index(); }
    Ok(s)
}

/// One thing on the wall. `pile`: more shots of the same moment have this number, and the sharpest one comes first.
#[derive(Serialize, Debug, PartialEq)]
pub struct Item {
    pub rel: String, pub film: String, pub at: i64, pub size: u64, pub mtime: u64, pub key: String, pub thumb: bool, pub w: u32, pub h: u32, pub dated: bool, pub shot: bool, pub pile: usize,
    /// In the library: one that looks the same, whether it is sure, and whether this one is clearly larger.
    pub twin: Option<book::Twin>,
}
/// `root` is the waiting folder and `small` the one of the small copies.
#[derive(Serialize, Debug)]
pub struct List { pub root: String, pub small: String, pub items: Vec<Item> }

/// A picture of the screen, by its name. An iPhone gives its photos and those the same name, but only those are PNGs.
fn shot(rel: &str) -> bool {
    let low = rel.rsplit('/').next().unwrap_or_default().to_lowercase();
    ["screenshot", "screen shot", "schermafbeelding", "schermopname", "bildschirmfoto", "captura de", "capture d"].iter().any(|w| low.contains(w)) || low.starts_with("img_") && low.ends_with(".png")
}

/// Which of these belong to one moment, 0 for one that stands alone: at most 10 seconds after another one of the pile, and nearly the same
/// picture. The edited copy of a photo is always with it. `all` is in the order of time.
fn piles(all: &[&Thing]) -> Vec<usize> {
    let stem = |t: &Thing| google::parts(&t.rel).0.to_lowercase();
    let (mut of, mut n) = (vec![0usize; all.len()], 0);
    let names: HashMap<String, usize> = all.iter().enumerate().map(|(i, t)| (stem(t), i)).collect();
    let mut join = |of: &mut Vec<usize>, i: usize, j: usize| {
        let was = (of[i], of[j]);
        match was { (0, 0) => { n += 1; of[i] = n; of[j] = n; } (0, p) => of[i] = p, (p, 0) => of[j] = p, (p, q) if p != q => for x in of.iter_mut() { if *x == q { *x = p; } }, _ => {} }
    };
    for i in 0..all.len() {
        if film(&all[i].rel) || !all[i].dated { continue; }
        for j in (0..i).rev().take_while(|j| (all[i].at - all[*j].at).abs() <= 10).take(60) {
            if !film(&all[j].rel) && all[j].dated && all[i].look.far(&all[j].look).is_some_and(|n| n <= prints::ALIKE) { join(&mut of, i, j); break; }
        }
        if let Some(j) = google::edited(&stem(all[i])).and_then(|s| names.get(&s)).copied().filter(|j| *j != i) { join(&mut of, i, j); }
    }
    of
}

fn list_of(b: &Book, small: &HashMap<String, bool>) -> Vec<Item> {
    let mut all: Vec<&Thing> = b.waiting().collect();
    all.sort_by(|a, c| c.dated.cmp(&a.dated).then(c.at.cmp(&a.at)).then_with(|| crate::library::natural(&a.rel, &c.rel)));
    let pile = piles(&all);
    let mut v: Vec<(usize, &Thing)> = pile.into_iter().zip(all).collect();
    // A pile stands where its newest one does, the sharpest first.
    let mut first: HashMap<usize, usize> = HashMap::new();
    for (i, (p, _)) in v.iter().enumerate() { if *p > 0 { first.entry(*p).or_insert(i); } }
    let mut order: Vec<(usize, std::cmp::Reverse<u32>, usize)> = v.iter().enumerate().map(|(i, (p, t))| if *p > 0 { (first[p], std::cmp::Reverse(t.look.sharp), i) } else { (i, std::cmp::Reverse(0), i) }).collect();
    order.sort();
    let mut taken: Vec<Option<(usize, &Thing)>> = v.drain(..).map(Some).collect();
    order.into_iter().filter_map(|(_, _, i)| taken[i].take()).filter_map(|(pile, t)| {
        let (size, mtime) = b.file(&t.rel)?;
        let key = thumb_key(&text(&b.dir.join(&t.rel)), size, mtime);
        let film = if b.file(&t.film).is_some() { t.film.clone() } else { String::new() }; // it may still be in the bin
        Some(Item { rel: t.rel.clone(), film, at: t.at, size, mtime, thumb: small.contains_key(&format!("{key}.jpg")), key, w: t.look.w, h: t.look.h, dated: t.dated, shot: shot(&t.rel), pile, twin: t.twin.clone() })
    }).collect()
}

/// All that waits, newest first, those without a day last.
#[tauri::command(async)]
pub fn review_list(app: tauri::AppHandle) -> R<List> {
    let d = Dirs::here();
    let mut b = lock(book(&d)?);
    b.look();
    let _ = fs::create_dir_all(&d.small);
    for dir in kids(&d.wait).into_iter().filter(|k| k.md.is_dir()).map(|k| k.path).chain([d.small.clone()]) { crate::library::allow(&app, &dir); }
    let items = list_of(&b, &crate::previews::there(&d.small));
    moves::sweep(&d.small, &items.iter().map(|i| i.key.as_str()).collect());
    Ok(List { root: text(&d.wait), small: text(&d.small), items })
}

/// The ones of the library that were in the zips too.
#[tauri::command(async)]
pub fn review_have() -> R<Vec<Clip>> {
    let d = Dirs::here();
    let have: HashSet<String> = lock(book(&d)?).have.iter().cloned().collect();
    let all = crate::photos::scan_library(&d.home.photos).into_iter().filter(|c| have.contains(&book::rel_of(&d.home.photos, &c.path))).collect();
    Ok(with_thumbs(all, &d.home.thumbs, &crate::previews::there(&d.home.thumbs)))
}

/// The one of the library that looks the same, for the large view. `w` is 0 when it lies only in the cloud.
#[derive(Serialize, Debug)]
pub struct Old { #[serde(flatten)] pub clip: Clip, pub w: u32, pub h: u32 }
#[tauri::command(async)]
pub fn review_twin(rel: String) -> R<Old> {
    let d = Dirs::here();
    let twin = lock(book(&d)?).get(&rel).and_then(|t| t.twin.clone()).ok_or("It has no other one")?;
    let p = d.home.photos.join(&twin.rel);
    let k = kids(p.parent().unwrap_or(&p)).into_iter().find(|k| k.path == p).ok_or("That one is not in Photos any more")?;
    let clip = with_thumbs(vec![crate::library::clip(String::new(), &k)], &d.home.thumbs, &crate::previews::there(&d.home.thumbs)).remove(0);
    let (w, h) = prints::size(&clip).unwrap_or_default();
    Ok(Old { clip, w, h })
}

/// The small copy of one that waits, or with `full` a JPEG of the whole picture for a viewer that cannot show it.
pub fn review_small(rel: String, full: bool) -> R<Preview> {
    let d = Dirs::here();
    if !is_rel(&rel) { return Err("That is not in the review".into()); }
    let src = d.wait.join(&rel);
    fs::create_dir_all(&d.small).map_err(|e| e.to_string())?;
    let out = if full {
        let md = fs::metadata(&src).map_err(|_| "That photo is not there any more")?;
        let out = d.small.join(format!("{}-full.jpg", thumb_key(&text(&src), md.len(), crate::library::mtime(&md))));
        if !out.is_file() { crate::photos::make_preview(&src, &out, true, false)?; }
        out
    } else { crate::previews::of(&src, &d.small, false)? };
    let (w, h) = crate::photos::jpeg_size(&fs::read(&out).map_err(|e| e.to_string())?).unwrap_or((0, 0));
    // It was hidden, kept or deleted while its copy was made: no copy of it stays.
    if !src.is_file() { let _ = fs::remove_file(&out); return Err("That photo is not there any more".into()); }
    Ok(Preview { path: text(&out), w, h })
}

// ---- Getting ready ----

/// Lies in the waiting folder while the zips are read, so it goes on after a restart.
const NOTE: &str = "going";

/// Reads the zips on a thread of its own.
fn begin() {
    if GOING.swap(true, SeqCst) { return; }
    STOP.store(false, SeqCst);
    *lock(&STEP) = Default::default();
    let _ = thread::Builder::new().name("review".into()).spawn(|| {
        struct Over;
        impl Drop for Over { fn drop(&mut self) { GOING.store(false, SeqCst); } }
        let _over = Over;
        let d = Dirs::here();
        let Ok(b) = book(&d) else { return };
        let _ = fs::create_dir_all(&d.wait).and_then(|_| fs::write(d.wait.join(NOTE), ""));
        let free = |p: &Path| p.ancestors().find_map(crate::link::upload::free_space);
        let end = Run { d: &d, book: b, prints: prints_here(&d), go: &|| !STOP.load(SeqCst), tell: &|s| lock(&STEP).0 = s, free: &free }.all();
        let _ = fs::remove_file(d.wait.join(NOTE));
        lock(&STEP).1 = match end { End::Done | End::Stopped => String::new(), End::Room(n) => format!("The disk is nearly full. Make {} GB free, then go on.", n.div_ceil(1 << 30)), End::Failed(why) => why };
    });
}

#[tauri::command(async)]
pub fn review_start() -> R<()> { book(&Dirs::here())?; begin(); Ok(()) }

/// Ends after the piece that is being read. What is ready stays.
#[tauri::command]
pub fn review_stop() { STOP.store(true, SeqCst); }

/// Makes the fingerprints of the library, once: slowly, with the least priority, and only while there is something to compare with them.
fn index() {
    static ON: AtomicBool = AtomicBool::new(false);
    if ON.swap(true, SeqCst) { return; }
    let _ = thread::Builder::new().name("photo-prints".into()).spawn(|| {
        prints::calm();
        if !trial() { thread::sleep(Duration::from_secs(20)); }
        let d = Dirs::here();
        let Ok(b) = book(&d) else { return };
        let list = crate::photos::scan_library(&d.home.photos);
        // Something else is going on, such as a film or a game: it waits. With nothing left to look at it ends.
        let go = || loop {
            if !GOING.load(SeqCst) && lock(b).waiting().next().is_none() && read::zips(&d.zips).is_empty() { return false; }
            if trial() || crate::previews::free() { return true; }
            thread::sleep(Duration::from_secs(30));
        };
        let looked = std::cell::Cell::new(None::<std::time::Instant>);
        let now_and_then = || looked.get().is_some_and(|t| t.elapsed() < Duration::from_secs(20)) || { looked.set(Some(std::time::Instant::now())); go() };
        let rest = |took: Duration| if !trial() { thread::sleep(if crate::apps::win::idle() > Duration::from_secs(60) && !crate::apps::win::on_battery() { took / 4 } else { took * 4 }) };
        let share = |c: &Clip, l: prints::Look| { let _ = read::marks(b, c, &l, &d.home.photos); };
        if !prints::all(&list, &d.home.thumbs, prints_here(&d), &d.prints, &now_and_then, &rest, &share) { ON.store(false, SeqCst); }
    });
}

// ---- Keep, delete, hide ----

fn press<T>(f: impl FnOnce(&Dirs, &mut Book, &mut Pasts) -> R<T>) -> R<T> {
    let d = Dirs::here();
    let mut b = lock(book(&d)?);
    f(&d, &mut b, lock(&PAST).get_or_insert_default())
}

/// Moves things into the library, and into an album when it has a name.
#[tauri::command(async)]
pub fn review_keep(rels: Vec<String>, album: String) -> R<Went> { press(|d, b, p| moves::keep(d, b, p, &rels, &album)) }
#[tauri::command(async)]
pub fn review_delete(rels: Vec<String>) -> R<Went> { press(|d, b, p| moves::delete(d, b, p, &rels)) }
/// Needs a PIN to be set, not the private part open: hiding is always safe.
#[tauri::command(async)]
pub fn review_hide(rels: Vec<String>) -> R<Went> { crate::private::need_pin()?; press(|d, b, p| moves::hide(d, b, p, &rels)) }
/// Of those that are clearly larger than the one in the library: how many, and the bytes of the old ones and of the new ones.
#[tauri::command(async)]
pub fn review_better() -> R<(usize, u64, u64)> { let d = Dirs::here(); let b = lock(book(&d)?); Ok(swap::sizes(&d, &b)) }
/// Each takes the place of the one it is the same picture as. `seen`: he looked at both side by side and says so himself.
#[tauri::command(async)]
pub fn review_replace(rels: Vec<String>, seen: bool) -> R<swap::Swapped> {
    let d = Dirs::here();
    // To compare takes its time: nothing waits for the book meanwhile.
    let all = moves::things(&*lock(book(&d)?), &rels)?;
    let looked = swap::compare(&d, &all, seen);
    press(|d, b, p| swap::replace(d, b, p, looked))
}
#[tauri::command(async)]
pub fn review_undo(undo: usize) -> R<Undone> { press(|d, b, p| moves::undo(d, b, p, undo)) }
