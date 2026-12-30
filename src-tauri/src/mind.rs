//! Mind data, plain Markdown in OneDrive\01_Personal\Life OS beside plan.rs's files:
//!   journal\YYYY-MM-DD.md   `# Saturday 19 December 2026`, free text, `## Grateful for` with 3 numbered lines
//!   notes\<Title>.md        `# Title`, optional `Pinned: yes`, then the body; notes\archive\ holds put-away notes
//!   reset.md                `- text` per line: the checklist every Sunday reset starts from
//!   reset\YYYY-MM-DD.md     one file per week (its Sunday): `## Checklist`, `## Wins`, `## What was hard`, `## Next week I want to`
//! A write replaces only the parts it is about; other sections of a file stay.

use crate::notes::{check_since, esc, hidden, item, ms, mtime, read, root, todo_line, unesc, write_atomic, UNREADABLE};
use crate::plan::file_stem;
use chrono::{DateTime, Local, NaiveDate};
use serde::Serialize;
use std::{fs, path::{Path, PathBuf}};

type R<T> = Result<T, String>;

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Entry { pub text: String, pub grateful: Vec<String>, pub mtime: u64 }

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Past { pub date: String, pub first: String, pub words: usize }

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Note { pub file: String, pub title: String, pub pinned: bool, pub body: String, pub modified: String, pub mtime: u64 }

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Tick { pub text: String, pub done: bool }

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Reset { pub checklist: Vec<Tick>, pub wins: String, pub hard: String, pub next: String, pub mtime: u64, pub steps: Vec<String> }

const RESET_DEFAULT: &str = "# Sunday reset\n\nOne step per line, as `- text`. Every week's reset starts from this list.\n\n\
- Look at next week in the calendar\n- Check next week's appointments\n- Check the food and write the grocery list\n\
- Look at money: bills and spending\n- Set the big three for next week\n- Tidy for 15 minutes\n\
- Move loose notes where they belong\n- Clear the inbox\n";

fn day(s: &str) -> R<NaiveDate> { NaiveDate::parse_from_str(s, "%Y-%m-%d").ok().filter(crate::notes::real).ok_or_else(|| format!("Bad date: {s}")) }
fn lines(text: &str) -> Vec<String> { text.lines().map(String::from).collect() }
fn join(v: &[String]) -> String {
    let mut v = v.to_vec();
    while v.last().is_some_and(|l| l.trim().is_empty()) { v.pop(); }
    let mut s = v.join("\n");
    s.push('\n');
    s
}
fn clean(s: &str) -> String { s.split_whitespace().collect::<Vec<_>>().join(" ") }

// ---- Sections ----

fn is_heading(l: &str, h: &str) -> bool { l.strip_prefix("## ").is_some_and(|x| x.trim().eq_ignore_ascii_case(h)) }

/// The line range between a `## h` heading and the next heading.
fn section(v: &[String], h: &str) -> Option<(usize, usize)> {
    let s = v.iter().position(|l| is_heading(l, h))?;
    Some((s + 1, v[s + 1..].iter().position(|l| l.starts_with("## ")).map_or(v.len(), |i| s + 1 + i)))
}

fn section_text(text: &str, h: &str) -> String {
    let v = lines(text);
    section(&v, h).map(|(a, b)| unesc(v[a..b].join("\n").trim())).unwrap_or_default()
}

/// Replaces the body of `## h`, or adds the section at the end.
fn put_section(v: &mut Vec<String>, h: &str, body: &str) {
    let body: Vec<String> = esc(body.replace("\r\n", "\n").trim()).lines().map(String::from).collect();
    let mut new = vec![String::new()];
    if !body.is_empty() { new.extend(body); new.push(String::new()); }
    match section(v, h) {
        Some((a, b)) => { v.splice(a..b, new); }
        None => {
            while v.last().is_some_and(|l| l.trim().is_empty()) { v.pop(); }
            v.push(String::new());
            v.push(format!("## {h}"));
            v.extend(new);
        }
    }
}

// ---- Journal ----

/// `1. text`, `2) text` or `- text` into text; None for any other line.
fn numbered(l: &str) -> Option<String> {
    let t = l.trim_start();
    let rest = t.trim_start_matches(|c: char| c.is_ascii_digit());
    if rest.len() < t.len() && let Some(r) = rest.strip_prefix(['.', ')']) { return Some(r.trim().to_string()); }
    item(l).map(String::from)
}

pub fn parse_entry(text: &str) -> Entry {
    let v = lines(text);
    let head = v.iter().position(|l| l.starts_with("## ")).unwrap_or(v.len());
    let body = v[..head].iter().skip_while(|l| l.trim().is_empty()).skip(usize::from(v.first().is_some_and(|l| l.starts_with("# ")))).cloned().collect::<Vec<_>>().join("\n");
    let mut grateful: Vec<String> = section(&v, "Grateful for").map(|(a, b)| v[a..b].iter().filter_map(|l| numbered(l)).collect()).unwrap_or_default();
    grateful.resize(grateful.len().max(3), String::new());
    Entry { text: unesc(body.trim()), grateful, mtime: 0 }
}

pub fn render_entry(existing: &str, title: &str, text: &str, grateful: &[String]) -> String {
    let mut v = lines(existing);
    if !v.first().is_some_and(|l| l.starts_with("# ")) { v.splice(0..0, [format!("# {title}"), String::new()]); }
    let end = v.iter().position(|l| l.starts_with("## ")).unwrap_or(v.len());
    let text = text.replace("\r\n", "\n");
    let mut body = vec![String::new()];
    if !text.trim().is_empty() { body.extend(esc(text.trim()).lines().map(String::from)); body.push(String::new()); }
    v.splice(1..end.max(1), body);
    let list: Vec<String> = (0..3).map(|i| format!("{}. {}", i + 1, clean(grateful.get(i).map_or("", String::as_str))).trim_end().to_string()).collect();
    // Only the first 3 numbered lines change; a 4th item and hand-written lines stay.
    match section(&v, "Grateful for") {
        Some((a, b)) if v[a..b].iter().any(|l| !l.trim().is_empty()) => {
            let idx: Vec<usize> = (a..b).filter(|&i| numbered(&v[i]).is_some()).collect();
            if idx.len() >= 3 {
                for (k, l) in list.into_iter().enumerate() { v[idx[k]] = l; }
            } else {
                let at = idx.first().copied().unwrap_or(b);
                for &i in idx.iter().rev() { v.remove(i); }
                let at = if idx.is_empty() { (a..b).rev().find(|&i| !v[i].trim().is_empty()).map_or(a, |i| i + 1) } else { at };
                v.splice(at..at, if idx.is_empty() { [vec![String::new()], list].concat() } else { list });
            }
        }
        _ => put_section(&mut v, "Grateful for", &list.join("\n")),
    }
    join(&v)
}

fn journal_dir() -> PathBuf { root().join("journal") }

