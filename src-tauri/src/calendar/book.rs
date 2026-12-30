//! The calendar in Life OS's own files, one for each calendar: `calendar\<name>.md`. An event is a heading with its lines:
//!
//! ```text
//! # Uni
//!
//! - id: uni
//! - color: #33b679
//!
//! ## Algorithms lecture
//! - when: 2026-10-05 11:00 to 12:00
//! - zone: Europe/London
//! - repeat: FREQ=WEEKLY;BYDAY=MO
//! - pause: 2026-12-19 to 2027-01-03
//! - skip: 2026-11-02 11:00
//! - id: k3v9x2
//! ```
//!
//! A clock time is the one on the wall in the event's own zone. A whole day has no clock time, and its last day counts.
//! `pause` and `skip` take days out of a repeat: from one day to another with both, and one day. A day that differs from the
//! others is an event of its own, with `- of: k3v9x2 2026-11-09 11:00`, the time it had. `changed` is when Life OS saved it last,
//! `twin` the id of the event it is another version of. A line that is not known here stays.
//! Text in, text out: the files are read and written in own.rs.

use super::{rule, secs, zones, Calendar, Event, R};
use chrono::{Duration, NaiveDate, NaiveDateTime, NaiveTime};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, PartialEq)]
pub struct Block { lines: Vec<String> }

/// A calendar's file. `head` is all above the first event.
#[derive(Clone, Debug, PartialEq)]
pub struct Book { head: Vec<String>, pub blocks: Vec<Block> }

/// First moment and end as the file has them; the end of whole days is the day after the last one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum When { Days(NaiveDate, NaiveDate), Time(NaiveDateTime, NaiveDateTime) }

const DAY: &str = "%Y-%m-%d";

fn day(s: &str) -> Option<NaiveDate> { NaiveDate::parse_from_str(s.trim(), DAY).ok().filter(crate::notes::real) }
fn time(s: &str) -> Option<NaiveTime> { let s = s.trim(); NaiveTime::parse_from_str(s, "%H:%M").or_else(|_| NaiveTime::parse_from_str(s, "%H:%M:%S")).ok() }
fn both(s: &str) -> Option<NaiveDateTime> { let (d, t) = s.trim().split_once(' ')?; Some(day(d)?.and_time(time(t)?)) }
fn clock(t: NaiveDateTime) -> String { t.format(if t.format("%S").to_string() == "00" { "%H:%M" } else { "%H:%M:%S" }).to_string() }
fn stamp(t: NaiveDateTime) -> String { format!("{} {}", t.format(DAY), clock(t)) }

/// "2026-10-05 11:00 to 12:00", "2026-10-05 22:00 to 2026-10-06 06:00", "2026-10-05" or "2026-10-05 to 2026-10-09".
pub fn parse_when(s: &str) -> Option<When> {
    let (a, b) = s.split_once(" to ").map_or((s, None), |(a, b)| (a, Some(b)));
    if let Some(from) = day(a) {
        let last = match b { Some(b) => day(b)?, None => from };
        return (last >= from).then(|| Some(When::Days(from, last.succ_opt()?)))?;
    }
    let from = both(a)?;
    let to = match b {
        None => from + Duration::hours(1),
        Some(b) => both(b).or_else(|| time(b).map(|t| { let d = from.date().and_time(t); if d < from { d + Duration::days(1) } else { d } }))?,
    };
    (to >= from).then_some(When::Time(from, to))
}

pub fn when_text(w: When) -> String {
    match w {
        When::Days(a, b) if b - a <= Duration::days(1) => a.format(DAY).to_string(),
        When::Days(a, b) => format!("{} to {}", a.format(DAY), (b - Duration::days(1)).format(DAY)),
        When::Time(a, b) if a.date() == b.date() => format!("{} to {}", stamp(a), clock(b)),
        When::Time(a, b) => format!("{} to {}", stamp(a), stamp(b)),
    }
}

impl When {
    fn start(self) -> NaiveDateTime { match self { When::Days(a, _) => a.and_time(NaiveTime::MIN), When::Time(a, _) => a } }
    fn long(self) -> Duration { match self { When::Days(a, b) => b - a, When::Time(a, b) => b - a } }
    pub fn all_day(self) -> bool { matches!(self, When::Days(..)) }
    /// As long as before, from another start.
    fn at(self, start: NaiveDateTime) -> When {
        match self { When::Days(..) => When::Days(start.date(), start.date() + self.long()), When::Time(..) => When::Time(start, start + self.long()) }
    }
    /// The start as one day of a repeat is named by: "2026-11-02 11:00" or "2026-11-02".
    pub fn name(self, start: NaiveDateTime) -> String { if self.all_day() { start.format(DAY).to_string() } else { stamp(start) } }
}

/// His own words on one line, as a note can have more than one.
fn one_line(s: &str) -> String { s.replace('\\', "\\\\").replace("\r\n", "\n").replace(['\n', '\r'], "\\n") }
fn many_lines(s: &str) -> String {
    let (mut out, mut c) = (String::new(), s.chars());
    while let Some(x) = c.next() {
        match (x, if x == '\\' { c.next() } else { None }) { ('\\', Some('n')) => out.push('\n'), ('\\', Some(y)) => { if y != '\\' { out.push('\\') } out.push(y) } _ => out.push(x) }
    }
    out
}
pub fn said(title: &str, day: Option<NaiveDateTime>) -> String { format!("“{title}” {}", day.map_or("on a day that cannot be read".into(), |d| format!("on {}", d.format("%-d %B %Y")))) }
pub fn title_of(s: &str) -> String { let t = s.split_whitespace().collect::<Vec<_>>().join(" "); if t.is_empty() { "(no title)".into() } else { t } }

