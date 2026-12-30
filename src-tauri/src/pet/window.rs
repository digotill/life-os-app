//! The pet on the screen: one small see-through window that lets every click through, and one thread that draws into it.
//! Nothing slow happens on that thread. Windows puts a copy that is not see-through over a window that stops answering (a black box). With the helper of pill/over.rs that window shows the picture, over Start too, and the one here stays hidden. Turned off it only waits for a message, and the arrow of Windows is back.

use super::{body::{COATS, COLLARS, Coat, Looks, build}, draw::{Canvas, LEFT, UP}, picture::scene, follow::{Follow, Mood, Mouse, Perch}, life::{Act, Likes, MOVES, PACES}, perch::{self, Pill, Shows}, pointer, prints::Prints, second::Second, senses::{Ear, Keys, MUSIC}, toys, wear::{BUILDS, DAILY, DYES, EYES, FURS, Own, PATTERNS, WEARS}};
use crate::pill::over;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::time::Instant;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, CreateWaitableTimerExW, GetCurrentThread, INFINITE, SetThreadPriority, SetWaitableTimer, THREAD_PRIORITY_ABOVE_NORMAL, WaitForSingleObject};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook};
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Input::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

const CLASS: PCWSTR = w!("LifeOSDesktop.Pet");
/// Pixels in a unit at 100%, for the normal size: about 46 from the feet to the ears.
const UNIT: f32 = 0.73;

/// Messages from the window of Life OS and from its other parts.
const SHOW: u32 = WM_APP + 1;
const ACT: u32 = WM_APP + 2;
const REST: u32 = WM_APP + 3;
/// Set by messages, read by the loop.
static WHEEL: AtomicU32 = AtomicU32::new(0);
static LEFT_HIT: AtomicBool = AtomicBool::new(false);
static RIGHT_HIT: AtomicBool = AtomicBool::new(false);
/// How many words of the mouse there have been.
static MICE: AtomicU32 = AtomicU32::new(0);
static WANT: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];
static ASKED: AtomicU32 = AtomicU32::new(0);
static RESTS: AtomicU32 = AtomicU32::new(0);
/// Another window came to the front: above it again, now.
static RAISE: AtomicBool = AtomicBool::new(false);
/// Its window, for the other threads of this process.
static MINE: AtomicIsize = AtomicIsize::new(0);
static STALE: AtomicBool = AtomicBool::new(false);
static QUIT: AtomicBool = AtomicBool::new(false);
static ENDED: AtomicBool = AtomicBool::new(false);

/// How it should be: on, how it looks, how big in percent, the arrow of Windows in place of its own pointer, and what it does. As two numbers, so that a message can carry it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Want { pub on: bool, pub looks: Looks, /// Another animal every day.
    pub daily: bool, pub size: u32, /// How solid it is: a place in SOLID.
    pub solid: usize, pub arrow: bool, /// Games and films do not send it away.
    pub stays: bool, pub likes: Likes }
pub const SOLID: [u32; 4] = [100, 90, 78, 40];
impl Default for Want { fn default() -> Self { Want { on: false, looks: Looks::default(), daily: false, size: 132, solid: 0, arrow: false, stays: false, likes: Likes::default() } } }
impl Want {
    /// How it looks today: another animal and other clothes each day, where he likes that.
    pub fn dressed(&self) -> Looks {
        let l = self.looks;
        Looks { who: if self.daily { super::today() } else { l.who }, wear: if l.wear == DAILY { super::worn_today() } else { l.wear }, ..l }
    }
    /// The first number: on, arrow, pace, collar, which one, size, and the moves that are off. The second: toys, clothes and their colour, solid, daily, if it stays in games, and the one he made.
    fn pack(self) -> [u64; 2] {
        let l = self.looks;
        [self.on as u64 | (self.arrow as u64) << 1 | (self.likes.pace as u64 & 3) << 2 | (l.collar as u64 & 15) << 4 | (l.who as u64 & 0xff) << 8 | (self.size as u64 & 0xffff) << 16 | (self.likes.off as u64) << 32,
            self.likes.toys as u64 & 0xff | (l.wear as u64 & 31) << 8 | (l.dye as u64 & 15) << 13 | (self.solid as u64 & 3) << 19 | (self.daily as u64) << 21 | (self.stays as u64) << 22 | (l.own.build as u64) << 24 | (l.own.pattern as u64) << 32 | (l.own.main as u64) << 40 | (l.own.more as u64) << 48 | (l.own.eye as u64) << 56]
    }
    fn unpack([a, b]: [u64; 2]) -> Want {
        let at = |n: u64, from: u32, bits: u64, all: usize| ((n >> from & bits) as usize).min(all - 1);
        let own = Own { build: at(b, 24, 0xff, BUILDS.len()) as u8, pattern: at(b, 32, 0xff, PATTERNS.len()) as u8, main: at(b, 40, 0xff, FURS.len()) as u8, more: at(b, 48, 0xff, FURS.len()) as u8, eye: at(b, 56, 0xff, EYES.len()) as u8 };
        let looks = Looks { who: at(a, 8, 0xff, COATS.len() + 1), collar: at(a, 4, 15, COLLARS.len()), wear: at(b, 8, 31, WEARS.len()) as u8, dye: at(b, 13, 15, DYES.len()) as u8, own };
        Want { on: a & 1 == 1, arrow: a & 2 != 0, looks, daily: b >> 21 & 1 == 1, stays: b >> 22 & 1 == 1, solid: at(b, 19, 3, SOLID.len()), size: ((a >> 16) as u32 & 0xffff).clamp(40, 400),
            likes: Likes { pace: at(a, 2, 3, PACES.len()), off: (a >> 32) as u32 & ((1 << MOVES.len()) - 1), toys: b as u32 & ((1 << toys::NAMES.len()) - 1) } }
    }
}