/// A day's file as a line of the list; None for one with nothing written in it.
fn past(d: NaiveDate, text: &str) -> Option<Past> {
    let en = parse_entry(text);
    if en.text.is_empty() && en.grateful.iter().all(String::is_empty) { return None; }
    let first = en.text.lines().find(|l| !l.trim().is_empty()).unwrap_or("").trim().chars().take(140).collect();
    Some(Past { date: d.format("%Y-%m-%d").to_string(), first, words: en.text.split_whitespace().count() })
}

/// The files of the journal, each with its day.
fn days_in(dir: &Path) -> impl Iterator<Item = (NaiveDate, fs::DirEntry)> {
    fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| Some((day(e.file_name().to_string_lossy().strip_suffix(".md")?).ok()?, e)))
}

/// How many days have a file, and whether `today` is written. Opens only today's: the first page needs this at once.
pub fn written_in(dir: &Path, today: NaiveDate) -> (usize, bool) {
    (days_in(dir).count(), read(&dir.join(format!("{}.md", today.format("%Y-%m-%d")))).is_ok_and(|t| past(today, &t).is_some()))
}

/// The days with something in them, newest first. With `since` only the files from that day on are opened: a first look at
/// years of files takes seconds on a cold disk.
pub fn past_in(dir: &Path, since: Option<NaiveDate>) -> R<Vec<Past>> {
    static SEEN: crate::notes::Kept<Option<Past>> = crate::notes::Kept::new();
    let mut out = vec![];
    for (d, e) in days_in(dir).filter(|(d, _)| since.is_none_or(|s| *d >= s)) { out.extend(SEEN.of(&e, |text| past(d, text)).unwrap_or_else(|_| past(d, UNREADABLE))); }
    out.sort_by(|a, b| b.date.cmp(&a.date));
    Ok(out)
}

/// The days that hold all the words, newest first, each with the line that has the most of them. The words of a date count
/// too ("march 2025"); accents and capitals do not.
pub fn find_in(dir: &Path, query: &str) -> Vec<Past> {
    static SEEN: crate::notes::Kept<Option<(Past, String)>> = crate::notes::Kept::new();
    let q = crate::ask::folded(query.trim());
    let words: Vec<&str> = q.split_whitespace().collect();
    if words.is_empty() { return vec![]; }
    let mut out = vec![];
    for (d, e) in days_in(dir) {
        let all = |t: &str| past(d, t).map(|p| { let en = parse_entry(t); (p, format!("{}\n{}\n{}", d.format("%A %-d %B %Y"), en.text, en.grateful.join("\n"))) });
        let Ok(Some((mut p, text))) = SEEN.of(&e, all) else { continue };
        let low = crate::ask::folded(&text);
        if !words.iter().all(|w| low.contains(w)) { continue; }
        // The first line is the date. Of two lines with as many words the upper one shows: `max_by_key` keeps the last.
        let lines: Vec<(usize, &str)> = text.lines().zip(low.lines()).skip(1).map(|(l, f)| (words.iter().filter(|w| f.contains(**w)).count(), l)).collect();
        if let Some((n, l)) = lines.into_iter().rev().max_by_key(|x| x.0) && n > 0 { p.first = crate::search::cut(l.trim(), &q); }
        out.push(p);
    }
    out.sort_by(|a, b| b.date.cmp(&a.date));
    out
}

#[tauri::command(async)]
pub fn journal_list(since: Option<String>) -> R<Vec<Past>> { past_in(&journal_dir(), since.as_deref().map(day).transpose()?) }

#[tauri::command(async)]
pub fn journal_find(query: String) -> Vec<Past> { find_in(&journal_dir(), &query) }

#[tauri::command(async)]
pub fn journal_read(date: String) -> R<Entry> {
    let d = day(&date)?;
    let p = journal_dir().join(format!("{}.md", d.format("%Y-%m-%d")));
    Ok(Entry { mtime: mtime(&p), ..parse_entry(&read(&p)?) })
}

#[tauri::command(async)]
pub fn journal_save(date: String, text: String, grateful: Vec<String>, since: Option<u64>) -> R<u64> {
    let _saving = crate::notes::saving();
    let d = day(&date)?; // also keeps the path inside journal\
    let p = journal_dir().join(format!("{}.md", d.format("%Y-%m-%d")));
    check_since(&p, since)?;
    let old = read(&p)?;
    if old.is_empty() && text.trim().is_empty() && grateful.iter().all(|g| g.trim().is_empty()) { return Ok(0); } // blur on an untouched day makes no file
    write_atomic(&p, &render_entry(&old, &d.format("%A %-d %B %Y").to_string(), &text, &grateful))?;
    Ok(mtime(&p))
}

// ---- Notes ----

pub fn parse_note(stem: &str, text: &str, modified: &str) -> Note {
    let v = lines(text);
    let mut i = v.iter().position(|l| !l.trim().is_empty()).unwrap_or(v.len());
    let mut title = stem.to_string();
    if let Some(t) = v.get(i).and_then(|l| l.strip_prefix("# ")) { title = clean(t); i += 1; }
    while v.get(i).is_some_and(|l| l.trim().is_empty()) { i += 1; }
    let pin = v.get(i).and_then(|l| pin_line(l));
    if pin.is_some() { i += 1; }
    let pinned = pin == Some(true);
    Note { file: stem.into(), title, pinned, body: v[i.min(v.len())..].join("\n").trim().to_string(), modified: modified.into(), mtime: 0 }
}

/// `Pinned: yes` or `Pinned: no`.
pub(crate) fn pin_line(l: &str) -> Option<bool> {
    let (k, val) = l.split_once(':')?;
    if !k.trim().eq_ignore_ascii_case("pinned") { return None; }
    match val.trim().to_lowercase().as_str() { "yes" | "true" => Some(true), "no" | "false" => Some(false), _ => None }
}

pub fn render_note(title: &str, pinned: bool, body: &str) -> String {
    let body = body.replace("\r\n", "\n");
    let body = body.trim();
    // A text that itself starts with such a line keeps it: the app's own line goes before it.
    let pin = if pinned { "Pinned: yes\n\n" } else if body.lines().next().is_some_and(|l| pin_line(l).is_some()) { "Pinned: no\n\n" } else { "" };
    format!("# {}\n\n{pin}{body}\n", clean(title))
}

/// A note's stem into its path; the stem is a file name only, so the path stays inside notes\.
pub(crate) fn note_path(dir: &Path, stem: &str) -> R<PathBuf> {
    if stem.trim_matches('.').trim().is_empty() || stem.chars().any(|c| "<>:\"/\\|?*".contains(c) || c.is_control()) {
        return Err(format!("Unknown note: {stem}"));
    }
    Ok(dir.join("notes").join(format!("{stem}.md")))
}

fn modified(t: std::time::SystemTime) -> String { DateTime::<Local>::from(t).format("%Y-%m-%d").to_string() }

