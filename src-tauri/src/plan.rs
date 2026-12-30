//! Phase 3 data, plain Markdown in OneDrive\01_Personal\Life OS beside notes.rs's files:
//!   todo.md               `- [ ] text (2026-12-28)`; no date means Someday
//!   habits.md             `- Stretch`, one habit per line
//!   today\YYYY-MM-DD.md   `## Habits` with `- [x] Stretch` per habit done that day, `## Done` with the to-dos ticked on it and
//!                         `## Cooked` with its meals, one `- text` each
//!   focus.md              `- 2026-12-19 14:00 25m What I worked on`
//!   year\YYYY.md          `Word: Calm` and a `## Note` section
//! Every write changes only the lines it is about; hand edits elsewhere stay.

use crate::notes::{check_since, esc, has_box, item, mtime, read, root, todo_line, unesc, write_atomic};
use chrono::NaiveDate;
use serde::Serialize;
use std::{collections::BTreeMap, fs, path::{Path, PathBuf}};

type R<T> = Result<T, String>;

/// A checklist line: a to-do or a project's task. `line` and `raw` let a write find it again.
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Item { pub line: usize, pub raw: String, pub text: String, pub done: bool, pub date: Option<String>, /** What they want anyway, hung behind it: "the text · treat: The Bear (2026-12-28)" */ pub treat: Option<String> }

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Focus { pub date: String, pub time: String, pub minutes: u32, pub what: String }

#[derive(Serialize, Debug, Clone, PartialEq, Default)]
pub struct Year { pub word: String, pub note: String }

/// What stands with a file that cannot be read now.
pub(crate) const UNREAD: &str = "This file cannot be read now";
const TODO_START: &str = "# To-do\n\nOne task per line, as `- [ ] text (2026-12-28)`. No date means Someday.\n\n";
const HABITS_START: &str = "# Habits\n\nOne habit per line. Each day's ticks go in `today\\` under `## Habits`.\n\n";
const FOCUS_START: &str = "# Focus\n\nOne line per finished focus session.\n\n";

fn ymd(s: &str) -> Option<NaiveDate> { NaiveDate::parse_from_str(s, "%Y-%m-%d").ok().filter(crate::notes::real) }

/// `text (2026-12-22)` into text and date.
fn split_date(s: &str) -> (String, Option<String>) {
    if let Some(open) = s.strip_suffix(')').and_then(|t| t.rfind('(').map(|i| (t, i)))
        && let Some(d) = ymd(&open.0[open.1 + 1..])
    {
        return (open.0[..open.1].trim_end().to_string(), Some(d.format("%Y-%m-%d").to_string()));
    }
    (s.to_string(), None)
}

const TREAT: &str = " · treat: ";
/// The words, and the treat behind them.
fn split_treat(s: &str) -> (String, Option<String>) {
    match s.rsplit_once(TREAT) {
        Some((t, w)) if !t.trim().is_empty() && !w.trim().is_empty() => (t.trim_end().into(), Some(w.trim().into())),
        _ => (s.into(), None),
    }
}

/// Hangs a treat behind a task, or takes it away with "". The words, the day and the tick stay.
fn set_treat(text: &str, line: usize, raw: &str, treat: &str) -> R<String> {
    let mut v = lines(text);
    check(&v, line, raw)?;
    let it = parse_items(raw, true).pop().ok_or("Not a checklist item")?;
    let treat = treat.split_whitespace().collect::<Vec<_>>().join(" ").replace(TREAT.trim(), "-");
    if it.treat.as_deref().unwrap_or_default() == treat { return Ok(text.into()); }
    let head = &raw[..raw.find(&it.text).ok_or("Not a checklist item")? + it.text.len()];
    v[line] = [head.to_string(), if treat.is_empty() { String::new() } else { format!("{TREAT}{treat}") }, it.date.map(|d| format!(" ({d})")).unwrap_or_default()].concat();
    Ok(join(&v))
}

/// Checklist items in a file. `plain` also takes `- text` without a box, as todo.md allows.
pub fn parse_items(text: &str, plain: bool) -> Vec<Item> {
    text.lines().enumerate().filter_map(|(line, l)| {
        let it = item(l)?;
        if !plain && !has_box(it) { return None; }
        let t = todo_line(it)?;
        if t.text.is_empty() { return None; }
        let (text, date) = split_date(&t.text);
        let (text, treat) = split_treat(&text);
        Some(Item { line, raw: l.to_string(), text, done: t.done, date, treat })
    }).collect()
}

fn item_line(text: &str, date: Option<&str>, done: bool) -> R<String> {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.is_empty() { return Err("Nothing to save".into()); }
    let date = match date.filter(|d| !d.is_empty()) {
        Some(d) => format!(" ({})", ymd(d).ok_or(format!("Bad date: {d}"))?.format("%Y-%m-%d")),
        None => String::new(),
    };
    Ok(format!("- [{}] {text}{date}", if done { "x" } else { " " }))
}

/// A title as a Windows file name: no reserved characters, no dots or spaces at the ends.
pub fn file_stem(title: &str) -> String {
    let s: String = title.chars().filter(|c| !"<>:\"/\\|?*".contains(*c) && !c.is_control()).collect();
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let s: String = s.trim_matches(|c| c == '.' || c == ' ').chars().take(80).collect();
    let s = s.trim_end_matches(['.', ' ']).to_string();
    let u = s.to_uppercase();
    let numbered = |p: &str| u.strip_prefix(p).is_some_and(|n| n.len() == 1 && n != "0");
    if ["CON", "PRN", "AUX", "NUL"].contains(&u.as_str()) || numbered("COM") || numbered("LPT") { format!("Goal {s}") } else { s }
}

/// `todo.md` or `projects/<stem>.md` into a path that stays inside the data folder.
pub(crate) fn list_path(dir: &Path, file: &str) -> R<PathBuf> {
    if file == "todo.md" { return Ok(dir.join(file)); }
    let (folder, stem) = ["projects", "work"].iter()
        .find_map(|d| file.strip_prefix(*d).and_then(|f| f.strip_prefix('/')).and_then(|f| f.strip_suffix(".md")).map(|s| (*d, s)))
        .ok_or(format!("Unknown file: {file}"))?;
    // A hand-made name may have extra spaces; only reserved characters and dot names are refused.
    if stem.trim_matches('.').trim().is_empty() || stem.chars().any(|c| "<>:\"/\\|?*".contains(c) || c.is_control()) {
        return Err(format!("Unknown file: {file}"));
    }
    Ok(dir.join(folder).join(format!("{stem}.md")))
}

/// The path of a list that is about to change: a file of the old Work page moves to projects\ first.
fn change_path(file: &str) -> R<PathBuf> { list_path(&root(), &crate::projects::settle(&root(), file)?) }

fn lines(text: &str) -> Vec<String> { text.lines().map(String::from).collect() }
fn join(v: &[String]) -> String { let mut s = v.join("\n"); s.push('\n'); s }

/// The line still holds what the window saw; else the file changed under it.
fn check(v: &[String], line: usize, raw: &str) -> R<()> {
    if v.get(line).map(String::as_str) == Some(raw) { Ok(()) } else { Err("The file changed. Reload and try again.".into()) }
}

pub fn set_done(text: &str, line: usize, raw: &str, done: bool) -> R<String> {
    let mut v = lines(text);
    check(&v, line, raw)?;
    let indent = &raw[..raw.len() - raw.trim_start().len()];
    let it = item(raw).ok_or("Not a list item")?;
    let body = todo_line(it).ok_or("Not a checklist item")?.text;
    v[line] = format!("{indent}- [{}] {body}", if done { "x" } else { " " });
    Ok(join(&v))
}

