//! Courses a person writes in the app: `learning\<Course>.md` in the Life OS folder, one file each, hand-editable.
//!   # Algebra
//!
//!   Section: School
//!   Id: my_algebra
//!
//!   ## Lines and slopes
//!   Id: t8x2k1
//!   Video: https://…          optional
//!
//!   the text, in Markdown
//!
//!   ### Question
//!   What is the slope of a flat line?
//!
//!   ### Answer
//!   Zero.
//! Only three lines have a meaning inside a lesson: `## `, `### Question` and `### Answer`. One that a person typed gets a space in
//! front in the file and loses it on the way back, also inside a code block. Every other line is text, so nothing is ever dropped.
//! The key of a lesson is `my_algebra#t8x2k1`: by the two ids, so its progress stays when it moves or gets another name.

use super::{Course, Head, Lesson};
use crate::notes::{check_since, hidden, mtime, read, root, write_atomic};
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, fs, path::{Path, PathBuf}};

type R<T> = Result<T, String>;
const GONE: &str = "That lesson is gone. Reload the page.";

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
pub struct Ask { pub q: String, pub answer: String }

/// A lesson as it is typed.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
pub struct Words { pub title: String, pub video: String, pub text: String, pub asks: Vec<Ask> }

/// The same with the time of its file, which the next save sends back.
#[derive(Serialize, Debug, PartialEq)]
pub struct Own { #[serde(flatten)] pub words: Words, pub mtime: u64 }

#[derive(Serialize, Debug, PartialEq)]
pub struct Saved { pub key: String, pub mtime: u64 }

/// Lines `start..end` of the file.
#[derive(Debug, Clone, PartialEq)]
struct Part { start: usize, end: usize, id: String, words: Words }
#[derive(Debug, Clone, PartialEq)]
struct File { id: String, name: String, section: String, parts: Vec<Part>, at: u64 }

fn lines(t: &str) -> Vec<String> { t.lines().map(String::from).collect() }
fn blank(l: &str) -> bool { l.trim().is_empty() }
fn one_line(s: &str) -> String { s.split_whitespace().collect::<Vec<_>>().join(" ") }
/// As a file holds it: plain line ends, no empty lines around it. A first line that is set in stays so.
fn tidy(s: &str) -> String {
    let s = s.replace("\r\n", "\n").replace('\r', "\n");
    let v: Vec<&str> = s.split('\n').skip_while(|l| blank(l)).collect();
    v.join("\n").trim_end().into()
}

// ---- The marks of the file ----

fn heading(l: &str) -> Option<&str> { if l.trim_end() == "##" { Some("") } else { l.strip_prefix("## ").map(str::trim) } }
fn is_ask(l: &str) -> bool { l.trim_end().eq_ignore_ascii_case("### Question") }
fn is_answer(l: &str) -> bool { l.trim_end().eq_ignore_ascii_case("### Answer") }
/// Such a line would mean something, with or without spaces in front.
fn marks(l: &str) -> bool { let t = l.trim_start_matches(' '); heading(t).is_some() || is_ask(t) || is_answer(t) }
fn esc(t: &str) -> Vec<String> { tidy(t).split('\n').map(|l| if marks(l) { format!(" {l}") } else { l.into() }).collect() }
fn unesc(v: &[String]) -> String { tidy(&v.iter().map(|l| if l.starts_with(' ') && marks(l) { &l[1..] } else { l }).collect::<Vec<_>>().join("\n")) }

fn field<'a>(l: &'a str, key: &str) -> Option<&'a str> { l.split_once(':').filter(|(k, _)| k.trim().eq_ignore_ascii_case(key)).map(|x| x.1.trim()) }
fn fine(id: &str) -> bool { !id.is_empty() && id.chars().all(|c| c.is_alphanumeric() || c == '_') }
fn slug(name: &str) -> String {
    let s: String = name.to_lowercase().chars().map(|c| if c.is_alphanumeric() { c } else { ' ' }).collect();
    let s: String = s.split_whitespace().collect::<Vec<_>>().join("_").chars().take(40).collect();
    if s.is_empty() { "course".into() } else { s }
}
fn base36(mut n: u64) -> String {
    let mut s = vec![];
    loop { s.push(char::from_digit((n % 36) as u32, 36).unwrap_or('0')); n /= 36; if n == 0 { break; } }
    s.into_iter().rev().collect()
}
/// The id of a lesson written by hand, from its title, until the app writes it down with the next change.
fn from_title(t: &str) -> String { format!("n{}", base36(t.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)) % 36u64.pow(6))) }
fn free(id: String, used: &mut HashSet<String>) -> String {
    let id = if used.contains(&id) { (2..).map(|n| format!("{id}_{n}")).find(|x| !used.contains(x)).unwrap_or_default() } else { id };
    used.insert(id.clone());
    id
}

