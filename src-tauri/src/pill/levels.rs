//! Volume and brightness on the pill in place of the bar Windows shows: a switch for each, and Windows' bar goes away
//! right after a change that the pill shows. Nothing here sets a level. Windows shows its bar again by itself.
//! While Start, Search or the message panel is open it is the other way round: they would cover the pill, so Windows' bar shows.

use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering::Relaxed};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::*;
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::UI::Shell::{QUNS_NOT_PRESENT, SHQueryUserNotificationState};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::System::Threading::{GetThreadDescription, OpenThread, THREAD_QUERY_LIMITED_INFORMATION};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, PCWSTR, s, w};

/// Windows' bar is hidden this long after a change. Its other bars, such as airplane mode, stay.
const AWAY_MS: u64 = 800;

static VOLUME: AtomicBool = AtomicBool::new(true);
static BRIGHTNESS: AtomicBool = AtomicBool::new(true);
static UNTIL: AtomicU64 = AtomicU64::new(0);
/// The same for a volume: the bar is not one of brightness then.
static LOUD: AtomicU64 = AtomicU64::new(0);
/// The brightness that Windows told last. `NONE` before the first.
pub static LIGHT: AtomicU8 = AtomicU8::new(NONE);
pub const NONE: u8 = u8::MAX;

/// The keys in `pill_says` that are no kind of note.
pub const NAMES: [&str; 2] = ["volume", "brightness"];

/// The pill shows the volume now, and Windows does not. The other way round when this is false.
pub fn volume() -> bool { VOLUME.load(Relaxed) && !hidden() }
pub fn brightness() -> bool { BRIGHTNESS.load(Relaxed) && !hidden() }

/// Something lies over the pill, and no copy of it may lie over that (over.rs).
fn hidden() -> bool { under() && !(super::over::reaches() && layer(unsafe { GetForegroundWindow() }).is_some_and(|l| l < TASKS)) }

/// Windows keeps some of its windows in layers above all others. The message panel is in 4, Start and Search in 6, Task View
/// in 16, the lock screen in 17. A normal program is in 1.
const OVER: u32 = 4;
/// From here on Windows' own bar shows, as before.
const TASKS: u32 = 16;

fn layer(h: HWND) -> Option<u32> {
    type Layer = unsafe extern "system" fn(HWND, *mut u32) -> BOOL;
    // Windows has it in no document. Without it the pill shows always, as before.
    static LAYER: std::sync::LazyLock<Option<Layer>> = std::sync::LazyLock::new(|| unsafe {
        GetProcAddress(GetModuleHandleW(w!("user32.dll")).ok()?, s!("GetWindowBand")).map(|f| std::mem::transmute::<unsafe extern "system" fn() -> isize, Layer>(f))
    });
    let (of, mut layer) = ((*LAYER)?, 0);
    unsafe { of(h, &mut layer) }.as_bool().then_some(layer)
}

/// One of them is in front, and the pill would lie under it. Windows' own bar is in 18, above them all.
/// A test must not hang on what is open on the screen, so it is false there.
pub fn under() -> bool { !cfg!(test) && !super::over::OVER.load(Relaxed) && covers(unsafe { GetForegroundWindow() }) }

/// While the PC is locked Windows names no window in front. For a moment it does so too when one window gives way to another: a key in that
/// moment went to Windows, and no pill came.
fn covers(front: HWND) -> bool { if front.is_invalid() { locked() } else { layer(front).is_some_and(|l| l >= OVER) } }

fn locked() -> bool { unsafe { SHQueryUserNotificationState() }.is_ok_and(|s| s == QUNS_NOT_PRESENT) }

/// Windows changes the brightness by itself when the charger goes in or out and when the battery saver starts: no key was pressed, so the pill
/// says nothing.
#[derive(Default)]
struct Power { was: Option<(u8, u8)>, until: Option<Instant> }
/// The screen glides to its new brightness in this time.
const GLIDES: Duration = Duration::from_secs(4);

impl Power {
    /// `now`: on the charger or not, and the battery saver. True while a change of brightness is Windows' own.
    fn own(&mut self, now: (u8, u8), at: Instant) -> bool {
        if self.was.replace(now).is_some_and(|w| w != now) { self.until = Some(at + GLIDES); }
        self.until.is_some_and(|t| at < t)
    }
}

