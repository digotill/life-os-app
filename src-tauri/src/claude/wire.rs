//! One request to Claude and its stream. The answer always comes as a stream, so a long one never runs into a time limit of
//! the line, and it can end in the middle.

use super::{made::{Made, Piece}, used, Door, Fault, Kind, Reply, Stop};
use serde_json::Value;
use std::io::{BufRead, BufReader, Read};
use std::sync::{mpsc, Arc, LazyLock};
use std::time::{Duration, Instant};

/// The form of the questions and the answers. A newer one can change them: read its page before you change this.
const VERSION: &str = "2026-10-21";
/// The first try and two more.
const TRIES: u32 = 3;
/// While Claude thinks, the stream still says something now and then. This long without a word, the line is dead.
const QUIET: Duration = Duration::from_secs(90);
/// Longer than any answer, so a server that never stops cannot fill the memory.
const MOST: u64 = 64 << 20;

/// The key goes to this one address: no other one, and no step down to http.
static AGENT: LazyLock<ureq::Agent> = LazyLock::new(|| agent(false));
fn agent(test: bool) -> ureq::Agent {
    let c = ureq::Agent::config_builder().https_only(!test).max_redirects(0).http_status_as_error(false).timeout_connect(Some(Duration::from_secs(10)));
    if test { c.proxy(None).build().into() } else { c.build().into() }
}

/// What the thread at the line sends over.
enum Got { Event(Value), No { status: u16, after: Option<Duration>, again: Option<bool>, body: Value }, Lost(Fault), End }

/// A try that failed, and whether another one can help, and when.
struct Miss { fault: Fault, again: bool, after: Option<Duration> }

impl Door {
    /// Sends one request and puts its answer together. A fault that passes is tried again, unless words of the answer are on
    /// the screen already. All of it is over at `end`.
    pub(super) fn send(&self, kind: Kind, body: &Value, end: Instant, stop: Stop, say: &mut dyn FnMut(Piece)) -> Result<Reply, Fault> {
        let body = Arc::new(body.to_string());
        let mut n = 1;
        loop {
            let mut shown = false;
            let miss = match self.once(kind, &body, end, stop, &mut |p| { shown |= matches!(p, Piece::Text(_)); say(p) }) { Ok(r) => return Ok(r), Err(m) => m };
            // The time that the server names, else half a second, then one.
            let rest = miss.after.unwrap_or(Duration::from_millis(500 << (n - 1)));
            if !miss.again || shown || n >= TRIES || Instant::now() + rest >= end { return Err(miss.fault); }
            let until = Instant::now() + rest;
            while Instant::now() < until {
                if stop() { return Err(Fault::Stopped); }
                std::thread::sleep(Duration::from_millis(50));
            }
            n += 1;
        }
    }

    fn once(&self, kind: Kind, body: &Arc<String>, end: Instant, stop: Stop, say: &mut dyn FnMut(Piece)) -> Result<Reply, Miss> {
        let out = |fault| Miss { fault, again: false, after: None };
        if stop() { return Err(out(Fault::Stopped)); }
        if Instant::now() >= end { return Err(out(Fault::Slow)); }
        // The line has a thread of its own, so Stop never waits for it. It sees that nobody listens at its next word, and closes.
        let (tx, rx) = mpsc::channel();
        let (door, body) = (self.clone(), body.clone());
        std::thread::spawn(move || door.line(&body, end.saturating_duration_since(Instant::now()), &tx));
        let mut made = Made::default();
        let mut heard = Instant::now();
        let miss = loop {
            if stop() { break out(Fault::Stopped); }
            if Instant::now() >= end { break out(Fault::Slow); }
            match rx.recv_timeout(Duration::from_millis(100)) {
                Ok(Got::Event(e)) => {
                    heard = Instant::now();
                    // An error can still come in the middle of a good answer.
                    if e["type"] == "error" { let fault = fault(0, &e); break Miss { again: matches!(fault, Fault::Busy | Fault::Down), fault, after: None }; }
                    if let Some(p) = made.take(&e) { say(p); }
                    if made.whole { used::count(kind, &made.model, &made.usage); return Ok(made.reply()); }
                }
                Ok(Got::No { status, after, again, body }) => {
                    let fault = fault(status, &body);
                    // Used up stays used up, so nothing asks again. Else the server knows best.
                    let again = !matches!(fault, Fault::Spent) && again.unwrap_or(matches!(status, 408 | 409 | 429 | 500..));
                    break Miss { fault, again, after };
                }
                Ok(Got::Lost(fault)) => break Miss { again: fault == Fault::Offline, fault, after: None },
                Ok(Got::End) | Err(mpsc::RecvTimeoutError::Disconnected) => break Miss { fault: Fault::Offline, again: true, after: None },
                Err(mpsc::RecvTimeoutError::Timeout) if heard.elapsed() > QUIET => break out(Fault::Slow),
                Err(mpsc::RecvTimeoutError::Timeout) => {}
            }
        };
        // Half an answer counts as well, with the numbers that came.
        if !made.usage.is_null() { used::count(kind, &made.model, &made.usage); }
        Err(miss)
    }