/// New text and date for a to-do or step; its tick and indent stay.
pub fn set_item(text: &str, line: usize, raw: &str, new: &str, date: &str) -> R<String> {
    let mut v = lines(text);
    check(&v, line, raw)?;
    let indent = &raw[..raw.len() - raw.trim_start().len()];
    let done = item(raw).and_then(todo_line).ok_or("Not a checklist item")?.done;
    let plain = !item(raw).is_some_and(has_box);
    let treat = parse_items(raw, true).pop().and_then(|i| i.treat);
    let l = item_line(&treat.map_or(new.to_string(), |w| format!("{new}{TREAT}{w}")), Some(date), done)?;
    // A plain `- text` line in todo.md stays plain unless it is done.
    v[line] = format!("{indent}{}", if plain && !done { l.replacen("- [ ] ", "- ", 1) } else { l });
    Ok(join(&v))
}

pub fn remove_line(text: &str, line: usize, raw: &str) -> R<String> {
    let mut v = lines(text);
    check(&v, line, raw)?;
    v.remove(line);
    Ok(join(&v))
}

/// A new item goes under the last checklist item and the notes set in under that, else at the end.
pub fn add_item(text: &str, new: &str, plain: bool) -> String {
    let mut v = lines(text);
    match parse_items(text, plain).last() {
        Some(last) => {
            let own = v[last.line + 1..].iter().take_while(|l| l.starts_with([' ', '\t']) && !l.trim().is_empty()).count();
            v.insert(last.line + 1 + own, new.to_string());
        }
        None => {
            while v.last().is_some_and(|l| l.trim().is_empty()) { v.pop(); }
            if !v.is_empty() { v.push(String::new()); }
            v.push(new.to_string());
        }
    }
    join(&v)
}

// ---- Habits ----

/// The habit lines with their names: those before any heading and under `## Habits`. A file with none there keeps them under headings of its own.
fn habit_lines(text: &str) -> Vec<(usize, String)> {
    let (mut on, mut list, mut other) = (true, vec![], vec![]);
    for (i, l) in text.lines().enumerate() {
        if l.starts_with("## ") { on = is_habits_heading(l); }
        let Some(it) = item(l) else { continue };
        let name = it.trim_start_matches("[ ] ").trim_start_matches("[x] ").trim();
        if !name.is_empty() { if on { &mut list } else { &mut other }.push((i, name.to_string())); }
    }
    if list.is_empty() { other } else { list }
}

pub fn parse_habits(text: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for (_, name) in habit_lines(text) {
        if !out.iter().any(|o| o.eq_ignore_ascii_case(&name)) { out.push(name); }
    }
    out
}

fn is_habits_heading(l: &str) -> bool { l.strip_prefix("## ").is_some_and(|h| h.trim().eq_ignore_ascii_case("habits")) }

/// Drops the habit lines with this name; hand-written lines and other habits stay. Past ticks live in day files and stay.
pub fn remove_habit(text: &str, name: &str) -> String {
    let gone = habit_lines(text);
    let keep: Vec<String> = text.lines().enumerate()
        .filter(|(i, _)| !gone.iter().any(|(at, n)| at == i && n.eq_ignore_ascii_case(name.trim())))
        .map(|(_, l)| l.to_string()).collect();
    join(&keep)
}

/// A new habit goes under the last one.
fn add_habit(text: &str, name: &str) -> R<String> {
    if parse_habits(text).iter().any(|h| h.eq_ignore_ascii_case(name)) { return Err(format!("{name} is already a habit")); }
    let mut v = lines(text);
    match habit_lines(text).last() { Some((i, _)) => v.insert(i + 1, format!("- {name}")), None => v.push(format!("- {name}")) }
    Ok(join(&v))
}

/// The habit under another name, in its place.
fn rename_habit(text: &str, old: &str, new: &str) -> R<String> {
    let all = habit_lines(text);
    if !all.iter().any(|(_, n)| n.eq_ignore_ascii_case(old)) { return Err(format!("{old} is not in the list any more")); }
    if !old.eq_ignore_ascii_case(new) && all.iter().any(|(_, n)| n.eq_ignore_ascii_case(new)) { return Err(format!("{new} is already a habit")); }
    let mut v = lines(text);
    for (i, _) in all.iter().filter(|(_, n)| n.eq_ignore_ascii_case(old)) { v[*i] = format!("- {new}"); }
    Ok(join(&v))
}

/// The habit in front of another one, or behind the last one when `before` is empty. Words between the habits stay where they are.
fn move_habit(text: &str, name: &str, before: &str) -> R<String> {
    let all = habit_lines(text);
    let at = |n: &str| all.iter().position(|(_, h)| h.eq_ignore_ascii_case(n)).ok_or(format!("{n} is not in the list any more"));
    let from = at(name)?;
    let to = if before.is_empty() { all.len() } else { at(before)? };
    let mut v = lines(text);
    let mut order: Vec<String> = all.iter().map(|(i, _)| v[*i].clone()).collect();
    let l = order.remove(from);
    order.insert(if to > from { to - 1 } else { to }, l);
    for ((i, _), l) in all.iter().zip(order) { v[*i] = l; }
    Ok(join(&v))
}

/// The same in the file of a day, so no tick is lost. A day that has a line of the new name already keeps one, ticked when either was.
fn rename_tick(text: &str, old: &str, new: &str) -> String {
    let mut v = lines(text);
    let Some(start) = v.iter().position(|l| is_habits_heading(l)) else { return text.into() };
    let end = v[start + 1..].iter().position(|l| l.starts_with("## ")).map_or(v.len(), |i| start + 1 + i);
    let at = |name: &str| (start + 1..end).filter_map(|i| item(&v[i]).and_then(todo_line).filter(|t| t.text.eq_ignore_ascii_case(name)).map(|t| (i, t.done))).collect::<Vec<_>>();
    let was = at(old);
    let Some(&(first, _)) = was.first() else { return text.into() };
    let there = if old.eq_ignore_ascii_case(new) { vec![] } else { at(new) };
    let done = was.iter().chain(&there).any(|x| x.1);
    v[first] = format!("- [{}] {new}", if done { "x" } else { " " });
    let mut more: Vec<usize> = was[1..].iter().chain(&there).map(|x| x.0).collect();
    more.sort_unstable();
    for i in more.into_iter().rev() { v.remove(i); }
    join(&v)
}

/// Both together. All is read before the first save. When a save fails, the days that were changed go back.
fn rename_habit_in(dir: &Path, old: &str, new: &str) -> R<()> {
    let list = dir.join("habits.md");
    let mut todo = vec![];
    if let Ok(rd) = fs::read_dir(dir.join("today")) {
        for e in rd {
            let p = e.map_err(|e| e.to_string())?.path();
            if p.file_name().and_then(|n| n.to_str()).and_then(|n| n.strip_suffix(".md")).and_then(ymd).is_none() { continue; }
            let was = read(&p)?;
            let now = rename_tick(&was, old, new);
            if now != was { todo.push((p, was, now)); }
        }
    }
    let was = read(&list)?;
    let now = rename_habit(&was, old, new)?;
    todo.push((list, was, now)); // last: until then the old name still stands in the list
    for (n, (p, _, now)) in todo.iter().enumerate() {
        if let Err(e) = write_atomic(p, now) { for (p, was, _) in &todo[..n] { let _ = write_atomic(p, was); } return Err(e); }
    }
    Ok(())
}

