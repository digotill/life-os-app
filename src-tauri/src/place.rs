//! Where the window stands: its smallest size, what restore goes back to, and its place for the next start.
//!
//! The smallest size is answered here, when Windows asks for it (WM_GETMINMAXINFO), and no longer set through Tauri: tao takes the
//! window out of maximised and gives it the size it had there each time the smallest size changes. So a new text size left a window
//! as large as the screen and pushed aside. Asked this way, it has no effect on a window that is maximised or snapped.
//!
//! A maximised window reaches the edge of the screen, also beside a taskbar that hides itself. tao leaves one row of pixels free there, so
//! that the taskbar comes up again. No page lies in that row, and Windows painted it white or grey. Here the page gets the row, and
//! the window tells the taskbar in Windows' own way (NonRudeHWND) that it is no full screen.
//!
//! The sums are pure and work on what you see of the window, without the unseen edges Windows keeps around it.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use windows::core::{s, w, BOOL};
use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::UI::HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::*;

/// The smallest window at normal text, in points: no text is cut, and the phone's layout never shows.
const MIN: (f64, f64) = (1130.0, 680.0);
/// What Windows may make of it by itself, such as a half or a third of the screen: there the page has its narrow layouts.
const SNAPPED: (f64, f64) = (400.0, 360.0);
/// From this part of the work area on, a window counts as large as the screen: going back to it would change nothing.
const NEARLY: f64 = 0.92;
const PART: f64 = 0.8;

/// Pixels of the screen.
#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
struct Rect { x: i32, y: i32, w: i32, h: i32 }
/// The room for windows on one screen, without the taskbar, and how much Windows enlarges there.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Screen { work: Rect, scale: f64 }
/// `window.json`.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
struct Kept { at: Rect, scale: f64, max: bool }

/// The smallest size on this screen. Larger text asks for more, and where the screen has less the smallest size gives way.
fn least(text: f64, s: &Screen) -> (i32, i32) {
    let k = text.max(1.0) * s.scale;
    (((MIN.0 * k).round() as i32).min(s.work.w), ((MIN.1 * k).round() as i32).min(s.work.h))
}

/// `r` with nothing over the edge of the work area: first a size that fits, then the nearest place.
fn inside(r: Rect, s: &Screen, least: (i32, i32)) -> Rect {
    let (w, h) = (r.w.clamp(least.0, s.work.w), r.h.clamp(least.1, s.work.h));
    Rect { x: r.x.clamp(s.work.x, s.work.x + s.work.w - w), y: r.y.clamp(s.work.y, s.work.y + s.work.h - h), w, h }
}

/// The page of a maximised window: the row that tao kept free for a hidden taskbar is the page's too.
fn to_the_edge(page: Rect, work: Rect) -> Rect {
    let near = |a: i32, b: i32| (a - b).abs() <= 1;
    let same = near(page.x, work.x) && near(page.y, work.y) && near(page.x + page.w, work.x + work.w) && near(page.y + page.h, work.y + work.h);
    if same { work } else { page }
}

/// 80% of the work area, in the middle.
fn middle(s: &Screen, least: (i32, i32)) -> Rect {
    let part = |n: i32| (n as f64 * PART).round() as i32;
    let (w, h) = (part(s.work.w).max(least.0), part(s.work.h).max(least.1));
    Rect { x: s.work.x + (s.work.w - w) / 2, y: s.work.y + (s.work.h - h) / 2, w, h }
}

/// Where restore goes: the window's own size and place, or the middle when it has none or one as large as the screen.
fn own(last: Option<Rect>, s: &Screen, least: (i32, i32)) -> Rect {
    match last {
        Some(r) if (r.w as f64) < s.work.w as f64 * NEARLY || (r.h as f64) < s.work.h as f64 * NEARLY => inside(r, s, least),
        _ => middle(s, least),
    }
}

