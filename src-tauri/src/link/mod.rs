//! The phone link: Life OS on a phone, served by the background process on 127.0.0.1 only.
//! Tailscale (`tailscale serve`) takes it to the phone with HTTPS inside the user's own network.
//! In this version it is off for everybody (`ON`), whatever link.json says: nothing listens, no phone can pair or connect, and a phone
//! that was paired stays in the list for later. With `ON` it is off until the user turns it on in Settings. docs/phone.md has the steps.

mod http;
pub(crate) mod routes;
pub(crate) mod store;
mod table;
pub(crate) mod upload;

use serde::Serialize;
use std::{
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    sync::{atomic::{AtomicBool, AtomicU64, Ordering}, Arc},
    time::Duration,
};
use store::{Config, Phone, Store, PAIR_SECS};
use tauri::{Emitter, Listener, Manager};

type R<T> = Result<T, String>;

/// The phone link and the phone inbox. This is the one switch of Rust, and `PHONE` in src/lib/link/on.ts the one of the pages
///.
pub const ON: bool = false;
/// A test build that serves its pages (`--link-test`): there the link works also while `ON` is false.
static TEST: AtomicBool = AtomicBool::new(false);
fn on() -> bool { ON || TEST.load(Ordering::Relaxed) }
const OFF: &str = "The phone link is not in this version.";

/// `bytes=a-b`, `bytes=a-` or `bytes=-n` as inclusive (start, end). None when it lies outside the file.
/// The whole range is sent, read as it goes, so nothing large waits in memory.
fn range(h: &str, len: u64) -> Option<(u64, u64)> {
    let (a, b) = h.strip_prefix("bytes=")?.split(',').next()?.trim().split_once('-')?;
    let last = len.checked_sub(1)?;
    let (start, end) = match (a.parse::<u64>().ok(), b.parse::<u64>().ok()) {
        (Some(s), Some(e)) => (s, e.min(last)),
        (Some(s), None) => (s, last),
        (None, Some(n)) if n > 0 => (len.saturating_sub(n), last),
        _ => return None,
    };
    (start <= end).then_some((start, end))
}

/// The type a file is served as; None for anything else, which is only ever saved, never shown.
/// No SVG and no HTML: either could run as a page of this site.
fn file_type(p: &Path) -> Option<&'static str> {
    Some(match p.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "jpg" | "jpeg" => "image/jpeg", "png" => "image/png", "webp" => "image/webp", "gif" => "image/gif", "avif" => "image/avif", "bmp" => "image/bmp",
        "heic" => "image/heic", "heif" => "image/heif", "cbz" => "application/zip", "vtt" => "text/vtt; charset=utf-8", "ogv" => "video/ogg",
        "mp4" | "m4v" | "m4a" | "webm" | "mov" | "mkv" | "mp3" | "flac" | "ogg" | "wav" => crate::stream::kind(p),
        _ => return None,
    })
}

/// Serves with the running app behind it.
fn serve(app: &tauri::AppHandle, store: Arc<Store>, c: &Config, changes: Arc<AtomicU64>, heard: Arc<routes::Heard>) -> std::io::Result<http::Server> {
    let (a, b, d, e) = (app.clone(), app.clone(), app.clone(), app.clone());
    let ways = routes::Ways {
        asset: Box::new(move |path| a.asset_resolver().get(path.to_string()).map(|x| (x.bytes, x.mime_type))),
        assets: Box::new(move || b.asset_resolver().iter().map(|(name, _)| name.into_owned()).collect()),
        scope: Box::new(move |p| d.asset_protocol_scope().is_allowed(p)),
        call: Box::new(move |cmd, args| table::answer(&e, cmd, args)),
    };
    let uploads = upload::Uploads::new(store.dir.join("upload"));
    let home = crate::notes::root().ancestors().nth(2).map(Path::to_path_buf).unwrap_or_default();
    let site = routes::Phones { store, uploads, port: c.port, host: c.host.clone(), home, changes, heard, ways, streams: Default::default(), large: Default::default() };
    http::Server::start(c.port, Arc::new(site))
}

