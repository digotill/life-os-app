//! The PIN, and what it opens: photos, clips, screenshots and albums under `Photos\_private`. `hide.rs` moves them there.
//! Once the rescue file is saved they are locked for real, with a key that the PIN opens (vault.rs). Until then they are only hidden.
//! The PIN is never stored: only a salted, slow hash, in `%LOCALAPPDATA%\LifeOSDesktop\private.key`, not in OneDrive.
//! The same PIN opens Documents (documents/), and both lock together.
//! Each wrong PIN waits twice as long as the one before. What is open locks after 5 minutes, and at once when you leave (`shut`).

use crate::albums;
use crate::hide::{self, Home, Job, Went};
use crate::library::{free_name, move_file, scan_clips, text, Clip};
use crate::photos::{scan_library, sidecars};
use crate::vault::{self, album_free, album_read, album_there, there};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::Mutex;
use tauri::Emitter;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

type R<T> = Result<T, String>;

const ROUNDS: u32 = 300_000;
/// The wait after the wrong PIN with this number in a row: 1 second, 2, 4, up to 15 minutes. Only the right PIN ends the row.
fn wait_for(wrong: u32) -> Duration { Duration::from_secs(if wrong == 0 { 0 } else { (1 << (wrong - 1).min(10)).min(15 * 60) }) }
fn long(d: Duration) -> String { match d.as_secs().max(1) { 1 => "1 second".into(), s if s < 120 => format!("{s} seconds"), s => format!("{} minutes", s.div_ceil(60)) } }
const OPEN_FOR: Duration = Duration::from_secs(5 * 60);

/// A slow, salted hash: many rounds of SHA-256, so each guess costs time.
pub(crate) fn stretch(salt: &[u8], pin: &str) -> [u8; 32] {
    let mut h: [u8; 32] = Sha256::new().chain_update(salt).chain_update(pin.as_bytes()).finalize().into();
    for _ in 0..ROUNDS {
        h = Sha256::new().chain_update(h).chain_update(salt).chain_update(pin.as_bytes()).finalize().into();
    }
    h
}

fn make_key(pin: &str) -> R<String> {
    let mut salt = [0u8; 16];
    getrandom::fill(&mut salt).map_err(|e| e.to_string())?;
    Ok(format!("v1${}${}{COUNTS}\n", STANDARD.encode(salt), STANDARD.encode(stretch(&salt, pin))))
}
/// Behind the hash: the file of the wrong tries is always there with this key, so a missing one was taken away.
const COUNTS: &str = "$tries";
fn counts(key: &str) -> bool { key.trim_end().ends_with(COUNTS) }

fn matches(key: &str, pin: &str) -> bool {
    let mut parts = key.trim().split('$');
    let (Some("v1"), Some(salt), Some(hash)) = (parts.next(), parts.next(), parts.next()) else { return false };
    let (Ok(salt), Ok(hash)) = (STANDARD.decode(salt), STANDARD.decode(hash)) else { return false };
    let got = stretch(&salt, pin);
    // Every byte compared, so the time taken does not say how close a guess was.
    hash.len() == 32 && got.iter().zip(&hash).fold(0u8, |d, (a, b)| d | (a ^ b)) == 0
}

/// Wrong tries and the open time. The tries are also saved, so closing the window does not reset them.
#[derive(Default)]
struct Gate { wrong: u32, wait_until: Option<Instant>, open_since: Option<Instant>, /** How often it was locked. */ shuts: u32 }

impl Gate {
    fn open(&self, now: Instant) -> bool { self.open_since.is_some_and(|t| now.duration_since(t) < OPEN_FOR) }
    fn try_pin(&mut self, ok: impl FnOnce() -> bool, now: Instant) -> R<()> {
        if let Some(t) = self.wait_until.filter(|t| now < *t) {
            return Err(format!("Wait {}, then try again.", long(t - now + Duration::from_millis(999))));
        }
        if ok() {
            (self.wrong, self.wait_until, self.open_since) = (0, None, Some(now));
            return Ok(());
        }
        self.wrong = self.wrong.saturating_add(1);
        self.wait_until = Some(now + wait_for(self.wrong));
        Err(format!("Wrong PIN. Wait {}, then try again.", long(wait_for(self.wrong))))
    }
}

static GATE: Mutex<Option<Gate>> = Mutex::new(None);
fn gate<T>(f: impl FnOnce(&mut Gate) -> T) -> T {
    f(GATE.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(|| {
        let (file, counts) = (tries_file(), matches!(read_key(&key_file()), Ok(Some(k)) if counts(&k)));
        let g = load_tries(&file, counts);
        if counts && !file.is_file() { save_tries(&file, &g); } // so the next start does not begin the wait again
        g
    }))
}

fn unix() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs()) }
fn tries_file() -> PathBuf { key_file().with_extension("tries") }