fn shared(a: Rect, b: Rect) -> i64 {
    let side = |a: i32, an: i32, b: i32, bn: i32| ((a + an).min(b + bn) - a.max(b)).max(0) as i64;
    side(a.x, a.w, b.x, b.w) * side(a.y, a.h, b.y, b.h)
}

/// The start: the kept size and place on the screen it stood on, or in the middle of the first screen when that one is gone.
fn opening(kept: Option<Kept>, screens: &[Screen], text: f64) -> Option<Rect> {
    let first = screens.first()?;
    let Some(k) = kept else { return Some(middle(first, least(text, first))) };
    let on = screens.iter().max_by_key(|s| shared(k.at, s.work)).filter(|s| shared(k.at, s.work) > 0);
    let s = on.unwrap_or(first);
    let grow = |n: i32| if k.scale > 0.0 { (n as f64 * s.scale / k.scale).round() as i32 } else { n };
    let mut r = Rect { w: grow(k.at.w), h: grow(k.at.h), ..k.at };
    if on.is_none() { (r.x, r.y) = (s.work.x + (s.work.w - r.w) / 2, s.work.y + (s.work.h - r.h) / 2); }
    Some(own(Some(r), s, least(text, s)))
}

// ---- Windows ----

static TEXT: AtomicU64 = AtomicU64::new(0); // the text size, as the bits of an f64
/// He drags an edge: only then the smallest size holds.
static EDGE: AtomicBool = AtomicBool::new(false);
/// The screens or the smallest size changed: the window is looked at once it stands by itself again.
static LOOK: AtomicBool = AtomicBool::new(false);
/// It was maximised when it was closed. The place it goes back to waits until it shows.
static LARGE: Mutex<Option<Rect>> = Mutex::new(None);
static KEPT: Mutex<Option<Kept>> = Mutex::new(None);

const NOW: u32 = WM_APP + 0x4C;
const SOON: usize = 0x4C4F;

fn text() -> f64 { f64::from_bits(TEXT.load(Relaxed)).max(1.0) }
fn of(r: RECT) -> Rect { Rect { x: r.left, y: r.top, w: r.right - r.left, h: r.bottom - r.top } }

/// A test window keeps nothing and opens at one size, unless a test of this file's work asks for it.
fn file() -> Option<PathBuf> {
    let test = crate::apps::PRETEND.load(Relaxed);
    if test && std::env::var_os("LIFEOS_PLACE_TEST").is_none() { return None; }
    Some(PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join("LifeOSDesktop").join(if test { "window-test.json" } else { "window.json" }))
}

fn info(m: HMONITOR) -> Option<(Rect, Rect)> {
    let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    unsafe { GetMonitorInfoW(m, &mut i) }.as_bool().then(|| (of(i.rcWork), of(i.rcMonitor)))
}
fn dpi(m: HMONITOR) -> f64 {
    use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
    let (mut x, mut y) = (96, 96);
    let _ = unsafe { GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut x, &mut y) };
    x.max(96) as f64 / 96.0
}
/// All screens, the main one first.
fn screens() -> Vec<Screen> {
    unsafe extern "system" fn each(m: HMONITOR, _: HDC, _: *mut RECT, list: LPARAM) -> BOOL {
        unsafe { (*(list.0 as *mut Vec<HMONITOR>)).push(m) };
        true.into()
    }
    let mut all: Vec<HMONITOR> = vec![];
    let _ = unsafe { EnumDisplayMonitors(None, None, Some(each), LPARAM(&mut all as *mut _ as isize)) };
    let mut out: Vec<(bool, Screen)> = all.into_iter().filter_map(|m| info(m).map(|(work, whole)| (whole.x != 0 || whole.y != 0, Screen { work, scale: dpi(m) }))).collect();
    out.sort_by_key(|(second, _)| *second);
    out.into_iter().map(|(_, s)| s).collect()
}
fn screen(h: HWND) -> Option<Screen> {
    let work = info(unsafe { MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST) })?.0;
    Some(Screen { work, scale: unsafe { GetDpiForWindow(h) }.max(96) as f64 / 96.0 })
}