fn parse(text: &str, stem: &str) -> File {
    let v = lines(text);
    let starts: Vec<usize> = (0..v.len()).filter(|&i| heading(&v[i]).is_some()).collect();
    let top = &v[..starts.first().copied().unwrap_or(v.len())];
    let of = |key: &str| top.iter().find_map(|l| field(l, key)).unwrap_or("");
    let id = Some(of("Id")).filter(|i| fine(i) && i.starts_with("my_")).map_or_else(|| format!("my_{}", slug(stem)), String::from);
    let name = top.iter().find_map(|l| l.strip_prefix("# ")).map(str::trim).filter(|n| !n.is_empty()).unwrap_or(stem);
    let mut used = HashSet::new();
    let parts = starts.iter().enumerate().map(|(n, &start)| {
        let end = starts.get(n + 1).copied().unwrap_or(v.len());
        let title = heading(&v[start]).unwrap_or("").to_string();
        let (mut at, mut id, mut video) = (start + 1, None, None);
        while at < end {
            if id.is_none() && let Some(x) = field(&v[at], "Id") { id = Some(x.to_string()); }
            else if video.is_none() && let Some(x) = field(&v[at], "Video") { video = Some(x.to_string()); }
            else { break; }
            at += 1;
        }
        let q = (at..end).find(|&i| is_ask(&v[i])).unwrap_or(end);
        let mut asks = vec![];
        let mut i = q;
        while i < end {
            let next = (i + 1..end).find(|&k| is_ask(&v[k])).unwrap_or(end);
            let a = (i + 1..next).find(|&k| is_answer(&v[k])).unwrap_or(next);
            asks.push(Ask { q: unesc(&v[i + 1..a]), answer: unesc(&v[(a + 1).min(next)..next]) });
            i = next;
        }
        let id = free(id.filter(|i| fine(i)).unwrap_or_else(|| from_title(&title)), &mut used);
        Part { start, end, id, words: Words { title, video: video.unwrap_or_default(), text: unesc(&v[at..q]), asks } }
    }).collect();
    File { id, name: name.into(), section: of("Section").into(), parts, at: 0 }
}

fn clean(w: &Words) -> Words {
    let asks = w.asks.iter().map(|a| Ask { q: tidy(&a.q), answer: tidy(&a.answer) }).filter(|a| !a.q.is_empty() || !a.answer.is_empty()).collect();
    Words { title: one_line(&w.title), video: one_line(&w.video), text: tidy(&w.text), asks }
}

/// One lesson as lines, with an empty one at the end.
fn render(id: &str, w: &Words) -> Vec<String> {
    let mut v = vec![format!("## {}", w.title).trim_end().to_string(), format!("Id: {id}")];
    if !w.video.is_empty() { v.push(format!("Video: {}", w.video)); }
    v.push(String::new());
    let mut put = |head: Option<&str>, t: &str| {
        v.extend(head.map(String::from));
        if !t.is_empty() { v.extend(esc(t)); }
        if head.is_some() || !t.is_empty() { v.push(String::new()); }
    };
    put(None, &w.text);
    for a in &w.asks { put(Some("### Question"), &a.q); put(Some("### Answer"), &a.answer); }
    v
}

fn join(mut v: Vec<String>) -> String {
    while v.last().is_some_and(|l| blank(l)) { v.pop(); }
    v.join("\n") + "\n"
}

