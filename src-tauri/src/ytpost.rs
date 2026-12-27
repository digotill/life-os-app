//! "Post to YouTube": sends one clip to the user's own channel, and only after he pressed the button for that clip. Nothing here runs by itself.
//! Google's side is an app in "personal" mode that the user made: only his account can use it. Its ID, its secret and the sign-in lie in one file
//! on this PC, sealed by Windows, and never go back to a page, into a log or into an error.
//! The sign-in asks for `youtube.upload` alone, so nothing on the channel can be read, changed or deleted with it.

use crate::calendar::dpapi;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{ErrorKind, Read, Seek, SeekFrom, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};
use std::thread;

type R<T> = Result<T, String>;
const SCOPE: &str = "https://www.googleapis.com/auth/youtube.upload";
const OFFLINE: &str = "No answer from Google. Check the internet and try again.";
const AGAIN: &str = "Google ended the sign-in. Connect again.";
const STOPPED: &str = "Stopped";
const PIECE: u64 = 4 << 20; // Google wants a multiple of 256 KB

/// Where Google stands. A test has its own.
#[derive(Clone)]
struct Door { token: String, revoke: String, upload: String, /** What an address for the pieces must begin with */ only: String, /** The first pause after a failure */ pause: Duration }
fn google() -> Door {
    Door { token: "https://oauth2.googleapis.com/token".into(), revoke: "https://oauth2.googleapis.com/revoke".into(), upload: "https://www.googleapis.com/upload/youtube/v3/videos".into(), only: "https://www.googleapis.com/upload/youtube/".into(), pause: Duration::from_secs(1) }
}

static AGENT: LazyLock<ureq::Agent> = LazyLock::new(|| ureq::Agent::config_builder().timeout_connect(Some(Duration::from_secs(15))).timeout_global(Some(Duration::from_secs(180)))
    .http_status_as_error(false).max_redirects(0).build().into()); // 308 is "go on" here, no other address

// ---- What is kept ----

#[derive(Serialize, Deserialize, Default, Clone)]
struct Held { id: String, secret: String, #[serde(default)] refresh: String, #[serde(default)] channel: String }

fn file() -> PathBuf { crate::foryou::local().join("youtube-post.bin") }
fn open(f: &Path) -> Option<Held> { serde_json::from_slice(&dpapi(&std::fs::read(f).ok()?, false).ok()?).ok() }
fn keep(f: &Path, h: &Held) -> R<()> {
    if !f.is_absolute() { return Err("Windows does not say where the sign-in can be kept, so it is not saved.".into()); }
    let sealed = dpapi(&serde_json::to_vec(h).map_err(|_| "Not saved")?, true).map_err(|_| "Windows could not protect the sign-in, so it is not saved.")?;
    crate::notes::write_whole(f, |f| f.write_all(&sealed).map_err(|e| e.to_string())).map_err(|e| format!("The sign-in could not be saved: {e}"))
}
fn drop_file(f: &Path) -> R<()> { match std::fs::remove_file(f) { Err(e) if e.kind() != ErrorKind::NotFound => Err(format!("The sign-in could not be taken out: {e}")), _ => Ok(()) } }

const LETTERS: fn(u8) -> bool = |b| b.is_ascii_alphanumeric() || b"-_.".contains(&b);
fn app_of(id: &str, secret: &str) -> R<Held> {
    let (id, secret) = (id.trim(), secret.trim());
    if !id.ends_with(".apps.googleusercontent.com") || id.len() > 200 || !id.bytes().all(LETTERS) { return Err("That is not a Client ID. Copy the whole one. It ends with .apps.googleusercontent.com.".into()); }
    if !(10..=200).contains(&secret.len()) || !secret.bytes().all(LETTERS) { return Err("That is not a Client secret. Copy the whole one. It mostly starts with GOCSPX-.".into()); }
    Ok(Held { id: id.into(), secret: secret.into(), ..Default::default() })
}

// ---- The sign-in: Google opens in the browser and comes back to this PC ----

fn random() -> R<String> { let mut b = [0u8; 48]; getrandom::fill(&mut b).map_err(|_| "Windows gave no random number. Try again.")?; Ok(URL_SAFE_NO_PAD.encode(b)) }

fn sign_in_at(id: &str, back: &str, state: &str, verifier: &str) -> String {
    let sum = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier));
    url::Url::parse_with_params("https://accounts.google.com/o/oauth2/v2/auth", [("client_id", id), ("redirect_uri", back), ("response_type", "code"), ("scope", SCOPE), ("state", state),
        ("code_challenge", sum.as_str()), ("code_challenge_method", "S256"), ("access_type", "offline"), ("prompt", "consent select_account")]).map(String::from).unwrap_or_default()
}