fn key<'a>(line: &'a str, k: &str) -> Option<&'a str> {
    let (name, v) = crate::notes::item(line)?.split_once(':')?;
    name.trim().eq_ignore_ascii_case(k).then(|| v.trim())
}
fn set(lines: &mut Vec<String>, k: &str, v: &str) {
    let at = lines.iter().position(|l| key(l, k).is_some());
    match (at, v.is_empty()) {
        (Some(i), true) => { lines.remove(i); }
        (Some(i), false) => lines[i] = format!("- {k}: {v}"),
        (None, true) => {}
        (None, false) => add(lines, k, v),
    }
}
/// One more line of this name, under its last one or under the last line of all.
fn add(lines: &mut Vec<String>, k: &str, v: &str) {
    let at = lines.iter().rposition(|l| key(l, k).is_some()).or(lines.iter().rposition(|l| crate::notes::item(l).is_some())).or(lines.iter().rposition(|l| !l.trim().is_empty())).map_or(0, |i| i + 1);
    lines.insert(at, format!("- {k}: {v}"));
}

/// An event as it is now and as the page wants it. What is None stays.
#[derive(Default, Clone, Debug)]
pub struct Change { pub title: Option<String>, pub when: Option<When>, pub zone: Option<String>, pub place: Option<String>, pub note: Option<String>, pub repeat: Option<String> }

impl Block {
    pub fn new(id: &str, title: &str, w: When, zone: &str) -> Block {
        let mut b = Block { lines: vec![format!("## {}", title_of(title)), format!("- when: {}", when_text(w)), format!("- id: {id}"), String::new()] };
        if !w.all_day() { b.set("zone", zone); }
        b
    }
    pub fn title(&self) -> String { title_of(self.lines[0].trim_start_matches('#')) }
    pub fn get(&self, k: &str) -> &str { self.lines.iter().find_map(|l| key(l, k)).unwrap_or_default() }
    pub fn all(&self, k: &str) -> Vec<&str> { self.lines.iter().filter_map(|l| key(l, k)).collect() }
    pub fn set(&mut self, k: &str, v: &str) { set(&mut self.lines, k, v); }
    /// Words that can have more than one line.
    pub fn set_text(&mut self, k: &str, v: &str) { self.set(k, one_line(v.trim_end()).trim()); }
    pub fn add(&mut self, k: &str, v: &str) { if !self.all(k).contains(&v) { add(&mut self.lines, k, v); } }
    /// Takes the line with just this out. False when it was not there.
    pub fn take_out(&mut self, k: &str, v: &str) -> bool { let n = self.lines.len(); self.lines.retain(|l| key(l, k) != Some(v)); self.lines.len() < n }
    fn keep(&mut self, k: &str, f: impl Fn(&str) -> Option<String>) {
        self.lines = std::mem::take(&mut self.lines).into_iter().filter_map(|l| match key(&l, k).map(&f) { Some(None) => None, Some(Some(v)) => Some(format!("- {k}: {v}")), None => Some(l) }).collect();
    }
    pub fn when(&self) -> Option<When> { parse_when(self.get("when")) }
    /// A line written by hand without an id gets one from its words, the same each time.
    pub fn id(&self) -> String {
        match self.get("id") { "" => { use sha2::Digest; sha2::Sha256::digest(self.lines[..2.min(self.lines.len())].join("\n")).iter().take(8).map(|b| format!("{b:02x}")).collect() } id => id.into() }
    }
    fn zone(&self) -> String { match self.get("zone") { z if zones::known(z) => z.into(), _ => zones::here() } }
    /// The last day a repeat can have, on the wall of its own zone; None without one. An end before the clock time of the event is
    /// the end of the day before.
    fn last_day(&self) -> Option<NaiveDate> {
        let u = self.get("repeat").split(';').find_map(|p| p.trim().to_ascii_uppercase().strip_prefix("UNTIL=").map(String::from))?;
        if let Some(d) = NaiveDate::parse_from_str(&u, "%Y%m%d").ok().filter(crate::notes::real) { return Some(d); }
        let t = NaiveDateTime::parse_from_str(u.trim_end_matches('Z'), "%Y%m%dT%H%M%S").ok().filter(crate::notes::real)?;
        let w = self.when()?;
        if w.all_day() { return Some(t.date()); }
        let t = if u.ends_with('Z') { zones::wall(&self.zone(), t.and_utc().timestamp()) } else { t };
        if t.time() < w.start().time() { t.date().pred_opt() } else { Some(t.date()) }
    }
    /// The rule with its last day as a plain date, for the page: a moment in UTC can be another day where he is.
    pub fn rule(&self) -> String {
        let text = self.get("repeat");
        self.last_day().map_or(text.into(), |d| format!("{};UNTIL={}", rule::without(text, &["UNTIL"]).join(";"), d.format("%Y%m%d")))
    }
    fn repeats(&self) -> bool { !self.get("repeat").is_empty() }
    fn of(&self) -> Option<(&str, NaiveDateTime)> { let (id, at) = self.get("of").split_once(' ')?; Some((id, named(at)?)) }
    pub fn note(&self) -> String { many_lines(self.get("note")) }
    /// Google keeps birthdays of contacts as events; Life OS has its own, in people.md.
    fn seen(&self) -> bool { self.get("kind") != "birthday" }