/// The unseen edge left, right and below, where the mouse takes hold of the window.
fn edge(scale: f64) -> i32 {
    let at = (scale * 96.0).round() as u32;
    unsafe { GetSystemMetricsForDpi(SM_CXSIZEFRAME, at) + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, at) }
}
fn seen(r: Rect, e: i32) -> Rect { Rect { x: r.x + e, y: r.y, w: r.w - 2 * e, h: r.h - e } }
fn whole(r: Rect, e: i32) -> Rect { Rect { x: r.x - e, y: r.y, w: r.w + 2 * e, h: r.h + e } }

/// Snapped to a half or a corner. Windows 10 before 2019 does not say it.
fn snapped(h: HWND) -> bool {
    let ask = unsafe { GetModuleHandleW(w!("user32.dll")).ok().and_then(|m| GetProcAddress(m, s!("IsWindowArranged"))) };
    // SAFETY: BOOL IsWindowArranged(HWND), as Windows documents it.
    ask.is_some_and(|f| unsafe { std::mem::transmute::<unsafe extern "system" fn() -> isize, unsafe extern "system" fn(HWND) -> BOOL>(f)(h) }.as_bool())
}
/// A video or a photo over the whole screen: tao takes the frame away and puts it back later.
fn filled(h: HWND) -> bool { (unsafe { GetWindowLongW(h, GWL_STYLE) } as u32) & WS_THICKFRAME.0 == 0 }

/// Windows takes a window whose page covers the screen for full screen and keeps the taskbar under it, unless the window says no.
fn tell_taskbar(h: HWND) {
    let _ = unsafe { if filled(h) { RemovePropW(h, w!("NonRudeHWND")).map(drop) } else { SetPropW(h, w!("NonRudeHWND"), Some(HANDLE(1 as _))) } };
}

/// The window's own place, also while it is maximised, snapped or made small.
fn normal(h: HWND) -> Option<(WINDOWPLACEMENT, Rect)> {
    let mut p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
    unsafe { GetWindowPlacement(h, &mut p) }.ok()?;
    let (dx, dy) = shift(&p.rcNormalPosition);
    let r = of(p.rcNormalPosition);
    Some((p, Rect { x: r.x + dx, y: r.y + dy, ..r }))
}
/// Windows counts that place from the work area, not from the screen.
fn shift(r: &RECT) -> (i32, i32) {
    info(unsafe { MonitorFromRect(r, MONITOR_DEFAULTTONEAREST) }).map_or((0, 0), |(work, all)| (work.x - all.x, work.y - all.y))
}
/// Only for a maximised window: it stays so, and restore goes to `to`.
fn go_back_to(h: HWND, to: Rect) {
    let Some((mut p, _)) = normal(h) else { return };
    let r = RECT { left: to.x, top: to.y, right: to.x + to.w, bottom: to.y + to.h };
    let (dx, dy) = shift(&r);
    p.rcNormalPosition = RECT { left: r.left - dx, top: r.top - dy, right: r.right - dx, bottom: r.bottom - dy };
    p.showCmd = SW_SHOWMAXIMIZED.0 as u32;
    let _ = unsafe { SetWindowPlacement(h, &p) };
}
fn put(h: HWND, r: Rect) { let _ = unsafe { SetWindowPos(h, None, r.x, r.y, r.w, r.h, SWP_NOZORDER | SWP_NOACTIVATE) }; }