/// What the browser brought back. None: another request, such as the one for a small icon, or one with a mark that is not ours.
fn brought(head: &str, state: &str) -> Option<R<String>> {
    let at = head.strip_prefix("GET ")?.split(' ').next()?;
    let u = url::Url::parse(&format!("http://127.0.0.1{at}")).ok()?;
    let get = |k: &str| u.query_pairs().find(|(a, _)| a == k).map(|x| x.1.into_owned());
    if get("state")? != state { return None; }
    Some(match (get("code"), get("error").as_deref()) {
        (Some(c), _) => Ok(c),
        (_, Some("access_denied")) => Err("You did not allow it at Google. Nothing is connected.".into()),
        _ => Err("Google did not finish the sign-in. Try again.".into()),
    })
}

fn wait_for(l: &TcpListener, state: &str, limit: Duration, stop: &AtomicBool) -> R<String> {
    l.set_nonblocking(true).map_err(|e| e.to_string())?;
    let since = Instant::now();
    while since.elapsed() < limit {
        if stop.load(Relaxed) { return Err(STOPPED.into()); }
        let Ok((mut s, _)) = l.accept() else { thread::sleep(Duration::from_millis(100)); continue };
        let _ = (s.set_nonblocking(false), s.set_read_timeout(Some(Duration::from_secs(3))));
        let got = brought(&head_of(&mut s), state);
        let says = match &got { Some(Ok(_)) => "Life OS is connected. You can close this page.", Some(Err(e)) => e, None => "" };
        let page = format!("<!doctype html><meta charset=utf-8><title>Life OS</title><body style='font:20px system-ui;display:grid;place-items:center;height:90vh;margin:0'><p>{says}</p>");
        let _ = write!(s, "HTTP/1.1 {}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{page}", if got.is_some() { "200 OK" } else { "404 Not Found" }, page.len());
        if let Some(r) = got { return r; }
    }
    Err("Nobody signed in at Google for 5 minutes. Press Connect to start again.".into())
}
fn head_of(s: &mut TcpStream) -> String {
    let (mut all, mut b) = (vec![], [0u8; 2048]);
    while all.len() < 16_384 && !all.windows(4).any(|w| w == b"\r\n\r\n") { match s.read(&mut b) { Ok(n) if n > 0 => all.extend(&b[..n]), _ => break } }
    String::from_utf8_lossy(&all).into_owned()
}

type Answer = (u16, Value, ureq::http::HeaderMap);
fn read(r: Result<ureq::http::Response<ureq::Body>, ureq::Error>) -> Result<Answer, ()> {
    let mut r = r.map_err(|_| ())?;
    let body = r.body_mut().with_config().limit(1 << 20).read_to_string().map_err(|_| ())?;
    Ok((r.status().as_u16(), serde_json::from_str(&body).unwrap_or(Value::Null), r.headers().clone()))
}

fn token(d: &Door, h: &Held, more: &[(&str, &str)]) -> R<Value> {
    let form = [&[("client_id", h.id.as_str()), ("client_secret", h.secret.as_str())], more].concat();
    let (n, v, _) = read(AGENT.post(&d.token).send_form(form)).map_err(|()| OFFLINE)?;
    match (n, v["error"].as_str()) {
        (200, _) => Ok(v),
        (_, Some("invalid_client" | "unauthorized_client")) => Err("Google does not know this Client ID and secret. Take them out and paste them again.".into()),
        (_, Some("invalid_grant")) => Err(AGAIN.into()),
        (_, Some("client_user_mismatch")) => Err("Sign in with the Google account that made the Client ID.".into()),
        _ => Err(format!("Google did not finish the sign-in. It answered {n}. Try again later.")),
    }
}
/// A key for the next hour.
fn fresh(d: &Door, h: &Held) -> R<String> {
    if h.refresh.is_empty() { return Err("YouTube is not connected.".into()); }
    token(d, h, &[("grant_type", "refresh_token"), ("refresh_token", &h.refresh)])?["access_token"].as_str().map(String::from).ok_or_else(|| AGAIN.into())
}

