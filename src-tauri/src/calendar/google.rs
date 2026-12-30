//! Google Calendar, as it was until the events moved into Life OS (copy.rs). While the copy has not been made, this answers the
//! pages as before: sign-in (OAuth for installed apps: loopback redirect, PKCE, system browser), token refresh, and list,
//! create, move and delete events. Once the calendar is in its own files nothing in here runs.
//! Tokens never reach a log or the UI. The refresh token is stored per machine with DPAPI.

use super::{dpapi, made_up, secs, Calendar, Event, More, R};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::io::{ErrorKind, Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const API: &str = "https://www.googleapis.com/calendar/v3";
const SCOPES: &str = "https://www.googleapis.com/auth/calendar.events https://www.googleapis.com/auth/calendar.calendarlist.readonly";

// The UI turns these three errors into states. Any other error is a plain sentence.
pub const NOT_SET_UP: &str = "not set up";
pub const NOT_SIGNED_IN: &str = "not signed in";
pub const OFFLINE: &str = "offline";
const SLOW: &str = "Google took too long to answer. Try again on a faster connection.";
const ODD: &str = "Google's answer could not be read. The internet here may ask for a sign-in of its own first.";

/// No answer that says anything of the calendar: the saved copy shows, and a delete waits on.
fn away(e: &str) -> bool { [OFFLINE, SLOW, ODD].contains(&e) }
/// An error of the connection or the sign-in, not of one calendar.
pub fn state(e: &str) -> bool { away(e) || e == NOT_SET_UP || e == NOT_SIGNED_IN }

/// How long a page waits for an answer, and how long the copy does, as that one asks for all years at once.
const WAIT: Duration = Duration::from_secs(20);
const LONG: Duration = Duration::from_secs(180);
/// The largest answer that is taken in. Google sends 2500 events at a time, each with a note of 8000 letters at most.
const MOST: u64 = 256 << 20;

/// One question to Google, all pages of its answer. It can only read.
pub fn get(path: &[&str], query: &[(&str, &str)]) -> R<Value> { read(path, query, WAIT) }
/// The same for the copy, which has nothing else.
pub fn get_all(path: &[&str], query: &[(&str, &str)]) -> R<Value> { read(path, query, LONG) }
fn read(path: &[&str], query: &[(&str, &str)], wait: Duration) -> R<Value> {
    pages(query, |q| if made_up::on() { made_up::answer(path, q) } else { api_in(wait, "GET", &url(path, q), None) })
}

/// Asks again with the word of each answer until it has none: Google gives 2500 events at a time.
pub fn pages(query: &[(&str, &str)], ask: impl Fn(&[(&str, &str)]) -> R<Value>) -> R<Value> {
    let mut token = String::new();
    let mut whole: Option<Value> = None;
    loop {
        let mut q = query.to_vec();
        if !token.is_empty() { q.push(("pageToken", token.as_str())); }
        let mut v = ask(&q)?;
        // A part without its list would be events that are missing without a word. In an answer of Google itself it is an empty one.
        if v["items"].is_null() && v["kind"].is_string() { v["items"] = json!([]); }
        if !v["items"].is_array() { return Err(ODD.into()); }
        let next = v["nextPageToken"].as_str().unwrap_or_default().to_string();
        match &mut whole {
            None => whole = Some(v),
            Some(w) => if let (Some(all), Some(more)) = (w["items"].as_array_mut(), v["items"].as_array_mut()) { all.append(more) },
        }
        if next.is_empty() { return Ok(whole.unwrap_or_default()); }
        token = next;
    }
}

fn calendars() -> R<Vec<Calendar>> {
    get(&["users", "me", "calendarList"], &[]).map(|v| v["items"].as_array().into_iter().flatten().filter_map(parse_calendar).collect())
}

pub fn list() -> R<Vec<Calendar>> { cache::list(calendars()).map(shown) }

pub fn cached_at() -> u64 { cache::STALE.load(std::sync::atomic::Ordering::SeqCst) }

pub fn saved(from: &str, to: &str) -> Option<(Vec<Calendar>, Vec<Event>)> {
    cache::saved(from, to).map(|(calendars, events)| {
        let (calendars, events) = (shown(calendars), leaving::hide(&leaving::dir(), events));
        let events = events.into_iter().filter(|e| calendars.iter().any(|c| c.id == e.calendar_id)).collect();
        (calendars, events)
    })
}

pub fn events(calendars: &[String], from: &str, to: &str) -> R<Vec<Event>> {
    cache::events(fetch_events(calendars, from, to), calendars, from, to).map(|e| leaving::hide(&leaving::dir(), e))
}

/// Past the pages' saved copy, which keeps only a few ranges.
pub fn list_now() -> R<Vec<Calendar>> { calendars().map(shown) }
pub fn events_now(on: &[String], from: &str, to: &str) -> R<Vec<Event>> { Ok(leaving::hide(&leaving::dir(), fetch_events(on, from, to)?)) }

fn fetch_events(calendars: &[String], from: &str, to: &str) -> R<Vec<Event>> {
    let mut out = Vec::new();
    for cal in calendars {
        // Pages of 2500 (Google's most); a year view can hold more than one.
        let v = match get(&["calendars", cal, "events"], &[("timeMin", from), ("timeMax", to), ("singleEvents", "true"), ("orderBy", "startTime"), ("maxResults", "2500")]) {
            // A removed or unshared calendar must not hide the others.
            Err(e) if gone(&e) => continue,
            r => r?,
        };
        out.extend(v["items"].as_array().into_iter().flatten().filter_map(|e| parse_event(cal, e)));
    }
    Ok(out)
}

/// Google has no such calendar any more.
pub fn gone(e: &str) -> bool { e.starts_with("Google Calendar said 404") || e.starts_with("Google Calendar said 410") }

/// Deletes that wait for their Undo bar: the copy waits for them.
pub fn waiting() -> bool { leaving::any(&leaving::dir()) }

/// Something shows that Google was used: a key or a sign-in on this computer, or the copy of the events that a computer with a
/// sign-in keeps beside his files. One that cannot be looked at is an error, never "none".
pub fn used() -> R<bool> { Ok(made_up::on() || any_there(&[dir().join("google-client.json"), token_path(), cache::path()])?) }
pub fn any_there(files: &[PathBuf]) -> R<bool> {
    for p in files { if p.try_exists().map_err(|e| format!("Could not look for {}: {e}", p.display()))? { return Ok(true); } }
    Ok(false)
}

/// The pages' saved copy is of no use once the events are in their own files.
pub fn forget_copy() { cache::clear(); }

/// Deletes what a closed window left behind, a minute after it was asked.
pub fn late() { leaving::late(&leaving::dir(), Duration::from_secs(60), |g| delete(g.calendar_id.clone(), g.id.clone())); }

/// Google's start or end object. The other key is sent as null so a PATCH can switch between timed and all-day.
fn when(t: &str, all_day: bool) -> Value {
    if all_day { json!({ "date": t, "dateTime": null }) } else { json!({ "dateTime": t, "date": null }) }
}

/// Google writes a last day as a date for an all-day event and as a moment in UTC for one with a time: the end of that day here.
fn until(day: &str, all_day: bool) -> R<String> {
    let d = chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d").map_err(|_| format!("Bad date: {day}"))?;
    if all_day { return Ok(d.format("%Y%m%d").to_string()); }
    let end = d.and_hms_opt(23, 59, 59).and_then(|t| t.and_local_timezone(chrono::Local).latest()).ok_or(format!("Bad date: {day}"))?;
    Ok(end.with_timezone(&chrono::Utc).format("%Y%m%dT%H%M%SZ").to_string())
}

/// The rule of a repeat. Only these four, so no text of a page goes into it.
fn rule(every: &str, last: Option<&str>, all_day: bool) -> R<String> {
    let freq = match every { "day" => "DAILY", "week" => "WEEKLY", "month" => "MONTHLY", "year" => "YEARLY", _ => return Err("Life OS does not know this repeat".into()) };
    Ok(match last.filter(|d| !d.is_empty()) {
        Some(d) => format!("RRULE:FREQ={freq};UNTIL={}", until(d, all_day)?),
        None => format!("RRULE:FREQ={freq}"),
    })
}

/// The same rule with another last day, or with none. Every other part stays, also those the card does not know.
fn end_rule(rule: &str, last: &str, all_day: bool) -> R<String> {
    let kept: Vec<&str> = rule.split(';').filter(|p| !["UNTIL=", "COUNT="].iter().any(|k| p.to_ascii_uppercase().starts_with(k))).collect();
    Ok(if last.is_empty() { kept.join(";") } else { format!("{};UNTIL={}", kept.join(";"), until(last, all_day)?) })
}

/// Puts the note and the repeat into what goes to Google. A repeat with a time needs its zone in both ends.
fn with_more(body: &mut Value, more: &More, all_day: bool) -> R<()> {
    if let Some(n) = &more.note { body["description"] = json!(n) }
    let Some(every) = more.repeat.as_deref().filter(|e| !e.is_empty()) else { return Ok(()) };
    body["recurrence"] = json!([rule(every, more.until.as_deref(), all_day)?]);
    if all_day { return Ok(()); }
    let zone = more.zone.as_deref().filter(|z| !z.is_empty() && z.chars().all(|c| c.is_ascii_alphanumeric() || "/_+-".contains(c))).ok_or("A repeat needs a time zone")?;
    for k in ["start", "end"] { if body[k].is_object() { body[k]["timeZone"] = json!(zone) } }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub fn create(calendar_id: String, title: String, start: String, end: String, all_day: bool, location: String, more: Option<More>) -> R<Event> {
    let mut body = json!({ "summary": title, "start": when(&start, all_day), "end": when(&end, all_day) });
    if !location.is_empty() { body["location"] = json!(location) }
    if let Some(m) = &more { with_more(&mut body, m, all_day)? }
    let v = api("POST", &url(&["calendars", &calendar_id, "events"], &[]), Some(body))?;
    parse_event(&calendar_id, &v).inspect(|e| cache::put_event(&calendar_id, e)).ok_or_else(|| "Google sent back an event Life OS could not read".into())
}

/// Changes only what is given. `all_day` says how to send `start` and `end`. `move_to` moves the event to another calendar first.
#[allow(clippy::too_many_arguments)]
pub fn update(
    calendar_id: String,
    id: String,
    title: Option<String>,
    start: Option<String>,
    end: Option<String>,
    all_day: Option<bool>,
    location: Option<String>,
    move_to: Option<String>,
    more: Option<More>,
) -> R<Event> {
    let all_day = all_day.unwrap_or(false);
    let mut body = json!({});
    if let Some(t) = title { body["summary"] = json!(t) }
    if let Some(s) = start { body["start"] = when(&s, all_day) }
    if let Some(e) = end { body["end"] = when(&e, all_day) }
    if let Some(l) = location { body["location"] = json!(l) }
    if let Some(m) = &more { with_more(&mut body, m, all_day)? }
    let old = calendar_id.clone();
    let (calendar_id, moved) = match move_to {
        Some(to) if to != calendar_id => {
            let v = api("POST", &url(&["calendars", &calendar_id, "events", &id, "move"], &[("destination", &to)]), Some(json!({})))?;
            (to, Some(v))
        }
        _ => (calendar_id, None),
    };
    let v = match moved {
        Some(v) if body.as_object().is_some_and(|b| b.is_empty()) => v,
        // The move is done, so this is not "undone": the page loads the event again.
        Some(_) => api("PATCH", &url(&["calendars", &calendar_id, "events", &id], &[]), Some(body))
            .map_err(|e| format!("It moved calendar, but the other changes were not saved ({e})"))?,
        None => api("PATCH", &url(&["calendars", &calendar_id, "events", &id], &[]), Some(body))?,
    };
    parse_event(&calendar_id, &v).inspect(|e| cache::put_event(&old, e)).ok_or_else(|| "Google sent back an event Life OS could not read".into())
}

/// The rule of a repeating event, as "RRULE:FREQ=WEEKLY". `id` is its `recurring_id`: only the event itself holds the rule, its days do not.
pub fn repeat(calendar_id: String, id: String) -> R<String> {
    let v = api("GET", &url(&["calendars", &calendar_id, "events", &id], &[]), None)?;
    Ok(rrule(&v).unwrap_or_default())
}

fn rrule(v: &Value) -> Option<String> {
    v["recurrence"].as_array()?.iter().filter_map(Value::as_str).find(|r| r.to_ascii_uppercase().starts_with("RRULE")).map(str::to_owned)
}

/// Gives a repeating event another last day, or none. Its rule stays the same otherwise, and so do the days that were left out by hand.
pub fn repeat_end(calendar_id: String, id: String, until: String) -> R<()> {
    let at = url(&["calendars", &calendar_id, "events", &id], &[]);
    let v = api("GET", &at, None)?;
    if none_left(&v, &until) { return delete(calendar_id, id); }
    let all_day = v["start"]["date"].is_string();
    let old = rrule(&v).ok_or("This event does not repeat any more")?;
    let new = end_rule(&old, &until, all_day)?;
    let lines: Vec<Value> = v["recurrence"].as_array().into_iter().flatten().map(|r| if r == old.as_str() { json!(new) } else { r.clone() }).collect();
    api("PATCH", &at, Some(json!({ "recurrence": lines }))).map(|_| ())
}

/// A repeat that ends before its first day has no day at all: it goes as a whole.
fn none_left(v: &Value, until: &str) -> bool {
    let first = v["start"]["date"].as_str().or(v["start"]["dateTime"].as_str()).and_then(|s| s.get(..10)).unwrap_or_default();
    !until.is_empty() && until < first
}

/// The id of a repeat itself takes all its days along.
pub fn delete(calendar_id: String, id: String) -> R<()> {
    api("DELETE", &url(&["calendars", &calendar_id, "events", &id], &[]), None)?;
    cache::drop_event(&calendar_id, &id); // before it stops being hidden, or the saved copy would show it again
    leaving::keep(&leaving::dir(), &calendar_id, &id);
    Ok(())
}

/// Takes an event out of every list while its Undo bar stands. `delete` follows when the bar is gone.
pub fn delete_later(calendar_id: String, id: String) -> R<()> {
    leaving::add(&leaving::dir(), &leaving::Gone { calendar_id, id })
}

/// Undo: the event is back in the lists. It never left Google.
pub fn undelete(calendar_id: String, id: String) -> R<()> {
    if leaving::keep(&leaving::dir(), &calendar_id, &id) { Ok(()) } else { Err("Google has deleted it already".into()) }
}

pub fn sign_in() -> R<()> {
    let c = client()?;
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| format!("Could not open a local port: {e}"))?;
    let redirect = format!("http://127.0.0.1:{}", listener.local_addr().map_err(|e| e.to_string())?.port());
    let verifier = random_token(32);
    let state = random_token(16);
    let auth = url::Url::parse_with_params(AUTH_URL, &[
        ("client_id", c.id.as_str()),
        ("redirect_uri", &redirect),
        ("response_type", "code"),
        ("scope", SCOPES),
        ("code_challenge", &challenge(&verifier)),
        ("code_challenge_method", "S256"),
        ("state", &state),
        ("access_type", "offline"),
        // Always ask, so Google always sends a refresh token.
        ("prompt", "consent"),
    ])
    .map_err(|e| e.to_string())?;
    open_in_browser(auth.as_str());
    let code = wait_for_code(&listener, &state)?;
    let reply = token_request(&[
        ("client_id", &c.id),
        ("client_secret", &c.secret),
        ("code", &code),
        ("code_verifier", &verifier),
        ("grant_type", "authorization_code"),
        ("redirect_uri", &redirect),
    ])?;
    let refresh = reply.refresh_token.clone().ok_or("Google sent no refresh token. Sign in again.")?;
    save_refresh(&refresh)?;
    keep_access(reply).map(|_| ())
}

fn forget(path: &std::path::Path) -> R<()> {
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != ErrorKind::NotFound => Err(format!("Could not take away {}: {e}", path.display())),
        _ => Ok(()),
    }
}