/// Puts `key: value` into the lines `from..to`, or takes that line out when there is no value.
fn set_field(v: &mut Vec<String>, from: usize, to: usize, key: &str, value: &str) {
    let new = (!value.is_empty()).then(|| format!("{key}: {value}"));
    match (from..to).find(|&i| field(&v[i], key).is_some()) { Some(i) => { v.splice(i..=i, new); } None => { v.splice(from..from, new); } }
}

/// The lines of the file with every id written down, so the next change cannot give one to another lesson.
fn settled(text: &str, f: &File) -> Vec<String> {
    let mut v = lines(text);
    for p in f.parts.iter().rev() {
        let to = (p.start + 1..p.end).find(|&i| field(&v[i], "Id").is_none() && field(&v[i], "Video").is_none()).unwrap_or(p.end);
        if (p.start + 1..to).find_map(|i| field(&v[i], "Id")) != Some(&p.id) { set_field(&mut v, p.start + 1, to, "Id", &p.id); }
    }
    let end = f.parts.first().map_or(v.len(), |p| p.start);
    if v[..end].iter().find_map(|l| field(l, "Id")) != Some(&f.id) { set_top(&mut v, "Id", &f.id); }
    v
}

/// A field of the course itself, under its name.
fn set_top(v: &mut Vec<String>, key: &str, value: &str) {
    let end = v.iter().position(|l| heading(l).is_some()).unwrap_or(v.len());
    let after = v[..end].iter().position(|l| l.starts_with("# ")).map_or(0, |i| i + 1);
    if let Some(i) = v[..end].iter().position(|l| field(l, key).is_some()) { return set_field(v, i, i + 1, key, value); }
    if value.is_empty() { return; }
    if let Some(i) = v[..end].iter().position(|l| field(l, "Section").is_some() || field(l, "Id").is_some()) { return v.insert(if key == "Id" { i + 1 } else { i }, format!("{key}: {value}")); }
    let at = if after > 0 { v.insert(after, String::new()); after + 1 } else { 0 };
    v.insert(at, format!("{key}: {value}"));
    if v.get(at + 1).is_some_and(|l| !blank(l)) { v.insert(at + 1, String::new()); }
}

// ---- Changes: text in, text out ----

fn save_in(text: &str, stem: &str, id: &str, w: &Words) -> String {
    let (f, w) = (parse(text, stem), clean(w));
    if f.parts.iter().any(|p| p.id == id && p.words == w) { return text.into(); }
    let mut v = settled(text, &f);
    let new = render(id, &w);
    match parse(&join(v.clone()), stem).parts.into_iter().find(|p| p.id == id) {
        Some(p) => { v.splice(p.start..p.end.min(v.len()), new); }
        None => { v = lines(&join(v)); v.push(String::new()); v.extend(new); }
    }
    join(v)
}

/// The lesson `by` places further down, or up when it is less than 0. At an end it stays.
fn move_in(text: &str, stem: &str, id: &str, by: i32) -> R<String> {
    let v = settled(text, &parse(text, stem));
    let f = parse(&v.join("\n"), stem);
    let at = f.parts.iter().position(|p| p.id == id).ok_or(GONE)?;
    let to = (at as i64 + i64::from(by)).clamp(0, f.parts.len() as i64 - 1) as usize;
    if to == at { return Ok(text.into()); }
    let mut parts: Vec<Vec<String>> = f.parts.iter().map(|p| {
        let mut l = v[p.start..p.end].to_vec();
        while l.last().is_some_and(|l| blank(l)) { l.pop(); }
        l.push(String::new());
        l
    }).collect();
    let one = parts.remove(at);
    parts.insert(to, one);
    Ok(join(v[..f.parts[0].start].iter().cloned().chain(parts.into_iter().flatten()).collect()))
}

fn remove_in(text: &str, stem: &str, id: &str) -> R<String> {
    let p = parse(text, stem).parts.into_iter().find(|p| p.id == id).ok_or(GONE)?;
    let mut v = lines(text);
    v.drain(p.start..p.end);
    Ok(join(v))
}

