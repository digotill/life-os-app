//! Brings the calendar out of Google, once, when he presses the button. Google is only read here: all this file has of it is
//! `Ask`, one question that reads.
//!
//! 1. All is read: the calendars, the events as he made them, and each day they fall on from three years ago to three years on.
//! 2. Every calendar becomes a file of book.rs, in memory. Each event of any date is compared with Google's, and each of those
//!    days: title, start, end, zone, place, note, and whether he said no.
//! 3. Only when nothing differs comes one backup, and all is read once more: an event that changed meanwhile stops it. From here
//!    to the end no other part of Life OS changes Google (`hold`).
//! 4. The files are written and read back, and `copied.md` comes last. From then on nothing asks Google any more.
//!
//! A file in the folder that this computer did not write stops it, as his other computer may be at step 4. Nothing moves then.

use super::book::{day_id, said, title_of, Block, Book, Change, When};
use super::{google, own, rule, zones, Event, R};
use crate::notes::{raw, write_atomic};
use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// One question to Google, with all pages of the answer.
pub type Ask<'a> = &'a dyn Fn(&[&str], &[(&str, &str)]) -> R<Value>;

/// A calendar in both places: its events, and the days they fall on from three years ago to three years on. `here` counts those
/// that are right here, and `off` names what is not.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Row { pub name: String, pub google: usize, pub here: usize, pub days_google: usize, pub days_here: usize, pub off: Vec<String> }
impl Row { fn same(&self) -> bool { self.off.is_empty() && self.google == self.here && self.days_google == self.days_here } }

/// How the last try went, for the page. `done`: the calendar is here. `notes`: events that are not kept as they were in Google.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Tried { pub at: u64, pub done: bool, pub say: String, pub rows: Vec<Row>, pub notes: Vec<String> }

const RAW: &str = "_google.json";
const DAY: i64 = 86_400;
const YEARS: i64 = 3 * 365;

/// The colors an event can have in Google, by their number.
const COLORS: [&str; 11] = ["#7986cb", "#33b679", "#8e24aa", "#e67c73", "#f6bf26", "#f4511e", "#039be5", "#616161", "#3f51b5", "#0b8043", "#d50000"];

fn text<'a>(v: &'a Value, k: &str) -> &'a str { v[k].as_str().unwrap_or_default() }
fn list(v: &Value) -> Vec<&Value> { v["items"].as_array().into_iter().flatten().collect() }
fn ymd(s: &str) -> Option<NaiveDate> { NaiveDate::parse_from_str(s, "%Y-%m-%d").ok() }
fn name_of(c: &Value) -> String { title_of([text(c, "summaryOverride"), text(c, "summary")].into_iter().find(|n| !n.trim().is_empty()).unwrap_or(text(c, "id"))) }
fn zone_of<'a>(c: &'a Value, all: &'a Value) -> &'a str { [text(all, "timeZone"), text(c, "timeZone")].into_iter().find(|z| zones::known(z)).unwrap_or("UTC") }

// ---- What Google has ----

const GONE: &str = "Google does not give this calendar any more. Take it out of your list in Google Calendar, then press again.";
/// Its holidays and the birthdays of contacts: he cannot always take those out of the list, and Life OS never shows them.
const LEFT_OUT: &str = "Google does not give this calendar any more, so it was left out.";

/// The events of a calendar. None when Google says that there is no such calendar: that is no empty one.
fn events(ask: Ask, c: &Value, more: &[(&str, &str)]) -> R<Option<Value>> {
    let query = [&[("maxResults", "2500")], more].concat();
    match ask(&["calendars", text(c, "id"), "events"], &query) {
        Ok(v) => Ok(Some(v)),
        Err(e) if google::gone(&e) => Ok(None),
        Err(e) if google::state(&e) => Err(e),
        Err(e) => Err(format!("{}: {e}", name_of(c))),
    }
}

