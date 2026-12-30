//! New photos on their way into Photos: what a Google Takeout and the old Camera Roll hold is unpacked into `<user folder>\Life OS Desktop review`, on
//! this computer and outside of OneDrive, and goes from there into the library by itself. `read.rs` gets the zips ready and leaves out what
//! is there already, `google.rs` knows Google's names, `prints.rs` makes the fingerprints, `book.rs` remembers each thing, `all.rs` moves them.
//! There was a page with this name, where he looked at each one first. What waited there goes the same way now.
//!
//! - The Camera Roll is only read: its photos are copied here, once he turned that on, and its screenshots go to Screenshots > Phone. From
//!   then on what is new in it comes by itself while the window is open (`follow`).
//! - What waits here is nowhere else: no command of this module is on the list for the phone (link/table.rs), no file of the folder is served
//!   to one (link/routes.rs), and Search, the assistant and the picture of the day read the library and the data folder, never this one.
//! - No name goes into a log or an error.

mod all;
mod book;
mod google;
mod moves;
mod prints;
mod read;
mod swap;
#[cfg(test)]
mod tests;

use crate::hide::Home;
use crate::notes;
use crate::library::{thumbs_dir, Clip};
#[cfg(test)]
use crate::library::{kids, text, thumb_key};
use all::{Added, Far, Move};
use book::Book;
use prints::Prints;
use read::{lock, End, Run, Step};
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Mutex, OnceLock};
use std::thread;
use std::time::Duration;

pub(crate) use prints::{calm, small, with_com};
pub(crate) use prints::{colours, size_of as whole};
#[cfg(test)]
pub(crate) fn scene(seed: u32, w: usize, h: usize) -> Vec<u8> { prints::tests::scene(seed, w, h, 1) }
#[cfg(test)]
pub(crate) fn made(seed: u32, w: usize, h: usize) -> Vec<u8> { prints::tests::jpeg(seed, w, h, 1) }

type R<T> = Result<T, String>;

/// The folder of those whose day nobody knows.
pub const UNDATED: &str = "No date";
/// The name of the waiting folder. A phone gets no file of it.
pub(crate) const FOLDER: &str = "Life OS Desktop review";

/// The folders all this works in. A test has its own.
/// `roll` is the old Camera Roll and `trash` the bin of OneDrive, where what he deleted before may still lie.
pub struct Dirs { /** the Camera Roll comes in too */ phone: bool, wait: PathBuf, zips: PathBuf, roll: PathBuf, trash: PathBuf, small: PathBuf, prints: PathBuf, home: Home }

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
        Self { phone: phone(), wait: profile.join(FOLDER), zips: if known.is_empty() { profile.join("Downloads") } else { known.into() }, roll: roll(), trash: crate::library::onedrive().join("_trash"), small: thumbs_dir().with_file_name("review"), prints: prints::file(), home: Home::here() }
    }
}

/// He turned it on: what the phone saves to the Camera Roll comes into Photos by itself.
fn phone() -> bool { crate::settings::read()["phone_photos"] == true }

/// Where OneDrive on the phone saves its photos. They are only read here: each is copied, and nothing in the folder is ever changed.
pub(crate) fn roll() -> PathBuf { crate::library::onedrive().join(r"02_Files\Pictures\Camera Roll") }

/// A test build that serves its pages without a window (`--link-test`). Only there the commands answer to a page that comes over the link.
static TRIAL: AtomicBool = AtomicBool::new(false);
pub(crate) fn start_test() { TRIAL.store(true, SeqCst); }
pub(crate) fn trial() -> bool { TRIAL.load(SeqCst) }

fn film(path: &str) -> bool { crate::photoadd::film(Path::new(path)) }