fn set_in(text: &str, stem: &str, name: Option<&str>, section: Option<&str>) -> R<String> {
    let mut v = settled(text, &parse(text, stem));
    if let Some(n) = name.map(one_line) {
        if n.is_empty() { return Err("Give the course a name.".into()); }
        let end = v.iter().position(|l| heading(l).is_some()).unwrap_or(v.len());
        match v[..end].iter().position(|l| l.starts_with("# ")) { Some(i) => v[i] = format!("# {n}"), None => { v.splice(0..0, [format!("# {n}"), String::new()]); } }
    }
    if let Some(s) = section { set_top(&mut v, "Section", &one_line(s)); }
    Ok(join(v))
}

/// Undo of a deleted lesson: it goes back between two lessons, also when the text around it changed meanwhile. None for anything else.
pub(crate) fn back(file: &Path, text: &str, taken: &crate::recycle::Taken) -> Option<String> {
    if file.parent()? != dir() || taken.whole.is_some() { return None; }
    let [b] = taken.blocks.as_slice() else { return None };
    back_in(text, b.at, &b.lines)
}
fn back_in(text: &str, at: usize, lost: &[String]) -> Option<String> {
    let mut new: Vec<String> = lost.iter().skip_while(|l| blank(l)).cloned().collect();
    heading(new.first()?)?;
    while new.last().is_some_and(|l| blank(l)) { new.pop(); }
    new.push(String::new());
    let mut v = lines(text);
    let to = (0..v.len()).filter(|&i| heading(&v[i]).is_some()).chain([v.len()]).min_by_key(|i| i.abs_diff(at))?;
    if to > 0 && !blank(&v[to - 1]) { new.insert(0, String::new()); }
    v.splice(to..to, new);
    Some(join(v))
}

/// The key of the lesson that holds this line, for Search. In a line of the course itself: none.
pub(crate) fn key_at(text: &str, stem: &str, line: &str) -> Option<String> {
    let (f, v) = (parse(text, stem), lines(text));
    let p = f.parts.into_iter().find(|p| v[p.start..p.end].iter().any(|l| l == line))?;
    Some(format!("{}#{}", f.id, p.id))
}

// ---- The folder ----

pub(super) fn dir() -> PathBuf { root().join("learning") }

fn stem(p: &Path) -> String { p.file_stem().unwrap_or_default().to_string_lossy().into_owned() }

/// Every course with its file and text, and the files that could not be read.
fn all_in(dir: &Path) -> (Vec<(PathBuf, String, File)>, Vec<String>) {
    let mut paths: Vec<PathBuf> = fs::read_dir(dir).into_iter().flatten().flatten()
        .filter(|e| { let n = e.file_name().to_string_lossy().to_lowercase(); n.ends_with(".md") && !hidden(&n) }).map(|e| e.path()).filter(|p| p.is_file()).collect();
    paths.sort_by_key(|p| stem(p).to_lowercase());
    let (mut out, mut problems) = (vec![], vec![]);
    for p in paths {
        let at = mtime(&p); // first, as in `read_since`: a change in between shows up as a conflict
        match read(&p) {
            Ok(t) => { let f = File { at, ..parse(&t, &stem(&p)) }; out.push((p, t, f)); }
            Err(e) => problems.push(format!("{}.md: {e}", stem(&p))),
        }
    }
    // An id that a file holds goes before one that is only made from a name.
    let mut used = HashSet::new();
    let mut order: Vec<usize> = (0..out.len()).collect();
    order.sort_by_key(|&i| !lines(&out[i].1).iter().any(|l| field(l, "Id") == Some(&out[i].2.id)));
    for i in order { let id = out[i].2.id.clone(); out[i].2.id = free(id, &mut used); }
    (out, problems)
}

fn find(dir: &Path, id: &str) -> R<(PathBuf, String, File)> {
    let (all, problems) = all_in(dir);
    all.into_iter().find(|c| c.2.id == id).ok_or_else(|| problems.into_iter().next().unwrap_or("That course is gone. Reload the page.".into()))
}