/// Every calendar with its events as he made them: a repeat is one, with the days that differ beside it.
fn everything(ask: Ask) -> R<Vec<(Value, Option<Value>)>> {
    let all = ask(&["users", "me", "calendarList"], &[("showHidden", "true"), ("maxResults", "250")])?;
    if list(&all).is_empty() { return Err("Google showed no calendar".into()); }
    list(&all).into_iter().map(|c| Ok((c.clone(), events(ask, c, &[])?))).collect()
}

/// An event of Google as the pages got it until now.
fn theirs(e: &Value) -> Option<Event> {
    let mut e = e.clone();
    if e["eventType"] == "birthday" { e["eventType"] = Value::Null; }
    google::parse_event("", &e)
}
fn named(e: &Event) -> String { said(&title_of(&e.title), e.start.get(..10).and_then(ymd).map(|d| d.and_time(NaiveTime::MIN))) }
fn named_raw(e: &Value) -> String {
    let day = [text(&e["start"], "date"), text(&e["start"], "dateTime"), text(&e["originalStartTime"], "date"), text(&e["originalStartTime"], "dateTime")].into_iter().find_map(|s| s.get(..10).and_then(ymd));
    said(&title_of(text(e, "summary")), day.map(|d| d.and_time(NaiveTime::MIN)))
}

/// Start and end in seconds, to compare. A whole day counts from its date, so no zone moves it. One that ends on the day it
/// starts, as other programs send it, is one day, as Google shows it.
fn edges(e: &Event) -> Option<(i64, i64)> {
    if e.all_day { let d = |s: &str| Some(ymd(s)?.and_time(NaiveTime::MIN).and_utc().timestamp()); let a = d(&e.start)?; return Some((a, d(&e.end)?.max(a + DAY))); }
    let t = |s: &str| Some(chrono::DateTime::parse_from_rfc3339(s).ok()?.timestamp());
    Some((t(&e.start)?, t(&e.end)?))
}

/// Times of an event as its file has them, and their zone. A zone that is not known here keeps the offset that Google wrote.
fn when(e: &Value, zone: &str) -> R<(When, String)> {
    let g = theirs(e).ok_or("its time cannot be read")?;
    let (a, b) = edges(&g).ok_or("its time cannot be read")?;
    let date = |t: i64| chrono::DateTime::from_timestamp(t, 0).unwrap_or_default().date_naive();
    if g.all_day { return Ok((When::Days(date(a), date(b)), String::new())); }
    let said = if g.zone.is_empty() { zone } else { &g.zone };
    let offset = chrono::DateTime::parse_from_rfc3339(&g.start).map(|t| t.offset().to_string()).unwrap_or_default();
    own::when(&g.start, &g.end, false, if zones::known(said) { said } else { &offset }, false)
}

// ---- What Life OS makes of it ----

/// The times of an `EXDATE` or `RDATE` line, as the event's own clock says them. None when one of them cannot be read: that day
/// would come back, or be missing, without a word.
fn times(line: &str, zone: &str, whole: bool) -> Option<Vec<NaiveDateTime>> {
    let (head, days) = line.split_once(':')?;
    let said = head.split(';').find_map(|p| p.strip_prefix("TZID=")).unwrap_or(zone);
    days.split(',').map(|t| {
        if whole { return NaiveDate::parse_from_str(t, "%Y%m%d").ok().map(|d| d.and_time(NaiveTime::MIN)); }
        if let Some(utc) = t.strip_suffix('Z') { return NaiveDateTime::parse_from_str(utc, "%Y%m%dT%H%M%S").ok().map(|t| zones::wall(zone, t.and_utc().timestamp())); }
        let t = NaiveDateTime::parse_from_str(t, "%Y%m%dT%H%M%S").ok()?;
        if said == zone { Some(t) } else { zones::known(said).then(|| zones::wall(zone, zones::moment(said, t))) }
    }).collect()
}