/// The window, in whichever process of Life OS it lives.
fn there() -> Option<HWND> { unsafe { FindWindowW(CLASS, None) }.ok().filter(|h| !h.is_invalid()) }
fn tell(msg: u32, [n, m]: [u64; 2]) -> bool { there().is_some_and(|h| unsafe { PostMessageW(Some(h), msg, WPARAM(n as usize), LPARAM(m as isize)) }.is_ok()) }
pub fn want(w: Want) -> bool { tell(SHOW, w.pack()) }
pub fn ask(act: Act) -> bool { tell(ACT, [1 + act as u64, 0]) }
/// 1: away for a game, a film or a slow scene. 2: on battery, so fewer pictures. 4: the battery is nearly empty. 8: away for a scene, so the pointer stays.
/// Only for the pet of this very process. False: it is not there yet.
pub fn rest(bits: u32) -> bool { let h = MINE.load(Relaxed); h != 0 && unsafe { PostMessageW(Some(HWND(h as _)), REST, WPARAM(bits as usize), LPARAM(0)) }.is_ok() }

/// The pill has news: wakes it when it sleeps. Never waits.
pub fn nudge() { let h = MINE.load(Relaxed); if h != 0 { let _ = unsafe { PostMessageW(Some(HWND(h as _)), WM_NULL, WPARAM(0), LPARAM(0)) }; } }

// ---- The pointer ----

/// There while the pointers of Windows are changed, so a Life OS that was cut off puts them back at its next start.
fn mark() -> PathBuf { PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join(r"LifeOSDesktop\pet-pointer") }

/// `made`: the pictures of last time and their size, as Windows takes ours away with every touch of the screen.
fn pointers(dpi: u32, made: &mut (i32, Vec<Vec<u8>>)) {
    if !mark().exists() { let _ = std::fs::write(mark(), ""); }
    let n = unsafe { GetSystemMetricsForDpi(SM_CXCURSOR, dpi) }.clamp(32, 256);
    if made.0 != n { *made = (n, pointer::ALL.iter().map(|(_, shape)| pointer::picture(*shape, n as usize)).collect()); }
    let solid = vec![0xffu8; (n as usize).div_ceil(16) * 2 * n as usize];
    for ((id, _), px) in pointer::ALL.into_iter().zip(&made.1) {
        unsafe {
            let info = ICONINFO { fIcon: false.into(), xHotspot: n as u32 / 2, yHotspot: n as u32 / 2, hbmMask: CreateBitmap(n, n, 1, 1, Some(solid.as_ptr() as _)), hbmColor: CreateBitmap(n, n, 1, 32, Some(px.as_ptr() as _)) };
            // Windows takes the picture over, and lets it go when it is replaced.
            if let Ok(c) = CreateIconIndirect(&info) && SetSystemCursor(HCURSOR(c.0), SYSTEM_CURSOR_ID(id)).is_err() { let _ = DestroyIcon(c); }
            let _ = DeleteObject(info.hbmMask.into());
            let _ = DeleteObject(info.hbmColor.into());
        }
    }
}

/// Something has put pointers of Windows back, one or all, and not everything that does it tells: a finger, a theme, a game, another program.
/// Ours all point with their middle and have one size, so each is asked for itself: the arrow alone can be Windows' own again.
fn replaced(n: i32) -> Vec<u32> { pointer::ALL.iter().map(|(id, _)| *id).filter(|id| theirs(*id, n)).collect() }

/// Sets all again when one is gone, and writes down when, which ones and beside which program, so that whoever takes them can be found:
/// `pointer.log` in the folder of Life OS on this laptop.
fn keep(dpi: u32, made: &mut (i32, Vec<Vec<u8>>), finger: bool) -> bool {
    let gone = replaced(made.0);
    if gone.is_empty() { return false; }
    pointers(dpi, made);
    std::thread::spawn(move || crate::crash::note_to("pointer.log", &taken(&gone, finger, &crate::pc::files::front_exe())));
    true
}
fn taken(gone: &[u32], finger: bool, exe: &str) -> String {
    let ids: Vec<String> = gone.iter().map(u32::to_string).collect();
    format!("{} of {} pointers gone ({}){}, in front: {}", gone.len(), pointer::ALL.len(), ids.join(" "), if finger { ", after a touch" } else { "" }, exe.rsplit(['\\', '/']).next().filter(|n| !n.is_empty()).unwrap_or("not known"))
}
fn theirs(id: u32, n: i32) -> bool {
    let mut i = ICONINFO::default();
    unsafe {
        let Ok(c) = LoadCursorW(None, PCWSTR(id as usize as *const u16)) else { return false };
        if GetIconInfo(HICON(c.0), &mut i).is_err() { return false; }
        let mut b = BITMAP::default();
        let got = GetObjectW(i.hbmMask.into(), size_of::<BITMAP>() as i32, Some(&raw mut b as _));
        let _ = DeleteObject(i.hbmMask.into());
        let flat = i.hbmColor.is_invalid();
        if !flat { let _ = DeleteObject(i.hbmColor.into()); }
        got != 0 && (flat || b.bmWidth != n || i.xHotspot != n as u32 / 2 || i.yHotspot != n as u32 / 2)
    }
}

