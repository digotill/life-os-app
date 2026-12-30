//! A keyboard hook that stays. Windows takes a hook away, without a word, when it answered too late a few times: with all cores busy, or as the
//! PC wakes up. The volume keys then went to Windows and Alt+Space to nobody, until the next start of Life OS. Nothing can ask whether a hook
//! is still there, so each is set anew every few seconds, and at once when a key was seen to go past.

use std::sync::Mutex;
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::*;

const EVERY_MS: u32 = 10_000;
/// To the thread of a hook: set it anew now.
const NOW: u32 = WM_APP + 1;

static THREADS: Mutex<Vec<u32>> = Mutex::new(Vec::new());

/// Keeps `proc` on all keys of the PC, on this thread, for good. The thread waits in between.
pub fn hold(proc: unsafe extern "system" fn(i32, WPARAM, LPARAM) -> windows::Win32::Foundation::LRESULT) {
    let set = || unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(proc), GetModuleHandleW(None).ok().map(Into::into), 0) }.inspect_err(|e| eprintln!("hook: {e}")).ok();
    crate::pill::quick();
    let mut hook = set();
    THREADS.lock().unwrap_or_else(|e| e.into_inner()).push(unsafe { GetCurrentThreadId() });
    unsafe {
        SetTimer(None, 0, EVERY_MS, None);
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            if !matches!(msg.message, WM_TIMER | NOW) { continue; }
            // The new one first. No key is heard between the two calls, as this thread hears keys only while it waits above.
            let Some(new) = set() else { continue };
            if let Some(old) = hook.replace(new) { let _ = UnhookWindowsHookEx(old); }
        }
    }
}

/// A key went past Life OS.
pub fn again() {
    for t in THREADS.lock().unwrap_or_else(|e| e.into_inner()).iter() { let _ = unsafe { PostThreadMessageW(*t, NOW, WPARAM(0), LPARAM(0)) }; }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
    use std::time::Duration;
    use windows::Win32::UI::Input::KeyboardAndMouse::*;

    static HEARD: AtomicU32 = AtomicU32::new(0);
    /// A key that no keyboard has and no program knows.
    const NOBODY: u16 = 0xE9;

    unsafe extern "system" fn ear(code: i32, wp: WPARAM, lp: LPARAM) -> windows::Win32::Foundation::LRESULT {
        if code == HC_ACTION as i32 && unsafe { (*(lp.0 as *const KBDLLHOOKSTRUCT)).vkCode } == NOBODY as u32 { HEARD.fetch_add(1, Relaxed); }
        unsafe { CallNextHookEx(None, code, wp, lp) }
    }

    #[test]
    fn a_hook_set_anew_hears_each_key_once() {
        std::thread::spawn(|| hold(ear));
        std::thread::sleep(Duration::from_millis(300));
        for round in 1..=3 {
            let key = |flags| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(NOBODY), dwFlags: flags, ..Default::default() } } };
            unsafe { SendInput(&[key(KEYBD_EVENT_FLAGS(0)), key(KEYEVENTF_KEYUP)], size_of::<INPUT>() as i32) };
            std::thread::sleep(Duration::from_millis(200));
            assert_eq!(HEARD.load(Relaxed), 2 * round, "down and up");
            again();
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}