/// Looks at the window once Windows is done with it: what restore goes to is put right, and the place is kept for the next start.
fn settle(h: HWND) { settle_as(h, unsafe { GetForegroundWindow() } == h); }
fn settle_as(h: HWND, front: bool) {
    unsafe { if IsIconic(h).as_bool() || !IsWindowVisible(h).as_bool() || filled(h) { return; } }
    let (Some(s), Some((_, at))) = (screen(h), normal(h)) else { return };
    let (e, low) = (edge(s.scale), least(text(), &s));
    let max = unsafe { IsZoomed(h) }.as_bool();
    let mut now = seen(at, e);
    if max {
        let to = own(Some(now), &s, low);
        // Windows brings a window forward with this, so one behind another app waits until he comes back to it.
        if to != now && front { go_back_to(h, whole(to, e)); }
        now = to;
    } else if !snapped(h) && LOOK.swap(false, Relaxed) {
        let to = inside(now, &s, low);
        if to != now { put(h, whole(to, e)); }
        now = to;
    }
    keep(Kept { at: now, scale: s.scale, max });
}

fn keep(k: Kept) {
    let mut old = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    if *old == Some(k) { return; }
    *old = Some(k);
    let Some(f) = file() else { return };
    if let Some(d) = f.parent() { let _ = std::fs::create_dir_all(d); }
    if let Ok(s) = serde_json::to_string(&k) { let _ = std::fs::write(f, s); }
}

unsafe extern "system" fn hears(h: HWND, msg: u32, w: WPARAM, l: LPARAM, _: usize, _: usize) -> LRESULT {
    // SAFETY: the messages carry what Windows documents for them.
    unsafe {
        match msg {
            WM_GETMINMAXINFO => {
                let r = DefSubclassProc(h, msg, w, l);
                if let (Some(i), Some(s)) = ((l.0 as *mut MINMAXINFO).as_mut(), screen(h)) {
                    let e = edge(s.scale);
                    let (w, h) = if EDGE.load(Relaxed) {
                        // A half of the screen that he makes wider starts from what it is.
                        let mut now = RECT::default();
                        let _ = GetWindowRect(h, &mut now);
                        let (low, now) = (least(text(), &s), seen(of(now), e));
                        (low.0.min(now.w), low.1.min(now.h))
                    } else {
                        ((SNAPPED.0 * s.scale) as i32, (SNAPPED.1 * s.scale) as i32)
                    };
                    i.ptMinTrackSize = POINT { x: w + 2 * e, y: h + e };
                }
                return r;
            }
            WM_NCCALCSIZE => {
                let r = DefSubclassProc(h, msg, w, l);
                tell_taskbar(h);
                // With 0 it is one RECT, else it starts with one: the page's.
                if IsZoomed(h).as_bool() && !filled(h) && let Some(page) = (l.0 as *mut RECT).as_mut() && let Some((work, _)) = info(MonitorFromRect(page, MONITOR_DEFAULTTONEAREST)) {
                    let to = to_the_edge(of(*page), work);
                    *page = RECT { left: to.x, top: to.y, right: to.x + to.w, bottom: to.y + to.h };
                }
                return r;
            }
            // Windows stays in here until the edge is let go.
            WM_SYSCOMMAND if w.0 as u32 & 0xFFF0 == SC_SIZE => {
                EDGE.store(true, Relaxed);
                let r = DefSubclassProc(h, msg, w, l);
                EDGE.store(false, Relaxed);
                return r;
            }
            NOW => { settle(h); return LRESULT(0); }
            WM_TIMER if w.0 == SOON => { let _ = KillTimer(Some(h), SOON); settle(h); return LRESULT(0); }
            _ => {}
        }
        let r = DefSubclassProc(h, msg, w, l);
        match msg {
            // At once: the next press may be restore.
            WM_SIZE if w.0 as u32 == SIZE_MAXIMIZED => { let _ = PostMessageW(Some(h), NOW, WPARAM(0), LPARAM(0)); }
            WM_DISPLAYCHANGE | WM_DPICHANGED => { LOOK.store(true, Relaxed); SetTimer(Some(h), SOON, 500, None); }
            // The taskbar became larger, or went to another side.
            WM_SETTINGCHANGE if w.0 as u32 == SPI_SETWORKAREA.0 => { LOOK.store(true, Relaxed); SetTimer(Some(h), SOON, 500, None); }
            WM_SIZE | WM_MOVE | WM_EXITSIZEMOVE | WM_ACTIVATE => { SetTimer(Some(h), SOON, 500, None); }
            _ => {}
        }
        r
    }
}
fn listen(h: HWND) {
    let _ = unsafe { SetWindowSubclass(h, Some(hears), 0x4C50, 0) };
    tell_taskbar(h);
}