fn head(course: &str, n: usize, p: &Part) -> Head {
    Head { key: format!("{course}#{}", p.id), id: (n + 1).to_string(), title: p.words.title.clone(), en: p.words.title.clone(), video: p.words.video.clone(), tasks: p.words.asks.len(),
        words: p.words.text.split_whitespace().count() + p.words.asks.iter().map(|a| a.q.split_whitespace().count() + a.answer.split_whitespace().count()).sum::<usize>(), code: 0 }
}

/// The three old sections keep their ids, whoever types them. Any other name is a section of its own.
fn section(s: &str) -> String { let l = s.to_lowercase(); if ["coding", "work", "uni"].contains(&l.as_str()) { l } else { s.into() } }

pub(super) fn courses_in(dir: &Path) -> (Vec<Course>, Vec<String>) {
    let (all, problems) = all_in(dir);
    (all.into_iter().map(|(_, _, f)| Course { lessons: f.parts.iter().enumerate().map(|(n, p)| head(&f.id, n, p)).collect(), section: section(&f.section), id: f.id, name: f.name, own: true }).collect(), problems)
}

/// None: no lesson of the person's own has this key.
pub(super) fn lesson_in(dir: &Path, key: &str) -> Option<R<Lesson>> {
    let (course, id) = key.split_once('#').filter(|(c, _)| c.starts_with("my_"))?;
    Some(find(dir, course).and_then(|(_, _, f)| {
        let n = f.parts.iter().position(|x| x.id == id).ok_or(GONE)?;
        Ok(Lesson { head: head(&f.id, n, &f.parts[n]), body: vec![], tasks: vec![], problems: vec![], sources: vec![], own: Some(Own { words: f.parts[n].words.clone(), mtime: f.at }) })
    }))
}

fn new_in(dir: &Path, name: &str, section: &str) -> R<String> {
    let name = one_line(name);
    if name.is_empty() { return Err("Give the course a name.".into()); }
    let file = Some(crate::plan::file_stem(&name)).map(|s| s.trim_start_matches(['_', '.']).trim().to_string()).filter(|s| !s.is_empty()).unwrap_or("Course".into());
    let path = (1..).map(|n| dir.join(if n == 1 { format!("{file}.md") } else { format!("{file} {n}.md") })).find(|p| !p.exists()).unwrap_or_default();
    let mut used: HashSet<String> = all_in(dir).0.into_iter().map(|c| c.2.id).collect();
    let id = free(format!("my_{}", slug(&name)), &mut used);
    let section = one_line(section);
    let line = if section.is_empty() { String::new() } else { format!("Section: {section}\n") };
    write_atomic(&path, &format!("# {name}\n\n{line}Id: {id}\n"))?;
    Ok(id)
}

/// `key` ends in `#` for a new lesson. One that was deleted meanwhile comes back with the typed words.
fn save_lesson_in(dir: &Path, key: &str, w: &Words, since: Option<u64>, now: u64) -> R<Saved> {
    let (course, id) = key.split_once('#').ok_or(format!("Bad lesson key: {key}"))?;
    let (path, text, f) = find(dir, course)?;
    let there = f.parts.iter().any(|p| p.id == id);
    if there { check_since(&path, since)?; }
    let id = if id.is_empty() { (now..).map(base36).find(|n| f.parts.iter().all(|p| p.id != *n)).unwrap_or_default() } else { id.into() };
    if !fine(&id) { return Err(format!("Bad lesson key: {key}")); }
    put(&path, &text, &f, |t, stem| Ok(save_in(t, stem, &id, w)))?;
    Ok(Saved { key: format!("{course}#{id}"), mtime: mtime(&path) })
}

/// Writes what `change` makes of the text. The id of the course goes in first: one that two files share is told apart only here.
fn put(path: &Path, text: &str, f: &File, change: impl FnOnce(&str, &str) -> R<String>) -> R<()> {
    let mut v = lines(text);
    if parse(text, &stem(path)).id != f.id { set_top(&mut v, "Id", &f.id); }
    let new = change(&if v == lines(text) { text.to_string() } else { join(v) }, &stem(path))?;
    if new == text { Ok(()) } else { write_atomic(path, &new) }
}

// ---- Commands ----

