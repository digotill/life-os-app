//! You leave the PC: Win+L, another user, sleep or a dark screen. Then what is behind the PIN locks (private.rs, `shut`), and the page
//! hears `left`: no idle screen opens. Windows tells it to a window only, so the window of the app listens. Made small and closed
//! are in lib.rs, the idle screen in src/lib/idle/away.svelte.ts.
//! Below: can anybody see the window (`window_seen`), and the memory the web view gives back while nobody needs its page (`spare`).

use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::OnceLock;
use tauri::{Emitter, Manager};
use windows::core::BOOL;
use windows::Win32::Foundation::{COLORREF, HANDLE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DWMWINDOWATTRIBUTE};
use windows::Win32::System::Power::{RegisterPowerSettingNotification, RegisterSuspendResumeNotification, POWERBROADCAST_SETTING};
use windows::Win32::System::RemoteDesktop::{WTSRegisterSessionNotification, NOTIFY_FOR_THIS_SESSION};
use windows::Win32::System::SystemServices::GUID_CONSOLE_DISPLAY_STATE;
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::*;

static APP: OnceLock<tauri::AppHandle> = OnceLock::new();

/// On the thread of the window.
pub fn watch(w: &tauri::WebviewWindow) {
    let _ = APP.set(w.app_handle().clone());
    let Ok(h) = w.hwnd() else { return };
    let _ = listen(h);
    let me = w.clone();
    std::thread::spawn(move || behind(me));
    unsafe {
        let _ = WTSRegisterSessionNotification(h, NOTIFY_FOR_THIS_SESSION);
        // A laptop that sleeps with the network on (modern standby) may send no message of a sleep: its dark screen says it.
        let _ = RegisterSuspendResumeNotification(HANDLE(h.0), DEVICE_NOTIFY_WINDOW_HANDLE);
        let _ = RegisterPowerSettingNotification(HANDLE(h.0), &GUID_CONSOLE_DISPLAY_STATE, DEVICE_NOTIFY_WINDOW_HANDLE);
    }
}
fn listen(h: HWND) -> BOOL { unsafe { SetWindowSubclass(h, Some(hears), 0x4C4F, 0) } }

unsafe extern "system" fn hears(h: HWND, msg: u32, w: WPARAM, l: LPARAM, _: usize, _: usize) -> LRESULT {
    let sleeps = match (msg, w.0 as u32) {
        (WM_WTSSESSION_CHANGE, WTS_SESSION_LOCK | WTS_CONSOLE_DISCONNECT | WTS_REMOTE_DISCONNECT) => Some(false),
        (WM_POWERBROADCAST, PBT_APMSUSPEND) => Some(true),
        // SAFETY: with this message Windows gives such a setting, or nothing.
        (WM_POWERBROADCAST, PBT_POWERSETTINGCHANGE) => unsafe { (l.0 as *const POWERBROADCAST_SETTING).as_ref() }.filter(|s| s.PowerSetting == GUID_CONSOLE_DISPLAY_STATE && s.Data[0] == 0).map(|_| true),
        _ => None,
    };
    if let Some(sleeps) = sleeps { crate::private::shut(APP.get().cloned(), sleeps); }
    // A sleep ends without a message to count on, so only the lock and the screen are kept: both say when they are over.
    let was = LOCKED.load(Relaxed) || DARK.load(Relaxed);
    match (msg, w.0 as u32) {
        (WM_WTSSESSION_CHANGE, WTS_SESSION_LOCK) => LOCKED.store(true, Relaxed),
        (WM_WTSSESSION_CHANGE, WTS_SESSION_UNLOCK) => LOCKED.store(false, Relaxed),
        // SAFETY: as above.
        (WM_POWERBROADCAST, PBT_POWERSETTINGCHANGE) => if let Some(s) = unsafe { (l.0 as *const POWERBROADCAST_SETTING).as_ref() } && s.PowerSetting == GUID_CONSOLE_DISPLAY_STATE { DARK.store(s.Data[0] == 0, Relaxed) },
        _ => {}
    }
    let left = LOCKED.load(Relaxed) || DARK.load(Relaxed);
    if sleeps.is_some() || was != left {
        // On a thread: Windows waits for the caller, and the page is told through the window's own thread.
        if let Some(a) = APP.get().cloned() { std::thread::spawn(move || a.emit("left", sleeps.is_some() || left)); }
    }
    unsafe { DefSubclassProc(h, msg, w, l) }
}
static LOCKED: AtomicBool = AtomicBool::new(false);
static DARK: AtomicBool = AtomicBool::new(false);

// ---- Can anybody see the window ----

/// The idle screen asks it once a second while it draws. No, when the window is made small, lies on another desktop, behind other windows, or the
/// screen is dark or locked. The web view does not know any of that by itself.
#[tauri::command(async)]
pub fn window_seen(window: tauri::WebviewWindow) -> bool { shows(&window) }
/// The same for the background: what only feeds the page rests while this is false.
pub fn shows(w: &tauri::WebviewWindow) -> bool { !LOCKED.load(Relaxed) && !DARK.load(Relaxed) && w.hwnd().is_ok_and(seen) }