    /// Its lines without the empty ones.
    fn solid(&self) -> Vec<&str> { self.lines.iter().map(|l| l.trim()).filter(|l| !l.is_empty()).collect() }
    /// What he sees of it: not its name in the file, and not when it was saved.
    fn words(&self) -> Vec<&str> { self.solid().into_iter().filter(|l| !["id", "twin", "changed"].iter().any(|k| key(l, k).is_some())).collect() }

    /// Its name and first day, for a sentence: “Dentist” on 3 March 2027.
    pub fn said(&self) -> String { said(&self.title(), self.when().map(When::start)) }

    fn change(&mut self, c: &Change) {
        if let Some(t) = &c.title { self.lines[0] = format!("## {}", title_of(t)); }
        if let Some(w) = c.when {
            self.set("when", &when_text(w));
            let zone = if w.all_day() { String::new() } else { c.zone.clone().unwrap_or_else(|| self.zone()) };
            self.set("zone", &zone);
        }
        if let Some(p) = &c.place { self.set_text("place", p); }
        if let Some(n) = &c.note { self.set_text("note", n); }
        if let Some(r) = &c.repeat { self.set("repeat", r); }
    }

    fn paused(&self, d: NaiveDate) -> bool { self.pauses().iter().any(|(a, b)| (*a..=*b).contains(&d)) }
    pub fn pauses(&self) -> Vec<(NaiveDate, NaiveDate)> {
        self.all("pause").into_iter().filter_map(|p| match parse_when(p)? { When::Days(a, b) => Some((a, b - Duration::days(1))), When::Time(..) => None }).collect()
    }

    /// Every day of the repeat by the time the rule gives it, skipped and paused ones too, until `stop`.
    fn each(&self, stop: impl FnMut(NaiveDateTime, i64) -> bool) -> R<()> {
        let Some(w) = self.when() else { return Ok(()) };
        let zone = if w.all_day() { String::new() } else { self.zone() };
        let moment = |t: NaiveDateTime| if w.all_day() { t.and_utc().timestamp() } else { zones::moment(&zone, t) };
        let mut stop = stop;
        // A day added by hand ("also") comes in its place.
        let mut extra: Vec<NaiveDateTime> = self.all("also").into_iter().filter_map(named).collect();
        extra.sort_unstable();
        let (mut i, mut done) = (0, false);
        rule::parse(self.get("repeat"))?.each(w.start(), moment, |t, at| {
            while i < extra.len() && extra[i] <= t { i += 1; if extra[i - 1] != t && stop(extra[i - 1], moment(extra[i - 1])) { done = true; return true; } }
            done = stop(t, at);
            done
        });
        while !done && i < extra.len() { done = stop(extra[i], moment(extra[i])); i += 1; }
        Ok(())
    }
}

fn named(s: &str) -> Option<NaiveDateTime> { both(s).or_else(|| day(s).map(|d| d.and_time(NaiveTime::MIN))) }

/// Google gives the days of a repeat that was once cut in two the name of the first part. Such a name is still found.
fn base(id: &str) -> &str {
    match id.rfind("_R") { Some(i) if id[i + 2..].len() >= 8 && id[i + 2..].chars().all(|c| c.is_ascii_digit() || c == 'T' || c == 'Z') => &id[..i], _ => id }
}

/// The name of one day of a repeat: the id of the event with the time the rule gives it, as Google names it. The whole id, so two
/// repeats never have a day with the same name.
pub fn day_id(id: &str, w: When, zone: &str, start: NaiveDateTime) -> String {
    if w.all_day() { return format!("{id}_{}", start.format("%Y%m%d")); }
    format!("{id}_{}", chrono::DateTime::from_timestamp(zones::moment(zone, start), 0).unwrap_or_default().format("%Y%m%dT%H%M%SZ"))
}

/// What an id on the page stands for: an event with lines of its own, or a day that only the rule of block `of` makes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Found { Own(usize), Day { of: usize, start: NaiveDateTime } }

const GONE: &str = "This event is not there any more";

/// Google names the main calendar after the address of its owner, which says nothing as a tag.
pub fn shown_name(name: String, main: bool) -> String { if main && name.contains('@') { "Personal".into() } else { name } }