/// Gives the id of the new course.
#[tauri::command(async)]
pub fn learning_course_new(name: String, section: String) -> R<String> { let _saving = crate::notes::saving(); new_in(&dir(), &name, &section) }

/// A new name changes only the `# ` line, the file keeps its own. None leaves a field as it is.
#[tauri::command(async)]
pub fn learning_course_set(id: String, name: Option<String>, section: Option<String>) -> R<()> {
    let _saving = crate::notes::saving();
    let (path, text, f) = find(&dir(), &id)?;
    put(&path, &text, &f, |t, stem| set_in(t, stem, name.as_deref(), section.as_deref()))
}

/// The whole file goes to the bin. Gives the key for Undo.
#[tauri::command(async)]
pub fn learning_course_remove(id: String) -> R<String> {
    let _saving = crate::notes::saving();
    let (path, ..) = find(&dir(), &id)?;
    let now = chrono::Local::now();
    crate::library::trash_move(&crate::library::onedrive(), &dir(), &path, &now.format("%Y-%m-%d").to_string(), &now.format("%H:%M").to_string(), "deleted in Life OS learning")
}

#[tauri::command(async)]
pub fn learning_lesson_save(key: String, words: Words, since: Option<u64>) -> R<Saved> {
    let _saving = crate::notes::saving();
    save_lesson_in(&dir(), &key, &words, since, chrono::Utc::now().timestamp().max(0) as u64)
}

#[tauri::command(async)]
pub fn learning_lesson_move(key: String, by: i32) -> R<()> {
    let _saving = crate::notes::saving();
    let (course, id) = key.split_once('#').ok_or(GONE)?;
    let (path, text, f) = find(&dir(), course)?;
    put(&path, &text, &f, |t, stem| move_in(t, stem, id, by))
}

