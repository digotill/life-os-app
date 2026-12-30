//! The scan of his photos as a program of its own: `life-os-scan.exe --scan`, a copy of Life OS in %LOCALAPPDATA%\LifeOSDesktop\scan. So it goes
//! on when Life OS closes, falls over or is replaced by a new build, and an install never has to stop it. It works for days, so that matters.
//!
//! He begins, pauses and sets the speed (scan.rs, by the files `on` and `speed`). Only new photos, after all were scanned once, begin by
//! themselves, and he can switch that off. It ends by itself when he pauses, when all photos
//! are done, and when a Life OS starts whose photos are read in another way (`format.txt`): that one goes on with a scan of its own.
//! After a fall or a new start of the laptop Life OS starts it again, at the photo where it was, as long as he did not pause it.

use crate::faces::{self, models};
use crate::faces::run::on;
use crate::notes::write_atomic;
use crate::things;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::thread::sleep;
use std::time::{Duration, Instant};
use std::fs;

const LOCK: &str = "Local\\LifeOSDesktop.Scan\0";
/// Count one up when the files in `things` or `faces` are written in another way. Another model counts by itself.
const FORMAT: u32 = 1;

pub(crate) fn dir() -> PathBuf { things::dir().with_file_name("scan") }
fn format() -> String { format!("{FORMAT} {} {}", things::SEEN, models::name()) }

/// Another program scans now, whichever build it came from.
pub(crate) fn running() -> bool {
    use windows_sys::Win32::{Foundation::CloseHandle, System::Threading::{OpenMutexW, SYNCHRONIZATION_SYNCHRONIZE}};
    let name: Vec<u16> = LOCK.encode_utf16().collect();
    unsafe { let h = OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, 0, name.as_ptr()); !h.is_null() && CloseHandle(h) != 0 }
}

/// A test build that shall scan for real (real-app.sh). It has no screen, which looks like a film over all of it.
pub(crate) fn trial() -> bool {
    static YES: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *YES.get_or_init(|| crate::apps::PRETEND.load(Relaxed) && std::env::var_os("LIFEOS_SCAN_TEST").is_some())
}

// ---- The scan itself ----

/// It ends: `on` says no from now on in this program, so nothing new begins.
pub(crate) static LEAVE: AtomicBool = AtomicBool::new(false);
/// So many of the two look at photos now.
static AT_WORK: AtomicUsize = AtomicUsize::new(0);
/// The things and the faces came to their end.
static DONE: [AtomicBool; 2] = [AtomicBool::new(false), AtomicBool::new(false)];

/// The photos of the last whole look at the things, as `faces::run::stands` says it. One that came later is new.
static SAW: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
pub(crate) fn saw(stands: String) { *SAW.lock().unwrap_or_else(|e| e.into_inner()) = stands; }

/// One look through all photos, of the things (0) or the faces (1).
pub(crate) fn work<E>(which: usize, look: impl FnOnce() -> Result<bool, E>) -> Result<bool, E> {
    AT_WORK.fetch_add(1, Relaxed);
    DONE[which].store(false, Relaxed);
    let end = look();
    DONE[which].store(matches!(end, Ok(true)), Relaxed);
    AT_WORK.fetch_sub(1, Relaxed);
    end
}

/// Every thread of this program stands behind those of all others, also a photo that is half done when he comes back.
fn last_in_line() {
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, SetPriorityClass, IDLE_PRIORITY_CLASS};
    unsafe { SetPriorityClass(GetCurrentProcess(), IDLE_PRIORITY_CLASS) };
}

/// `life-os.exe --scan`. One at a time.
pub fn run() {
    if !crate::first_background(LOCK) { return; }
    last_in_line();
    let own = format();
    let hands = [things::start(), faces::scan()];
    let mut nothing: Option<Instant> = None;
    loop {
        sleep(Duration::from_secs(1));
        if fs::read_to_string(dir().join("format.txt")).is_ok_and(|f| f != own) { break; }
        // One of the two fell over: a fresh start, by Life OS.
        if hands.iter().any(|h| h.as_ref().is_none_or(std::thread::JoinHandle::is_finished)) { break; }
        if AT_WORK.load(Relaxed) == 0 && DONE[0].load(Relaxed) && (DONE[1].load(Relaxed) || !on(&faces::dir()) || !crate::scan::people()) { crate::scan::finish(&SAW.lock().unwrap_or_else(|e| e.into_inner())); break; }
        // Paused. A press soon after it finds the models still in memory.
        if on(&things::dir()) || on(&faces::dir()) { nothing = None; } else if nothing.get_or_insert_with(Instant::now).elapsed() > Duration::from_secs(20) { break; }
    }
    // What was seen is written before it goes.
    LEAVE.store(true, Relaxed);
    let asked = Instant::now();
    while AT_WORK.load(Relaxed) > 0 && asked.elapsed() < Duration::from_secs(120) { sleep(Duration::from_millis(200)); }
}

// ---- Life OS looks after it ----

/// So often it may fall over, each time within minutes, before it stays down and says so.
const FALLS: u32 = 3;

/// Whether to start it now. `last`: when it was started the last time, `falls`: how often it ended by itself soon after.
fn begin(wanted: bool, running: bool, last: Option<Duration>, falls: &mut u32) -> bool {
    if !wanted { *falls = 0; return false; }
    if running { return false; }
    match last {
        Some(t) if t < Duration::from_secs(300) => *falls += 1,
        _ => *falls = 0,
    }
    *falls < FALLS
}