/// `<wrong tries> <unix second the wait ends>`. A wait is never longer than its number gives, even if the clock moved back.
/// When the key says that the file is there (`counts`) and it is not, or has no numbers, the longest wait starts.
fn load_tries(f: &Path, counts: bool) -> Gate {
    let t = crate::notes::raw(f).unwrap_or_default();
    let mut n = t.split_whitespace().map(|x| x.parse::<u64>());
    let (wrong, until) = match (n.next(), n.next()) { (Some(Ok(wrong)), Some(Ok(until))) => (wrong, until), _ if counts => (99, u64::MAX), _ => (0, 0) };
    let wrong = wrong.min(99) as u32;
    let left = until.saturating_sub(unix()).min(wait_for(wrong).as_secs());
    Gate { wrong, wait_until: (left > 0).then(|| Instant::now() + Duration::from_secs(left)), ..Gate::default() }
}
fn save_tries(f: &Path, g: &Gate) {
    let until = g.wait_until.map_or(0, |t| unix() + t.saturating_duration_since(Instant::now()).as_secs() + 1);
    let _ = crate::notes::write_atomic(f, &format!("{} {until}\n", g.wrong));
}
/// Checks a PIN against the gate and saves the tries.
fn check(ok: impl FnOnce() -> bool) -> R<()> {
    gate(|g| { let r = g.try_pin(ok, Instant::now()); save_tries(&tries_file(), g); r })
}

/// The test window (LIFEOS_CALENDAR_MOCK) and the Rust tests keep their own key in the temp folder, so a test never sets the real PIN.
pub(crate) fn key_file() -> PathBuf {
    if cfg!(test) || std::env::var_os("LIFEOS_CALENDAR_MOCK").is_some() { return std::env::temp_dir().join("lifeos-e2e-private.key"); }
    PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join(r"LifeOSDesktop\private.key")
}
/// None when no PIN is set. A key file that is there and cannot be read is an error, never "no PIN": anyone could set a new one then.
fn read_key(f: &Path) -> R<Option<String>> { crate::notes::raw(f).map(|k| Some(k).filter(|k| !k.trim().is_empty())) }

/// What describes a photo that was hidden by a version before v12, which left these files outside: they go after it.
fn gather(dir: &Path, list: &[Clip]) {
    let private = dir.join("_private");
    for r in list.iter().filter_map(|c| Path::new(&c.path).strip_prefix(&private).ok()) {
        let (was, to_dir) = (dir.join(r), private.join(r.parent().unwrap_or(Path::new(""))));
        if was.is_file() { continue; } // another photo with this name: they are its own
        for (p, _) in sidecars(&was) { let _ = move_file(&p, &free_name(&to_dir, &p.file_name().unwrap_or_default().to_string_lossy())); }
    }
}

#[derive(Serialize)]
pub struct State { pub has_pin: bool, pub open: bool, /** whether things are locked for real, and whether only the rescue file opens them */ pub lock: vault::Lock, /** so many things are not locked yet, also while it is shut */ pub left: usize, pub why: String }

#[tauri::command(async)]
pub fn private_state() -> State {
    let (open, lock) = (is_open(), vault::state(is_open(), &lost));
    let left = if lock == vault::Lock::On { left_open(&|_| true) } else { 0 };
    // The file of the PIN can be gone while its key is there: then the PIN is the one that opens the key.
    State { has_pin: vault::has_book() || !matches!(read_key(&key_file()), Ok(None)), open, lock, left, why: if left > 0 { SWEPT.lock().unwrap_or_else(|e| e.into_inner()).clone() } else { String::new() } }
}
fn lost() -> bool { some_locked().is_some() }
fn some_locked() -> Option<PathBuf> { vault::any_locked(&[Home::here().private(), crate::documents::dir()]) }
const ONLY_RESCUE: &str = "This PIN is right, but only the rescue file opens what is locked.";

/// Sets the PIN, or changes it: the old PIN is needed once one is set.
#[tauri::command(async)]
pub fn private_set_pin(old: Option<String>, new: String) -> R<()> {
    if new.chars().count() < 4 { return Err("Use at least 4 characters. Longer is safer.".into()); }
    let shuts = gate(|g| g.shuts);
    let was = read_key(&key_file())?;
    let old = old.unwrap_or_default();
    match &was {
        Some(k) => { check(|| matches(k, &old))?; }
        None if vault::has_book() => return Err("There is a PIN already. Open it with that one, or use the rescue file.".into()),
        None => {}
    }
    let locks = vault::has_book();
    if locks {
        if !vault::unlock(&old, &lost)? { return Err(ONLY_RESCUE.into()); }
        vault::also(&new)?; // from here on both PINs open the key
    }
    { let _one = (!locks).then(making); set_key(&new)?; }
    if locks { let _ = vault::only(&new); }
    gate(|g| g.open_since = Some(Instant::now()).filter(|_| g.shuts == shuts)); // not when you left while it was saved
    opened();
    if !locks { make_ready(new); } // after it is open: the key goes again when it is shut
    Ok(())
}
fn set_key(pin: &str) -> R<()> {
    let p = key_file();
    if let Some(d) = p.parent() { fs::create_dir_all(d).map_err(|e| e.to_string())?; }
    let key = make_key(pin)?;
    gate(|g| save_tries(&tries_file(), g)); // before the key, which says that it is there
    crate::notes::write_atomic(&p, &key)
}

