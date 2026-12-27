//! Dragging a part of a screenshot: the picture just taken lies dimmed over its screen, and the part inside the drag is
//! clear. Esc or the right button stops it. The window lives only as long as the drag.

use super::shot::Picture;
use windows::core::w;
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{SetThreadDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};
use windows::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, ReleaseCapture, SetCapture, UnregisterHotKey, HOT_KEY_MODIFIERS, VK_ESCAPE};
use windows::Win32::UI::WindowsAndMessaging::*;

/// A drag smaller than this is a click that slipped.
const LEAST: i32 = 5;
/// Nobody drags for this long: the window goes, so it can never stay in the way.
const GIVE_UP_MS: u32 = 60_000;

struct Pick {
    w: i32,
    h: i32,
    clear: HDC,
    dim: HDC,
    from: Option<(i32, i32)>,
    to: (i32, i32),
    /// Some(None) when it was stopped.
    done: Option<Option<RECT>>,
}

/// The drag as a rectangle inside the picture, whichever way it went.
fn rect(from: (i32, i32), to: (i32, i32), w: i32, h: i32) -> RECT {
    RECT { left: from.0.min(to.0).clamp(0, w), top: from.1.min(to.1).clamp(0, h), right: from.0.max(to.0).clamp(0, w), bottom: from.1.max(to.1).clamp(0, h) }
}

/// A memory picture GDI can copy from.
unsafe fn canvas(screen: HDC, p: &Picture) -> (HDC, HBITMAP) {
    unsafe {
        let (dc, bitmap) = (CreateCompatibleDC(Some(screen)), CreateCompatibleBitmap(screen, p.w as i32, p.h as i32));
        SelectObject(dc, bitmap.into());
        let dib = p.dib();
        SetDIBitsToDevice(dc, 0, 0, p.w, p.h, 0, 0, 0, p.h, dib[40..].as_ptr().cast(), dib.as_ptr().cast(), DIB_RGB_COLORS);
        (dc, bitmap)
    }
}

impl Pick {
    fn part(&self) -> Option<RECT> { self.from.map(|f| rect(f, self.to, self.w, self.h)) }

    unsafe fn paint(&self, dc: HDC) {
        unsafe {
            if let Some(r) = self.part() {
                let _ = BitBlt(dc, r.left, r.top, r.right - r.left, r.bottom - r.top, Some(self.clear), r.left, r.top, SRCCOPY);
                let white = CreateSolidBrush(COLORREF(0xffffff));
                FrameRect(dc, &r, white);
                let _ = DeleteObject(white.into());
                // The dim picture goes around the part, never over it: that would flicker.
                ExcludeClipRect(dc, r.left, r.top, r.right, r.bottom);
            }
            let _ = BitBlt(dc, 0, 0, self.w, self.h, Some(self.dim), 0, 0, SRCCOPY);
        }
    }

    /// True when the message was for the drag. `redraw` gets each area that changed.
    fn message(&mut self, msg: u32, wp: WPARAM, lp: LPARAM, mut redraw: impl FnMut(RECT)) -> bool {
        let at = ((lp.0 & 0xffff) as i16 as i32, (lp.0 >> 16 & 0xffff) as i16 as i32);
        match msg {
            WM_LBUTTONDOWN => (self.from, self.to) = (Some(at), at),
            WM_MOUSEMOVE | WM_LBUTTONUP if self.from.is_some() => {
                self.part().into_iter().for_each(&mut redraw);
                self.to = at;
                let r = self.part().unwrap_or_default();
                redraw(r);
                if msg == WM_LBUTTONUP {
                    if r.right - r.left >= LEAST && r.bottom - r.top >= LEAST { self.done = Some(Some(r)); } else { self.from = None; }
                }
            }
            WM_RBUTTONDOWN | WM_HOTKEY | WM_TIMER | WM_DISPLAYCHANGE | WM_CLOSE => self.done = Some(None),
            WM_KEYDOWN if wp.0 == VK_ESCAPE.0 as usize => self.done = Some(None),
            _ => return false,
        }
        true
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        let pick = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Pick;
        let Some(pick) = pick.as_mut() else { return DefWindowProcW(hwnd, msg, wp, lp) };
        match msg {
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                pick.paint(BeginPaint(hwnd, &mut ps));
                let _ = EndPaint(hwnd, &ps);
                return LRESULT(0);
            }
            WM_ERASEBKGND => return LRESULT(1),
            WM_LBUTTONDOWN => { SetCapture(hwnd); }
            WM_LBUTTONUP => { let _ = ReleaseCapture(); }
            _ => {}
        }
        if pick.message(msg, wp, lp, |r| { let _ = InvalidateRect(Some(hwnd), Some(&r), false); }) { LRESULT(0) } else { DefWindowProcW(hwnd, msg, wp, lp) }
    }
}

