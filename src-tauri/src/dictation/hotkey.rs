//! Alt+Space through a low-level keyboard hook on its own thread.
//! Hold to talk (release ends), or tap under 300 ms to start; then only Alt+Space ends it, so he can type while he talks.
//! Esc cancels, but not a tapped one of over a minute: nobody throws away half an hour with a key meant for another window.
//! The hook proc only updates a small state machine and posts to a channel: it never blocks.

use std::cell::RefCell;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::Sender;
use std::time::Instant;

use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VK_ESCAPE, VK_LMENU, VK_MENU, VK_RETURN,
    VK_RMENU, VK_SHIFT, VK_SPACE,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetMessageW, SetWindowsHookExW, HC_ACTION, KBDLLHOOKSTRUCT, LLKHF_ALTDOWN, LLKHF_INJECTED, MSG, WH_KEYBOARD_LL, WM_KEYDOWN,
    WM_SYSKEYDOWN,
};

use crate::pill::{self, PillEvent};

/// What the dictation thread is told.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cmd {
    /// Key down, with the moment the hook saw it.
    Start(Instant),
    Stop,
    Cancel,
}

const TAP_MS: u32 = 300;
/// A tapped dictation longer than this is no longer cancelled by Esc: the key goes to the app.
const LONG_MS: u32 = 60_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Idle,
    /// Keys down since `at` (ms); hold or tap is decided on release.
    Pressed { at: u32 },
    /// A tap started it at `at`; the next Alt+Space ends it.
    Latched { at: u32 },
}

/// The keys the hook looks at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Space,
    Alt,
    Esc,
}

/// What the hook does with one key event.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Act {
    /// Sent to the dictation thread.
    pub cmd: Option<Cmd>,
    /// The app under the keys never sees this event.
    pub swallow: bool,
    /// Alt is down with this press: send an unused key, so releasing Alt does not open the menu bar.
    pub mask: bool,
}

/// The hold and tap logic, free of Windows so it can be tested.
#[derive(Debug)]
pub struct Machine {
    state: State,
    /// Space went down as our key and is not up yet: its repeats and its release are swallowed.
    space_held: bool,
}

impl Machine {
    pub const fn new() -> Self {
        Self { state: State::Idle, space_held: false }
    }

    pub fn active(&self) -> bool {
        self.state != State::Idle
    }

    /// The dictation thread did not start or ended on its own: back to idle. A held Space stays ours until it is up.
    pub fn reset(&mut self) {
        self.state = State::Idle;
    }

    /// One key event. `alt`: Alt is down; `t`: the event time in ms.
    pub fn key(&mut self, key: Key, down: bool, alt: bool, t: u32) -> Act {
        let swallow = |cmd| Act { cmd, swallow: true, mask: false };
        match (key, down) {
            // Auto-repeat of a Space we took.
            (Key::Space, true) if self.space_held => swallow(None),
            (Key::Space, true) if alt => {
                self.space_held = true;
                let cmd = match self.state {
                    State::Idle => {
                        self.state = State::Pressed { at: t };
                        Some(Cmd::Start(Instant::now()))
                    }
                    State::Latched { .. } => {
                        self.state = State::Idle;
                        Some(Cmd::Stop)
                    }
                    State::Pressed { .. } => None,
                };
                Act { cmd, swallow: true, mask: true }
            }
            (Key::Space, false) if self.space_held => {
                self.space_held = false;
                swallow(self.up(t))
            }
            (Key::Alt, false) => Act { cmd: self.up(t), ..Act::default() },
            (Key::Esc, true) if self.active() && !matches!(self.state, State::Latched { at } if t.wrapping_sub(at) > LONG_MS) => {
                self.state = State::Idle;
                swallow(Some(Cmd::Cancel))
            }
            _ => Act::default(),
        }
    }

