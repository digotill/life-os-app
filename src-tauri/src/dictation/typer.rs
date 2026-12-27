//! Live typing: a thread that types the dictation into the window that had focus at key down, letter by letter
//! with SendInput: real key presses for letters on the window's keyboard layout, Unicode packets for the rest.
//! Packets alone garbled under CPU load (the decoder on 8 threads): WinUI Notepad showed "eeeeeeeeee" for
//! //! "cliente de", even from a plain script at 30 ms a letter. Real keys typed right in the same test.
//! Each new target is reached by backspacing only the typed tail that differs, then typing the rest. Only the last
//! typed word of the open segment may change (`commit`): every earlier word is final, as rewriting words from seconds
//! ago looked wrong (the user). A pause starts a new segment that is never merged with the one before.
//! A fix sends its backspaces in one burst, then retypes at FIX a key with no word beat. Faster letters dropped
//! keys in Notepad: 15 ms ("o tnho" for "não tem"), 20 ms ("érie" for "série").
//! It stops for good once the window or the field with focus changes, and never touches the new one. When that same field
//! has the focus again before the dictation ends, with the typed text still right before the caret, the text is taken out.

use super::field::Field;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetKeyState, GetKeyboardLayout, MapVirtualKeyExW, SendInput, VkKeyScanExW, HKL, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT,
    KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, MAPVK_VK_TO_CHAR, MAPVK_VK_TO_VSC, VK_BACK, VK_CAPITAL, VK_CONTROL, VK_LMENU,
    VK_LWIN, VK_RETURN, VK_RMENU, VK_RWIN, VK_SHIFT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

/// Time per key. Windows 11 Notepad dropped letters and Shift at 12 ms a key, even idle; at 20 and 25 ms under
/// full CPU load it typed every letter, but one letter in 165 dropped in a real run at 25 ms. 30 ms is about
/// 33 letters a second, still more than twice as fast as speech.
const LETTER: Duration = Duration::from_millis(30);
/// The extra beat after a word, skipped when more than a second of typing waits.
const WORD: Duration = Duration::from_millis(20);
/// Time per key for a fix: backspaces and the letters that replace them.
const FIX: Duration = LETTER;

#[derive(Default)]
struct State {
    target: Vec<char>,
    typed: Vec<char>,
    /// Focus left the window or the field: nothing more is typed.
    lost: bool,
    /// The dictation ended: the thread exits once `typed` matches `target`.
    closing: bool,
    /// Esc: everything typed goes.
    erase: bool,
    /// Letters still to retype fast after a fix.
    fast: usize,
    plan: Plan,
}

pub struct Typer {
    s: Arc<(Mutex<State>, Condvar)>,
    thread: Option<std::thread::JoinHandle<()>>,
}

/// How typing ended.
#[derive(Debug, PartialEq, Eq)]
pub enum End {
    /// All of the target is in the window.
    Typed,
    /// Focus moved to another window or field first.
    Lost,
}

/// Letters to backspace and the text to type to get from `typed` to `target`.
pub fn diff(typed: &[char], target: &[char]) -> (usize, Vec<char>) {
    let keep = typed.iter().zip(target).take_while(|(a, b)| a == b).count();
    (typed.len() - keep, target[keep..].to_vec())
}

/// Words, each with the spaces or line breaks after it.
fn words(s: &[char]) -> Vec<&[char]> {
    let (mut out, mut start, mut i) = (Vec::new(), 0, 0);
    while i < s.len() {
        while i < s.len() && !s[i].is_whitespace() {
            i += 1;
        }
        while i < s.len() && s[i].is_whitespace() {
            i += 1;
        }
        out.push(&s[start..i]);
        start = i;
    }
    out
}

/// A word without its trailing space, lower case, for matching.
fn bare(w: &[char]) -> String {
    w.iter().collect::<String>().trim_end().to_lowercase()
}

/// A word without its trailing space and punctuation: "report." and "report" are the same word.
fn core(w: &[char]) -> String {
    bare(w).trim_end_matches(MARKS).to_string()
}

const MARKS: [char; 5] = ['.', ',', '?', '!', ':'];

/// The hypothesis word, when it is the typed word plus a punctuation mark ("full stop" after "report").
fn marked<'a>(typed: &'a [char], hyp: &'a [char]) -> Option<&'a [char]> {
    (core(typed) == core(hyp) && bare(hyp).ends_with(MARKS) && bare(typed) != bare(hyp)).then_some(hyp)
}