impl Book {
    pub fn parse(text: &str) -> Book {
        let mut b = Book { head: vec![], blocks: vec![] };
        for l in text.lines() {
            if l.starts_with("## ") { b.blocks.push(Block { lines: vec![l.into()] }); } else { b.blocks.last_mut().map_or(&mut b.head, |x| &mut x.lines).push(l.into()); }
        }
        b
    }
    pub fn new(id: &str, name: &str, color: &str, main: bool) -> Book {
        let mut head = vec![format!("# {}", title_of(name)), String::new(), format!("- id: {id}"), format!("- color: {color}")];
        if main { head.push("- main: yes".into()); }
        head.push(String::new());
        Book { head, blocks: vec![] }
    }
    pub fn text(&self) -> String { let mut t = self.head.iter().chain(self.blocks.iter().flat_map(|b| &b.lines)).cloned().collect::<Vec<_>>().join("\n"); t.push('\n'); t }
    pub fn head(&self, k: &str) -> &str { self.head.iter().find_map(|l| key(l, k)).unwrap_or_default() }
    pub fn set_head(&mut self, k: &str, v: &str) { set(&mut self.head, k, v); }
    pub fn id(&self) -> &str { self.head("id") }
    pub fn name(&self) -> String { self.head.iter().find_map(|l| l.strip_prefix("# ")).map(title_of).unwrap_or_default() }
    pub fn rename(&mut self, name: &str) {
        let new = format!("# {}", title_of(name));
        match self.head.iter().position(|l| l.starts_with("# ")) { Some(i) => self.head[i] = new, None => self.head.insert(0, new) }
    }
    pub fn calendar(&self) -> Calendar {
        Calendar { id: self.id().into(), name: shown_name(self.name(), self.head("main") == "yes"), color: Some(self.head("color")).filter(|c| !c.is_empty()).unwrap_or("#9b3346").into(), primary: self.head("main") == "yes", writable: self.head("read only") != "yes", shared: false }
    }
    /// Holidays and birthdays of Google were never shown; they are in the files all the same.
    pub fn shown(&self) -> bool { !self.id().is_empty() && self.head("shown") != "no" }

    /// Takes in another file of the same calendar, which OneDrive makes when two computers save at once. An event of both is one.
    /// Where they differ the later change counts, by the line `changed`. When that does not say which is later, both stay, and
    /// the second one is marked `twin`.
    pub fn join(&mut self, other: Book) {
        let mut at: HashMap<String, usize> = self.blocks.iter().enumerate().map(|(i, b)| (b.id(), i)).collect();
        // The places of the twins, so a large calendar is not walked through for each event.
        let mut twins: HashMap<String, Vec<usize>> = HashMap::new();
        let twin_at = |all: &mut HashMap<String, Vec<usize>>, b: &Block, i: usize| if !b.get("twin").is_empty() { all.entry(b.get("twin").into()).or_default().push(i) };
        for (i, b) in self.blocks.iter().enumerate() { twin_at(&mut twins, b, i); }
        for mut b in other.blocks {
            let id = b.id();
            let Some(&i) = at.get(&id) else { twin_at(&mut twins, &b, self.blocks.len()); at.insert(id, self.blocks.len()); self.push(b); continue };
            if self.blocks[i].words() == b.words() || twins.get(&id).is_some_and(|t| t.iter().any(|&x| self.blocks[x].get("twin") == id && self.blocks[x].words() == b.words())) { continue; }
            match self.blocks[i].get("changed").cmp(b.get("changed")) {
                std::cmp::Ordering::Less => { if b.lines.last().is_none_or(|l| !l.trim().is_empty()) { b.lines.push(String::new()); } twin_at(&mut twins, &b, i); self.blocks[i] = b }
                std::cmp::Ordering::Greater => {}
                std::cmp::Ordering::Equal => {
                    let new = (2..).map(|n| format!("{id}-{n}")).find(|n| !at.contains_key(n)).unwrap_or_default();
                    b.set("id", &new);
                    b.set("twin", &id);
                    at.insert(new, self.blocks.len());
                    twin_at(&mut twins, &b, self.blocks.len());
                    self.push(b);
                }
            }
        }
    }

    /// The events that stand twice after `join`, as long as both are there.
    pub fn twins(&self) -> Vec<&Block> {
        let ids: HashSet<String> = self.blocks.iter().map(Block::id).collect();
        self.blocks.iter().filter(|b| ids.contains(b.get("twin"))).collect()
    }

    /// Marks each event that is not as it was in `was` with the time of now.
    pub fn stamp(&mut self, was: &Book, now: &str) {
        let old: HashSet<Vec<&str>> = was.blocks.iter().map(Block::solid).collect();
        for b in &mut self.blocks { if !old.contains(&b.solid()) { b.set("changed", now); } }
    }

    /// One event more at the end, with an empty line before it.
    pub fn push(&mut self, b: Block) {
        let last = self.blocks.last_mut().map_or(&mut self.head, |b| &mut b.lines);
        if last.last().is_none_or(|l| !l.trim().is_empty()) { last.push(String::new()); }
        self.blocks.push(b);
    }

    fn event(&self, b: &Block, id: String, w: When, zone: &str, start: NaiveDateTime, repeat: &str) -> Event {
        let w = w.at(start);
        let (start, end) = match w {
            When::Days(a, b) => (a.format(DAY).to_string(), b.format(DAY).to_string()),
            When::Time(a, b) => {
                let (from, to) = (zones::moment(zone, a), zones::moment(zone, b));
                // In spring 01:30 to 02:00 starts at 02:30, as there is no 01:30: it keeps its length then.
                (zones::rfc(zone, from), zones::rfc(zone, if to < from { from + w.long().num_seconds() } else { to }))
            }
        };
        Event { id, calendar_id: self.id().into(), title: b.title(), start, end, all_day: w.all_day(), location: many_lines(b.get("place")), recurring_id: repeat.into(), declined: b.get("declined") == "yes", note: b.note(), zone: if w.all_day() { String::new() } else { zone.into() } }
    }

