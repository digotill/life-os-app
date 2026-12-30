//! `life-os-over.exe`: the only part of Life OS that may lie above Start (src/pill/over.rs puts it on this PC). It shows two pictures that Life
//! OS made, the cat and the pill, and tells of a click on the pill. It reads no file, no setting and no key, and starts nothing. Kept so small,
//! and with nothing but Windows itself in it, because Windows gives it a right that normal programs do not have.
//! `life-os-over.exe <process>` serves that Life OS and ends with it. `--check` only answers whether Windows gave it the right: 0 is yes.
#![windows_subsystem = "windows"]

mod words;
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicI32, AtomicIsize, Ordering::Relaxed};
use std::time::{Duration, Instant};
use words::{HEAD, PICTURE, Words};

type Handle = *mut c_void;
#[repr(C)] #[derive(Clone, Copy, Default)] struct Point { x: i32, y: i32 }
#[repr(C)] #[derive(Default)] struct Rect { left: i32, top: i32, right: i32, bottom: i32 }
#[repr(C)] struct Msg { hwnd: Handle, msg: u32, wp: usize, lp: isize, time: u32, at: Point, more: u32 }
#[repr(C)] struct Class { style: u32, heard: unsafe extern "system" fn(Handle, u32, usize, isize) -> isize, a: i32, b: i32, instance: Handle, icon: Handle, cursor: Handle, brush: Handle, menu: *const u16, name: *const u16 }
#[repr(C)] struct Bitmap { size: u32, w: i32, h: i32, planes: u16, bits: u16, packed: u32, bytes: u32, a: i32, b: i32, c: u32, d: u32, colour: u32 }
#[repr(C)] struct Guid(u32, u16, u16, [u8; 8]);

#[link(name = "user32")]
unsafe extern "system" {
    fn RegisterClassW(c: *const Class) -> u16;
    fn CreateWindowExW(more: u32, class: *const u16, title: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: Handle, menu: Handle, instance: Handle, param: *const c_void) -> Handle;
    fn DefWindowProcW(w: Handle, msg: u32, wp: usize, lp: isize) -> isize;
    fn PeekMessageW(m: *mut Msg, w: Handle, from: u32, to: u32, take: u32) -> i32;
    fn DispatchMessageW(m: *const Msg) -> isize;
    fn MsgWaitForMultipleObjects(n: u32, h: *const Handle, all: i32, ms: u32, wake: u32) -> u32;
    fn ShowWindow(w: Handle, how: i32) -> i32;
    fn SetWindowPos(w: Handle, after: isize, x: i32, y: i32, cx: i32, cy: i32, how: u32) -> i32;
    fn GetWindowRect(w: Handle, r: *mut Rect) -> i32;
    fn UpdateLayeredWindow(w: Handle, screen: Handle, at: *const Point, size: *const Point, from: Handle, start: *const Point, key: u32, blend: *const u32, how: u32) -> i32;
    fn SetLayeredWindowAttributes(w: Handle, key: u32, alpha: u8, how: u32) -> i32;
    fn SetWindowDisplayAffinity(w: Handle, how: u32) -> i32;
    fn GetWindowLongPtrW(w: Handle, which: i32) -> isize;
    fn SetWindowLongPtrW(w: Handle, which: i32, to: isize) -> isize;
    fn SetWindowRgn(w: Handle, region: Handle, draw: i32) -> i32;
    fn SetProcessDpiAwarenessContext(c: isize) -> i32;
    fn PostMessageW(w: Handle, msg: u32, wp: usize, lp: isize) -> i32;
    fn FindWindowExW(parent: Handle, after: Handle, class: *const u16, title: *const u16) -> Handle;
    fn GetWindowThreadProcessId(w: Handle, pid: *mut u32) -> u32;
    fn AllowSetForegroundWindow(pid: u32) -> i32;
    fn LoadCursorW(instance: Handle, name: *const u16) -> Handle;
    fn SetCursor(c: Handle) -> Handle;
}
#[link(name = "gdi32")]
unsafe extern "system" {
    fn CreateCompatibleDC(dc: Handle) -> Handle;
    fn CreateDIBSection(dc: Handle, info: *const Bitmap, usage: u32, bits: *mut *mut c_void, section: Handle, offset: u32) -> Handle;
    fn SelectObject(dc: Handle, o: Handle) -> Handle;
    fn DeleteObject(o: Handle) -> i32;
    fn DeleteDC(dc: Handle) -> i32;
    fn CreateRoundRectRgn(l: i32, t: i32, r: i32, b: i32, w: i32, h: i32) -> Handle;
}
#[link(name = "kernel32")]
unsafe extern "system" {
    fn OpenProcess(rights: u32, inherit: i32, pid: u32) -> Handle;
    fn OpenFileMappingW(rights: u32, inherit: i32, name: *const u16) -> Handle;
    fn MapViewOfFile(h: Handle, rights: u32, high: u32, low: u32, n: usize) -> *mut c_void;
    fn OpenEventW(rights: u32, inherit: i32, name: *const u16) -> Handle;
    fn DuplicateHandle(from: Handle, h: Handle, to: Handle, new: *mut Handle, rights: u32, inherit: i32, how: u32) -> i32;
    fn CloseHandle(h: Handle) -> i32;
    fn GetCurrentProcess() -> Handle;
}
#[link(name = "advapi32")]
unsafe extern "system" {
    fn OpenProcessToken(p: Handle, rights: u32, t: *mut Handle) -> i32;
    fn GetTokenInformation(t: Handle, what: u32, to: *mut u32, n: u32, all: *mut u32) -> i32;
}
#[link(name = "dcomp")]
unsafe extern "system" { fn DCompositionCreateDevice2(graphics: Handle, id: *const Guid, to: *mut Handle) -> i32; }

fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }

/// Windows gave this program the right to lie over Start.
fn allowed() -> bool {
    let (mut token, mut is, mut n) = (null_mut(), 0u32, 0);
    unsafe { OpenProcessToken(GetCurrentProcess(), 8, &mut token) != 0 && GetTokenInformation(token, 26, &mut is, 4, &mut n) != 0 && is != 0 } // 8: only ask, 26: UI access
}

// ---- The windows ----

/// Where the pill takes clicks: half its width and its height around the middle.
static CLICK: [AtomicI32; 2] = [const { AtomicI32::new(0) }; 2];
/// The pill of Life OS itself, which hears of a click.
static LIFE: AtomicIsize = AtomicIsize::new(0);

unsafe extern "system" fn heard(w: Handle, msg: u32, wp: usize, lp: isize) -> isize {
    match msg {
        // Is a click for the pill, or for what lies below?
        0x84 => {
            let mut r = Rect::default();
            unsafe { GetWindowRect(w, &mut r) };
            let (x, y) = ((lp & 0xffff) as i16 as i32, (lp >> 16 & 0xffff) as i16 as i32);
            let [half, tall] = [0, 1].map(|i| CLICK[i].load(Relaxed));
            if half > 0 && (x - (r.left + r.right) / 2).abs() <= half && (y - (r.top + r.bottom) / 2).abs() <= tall { 1 } else { -1 }
        }
        0x20 => { unsafe { SetCursor(LoadCursorW(null_mut(), 32649 as _)) }; 1 } // a hand
        // The button came up. The page that Life OS opens then may come in front.
        0x202 => { unsafe { AllowSetForegroundWindow(u32::MAX); PostMessageW(LIFE.load(Relaxed) as Handle, msg, 0, 0) }; 0 }
        0x21 => 3, // a click never takes the focus
        0x10 => std::process::exit(0), // asked to close: only an administrator can
        _ => unsafe { DefWindowProcW(w, msg, wp, lp) },
    }
}

fn window(class: &str, more: u32) -> Handle {
    let name = wide(class);
    unsafe {
        RegisterClassW(&Class { style: 0, heard, a: 0, b: 0, instance: null_mut(), icon: null_mut(), cursor: null_mut(), brush: null_mut(), menu: null(), name: name.as_ptr() });
        // Layered, clicks go through, always on top, on no list, never in front.
        CreateWindowExW(0x0808_00a8 | more, name.as_ptr(), wide("Life OS").as_ptr(), 0x8000_0000, 0, 0, 1, 1, null_mut(), null_mut(), null_mut(), null())
    }
}
/// Above all others of its layer again. Without a move, a size or the focus.
fn raise(w: Handle) { unsafe { SetWindowPos(w, -1, 0, 0, 0, 0, 0x0613) }; }