    /// Space or Alt went up: under 300 ms latches, longer ends the hold.
    fn up(&mut self, t: u32) -> Option<Cmd> {
        match self.state {
            State::Pressed { at } if t.wrapping_sub(at) < TAP_MS => {
                self.state = State::Latched { at };
                None
            }
            State::Pressed { .. } => {
                self.state = State::Idle;
                Some(Cmd::Stop)
            }
            _ => None,
        }
    }
}

static TX: OnceLock<Sender<super::Msg>> = OnceLock::new();

/// Set by the dictation thread when a dictation failed to start, so a tap does not stay latched.
pub static RESET: AtomicBool = AtomicBool::new(false);

/// Shift was down with Alt+Space: this dictation is a Life OS command (capture.rs), not text to paste.
pub static CAPTURE: AtomicBool = AtomicBool::new(false);

/// Set by the dictation thread while it loads the model or finishes a dictation: a key down then waits in the queue,
/// so the pill waits for the mic instead of showing "Listening" while nothing listens.
pub static BUSY: AtomicBool = AtomicBool::new(false);

thread_local! {
    static HOOK: RefCell<Machine> = const { RefCell::new(Machine::new()) };
}

/// Sends an unused key, so the Alt press is not seen alone and its release does not open the menu bar.
fn mask_alt() {
    let key = |flags| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: 0xE8, wScan: 0, dwFlags: flags, time: 0, dwExtraInfo: 0 } },
    };
    let inputs = [key(0), key(KEYEVENTF_KEYUP)];
    unsafe { SendInput(2, inputs.as_ptr(), size_of::<INPUT>() as i32) };
}

fn held(vk: u16) -> bool {
    unsafe { GetAsyncKeyState(vk as i32) < 0 }
}

unsafe extern "system" fn proc(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if RESET.swap(false, Relaxed) {
        HOOK.with_borrow_mut(Machine::reset);
    }
    if code == HC_ACTION as i32 {
        let k = unsafe { &*(lp as *const KBDLLHOOKSTRUCT) };
        // The pill asks about something Claude understood: the next Enter does it, Esc skips it.
        let down = wp == WM_KEYDOWN as usize || wp == WM_SYSKEYDOWN as usize;
        if down && k.flags & LLKHF_INJECTED == 0 && matches!(k.vkCode as u16, VK_RETURN | VK_ESCAPE) && crate::capture::WAITING.swap(false, Relaxed) {
            if let Some(tx) = TX.get() {
                let _ = tx.send(super::Msg::Answer(k.vkCode as u16 == VK_RETURN));
            }
            return 1;
        }
        let key = match k.vkCode as u16 {
            VK_SPACE => Some(Key::Space),
            VK_MENU | VK_LMENU | VK_RMENU => Some(Key::Alt),
            VK_ESCAPE => Some(Key::Esc),
            _ => None,
        };
        if let Some(key) = key && k.flags & LLKHF_INJECTED == 0 {
            let alt = k.flags & LLKHF_ALTDOWN != 0;
            // SendInput and the sends run after the borrow ends, never inside it.
            let act = HOOK.with_borrow_mut(|m| m.key(key, down, alt, k.time));
            if act.mask {
                mask_alt();
            }
            if let Some(c) = act.cmd {
                if matches!(c, Cmd::Start(_)) {
                    CAPTURE.store(held(VK_SHIFT), Relaxed);
                }
                if !TX.get().is_some_and(|tx| tx.send(super::Msg::Key(c)).is_ok()) {
                    HOOK.with_borrow_mut(Machine::reset); // the dictation thread is gone: never latch
                } else if matches!(c, Cmd::Start(_)) && !BUSY.load(Relaxed) {
                    pill::send(PillEvent::Listening { level: 0.0 }); // the pill shows at once, before the mic is open
                }
            }
            if act.swallow {
                return 1;
            }
        }
    }
    unsafe { CallNextHookEx(std::ptr::null_mut(), code, wp, lp) }
}