    /// What is on between two moments. A repeat with a rule that is not known here shows its first day.
    pub fn events(&self, from: i64, to: i64) -> Vec<Event> {
        let mut out = vec![];
        // Looked up once: with hundreds of repeats a walk through the whole book for each of them takes seconds.
        let changed: Vec<(&str, NaiveDateTime)> = self.blocks.iter().filter_map(Block::of).collect();
        let mut mains: HashMap<String, &Block> = HashMap::new();
        if !changed.is_empty() { for b in &self.blocks { mains.entry(b.id()).or_insert(b); } }
        for b in self.blocks.iter().filter(|b| b.seen()) {
            let Some(w) = b.when() else { continue };
            let zone = if w.all_day() { String::new() } else { b.zone() };
            let edges = |start: NaiveDateTime| {
                let e = w.at(start);
                if e.all_day() { (secs(&start.format(DAY).to_string()).unwrap_or_default(), secs(&(start + e.long()).format(DAY).to_string()).unwrap_or_default()) } else { (zones::moment(&zone, start), zones::moment(&zone, start + e.long())) }
            };
            let fits = |start: NaiveDateTime| { let (a, z) = edges(start); a < to && (z > from || (a == z && a >= from)) };
            if let Some((id, at)) = b.of() {
                if mains.get(id).is_some_and(|m| m.all("skip").into_iter().filter_map(named).any(|s| s == at) || m.paused(w.start().date())) { continue; }
                if fits(w.start()) { out.push(self.event(b, b.id(), w, &zone, w.start(), id)); }
                continue;
            }
            if !b.repeats() || rule::parse(b.get("repeat")).is_err() {
                if fits(w.start()) { out.push(self.event(b, b.id(), w, &zone, w.start(), "")); }
                continue;
            }
            let id = b.id();
            let mut not: Vec<NaiveDateTime> = b.all("skip").into_iter().filter_map(named).collect();
            not.extend(changed.iter().filter(|(of, _)| *of == id).map(|(_, at)| *at));
            let pauses = b.pauses();
            let _ = b.each(|t, at| {
                // A day more, as the first second of a whole day is not the same here as in the rule.
                if at - 86_400 > to { return true; }
                if at + w.long().num_seconds() + 2 * 86_400 > from && fits(t) && !not.contains(&t) && !pauses.iter().any(|(a, z)| (*a..=*z).contains(&t.date())) { out.push(self.event(b, day_id(&id, w, &zone, t), w, &zone, t, &id)); }
                false
            });
        }
        out
    }

    /// Every event by its own lines, at any date; of a repeat its first day.
    pub fn firsts(&self) -> Vec<Event> {
        self.blocks.iter().filter_map(|b| { let w = b.when()?; Some(self.event(b, b.id(), w, &b.zone(), w.start(), b.of().map_or("", |(id, _)| id))) }).collect()
    }

    /// One event as the pages get it; of a repeat its first day.
    pub fn one(&self, id: &str) -> R<Event> {
        let (i, start) = match self.find(id)? { Found::Own(i) => (i, None), Found::Day { of, start } => (of, Some(start)) };
        let b = &self.blocks[i];
        let (w, zone) = (b.when().ok_or(GONE)?, b.zone());
        Ok(match start {
            Some(s) => self.event(b, day_id(&b.id(), w, &zone, s), w, &zone, s, &b.id()),
            None => self.event(b, b.id(), w, &zone, w.start(), b.of().map_or("", |(id, _)| id)),
        })
    }

    /// The zone of an event, "" for whole days.
    pub fn zone_of(&self, id: &str) -> R<String> {
        let (Found::Own(i) | Found::Day { of: i, .. }) = self.find(id)?;
        Ok(if self.blocks[i].when().ok_or(GONE)?.all_day() { String::new() } else { self.blocks[i].zone() })
    }

    pub fn find(&self, id: &str) -> R<Found> {
        if let Some(i) = self.blocks.iter().position(|b| b.id() == id) {
            // The id of a repeat itself is its first day.
            return Ok(if self.blocks[i].repeats() { Found::Day { of: i, start: self.blocks[i].when().ok_or(GONE)?.start() } } else { Found::Own(i) });
        }
        let named = |short: bool| self.blocks.iter().enumerate().filter(|(_, b)| b.repeats()).map(move |(i, b)| (i, b, short));
        for (i, b, short) in named(false).chain(named(true)) {
            let mine = b.id();
            let (Some(at), Some(w)) = (id.strip_prefix(if short { base(&mine) } else { &mine }).and_then(|r| r.strip_prefix('_')), b.when()) else { continue };
            let named = if w.all_day() { NaiveDate::parse_from_str(at, "%Y%m%d").ok().map(|d| d.and_time(NaiveTime::MIN)) } else { NaiveDateTime::parse_from_str(at, "%Y%m%dT%H%M%SZ").ok() };
            let Some(named) = named.map(|t| t.and_utc().timestamp()) else { continue };
            // By the moment: the clock time of a day in the hour that spring skips is another one than its rule says.
            let mut there = None;
            b.each(|t, at| { if at == named { there = Some(t); } at >= named })?;
            if let Some(start) = there { return Ok(Found::Day { of: i, start }); }
        }
        Err(GONE.into())
    }

