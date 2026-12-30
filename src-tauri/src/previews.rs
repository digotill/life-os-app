//! The small copies that the walls show: `%LOCALAPPDATA%\LifeOSDesktop\thumbs\<key>.jpg`, 640 pixels on the longer side.
//! Up to v12 they had 320. Such a small one is made again under its own name, so everything that finds a copy by its key goes
//! on as before: a rename, the bin, and above all hiding a photo. It shows until the better one is in its place.
//! Small is what is older than the file `made-640.since` in that folder, so nobody has to open 30,000 pictures to know.
//! The page asks for the ones on the screen (`photo_preview`). `start` makes the others, one at a time with the least priority,
//! and goes round again when files came after the time that `made-shots.done` tells. Only the copies are written here. The pictures are read.

use crate::captures;
use crate::library::{cloud_only, mtime, text, thumb_key, thumbs_dir};
use crate::photos::{cache_file, library_files, make_preview};
use serde::Deserialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use std::{fs, io, thread};

type R<T> = Result<T, String>;

/// The longer side of a copy, in pixels.
pub(crate) const SIDE: u32 = 640;

/// When the copies of 640 pixels began: at the first look with this version. Never, when the folder cannot be written.
fn since(dir: &Path) -> SystemTime {
    let f = dir.join("made-640.since");
    if !f.is_file() { let _ = fs::create_dir_all(dir); let _ = fs::OpenOptions::new().write(true).create_new(true).open(&f); }
    fs::metadata(&f).and_then(|m| m.modified()).unwrap_or(UNIX_EPOCH)
}

/// The copies that are there: the file name, and whether it is a small one. One look at the folder, not one at each file.
pub(crate) fn there(dir: &Path) -> HashMap<String, bool> {
    let since = since(dir);
    fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| Some((e.file_name().into_string().ok()?, e.metadata().and_then(|m| m.modified()).is_ok_and(|t| t < since)))).collect()
}

fn small(copy: &Path, dir: &Path) -> bool { fs::metadata(copy).and_then(|m| m.modified()).is_ok_and(|t| t < since(dir)) }

/// Counts as one of 640 from now on.
fn mark(copy: &Path, dir: &Path) {
    // The clock may have been put back since: a new one is never older than the first.
    if let Ok(f) = fs::OpenOptions::new().write(true).open(copy) { let _ = f.set_modified(SystemTime::now().max(since(dir) + Duration::from_secs(1))); }
}

/// Tries for a second when another program has the file open. Mostly that is ffmpeg, which reads a picture for its copy.
pub(crate) fn patient<T>(mut go: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    const IN_USE: [i32; 2] = [32, 5]; // ERROR_SHARING_VIOLATION, and ERROR_ACCESS_DENIED for one that is to be replaced
    for _ in 0..10 {
        match go() { Err(e) if e.raw_os_error().is_some_and(|n| IN_USE.contains(&n)) => thread::sleep(Duration::from_millis(100)), done => return done }
    }
    go()
}

/// Where a copy is made before it takes its name. Each maker has a file of its own: two pages can ask for one picture at the same
/// time, and so can two programs. The name starts with the key, so hiding the photo finds a half made one too.
pub(crate) fn part_of(out: &Path) -> PathBuf {
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    out.with_extension(format!("{}-{}.part.jpg", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)))
}

/// Puts a finished copy in its place, over the small one.
pub(crate) fn put(part: &Path, out: &Path) -> R<()> {
    mark(part, out.parent().unwrap_or(Path::new("")));
    patient(|| fs::rename(part, out)).map_err(|e| { let _ = fs::remove_file(part); e.to_string() })
}