/// The two pictures of the cat as Windows wants them. They lie in the shared memory itself, so nothing is copied.
struct Sheets { size: Point, dc: [Handle; 2], map: [Handle; 2] }
impl Sheets {
    fn new(memory: Handle, w: i32, h: i32) -> Option<Sheets> {
        if w < 1 || h < 1 || w as i64 * h as i64 * 4 > PICTURE as i64 { return None; }
        let info = Bitmap { size: 40, w, h: -h, planes: 1, bits: 32, packed: 0, bytes: 0, a: 0, b: 0, c: 0, d: 0, colour: 0 };
        let mut s = Sheets { size: Point { x: w, y: h }, dc: [null_mut(); 2], map: [null_mut(); 2] };
        for i in 0..2 {
            let mut bits = null_mut();
            unsafe {
                s.dc[i] = CreateCompatibleDC(null_mut());
                s.map[i] = CreateDIBSection(s.dc[i], &info, 0, &mut bits, memory, (HEAD + i * PICTURE) as u32);
                if s.map[i].is_null() { return None; }
                SelectObject(s.dc[i], s.map[i]);
            }
        }
        Some(s)
    }
}
impl Drop for Sheets { fn drop(&mut self) { for i in 0..2 { unsafe { DeleteDC(self.dc[i]); DeleteObject(self.map[i]); } } } }

// ---- What the pill is drawn on ----

/// Calls the method with this number of a Windows object.
macro_rules! call { ($o:expr, $n:literal ($($t:ty),*) $($a:expr),*) => { std::mem::transmute::<*const c_void, unsafe extern "system" fn(Handle $(, $t)*) -> i32>(*(*($o as *const *const *const c_void)).add($n))($o $(, $a)*) } }

/// Hangs the surface that Life OS draws on into our window. The graphics chip shows it from there, no picture goes through this program.
struct Hung { device: Handle, target: Handle, visual: Handle, surface: Handle }
impl Hung {
    fn new(w: Handle) -> Option<Hung> {
        const DEVICE: Guid = Guid(0xc37ea93a, 0xe7aa, 0x450d, [0xb1, 0x6f, 0x97, 0x46, 0xcb, 0x04, 0x07, 0xf3]); // IDCompositionDevice
        let mut h = Hung { device: null_mut(), target: null_mut(), visual: null_mut(), surface: null_mut() };
        // SAFETY: the numbers are the places of the methods in dcomp.h: CreateTargetForHwnd, CreateVisual, and SetRoot of the target.
        unsafe {
            (DCompositionCreateDevice2(null_mut(), &DEVICE, &mut h.device) >= 0
                && call!(h.device, 6(Handle, i32, *mut Handle) w, 1, &mut h.target) >= 0
                && call!(h.device, 7(*mut Handle) &mut h.visual) >= 0
                && call!(h.target, 3(Handle) h.visual) >= 0).then_some(h)
        }
    }
    fn show(&mut self, life: Handle, theirs: i32) {
        let (mut ours, mut surface) = (null_mut(), null_mut());
        // SAFETY: as above: CreateSurfaceFromHandle, SetContent, Commit, and Release of the surface before.
        unsafe {
            if DuplicateHandle(life, theirs as usize as Handle, GetCurrentProcess(), &mut ours, 0, 0, 2) == 0 { return; }
            if call!(self.device, 10(Handle, *mut Handle) ours, &mut surface) >= 0 {
                call!(self.visual, 15(Handle) surface);
                call!(self.device, 3());
                let old = std::mem::replace(&mut self.surface, surface);
                if !old.is_null() { call!(old, 2()); }
            }
            CloseHandle(ours);
        }
    }
}