/// Ticked habit names in a day file's `## Habits` section.
pub fn day_habits(text: &str) -> Vec<String> {
    let mut on = false;
    let mut out = vec![];
    for l in text.lines() {
        if l.starts_with("## ") { on = is_habits_heading(l); continue; }
        if on && let Some(t) = item(l).and_then(todo_line) && t.done { out.push(t.text); }
    }
    out
}

/// Ticks or unticks one habit in a day file, keeping every other line.
pub fn set_habit(text: &str, title: &str, name: &str, done: bool) -> String {
    let box_ = if done { "x" } else { " " };
    let mut v = lines(text);
    if text.trim().is_empty() { v = vec![format!("# {title}"), String::new()]; }
    let start = v.iter().position(|l| is_habits_heading(l));
    let Some(start) = start else {
        if !done { return join(&v); }
        while v.last().is_some_and(|l| l.trim().is_empty()) { v.pop(); }
        v.extend([String::new(), "## Habits".into(), String::new(), format!("- [x] {name}")]);
        return join(&v);
    };
    let end = v[start + 1..].iter().position(|l| l.starts_with("## ")).map_or(v.len(), |i| start + 1 + i);
    let hit = (start + 1..end).find_map(|i| item(&v[i]).and_then(todo_line).filter(|t| t.text.eq_ignore_ascii_case(name)).map(|t| (i, t.text)));
    match hit {
        Some((i, own)) => v[i] = format!("- [{box_}] {own}"), // the file's own spelling stays
        None if done => {
            let last = (start + 1..end).rev().find(|&i| item(&v[i]).is_some());
            match last {
                Some(i) => v.insert(i + 1, format!("- [x] {name}")),
                None => v.splice(start + 1..start + 1, [String::new(), format!("- [x] {name}")]).for_each(drop),
            }
        }
        None => {}
    }
    join(&v)
}

// ---- What was ticked and cooked on a day ----

/// A to-do knows only the day it is planned for, and it can be deleted. So the file of the day keeps what was ticked on it, and
/// what was cooked. No box in front: these lines are no to-dos of their own.
const DONE: &str = "Done";
const COOKED: &str = "Cooked";

/// `## Done` and `## Cooked`: what the app wrote down there stands somewhere else already.
pub(crate) fn is_log(l: &str) -> bool { l.strip_prefix("## ").is_some_and(|h| [DONE, COOKED].iter().any(|x| h.trim().eq_ignore_ascii_case(x))) }

/// Where the lines under `## head` stand, without the heading.
fn under(v: &[String], head: &str) -> Option<(usize, usize)> {
    let a = v.iter().position(|l| l.strip_prefix("## ").is_some_and(|h| h.trim().eq_ignore_ascii_case(head)))? + 1;
    Some((a, v[a..].iter().position(|l| l.starts_with("## ")).map_or(v.len(), |i| a + i)))
}

/// None for a day without the heading: one from before the app wrote it down, or one on which nothing was ticked.
fn day_log(text: &str, head: &str) -> Option<Vec<String>> {
    let v = lines(text);
    let (a, b) = under(&v, head)?;
    Some(v[a..b].iter().filter_map(|l| item(l)).filter(|t| !t.is_empty()).map(String::from).collect())
}

/// Puts one line under `## head` or takes it out, and keeps every other line. The same words stand there once.
fn set_log(text: &str, title: &str, head: &str, what: &str, on: bool) -> String {
    let what = what.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut v = lines(text);
    let at = |v: &[String]| under(v, head).and_then(|(a, b)| (a..b).find(|&i| item(&v[i]).is_some_and(|t| t.eq_ignore_ascii_case(&what))));
    match (at(&v), on) {
        (Some(i), false) => { v.remove(i); }
        (None, true) if !what.is_empty() => {
            if text.trim().is_empty() { v = vec![format!("# {title}")]; }
            match under(&v, head) {
                Some((a, b)) => match (a..b).rev().find(|&i| item(&v[i]).is_some()) {
                    Some(i) => v.insert(i + 1, format!("- {what}")),
                    None => { v.splice(a..a, [String::new(), format!("- {what}")]); }
                },
                None => {
                    while v.last().is_some_and(|l| l.trim().is_empty()) { v.pop(); }
                    v.extend([String::new(), format!("## {head}"), String::new(), format!("- {what}")]);
                }
            }
        }
        _ => return text.into(),
    }
    join(&v)
}

/// Writes it into the file of `day`. Untouched when nothing changes.
fn log_on(dir: &Path, day: NaiveDate, head: &str, what: &str, on: bool) -> R<bool> {
    let p = dir.join("today").join(format!("{}.md", day.format("%Y-%m-%d")));
    let old = read(&p)?;
    let new = set_log(&old, &day.format("%A %-d %B %Y").to_string(), head, what, on);
    if new == old { return Ok(false); }
    write_atomic(&p, &new).map(|_| true)
}

/// A tick stands in the file of its day. Taken back, it goes from there, also when it was made some days ago.
fn log_tick(dir: &Path, today: NaiveDate, raw: &str, done: bool) {
    let Some(t) = item(raw).and_then(todo_line) else { return };
    let what = split_treat(&split_date(&t.text).0).0;
    // The tick itself is saved by now: a day file that is locked must not call it failed.
    if done { let _ = log_on(dir, today, DONE, &what, true); return; }
    for back in 0..7 { if log_on(dir, today - chrono::Days::new(back), DONE, &what, false) == Ok(true) { return; } }
}

/// Every ticked habit per date, for `from..=to`. Lists the folder once instead of opening every possible day,
/// and opens only the day files that changed since the last call, so it stays quick as the years add up.
pub fn ticks_in(dir: &Path, from: &str, to: &str) -> R<BTreeMap<String, Vec<String>>> {
    static SEEN: crate::notes::Kept<Vec<String>> = crate::notes::Kept::new();
    let (Some(a), Some(b)) = (ymd(from), ymd(to)) else { return Err("Bad date range".into()) };
    let mut out = BTreeMap::new();
    let Ok(rd) = fs::read_dir(dir.join("today")) else { return Ok(out) };
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        let Some(d) = name.strip_suffix(".md").and_then(ymd) else { continue };
        if d < a || d > b { continue; }
        let Ok(got) = SEEN.of(&e, day_habits) else { continue }; // one day that cannot be read does not hide the others
        if !got.is_empty() { out.insert(d.format("%Y-%m-%d").to_string(), got); }
    }
    Ok(out)
}

// ---- Focus ----

pub fn parse_focus(text: &str) -> Vec<Focus> {
    text.lines().filter_map(item).filter_map(|it| {
        let mut p = it.splitn(4, ' ');
        let (date, time, mins) = (p.next()?, p.next()?, p.next()?);
        ymd(date)?;
        chrono::NaiveTime::parse_from_str(time, "%H:%M").ok()?;
        let minutes = mins.strip_suffix('m')?.parse().ok()?;
        Some(Focus { date: date.into(), time: time.into(), minutes, what: p.next().unwrap_or("").trim().into() })
    }).collect()
}

// ---- Year ----

fn is_note_heading(l: &str) -> bool { l.strip_prefix("## ").is_some_and(|h| h.trim().eq_ignore_ascii_case("note")) }