/// These came back from the bin on another page, by their full paths. He wants them, so they go into Photos: after a moment, so a live photo
/// that comes in two halves goes as one.
pub(crate) fn came_back(path: &str) {
    static CAME: Mutex<Vec<String>> = Mutex::new(vec![]);
    let d = Dirs::here();
    let mut l = lock(&CAME);
    l.push(book::rel_of(&d.wait, path));
    if l.len() > 1 { return; } // a thread waits already
    let _ = thread::Builder::new().name("photos-back".into()).spawn(|| {
        loop { let n = lock(&CAME).len(); thread::sleep(Duration::from_secs(2)); if lock(&CAME).len() == n { break; } }
        let _one = notes::take(notes::lock_here(ONE), 600_000);
        let d = Dirs::here();
        let Ok(b) = book(&d) else { return };
        lock(b).look();
        let rels = std::mem::take(&mut *lock(&CAME));
        mover(&d, b, &|| true, &|_| {}).all(&now(), Some(&rels), usize::MAX, u64::MAX);
    });
}
/// The folder or its bin was changed by the page Bin: what is known of it is looked up again.
pub(crate) fn changed() { let d = Dirs::here(); if d.wait.is_dir() && let Ok(b) = book(&d) { lock(b).look(); } }
pub(crate) fn folder() -> PathBuf { Dirs::here().wait }
pub(crate) fn downloads() -> PathBuf { Dirs::here().zips }

static GOING: AtomicBool = AtomicBool::new(false);
static STOP: AtomicBool = AtomicBool::new(false);
/// How far it is, and why it ended when it did not come to the end.
static STEP: Mutex<(Step, String)> = Mutex::new((Step { zip: 0, of: 0, done: 0, all: 0 }, String::new()));

/// The same for the way into Photos. `was`: how the last one ended.
static MOVING: AtomicBool = AtomicBool::new(false);
static HALT: AtomicBool = AtomicBool::new(false);
static MOVED: Mutex<(Far, Added)> = Mutex::new((Far { done: 0, all: 0 }, Added { n: 0, better: 0, twice: 0, stayed: 0, bytes: 0, why: String::new() }));
/// Only one program moves at a time: the window, or one without a window (`outside`).
const ONE: &str = "LifeOSDesktop-photos-in";
/// The length of the list of moves when the folder was looked at last.
static LONG: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn now() -> String { chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string() }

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

/// `zips` files of Google with `bytes` lie in Downloads and were not read yet, `spent` were. `waiting` things wait, `have` are in the library
/// already, `twice` stood in the zips more than once.
#[derive(Serialize, Default, Debug, PartialEq)]
pub struct State {
    /// Of the Camera Roll: how many were not looked at yet, and how many of them lie only in the cloud. Those are fetched as they are read.
    pub roll: usize, pub cloud: usize, /** nothing of it was looked at yet */ pub roll_new: bool,
    pub zips: usize, pub bytes: u64, pub spent: usize, pub freed: u64, pub waiting: usize, pub have: usize, pub twice: usize, pub bad: usize,
    /// Zips that could not be read, by name.
    pub broken: Vec<String>,
    /// On the way into Photos: `moved` of `to_move`. `came`: some came that way before. `stayed`: why the last run could not take all.
    pub moving: bool, pub moved: usize, pub to_move: usize, pub came: bool, pub stayed: String,
    pub others: usize, pub kinds: Vec<String>, pub going: bool, pub zip: usize, pub of: usize, pub done: usize, pub all: usize, pub why: String,
}

fn state_of(b: &Book, zips: &[read::Zip]) -> State {
    let mut s = State { have: b.have.len(), twice: b.twice, bad: b.bad, others: b.others, kinds: b.kinds.clone(), ..State::default() };
    for z in zips {
        match b.zips.get(&z.key) { None => { s.zips += 1; s.bytes += z.size; } Some((name, _, true)) => s.broken.push(name.clone()), Some(_) => { s.spent += 1; s.freed += z.size; } }
    }
    s.waiting = b.waiting().count();
    s
}

#[tauri::command(async)]
pub fn review_state() -> R<State> {
    let d = Dirs::here();
    let (zips, roll) = (read::zips(&d.zips), read::rolled(&d.roll));
    if zips.is_empty() && roll.is_empty() && !d.wait.is_dir() { return Ok(State::default()); }
    let b = book(&d)?;
    let mut s = { let mut b = lock(b); let long = all::long(&d); if !MOVING.load(SeqCst) && LONG.swap(long, SeqCst) != long { b.look(); } State { cloud: roll.iter().filter(|f| f.cloud && !b.is_done(&f.id())).count(), roll: roll.iter().filter(|f| !b.is_done(&f.id())).count(), roll_new: !roll.iter().any(|f| b.is_done(&f.id())), ..state_of(&b, &zips) } };
    // It was at work when the app was closed.
    if !GOING.load(SeqCst) && d.wait.join(NOTE).is_file() { begin(); }
    else if !MOVING.load(SeqCst) && d.wait.join(ADDING).is_file() { add(fs::read_to_string(d.wait.join(ADDING)).unwrap_or_default()); }
    s.going = GOING.load(SeqCst);
    let (step, why) = lock(&STEP).clone();
    (s.zip, s.of, s.done, s.all, s.why) = (step.zip, step.of, step.done, step.all, why);
    let (far, was) = lock(&MOVED).clone();
    (s.moving, s.moved, s.to_move, s.came) = (MOVING.load(SeqCst), far.done, far.all, all::long(&d) > 0);
    if !s.moving && was.stayed > 0 { s.stayed = was.why; }
    if s.zips > 0 || s.going { index(); }
    Ok(s)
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
        // What came goes into Photos at once: nobody has to look at it first.
        if lock(&STEP).1.is_empty() { drop(_over); add(String::new()); }
    });
}

