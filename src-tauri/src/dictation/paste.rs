//! Paste through the clipboard: set the text, Ctrl+V. The text stays on the clipboard, to paste anywhere (2026-12-22).
//! Also reads the foreground app.

use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY};
use windows_sys::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData};
use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows_sys::Win32::System::Ole::CF_UNICODETEXT;
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcess, OpenProcessToken, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VK_CONTROL, VK_MENU, VK_V,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowTextW, GetWindowThreadProcessId};

/// The process of the foreground window, or null. Close it after use.
fn foreground_process() -> HANDLE {
    let mut pid = 0;
    unsafe {
        GetWindowThreadProcessId(GetForegroundWindow(), &mut pid);
        OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid)
    }
}

/// True when the process runs as admin. A token we may not read counts as admin: only an admin's is closed to us.
fn elevated(process: HANDLE) -> bool {
    unsafe {
        let mut token = std::ptr::null_mut();
        if OpenProcessToken(process, TOKEN_QUERY, &mut token) == 0 {
            return true;
        }
        let mut e = TOKEN_ELEVATION { TokenIsElevated: 0 };
        let mut len = 0;
        let ok = GetTokenInformation(token, TokenElevation, &mut e as *mut _ as _, size_of::<TOKEN_ELEVATION>() as u32, &mut len) != 0;
        CloseHandle(token);
        !ok || e.TokenIsElevated != 0
    }
}

/// Windows drops keys sent to an admin window from a normal app, so Ctrl+V cannot reach it.
pub fn blocked() -> bool {
    let h = foreground_process();
    if h.is_null() {
        return false;
    }
    let out = elevated(h) && !elevated(unsafe { GetCurrentProcess() });
    unsafe { CloseHandle(h) };
    out
}

/// Process name (no .exe) and title of the foreground window.
pub fn foreground() -> (String, String) {
    unsafe {
        let w = GetForegroundWindow();
        let mut buf = [0u16; 512];
        let n = GetWindowTextW(w, buf.as_mut_ptr(), buf.len() as i32);
        let title = String::from_utf16_lossy(&buf[..n.max(0) as usize]);
        let h = foreground_process();
        let mut name = String::new();
        if !h.is_null() {
            let mut len = buf.len() as u32;
            if QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len) != 0 {
                let path = String::from_utf16_lossy(&buf[..len as usize]);
                name = std::path::Path::new(&path).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            }
            CloseHandle(h);
        }
        (name, title)
    }
}

/// The window in front is one that Alt+Tab leaves out, as the sheet over the screen of a program that takes screenshots. Films and games are none.
fn tool() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{GWL_EXSTYLE, GetForegroundWindow, GetWindowLongPtrW, WS_EX_TOOLWINDOW};
    unsafe { GetWindowLongPtrW(GetForegroundWindow(), GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW != 0 }
}

/// A part of Windows itself, which may cover the whole screen for a moment: Alt+Tab, all windows at once, Start, a screenshot being cut out.
/// Also when Windows does not say whose window it is: between two windows, and on the lock screen.
fn shell(exe: &str) -> bool {
    let name = exe.rsplit(['\\', '/']).next().unwrap_or_default().to_lowercase();
    name.is_empty() || ["explorer.exe", "startmenuexperiencehost.exe", "searchhost.exe", "searchapp.exe", "shellexperiencehost.exe", "shellhost.exe", "lockapp.exe", "logonui.exe", "screenclippinghost.exe", "snippingtool.exe", "textinputhost.exe", "consent.exe", "gamebar.exe", "widgets.exe"].contains(&name.as_str())
}

