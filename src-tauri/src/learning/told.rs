//! What Jarvis is told of the courses: the lesson that is open, as plain words, and one tool to look in the others (`courses`).
//! He only reads. A lesson goes out with a question that was asked on its page, or when he asks for it by its key.

use super::{build_dir, course_id, files, head, learning_index, learning_lesson, lessons_of, uni_dir, Course, Index, Lesson};
use serde_json::{json, Value};
use std::path::Path;

type R<T> = Result<T, String>;

pub(crate) const TOOL: &str = "courses";
/// Letters of a lesson that go out.
const LONG: usize = 60_000;
/// Lines that one search gives.
const HITS: usize = 60;

pub(crate) fn tool() -> Value {
    let text = |about: &str| json!({ "type": "string", "description": about });
    json!({ "name": TOOL, "description": "The courses on their page Learning, also the driving theory course. It is only read. Without anything: the courses, with how far they are. course: its lessons, with their keys and which are read. course and words: the lines of its lessons that have all of these words. lesson: one lesson, whole.",
        "input_schema": { "type": "object", "properties": { "course": text("The id of a course, such as driving."), "words": text("Plain words, in any order."), "lesson": text("The key of a lesson, such as driving#margins1.") } } })
}

/// One lesson as lines, the way it stands on the page. The answers to its questions are marked, so that he can hold them back.
pub(crate) fn plain(l: &Lesson) -> String {
    let mut out = format!("# {}\n", if l.head.en.is_empty() { &l.head.title } else { &l.head.en });
    if let Some(o) = &l.own {
        out += &format!("{}\n", o.words.text);
        for a in &o.words.asks { out += &format!("Question: {}\nIts answer: {}\n", a.q, a.answer); }
    }
    blocks(&l.body, &mut out);
    for t in &l.tasks {
        out += &format!("Question: {}\n", t["q"].as_str().unwrap_or(""));
        if let Some(c) = t["code"].as_str() { out += &format!("{c}\n"); }
        out += "Its answer: ";
        blocks(t["answer"].as_array().map_or(&[][..], |a| a), &mut out);
    }
    for p in &l.problems { out += &format!("Exercise in {}: {}\n{}\n", p["lang"].as_str().unwrap_or("code"), p["title"].as_str().unwrap_or(""), p["q"].as_str().unwrap_or("")); }
    if out.chars().count() > LONG { out = out.chars().take(LONG).collect::<String>() + "\n[The lesson goes on.]"; }
    out
}

fn blocks(all: &[Value], out: &mut String) {
    let list = |v: &Value| v.as_array().into_iter().flatten().filter_map(Value::as_str).map(String::from).collect::<Vec<_>>();
    for b in all {
        let s = |k: &str| b[k].as_str();
        if let Some(h) = s("h") { *out += &format!("## {h}\n"); }
        for k in ["p", "note", "code"] { if let Some(t) = s(k) { *out += &format!("{t}\n"); } }
        for k in ["ul", "ol"] { for t in list(&b[k]) { *out += &format!("- {t}\n"); } }
        if b["table"].is_object() {
            for row in std::iter::once(&b["table"]["head"]).chain(b["table"]["rows"].as_array().into_iter().flatten()) { *out += &format!("{}\n", list(row).join(" | ")); }
        }
        for p in b["pics"].as_array().into_iter().flatten() { *out += &format!("[Picture: {}. {}]\n", p["alt"].as_str().unwrap_or(""), p["cap"].as_str().unwrap_or("")); }
    }
}

/// Each lesson of a course. A file with many lessons is read once.
fn whole(c: &Course, dirs: [&Path; 2]) -> Vec<Lesson> {
    if c.own || c.id == "driving" { return c.lessons.iter().filter_map(|h| learning_lesson(h.key.clone()).ok()).collect(); }
    dirs.into_iter().flat_map(|d| files(d).into_iter().filter(|f| course_id(f) == c.id).flat_map(|f| {
        lessons_of(d, &f).unwrap_or_default().into_iter().enumerate().map(|(i, l)| Lesson { head: head(&f, i, &l), body: l.body, tasks: l.tasks, problems: l.problems, sources: vec![], own: None }).collect::<Vec<_>>()
    }).collect::<Vec<_>>()).collect()
}