/// Counts up after the data in `dir` changes, so an open phone reads its page again. The phone's side looks once a second.
fn watch(dir: &Path, changes: Arc<AtomicU64>) -> Option<notify::RecommendedWatcher> {
    use notify::Watcher;
    let mut w = notify::recommended_watcher(move |e: notify::Result<notify::Event>| {
        if e.is_ok_and(|e| !e.kind.is_access()) { changes.fetch_add(1, Ordering::SeqCst); }
    }).ok()?;
    w.watch(dir, notify::RecursiveMode::Recursive).ok()?;
    Some(w)
}

/// Tells `tx` each time the file `name` in `dir` changes.
fn watch_file(dir: &Path, name: &'static str, tx: std::sync::mpsc::Sender<()>) -> Option<notify::RecommendedWatcher> {
    use notify::Watcher;
    let mut w = notify::recommended_watcher(move |e: notify::Result<notify::Event>| {
        if e.is_ok_and(|e| !e.kind.is_access() && e.paths.iter().any(|p| p.file_name().is_some_and(|n| n == name))) { let _ = tx.send(()); }
    }).ok()?;
    w.watch(dir, notify::RecursiveMode::NonRecursive).ok()?;
    Some(w)
}

#[derive(Serialize, serde::Deserialize, Default)]
struct Status { listening: bool, port: u16, error: String }