static MAKING: Mutex<()> = Mutex::new(());
fn making() -> std::sync::MutexGuard<'static, ()> { MAKING.lock().unwrap_or_else(|e| e.into_inner()) }
/// The key that a rescue file will need, made ready beside everything: with a PIN that takes a third of a second, and nobody waits
/// for it while nothing is locked. Only with the PIN that counts now.
fn make_ready(pin: String) {
    let go = move || {
        let _one = making();
        if vault::has_book() || !matches!(read_key(&key_file()), Ok(Some(k)) if matches(&k, &pin)) { return; }
        let _ = vault::unlock(&pin, &lost);
        if !is_open() { vault::forget(); } // it was shut in between
    };
    if cfg!(test) { go() } else { std::thread::spawn(go); } // a test has its vault on its own thread
}

/// The PIN was right. Documents may save now, until the time is over, also when nobody asks for anything.
fn opened() {
    crate::documents::unlocked();
    round(Duration::ZERO);
    if !is_open() { return crate::documents::forget(); } // you left while the PIN was looked at
    std::thread::spawn(|| { std::thread::sleep(OPEN_FOR + Duration::from_secs(1)); if !is_open() { crate::documents::forget(); } });
}

#[tauri::command(async)]
pub fn private_unlock(pin: String) -> R<()> {
    let Some(k) = read_key(&key_file())? else {
        if !vault::has_book() { return Err("Set a PIN first.".into()); }
        check(|| vault::unlock(&pin, &lost).unwrap_or(false))?;
        set_key(&pin)?;
        opened();
        return Ok(());
    };
    check(|| matches(&k, &pin))?;
    if !vault::has_book() { make_ready(pin); } // nothing is locked yet: what is private shows at once
    else if vault::unlock(&pin, &lost).unwrap_or(false) { let _ = vault::only(&pin); } // else the page says that it takes the rescue file
    if !counts(&k) && tries_file().is_file() { let _ = crate::notes::write_atomic(&key_file(), &format!("{}{COUNTS}\n", k.trim())); } // a key from before v13
    opened();
    Ok(())
}

#[tauri::command(async)]
pub fn private_lock() { close(); crate::documents::forget(); }
fn close() { gate(|g| { g.open_since = None; g.shuts += 1; }); }

/// Locks it from this side, whatever the page does: the window is made small, the idle screen starts, Win+L, sleep (away.rs). From
/// here on nothing can be read. The page hears it and takes all off the screen. Documents may save a moment longer,
/// for the last word that you typed (`documents_set`), but never into a sleep.
pub(crate) fn shut(app: Option<tauri::AppHandle>, sleeps: bool) {
    close();
    if sleeps { crate::documents::forget(); }
    // On a thread: Windows waits for the caller, and the page is told through the window's own thread.
    std::thread::spawn(move || {
        if let Some(a) = app { let _ = a.emit("private-lock", ()); }
        std::thread::sleep(Duration::from_millis(300));
        if !is_open() { crate::documents::forget(); }
    });
}
/// The idle screen starts.
#[tauri::command(async)]
pub fn private_shut(app: tauri::AppHandle) { shut(Some(app), false); }

pub(crate) fn is_open() -> bool { open_since().is_some() }
/// The moment of the PIN that opened it. Another PIN is another moment, so what began before a lock sees that its time is over.
pub(crate) fn open_since() -> Option<Instant> { gate(|g| g.open_since.filter(|_| g.open(Instant::now()))) }
#[cfg(test)]
pub(crate) fn lock_now() { locks(&|_| true); }
#[cfg(test)]
pub(crate) fn undo_is_over() { *UNDO.lock().unwrap() = None; }
#[cfg(test)]
pub(crate) fn open_for_a_test() { gate(|g| g.open_since = Some(Instant::now())); }

// ---- The rescue file, and the round that locks what is still open (vault.rs) ----

/// Why something is not locked yet, without a name.
static SWEPT: Mutex<String> = Mutex::new(String::new());

/// Things that Undo can still bring back without the PIN stay open for these two minutes.
fn undoable(p: &Path) -> bool {
    let u = UNDO.lock().unwrap_or_else(|e| e.into_inner());
    let Some((_, _, job)) = u.as_ref().filter(|(_, at, job)| !job.hide && at.elapsed() < UNDO_FOR) else { return false };
    let home = Home::here();
    let low = |p: &Path| text(p).to_lowercase();
    job.album.as_ref().is_some_and(|(from, _)| low(from) == low(p))
        || job.rels.iter().any(|(r, _)| { let f = home.place(r, true); f.parent() == p.parent() && low(p).starts_with(&low(&f.with_extension(""))) })
}

