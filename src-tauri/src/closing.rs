//! The window closes: first the page brings every typed word to its file, then this process ends.
//!
//! All ways out come here: the X, Alt+F4 and the taskbar (WM_CLOSE), "Quit" near the clock, which asks the window from the
//! background process, and Windows itself when it signs out, starts again or updates the program (WM_QUERYENDSESSION).
//! The page answers with `window_closing` (src/lib/shell/closing.ts): go, or stay when some words reached no file. A page that
//! does not answer keeps the window open for `LIMIT` at most.

use std::sync::{Condvar, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};
use windows::core::{w, BOOL};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Shutdown::{ShutdownBlockReasonCreate, ShutdownBlockReasonDestroy};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::*;

/// A page with nothing to save answers sooner. After this the window leaves the screen, and the saves go on.
const SOON: Duration = Duration::from_millis(150);
/// A save into a file that OneDrive holds gives up after 1.8 s (notes.rs), so the page can still say so.
const LIMIT: Duration = Duration::from_millis(2500);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Said {
    Go,
    /// Some words are in no file yet.
    Stay,
    /// He opened Life OS again meanwhile.
    Back,
}

#[derive(Clone, Copy, PartialEq)]
enum Stage { Open, Asked, Ending }
struct Now { stage: Stage, turn: u32, said: Option<Said> }

/// One question to the page at a time.
struct Door { now: Mutex<Now>, told: Condvar }

impl Door {
    const fn new() -> Self { Self { now: Mutex::new(Now { stage: Stage::Open, turn: 0, said: None }), told: Condvar::new() } }
    fn now(&self) -> MutexGuard<'_, Now> { self.now.lock().unwrap_or_else(|e| e.into_inner()) }

    /// The number of the question, and true when this call is the one that has to ask it.
    fn ask(&self) -> (u32, bool) {
        let mut n = self.now();
        let new = n.stage == Stage::Open;
        if new { *n = Now { stage: Stage::Asked, turn: n.turn.wrapping_add(1), said: None }; }
        (n.turn, new)
    }
    /// The first answer counts, and an answer to an older question is none.
    fn tell(&self, turn: Option<u32>, said: Said) {
        let mut n = self.now();
        if n.stage == Stage::Open || turn.is_some_and(|t| t != n.turn) || (n.said.is_some() && said != Said::Back) { return; }
        n.said = Some(said);
        self.told.notify_all();
    }
    fn hear(&self, turn: u32, wait: Duration) -> Option<Said> {
        let (n, _) = self.told.wait_timeout_while(self.now(), wait, |n| n.turn == turn && n.said.is_none()).unwrap_or_else(|e| e.into_inner());
        if n.turn == turn { n.said } else { None }
    }
    fn at(&self, stage: Stage) { self.now().stage = stage; }
    /// The window goes for good, unless he came back meanwhile.
    fn ends(&self) { let mut n = self.now(); (n.stage, n.said) = (Stage::Ending, None); }
    fn ending(&self) -> bool { self.now().stage == Stage::Ending }
}
static DOOR: Door = Door::new();

/// The window was asked to close.
pub fn ask(app: &AppHandle) {
    let (turn, new) = DOOR.ask();
    if !new { return; }
    let app = app.clone();
    // On a thread: the page answers through the window's own one.
    std::thread::spawn(move || {
        let _ = app.emit("closing", turn);
        let said = DOOR.hear(turn, SOON).or_else(|| { hide(&app); DOOR.hear(turn, LIMIT - SOON) });
        if matches!(said, Some(Said::Stay | Said::Back)) { return stay(&app); }
        DOOR.ends();
        hide(&app);
        crate::private::private_lock();
        crate::claude::used::settle();
        if DOOR.hear(turn, Duration::ZERO).is_some() { return stay(&app); }
        // A save that is under way ends first, and none begins after it.
        let _saving = crate::notes::saving_within(1000);
        crate::crash::ended();
        app.exit(0);
        std::thread::sleep(Duration::from_secs(2));
        std::process::exit(0);
    });
}
fn hide(app: &AppHandle) { if let Some(w) = app.get_webview_window("main") { let _ = w.hide(); } }
fn stay(app: &AppHandle) {
    DOOR.at(Stage::Open);
    front(app);
}
/// The window as it was, in front.
pub fn front(app: &AppHandle) {
    let Some(w) = app.get_webview_window("main") else { return };
    let _ = w.unminimize();
    let _ = w.show();
    let _ = w.set_focus();
}
/// Life OS was opened again: a window that is closing stays.
pub fn back() { DOOR.tell(None, Said::Back); }

/// The page's answer: every typed word is in its file, or was given up with a second press.
#[tauri::command(async)]
pub fn window_closing(turn: u32, go: bool) { DOOR.tell(Some(turn), if go { Said::Go } else { Said::Stay }); }