/// The background process keeps the server as link.json says. It rests until that file changes.
pub fn start(app: tauri::AppHandle) {
    if !on() { return; }
    let _ = std::thread::Builder::new().name("link-keeper".into()).spawn(move || {
        let store = Arc::new(Store::here());
        let heard: Arc<routes::Heard> = Default::default();
        for name in routes::EVENTS {
            let h = heard.clone();
            app.listen_any(*name, move |e| h.tell(name, e.payload()));
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let _ = std::fs::create_dir_all(&store.dir);
        let told = watch_file(&store.dir, "link.json", tx);
        let mut now = Config::default();
        let mut running: Option<(http::Server, Option<notify::RecommendedWatcher>)> = None;
        loop {
            let c = store.config_now().unwrap_or_else(|| now.clone());
            // A port some other program holds is tried again.
            if c != now || (c.on && running.is_none()) {
                running = None; // closes the port first
                let mut status = Status { port: c.port, ..Default::default() };
                if c.on {
                    let changes = Arc::new(AtomicU64::new(0));
                    match serve(&app, store.clone(), &c, changes.clone(), heard.clone()) {
                        Ok(s) => { status.listening = true; running = Some((s, watch(&crate::notes::root(), changes))); }
                        Err(e) => status.error = format!("Another program is in the way (port {}). Restart this PC and look again. {e}", c.port),
                    }
                } else {
                    store.pair_stop();
                }
                if c.on || now.on {
                    let _ = serde_json::to_string(&status).map_err(|e| e.to_string()).and_then(|t| crate::notes::write_atomic(&store.dir.join("status.json"), &t));
                }
                now = c;
            }
            let rest = if told.is_none() { 1 } else if now.on && running.is_none() { 10 } else { 3600 };
            if rx.recv_timeout(Duration::from_secs(rest)).is_ok() { std::thread::sleep(Duration::from_millis(100)); }
            while rx.try_recv().is_ok() {}
        }
    });
}

// ---- The window's side. None of these is on the phone's list. ----

#[derive(Serialize)]
pub struct Info { on: bool, port: u16, host: String, listening: bool, error: String, phones: Vec<Phone>, left: u64 }

fn info(store: &Store) -> Info {
    let c = store.config();
    let s: Status = std::fs::read(store.dir.join("status.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    let is = c.on && on();
    let listening = is && s.listening && s.port == c.port;
    Info { on: is, port: c.port, host: c.host, listening, error: if is { s.error } else { String::new() }, phones: store.phones(), left: store.pair_left() }
}

/// The name Tailscale gives this laptop, such as `laptop.tail1234.ts.net`. Only that kind is taken.
fn clean_host(typed: &str) -> R<String> {
    let h = typed.trim().to_ascii_lowercase();
    let h = h.strip_prefix("https://").unwrap_or(&h).trim_end_matches(['/', '.']);
    if h.is_empty() || (h.ends_with(".ts.net") && h.len() < 200 && h.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')) { return Ok(h.into()); }
    Err("That is not a Tailscale address. It ends in .ts.net".into())
}

/// Asks Tailscale, when it is installed, what this laptop is called.
fn tailscale_name() -> Option<String> {
    let exe = PathBuf::from(std::env::var_os("ProgramFiles")?).join(r"Tailscale\tailscale.exe");
    let out = std::process::Command::new(exe).args(["status", "--json"]).creation_flags(crate::convert::NO_WINDOW).output().ok()?;
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).ok()?;
    clean_host(v["Self"]["DNSName"].as_str()?).ok().filter(|h| !h.is_empty())
}

#[tauri::command(async)]
pub fn link_info() -> Info { info(&Store::here()) }

/// On or off, and the Tailscale address. An empty address is asked from Tailscale.
#[tauri::command(async)]
pub fn link_set(on: bool, host: String) -> R<Info> {
    if !self::on() { return Err(OFF.into()); }
    let store = Store::here();
    let mut host = clean_host(&host)?;
    if on && host.is_empty() { host = tailscale_name().unwrap_or_default(); }
    store.set_config(&Config { on, host, ..store.config() })?;
    if !on { store.pair_stop(); }
    // The background process acts within a second.
    std::thread::sleep(Duration::from_millis(1300));
    Ok(info(&store))
}

#[derive(Serialize)]
pub struct Code { code: String, seconds: u64, url: String }

/// A new code for one phone, shown on the laptop. The address holds no secret.
#[tauri::command(async)]
pub fn link_pair() -> R<Code> {
    if !on() { return Err(OFF.into()); }
    let store = Store::here();
    let c = store.config();
    if !c.on { return Err("Turn the connection on first.".into()); }
    let url = if c.host.is_empty() { String::new() } else { format!("https://{}/", c.host) };
    Ok(Code { code: store.pair_start()?, seconds: PAIR_SECS, url })
}

#[tauri::command(async)]
pub fn link_pair_stop() { Store::here().pair_stop() }

#[tauri::command(async)]
pub fn link_remove(id: String) -> R<Info> {
    let store = Store::here();
    store.remove(&id)?;
    Ok(info(&store))
}

/// `life-os.exe --link-test <port>`, only in a test build (identifier com.lifeos.e2e): the server
/// with no tray, hotkeys or tasks. It writes a fresh code to `link\code.txt` whenever that file is
/// gone, removes the phone named in `link\remove.txt`, and tells its pages what stands in `link\tell.txt` as Jarvis would.
pub fn test_run(port: Option<String>) {
    let context = crate::data_context();
    if !context.config().identifier.starts_with("com.lifeos.e2e") { eprintln!("Only a test build serves this way."); return; }
    let port = port.and_then(|p| p.parse().ok()).unwrap_or(store::PORT);
    crate::review::start_test();
    TEST.store(true, Ordering::Relaxed);
    let app = tauri::Builder::default()
        .setup(move |app| {
            let s = Store::here();
            s.set_config(&Config { on: true, port, ..s.config() })?;
            start(app.handle().clone());
            crate::doubles::start();
            let handle = app.handle().clone();
            std::thread::spawn(move || loop {
                let tell = s.dir.join("tell.txt");
                if let Some(v) = std::fs::read(&tell).ok().and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok()) { let _ = handle.emit("jarvis", v); let _ = std::fs::remove_file(&tell); }
                let code = s.dir.join("code.txt");
                if !code.exists() && let Ok(c) = s.pair_start() { let _ = std::fs::write(&code, c); }
                let remove = s.dir.join("remove.txt");
                if let Ok(id) = std::fs::read_to_string(&remove) { let _ = s.remove(id.trim()); let _ = std::fs::remove_file(&remove); }
                std::thread::sleep(Duration::from_millis(200));
            });
            Ok(())
        })
        .build(context)
        .expect("error while building the link test");
    app.run(|_, e| {
        if let tauri::RunEvent::ExitRequested { code: None, api, .. } = e { api.prevent_exit(); }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The last change of a burst counts too: else the phone keeps the page of before it.
    #[test]
    fn every_change_is_told() {
        let s = store::scratch("watch");
        let changes = Arc::new(AtomicU64::new(0));
        let _w = watch(&s.dir, changes.clone()).unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        let _f = watch_file(&s.dir, "link.json", tx).unwrap();
        for i in 0..2 {
            let was = changes.load(Ordering::SeqCst);
            std::fs::write(s.dir.join("todo.md"), i.to_string()).unwrap();
            let from = std::time::Instant::now();
            while changes.load(Ordering::SeqCst) == was { assert!(from.elapsed() < Duration::from_secs(10), "change {i} was not told"); std::thread::sleep(Duration::from_millis(20)); }
            std::thread::sleep(Duration::from_millis(100));
        }
        assert!(rx.try_recv().is_err(), "another file");
        s.set_config(&Config { on: true, ..Default::default() }).unwrap();
        rx.recv_timeout(Duration::from_secs(10)).unwrap();
        assert!(s.config_now().unwrap().on);
        std::fs::write(s.dir.join("link.json"), "{ half").unwrap();
        assert!(s.config_now().is_none(), "no answer, not off");
        std::fs::remove_file(s.dir.join("link.json")).unwrap();
        assert_eq!(s.config_now(), Some(Config::default()));
    }

    /// The switch in the code wins over link.json, and what is paired stays there.
    #[test]
    fn off_in_this_version_whatever_the_file_says() {
        let s = store::scratch("off");
        s.set_config(&Config { on: true, ..Default::default() }).unwrap();
        std::fs::write(s.dir.join("status.json"), serde_json::to_string(&Status { listening: true, port: s.config().port, error: String::new() }).unwrap()).unwrap();
        let i = info(&s);
        assert_eq!((i.on, i.listening), (ON, ON));
        assert!(s.config().on, "his choice stays in the file");
        if !ON { assert_eq!((link_set(true, String::new()).err().unwrap(), link_pair().err().unwrap()), (OFF.into(), OFF.into())); }
    }

    #[test]
    fn ranges_are_whole_and_inside_the_file() {
        assert_eq!(range("bytes=0-1", 100), Some((0, 1)));
        assert_eq!(range("bytes=0-", 1 << 40), Some((0, (1 << 40) - 1)));
        assert_eq!(range("bytes=-10", 100), Some((90, 99)));
        for bad in ["bytes=100-", "bytes=5-4", "bytes=-0", "bytes=-", "items=0-1"] { assert_eq!(range(bad, 100), None, "{bad}"); }
        assert_eq!(range("bytes=0-", 0), None);
    }

    #[test]
    fn nothing_that_could_run_as_a_page_is_shown() {
        for bad in ["a.html", "a.svg", "a.js", "a.xml", "a.md", "a", "a.exe"] { assert_eq!(file_type(Path::new(bad)), None, "{bad}"); }
        assert_eq!(file_type(Path::new("a.JPG")), Some("image/jpeg"));
        assert_eq!(file_type(Path::new("a.mp4")), Some("video/mp4"));
    }

    #[test]
    fn only_a_tailscale_name_is_taken() {
        assert_eq!(clean_host(" https://Laptop.tail12.ts.net./").unwrap(), "laptop.tail12.ts.net");
        assert_eq!(clean_host("").unwrap(), "");
        for bad in ["evil.com", "laptop.ts.net.evil.com", "a b.ts.net", "x.ts.net:80", "0.0.0.0"] { assert!(clean_host(bad).is_err(), "{bad}"); }
    }
}