/// The segment text with every typed word kept except the last, which the hypothesis may rewrite. The hypothesis
/// is lined up by the words around the last typed one (a decode can add or drop a word earlier: "quando eu não"
/// then "quando não"; by count alone a word was lost). A hypothesis that ends before the last typed word, or is empty,
/// changes nothing. The edit is then `diff(typed, result)`: at most the last word and its space backspaced.
/// One exception: a spoken mark ("full stop", "comma") may add its mark to the word before the last one, and may
/// take the place of the last word ("report full" then "report.").
pub fn commit(typed: &[char], hyp: &[char]) -> Vec<char> {
    let (tw, hw) = (words(typed), words(hyp));
    let Some(n) = tw.len().checked_sub(1) else { return hyp.to_vec() };
    if hw.is_empty() {
        return typed.to_vec();
    }
    let same = |a: &[char], b: &[char]| core(a) == core(b);
    // How many words match around place j of the hypothesis: the two before, and the last typed word itself.
    let score = |j: usize| -> usize {
        (1..=2).filter(|&k| k <= n && k <= j && same(tw[n - k], hw[j - k])).count() + hw.get(j).is_some_and(|h| same(tw[n], h)) as usize
    };
    // Past the end only when the hypothesis' last word took a mark: the last typed word was the spoken mark.
    let end = if n > 0 && marked(tw[n - 1], hw[hw.len() - 1]).is_some() { hw.len() } else { hw.len() - 1 };
    let at = (n.saturating_sub(3)..=(n + 3).min(end)).max_by_key(|&j| (score(j), std::cmp::Reverse(j.abs_diff(n))));
    let Some(j) = at else { return typed.to_vec() };
    if j < n && score(j) == 0 {
        return typed.to_vec();
    }
    let prev = if n > 0 && j > 0 { marked(tw[n - 1], hw[j - 1]) } else { None };
    match prev {
        Some(p) => [tw[..n - 1].concat(), p.to_vec(), hw[j..].concat()].concat(),
        None => [tw[..n].concat(), hw[j..].concat()].concat(),
    }
}

/// What the window should read: the text of finished segments is final, the open one follows `commit`.
#[derive(Default)]
struct Plan {
    target: Vec<char>,
    /// Where the open segment starts in `target`, and how many segments are finished.
    start: usize,
    closed: usize,
}

impl Plan {
    /// Takes every segment's cleaned text, finished ones first. A segment ends when a later one starts.
    fn update(&mut self, segs: &[String]) {
        for (i, s) in segs.iter().enumerate().skip(self.closed) {
            let hyp: Vec<char> = s.chars().collect();
            // The space between segments goes in with the first word of the next one, so none is left at the end.
            if !hyp.is_empty() && self.start == self.target.len() && self.start > 0 && !self.target[self.start - 1].is_whitespace() {
                self.target.push(' ');
                self.start += 1;
            }
            let seg = commit(&self.target[self.start..], &hyp);
            self.target.truncate(self.start);
            self.target.extend(seg);
            if i + 1 < segs.len() {
                (self.start, self.closed) = (self.target.len(), i + 1);
            }
        }
    }
}

/// Delay before the next key: LETTER, plus a beat after a word while the backlog is short.
fn delay(c: char, backlog: usize) -> Duration {
    let word = (c == ' ' || c == '\n') && LETTER * backlog as u32 <= Duration::from_secs(1);
    if word { LETTER + WORD } else { LETTER }
}

fn input(vk: u16, scan: u16, flags: u32) -> INPUT {
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: vk, wScan: scan, dwFlags: flags, time: 0, dwExtraInfo: 0 } } }
}

fn send(keys: &[INPUT]) {
    unsafe { SendInput(keys.len() as u32, keys.as_ptr(), size_of::<INPUT>() as i32) };
}

fn held(vk: u16) -> bool {
    unsafe { GetAsyncKeyState(vk as i32) < 0 }
}

/// While Alt+Space is held, Windows would read typed letters as Alt shortcuts. The hook already sent a masking key
/// with the press, so an Alt release sent here does not open the menu bar. The real release later is ignored.
fn release_alt() {
    if held(VK_LMENU) {
        send(&[input(VK_LMENU, 0, KEYEVENTF_KEYUP)]);
    }
    if held(VK_RMENU) {
        send(&[input(VK_RMENU, 0, KEYEVENTF_KEYUP | KEYEVENTF_EXTENDEDKEY)]);
    }
}