// ---- After a crash ----

/// Typed words that are in no file yet (src/lib/shell/left.svelte.ts). The page writes them here while he types, for a window that ends
/// without a word: a crash, a forced end, no power. On this laptop alone, never in OneDrive.
fn typed_file() -> std::path::PathBuf { crate::foryou::local().join("typed.json") }

#[tauri::command(async)]
pub fn typed_left() -> String { std::fs::read_to_string(typed_file()).unwrap_or_default() }

#[tauri::command(async)]
pub fn typed_keep(words: String) -> Result<(), String> { keep_in(&typed_file(), &words) }

fn keep_in(p: &std::path::Path, words: &str) -> Result<(), String> {
    if !words.is_empty() { return crate::notes::write_atomic(p, words); }
    match std::fs::remove_file(p) { Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()), _ => Ok(()) }
}

// ---- Windows signs out ----

static APP: OnceLock<AppHandle> = OnceLock::new();

/// On the thread of the window.
pub fn watch(w: &tauri::WebviewWindow) {
    let _ = APP.set(w.app_handle().clone());
    if let Ok(h) = w.hwnd() { let _ = listen(h); }
}
fn listen(h: HWND) -> BOOL { unsafe { SetWindowSubclass(h, Some(hears), 0x4C51, 0) } }

unsafe extern "system" fn hears(h: HWND, msg: u32, w: WPARAM, l: LPARAM, _: usize, _: usize) -> LRESULT {
    unsafe {
        match msg {
            WM_QUERYENDSESSION if !may_end(h) => return LRESULT(0),
            WM_ENDSESSION if w.0 != 0 => crate::crash::ended(),
            WM_ENDSESSION if w.0 == 0 => { let _ = ShutdownBlockReasonDestroy(h); }
            _ => {}
        }
        DefSubclassProc(h, msg, w, l)
    }
}

/// Windows waits for this answer, and ends the program right after a yes. So the saves come first. The page needs this very thread
/// to answer: messages go on while it waits.
fn may_end(h: HWND) -> bool {
    if DOOR.ending() { return true; }
    let (turn, new) = DOOR.ask();
    if new && let Some(app) = APP.get().cloned() { std::thread::spawn(move || app.emit("closing", turn)); }
    let until = Instant::now() + LIMIT;
    let mut said = None;
    while said.is_none() && Instant::now() < until {
        let mut m = MSG::default();
        while unsafe { PeekMessageW(&mut m, None, 0, 0, PM_REMOVE) }.as_bool() {
            if m.message == WM_QUIT { unsafe { PostQuitMessage(m.wParam.0 as i32) }; return true; }
            unsafe { let _ = TranslateMessage(&m); DispatchMessageW(&m); }
        }
        said = DOOR.hear(turn, Duration::from_millis(10));
    }
    // The next question is a new one: Windows can ask again after a no, and a yes can be taken back by another program.
    if new { DOOR.at(Stage::Open); }
    unsafe {
        let stays = said == Some(Said::Stay);
        let _ = if stays { ShutdownBlockReasonCreate(h, w!("Something in Life OS is not saved or still runs.")) } else { ShutdownBlockReasonDestroy(h) };
        !stays
    }
}

// ---- "Quit" near the clock ----

/// In the background process: each window of this very program saves and closes as with its X. False when one stays open, because
/// some words are in no file.
pub fn close_windows() -> bool {
    use windows_sys::Win32::{Foundation::{CloseHandle, WAIT_TIMEOUT}, System::Threading::{OpenProcess, TerminateProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE}};
    let mut all = true;
    for (h, pid) in windows_of("Life OS") {
        unsafe {
            let p = OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_TERMINATE, 0, pid);
            if p.is_null() { continue; }
            let _ = AllowSetForegroundWindow(pid); // it may come to the front with what it has to say
            let _ = PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0));
            let mut open = WaitForSingleObject(p, 8000) == WAIT_TIMEOUT;
            if open && IsHungAppWindow(h).as_bool() { TerminateProcess(p, 1); open = false; }
            CloseHandle(p);
            all &= !open;
        }
    }
    all
}

