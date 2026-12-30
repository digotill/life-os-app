//! The window process says something: it hands the note to the pill's window, which the background process owns, with
//! `WM_COPYDATA`. No file and no thread. With no background process nothing happens, and the page is told so.

use super::note::{Kind, Note, Open};
use serde_json::{json, Value};
use windows_sys::Win32::Foundation::HWND;

/// Marks a message as one of ours.
const MARK: usize = 0x4c69_6665;
/// A page plans a rest or a focus session, nothing further away.
const FAR_MS: u64 = 24 * 3_600_000;

/// A page of the app, or the bell. The window looks it up in its own list of pages before it goes there. A day of the calendar can follow.
pub fn is_page(p: &str) -> bool {
    let p = p.split_once("?day=").filter(|(_, day)| crate::home::ymd(day).is_some()).map_or(p, |(page, _)| page);
    p == "bell" || (p.len() <= 60 && p.starts_with('/') && !p.contains("//") && p.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "/-".contains(c)))
}

/// A note as the page or the other process sent it. Nothing but known kinds, short words and a page gets through.
pub(crate) fn check(v: &Value, now: u64) -> Option<Note> {
    let words = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or_default();
    let short = |k: &str| words(k).chars().count() <= 200 && !words(k).chars().any(char::is_control);
    if words("topic").is_empty() || words("title").trim().is_empty() || !["topic", "title", "line"].iter().all(|k| short(k)) { return None; }
    let at = v.get("at").and_then(Value::as_u64);
    if at.is_some_and(|at| at > now + FAR_MS) { return None; }
    let open = match words("page") { "" => Open::Nothing, p if is_page(p) => Open::Page(p.into()), _ => return None };
    let from = v.get("from").and_then(Value::as_u64).and_then(|p| u32::try_from(p).ok());
    Some(Note { line: words("line").into(), open, at, from, ..Note::new(Kind::from_name(words("kind"))?, words("topic"), words("title")) })
}

/// In the background process: a message came in. True when it was a note, or takes one back.
pub(super) fn receive(mark: usize, bytes: &[u8]) -> bool {
    if mark != MARK { return false; }
    let Ok(v) = serde_json::from_slice::<Value>(bytes) else { return false };
    if let Some(topic) = v.get("unsay").and_then(Value::as_str) {
        super::send(super::PillEvent::Unsay(topic.into()));
        return true;
    }
    if let Some(name) = v.get("hear").and_then(Value::as_str) { return crate::dictation::ear::hear(name); }
    if let Some(name) = v.get("dump").and_then(Value::as_str) { return crate::dictation::flow::hear(name); }
    if let Some(what) = v.get("clock").and_then(Value::as_str) { return crate::clock::ring::hear(what); }
    // The switch in Settings put the helper above Start there, or took it away. Its start takes a moment, so not on this thread.
    if v == json!({ "over": true }) {
        std::thread::spawn(|| { super::over::begin(); super::send(super::PillEvent::Settings); });
        return true;
    }
    // End, on Life OS' own row in PC > Activity.
    if v == json!({ "quit": true }) { return crate::quit(); }
    let Some(n) = check(&v, super::unix_ms()) else { return false };
    super::note(n);
    true
}

/// The program file a process runs from.
pub(crate) fn exe_of(pid: u32) -> Option<std::path::PathBuf> {
    use windows_sys::Win32::{Foundation::CloseHandle, System::Threading::*};
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() { return None; }
        let (mut buf, mut len) = ([0u16; 1024], 1024u32);
        let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(h);
        (ok != 0).then(|| String::from_utf16_lossy(&buf[..len as usize]).into())
    }
}

/// The pill of this very program. A test build never writes on the pill of the installed one.
fn pill() -> Option<HWND> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowExW, GetWindowThreadProcessId};
    let class: Vec<u16> = "LifeOSDesktop.Pill\0".encode_utf16().collect();
    let me = std::env::current_exe().ok()?.canonicalize().ok()?;
    let mut w: HWND = std::ptr::null_mut();
    loop {
        w = unsafe { FindWindowExW(std::ptr::null_mut(), w, class.as_ptr(), std::ptr::null()) };
        if w.is_null() { return None; }
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(w, &mut pid) };
        if exe_of(pid).and_then(|e| e.canonicalize().ok()).is_some_and(|e| e == me) { return Some(w); }
    }
}

/// The process that holds the pill of this very program.
pub(crate) fn background() -> Option<u32> {
    let mut pid = 0;
    unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId(pill()?, &mut pid) };
    Some(pid)
}