pub fn parse_year(text: &str) -> Year {
    let mut y = Year::default();
    let mut on = false;
    let mut note = vec![];
    for l in text.lines() {
        if l.starts_with("## ") { on = is_note_heading(l); continue; }
        if on { note.push(l); continue; }
        if let Some((k, v)) = l.split_once(':') && k.trim().eq_ignore_ascii_case("word") && y.word.is_empty() { y.word = v.trim().into(); }
    }
    y.note = unesc(note.join("\n").trim());
    y
}

pub fn render_year(existing: &str, year: i32, y: &Year) -> String {
    let word = y.word.split_whitespace().collect::<Vec<_>>().join(" ");
    let note = esc(y.note.replace("\r\n", "\n").trim());
    let note = note.as_str();
    let mut v = if existing.trim().is_empty() { vec![format!("# {year}"), String::new()] } else { lines(existing) };
    // The Note section is replaced whole; other sections stay.
    if let Some(s) = v.iter().position(|l| is_note_heading(l)) {
        let e = v[s + 1..].iter().position(|l| l.starts_with("## ")).map_or(v.len(), |i| s + 1 + i);
        let mut body = vec![String::new()];
        if !note.is_empty() { body.extend(note.lines().map(String::from)); body.push(String::new()); }
        v.splice(s + 1..e, body);
        // A second one, from two computers or by hand, was read as part of the note: left there it would double with each save.
        while let Some(s) = (s + 1..v.len()).find(|&i| is_note_heading(&v[i])) {
            let e = v[s + 1..].iter().position(|l| l.starts_with("## ")).map_or(v.len(), |i| s + 1 + i);
            v.drain(s..e);
        }
    } else if !note.is_empty() {
        while v.last().is_some_and(|l| l.trim().is_empty()) { v.pop(); }
        v.extend([String::new(), "## Note".into(), String::new()]);
        v.extend(note.lines().map(String::from));
    }
    let end = v.iter().position(|l| l.starts_with("## ")).unwrap_or(v.len());
    match (0..end).find(|&i| v[i].split_once(':').is_some_and(|(k, _)| k.trim().eq_ignore_ascii_case("word"))) {
        Some(i) => v[i] = format!("Word: {word}"),
        None => {
            let at = v[..end].iter().position(|l| l.starts_with("# ")).map_or(0, |i| i + 1); // a heading below is one of the note
            v.splice(at..at, [String::new(), format!("Word: {word}")]);
        }
    }
    let mut out = join(&v);
    while out.ends_with("\n\n") { out.pop(); }
    out
}

// ---- Commands ----

fn edit(p: &Path, start: &str, f: impl FnOnce(&str) -> R<String>) -> R<()> {
    let mut text = read(p)?;
    if text.trim().is_empty() { text = start.into(); }
    write_atomic(p, &f(&text)?)
}

pub(crate) fn start_for(file: &str) -> &'static str { if file == "todo.md" { TODO_START } else { "" } }

#[tauri::command(async)]
pub fn plan_todos() -> R<Vec<Item>> { Ok(parse_items(&read(&root().join("todo.md"))?, true)) }

#[tauri::command(async)]
pub fn plan_item_add(file: String, text: String, date: String) -> R<()> {
    let _saving = crate::notes::saving();
    let p = change_path(&file)?;
    if file != "todo.md" && !p.exists() { return Err("That list is gone. Reload.".into()); }
    let line = item_line(&text, Some(&date), false)?;
    edit(&p, start_for(&file), |t| Ok(add_item(t, &line, file == "todo.md")))
}

#[tauri::command(async)]
pub fn plan_item_set(file: String, line: usize, raw: String, text: String, date: String) -> R<()> {
    let _saving = crate::notes::saving();
    edit(&change_path(&file)?, start_for(&file), |t| set_item(t, line, &raw, &text, &date))
}

#[tauri::command(async)]
pub fn plan_item_treat(file: String, line: usize, raw: String, treat: String) -> R<()> {
    let _saving = crate::notes::saving();
    edit(&change_path(&file)?, start_for(&file), |t| set_treat(t, line, &raw, &treat))
}

#[tauri::command(async)]
pub fn plan_item_done(file: String, line: usize, raw: String, done: bool) -> R<()> {
    let _saving = crate::notes::saving();
    edit(&change_path(&file)?, start_for(&file), |t| set_done(t, line, &raw, done))?;
    log_tick(&root(), chrono::Local::now().date_naive(), &raw, done);
    Ok(())
}

/// What a day was, from its own file. `done` is None when nothing was written down for it, `top` its Top 3 with a tick.
#[derive(Serialize, Debug, PartialEq)]
pub struct Look { pub top: Vec<String>, pub done: Option<Vec<String>>, pub cooked: Vec<String> }

fn look(text: &str) -> Look {
    let top = crate::notes::parse_day(text).top.into_iter().filter(|t| t.done && !t.text.is_empty()).map(|t| t.text).collect();
    Look { top, done: day_log(text, DONE), cooked: day_log(text, COOKED).unwrap_or_default() }
}

#[tauri::command(async)]
pub fn day_look(date: String) -> R<Look> {
    let d = ymd(&date).ok_or(format!("Bad date: {date}"))?; // also keeps the path inside today\
    Ok(look(&read(&root().join("today").join(format!("{}.md", d.format("%Y-%m-%d"))))?))
}

/// A recipe was made today, or it was not after all.
#[tauri::command(async)]
pub fn day_cooked(name: String, on: bool) -> R<()> {
    let _saving = crate::notes::saving();
    log_on(&root(), chrono::Local::now().date_naive(), COOKED, &name, on).map(drop)
}

#[tauri::command(async)]
pub fn plan_item_remove(file: String, line: usize, raw: String) -> R<String> {
    let _saving = crate::notes::saving();
    let p = change_path(&file)?;
    crate::recycle::cut(&p, "deleted in Life OS", || edit(&p, start_for(&file), |t| remove_line(t, line, &raw)))
}

#[tauri::command(async)]
pub fn plan_habits() -> R<Vec<String>> { Ok(parse_habits(&read(&root().join("habits.md"))?)) }

/// One line: a line end in the name would write a second item or a heading into the file.
fn habit_name(name: &str) -> R<String> {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() { Err("Give the habit a name".into()) } else { Ok(name) }
}

#[tauri::command(async)]
pub fn plan_habit_add(name: String) -> R<()> {
    let _saving = crate::notes::saving();
    let name = habit_name(&name)?;
    let p = root().join("habits.md");
    edit(&p, HABITS_START, |t| add_habit(t, &name))
}

#[tauri::command(async)]
pub fn plan_habit_remove(name: String) -> R<String> {
    let _saving = crate::notes::saving();
    let p = root().join("habits.md");
    crate::recycle::cut(&p, "deleted in Life OS habits", || edit(&p, HABITS_START, |t| Ok(remove_habit(t, &name))))
}

/// Another name for a habit. Its ticks of every day go with it.
#[tauri::command(async)]
pub fn plan_habit_rename(old: String, new: String) -> R<()> {
    let _saving = crate::notes::saving();
    rename_habit_in(&root(), &habit_name(&old)?, &habit_name(&new)?)
}

#[tauri::command(async)]
pub fn plan_habit_move(name: String, before: String) -> R<()> {
    let _saving = crate::notes::saving();
    edit(&root().join("habits.md"), HABITS_START, |t| move_habit(t, name.trim(), before.trim()))
}

#[tauri::command(async)]
pub fn plan_habit_ticks(from: String, to: String) -> R<BTreeMap<String, Vec<String>>> { ticks_in(&root(), &from, &to) }