/// The windows with this title that another process of the same program file owns. A test build never closes the installed app.
fn windows_of(title: &str) -> Vec<(HWND, u32)> {
    let title: Vec<u16> = title.encode_utf16().chain([0]).collect();
    let me = std::env::current_exe().and_then(|e| e.canonicalize()).ok();
    let (mut all, mut last) = (vec![], None);
    while let Ok(h) = unsafe { FindWindowExW(None, last, None, windows::core::PCWSTR(title.as_ptr())) } {
        last = Some(h);
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(h, Some(&mut pid)) };
        if pid != std::process::id() && me.is_some() && crate::pill::post::exe_of(pid).and_then(|e| e.canonicalize().ok()) == me { all.push((h, pid)); }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_words_are_kept_and_go_when_they_are_saved() {
        let p = std::env::temp_dir().join(format!("lifeos-typed-{}", std::process::id())).join("typed.json");
        keep_in(&p, "one").unwrap();
        keep_in(&p, "one and é").unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "one and é");
        keep_in(&p, "").unwrap();
        assert!(!p.exists());
        keep_in(&p, "").unwrap();
    }
    const SHORT: Duration = Duration::from_millis(30);

    #[test]
    fn a_question_has_one_answer_and_an_old_one_is_none() {
        let d = Door::new();
        d.tell(Some(0), Said::Go);
        let (one, new) = d.ask();
        assert!(new && d.hear(one, SHORT).is_none(), "nobody answered yet");
        assert_eq!(d.ask(), (one, false), "a second press on X while the first one waits");
        d.tell(Some(one.wrapping_sub(1)), Said::Go);
        assert_eq!(d.hear(one, SHORT), None, "an answer to the question before");
        d.tell(Some(one), Said::Stay);
        d.tell(Some(one), Said::Go);
        assert_eq!(d.hear(one, SHORT), Some(Said::Stay));
        d.at(Stage::Open);
        let (two, new) = d.ask();
        assert!(new && two != one && d.hear(two, SHORT).is_none(), "the second press asks anew");
    }

    #[test]
    fn opening_it_again_keeps_a_window_that_closes() {
        let d = Door::new();
        let (turn, _) = d.ask();
        d.tell(Some(turn), Said::Go);
        d.tell(None, Said::Back);
        assert_eq!(d.hear(turn, SHORT), Some(Said::Back));
        d.at(Stage::Open);
        let (turn, _) = d.ask();
        d.tell(Some(turn), Said::Go);
        d.ends();
        assert!(d.ending() && !d.ask().1 && d.hear(turn, SHORT).is_none());
        d.tell(None, Said::Back);
        assert_eq!(d.hear(turn, SHORT), Some(Said::Back), "also in the last moment");
    }

    /// Windows signs out while words are typed. A window that nobody sees gets the messages as Windows sends them, and the answer
    /// comes through that window's own messages, as the page's does.
    #[test]
    fn windows_waits_for_the_words_before_it_signs_out() {
        const SAVED: u32 = WM_APP;
        const FAILED: u32 = WM_APP + 1;
        unsafe extern "system" fn page(h: HWND, msg: u32, w: WPARAM, l: LPARAM, _: usize, _: usize) -> LRESULT {
            let turn = DOOR.now().turn;
            match msg {
                SAVED => window_closing(turn, true),
                FAILED => window_closing(turn, false),
                _ => return unsafe { DefSubclassProc(h, msg, w, l) },
            }
            LRESULT(0)
        }
        unsafe {
            let h = CreateWindowExW(Default::default(), w!("STATIC"), w!(""), WS_POPUP, 0, 0, 1, 1, None, None, None, None).unwrap();
            assert!(listen(h).as_bool() && SetWindowSubclass(h, Some(page), 1, 0).as_bool());
            let asks = |answer: Option<u32>| {
                let at = h.0 as usize;
                if let Some(m) = answer { std::thread::spawn(move || { std::thread::sleep(Duration::from_millis(100)); let _ = PostMessageW(Some(HWND(at as _)), m, WPARAM(0), LPARAM(0)); }); }
                let t = Instant::now();
                (SendMessageW(h, WM_QUERYENDSESSION, None, None).0 != 0, t.elapsed())
            };
            let (goes, took) = asks(Some(SAVED));
            assert!(goes && took >= Duration::from_millis(90) && took < LIMIT, "it waited for the save: {took:?}");
            assert!(!asks(Some(FAILED)).0, "the words are in no file");
            SendMessageW(h, WM_ENDSESSION, Some(WPARAM(0)), None);
            assert!(asks(Some(SAVED)).0, "asked again, they are");
            let (goes, took) = asks(None);
            assert!(goes && took >= LIMIT && took < LIMIT * 2, "a page that says nothing holds no computer up: {took:?}");
            let _ = DestroyWindow(h);
        }
    }

    #[test]
    fn quit_finds_no_window_of_another_program() {
        let title = format!("Life OS quit {}", std::process::id());
        let wide: Vec<u16> = title.encode_utf16().chain([0]).collect();
        unsafe {
            let h = CreateWindowExW(Default::default(), w!("STATIC"), windows::core::PCWSTR(wide.as_ptr()), WS_POPUP, 0, 0, 1, 1, None, None, None, None).unwrap();
            assert!(windows_of(&title).is_empty(), "its own one is none of them");
            let _ = DestroyWindow(h);
        }
    }
}
