//! Every request from a phone passes here: the address it asked for, its token, and only then the
//! pages, the files, the commands on the list and uploads. No CORS header is ever sent.

use super::http::{Body, Head, Response, Site, Slot, Step};
use super::store::{Store, Who};
use super::table::{allowed, Said};
use super::upload::{Uploads, PIECE};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    io::Write,
    path::{Component, Path, PathBuf},
    sync::{atomic::{AtomicU64, AtomicUsize, Ordering}, mpsc::{sync_channel, Receiver, RecvTimeoutError, SyncSender}, Arc, Mutex},
    time::{Duration, Instant},
};

const COOKIE: &str = "__Host-lifeos";
const BODY_MAX: usize = 1 << 20;
/// These carry a picture of up to 8 MB as text.
const PICTURE_MAX: usize = 12 << 20;
const PICTURES: &[&str] = &["shopping_photo_add"];
/// A body over this is read into a command one at a time: as values it takes many times the memory.
const LARGE: usize = 64 << 10;
/// Bodies over BODY_MAX on their way at once.
const BIG: usize = 6;
const STREAMS: usize = 6;
/// Settings a phone may change: how things look and what shows. Never one that sends data out or moves backups.
const SETTINGS: &[&str] = &[
    "hidden_pages", "today_order", "today_hidden", "cards", "calendars_hidden", "calendar_kinds_hidden", "calendar_colors", "user_name", "countdown", "weather_town",
    "glass", "alarm_loud", "alarm_awake", "delight", "sounds", "music_lately", "calendar_scroll", "daylight", "daylight_sun", "background", "anim_speed", "text_size", "idle", "idle_minutes", "idle_off", "idle_every", "idle_out", "evening_at", "evening_done", "glass_kind", "font", "word_glow", "glass_clear", "wall_edges", "wall_tune", "tab_icons", "tab_icons_phone", "shopping_wait",
];
/// What a change may be checked against before it is done (`expect`).
const EXPECT: &[&str] = &["read_day", "gym_sessions"];

/// What the app tells its own window while it happens, and a phone's page hears too.
pub const EVENTS: &[&str] = &["jarvis"];

/// Passes those on to every open page, at once and in order.
#[derive(Default)]
pub struct Heard(Mutex<(Vec<SyncSender<Arc<str>>>, Arc<str>)>);
impl Heard {
    pub fn tell(&self, name: &str, payload: &str) {
        let line: Arc<str> = format!("data: {{\"type\":\"event\",\"name\":\"{name}\",\"payload\":{payload}}}\n\n").into();
        let mut h = self.0.lock().unwrap_or_else(|e| e.into_inner());
        // A page that cannot keep up loses its stream and opens a new one.
        h.0.retain(|page| page.try_send(line.clone()).is_ok());
        h.1 = line;
    }
    /// The newest one comes first: a phone that slept may have missed the end of an answer.
    fn join(&self) -> Receiver<Arc<str>> {
        let (page, lines) = sync_channel(32);
        let mut h = self.0.lock().unwrap_or_else(|e| e.into_inner());
        h.0.retain(|old| old.try_send("".into()).is_ok()); // a page that closed goes now, not with the next event
        if !h.1.is_empty() { let _ = page.try_send(h.1.clone()); }
        h.0.push(page);
        lines
    }
}

pub type Asset = Box<dyn Fn(&str) -> Option<(Vec<u8>, String)> + Send + Sync>;

/// What the running app gives the server; a test gives fakes.
pub struct Ways {
    pub asset: Asset,
    pub assets: Box<dyn Fn() -> Vec<String> + Send + Sync>,
    /// The window's own asset scope.
    pub scope: Box<dyn Fn(&Path) -> bool + Send + Sync>,
    pub call: Box<dyn Fn(&str, &Value) -> Option<Said> + Send + Sync>,
}

pub struct Phones {
    pub store: Arc<Store>,
    pub uploads: Uploads,
    pub port: u16,
    /// The laptop's Tailscale name, or empty.
    pub host: String,
    /// The data folder a command's path must be in.
    pub home: PathBuf,
    /// Counts up when the laptop's data changes.
    pub changes: Arc<AtomicU64>,
    pub heard: Arc<Heard>,
    pub ways: Ways,
    pub streams: Arc<AtomicUsize>,
    pub large: Mutex<()>,
}