#[tauri::command(async)]
pub fn plan_habit_set(date: String, name: String, done: bool) -> R<()> {
    let _saving = crate::notes::saving();
    let name = habit_name(&name)?;
    let d = ymd(&date).ok_or(format!("Bad date: {date}"))?; // also keeps the path inside today\
    let p = root().join("today").join(format!("{}.md", d.format("%Y-%m-%d")));
    let text = read(&p)?;
    write_atomic(&p, &set_habit(&text, &d.format("%A %-d %B %Y").to_string(), &name, done))
}

#[tauri::command(async)]
pub fn plan_focus() -> R<Vec<Focus>> { Ok(parse_focus(&read(&root().join("focus.md"))?)) }

/// The date and time are written from what was read: chrono takes a line end inside "2026-\n12-19".
fn focus_line(date: &str, time: &str, minutes: u32, what: &str) -> R<String> {
    let d = ymd(date).ok_or(format!("Bad date: {date}"))?.format("%Y-%m-%d");
    let t = chrono::NaiveTime::parse_from_str(time, "%H:%M").map_err(|_| format!("Bad time: {time}"))?.format("%H:%M");
    let what = what.split_whitespace().collect::<Vec<_>>().join(" ");
    Ok(format!("- {d} {t} {minutes}m {what}").trim_end().into())
}

/// Adds a session. Two cannot start in the same minute, so one that is there already came twice: the longer one stays.
fn add_focus(text: &str, line: &str) -> String {
    let mut v: Vec<&str> = text.lines().collect();
    let Some(new) = parse_focus(line).pop() else { return text.into() };
    match v.iter().position(|l| parse_focus(l).first().is_some_and(|f| (&f.date, &f.time) == (&new.date, &new.time))) {
        Some(i) if parse_focus(v[i])[0].minutes >= new.minutes => return text.into(),
        Some(i) => v[i] = line,
        None => v.push(line),
    }
    v.join("\n") + "\n"
}

#[tauri::command(async)]
pub fn plan_focus_log(date: String, time: String, minutes: u32, what: String) -> R<()> {
    let _saving = crate::notes::saving();
    let line = focus_line(&date, &time, minutes, &what)?;
    edit(&root().join("focus.md"), FOCUS_START, |t| Ok(add_focus(t, &line)))
}

/// The line of a session. Two never start in the same minute.
fn focus_at(text: &str, date: &str, time: &str) -> R<usize> {
    lines(text).iter().position(|l| parse_focus(l).first().is_some_and(|f| f.date == date && f.time == time)).ok_or("That session is gone. Look again.".into())
}

/// Other minutes or words for a session. It keeps its day and its start.
#[tauri::command(async)]
pub fn plan_focus_edit(date: String, time: String, minutes: u32, what: String) -> R<()> {
    let _saving = crate::notes::saving();
    if !(1..=1440).contains(&minutes) { return Err("Type the minutes, from 1 to 1440".into()); }
    let line = focus_line(&date, &time, minutes, &what)?;
    edit(&root().join("focus.md"), FOCUS_START, |t| { let i = focus_at(t, &date, &time)?; let mut v = lines(t); v[i] = line; Ok(join(&v)) })
}

/// Takes a session out. Returns the bin key for Undo.
#[tauri::command(async)]
pub fn plan_focus_remove(date: String, time: String) -> R<String> {
    let _saving = crate::notes::saving();
    let p = root().join("focus.md");
    crate::recycle::cut(&p, "deleted in Life OS focus", || edit(&p, FOCUS_START, |t| { let i = focus_at(t, &date, &time)?; let mut v = lines(t); v.remove(i); Ok(join(&v)) }))
}