/// Asked at the start, when the power changes, and at each change of the brightness.
pub fn power() -> bool {
    static POWER: Mutex<Power> = Mutex::new(Power { was: None, until: None });
    let mut s = SYSTEM_POWER_STATUS::default();
    if unsafe { GetSystemPowerStatus(&mut s) }.is_err() { return false; }
    POWER.lock().unwrap_or_else(|e| e.into_inner()).own((s.ACLineStatus, s.SystemStatusFlag), Instant::now())
}

/// Reads the two switches. The volume keys ask on every press, so they are kept here and not read from the file then.
pub fn look() {
    let says = crate::settings::read().get("pill_says").cloned().unwrap_or_default();
    for (name, on) in NAMES.iter().zip([&VOLUME, &BRIGHTNESS]) { on.store(says.get(name).and_then(serde_json::Value::as_bool).unwrap_or(true), Relaxed); }
    super::send(super::PillEvent::Settings);
}

/// The pill shows a level: Windows' bar goes, whether it came just before or comes in a moment.
// shortcut: at 0 or 100% brightness, airplane mode and a headset key at full volume show the brightness in place of their own bar; needs a way to read what is in the bar.
pub fn shown(volume: bool) {
    let until = super::unix_ms() + AWAY_MS;
    if volume { LOUD.store(until, Relaxed); }
    UNTIL.store(until, Relaxed);
    for h in windows_of(CLASS) { unsafe { if IsWindowVisible(h).as_bool() && is_bar(h) { let _ = ShowWindowAsync(h, SW_HIDE); } } }
}

/// All windows of a class, one after the other. Not with `EnumWindows`: that leaves out the bar, as it stands in layer 18.
fn windows_of(class: PCWSTR) -> impl Iterator<Item = HWND> {
    let next = move |after| unsafe { FindWindowExW(None, after, class, None) }.ok();
    // The end is there for a list that changes on the way.
    std::iter::successors(next(None), move |h| next(Some(*h))).take(64)
}

unsafe extern "system" fn on_show(_: HWINEVENTHOOK, _: u32, h: HWND, object: i32, _: i32, _: u32, _: u32) {
    if object != OBJID_WINDOW.0 || !is_bar(h) || hidden() { return; }
    let (now, light) = (super::unix_ms(), LIGHT.load(Relaxed));
    let key = light != NONE && VOLUME.load(Relaxed) && BRIGHTNESS.load(Relaxed) && now >= LOUD.load(Relaxed);
    if now >= UNTIL.load(Relaxed) && !(key && matches!(light, 0 | 100)) { return; }
    let _ = unsafe { ShowWindowAsync(h, SW_HIDE) };
    // No program hears the brightness keys, so the bar tells of one: at the wall, where the level stays, and while the level still glides.
    if key { super::send(super::PillEvent::Brightness { percent: light }); }
}

/// Windows 11 draws its bar in an Explorer window of this class.
const CLASS: PCWSTR = w!("XamlExplorerHostIslandWindow");

/// Task View has the class too, but not the thread's name. Newer builds put more words after the name.
fn is_bar(h: HWND) -> bool {
    unsafe {
        let mut class = [0u16; 64];
        let n = GetClassNameW(h, &mut class).max(0) as usize;
        if class[..n] != *CLASS.as_wide() { return false; }
        let Ok(thread) = OpenThread(THREAD_QUERY_LIMITED_INFORMATION, false, GetWindowThreadProcessId(h, None)) else { return false };
        let name = GetThreadDescription(thread);
        let _ = CloseHandle(thread);
        let Ok(name) = name else { return false };
        let is = name.to_string().is_ok_and(|n| n.starts_with("HardwareConfirmator"));
        LocalFree(Some(HLOCAL(name.0.cast())));
        is
    }
}

/// Waits for Windows' bar on a thread of its own. Called once by the background process.
pub fn start() {
    look();
    power();
    super::over::begin(std::process::id());
    let _ = std::thread::Builder::new().name("levels".into()).spawn(watch);
}

