//! Claude: the one place that asks it, over https, with a key of the user's own. `platform.claude.com/docs` describes the calls.
//! - `mod.rs`: which model and how much thought for each feature, the plain words for each fault, one question, and the
//!   loop with tools.
//! - `wire.rs`: one request and its stream, the second and third try, the stop at any moment.
//! - `made.rs`: the pieces of a stream back into one answer, with every block as it came.
//! - `key.rs`: the key, sealed by Windows, and its field on the page of Jarvis.
//! - `used.rs`: what this month used, by feature.
//!
//! What goes out is put together by the features themselves, never here. No question, no answer and no key is ever logged.

pub mod key;
mod made;
pub(crate) mod used;
mod wire;
#[cfg(test)]
pub(crate) mod tests;

pub(crate) use made::Piece;
use serde_json::{json, Value};
use std::time::{Duration, Instant};

/// The features that ask Claude. The name is the one in the count of the month.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind { Jarvis, JarvisFable, JarvisSonnet, JarvisHaiku, JarvisTalk, Search, Day, Picks, News, Lesson, Dictation, Spoken, Shopping, Check, Make, Trips, Recipes, Songs, Buy, Dump, Gym }

const FABLE: &str = "claude-fable-5-2";
const OPUS: &str = "claude-opus-5-6";
const SONNET: &str = "claude-sonnet-5-6";
const HAIKU: &str = "claude-haiku-5-5";

/// How one feature asks. `room` is for the thought and the answer together, so it is wide: too little cuts the answer off.
pub(crate) struct Set { pub name: &'static str, pub model: &'static str, pub effort: &'static str, room: u32, /** the start of the question is asked again within minutes */ keep: bool }

impl Kind {
    pub(crate) fn set(self) -> Set {
        let s = |name, model, effort, room, keep| Set { name, model, effort, room, keep };
        match self {
            // It looks things up in many files before it speaks. Medium is where the docs say to start.
            Kind::Jarvis => s("Jarvis", OPUS, "medium", 32_000, true),
            // The models that he can choose on the page. The count of the month holds them as one.
            Kind::JarvisFable => s("Jarvis", FABLE, "medium", 32_000, true),
            Kind::JarvisSonnet => s("Jarvis", SONNET, "medium", 32_000, true),
            // The small model skips a look into a file at low, and then it guesses.
            Kind::JarvisHaiku => s("Jarvis", HAIKU, "medium", 16_000, true),
            // Spoken, and heard: the first word has to come soon.
            Kind::JarvisTalk => s("Jarvis", SONNET, "low", 16_000, true),
            // One search with words that are fixed, then a short report.
            Kind::Search => s("Jarvis", SONNET, "low", 8_000, false),
            // One small step, or a plan of a few lines, while the user waits.
            Kind::Day => s("Your day", SONNET, "low", 8_000, false),
            // Nobody waits for these two, and a wrong pick or a wrong line stays for days. They run once a day at most, so
            // nothing of them is kept for a next time: keeping costs more than sending.
            Kind::Picks => s("For you", SONNET, "medium", 32_000, false),
            Kind::News => s("Updates", SONNET, "medium", 32_000, false),
            Kind::Lesson => s("Lessons", SONNET, "medium", 16_000, false),
            // A few reasons from facts that are all in the question, while the owner waits.
            Kind::Shopping => s("Shopping", SONNET, "low", 8_000, false),
            // Looks online and gives back things to keep (online.rs). A plan weighs wind, sun and crowds against each other.
            Kind::Trips => s("Travel", OPUS, "medium", 32_000, false),
            Kind::Recipes => s("Meals", SONNET, "medium", 32_000, false),
            Kind::Songs => s("Music", SONNET, "medium", 32_000, false),
            Kind::Buy => s("Shopping", SONNET, "medium", 32_000, false),
            // Up to an hour of talk into three lists, and nothing of it may go missing.
            Kind::Dump => s("Brain dump", SONNET, "medium", 32_000, false),
            // A look at all workouts together: what is missing, what is too much.
            Kind::Gym => s("Fitness", SONNET, "medium", 16_000, false),
            // Four and eight seconds are all there is, and the work is copying.
            Kind::Dictation => s("Dictation", HAIKU, "low", 4_000, true),
            Kind::Spoken => s("Spoken orders", HAIKU, "low", 2_000, true),
            // A whole page of code that has to work at once. The room is what the docs advise for a stream; a longer one goes on (make/write.rs).
            Kind::Make => s("Make", OPUS, "high", 64_000, true),
            Kind::Check => s("Check of the key", HAIKU, "low", 16, false),
        }
    }
    /// The model of the chat, by the name the page and settings.json have for it. An unknown one is the usual one.
    pub(crate) fn jarvis(model: &str) -> Kind { match model { "fable" => Kind::JarvisFable, "sonnet" => Kind::JarvisSonnet, "haiku" => Kind::JarvisHaiku, "talk" => Kind::JarvisTalk, _ => Kind::Jarvis } }
    /// No thought at all, which only the small model can do: speed is all that counts here.
    fn thoughtless(self) -> bool { matches!(self, Kind::Dictation | Kind::Spoken | Kind::Check) }
}

/// Why there is no answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Fault { NoKey, BadKey, Wide, NotAllowed, NoModel, Spent, Busy, Down, Offline, Slow, Refused, Long, Full, Shape, Stopped, Bad(u16) }

/// The page knows this line by its words and puts a button to the field beside it (`src/lib/claude.ts`).
pub(crate) const NO_KEY: &str = "Claude needs a key of your own first.";
pub(crate) const BAD_KEY: &str = "Claude does not know this key.";
pub(crate) const SPENT: &str = "The Claude credits are used up. Everything else in Life OS goes on.";

impl std::fmt::Display for Fault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Fault::NoKey => NO_KEY,
            Fault::BadKey => BAD_KEY,
            Fault::Wide => "The key for Claude is for the whole organization. Make a new one for a single workspace.",
            Fault::NotAllowed => "The key for Claude may not do this. Make a new one for one workspace.",
            Fault::NoModel => "Your Claude account may not use the model that this needs.",
            Fault::Spent => SPENT,
            Fault::Busy => "Claude gets too many questions right now. Try again in a minute.",
            Fault::Down => "Claude has a problem right now. Try again in a few minutes.",
            Fault::Offline => "Claude cannot be reached. Look at your internet.",
            Fault::Slow => "Claude took too long. Try again.",
            Fault::Refused => "Claude does not answer this. Ask it in other words.",
            Fault::Long => "The answer got too long and was cut off.",
            Fault::Full => "This chat is full. Start a new one.",
            Fault::Shape => "Claude's answer could not be read. Try again.",
            Fault::Stopped => "Stopped.",
            // Never the words of the server: they can quote the question.
            Fault::Bad(n) => return write!(f, "Claude did not take this question (fault {n})."),
        })
    }
}
impl From<Fault> for String { fn from(f: Fault) -> String { f.to_string() } }