/// On the thread of the window, before it shows.
pub fn start(w: &tauri::WebviewWindow) {
    let Ok(h) = w.hwnd() else { return };
    listen(h);
    let Some(f) = file() else { return };
    let kept = std::fs::read(f).ok().and_then(|b| serde_json::from_slice::<Kept>(&b).ok());
    let all = screens();
    let Some(at) = opening(kept, &all, 1.0) else { return };
    let mut to = at;
    if kept.is_some_and(|k| k.max) && let Some(s) = all.iter().max_by_key(|s| shared(at, s.work)) {
        // It has the size of the maximised window before it shows, so the page is drawn once.
        *LARGE.lock().unwrap_or_else(|e| e.into_inner()) = Some(at);
        to = s.work;
    }
    // Twice: on another screen Windows first tells the new scale, and that changes the size.
    for _ in 0..2 { if let Some(s) = all.iter().max_by_key(|s| shared(to, s.work)) { put(h, whole(to, edge(s.scale))); } }
}

/// The page has painted: the window shows, as large as it was left.
#[tauri::command]
pub fn window_show(window: tauri::WebviewWindow) {
    let back = LARGE.lock().unwrap_or_else(|e| e.into_inner()).take();
    if let (Some(at), Ok(h)) = (back, window.hwnd()) { open_large(h, at); }
    let _ = window.show();
}
fn open_large(h: HWND, at: Rect) {
    let _ = unsafe { ShowWindow(h, SW_SHOWMAXIMIZED) };
    go_back_to(h, whole(at, screen(h).map_or(0, |s| edge(s.scale))));
}