/// Installs the hook on its own thread; key events go to `tx`.
pub fn start(tx: Sender<super::Msg>) {
    let _ = TX.set(tx);
    std::thread::Builder::new()
        .name("dictation-hook".into())
        .spawn(|| unsafe {
            // Every key of the PC waits for this thread, those of the volume too.
            pill::quick();
            let h = SetWindowsHookExW(WH_KEYBOARD_LL, Some(proc), std::ptr::null_mut(), 0);
            if h.is_null() {
                super::log("could not install the keyboard hook");
                return;
            }
            // The hook runs inside this message loop; it waits in GetMessage, so idle costs nothing.
            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {}
        })
        .expect("hook thread");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Plays key events, as the hook sees them, and returns what each did.
    /// Each step: (key, down, alt, time in ms).
    fn play(m: &mut Machine, steps: &[(Key, bool, bool, u32)]) -> Vec<(Option<&'static str>, bool)> {
        steps
            .iter()
            .map(|&(k, d, a, t)| {
                let act = m.key(k, d, a, t);
                let cmd = act.cmd.map(|c| match c {
                    Cmd::Start(_) => "start",
                    Cmd::Stop => "stop",
                    Cmd::Cancel => "cancel",
                });
                (cmd, act.swallow)
            })
            .collect()
    }

    use Key::*;
    const PASS: (Option<&str>, bool) = (None, false);
    const EAT: (Option<&str>, bool) = (None, true);

    #[test]
    fn hold_ends_on_release() {
        let mut m = Machine::new();
        let out = play(&mut m, &[(Alt, true, true, 0), (Space, true, true, 10), (Space, true, true, 500), (Space, true, true, 530), (Space, false, true, 1500), (Alt, false, false, 1600)]);
        assert_eq!(out, [PASS, (Some("start"), true), EAT, EAT, (Some("stop"), true), PASS]);
        assert!(!m.active());
        // Only the first Alt+Space press masks Alt.
        let mut m = Machine::new();
        assert!(m.key(Space, true, true, 0).mask);
        assert!(!m.key(Space, true, true, 40).mask);
    }

    #[test]
    fn hold_ends_when_alt_goes_up_first() {
        let mut m = Machine::new();
        let out = play(&mut m, &[(Space, true, true, 0), (Alt, false, false, 900), (Space, true, false, 930), (Space, false, false, 990)]);
        // The Space repeats after Alt is up are swallowed.
        assert_eq!(out, [(Some("start"), true), (Some("stop"), false), EAT, EAT]);
        assert!(!m.active());
    }

    #[test]
    fn space_alone_never_ends_a_tapped_one() {
        let mut m = Machine::new();
        play(&mut m, &[(Alt, true, true, 0), (Space, true, true, 10), (Space, false, true, 120), (Alt, false, false, 150)]);
        // He writes in another window meanwhile: each Space is his, soon after the tap and half an hour later.
        for t in [2_000, 1_800_000] { assert_eq!(play(&mut m, &[(Space, true, false, t), (Space, false, false, t + 50)]), [PASS, PASS]); }
        assert!(m.active());
        assert_eq!(play(&mut m, &[(Space, true, true, 1_900_000)]), [(Some("stop"), true)]);
    }

    #[test]
    fn escape_does_not_throw_a_long_one_away() {
        let mut m = Machine::new();
        play(&mut m, &[(Space, true, true, 0), (Space, false, true, 100), (Alt, false, false, 120)]);
        assert_eq!(play(&mut m, &[(Esc, true, false, 61_000), (Esc, false, false, 61_050)]), [PASS, PASS]);
        assert!(m.active());
        // One that is held is still cancelled: the hand is on the keys.
        let mut m = Machine::new();
        assert_eq!(play(&mut m, &[(Space, true, true, 0), (Esc, true, true, 90_000)]), [(Some("start"), true), (Some("cancel"), true)]);
    }

    #[test]
    fn tap_then_alt_space_ends() {
        let mut m = Machine::new();
        let out = play(&mut m, &[
            (Space, true, true, 0),
            (Space, false, true, 100),
            (Alt, false, false, 130),
            (Alt, true, true, 4000),
            (Space, true, true, 4050),
            (Space, false, true, 4100),
            (Alt, false, false, 4150),
        ]);
        assert_eq!(out, [(Some("start"), true), EAT, PASS, PASS, (Some("stop"), true), EAT, PASS]);
        assert!(!m.active());
    }

    #[test]
    fn tap_when_alt_goes_up_first_latches() {
        let mut m = Machine::new();
        // Alt up at 100 ms latches; Space still down repeats without Alt: swallowed, still listening.
        let out = play(&mut m, &[(Space, true, true, 0), (Alt, false, false, 100), (Space, true, false, 600), (Space, false, false, 700)]);
        assert_eq!(out, [(Some("start"), true), PASS, EAT, EAT]);
        assert!(m.active());
        assert_eq!(play(&mut m, &[(Space, true, true, 3000)]), [(Some("stop"), true)]);
    }

    #[test]
    fn escape_cancels() {
        let mut m = Machine::new();
        assert_eq!(play(&mut m, &[(Esc, true, false, 0), (Esc, false, false, 50)]), [PASS, PASS]);
        // While held.
        let out = play(&mut m, &[(Space, true, true, 100), (Esc, true, true, 800), (Esc, false, true, 850), (Space, false, true, 900)]);
        assert_eq!(out, [(Some("start"), true), (Some("cancel"), true), PASS, EAT]);
        assert!(!m.active());
        // After a tap.
        let out = play(&mut m, &[(Space, true, true, 2000), (Space, false, true, 2100), (Alt, false, false, 2150), (Esc, true, false, 4000)]);
        assert_eq!(out, [(Some("start"), true), EAT, PASS, (Some("cancel"), true)]);
        assert!(!m.active());
    }

    #[test]
    fn space_when_not_dictating_passes() {
        let mut m = Machine::new();
        let out = play(&mut m, &[(Space, true, false, 0), (Space, true, false, 500), (Space, false, false, 600), (Alt, false, false, 700)]);
        assert_eq!(out, [PASS, PASS, PASS, PASS]);
        assert!(!m.active());
    }

    #[test]
    fn rapid_taps_alternate() {
        let mut m = Machine::new();
        let mut cmds = Vec::new();
        for i in 0..6 {
            let t = i * 90;
            cmds.extend(play(&mut m, &[(Space, true, true, t), (Space, false, true, t + 40)]).into_iter().filter_map(|(c, _)| c));
        }
        assert_eq!(cmds, ["start", "stop", "start", "stop", "start", "stop"]);
        assert!(!m.active());
    }

    #[test]
    fn reset_after_a_failed_start() {
        let mut m = Machine::new();
        // A tap latches, then the dictation thread could not start.
        play(&mut m, &[(Space, true, true, 0), (Space, false, true, 100), (Alt, false, false, 120)]);
        assert!(m.active());
        m.reset();
        // Space and Esc go to the app again, and the next Alt+Space starts.
        assert_eq!(play(&mut m, &[(Space, true, false, 2000), (Space, false, false, 2050), (Esc, true, false, 2100)]), [PASS, PASS, PASS]);
        assert_eq!(play(&mut m, &[(Space, true, true, 3000)]), [(Some("start"), true)]);
        // Reset while Space is still held: its repeats and release stay swallowed and end nothing.
        m.reset();
        assert_eq!(play(&mut m, &[(Space, true, true, 3100), (Space, false, true, 3150), (Alt, false, false, 3200)]), [EAT, EAT, PASS]);
        assert!(!m.active());
    }

    #[test]
    fn tick_wraps() {
        let mut m = Machine::new();
        m.key(Space, true, true, u32::MAX - 50);
        // 151 ms across the wrap is a tap.
        assert_eq!(m.key(Space, false, true, 100).cmd, None);
        assert!(m.active());
    }
}