/// The copy of a picture or video: made when there is none, and made again when it is a small one, unless the app is to `rest`.
/// A copy that cannot be made better stays as it is.
pub(crate) fn of(src: &Path, dir: &Path, rest: bool) -> R<PathBuf> {
    let md = fs::metadata(src).map_err(|e| e.to_string())?;
    let out = dir.join(format!("{}.jpg", thumb_key(&text(src), md.len(), mtime(&md))));
    let had = out.is_file();
    if had && (rest || cloud_only(&md) || !small(&out, dir)) { return Ok(out); }
    if cloud_only(&md) { return Err("That one is only in the cloud".into()); } // to read it would download it
    let made = make_preview(src, &out, false, had);
    // Hidden or moved while the copy was being made: the copy goes too.
    if !src.is_file() { let _ = fs::remove_file(&out); return Err("That photo is not there any more".into()); }
    match made {
        Err(e) if !had => Err(e),
        // The file opens and ffmpeg cannot read it: asking again and again does not help.
        Err(_) => { if crate::convert::tool("ffmpeg").is_some() && fs::File::open(src).is_ok() { mark(&out, dir); } Ok(out) }
        Ok(()) => Ok(out),
    }
}

// ---- The line of what the pages ask for: the newest wish first, and one that nobody looks at any more goes ----

/// So many copies are made at one time for the pages.
const PLACES: usize = 4;
/// What a page hears for a wish that was taken back (previews.ts knows the word).
const BACK: &str = "taken back";

struct Line { busy: usize, last: u64, waits: Vec<(u64, String)> }
struct Desk { line: Mutex<Line>, moved: Condvar }
/// One of the places, until it is dropped.
struct Place<'a>(&'a Desk);
static DESK: Desk = Desk::new();

impl Desk {
    const fn new() -> Desk { Desk { line: Mutex::new(Line { busy: 0, last: 0, waits: Vec::new() }), moved: Condvar::new() } }
    fn line(&self) -> MutexGuard<'_, Line> { self.line.lock().unwrap_or_else(PoisonError::into_inner) }
    /// Waits for a place. None when the wish was taken back meanwhile.
    fn place(&self, key: &str) -> Option<Place<'_>> {
        let mut l = self.line();
        l.last += 1;
        let me = l.last;
        l.waits.push((me, key.into()));
        loop {
            let at = l.waits.iter().position(|w| w.0 == me)?;
            if l.busy < PLACES && at + 1 == l.waits.len() {
                l.waits.pop();
                l.busy += 1;
                self.moved.notify_all(); // there may be a place for the next one too
                return Some(Place(self));
            }
            l = self.moved.wait(l).unwrap_or_else(PoisonError::into_inner);
        }
    }
    fn back(&self, keys: &[String]) { self.line().waits.retain(|w| !keys.contains(&w.1)); self.moved.notify_all(); }
}
impl Drop for Place<'_> {
    fn drop(&mut self) { self.0.line().busy -= 1; self.0.moved.notify_all(); }
}

/// This thread stands behind the page while it lives: four large pictures read at once made a scroll through new screenshots stutter.
struct Behind;
impl Behind { fn new() -> Self { rank(windows_sys::Win32::System::Threading::THREAD_PRIORITY_BELOW_NORMAL); Behind } }
impl Drop for Behind { fn drop(&mut self) { rank(windows_sys::Win32::System::Threading::THREAD_PRIORITY_NORMAL); } }
fn rank(n: i32) { use windows_sys::Win32::System::Threading::{GetCurrentThread, SetThreadPriority}; unsafe { SetThreadPriority(GetCurrentThread(), n) }; }

/// The copy that a page asks for, when its turn has come.
pub(crate) fn asked(src: &Path, key: &str) -> R<PathBuf> { let _place = DESK.place(key).ok_or(BACK)?; let _behind = Behind::new(); of(src, &thumbs_dir(), previews_rest()) }

/// Work that may take long goes to a thread of its own. The app has one thread for each core to answer the pages, and a command
/// keeps one until it is done: with as many wishes as cores in the line above, nothing got an answer any more, not even the list
/// of the photos.
async fn apart<T: Send + 'static>(work: impl FnOnce() -> R<T> + Send + 'static) -> R<T> { tauri::async_runtime::spawn_blocking(work).await.map_err(|e| e.to_string())? }
#[tauri::command]
pub async fn photo_preview(path: String, key: String, full: bool) -> R<crate::photos::Preview> { apart(move || crate::photos::photo_preview(path, key, full)).await }

/// Nobody looks at these any more. One that is being made is finished: it is kept, and the next look finds it.
#[tauri::command]
pub fn previews_back(keys: Vec<String>) { DESK.back(&keys) }