fn watch() {
    super::quick();
    unsafe {
        // Every process: Explorer's id changes when it starts again.
        if SetWinEventHook(EVENT_OBJECT_SHOW, EVENT_OBJECT_SHOW, None, Some(on_show), 0, 0, WINEVENT_OUTOFCONTEXT).is_invalid() { return eprintln!("levels: no hook"); }
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() { DispatchMessageW(&msg); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    unsafe extern "system" fn plain(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT { unsafe { DefWindowProcW(h, m, w, l) } }

    /// A stand-in for Windows' bar: one point big, far off the screen, on a thread with this name.
    fn stand_in(name: &'static str, showing: bool) -> bool {
        std::thread::Builder::new().name(name.into()).spawn(move || unsafe {
            let inst = GetModuleHandleW(None).unwrap();
            // A class of this program: it is another one than Explorer's with the same name.
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(plain), hInstance: inst.into(), lpszClassName: CLASS, ..Default::default() });
            let h = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED | WS_EX_TRANSPARENT, CLASS, w!(""), WS_POPUP, -32000, -32000, 1, 1, None, None, Some(inst.into()), None).unwrap();
            let pump = |ms| { let (t, mut msg) = (Instant::now(), MSG::default()); while t.elapsed() < Duration::from_millis(ms) { while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() { DispatchMessageW(&msg); } std::thread::sleep(Duration::from_millis(5)); } };
            if showing { let _ = ShowWindow(h, SW_SHOWNA); shown(true); } else { shown(true); let _ = ShowWindow(h, SW_SHOWNA); }
            pump(300);
            let there = IsWindowVisible(h).as_bool();
            let _ = DestroyWindow(h);
            there
        }).unwrap().join().unwrap()
    }

    #[test]
    fn windows_own_bar_goes_away_and_task_view_stays() {
        std::thread::spawn(watch);
        std::thread::sleep(Duration::from_millis(100));
        for name in ["HardwareConfirmator", "HardwareConfirmator UI Thread"] {
            assert!(!stand_in(name, true), "{name} came just before the change");
            assert!(!stand_in(name, false), "{name} came just after the change");
        }
        assert!(stand_in("MultitaskingView", true) && stand_in("MultitaskingView", false), "another window of the same class stays");
    }

    unsafe extern "system" fn keep(h: HWND, to: LPARAM) -> BOOL { let list = unsafe { &mut *(to.0 as *mut Vec<HWND>) }; list.push(h); TRUE }

    /// The stand-in above is in layer 1, where `EnumWindows` finds it too, so it cannot show that the real bar is found. Start and
    /// Search are always there, hidden, in layer 6: they stand for the bar in 18.
    #[test]
    fn windows_in_the_high_layers_are_found() {
        if unsafe { FindWindowW(w!("Shell_TrayWnd"), None) }.is_err() { return; } // no Windows desktop, as in Wine
        let high: Vec<HWND> = windows_of(w!("Windows.UI.Core.CoreWindow")).filter(|h| layer(*h).is_some_and(|l| l >= OVER)).collect();
        let mut listed = Vec::<HWND>::new();
        unsafe { EnumWindows(Some(keep), LPARAM(&raw mut listed as isize)) }.unwrap();
        assert!(!high.is_empty() && !listed.is_empty() && high.iter().all(|h| !listed.contains(h)), "{high:?}: `EnumWindows` leaves them out");
        assert!(high.iter().all(|h| covers(*h)) && !covers(unsafe { FindWindowW(w!("Progman"), None) }.unwrap()), "Start covers the pill, the desktop does not");
    }

    #[test]
    fn a_charger_that_goes_in_shows_no_brightness_and_a_key_later_does() {
        let (mut p, t) = (Power::default(), Instant::now());
        let at = |s| t + Duration::from_secs(s);
        assert!(!p.own((0, 0), t), "the first look");
        assert!(!p.own((0, 0), at(1)), "a key");
        assert!(p.own((1, 0), at(2)) && p.own((1, 0), at(4)), "the charger, and the glide after it");
        assert!(!p.own((1, 0), at(7)), "a key again");
        assert!(p.own((1, 1), at(8)), "the battery saver");
    }
}
