//! What went wrong hard, one line each in `%LOCALAPPDATA%\LifeOSDesktop\crash.log`: a panic of any thread, an error of the page, a web
//! view that ended, and a last run that did not end by itself. A panic costs only the one thing that met it (fault.rs), so without
//! the line nobody would know of it. It holds no words of the user: all that stands in quotes is left out.
//! `<name>.running` beside it stands there while the window is open, with its page and memory. The next start finds it after a hard end.

use serde::{Deserialize, Serialize};
use std::{fs, io::Write, path::{Path, PathBuf}, sync::Mutex, time::{Duration, Instant}};
use tauri::Manager;

/// Over this size the older half goes.
const MOST: u64 = 256 << 10;
const FILE: &str = "crash.log";

fn dir() -> PathBuf { PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join("LifeOSDesktop") }

/// An error without what it quotes: a name, a typed word or a path is his own. No more than 240 letters.
fn clean(said: &str) -> String {
    let (mut out, mut c, mut was) = (String::new(), said.lines().next().unwrap_or("").chars().peekable(), ' ');
    while let Some(x) = c.next() {
        if out.chars().count() >= 240 { out.push('…'); break; }
        let end = match x { '"' | '`' => x, '“' => '”', '‘' => '’', '\'' if !was.is_alphanumeric() => '\'', _ => '\0' };
        let path = x.is_ascii_alphabetic() && !was.is_alphanumeric() && c.peek() == Some(&':') && matches!(c.clone().nth(1), Some('\\' | '/'));
        if end != '\0' {
            let mut in_it = String::new();
            let mut shut = false;
            while let Some(y) = c.next() { if y == '\\' && end == '"' { c.next(); } else if y == end { shut = true; break; } else { in_it.push(y); } }
            // `Option::unwrap()` is a name of Rust. An end that never comes hides the rest.
            let code = shut && x == '`' && in_it.len() < 60 && ["::", "()"].iter().any(|k| in_it.contains(k)) && in_it.chars().all(|y| y.is_ascii_alphanumeric() || "_:()<>".contains(y));
            out.push_str(if code { &in_it } else { "[…]" });
        } else if path {
            // A path can hold spaces, so it goes on to the next ": ", or to the end.
            let rest: String = c.clone().collect();
            let len = rest[1..].find(": ").map_or(rest.chars().count(), |i| rest[..i + 1].chars().count());
            for _ in 0..len { c.next(); }
            out.push_str("[a file]");
        } else if x.is_control() { out.push(' '); } else { out.push(x); }
        was = x;
    }
    out
}

/// Where in the code: a file name with a line. Anything else becomes nothing.
fn place(at: &str) -> String {
    let at = at.rsplit(['/', '\\', ' ', '(']).next().unwrap_or("").trim_end_matches(')');
    if at.len() <= 80 && at.rsplit(':').next().is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())) && at.chars().all(|c| c.is_ascii_alphanumeric() || "._-:[]+".contains(c)) { at.into() } else { String::new() }
}

fn note_in(dir: &Path, file: &str, line: &str) {
    let _ = fs::create_dir_all(dir);
    let p = dir.join(file);
    if fs::metadata(&p).is_ok_and(|m| m.len() > MOST) && let Ok(b) = fs::read(&p) {
        let half = &b[b.len() - (MOST / 2) as usize..];
        let from = half.iter().position(|x| *x == b'\n').map_or(0, |i| i + 1);
        let _ = fs::write(&p, &half[from..]);
    }
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(&p) {
        // One write, so the lines of two processes never mix.
        let _ = f.write_all(format!("{} {} {line}\n", chrono::Local::now().format("%Y-%m-%d %H:%M:%S"), env!("CARGO_PKG_VERSION")).as_bytes());
    }
}
fn note(line: &str) { note_to(FILE, line) }
/// A line in another small file beside it. Never a word of his.
pub(crate) fn note_to(file: &str, line: &str) { note_in(&dir(), file, line) }