/// A question. `messages` grows with each round of `talk` and never changes in the middle.
pub(crate) struct Ask {
    pub kind: Kind,
    pub system: String,
    pub messages: Vec<Value>,
    pub tools: Vec<Value>,
    /// The JSON schema the answer must have.
    pub shape: Option<Value>,
    /// For the whole question: every round, pause and second try together. The time that tools of the app take does not count.
    pub limit: Duration,
}

impl Ask {
    pub(crate) fn new(kind: Kind, system: impl Into<String>, text: &str, secs: u64) -> Ask {
        Ask { kind, system: system.into(), messages: vec![user(text)], tools: vec![], shape: None, limit: Duration::from_secs(secs) }
    }
    pub(crate) fn shape(self, schema: Value) -> Ask { Ask { shape: Some(schema), ..self } }
    pub(crate) fn tools(self, tools: Vec<Value>) -> Ask { Ask { tools, ..self } }

    fn body(&self, container: Option<&str>) -> Value {
        let set = self.kind.set();
        let keep = json!({ "type": "ephemeral" });
        let mut b = json!({ "model": set.model, "max_tokens": set.room, "stream": true, "messages": self.messages, "output_config": { "effort": set.effort } });
        if !self.system.is_empty() {
            b["system"] = json!([{ "type": "text", "text": self.system }]);
            if set.keep { b["system"][0]["cache_control"] = keep.clone(); }
        }
        // A chat is sent again with each question and each tool, so all of it is kept, not only its start.
        if matches!(self.kind, Kind::Jarvis | Kind::JarvisFable | Kind::JarvisSonnet | Kind::JarvisHaiku | Kind::JarvisTalk) { b["cache_control"] = keep; }
        if self.kind.thoughtless() { b["thinking"] = json!({ "type": "disabled" }); }
        if !self.tools.is_empty() { b["tools"] = self.tools.clone().into(); }
        if let Some(schema) = &self.shape { b["output_config"]["format"] = json!({ "type": "json_schema", "schema": schema }); }
        if let Some(id) = container { b["container"] = id.into(); }
        b
    }
}

pub(crate) fn user(text: &str) -> Value { json!({ "role": "user", "content": [{ "type": "text", "text": text }] }) }

/// The search on Claude's own servers, `uses` times at most. `direct` keeps out the small programs that newer models write to
/// sift the results: each search is then one line of words, and nothing runs anywhere.
pub(crate) fn web_search(uses: u32) -> Value { json!({ "type": "web_search_20260318", "name": "web_search", "max_uses": uses, "allowed_callers": ["direct"] }) }

/// Opens a page, `uses` times at most. It takes only an address that stands in the question or in a result, so no text can leave in one that was made up.
pub(crate) fn web_fetch(uses: u32) -> Value { json!({ "type": "web_fetch_20260318", "name": "web_fetch", "max_uses": uses, "max_content_tokens": 12_000, "allowed_callers": ["direct"] }) }