/// Locks what is still open, on a thread that lets everything else go first.
fn round(after: Duration) {
    std::thread::spawn(move || {
        std::thread::sleep(after);
        crate::review::calm();
        // A file that is open somewhere, or another round that is just at it: what is left is asked again soon, not at the next PIN.
        for wait in [0, 3, 10, 30, 60] {
            std::thread::sleep(Duration::from_secs(wait));
            locks(&|_| true);
            if left_open(&|p| !undoable(p)) == 0 { break; }
        }
    });
}
/// So many private things are not locked yet. Counted from the files themselves, also while it is shut, so no page says "encrypted" of a thing that is not.
fn left_open(which: &dyn Fn(&Path) -> bool) -> usize {
    if !vault::on() { return 0; }
    vault::still_open(&Home::here().private()).iter().filter(|p| which(p)).count() + crate::documents::still_open()
}
fn locks(also: &dyn Fn(&Path) -> bool) {
    if !vault::on() { return; }
    let home = Home::here();
    hide::recover(&home);
    if home.moving() { return; }
    crate::documents::lock_all();
    let s = vault::sweep(&home.private(), &|p| also(p) && !undoable(p) && !home.moving(), &|| true);
    *SWEPT.lock().unwrap_or_else(|e| e.into_inner()) = s.why;
}
/// The program without a window looks every ten minutes for what a closed window left. It takes only what it saw the last time too: a
/// thing that was hidden just now may still come back with Undo, and that is known only in the window.
pub fn start() {
    std::thread::spawn(|| {
        crate::review::calm();
        let seen = std::cell::RefCell::new(std::collections::HashSet::<PathBuf>::new());
        loop {
            std::thread::sleep(Duration::from_secs(600));
            if !vault::on() { continue; }
            let now = vault::still_open(&Home::here().private());
            if now.iter().any(|p| seen.borrow().contains(p)) { locks(&|p| seen.borrow().contains(p)); }
            *seen.borrow_mut() = now.into_iter().collect();
        }
    });
}

/// Asks for a folder, saves the rescue file there and reads it back. The first time, all that is private is locked from then on.
#[tauri::command(async)]
pub fn private_rescue_save(window: tauri::WebviewWindow) -> R<String> {
    need_open()?;
    let Some(dir) = crate::picker::pick(&window, crate::picker::Pick { folders: true, many: false, title: "Where should the rescue file go?", types: &[] })?.pop() else { return Ok(String::new()) };
    need_open()?;
    for _ in 0..100 { if vault::is_open() || !is_open() { break; } std::thread::sleep(Duration::from_millis(100)); } // the key may still be on its way
    let _one = making();
    let f = vault::save_rescue(&dir, &[crate::library::onedrive(), crate::notes::root()], &today())?;
    round(Duration::ZERO);
    Ok(f.to_string_lossy().into_owned())
}
fn today() -> String { chrono::Local::now().format("%Y-%m-%d").to_string() }

/// Opens with the rescue file, and sets a new PIN. False: nothing was picked.
#[tauri::command(async)]
pub fn private_rescue_use(window: tauri::WebviewWindow, pin: String) -> R<bool> {
    if pin.chars().count() < 4 { return Err("Use at least 4 characters. Longer is safer.".into()); }
    let shuts = gate(|g| g.shuts);
    let Some(f) = crate::picker::pick(&window, crate::picker::Pick { folders: false, many: false, title: "Choose the rescue file", types: &["txt"] })?.pop() else { return Ok(false) };
    let _one = making();
    vault::use_rescue(&f, &pin, some_locked().as_deref(), &today())?;
    gate(|g| (g.wrong, g.wait_until) = (0, None));
    set_key(&pin)?;
    gate(|g| g.open_since = Some(Instant::now()).filter(|_| g.shuts == shuts));
    opened();
    Ok(true)
}

fn need_open() -> R<()> {
    if is_open() { Ok(()) } else { Err("Locked. Enter the PIN.".into()) }
}

/// A private album. `out` are the things in it that are not hidden: they were open in another program, or the app stopped.
#[derive(Serialize, Debug, PartialEq)]
pub struct Album { pub name: String, pub cover: String, pub items: Vec<String>, pub out: Vec<String> }
#[derive(Serialize)]
pub struct Vault { pub items: Vec<Clip>, pub albums: Vec<Album>, pub later: crate::photoadd::Later }