    /// Runs on the thread of the line: asks, and passes on each event until the end or until nobody listens.
    fn line(&self, body: &str, limit: Duration, tx: &mpsc::Sender<Got>) {
        let (web, end) = (if self.test { &agent(true) } else { &*AGENT }, Instant::now() + limit);
        let sent = web.post(format!("{}/v1/messages", self.url)).config().timeout_global(Some(limit)).build()
            .header("x-api-key", &self.key).header("anthropic-version", VERSION).header("content-type", "application/json").header("user-agent", crate::updates::net::UA).send(body);
        let mut res = match sent { Ok(r) => r, Err(e) => { let _ = tx.send(Got::Lost(lost(&e))); return; } };
        let status = res.status().as_u16();
        if status != 200 {
            let head = |k: &str| res.headers().get(k).and_then(|v| v.to_str().ok()).map(|v| v.trim().to_string());
            let (after, again) = (head("retry-after").and_then(|v| wait(&v)), head("x-should-retry").and_then(|v| v.parse().ok()));
            let body = res.body_mut().with_config().limit(64 << 10).read_to_string().ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
            let _ = tx.send(Got::No { status, after, again, body });
            return;
        }
        let mut lines = BufReader::new(res.body_mut().as_reader().take(MOST));
        let (mut line, mut data) = (vec![], String::new());
        loop {
            line.clear();
            match lines.read_until(b'\n', &mut line) {
                Ok(0) => { let _ = tx.send(Got::End); return; }
                Err(_) => { let _ = tx.send(Got::Lost(if Instant::now() >= end { Fault::Slow } else { Fault::Offline })); return; }
                Ok(_) => {}
            }
            let text = String::from_utf8_lossy(&line);
            let text = text.trim_end_matches(['\r', '\n']);
            // An empty line ends an event. Its name stands in the data as well, so the `event:` line is not needed.
            if let Some(d) = text.strip_prefix("data:") { data.push_str(d.strip_prefix(' ').unwrap_or(d)); data.push('\n'); }
            else if text.is_empty() && !data.is_empty() {
                if let Ok(e) = serde_json::from_str(&data) && tx.send(Got::Event(e)).is_err() { return; }
                data.clear();
            }
        }
    }
}

/// `retry-after` holds seconds or a date.
fn wait(v: &str) -> Option<Duration> {
    if let Ok(s) = v.parse::<f64>() { return (0.0..86_400.0).contains(&s).then(|| Duration::from_secs_f64(s)); }
    chrono::DateTime::parse_from_rfc2822(v).ok().map(|t| (t.to_utc() - chrono::Utc::now()).to_std().unwrap_or_default())
}

/// The words of the network can hold the address and more, so only the kind of its fault goes on.
fn lost(e: &ureq::Error) -> Fault { if matches!(e, ureq::Error::Timeout(t) if !matches!(t, ureq::Timeout::Connect | ureq::Timeout::Resolve)) { Fault::Slow } else { Fault::Offline } }