/// When to look whether our pointers are still there: twice a second. Something that takes them away again and again gets longer and longer
/// peace, up to two seconds, so that the pointer does not flicker between two programs.
/// After a finger or a pen Windows shows its own at the first move of the mouse, and tells nobody. Then it looks with each picture for a second.
struct Guard { looked: Instant, mended: Instant, pause: u64, finger: bool, fresh: Option<Instant> }
impl Guard {
    fn new() -> Guard { let now = Instant::now(); Guard { looked: now, mended: now, pause: 500, finger: false, fresh: None } }
    /// `finger`: Windows shows no pointer, as he touches the screen.
    fn sees(&mut self, finger: bool, now: Instant) {
        if self.finger && !finger { self.fresh = Some(now); }
        self.finger = finger;
        self.fresh = self.fresh.filter(|f| (now - *f).as_secs() < 1);
    }
    fn due(&mut self, now: Instant) -> bool {
        if self.fresh.is_some() { return true; }
        if (now - self.looked).as_millis() < self.pause as u128 { return false; }
        if (now - self.mended).as_secs() > 10 { self.pause = 500; }
        self.looked = now;
        true
    }
    fn again(&mut self, now: Instant) { if self.fresh.is_none() { (self.mended, self.pause) = (now, (self.pause * 2).min(2_000)); } }
}

/// His own pointers again, as Windows has them in its settings.
pub fn give_back() {
    if !mark().exists() { return; }
    if unsafe { SystemParametersInfoW(SPI_SETCURSORS, 0, None, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)) }.is_ok() { let _ = std::fs::remove_file(mark()); }
}

// ---- The window ----

unsafe extern "system" fn heard(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        SHOW => { WANT[0].store(wp.0 as u64, Relaxed); WANT[1].store(lp.0 as u64, Relaxed); }
        ACT => ASKED.store(wp.0 as u32, Relaxed),
        REST => RESTS.store(wp.0 as u32, Relaxed),
        WM_INPUT => {
            let mut raw = RAWINPUT::default();
            let mut size = size_of::<RAWINPUT>() as u32;
            let got = unsafe { GetRawInputData(HRAWINPUT(lp.0 as _), RID_INPUT, Some(&raw mut raw as _), &mut size, size_of::<RAWINPUTHEADER>() as u32) };
            if got != u32::MAX && raw.header.dwType == RIM_TYPEMOUSE.0 {
                MICE.fetch_add(1, Relaxed);
                let (flags, data) = unsafe { (raw.data.mouse.Anonymous.Anonymous.usButtonFlags as u32, raw.data.mouse.Anonymous.Anonymous.usButtonData as i16) };
                if flags & RI_MOUSE_WHEEL != 0 { WHEEL.fetch_add(data as i32 as u32, Relaxed); }
                // Buttons changed over in Windows are changed over here too.
                let swapped = unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0;
                if flags & RI_MOUSE_LEFT_BUTTON_DOWN != 0 { if swapped { &RIGHT_HIT } else { &LEFT_HIT }.store(true, Relaxed); }
                if flags & RI_MOUSE_RIGHT_BUTTON_DOWN != 0 { if swapped { &LEFT_HIT } else { &RIGHT_HIT }.store(true, Relaxed); }
            }
            return unsafe { DefWindowProcW(h, msg, wp, lp) };
        }
        // Windows set its own pointers again: another screen, another theme, back from the lock screen.
        WM_DISPLAYCHANGE | WM_SETTINGCHANGE | WM_THEMECHANGED => { STALE.store(true, Relaxed); RAISE.store(true, Relaxed); }
        WM_POWERBROADCAST if wp.0 as u32 == PBT_APMRESUMEAUTOMATIC => { STALE.store(true, Relaxed); RAISE.store(true, Relaxed); return LRESULT(1); }
        WM_ENDSESSION if wp.0 != 0 => give_back(),
        WM_CLOSE => {}
        _ => return unsafe { DefWindowProcW(h, msg, wp, lp) },
    }
    LRESULT(0)
}

/// Another window is in front: Alt+Tab, a new program, the taskbar of an Explorer that started again.
unsafe extern "system" fn front(_: HWINEVENTHOOK, _: u32, _: HWND, _: i32, _: i32, _: u32, _: u32) { RAISE.store(true, Relaxed); super::look_now(); }

/// The mouse in all windows: only while it is on.
fn listen(h: HWND, on: bool) {
    let d = RAWINPUTDEVICE { usUsagePage: 1, usUsage: 2, dwFlags: if on { RIDEV_INPUTSINK } else { RIDEV_REMOVE }, hwndTarget: if on { h } else { HWND::default() } };
    let _ = unsafe { RegisterRawInputDevices(&[d], size_of::<RAWINPUTDEVICE>() as u32) };
}