/// Battery saver is on, so nothing is made that can wait. The page asks before it makes a copy better.
#[tauri::command(async)]
pub fn previews_rest() -> bool { crate::apps::win::saver() }

// ---- The others, in the background ----

#[derive(Deserialize)]
struct Pic { path: String, key: String, #[serde(default)] cloud: bool }
#[derive(Deserialize)]
struct Saved { library: Vec<Pic>, review: Vec<Pic> }

/// The pictures with no copy or a small one, in the order of the list. None that would have to be downloaded first.
fn due(list: Vec<Pic>, there: &HashMap<String, bool>) -> Vec<String> {
    list.into_iter().filter(|p| !p.cloud && there.get(&format!("{}.jpg", p.key)).is_none_or(|small| *small)).map(|p| p.path).collect()
}

/// Photos first, newest month first, then the screenshots.
/// None before the first scan of the photos. The copies of clips are the page's work, it looks for a good moment in each.
fn waiting(dir: &Path) -> Option<Vec<String>> {
    let all: Saved = serde_json::from_slice(&fs::read(cache_file()).ok()?).ok()?;
    let there = there(dir);
    let shots = captures::all("shots").unwrap_or_default().into_iter().flat_map(|f| f.scan(true));
    Some(due(all.library.into_iter().chain(all.review).chain(shots.map(|c| Pic { path: c.path, key: c.key, cloud: c.cloud })).collect(), &there))
}

/// The rest after a copy that took `took`. Short when nobody sits here and the laptop is plugged in, long when he works.
pub(crate) fn pause(took: Duration, alone: bool) -> Duration { if alone { took / 4 } else { (took * 4).max(Duration::from_secs(1)) } }

/// Nothing else to do: no battery saver, no game or film, nothing playing, no dictation.
pub(crate) fn free() -> bool { !crate::apps::win::saver() && crate::foryou::quiet() && crate::apps::installed::game_running().is_none() }

/// Makes the copies one after another. False when something else came up.
fn work(list: &[String], dir: &Path) -> bool {
    let mut looked = Instant::now();
    for p in list {
        if looked.elapsed() > Duration::from_secs(20) { if !free() { return false; } looked = Instant::now(); }
        if crate::apps::win::saver() || !crate::foryou::quiet() { return false; }
        let one = std::slice::from_ref(p);
        // It may be hidden, renamed or in the bin by now.
        let Ok(src) = library_files(one).or_else(|_| captures::find("shots", one).map(|f| f.into_iter().map(|x| x.1).collect())) else { continue };
        let began = Instant::now();
        let _ = of(&src[0], dir, false);
        thread::sleep(pause(began.elapsed(), crate::apps::win::idle() > Duration::from_secs(60) && !crate::apps::win::on_battery()));
    }
    true
}

/// Something came since the last round over all photos: that one is as old as its mark. A list that is changed all day is read every ten minutes at most.
fn again(list: Option<SystemTime>, done: Option<SystemTime>, now: SystemTime) -> bool {
    match (list, done) {
        (_, None) => true,
        (Some(l), Some(d)) => l > d && now.duration_since(d).is_ok_and(|t| t > Duration::from_secs(600)),
        _ => false,
    }
}

pub fn start() {
    let _ = thread::Builder::new().name("previews".into()).spawn(|| {
        let dir = thumbs_dir();
        let done = dir.join("made-shots.done"); // up to v18 it was made-640.done, and most screenshots had no copy
        let _ = since(&dir); // before anything new is made, so that counts as new
        thread::sleep(Duration::from_secs(180)); // the start has enough to do
        let at = |f: &Path| fs::metadata(f).and_then(|m| m.modified()).ok();
        loop {
            let began = SystemTime::now();
            if ["/photos", "/photos/screenshots"].into_iter().any(crate::settings::page_on) && again(at(&cache_file()), at(&done), began) && free() {
                if let Some(list) = waiting(&dir) {
                    // As old as its begin: what came meanwhile has its turn in the next round.
                    if work(&list, &dir) && let Ok(f) = fs::File::create(&done) { let _ = f.set_modified(began); }
                }
            }
            thread::sleep(Duration::from_secs(60));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("life-os-previews-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }
    fn old(f: &Path) { fs::File::options().write(true).open(f).unwrap().set_modified(SystemTime::now() - Duration::from_secs(3600)).unwrap(); }

    #[test]
    fn what_was_there_before_is_small_and_a_new_one_is_not() {
        let d = tmp("since");
        fs::write(d.join("a.jpg"), "old").unwrap();
        old(&d.join("a.jpg"));
        assert_eq!(there(&d)["a.jpg"], true);
        fs::write(d.join("b.part.jpg"), "new").unwrap();
        put(&d.join("b.part.jpg"), &d.join("b.jpg")).unwrap();
        put(&d.join("a.jpg"), &d.join("a.jpg")).unwrap(); // over itself, as when it is made again
        let now = there(&d);
        assert_eq!((now["a.jpg"], now["b.jpg"], now.contains_key("b.part.jpg")), (false, false, false));
        // With the clock put back, what is made then is still a new one.
        fs::File::options().write(true).open(d.join("made-640.since")).unwrap().set_modified(SystemTime::now() + Duration::from_secs(9000)).unwrap();
        fs::write(d.join("c.part.jpg"), "new").unwrap();
        put(&d.join("c.part.jpg"), &d.join("c.jpg")).unwrap();
        assert!(!there(&d)["c.jpg"] && there(&d)["b.jpg"]);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn only_what_is_missing_or_small_waits_and_nothing_online() {
        let pic = |k: &str, cloud| Pic { path: format!("C:/{k}"), key: k.into(), cloud };
        let there = HashMap::from([("small.jpg".to_string(), true), ("good.jpg".into(), false), ("away.jpg".into(), true)]);
        assert_eq!(due(vec![pic("good", false), pic("small", false), pic("away", true), pic("none", false)], &there), ["C:/small", "C:/none"]);
    }

    #[test]
    fn photos_that_came_later_have_their_turn_too() {
        let t = |s| UNIX_EPOCH + Duration::from_secs(s);
        assert!(again(Some(t(1)), None, t(2)) && again(None, None, t(2)), "never done");
        assert!(!again(Some(t(100)), Some(t(200)), t(9000)), "nothing new");
        assert!(again(Some(t(300)), Some(t(200)), t(900)));
        assert!(!again(Some(t(300)), Some(t(200)), t(400)), "not all day long");
    }

    #[test]
    fn it_rests_longer_while_he_works() {
        let ms = Duration::from_millis;
        assert_eq!([pause(ms(400), true), pause(ms(400), false), pause(ms(50), false)], [ms(100), ms(1600), ms(1000)]);
    }

    #[test]
    fn a_small_copy_is_made_again_and_stays_when_that_fails() {
        let Some(ff) = crate::convert::tool("ffmpeg") else { return };
        let (d, pics) = (tmp("again"), tmp("again-pics"));
        let make = |f: &Path, size: &str| {
            use std::os::windows::process::CommandExt;
            assert!(std::process::Command::new(&ff).args(["-v", "error", "-nostdin", "-y", "-f", "lavfi", "-i", &format!("testsrc=size={size}:rate=1:duration=1"), "-frames:v", "1"]).arg(f).creation_flags(crate::convert::NO_WINDOW).output().unwrap().status.success());
        };
        let size = |f: &Path| crate::photos::jpeg_size(&fs::read(f).unwrap()).unwrap();
        let key = |f: &Path| { let m = fs::metadata(f).unwrap(); d.join(format!("{}.jpg", thumb_key(&text(f), m.len(), mtime(&m)))) };
        // The picture itself is only read.
        let (big, bad, tiny) = (pics.join("big.jpg"), pics.join("bad.jpg"), pics.join("tiny.png"));
        make(&big, "1600x1200");
        make(&tiny, "200x100");
        fs::write(&bad, "no picture").unwrap();
        for f in [&big, &bad] { fs::write(key(f), "the small one").unwrap(); old(&key(f)); }
        let was = [&big, &bad, &tiny].map(|f| fs::read(f).unwrap());
        assert_eq!(of(&big, &d, true).unwrap(), key(&big));
        assert_eq!(fs::read(key(&big)).unwrap(), b"the small one", "battery saver: it waits");
        assert_eq!(size(&of(&big, &d, false).unwrap()), (SIDE, 480));
        assert_eq!(size(&of(&tiny, &d, true).unwrap()), (200, 100), "a missing one is always made, and never larger than the picture");
        assert_eq!(fs::read(of(&bad, &d, false).unwrap()).unwrap(), b"the small one");
        assert!(there(&d).values().all(|small| !small), "and none of them is asked for again");
        assert!([&big, &bad, &tiny].map(|f| fs::read(f).unwrap()) == was);
        assert_eq!(fs::read_dir(&d).unwrap().count(), 4, "three copies, the mark, and no half one");
        // The old and the new page ask for the same one while the page changes: both get it.
        let twice = pics.join("twice.jpg");
        make(&twice, "1600x1200");
        std::thread::scope(|s| { let all: Vec<_> = (0..4).map(|_| s.spawn(|| of(&twice, &d, false))).collect(); for t in all { assert_eq!(t.join().unwrap().unwrap(), key(&twice)); } });
        assert_eq!(size(&key(&twice)), (SIDE, 480));
        assert_eq!(fs::read_dir(&d).unwrap().count(), 5, "one copy more, and no half one");
        // Hidden while it is made: there is no copy left.
        fs::remove_file(&tiny).unwrap();
        assert!(of(&tiny, &d, false).is_err());
        for d in [d, pics] { let _ = fs::remove_dir_all(d); }
    }

    #[test]
    fn the_newest_wish_goes_first_and_one_taken_back_never() {
        let (desk, made) = (Desk::new(), Mutex::new(Vec::new()));
        let full: Vec<_> = (0..PLACES).map(|i| desk.place(&i.to_string()).unwrap()).collect();
        thread::scope(|s| {
            for key in ["old", "gone", "new"] {
                let n = desk.line().waits.len();
                let (desk, made) = (&desk, &made);
                s.spawn(move || { if let Some(_place) = desk.place(key) { made.lock().unwrap().push(key); thread::sleep(Duration::from_millis(20)); } });
                while desk.line().waits.len() == n { thread::yield_now(); }
            }
            desk.back(&["gone".into()]);
            assert!(made.lock().unwrap().is_empty(), "all places are taken");
            let mut full = full.into_iter();
            drop(full.next()); // one place: they go one after the other
            while made.lock().unwrap().len() < 2 { thread::yield_now(); }
            drop(full);
        });
        assert_eq!(*made.lock().unwrap(), ["new", "old"]);
        assert_eq!(desk.line().busy, 0, "each place is given back");
    }

    #[test]
    fn many_wishes_in_the_line_keep_nobody_else_waiting() {
        static FULL: Desk = Desk::new();
        let places: Vec<_> = (0..PLACES).map(|i| FULL.place(&i.to_string()).unwrap()).collect();
        let many = thread::available_parallelism().map_or(8, |n| n.get()) * 3;
        let wishes: Vec<_> = (0..many).map(|i| tauri::async_runtime::spawn(apart(move || Ok(FULL.place(&format!("w{i}")).is_some())))).collect();
        let end = Instant::now() + Duration::from_secs(20);
        while FULL.line().waits.len() < many { assert!(Instant::now() < end, "only {} of {many} wishes stand in the line", FULL.line().waits.len()); thread::sleep(Duration::from_millis(5)); }
        // The list of the photos, asked for while all of them wait.
        let (say, heard) = std::sync::mpsc::channel();
        tauri::async_runtime::spawn(async move { let _ = say.send(()); });
        assert!(heard.recv_timeout(Duration::from_secs(5)).is_ok(), "no command gets an answer");
        FULL.back(&(0..many).map(|i| format!("w{i}")).collect::<Vec<_>>());
        for w in wishes { assert_eq!(tauri::async_runtime::block_on(w).unwrap(), Ok(false)); }
        drop(places);
    }

    #[test]
    fn a_file_in_use_is_tried_again() {
        let mut n = 0;
        let mut go = |fails: u32, code: i32| { n = 0; patient(|| { n += 1; if n <= fails { Err(io::Error::from_raw_os_error(code)) } else { Ok(n) } }).ok() };
        assert_eq!((go(3, 32), go(1, 2)), (Some(4), None));
    }
}