/// Lets the person drag over `p`. None when they stopped. Call on a thread of its own.
pub fn choose(p: &Picture) -> Result<Option<Picture>, String> {
    unsafe {
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let screen = GetDC(None);
        let (clear, clear_bitmap) = canvas(screen, p);
        let (dim, dim_bitmap) = canvas(screen, &Picture { bgr: p.bgr.iter().map(|c| (*c as u16 * 5 / 9) as u8).collect(), ..*p });
        ReleaseDC(None, screen);
        let mut pick = Box::new(Pick { w: p.w as i32, h: p.h as i32, clear, dim, from: None, to: (0, 0), done: None });

        let shown = (|| {
            let inst = GetModuleHandleW(None)?;
            let class = w!("LifeOSDesktop.Pick");
            // The second time Windows says the class exists already, which is fine.
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(wndproc), hInstance: inst.into(), lpszClassName: class, hCursor: LoadCursorW(None, IDC_CROSS)?, ..Default::default() });
            let hwnd = CreateWindowExW(WS_EX_TOPMOST | WS_EX_TOOLWINDOW, class, w!("Life OS screenshot"), WS_POPUP, p.left, p.top, pick.w, pick.h, None, None, Some(inst.into()), None)?;
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, &mut *pick as *mut Pick as isize);
            let before = GetForegroundWindow();
            // Esc works even when Windows leaves another program in front.
            let esc = RegisterHotKey(Some(hwnd), 1, HOT_KEY_MODIFIERS(0), VK_ESCAPE.0 as u32).is_ok();
            SetTimer(Some(hwnd), 1, GIVE_UP_MS, None);
            let _ = ShowWindow(hwnd, SW_SHOW);
            // In front, so a game lets go of the mouse.
            let _ = SetForegroundWindow(hwnd);
            let mut msg = MSG::default();
            while (*pick).done.is_none() && GetMessageW(&mut msg, None, 0, 0).0 > 0 { DispatchMessageW(&msg); }
            if esc { let _ = UnregisterHotKey(Some(hwnd), 1); }
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            // Before the window goes, and only when it is in front: he may have gone to another program since.
            if !before.is_invalid() && GetForegroundWindow() == hwnd { let _ = SetForegroundWindow(before); }
            let _ = DestroyWindow(hwnd);
            Ok::<_, windows::core::Error>(())
        })();
        for (dc, bitmap) in [(clear, clear_bitmap), (dim, dim_bitmap)] {
            let _ = DeleteDC(dc);
            let _ = DeleteObject(bitmap.into());
        }
        shown.map_err(|e| format!("The screen part could not be chosen: {}", e.message()))?;
        Ok(pick.done.flatten().map(|r| p.part(r.left as u32, r.top as u32, (r.right - r.left) as u32, (r.bottom - r.top) as u32)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: i32, y: i32) -> LPARAM { LPARAM(((y as u16 as u32) << 16 | x as u16 as u32) as isize) }

    #[test]
    fn a_drag_any_way_gives_the_part_and_a_click_gives_nothing() {
        let mut p = Pick { w: 100, h: 80, clear: HDC::default(), dim: HDC::default(), from: None, to: (0, 0), done: None };
        let send = |p: &mut Pick, msg, lp| { p.message(msg, WPARAM(0), lp, |_| {}); };
        send(&mut p, WM_MOUSEMOVE, at(5, 5));
        send(&mut p, WM_LBUTTONDOWN, at(10, 10));
        send(&mut p, WM_LBUTTONUP, at(11, 11));
        assert!(p.done.is_none() && p.from.is_none(), "a click keeps waiting");
        // Up and to the left, and past the edge of the screen.
        send(&mut p, WM_LBUTTONDOWN, at(60, 50));
        send(&mut p, WM_MOUSEMOVE, at(30, 20));
        send(&mut p, WM_LBUTTONUP, at(-20, 5));
        assert_eq!(p.done, Some(Some(RECT { left: 0, top: 5, right: 60, bottom: 50 })));
        p.done = None;
        send(&mut p, WM_RBUTTONDOWN, at(0, 0));
        assert_eq!(p.done, Some(None));
    }

    /// Paints into memory, with no window: the part is clear, the rest is dim.
    #[test]
    fn the_part_is_clear_and_the_rest_is_dim() {
        unsafe {
            let p = Picture { bgr: vec![200; 40 * 30 * 3], w: 40, h: 30, left: 0, top: 0 };
            let screen = GetDC(None);
            let (clear, a) = canvas(screen, &p);
            let (dim, b) = canvas(screen, &Picture { bgr: vec![100; 40 * 30 * 3], ..p });
            let (out, c) = canvas(screen, &Picture { bgr: vec![0; 40 * 30 * 3], ..p });
            ReleaseDC(None, screen);
            Pick { w: 40, h: 30, clear, dim, from: Some((10, 10)), to: (30, 20), done: None }.paint(out);
            // Reading ignores the clip the painting left behind.
            let seen = [(20, 15), (10, 10), (5, 5), (35, 25)].map(|(x, y)| { SelectClipRgn(out, None); GetPixel(out, x, y).0 });
            assert_eq!(seen, [0xc8c8c8, 0xffffff, 0x646464, 0x646464]);
            for (dc, bitmap) in [(clear, a), (dim, b), (out, c)] { let _ = DeleteDC(dc); let _ = DeleteObject(bitmap.into()); }
        }
    }
}