    /// The repeat that a day belongs to, and the time its rule gives that day.
    fn series(&self, f: Found) -> Option<(usize, NaiveDateTime)> {
        match f {
            Found::Day { of, start } => Some((of, start)),
            Found::Own(i) => { let (id, at) = self.blocks[i].of()?; Some((self.blocks.iter().position(|m| m.id() == id)?, at)) }
        }
    }

    /// A day of a repeat as an event of its own, so it can differ.
    fn own_day(&self, of: usize, start: NaiveDateTime) -> Block {
        let (m, w) = (&self.blocks[of], self.blocks[of].when());
        let mut b = m.clone();
        for k in ["repeat", "skip", "pause", "also", "twin"] { b.lines.retain(|l| key(l, k).is_none()); }
        if let Some(w) = w {
            b.set("when", &when_text(w.at(start)));
            b.set("id", &day_id(&m.id(), w, &m.zone(), start));
            b.set("of", &format!("{} {}", m.id(), w.name(start)));
        }
        b
    }

    /// Changes one event, or one day of a repeat. The new id is the old one.
    pub fn change(&mut self, id: &str, c: &Change) -> R<()> {
        match self.find(id)? {
            Found::Own(i) => self.blocks[i].change(c),
            Found::Day { of, start } => { let mut b = self.own_day(of, start); b.change(c); self.push(b); }
        }
        Ok(())
    }

    /// Changes the lines of the event itself, for all its days.
    pub fn change_main(&mut self, id: &str, c: &Change) -> R<()> {
        let i = self.blocks.iter().position(|b| b.id() == id).ok_or(GONE)?;
        self.blocks[i].change(c);
        Ok(())
    }

    /// Cuts a repeat in two before this day, so what comes after can differ and what was stays. Returns the second part, which
    /// is the whole one for the first day.
    fn split(&mut self, of: usize, start: NaiveDateTime, new_id: &str) -> R<usize> {
        let w = self.blocks[of].when().ok_or(GONE)?;
        if start <= w.start() { return Ok(of); }
        let old = self.blocks[of].id();
        let mut before = 0;
        self.blocks[of].each(|t, _| { if t < start { before += 1; } t >= start })?;
        let text = self.blocks[of].get("repeat").to_string();
        let count = text.split(';').find_map(|p| p.to_ascii_uppercase().strip_prefix("COUNT=").and_then(|n| n.parse::<i32>().ok()));
        let mut next = self.blocks[of].clone();
        next.set("id", new_id);
        next.set("when", &when_text(w.at(start)));
        if let Some(n) = count { next.set("repeat", &format!("{};COUNT={}", rule::without(&text, &["COUNT"]).join(";"), (n - before).max(1))); }
        for k in ["skip", "also"] {
            next.keep(k, |v| named(v).filter(|t| *t >= start).map(|_| v.into()));
            self.blocks[of].keep(k, |v| named(v).filter(|t| *t < start).map(|_| v.into()));
        }
        self.stop_before(of, w, start);
        self.follow(&old, new_id, start, w, &next.zone(), Duration::zero());
        self.push(next);
        Ok(self.blocks.len() - 1)
    }

    /// The days with lines of their own go along with their repeat, those from `start` on: its id, the time it gives them now, and
    /// a name by both. With the name of before, one of them could be called as another day is now, and hide it.
    fn follow(&mut self, old: &str, new: &str, start: NaiveDateTime, w: When, zone: &str, by: Duration) {
        for b in &mut self.blocks {
            let Some(at) = b.of().filter(|(id, at)| *id == old && *at >= start).map(|(_, at)| at + by) else { continue };
            b.set("of", &format!("{new} {}", w.name(at)));
            b.set("id", &day_id(new, w, zone, at));
        }
    }

    fn stop_before(&mut self, of: usize, w: When, start: NaiveDateTime) {
        let zone = self.blocks[of].zone();
        let last = end_of(start.date() - Duration::days(1), w.all_day(), &zone); // the day before, so no page says that it ends today
        let rest = rule::without(self.blocks[of].get("repeat"), &["UNTIL", "COUNT"]).join(";");
        self.blocks[of].set("repeat", &format!("{rest};UNTIL={last}"));
    }

