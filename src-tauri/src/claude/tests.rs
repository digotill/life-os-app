//! A made-up Claude on 127.0.0.1. No test ever asks the real one: `door()` has no key while tests run.

use super::*;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::{atomic::{AtomicBool, Ordering}, Arc, Mutex};
use std::time::Instant;

/// What the made-up one does with one request.
pub(crate) enum Act {
    /// An answer of these blocks, as a stream, with this `stop_reason`.
    Say(Vec<Value>, &'static str),
    /// A fault, with more lines for the head of the answer.
    No(u16, &'static str, Value),
    /// The lines of a stream as they stand here, and then the line closes.
    Raw(String),
    /// The start of an answer, and then nothing more for as long as somebody listens.
    Hang(Vec<Value>),
}

/// The made-up one, and what it was asked: the head and the body of each request.
pub(crate) struct Fake { pub(crate) door: Door, seen: Arc<Mutex<Vec<(String, Value)>>>, pub(crate) gone: Arc<AtomicBool> }
impl Fake {
    pub(crate) fn new(acts: Vec<Act>) -> Fake {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let door = Door { url: format!("http://127.0.0.1:{}", l.local_addr().unwrap().port()), key: "sk-ant-made-up".into(), test: true };
        let (seen, gone) = (Arc::new(Mutex::new(vec![])), Arc::new(AtomicBool::new(false)));
        let (s, g) = (seen.clone(), gone.clone());
        std::thread::spawn(move || for act in acts {
            let Ok((mut c, _)) = l.accept() else { return };
            let mut r = BufReader::new(c.try_clone().unwrap());
            let (mut head, mut line) = (String::new(), String::new());
            while r.read_line(&mut line).is_ok_and(|n| n > 2) { head.push_str(&line); line.clear(); }
            let long = head.lines().find_map(|l| l.to_lowercase().strip_prefix("content-length: ").and_then(|n| n.trim().parse().ok())).unwrap_or(0);
            let mut body = vec![0; long];
            r.read_exact(&mut body).unwrap();
            s.lock().unwrap().push((head.to_lowercase(), serde_json::from_slice(&body).unwrap()));
            let ok = "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\nconnection: close\r\n\r\n";
            let _ = match act {
                Act::Say(blocks, stop) => write!(c, "{ok}{}{}", start(&blocks), finish(stop)),
                Act::Raw(t) => write!(c, "{ok}{t}"),
                Act::No(n, more, body) => { let b = body.to_string(); write!(c, "HTTP/1.1 {n} No\r\ncontent-type: application/json\r\n{more}content-length: {}\r\nconnection: close\r\n\r\n{b}", b.len()) }
                Act::Hang(blocks) => {
                    let _ = write!(c, "{ok}{}", start(&blocks));
                    // The words that keep the line open, until the other side closes it.
                    while write!(c, "event: ping\ndata: {{\"type\": \"ping\"}}\n\n").is_ok() { std::thread::sleep(Duration::from_millis(20)); }
                    g.store(true, Ordering::Relaxed);
                    Ok(())
                }
            };
        });
        Fake { door, seen, gone }
    }
    pub(crate) fn asked(&self) -> Vec<Value> { self.seen.lock().unwrap().iter().map(|s| s.1.clone()).collect() }
    fn heads(&self) -> Vec<String> { self.seen.lock().unwrap().iter().map(|s| s.0.clone()).collect() }
}

fn event(e: Value) -> String { format!("event: {}\r\ndata: {e}\r\n\r\n", e["type"].as_str().unwrap()) }
/// The start of a stream with these blocks, in small pieces, as the docs show it.
fn start(blocks: &[Value]) -> String {
    let mut t = event(json!({ "type": "message_start", "message": { "id": "msg_1", "type": "message", "role": "assistant", "content": [], "model": "claude-opus-5-6", "stop_reason": null, "usage": { "input_tokens": 25, "output_tokens": 1 } } }));
    for (i, b) in blocks.iter().enumerate() {
        let (mut empty, mut pieces) = (b.clone(), vec![]);
        let halves = |s: &str| { let m = s.char_indices().nth(s.chars().count() / 2).map_or(0, |c| c.0); [s[..m].to_string(), s[m..].to_string()] };
        match b["type"].as_str().unwrap() {
            "text" => { empty["text"] = "".into(); empty.as_object_mut().unwrap().remove("citations"); pieces.extend(halves(b["text"].as_str().unwrap()).map(|t| json!({ "type": "text_delta", "text": t })));
                pieces.extend(b["citations"].as_array().into_iter().flatten().map(|c| json!({ "type": "citations_delta", "citation": c }))); }
            "thinking" => { (empty["thinking"], empty["signature"]) = ("".into(), "".into()); pieces.push(json!({ "type": "thinking_delta", "thinking": b["thinking"] })); pieces.push(json!({ "type": "signature_delta", "signature": b["signature"] })); }
            "tool_use" | "server_tool_use" => { empty["input"] = json!({}); pieces.extend(halves(&b["input"].to_string()).map(|t| json!({ "type": "input_json_delta", "partial_json": t }))); }
            _ => {}
        }
        t += &event(json!({ "type": "content_block_start", "index": i, "content_block": empty }));
        t += &event(json!({ "type": "ping" }));
        for p in pieces { t += &event(json!({ "type": "content_block_delta", "index": i, "delta": p })); }
        t += &event(json!({ "type": "content_block_stop", "index": i }));
    }
    t
}
fn finish(stop: &str) -> String {
    event(json!({ "type": "message_delta", "delta": { "stop_reason": stop, "stop_sequence": null }, "usage": { "output_tokens": 15 } })) + &event(json!({ "type": "something_new", "x": 1 })) + &event(json!({ "type": "message_stop" }))
}
pub(crate) fn text(t: &str) -> Value { json!({ "type": "text", "text": t }) }
pub(crate) fn call(id: &str, name: &str, input: Value) -> Value { json!({ "type": "tool_use", "id": id, "name": name, "input": input }) }
fn think() -> Value { json!({ "type": "thinking", "thinking": "", "signature": "c2lnbmVk", "new_field": [1, 2] }) }
fn error(kind: &str, message: &str) -> Value { json!({ "type": "error", "error": { "type": kind, "message": message }, "request_id": "req_1" }) }
fn go(f: &Fake, a: Ask) -> Result<Reply, Fault> { f.door.ask(a, &|| false) }
fn q() -> Ask { Ask::new(Kind::Lesson, "Rules.", "How are you?", 60) }

#[test]
fn a_stream_comes_in_pieces_and_ends_as_one_answer() {
    let f = Fake::new(vec![Act::Say(vec![think(), text("Olá, dear 🌍 world")], "end_turn")]);
    let mut said = vec![];
    let r = f.door.talk(&mut q(), &|| false, &mut |p| if let Piece::Text(t) = p { said.push(t.to_string()) }, &mut |_| unreachable!()).unwrap();
    assert_eq!((r.text().as_str(), said.concat().as_str(), said.len()), ("Olá, dear 🌍 world", "Olá, dear 🌍 world", 2));
    let (head, body) = (f.heads().remove(0), f.asked().remove(0));
    assert!(head.starts_with("post /v1/messages ") && head.contains("x-api-key: sk-ant-made-up") && head.contains("anthropic-version: 2026-10-21"));
    assert_eq!(body, json!({ "model": "claude-sonnet-5-6", "max_tokens": 16_000, "stream": true, "output_config": { "effort": "medium" }, "system": [{ "type": "text", "text": "Rules." }], "messages": [{ "role": "user", "content": [{ "type": "text", "text": "How are you?" }] }] }));
}

#[test]
fn tools_run_and_the_blocks_go_back_as_they_came() {
    let first = vec![think(), text("I look."), call("t1", "read", json!({ "file": "notes/Ideas.md" })), call("t2", "find", json!({}))];
    let f = Fake::new(vec![Act::Say(first.clone(), "tool_use"), Act::Say(vec![text("Two ideas.")], "end_turn")]);
    let mut a = Ask { kind: Kind::Jarvis, tools: vec![json!({ "name": "read", "input_schema": { "type": "object" } })], ..q() };
    let mut ran = vec![];
    let r = f.door.talk(&mut a, &|| false, &mut |_| {}, &mut |b| { ran.push(b.clone()); if b["name"] == "read" { Told { text: "- fly a kite".into(), bad: false } } else { Told { text: "No.".into(), bad: true } } }).unwrap();
    assert_eq!(r.text(), "Two ideas.");
    assert_eq!(ran, first[2..]);
    let asked = f.asked();
    assert_eq!(asked[1]["messages"], json!([
        { "role": "user", "content": [{ "type": "text", "text": "How are you?" }] },
        { "role": "assistant", "content": first },
        { "role": "user", "content": [{ "type": "tool_result", "tool_use_id": "t1", "content": "- fly a kite" }, { "type": "tool_result", "tool_use_id": "t2", "content": "No.", "is_error": true }] },
    ]));
    // Only the end grows, and the start is kept for the next time.
    assert_eq!((&asked[0]["system"], &asked[0]["tools"]), (&asked[1]["system"], &asked[1]["tools"]));
    assert_eq!((&asked[0]["cache_control"], &asked[0]["system"][0]["cache_control"]), (&json!({ "type": "ephemeral" }), &json!({ "type": "ephemeral" })));
    assert_eq!(a.messages.len(), 4);
}

#[test]
fn a_search_on_the_server_goes_on_after_a_pause() {
    let search = vec![text("I search."), json!({ "type": "server_tool_use", "id": "s1", "name": "web_search", "input": { "query": "sunrise" } }),
        json!({ "type": "web_search_tool_result", "tool_use_id": "s1", "content": [{ "type": "web_search_result", "url": "https://one.test", "title": "One", "encrypted_content": "abc" }] })];
    let end = json!({ "type": "text", "text": "At six.", "citations": [{ "type": "web_search_result_location", "url": "https://one.test", "encrypted_index": "x" }] });
    let f = Fake::new(vec![Act::Say(search.clone(), "pause_turn"), Act::Say(vec![end.clone()], "end_turn")]);
    let mut a = q().tools(vec![web_search(4)]);
    let r = f.door.talk(&mut a, &|| false, &mut |_| {}, &mut |_| unreachable!()).unwrap();
    assert_eq!((r.text().as_str(), &r.content[0]), ("At six.", &end));
    assert_eq!(f.asked()[1]["messages"][1], json!({ "role": "assistant", "content": search }));
    assert_eq!(f.asked()[1]["messages"].as_array().unwrap().len(), 2, "no words of ours after a pause");
    // What it says before it looks is not the answer.
    assert_eq!(Reply { content: [search, vec![end]].concat(), ..Reply::default() }.text(), "At six.");
}

#[test]
fn a_fault_that_passes_is_tried_again_at_the_time_the_server_names() {
    let f = Fake::new(vec![Act::No(429, "retry-after: 1\r\n", error("rate_limit_error", "slow down")), Act::No(529, "retry-after: 0\r\n", error("overloaded_error", "")), Act::Say(vec![text("Here.")], "end_turn")]);
    let at = Instant::now();
    assert_eq!(go(&f, q()).unwrap().text(), "Here.");
    assert!(at.elapsed() >= Duration::from_secs(1) && f.asked().len() == 3);
    // Three tries, then its own words.
    let f = Fake::new((0..3).map(|_| Act::No(503, "retry-after: 0\r\n", Value::Null)).collect());
    assert_eq!(go(&f, q()).unwrap_err(), Fault::Down);
    // A wait that is longer than the question may take is no wait at all.
    let f = Fake::new(vec![Act::No(429, "retry-after: 600\r\n", error("rate_limit_error", ""))]);
    assert_eq!((go(&f, q()).unwrap_err(), f.asked().len()), (Fault::Busy, 1));
}

#[test]
fn a_fault_that_stays_is_asked_once() {
    for (act, want) in [
        (Act::No(401, "", error("authentication_error", "invalid x-api-key")), Fault::BadKey),
        (Act::No(400, "", error("invalid_request_error", "Your credit balance is too low to access the Anthropic API. Please go to Plans & Billing to upgrade or purchase credits.")), Fault::Spent),
        (Act::No(429, "", json!({ "type": "error", "error": { "type": "rate_limit_error", "message": "You have reached your API usage limits: ...", "details": { "error_code": "enforced_spend_limit_reached" } } })), Fault::Spent),
        (Act::No(500, "x-should-retry: false\r\n", error("api_error", "")), Fault::Down),
        (Act::Say(vec![text("I can"), call("t1", "read", json!({}))], "refusal"), Fault::Refused),
        (Act::Say(vec![text("A long")], "max_tokens"), Fault::Long),
        (Act::Say(vec![], "model_context_window_exceeded"), Fault::Full),
    ] {
        let f = Fake::new(vec![act]);
        let mut a = q();
        // Nothing of such an answer runs or stays.
        assert_eq!(f.door.talk(&mut a, &|| false, &mut |_| {}, &mut |_| unreachable!()).unwrap_err(), want);
        assert_eq!((a.messages.len(), f.asked().len()), (1, 1), "{want:?}");
    }
    // Nobody at the door.
    let gone = Door { url: "http://127.0.0.1:9".into(), key: "sk-ant-made-up".into(), test: true };
    assert_eq!(gone.ask(q(), &|| false).unwrap_err(), Fault::Offline);
}

#[test]
fn an_error_in_the_middle_of_a_stream_is_tried_again_only_before_the_first_word() {
    let bad = event(error("overloaded_error", "Overloaded"));
    let f = Fake::new(vec![Act::Raw(start(&[think()]) + &bad), Act::Say(vec![text("Here.")], "end_turn")]);
    assert_eq!(go(&f, q()).unwrap().text(), "Here.");
    let f = Fake::new(vec![Act::Raw(start(&[text("Half an")]) + &bad)]);
    assert_eq!((go(&f, q()).unwrap_err(), f.asked().len()), (Fault::Down, 1));
    // A line that breaks off is not an answer.
    let f = Fake::new(vec![Act::Raw(start(&[text("Half an")]))]);
    assert_eq!(go(&f, q()).unwrap_err(), Fault::Offline);
}

#[test]
fn stop_ends_an_answer_in_the_middle_and_closes_the_line() {
    let f = Fake::new(vec![Act::Hang(vec![text("Once upon a time")])]);
    let (stop, mut a, mut said) = (AtomicBool::new(false), q(), String::new());
    let at = Instant::now();
    let r = f.door.talk(&mut a, &|| stop.load(Ordering::Relaxed), &mut |p| if let Piece::Text(t) = p { said.push_str(t); if said.ends_with("time") { stop.store(true, Ordering::Relaxed); } }, &mut |_| unreachable!());
    assert_eq!((r.unwrap_err(), said.as_str(), a.messages.len()), (Fault::Stopped, "Once upon a time", 1));
    assert!(at.elapsed() < Duration::from_secs(5));
    // The other side sees that nobody listens any more, so nothing more is written, and paid, there.
    for _ in 0..200 { if f.gone.load(Ordering::Relaxed) { break; } std::thread::sleep(Duration::from_millis(20)); }
    assert!(f.gone.load(Ordering::Relaxed));
    // Stop while a tool runs: the round is whole, so the chat can go on, and the next tool never starts.
    let f = Fake::new(vec![Act::Say(vec![call("t1", "read", json!({})), call("t2", "read", json!({}))], "tool_use")]);
    let (stop, mut a, mut ran) = (AtomicBool::new(false), q(), 0);
    let r = f.door.talk(&mut a, &|| stop.load(Ordering::Relaxed), &mut |_| {}, &mut |_| { ran += 1; stop.store(true, Ordering::Relaxed); Told { text: "x".into(), bad: false } });
    assert_eq!((r.unwrap_err(), ran, a.messages.len()), (Fault::Stopped, 1, 3));
    assert_eq!(a.messages[2]["content"][1]["is_error"], true);
}

#[test]
fn a_dead_line_ends_at_its_time() {
    let f = Fake::new(vec![Act::Hang(vec![])]);
    let at = Instant::now();
    assert_eq!(f.door.ask(Ask { limit: Duration::from_secs(1), ..q() }, &|| false).unwrap_err(), Fault::Slow);
    assert!(at.elapsed() < Duration::from_secs(3));
}

#[test]
fn the_time_is_for_all_rounds_and_not_for_the_tools() {
    let wait = || Act::No(429, "retry-after: 1\r\n", error("rate_limit_error", ""));
    let f = Fake::new(vec![wait(), wait(), Act::Say(vec![text("I search.")], "pause_turn"), Act::Hang(vec![])]);
    let at = Instant::now();
    // Two of the three seconds are gone when the pause comes.
    assert_eq!(go(&f, Ask { limit: Duration::from_secs(3), ..q() }).unwrap_err(), Fault::Slow);
    assert!(at.elapsed() < Duration::from_millis(4500) && f.asked().len() == 4, "{:?}", at.elapsed());
    let f = Fake::new(vec![Act::Say(vec![call("t1", "read", json!({}))], "tool_use"), Act::Say(vec![text("Here.")], "end_turn")]);
    let r = f.door.talk(&mut Ask { limit: Duration::from_secs(2), ..q() }, &|| false, &mut |_| {}, &mut |_| { std::thread::sleep(Duration::from_millis(2500)); Told { text: "x".into(), bad: false } });
    assert_eq!(r.unwrap().text(), "Here.");
}

#[test]
fn an_answer_in_the_wrong_shape_is_asked_once_more() {
    let shape = json!({ "type": "object", "properties": { "n": { "type": "integer" } }, "required": ["n"], "additionalProperties": false });
    let f = Fake::new(vec![Act::Say(vec![text("{")], "schema_enforcement_failed"), Act::Say(vec![text("{\"n\":1}")], "end_turn")]);
    assert_eq!(go(&f, q().shape(shape.clone())).unwrap().text(), "{\"n\":1}");
    assert_eq!(f.asked()[1]["output_config"], json!({ "effort": "medium", "format": { "type": "json_schema", "schema": shape } }));
    assert_eq!(f.asked()[0], f.asked()[1]);
    let f = Fake::new(vec![Act::Say(vec![], "schema_enforcement_failed"), Act::Say(vec![], "schema_enforcement_failed")]);
    assert_eq!(go(&f, q()).unwrap_err(), Fault::Shape);
}

#[test]
fn the_check_of_the_key_is_tiny_and_speaks_plainly() {
    let f = Fake::new(vec![Act::Say(vec![text("OK")], "end_turn"), Act::No(401, "", error("authentication_error", "invalid x-api-key"))]);
    assert_eq!(key::check(Ok(f.door.clone())).unwrap(), "The key works.");
    assert_eq!(key::check(Ok(f.door.clone())).unwrap_err(), BAD_KEY);
    let b = f.asked().remove(0);
    assert_eq!((&b["model"], &b["max_tokens"], &b["thinking"], b.get("system")), (&json!("claude-haiku-5-5"), &json!(16), &json!({ "type": "disabled" }), None));
    assert_eq!(key::check(Err(Fault::NoKey)).unwrap_err(), NO_KEY);
}

#[test]
fn a_test_has_no_way_to_the_real_one() { assert_eq!(door().err(), Some(Fault::NoKey)); }

#[test]
fn each_feature_has_its_model_and_its_effort() {
    let of = |k: Kind| { let s = k.set(); (s.model, s.effort) };
    assert_eq!(of(Kind::Jarvis), ("claude-opus-5-6", "medium"));
    for (name, model) in [("fable", "claude-fable-5-2"), ("opus", "claude-opus-5-6"), ("sonnet", "claude-sonnet-5-6"), ("haiku", "claude-haiku-5-5"), ("a new one", "claude-opus-5-6")] { assert_eq!(of(Kind::jarvis(name)), (model, "medium")); }
    assert_eq!(of(Kind::Make), ("claude-opus-5-6", "high"));
    assert_eq!(of(Kind::Trips), ("claude-opus-5-6", "medium"));
    for k in [Kind::Search, Kind::Day, Kind::Picks, Kind::News, Kind::Lesson, Kind::Shopping, Kind::Recipes, Kind::Songs, Kind::Buy, Kind::Dump, Kind::Gym] { assert_eq!(of(k).0, "claude-sonnet-5-6"); }
    for k in [Kind::Dictation, Kind::Spoken] { assert_eq!(of(k), ("claude-haiku-5-5", "low")); }
}