pub(crate) fn post(v: &Value) -> bool {
    use windows_sys::Win32::{System::DataExchange::COPYDATASTRUCT, UI::WindowsAndMessaging::{SendMessageTimeoutW, SMTO_ABORTIFHUNG, WM_COPYDATA}};
    let Some(w) = pill() else { return false };
    let bytes = v.to_string().into_bytes();
    let data = COPYDATASTRUCT { dwData: MARK, cbData: bytes.len() as u32, lpData: bytes.as_ptr() as _ };
    let mut taken = 0;
    unsafe { SendMessageTimeoutW(w, WM_COPYDATA, 0, &data as *const _ as isize, SMTO_ABORTIFHUNG, 1000, &mut taken) != 0 && taken == 1 }
}

/// What goes to the background process. A note goes when its window (`from`) closes. A timer of Cook view goes on without it:
/// the food burns all the same.
fn sent(note: &Value) -> Value {
    let mut v = json!({});
    if !note.get("topic").and_then(Value::as_str).is_some_and(|t| t.starts_with("cook-")) { v["from"] = std::process::id().into(); }
    for k in ["kind", "topic", "title", "line", "page", "at"] { v[k] = note.get(k).cloned().unwrap_or_default(); }
    v
}

/// A page says something on the pill: `{ kind, topic, title, line?, page?, at? }`, `at` in Unix milliseconds. False when
/// no pill took it, so the page can say it itself.
#[tauri::command(async)]
pub fn pill_say(note: Value) -> Result<bool, String> {
    if check(&note, super::unix_ms()).is_none() { return Err("Not a note the pill can say".into()); }
    Ok(post(&sent(&note)))
}

/// Takes back a note that is planned, waits or shows.
#[tauri::command(async)]
pub fn pill_unsay(topic: String) -> bool { topic.len() <= 800 && post(&json!({ "unsay": topic })) }

/// The page a click on the pill asked for; the window takes it once.
static GO: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

/// Keeps the page after `--go`, from this program's own arguments or from a second start of it.
pub fn keep_page(args: impl IntoIterator<Item = String>) {
    let mut args = args.into_iter().skip_while(|a| a != "--go").skip(1);
    if let Some(p) = args.next().filter(|p| is_page(p)) { *GO.lock().unwrap_or_else(|e| e.into_inner()) = p; }
}

#[tauri::command]
pub fn pill_page() -> String { std::mem::take(&mut *GO.lock().unwrap_or_else(|e| e.into_inner())) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_known_kinds_short_words_and_pages_get_through() {
        let now = 1_000_000;
        let ok = json!({ "kind": "timer", "topic": "focus", "title": "Focus done", "line": "25 minutes", "page": "/plan/focus", "at": now + 60_000 });
        let n = check(&ok, now).unwrap();
        assert_eq!((n.kind, n.open, n.at, n.answer, n.passes), (Kind::Timer, Open::Page("/plan/focus".into()), Some(now + 60_000), false, false));
        for (k, bad) in [
            ("kind", json!("volume")), ("kind", json!(null)), ("topic", json!("")), ("title", json!(" ")), ("title", json!("a\nb")), ("line", json!("x".repeat(201))),
            ("page", json!(r"C:\Windows\notepad.exe")), ("page", json!("//evil.com")), ("page", json!("https://evil.com")), ("page", json!("/a/../b")), ("page", json!("calendar")), ("at", json!(now + FAR_MS + 1)),
        ] {
            let mut v = ok.clone();
            v[k] = bad;
            assert!(check(&v, now).is_none(), "{v}");
        }
        assert!(!receive(7, ok.to_string().as_bytes()) && !receive(MARK, b"{ half") && !receive(MARK, b"{}") && !receive(MARK, br#"{"hear":"../../x"}"#));
    }

    #[test]
    fn a_cooking_timer_outlives_its_window() {
        let from = |topic: &str| check(&sent(&json!({ "kind": "timer", "topic": topic, "title": "Pasta: 8 minutes over" })), 1).unwrap().from;
        assert_eq!((from("cook-1-0"), from("rest")), (None, Some(std::process::id())));
    }

    #[test]
    fn a_page_to_open_is_taken_once() {
        let args = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        keep_page(args(&["life-os.exe", "--ui"]));
        assert_eq!(pill_page(), "");
        keep_page(args(&["life-os.exe", "--ui", "--go", "/calendar/week"]));
        keep_page(args(&["life-os.exe", "--ui", "--go", "file:///c:/x"]));
        assert_eq!((pill_page().as_str(), pill_page().as_str()), ("/calendar/week", ""));
        assert!(is_page("/calendar/day?day=2026-12-28") && !is_page("/calendar/day?day=//evil.com") && !is_page("/calendar/day?new=1"));
    }
}