/// The real file behind `p`, unless it is private. Judged by its true name, so `..`, `_private.`, a short
/// name or a network path do not get past.
pub fn public_file(p: &str) -> Option<PathBuf> {
    let b = p.as_bytes();
    let drive = b.len() > 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && matches!(b[2], b'\\' | b'/');
    // A drive letter and no other colon: no `\\server` path to reach out to, no `file:stream`.
    if !drive || p[2..].contains(':') || Path::new(p).components().any(|c| matches!(c, Component::ParentDir)) { return None; }
    let real = std::fs::canonicalize(p).ok()?;
    // Nor does a photo that waits for a look go out: it is on this computer only.
    let private = real.components().any(|c| { let n = c.as_os_str().to_string_lossy(); n.eq_ignore_ascii_case("_private") || n.eq_ignore_ascii_case("_documents") || n.eq_ignore_ascii_case(crate::review::FOLDER) && !crate::review::trial() });
    (real.is_file() && !private).then_some(real)
}

/// A date with a year of five or six digits, as `+262142-12-31`. Date sums on one overflow, and in a
/// release build that ends the whole app, again at every start. White space may stand before the month
/// and the day, as the date reader allows it. A sign after a letter or a digit is part of a name
/// (`IMG-20260714-12-30`), not a year.
fn wild_year(s: &str) -> bool {
    fn number(s: &str) -> usize { s.bytes().take_while(u8::is_ascii_digit).count() }
    fn next(s: &str, had: usize) -> Option<(usize, &str)> { let r = s[had..].strip_prefix('-')?.trim_start(); Some((number(r), r)) }
    s.char_indices().any(|(i, c)| {
        if !matches!(c, '+' | '-') || s[..i].ends_with(|c: char| c.is_ascii_alphanumeric()) { return false; }
        let year = &s[i + 1..];
        let y = number(year);
        y >= 5 && next(year, y).is_some_and(|(m, r)| (1..=2).contains(&m) && next(r, m).is_some_and(|(d, _)| d > 0))
    })
}

/// Looks through every argument for one that could break a command: a wild date or number, or a
/// control character in a calendar's id (it would bend the web address).
fn wild(key: &str, v: &Value) -> bool {
    match v {
        // A line keeps `\u{b7}` for itself, so a typed one is saved as a dash.
        Value::String(s) => wild_year(s) || wild_year(&s.replace('\u{b7}', "-")) || (matches!(key, "calendarId" | "id" | "moveTo") && s.chars().any(char::is_control)),
        Value::Number(n) => (key == "n" && n.as_u64().is_none_or(|n| n > 3650)) || (key == "year" && !n.as_i64().is_some_and(|y| (1900..=2200).contains(&y))),
        Value::Array(l) => l.iter().any(|x| wild(key, x)),
        Value::Object(m) => m.iter().any(|(k, x)| wild(k, x)),
        _ => false,
    }
}

fn page_csp(html: &[u8]) -> String {
    // The pages' own inline scripts run by their hash, and no other.
    let text = String::from_utf8_lossy(html);
    let hashes: String = text.split("<script").skip(1).filter_map(|s| {
        let (tag, rest) = s.split_once('>')?;
        if tag.contains("src=") { return None; }
        let code = rest.split_once("</script>")?.0.replace("\r\n", "\n");
        Some(format!(" 'sha256-{}'", STANDARD.encode(Sha256::digest(code.as_bytes()))))
    }).collect();
    format!("default-src 'none'; script-src 'self'{hashes}; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; media-src 'self' blob:; font-src 'self' data:; connect-src 'self'; worker-src 'self'; manifest-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'; object-src 'none'")
}

/// What `expect` is checked against: the day as read, or that date's gym sessions without the worked-out records and numbers.
fn narrowed(cmd: &str, args: &Value, mut v: Value) -> Value {
    if cmd == "gym_sessions" && let Value::Array(list) = &mut v {
        list.retain(|s| s.get("date") == args.get("date"));
        for s in list.iter_mut().filter_map(Value::as_object_mut) { s.remove("n"); }
        for set in list.iter_mut().flat_map(|s| s.get_mut("exercises").and_then(Value::as_array_mut).into_iter().flatten()).flat_map(|e| e.get_mut("sets").and_then(Value::as_array_mut).into_iter().flatten()) {
            if let Some(o) = set.as_object_mut() { o.remove("pr"); }
        }
    }
    v
}

/// Equal as the phone sees it: it writes 60 where Rust writes 60.0.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => a.as_f64() == b.as_f64(),
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b)),
        (Value::Object(a), Value::Object(b)) => a.len() == b.len() && a.iter().all(|(k, v)| b.get(k).is_some_and(|w| same(v, w))),
        _ => a == b,
    }
}