// ---- The post ----

/// What the window asks for.
#[derive(Deserialize, Clone, Default)]
pub struct Post { path: String, title: String, about: String, who: String, kids: bool, game: bool }

/// What YouTube takes: 100 characters, 5,000 characters, and no < or >.
fn checked(mut p: Post) -> R<Post> {
    p.title = p.title.split_whitespace().collect::<Vec<_>>().join(" ");
    p.about = p.about.trim().replace("\r\n", "\n");
    if p.title.is_empty() { return Err("Give the video a name.".into()); }
    if p.title.chars().count() > 100 { return Err("The name can have 100 letters at most.".into()); }
    if p.about.chars().count() > 5000 { return Err("The description can have 5,000 letters at most.".into()); }
    if [&p.title, &p.about].iter().any(|t| t.contains(['<', '>'])) { return Err("YouTube does not take < or >.".into()); }
    if !["private", "unlisted", "public"].contains(&p.who.as_str()) { return Err("Choose who can see it.".into()); }
    Ok(p)
}
fn sheet(p: &Post) -> Value {
    json!({ "snippet": { "title": p.title, "description": p.about, "categoryId": if p.game { "20" } else { "22" } }, "status": { "privacyStatus": p.who, "selfDeclaredMadeForKids": p.kids } })
}

fn no(n: u16, v: &Value) -> String {
    let why = v["error"]["errors"][0]["reason"].as_str().or(v["error"]["status"].as_str()).unwrap_or("");
    match why {
        "accessNotConfigured" | "SERVICE_DISABLED" => "YouTube Data API v3 is not switched on in your Google project. Press Enable there, wait a minute, and post again.".into(),
        "youtubeSignupRequired" => "This Google account has no YouTube channel yet. Make one on YouTube, then connect again.".into(),
        "quotaExceeded" | "rateLimitExceeded" | "userRateLimitExceeded" | "uploadLimitExceeded" => "YouTube takes no more videos today. Try again tomorrow.".into(),
        "insufficientPermissions" | "forbidden" => "Google did not allow it. Disconnect, then connect again.".into(),
        "invalidTitle" => "YouTube does not take this name. Try another one.".into(),
        "invalidDescription" => "YouTube does not take this description. Try another one.".into(),
        _ => format!("YouTube did not take the video. It answered {n}. Try again later."),
    }
}

/// How many bytes YouTube has, from `bytes=0-524287`.
fn has(h: &ureq::http::HeaderMap) -> u64 { h.get("range").and_then(|r| r.to_str().ok()).and_then(|r| r.rsplit('-').next()?.parse::<u64>().ok()).map_or(0, |n| n + 1) }