/// A note from its line in the folder's list. Its time comes from that list, so from before the read: a change in between
/// shows up as a conflict on save.
fn note_of(e: &fs::DirEntry) -> R<Note> {
    static SEEN: crate::notes::Kept<Note> = crate::notes::Kept::new();
    let at = e.metadata().and_then(|m| m.modified()).ok();
    let note = SEEN.of(e, |text| parse_note(&e.path().file_stem().unwrap_or_default().to_string_lossy(), text, &at.map(modified).unwrap_or_default()))?;
    Ok(Note { mtime: at.map_or(0, ms), ..note })
}

pub fn notes_in(dir: &Path) -> R<Vec<Note>> {
    let Ok(rd) = fs::read_dir(dir.join("notes")) else { return Ok(vec![]) };
    let mut out = vec![];
    for e in rd.flatten() {
        let p = e.path();
        let stem = p.file_stem().unwrap_or_default().to_string_lossy().to_string();
        if p.extension().is_none_or(|x| x != "md") || hidden(&stem) || e.file_type().is_ok_and(|t| t.is_dir()) { continue; }
        // Time 0 for one that cannot be read: a save on top of it always meets the real text first.
        out.push(note_of(&e).unwrap_or_else(|_| Note { mtime: 0, ..parse_note(&stem, UNREADABLE, "") }));
    }
    out.sort_by(|a, b| b.mtime.cmp(&a.mtime).then_with(|| a.title.cmp(&b.title)));
    Ok(out)
}

/// Saves a note; an empty `file` makes a new one and returns its stem.
pub fn save_note_in(dir: &Path, file: &str, title: &str, body: &str, pinned: bool) -> R<String> {
    let title = clean(title);
    if file.is_empty() {
        let stem = Some(file_stem(&title).trim_start_matches(['_', '.', ' ']).to_string()).filter(|s| !s.is_empty()).unwrap_or("Untitled".into()); // `_` would hide it
        let free = |n: &str| !dir.join("notes").join(format!("{n}.md")).exists() && !dir.join("notes").join("archive").join(format!("{n}.md")).exists();
        let (mut name, mut n) = (stem.clone(), 1);
        while !free(&name) { n += 1; name = format!("{stem} {n}"); }
        write_atomic(&dir.join("notes").join(format!("{name}.md")), &render_note(if title.is_empty() { "Untitled" } else { &title }, pinned, body))?;
        return Ok(name);
    }
    let p = note_path(dir, file)?;
    if !p.exists() { return Err("That note is gone. Reload.".into()); }
    read(&p)?; // what cannot be read is not written over
    write_atomic(&p, &render_note(if title.is_empty() { file } else { &title }, pinned, body))?;
    Ok(file.into())
}

/// Moves a note to notes\archive\, keeping both if the name is taken there. Returns its name there, for Undo.
pub fn archive_note_in(dir: &Path, file: &str) -> R<String> {
    let from = note_path(dir, file)?;
    let to_dir = dir.join("notes").join("archive");
    fs::create_dir_all(&to_dir).map_err(|e| e.to_string())?;
    let (mut name, mut n) = (file.to_string(), 1);
    while to_dir.join(format!("{name}.md")).exists() { n += 1; name = format!("{file} {n}"); }
    crate::notes::claim(&from, &to_dir.join(format!("{name}.md"))).map_err(|e| format!("Could not move {}: {e}", from.display()))?;
    Ok(format!("notes/archive/{name}.md"))
}

#[tauri::command(async)]
pub fn notes_list() -> R<Vec<Note>> { notes_in(&root()) }

#[tauri::command(async)]
pub fn notes_save(file: String, title: String, body: String, pinned: bool, since: Option<u64>) -> R<String> {
    let _saving = crate::notes::saving();
    if !file.is_empty() { check_since(&note_path(&root(), &file)?, since)?; }
    save_note_in(&root(), &file, &title, &body, pinned)
}

/// The note's mtime after a save, so the page can send it as `since` next time.
#[tauri::command(async)]
pub fn notes_mtime(file: String) -> R<u64> { let _saving = crate::notes::saving(); Ok(mtime(&note_path(&root(), &file)?)) }

#[tauri::command(async)]
pub fn notes_archive(file: String) -> R<String> { let _saving = crate::notes::saving(); archive_note_in(&root(), &file) }

// ---- Sunday reset ----

/// A step in reset.md: `- text`, with or without a box.
fn step_of(l: &str) -> Option<&str> {
    item(l).map(|s| s.trim_start_matches("[ ] ").trim_start_matches("[x] ").trim()).filter(|s| !s.is_empty())
}

// ---- Editing reset.md from the page. Every other line stays as written. ----

fn step_at(v: &[String], name: &str) -> Option<usize> { v.iter().position(|l| step_of(l).is_some_and(|s| s.eq_ignore_ascii_case(name.trim()))) }

fn step_text(name: &str) -> R<String> {
    let s = name.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.is_empty() { return Err("Write the step first".into()); }
    if s.chars().count() > 120 { return Err("Keep a step under 120 letters".into()); }
    Ok(s)
}

pub fn step_add_in(text: &str, name: &str) -> R<String> {
    let s = step_text(name)?;
    let mut v = lines(text);
    if step_at(&v, &s).is_some() { return Err(format!("{s} is already on the list")); }
    let at = v.iter().rposition(|l| step_of(l).is_some()).map_or(v.len(), |i| i + 1);
    v.insert(at, format!("- {s}"));
    Ok(join(&v))
}

pub fn step_rename_in(text: &str, old: &str, new: &str) -> R<String> {
    let s = step_text(new)?;
    let mut v = lines(text);
    let i = step_at(&v, old).ok_or("That step is gone. Reload.")?;
    if !old.trim().eq_ignore_ascii_case(&s) && step_at(&v, &s).is_some() { return Err(format!("{s} is already on the list")); }
    v[i] = format!("- {s}");
    Ok(join(&v))
}

pub fn step_remove_in(text: &str, name: &str) -> R<String> {
    let mut v = lines(text);
    let i = step_at(&v, name).ok_or("That step is gone. Reload.")?;
    v.remove(i);
    Ok(join(&v))
}

/// The week's checklist: the default steps with this week's ticks, then ticked steps no longer in the default.
pub fn merge_checklist(defaults: &str, week: &str) -> Vec<Tick> {
    let own: Vec<Tick> = section_text(week, "Checklist").lines().filter_map(|l| item(l).and_then(todo_line)).filter(|t| !t.text.is_empty()).map(|t| Tick { text: t.text, done: t.done }).collect();
    let has = |v: &[Tick], t: &str| v.iter().any(|x| x.text.eq_ignore_ascii_case(t));
    let mut out: Vec<Tick> = defaults.lines().filter_map(step_of)
        .map(|s| Tick { text: s.into(), done: own.iter().any(|t| t.done && t.text.eq_ignore_ascii_case(s)) }).collect();
    for t in own.into_iter().filter(|t| t.done) { if !has(&out, &t.text) { out.push(t); } }
    out
}