/// An error of the server in the words of the app. In a stream it has no status, there its type says it.
fn fault(status: u16, body: &Value) -> Fault {
    let e = &body["error"];
    let (kind, code, text) = (e["type"].as_str().unwrap_or(""), e["details"]["error_code"].as_str().unwrap_or(""), e["message"].as_str().unwrap_or(""));
    // No credits left has no code of its own, only these words from the docs. A limit that the user set comes as a 400.
    let spent = ["Your credit balance is too low", "You have reached your"].iter().any(|t| text.starts_with(t));
    match (status, kind) {
        _ if spent || code == "enforced_spend_limit_reached" => Fault::Spent,
        (402, _) | (_, "billing_error") => Fault::Spent,
        // No code of its own as well. The docs name this header in its words: such a key has to say with each question which workspace.
        (400, _) if text.contains("anthropic-workspace-id") => Fault::Wide,
        (401, _) | (_, "authentication_error") => Fault::BadKey,
        (403, _) | (_, "permission_error") => Fault::NotAllowed,
        // The address is always the same, so what is not there is the model. The docs: the answer is the same for one that this
        // account may not use and for one that does not exist.
        (404, _) | (_, "not_found_error") => Fault::NoModel,
        (429, _) | (_, "rate_limit_error") => Fault::Busy,
        (408 | 504, _) | (_, "timeout_error") => Fault::Slow,
        (500.., _) | (_, "api_error" | "overloaded_error") => Fault::Down,
        (n, _) => Fault::Bad(n),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn each_error_of_the_server_has_plain_words() {
        let f = |status, kind: &str, text: &str, code: Option<&str>| fault(status, &json!({ "type": "error", "error": { "type": kind, "message": text, "details": code.map(|c| json!({ "error_code": c })) } }));
        assert_eq!(f(401, "authentication_error", "invalid x-api-key", None), Fault::BadKey);
        assert_eq!(f(403, "permission_error", "", None), Fault::NotAllowed);
        assert_eq!(f(400, "invalid_request_error", "This API key is not scoped to a workspace, so this request must include the anthropic-workspace-id header with the ID of the workspace to use.", None), Fault::Wide);
        assert_eq!(f(404, "not_found_error", "model: claude-opus-5-6", None), Fault::NoModel);
        assert_eq!(f(429, "rate_limit_error", "This request would exceed your rate limit", None), Fault::Busy);
        // Three ways to be out of credits, as the docs list them.
        assert_eq!(f(429, "rate_limit_error", "You have reached your API usage limits: ...", Some("enforced_spend_limit_reached")), Fault::Spent);
        assert_eq!(f(400, "invalid_request_error", "You have reached your specified API usage limits. ...", None), Fault::Spent);
        assert_eq!(f(400, "invalid_request_error", "Your credit balance is too low to access the Anthropic API.", None), Fault::Spent);
        assert_eq!(f(402, "billing_error", "", None), Fault::Spent);
        assert_eq!(f(529, "overloaded_error", "", None), Fault::Down);
        assert_eq!(f(0, "overloaded_error", "", None), Fault::Down);
        // The words of the server can hold the question, so they never show.
        let bad = f(400, "invalid_request_error", "messages.1: SECRET", None);
        assert!(bad == Fault::Bad(400) && !bad.to_string().contains("SECRET"));
        assert_eq!(fault(502, &Value::Null), Fault::Down);
    }

    #[test]
    fn the_server_names_the_wait_in_seconds_or_as_a_date() {
        assert_eq!(wait("2"), Some(Duration::from_secs(2)));
        assert_eq!(wait("0.5"), Some(Duration::from_millis(500)));
        assert_eq!(wait("Mon, 01 Jan 2024 00:00:00 GMT"), Some(Duration::ZERO));
        assert!(wait("-1").is_none() && wait("soon").is_none());
    }
}
