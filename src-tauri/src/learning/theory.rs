//! The driving theory course: it comes with the app, so it is in no folder. `src/lib/life/theory/lessons.json` holds the lessons (made by
//! scripts/driving/build.mjs), the key of one is `driving#margins1`. What was read stands in `learning.md` as for each course.
//! The answers to its practice questions are in `theory.md` of the Life OS folder, hand-editable:
//!   ## Tests     `- 2026-12-27 14:30 · mock · 44 of 50 · 2460 s`     the kind is mock or hazard; the time taken only when it is known
//!   ## Answers   `- margins1-01: +-+`                               a question and its last five answers, right or wrong
//!   ## Again     `- margins1-01: 2026-12-29 · 3 days · 2.5`   a question that was wrong once: the day it comes back, how long it rested, and
//!                                                               how fast that grows (a light SM-2)
//! A save adds to what stands there, and every other line stays.

use super::{put, Course, Head, Lesson};
use crate::notes::{item, read, root, write_atomic};
use chrono::{Days, NaiveDate};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::BTreeMap, path::PathBuf, sync::LazyLock};

type R<T> = Result<T, String>;
const ID: &str = "driving";
const KEPT: usize = 5;

#[derive(Deserialize)]
struct Page { id: String, topic: String, title: String, body: Vec<Value>, tasks: Vec<Value>, sources: Vec<Value> }

static PAGES: LazyLock<Vec<Page>> = LazyLock::new(|| serde_json::from_str(include_str!("../../../src/lib/life/theory/lessons.json")).unwrap_or_default());

/// The topic stands where other courses have the number of the lesson.
fn head(p: &Page) -> Head { Head { key: format!("{ID}#{}", p.id), id: p.topic.clone(), title: p.title.clone(), en: p.title.clone(), video: String::new(), tasks: p.tasks.len(), words: super::words(&p.body) + super::words(&p.tasks), code: 0 } }

pub(super) fn course() -> Course { Course { id: ID.into(), name: "Driving theory".into(), section: "Driving".into(), lessons: PAGES.iter().map(head).collect(), own: false } }

/// None: the key is of another course.
pub(super) fn lesson(key: &str) -> Option<R<Lesson>> {
    let id = key.strip_prefix(ID)?.strip_prefix('#')?;
    Some(PAGES.iter().find(|p| p.id == id).map(|p| Lesson { head: head(p), body: p.body.clone(), tasks: p.tasks.clone(), problems: vec![], sources: p.sources.clone(), own: None }).ok_or(format!("No such lesson: {key}")))
}