pub fn parse_reset(defaults: &str, week: &str) -> Reset {
    Reset {
        checklist: merge_checklist(defaults, week),
        wins: section_text(week, "Wins"), hard: section_text(week, "What was hard"), next: section_text(week, "Next week I want to"), mtime: 0,
        steps: defaults.lines().filter_map(step_of).map(String::from).collect(),
    }
}

fn week_path(dir: &Path, date: &str) -> R<(PathBuf, NaiveDate)> {
    let d = day(date)?; // also keeps the path inside reset\
    Ok((dir.join("reset").join(format!("{}.md", d.format("%Y-%m-%d"))), d))
}

fn week_lines(text: &str, d: NaiveDate) -> Vec<String> {
    if text.trim().is_empty() { vec![format!("# Sunday reset, {}", d.format("%-d %B %Y")), String::new()] } else { lines(text) }
}

/// reset.md, made with the default steps the first time it is needed.
fn defaults_in(dir: &Path) -> R<String> {
    let p = dir.join("reset.md");
    let t = read(&p)?;
    if !t.trim().is_empty() { return Ok(t); }
    let _ = write_atomic(&p, RESET_DEFAULT); // a failed write still shows the defaults
    Ok(RESET_DEFAULT.into())
}

/// Written over the steps of a week whose file holds all of them, also the open ones. A week without it knows only its ticks.
const WHOLE: &str = "All steps of this week, done or not.";

/// A week can be done until the Monday after its Sunday. After that it keeps its own steps, whatever reset.md says later.
fn is_open(sunday: NaiveDate, today: NaiveDate) -> bool { today <= sunday + chrono::Days::new(1) }

fn week_step(l: &str) -> Option<crate::notes::Todo> { item(l).and_then(todo_line).filter(|t| !t.text.is_empty()) }

/// Every step of reset.md has its line in the week's file.
fn keep_steps(v: &mut Vec<String>, defaults: &str) {
    if section(v, "Checklist").is_none() { put_section(v, "Checklist", WHOLE); }
    let Some((a, mut b)) = section(v, "Checklist") else { return };
    if !v[a..b].iter().any(|l| l.trim() == WHOLE) { v.splice(a..a, [String::new(), WHOLE.into()]); b += 2; }
    let new: Vec<String> = defaults.lines().filter_map(step_of).filter(|s| !v[a..b].iter().filter_map(|l| week_step(l)).any(|t| t.text.eq_ignore_ascii_case(s))).map(|s| format!("- [ ] {s}")).collect();
    let last = (a..b).rev().find(|&i| !v[i].trim().is_empty()).unwrap_or(a);
    let gap = (!new.is_empty() && v[last].trim() == WHOLE).then(String::new);
    v.splice(last + 1..last + 1, gap.into_iter().chain(new));
}

/// Renames a step in the files of the weeks that are still open, with its tick. Without a new name its open line goes.
fn step_in_weeks(dir: &Path, old: &str, new: Option<&str>, today: NaiveDate) -> R<()> {
    use chrono::Datelike;
    let sunday = today + chrono::Days::new(6 - today.weekday().num_days_from_monday() as u64);
    for d in [sunday, sunday - chrono::Days::new(7)].into_iter().filter(|d| is_open(*d, today)) {
        let (p, _) = week_path(dir, &d.format("%Y-%m-%d").to_string())?;
        let text = read(&p)?;
        let mut v = lines(&text);
        let Some((a, b)) = section(&v, "Checklist") else { continue };
        let Some((i, t)) = (a..b).find_map(|i| week_step(&v[i]).filter(|t| t.text.eq_ignore_ascii_case(old.trim())).map(|t| (i, t))) else { continue };
        match new {
            Some(n) => { let indent = v[i][..v[i].len() - v[i].trim_start().len()].to_string(); v[i] = format!("{indent}- [{}] {n}", if t.done { "x" } else { " " }); }
            None if !t.done => { v.remove(i); }
            None => continue,
        }
        write_atomic(&p, &join(&v))?;
    }
    Ok(())
}

pub fn read_reset_in(dir: &Path, date: &str) -> R<Reset> { read_reset_at(dir, date, chrono::Local::now().date_naive()) }

fn read_reset_at(dir: &Path, date: &str, today: NaiveDate) -> R<Reset> {
    let (p, d) = week_path(dir, date)?;
    let text = read(&p)?;
    let mut r = Reset { mtime: mtime(&p), ..parse_reset(&defaults_in(dir)?, &text) };
    if let Some(own) = own_steps(&text).filter(|_| !is_open(d, today)) { r.checklist = own; }
    Ok(r)
}

/// All steps of a week, when its file holds them.
fn own_steps(week: &str) -> Option<Vec<Tick>> {
    let s = section_text(week, "Checklist");
    s.lines().any(|l| l.trim() == WHOLE).then(|| s.lines().filter_map(week_step).map(|t| Tick { text: t.text, done: t.done }).collect())
}

pub fn tick_in(dir: &Path, date: &str, name: &str, done: bool) -> R<()> { tick_at(dir, date, name, done, chrono::Local::now().date_naive()) }

fn tick_at(dir: &Path, date: &str, name: &str, done: bool, today: NaiveDate) -> R<()> {
    let (p, d) = week_path(dir, date)?;
    let text = read(&p)?;
    let defaults = defaults_in(dir)?;
    let list = own_steps(&text).filter(|_| !is_open(d, today)).unwrap_or_else(|| merge_checklist(&defaults, &text));
    let Some(step) = list.iter().find(|t| t.text.eq_ignore_ascii_case(name)) else { return Err(format!("No such step: {name}")) };
    let mut v = week_lines(&text, d);
    if is_open(d, today) { keep_steps(&mut v, &defaults); }
    let box_ = if done { "x" } else { " " };
    // Tick by line so hand-added steps and prose in the week file stay.
    let hit = section(&v, "Checklist").and_then(|(a, b)| (a..b).find(|&i| item(&v[i]).and_then(todo_line).is_some_and(|t| t.text.eq_ignore_ascii_case(name))));
    match (hit, section(&v, "Checklist")) {
        (Some(i), _) => {
            let indent = v[i][..v[i].len() - v[i].trim_start().len()].to_string();
            v[i] = format!("{indent}- [{box_}] {}", item(&v[i]).and_then(todo_line).map_or_else(|| step.text.clone(), |t| t.text));
        }
        (None, _) if !done => return Ok(()), // an unticked default step has no line to change
        (None, Some((a, b))) => {
            let at = (a..b).rev().find(|&i| !v[i].trim().is_empty()).map_or(a, |i| i + 1);
            v.splice(at..at, if at == a { vec![String::new(), format!("- [x] {}", step.text)] } else { vec![format!("- [x] {}", step.text)] });
        }
        (None, None) => put_section(&mut v, "Checklist", &format!("- [x] {}", step.text)),
    }
    write_atomic(&p, &join(&v))
}