/// The lines of a repeat for its file. `Err` says why it cannot be kept as a repeat.
fn repeat(e: &Value, w: When, zone: &str) -> R<Vec<(&'static str, String)>> {
    let (whole, named) = (w.all_day(), text(&e["start"], "timeZone"));
    if !whole && !named.is_empty() && !zones::known(named) { return Err(format!("Life OS does not know its time zone {named}")); }
    if !whole && zone.starts_with(['+', '-']) { return Err("it starts or ends in the hour that comes twice when the clock changes".into()); }
    let mut out = vec![];
    for line in e["recurrence"].as_array().into_iter().flatten().map(|l| l.as_str().unwrap_or_default()) {
        let days = |k: &'static str| times(line, zone, whole).map(|v| v.into_iter().map(|t| (k, w.name(t))).collect::<Vec<_>>()).ok_or(format!("Life OS cannot read its days {line}"));
        match line.split([':', ';']).next().unwrap_or_default().to_ascii_uppercase().as_str() {
            "RRULE" if out.iter().all(|(k, _)| *k != "repeat") => { let r = line.split_once(':').map_or("", |(_, r)| r); rule::parse(r)?; out.push(("repeat", r.into())); }
            "EXDATE" => out.extend(days("skip")?),
            "RDATE" => out.extend(days("also")?),
            _ => return Err(format!("Life OS does not know {line}")),
        }
    }
    // Days without a rule: the first one, and the ones named.
    if out.iter().all(|(k, _)| *k != "repeat") { out.push(("repeat", "FREQ=DAILY;COUNT=1".into())); }
    Ok(out)
}

fn block(id: &str, e: &Value, w: When, zone: &str) -> Block {
    let mut x = Block::new(id, text(e, "summary"), w, zone);
    for (k, v) in [("place", "location"), ("note", "description")] { x.set_text(k, text(e, v)); }
    if let Some(c) = text(e, "colorId").parse::<usize>().ok().and_then(|n| COLORS.get(n.wrapping_sub(1))) { x.set("color", c); }
    if e["attendees"].as_array().into_iter().flatten().any(|a| a["self"] == true && a["responseStatus"] == "declined") { x.set("declined", "yes"); }
    if e["eventType"] == "birthday" { x.set("kind", "birthday"); }
    x
}

/// A calendar of Google as a file. `ids`: the place of each event in Google's answer and its id here. `apart`: events that stand
/// as single days. `off`: what cannot be read.
struct Made { book: Book, ids: Vec<(usize, String)>, apart: usize, notes: Vec<String>, off: Vec<String> }