fn seen(h: HWND) -> bool {
    if !stands(h) { return false; }
    let Some(me) = place(h) else { return true };
    let (mut open, mut next) = (vec![me], unsafe { GetWindow(h, GW_HWNDPREV) });
    while let Ok(w) = next {
        if stands(w) && solid(w) && let Some(r) = place(w) { open = open.into_iter().flat_map(|o| without(o, r)).collect(); }
        if open.is_empty() { return false; }
        next = unsafe { GetWindow(w, GW_HWNDPREV) };
    }
    true
}
/// It is on this desktop, and not made small.
fn stands(h: HWND) -> bool {
    let up = unsafe { IsWindowVisible(h).as_bool() && !IsIconic(h).as_bool() };
    up && ask::<u32>(h, DWMWA_CLOAKED).unwrap_or(0) == 0
}
/// Nothing shows through it. A layer over all, such as the counter of a graphics card, is see-through and no cover: when in doubt the scene goes on.
fn solid(h: HWND) -> bool {
    let style = WINDOW_EX_STYLE(unsafe { GetWindowLongW(h, GWL_EXSTYLE) } as u32);
    let has = |s| style.contains(s);
    if has(WS_EX_TRANSPARENT) || has(WS_EX_TOPMOST | WS_EX_NOREDIRECTIONBITMAP) { return false; }
    let (mut alpha, mut how) = (0, LAYERED_WINDOW_ATTRIBUTES_FLAGS(0));
    !has(WS_EX_LAYERED) || unsafe { GetLayeredWindowAttributes(h, Some(&mut COLORREF(0)), Some(&mut alpha), Some(&mut how)) }.is_ok() && how == LWA_ALPHA && alpha == 255
}
/// What you see of it, without the unseen edges of Windows.
fn place(h: HWND) -> Option<RECT> { ask(h, DWMWA_EXTENDED_FRAME_BOUNDS).or_else(|| { let mut r = RECT::default(); unsafe { GetWindowRect(h, &mut r) }.ok().map(|_| r) }) }
fn ask<T: Default>(h: HWND, what: DWMWINDOWATTRIBUTE) -> Option<T> { let mut v = T::default(); unsafe { DwmGetWindowAttribute(h, what, (&raw mut v).cast(), size_of::<T>() as u32) }.ok().map(|_| v) }
/// What is left of `a` beside `b`: four pieces at most.
fn without(a: RECT, b: RECT) -> Vec<RECT> {
    let (top, bottom) = (a.top.max(b.top), a.bottom.min(b.bottom));
    [RECT { bottom: a.bottom.min(b.top), ..a }, RECT { top: a.top.max(b.bottom), ..a }, RECT { top, bottom, right: a.right.min(b.left), ..a }, RECT { top, bottom, left: a.left.max(b.right), ..a }]
        .into_iter().filter(|r| r.right > r.left && r.bottom > r.top).collect()
}

// ---- Memory ----

/// Made small, or under an idle scene: nobody needs the page now.
pub static SMALL: AtomicBool = AtomicBool::new(false);
static RESTS: AtomicBool = AtomicBool::new(false);
/// Nobody has seen the window for some minutes: it lies behind a game, a film or another program, which can use the memory.
static BEHIND: AtomicBool = AtomicBool::new(false);
static LOW: AtomicBool = AtomicBool::new(false);
/// The web view gives back what it can make again, above all pictures and tiles on the graphics chip, until none of the three holds any more.
/// No SetIsVisible for a window made small: it froze the page size after a restore.
pub fn spare(w: &tauri::WebviewWindow, why: &AtomicBool, on: bool) {
    why.store(on, Relaxed);
    let low = [&SMALL, &RESTS, &BEHIND].iter().any(|b| b.load(Relaxed));
    if LOW.swap(low, Relaxed) == low { return; }
    let _ = w.with_webview(move |p| unsafe {
        use webview2_com::Microsoft::Web::WebView2::Win32::*;
        use windows::core::Interface;
        if let Ok(v) = p.controller().CoreWebView2().and_then(|v| v.cast::<ICoreWebView2_19>()) {
            let _ = v.SetMemoryUsageTargetLevel(COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL(low as i32));
        }
    });
}
/// An idle scene covers the page, or it lets it through again. Not `async`: the two calls come in the order they were made.
#[tauri::command]
pub fn window_rest(window: tauri::WebviewWindow, on: bool) { spare(&window, &RESTS, on); }