pub fn save_reset_in(dir: &Path, date: &str, wins: &str, hard: &str, next: &str) -> R<()> {
    let (p, d) = week_path(dir, date)?;
    let text = read(&p)?;
    if text.is_empty() && [wins, hard, next].iter().all(|s| s.trim().is_empty()) { return Ok(()); }
    let mut v = week_lines(&text, d);
    for (h, s) in [("Wins", wins), ("What was hard", hard), ("Next week I want to", next)] { put_section(&mut v, h, s); }
    write_atomic(&p, &join(&v))
}

#[tauri::command(async)]
pub fn reset_read(date: String) -> R<Reset> { read_reset_in(&root(), &date) }

/// The page's next `since`. When the file changed before the tick, `since` stays: a text save must still meet that change.
#[tauri::command(async)]
pub fn reset_tick(date: String, name: String, done: bool, since: Option<u64>) -> R<u64> {
    let _saving = crate::notes::saving();
    reset_tick_in(&root(), &date, &name, done, since)
}

fn reset_tick_in(dir: &Path, date: &str, name: &str, done: bool, since: Option<u64>) -> R<u64> {
    let (p, _) = week_path(dir, date)?;
    let old = since.filter(|s| mtime(&p) > *s);
    tick_in(dir, date, name, done)?;
    Ok(old.unwrap_or_else(|| mtime(&p)))
}

#[tauri::command(async)]
pub fn reset_save(date: String, wins: String, hard: String, next: String, since: Option<u64>) -> R<u64> {
    let _saving = crate::notes::saving();
    let (p, _) = week_path(&root(), &date)?;
    check_since(&p, since)?;
    save_reset_in(&root(), &date, &wins, &hard, &next)?;
    Ok(mtime(&p))
}

#[tauri::command(async)]
pub fn reset_step_add(name: String) -> R<()> {
    let _saving = crate::notes::saving();
    let t = defaults_in(&root())?;
    write_atomic(&root().join("reset.md"), &step_add_in(&t, &name)?)
}

#[tauri::command(async)]
pub fn reset_step_rename(old: String, new: String) -> R<()> {
    let _saving = crate::notes::saving();
    rename_step(&root(), &old, &new, chrono::Local::now().date_naive())
}
/// When the open week cannot be written, the list goes back to how it was: an error says that nothing changed.
fn rename_step(d: &Path, old: &str, new: &str, today: NaiveDate) -> R<()> {
    let (p, was) = (d.join("reset.md"), defaults_in(d)?);
    let (now, name) = (step_rename_in(&was, old, new)?, step_text(new)?);
    write_atomic(&p, &now)?;
    step_in_weeks(d, old, Some(&name), today).inspect_err(|_| if fs::read_to_string(&p).is_ok_and(|t| t == now) { let _ = write_atomic(&p, &was); })
}