unsafe extern "system" fn plain(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT { unsafe { DefWindowProcW(h, msg, wp, lp) } }

/// The memory that Windows shows, as big as the picture.
struct Sheet { dc: HDC, map: HBITMAP, old: HGDIOBJ, px: *mut u8, w: usize, h: usize }
impl Sheet {
    fn new(w: usize, h: usize) -> Option<Sheet> {
        unsafe {
            let dc = CreateCompatibleDC(None);
            let info = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w as i32, biHeight: -(h as i32), biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
            let mut px = std::ptr::null_mut();
            let Ok(map) = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut px, None, 0) else { let _ = DeleteDC(dc); return None };
            Some(Sheet { dc, map, old: SelectObject(dc, map.into()), px: px as *mut u8, w, h })
        }
    }
}
impl Drop for Sheet { fn drop(&mut self) { unsafe { SelectObject(self.dc, self.old); let _ = DeleteObject(self.map.into()); let _ = DeleteDC(self.dc); } } }

/// A small see-through window that lets every click through.
pub struct Pane { h: HWND, sheet: Option<Sheet>, /// It shows now.
    here: bool }
impl Pane {
    /// `hidden`: not in copies of the screen, as the pill.
    pub fn new(hidden: bool) -> Option<Pane> { if hidden { Self::of(w!("LifeOSDesktop.Pet2"), plain, true) } else { Self::of(CLASS, heard, false) } }
    /// One that only shows how fast it is. It has another name, or a message for the real one could come to it.
    fn trial() -> Option<Pane> { Self::of(w!("LifeOSDesktop.PetTrial"), plain, false) }
    fn of(class: PCWSTR, hears: unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT, hidden: bool) -> Option<Pane> {
        unsafe {
            let me = GetModuleHandleW(None).ok()?;
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(hears), hInstance: me.into(), lpszClassName: class, ..Default::default() });
            let h = CreateWindowExW(WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, class, w!("Life OS pet"), WS_POPUP, 0, 0, 1, 1, None, None, Some(me.into()), None).ok()?;
            if hidden { let _ = SetWindowDisplayAffinity(h, WDA_EXCLUDEFROMCAPTURE); }
            Some(Pane { h, sheet: None, here: false })
        }
    }
    /// `solid`: 0 is not there, 255 is whole.
    pub fn show(&mut self, c: &Canvas, at: POINT, solid: u8) {
        let (w, h) = (c.w, c.h);
        if self.sheet.as_ref().is_none_or(|s| (s.w, s.h) != (w, h)) { self.sheet = Sheet::new(w, h); }
        let Some(s) = &self.sheet else { return };
        // SAFETY: the sheet is as big as the picture, and only this thread uses it.
        unsafe {
            let _ = GdiFlush();
            std::ptr::copy_nonoverlapping(c.px.as_ptr(), s.px, w * h * 4);
            let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, SourceConstantAlpha: solid, AlphaFormat: AC_SRC_ALPHA as u8, ..Default::default() };
            let _ = UpdateLayeredWindow(self.h, None, Some(&at), Some(&SIZE { cx: w as i32, cy: h as i32 }), Some(s.dc), Some(&POINT::default()), COLORREF(0), Some(&blend), ULW_ALPHA);
            if !self.here { self.here = true; let _ = ShowWindow(self.h, SW_SHOWNOACTIVATE); }
        }
    }
    /// Gone for now.
    pub fn hide(&mut self) { if std::mem::take(&mut self.here) { unsafe { let _ = ShowWindow(self.h, SW_HIDE); } } self.sheet = None; }
    /// Above the others, and shown again should something have hidden it.
    fn raise(&self) {
        let show = if self.here { SWP_SHOWWINDOW } else { SET_WINDOW_POS_FLAGS(0) };
        let _ = unsafe { SetWindowPos(self.h, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_NOSENDCHANGING | show) };
    }
}
impl Drop for Pane { fn drop(&mut self) { let _ = unsafe { DestroyWindow(self.h) }; } }

struct Pet { /// Shows it, when the helper above Start does not.
    pane: Pane, canvas: Canvas, follow: Follow, dpi: u32, /// Where the window stands, and the last place of the mouse that Windows told.
    at: POINT, mouse: POINT, /// Seconds that it has been on no screen at all.
    lost: f32, /// The same picture, seen through.
    thin: Vec<u8>, /// Where the mouse was when the focus session began, and when that ends, in milliseconds since 1970.
    below: Option<(POINT, u64)> }

/// When a picture takes long, 60 in a second would come unevenly and keep the processor busy: then 40 even ones, a third of 120.
#[derive(Default)]
struct Heavy { mean: f32, on: bool }
impl Heavy {
    fn took(&mut self, seconds: f32) {
        self.mean += (seconds - self.mean) * 0.05;
        self.on = self.mean > if self.on { 0.008 } else { 0.010 };
    }
}

/// How long the pictures took, for `--pet-time`.
#[derive(Default, Clone, Debug)]
pub struct Times { pub pictures: u32, pub draw: f64, pub show: f64, pub worst: f64 }

impl Pet {
    fn new(trial: bool) -> Option<Pet> {
        unsafe {
            SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            DisableProcessWindowsGhosting();
        }
        Some(Pet { pane: if trial { Pane::trial()? } else { Pane::new(false)? }, canvas: Canvas::new(), follow: Follow::new(0.0, 0.0), dpi: 96, at: POINT::default(), mouse: POINT::default(), lost: 0.0, thin: vec![], below: None })
    }

