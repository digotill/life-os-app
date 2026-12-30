//! What a sorted brain dump leads to: for each thing Jarvis found, the tool that puts it in its place, what is known, and what to ask.
//! The names stand under `## Tasks` in the file of the dump. What belongs to them is in `%LOCALAPPDATA%\LifeOSDesktop\jarvis\dump\<file>.json`:
//! without it a task is a plain to-do. Nothing is done before a press, and then through the same tools as in the chat (jarvis_tools.rs).

use super::R;
use crate::jarvis_tools as tools;
use crate::notes::{read, write_atomic};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::path::PathBuf;

/// Something to ask before it goes to its place. `key` is what the answer fills in for the tool.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
pub struct Question { pub key: String, pub ask: String, #[serde(default)] pub choices: Vec<String> }

#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(default)]
pub struct Step {
    pub text: String,
    /// The person's own words it comes from.
    pub said: String,
    pub tool: String,
    pub args: Map<String, Value>,
    pub ask: Vec<Question>,
    /// What the tool cannot do without. When one is left open, it becomes a to-do.
    pub need: Vec<String>,
    /// The card with its Undo, once it is done.
    pub card: String,
    /// "Leave it out" was pressed: a new sorting does not bring it back.
    pub out: bool,
}

pub(super) const ASK: &str = "ask_jarvis";
const TRIP: &str = "add_to_trip";
/// Only what adds something, or moves it in the calendar. What takes away is for the chat, where a card shows what goes.
const MAY: [&str; 33] = [
    "add_todo", "add_event", tools::PAUSE, "change_event", "add_note", "add_journal", "add_grocery", "add_shopping", "add_list_item", "add_spend", "set_birthday",
    "add_food", "add_usual", "add_routine", "add_cleaning", "add_reset_step", "write_reset", "add_habit", "tick_habit", "add_list", "add_project", "add_step", "set_treat", "log_focus",
    "add_trip", "add_person", "add_gift", "add_media", "add_income", "set_balance", "add_course", "add_album", "set_media",
];

/// Each tool as (name, what it is for, its fields, the ones it needs).
#[allow(clippy::type_complexity)]
fn known() -> Vec<(String, String, Map<String, Value>, Vec<String>)> {
    let own = |name: &str, about: &str, keys: &[&str], need: &[&str]| (name.to_string(), about.to_string(), keys.iter().map(|k| (k.to_string(), json!({ "type": "string" }))).collect(), need.iter().map(|k| k.to_string()).collect());
    tools::tools().iter().filter_map(|t| {
        let name = t["name"].as_str().filter(|n| MAY.contains(n))?;
        let schema = &t["input_schema"];
        Some((name.into(), t["description"].as_str().unwrap_or("").into(), schema["properties"].as_object().cloned().unwrap_or_default(), schema["required"].as_array().into_iter().flatten().filter_map(Value::as_str).map(String::from).collect()))
    }).chain([
        own(TRIP, "Add one thing to do to a trip that is in the list of trips. trip is its name as it stands there. date, start and end only when they were said.", &["trip", "name", "date", "start", "end", "place", "why"], &["trip", "name"]),
        own(ASK, "For what has to be looked up, planned or thought through first, or needs several changes at once. question is the whole request, so that it can be understood alone.", &["question"], &["question"]),
    ]).collect()
}

// ---- What Claude is told ----

pub(super) const RULES: &str = "Each task also says what puts it in its place in their app. tool is the one of the list that fits best; add_todo when none does. What has a day and is an appointment or a plan with someone is add_event. args is a JSON object, written as text, with what they said and nothing you made up; put days as YYYY-MM-DD, counted from today. said is the piece of their own words it comes from, 200 letters at most, copied as it stands. When they changed their mind, only the last word counts.\n\
ask: the few questions whose answer would really change it, such as the day, the time, the place, or which of two things they meant. The most useful one first, three at most, none when it is clear. key is the field of the tool that the answer goes into, and must be one of that tool. Ask in simple words, ten at most, about this one thing. choices: up to four short answers when they are easy to guess, in the form the field needs, else none. Never ask for what they said already.\n\
What they only might do is an idea, no task.";

pub(super) fn shape() -> Value {
    let text = json!({ "type": "string" });
    let all = |props: Value, need: &[&str]| json!({ "type": "array", "items": { "type": "object", "properties": props, "required": need, "additionalProperties": false } });
    let names: Vec<String> = known().into_iter().map(|t| t.0).collect();
    all(json!({
        "text": text, "said": text, "tool": { "type": "string", "enum": names }, "args": text,
        "ask": all(json!({ "key": text, "ask": text, "choices": { "type": "array", "items": text } }), &["key", "ask", "choices"]),
    }), &["text", "said", "tool", "args", "ask"])
}

/// The tools, and the names that already stand in the app, so a thing finds its trip or its list.
pub(super) fn around(now: chrono::NaiveDateTime) -> String {
    let mut out = format!("Today is {}.\n\nThe tools:\n", now.format("%A %-d %B %Y, %H:%M"));
    for (name, about, props, need) in known() {
        let keys: Vec<String> = props.keys().map(|k| if need.contains(k) { format!("{k} (needed)") } else { k.clone() }).collect();
        out += &format!("- {name}: {about} Fields: {}.\n", keys.join(", "));
    }
    let mut names = |title: &str, all: Vec<String>| if !all.is_empty() { out += &format!("\n{title}:\n{}", all.iter().take(60).map(|n| format!("- {n}\n")).collect::<String>()); };
    names("Trips", crate::life::life_trips().unwrap_or_default().iter().map(|t| format!("{} ({} to {})", t.name, t.from, t.to)).collect());
    names("Lists, as file and name", crate::life::life_lists().unwrap_or_default().iter().map(|l| format!("{}: {}", l.file, l.name)).collect());
    out
}

/// One task of the answer. A tool or a field that is not there falls away, so nothing made up reaches a file.
pub(super) fn step(v: &Value) -> Option<Step> {
    let line = |v: &Value| v.as_str().unwrap_or("").split_whitespace().collect::<Vec<_>>().join(" ");
    // Before there were steps a task was only its words.
    let text = if v.is_string() { line(v) } else { line(&v["text"]) };
    if text.is_empty() { return None; }
    let Some((tool, _, props, need)) = known().into_iter().find(|t| Some(t.0.as_str()) == v["tool"].as_str()) else { return Some(plain(&text)) };
    let mut args: Map<String, Value> = v["args"].as_str().and_then(|t| serde_json::from_str(t).ok()).unwrap_or_default();
    args.retain(|k, v| props.contains_key(k) && !v.is_null() && v.as_str().is_none_or(|t| !t.trim().is_empty()));
    let mut ask: Vec<Question> = vec![];
    for q in v["ask"].as_array().into_iter().flatten() {
        let q = Question { key: line(&q["key"]), ask: line(&q["ask"]), choices: q["choices"].as_array().into_iter().flatten().map(line).filter(|c| !c.is_empty()).take(4).collect() };
        if props.contains_key(&q.key) && !q.ask.is_empty() && !ask.iter().any(|a| a.key == q.key) { ask.push(q); }
    }
    ask.truncate(3);
    // What the tool cannot do without is always asked.
    for k in &need {
        if !args.contains_key(k) && !ask.iter().any(|q| q.key == *k) { ask.push(Question { key: k.clone(), ask: match k.as_str() { "date" => "Which day?".into(), "back" => "Until which day?".into(), "amount" => "How much?".into(), "trip" => "Which trip?".into(), k => format!("Which {k}?") }, choices: vec![] }); }
    }
    Some(Step { said: line(&v["said"]).chars().take(240).collect(), text, tool, args, ask, need, ..Default::default() })
}

/// A to-do that asks for its day.
pub(super) fn plain(text: &str) -> Step {
    let args = json!({ "text": text }).as_object().cloned().unwrap_or_default();
    Step { text: text.into(), tool: "add_todo".into(), args, need: vec!["text".into()], ..Default::default() }
}
/// An idea that was taken up: with a day it goes into the calendar, without one into To-do.
pub(super) fn taken_up(text: &str) -> Step {
    let args = json!({ "title": text }).as_object().cloned().unwrap_or_default();
    let ask = |key: &str, ask: &str| Question { key: key.into(), ask: ask.into(), choices: vec![] };
    Step { text: text.into(), tool: "add_event".into(), args, need: vec!["title".into(), "date".into()], ask: vec![ask("date", "Which day?"), ask("time", "What time?")], ..Default::default() }
}

// ---- Kept beside the file ----

fn path(file: &str) -> R<PathBuf> { super::path(std::path::Path::new(""), file)?; Ok(tools::dir().join("dump").join(format!("{file}.json"))) }
pub(super) fn load(file: &str) -> Vec<Step> { path(file).and_then(|p| read(&p)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default() }
pub(super) fn save(file: &str, all: &[Step]) -> R<()> {
    let p = path(file)?;
    if let Some(d) = p.parent() { std::fs::create_dir_all(d).map_err(|e| e.to_string())?; }
    write_atomic(&p, &serde_json::to_string(all).map_err(|e| e.to_string())?)
}
/// Changes the step of this name, or adds it.
pub(super) fn keep(file: &str, text: &str, change: impl FnOnce(&mut Step)) -> R<()> {
    let mut all = load(file);
    let i = all.iter().position(|s| s.text == text).unwrap_or_else(|| { all.push(plain(text)); all.len() - 1 });
    change(&mut all[i]);
    save(file, &all)
}

// ---- Done ----

/// The tool and what it gets. `given` are the answers and what was put right on the page: "" takes a field out.
fn ready(s: &Step, given: &Map<String, Value>) -> R<(String, Value)> {
    let (_, _, props, need) = known().into_iter().find(|t| t.0 == s.tool && t.0 != ASK).ok_or("Jarvis can not do that here")?;
    let mut args = s.args.clone();
    for (k, v) in given {
        let Some(p) = props.get(k) else { continue };
        let t = v.as_str().unwrap_or("").trim();
        if t.is_empty() { args.remove(k); continue; }
        let v = match p["type"].as_str().unwrap_or("string") {
            "number" | "integer" => { let n: f64 = t.trim_start_matches('£').replace(',', "").parse().map_err(|_| format!("\"{t}\" is no number"))?; if n.fract() == 0.0 { json!(n as i64) } else { json!(n) } }
            "array" => json!(t.split(',').map(str::trim).filter(|x| !x.is_empty()).collect::<Vec<_>>()),
            _ => json!(t),
        };
        args.insert(k.clone(), v);
    }
    if need.iter().any(|k| !args.contains_key(k)) {
        let mut todo = plain(&s.text).args;
        if let Some(d) = args.get("date") { todo.insert("date".into(), d.clone()); }
        return Ok(("add_todo".into(), Value::Object(todo)));
    }
    if s.tool != TRIP { return Ok((s.tool.clone(), Value::Object(args))); }
    let want = args["trip"].as_str().unwrap_or("").to_lowercase();
    let trips = crate::life::life_trips()?;
    let trip = trips.iter().find(|t| t.name.to_lowercase() == want).or_else(|| trips.iter().find(|t| want.starts_with(&t.name.to_lowercase()))).ok_or("That trip is not in Travel. Make it there first.")?;
    let file = trip.file.clone();
    args.remove("trip");
    Ok(("plan_trip".into(), json!({ "file": file, "things": [args] })))
}

/// Puts it in its place. The card has its Undo.
pub(super) fn act(s: &Step, given: &Map<String, Value>) -> R<tools::Card> {
    let (tool, args) = ready(s, given)?;
    let did = tools::run("dump", &tool, &args, false);
    did.card.ok_or(did.told.text)
}

/// Undo is for the moment after: older cards hold whole texts for nothing.
pub(super) fn sweep() {
    for p in tools::card_files("dump") {
        let old = p.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|e| e.as_secs() > 7 * 86400);
        if old { let _ = std::fs::remove_file(p); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(all: &[(&str, &str)]) -> Map<String, Value> { all.iter().map(|(k, v)| (k.to_string(), json!(v))).collect() }

    #[test]
    fn every_tool_it_may_use_is_there() {
        let all = known();
        for t in MAY { assert!(all.iter().any(|k| k.0 == t), "{t} is gone from jarvis_tools.rs or jarvis_do.rs"); }
        for t in crate::jarvis_do::WAIT { assert!(t == "change_event" || !MAY.contains(&t), "{t} takes something away"); }
        // The page gives words and numbers, so a tool with parts inside parts does not belong here.
        for (name, _, props, _) in all { for (k, p) in props { assert!(p["items"]["type"] != "object", "{name}: {k}"); } }
    }

    #[test]
    fn an_answer_of_claude_is_checked_before_it_is_kept() {
        let s = step(&json!({ "text": "Dinner with  Ana", "said": "dinner with ana on friday", "tool": "add_event", "args": r#"{"title":"Dinner with Ana","date":"2027-01-08","colour":"red","place":""}"#,
            "ask": [{ "key": "time", "ask": "What time?", "choices": ["19:00", "20:00"] }, { "key": "colour", "ask": "Which colour?", "choices": [] }, { "key": "time", "ask": "Again?", "choices": [] }] })).unwrap();
        assert_eq!((s.text.as_str(), s.args.len(), s.ask.len(), s.ask[0].choices.len()), ("Dinner with Ana", 2, 1, 2), "a field that the tool does not know falls away");
        let no_day = step(&json!({ "text": "Dentist", "said": "", "tool": "add_event", "args": "{\"title\":\"Dentist\"}", "ask": [] })).unwrap();
        assert_eq!(no_day.ask.iter().map(|q| q.key.as_str()).collect::<Vec<_>>(), ["date"], "what it needs is always asked");
        for bad in [json!("Buy shoes"), json!({ "text": "Buy shoes", "tool": "remove_text", "args": "{}", "ask": [] }), json!({ "text": "Buy shoes" })] { assert_eq!(step(&bad).unwrap(), plain("Buy shoes")); }
        assert_eq!(step(&json!({ "text": " " })), None);
        assert_eq!(step(&json!({ "text": "x", "tool": "add_note", "args": "no json", "ask": [] })).unwrap().args.len(), 0);
    }

    #[test]
    fn answers_go_into_their_fields_and_a_skipped_day_makes_a_to_do() {
        let s = taken_up("Dinner with Ana");
        assert_eq!(ready(&s, &with(&[("date", "2027-01-08"), ("time", "19:00"), ("nonsense", "x")])).unwrap(), ("add_event".into(), json!({ "title": "Dinner with Ana", "date": "2027-01-08", "time": "19:00" })));
        assert_eq!(ready(&s, &with(&[("date", ""), ("time", "19:00")])).unwrap(), ("add_todo".into(), json!({ "text": "Dinner with Ana" })));
        let spend = Step { text: "Paid for lunch".into(), tool: "add_spend".into(), args: with(&[("what", "Lunch")]), ..Default::default() };
        assert_eq!(ready(&spend, &with(&[("amount", "£1,012.50")])).unwrap().1["amount"], json!(1012.5));
        assert!(ready(&spend, &with(&[("amount", "a lot")])).is_err());
        let food = Step { text: "Food".into(), tool: "add_grocery".into(), ..Default::default() };
        assert_eq!(ready(&food, &with(&[("items", "milk, , eggs")])).unwrap().1["items"], json!(["milk", "eggs"]));
        assert!(ready(&Step { tool: "remove_text".into(), ..Default::default() }, &Map::new()).is_err() && ready(&Step { tool: ASK.into(), ..Default::default() }, &Map::new()).is_err());
    }
}