#[tauri::command(async)]
pub fn review_start() -> R<()> { book(&Dirs::here())?; begin(); Ok(()) }

/// Whether the Camera Roll has something new, and nothing in it changed since the last look: OneDrive may still be bringing it.
fn settled(d: &Dirs, b: &Mutex<Book>, last: &mut Vec<String>) -> bool {
    let new: Vec<String> = { let l = read::rolled(&d.roll); let b = lock(b); l.iter().map(read::File::id).filter(|id| !b.is_done(id)).collect() };
    let still = !new.is_empty() && new == *last;
    *last = new;
    still
}
/// Before the bin is emptied, and once at each start: what he deleted must not come back from the Camera Roll later.
pub(crate) fn remember() {
    let d = Dirs::here();
    if let Ok(b) = book(&d) { let _ = read::remember(&d, b); }
}
/// Each minute, while the window is open. What could not be read, as without the internet, is tried again after a quarter of an hour.
pub(crate) fn follow() {
    let _ = thread::Builder::new().name("phone-photos".into()).spawn(|| {
        thread::sleep(Duration::from_secs(30));
        remember();
        let (mut last, mut tried) = (vec![], (vec![], std::time::Instant::now()));
        loop {
            thread::sleep(Duration::from_secs(60));
            if !phone() || GOING.load(SeqCst) || MOVING.load(SeqCst) || crate::apps::win::saver() { continue; }
            let d = Dirs::here();
            let Ok(b) = book(&d) else { continue };
            if !settled(&d, b, &mut last) || (last == tried.0 && tried.1.elapsed() < Duration::from_secs(900)) { continue; }
            tried = (last.clone(), std::time::Instant::now());
            begin();
        }
    });
}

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
            if !GOING.load(SeqCst) && read::zips(&d.zips).is_empty() { return false; }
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

// ---- Into Photos ----

/// Lies in the waiting folder while things go into Photos, with the name of the run, so it goes on after a restart.
const ADDING: &str = "adding";

/// While he uses the laptop it rests as long as it worked.
fn rest(took: Duration) { if !trial() && crate::apps::win::idle() < Duration::from_secs(60) { thread::sleep(took); } }
fn mover<'a>(d: &'a Dirs, book: &'a Mutex<Book>, go: &'a dyn Fn() -> bool, tell: &'a dyn Fn(Far)) -> Move<'a> { Move { d, book, go, tell, rest: &rest } }

/// Does one long thing at a time on a thread of its own: all into Photos, or back.
fn apart(f: impl FnOnce(&Dirs, &Mutex<Book>, &dyn Fn() -> bool, &dyn Fn(Far)) -> Added + Send + 'static) {
    if MOVING.swap(true, SeqCst) { return; }
    HALT.store(false, SeqCst);
    *lock(&MOVED) = Default::default();
    let _ = thread::Builder::new().name("photos-in".into()).spawn(|| {
        struct Over;
        impl Drop for Over { fn drop(&mut self) { MOVING.store(false, SeqCst); } }
        let _over = Over;
        let d = Dirs::here();
        let Ok(b) = book(&d) else { return };
        let Some(_one) = notes::take(notes::lock_here(ONE), 0) else { lock(&MOVED).1 = Added { stayed: 1, why: "Another Life OS moves photos now. Try again later".into(), ..Added::default() }; return };
        lock(b).look();
        let was = f(&d, b, &|| !HALT.load(SeqCst), &|far| lock(&MOVED).0 = far);
        LONG.store(all::long(&d), SeqCst);
        lock(&MOVED).1 = was;
    });
}