/// First thing in every start of the program. `who` is the way it started.
pub fn listen(who: &str) {
    let (who, before) = (who.to_string(), std::panic::take_hook());
    std::panic::set_hook(Box::new(move |p| {
        note(&panicked(&who, std::thread::current().name(), p.location().map(|l| format!("{}:{}", l.file(), l.line())), p.payload_as_str().unwrap_or("")));
        before(p);
    }));
}
fn panicked(who: &str, thread: Option<&str>, at: Option<String>, said: &str) -> String {
    format!("{who}: panic in thread {} at {}: {}", clean(thread.unwrap_or("without a name")), place(&at.unwrap_or_default()), clean(said))
}

// ---- Errors of the page ----

static ERRORS: Mutex<u32> = Mutex::new(0);
/// The page sends each error once, and this is the most of one run: an error in a loop must not fill the file.
const ERRORS_MOST: u32 = 60;

/// An error of the page that nobody caught (src/lib/crash.ts). Not for a phone: it is not in link/table.rs.
#[tauri::command(async)]
pub fn page_error(what: String, at: String) {
    let mut n = ERRORS.lock().unwrap_or_else(|e| e.into_inner());
    if *n >= ERRORS_MOST { return; }
    *n += 1;
    note(&format!("page {}: {} at {}", NOW.lock().unwrap_or_else(|e| e.into_inner()).page, clean(&what), place(&at)));
}

// ---- Did the last run end by itself ----

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
struct Now { /** the route, without what is open on it */ page: String, began: String, seen: String, /** of this program and its web view */ mb: u64, /** what Windows still had */ free: u64 }
static NOW: Mutex<Now> = Mutex::new(Now { page: String::new(), began: String::new(), seen: String::new(), mb: 0, free: 0 });
static MARK: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// What the mark of the last run says about its end. None when it ended by itself.
fn last_end(mark: &Path) -> Option<String> {
    let t = fs::read(mark).ok()?;
    let n: Now = serde_json::from_slice(&t).unwrap_or_default();
    Some(format!("window: the last run did not end by itself. Page {}, {} MB in use, {} MB free, began {}, last seen {}", if n.page.is_empty() { "unknown" } else { &n.page }, n.mb, n.free, n.began, n.seen))
}

fn mark() {
    let Some(p) = MARK.get() else { return };
    // Held while it writes, so a page never comes after `ended` took the file away.
    let mut n = NOW.lock().unwrap_or_else(|e| e.into_inner());
    if n.began.is_empty() { return; }
    n.seen = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    if let Ok(t) = serde_json::to_string(&*n) { let _ = fs::write(p, t); }
}

/// The window is there. Notes how the last one ended, and from now on what this one does.
pub fn opened(w: &tauri::WebviewWindow) {
    let p = dir().join(format!("{}.running", w.config().identifier));
    if let Some(l) = last_end(&p) { note(&l); }
    let _ = MARK.set(p);
    NOW.lock().unwrap_or_else(|e| e.into_inner()).began = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    std::thread::spawn(|| loop {
        let (mb, free) = (crate::settings::memory() >> 20, crate::turns::free_mb());
        { let mut n = NOW.lock().unwrap_or_else(|e| e.into_inner()); (n.mb, n.free) = (mb, free); }
        mark();
        std::thread::sleep(Duration::from_secs(60));
    });
    failures(w);
}

/// The window ends on purpose. After this nothing puts the mark back.
pub fn ended() {
    let mut n = NOW.lock().unwrap_or_else(|e| e.into_inner());
    n.began.clear();
    if let Some(p) = MARK.get() { let _ = fs::remove_file(p); }
}

/// The page that is open, by its route: a route holds no name of a note or a person.
#[tauri::command(async)]
pub fn page_here(page: String) {
    if !page.starts_with('/') || page.len() > 80 || !page.chars().all(|c| c.is_ascii_alphanumeric() || "/-_[].=".contains(c)) { return; }
    NOW.lock().unwrap_or_else(|e| e.into_inner()).page = page;
    mark();
}