// ---- Files ----

pub fn dir() -> PathBuf {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("LifeOSDesktop")
}

struct Client {
    id: String,
    secret: String,
}

fn client() -> R<Client> {
    parse_client(&String::from_utf8_lossy(&bytes_of(&dir().join("google-client.json"), NOT_SET_UP)?))
}

/// A file of the sign-in. `none` when there is no such file; one that cannot be read says so.
fn bytes_of(p: &std::path::Path, none: &str) -> R<Vec<u8>> {
    std::fs::read(p).map_err(|e| if e.kind() == ErrorKind::NotFound { none.into() } else { format!("Could not read {}: {e}", p.display()) })
}

fn parse_client(text: &str) -> R<Client> {
    let v: Value = serde_json::from_str(text).map_err(|_| "The Google set-up file is damaged. Open the guide and make it again.".to_string())?;
    // Google's download nests the fields under "installed".
    let c = v.get("installed").unwrap_or(&v);
    let field = |k: &str| c.get(k).and_then(Value::as_str).map(str::to_owned);
    match (field("client_id"), field("client_secret")) {
        (Some(id), Some(secret)) => Ok(Client { id, secret }),
        _ => Err("The Google set-up file misses a part. Open the guide and make it again.".into()),
    }
}

fn token_path() -> PathBuf {
    dir().join("google-token.bin")
}