/// Everything hidden: the photos by month, then clips and screenshots with the newest first, and the private albums.
fn list_in(home: &Home) -> Vault {
    let p = home.private();
    let photos = scan_library(&p);
    gather(&home.photos, &photos);
    let albums = albums::list_in(&home.private_albums()).into_iter().map(|a| {
        let (items, out) = a.items.into_iter().partition(|r| there(&home.place(r, true)) || !home.place(r, false).is_file());
        Album { name: a.name, cover: a.cover, items, out }
    }).collect();
    Vault { items: photos.into_iter().chain(scan_clips(&p.join("clips"), false)).chain(scan_clips(&p.join("shots"), true)).collect(), albums, later: crate::photoadd::later() }
}

#[tauri::command(async)]
pub fn private_list() -> R<Vault> {
    need_open()?;
    let home = Home::here();
    hide::recover(&home);
    Ok(list_in(&home))
}

/// Whether a page may have this file: None for one outside `_private`, else only while it is open. `stream.rs` asks at each read. The
/// app's own list of allowed files is not used for them: what is on it stays there until the app ends, also after the lock.
pub(crate) fn may_show(path: &Path) -> Option<bool> { hidden_in(&Home::here().private(), path).then(|| is_open() && !path.components().any(|c| matches!(c, std::path::Component::ParentDir))) }
fn hidden_in(private: &Path, path: &Path) -> bool { let low = |p: &Path| text(p).to_lowercase(); low(path).starts_with(&(low(private) + "/")) }

/// What the page says after a hide or an unhide. `left` is empty when all is well, `undo` the number that takes it back.
#[derive(Serialize, Debug)]
pub struct Done { pub n: usize, pub left: String, pub undo: u32 }

/// The last hide or unhide, for Undo. In memory only, for two minutes: later the way back is Unhide, with the PIN.
static UNDO: Mutex<Option<(u32, Instant, Job)>> = Mutex::new(None);
const UNDO_FOR: Duration = Duration::from_secs(2 * 60);
fn keep_undo(job: Job) -> u32 {
    static N: AtomicU32 = AtomicU32::new(1);
    let n = N.fetch_add(1, Relaxed);
    *UNDO.lock().unwrap_or_else(|e| e.into_inner()) = Some((n, Instant::now(), job));
    n
}
fn take_undo(n: u32, now: Instant) -> R<Job> {
    let mut u = UNDO.lock().unwrap_or_else(|e| e.into_inner());
    match u.take() { Some((m, at, job)) if m == n && now.duration_since(at) < UNDO_FOR => Ok(job), other => { *u = other; Err("It is too late to undo that. Open Private to bring things back.".into()) } }
}

/// The words for what stayed: a count and why, never a name.
fn left(hide: bool, went: &Went) -> String {
    let (n, all) = (went.stayed.len(), went.stayed.len() + went.gone);
    let mut s = String::new();
    if let Some(e) = went.stayed.first() {
        let who = if all == 1 { "It".to_string() } else { format!("{n} of {all}") };
        let stay = match (hide, n) { (true, 1) => "stayed where it was and is not hidden", (true, _) => "stayed where they were and are not hidden", (false, 1) => "is still hidden", (false, _) => "are still hidden" };
        s = format!("{who} {stay}. {}", hide::why(e, n));
    }
    if went.named.is_err() { s += if s.is_empty() { "" } else { " " }; s += if hide { "An album could not be changed. It may still name what is hidden." } else { "A private album could not be changed." }; }
    s
}

/// Does the job and tells everything outside the walls that shows a file: the clipboard, the pill, the last capture.
fn run(job: Job) -> R<(Done, Went)> {
    let (home, hide) = (Home::here(), job.hide);
    let went = hide::shift(&home, job)?;
    if hide {
        let was: Vec<PathBuf> = went.back.rels.iter().filter_map(|(_, r)| Some(home.place(r.as_deref()?, false))).collect();
        if !was.is_empty() { let last = crate::pc::forget(&was); crate::photos::forget_copied(&was, last); }
    }
    let left = left(hide, &went);
    let moved = went.gone > 0 || went.back.album.as_ref().is_some_and(|(a, b)| a != b);
    if !moved && !left.is_empty() { return Err(left); }
    let undo = if moved { keep_undo(went.back.clone()) } else { 0 };
    if hide && moved { round(UNDO_FOR + Duration::from_secs(1)); }
    Ok((Done { n: went.gone, left, undo }, went))
}
pub(crate) fn need_pin() -> R<()> { if read_key(&key_file())?.is_none() { Err("Set a PIN first.".into()) } else { Ok(()) } }
fn now(rels: Vec<String>) -> Vec<(String, Option<String>)> { rels.into_iter().map(|r| (r, None)).collect() }

/// Hides photos, clips and screenshots. Needs a PIN to be set, not the folder open: hiding is always safe.
#[tauri::command(async)]
pub fn private_hide(paths: Vec<String>) -> R<Done> {
    need_pin()?;
    Ok(run(Job { hide: true, rels: now(Home::here().rels(&paths, false)?), ..Job::default() })?.0)
}

#[tauri::command(async)]
pub fn private_restore(paths: Vec<String>) -> R<Done> {
    need_open()?;
    Ok(run(Job { rels: now(Home::here().rels(&paths, true)?), ..Job::default() })?.0)
}