fn book(c: &Value, all: &Value, days: &Value, span: (i64, i64)) -> Made {
    let id = text(c, "id");
    let mut m = Made { book: Book::new(id, &name_of(c), Some(text(c, "backgroundColor")).filter(|c| !c.is_empty()).unwrap_or("#9b3346"), c["primary"] == true), ids: vec![], apart: 0, notes: vec![], off: vec![] };
    if google::is_hidden(id) || c["hidden"] == true { m.book.set_head("shown", "no"); }
    if !google::writable(c) { m.book.set_head("read only", "yes"); }
    let (zone, items) = (zone_of(c, all), list(all));
    let live = |e: &&Value| e["status"] != "cancelled";
    /// A repeat here, or one that stands as single days.
    enum Main { Repeat(usize, When, String), Days }
    let mut mains: HashMap<&str, Main> = HashMap::new();
    for (i, &e) in items.iter().enumerate().filter(|(_, e)| !e["recurringEventId"].is_string()).filter(|(_, e)| live(e)) {
        let (w, z) = match when(e, zone) { Ok(w) => w, Err(why) => { m.off.push(format!("{}: {why}.", named_raw(e))); continue } };
        let mut x = block(text(e, "id"), e, w, &z);
        if e["recurrence"].as_array().is_some_and(|r| !r.is_empty()) {
            match repeat(e, w, &z) {
                Ok(lines) => { for (k, v) in lines { if k == "repeat" { x.set(k, &v) } else { x.add(k, &v) } } mains.insert(text(e, "id"), Main::Repeat(m.book.blocks.len(), w, z)); }
                Err(why) => {
                    mains.insert(text(e, "id"), Main::Days);
                    let its: Vec<&Value> = list(days).into_iter().filter(|d| d["recurringEventId"] == e["id"]).filter(live).collect();
                    let edge = |t: i64| zones::wall("", t).format("%-d %B %Y").to_string();
                    if its.is_empty() { m.off.push(format!("{}: {why}. It has no day from {} to {} that could be copied by itself. Change or delete it in Google Calendar, then press again.", named_raw(e), edge(span.0), edge(span.1))); continue; }
                    for d in &its { match when(d, zone) { Ok((w, z)) => m.book.push(block(text(d, "id"), d, w, &z)), Err(why) => m.off.push(format!("{}: {why}.", named_raw(d))) } }
                    m.notes.push(format!("{} in {}: {why}. So it does not repeat here. Its {} days from {} to {} are single events. Other days of it are only in Google.", named_raw(e), name_of(c), its.len(), edge(span.0), edge(span.1)));
                    m.apart += 1;
                    continue;
                }
            }
        } else if let Some(odd) = Some(text(&e["start"], "timeZone")).filter(|o| !w.all_day() && !o.is_empty() && !zones::known(o)) {
            m.notes.push(format!("{} in {}: Life OS does not know its time zone {odd}. Its time is right, and the zone is now {z}.", named_raw(e), name_of(c)));
        }
        m.ids.push((i, x.id()));
        m.book.push(x);
    }
    // The days of a repeat that he changed or took out.
    for (i, &e) in items.iter().enumerate().filter(|(_, e)| e["recurringEventId"].is_string()) {
        let (gone, of) = (!live(&e), mains.get(text(e, "recurringEventId")));
        if let Some(Main::Days) = of { m.apart += usize::from(!gone); continue; }
        // A day of a repeat that is not in this calendar: he is a guest on that day alone.
        let Some(Main::Repeat(at, w, z)) = of else {
            if gone { continue; }
            match when(e, zone) { Ok((w, z)) => { m.ids.push((i, text(e, "id").into())); m.book.push(block(text(e, "id"), e, w, &z)); } Err(why) => m.off.push(format!("{}: {why}.", named_raw(e))) }
            continue;
        };
        let was = &e["originalStartTime"];
        let was = match chrono::DateTime::parse_from_rfc3339(text(was, "dateTime")) {
            Ok(t) => { let t = zones::wall(if w.all_day() { zone } else { z }, t.timestamp()); if w.all_day() { t.date().and_time(NaiveTime::MIN) } else { t } }
            Err(_) => match ymd(text(was, "date")) { Some(d) => d.and_time(NaiveTime::MIN), None => { m.off.push(format!("{}: the day it stands for cannot be read.", named_raw(e))); continue } },
        };
        if gone { m.book.blocks[*at].add("skip", &w.name(was)); continue; }
        let id = day_id(text(e, "recurringEventId"), *w, z, was);
        match when(e, zone) {
            Ok((own, zone)) => { let mut x = block(&id, e, own, &zone); x.set("of", &format!("{} {}", text(e, "recurringEventId"), w.name(was))); m.ids.push((i, id)); m.book.push(x); }
            Err(why) => m.off.push(format!("{}: {why}.", named_raw(e))),
        }
    }
    clock_days(&mut m, days, zone, span);
    m
}