/// In the background program: starts the scan while he wants it and it does not run.
pub fn keep() {
    let _ = std::thread::Builder::new().name("scan".into()).spawn(|| {
        let _ = fs::create_dir_all(dir());
        // One of a build before, which reads photos in another way, sees this and goes.
        let (f, own) = (dir().join("format.txt"), format());
        if fs::read_to_string(&f).is_ok_and(|x| x != own) || !f.is_file() {
            let _ = write_atomic(&f, &own);
            while running() { sleep(Duration::from_secs(1)); }
        }
        things::tidy();
        faces::tidy();
        // After the start of the laptop everything else goes first.
        if unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() } < 300_000 { sleep(Duration::from_secs(90)); }
        let mut looked: Option<Instant> = None;
        let (mut last, mut falls, mut pressed) = (None::<Instant>, 0, crate::scan::Pressed::default());
        loop {
            sleep(Duration::from_secs(2));
            if pressed.again(&things::dir()) { (last, falls) = (None, 0); }
            if falls >= FALLS { continue; }
            if looked.is_none_or(|t| t.elapsed() > Duration::from_secs(60)) {
                looked = Some(Instant::now());
                // New photos, once a minute.
                if !running() { crate::scan::come(&crate::faces::run::stands(&crate::photos::stamp())); }
                if crate::scan::done_news() {
                    use crate::pill::{note, note::Open, Kind, Note};
                    note(Note { line: "Search them by who or what is in them".into(), open: Open::Page("/photos".into()), ..Note::new(Kind::Photos, "photos-done", "All your photos are scanned") });
                }
            }
            if begin(on(&things::dir()) || on(&faces::dir()), running(), last.map(|t| t.elapsed()), &mut falls) {
                last = Some(Instant::now());
                if let Err(e) = start() { falls = FALLS; crate::scan::fell(&format!("The scan could not start. {e}")); }
                sleep(Duration::from_secs(3));
            } else if falls >= FALLS { crate::scan::fell("The scan stopped by itself three times."); }
        }
    });
}

/// A copy, as Windows holds the file of a running program: an install could not write over it. Its own name, too, so nobody takes it for Life OS.
fn start() -> std::io::Result<()> {
    use std::os::windows::process::CommandExt;
    use windows_sys::Win32::System::Threading::{CREATE_BREAKAWAY_FROM_JOB, CREATE_NEW_PROCESS_GROUP, DETACHED_PROCESS};
    let (from, to) = (std::env::current_exe()?, dir().join("life-os-scan.exe"));
    let of = |p: &PathBuf| fs::metadata(p).ok().map(|m| (m.len(), m.modified().ok()));
    if of(&from) != of(&to) { fs::copy(&from, &to)?; }
    // A build may lean on files that lie beside it, and the copy lies alone.
    let mut path = from.parent().map(|p| p.as_os_str().to_owned()).unwrap_or_default();
    path.push(";");
    path.push(std::env::var_os("PATH").unwrap_or_default());
    let go = |flags| std::process::Command::new(&to).arg("--scan").current_dir(dir()).env("PATH", &path).creation_flags(flags)
        .stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn();
    let own = DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP;
    // Out of a group of programs that ends together, where that is allowed.
    go(own | CREATE_BREAKAWAY_FROM_JOB).or_else(|_| go(own)).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_started_while_he_wants_it_and_stays_down_after_three_falls() {
        let (mut falls, soon, late) = (0, Some(Duration::from_secs(60)), Some(Duration::from_secs(3600)));
        assert!(!begin(false, false, None, &mut falls), "only he begins it");
        assert!(begin(true, false, None, &mut falls), "he pressed");
        assert!(!begin(true, true, soon, &mut falls), "it runs, also one of the build before");
        assert!(begin(true, false, late, &mut falls) && falls == 0, "it fell over after an hour");
        assert!(begin(true, false, soon, &mut falls) && begin(true, false, soon, &mut falls));
        assert!(!begin(true, false, soon, &mut falls) && falls == FALLS);
        assert!(!begin(false, false, soon, &mut falls) && falls == 0, "he paused");
    }

    #[test]
    fn the_scan_stands_behind_all_other_programs() {
        use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetPriorityClass, SetPriorityClass, IDLE_PRIORITY_CLASS};
        let was = unsafe { GetPriorityClass(GetCurrentProcess()) };
        last_in_line();
        assert_eq!(unsafe { GetPriorityClass(GetCurrentProcess()) }, IDLE_PRIORITY_CLASS);
        unsafe { SetPriorityClass(GetCurrentProcess(), was) };
    }

    #[test]
    fn one_look_counts_as_work_and_only_a_whole_one_as_done() {
        assert_eq!(work(0, || { assert!(AT_WORK.load(Relaxed) > 0); Ok::<_, ()>(false) }), Ok(false));
        assert!(!DONE[0].load(Relaxed));
        assert_eq!(work(0, || Ok::<_, ()>(true)), Ok(true));
        assert!(DONE[0].load(Relaxed) && work(0, || Err(())).is_err() && !DONE[0].load(Relaxed));
    }
}