/// Sends the file in pieces and gives YouTube's answer. After a break it asks how much arrived and goes on from there, so the same
/// video is never sent twice.
fn send(d: &Door, h: &Held, p: &Post, file: &Path, tell: &dyn Fn(u8), stop: &AtomicBool) -> R<Value> {
    let words = |e: std::io::Error| format!("The clip could not be read: {e}");
    let mut f = File::open(file).map_err(words)?;
    let size = f.metadata().map_err(words)?.len();
    if size == 0 { return Err("This clip is empty.".into()); }
    let mut key = fresh(d, h)?;
    let at = format!("{}?uploadType=resumable&part=snippet,status", d.upload);
    let (n, v, head) = read(AGENT.post(&at).header("Authorization", format!("Bearer {key}")).header("X-Upload-Content-Length", size.to_string()).header("X-Upload-Content-Type", "video/*").send_json(sheet(p))).map_err(|()| OFFLINE)?;
    if n != 200 { return Err(no(n, &v)); }
    let to = head.get("location").and_then(|l| l.to_str().ok()).filter(|l| l.starts_with(&d.only)).ok_or("YouTube gave no place for the video. Try again later.")?.to_string();
    let (mut at, mut fails, mut ask, mut buf) = (0u64, 0u32, false, vec![]);
    loop {
        if stop.load(Relaxed) { let _ = AGENT.delete(&to).header("Authorization", format!("Bearer {key}")).call(); return Err(STOPPED.into()); }
        let req = AGENT.put(&to).header("Authorization", format!("Bearer {key}"));
        let r = if ask { read(req.header("Content-Range", format!("bytes */{size}")).send_empty()) } else {
            f.seek(SeekFrom::Start(at)).map_err(words)?;
            buf.resize(PIECE.min(size - at) as usize, 0);
            f.read_exact(&mut buf).map_err(words)?;
            read(req.header("Content-Range", format!("bytes {at}-{}/{size}", at + buf.len() as u64 - 1)).send(&buf[..]))
        };
        match r {
            Ok((200 | 201, v, _)) => return Ok(v),
            Ok((308, _, head)) => {
                let now = has(&head).min(size);
                if now > at { fails = 0; } else if !ask { fails += 1; }
                at = now;
                ask = at == size; // all is there and YouTube is not ready to say so
                tell((at * 99 / size) as u8);
                if fails == 0 && !ask { continue; }
                if ask { fails += 1; }
            }
            Ok((401, ..)) => { fails += 1; ask = true; key = fresh(d, h)?; }
            Ok((n, v, _)) if n < 500 && n != 408 && n != 429 => return Err(no(n, &v)),
            _ => { fails += 1; ask = true; }
        }
        if fails > 8 { return Err("The internet broke off for too long, and the video did not finish. Post it again.".into()); }
        let until = Instant::now() + d.pause * (1 << fails.min(5));
        while Instant::now() < until && !stop.load(Relaxed) { thread::sleep(Duration::from_millis(50).min(d.pause)); }
    }
}

// ---- What the page asks ----