fn answer(v: &Value) -> Response { Response::new(200, "application/json", serde_json::to_vec(v).unwrap_or_default()) }
fn said(s: Result<Value, String>) -> Response { answer(&match s { Ok(v) => json!({ "ok": v }), Err(e) => json!({ "err": e }) }) }

fn cookie(head: &Head) -> &str {
    head.header("cookie").into_iter().flat_map(|c| c.split(';')).filter_map(|c| c.trim().split_once('=')).find(|(n, _)| *n == COOKIE).map_or("", |(_, v)| v)
}
fn set_cookie(token: &str) -> String { format!("{COOKIE}={token}; Path=/; Max-Age=34560000; HttpOnly; Secure; SameSite=Strict") }

fn is_page(path: &str) -> bool { !path.rsplit('/').next().unwrap_or("").contains('.') }
/// What a browser asks for before the phone is paired: the pairing page and what Add to Home Screen needs.
fn open_to_all(path: &str) -> bool { path == "/manifest.webmanifest" || (path.starts_with("/phone/") && path.ends_with(".png")) }

/// May the phone see this line of the bin and put it back? The bin holds all of OneDrive's: old scripts too.
fn own_bin(b: &Value) -> bool {
    let text = |k: &str| b.get(k).and_then(Value::as_str).unwrap_or("").replace('\\', "/").to_ascii_lowercase();
    let from = text("from") + "/";
    ["deleted in life os", "cleared in life os", "put away in life os"].iter().any(|w| text("why").starts_with(w))
        && (["01_personal/life os/", "02_files/", "03_gaming/"].iter().any(|d| from.starts_with(d)) || crate::review::trial() && text("kept").starts_with(crate::recycle::AWAY))
        && !from.split('/').any(|p| p.starts_with('.') || p.starts_with("_private"))
        // What Search leaves out in the data folder. `bin_list` has left it out already (pc/bin.rs): this holds when that is ever changed.
        && !(from + &text("name")).strip_prefix("01_personal/life os/").is_some_and(|d| d.split('/').any(|p| p.starts_with(['_', '.'])))
}

impl Phones {
    fn host_ok(&self, host: &str) -> bool {
        let h = host.to_ascii_lowercase();
        h == format!("127.0.0.1:{}", self.port) || h == format!("localhost:{}", self.port) || (!self.host.is_empty() && (h == self.host || h == format!("{}:443", self.host)))
    }

    /// A change must come from the app's own pages: the Origin is the address that was asked for.
    fn origin_ok(&self, head: &Head) -> bool {
        let (Some(origin), Some(host)) = (head.header("origin"), head.header("host")) else { return false };
        let (origin, host) = (origin.to_ascii_lowercase(), host.to_ascii_lowercase());
        let tailnet = !self.host.is_empty() && host.trim_end_matches(":443") == self.host;
        origin == if tailnet { format!("https://{}", self.host) } else { format!("http://{host}") }
    }

    fn who(&self, head: &Head) -> Who { self.store.who(cookie(head)) }

    /// May this command run with these arguments?
    fn refused(&self, cmd: &str, args: &Value) -> bool {
        if !allowed(cmd) || wild("", args) { return true; }
        if cmd == "settings_set" && !args.get("key").and_then(Value::as_str).is_some_and(|k| SETTINGS.contains(&k)) { return true; }
        let inside = |v: &Value| v.as_str().and_then(public_file).zip(std::fs::canonicalize(&self.home).ok()).is_some_and(|(f, home)| f.starts_with(home));
        let hidden = |v: &Value| v.as_str().is_some_and(|s| s.to_ascii_lowercase().contains("_private"));
        let Some(a) = args.as_object() else { return false };
        a.iter().any(|(k, v)| match (k.as_str(), v) {
            ("path", v) => !inside(v),
            ("paths", Value::Array(l)) => !l.iter().all(inside),
            ("paths", _) => true,
            ("rel", v) => hidden(v),
            ("rels", Value::Array(l)) => l.iter().any(hidden),
            _ => false,
        })
    }