// ---- The web view ended ----

/// Three times in two minutes at most: a page that breaks at once must not load for ever.
fn may_reload(times: &mut Vec<Instant>, now: Instant) -> bool {
    times.retain(|t| now.duration_since(*t) < Duration::from_secs(120));
    if times.len() >= 3 { return false; }
    times.push(now);
    true
}

/// WebView2 says when one of its processes ended. Without the one of the page the window stays blank, so the page loads again.
/// Without the browser itself nothing works in this window any more: Life OS starts again.
fn failures(w: &tauri::WebviewWindow) {
    let app = w.app_handle().clone();
    let _ = w.with_webview(move |p| unsafe {
        use webview2_com::{Microsoft::Web::WebView2::Win32::*, ProcessFailedEventHandler};
        use windows::core::Interface;
        let Ok(v) = p.controller().CoreWebView2() else { return };
        let (times, began) = (Mutex::new(vec![]), Instant::now());
        let on = ProcessFailedEventHandler::create(Box::new(move |v, args| {
            let Some(args) = args else { return Ok(()) };
            let (mut kind, mut why, mut code) = (COREWEBVIEW2_PROCESS_FAILED_KIND(-1), COREWEBVIEW2_PROCESS_FAILED_REASON(-1), 0);
            let _ = args.ProcessFailedKind(&mut kind);
            if let Ok(a) = args.cast::<ICoreWebView2ProcessFailedEventArgs2>() { let _ = a.Reason(&mut why); let _ = a.ExitCode(&mut code); }
            let (what, page, browser) = (kind_name(kind.0), kind == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED, kind == COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED);
            let again = (page || browser) && may_reload(&mut times.lock().unwrap_or_else(|e| e.into_inner()), Instant::now());
            // A page that hangs says so every few seconds: once for each run is enough, as with the errors.
            let mut n = ERRORS.lock().unwrap_or_else(|e| e.into_inner());
            if *n < ERRORS_MOST || again {
                *n += 1;
                let at = NOW.lock().unwrap_or_else(|e| e.into_inner()).clone();
                note(&format!("web view: {what} ended ({}, code {code:#x}). Page {}, {} MB in use, {} MB free at {}", why_name(why.0), at.page, at.mb, at.free, at.seen));
            }
            drop(n);
            if again && page && let Some(v) = v { let _ = v.Reload(); }
            // One that breaks in its first minute would only break again.
            if again && browser && began.elapsed() > Duration::from_secs(60) { ended(); app.request_restart(); }
            Ok(())
        }));
        let _ = v.add_ProcessFailed(&on, &mut Default::default());
    });
}
fn kind_name(k: i32) -> &'static str { ["the browser", "the page", "a page that hangs", "a frame", "a helper", "the sandbox", "the graphics"].get(k as usize).copied().unwrap_or("a part") }
fn why_name(k: i32) -> &'static str { ["unexpected", "hangs", "stopped", "crashed", "did not start", "out of memory", "its data is gone"].get(k as usize).copied().unwrap_or("no reason") }

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("lifeos-crash-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn a_crash_line_holds_no_words_of_his() {
        for (said, want) in [
            ("called `Option::unwrap()` on a `None` value", "called Option::unwrap() on a […] value"),
            ("called `Result::unwrap()` on an `Err` value: Os { code: 5, kind: PermissionDenied, message: \"Zugriff\" }", "called Result::unwrap() on an […] value: Os { code: 5, kind: PermissionDenied, message: […] }"),
            ("byte index 3 is not a char boundary; it is inside 'é' (bytes 2..4) of `my secret`", "byte index 3 is not a char boundary; it is inside […] (bytes 2..4) of […]"),
            ("end byte index 9 is out of bounds of `my secret with ` in it", "end byte index 9 is out of bounds of […] in it"),
            ("start 3 of `my secret that never ends", "start 3 of […]"),
            ("Unexpected token 'D', \"Dear \\\"diary\\\" x\" is not valid JSON", "Unexpected token […], […] is not valid JSON"),
            ("Cannot read properties of undefined (reading 'x')", "Cannot read properties of undefined (reading […])"),
            ("I can't read it", "I can't read it"),
            (r"Could not read C:\Users\x\Life OS\notes\My secret.md: Access is denied", "Could not read [a file]: Access is denied"),
            (r"Could not read C:\Users\x\Life OS\notes\My secret.md", "Could not read [a file]"),
            ("one\ntwo my secret", "one"),
            ("index out of bounds: the len is 3 but the index is 7", "index out of bounds: the len is 3 but the index is 7"),
            ("", ""),
        ] { assert_eq!(clean(said), want, "{said}"); }
        assert!(clean(&"漢".repeat(5000)).chars().count() < 260);
        assert_eq!(panicked("window", Some("main"), Some(r"src\plan.rs:12".into()), "x"), "window: panic in thread main at plan.rs:12: x");
        assert_eq!([place("http://tauri.localhost/_app/immutable/chunks/Bx1_a-.js:1:2345"), place("my secret.md is here"), place("é")], ["Bx1_a-.js:1:2345", "", ""]);
    }

    #[test]
    fn a_real_panic_is_written_down() {
        let d = tmp("panic");
        let at = d.clone();
        // The hook is one for all tests, so its two parts are tried here without it.
        let e = std::panic::catch_unwind(|| { let s = String::from("é secret"); s[..1].len() }).unwrap_err();
        note_in(&at, FILE, &panicked("background", None, None, e.downcast_ref::<String>().unwrap()));
        let t = fs::read_to_string(d.join(FILE)).unwrap();
        assert!(t.contains("background: panic in thread without a name") && t.contains("char boundary") && !t.contains("secret"), "{t}");
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn the_file_stays_small_and_keeps_the_newest() {
        let d = tmp("size");
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join(FILE), "an old line\n".repeat(30_000)).unwrap();
        note_in(&d, FILE, "the new one");
        let t = fs::read_to_string(d.join(FILE)).unwrap();
        assert!(t.len() as u64 <= MOST / 2 + 100 && t.starts_with("an old line\n") && t.ends_with("the new one\n"));
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn a_run_that_did_not_end_by_itself_is_known_at_the_next_start() {
        let d = tmp("mark");
        fs::create_dir_all(&d).unwrap();
        let p = d.join("x.running");
        assert_eq!(last_end(&p), None);
        fs::write(&p, serde_json::to_string(&Now { page: "/photos".into(), began: "a".into(), seen: "b".into(), mb: 1840, free: 312 }).unwrap()).unwrap();
        assert_eq!(last_end(&p).unwrap(), "window: the last run did not end by itself. Page /photos, 1840 MB in use, 312 MB free, began a, last seen b");
        fs::write(&p, "{\"pa").unwrap(); // it went while it wrote
        assert!(last_end(&p).unwrap().contains("Page unknown"));
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn a_page_that_breaks_at_once_does_not_load_for_ever() {
        let (mut v, t) = (vec![], Instant::now());
        assert_eq!([0, 1, 2, 3, 119].map(|s| may_reload(&mut v, t + Duration::from_secs(s))), [true, true, true, false, false]);
        assert!(may_reload(&mut v, t + Duration::from_secs(121)));
    }

    /// Every way the program ends on purpose takes the mark away, and every start listens for a panic first.
    #[test]
    fn each_start_listens_and_each_end_is_said() {
        let lib = include_str!("lib.rs");
        let run = &lib[lib.find("\npub fn run() {").unwrap()..];
        assert!(run.lines().take(6).any(|l| l.contains("crash::listen(")), "first of all");
        for (file, end) in [("closing.rs", "app.exit(0)"), ("closing.rs", "WM_ENDSESSION if w.0 != 0")] {
            let t = include_str!("closing.rs");
            let i = t.find(end).unwrap();
            assert!(t[i.saturating_sub(300)..i + 120].contains("crash::ended()"), "{file} {end}");
        }
    }
}