/// `how`: going, done, failed or stopped. `id` is the video at YouTube.
#[derive(Serialize, Clone, Default)]
pub struct Job { path: String, title: String, how: &'static str, pct: u8, id: String, said: String }
static JOB: Mutex<Option<Job>> = Mutex::new(None);
static STOP: AtomicBool = AtomicBool::new(false);
/// The sign-in that counts: a new one ends the one before.
static TURN: AtomicU32 = AtomicU32::new(0);
static LEAVE: LazyLock<Mutex<std::sync::Arc<AtomicBool>>> = LazyLock::new(Default::default);
fn job() -> std::sync::MutexGuard<'static, Option<Job>> { JOB.lock().unwrap_or_else(|e| e.into_inner()) }

/// Never the ID, the secret or the sign-in itself.
#[derive(Serialize)]
pub struct State { app: bool, on: bool, channel: String, job: Option<Job> }

#[tauri::command(async)]
pub fn post_state() -> State { let h = open(&file()); State { app: h.is_some(), on: h.as_ref().is_some_and(|h| !h.refresh.is_empty()), channel: h.map(|h| h.channel).unwrap_or_default(), job: job().clone() } }
#[tauri::command(async)]
pub fn post_job() -> Option<Job> { job().clone() }

/// Saves the Client ID and secret. Both empty: they go, and the sign-in with them.
#[tauri::command(async)]
pub fn post_app(id: String, secret: String) -> R<()> {
    if id.trim().is_empty() && secret.trim().is_empty() { leave_google(); return drop_file(&file()); }
    keep(&file(), &app_of(&id, &secret)?)
}

/// Opens Google in the browser and waits for the answer, 5 minutes at most.
#[tauri::command(async)]
pub fn post_connect() -> R<()> {
    let h = open(&file()).ok_or("Paste the Client ID and secret first.")?;
    let turn = TURN.fetch_add(1, Relaxed) + 1;
    let stop = std::sync::Arc::new(AtomicBool::new(false));
    std::mem::replace(&mut *LEAVE.lock().unwrap_or_else(|e| e.into_inner()), stop.clone()).store(true, Relaxed);
    let l = TcpListener::bind("127.0.0.1:0").map_err(|e| format!("Life OS could not wait for Google: {e}"))?;
    let back = format!("http://127.0.0.1:{}", l.local_addr().map_err(|e| e.to_string())?.port());
    let (state, verifier) = (random()?, random()?);
    crate::home::open_link(sign_in_at(&h.id, &back, &state, &verifier))?;
    let code = wait_for(&l, &state, Duration::from_secs(300), &stop)?;
    let v = token(&google(), &h, &[("grant_type", "authorization_code"), ("code", &code), ("code_verifier", &verifier), ("redirect_uri", &back)])?;
    if !v["scope"].as_str().unwrap_or(SCOPE).split(' ').any(|s| s == SCOPE) { return Err("The box for uploading to YouTube was not ticked at Google. Connect again and tick it.".into()); }
    let refresh = v["refresh_token"].as_str().ok_or("Google did not finish the sign-in. Try again.")?.to_string();
    if TURN.load(Relaxed) != turn || stop.load(Relaxed) { return Err(STOPPED.into()); }
    keep(&file(), &Held { refresh, channel: String::new(), ..h })
}
#[tauri::command]
pub fn post_connect_stop() { LEAVE.lock().unwrap_or_else(|e| e.into_inner()).store(true, Relaxed); }

/// Tells Google that the sign-in ends. Without internet it only goes from this PC.
fn leave_google() { if let Some(h) = open(&file()).filter(|h| !h.refresh.is_empty()) { let _ = AGENT.post(&google().revoke).send_form([("token", h.refresh.as_str())]); } }
#[tauri::command(async)]
pub fn post_off() -> R<()> {
    let Some(h) = open(&file()) else { return Ok(()) };
    leave_google();
    keep(&file(), &Held { refresh: String::new(), channel: String::new(), ..h })
}

/// Sends this one clip. It goes on while other pages are open, and ends when Life OS is closed.
#[tauri::command(async)]
pub fn post_start(post: Post) -> R<()> {
    let p = checked(post)?;
    let f = crate::captures::find("clips", std::slice::from_ref(&p.path))?.remove(0).1;
    let h = open(&file()).filter(|h| !h.refresh.is_empty()).ok_or("YouTube is not connected.")?;
    {
        let mut j = job();
        if j.as_ref().is_some_and(|j| j.how == "going") { return Err("Another clip is on its way to YouTube. Wait until it is there.".into()); }
        *j = Some(Job { path: p.path.clone(), title: p.title.clone(), how: "going", ..Default::default() });
    }
    STOP.store(false, Relaxed);
    thread::spawn(move || {
        let r = send(&google(), &h, &p, &f, &|n| if let Some(j) = job().as_mut() { j.pct = n; }, &STOP);
        if let Ok(v) = &r && let Some(c) = v["snippet"]["channelTitle"].as_str().filter(|c| *c != h.channel) && let Some(now) = open(&file()).filter(|now| now.refresh == h.refresh) { let _ = keep(&file(), &Held { channel: c.into(), ..now }); }
        let mut g = job();
        let Some(j) = g.as_mut() else { return };
        match r {
            Ok(v) => { j.how = "done"; j.pct = 100; j.id = v["id"].as_str().filter(|i| i.bytes().all(LETTERS)).unwrap_or_default().into(); }
            Err(e) if e == STOPPED => j.how = "stopped",
            Err(e) => { j.how = "failed"; j.said = e; }
        }
    });
    Ok(())
}
#[tauri::command]
pub fn post_stop() { STOP.store(true, Relaxed); }

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    fn held() -> Held { Held { id: "made-up.apps.googleusercontent.com".into(), secret: "GOCSPX-made_up".into(), refresh: "made-up-refresh".into(), channel: String::new() } }

    #[test]
    fn the_sign_in_is_sealed_and_a_wrong_id_is_refused() {
        let f = std::env::temp_dir().join(format!("lifeos-post-{}", std::process::id())).join("youtube-post.bin");
        keep(&f, &held()).unwrap();
        assert_eq!(open(&f).unwrap().refresh, "made-up-refresh");
        assert!(!String::from_utf8_lossy(&std::fs::read(&f).unwrap()).contains("made"), "never as text");
        drop_file(&f).unwrap();
        drop_file(&f).unwrap();
        assert!(open(&f).is_none() && keep(Path::new("loose.bin"), &held()).is_err());
        let _ = std::fs::remove_dir(f.parent().unwrap());
        assert!(app_of(" made-up.apps.googleusercontent.com ", "GOCSPX-made_up\n").is_ok());
        for (a, b) in [("made-up", "GOCSPX-made_up"), ("a b.apps.googleusercontent.com", "GOCSPX-made_up"), ("a.apps.googleusercontent.com", "short"), ("a.apps.googleusercontent.com", "with spaces inside")] { let e = app_of(a, b).err().unwrap(); assert!(!e.contains(b), "{e}"); }
    }