    fn run(&self, cmd: &str, args: &Value) -> Option<Said> {
        if self.refused(cmd, args) { return None; }
        let asked = match cmd {
            "bin_restore" => vec![args.get("kept")],
            "shopping_album_back" => vec![args.pointer("/away/key"), args.pointer("/away/groceries").filter(|g| **g != "")],
            _ => vec![],
        };
        if !asked.is_empty() {
            let listed = self.run("bin_list", &json!({}))?.ok()?;
            let known = |k: &Value| k.is_string() && listed.as_array().is_some_and(|l| l.iter().any(|b| b.get("kept") == Some(k)));
            if asked[0].is_none() || !asked.into_iter().flatten().all(known) { return None; }
        }
        let mut said = (self.ways.call)(cmd, args)?;
        if cmd == "bin_list" && let Ok(Value::Array(l)) = &mut said { l.retain(own_bin); }
        // The last words dictated on the laptop are not in any page of the phone.
        if cmd == "dict_words" && let Ok(v) = &mut said { v["last"] = json!(""); v["path"] = json!(""); }
        // Settings' facts include the machine tasks and the text of each one waiting: those stay here.
        if cmd == "settings_info" && let Ok(v) = &mut said { v["tasks"] = json!({ "spaces": [], "waiting": [], "log": "" }); }
        Some(said)
    }

    /// `POST /api/<cmd>` with `{args, expect?}` and, for a change kept while away, its number in X-Once.
    fn command(&self, phone: &str, cmd: &str, head: &Head, body: &[u8]) -> Response {
        let _one = (body.len() > LARGE).then(|| self.large.lock().unwrap_or_else(|e| e.into_inner()));
        let Ok(mut req) = serde_json::from_slice::<Value>(body) else { return Response::text(400, "Bad request") };
        let args = req.get_mut("args").map_or_else(|| json!({}), Value::take);
        if self.refused(cmd, &args) { return Response::text(403, "Only on the laptop."); }
        let expect = req.get("expect").filter(|e| !e.is_null());
        let go = || {
            // It may have waited for the change before it, and the phone been removed since.
            if !self.still(head) { return json!({ "err": "This phone was removed." }); }
            if let Some(e) = expect {
                let read = e.get("cmd").and_then(Value::as_str).filter(|c| EXPECT.contains(c));
                let of = e.get("args").unwrap_or(&Value::Null);
                let now = read.and_then(|c| Some(narrowed(c, of, self.run(c, of)?.ok()?)));
                if !now.zip(e.get("value")).is_some_and(|(n, v)| same(&n, v)) { return json!({ "err": "This was changed on the laptop too.", "changed": true }); }
            }
            match self.run(cmd, &args) { Some(Ok(v)) => json!({ "ok": v }), Some(Err(e)) => json!({ "err": e }), None => json!({ "err": "Only on the laptop." }) }
        };
        answer(&match head.header("x-once") { Some(key) => self.store.once(phone, key, go), None => go() })
    }

    fn shown(&self, encoded: &str) -> Option<PathBuf> { public_file(&crate::stream::decode(encoded)).filter(|p| (self.ways.scope)(p)) }

    /// Which of the pictures a phone keeps it may no longer have, such as one now in the private folder.
    fn gone(&self, body: &[u8]) -> Response {
        let kept: Vec<String> = serde_json::from_slice(body).unwrap_or_default();
        answer(&json!(kept.into_iter().filter(|k| k.strip_prefix("/file/").is_none_or(|f| self.shown(f).is_none())).collect::<Vec<_>>()))
    }

    /// A photo, clip or cover, with ranges so a video seeks. Only what the window itself may load.
    fn file(&self, encoded: &str, head: &Head) -> Response {
        let Some(path) = self.shown(encoded) else { return Response::text(404, "Not found") };
        let Ok(len) = std::fs::metadata(&path).map(|m| m.len()) else { return Response::text(404, "Not found") };
        let range = head.header("range").map(|r| super::range(r, len));
        let (status, start, end) = match range {
            Some(Some((a, b))) => (206, a, b),
            Some(None) => return Response::text(416, "Outside the file").with("Content-Range", format!("bytes */{len}")),
            None => (200, 0, len.saturating_sub(1)),
        };
        let kind = super::file_type(&path);
        let mut res = Response { status, headers: vec![("Content-Type", kind.unwrap_or("application/octet-stream").into())], body: Body::File { path, start, len: if len == 0 { 0 } else { end + 1 - start } } }
            .with("Accept-Ranges", "bytes").with("Cache-Control", "no-store").with("Content-Security-Policy", "default-src 'none'; sandbox");
        if status == 206 { res = res.with("Content-Range", format!("bytes {start}-{end}/{len}")); }
        // Anything that is not a picture, a film or plain text is never shown as a page of this site.
        if kind.is_none() { res = res.with("Content-Disposition", "attachment"); }
        res
    }