/// Gives the key for Undo.
#[tauri::command(async)]
pub fn learning_lesson_remove(key: String) -> R<String> {
    let _saving = crate::notes::saving();
    let (course, id) = key.split_once('#').ok_or(GONE)?;
    let (path, text, f) = find(&dir(), course)?;
    // The ids first and on their own: the bin then holds the lesson and nothing else.
    put(&path, &text, &f, |t, stem| { let v = settled(t, &parse(t, stem)); Ok(if v == lines(t) { t.into() } else { join(v) }) })?;
    crate::recycle::cut(&path, "deleted in Life OS learning", || { let t = read(&path)?; write_atomic(&path, &remove_in(&t, &stem(&path), id)?) })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("life-os-own-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }
    fn w(title: &str, text: &str, asks: &[(&str, &str)]) -> Words { Words { title: title.into(), video: String::new(), text: text.into(), asks: asks.iter().map(|(q, a)| Ask { q: (*q).into(), answer: (*a).into() }).collect() } }
    fn ids(t: &str) -> Vec<String> { parse(t, "X").parts.into_iter().map(|p| p.id).collect() }

    #[test]
    fn any_text_comes_back_as_it_was_typed() {
        let hard = [
            "## A heading\n### Question\n### answer  \n##\n # x\n  ## set in\nId: no\nVideo: no\nSection: no",
            "```python\n## not a lesson\n    x = 1  # y\n\n\n### Question\n```",
            "```\nnever closed\n## still text",
            "    set in at the start\n\n- a · b: c\n[x](https://a.b/c_(d))\n🦊 نور ## x\u{2028}y\ttab",
            "Id: abc\nVideo: https://x.y",
            "---\n***\n# One\n<b>x</b>\n\\## y",
        ];
        for a in hard { for b in ["", "last words", a] {
            let words = Words { title: "## Id: x · ### Question".into(), video: "https://a.b/?t=1:2".into(), text: a.into(), asks: vec![Ask { q: b.into(), answer: a.into() }, Ask { q: a.into(), answer: b.into() }] };
            let t = save_in("# C\n\nId: my_c\n", "C", "a1", &words);
            let t = save_in(&t, "C", "b2", &w("Next", "after", &[]));
            let f = parse(&t, "C");
            assert_eq!((f.parts.len(), f.id.as_str(), f.section.as_str()), (2, "my_c", ""), "{t}");
            assert_eq!(f.parts[0].words, clean(&words), "{t}");
            assert_eq!((f.parts[1].words.text.as_str(), f.parts[0].id.as_str()), ("after", "a1"));
            assert_eq!(save_in(&t, "C", "a1", &words), t, "saved twice is one time");
        } }
        assert_eq!(clean(&w(" a\nb ", "\r\n\n  x\r\ny \n", &[("", " \n")])), w("a b", "  x\ny", &[]));
    }

    #[test]
    fn the_file_reads_well() {
        let d = tmp("file");
        assert_eq!(new_in(&d, " Algebra  1 ", "School").unwrap(), "my_algebra_1");
        let one = Words { video: "https://v.x/1".into(), ..w("Lines", "Text", &[("Why?", "So.")]) };
        let s = save_lesson_in(&d, "my_algebra_1#", &one, None, 36 * 36).unwrap();
        assert_eq!(s.key, "my_algebra_1#100");
        assert_eq!(fs::read_to_string(d.join("Algebra 1.md")).unwrap(), "# Algebra 1\n\nSection: School\nId: my_algebra_1\n\n## Lines\nId: 100\nVideo: https://v.x/1\n\nText\n\n### Question\nWhy?\n\n### Answer\nSo.\n");
        assert_eq!(save_lesson_in(&d, "my_algebra_1#", &w("", "same second", &[]), None, 36 * 36).unwrap().key, "my_algebra_1#101");
        assert_eq!(new_in(&d, "Algebra 1", "").unwrap(), "my_algebra_1_2", "a second one of that name is its own course");
        assert!(d.join("Algebra 1 2.md").is_file());
        for n in ["???", "_x", "CON"] { new_in(&d, n, "uni").unwrap(); }
        assert!(new_in(&d, " \n", "").is_err());
        let (c, p) = courses_in(&d);
        assert_eq!((c.len(), p.len()), (5, 0), "{c:?}");
        assert!(c.iter().any(|c| c.name == "???" && c.id == "my_course" && c.section == "uni" && c.own));
        assert_eq!((slug("数学 1"), slug("C++")), ("数学_1".into(), "c".into()));
        let old = s.mtime + 100_000;
        assert!(save_lesson_in(&d, &s.key, &one, Some(old), 0).unwrap_err().starts_with("Changed on disk"));
        assert!(lesson_in(&d, "my_algebra_1#zzz").unwrap().unwrap_err().contains("is gone"));
        assert!(lesson_in(&d, "client-1-01#0").is_none());
        assert_eq!(lesson_in(&d, &s.key).unwrap().unwrap().own.unwrap().words, one);
    }

    const HAND: &str = "## First\nSome text\n\n## Second\n\nMore\n\n## Second\nTwin\n";

    #[test]
    fn a_file_written_by_hand_gets_ids_that_stay() {
        let before = ids(HAND);
        assert_eq!(before.iter().collect::<HashSet<_>>().len(), 3);
        let t = move_in(HAND, "X", &before[2], -2).unwrap();
        assert_eq!(ids(&t), [&before[2], &before[0], &before[1]].map(String::from));
        let t = save_in(&t, "X", &before[0], &w("Renamed", "Some text", &[]));
        let t = remove_in(&t, "X", &before[2]).unwrap();
        assert_eq!(ids(&t), before[..2]);
        assert_eq!(parse(&t, "X").parts[1].words.text, "More");
        assert!(t.starts_with("Id: my_x\n\n## Renamed\nId: "), "{t}");
        assert_eq!(move_in(HAND, "X", &before[0], -1).unwrap(), HAND, "nothing moved, nothing written");
    }

    #[test]
    fn a_course_gets_a_name_and_a_section_and_keeps_the_rest() {
        let t = "# Old\nMy own line.\n\n## A\nId: a\n\nx\n";
        let n = set_in(t, "Old", Some(" New\nname "), Some("Music")).unwrap();
        let f = parse(&n, "Old");
        assert_eq!((f.name.as_str(), f.section.as_str(), f.id.as_str(), f.parts.len()), ("New name", "Music", "my_old", 1), "{n}");
        assert!(n.contains("\nMy own line.\n") && n.ends_with("## A\nId: a\n\nx\n"), "{n}");
        let n = set_in(&n, "Old", None, Some("")).unwrap();
        assert_eq!((parse(&n, "Old").section.as_str(), parse(&n, "Old").name.as_str()), ("", "New name"));
        assert!(set_in(&n, "Old", Some(" "), None).is_err());
        assert_eq!(section("CODING"), "coding");
    }

    #[test]
    fn undo_puts_a_lesson_between_two_others() {
        let mut t = "# C\n\nId: my_c\n".to_string();
        for (id, title) in [("a", "One"), ("b", "Two"), ("c", "Three")] { t = save_in(&t, "C", id, &w(title, "p\n\nq", &[])); }
        for id in ["a", "b", "c"] {
            let after = remove_in(&t, "C", id).unwrap();
            let k = crate::recycle::taken(&t, &after);
            assert_eq!((k.blocks.len(), k.whole.is_none()), (1, true));
            assert_eq!(back_in(&after, k.blocks[0].at, &k.blocks[0].lines).unwrap(), t, "{id}");
            // The first lesson that is left grew meanwhile.
            let left = ids(&after)[0].clone();
            let grown = save_in(&after, "C", &left, &w("Grown", "1\n\n2\n\n3\n\n4\n\n5\n\n6", &[]));
            let f = parse(&back_in(&grown, k.blocks[0].at, &k.blocks[0].lines).unwrap(), "C");
            assert_eq!(f.parts.len(), 3);
            assert!(f.parts.iter().all(|p| p.words.text == "p\n\nq" || p.words.text.ends_with("5\n\n6")), "{f:?}");
        }
    }

    #[test]
    fn two_files_with_one_id_are_two_courses() {
        let d = tmp("twins");
        fs::write(d.join("A.md"), "# A\n\nId: my_x\n\n## L\nId: l\n").unwrap();
        fs::write(d.join("B.md"), "# B\n\nId: my_x\n").unwrap();
        fs::write(d.join("_c.md"), "# private\n").unwrap();
        fs::write(d.join("Bad.md"), [0xff, 0xfe]).unwrap();
        let (c, p) = courses_in(&d);
        assert_eq!(c.iter().map(|c| (c.name.as_str(), c.id.as_str())).collect::<Vec<_>>(), [("A", "my_x"), ("B", "my_x_2")]);
        assert!(p.len() == 1 && p[0].starts_with("Bad.md: "));
        save_lesson_in(&d, "my_x_2#", &w("M", "", &[]), None, 1).unwrap();
        assert!(fs::read_to_string(d.join("B.md")).unwrap().starts_with("# B\n\nId: my_x_2\n\n## M\nId: 1\n"));
    }
}

/// For fuzz.rs: what this module does with the text of a file.
#[cfg(test)]
pub(super) fn shake(g: &mut crate::fuzz::Gen, t: &str) {
    let (w, x) = (g.word(), g.word());
    let Some(f) = g.run("own parse", || parse(t, "a")) else { return };
    let k = g.below(f.parts.len());
    let id = f.parts.get(k).map_or("n1".to_string(), |p| p.id.clone());
    let words = Words { title: w.clone(), video: x.clone(), text: format!("{w}\n## {x}\n### Question"), asks: vec![Ask { q: x.clone(), answer: w.clone() }] };
    let new = g.run("own save", || save_in(t, "a", &id, &words)).unwrap_or_default();
    if parse(&new, "a").parts.iter().find(|p| p.id == id).map(|p| &p.words) != Some(&clean(&words)) { g.bad.push(format!("a saved lesson reads as another one: {words:?}")); }
    g.edit("own move", t, 3, || move_in(t, "a", &id, 1));
    g.run("own remove", || drop(remove_in(t, "a", &id)));
    g.edit("own set", t, 3, || set_in(t, "a", Some(&w), Some(&x)));
    g.run("own back", || drop(back_in(t, usize::MAX, &["## A".into(), x.clone()])));
    g.run("own key_at", || drop(key_at(t, "a", &w)));
}