/// All that waits goes into Photos. `run` is empty for a new one.
fn add(run: String) {
    apart(|d, b, go, tell| {
        let run = if run.trim().is_empty() { now() } else { run };
        let _ = fs::write(d.wait.join(ADDING), &run);
        let was = mover(d, b, go, tell).all(&run, None, usize::MAX, u64::MAX);
        let _ = fs::remove_file(d.wait.join(ADDING));
        let keys: Vec<String> = lock(b).waiting().filter_map(|t| moves::small(&d.small, &d.wait.join(&t.rel))).map(|p| crate::library::stem(&p)).collect();
        moves::sweep(&d.small, &keys.iter().map(String::as_str).collect());
        was
    });
}

#[tauri::command(async)]
pub fn review_add() -> R<()> { book(&Dirs::here())?; add(String::new()); Ok(()) }
/// Ends after the few that go now. The others wait.
#[tauri::command]
pub fn review_add_stop() { HALT.store(true, SeqCst); }
/// All that came this way waits again. What he moved, renamed or deleted since stays as it is.
#[tauri::command(async)]
pub fn review_add_back() -> R<()> {
    book(&Dirs::here())?;
    apart(|d, b, go, tell| { let (n, stayed) = mover(d, b, go, tell).back(""); Added { n, stayed, why: "They were moved, renamed or deleted since".into(), ..Added::default() } });
    Ok(())
}
/// The pictures and films that came this way, by their path in the library.
#[tauri::command(async)]
pub fn review_came() -> Vec<String> { all::came(&Dirs::here()) }

/// The same without a window, for a first try with a few. What it did stands in `last run.txt` in the waiting folder.
///   life-os.exe --photos-wait                  how many wait, and their size
///   life-os.exe --photos-in 200                the 200 newest
///   life-os.exe --photos-in all [30]           all, or until about 30 GB went
///   life-os.exe --photos-back last | all | "2027-03-01 10:30:00"
pub fn outside(a: &[String]) -> i32 {
    let d = Dirs::here();
    let said = (|| -> R<String> {
        let b = Mutex::new(Book::open(&d.wait).map_err(|e| e.to_string())?);
        let word = a.get(1).map(String::as_str).unwrap_or_default();
        if a.first().is_some_and(|x| x == "--photos-wait") {
            let b = lock(&b);
            let (n, bytes, larger) = b.waiting().fold((0, 0, 0), |x, t| (x.0 + 1, x.1 + moves::files(t).filter_map(|f| b.file(f)).map(|f| f.0).sum::<u64>(), x.2 + usize::from(t.twin.as_ref().is_some_and(|w| w.larger))));
            return Ok(format!("{n} wait, {bytes} bytes. {larger} look the same as one in Photos and are larger."));
        }
        let _one = notes::take(notes::lock_here(ONE), 0).ok_or("Life OS moves photos now. Try again later.")?;
        let tell = |f: Far| if f.done % 1000 == 0 || f.done == f.all { let _ = fs::write(d.wait.join("last run.txt"), format!("{} of {} done\r\n", f.done, f.all)); };
        let m = mover(&d, &b, &|| true, &tell);
        if a.first().is_some_and(|x| x == "--photos-back") {
            let run = match word { "last" => all::last(&d)?, "all" => String::new(), "" => return Err("Say which: last, all, or the time it began.".into()), w => w.into() };
            let (n, stayed) = m.back(&run);
            return Ok(format!("{n} wait again, {stayed} stayed where they are."));
        }
        let most = if word == "all" { usize::MAX } else { word.parse().map_err(|_| "Say how many, or all.")? };
        let room = match a.get(2) { Some(g) => g.parse::<u64>().map_err(|_| "The size is a number of GB.")? << 30, None => u64::MAX };
        let run = now();
        let s = m.all(&run, None, most, room);
        Ok(format!("Run {run}: {} are in Photos now, {} bytes. {} of them took the place of a smaller one. {} were there twice and went to the bin of Review. {} stayed. {}", s.n, s.bytes, s.better, s.twice, s.stayed, s.why))
    })();
    let (text, code) = match said { Ok(t) => (t, 0), Err(e) => (format!("Failed: {e}"), 1) };
    println!("{text}");
    if d.wait.is_dir() { let _ = fs::write(d.wait.join("last run.txt"), format!("{text}\r\n")); }
    code
}