fn load_refresh() -> R<String> {
    let sealed = bytes_of(&token_path(), NOT_SIGNED_IN)?;
    // A file from another machine or user does not open: treat it as signed out.
    let plain = dpapi(&sealed, false).map_err(|_| NOT_SIGNED_IN.to_string())?;
    String::from_utf8(plain).map_err(|_| NOT_SIGNED_IN.into())
}

fn save_refresh(token: &str) -> R<()> {
    std::fs::create_dir_all(dir()).map_err(|e| e.to_string())?;
    crate::notes::write_bytes(&token_path(), &dpapi(token.as_bytes(), true)?).map_err(|e| format!("Could not save the sign-in: {e}"))
}

// ---- OAuth ----

fn random_token(bytes: usize) -> String {
    let mut b = vec![0u8; bytes];
    getrandom::fill(&mut b).expect("Windows gave no random bytes");
    URL_SAFE_NO_PAD.encode(b)
}

/// PKCE S256: base64url(sha256(verifier)), no padding (RFC 7636).
fn challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

fn open_in_browser(url: &str) {
    // rundll32 takes the URL as one argument, so its & signs reach the browser intact.
    let _ = std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", url]).spawn();
}

fn wait_for_code(listener: &TcpListener, state: &str) -> R<String> {
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    let deadline = Instant::now() + Duration::from_secs(300);
    loop {
        match listener.accept() {
            Ok((mut s, _)) => {
                let _ = s.set_nonblocking(false);
                let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
                let mut buf = [0u8; 8192];
                let n = s.read(&mut buf).unwrap_or(0);
                let Some(result) = parse_callback(&String::from_utf8_lossy(&buf[..n]), state) else {
                    let _ = s.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                    continue;
                };
                let line = if result.is_ok() { "You are signed in. You can close this tab." } else { "Sign-in did not finish. Go back to Life OS and try again." };
                // A stray request with the wrong state must not end the real sign-in.
                let stray = result.as_ref().is_err_and(|e| e == STATE_MISMATCH);
                let _ = write!(
                    s,
                    "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nConnection: close\r\n\r\n<!doctype html><title>Life OS</title><p style=\"font:17px system-ui;margin:48px\">{line}</p>"
                );
                if stray {
                    continue;
                }
                return result;
            }
            Err(e) if e.kind() == ErrorKind::WouldBlock => {
                if Instant::now() > deadline {
                    return Err("Sign-in timed out. Try again.".into());
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(e) => return Err(e.to_string()),
        }
    }
}

const STATE_MISMATCH: &str = "Sign-in did not match this request. Try again.";

/// The code from Google's redirect. None when the request is something else, like a favicon.
fn parse_callback(request: &str, state: &str) -> Option<R<String>> {
    let path = request.lines().next()?.split(' ').nth(1)?;
    let u = url::Url::parse(&format!("http://127.0.0.1{path}")).ok()?;
    let get = |k: &str| u.query_pairs().find(|(n, _)| n == k).map(|(_, v)| v.into_owned());
    let (code, error) = (get("code"), get("error"));
    if code.is_none() && error.is_none() {
        return None;
    }
    if get("state").as_deref() != Some(state) {
        return Some(Err(STATE_MISMATCH.into()));
    }
    Some(match (code, error) {
        (_, Some(e)) if e == "access_denied" => Err("Sign-in was cancelled.".into()),
        (_, Some(e)) => Err(format!("Google refused the sign-in: {e}")),
        (Some(c), None) => Ok(c),
        (None, None) => unreachable!(),
    })
}

#[derive(Deserialize)]
struct TokenReply {
    access_token: Option<String>,
    expires_in: Option<u64>,
    refresh_token: Option<String>,
    error: Option<String>,
}

struct Access {
    token: String,
    expires_at: u64,
    /// The time of the sign-in file it was made from. The window can sign out, or in with another account, while the
    /// background process still holds the key of before.
    signed: u64,
}

fn signed() -> u64 { crate::notes::mtime(&token_path()) }

static ACCESS: Mutex<Option<Access>> = Mutex::new(None);

static AGENT: LazyLock<ureq::Agent> = LazyLock::new(|| {
    ureq::Agent::config_builder().timeout_global(Some(WAIT)).http_status_as_error(false).build().into()
});

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// A token counts as used up a minute early, so a request never races its expiry.
fn fresh(expires_at: u64, now: u64) -> bool {
    now + 60 < expires_at
}

fn net(e: ureq::Error) -> String {
    match e {
        ureq::Error::Json(_) => ODD.into(),
        ureq::Error::Timeout(_) => SLOW.into(),
        ureq::Error::BodyExceedsLimit(n) => format!("Google's answer is larger than {} MB, more than Life OS takes in at once.", n >> 20),
        _ => OFFLINE.into(),
    }
}

fn token_request(form: &[(&str, &str)]) -> R<TokenReply> {
    let mut res = AGENT.post(TOKEN_URL).send_form(form.iter().copied()).map_err(net)?;
    res.body_mut().read_json().map_err(net)
}

fn keep_access(reply: TokenReply) -> R<String> {
    match reply.access_token {
        Some(t) => {
            let expires_at = now() + reply.expires_in.unwrap_or(3600);
            let mut a = ACCESS.lock().unwrap();
            *a = Some(Access { token: t.clone(), expires_at, signed: signed() });
            Ok(t)
        }
        // Revoked, or the 7-day limit of an app in testing: sign in again.
        None if reply.error.as_deref() == Some("invalid_grant") => Err(NOT_SIGNED_IN.into()),
        None => Err(format!("Google refused the sign-in: {}", reply.error.unwrap_or_default())),
    }
}

fn access_token() -> R<String> {
    if let Some(a) = ACCESS.lock().unwrap().as_ref() && a.signed != 0 && a.signed == signed() && fresh(a.expires_at, now()) { return Ok(a.token.clone()); }
    let c = client()?;
    let refresh = load_refresh()?;
    keep_access(token_request(&[("client_id", &c.id), ("client_secret", &c.secret), ("refresh_token", &refresh), ("grant_type", "refresh_token")])?)
}

// ---- Calendar API ----

fn url(segments: &[&str], query: &[(&str, &str)]) -> String {
    let mut u = url::Url::parse(API).unwrap();
    // Calendar ids hold @ and #, so each one is encoded as a path segment. `extend` leaves out "." and "..", but it looks
    // before it drops tabs and line ends: ".\t." would climb out of the events to the calendar itself.
    u.path_segments_mut().unwrap().extend(segments.iter().map(|s| s.replace(['\t', '\n', '\r'], "")));
    if !query.is_empty() {
        u.query_pairs_mut().extend_pairs(query);
    }
    u.into()
}

fn api(method: &str, url: &str, body: Option<Value>) -> R<Value> { api_in(WAIT, method, url, body) }

fn api_in(wait: Duration, method: &str, url: &str, body: Option<Value>) -> R<Value> {
    // A 401 means the token died early: drop it, refresh once, try again.
    for retry in [false, true] {
        let auth = format!("Bearer {}", access_token()?);
        let sent = match method {
            "GET" => AGENT.get(url).header("Authorization", &auth).config().timeout_global(Some(wait)).build().call(),
            "DELETE" => AGENT.delete(url).header("Authorization", &auth).call(),
            "POST" => AGENT.post(url).header("Authorization", &auth).send_json(body.as_ref().unwrap()),
            _ => AGENT.patch(url).header("Authorization", &auth).send_json(body.as_ref().unwrap()),
        };
        let mut res = sent.map_err(net)?;
        let status = res.status().as_u16();
        if status == 401 && !retry {
            *ACCESS.lock().unwrap() = None;
            continue;
        }
        // 410: already deleted, which is what was asked.
        if status == 204 || (status == 410 && method == "DELETE") {
            return Ok(Value::Null);
        }
        let read = whole(&mut res, MOST);
        // An answer that broke off is no empty calendar: it says what went wrong. A change is made by now, so that is no fault.
        let v: Value = if status < 300 && method == "GET" { read? } else { read.unwrap_or(Value::Null) };
        return match status {
            200..=299 => Ok(v),
            401 => Err(NOT_SIGNED_IN.into()),
            _ => Err(format!("Google Calendar said {status}: {}", v["error"]["message"].as_str().unwrap_or("no reason given"))),
        };
    }
    Err(NOT_SIGNED_IN.into())
}

fn whole(res: &mut ureq::http::Response<ureq::Body>, most: u64) -> R<Value> {
    let bytes = res.body_mut().with_config().limit(most).read_to_vec().map_err(net)?;
    serde_json::from_slice(&bytes).map_err(|_| ODD.into())
}

/// Google's public holiday calendars ("Holidays in the United Kingdom") and its Birthdays calendar: the user wants neither.
/// Birthdays live in people.md. Nothing is changed in Google.
pub fn is_hidden(id: &str) -> bool {
    id.ends_with("#holiday@group.v.calendar.google.com") || id.ends_with("#contacts@group.v.calendar.google.com")
}

fn shown(calendars: Vec<Calendar>) -> Vec<Calendar> {
    calendars.into_iter().filter(|c| !is_hidden(&c.id)).map(|c| Calendar { name: super::book::shown_name(c.name, c.primary), ..c }).collect()
}

/// Events can be changed in it. Only the owner and those with that right can.
pub fn writable(cal: &Value) -> bool { matches!(cal["accessRole"].as_str(), Some("owner" | "writer")) }

fn parse_calendar(v: &Value) -> Option<Calendar> {
    let s = |k: &str| v[k].as_str().map(str::to_owned);
    Some(Calendar {
        id: s("id")?,
        name: s("summaryOverride").or(s("summary")).unwrap_or_default(),
        color: s("backgroundColor").unwrap_or_else(|| "#9b3346".into()),
        primary: v["primary"].as_bool().unwrap_or(false),
        writable: writable(v),
        shared: v["accessRole"] != "owner",
    })
}

pub fn parse_event(calendar_id: &str, v: &Value) -> Option<Event> {
    // Google also puts contacts' birthdays in the main calendar, as their own type: those are left out too.
    if v["status"] == "cancelled" || v["eventType"] == "birthday" {
        return None;
    }
    let (start, all_day) = match v["start"]["dateTime"].as_str() {
        Some(s) => (s, false),
        None => (v["start"]["date"].as_str()?, true),
    };
    Some(Event {
        id: v["id"].as_str()?.into(),
        calendar_id: calendar_id.into(),
        title: v["summary"].as_str().filter(|t| !t.trim().is_empty()).unwrap_or("(no title)").into(),
        start: start.into(),
        end: v["end"]["dateTime"].as_str().or(v["end"]["date"].as_str())?.into(),
        all_day,
        location: v["location"].as_str().unwrap_or_default().into(),
        recurring_id: v["recurringEventId"].as_str().unwrap_or_default().into(),
        declined: v["attendees"].as_array().into_iter().flatten().any(|a| a["self"] == true && a["responseStatus"] == "declined"),
        note: v["description"].as_str().unwrap_or_default().into(),
        zone: v["start"]["timeZone"].as_str().unwrap_or_default().into(),
    })
}

// ---- Offline copy ----

/// The last events and calendars Google sent, kept in the Life OS folder (no tokens) so the plane still has them.
/// Each good read saves a slice (calendars, range, events); offline reads are answered from the slices.
mod cache {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering::SeqCst};

    pub static STALE: AtomicU64 = AtomicU64::new(0);
    static LOCK: Mutex<()> = Mutex::new(());
    const SLICES: usize = 8; // shortcut: a few ranges at most; the widest (Schedule's) is read again every few minutes

    /// A shorter ask is the bell's, each few minutes and each a range of its own: eight of them pushed the whole copy out.
    const LEAST: i64 = 12 * 3600;

    #[derive(Serialize, Deserialize, Default)]
    pub struct Saved {
        calendars: Vec<Calendar>,
        calendars_at: u64,
        slices: Vec<Slice>,
    }

    #[derive(Serialize, Deserialize)]
    struct Slice {
        cals: Vec<String>,
        from: i64,
        to: i64,
        at: u64,
        events: Vec<Event>,
    }

    pub fn path() -> PathBuf {
        crate::notes::root().join("calendar").join("cache.json")
    }

    fn read() -> Saved {
        std::fs::read_to_string(path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }

    fn write(s: &Saved) {
        // A failed save must never fail the read that worked.
        if let Ok(t) = serde_json::to_string(s) { let _ = crate::notes::write_atomic(&path(), &t); }
    }

    pub fn clear() {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let _ = forget(&path());
        STALE.store(0, SeqCst);
    }

    /// A good read is saved and marks the screen live; an offline one is answered from the copy, if there is one.
    pub fn list(got: R<Vec<Calendar>>) -> R<Vec<Calendar>> {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut saved = read();
        match got {
            Ok(c) => {
                STALE.store(0, SeqCst);
                saved.calendars = c.clone();
                saved.calendars_at = now();
                write(&saved);
                Ok(c)
            }
            Err(e) if away(&e) && saved.calendars_at > 0 => {
                STALE.store(saved.calendars_at, SeqCst);
                Ok(saved.calendars)
            }
            Err(e) => Err(e),
        }
    }

    pub fn events(got: R<Vec<Event>>, cals: &[String], from: &str, to: &str) -> R<Vec<Event>> {
        let (Some(a), Some(b)) = (secs(from), secs(to)) else { return got };
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut saved = read();
        match got {
            Ok(events) => {
                let mut c = cals.to_vec();
                c.sort();
                if add(&mut saved.slices, Slice { cals: c, from: a, to: b, at: now(), events: events.clone() }) { write(&saved); }
                Ok(events)
            }
            Err(e) if away(&e) && !saved.slices.is_empty() => {
                let (at, out) = answer(&saved.slices, cals, a, b);
                STALE.store(at, SeqCst);
                Ok(out)
            }
            Err(e) => Err(e),
        }
    }

    pub fn saved(from: &str, to: &str) -> Option<(Vec<Calendar>, Vec<Event>)> {
        let (a, b) = (secs(from)?, secs(to)?);
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let saved = read();
        if saved.calendars_at == 0 || saved.slices.is_empty() {
            return None;
        }
        let ids: Vec<String> = saved.calendars.iter().filter(|c| !is_hidden(&c.id)).map(|c| c.id.clone()).collect(); // no page asks for the hidden ones, so no slice has them
        let (_, events) = answer(&saved.slices, &ids, a, b);
        Some((saved.calendars, events))
    }

    /// Lays a good read on top. False when it is too short to be worth a place.
    fn add(slices: &mut Vec<Slice>, new: Slice) -> bool {
        if new.to - new.from < LEAST { return false; }
        slices.retain(|s| !(s.cals == new.cals && s.from == new.from && s.to == new.to));
        slices.insert(0, new);
        slices.truncate(SLICES);
        true
    }

    /// A new or changed event goes into the copy too, or another view would show its old time until Google answers. `old` is
    /// the calendar it was in.
    pub fn put_event(old: &str, e: &Event) {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut saved = read();
        if put(&mut saved.slices, old, e) { write(&saved); }
    }

    fn put(slices: &mut [Slice], old: &str, e: &Event) -> bool {
        let (Some(from), Some(to)) = (secs(&e.start), secs(&e.end)) else { return false };
        for s in slices.iter_mut() {
            s.events.retain(|x| x.id != e.id || (x.calendar_id != old && x.calendar_id != e.calendar_id));
            if s.cals.contains(&e.calendar_id) && from < s.to && to > s.from { s.events.push(e.clone()); }
        }
        !slices.is_empty()
    }

    /// A deleted event leaves the copy too, so it does not flash up before Google answers.
    pub fn drop_event(calendar_id: &str, id: &str) {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut saved = read();
        let n = |s: &Saved| s.slices.iter().map(|s| s.events.len()).sum::<usize>();
        let had = n(&saved);
        for s in &mut saved.slices { s.events.retain(|e| (e.id != id && e.recurring_id != id) || e.calendar_id != calendar_id); }
        if n(&saved) != had { write(&saved); }
    }

    /// The newest slice that covers the whole ask; else every slice's events that fit, newest first. Returns when it was saved.
    fn answer(slices: &[Slice], cals: &[String], a: i64, b: i64) -> (u64, Vec<Event>) {
        let fits = |e: &Event| {
            cals.contains(&e.calendar_id) && secs(&e.start).is_some_and(|s| s < b) && secs(&e.end).is_some_and(|s| s > a)
        };
        if let Some(s) = slices.iter().find(|s| s.from <= a && s.to >= b && cals.iter().all(|c| s.cals.contains(c))) {
            return (s.at, s.events.iter().filter(|e| fits(e)).cloned().collect());
        }
        let mut seen = std::collections::HashSet::new();
        let out = slices.iter().flat_map(|s| &s.events).filter(|e| fits(e) && seen.insert((e.calendar_id.clone(), e.id.clone()))).cloned().collect();
        (slices[0].at, out)
    }

    #[cfg(test)]
    pub fn copy_for_test(e: &Event, moved: &Event) -> (usize, Vec<String>, Vec<String>) {
        let slice = |from: i64, to: i64, events: Vec<Event>| Slice { cals: vec!["a".into(), "b".into()], from, to, at: 1, events };
        let at = secs(&e.start).unwrap();
        let mut all = vec![];
        add(&mut all, slice(at - 86_400, at + 35 * 86_400, vec![e.clone()]));
        for i in 0..20 { add(&mut all, slice(at + i * 300, at + i * 300 + 7200, vec![])); } // the bell
        let short = all.len();
        add(&mut all, slice(at - 86_400, at + 86_400, vec![e.clone()]));
        put(&mut all, "a", moved);
        let starts = |s: &Slice| s.events.iter().map(|e| format!("{} {}", e.calendar_id, e.start)).collect();
        (short, starts(&all[0]), starts(&all[1]))
    }

    #[cfg(test)]
    pub fn answer_for_test(slices: Vec<(Vec<&str>, i64, i64, u64, Vec<Event>)>, cals: &[String], a: i64, b: i64) -> (u64, Vec<String>) {
        let sl: Vec<Slice> = slices.into_iter().map(|(c, from, to, at, events)| Slice { cals: c.into_iter().map(String::from).collect(), from, to, at, events }).collect();
        let (at, ev) = answer(&sl, cals, a, b);
        (at, ev.into_iter().map(|e| e.id).collect())
    }
}

// ---- Deletes that wait for the Undo bar ----

/// Google has no way back from a delete here. So a deleted event first gets a small file, which keeps it out of every
/// list, and goes at Google when its Undo bar is gone. The page sees to that; a window that closed before left the file.
mod leaving {
    use super::*;
    use std::path::Path;

    #[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
    pub struct Gone {
        pub calendar_id: String,
        pub id: String,
    }

    pub fn dir() -> PathBuf {
        super::dir().join("calendar-leaving")
    }

    fn file(dir: &Path, calendar_id: &str, id: &str) -> PathBuf {
        dir.join(format!("{}.json", challenge(&format!("{calendar_id}\n{id}"))))
    }

    pub fn add(dir: &Path, g: &Gone) -> R<()> {
        crate::notes::write_atomic(&file(dir, &g.calendar_id, &g.id), &serde_json::to_string(g).map_err(|e| e.to_string())?)
    }

    /// The event stays. False when it was not leaving any more.
    pub fn keep(dir: &Path, calendar_id: &str, id: &str) -> bool {
        std::fs::remove_file(file(dir, calendar_id, id)).is_ok()
    }

    /// The deletes that wait, and for how long each has.
    fn all(dir: &Path) -> Vec<(Gone, Duration)> {
        std::fs::read_dir(dir).into_iter().flatten().flatten().filter(|f| f.path().extension().is_some_and(|x| x == "json")).filter_map(|f| {
            let since = f.metadata().ok()?.modified().ok()?.elapsed().unwrap_or_default();
            Some((serde_json::from_str(&std::fs::read_to_string(f.path()).ok()?).ok()?, since))
        }).collect()
    }

    pub fn any(dir: &Path) -> bool { !all(dir).is_empty() }

    pub fn hide(dir: &Path, events: Vec<Event>) -> Vec<Event> {
        let gone = all(dir);
        events.into_iter().filter(|e| !gone.iter().any(|(g, _)| (g.id == e.id || g.id == e.recurring_id) && g.calendar_id == e.calendar_id)).collect()
    }

    /// Deletes what has waited longer than `wait`. No answer from Google: it waits on. Any other no: the event stays, and shows again.
    pub fn late(dir: &Path, wait: Duration, delete: impl Fn(&Gone) -> R<()>) {
        for (g, _) in all(dir).into_iter().filter(|(_, since)| *since >= wait) {
            // Its file goes first: an Undo pressed now hears that it is too late. If this process ends here, the event stays.
            if !keep(dir, &g.calendar_id, &g.id) { continue }
            if delete(&g).is_err_and(|e| away(&e) || e == NOT_SIGNED_IN || e.starts_with("Google Calendar said 5") || e.starts_with("Google Calendar said 429")) {
                let _ = add(dir, &g);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pkce_challenge_is_base64url_sha256() {
        // Expected value from: printf <verifier> | openssl dgst -sha256 -binary | base64, made URL-safe.
        assert_eq!(challenge("dBjftJeZ4CVP-mJ92K27uhbUJU1p1r_wW1gFWFOEjXk"), "ngF5GsXcbwljx6u133FFr3Xht9xooA_DuaX_3QwODtc");
    }

    #[test]
    fn verifier_is_valid_and_random() {
        let a = random_token(32);
        assert_eq!(a.len(), 43); // RFC 7636 wants 43 to 128 characters
        assert!(a.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'));
        assert_ne!(a, random_token(32));
    }

    #[test]
    fn token_expiry_has_a_minute_of_margin() {
        assert!(fresh(1000, 900));
        assert!(!fresh(1000, 940));
        assert!(!fresh(1000, 1000));
        assert!(!fresh(1000, 2000));
    }

    #[test]
    fn revoked_refresh_token_means_signed_out() {
        let r = TokenReply { access_token: None, expires_in: None, refresh_token: None, error: Some("invalid_grant".into()) };
        assert_eq!(keep_access(r).unwrap_err(), NOT_SIGNED_IN);
        assert_eq!(keep_access(TokenReply { access_token: Some("t".into()), expires_in: Some(3599), refresh_token: None, error: None }).unwrap(), "t");
        let a = ACCESS.lock().unwrap();
        assert!(fresh(a.as_ref().unwrap().expires_at, now()));
    }

    #[test]
    fn callback_checks_state() {
        let req = |q: &str| format!("GET /?{q} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
        assert_eq!(parse_callback(&req("state=s1&code=4%2Fabc"), "s1").unwrap().unwrap(), "4/abc");
        assert!(parse_callback(&req("state=evil&code=x"), "s1").unwrap().is_err());
        assert!(parse_callback(&req("state=s1&error=access_denied"), "s1").unwrap().is_err());
        assert!(parse_callback("GET /favicon.ico HTTP/1.1\r\n\r\n", "s1").is_none());
    }

    #[test]
    fn client_file_accepts_google_download() {
        let c = parse_client(r#"{"installed":{"client_id":"id.apps.googleusercontent.com","client_secret":"sec"}}"#).unwrap();
        assert_eq!((c.id.as_str(), c.secret.as_str()), ("id.apps.googleusercontent.com", "sec"));
        assert!(parse_client(r#"{"web":{}}"#).is_err());
    }

    /// A web server of this test gives answers of some size, or breaks off.
    fn answered(head: &'static str, body: String) -> ureq::http::Response<ureq::Body> {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let at = format!("http://{}", l.local_addr().unwrap());
        std::thread::spawn(move || {
            let (mut s, _) = l.accept().unwrap();
            let _ = s.read(&mut [0u8; 4096]);
            let _ = s.write_all(format!("HTTP/1.1 200 OK\r\n{head}Connection: close\r\n\r\n{body}").as_bytes());
        });
        AGENT.get(&at).call().unwrap()
    }

    #[test]
    fn a_large_answer_is_read_and_a_bad_one_says_why() {
        // 12 MB: more than the web client takes in by itself, which showed as "offline" for ever.
        let long = json!({ "items": [{ "description": "x".repeat(12 << 20) }] }).to_string();
        assert_eq!(whole(&mut answered("", long.clone()), MOST).unwrap()["items"][0]["description"].as_str().unwrap().len(), 12 << 20);
        let e = whole(&mut answered("", long), 11 << 20).unwrap_err();
        assert!(e.contains("larger than 11 MB") && !away(&e), "{e}");
        assert_eq!(whole(&mut answered("", "<html>Sign in to the hotel</html>".into()), MOST).unwrap_err(), ODD);
        assert_eq!(whole(&mut answered("Content-Length: 500\r\n", "{\"items\": [".into()), MOST).unwrap_err(), OFFLINE);
        assert!(away(SLOW) && net(ureq::Error::Timeout(ureq::Timeout::Global)) == SLOW);
    }

    #[test]
    fn a_part_of_an_answer_without_its_list_is_a_fault() {
        let ask = |second: Value| pages(&[], move |q| Ok(if q.is_empty() { json!({ "items": [1], "nextPageToken": "2" }) } else { second.clone() }));
        assert_eq!(ask(json!({ "items": [2] })).unwrap()["items"], json!([1, 2]));
        assert_eq!(ask(json!({ "kind": "calendar#events" })).unwrap()["items"], json!([1]));
        assert_eq!(ask(json!({})).unwrap_err(), ODD);
    }

    /// Only a file that is not there counts as none.
    #[test]
    fn a_trace_of_google_that_cannot_be_read_is_an_error() {
        let d = std::env::temp_dir().join(format!("lifeos-trace-test-{}", random_token(6)));
        std::fs::create_dir_all(&d).unwrap();
        let (none, there) = (d.join("none.json"), d.join("cache.json"));
        std::fs::write(&there, "{ half").unwrap();
        assert!(!any_there(&[none.clone()]).unwrap() && any_there(&[none.clone(), there.clone()]).unwrap(), "one that is damaged is there");
        assert!(any_there(&[d.join("a\0b"), there.clone()]).is_err());
        assert_eq!(bytes_of(&none, NOT_SET_UP).unwrap_err(), NOT_SET_UP);
        assert!(bytes_of(&d, NOT_SET_UP).unwrap_err().starts_with("Could not read"), "a folder of that name is no missing file");
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn calendar_ids_are_encoded_in_paths() {
        assert_eq!(
            url(&["calendars", "en.uk#holiday@group.v.calendar.google.com", "events"], &[("timeMin", "2026-12-17T00:00:00Z")]),
            "https://www.googleapis.com/calendar/v3/calendars/en.uk%23holiday@group.v.calendar.google.com/events?timeMin=2026-12-17T00%3A00%3A00Z"
        );
    }

    #[test]
    fn an_id_never_climbs_out_of_the_events() {
        for id in ["..", ".\t.", "\n..", ".\r\n.", "%2e%2e", "../../x", "a\\..\\..", "x?a=b", "x#y"] {
            let u = url::Url::parse(&url(&["calendars", "c", "events", id], &[])).unwrap();
            assert!(u.path().starts_with("/calendar/v3/calendars/c/events") && u.query().is_none() && u.fragment().is_none(), "{id:?} gives {u}");
        }
    }

    #[test]
    fn events_parse_timed_all_day_and_cancelled() {
        let timed = json!({ "id": "a", "summary": "Gym", "start": { "dateTime": "2026-06-01T18:00:00+01:00" }, "end": { "dateTime": "2026-06-01T19:00:00+01:00" } });
        let e = parse_event("primary", &timed).unwrap();
        assert!(!e.all_day && e.start == "2026-06-01T18:00:00+01:00" && e.title == "Gym");
        let all = json!({ "id": "b", "start": { "date": "2026-12-17" }, "end": { "date": "2026-12-18" } });
        let e = parse_event("primary", &all).unwrap();
        assert!(e.all_day && e.title == "(no title)" && e.end == "2026-12-18");
        assert!(parse_event("primary", &json!({ "id": "c", "status": "cancelled" })).is_none());
        let blank = json!({ "id": "f", "summary": "  ", "start": { "date": "2026-12-17" }, "end": { "date": "2026-12-18" } });
        assert_eq!(parse_event("primary", &blank).unwrap().title, "(no title)");
        let placed = json!({ "id": "d", "location": "Gym", "start": { "date": "2026-12-17" }, "end": { "date": "2026-12-18" } });
        assert_eq!(parse_event("primary", &placed).unwrap().location, "Gym");
        let repeat = json!({ "id": "e_1", "recurringEventId": "e", "start": { "date": "2026-12-17" }, "end": { "date": "2026-12-18" } });
        assert_eq!(parse_event("primary", &repeat).unwrap().recurring_id, "e");
        assert_eq!(parse_event("primary", &all).unwrap().recurring_id, "");
        let asked = |me: &str, sam: &str| json!({ "id": "f", "start": { "date": "2026-12-17" }, "end": { "date": "2026-12-18" }, "attendees": [{ "self": true, "responseStatus": me }, { "responseStatus": sam }] });
        assert!(parse_event("primary", &asked("declined", "accepted")).unwrap().declined);
        assert!(!parse_event("primary", &asked("accepted", "declined")).unwrap().declined, "only his own answer counts");
    }

    #[test]
    fn holiday_and_birthday_calendars_are_hidden() {
        assert!(is_hidden("en.uk#holiday@group.v.calendar.google.com"));
        assert!(is_hidden("addressbook#contacts@group.v.calendar.google.com"));
        assert!(!is_hidden("demo@example.com"));
        let born = json!({ "id": "f", "eventType": "birthday", "start": { "date": "2026-12-17" }, "end": { "date": "2026-12-18" } });
        assert!(parse_event("primary", &born).is_none());
    }

    #[test]
    fn when_clears_the_other_kind() {
        assert_eq!(when("2026-12-17", true), json!({ "date": "2026-12-17", "dateTime": null }));
        assert_eq!(when("2026-12-17T09:00:00Z", false), json!({ "dateTime": "2026-12-17T09:00:00Z", "date": null }));
    }

    #[test]
    fn a_repeat_is_written_from_a_fixed_list() {
        assert_eq!(rule("week", None, false).unwrap(), "RRULE:FREQ=WEEKLY");
        assert_eq!(rule("year", Some(""), true).unwrap(), "RRULE:FREQ=YEARLY");
        assert_eq!(rule("day", Some("2027-03-30"), true).unwrap(), "RRULE:FREQ=DAILY;UNTIL=20270330");
        let timed = rule("month", Some("2027-03-30"), false).unwrap();
        assert!(timed.starts_with("RRULE:FREQ=MONTHLY;UNTIL=2027033") && timed.ends_with('Z') && timed.len() == "RRULE:FREQ=MONTHLY;UNTIL=20270330T225959Z".len(), "{timed}");
        assert!(rule("week;COUNT=1", None, false).is_err() && rule("week", Some("soon"), false).is_err());
    }

    #[test]
    fn a_new_last_day_keeps_the_rest_of_the_rule() {
        let old = "RRULE:FREQ=WEEKLY;INTERVAL=2;UNTIL=20270101;BYDAY=MO,TH";
        assert_eq!(end_rule(old, "2027-03-30", true).unwrap(), "RRULE:FREQ=WEEKLY;INTERVAL=2;BYDAY=MO,TH;UNTIL=20270330");
        assert_eq!(end_rule(old, "", true).unwrap(), "RRULE:FREQ=WEEKLY;INTERVAL=2;BYDAY=MO,TH");
        assert_eq!(end_rule("RRULE:FREQ=DAILY;COUNT=5", "2027-03-30", true).unwrap(), "RRULE:FREQ=DAILY;UNTIL=20270330", "Google takes a count or a last day, never both");
    }

    #[test]
    fn a_note_and_a_repeat_go_along_only_when_given() {
        let start = || json!({ "start": when("2026-12-23T18:00:00Z", false), "end": when("2026-12-23T19:00:00Z", false) });
        let mut body = start();
        with_more(&mut body, &More::default(), false).unwrap();
        assert_eq!(body, start(), "nothing was changed");
        let more = |zone: &str| More { note: Some("Bring the card".into()), note_was: None, repeat: Some("week".into()), until: None, zone: Some(zone.into()) };
        with_more(&mut body, &more("Europe/London"), false).unwrap();
        assert_eq!((&body["description"], &body["recurrence"][0]), (&json!("Bring the card"), &json!("RRULE:FREQ=WEEKLY")));
        assert_eq!((&body["start"]["timeZone"], &body["end"]["timeZone"]), (&json!("Europe/London"), &json!("Europe/London")));
        assert!(with_more(&mut start(), &more("a b"), false).is_err() && with_more(&mut start(), &more(""), false).is_err());
        let e = parse_event("primary", &json!({ "id": "a", "description": "Bring the card", "start": { "date": "2026-12-17" }, "end": { "date": "2026-12-18" } })).unwrap();
        assert_eq!(e.note, "Bring the card");
        // The copy that an older Life OS saved has no note.
        let old = r#"{"id":"a","calendar_id":"c","title":"t","start":"","end":"","all_day":true,"location":"","recurring_id":""}"#;
        assert_eq!(serde_json::from_str::<Event>(old).unwrap().note, "");
    }

    #[test]
    fn offline_answers_from_the_saved_ranges() {
        let ev = |id: &str, cal: &str, s: &str, e: &str| Event { id: id.into(), calendar_id: cal.into(), title: String::new(), start: s.into(), end: e.into(), all_day: true, location: String::new(), recurring_id: String::new(), declined: false, note: String::new(), zone: String::new() };
        let t = |d: &str| secs(d).unwrap();
        let (w0, w1) = (t("2026-12-01"), t("2026-12-31"));
        let wide = vec![(vec!["a", "b"], w0, w1, 100, vec![ev("1", "a", "2026-12-10", "2026-12-11"), ev("2", "b", "2026-12-12", "2026-12-13")])];
        let a = ["a".to_string()];
        // Covered: only the asked calendar and range, and the time it was saved.
        let (at, ids) = cache::answer_for_test(wide, &a, t("2026-12-09"), t("2026-12-20"));
        assert_eq!((at, ids), (100, vec!["1".to_string()]));
        // Not covered: events from every saved range that fit, with no repeats, newest first.
        let two = vec![
            (vec!["a"], t("2026-12-10"), t("2026-12-12"), 200, vec![ev("1", "a", "2026-12-10", "2026-12-11")]),
            (vec!["a"], t("2026-12-11"), t("2026-12-14"), 100, vec![ev("1", "a", "2026-12-10", "2026-12-11"), ev("3", "a", "2026-12-12", "2026-12-13")]),
        ];
        let (at, ids) = cache::answer_for_test(two, &a, t("2026-12-01"), t("2026-12-31"));
        assert_eq!((at, ids), (200, vec!["1".to_string(), "3".to_string()]));
    }

    #[test]
    fn the_copy_outlives_the_bell_and_follows_a_moved_event() {
        let ev = |cal: &str, s: &str, e: &str| Event { id: "1".into(), calendar_id: cal.into(), title: String::new(), start: s.into(), end: e.into(), all_day: false, location: String::new(), recurring_id: String::new(), declined: false, note: String::new(), zone: String::new() };
        let (old, new) = (ev("a", "2026-12-10T09:00:00Z", "2026-12-10T10:00:00Z"), ev("b", "2026-12-14T09:00:00Z", "2026-12-14T10:00:00Z"));
        let (kept, near, wide) = cache::copy_for_test(&old, &new);
        assert_eq!(kept, 1, "twenty short asks push nothing out");
        assert!(near.is_empty(), "it left these two days");
        assert_eq!(wide, ["b 2026-12-14T09:00:00Z"], "once, at its new time");
    }

    #[test]
    fn cache_file_holds_no_token() {
        // The saved copy is only calendars and events: no field can carry a token.
        let s = serde_json::to_string(&cache::Saved::default()).unwrap();
        assert!(!s.contains("token") && s.contains("slices"));
    }

    #[test]
    fn a_file_is_taken_away_once() {
        let path = std::env::temp_dir().join(format!("lifeos-token-test-{}.bin", random_token(6)));
        std::fs::write(&path, b"sealed").unwrap();
        forget(&path).unwrap();
        assert!(!path.exists());
        forget(&path).unwrap(); // already signed out is fine
    }

    #[test]
    fn a_repeat_that_ends_before_its_first_day_goes_as_a_whole() {
        let v = |s: Value| json!({ "start": s });
        assert!(none_left(&v(json!({ "date": "2026-12-24" })), "2026-12-23") && none_left(&v(json!({ "dateTime": "2026-12-24T16:00:00Z" })), "2026-12-23"));
        assert!(!none_left(&v(json!({ "date": "2026-12-24" })), "2026-12-24") && !none_left(&v(json!({ "date": "2026-12-24" })), ""));
    }

    #[test]
    fn a_deleted_event_waits_for_the_undo_bar_and_outlives_the_window() {
        use leaving::{add, hide, keep, late, Gone};
        let dir = std::env::temp_dir().join(format!("life-os-leaving-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let gone = |id: &str| Gone { calendar_id: "demo@example.com".into(), id: id.into() };
        let ev = |id: &str, cal: &str| Event { id: id.into(), calendar_id: cal.into(), title: id.into(), start: String::new(), end: String::new(), all_day: false, location: String::new(), recurring_id: String::new(), declined: false, note: String::new(), zone: String::new() };
        let shows = || hide(&dir, vec![ev("a", "demo@example.com"), ev("b", "demo@example.com"), ev("a", "uni")]).into_iter().map(|e| format!("{} {}", e.id, e.calendar_id)).collect::<Vec<_>>();
        let asked = std::cell::RefCell::new(Vec::<String>::new());
        let google = |answer: R<()>| { let asked = &asked; move |g: &Gone| { asked.borrow_mut().push(g.id.clone()); answer.clone() } };
        let (now, minute) = (Duration::ZERO, Duration::from_secs(60));
        assert_eq!(shows().len(), 3, "no folder yet");

        // Deleted: out of every list, but Google has not heard of it. Undo brings it back.
        add(&dir, &gone("a")).unwrap();
        assert_eq!(shows(), ["b demo@example.com", "a uni"]);
        late(&dir, minute, google(Ok(())));
        assert!(asked.borrow().is_empty(), "its bar may still stand");
        assert!(keep(&dir, "demo@example.com", "a"));
        assert_eq!(shows().len(), 3);
        assert!(!keep(&dir, "demo@example.com", "a"), "a second Undo has nothing to take back");

        // The window closed with the bar. Offline it waits on, then Google deletes it, once.
        add(&dir, &gone("a")).unwrap();
        late(&dir, now, google(Err(OFFLINE.into())));
        late(&dir, now, google(Err("Google Calendar said 503: busy".into())));
        late(&dir, now, google(Err(SLOW.into())));
        assert_eq!(shows().len(), 2);
        late(&dir, now, google(Ok(())));
        late(&dir, now, google(Ok(())));
        assert_eq!(*asked.borrow(), ["a", "a", "a", "a"]);

        // Google says no: the event shows again.
        add(&dir, &gone("b")).unwrap();
        late(&dir, now, google(Err("Google Calendar said 403: not yours".into())));
        assert_eq!(shows().len(), 3);
        // A repeat as a whole: every day of it is out, and Undo brings all back.
        let day = |id: &str| Event { recurring_id: "run".into(), ..ev(id, "demo@example.com") };
        add(&dir, &gone("run")).unwrap();
        assert_eq!(hide(&dir, vec![day("run_1"), day("run_2"), ev("b", "demo@example.com")]).len(), 1);
        assert!(keep(&dir, "demo@example.com", "run"));
        std::fs::write(dir.join("broken.json"), "{").unwrap();
        assert_eq!(shows().len(), 3);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