/// Settings > Text size: larger text needs a larger window. A window that stands by itself grows, one that is maximised or
/// snapped stays as it is.
#[tauri::command]
pub fn window_text(window: tauri::WebviewWindow, size: f64) {
    if let Ok(h) = window.hwnd() { resize_text(h, size); }
}
fn resize_text(h: HWND, size: f64) {
    TEXT.store(size.to_bits(), Relaxed);
    LOOK.store(true, Relaxed);
    if unsafe { IsWindowVisible(h) }.as_bool() { settle(h); return; }
    // Before it shows: one of its own size may be too small for the text that was picked.
    if LARGE.lock().unwrap_or_else(|e| e.into_inner()).is_some() { return; }
    let mut r = RECT::default();
    let _ = unsafe { GetWindowRect(h, &mut r) };
    if let Some(s) = screen(h) {
        let (e, now) = (edge(s.scale), of(r));
        let to = whole(inside(seen(now, e), &s, least(size, &s)), e);
        if to != now { put(h, to); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 2880 x 1800 at 175%, a taskbar of 84 pixels below.
    const LAPTOP: Screen = Screen { work: Rect { x: 0, y: 0, w: 2880, h: 1716 }, scale: 1.75 };
    const DESK: Screen = Screen { work: Rect { x: 2880, y: 40, w: 1920, h: 1040 }, scale: 1.0 };
    const SMALL: Screen = Screen { work: Rect { x: 0, y: 0, w: 1366, h: 728 }, scale: 1.25 };

    fn fits(r: Rect, s: &Screen) {
        assert!(r.x >= s.work.x && r.y >= s.work.y && r.x + r.w <= s.work.x + s.work.w && r.y + r.h <= s.work.y + s.work.h, "{r:?} goes over the edge of {s:?}");
    }

    #[test]
    fn the_smallest_size_gives_way_to_the_screen() {
        assert_eq!(least(1.0, &LAPTOP), (1978, 1190));
        assert_eq!(least(0.9, &LAPTOP), (1978, 1190), "small text keeps the plain size");
        assert_eq!(least(1.25, &LAPTOP), (2472, 1488));
        assert_eq!(least(1.0, &SMALL), (1366, 728), "the screen has less than the page asks for");
    }

    #[test]
    fn restore_never_goes_over_the_edge() {
        for s in [LAPTOP, DESK, SMALL] {
            for scale in [1.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0] {
                for text in [0.9, 1.0, 1.1, 1.25] {
                    let s = Screen { scale, ..s };
                    let low = least(text, &s);
                    for last in [None, Some(s.work), Some(Rect { x: 300, y: 200, ..s.work }), Some(Rect { x: -900, y: -40, w: 700, h: 500 }), Some(Rect { x: 9000, y: 9000, w: 2000, h: 1200 })] {
                        fits(own(last, &s, low), &s);
                    }
                }
            }
        }
    }

    #[test]
    fn a_maximised_page_takes_the_row_beside_a_hidden_taskbar() {
        for work in [LAPTOP.work, DESK.work, Rect { x: 0, y: 0, w: 2880, h: 1800 }] {
            let Rect { x, y, w, h } = work;
            for page in [work, Rect { h: h - 1, ..work }, Rect { y: y + 1, h: h - 1, ..work }, Rect { x: x + 1, w: w - 1, ..work }, Rect { w: w - 1, ..work }] {
                assert_eq!(to_the_edge(page, work), work);
            }
            for page in [Rect { x: x - 12, y: y - 12, w: w + 24, h: h + 24 }, Rect { h: h - 2, ..work }, Rect { w: w / 2, ..work }] {
                assert_eq!(to_the_edge(page, work), page, "a page that tao did not make so stays as it is");
            }
        }
    }

    #[test]
    fn a_window_as_large_as_the_screen_goes_back_to_the_middle() {
        let low = least(1.0, &LAPTOP);
        let middle = Rect { x: 288, y: 171, w: 2304, h: 1373 };
        assert_eq!(own(None, &LAPTOP, low), middle);
        assert_eq!(own(Some(Rect { x: 200, y: 100, w: 2880, h: 1716 }), &LAPTOP, low), middle, "as large as the screen and pushed aside");
        assert_eq!(own(Some(Rect { x: 0, y: 0, w: 2700, h: 1600 }), &LAPTOP, low), middle, "nearly as large");
        let tall = Rect { x: 100, y: 0, w: 2000, h: 1716 };
        assert_eq!(own(Some(tall), &LAPTOP, low), tall, "as high as the screen but not as wide is a size of its own");
        let mine = Rect { x: 400, y: 200, w: 2100, h: 1300 };
        assert_eq!(own(Some(mine), &LAPTOP, low), mine);
        assert_eq!(own(Some(Rect { x: 1400, ..mine }), &LAPTOP, low), Rect { x: 780, ..mine }, "one that hung over the edge comes in");
    }

    #[test]
    fn it_opens_where_it_was_left_when_that_screen_is_there() {
        let at = Rect { x: 3000, y: 100, w: 1400, h: 800 };
        let kept = Some(Kept { at, scale: 1.0, max: false });
        assert_eq!(opening(kept, &[LAPTOP, DESK], 1.0), Some(at));
        let alone = opening(kept, &[LAPTOP], 1.0).unwrap();
        fits(alone, &LAPTOP);
        assert_eq!((alone.w, alone.h), (2450, 1400), "the same size to the eye on the screen that is left");
        assert_eq!((alone.x, alone.y), (215, 158), "in the middle of it");
        assert_eq!(opening(None, &[LAPTOP], 1.0), Some(own(None, &LAPTOP, least(1.0, &LAPTOP))), "the first start");
        fits(opening(Some(Kept { at, scale: 0.0, max: false }), &[DESK], 1.25).unwrap(), &DESK);
        assert_eq!(opening(kept, &[], 1.0), None, "no screen at all: Windows decides");
    }

    /// A real window, as Windows moves it: maximise, new text size, restore, start. It reads no messages: in Wine the X server has the
    /// last word on a window then, and undoes the maximise. Layered with no picture given: Windows never draws it.
    #[test]
    fn a_maximised_window_stays_and_restores_inside() {
        unsafe {
            let h = CreateWindowExW(WS_EX_LAYERED | WS_EX_NOACTIVATE, w!("STATIC"), w!(""), WS_OVERLAPPEDWINDOW | WS_VISIBLE, 30, 20, 500, 380, None, None, None, None).unwrap();
            listen(h);
            let rect = || { let mut r = RECT::default(); GetWindowRect(h, &mut r).unwrap(); of(r) };
            let s = screen(h).unwrap();
            let e = edge(s.scale);

            let _ = ShowWindow(h, SW_MAXIMIZE);
            settle(h);
            assert!(IsZoomed(h).as_bool(), "a new place to go back to took it out of maximised");
            let full = rect();
            for size in [1.25, 0.9, 1.1, 1.0] {
                resize_text(h, size);
                assert!(IsZoomed(h).as_bool(), "text size {size} took it out of maximised");
                assert_eq!(rect(), full, "text size {size} changed a maximised window");
            }

            // The size of the screen and pushed aside, as the old way left it.
            go_back_to(h, Rect { x: s.work.x + 120, y: s.work.y + 90, ..whole(s.work, e) });
            settle_as(h, true); // a test may not take the focus from another program
            let _ = ShowWindow(h, SW_RESTORE);
            assert!(!IsZoomed(h).as_bool());
            fits(seen(rect(), e), &s);

            // Closed while maximised: the next start is maximised, and restore finds the same place.
            let _ = ShowWindow(h, SW_HIDE);
            let mine = inside(Rect { x: s.work.x + 10, y: s.work.y + 10, w: s.work.w * 7 / 10, h: s.work.h * 7 / 10 }, &s, (0, 0));
            put(h, whole(s.work, e));
            open_large(h, mine);
            assert!(IsZoomed(h).as_bool());
            let _ = ShowWindow(h, SW_RESTORE);
            assert_eq!(seen(rect(), e), mine);

            // A half of the screen that Windows makes itself may be small, an edge pulled by hand may not.
            let mut i = MINMAXINFO::default();
            let mut ask = || { SendMessageW(h, WM_GETMINMAXINFO, None, Some(LPARAM(&mut i as *mut _ as isize))); i.ptMinTrackSize.x - 2 * e };
            assert_eq!(ask(), (SNAPPED.0 * s.scale) as i32);
            EDGE.store(true, Relaxed);
            put(h, whole(s.work, e));
            assert_eq!(ask(), least(1.0, &s).0);
            EDGE.store(false, Relaxed);

            // A video or a photo over the whole screen is a full screen for the taskbar, all else is not.
            let told = || !GetPropW(h, w!("NonRudeHWND")).is_invalid();
            assert!(told());
            let frame = |style: i32| { SetWindowLongW(h, GWL_STYLE, style); SetWindowPos(h, None, 0, 0, 0, 0, SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE).unwrap(); };
            let style = GetWindowLongW(h, GWL_STYLE);
            frame(style & !(WS_OVERLAPPEDWINDOW.0 as i32));
            assert!(!told(), "the taskbar would lie over a video");
            frame(style);
            assert!(told(), "the taskbar would not come up again");
            let _ = DestroyWindow(h);
        }
    }
}