// ---- The answers ----

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Test { pub kind: String, pub points: u32, pub of: u32, pub seconds: Option<u32> }
#[derive(Serialize, Debug, PartialEq)]
pub struct Done { pub at: String, #[serde(flatten)] pub test: Test }
fn day<S: serde::Serializer>(d: &NaiveDate, s: S) -> Result<S::Ok, S::Error> { s.collect_str(d) }
/// When a question that was wrong once comes back.
#[derive(Serialize, Debug, PartialEq, Clone, Copy)]
pub struct Again { #[serde(serialize_with = "day")] pub due: NaiveDate, pub days: u32, pub ease: f64 }
#[derive(Serialize, Debug, PartialEq, Default)]
pub struct State { pub tests: Vec<Done>, pub answers: BTreeMap<String, String>, pub again: BTreeMap<String, Again> }
#[derive(Deserialize, Debug)]
pub struct Answer { pub id: String, pub right: bool }

const START: &str = "# Driving theory\n\nThe page Driving test keeps this: your tests, and each question with its last answers, + for right and - for wrong.\n";

fn test_of(line: &str) -> Option<Done> {
    let mut f = line.split(" · ").map(str::trim);
    let (at, kind) = (f.next()?, f.next()?);
    let (points, of) = f.next()?.split_once(" of ")?;
    let seconds = f.next().and_then(|s| s.strip_suffix(" s")?.parse().ok());
    Some(Done { at: at.into(), test: Test { kind: kind.into(), points: points.parse().ok()?, of: of.parse().ok()?, seconds } })
}

fn answer_of(line: &str) -> Option<(String, String)> {
    let (id, marks) = line.split_once(':')?;
    let marks: String = marks.chars().filter(|c| matches!(c, '+' | '-')).collect();
    (!marks.is_empty()).then(|| (id.trim().into(), marks))
}

fn again_of(line: &str) -> Option<(String, Again)> {
    let (id, rest) = line.split_once(':')?;
    let mut f = rest.split(" · ").map(str::trim);
    let due = f.next()?.parse().ok()?;
    let days = f.next()?.split(' ').next()?.parse().ok()?;
    let ease = f.next()?.parse().ok().filter(|e| (LEAST..=EASE).contains(e))?;
    Some((id.trim().into(), Again { due, days, ease }))
}

const EASE: f64 = 2.5;
const LEAST: f64 = 1.3;
const LONGEST: u32 = 365;
/// Wrong: it comes back tomorrow, and grows slower from then on. Right on its day or later: after 3 days, then each time 1.3 to 2.5 times as
/// long. Right before its day changes nothing, so a second try in the same minute is no proof. None: it was never wrong.
fn rests(was: Option<Again>, missed: bool, right: bool, today: NaiveDate) -> Option<Again> {
    let on = |days: u32, ease| Again { due: today.checked_add_days(Days::new(days.into())).unwrap_or(today), days, ease };
    if !right { return Some(on(1, was.map_or(EASE, |w| (w.ease - 0.2).max(LEAST)))); }
    // Wrong before this list was kept: today counts as its day.
    let was = was.or_else(|| missed.then_some(Again { due: today, days: 1, ease: EASE }))?;
    if today < was.due { return Some(was); }
    Some(on(if was.days < 3 { 3 } else { ((f64::from(was.days) * was.ease).round() as u32).min(LONGEST) }, was.ease))
}

fn parse(text: &str) -> State {
    let (mut s, mut sec) = (State::default(), "");
    for line in text.lines() {
        if let Some(h) = line.strip_prefix("## ") { sec = h.trim(); continue; }
        let Some(it) = item(line) else { continue };
        match sec {
            "Tests" => s.tests.extend(test_of(it)),
            "Answers" => s.answers.extend(answer_of(it)),
            "Again" => s.again.extend(again_of(it)),
            _ => {}
        }
    }
    s
}

fn fine(id: &str) -> bool { !id.is_empty() && id.len() < 60 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') }

fn save_in(text: &str, answers: &[Answer], test: Option<&Test>, at: &str) -> R<String> {
    if let Some(a) = answers.iter().find(|a| !fine(&a.id)) { return Err(format!("Bad question: {}", a.id)); }
    let mut t = if text.trim().is_empty() { START.to_string() } else { text.to_string() };
    if let Some(d) = test {
        if !matches!(d.kind.as_str(), "mock" | "hazard") || d.points > d.of { return Err("Bad test".into()); }
        let time = d.seconds.map(|s| format!(" · {s} s")).unwrap_or_default();
        t = put(&t, "Tests", &format!("{at} · {} · {} of {}{time}", d.kind, d.points, d.of), None);
    }
    let State { answers: mut now, mut again, .. } = parse(&t);
    let today = at.get(..10).and_then(|d| d.parse().ok()).ok_or("No day")?;
    for a in answers {
        let marks = now.entry(a.id.clone()).or_default();
        let was = again.get(&a.id).copied();
        if let Some(next) = rests(was, marks.contains('-'), a.right, today).filter(|n| Some(*n) != was) {
            t = put(&t, "Again", &format!("{}: {} · {} {} · {:.1}", a.id, next.due, next.days, if next.days == 1 { "day" } else { "days" }, next.ease), Some(&format!("{}:", a.id)));
            again.insert(a.id.clone(), next);
        }
        marks.push(if a.right { '+' } else { '-' });
        let cut = marks.len().saturating_sub(KEPT);
        marks.drain(..cut);
        t = put(&t, "Answers", &format!("{}: {marks}", a.id), Some(&format!("{}:", a.id)));
    }
    Ok(t)
}

fn path() -> PathBuf { root().join("theory.md") }

#[tauri::command(async)]
pub fn theory_state() -> R<State> { Ok(parse(&read(&path())?)) }

/// Adds these answers, and a test that was finished. Gives what the file holds then.
#[tauri::command(async)]
pub fn theory_save(answers: Vec<Answer>, test: Option<Test>) -> R<State> {
    let _saving = crate::notes::saving();
    let old = read(&path())?;
    let new = save_in(&old, &answers, test.as_ref(), &chrono::Local::now().format("%Y-%m-%d %H:%M").to_string())?;
    if new != old { write_atomic(&path(), &new)?; }
    Ok(parse(&new))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a(id: &str, right: bool) -> Answer { Answer { id: id.into(), right } }

    #[test]
    fn the_course_comes_with_the_app() {
        let c = course();
        assert!(c.lessons.len() > 50 && c.lessons.iter().all(|l| l.key.starts_with("driving#") && !l.title.is_empty() && !l.id.is_empty()), "{}", c.lessons.len());
        assert_eq!(c.lessons[0].key, "driving#start1");
        let l = lesson("driving#margins1").unwrap().unwrap();
        assert!(l.body.len() > 3 && !l.tasks.is_empty() && !l.sources.is_empty());
        assert!(lesson("driving#nope").unwrap().is_err());
        assert!(lesson("client-1-01#0").is_none() && lesson("drivings#margins1").is_none());
    }

    #[test]
    fn answers_and_tests_are_added_to_what_stands_there() {
        let mock = Test { kind: "mock".into(), points: 44, of: 50, seconds: Some(2460) };
        let t = save_in("", &[a("margins1-01", true), a("margins1-01", false), a("margins1-010", true)], Some(&mock), "2026-12-27 14:30").unwrap();
        assert!(t.ends_with("## Tests\n- 2026-12-27 14:30 · mock · 44 of 50 · 2460 s\n\n## Answers\n- margins1-01: +-\n- margins1-010: +\n\n## Again\n- margins1-01: 2026-12-28 · 1 day · 2.5\n"), "{t}");
        let s = parse(&t);
        assert_eq!((s.tests.len(), &s.tests[0].test, s.answers["margins1-01"].as_str()), (1, &mock, "+-"));
        let t = t.replace("## Answers", "My own line\n\n## Answers").replace('\n', "\r\n");
        let hazard = Test { kind: "hazard".into(), points: 40, of: 65, seconds: None };
        let t = save_in(&crate::notes::plain(&t), &[a("margins1-01", true), a("margins1-01", true), a("margins1-01", true), a("margins1-01", true)], Some(&hazard), "2026-12-28 09:00").unwrap();
        let s = parse(&t);
        assert_eq!((s.answers["margins1-01"].as_str(), s.answers.len(), s.tests.len(), s.tests[1].test.seconds), ("-++++", 2, 2, None));
        assert!(t.contains("\nMy own line\n"));
    }

    #[test]
    fn a_wrong_answer_comes_back_later_and_later() {
        let mut t = "## Answers\n- old-1: -+\n- old-2: -\n".to_string();
        let mut on = |at: &str, id: &str, right| { t = save_in(&t, &[a(id, right)], None, at).unwrap(); parse(&t).again.get(id).map(|g| (g.due.to_string(), g.days, (g.ease * 10.0).round())) };
        let is = |d: &str, days, ease| Some((d.to_string(), days, ease));
        assert_eq!(on("2026-12-01 10:00", "a", true), None, "never wrong: it needs no day");
        assert_eq!(on("2026-12-01 10:00", "a", false), is("2026-12-02", 1, 25.0));
        assert_eq!(on("2026-12-01 10:01", "a", true), is("2026-12-02", 1, 25.0), "a second try at once is no proof");
        assert_eq!(on("2026-12-02 10:00", "a", true), is("2026-12-05", 3, 25.0));
        assert_eq!(on("2026-12-07 10:00", "a", true), is("2026-12-15", 8, 25.0), "late counts from the day it was asked");
        assert_eq!(on("2026-12-15 10:00", "a", false), is("2026-12-16", 1, 23.0));
        for _ in 0..9 { on("2026-12-15 10:00", "a", false); }
        assert_eq!(on("2026-12-15 10:00", "a", false), is("2026-12-16", 1, 13.0));
        assert_eq!(on("2026-12-15 10:00", "old-2", true), is("2026-12-18", 3, 25.0), "wrong before this list was kept");
        assert_eq!(t.matches("- a: ").count(), 2, "one line in Answers, one in Again: {t}");
        assert!(parse("## Again\n- a: soon\n- b: 2026-12-02 · 1 day · 9\n- c: 2026-12-02 · 1 day · 2.1\n").again.keys().eq(["c"]));
    }

    #[test]
    fn what_makes_no_sense_is_refused_or_passed_over() {
        for id in ["", "a: b", "a\nb", "a · b"] { assert!(save_in("", &[a(id, true)], None, "x").is_err(), "{id}"); }
        for (kind, points) in [("other", 1), ("mock", 51)] { assert!(save_in("", &[], Some(&Test { kind: kind.into(), points, of: 50, seconds: None }), "x").is_err()); }
        let s = parse("## Tests\n- typed by hand\n- 2026 · mock · a of b\n## Answers\n- margins1-01\n- margins1-02: yes\n- margins1-03: + -\n");
        assert_eq!((s.tests.len(), s.answers.len(), s.answers["margins1-03"].as_str()), (0, 1, "+-"));
    }
}

/// For fuzz.rs: what this module does with the text of a file.
#[cfg(test)]
pub(super) fn shake(g: &mut crate::fuzz::Gen, t: &str) {
    let (w, d) = (g.word(), g.day());
    let s = g.run("theory parse", || parse(t)).unwrap_or_default();
    let today = NaiveDate::from_ymd_opt(2026, 12, 20).unwrap();
    g.run("rests", || for a in s.again.values() { rests(Some(*a), true, true, today); });
    let id = s.answers.keys().next().cloned().unwrap_or("q-1".into());
    g.edit("theory save", t, 2, || save_in(t, &[Answer { id: id.clone(), right: false }], Some(&Test { kind: "mock".into(), points: 1, of: 2, seconds: Some(u32::MAX) }), "2026-12-20 10:00"));
    g.run("theory save odd", || drop(save_in(t, &[Answer { id: w.clone(), right: true }], None, &d)));
}
