//! `life-os.exe --pill-blur-test`: does the blur of Windows work behind the pill on this computer, on this very build? It
//! shows a white, striped and black board for about two seconds with an empty pill over it, takes a picture of that part of
//! the screen and says what it sees. `Auto` in Settings reads the answer. It also times the copy that Life OS makes itself.

use super::*;
use std::path::PathBuf;
use windows::Win32::System::Registry::{HKEY_LOCAL_MACHINE, REG_VALUE_TYPE, RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegGetValueW};

/// The board goes this far past the pill's window, and its stripes are this wide. In DIPs.
const MORE: f32 = 24.0;
const STRIPE: f32 = 4.0;
/// White is left of this, black right of it, stripes between, from the middle.
const STRIPES: f32 = 70.0;

fn file() -> PathBuf { crate::settings::path().with_file_name("pill-blur.json") }

/// The Windows build with its update number, like `26300.10251`. An update can break the blur or mend it.
fn build() -> Option<String> {
    let read = |name: PCWSTR, kind, out: &mut [u8]| {
        let mut len = out.len() as u32;
        unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, w!(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion"), name, kind, None::<*mut REG_VALUE_TYPE>, Some(out.as_mut_ptr() as *mut _), Some(&mut len)) }.ok().ok()
    };
    let (mut text, mut update) = ([0u8; 32], [0u8; 4]);
    read(w!("CurrentBuildNumber"), RRF_RT_REG_SZ, &mut text)?;
    let _ = read(w!("UBR"), RRF_RT_REG_DWORD, &mut update);
    let number: String = text.chunks_exact(2).map(|c| c[0] as char).take_while(char::is_ascii_digit).collect();
    Some(format!("{number}.{}", u32::from_le_bytes(update)))
}

/// The test saw a true blur on this build.
pub fn works() -> bool {
    let Some(v) = crate::notes::read(&file()).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok()) else { return false };
    v["host"] == "blur" && build().is_some_and(|b| v["windows"] == b)
}

/// How light the glass is over white and over black, and how far apart the stripes are. 0 to 255.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Seen { white: f32, black: f32, stripes: f32 }

/// What the glass did to the board. `clear` is the same glass with no blur at all.
fn verdict(glass: Seen, clear: Seen) -> &'static str {
    if clear.white - clear.black < 40.0 { "unknown" }
    else if glass.white - glass.black < 0.25 * (clear.white - clear.black) { "solid" }
    else if glass.stripes > 0.4 * clear.stripes { "sharp" }
    else { "blur" }
}

/// Reads one row of a picture (blue, green, red) that is `w` wide, with the board's middle in its middle.
fn seen(bgr: &[u8], w: usize, row: usize, scale: f32) -> Seen {
    let at = |x: usize| { let p = &bgr[(row * w + x) * 3..][..3]; (p[0] as f32 + p[1] as f32 + p[2] as f32) / 3.0 };
    let part = |from: f32, to: f32| ((w as f32 / 2.0 + from * scale) as usize..(w as f32 / 2.0 + to * scale) as usize).map(at).collect::<Vec<_>>();
    let mean = |v: Vec<f32>| v.iter().sum::<f32>() / v.len().max(1) as f32;
    let mid = part(-STRIPES + 30.0, STRIPES - 30.0);
    Seen { white: mean(part(-170.0, -120.0)), black: mean(part(120.0, 170.0)), stripes: mid.iter().fold(0f32, |m, v| m.max(*v)) - mid.iter().fold(255f32, |m, v| m.min(*v)) }
}

unsafe extern "system" fn board(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        if msg != WM_PAINT { return DefWindowProcW(hwnd, msg, wp, lp); }
        let mut ps = PAINTSTRUCT::default();
        let dc = BeginPaint(hwnd, &mut ps);
        let mut r = RECT::default();
        let _ = GetClientRect(hwnd, &mut r);
        let scale = r.right as f32 / (WIN_W + 2.0 * MORE);
        let (white, black) = (HBRUSH(GetStockObject(WHITE_BRUSH).0), HBRUSH(GetStockObject(BLACK_BRUSH).0));
        let mid = r.right as f32 / 2.0;
        FillRect(dc, &RECT { right: mid as i32, ..r }, white);
        FillRect(dc, &RECT { left: mid as i32, ..r }, black);
        for i in 0..(2.0 * STRIPES / STRIPE) as i32 {
            let left = |i: i32| (mid + (i as f32 * STRIPE - STRIPES) * scale).round() as i32;
            FillRect(dc, &RECT { left: left(i), right: left(i + 1), ..r }, if i % 2 == 0 { black } else { white });
        }
        let _ = EndPaint(hwnd, &ps);
        LRESULT(0)
    }
}

/// Runs the message queue and draws the pill for `ms`.
unsafe fn live(pill: &mut Pill, ms: u64) -> Result<()> {
    let end = Instant::now() + Duration::from_millis(ms);
    let mut msg = MSG::default();
    while Instant::now() < end {
        unsafe {
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() { DispatchMessageW(&msg); }
            raise(pill.hwnd);
            pill.draw(Instant::now())?;
        }
        pill.gfx.iter().for_each(Gfx::wait);
    }
    Ok(())
}