/// Takes back the hide or unhide with this number. It needs no PIN: it moves only what was moved a moment ago.
#[tauri::command(async)]
pub fn private_undo(undo: u32) -> R<()> {
    let job = take_undo(undo, Instant::now())?;
    let (done, _) = run(job.clone()).inspect_err(|_| *UNDO.lock().unwrap_or_else(|e| e.into_inner()) = Some((undo, Instant::now(), job)))?;
    if done.left.is_empty() { Ok(()) } else { Err(done.left) }
}

/// Makes an album private: its file goes to the private folder, and all in it is hidden. With `rest` the album is private
/// already, and what stayed outside goes now.
#[tauri::command(async)]
pub fn private_album_hide(name: String, rest: bool) -> R<Done> {
    need_pin()?;
    if rest { need_open()?; }
    let home = Home::here();
    Ok(run(album_job(&home, &name, rest)?)?.0)
}
fn album_job(home: &Home, name: &str, rest: bool) -> R<Job> {
    let dir = home.private_albums();
    let from = albums::file(if rest { &dir } else { &home.albums }, name)?;
    if !album_there(&from) { return Err("That album is not there any more".into()); }
    let rels = albums::parse(String::new(), &album_read(&from)?).items.into_iter().filter(|r| home.rel(&text(&home.place(r, false)), false).is_some()).collect();
    let to = if rest { from.clone() } else { album_free(&dir, &from.file_name().unwrap_or_default().to_string_lossy()) };
    Ok(Job { hide: true, rels: now(rels), album: Some((from, to)), ..Job::default() })
}

/// Shows a private album again, with all in it. It goes last, and stays private when something in it does.
#[tauri::command(async)]
pub fn private_album_show(name: String) -> R<Done> {
    need_open()?;
    let home = Home::here();
    let from = private_file(&home, &name)?;
    let rels = albums::parse(String::new(), &album_read(&from)?).items.into_iter().filter(|r| home.rel(&text(&home.place(r, true)), true).is_some()).collect();
    let to = free_name(&home.albums, &from.file_name().unwrap_or_default().to_string_lossy());
    let (mut done, went) = run(Job { rels: now(rels), album: Some((from, to)), ..Job::default() })?;
    if done.left.is_empty() && went.back.album.is_none() { done.left = "The album stays private: something in it is still hidden.".into(); }
    Ok(done)
}
fn private_file(home: &Home, name: &str) -> R<PathBuf> { albums::file(&home.private_albums(), name).and_then(|f| if album_there(&f) { Ok(f) } else { Err("That album is not there any more".into()) }) }

/// Takes away a private album, never what is in it: that stays hidden. Its file stays in the private folder: the bin would show its name.
#[tauri::command(async)]
pub fn private_album_delete(name: String) -> R<Done> {
    need_open()?;
    let home = Home::here();
    let from = private_file(&home, &name)?;
    let to = album_free(&home.private_albums().join("_deleted"), &from.file_name().unwrap_or_default().to_string_lossy());
    let (done, went) = run(Job { hide: true, album: Some((from, to)), ..Job::default() })?;
    Ok(Done { undo: keep_undo(Job { hide: true, ..went.back }), ..done }) // back among the private ones, never outside
}

/// The changes of a private album, the same four as of any album.
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Edit { Add(Vec<String>), Take(Vec<String>), Cover(String), Rename(String) }