/// The year and the file's mtime, which the page sends back as `since` when it saves.
#[derive(Serialize, Debug, PartialEq)]
pub struct YearFile { #[serde(flatten)] pub year: Year, pub mtime: u64 }

#[tauri::command(async)]
pub fn plan_year(year: i32) -> R<YearFile> {
    let p = root().join("year").join(format!("{year}.md"));
    let mtime = mtime(&p); // before the read, so a change in between shows up as a conflict
    Ok(YearFile { year: parse_year(&read(&p)?), mtime })
}

pub fn save_year_in(p: &Path, year: i32, y: &Year, since: Option<u64>) -> R<()> {
    check_since(p, since)?;
    write_atomic(p, &render_year(&read(p)?, year, y))
}

#[tauri::command(async)]
pub fn plan_year_save(year: i32, word: String, note: String, since: Option<u64>) -> R<u64> {
    let _saving = crate::notes::saving();
    if !(1900..=2200).contains(&year) { return Err(format!("Bad year: {year}")); }
    let p = root().join("year").join(format!("{year}.md"));
    save_year_in(&p, year, &Year { word, note }, since)?;
    Ok(mtime(&p))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notes::{parse_day, render_day, Day, Goal, Todo};

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("life-os-plan-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn a_habit_with_another_name_keeps_every_tick() {
        let d = tmp("rename");
        let day = |n: &str, t: &str| { fs::create_dir_all(d.join("today")).unwrap(); fs::write(d.join("today").join(n), t).unwrap(); };
        fs::write(d.join("habits.md"), "# Habits\n\nmine\n- Stretch\n- Read\n").unwrap();
        day("2026-12-01.md", "# Tue\n\n## Top 3\n\n- [x] Stretch\n\n## Habits\n\n- [x] stretch\n- [x] Read\n\n## Notes\n\n- [x] Stretch\n");
        day("2026-12-02.md", "## Habits\n\n- [ ] Yoga\n- [x] Stretch\n");
        day("2026-12-03.md", "## Habits\n\n- [x] Read\n");
        assert!(rename_habit_in(&d, "Stretch", "read").is_err() && rename_habit_in(&d, "Gone", "New").is_err());
        rename_habit_in(&d, "Stretch", "Yoga").unwrap();
        let of = |n: &str| fs::read_to_string(d.join(n)).unwrap();
        assert_eq!(of("habits.md"), "# Habits\n\nmine\n- Yoga\n- Read\n");
        assert_eq!(of("today/2026-12-01.md"), "# Tue\n\n## Top 3\n\n- [x] Stretch\n\n## Habits\n\n- [x] Yoga\n- [x] Read\n\n## Notes\n\n- [x] Stretch\n");
        assert_eq!(of("today/2026-12-02.md"), "## Habits\n\n- [x] Yoga\n");
        assert_eq!(of("today/2026-12-03.md"), "## Habits\n\n- [x] Read\n");
        rename_habit_in(&d, "yoga", "YOGA").unwrap(); // only its capitals
        assert_eq!(ticks_in(&d, "2026-12-01", "2026-12-31").unwrap().values().filter(|t| t.contains(&"YOGA".to_string())).count(), 2);
    }

    #[test]
    fn items_and_dates() {
        let t = "# To-do\n\n- [ ] Pay car tax (2026-12-28)\n- [x] Done thing\n- plain one\n- [ ] odd (soon)\n* [ ] bad date (2026-13-01)\n";
        let got = parse_items(t, true);
        assert_eq!(got.iter().map(|i| (i.text.as_str(), i.done, i.date.as_deref())).collect::<Vec<_>>(), vec![
            ("Pay car tax", false, Some("2026-12-28")), ("Done thing", true, None), ("plain one", false, None),
            ("odd (soon)", false, None), ("bad date (2026-13-01)", false, None),
        ]);
        assert_eq!(parse_items(t, false).len(), 4); // projects skip plain bullets
        assert_eq!(got[0].line, 2);
    }

    #[test]
    fn a_treat_hangs_behind_a_task_and_stays_there() {
        let one = |t: &str| parse_items(t, true).remove(0);
        let t = "- [ ] Write the essay (2026-12-28)\n- [ ] Other\n";
        let t = set_treat(t, 0, "- [ ] Write the essay (2026-12-28)", " The Bear\nS2 ").unwrap();
        assert_eq!(t, "- [ ] Write the essay · treat: The Bear S2 (2026-12-28)\n- [ ] Other\n");
        let i = one(&t);
        assert_eq!((i.text.as_str(), i.treat.as_deref(), i.date.as_deref()), ("Write the essay", Some("The Bear S2"), Some("2026-12-28")));
        let t = set_item(&t, 0, &i.raw, "Finish the essay", "").unwrap(); // other words and another day keep it
        let t = set_done(&t, 0, &one(&t).raw, true).unwrap();
        assert_eq!(t, "- [x] Finish the essay · treat: The Bear S2\n- [ ] Other\n");
        let t = set_treat(&t, 0, &one(&t).raw, "").unwrap();
        assert_eq!(t, "- [x] Finish the essay\n- [ ] Other\n");
        // His own words: "treat:" alone is no treat, nor is one with nothing before it, and a plain line keeps its dash.
        for l in ["- treat: a walk", "- [ ] Buy a treat: cake", "- a · b", "- [ ] · treat: x"] { assert_eq!(one(l).treat, None, "{l}"); }
        assert_eq!(set_treat("- a · b\n", 0, "- a · b", "x · treat: y").unwrap(), "- a · b · treat: x - y\n");
        assert!(set_treat("- a\n", 0, "- b", "x").is_err());
        assert_eq!(set_treat("  - [ ] a (2026-12-28)\n", 0, "  - [ ] a (2026-12-28)", "").unwrap(), "  - [ ] a (2026-12-28)\n");
    }

    #[test]
    fn tick_add_remove_keep_hand_edits() {
        let t = "# To-do\n\nA note.\n\n- [ ] One (2026-12-28)\n  - [ ] Nested\n\n## Later\n\nkeep\n";
        let it = parse_items(t, true);
        let t2 = set_done(t, it[0].line, &it[0].raw, true).unwrap();
        assert!(t2.contains("- [x] One (2026-12-28)\n  - [ ] Nested"));
        let t3 = set_done(&t2, it[1].line, &it[1].raw, true).unwrap();
        assert!(t3.contains("  - [x] Nested"), "{t3}");
        assert!(set_done(&t3, it[0].line, &it[0].raw, false).is_err(), "stale line must be refused");
        let t4 = add_item(&t3, "- [ ] Two", true);
        assert!(t4.contains("  - [x] Nested\n- [ ] Two\n\n## Later\n\nkeep"), "{t4}");
        let two = parse_items(&t4, true).into_iter().find(|i| i.text == "Two").unwrap();
        let t5 = remove_line(&t4, two.line, &two.raw).unwrap();
        assert_eq!(t5, t3);
        assert_eq!(add_item("- [ ] Call the bank\n  ask for Sam\n\t10 to 12\n\nend\n", "- [ ] A", true), "- [ ] Call the bank\n  ask for Sam\n\t10 to 12\n- [ ] A\n\nend\n", "a note under a task stays with it");
        assert_eq!(add_item("# To-do\n\nintro\n\n", "- [ ] A", true), "# To-do\n\nintro\n\n- [ ] A\n");
        assert_eq!(item_line(" a  b ", Some("2026-1-5"), false).unwrap(), "- [ ] a b (2026-01-05)");
        assert!(item_line("x", Some("nope"), false).is_err());
    }

    #[test]
    fn a_tab_after_the_mark_or_the_box_is_a_space() {
        let t = "-\t[ ] Milk (2027-01-02)\n- [ ]\tBread\n*\t[X]\tEggs\n";
        let it = parse_items(t, false);
        assert_eq!(it.iter().map(|i| (i.text.as_str(), i.done, i.date.as_deref())).collect::<Vec<_>>(), [("Milk", false, Some("2027-01-02")), ("Bread", false, None), ("Eggs", true, None)]);
        assert_eq!(set_done(t, 1, &it[1].raw, true).unwrap(), "-\t[ ] Milk (2027-01-02)\n- [x] Bread\n*\t[X]\tEggs\n");
        assert_eq!(set_done(t, 0, &it[0].raw, true).unwrap(), "- [x] Milk (2027-01-02)\n- [ ]\tBread\n*\t[X]\tEggs\n");
    }

    #[test]
    fn file_names_stay_inside() {
        assert_eq!(file_stem("a:b?"), "ab");
        assert_eq!(file_stem("..\\x"), "x");
        assert_eq!(file_stem(" Run my first 10k. "), "Run my first 10k");
        assert_eq!(file_stem("con"), "Goal con");
        let d = Path::new("C:/data");
        assert!(list_path(d, "projects/../x.md").is_err());
        assert!(list_path(d, "projects/..\\x.md").is_err());
        assert!(list_path(d, "projects/a:b.md").is_err());
        assert!(list_path(d, "projects/.md").is_err());
        assert!(list_path(d, "habits.md").is_err());
        assert!(list_path(d, "goals/Run 10k.md").is_err(), "a goal of before is not written any more");
        assert!(list_path(d, "projects/Run  a  very long hand made name.md").is_ok());
        assert!(list_path(d, "projects/...md").is_err());
        assert_eq!(list_path(d, "projects/Move house.md").unwrap(), d.join("projects").join("Move house.md"));
        assert_eq!(list_path(d, "work/UX Design.md").unwrap(), d.join("work").join("UX Design.md"));
        for bad in ["projects/../x.md", "projects/archive/x.md", "work/..\\x.md", "work/a:b.md", "projects/.md", "other/x.md", "projects\\x.md", "projectsx/a.md"] {
            assert!(list_path(d, bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_todo_gets_new_text_and_date_in_place() {
        let t = "# To-do\n\n- [ ] Call the bank (2026-12-20)\n  - [x] Sub step\n- plain one\n";
        let got = set_item(t, 2, "- [ ] Call the bank (2026-12-20)", "Call the bank  about the card", "2026-12-22").unwrap();
        assert!(got.contains("- [ ] Call the bank about the card (2026-12-22)\n  - [x] Sub step"), "{got}");
        let got = set_item(&got, 3, "  - [x] Sub step", "Sub step two", "").unwrap();
        assert!(got.contains("\n  - [x] Sub step two\n"), "{got}");
        let got = set_item(&got, 4, "- plain one", "plain two", "").unwrap();
        assert!(got.ends_with("- plain two\n"), "{got}");
        assert!(set_item(&got, 4, "- plain one", "x", "").is_err());
        assert!(set_item(&got, 4, "- plain two", " ", "").is_err());
        assert!(set_item(&got, 4, "- plain two", "x", "soon").is_err());
    }

    #[test]
    fn a_day_keeps_what_was_ticked_and_cooked() {
        let d = tmp("day-log");
        let (mon, thu) = (ymd("2026-12-21").unwrap(), ymd("2026-12-24").unwrap());
        let file = |n: &str| read(&d.join("today").join(n)).unwrap();
        assert_eq!(look(""), Look { top: vec![], done: None, cooked: vec![] });
        // His own words, also ones that look like a date, a heading or a box.
        for w in ["- [ ] Call the bank: ask about 4 · 5 (2026-12-20)", "  - [ ] ## Not a heading", "- plain (soon)"] { log_tick(&d, mon, w, true); }
        log_tick(&d, mon, "- [ ] call the BANK: ask about 4 · 5", true); // ticked twice, once in the list
        assert_eq!(file("2026-12-21.md"), "# Monday 21 December 2026\n\n## Done\n\n- Call the bank: ask about 4 · 5\n- ## Not a heading\n- plain (soon)\n");
        log_on(&d, mon, COOKED, "Lemon  pasta\n## x", true).unwrap();
        // The other parts of the day stay as they are, and a hand-written line too.
        let hand = "# My day\n\nSlept well.\n\n## Top 3\n\n- [x] Run\n- [ ] Rest\n\n## Done\n\nso much\n\n## Habits\n\n- [x] Read\n";
        let two = set_log(hand, "x", DONE, "Post the letter", true);
        assert_eq!(two, hand.replace("\nso much\n", "\n- Post the letter\n\nso much\n"));
        assert_eq!(look(&two), Look { top: vec!["Run".into()], done: Some(vec!["Post the letter".into()]), cooked: vec![] });
        assert_eq!(day_habits(&two), ["Read"]);
        assert_eq!(set_log(&two, "x", DONE, " ", true), two);
        // Taken back three days later it goes from the day it was ticked on, and the day it is taken back gets no file.
        log_tick(&d, thu, "- [x] Call the bank: ask about 4 · 5 (2026-12-20)", false);
        assert_eq!(look(&file("2026-12-21.md")), Look { top: vec![], done: Some(vec!["## Not a heading".into(), "plain (soon)".into()]), cooked: vec!["Lemon pasta ## x".into()] });
        assert!(!d.join("today/2026-12-24.md").exists());
        assert!(is_log("## Done") && is_log("## cooked ") && !is_log("## Habits") && !is_log("- Done"));
    }

    #[test]
    fn habits_in_day_files() {
        assert_eq!(parse_habits("# Habits\n\n- Stretch\n- [ ] Read\n- stretch\n"), vec!["Stretch", "Read"]);
        let t = set_habit("", "Saturday 19 December 2026", "Stretch", true);
        assert_eq!(t, "# Saturday 19 December 2026\n\n## Habits\n\n- [x] Stretch\n");
        let t = set_habit(&t, "x", "Read", true);
        let t = set_habit(&t, "x", "stretch", false);
        assert_eq!(day_habits(&t), vec!["Read"]);
        assert!(t.contains("- [ ] Stretch\n- [x] Read"), "{t}");
        // Today's own writes keep the habits, and habit writes keep Top 3 and Goals.
        let day = Day { top: vec![Todo { text: "A".into(), done: false }], goals: vec![Goal { name: "Water".into(), done: 2, target: 8 }] };
        let t = render_day(&t, "x", &day);
        assert_eq!(day_habits(&t), vec!["Read"]);
        let t = set_habit(&t, "x", "Walk", true);
        assert_eq!(parse_day(&t), day);
        assert_eq!(day_habits(&t), vec!["Read", "Walk"]);
        // Unticking a habit that was never there changes nothing.
        assert_eq!(set_habit("# d\n\n## Top 3\n\n- [ ] A\n", "x", "Walk", false), "# d\n\n## Top 3\n\n- [ ] A\n");
        // An empty Habits section takes the tick.
        assert_eq!(day_habits(&set_habit("# d\n\n## Habits\n\n## Notes\n", "x", "Walk", true)), vec!["Walk"]);
    }

    #[test]
    fn habit_removal_keeps_the_rest() {
        let t = "# Habits\n\nSome note I wrote\n- Stretch\n- [ ] Read\n- Walk\n";
        assert_eq!(remove_habit(t, "read"), "# Habits\n\nSome note I wrote\n- Stretch\n- Walk\n");
        assert_eq!(remove_habit(t, "Nope"), t);
        let left = remove_habit(t, "Read"); // Undo puts the line in its old place; the ticks never left the days
        assert_eq!(crate::recycle::put_back(&left, &crate::recycle::taken(t, &left)).unwrap(), t);
        // Only the habits list is touched, not a same-named line in another section.
        let t = "# Habits\n\n- Read\n\n## Ideas\n\n- Read\n";
        assert_eq!(remove_habit(t, "Read"), "# Habits\n\n\n## Ideas\n\n- Read\n");
        let t = "# Habits\n\n- Read\n- Walk\n\n## Ideas\n\n- Swim\n";
        assert_eq!(parse_habits(t), vec!["Read", "Walk"]); // what the page shows is what its x removes
        assert_eq!(add_habit(t, "Sing").unwrap(), "# Habits\n\n- Read\n- Walk\n- Sing\n\n## Ideas\n\n- Swim\n");
        assert!(add_habit(t, "walk").is_err() && add_habit(t, "Swim").is_ok());
        let own = "# Habits\n\n## Morning\n- Stretch\n\n## Evening\n- Read\n"; // an old file with headings of its own
        assert_eq!(parse_habits(own), vec!["Stretch", "Read"]);
        assert_eq!(remove_habit(own, "stretch"), "# Habits\n\n## Morning\n\n## Evening\n- Read\n");
    }

    #[test]
    fn reserved_names() {
        for n in ["com5", "COM9", "lpt4", "LPT9", "nul"] { assert!(file_stem(n).starts_with("Goal "), "{n}"); }
        assert_eq!(file_stem("COM10"), "COM10");
    }

    #[test]
    fn ticks_over_a_range() {
        let d = tmp("ticks");
        fs::create_dir_all(d.join("today")).unwrap();
        fs::write(d.join("today/2026-12-18.md"), "## Habits\n\n- [x] Read\n- [ ] Walk\n").unwrap();
        fs::write(d.join("today/2026-12-19.md"), "## Top 3\n\n- [x] Not a habit\n").unwrap();
        fs::write(d.join("today/2025-01-01.md"), "## Habits\n\n- [x] Read\n").unwrap();
        fs::write(d.join("today/notes.md"), "## Habits\n\n- [x] Read\n").unwrap();
        let got = ticks_in(&d, "2026-01-01", "2026-12-31").unwrap();
        assert_eq!(got.len(), 1);
        assert_eq!(got["2026-12-18"], vec!["Read"]);
        // A changed day is read again; the cache never hides a new tick.
        fs::write(d.join("today/2026-12-18.md"), "## Habits\n\n- [x] Read\n- [x] Walk\n").unwrap();
        assert_eq!(ticks_in(&d, "2026-01-01", "2026-12-31").unwrap()["2026-12-18"], vec!["Read", "Walk"]);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_session_that_is_sent_twice_counts_once() {
        let a = "# Focus\n\n- 2026-12-19 14:00 25m Car tax\n- 2026-12-19 15:00 45m\n";
        assert_eq!(add_focus(a, "- 2026-12-19 16:00 5m"), format!("{a}- 2026-12-19 16:00 5m\n"));
        assert_eq!(add_focus(a.trim_end(), "- 2026-12-20 14:00 5m"), format!("{a}- 2026-12-20 14:00 5m\n"), "another day");
        assert_eq!(add_focus(a, "- 2026-12-19 14:00 24m Car tax"), a);
        assert_eq!(add_focus(a, "- 2026-12-19 14:00 30m Car tax"), a.replace("25m", "30m"));
        assert_eq!(add_focus(FOCUS_START, "- 2026-12-19 14:00 5m"), format!("{FOCUS_START}- 2026-12-19 14:00 5m\n"));
    }

    #[test]
    fn a_habit_changes_its_place_and_the_words_between_stay() {
        let t = "# Habits\n\n- A\n- B\nMorning ones above.\n- C\n";
        assert_eq!(move_habit(t, "c", "A").unwrap(), "# Habits\n\n- C\n- A\nMorning ones above.\n- B\n");
        assert_eq!(move_habit(t, "A", "").unwrap(), "# Habits\n\n- B\n- C\nMorning ones above.\n- A\n");
        assert_eq!(move_habit(t, "A", "C").unwrap(), "# Habits\n\n- B\n- A\nMorning ones above.\n- C\n");
        assert_eq!(move_habit(t, "B", "B").unwrap(), t);
        assert!(move_habit(t, "D", "A").is_err() && move_habit(t, "A", "D").is_err());
    }

    #[test]
    fn a_session_is_found_by_its_start() {
        let t = "# Focus\n\n- 2026-12-19 14:00 25m Report\n- 2026-12-19 15:00 5m\n";
        assert_eq!(focus_at(t, "2026-12-19", "15:00"), Ok(3));
        assert!(focus_at(t, "2026-12-20", "15:00").is_err());
    }

    #[test]
    fn focus_lines() {
        let f = parse_focus("# Focus\n\n- 2026-12-19 14:00 25m Pay car tax\n- 2026-12-19 15:00 45m\n- junk line\n- 2026-12-19 25:00 5m x\n");
        assert_eq!(f.len(), 2);
        assert_eq!((f[0].minutes, f[0].what.as_str(), f[1].what.as_str()), (25, "Pay car tax", ""));
    }

    #[test]
    fn what_is_sent_stays_on_its_own_line() {
        assert_eq!(habit_name(" Read\n## Top 3\n- [ ] x ").unwrap(), "Read ## Top 3 - [ ] x");
        assert!(habit_name(" \n").is_err());
        assert_eq!(focus_line("2026-\n12-19", "14:\n05", 25, "Pay\r\ncar tax").unwrap(), "- 2026-12-19 14:05 25m Pay car tax");
        assert_eq!(focus_line("2026-12-19", "14:05", 25, "").unwrap(), "- 2026-12-19 14:05 25m");
        let t = add_focus("# Focus\n\n- 2026-12-19 14:05 25m", "- 2026-12-19 15:00 50m");
        assert_eq!(t, "# Focus\n\n- 2026-12-19 14:05 25m\n- 2026-12-19 15:00 50m\n");
        assert_eq!(add_focus(&t, "- 2026-12-19 15:00 50m"), t, "sent twice, written once");
        assert!(focus_line("2026-12-19\n# x", "14:05", 25, "").is_err() && focus_line("2026-12-19", "25:00", 25, "").is_err());
    }

    #[test]
    fn year_file() {
        let t = render_year("", 2026, &Year { word: "Calm".into(), note: "Line one\nLine two".into() });
        assert_eq!(t, "# 2026\n\nWord: Calm\n\n## Note\n\nLine one\nLine two\n");
        assert_eq!(parse_year(&t), Year { word: "Calm".into(), note: "Line one\nLine two".into() });
        let hand = "# 2026\n\nWord: Old\n\n## Note\n\nold note\n\n## Trips\n\n- Lisbon\n";
        let t = render_year(hand, 2026, &Year { word: "Bold".into(), note: "new".into() });
        assert!(t.contains("Word: Bold") && t.contains("## Note\n\nnew\n\n## Trips\n\n- Lisbon"), "{t}");
        assert_eq!(render_year(&t, 2026, &parse_year(&t)), t);
        // Two notes are read as one, and saved as one: left there, the second would come again with each save.
        let two = format!("{t}\n## Other\n\nkeep\n\n## Note\n\nFrom the PC\n");
        let y = parse_year(&two);
        let new = render_year(&two, 2026, &y);
        assert!(y.note.contains("From the PC") && parse_year(&new) == y && new.contains("## Other\n\nkeep") && new.matches("## Note").count() == 1, "{new}");
    }

    #[test]
    fn year_note_with_heading_like_line() {
        let y = Year { word: "Calm".into(), note: "one\n## two\nthree".into() };
        let t = render_year("", 2026, &y);
        assert_eq!(parse_year(&t), y);
        assert_eq!(render_year(&t, 2026, &y), t);
    }

    #[test]
    fn stale_year_save_is_refused() {
        let p = std::env::temp_dir().join(format!("year-since-{}", std::process::id())).join("2026.md");
        let _ = fs::remove_dir_all(p.parent().unwrap()); // an older run with the same process number
        let y = Year { word: "Calm".into(), note: "mine".into() };
        save_year_in(&p, 2026, &y, Some(0)).unwrap();
        let seen = mtime(&p);
        std::thread::sleep(std::time::Duration::from_millis(30));
        fs::write(&p, "# 2026\n\nWord: Calm\n\n## Note\n\nhand edit\n").unwrap();
        assert!(save_year_in(&p, 2026, &y, Some(seen)).is_err());
        assert!(read(&p).unwrap().contains("hand edit"));
        let _ = fs::remove_dir_all(p.parent().unwrap());
    }
}

/// For fuzz.rs: what this module does with the text of a file.
#[cfg(test)]
pub(crate) fn shake(g: &mut crate::fuzz::Gen, t: &str) {
    let (w, x, d) = (g.word(), g.word(), g.day());
    let (n, raw) = g.line(t);
    g.run("parse_items", || { parse_items(t, true); parse_items(t, false); });
    g.edit("set_done", t, 1, || set_done(t, n, &raw, true));
    g.edit("set_item", t, 1, || set_item(t, n, &raw, &w, &d));
    g.edit("remove_line", t, 1, || remove_line(t, n, &raw));
    g.edit("add_item", t, 0, || Ok(add_item(t, "- [ ] new", true)));
    g.run("file_stem", || drop(file_stem(&w)));
    g.run("habits", || { parse_habits(t); day_habits(t); });
    g.edit("add_habit", t, 0, || add_habit(t, &habit_name(&w)?));
    let own = habit_lines(t).first().map_or(w.clone(), |h| h.1.clone());
    g.edit("remove_habit", t, t.lines().count(), || Ok(remove_habit(t, &own)));
    if let Ok(h) = habit_name(&x) { g.edit("set_habit", t, 1, || Ok(set_habit(t, "Title", &h, true))); g.edit("set_habit off", t, 1, || Ok(set_habit(t, "Title", &h, false))); }
    g.edit("set_log", t, 1, || Ok(set_log(t, "Title", DONE, &w, true)));
    g.run("look", || drop(look(t)));
    g.run("parse_focus", || drop(parse_focus(t)));
    g.edit("add_focus", t, 1, || Ok(add_focus(t, &focus_line("2026-12-20", "10:00", u32::MAX, &w)?)));
    g.run("focus_line", || drop(focus_line(&d, &w, 1, &x)));
    let y = g.run("parse_year", || parse_year(t)).unwrap_or_default();
    let again = g.run("render_year", || render_year(t, 2026, &y)).unwrap_or_default();
    let z = parse_year(&again);
    g.same("render_year word", &z.word, &y.word);
    g.same("render_year note", &z.note, &y.note);
    let r = g.run("item_line", || item_line(&w, Some(&d), true));
    if let Some(Ok(l)) = r { g.run("its line", || drop(parse_items(&l, true))); }
}