/// On the day the clock changes, Google may give a day of a repeat another end or start than the clock on the wall would. Such a
/// day gets the times of Google, as an event of its own.
fn clock_days(m: &mut Made, days: &Value, zone: &str, span: (i64, i64)) {
    let mut ours: HashMap<String, Vec<(i64, i64, String)>> = HashMap::new();
    for e in m.book.events(span.0, span.1).into_iter().filter(|e| !e.recurring_id.is_empty() && !e.all_day) { if let Some((a, b)) = edges(&e) { ours.entry(e.recurring_id).or_default().push((a, b, e.id)); } }
    for d in list(days) {
        let (Some(g), Some(ours)) = (theirs(d), ours.get(text(d, "recurringEventId"))) else { continue };
        let Some((a, b)) = edges(&g).filter(|_| !g.all_day) else { continue };
        let turns = |z: &str| zones::offset(z, a - 7200) != zones::offset(z, b + 7200);
        if !turns(if g.zone.is_empty() { zone } else { &g.zone }) || ours.iter().any(|o| (o.0, o.1) == (a, b)) { continue; }
        if let Some((.., id)) = ours.iter().find(|o| (o.0 - a).abs() <= 3600 && (o.1 - b).abs() <= 3600) && let Ok((w, z)) = when(d, zone) {
            let _ = m.book.change(id, &Change { when: Some(w), zone: Some(z), ..Default::default() }); // one that fails shows in the comparison
        }
    }
}

// ---- The comparison ----

/// What is not the same in an event of Google and the one here.
pub fn differs(g: &Event, l: &Event, zone: &str) -> Vec<&'static str> {
    let words = |s: &str| s.replace("\r\n", "\n").replace('\r', "\n").trim().to_string();
    let (Some((a, b)), Some((x, y))) = (edges(g), edges(l)) else { return vec!["the time"] };
    let z = if g.zone.is_empty() { zone } else { &g.zone };
    // An offset stands for a zone that is not known here, and for the hour that comes twice.
    let zones_same = g.all_day || l.zone == z || (l.zone.starts_with(['+', '-']) && (!zones::known(z) || zones::offset(z, a) == zones::offset(&l.zone, a)));
    [(title_of(&g.title) != l.title, "the title"), (a != x || g.all_day != l.all_day, "the start"), (b != y, "the end"), (!zones_same, "the time zone"), (words(&g.location) != words(&l.location), "the place"), (words(&g.note) != words(&l.note), "the note"), (g.declined != l.declined, "your answer to the invitation")]
        .into_iter().filter(|(off, _)| *off).map(|(_, what)| what).collect()
}

/// Compares what the file says, read again from its text, with what Google said.
fn compare(c: &Value, all: &Value, days: &Value, made: &Made, (from, to): (i64, i64)) -> Row {
    let b = Book::parse(&made.book.text());
    let (zone, items) = (zone_of(c, all), list(all));
    let live = |e: &&Value| e["status"] != "cancelled";
    let mut row = Row { name: name_of(c), google: items.iter().filter(|e| live(e)).count(), here: made.apart, ..Default::default() };
    let mut off = made.off.clone();
    let not_same = |g: &Event, what: Vec<&str>| format!("{} is not the same here: {}.", named(g), what.join(", "));
    // Every event, at any date.
    let first: HashMap<String, Event> = b.firsts().into_iter().map(|e| (e.id.clone(), e)).collect();
    for (i, id) in &made.ids {
        let Some(g) = theirs(items[*i]) else { off.push(format!("{} cannot be read.", named_raw(items[*i]))); continue };
        match first.get(id).map(|l| differs(&g, l, zone)) {
            None => off.push(format!("{} is at Google, but not here.", named(&g))),
            Some(d) if d.is_empty() => row.here += 1,
            Some(d) => off.push(not_same(&g, d)),
        }
    }
    // Every day of six years. The edges are said in other zones.
    let key = |e: &Event| edges(e).map(|(a, _)| (a, title_of(&e.title))).filter(|(a, _)| *a > from + 3 * DAY && *a < to - 3 * DAY);
    let mut ours: HashMap<(i64, String), Vec<Event>> = HashMap::new();
    for e in b.events(from, to) { if let Some(k) = key(&e) { ours.entry(k).or_default().push(e); } }
    for e in list(days).into_iter().filter(live).filter(|e| e["eventType"] != "birthday") {
        let Some(g) = theirs(e) else { off.push(format!("{} cannot be read.", named_raw(e))); continue };
        let Some(k) = key(&g) else { continue };
        row.days_google += 1;
        let left = ours.entry(k).or_default();
        if let Some(i) = left.iter().position(|l| differs(&g, l, zone).is_empty()) { left.swap_remove(i); row.days_here += 1; }
        else if let Some(l) = left.pop() { off.push(not_same(&g, differs(&g, &l, zone))); }
        else { off.push(format!("{} is at Google, but not here.", named(&g))); }
    }
    let mut more: Vec<Event> = ours.into_values().flatten().collect();
    more.sort_by(|a, b| a.start.cmp(&b.start));
    off.extend(more.iter().map(|l| format!("{} is here, but not at Google.", named(l))));
    let mut seen = HashSet::new();
    off.retain(|s| seen.insert(s.clone()));
    if off.len() > 6 { let n = off.len() - 5; off.truncate(5); off.push(format!("And {n} more.")); }
    row.off = off;
    row
}