/// Changes a private album; adding to a new name makes it. Only what is hidden goes in. Returns its name.
#[tauri::command(async)]
pub fn private_album_edit(name: String, edit: Edit) -> R<String> { need_open()?; let _saving = crate::notes::saving(); edit_in(&Home::here(), name, edit) }
fn edit_in(home: &Home, name: String, edit: Edit) -> R<String> {
    let dir = home.private_albums();
    match edit {
        Edit::Add(rels) => {
            if rels.iter().any(|r| !albums::in_library(r) || !there(&home.place(r, true))) { return Err("Only what is hidden goes in a private album".into()); }
            albums::add_in(&dir, &name, &rels)?;
        }
        Edit::Take(rels) => albums::take_in(&dir, &name, &rels)?,
        Edit::Cover(rel) => albums::cover_in(&dir, &name, &rel)?,
        Edit::Rename(to) => return albums::rename_in(&dir, &name, &to),
    }
    Ok(name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hide::tests::{home, job, CLIP, PHOTO};

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("life-os-private-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn wrong_tries_outlive_the_window() {
        let f = tmp("tries").join("private.tries");
        let mut g = load_tries(&f, false);
        assert_eq!(g.wrong, 0);
        let mut now = Instant::now();
        for n in 1..=6 { assert!(g.try_pin(|| false, now).unwrap_err().starts_with("Wrong PIN")); now += wait_for(n) + Duration::from_secs(1); }
        save_tries(&f, &g);
        let mut again = load_tries(&f, true);
        assert_eq!(again.wrong, 6, "a new window remembers the tries");
        assert!(again.try_pin(|| true, Instant::now()).unwrap_err().contains("Wait"), "the wait holds after a restart");
        fs::write(&f, format!("6 {}", unix() + 99_999)).unwrap();
        assert!(load_tries(&f, true).wait_until.unwrap() <= Instant::now() + wait_for(6), "a bad file never locks out for long");
        fs::write(&f, "no numbers").unwrap();
        assert!(load_tries(&f, false).wait_until.is_none());
        g = Gate::default();
        g.try_pin(|| true, Instant::now()).unwrap();
        save_tries(&f, &g);
        let g = load_tries(&f, true);
        assert!(g.wrong == 0 && g.wait_until.is_none(), "a right PIN ends the row, and the file stays");
    }

    #[test]
    fn a_file_of_tries_that_was_taken_away_is_the_longest_wait() {
        let f = tmp("taken").join("private.tries");
        let left = |g: &Gate| g.wait_until.map_or(0, |t| t.duration_since(Instant::now()).as_secs());
        let mut g = load_tries(&f, true);
        assert!((890..=900).contains(&left(&g)));
        assert!(g.try_pin(|| true, Instant::now()).unwrap_err().contains("Wait 15 minutes"));
        // The next start goes on with the same wait, and the right PIN ends it all.
        save_tries(&f, &g);
        assert!((880..=900).contains(&left(&load_tries(&f, true))));
        assert!(g.try_pin(|| true, Instant::now() + Duration::from_secs(901)).is_ok());
        fs::write(&f, "").unwrap();
        assert!(left(&load_tries(&f, true)) > 0, "an emptied file is a missing one");
        // A key from before says nothing about the file, so nobody waits after the update.
        assert!(load_tries(&f, false).wait_until.is_none());
        let old = "v1$c2FsdA==$aGFzaA==\n";
        assert!(!counts(old) && counts(&format!("{}{COUNTS}\n", old.trim())) && counts(&make_key("a pin").unwrap()));
    }

    #[test]
    fn the_pin_is_in_no_file() {
        let d = tmp("nopin");
        let (key, tries) = (d.join("private.key"), d.join("private.tries"));
        fs::write(&key, make_key("made up 7391").unwrap()).unwrap();
        let mut g = Gate::default();
        let said = g.try_pin(|| matches(&fs::read_to_string(&key).unwrap(), "made up 7392"), Instant::now()).unwrap_err();
        save_tries(&tries, &g);
        for t in [said, fs::read_to_string(&key).unwrap(), fs::read_to_string(&tries).unwrap()] { assert!(!t.contains("7391") && !t.contains("7392"), "{t}"); }
    }

    #[test]
    fn the_key_checks_the_pin_and_holds_no_pin() {
        let k = make_key("test pin").unwrap();
        assert!(k.starts_with("v1$") && !k.contains("test pin"));
        assert!(matches(&k, "test pin"));
        assert!(!matches(&k, "test pim"));
        assert!(!matches("v1$bad$key", "test pin"));
        assert_ne!(make_key("test pin").unwrap(), k, "a new salt each time");
    }

    #[test]
    fn each_wrong_pin_waits_longer_and_open_ends() {
        assert_eq!((1..=12).map(|n| wait_for(n).as_secs()).collect::<Vec<_>>(), [1, 2, 4, 8, 16, 32, 64, 128, 256, 512, 900, 900]);
        assert_eq!((wait_for(0).as_secs(), wait_for(u32::MAX).as_secs(), long(wait_for(1)), long(wait_for(5)), long(wait_for(8))), (0, 900, "1 second".into(), "16 seconds".into(), "3 minutes".into()));
        let mut g = Gate::default();
        let mut now = Instant::now();
        for n in 1..=4 {
            assert!(g.try_pin(|| false, now).unwrap_err().contains(&long(wait_for(n))));
            assert!(g.try_pin(|| panic!("not even looked at"), now + wait_for(n) / 2).is_err(), "the right PIN waits too");
            assert_eq!(g.wrong, n, "a try during the wait does not count");
            now += wait_for(n);
        }
        assert!(g.try_pin(|| true, now).is_ok());
        assert_eq!(g.wrong, 0);
        assert!(g.open(now + Duration::from_secs(60)));
        assert!(!g.open(now + OPEN_FOR));
    }

    #[test]
    fn a_key_that_cannot_be_read_is_not_no_pin() {
        let d = tmp("key");
        assert_eq!(read_key(&d.join("none.key")), Ok(None));
        fs::write(d.join("a.key"), "v1$a$b").unwrap();
        assert_eq!(read_key(&d.join("a.key")), Ok(Some("v1$a$b".into())));
        fs::write(d.join("bad.key"), [0xFF, 0xFE, 0x00]).unwrap();
        assert!(read_key(&d.join("bad.key")).is_err());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn what_an_older_version_left_outside_follows() {
        let h = home("gather");
        let (m, p) = (h.photos.join("2023/2023-01"), h.private().join("2023/2023-01"));
        // `c.xmp` is of another photo that is still here.
        for f in [p.join("b.jpg"), p.join("c.jpg"), m.join("b.jpg.json"), m.join("c.heic"), m.join("c.xmp")] { fs::create_dir_all(f.parent().unwrap()).unwrap(); fs::write(f, "x").unwrap(); }
        assert_eq!(list_in(&h).items.len(), 2);
        assert!(p.join("b.jpg.json").is_file() && !m.join("b.jpg.json").exists() && m.join("c.xmp").is_file());
    }

    #[test]
    fn the_private_list_has_all_kinds_and_albums() {
        let h = home("vault");
        hide::shift(&h, album_job(&h, "Sea", false).unwrap()).unwrap();
        let v = list_in(&h);
        // `open.jpg` was in the album, so it is hidden too.
        assert_eq!(v.items.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["open", "secret-a", "secret-b", "secret-c"]);
        assert_eq!((v.albums.len(), v.albums[0].name.as_str(), v.albums[0].items.len(), v.albums[0].out.len()), (1, "Sea", 4, 0));
        assert!(album_job(&h, "Sea", false).is_err() && album_job(&h, r"..\Sea", false).is_err());
        // One that comes back by hand, in File Explorer, is told as not hidden, and goes with the rest.
        fs::rename(h.place(CLIP, true), h.place(CLIP, false)).unwrap();
        assert_eq!(list_in(&h).albums[0].out, [CLIP]);
        assert_eq!(hide::shift(&h, album_job(&h, "Sea", true).unwrap()).unwrap().gone, 1);
        assert!(list_in(&h).albums[0].out.is_empty());
    }

    #[test]
    fn a_private_album_takes_only_what_is_hidden() {
        let h = home("edit");
        hide::shift(&h, job(true, &[PHOTO])).unwrap();
        let add = |r: &str| edit_in(&h, "Secret".into(), Edit::Add(vec![r.into()]));
        assert!(add(CLIP).is_err() && add("../x.jpg").is_err());
        assert_eq!(add(PHOTO).unwrap(), "Secret");
        edit_in(&h, "Secret".into(), Edit::Cover(PHOTO.into())).unwrap();
        assert_eq!(edit_in(&h, "Secret".into(), Edit::Rename("Quiet".into())).unwrap(), "Quiet");
        assert_eq!(list_in(&h).albums, [Album { name: "Quiet".into(), cover: PHOTO.into(), items: vec![PHOTO.into()], out: vec![] }]);
        edit_in(&h, "Quiet".into(), Edit::Take(vec![PHOTO.into()])).unwrap();
        assert!(list_in(&h).albums[0].items.is_empty() && h.place(PHOTO, true).is_file());
        assert!(edit_in(&h, "None".into(), Edit::Take(vec![])).is_err());
        assert!(albums::list_in(&h.albums).iter().all(|a| a.name == "Sea"), "no private name outside");
    }

    #[test]
    fn a_hidden_file_is_read_only_while_it_is_open() {
        let p = Home::here().private();
        let (one, up) = (p.join(r"2024\2024-03\a.jpg"), p.join(r"..\_private\a.jpg"));
        gate(|g| g.open_since = None);
        assert_eq!((may_show(&one), may_show(&PathBuf::from(text(&one).to_uppercase())), may_show(&p.with_file_name("2024").join("a.jpg"))), (Some(false), Some(false), None));
        open_for_a_test();
        assert_eq!((may_show(&one), may_show(&up)), (Some(true), Some(false)));
        close();
        assert_eq!(may_show(&one), Some(false), "the lock counts for a file that was shown before");
    }

    #[test]
    fn undo_works_once_and_not_for_long() {
        let n = keep_undo(job(true, &[PHOTO]));
        assert!(take_undo(n + 1, Instant::now()).is_err());
        assert!(take_undo(n, Instant::now() + UNDO_FOR).is_err());
        assert!(take_undo(n, Instant::now()).is_ok() && take_undo(n, Instant::now()).is_err());
    }

    #[test]
    fn the_words_say_how_many_stayed_and_no_name() {
        let went = |gone, codes: &[i32]| Went { gone, stayed: codes.iter().map(|c| std::io::Error::from_raw_os_error(*c)).collect(), named: Ok(()), back: Job::default() };
        assert_eq!(left(true, &went(3, &[])), "");
        assert_eq!(left(true, &went(0, &[32])), "It stayed where it was and is not hidden. Another program has it open.");
        assert_eq!(left(true, &went(3, &[32, 32])), "2 of 5 stayed where they were and are not hidden. Another program has them open.");
        assert_eq!(left(false, &went(1, &[32])), "1 of 2 is still hidden. Another program has it open.");
    }
}