/// The key and Shift for a letter on the layout. None for letters that need AltGr or a dead key, or are not on it.
fn key_for(c: char, layout: HKL) -> Option<(u16, bool)> {
    let u = u16::try_from(c as u32).ok()?;
    let r = unsafe { VkKeyScanExW(u, layout) };
    if r == -1 || (r >> 8) & !1 != 0 {
        return None;
    }
    let vk = (r & 0xff) as u16;
    // A dead key (´ ~ ^ on the Portuguese layouts) would wait to join the next letter.
    if unsafe { MapVirtualKeyExW(vk as u32, MAPVK_VK_TO_CHAR, layout) } & 0x8000_0000 != 0 {
        return None;
    }
    let mut shift = (r >> 8) & 1 != 0;
    // Caps Lock flips the case of letters typed with real keys.
    if c.is_alphabetic() && unsafe { GetKeyState(VK_CAPITAL as i32) } & 1 != 0 {
        shift = !shift;
    }
    Some((vk, shift))
}

fn type_char(c: char, layout: HKL) {
    if let Some((vk, shift)) = key_for(c, layout) {
        let scan = unsafe { MapVirtualKeyExW(vk as u32, MAPVK_VK_TO_VSC, layout) } as u16;
        let mut keys = vec![input(vk, scan, 0), input(vk, scan, KEYEVENTF_KEYUP)];
        if shift {
            keys.insert(0, input(VK_SHIFT, 0, 0));
            keys.push(input(VK_SHIFT, 0, KEYEVENTF_KEYUP));
        }
        send(&keys);
        return;
    }
    if c == '\n' {
        // Shift+Enter: a new line in chat apps too, where Enter alone would send the message.
        send(&[input(VK_SHIFT, 0, 0), input(VK_RETURN, 0, 0), input(VK_RETURN, 0, KEYEVENTF_KEYUP), input(VK_SHIFT, 0, KEYEVENTF_KEYUP)]);
        return;
    }
    let mut buf = [0u16; 2];
    let keys: Vec<INPUT> = c
        .encode_utf16(&mut buf)
        .iter()
        .flat_map(|&u| [input(0, u, KEYEVENTF_UNICODE), input(0, u, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP)])
        .collect();
    send(&keys);
}

impl Typer {
    /// Starts typing into the foreground window as it is now.
    pub fn start() -> Typer {
        // The decoder's 8 threads starved the window being typed into, which then dropped keys ("eep" for "keep"
        // in Notepad under load). Below normal, the foreground app always gets the CPU first.
        unsafe {
            use windows_sys::Win32::System::Threading::{BELOW_NORMAL_PRIORITY_CLASS, GetCurrentProcess, SetPriorityClass};
            SetPriorityClass(GetCurrentProcess(), BELOW_NORMAL_PRIORITY_CLASS);
        }
        let s = Arc::new((Mutex::new(State::default()), Condvar::new()));
        let win = unsafe { GetForegroundWindow() };
        let layout = unsafe { GetKeyboardLayout(GetWindowThreadProcessId(win, std::ptr::null_mut())) } as usize;
        let win = win as usize;
        let shared = s.clone();
        let thread = std::thread::Builder::new().name("typer".into()).spawn(move || run(&shared, win, layout as HKL)).ok();
        Typer { s, thread }
    }

    /// The cleaned text of each segment so far, the open one last; typed words stay as they are, but the last.
    pub fn set(&self, segs: &[String]) {
        let (m, cv) = &*self.s;
        let mut st = m.lock().unwrap();
        st.plan.update(segs);
        st.target = st.plan.target.clone();
        cv.notify_all();
    }

    /// Types the final text, waits until it is in or focus moved, and ends the thread.
    pub fn finish(mut self, segs: &[String]) -> End {
        self.set(segs);
        self.close()
    }

    /// Esc: backspaces all this dictation typed, unless focus moved or the text before the caret is known to be other text.
    pub fn erase(mut self) {
        let (m, _) = &*self.s;
        let mut st = m.lock().unwrap();
        st.target.clear();
        st.erase = true;
        drop(st);
        self.close();
    }

    fn close(&mut self) -> End {
        let (m, cv) = &*self.s;
        let t0 = Instant::now();
        let behind = {
            let mut st = m.lock().unwrap();
            st.closing = true;
            let (back, add) = diff(&st.typed, &st.target);
            back + add.len()
        };
        cv.notify_all();
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
        let st = m.lock().unwrap();
        super::log(&format!("typer: {behind} keys behind at release, done {} ms later", t0.elapsed().as_millis()));
        if st.lost { End::Lost } else { End::Typed }
    }
}

impl Drop for Typer {
    fn drop(&mut self) {
        if self.thread.is_some() {
            self.close();
        }
    }
}