/// What changed at Google between two readings, with its name. Such a change would be lost.
fn changed(was: &[(Value, Option<Value>)], now: &[(Value, Option<Value>)]) -> Option<String> {
    let same = |a: &Value, b: &Value| ["summary", "summaryOverride", "backgroundColor", "accessRole", "hidden", "primary", "timeZone"].iter().all(|k| a[*k] == b[*k]);
    let new = now.iter().find(|(c, _)| !was.iter().any(|(w, _)| w["id"] == c["id"]));
    if let Some((c, _)) = new { return Some(format!("The calendar {}", name_of(c))); }
    // Google gives each state of an event a mark of its own.
    fn mark(e: &Value) -> &Value { if e["etag"].is_string() { &e["etag"] } else { e } }
    for (c, all) in was {
        let there = now.iter().find(|(n, _)| n["id"] == c["id"]);
        let Some((_, then)) = there.filter(|(n, _)| same(c, n)) else { return Some(format!("The calendar {}", name_of(c))) };
        let (a, b) = match (all, then) { (Some(a), Some(b)) => (list(a), list(b)), (None, None) => continue, _ => return Some(format!("The calendar {}", name_of(c))) }; // left out both times
        let marks = |v: &[&Value]| v.iter().map(|e| (text(e, "id").to_string(), mark(e).to_string())).collect::<HashMap<_, _>>();
        let (old, new) = (marks(&a), marks(&b));
        if let Some(e) = b.iter().find(|e| old.get(text(e, "id")) != new.get(text(e, "id"))).or(a.iter().find(|e| !new.contains_key(text(e, "id")))) { return Some(format!("{} in {}", named_raw(e), name_of(c))); }
    }
    None
}

// ---- The files ----

fn hash(text: &str) -> String { use sha2::Digest; sha2::Sha256::digest(text).iter().map(|b| format!("{b:02x}")).collect() }
fn file_name(p: &Path) -> String { p.file_name().unwrap_or_default().to_string_lossy().into_owned() }

/// The files of a copy that was cut off, which this computer wrote word for word: `wrote` has the name and the sum of each. Any
/// other file of a calendar stops the copy, and nothing moves.
fn leftovers(dir: &Path, wrote: &Path) -> R<Vec<PathBuf>> {
    let there = |p: &Path| p.try_exists().map_err(|e| format!("Could not look for {}: {e}", p.display()));
    if there(&dir.join(own::MARK))? { return Err("Your other computer brought the calendar in just now. Life OS uses that one.".into()); }
    let mine: Vec<(String, String)> = serde_json::from_str(&raw(wrote)?).unwrap_or_default();
    let mut all = own::files_in(dir)?;
    if there(&dir.join(RAW))? { all.push(dir.join(RAW)); }
    let mut other = vec![];
    for p in &all { if !mine.contains(&(file_name(p), hash(&raw(p)?))) { other.push(file_name(p)); } }
    if other.is_empty() { return Ok(all); }
    Err(format!("There are calendar files that this computer did not write: {}. Your other computer may be bringing the calendar in right now. Nothing was moved or changed. Wait until OneDrive is done, then look here again.", other.join(", ")))
}