    /// The mouse. Behind a question for the administrator and on the lock screen Windows does not tell: then it is where it was.
    /// Then: Windows is busy, and it shows no pointer because of a finger or a pen.
    fn mouse(&mut self) -> (POINT, bool, bool) {
        let mut c = CURSORINFO { cbSize: size_of::<CURSORINFO>() as u32, ..Default::default() };
        if unsafe { GetCursorInfo(&mut c) }.is_err() { return (self.mouse, false, false); }
        // Over the window of an administrator no word of the mouse comes through, but it does move.
        if self.mouse != c.ptScreenPos { MICE.fetch_add(1, Relaxed); }
        self.mouse = c.ptScreenPos;
        (self.mouse, [IDC_WAIT, IDC_APPSTARTING].iter().any(|id| unsafe { LoadCursorW(None, *id) }.is_ok_and(|b| b == c.hCursor)), c.flags == CURSOR_SUPPRESSED)
    }

    /// Its screen is gone, and it with it: then it is at the mouse at once. Two screens of different height have corners that belong to none, there it only passes.
    fn found(&mut self, dt: f32, scale: f32) {
        let feet = POINT { x: self.follow.x as i32, y: (self.follow.y - 20.0 * scale) as i32 };
        self.lost = if unsafe { MonitorFromPoint(feet, MONITOR_DEFAULTTONULL) }.is_invalid() { self.lost + dt } else { 0.0 };
        if self.lost > 0.4 { self.lost = 0.0; self.follow.come(self.mouse.x as f32, self.mouse.y as f32, scale); }
    }

    fn scale(&mut self, at: POINT, size: u32) -> f32 {
        // While a screen goes or comes Windows has no answer: then it stays as big as it was.
        let (mut x, mut y) = (0, 0);
        let _ = unsafe { GetDpiForMonitor(MonitorFromPoint(at, MONITOR_DEFAULTTONEAREST), MDT_EFFECTIVE_DPI, &mut x, &mut y) };
        if x == 0 { x = self.dpi; }
        self.dpi = x;
        UNIT * x as f32 / 96.0 * size as f32 / 100.0
    }

    /// False: it looks as before.
    fn picture(&mut self, coat: &Coat, scale: f32) -> bool {
        let l = &self.follow.life;
        self.canvas.draw(&scene(l, coat), scale, coat, &l.pose, l.look)
    }

    /// `new`: the picture is another one. The same picture in the same place needs nothing.
    fn show(&mut self, scale: f32, solid: u32, new: bool) {
        let at = POINT { x: (self.follow.x - LEFT * scale).round() as i32, y: (self.follow.y - UP * scale).round() as i32 };
        let above = over::runs();
        if !new && at == self.at && self.pane.here != above { return; }
        self.at = at;
        // The helper knows no half pictures, so a see-through one is made here.
        if solid < 100 && above { let k = solid * 256 / 100; self.thin.clear(); self.thin.extend(self.canvas.px.iter().map(|b| ((*b as u32 * k) >> 8) as u8)); }
        let px = if solid < 100 && above { &self.thin } else { &self.canvas.px };
        if over::cat(px, (self.canvas.w, self.canvas.h), at) { self.pane.hide(); } else { self.pane.show(&self.canvas, at, (solid * 255 / 100) as u8); }
    }
}

/// Where it plays while he dictates: on the upper edge of the pill. When the pill stands at the top of the screen, there is only room beside it.
fn perch(p: Pill, was: bool, scale: f32, top: i32) -> Option<Perch> {
    let mood = match p.shows { Shows::Talks => Mood::Talks, Shows::Waits => Mood::Waits, Shows::Done if was => Mood::Done, Shows::Volume | Shows::Light if was => Mood::Talks, _ => return None };
    let (mid, half) = (p.mid as f32, p.half as f32);
    Some(if p.top as f32 - 84.0 * scale < top as f32 { Perch { mid: mid + half + 34.0 * scale, half: 5.0 * scale, y: p.bottom as f32, voice: p.voice, mood } }
        else { Perch { mid, half: (half - 16.0 * scale).max(4.0), y: p.top as f32 - 3.5 * scale, voice: p.voice, mood } })
}
/// Where it is during a focus session: at the bottom of the screen where the mouse was when that began, over the taskbar. For some seconds after the end too, for its claps.
fn ground(below: &mut Option<(POINT, u64)>, likes: &Likes, at: POINT, now: u64) -> Option<(Mood, RECT)> {
    let left = perch::focus_left(now).filter(|_| likes.on("study") || likes.on("timer"));
    if left.is_some() { let end = perch::focus_end(); *below = Some((below.map_or(at, |b| b.0), end)); }
    let (from, end) = (*below)?;
    // Stopped before its time is no end to clap at.
    let mood = match left { Some(q) => Mood::Focus(q), None if (end.saturating_sub(300)..end + 3400).contains(&now) => Mood::Ended, None => { *below = None; return None; } };
    let mut m = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    unsafe { GetMonitorInfoW(MonitorFromPoint(from, MONITOR_DEFAULTTONEAREST), &mut m) }.as_bool().then_some((mood, m.rcWork))
}
fn screen(at: POINT) -> (f32, f32) {
    let mut m = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    if !unsafe { GetMonitorInfoW(MonitorFromPoint(at, MONITOR_DEFAULTTONEAREST), &mut m) }.as_bool() { return (f32::MIN, f32::MAX); }
    (m.rcMonitor.left as f32, m.rcMonitor.right as f32)
}
/// The upper edge of the screen that the pill is on.
fn ceiling(p: Pill) -> i32 {
    let mut m = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    let _ = unsafe { GetMonitorInfoW(MonitorFromPoint(POINT { x: p.mid, y: p.top }, MONITOR_DEFAULTTONEAREST), &mut m) };
    m.rcMonitor.top
}