    /// One open stream per page: it passes on EVENTS, and says when the laptop's data changed and when the phone is removed.
    fn events(&self, token: String) -> Response {
        let Some(slot) = Slot::take(&self.streams, STREAMS) else { return Response::text(503, "Too many open") };
        let (store, changes, lines) = (self.store.clone(), self.changes.clone(), self.heard.join());
        let run = move |w: &mut dyn Write, on: &dyn Fn() -> bool| {
            let _slot = slot;
            let mut seen = changes.load(Ordering::SeqCst);
            let mut send = |t: &str| w.write_all(t.as_bytes()).and_then(|_| w.flush()).is_ok();
            let mut n = 0u32;
            let mut ok = send("retry: 3000\ndata: {\"type\":\"hello\"}\n\n");
            while ok && on() {
                let second = Instant::now() + Duration::from_secs(1);
                while let Some(left) = second.checked_duration_since(Instant::now()) {
                    match lines.recv_timeout(left) {
                        Ok(line) => if !send(&line) { return },
                        Err(RecvTimeoutError::Timeout) => break,
                        Err(RecvTimeoutError::Disconnected) => return,
                    }
                }
                n += 1;
                let Who::Phone(id) = store.who(&token) else { send("data: {\"type\":\"removed\"}\n\n"); break };
                let now = changes.load(Ordering::SeqCst);
                if now != seen { seen = now; ok = send("data: {\"type\":\"change\"}\n\n"); }
                else if n % 15 == 0 { store.seen(&id); ok = send(": here\n\n"); }
            }
        };
        Response { status: 200, headers: vec![("Content-Type", "text/event-stream".into()), ("Cache-Control", "no-store".into())], body: Body::Stream(Box::new(run)) }
    }

    fn page(&self, path: &str) -> Response {
        let name = if path == "/" { "/index.html" } else { path };
        let Some((bytes, mut kind)) = (self.ways.asset)(name) else { return Response::text(404, "Not found") };
        // The packed app calls a file type it does not know HTML.
        if path.ends_with(".webmanifest") { kind = "application/manifest+json".into(); }
        let html = kind.starts_with("text/html");
        // The packed app answers any unknown name with its front page: right for a page, wrong for a file.
        if html && !is_page(path) && !path.ends_with(".html") { return Response::text(404, "Not found"); }
        let cache = if path.starts_with("/_app/immutable/") { "private, max-age=31536000, immutable" } else { "no-store" };
        let csp = if html { page_csp(&bytes) } else { "default-src 'self'; frame-ancestors 'none'".into() };
        let res = Response::new(200, &kind, bytes).with("Cache-Control", cache).with("Content-Security-Policy", csp);
        if html { res.with("X-LifeOS-App", "1") } else { res }
    }

    fn pair_page(&self, removed: bool) -> Response {
        let Some((bytes, _)) = (self.ways.asset)("/phone/pair.html") else { return Response::text(404, "Not found") };
        let csp = page_csp(&bytes);
        let res = Response::new(200, "text/html; charset=utf-8", bytes).with("Content-Security-Policy", csp).with("Cache-Control", "no-store");
        // A removed phone drops everything it kept, by the browser and by the page's own script.
        if removed { res.with("Clear-Site-Data", "\"cache\", \"storage\"") } else { res }
    }

    fn pair(&self, body: &[u8]) -> Response {
        let v: Value = serde_json::from_slice(body).unwrap_or(Value::Null);
        let text = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("");
        match self.store.pair(text("code"), text("name")) {
            Ok(token) => answer(&json!({ "ok": true })).with("Set-Cookie", set_cookie(&token)),
            Err(e) => answer(&json!({ "err": e })),
        }
    }

    /// The names of the app's own files, for the Home Screen app to keep, and a mark that changes when they do.
    fn list(&self) -> Response {
        let mut files: Vec<String> = (self.ways.assets)().into_iter().filter(|f| !f.starts_with("/phone/") && f != "/sw.js").collect();
        files.sort();
        let v = super::store::hex(&Sha256::digest(files.join("\n").as_bytes())[..8]);
        answer(&json!({ "v": v, "files": files }))
    }

    fn upload(&self, phone: &str, rest: &str, head: &Head, body: &[u8]) -> Response {
        if rest == "start" {
            return said(self.uploads.start(phone, &serde_json::from_slice(body).unwrap_or(Value::Null)));
        }
        if let Some(id) = rest.strip_suffix("/done") { return said(self.uploads.finish(phone, id)); }
        let Some(offset) = head.header("x-offset").and_then(|o| o.parse().ok()) else { return Response::text(400, "Bad request") };
        said(self.uploads.piece(phone, rest, offset, body))
    }
}