/// What Google sent, without the people: it stays in his folder and goes into each backup from then on.
fn alone(v: &mut Value) {
    match v {
        Value::Array(a) => a.iter_mut().for_each(alone),
        Value::Object(o) => {
            for k in ["creator", "organizer", "email", "displayName"] { o.remove(k); }
            if let Some(a) = o.get_mut("attendees").and_then(Value::as_array_mut) { a.retain(|a| a["self"] == true); }
            o.values_mut().for_each(alone);
        }
        _ => {}
    }
}

/// Where the copy goes, the file that says what this computer wrote there, and the moment in seconds.
pub struct To<'a> { pub dir: &'a Path, pub wrote: &'a Path, pub now: i64 }

/// Makes the copy. When it is not `done`, nothing was written and the rows say what differs. `backup` runs once, before anything
/// is written. `hold` keeps every other change to Google waiting until this is over, and `bin` moves a file to the bin.
pub fn run<G>(ask: Ask, to: &To, backup: impl FnOnce() -> R<()>, hold: impl FnOnce() -> R<G>, bin: impl Fn(&Path) -> R<()>) -> R<Tried> {
    leftovers(to.dir, to.wrote)?;
    let span = (to.now - YEARS * DAY, to.now + YEARS * DAY);
    let rfc = |t: i64| zones::rfc("UTC", t).replace("+00:00", "Z");
    let all = everything(ask)?;
    let (mut rows, mut books, mut notes) = (vec![], vec![], vec![]);
    for (c, there) in &all {
        let days = events(ask, c, &[("timeMin", &rfc(span.0)), ("timeMax", &rfc(span.1)), ("singleEvents", "true")])?;
        if (there.is_none() || days.is_none()) && google::is_hidden(text(c, "id")) { notes.push(format!("{}: {LEFT_OUT}", name_of(c))); continue; }
        let (Some(there), Some(days)) = (there, days) else { rows.push(Row { name: name_of(c), off: vec![GONE.into()], ..Default::default() }); continue };
        let made = book(c, there, &days, span);
        rows.push(compare(c, there, &days, &made, span));
        notes.extend(made.notes);
        books.push(made.book);
    }
    let at = to.now as u64;
    if !rows.iter().all(Row::same) { return Ok(Tried { at, rows, notes, say: "Not everything would be the same here.".into(), ..Default::default() }); }
    backup()?;

    let _held = hold()?;
    if let Some(what) = changed(&all, &everything(ask)?) { return Err(format!("{what} changed at Google while it was copied. Press again.")); }
    for p in leftovers(to.dir, to.wrote)? { bin(&p)?; }
    let mut mine: Vec<(String, String)> = vec![];
    // Its name and sum first: when the power goes in between, the next try knows the file as its own.
    let mut put = |p: &Path, text: &str| {
        mine.push((file_name(p), hash(text)));
        write_atomic(to.wrote, &serde_json::to_string(&mine).map_err(|e| e.to_string())?)?;
        write_atomic(p, text)?;
        if raw(p)? == text { Ok(()) } else { Err(format!("{} is not on the disk as it was written", p.display())) }
    };
    let (calendars, events): (Vec<Value>, Vec<Option<Value>>) = all.into_iter().unzip();
    let mut sent = json!({ "read": rfc(to.now), "calendars": calendars, "events": events });
    alone(&mut sent);
    put(&to.dir.join(RAW), &sent.to_string())?;
    for b in &books { put(&own::path_for(to.dir, &b.name()), &b.text())?; }
    let day = |t: i64| zones::wall("", t).format("%Y-%m-%d").to_string();
    let lines: String = rows.iter().map(|r| format!("- {}: {} events, on {} days from {} to {}\n", r.name, r.here, r.days_here, day(span.0), day(span.1))).collect();
    let apart = if notes.is_empty() { String::new() } else { format!("\n## Not kept as in Google\n\n{}", notes.iter().map(|n| format!("- {n}\n")).collect::<String>()) };
    // Files of another computer that came meanwhile, or its `copied.md`: then this one does not count.
    leftovers(to.dir, to.wrote)?;
    write_atomic(&to.dir.join(own::MARK), &format!("# The calendar\n\nCopied from Google Calendar on {}. Every event and every day was the same there and here. Google was only read.\nSince then Life OS uses only the files in this folder. `_google.json` is what Google sent that day, without the guests.\n\n{lines}{apart}", zones::wall("", to.now).format("%Y-%m-%d at %H:%M")))?;
    Ok(Tried { at, done: true, rows, notes, ..Default::default() })
}