/// The thread of the pet. `first`: how it was when Life OS closed. `trial`: stops after so many pictures, and never touches the pointer.
pub fn run(first: Want, trial: Option<u32>) -> Option<Times> {
    let mut pet = Pet::new(trial.is_some())?;
    let [a, b] = first.pack();
    WANT[0].store(a, Relaxed);
    WANT[1].store(b, Relaxed);
    let (mut second, mut prints, mut keys, mut ear) = (None, Prints::default(), Keys::default(), None);
    if trial.is_none() {
        // Fast for a moment and asleep again takes less than slow all the time. Always after the pill.
        crate::pill::quick();
        unsafe {
            let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL);
            SetWinEventHook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND, None, Some(front), 0, 0, WINEVENT_OUTOFCONTEXT);
        }
        MINE.store(pet.pane.h.0 as isize, Relaxed);
        second = Second::new();
    }
    let timer = unsafe { CreateWaitableTimerExW(None, None, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, 0x1F_0003) }.or_else(|_| unsafe { CreateWaitableTimerExW(None, None, 0, 0x1F_0003) }).ok()?;
    let mut times = Times::default();
    let mut heavy = Heavy::default();
    let (mut on, mut before, mut raised, mut msg) = (false, Instant::now(), Instant::now(), MSG::default());
    // The size our pointers were made for. 0: the ones of Windows are there.
    let (mut dpi, mut guard, mut made) = (0, Guard::new(), (0, vec![]));
    if trial.is_none() && (!first.on || first.arrow) { give_back(); } // Life OS was cut off while they were changed
    let mut buttons = (false, false);
    loop {
        unsafe { while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() { DispatchMessageW(&msg); } }
        let (mut w, rests) = (Want::unpack([WANT[0].load(Relaxed), WANT[1].load(Relaxed)]), RESTS.load(Relaxed));
        w.looks = w.dressed();
        let (coat, solid) = (w.looks.coat(), SOLID[w.solid]);
        (pet.follow.life.likes, pet.follow.life.kind, pet.follow.life.tired) = (w.likes, coat.kind, rests & 4 != 0 && w.likes.on("tired"));
        let shown = w.on && rests & 1 == 0 && !QUIT.load(Relaxed);
        if shown != on {
            on = shown;
            if trial.is_none() { listen(pet.pane.h, on); }
            if on {
                let (at, ..) = pet.mouse();
                let scale = pet.scale(at, w.size);
                pet.follow.come(at.x as f32, at.y as f32, scale);
                pet.picture(&coat, scale);
                pet.show(scale, solid, true);
                before = Instant::now();
            } else {
                pet.pane.hide();
                if let Some(s) = &mut second { s.hide(); }
                (pet.follow.perch, pet.below, ear) = (None, None, None);
                prints.hide();
                over::cat_gone();
                // Nothing of it stays in memory but the thread.
                pet.canvas = Canvas::new();
            }
        }
        // A scene takes the pet away and not the pointer.
        let ball = trial.is_none() && w.on && !w.arrow && (rests & 1 == 0 || rests & 8 != 0) && !QUIT.load(Relaxed);
        if !ball && dpi != 0 { dpi = 0; give_back(); }
        if QUIT.load(Relaxed) { ENDED.store(true, Relaxed); return Some(times); }
        if !on {
            // In a scene the pet is away and its pointer is not, so somebody still has to look after it.
            let now = Instant::now();
            if dpi != 0 && guard.due(now) && keep(dpi, &mut made, false) { guard.again(now); }
            unsafe { MsgWaitForMultipleObjects(None, false, if dpi != 0 { 500 } else { INFINITE }, QS_ALLINPUT); }
            continue;
        }

        let start = Instant::now();
        let dt = (start - before).as_secs_f32();
        before = start;
        let (at, busy, finger) = pet.mouse();
        let pill = if trial.is_none() { perch::pill() } else { Pill::default() };
        let up = w.likes.on("talk") && matches!(pill.shows, Shows::Talks | Shows::Waits | Shows::Done | Shows::Volume | Shows::Light);
        let scale = pet.scale(at, w.size);
        let pointer = pet.dpi;
        let by_pill = if pill.shows == Shows::Nothing { scale } else { pet.scale(POINT { x: pill.mid, y: pill.top }, w.size) };
        let was = pet.follow.perch.is_some_and(|p| !matches!(p.mood, Mood::Focus(_) | Mood::Ended));
        pet.follow.perch = if up { perch(pill, was, by_pill, ceiling(pill)) } else { None };
        let mut scale = if pet.follow.perch.is_some() { by_pill } else { scale };
        if trial.is_none() && let Some((mood, r)) = ground(&mut pet.below, &w.likes, at, crate::pill::unix_ms()) && pet.follow.perch.is_none() {
            scale = pet.scale(POINT { x: (r.left + r.right) / 2, y: r.bottom - 1 }, w.size);
            pet.follow.perch = Some(Perch { mid: (r.left + r.right) as f32 / 2.0, half: ((r.right - r.left) as f32 / 2.0 - 70.0 * scale).max(1.0), y: r.bottom as f32 - 2.0 * scale, voice: 0.0, mood });
        }
        pet.follow.screen = screen(at);
        // Made again only when they are not there: Windows tells of many changes that have nothing to do with them.
        guard.sees(finger, start);
        if ball && dpi != pointer { dpi = pointer; pointers(dpi, &mut made); }
        else if ball && (STALE.swap(false, Relaxed) || guard.due(start)) && keep(dpi, &mut made, guard.fresh.is_some()) { guard.again(start); }
        let down = |k: VIRTUAL_KEY| unsafe { GetAsyncKeyState(k.0 as i32) } < 0;
        let now = (down(VK_LBUTTON), down(VK_RBUTTON));
        let m = Mouse {
            x: at.x as f32, y: at.y as f32, left: now.0, right: now.1,
            left_hit: LEFT_HIT.swap(false, Relaxed) | (now.0 && !buttons.0), right_hit: RIGHT_HIT.swap(false, Relaxed) | (now.1 && !buttons.1),
            wheel: WHEEL.swap(0, Relaxed) as i32 as f32 / 120.0, busy,
            key: trial.is_none() && w.likes.does(Act::Knead) && keys.step(MICE.load(Relaxed)) && !finger, // a touch looks like a key
            music: (trial.is_none() && w.likes.does(Act::Dance) && MUSIC.load(Relaxed)).then(|| ear.get_or_insert_with(Ear::new).loud()),
        };
        if m.music.is_none() { ear = None; }
        if (m.left_hit || m.right_hit) && trial.is_none() && pet.follow.perch.is_none() && w.likes.on("print") { prints.put(m.x, m.y, scale); }
        buttons = now;
        if let Some(act) = ASKED.swap(0, Relaxed).checked_sub(1).and_then(|n| super::ASKS.iter().find(|a| a.1 as u32 == n)) { pet.follow.ask(act.1); }
        pet.follow.step(dt, &m, scale);
        pet.found(dt, scale);
        let new = pet.picture(&coat, scale);
        let drawn = start.elapsed();
        pet.show(scale, solid, new);
        let pulls = second.as_mut().is_some_and(|s| s.step(dt, pill, w.looks, &w.likes, by_pill)) | prints.step(dt);
        let all = start.elapsed();
        heavy.took(all.as_secs_f32());
        times.pictures += 1;
        times.draw += drawn.as_secs_f64(); times.show += (all - drawn).as_secs_f64(); times.worst = times.worst.max(all.as_secs_f64());
        if trial.is_some_and(|n| times.pictures >= n) { return Some(times); }
        // The taskbar lifts itself over the others when it is used.
        if RAISE.swap(false, Relaxed) || raised.elapsed().as_millis() > 200 { raised = start; pet.pane.raise(); }

        let Some(mut pictures) = pet.follow.pictures().or(pulls.then_some(60.0)) else {
            // Fast asleep: the next thing it hears is the mouse. A key sends no message, nor does the mouse over the window of an administrator.
            unsafe { MsgWaitForMultipleObjects(None, false, 700, QS_ALLINPUT); }
            continue;
        };
        if pulls { pictures = 60.0; }
        if rests & 2 != 0 { pictures = pictures.min(30.0); }
        let quick = pictures >= 50.0;
        if heavy.on { pictures = pictures.min(40.0); }
        let left = 1.0 / pictures as f64 - start.elapsed().as_secs_f64();
        if left > 0.0005 {
            let due = -((left * 1e7) as i64);
            // Slow pictures wait for the mouse too, so it never answers late.
            unsafe {
                if SetWaitableTimer(timer, &due, 0, None, None, false).is_err() { std::thread::sleep(std::time::Duration::from_secs_f64(left)); }
                else if !quick { MsgWaitForMultipleObjects(Some(&[timer]), false, INFINITE, QS_ALLINPUT); }
                else { WaitForSingleObject(timer, INFINITE); }
            }
        }
    }
}