/// One burst: the user wants fixes fast. Notepad may drop a key under load; Chromium apps queue them all.
fn backspace(n: usize) {
    send(&std::iter::repeat_n([input(VK_BACK, 0, 0), input(VK_BACK, 0, KEYEVENTF_KEYUP)], n).flatten().collect::<Vec<_>>());
}

/// Focus left while typing. Until the dictation ends, waits for that same field to have the focus again, and takes the
/// typed text out there. Only when the app shows that the text is still right before the caret: else it stays.
fn take_back(mut st: std::sync::MutexGuard<State>, cv: &Condvar, field: &Field) {
    while !st.typed.is_empty() {
        // Ctrl or Win with Backspace would delete whole words.
        if ![VK_CONTROL, VK_LWIN, VK_RWIN].into_iter().any(held) && field.focused() {
            release_alt();
            if field.ends_with(&st.typed) == Some(true) && field.focused() {
                backspace(st.typed.len());
                st.typed.clear();
                super::log("back in the field: typed text taken out");
            }
        }
        if st.closing {
            return;
        }
        st = cv.wait_timeout(st, Duration::from_millis(100)).unwrap().0;
    }
}

fn run(s: &(Mutex<State>, Condvar), win: usize, layout: HKL) {
    // The 8 decoder threads in this process slowed the typer to about 15 keys a second, half its pace: text fell
    // 140 letters behind on fast talk (the user). Highest keeps it on time.
    unsafe {
        use windows_sys::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_HIGHEST};
        SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);
    }
    let (m, cv) = s;
    let mut field = Field::here(win as _);
    let mut st = m.lock().unwrap();
    // When the next key is due. Keys are paced by deadline, so time lost to a late wake-up is not lost again.
    let mut due = Instant::now();
    loop {
        let (back, add) = diff(&st.typed, &st.target);
        if back == 0 && add.is_empty() {
            if st.closing {
                return;
            }
            st = cv.wait(st).unwrap();
            due = due.max(Instant::now());
            continue;
        }
        // Keys go to the window with focus: never type into one the dictation did not start in.
        if st.typed.is_empty() {
            field.settle();
        }
        if !field.focused() {
            st.lost = true;
            super::log(&format!("typing stopped: focus moved to {}", super::paste::foreground().0)); // the app, not its title: that can be the subject of a mail
            take_back(st, cv, &field);
            return;
        }
        // The app may still be taking in the last keys, so it gets a moment to show them.
        if st.erase
            && (0..6).all(|i: u64| {
                std::thread::sleep(Duration::from_millis(40 * i.min(1)));
                field.ends_with(&st.typed) == Some(false)
            })
        {
            super::log("Esc: other text is before the caret, nothing taken out");
            return;
        }
        // Ctrl or Win held by the user would turn letters into shortcuts: wait for them, at most 2 s.
        drop(st);
        let t = Instant::now();
        while [VK_CONTROL, VK_LWIN, VK_RWIN].into_iter().any(held) && t.elapsed() < Duration::from_secs(2) {
            std::thread::sleep(Duration::from_millis(10));
        }
        release_alt();
        st = m.lock().unwrap();
        let (back, add) = diff(&st.typed, &st.target);
        let wait = if back > 0 {
            backspace(back);
            let n = st.typed.len() - back;
            st.typed.truncate(n);
            st.fast = back.min(add.len());
            FIX
        } else if let Some(&c) = add.first() {
            type_char(c, layout);
            st.typed.push(c);
            if st.fast > 0 {
                st.fast -= 1;
                FIX
            } else {
                delay(c, add.len())
            }
        } else {
            continue;
        };
        drop(st);
        due += wait;
        std::thread::sleep(due.saturating_duration_since(Instant::now()));
        st = m.lock().unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(s: &str) -> Vec<char> {
        s.chars().collect()
    }

    #[test]
    fn diff_backspaces_only_the_changed_tail() {
        assert_eq!(diff(&c(""), &c("hello")), (0, c("hello")));
        assert_eq!(diff(&c("hello"), &c("hello there")), (0, c(" there")));
        assert_eq!(diff(&c("hello there"), &c("hello, there")), (6, c(", there")));
        assert_eq!(diff(&c("não é"), &c("não está")), (1, c("está")));
        assert_eq!(diff(&c("abc"), &c("")), (3, c("")));
        assert_eq!(diff(&c("same"), &c("same")), (0, c("")));
    }

    /// The edit that turns `typed` into `commit(typed, hyp)`.
    fn edit(typed: &str, hyp: &str) -> (usize, String) {
        let (back, add) = diff(&c(typed), &commit(&c(typed), &c(hyp)));
        (back, add.into_iter().collect())
    }

    #[test]
    fn only_the_last_word_changes() {
        // The last word grows: delete it, retype it, add the new words.
        assert_eq!(edit("hello wor", "hello world how"), (0, "ld how".into()));
        // Earlier words stay as typed even when the decode changes its mind.
        assert_eq!(edit("one two three", "uno two tree four"), (4, "ree four".into()));
        // Nothing changes: only new words are added.
        assert_eq!(edit("one two ", "one two three"), (0, "three".into()));
        // Fewer words, or nothing: no edit.
        assert_eq!(edit("one two three", "one two"), (0, "".into()));
        assert_eq!(edit("one two", ""), (0, "".into()));
        // A word dropped before the last one: nothing after it is lost.
        assert_eq!(edit("a b c d", "a c d e"), (0, " e".into()));
        // Nothing typed yet: the whole hypothesis.
        assert_eq!(edit("", "first words"), (0, "first words".into()));
    }

    #[test]
    fn a_spoken_mark_reaches_the_word_before_the_last() {
        // "full" was typed, then "full stop" became a full stop on "report".
        assert_eq!(edit("i finished the report full", "i finished the report."), (5, ".".into()));
        assert_eq!(edit("i finished the report full", "i finished the report. then"), (5, ". then".into()));
        assert_eq!(edit("send it to leovanna comma", "send it to leovanna, and"), (6, ", and".into()));
        // A shorter decode with no mark still changes nothing.
        assert_eq!(edit("one two three", "one two"), (0, "".into()));
        // The mark never reaches further back.
        assert_eq!(edit("a b c d", "a. b c d"), (0, "".into()));
    }

    #[test]
    fn a_fix_never_backspaces_more_than_the_last_word() {
        for (typed, hyp) in [("a b c d e", "x y z q r s"), ("one two three", "uno dos tres cuatro"), ("a b c", "c b a")] {
            let last = typed.split(' ').next_back().unwrap().len() + 1;
            assert!(edit(typed, hyp).0 <= last, "{typed} -> {hyp}");
        }
    }

    fn type_all(p: &mut Plan, segs: &[&str]) -> String {
        p.update(&segs.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        p.target.iter().collect()
    }

    #[test]
    fn a_pause_starts_a_segment_that_is_never_merged() {
        let mut p = Plan::default();
        // the user starts a sentence and stops midway.
        assert_eq!(type_all(&mut p, &["i was going"]), "i was going");
        // The pause finishes it; the next speech is its own segment, and the old words stay put.
        assert_eq!(type_all(&mut p, &["i was going", "so anyway"]), "i was going so anyway");
        // A later decode of the old segment is ignored, and the new one may change its last word.
        assert_eq!(type_all(&mut p, &["I was going to", "so anyway the"]), "i was going so anyway the");
        assert_eq!(type_all(&mut p, &["x", "so anyway then"]), "i was going so anyway then");
        // An empty segment (noise, fillers) adds nothing, and a third one still starts clean.
        assert_eq!(type_all(&mut p, &["x", "so anyway then", "", "next one"]), "i was going so anyway then next one");
    }

    #[test]
    fn clean_up_applies_per_segment() {
        let r = super::super::text::Rules::parse("PR = pull request");
        let clean = |s: &str| super::super::text::clean(s, &r);
        let mut p = Plan::default();
        // "pull" is typed alone, then "pull request" arrives: the fix rewrites the last word.
        assert_eq!(type_all(&mut p, &[&clean("open a pull")]), "open a pull");
        assert_eq!(type_all(&mut p, &[&clean("open a pull request")]), "open a PR");
        // "pull" ends one segment and "request" starts the next: the typed word is not rewritten.
        let mut q = Plan::default();
        type_all(&mut q, &[&clean("open a pull")]);
        assert_eq!(type_all(&mut q, &[&clean("open a pull"), &clean("request now")]), "open a pull request now");
        // A filler in its own segment adds nothing.
        assert_eq!(type_all(&mut q, &[&clean("open a pull"), &clean("request now"), &clean("um")]), "open a pull request now");
    }

    #[test]
    fn delay_never_goes_under_a_safe_key_time() {
        assert_eq!(delay('a', 1), LETTER);
        assert_eq!(delay(' ', 1), LETTER + WORD);
        // A long backlog skips the word beat but never types faster than LETTER.
        assert_eq!(delay(' ', 400), LETTER);
        assert_eq!(delay('a', 1_000_000), LETTER);
    }
}