    #[test]
    fn the_browser_brings_the_code_and_nothing_else_counts() {
        let u = sign_in_at("id", "http://127.0.0.1:5", "mark", "verifier");
        assert!(u.contains("code_challenge=iMnq5o6zALKXGivsnlom_0F5_WYda32GHkxlV7mq7hQ") && u.contains("youtube.upload&") && u.contains("access_type=offline") && u.contains("redirect_uri=http%3A%2F%2F127.0.0.1%3A5"), "{u}");
        assert_eq!(brought("GET /?state=mark&code=4%2F0Ab HTTP/1.1", "mark"), Some(Ok("4/0Ab".into())));
        assert_eq!(brought("GET /?state=other&code=4 HTTP/1.1", "mark"), None);
        assert_eq!(brought("GET /favicon.ico HTTP/1.1", "mark"), None);
        assert!(brought("GET /?state=mark&error=access_denied HTTP/1.1", "mark").unwrap().is_err());
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let at = l.local_addr().unwrap();
        let t = thread::spawn(move || { let mut s = TcpStream::connect(at).unwrap(); s.write_all(b"GET /?state=mark&code=abc HTTP/1.1\r\n\r\n").unwrap(); let mut b = String::new(); let _ = s.read_to_string(&mut b); b });
        assert_eq!(wait_for(&l, "mark", Duration::from_secs(5), &AtomicBool::new(false)), Ok("abc".into()));
        assert!(t.join().unwrap().contains("You can close this page"));
        assert!(wait_for(&l, "mark", Duration::from_secs(5), &AtomicBool::new(true)).is_err());
    }

    #[test]
    fn what_youtube_does_not_take_is_said_before() {
        let p = |t: &str, who: &str| checked(Post { title: t.into(), who: who.into(), ..Default::default() });
        assert_eq!(p("  A  good\nround ", "private").unwrap().title, "A good round");
        assert!(p(&"ã".repeat(100), "public").is_ok() && p(&"ã".repeat(101), "public").is_err());
        assert!(p("", "public").is_err() && p("a < b", "public").is_err() && p("a", "").is_err());
        let s = sheet(&Post { title: "T".into(), who: "unlisted".into(), game: true, ..Default::default() });
        assert_eq!((s["status"]["privacyStatus"].as_str(), s["status"]["selfDeclaredMadeForKids"].as_bool(), s["snippet"]["categoryId"].as_str()), (Some("unlisted"), Some(false), Some("20")));
    }