    /// Changes this day of a repeat and all that come after it. What was before stays as it was.
    /// Returns the id of the repeat with the change.
    pub fn change_on(&mut self, id: &str, new_id: &str, c: &Change) -> R<String> {
        let found = self.find(id)?;
        let Some((of, start)) = self.series(found) else { self.change(id, c)?; return Ok(id.into()) };
        // The day on the page can be one that was changed by hand: it takes the change too, and keeps what the page did not change.
        let by_hand = matches!(found, Found::Own(_));
        let old = self.blocks[of].when().ok_or(GONE)?;
        let i = self.split(of, start, new_id)?;
        let me = self.blocks[i].id();
        let Some(new) = c.when else { self.blocks[i].change(c); if by_hand { self.also_own(i, start, c); } return Ok(me) };
        if new.all_day() != old.all_day() { return Err("Whole days and clock times cannot change for all days at once. Make a new event for it.".into()); }
        let (by, days) = (new.start() - start, (new.start().date() - start.date()).num_days());
        let text = self.blocks[i].get("repeat").to_string();
        let r = rule::parse(&text)?;
        if days != 0 && !r.plain() && !r.weekly() { return Err("This one repeats by a rule of its own, so only its time can change for all days. Change one day at a time, or make a new event.".into()); }
        let text = if days != 0 { rule::turned(&text, days) } else { text };
        // Another clock time leaves the last day where it is; another day takes it along.
        let last = self.blocks[i].last_day().map(|d| d + Duration::days(days));
        let end = last.map(|d| end_of(d, new.all_day(), c.zone.as_deref().filter(|z| zones::known(z)).unwrap_or(&self.blocks[i].zone())));
        let text = match end { Some(e) => format!("{};UNTIL={e}", rule::without(&text, &["UNTIL"]).join(";")), None => text };
        let name = |v: &str| named(v).map(|t| new.name(t + by));
        for k in ["skip", "also"] { self.blocks[i].keep(k, name); }
        self.blocks[i].change(c);
        self.blocks[i].set("repeat", &text);
        if by.is_zero() { if by_hand { self.also_own(i, start, c); } return Ok(me); }
        // Tuesday has now the time that Wednesday had: with the old id a page that is open would take the one for the other.
        self.blocks[i].set("id", new_id);
        let zone = self.blocks[i].zone();
        self.follow(&me, new_id, NaiveDateTime::MIN, new, &zone, by);
        if by_hand { self.also_own(i, start + by, c); }
        Ok(new_id.into())
    }
    /// The day of repeat `of` that has lines of its own takes a change too. When it is then as all the others, its lines go.
    fn also_own(&mut self, of: usize, start: NaiveDateTime, c: &Change) {
        let id = self.blocks[of].id();
        let Some(k) = self.blocks.iter().position(|b| b.of() == Some((id.as_str(), start))) else { return };
        self.blocks[k].change(c);
        let same = |a: &Block, b: &Block| a.title() == b.title() && ["when", "zone", "place", "note"].iter().all(|x| a.get(x) == b.get(x));
        if same(&self.blocks[k], &self.own_day(of, start)) { self.blocks.remove(k); }
    }

    /// Where block `of` is now that `found` went.
    fn series_after(&self, found: Found, of: usize) -> usize { match found { Found::Own(i) if i < of => of - 1, _ => of } }

    /// Takes one day out of a repeat. Err for an event that does not repeat.
    pub fn skip(&mut self, id: &str) -> R<()> {
        let (of, start) = self.series(self.find(id)?).ok_or("This event does not repeat")?;
        let v = self.blocks[of].when().ok_or(GONE)?.name(start);
        self.blocks[of].add("skip", &v);
        Ok(())
    }
    /// The day is back.
    pub fn unskip(&mut self, id: &str) -> R<()> {
        let (of, start) = self.series(self.find(id)?).ok_or("This event does not repeat")?;
        let v = self.blocks[of].when().ok_or(GONE)?.name(start);
        if self.blocks[of].take_out("skip", &v) { Ok(()) } else { Err("That day is there already".into()) }
    }
    /// The days that were taken out one by one, not over yet on `from`: each with the id that `unskip` knows.
    pub fn left_out(&self, id: &str, from: NaiveDate) -> R<Vec<(NaiveDate, String)>> {
        let b = &self.blocks[self.main(id)?];
        let (w, zone) = (b.when().ok_or(GONE)?, b.zone());
        let mut all: Vec<_> = b.all("skip").into_iter().filter_map(named).filter(|t| t.date() >= from).collect();
        all.sort_unstable();
        all.dedup();
        Ok(all.into_iter().map(|t| (t.date(), day_id(&b.id(), w, &zone, t))).collect())
    }
    pub fn repeats(&self, id: &str) -> R<bool> { Ok(self.series(self.find(id)?).is_some()) }

    /// Takes an event out; of a repeat this day and all after it.
    pub fn remove(&mut self, id: &str) -> R<Vec<Block>> {
        let found = self.find(id)?;
        let Some((of, start)) = self.series(found) else { let Found::Own(i) = found else { return Err(GONE.into()) }; return Ok(vec![self.blocks.remove(i)]) };
        let (me, w) = (self.blocks[of].id(), self.blocks[of].when().ok_or(GONE)?);
        let first = start <= w.start();
        if !first { self.stop_before(of, w, start); }
        let (gone, stay) = std::mem::take(&mut self.blocks).into_iter().partition(|b| (first && b.id() == me) || b.of().is_some_and(|(id, at)| id == me && at >= start));
        self.blocks = stay;
        Ok(gone)
    }

    /// The event leaves this calendar as lines for another one: one event, one day as an event of its own, or with `on` the
    /// repeat from this day.
    pub fn take(&mut self, id: &str, on: bool, new_id: &str) -> R<Vec<Block>> {
        let found = self.find(id)?;
        let Some((of, start)) = self.series(found) else { return self.remove(id) };
        if on {
            let i = self.split(of, start, new_id)?;
            let me = self.blocks[i].id();
            let (out, stay) = std::mem::take(&mut self.blocks).into_iter().partition(|b| b.id() == me || b.of().is_some_and(|(id, _)| id == me));
            self.blocks = stay;
            return Ok(out);
        }
        let mut b = match found { Found::Own(i) => self.blocks.remove(i), Found::Day { .. } => self.own_day(of, start) };
        let of = self.series_after(found, of);
        b.set("of", "");
        b.set("id", new_id);
        let v = self.blocks[of].when().ok_or(GONE)?.name(start);
        self.blocks[of].add("skip", &v);
        Ok(vec![b])
    }