/// How often it looks: seldom while he uses it, and each second once the memory is given back, so it is there again at once.
const LOOK: u64 = 30;
const LONG: u64 = 300; // seconds nobody saw it
/// How long nobody has seen it, after one more look.
fn unseen(so_far: u64, seen: bool) -> u64 { if seen { 0 } else if so_far >= LONG { LONG } else { so_far + LOOK } }
fn behind(w: tauri::WebviewWindow) {
    let mut long = 0;
    loop {
        std::thread::sleep(std::time::Duration::from_secs(if long >= LONG { 1 } else { LOOK }));
        long = unseen(long, shows(&w));
        if (long >= LONG) != BEHIND.load(Relaxed) { spare(&w, &BEHIND, long >= LONG); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::core::w;

    #[test]
    fn five_minutes_behind_others_give_the_memory_back() {
        let after = |looks: usize| (0..looks).fold(0, |s, _| unseen(s, false));
        assert!(after(9) < LONG && after(10) == LONG && after(500) == LONG);
        assert_eq!(unseen(LONG, true), 0);
        assert_eq!(unseen(after(9), true), 0);
    }

    const fn at(left: i32, top: i32, right: i32, bottom: i32) -> RECT { RECT { left, top, right, bottom } }

    #[test]
    fn what_is_left_of_a_window_beside_others() {
        let me = at(0, 0, 100, 100);
        assert_eq!(without(me, me), []);
        assert_eq!(without(me, at(-10, -10, 200, 200)), []);
        assert_eq!(without(me, at(100, 0, 200, 100)), [me]);
        assert_eq!(without(me, at(40, 40, 60, 60)).len(), 4);
        // Two halves cover it, two halves with a slit do not.
        let left = |a: RECT, b: RECT| without(me, a).into_iter().flat_map(|o| without(o, b)).count();
        assert_eq!(left(at(0, 0, 50, 100), at(50, 0, 100, 100)), 0);
        assert_eq!(left(at(0, 0, 50, 100), at(51, 0, 100, 100)), 1);
        assert_eq!(left(at(0, 0, 100, 50), at(-5, 50, 105, 100)), 0);
    }

    #[test]
    fn a_window_behind_others_or_made_small_is_not_seen() {
        unsafe {
            // Topmost, or Windows puts them behind the window he works in.
            let make = |x, wide, style: WINDOW_EX_STYLE| { let h = CreateWindowExW(style | WS_EX_TOPMOST, w!("STATIC"), w!(""), WS_POPUP | WS_VISIBLE, x, 20, wide, 200, None, None, None, None).unwrap(); let _ = SetWindowPos(h, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); h };
            let me = make(20, 300, Default::default());
            assert!(seen(me));
            let half = make(20, 160, Default::default());
            assert!(seen(me), "half of it is free");
            let glass = make(0, 400, WS_EX_TRANSPARENT);
            assert!(seen(me), "a layer that lets presses through is no cover");
            let other = make(170, 170, Default::default());
            assert!(!seen(me), "two windows lie over all of it");
            assert!(seen(other));
            let _ = ShowWindow(other, SW_HIDE);
            assert!(seen(me), "one of them is gone");
            let _ = ShowWindow(me, SW_MINIMIZE);
            assert!(!seen(me), "made small");
            for h in [me, half, glass, other] { let _ = DestroyWindow(h); }
        }
    }
}

/// A window that nobody sees gets each message as Windows sends it. `gone` says whether all locked, and opens it again.
#[cfg(test)]
pub(crate) fn each_way_out(mut gone: impl FnMut() -> bool) {
    use windows::core::w;
    let dark = |state: u8| POWERBROADCAST_SETTING { PowerSetting: GUID_CONSOLE_DISPLAY_STATE, DataLength: 4, Data: [state] };
    let (off, on) = (dark(0), dark(1));
    let at = |s: &POWERBROADCAST_SETTING| LPARAM(s as *const _ as isize);
    unsafe {
        let h = CreateWindowExW(Default::default(), w!("STATIC"), w!(""), WS_POPUP, 0, 0, 1, 1, None, None, None, None).unwrap();
        assert!(listen(h).as_bool());
        gone();
        let mut left = vec![];
        for (msg, w, l, locks) in [
            (WM_WTSSESSION_CHANGE, WTS_SESSION_LOCK, LPARAM(0), true), (WM_WTSSESSION_CHANGE, WTS_SESSION_UNLOCK, LPARAM(0), false), (WM_WTSSESSION_CHANGE, WTS_CONSOLE_DISCONNECT, LPARAM(0), true),
            (WM_POWERBROADCAST, PBT_APMSUSPEND, LPARAM(0), true), (WM_POWERBROADCAST, PBT_APMRESUMEAUTOMATIC, LPARAM(0), false),
            (WM_POWERBROADCAST, PBT_POWERSETTINGCHANGE, at(&off), true), (WM_POWERBROADCAST, PBT_POWERSETTINGCHANGE, at(&on), false), (WM_POWERBROADCAST, PBT_POWERSETTINGCHANGE, LPARAM(0), false),
            (WM_SETTINGCHANGE, 0, LPARAM(0), false),
        ] {
            SendMessageW(h, msg, Some(WPARAM(w as usize)), Some(l));
            assert_eq!(gone(), locks, "message {msg} with {w}");
            left.push(LOCKED.load(Relaxed) || DARK.load(Relaxed));
        }
        // Locked until unlocked, dark until lit.
        assert_eq!(left, [true, false, false, false, false, true, false, false, false]);
        let _ = DestroyWindow(h);
    }
}