    /// A Google of our own on this PC: it breaks off in the middle, loses an answer, and says that the key is old.
    #[derive(Default)]
    struct Seen { sheet: Value, bytes: Vec<u8>, begun: u32, puts: u32, gone: bool }
    fn stand(refuse: bool) -> (Door, Arc<Mutex<Seen>>) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let at = format!("http://{}", l.local_addr().unwrap());
        let (seen, here, base) = (Arc::new(Mutex::new(Seen::default())), at.clone(), at.clone());
        let mine = seen.clone();
        thread::spawn(move || for s in l.incoming().flatten() {
            let mut s = s;
            let (mut all, mut b) = (vec![], [0u8; 65536]);
            let end = loop { if let Some(i) = all.windows(4).position(|w| w == b"\r\n\r\n") { break i + 4; } match s.read(&mut b) { Ok(n) if n > 0 => all.extend(&b[..n]), _ => break 0 } };
            if end == 0 { continue; }
            let head = String::from_utf8_lossy(&all[..end]).to_lowercase();
            let get = |k: &str| head.lines().find_map(|l| l.strip_prefix(k)).map(|v| v.trim().to_string()).unwrap_or_default();
            let mut body = all[end..].to_vec();
            if get("transfer-encoding:") == "chunked" { while !body.ends_with(b"0\r\n\r\n") { let n = s.read(&mut b).unwrap_or(0); if n == 0 { break; } body.extend(&b[..n]); } }
            else { let long: usize = get("content-length:").parse().unwrap_or(0); while body.len() < long { let n = s.read(&mut b).unwrap_or(0); if n == 0 { break; } body.extend(&b[..n]); } }
            let mut m = mine.lock().unwrap();
            let done = || (200, String::new(), json!({ "id": "abc-_1", "snippet": { "channelTitle": "Mine" } }).to_string());
            let (n, more, say) = if head.starts_with("post /token") { (200, String::new(), r#"{"access_token":"k"}"#.to_string()) }
                else if head.starts_with("post /up") {
                    if refuse { (403, String::new(), r#"{"error":{"errors":[{"reason":"accessNotConfigured"}]}}"#.into()) }
                    else { m.begun += 1; let t = String::from_utf8_lossy(&body).into_owned(); m.sheet = serde_json::from_str(&t[t.find('{').unwrap()..=t.rfind('}').unwrap()]).unwrap(); (200, format!("Location: {base}/up/1\r\n"), String::new()) }
                } else if head.starts_with("delete") { m.gone = true; (499, String::new(), String::new()) }
                else {
                    m.puts += 1;
                    let range = get("content-range: bytes ");
                    let size: usize = range.rsplit('/').next().unwrap().parse().unwrap();
                    let asked = range.starts_with('*');
                    if !asked {
                        assert_eq!(range.split('-').next().unwrap().parse::<usize>().unwrap(), m.bytes.len(), "goes on where it broke off");
                        let part = if m.puts == 1 { 262_144 } else { body.len() }; // the first piece arrives by half
                        m.bytes.extend(&body[..part]);
                    }
                    let all = m.bytes.len() == size;
                    if m.puts == 2 { (401, String::new(), "{}".into()) }
                    else if m.puts == 4 { continue } // the answer is lost
                    else if all && asked { done() }
                    else { (308, if m.bytes.is_empty() { String::new() } else { format!("Range: bytes=0-{}\r\n", m.bytes.len() - 1) }, String::new()) }
                };
            let _ = write!(s, "HTTP/1.1 {n} X\r\n{more}Content-Length: {}\r\nConnection: close\r\n\r\n{say}", say.len());
        });
        (Door { token: format!("{here}/token"), revoke: format!("{here}/revoke"), upload: format!("{here}/up"), only: format!("{here}/up/"), pause: Duration::from_millis(1) }, seen)
    }

    #[test]
    fn a_clip_arrives_whole_and_once_through_every_break() {
        let f = std::env::temp_dir().join(format!("lifeos-post-{}.mp4", std::process::id()));
        let bytes: Vec<u8> = (0..(PIECE * 2 + 777)).map(|i| (i * 31 % 251) as u8).collect();
        std::fs::write(&f, &bytes).unwrap();
        let p = Post { title: "Ação".into(), who: "private".into(), ..Default::default() };
        let (d, seen) = stand(false);
        let told = Mutex::new(vec![]);
        let v = send(&d, &held(), &p, &f, &|n| told.lock().unwrap().push(n), &AtomicBool::new(false)).unwrap();
        {
            let m = seen.lock().unwrap();
            assert_eq!((v["id"].as_str(), m.begun, m.sheet["snippet"]["title"].as_str(), m.sheet["status"]["privacyStatus"].as_str()), (Some("abc-_1"), 1, Some("Ação"), Some("private")));
            assert!(m.bytes == bytes, "{} of {}", m.bytes.len(), bytes.len());
            assert!(told.lock().unwrap().is_sorted());
        }
        // stopped: YouTube is told to forget it
        let (d, seen) = stand(false);
        assert_eq!(send(&d, &held(), &p, &f, &|_| {}, &AtomicBool::new(true)).unwrap_err(), STOPPED);
        assert!(seen.lock().unwrap().gone && seen.lock().unwrap().puts == 0);
        // the API is not switched on
        let (d, _) = stand(true);
        assert!(send(&d, &held(), &p, &f, &|_| {}, &AtomicBool::new(false)).unwrap_err().contains("Press Enable"));
        // Google's answer names another place: nothing goes there
        let (mut d, seen) = stand(false);
        d.only = "https://www.googleapis.com/".into();
        assert!(send(&d, &held(), &p, &f, &|_| {}, &AtomicBool::new(false)).is_err() && seen.lock().unwrap().puts == 0);
        let _ = std::fs::remove_file(&f);
    }
}