// ---- The button ----

fn note() -> PathBuf { google::dir().join("calendar-copy.json") }
pub fn tried() -> Tried { std::fs::read_to_string(note()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default() }

type Lock = std::sync::OnceLock<usize>;
fn lock(which: &Lock, name: &str, ms: u32) -> Option<crate::notes::Saving> {
    let folder = || crate::notes::root().to_string_lossy().replace('\\', "/").to_lowercase();
    crate::notes::take(*which.get_or_init(|| crate::notes::lock_named(&format!("Local\\LifeOS-calendar-{name}-{}", folder())) as usize) as _, ms)
}

/// Keeps every other change to Google waiting, in all windows and in the background. Each change takes it too, so none falls
/// between the last look at Google and `copied.md`.
pub fn hold(ms: u32) -> Option<crate::notes::Saving> { static GOOGLE: Lock = Lock::new(); lock(&GOOGLE, "google", ms) }

const BUSY: &str = "Your calendar is being copied already.";

/// The button: makes the copy, and keeps how it went for the page.
pub fn press() -> R<()> {
    let got = now();
    let t = match &got { Ok(Some(t)) => t.clone(), Err(e) if e != BUSY => Tried { at: chrono::Local::now().timestamp() as u64, say: e.clone(), ..Default::default() }, _ => return got.map(|_| ()) };
    let _ = write_atomic(&note(), &serde_json::to_string(&t).unwrap_or_default());
    got.map(|_| ())
}

/// Makes the copy. None when the calendar is here already.
pub fn now() -> R<Option<Tried>> {
    static ONE: Lock = Lock::new();
    let Some(_one) = lock(&ONE, "copy", 0) else { return Err(BUSY.into()) };
    if own::on() { return Ok(None); }
    if !crate::notes::root().is_dir() { return Err("Your Life OS folder is not here yet. Wait until OneDrive is done.".into()); }
    let at = chrono::Local::now().timestamp();
    // A deleted event is still at Google while its Undo bar stands.
    let settled = || if google::waiting() { Err("An event that you deleted is still on its way to Google. Press again in two minutes.".to_string()) } else { Ok(()) };
    let got = settled().and_then(|()| run(&google::get_all, &To { dir: &own::dir(), wrote: &google::dir().join("calendar-copy-files.json"), now: at }, || {
        // A test never writes among his own backups.
        let dir = if super::made_up::on() { Some(google::dir().join("backups").to_string_lossy().into_owned()) } else { crate::settings::read()["backup_dir"].as_str().map(String::from) };
        crate::health::backup_now(dir).map(|_| ())
    }, || {
        let held = hold(60_000).ok_or("A change is still on its way to Google. Press again in a minute.")?;
        settled().map(|()| held)
    }, |p| own::bin(p, "a calendar copy that was cut off")));
    if own::on() { google::forget_copy(); }
    got.map(Some)
}