/// The lesson that is open on the page, and where it stands.
pub(crate) fn open(key: &str) -> R<String> {
    let l = learning_lesson(key.into())?;
    let ix = learning_index()?;
    let c = ix.courses.iter().find(|c| c.lessons.iter().any(|h| h.key == key));
    let at = c.map_or(String::new(), |c| format!("Course {} (id {}), lesson {} of {}. ", c.name, c.id, c.lessons.iter().position(|h| h.key == key).unwrap_or(0) + 1, c.lessons.len()));
    Ok(format!("{at}Key {key}.\n{}", plain(&l)))
}

pub(crate) fn told(args: &Value) -> R<String> { answer(&learning_index()?, [&build_dir(), &uni_dir()], args) }

fn answer(ix: &Index, dirs: [&Path; 2], args: &Value) -> R<String> {
    let s = |k: &str| args[k].as_str().unwrap_or("").trim();
    if !s("lesson").is_empty() { return learning_lesson(s("lesson").into()).map(|l| plain(&l)); }
    let read = |c: &Course| c.lessons.iter().filter(|h| ix.progress.read.contains(&h.key)).count();
    if s("course").is_empty() {
        if !s("words").is_empty() { return Err("Say in which course.".into()); }
        return Ok(ix.courses.iter().map(|c| format!("{} (id {}): {} of {} lessons read{}\n", c.name, c.id, read(c), c.lessons.len(), ix.progress.last.get(&c.id).map_or(String::new(), |k| format!(", last open {k}")))).collect());
    }
    let want = s("course").to_lowercase();
    let c = ix.courses.iter().find(|c| c.id.to_lowercase() == want || c.name.to_lowercase() == want).ok_or("There is no such course. Ask without anything for the list.")?;
    if s("words").is_empty() { return Ok(c.lessons.iter().map(|h| format!("{}: {}{}\n", h.key, if h.en.is_empty() { &h.title } else { &h.en }, if ix.progress.read.contains(&h.key) { " (read)" } else { "" })).collect()); }
    let words: Vec<String> = crate::ask::folded(s("words")).split_whitespace().map(String::from).collect();
    let hits: Vec<String> = whole(c, dirs).iter().flat_map(|l| {
        plain(l).lines().filter(|t| { let t = crate::ask::folded(t); words.iter().all(|w| t.contains(w)) }).map(|t| format!("{}: {}\n", l.head.key, t.chars().take(400).collect::<String>())).collect::<Vec<_>>()
    }).take(HITS).collect();
    Ok(if hits.is_empty() { "No line of this course has all of these words. Try fewer.".into() } else { hits.concat() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn he_reads_a_lesson_and_finds_words_in_the_others() {
        let at = |p: &str| Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/sample/04_Learning").join(p);
        let (mm, uni) = (at("Courses/Study/_build"), at("Uni Learning/_build"));
        let mut ix = super::super::index_in(&mm, &uni, "## Read\n- cpp-1-01#0\n## Last\n- cpp: cpp-1-01#0\n");
        ix.courses.push(super::super::theory::course());
        let said = |a: Value| answer(&ix, [&mm, &uni], &a).unwrap_or_else(|e| e);
        assert!(said(json!({})).contains("C++ (id cpp): 1 of ") && said(json!({})).contains("last open cpp-1-01#0"));
        assert!(said(json!({ "course": "C++" })).starts_with("cpp-1-01#0: Vectors and loops (read)\n"));
        assert!(said(json!({ "course": "cpp", "words": "LIST grows" })).starts_with("cpp-1-01#0: A `std::vector` is a list that grows."));
        assert!(said(json!({ "course": "cpp", "words": "nothing like it" })).starts_with("No line") && said(json!({ "course": "x" })).starts_with("There is no such") && said(json!({ "words": "a" })).starts_with("Say in which"));
        let l = said(json!({ "lesson": "driving#start1" }));
        assert!(l.starts_with("# How the theory test works\nThe theory test has two parts.") && l.contains("Pass mark | **43** | **44**\n"), "{l}");
        assert!(said(json!({ "course": "driving", "words": "pass mark" })).contains("driving#start1: Pass mark"));
        assert!(open("driving#start1").unwrap().starts_with("Course Driving theory (id driving), lesson 1 of 62. Key driving#start1.\n# How"));
        assert!(open("../x#1").is_err());
    }

    #[test]
    fn the_answers_of_a_lesson_are_marked() {
        let l = Lesson { head: head("a", 0, &super::super::Raw::default()), body: vec![], problems: vec![], sources: vec![], own: None, tasks: vec![json!({ "q": "Why?", "answer": [{ "p": "So." }] })] };
        assert!(plain(&l).ends_with("Question: Why?\nIts answer: So.\n"));
    }
}