/// Before Life OS closes: the pet goes, and the arrow is back.
pub fn stop() {
    if MINE.load(Relaxed) == 0 { return; } // not the process that has it: its pointer is not ours to change
    QUIT.store(true, Relaxed);
    nudge();
    // One picture at most: else it could change the arrow once more after this.
    let since = Instant::now();
    while !ENDED.load(Relaxed) && since.elapsed().as_millis() < 150 { std::thread::sleep(std::time::Duration::from_millis(5)); }
    give_back();
}

/// All of them on one sheet, 4 in a row `side` pixels each, sitting and looking at you. Blue, green, red, solid, not multiplied.
pub fn faces(side: usize) -> (Vec<u8>, usize, usize) {
    let (cols, rows) = (4, COATS.len().div_ceil(4));
    let (w, h) = (cols * side, rows * side);
    let mut out = vec![0u8; w * h * 4];
    let scale = side as f32 / 100.0;
    let mut c = Canvas::new();
    for n in 0..COATS.len() {
        let coat = Looks { who: n, ..Looks::default() }.coat();
        let mut l = super::life::Life::new();
        l.play(Act::Sit);
        for _ in 0..90 + n * 7 { l.step(1.0 / 60.0); }
        l.pose.eyes = 1.0;
        let s = build(&l.pose, &coat, l.seen(), None);
        c.draw(&s, scale, &coat, &l.pose, (0.0, 0.0));
        // The feet stand near the bottom, and the tail has its room at the right.
        let (x0, y0) = (((LEFT - 40.0) * scale) as usize, ((UP - 86.0) * scale) as usize);
        for y in 0..side {
            for x in 0..side {
                let Some(from) = c.px.get(((y + y0) * c.w + x + x0) * 4..).filter(|p| p.len() >= 4) else { continue };
                let a = from[3] as u32;
                let to = &mut out[(((n / 4) * side + y) * w + (n % 4) * side + x) * 4..][..4];
                for k in 0..3 { to[k] = (from[k] as u32 * 255).checked_div(a).unwrap_or(0).min(255) as u8; }
                to[3] = a as u8;
            }
        }
    }
    (out, w, h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_it_is_told_comes_through_whole() {
        for w in [Want { on: true, looks: Looks { who: 12, collar: 9, wear: 3, dye: 9, own: Own { build: 5, pattern: 4, main: 13, more: 7, eye: 8 } }, daily: true, solid: 3, size: 330, stays: true, arrow: true, likes: Likes { off: 0b100_0000_0101_0000_0001, toys: 0b1_0010, pace: 2 } }, Want::default()] { assert_eq!(Want::unpack(w.pack()), w); }
        let w = Want::unpack([u64::MAX; 2]); // a number that nobody of us sent
        assert!(w.looks.who == COATS.len() && w.size == 400 && w.likes.off == (1 << MOVES.len()) - 1 && w.likes.pace == 2);
        w.looks.coat();
    }

    #[test]
    fn a_heavy_one_comes_in_even_steps() {
        let mut h = Heavy::default();
        let mut after = |ms: f32| { for _ in 0..100 { h.took(ms / 1000.0); } h.on };
        assert_eq!([3.0, 9.0, 12.0, 9.0, 7.0, 9.0].map(&mut after), [false, false, true, true, false, false]);
    }

    #[test]
    fn who_took_a_pointer_is_written_down() {
        assert_eq!(taken(&[32512, 32650], true, r"C:\Windows\explorer.exe"), "2 of 14 pointers gone (32512 32650), after a touch, in front: explorer.exe");
        assert!(taken(&[32512], false, "").ends_with("gone (32512), in front: not known"));
    }

    #[test]
    fn a_fight_over_the_pointer_gets_slower() {
        let (mut g, t) = (Guard::new(), Instant::now());
        let at = |ms: u64| t + std::time::Duration::from_millis(ms + 5);
        let mut mended = 0;
        for ms in (0..60_000).step_by(100) { if g.due(at(ms)) { g.again(at(ms)); mended += 1; } }
        assert!((25..35).contains(&mended), "{mended} times in a minute");
        assert!(g.due(at(200_000)) && !g.due(at(200_400)) && g.due(at(200_600)), "after a calm while it is quick again");
        // A finger is no fight: looked at with each picture for a second, and the pause stays as it was.
        for touch in 0..20 {
            let ms = 300_000 + touch * 2000;
            g.sees(true, at(ms)); g.sees(false, at(ms + 500));
            assert!(g.due(at(ms + 500)) && g.due(at(ms + 516))); g.again(at(ms + 516));
            g.sees(false, at(ms + 1600));
            assert!(g.fresh.is_none() && g.pause == 500);
        }
    }

    #[test]
    fn on_the_pill_beside_it_or_at_the_mouse() {
        let pill = Pill { shows: Shows::Talks, voice: 0.5, mid: 1000, top: 900, bottom: 954, half: 130 };
        let p = perch(pill, false, 1.0, 0).unwrap();
        assert_eq!((p.mid, p.y, p.half, p.mood), (1000.0, 896.5, 114.0, Mood::Talks));
        // At the top of the screen it stands at the end of the pill, on its lower edge.
        let p = perch(Pill { top: 20, bottom: 74, ..pill }, false, 1.0, 0).unwrap();
        assert!(p.mid > 1130.0 && p.y == 74.0);
        // The volume and an answer keep one that is up there, and call none.
        for shows in [Shows::Volume, Shows::Done] { assert!(perch(Pill { shows, ..pill }, true, 1.0, 0).is_some() && perch(Pill { shows, ..pill }, false, 1.0, 0).is_none()); }
        assert!(perch(Pill { shows: Shows::Other, ..pill }, true, 1.0, 0).is_none());
    }

    #[test]
    fn it_comes_draws_and_goes() {
        let t = std::thread::spawn(|| run(Want { on: true, looks: Looks { who: 1, ..Looks::default() }, ..Want::default() }, Some(40))).join().unwrap().expect("a window");
        assert_eq!(t.pictures, 40);
        eprintln!("{:.2} ms to draw, {:.2} ms to show", t.draw * 1000.0 / 40.0, t.show * 1000.0 / 40.0);
    }
}