#[derive(Debug, Default)]
pub(crate) struct Reply { pub content: Vec<Value>, pub stop: String, pub container: Option<String> }
impl Reply {
    /// The words after the last thing it looked up, which are the answer. What it said on the way ("I look for ...") is not.
    pub(crate) fn text(&self) -> String {
        let from = self.content.iter().rposition(|b| !matches!(b["type"].as_str(), Some("text" | "thinking" | "redacted_thinking"))).map_or(0, |i| i + 1);
        self.content[from..].iter().filter_map(|b| b["text"].as_str()).collect::<String>().trim().to_string()
    }
    /// The pages that a search found, each with its title.
    pub(crate) fn links(&self) -> Vec<(String, String)> {
        self.content.iter().filter(|b| b["type"] == "web_search_tool_result").flat_map(|b| b["content"].as_array().into_iter().flatten())
            .filter_map(|p| Some((p["title"].as_str()?.to_string(), p["url"].as_str()?.to_string()))).collect()
    }
}

/// What a tool of the app gave back. `bad` when it could not do it.
pub(crate) struct Told { pub text: String, pub bad: bool }

/// Requests that one question may take: each round of tools is one more.
const ROUNDS: usize = 40;
/// Asked ten times a second.
pub(crate) type Stop<'a> = &'a dyn Fn() -> bool;

/// Where Claude is, and the key for it.
#[derive(Clone)]
pub(crate) struct Door { url: String, key: String, test: bool }

/// The way to Claude, or why there is none. The test window asks a made-up one on this laptop, and never the real one.
pub(crate) fn door() -> Result<Door, Fault> {
    if cfg!(test) { return Err(Fault::NoKey); }
    let key = key::key().ok_or(Fault::NoKey)?;
    if std::env::var_os("LIFEOS_CALENDAR_MOCK").is_some() {
        let port: u16 = std::env::var("LIFEOS_CLAUDE_PORT").ok().and_then(|p| p.parse().ok()).ok_or(Fault::Offline)?;
        return Ok(Door { url: format!("http://127.0.0.1:{port}"), key, test: true });
    }
    Ok(Door { url: "https://api.anthropic.com".into(), key, test: false })
}

/// What this feature cost so far this month, in dollars, with the answer that just came.
pub(crate) fn spent(kind: Kind) -> f64 { used::settle(); used::of(kind) }

/// One question for a feature that only wants the words. It has `secs` in all.
pub(crate) fn words(a: Ask) -> Result<String, Fault> { door()?.words(a) }

impl Door {
    pub(crate) fn words(&self, a: Ask) -> Result<String, Fault> {
        let said = self.ask(a, &|| false)?.text();
        if said.is_empty() { Err(Fault::Shape) } else { Ok(said) }
    }

    /// One question, one answer. With `web_search` among the tools it looks things up on the way.
    pub(crate) fn ask(&self, mut a: Ask, stop: Stop) -> Result<Reply, Fault> {
        self.talk(&mut a, stop, &mut |_| {}, &mut |_| Told { text: "There is no such tool.".into(), bad: true })
    }

    /// Asks, runs the tools that Claude asks for, gives back what they said, and so on until the answer is there.
    /// `a.messages` then holds all of it. When it ends early, `a.messages` holds whole rounds only, so the next question
    /// can go on from there: an answer that was refused, cut off or stopped is not in it, and its tools never ran.
    pub(crate) fn talk(&self, a: &mut Ask, stop: Stop, say: &mut dyn FnMut(Piece), run: &mut dyn FnMut(&Value) -> Told) -> Result<Reply, Fault> {
        let (mut container, mut again, mut end) = (None, true, Instant::now() + a.limit);
        for _ in 0..ROUNDS {
            let r = self.send(a.kind, &a.body(container.as_deref()), end, stop, say)?;
            container = r.container.clone().or(container);
            let said = json!({ "role": "assistant", "content": r.content });
            match r.stop.as_str() {
                "tool_use" => {
                    let (mut told, at) = (vec![], Instant::now());
                    for b in r.content.iter().filter(|b| b["type"] == "tool_use") {
                        // Every call gets its answer, or the thread could never go on.
                        let t = if stop() { Told { text: "Not done: the person pressed Stop.".into(), bad: true } } else { run(b) };
                        let mut one = json!({ "type": "tool_result", "tool_use_id": b["id"], "content": if t.text.trim().is_empty() { "Nothing found." } else { &t.text } });
                        if t.bad { one["is_error"] = true.into(); }
                        told.push(one);
                    }
                    end += at.elapsed(); // a tool can wait minutes for a Yes
                    a.messages.extend([said, json!({ "role": "user", "content": told })]);
                    if stop() { return Err(Fault::Stopped); }
                }
                // Its own search takes long: the same thing goes back, and it goes on from there.
                "pause_turn" => a.messages.push(said),
                "refusal" => return Err(Fault::Refused),
                "schema_enforcement_failed" if again => again = false,
                "schema_enforcement_failed" => return Err(Fault::Shape),
                "max_tokens" => return Err(Fault::Long),
                "model_context_window_exceeded" => return Err(Fault::Full),
                // An answer with nothing in it is no message that can go back.
                _ => { if !r.content.is_empty() { a.messages.push(said); } return Ok(r); }
            }
        }
        Err(Fault::Long)
    }
}