/// Returns the bin key, for Undo.
#[tauri::command(async)]
pub fn reset_step_remove(name: String) -> R<String> {
    let _saving = crate::notes::saving();
    let (p, t) = (root().join("reset.md"), defaults_in(&root())?);
    let key = crate::recycle::cut(&p, "deleted in Life OS Sunday reset", || write_atomic(&p, &step_remove_in(&t, &name)?))?;
    step_in_weeks(&root(), &name, None, chrono::Local::now().date_naive())?;
    Ok(key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reset_steps_are_added_renamed_and_removed_in_place() {
        let t = step_add_in(RESET_DEFAULT, " Water   the plants ").unwrap();
        assert!(t.ends_with("- Clear the inbox\n- Water the plants\n"), "{t}");
        assert!(t.starts_with("# Sunday reset\n\nOne step per line"), "the note stays");
        assert!(step_add_in(&t, "clear the INBOX").is_err());
        let t = step_rename_in(&t, "tidy for 15 minutes", "Tidy for 20 minutes").unwrap();
        assert!(t.contains("- Tidy for 20 minutes\n- Move loose notes"));
        assert!(step_rename_in(&t, "Clear the inbox", "Water the plants").is_err());
        let t = step_remove_in(&t, "Clear the inbox").unwrap();
        let r = parse_reset(&t, "");
        assert_eq!(r.steps.last().map(String::as_str), Some("Water the plants"));
        assert_eq!(r.steps.len(), 8);
        assert!(step_remove_in(&t, "Clear the inbox").is_err());
    }

    /// A fresh folder per test; the process id and a counter keep runs apart, and nothing is removed.
    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("life-os-mind-{name}-{}-{:?}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn one_unreadable_file_leaves_the_others_and_is_never_written_over() {
        let d = tmp("bad");
        for k in ["notes", "journal"] { fs::create_dir_all(d.join(k)).unwrap(); }
        fs::write(d.join("notes/Good.md"), "# Good\n\ntext\n").unwrap();
        fs::write(d.join("notes/Bad.md"), [0xff, 0xfe, 0x00, 0xd8]).unwrap();
        fs::write(d.join("journal/2026-12-22.md"), [0xff, 0xfe, 0x00, 0xd8]).unwrap();
        fs::write(d.join("journal/2026-12-23.md"), "# x\n\nFine day\n").unwrap();
        let n = notes_in(&d).unwrap();
        let bad = n.iter().find(|n| n.file == "Bad").unwrap();
        assert_eq!((n.len(), bad.body.as_str(), bad.mtime), (2, UNREADABLE, 0));
        assert!(save_note_in(&d, "Bad", "Bad", "typed", false).is_err());
        assert_eq!(fs::read(d.join("notes/Bad.md")).unwrap(), [0xff, 0xfe, 0x00, 0xd8]);
        let p = past_in(&d.join("journal"), None).unwrap();
        assert_eq!(p.iter().map(|p| p.first.as_str()).collect::<Vec<_>>(), ["Fine day", UNREADABLE]);
    }

    #[test]
    fn a_step_keeps_its_name_when_the_week_cannot_be_written() {
        let (d, today) = (tmp("stepback"), NaiveDate::from_ymd_opt(2026, 12, 22).unwrap());
        let week = week_path(&d, "2026-12-27").unwrap().0;
        fs::create_dir_all(week.parent().unwrap()).unwrap();
        fs::write(&week, [0xff, 0xfe, 0x00, 0xd8]).unwrap();
        let list = "# Sunday reset\n\n- Tidy for 15 minutes\n";
        fs::write(d.join("reset.md"), list).unwrap();
        assert!(rename_step(&d, "Tidy for 15 minutes", "Tidy more", today).is_err());
        assert_eq!(fs::read_to_string(d.join("reset.md")).unwrap(), list);
        fs::remove_file(&week).unwrap();
        rename_step(&d, "Tidy for 15 minutes", "Tidy more", today).unwrap();
        assert_eq!(fs::read_to_string(d.join("reset.md")).unwrap(), "# Sunday reset\n\n- Tidy more\n");
    }

    #[test]
    fn private_names_are_not_listed_and_no_title_hides_a_note() {
        let d = tmp("private");
        fs::create_dir_all(d.join("notes")).unwrap();
        fs::write(d.join("notes/_secret.md"), "# Secret\n\nx\n").unwrap();
        fs::write(d.join("notes/.hidden.md"), "x\n").unwrap();
        assert!(notes_in(&d).unwrap().is_empty());
        assert_eq!(save_note_in(&d, "", "_todo", "b", false).unwrap(), "todo");
        assert_eq!(save_note_in(&d, "", "__", "b", false).unwrap(), "Untitled");
        let mut t: Vec<String> = notes_in(&d).unwrap().into_iter().map(|n| n.title).collect();
        t.sort();
        assert_eq!(t, ["__", "_todo"], "the title stays as typed");
    }

    #[test]
    fn a_text_that_starts_with_pinned_keeps_that_line() {
        for (pinned, body) in [(false, "Pinned: yes\nmore"), (true, "Pinned: no"), (false, "pinned: true"), (true, "text")] {
            let n = parse_note("a", &render_note("A", pinned, body), "");
            assert_eq!((n.pinned, n.body.as_str()), (pinned, body));
        }
        assert_eq!(render_note("A", false, "text"), "# A\n\ntext\n");
        assert!(parse_note("a", "# A\nPinned: yes\n\nold file", "").pinned);
    }

    #[test]
    fn the_newest_note_comes_first_also_on_one_day() {
        let d = tmp("order");
        for (i, t) in ["B", "A", "C"].iter().enumerate() {
            save_note_in(&d, "", t, "x", false).unwrap();
            fs::File::options().write(true).open(d.join(format!("notes/{t}.md"))).unwrap().set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000 + i as u64)).unwrap();
        }
        assert_eq!(notes_in(&d).unwrap().iter().map(|n| n.title.as_str()).collect::<String>(), "CAB");
    }

    #[test]
    fn journal_round_trip_keeps_other_sections() {
        let t = render_entry("", "Saturday 19 December 2026", "Slow morning.\nTea.", &["Tea".into(), "".into(), "Sun".into()]);
        assert_eq!(t, "# Saturday 19 December 2026\n\nSlow morning.\nTea.\n\n## Grateful for\n\n1. Tea\n2.\n3. Sun\n");
        let e = parse_entry(&t);
        assert_eq!(e, Entry { text: "Slow morning.\nTea.".into(), grateful: vec!["Tea".into(), "".into(), "Sun".into()], mtime: 0 });
        let hand = format!("{t}\n## Mood\n\nCalm\n");
        let t2 = render_entry(&hand, "x", "New text", &["a".into(), "b".into(), "c".into()]);
        assert!(t2.starts_with("# Saturday 19 December 2026\n\nNew text\n\n## Grateful for\n\n1. a\n2. b\n3. c\n\n## Mood\n\nCalm\n"), "{t2}");
        // A 4th item and a hand-written line survive a save.
        let four = "# d\n\nx\n\n## Grateful for\n\nmy note\n1. a\n2. b\n3. c\n4. d\n";
        let t3 = render_entry(four, "d", "x", &["A".into(), "B".into(), "C".into()]);
        assert_eq!(t3, "# d\n\nx\n\n## Grateful for\n\nmy note\n1. A\n2. B\n3. C\n4. d\n");
        let t4 = render_entry("# d\n\n## Grateful for\n\nonly prose\n", "d", "", &["A".into(), "".into(), "".into()]);
        assert!(t4.contains("only prose") && t4.contains("1. A"), "{t4}");
        assert_eq!(parse_entry("").grateful.len(), 3);
        assert_eq!(parse_entry("just words\n").text, "just words"); // a hand-made file without a heading
    }

    #[test]
    fn stale_page_is_refused() {
        let d = tmp("since");
        let p = d.join("x.md");
        fs::write(&p, "a").unwrap();
        let m = mtime(&p);
        assert!(check_since(&p, Some(m)).is_ok() && check_since(&p, None).is_ok());
        assert_eq!(check_since(&p, Some(m - 5)).unwrap_err(), "Changed on disk. Reload to see it.");
        assert!(check_since(&d.join("none.md"), Some(0)).is_ok());
    }

    #[test]
    fn journal_list_and_blank_save() {
        let d = tmp("journal");
        let j = d.join("journal");
        assert_eq!(past_in(&j, None).unwrap(), vec![]);
        write_atomic(&j.join("2026-12-18.md"), &render_entry("", "t", "First line\nmore words here", &[])).unwrap();
        write_atomic(&j.join("2026-12-19.md"), &render_entry("", "t", "", &["x".into()])).unwrap();
        write_atomic(&j.join("2026-12-17.md"), &render_entry("", "t", "", &[])).unwrap(); // empty entry: not listed
        fs::write(j.join("notes.md"), "x").unwrap();
        let p = past_in(&j, None).unwrap();
        assert_eq!(p.iter().map(|x| (x.date.as_str(), x.first.as_str(), x.words)).collect::<Vec<_>>(), vec![("2026-12-19", "", 0), ("2026-12-18", "First line", 5)]);
        assert!(day("../x").is_err());
        assert_eq!(past_in(&j, Some(day("2026-12-19").unwrap())).unwrap().len(), 1);
    }

    #[test]
    fn a_day_is_found_by_its_words_and_by_its_date() {
        let j = tmp("find").join("journal");
        let put = |d: &str, text: &str, thanks: &str| write_atomic(&j.join(format!("{d}.md")), &render_entry("", "t", text, &[thanks.into()])).unwrap();
        put("2025-03-02", "Rain.\nA walk by the lake, then caf\u{e9} with a book.", "Tea");
        put("2025-03-09", "A slow day.", "The lake");
        put("2026-12-19", "Snow at the lake.", "");
        let got = |q: &str| find_in(&j, q).into_iter().map(|p| (p.date, p.first)).collect::<Vec<_>>();
        let is = |d: &str, l: &str| (d.to_string(), l.to_string());
        assert_eq!(got("LAKE"), [is("2026-12-19", "Snow at the lake."), is("2025-03-09", "The lake"), is("2025-03-02", "A walk by the lake, then caf\u{e9} with a book.")]);
        assert_eq!(got("cafe rain"), [is("2025-03-02", "Rain.")], "words from two lines, no accents");
        assert_eq!(got("march 2025"), [is("2025-03-09", "A slow day."), is("2025-03-02", "Rain.")]);
        assert_eq!(got("lake 2026").len(), 1);
        assert!(got("  ").is_empty() && got("grateful").is_empty(), "the heading is no word of the day");
    }

    #[test]
    fn notes_parse_render_and_pin() {
        let n = parse_note("Gifts", "# Gift ideas\n\nPinned: yes\n\nMum: scarf\n- book\n", "2026-12-19");
        assert_eq!((n.title.as_str(), n.pinned, n.body.as_str()), ("Gift ideas", true, "Mum: scarf\n- book"));
        assert_eq!(render_note("Gift  ideas", true, "Mum: scarf\n- book"), "# Gift ideas\n\nPinned: yes\n\nMum: scarf\n- book\n");
        let n = parse_note("Plain", "no heading\nPinned: yes\n", "");
        assert_eq!((n.title.as_str(), n.pinned, n.body.as_str()), ("Plain", false, "no heading\nPinned: yes"));
        let n = parse_note("A", "# A\n\nPinned: maybe\nbody", "");
        assert!(!n.pinned && n.body.starts_with("Pinned: maybe"));
        assert_eq!(parse_note("E", "", "").body, "");
    }

    #[test]
    fn notes_create_save_archive_stay_inside() {
        let d = tmp("notes");
        let a = save_note_in(&d, "", "Wi-Fi: house?", "pw", false).unwrap();
        assert_eq!(a, "Wi-Fi house");
        assert_eq!(save_note_in(&d, "", "Wi-Fi house", "", false).unwrap(), "Wi-Fi house 2");
        assert_eq!(save_note_in(&d, "", "", "x", false).unwrap(), "Untitled");
        assert_eq!(save_note_in(&d, "", "???", "x", false).unwrap(), "Untitled 2");
        save_note_in(&d, &a, "Wi-Fi house", "new pw", true).unwrap();
        let all = notes_in(&d).unwrap();
        assert_eq!(all.len(), 4);
        assert!(all.iter().any(|n| n.title == "???"));
        let n = all.iter().find(|n| n.file == a).unwrap();
        assert!(n.pinned && n.body == "new pw" && !n.modified.is_empty());
        archive_note_in(&d, &a).unwrap();
        assert_eq!(notes_in(&d).unwrap().len(), 3);
        assert!(d.join("notes").join("archive").join("Wi-Fi house.md").exists());
        // The name is free again, but never over the archived one.
        assert_eq!(save_note_in(&d, "", "Wi-Fi house", "", false).unwrap(), "Wi-Fi house 3");
        assert!(save_note_in(&d, "Gone", "t", "", false).is_err());
        for bad in ["../x", "..\\x", "a/b", "a:b", "..", ""] {
            assert!(note_path(&d, bad).is_err(), "{bad}");
            assert!(archive_note_in(&d, bad).is_err(), "{bad}");
        }
        assert_eq!(save_note_in(&d, "", "CON", "", false).unwrap(), "Goal CON");
    }

    #[test]
    fn reset_default_ticks_and_text_keep_hand_edits() {
        let d = tmp("reset");
        let r = read_reset_in(&d, "2026-12-20").unwrap();
        assert_eq!(r.checklist.len(), 8);
        assert!(d.join("reset.md").exists() && !d.join("reset").exists()); // reading makes the default list, not a week file
        tick_in(&d, "2026-12-20", "tidy for 15 minutes", true).unwrap();
        save_reset_in(&d, "2026-12-20", "Ran twice", "", "Rest").unwrap();
        let p = d.join("reset").join("2026-12-20.md");
        let hand = format!("{}\n## Mood\n\nOk\n", read(&p).unwrap().trim_end());
        fs::write(&p, hand).unwrap();
        tick_in(&d, "2026-12-20", "Clear the inbox", true).unwrap();
        save_reset_in(&d, "2026-12-20", "Ran three times", "Sleep", "Rest").unwrap();
        let t = read(&p).unwrap();
        assert!(t.starts_with("# Sunday reset, 20 December 2026\n\n## Checklist\n\n- [x] Tidy for 15 minutes"), "{t}");
        assert!(t.contains("## Mood\n\nOk\n"), "{t}");
        let r = read_reset_in(&d, "2026-12-20").unwrap();
        assert_eq!(r.checklist.iter().filter(|t| t.done).map(|t| t.text.as_str()).collect::<Vec<_>>(), vec!["Tidy for 15 minutes", "Clear the inbox"]);
        assert_eq!((r.wins.as_str(), r.hard.as_str(), r.next.as_str()), ("Ran three times", "Sleep", "Rest"));
        assert!(tick_in(&d, "2026-12-20", "Nope", true).is_err());
        assert!(read_reset_in(&d, "../2026").is_err());
        // A step the user removed from reset.md stays in a week where it was ticked, and unticked ones go away.
        fs::write(d.join("reset.md"), "- Clear the inbox\n- New step\n").unwrap();
        let r = read_reset_in(&d, "2026-12-20").unwrap();
        assert_eq!(r.checklist.iter().map(|t| (t.text.as_str(), t.done)).collect::<Vec<_>>(), vec![("Clear the inbox", true), ("New step", false), ("Tidy for 15 minutes", true)]);
        // Ticking by line keeps undone hand-added steps and prose in the Checklist section.
        fs::write(&p, "# w\n\n## Checklist\n\nmy own note\n- [ ] Hand step\n- [x] Clear the inbox\n").unwrap();
        tick_in(&d, "2026-12-20", "New step", true).unwrap();
        tick_in(&d, "2026-12-20", "Clear the inbox", false).unwrap();
        assert_eq!(read(&p).unwrap(), "# w\n\n## Checklist\n\nmy own note\n- [ ] Hand step\n- [ ] Clear the inbox\n- [x] New step\n");
        // Saving nothing for a new week makes no file.
        save_reset_in(&d, "2026-12-27", "", " ", "").unwrap();
        assert!(!d.join("reset").join("2026-12-27.md").exists());
    }

    #[test]
    fn a_week_keeps_its_own_steps_when_the_list_changes_later() {
        let d = tmp("reset-weeks");
        let on = |s: &str| super::day(s).unwrap();
        let all = |date: &str, today: &str| read_reset_at(&d, date, on(today)).unwrap().checklist.into_iter().map(|t| (t.text, t.done)).collect::<Vec<_>>();
        let own = |l: &[(&str, bool)]| l.iter().map(|(t, b)| (t.to_string(), *b)).collect::<Vec<_>>();
        fs::write(d.join("reset.md"), "- Tidy\n- Post\n").unwrap();
        tick_at(&d, "2026-12-20", "Tidy", true, on("2026-12-19")).unwrap();
        let p = d.join("reset").join("2026-12-20.md");
        assert_eq!(read(&p).unwrap(), "# Sunday reset, 20 December 2026\n\n## Checklist\n\nAll steps of this week, done or not.\n\n- [x] Tidy\n- [ ] Post\n");
        // A new name goes along with its tick, also on the Monday after.
        fs::write(d.join("reset.md"), "- Tidy more\n- Post\n").unwrap();
        step_in_weeks(&d, "tidy", Some("Tidy more"), on("2026-12-21")).unwrap();
        assert_eq!(all("2026-12-20", "2026-12-21"), own(&[("Tidy more", true), ("Post", false)]));
        tick_at(&d, "2026-12-20", "Post", true, on("2026-12-21")).unwrap();
        // Later changes of the list are for later weeks.
        fs::write(d.join("reset.md"), "- Other\n- New\n").unwrap();
        step_in_weeks(&d, "Post", Some("Other"), on("2026-12-22")).unwrap();
        assert_eq!(all("2026-12-20", "2026-12-22"), own(&[("Tidy more", true), ("Post", true)]));
        tick_at(&d, "2026-12-20", "Post", false, on("2026-12-22")).unwrap();
        assert_eq!(all("2026-12-20", "2026-12-22"), own(&[("Tidy more", true), ("Post", false)]));
        // An open step that is taken out goes from the open week too; a week with only ticks reads as before.
        tick_at(&d, "2026-12-27", "Other", true, on("2026-12-22")).unwrap();
        step_in_weeks(&d, "New", None, on("2026-12-22")).unwrap();
        assert_eq!(all("2026-12-27", "2027-01-05"), own(&[("Other", true)]));
        fs::write(d.join("reset/2026-12-13.md"), "## Checklist\n\n- [x] Other\n").unwrap();
        assert_eq!(all("2026-12-13", "2026-12-22"), own(&[("Other", true), ("New", false)]));
    }

    #[test]
    fn a_list_seen_before_still_shows_each_change() {
        let d = tmp("seen");
        fs::create_dir_all(d.join("notes")).unwrap();
        fs::create_dir_all(d.join("journal")).unwrap();
        let (n, j) = (d.join("notes/A.md"), d.join("journal/2026-12-18.md"));
        fs::write(&n, "# A\n\none\n").unwrap();
        fs::write(&j, "# Fri\n\nGood day.\n").unwrap();
        let look = || (notes_in(&d).unwrap().into_iter().map(|n| n.body).collect::<Vec<_>>(), past_in(&d.join("journal"), None).unwrap().into_iter().map(|p| p.first).collect::<Vec<_>>());
        assert_eq!(look(), (vec!["one".to_string()], vec!["Good day.".to_string()]));
        assert_eq!(look(), look());
        std::thread::sleep(std::time::Duration::from_millis(20));
        fs::write(&n, "# A\n\ntwo\n").unwrap(); // as long as before
        fs::write(&j, "# Fri\n\nGood dog.\n").unwrap();
        assert_eq!(look(), (vec!["two".to_string()], vec!["Good dog.".to_string()]));
        let day = |s: &str| super::day(s).unwrap();
        assert_eq!(written_in(&d.join("journal"), day("2026-12-19")), (1, false));
        assert_eq!(written_in(&d.join("journal"), day("2026-12-18")), (1, true));
        fs::remove_file(&n).unwrap();
        assert!(look().0.is_empty());
    }

    #[test]
    fn a_note_that_changes_while_it_is_read_is_not_saved_over() {
        let d = tmp("note-race");
        fs::create_dir_all(d.join("notes")).unwrap();
        let p = d.join("notes").join("A.md");
        fs::write(&p, "# A\n\none\n").unwrap();
        let listed = fs::read_dir(d.join("notes")).unwrap().next().unwrap().unwrap();
        fs::write(&p, "# A\n\ntwo\n").unwrap(); // the phone saves after the list and before the read
        fs::File::options().write(true).open(&p).unwrap().set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(5)).unwrap();
        let n = note_of(&listed).unwrap();
        assert!(check_since(&p, Some(n.mtime)).is_err(), "the page may hold the old words");
        assert_eq!(notes_in(&d).unwrap()[0].mtime, mtime(&p));
    }

    #[test]
    fn a_tick_does_not_hide_a_newer_edit() {
        let d = tmp("tick-since");
        let read_at = reset_tick_in(&d, "2026-12-20", "Clear the inbox", true, Some(0)).unwrap();
        let p = week_path(&d, "2026-12-20").unwrap().0;
        assert_eq!(read_at, mtime(&p));
        fs::File::options().write(true).open(&p).unwrap().set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(5)).unwrap(); // the phone saved its text
        assert_eq!(reset_tick_in(&d, "2026-12-20", "Clear the inbox", false, Some(read_at)).unwrap(), read_at);
        assert_eq!(reset_tick_in(&d, "2026-12-20", "Clear the inbox", true, None).unwrap(), mtime(&p));
    }

    #[test]
    fn heading_like_text_survives_journal_and_reset() {
        let text = "before\n## Not a section\n  ## indented\nafter";
        let t = render_entry("", "Sunday", text, &["a".into(), "".into(), "".into()]);
        assert_eq!(parse_entry(&t).text, text);
        let t2 = render_entry(&t, "Sunday", text, &["a".into(), "".into(), "".into()]);
        assert_eq!(t2, t, "a second save must not change the file");
        let d = tmp("reset-esc");
        save_reset_in(&d, "2026-12-20", "## Big win\nok", "## hard", "x").unwrap();
        save_reset_in(&d, "2026-12-20", "## Big win\nok", "## hard", "x").unwrap();
        let r = read_reset_in(&d, "2026-12-20").unwrap();
        assert_eq!((r.wins.as_str(), r.hard.as_str(), r.next.as_str()), ("## Big win\nok", "## hard", "x"));
    }
}