unsafe fn test() -> Result<&'static str> {
    unsafe {
        let mut pill = Pill::new()?;
        println!("left out of screen copies: {}", if pill.hidden { "yes" } else { "no, so Life OS cannot make its own blur" });
        let (r, dpi) = Pill::screen();
        let s = dpi as f32 / 96.0;
        let px = ((WIN_W * s).ceil() as i32, (WIN_H * s).ceil() as i32);
        let (x, y) = (r.left + (r.right - r.left - px.0) / 2, place_y((r.top, r.bottom), px.1, (BOTTOM * s).round() as i32, None));
        let more = (MORE * s).round() as i32;
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(board), lpszClassName: w!("LifeOSDesktop.PillBoard"), ..Default::default() });
        let under = CreateWindowExW(WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, w!("LifeOSDesktop.PillBoard"), w!("Life OS pill test"), WS_POPUP, x - more, y - more, px.0 + 2 * more, px.1 + 2 * more, None, None, None, None)?;
        let _ = ShowWindow(under, SW_SHOWNOACTIVATE);
        raise(under);
        SetWindowPos(pill.hwnd, Some(HWND_TOPMOST), x, y, px.0, px.1, SWP_NOACTIVATE | SWP_SHOWWINDOW)?;
        (pill.dpi, pill.visible, pill.kind) = (dpi as f32, true, 1);
        pill.w.jump(MAX_W);
        pill.p.jump(1.0);
        let place = RECT { left: x, top: y, right: x + px.0, bottom: y + px.1 };
        let colors = colors_from(crate::settings::read().get("pill"));
        let mut look = |windows: bool| -> Result<Option<Seen>> {
            pill.gfx = None;
            let g = Gfx::new(pill.hwnd, px, dpi as f32, colors, windows, false)?;
            if windows && g.host.is_none() { return Ok(None); }
            pill.gfx = Some(g);
            pill.strength.jump(pill.firm());
            // This once the pill has to be in the picture.
            SetWindowDisplayAffinity(pill.hwnd, WDA_NONE)?;
            live(&mut pill, 700)?;
            Ok(crate::pc::shot::copy(place).map(|(bgr, w, _)| seen(&bgr, w as usize, (CY * s) as usize, s)))
        };
        let clear = look(false)?.ok_or(Error::from(E_FAIL))?;
        let glass = look(true)?;
        println!("see-through: {clear:?}\nWindows: {glass:?}");
        let times: Vec<String> = (0..5).map(|i| { let t = Instant::now(); let got = behind::look_at(i, place, s).is_some_and(|p| p.lightest > 0.0); format!("{:.1} ms{}", t.elapsed().as_secs_f32() * 1000.0, if got { "" } else { " (no picture)" }) }).collect();
        println!("Life OS's own copy and blur: {}", times.join(", "));
        let _ = (DestroyWindow(under), DestroyWindow(pill.hwnd));
        Ok(glass.map_or("none", |g| verdict(g, clear)))
    }
}

/// Runs the test, prints what it found and keeps it for `Auto`. An unclear picture changes nothing.
pub fn run() {
    let host = match unsafe { test() } { Ok(v) => v, Err(e) => return println!("The test could not run: {e}") };
    let windows = build().unwrap_or_default();
    println!("Windows {windows}, the blur of Windows: {host}. Transparency is {} in Windows.", if host::effects() { "on" } else { "off" });
    if host == "unknown" { return; }
    match crate::notes::write_atomic(&file(), &serde_json::json!({ "windows": windows, "host": host }).to_string()) {
        Ok(()) => println!("Saved. Auto now uses {}.", if host == "blur" { "the blur of Windows" } else { "Life OS's own blur" }),
        Err(e) => println!("Not saved: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_test_tells_solid_sharp_and_blur_apart() {
        let clear = Seen { white: 190.0, black: 20.0, stripes: 170.0 };
        assert_eq!(verdict(Seen { white: 60.0, black: 60.0, stripes: 0.0 }, clear), "solid");
        assert_eq!(verdict(clear, clear), "sharp");
        assert_eq!(verdict(Seen { white: 180.0, black: 30.0, stripes: 20.0 }, clear), "blur");
        // The board was not on the screen, as when it is locked.
        assert_eq!(verdict(clear, Seen { white: 20.0, black: 20.0, stripes: 0.0 }), "unknown");
    }

    #[test]
    fn the_windows_build_has_two_numbers() {
        let b = build().unwrap();
        assert!(b.split('.').map(str::parse::<u32>).filter(|n| n.is_ok()).count() == 2 && b.len() >= 6, "{b}");
    }

    #[test]
    fn the_board_is_read_from_its_middle() {
        let (scale, w) = (2.0f32, (WIN_W * 2.0) as usize);
        let row: Vec<u8> = (0..w).flat_map(|x| {
            let d = (x as f32 + 0.5 - w as f32 / 2.0) / scale;
            [if d < -STRIPES || d < STRIPES && ((d + STRIPES) / STRIPE) as i32 % 2 == 1 { 240 } else { 10 }; 3]
        }).collect();
        assert_eq!(seen(&[vec![0; w * 3], row].concat(), w, 1, scale), Seen { white: 240.0, black: 10.0, stripes: 230.0 });
    }
}