impl Site for Phones {
    fn head(&self, head: &Head) -> Step {
        let no = |status, text: &str| Step::Answer(Response::text(status, text));
        // A web page elsewhere that points its own name at 127.0.0.1 is stopped here.
        if !head.header("host").is_some_and(|h| self.host_ok(h)) { return no(421, "Wrong address."); }
        if head.header("tailscale-funnel-request").is_some() { return no(403, "Life OS is not for the open internet."); }
        if !head.path.starts_with('/') { return no(400, "Bad request"); }
        match head.method.as_str() {
            "GET" | "HEAD" => Step::Read(0),
            // Android's share sheet, when the app's own helper is not there to catch it. Nothing is stored.
            "POST" if head.path == "/share" => match self.who(head) {
                Who::Phone(_) => Step::Answer(Response::text(303, "").with("Location", "/?shared=lost")),
                _ => no(401, "Pair this phone first."),
            },
            "POST" => {
                if !self.origin_ok(head) || head.header("x-lifeos") != Some("1") || head.header("sec-fetch-site").is_some_and(|s| s != "same-origin") { return no(403, "Not from Life OS."); }
                if head.path == "/pair" { return Step::Read(1024); }
                let Who::Phone(_) = self.who(head) else { return Step::Answer(answer(&json!({ "removed": self.who(head) == Who::Removed })).status(401)) };
                if head.path == "/gone" { Step::Read(1 << 20) }
                else if let Some(cmd) = head.path.strip_prefix("/api/") {
                    // Known before a byte of the body is read.
                    if !allowed(cmd) { no(403, "Only on the laptop.") }
                    else if head.header("x-once").is_some_and(|k| k.len() > 64) { no(400, "Bad request") }
                    else { Step::Read(if PICTURES.contains(&cmd) { PICTURE_MAX } else { BODY_MAX }) }
                }
                else if head.path.starts_with("/upload/") { Step::Read(if head.path == "/upload/start" || head.path.ends_with("/done") { 4096 } else { PIECE }) }
                else { no(404, "Not found") }
            }
            _ => no(405, "Not allowed"),
        }
    }

    fn answer(&self, head: &Head, body: Vec<u8>) -> Response {
        let path = head.path.split(['?', '#']).next().unwrap_or("/");
        if head.method == "POST" && path == "/pair" { return self.pair(&body); }
        if head.method != "POST" && open_to_all(path) { return self.page(path); }
        let who = self.who(head);
        if head.method != "POST" && path == "/who" {
            return answer(&json!({ "paired": matches!(who, Who::Phone(_)), "removed": who == Who::Removed }));
        }
        let Who::Phone(phone) = who else {
            return if head.method != "POST" && is_page(path) && path != "/events" { self.pair_page(who == Who::Removed) }
            else { answer(&json!({ "removed": who == Who::Removed })).status(401) };
        };
        self.store.seen(&phone);
        if head.method == "POST" {
            if path == "/gone" { return self.gone(&body); }
            return match (path.strip_prefix("/api/"), path.strip_prefix("/upload/")) {
                (Some(cmd), _) => self.command(&phone, cmd, head, &body),
                (_, Some(rest)) => self.upload(&phone, rest, head, &body),
                _ => Response::text(404, "Not found"),
            };
        }
        if path == "/events" {
            // Each visit pushes the cookie's end further off.
            let token = cookie(head).to_string();
            let cookie = set_cookie(&token);
            return self.events(token).with("Set-Cookie", cookie);
        }
        if path == "/assets.json" { return self.list(); }
        if let Some(file) = path.strip_prefix("/file/") { return self.file(file, head); }
        self.page(path)
    }

    fn still(&self, head: &Head) -> bool { matches!(self.who(head), Who::Phone(_)) }

    fn big(&self) -> (usize, usize) { (BODY_MAX, BIG) }

    fn always(&self) -> Vec<(&'static str, String)> {
        vec![
            ("X-Content-Type-Options", "nosniff".into()),
            ("Referrer-Policy", "no-referrer".into()),
            ("X-Frame-Options", "DENY".into()),
            ("Cross-Origin-Resource-Policy", "same-origin".into()),
            ("Cross-Origin-Opener-Policy", "same-origin".into()),
        ]
    }
}

impl Response {
    fn status(mut self, s: u16) -> Self { self.status = s; self }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