    /// The block of a repeat, by the id of one of its days or by its own.
    pub fn main(&self, id: &str) -> R<usize> { Ok(self.series(self.find(id)?).ok_or("This event does not repeat")?.0) }

    /// Another last day for a repeat, or none.
    pub fn end(&mut self, id: &str, last: &str) -> R<()> {
        let i = self.main(id)?;
        let w = self.blocks[i].when().ok_or(GONE)?;
        not_before(last, w)?;
        let rest = rule::without(self.blocks[i].get("repeat"), &["UNTIL", "COUNT"]).join(";");
        let zone = self.blocks[i].zone();
        let new = if last.is_empty() { rest } else { format!("{rest};UNTIL={}", last_text(last, w.all_day(), &zone)?) };
        self.blocks[i].set("repeat", &new);
        Ok(())
    }
}

fn utc(at: i64) -> String { chrono::DateTime::from_timestamp(at, 0).unwrap_or_default().format("%Y%m%dT%H%M%SZ").to_string() }

/// The last day of a repeat as its rule writes it: a day for whole days, else the end of that day where the event is.
pub fn last_text(last: &str, all_day: bool, zone: &str) -> R<String> {
    Ok(end_of(day(last).ok_or(format!("Bad date: {last}"))?, all_day, zone))
}
fn end_of(d: NaiveDate, all_day: bool, zone: &str) -> String {
    if all_day { d.format("%Y%m%d").to_string() } else { utc(zones::moment(zone, d.and_hms_opt(23, 59, 59).unwrap_or_default())) }
}
/// A repeat with its last day before its first one would show nowhere, and be saved all the same.
pub fn not_before(last: &str, w: When) -> R<()> {
    if day(last).is_some_and(|d| d < w.start().date()) { Err("The repeat would end before its first day".into()) } else { Ok(()) }
}

/// From one day to another, both off. As the file has it.
pub fn pause_text(from: &str, to: &str) -> R<String> {
    let (a, b) = (day(from).ok_or(format!("Bad date: {from}"))?, day(to).ok_or(format!("Bad date: {to}"))?);
    if b < a { return Err("The last day is before the first one".into()); }
    Ok(when_text(When::Days(a, b + Duration::days(1))))
}

/// For fuzz.rs: what this module does with the text of a file.
#[cfg(test)]
pub(super) fn shake(g: &mut crate::fuzz::Gen, t: &str) {
    let (w, x, d) = (g.word(), g.word(), g.day());
    let Some(b) = g.run("book", || Book::parse(t)) else { return };
    g.same("calendar text", &b.text(), t);
    g.run("when", || { for s in [&w, &d, &format!("{d} 10:00 to {w}"), &format!("{d} to {d}"), &format!("{d} 23:59")] { if let Some(w) = parse_when(s) { when_text(w); } } let _ = pause_text(&d, &d); let _ = last_text(&d, false, "Europe/London"); });
    let day = |s: &str| secs(s).unwrap_or_default();
    let all = g.run("events", || b.events(day("2026-10-01"), day("2026-12-31"))).unwrap_or_default();
    // Each repeat is counted from its first day, so a far year costs time for each of them: a few at the end of time, a lot in 2050.
    let far = if b.blocks.len() < 40 { "9999" } else { "2050" };
    g.run("events far", || b.events(day(&format!("{far}-01-01")), day(&format!("{far}-12-31"))).len());
    g.run("firsts", || b.firsts().len());
    g.run("join", || { let mut c = b.clone(); c.join(b.clone()); c.twins().len() });
    g.run("stamp", || b.clone().stamp(&b, "now"));
    for _ in 0..if b.blocks.len() < 40 { 3 } else { 1 } {
        let k = g.below(all.len());
        let id = all.get(k).map_or(w.clone(), |e| e.id.clone());
        let c = Change { title: Some(w.clone()), when: parse_when(&d).or(parse_when("2026-11-02 09:00 to 10:00")), zone: Some("Europe/London".into()), place: None, note: Some(x.clone()), repeat: None };
        for (name, f) in [
            ("change", &(|b: &mut Book| b.change(&id, &c).map(drop)) as &dyn Fn(&mut Book) -> R<()>),
            ("change_on", &|b| b.change_on(&id, "new", &c).map(drop)), ("skip", &|b| b.skip(&id)), ("unskip", &|b| b.unskip(&id)), ("remove", &|b| b.remove(&id).map(drop)),
            ("take", &|b| b.take(&id, false, "new").map(drop)), ("take on", &|b| b.take(&id, true, "new").map(drop)), ("end", &|b| b.end(&id, &d)),
        ] {
            let mut c = b.clone();
            g.run(name, || drop(f(&mut c)));
            g.run("events after", || c.events(day("2026-10-01"), day("2026-12-31")).len());
        }
        g.run("one", || drop(b.one(&id)));
        g.run("left_out", || drop(b.left_out(&id, NaiveDate::from_ymd_opt(2026, 12, 20).unwrap())));
    }
}