/// True when the foreground window covers its whole monitor, like a game or a film: no live typing there. Not for a moment of Windows itself,
/// such as Alt+Tab.
pub fn fullscreen() -> bool {
    use windows::Win32::Foundation::{HWND, RECT};
    use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST};
    use windows::Win32::UI::WindowsAndMessaging::{GetClassNameW, GetWindowRect, IsZoomed};
    unsafe {
        let w = HWND(GetForegroundWindow());
        let mut class = [0u16; 32];
        let n = GetClassNameW(w, &mut class).max(0) as usize;
        // The desktop covers the monitor too.
        // A maximized window's frame reaches 12 px past the monitor (Claude at -12,-12 on 2880x1800): not full screen.
        if matches!(String::from_utf16_lossy(&class[..n]).as_str(), "Progman" | "WorkerW") || IsZoomed(w).as_bool() {
            return false;
        }
        let mut r = RECT::default();
        let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        if GetWindowRect(w, &mut r).is_err() || !GetMonitorInfoW(MonitorFromWindow(w, MONITOR_DEFAULTTONEAREST), &mut mi).as_bool() {
            return false;
        }
        let m = mi.rcMonitor;
        r.left <= m.left && r.top <= m.top && r.right >= m.right && r.bottom >= m.bottom && !tool() && !shell(&crate::pc::files::front_exe())
    }
}

/// Puts the text on the clipboard and leaves it there, for the user to paste.
pub fn copy(text: &str) -> Result<(), String> {
    if !open() {
        return Err("clipboard is busy".into());
    }
    let wide: Vec<u16> = text.encode_utf16().chain([0]).collect();
    unsafe {
        EmptyClipboard();
        let h = GlobalAlloc(GMEM_MOVEABLE, wide.len() * 2);
        let p = if h.is_null() { h } else { GlobalLock(h) };
        let mut ok = false;
        if !p.is_null() {
            std::ptr::copy_nonoverlapping(wide.as_ptr(), p as *mut u16, wide.len());
            GlobalUnlock(h);
            ok = !SetClipboardData(CF_UNICODETEXT as u32, h as HANDLE).is_null();
        }
        CloseClipboard();
        if ok { Ok(()) } else { Err("could not copy the text".into()) }
    }
}

/// The clipboard can be held by another app for a moment.
fn open() -> bool {
    for _ in 0..20 {
        if unsafe { OpenClipboard(std::ptr::null_mut()) } != 0 {
            return true;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    false
}

fn key(vk: u16, up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: vk, wScan: 0, dwFlags: if up { KEYEVENTF_KEYUP } else { 0 }, time: 0, dwExtraInfo: 0 } },
    }
}

/// Pastes the text. Ok(false): Ctrl+V could not reach the window (an admin window), so the text stays on the clipboard to paste.
pub fn paste(text: &str) -> Result<bool, String> {
    // Ctrl+V with Alt still down would be Ctrl+Alt+V: wait up to 0.5 s for Alt to come up.
    let t = Instant::now();
    while unsafe { GetAsyncKeyState(VK_MENU as i32) } < 0 && t.elapsed() < Duration::from_millis(500) {
        std::thread::sleep(Duration::from_millis(10));
    }
    copy(text)?;
    // Only now, as the window may change during the wait above.
    if blocked() {
        return Ok(false);
    }
    let keys = [key(VK_CONTROL, false), key(VK_V, false), key(VK_V, true), key(VK_CONTROL, true)];
    let sent = unsafe { SendInput(keys.len() as u32, keys.as_ptr(), size_of::<INPUT>() as i32) };
    Ok(sent as usize == keys.len())
}

#[cfg(test)]
mod tests {
    #[test]
    fn alt_tab_is_no_game() {
        use super::shell;
        assert!(shell(r"C:\Windows\explorer.exe") && shell(r"C:\Windows\SystemApps\X\StartMenuExperienceHost.exe") && !shell(r"C:\Games\explorer\game.exe") && shell(""));
    }

    #[test]
    fn this_process_is_not_admin() {
        // Tests run from a normal shell; an elevated run would make this fail, not the code.
        assert!(!super::elevated(unsafe { windows_sys::Win32::System::Threading::GetCurrentProcess() }));
    }
}