/// For fuzz.rs: what this module does with the text of a file.
#[cfg(test)]
pub(crate) fn shake(g: &mut crate::fuzz::Gen, t: &str) {
    let (w, x, d) = (g.word(), g.word(), g.day());
    let e = g.run("parse_entry", || parse_entry(t)); let Some(e) = e else { return };
    let new = g.run("render_entry", || render_entry(t, "Title", &e.text, &e.grateful)).unwrap_or_default();
    let back = parse_entry(&new);
    g.same("render_entry text", &back.text, &e.text);
    let one = |all: &[String]| all.iter().map(|l| clean(l)).collect::<Vec<_>>().join("\n");
    g.same("render_entry grateful", &one(&back.grateful), &one(&e.grateful));
    let n = g.run("parse_note", || parse_note("a", t, "2026-12-20"));
    if let Some(n) = n {
        let new = g.run("render_note", || render_note(&n.title, n.pinned, &n.body)).unwrap_or_default();
        let m = parse_note("a", &new, "2026-12-20");
        g.same("render_note", m.body.trim(), n.body.trim());
        g.same("render_note title", &m.title, &n.title);
    }
    g.run("past", || { let day = NaiveDate::from_ymd_opt(2026, 12, 20).unwrap(); drop(past(day, t)); });
    g.edit("step_add", t, 0, || step_add_in(t, &w));
    g.edit("step_rename", t, 1, || step_rename_in(t, &x, &w));
    g.edit("step_remove", t, 1, || step_remove_in(t, &x));
    g.run("reset", || { parse_reset(t, t); merge_checklist(t, t); own_steps(t); });
    g.run("week_path", || if let Ok((_, s)) = week_path(std::path::Path::new("x"), &d) { is_open(s, NaiveDate::from_ymd_opt(2026, 12, 20).unwrap()); });
}