fn main() {
    let arg = std::env::args().nth(1).unwrap_or_default();
    if arg == "--check" { std::process::exit(if allowed() { 0 } else { 1 }); }
    let Ok(pid) = arg.parse::<u32>() else { return };
    let [memory, bell] = words::names(pid).map(|n| wide(&n));
    // SAFETY: the memory is as long as `words::ALL`, and stays until the end. Only Life OS of the same age has it under this name.
    let (life, memory, bell, words) = unsafe {
        let (life, memory, bell) = (OpenProcess(0x0010_0040, 0, pid), OpenFileMappingW(6, 0, memory.as_ptr()), OpenEventW(0x0010_0000, 0, bell.as_ptr()));
        if life.is_null() || memory.is_null() || bell.is_null() { return; }
        let at = MapViewOfFile(memory, 6, 0, 0, HEAD);
        if at.is_null() { return; }
        (life, memory, bell, &*(at as *const Words))
    };
    unsafe { SetProcessDpiAwarenessContext(-4) };
    let (cat, pill) = (window(words::CAT, 0), window("LifeOSDesktop.OverPill", 0x0020_0000)); // the pill is drawn by the graphics chip alone
    // Not in screenshots, as the pill of Life OS itself.
    let hidden = unsafe { SetLayeredWindowAttributes(pill, 0, 255, 2); SetWindowDisplayAffinity(pill, 0x11) } != 0;
    let mut hung = Hung::new(pill);
    // Without a pill it still shows the cat.
    words.ready.say([cat as usize as i32, hidden as i32, hung.is_some() as i32]);

    let (mut cats, mut pills, mut clicks) = (0, 0, 0);
    let (mut sheets, mut shown, mut made): (Option<Sheets>, _, _) = (None, [false; 2], 0);
    let mut raised = Instant::now();
    loop {
        if let Some([on, x, y, w, h, which]) = words.cat.hear(&mut cats) {
            if on != 0 {
                if sheets.as_ref().is_none_or(|s| (s.size.x, s.size.y) != (w, h)) { sheets = Sheets::new(memory, w, h); }
                // 255 in the third byte: whole. 1 in the last: each pixel says how solid it is.
                if let Some(s) = &sheets { unsafe { UpdateLayeredWindow(cat, null_mut(), &Point { x, y }, &s.size, s.dc[which as usize & 1], &Point::default(), 0, &0x01ff_0000, 2) }; }
                if !shown[0] { unsafe { ShowWindow(cat, 4) }; raise(cat); }
            } else { unsafe { ShowWindow(cat, 0) }; sheets = None; }
            shown[0] = on != 0;
        }
        if let Some([half, tall, l, t, r, b, round]) = words.click.hear(&mut clicks) {
            for (at, n) in CLICK.iter().zip([half, tall]) { at.store(n, Relaxed); }
            unsafe {
                if half > 0 { LIFE.store(pill_of(pid) as isize, Relaxed); }
                let style = GetWindowLongPtrW(pill, -20);
                SetWindowLongPtrW(pill, -20, if half > 0 { style & !0x20 } else { style | 0x20 });
                SetWindowRgn(pill, if half > 0 { CreateRoundRectRgn(l, t, r, b, round, round) } else { null_mut() }, 0);
            }
        }
        if let Some([on, x, y, w, h, surface, which]) = words.pill.hear(&mut pills) {
            if on != 0 && made != which && let Some(hung) = &mut hung { made = which; hung.show(life, surface); }
            unsafe { if on != 0 { SetWindowPos(pill, -1, x, y, w, h, 0x0050) } else { ShowWindow(pill, 0) } }; // shows, and never takes the focus
            shown[1] = on != 0;
        }
        // Others of the same layer, such as the magnifier, may have come over them.
        if shown != [false; 2] && raised.elapsed() > Duration::from_millis(400) {
            raised = Instant::now();
            for (w, shown) in [cat, pill].into_iter().zip(shown) { if shown { raise(w); } }
        }
        let ms = if shown[1] { 400 } else { u32::MAX };
        if unsafe { MsgWaitForMultipleObjects(2, [life, bell].as_ptr(), 0, ms, 0x04ff) } == 0 { return; } // Life OS has ended
        let mut m = Msg { hwnd: null_mut(), msg: 0, wp: 0, lp: 0, time: 0, at: Point::default(), more: 0 };
        unsafe { while PeekMessageW(&mut m, null_mut(), 0, 0, 1) != 0 { DispatchMessageW(&m); } }
    }
}

/// The window of the pill in Life OS itself.
fn pill_of(pid: u32) -> Handle {
    let (class, mut w, mut of) = (wide("LifeOSDesktop.Pill"), null_mut(), 0);
    loop {
        w = unsafe { FindWindowExW(null_mut(), w, class.as_ptr(), null()) };
        if w.is_null() || { unsafe { GetWindowThreadProcessId(w, &mut of) }; of == pid } { return w; }
    }
}
