//! Life pages, plain Markdown in OneDrive\01_Personal\Life OS:
//!   people.md            `- Mum · Family · born 1965-12-28 · seen 2026-12-16 · gift: cashmere scarf`; the second part is the tag. The app
//!                        changes the name, the tag and the birthday
//!   people\<Name>.md     `# Mum`, then a free note, then `## Gift ideas` with a checklist, ticked when given. A `gift:` in the line of the
//!                        person is the first idea; it moves into the checklist with the first change to it
//!   trips\<Name>.md      `# Lisbon long weekend`, `From: 2027-01-06`, `To: 2027-01-09`, `## Packing` checklist, `## Plan` text,
//!                        `## Bring back` checklist (what has to come home again), `Place: Lisbon` (the town that Claude plans for),
//!                        `## Days` checklist: `- [ ] 2027-05-10 10:00-11:30 · Swim · at Carcavelos · why · tip: Bring water · https://...`
//!   trips\archive\       trips put away; never read again, never deleted
//!   lists\<Name>.md      a title, optional `Pinned: yes`, and a checklist, one file per list
//! Every write changes only the lines it is about; hand edits elsewhere stay.

use crate::home::{add_to_section, clean, edit, edit_line, entries, join, line_back, lines, remove_at, replace_line, segments, set_key, set_title, ymd, R};
use crate::notes::{check_since, esc, hidden, item, mtime, read, read_since, root, todo_line, unesc, write_atomic, UNREADABLE};
use crate::plan::{file_stem, set_done, set_item, Item};
use crate::{mind, wellbeing::clear_ticked};
use chrono::{Datelike, NaiveDate};
use serde::Serialize;
use std::{fs, path::{Path, PathBuf}};

// ---- People ----

const PEOPLE_START: &str = "# People\n\nOne person per line, as `- Mum · Family · born 1965-12-28 · seen 2026-12-16 · gift: cashmere scarf`.\nA birthday without a year is `born 12-28`. Life OS shows each one in the calendar.\n\n";

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Person { pub line: usize, pub raw: String, pub name: String, pub relation: String, pub born: String, pub seen: String, pub gift: String, pub note: String, /** ideas for gifts, ticked when given */ pub gifts: Vec<Gift>, /** the time of the note file, for its save */ pub at: u64 }

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Gift { pub text: String, pub done: bool }

/// `1965-12-28` or `12-28` as typed; anything else is None.
fn born_ok(s: &str) -> Option<String> {
    let s = s.trim();
    if let Some(d) = ymd(s) { return Some(d.format("%Y-%m-%d").to_string()); }
    let d = NaiveDate::parse_from_str(&format!("2000-{s}"), "%Y-%m-%d").ok()?; // 2000 is a leap year, so 02-29 passes
    Some(d.format("%m-%d").to_string())
}

/// The text after a case-insensitive `prefix` (all ASCII), else None.
pub(crate) fn after<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    s.get(..prefix.len()).filter(|h| h.eq_ignore_ascii_case(prefix)).map(|_| &s[prefix.len()..])
}

pub fn parse_people(text: &str) -> Vec<Person> {
    entries(text).into_iter().filter_map(|e| {
        let seg = segments(&e.text);
        let mut p = Person { line: e.line, raw: e.raw, name: seg.first()?.to_string(), relation: String::new(), born: String::new(), seen: String::new(), gift: String::new(), note: String::new(), gifts: vec![], at: 0 };
        for s in &seg[1..] {
            if let Some(v) = after(s, "born ") { p.born = born_ok(v).unwrap_or_default(); }
            else if let Some(v) = after(s, "seen ") { p.seen = ymd(v.trim()).map(|d| d.format("%Y-%m-%d").to_string()).unwrap_or_default(); }
            else if let Some(v) = after(s, "gift:").or_else(|| after(s, "gifts:")) { p.gift = v.trim().to_string(); }
            else if p.relation.is_empty() { p.relation = s.to_string(); }
        }
        Some(p)
    }).collect()
}

fn person_line(name: &str, relation: &str, born: &str) -> R<String> {
    let name = clean(name);
    if name.is_empty() { return Err("Give the person a name".into()); }
    let mut out = name;
    let relation = clean(relation);
    if !relation.is_empty() { out = format!("{out} · {relation}"); }
    if !born.trim().is_empty() { out = format!("{out} · born {}", born_ok(born).ok_or(format!("Bad birthday: {born}"))?); }
    Ok(out)
}

/// The new name and birthday, "" for none. Every other part of the line stays as it is, in its place.
pub fn set_person(text: &str, line: usize, raw: &str, name: &str, born: &str) -> R<String> {
    let new = person_line(name, "", born)?;
    let mut new = segments(&new).into_iter().map(String::from);
    let mut seg: Vec<String> = segments(item(raw).ok_or("Not a list item")?).iter().map(|s| s.to_string()).collect();
    if seg.is_empty() { return Err("Not a list item".into()); }
    // Segment 0 is the name: a person called "Born Free" or "Gifty" keeps it.
    seg[0] = new.next().unwrap_or_default();
    let at = seg.iter().skip(1).position(|s| after(s, "born ").is_some()).map(|i| i + 1);
    match (at, new.next()) {
        (Some(i), Some(b)) => seg[i] = b,
        (Some(i), None) => { seg.remove(i); }
        // After the tag, if there is one.
        (None, Some(b)) => seg.insert(if seg.get(1).is_some_and(|s| !["seen ", "gift:", "gifts:"].iter().any(|k| after(s, k).is_some())) { 2 } else { 1 }, b),
        (None, None) => {}
    }
    replace_line(text, line, raw, &seg.join(" · "))
}

/// The new tag, "" for none, right after the name. Every other part stays.
pub fn set_tag(text: &str, line: usize, raw: &str, tag: &str) -> R<String> {
    let tag = clean(tag);
    // One that reads as another part would be lost with the next look.
    if ["born ", "seen ", "gift:", "gifts:"].iter().any(|k| after(&tag, k).is_some()) { return Err("Use another word for the tag.".into()); }
    let mut seg: Vec<String> = segments(item(raw).ok_or("Not a list item")?).iter().map(|s| s.to_string()).collect();
    if seg.is_empty() { return Err("Not a list item".into()); }
    let at = seg.iter().skip(1).position(|s| !["born ", "seen ", "gift:", "gifts:"].iter().any(|k| after(s, k).is_some())).map(|i| i + 1);
    match at { Some(i) if tag.is_empty() => { seg.remove(i); } Some(i) => seg[i] = tag, None if tag.is_empty() => {} None => seg.insert(1, tag) }
    replace_line(text, line, raw, &seg.join(" · "))
}

/// The next time a birthday comes round, today counts. 29 February falls on the 28th in other years.
pub(crate) fn next_birthday(born: &str, today: NaiveDate) -> Option<NaiveDate> {
    let md = born.get(born.len().checked_sub(5)?..)?;
    (today.year()..=today.year() + 1).filter_map(|y| ymd(&format!("{y}-{md}")).or(NaiveDate::from_ymd_opt(y, 2, 28).filter(|_| md == "02-29"))).find(|d| *d >= today)
}

/// people.md with a birthday in it: on the line of that person, or on a new line for someone new, with a tag if there is one.
/// Gives the birthday before ("" for none), the one after, the name as the file has it, and the text.
pub(crate) fn with_birthday(text: &str, name: &str, born: &str, relation: &str) -> R<(String, String, String, String)> {
    let born = born_ok(born).ok_or("The birthday must be YYYY-MM-DD, or MM-DD when the year is not known")?;
    if ymd(&born).is_some_and(|d| d > chrono::Local::now().date_naive()) { return Err("That day is still to come. Give the year of birth, or only MM-DD.".into()); }
    let text = if text.trim().is_empty() { PEOPLE_START } else { text };
    let name = clean(name);
    let mine: Vec<Person> = parse_people(text).into_iter().filter(|p| same_note(&p.name, &name)).collect();
    match &mine[..] {
        [] => Ok((String::new(), born.clone(), name.clone(), crate::plan::add_item(text, &format!("- {}", person_line(&name, relation, &born)?), true))),
        [p] => {
            // A new day alone does not take away a year that is known.
            let year = p.born.get(..5).filter(|_| p.born.len() == 10 && born.len() == 5).unwrap_or("");
            let born = born_ok(&format!("{year}{born}")).unwrap_or(born);
            if born == p.born { return Err("It was already there, so nothing changed.".into()); }
            Ok((p.born.clone(), born.clone(), p.name.clone(), set_person(text, p.line, &p.raw, &p.name, &born)?))
        }
        _ => Err(format!("{name} is in people.md more than once. Ask which one.")),
    }
}

/// A birthday from the form: on the line of that person when it has none yet, else on a new line.
fn add_birthday(text: &str, name: &str, born: &str) -> R<String> {
    let name = clean(name);
    if name.is_empty() { return Err("Give the person a name".into()); }
    if let Some(p) = parse_people(text).iter().find(|p| same_note(&p.name, &name) && !p.born.is_empty()) { return Err(format!("There is already a birthday of {}. Use another name.", p.name)); }
    Ok(with_birthday(text, &name, born, "")?.3)
}

// ---- Person notes ----

/// The note file of a person. Two names that give one file name are one note, so a new name refuses the second.
fn note_path(dir: &Path, name: &str) -> R<PathBuf> {
    let stem = file_stem(name);
    if stem.is_empty() { return Err("Give the person a name".into()); }
    Ok(dir.join("people").join(format!("{stem}.md")))
}

const GIFTS: &str = "## Gift ideas";
fn is_gifts(l: &str) -> bool { l.trim_end().eq_ignore_ascii_case(GIFTS) }

/// The lines of a note file without its title, and where its gifts stand in them: the heading and the list right under it. What comes
/// after the list is the note again.
fn note_parts(text: &str) -> (Vec<String>, Option<std::ops::Range<usize>>) {
    let body = match text.strip_prefix("# ") { Some(t) => t.split_once('\n').map_or("", |x| x.1), None => text };
    let v = lines(body);
    let at = v.iter().position(|l| is_gifts(l)).map(|s| s..s + 1 + v[s + 1..].iter().position(|l| !l.trim().is_empty() && item(l).is_none()).unwrap_or(v.len() - s - 1));
    (v, at)
}

/// The note without the gifts. A line among them with a box of another kind, as `- [~] maybe`, is no gift: it goes to the note and is not lost.
fn note_text(text: &str) -> String {
    let (mut v, at) = note_parts(text);
    if let Some(at) = at {
        let other: Vec<String> = v[at.start + 1..at.end].iter().filter(|l| item(l).is_some_and(|t| !matches!(t.trim(), "[ ]" | "[x]" | "[X]") && todo_line(t).is_none())).cloned().collect();
        v.splice(at, other);
    }
    // A line he typed that looks like the heading of the gifts has a space in front in the file.
    v.iter().map(|l| if is_gifts(l.trim_start()) { l.trim_start() } else { l }).collect::<Vec<_>>().join("\n").trim_matches('\n').trim_end().to_string()
}

fn gifts_of(text: &str) -> Vec<Gift> {
    let (v, at) = note_parts(text);
    v[at.unwrap_or(0..0)].iter().filter_map(|l| todo_line(item(l)?)).filter(|t| !t.text.is_empty()).map(|t| Gift { text: t.text, done: t.done }).collect()
}

fn note_file(name: &str, note: &str, gifts: &[Gift]) -> String {
    let note: Vec<String> = note.replace("\r\n", "\n").lines().map(|l| if is_gifts(l) { format!(" {l}") } else { l.to_string() }).collect();
    let (note, mut out) = (note.join("\n"), format!("# {}\n", clean(name)));
    if !note.trim().is_empty() { out += &format!("\n{}\n", note.trim_end()); }
    if !gifts.is_empty() { out += &format!("\n{GIFTS}\n\n{}", gifts.iter().map(|g| format!("- [{}] {}\n", if g.done { "x" } else { " " }, g.text)).collect::<String>()); }
    out
}

fn same_note(a: &str, b: &str) -> bool { file_stem(a).to_lowercase() == file_stem(b).to_lowercase() }

/// Refuses a name whose note another person already has.
fn name_free(text: &str, name: &str, line: Option<usize>) -> R<()> {
    let name = clean(name);
    match parse_people(text).iter().find(|p| Some(p.line) != line && same_note(&p.name, &name)) {
        Some(p) => Err(format!("{} is on the list already. Use another name.", p.name)),
        None => Ok(()),
    }
}

fn people_in(dir: &Path) -> R<Vec<Person>> {
    let mut out = parse_people(&read(&dir.join("people.md"))?);
    for p in &mut out {
        let Ok(f) = note_path(dir, &p.name) else { continue };
        match read_since(&f) { Ok((t, at)) => (p.note, p.gifts, p.at) = (note_text(&t), gifts_of(&t), at), Err(_) => p.note = UNREADABLE.into() }
        if !p.gift.is_empty() && !p.gifts.iter().any(|g| g.text == p.gift) { p.gifts.insert(0, Gift { text: p.gift.clone(), done: false }); }
    }
    Ok(out)
}

/// Edits the line and, on a new name, moves the note with it. Gives the line as it is now.
fn rename_in(dir: &Path, line: usize, raw: &str, name: &str, born: &str) -> R<String> {
    let path = dir.join("people.md");
    let text = read(&path)?;
    let old = item(raw).and_then(|t| segments(t).first().map(|s| s.to_string())).ok_or("Not a list item")?;
    let new = clean(name);
    let mut moved = None;
    if old != new && !new.is_empty() {
        if !same_note(&old, &new) { name_free(&text, &new, Some(line))?; }
        let (from, to) = (note_path(dir, &old), note_path(dir, &new)?);
        // A person written twice by hand shares one note: it stays with the other.
        let shared = parse_people(&text).iter().any(|p| p.line != line && same_note(&p.name, &old));
        if let Ok(from) = from && from.is_file() && !shared {
            if to.exists() && !same_note(&old, &new) { return Err(format!("There is already a note for {new}")); }
            fs::rename(&from, &to).map_err(|e| format!("Could not move the note: {e}"))?;
            moved = Some((from, to));
        }
    }
    let done = edit_line(&path, PEOPLE_START, line, |t| set_person(t, line, raw, name, born));
    if done.is_err() && let Some((from, to)) = moved { let _ = fs::rename(&to, &from); }
    done
}

/// Saves the note and keeps the gifts under it. Gives the time of the file.
fn save_note_in(dir: &Path, name: &str, text: &str, since: Option<u64>) -> R<u64> {
    let f = note_path(dir, name)?;
    check_since(&f, since)?;
    let was = read(&f)?; // what cannot be read is not written over
    if note_text(&was) == text.replace("\r\n", "\n").trim_matches('\n').trim_end() { return Ok(mtime(&f)); }
    write_atomic(&f, &note_file(name, text, &gifts_of(&was)))?;
    Ok(mtime(&f))
}

/// Changes the gifts of a person. An idea that still stands in the line of people.md comes along: into the note first, then out of the line.
fn change_gifts(dir: &Path, name: &str, change: impl FnOnce(&mut Vec<Gift>) -> R<()>) -> R<()> {
    let (f, path) = (note_path(dir, name)?, dir.join("people.md"));
    let (text, people) = (read(&f)?, read(&path)?);
    let who = parse_people(&people).into_iter().find(|p| same_note(&p.name, name)).ok_or("That person is not in the list any more")?;
    let mut all = gifts_of(&text);
    if !who.gift.is_empty() && !all.iter().any(|g| g.text == who.gift) { all.insert(0, Gift { text: who.gift.clone(), done: false }); }
    change(&mut all)?;
    write_atomic(&f, &note_file(&who.name, &note_text(&text), &all))?;
    if who.gift.is_empty() { return Ok(()); }
    edit(&path, PEOPLE_START, |t| {
        let seg = segments(item(&who.raw).ok_or("Not a list item")?);
        let rest: Vec<&str> = seg.iter().enumerate().filter(|(i, s)| *i == 0 || !["gift:", "gifts:"].iter().any(|k| after(s, k).is_some())).map(|x| *x.1).collect();
        replace_line(t, who.line, &who.raw, &rest.join(" · "))
    })
}

fn gift_name(text: &str) -> R<String> { let t = clean(text); if t.is_empty() { Err("Write what the gift is".into()) } else { Ok(t) } }
fn gift_at(all: &[Gift], text: &str) -> R<usize> { all.iter().position(|g| g.text == text).ok_or("Changed on disk. Reload to see it.".into()) }

fn add_gift(dir: &Path, name: &str, text: &str, done: bool, at: Option<usize>) -> R<()> {
    let new = gift_name(text)?;
    change_gifts(dir, name, |all| {
        if all.iter().any(|g| g.text.to_lowercase() == new.to_lowercase()) { return Err(format!("{new} is on the list already.")); }
        all.insert(at.unwrap_or(all.len()).min(all.len()), Gift { text: new, done });
        Ok(())
    })
}

/// `new` and `done` say only what changes.
fn set_gift(dir: &Path, name: &str, text: &str, new: Option<&str>, done: Option<bool>) -> R<()> {
    change_gifts(dir, name, |all| {
        let at = gift_at(all, text)?;
        if let Some(n) = new {
            let n = gift_name(n)?;
            if all.iter().enumerate().any(|(i, g)| i != at && g.text.to_lowercase() == n.to_lowercase()) { return Err(format!("{n} is on the list already.")); }
            all[at].text = n;
        }
        if let Some(d) = done { all[at].done = d; }
        Ok(())
    })
}

/// The name as people.md has it. Somebody new gets a line there.
fn known_in(dir: &Path, name: &str) -> R<String> {
    let name = clean(name);
    if note_path(dir, &name).is_err() { return Err("Give the person a name".into()); }
    let path = dir.join("people.md");
    if let Some(p) = parse_people(&read(&path)?).into_iter().find(|p| same_note(&p.name, &name)) { return Ok(p.name); }
    edit(&path, PEOPLE_START, |t| Ok(crate::plan::add_item(t, &format!("- {name}"), true)))?;
    Ok(name)
}
pub(crate) fn known_as(name: &str) -> R<String> { let _saving = crate::notes::saving(); known_in(&root(), name) }

/// The line and its note go to the bin together. Returns their keys for Undo.
fn remove_in(od: &Path, dir: &Path, line: usize, raw: &str, day: &str, time: &str) -> R<Vec<String>> {
    let path = dir.join("people.md");
    let why = "deleted in Life OS birthdays";
    let name = item(raw).and_then(|t| segments(t).first().map(|s| s.to_string())).ok_or("Not a list item")?;
    let before = read(&path)?;
    let after = remove_at(&before, line, raw)?;
    let shared = parse_people(&after).iter().any(|p| same_note(&p.name, &name));
    // The note goes first: when OneDrive holds it, the person stays too.
    let note = match note_path(dir, &name) { Ok(f) if f.is_file() && !shared => Some(crate::library::trash_move(od, dir, &f, day, time, why)?), _ => None };
    let line = write_atomic(&path, &after).and_then(|()| crate::recycle::keep_lines(od, &path, &before, &after, day, time, why).inspect_err(|_| { let _ = write_atomic(&path, &before); }));
    let line = line.inspect_err(|_| if let Some(k) = &note { let _ = crate::recycle::restore_in(od, k, day, time); })?;
    Ok(std::iter::once(line).chain(note).collect())
}

// ---- Trips and lists ----

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Trip { pub file: String, pub name: String, pub from: String, pub to: String, pub packing: Vec<Item>, pub back: Vec<Item>, pub plan: String, pub mtime: u64, /** the first of `places`, or empty */ pub place: String, /** the towns of the trip */ pub places: Vec<String>, /** what to do, in the order of the days */ pub steps: Vec<Step> }

/// One thing to do on a trip. `day` and the times are empty when they are not set.
#[derive(Serialize, serde::Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Step { pub line: usize, pub raw: String, pub done: bool, pub day: String, pub start: String, pub end: String, pub title: String, pub place: String, pub why: String, pub tip: String, pub link: String }

/// "8:00" as "08:00". Empty for what is no time.
fn clock(s: &str) -> String { chrono::NaiveTime::parse_from_str(s.trim(), "%H:%M").map(|t| t.format("%H:%M").to_string()).unwrap_or_default() }

impl Step {
    /// Each part as the file can hold it.
    pub(crate) fn tidy(self) -> Step {
        let start = clock(&self.start);
        let link = self.link.trim();
        Step {
            day: ymd(self.day.trim()).map(|d| d.to_string()).unwrap_or_default(), end: if start.is_empty() { String::new() } else { clock(&self.end) }, start,
            title: clean(&self.title), place: clean(&self.place), why: clean(&self.why), tip: clean(&self.tip),
            link: if link.starts_with("https://") && !link.contains(char::is_whitespace) && !link.contains('·') { link.into() } else { String::new() }, ..self
        }
    }
    fn read(e: &crate::home::Entry) -> Option<Step> {
        let t = todo_line(&e.text)?;
        let mut seg = segments(&t.text).into_iter().peekable();
        let mut s = Step { line: e.line, raw: e.raw.clone(), done: t.done, ..Step::default() };
        // "2027-01-10 18:00-19:30" is the first part, or the start of a line that a hand wrote.
        let first = seg.next()?;
        let (when, mut rest) = first.split_once(' ').unwrap_or((first, ""));
        if let Some(d) = ymd(when) {
            s.day = d.to_string();
            let (time, more) = rest.split_once(' ').unwrap_or((rest, ""));
            let (a, b) = time.split_once('-').unwrap_or((time, ""));
            if !clock(a).is_empty() { (s.start, s.end, rest) = (clock(a), clock(b), more); }
        } else { rest = first; }
        s.title = if rest.trim().is_empty() { seg.next().unwrap_or("").into() } else { rest.trim().into() };
        for p in seg {
            let slot = if let Some(x) = p.strip_prefix("at ").filter(|_| s.place.is_empty()) { s.place = x.trim().into(); continue }
                else if let Some(x) = p.strip_prefix("tip: ").filter(|_| s.tip.is_empty()) { s.tip = x.trim().into(); continue }
                else if p.starts_with("https://") && s.link.is_empty() { &mut s.link } else { &mut s.why };
            if !slot.is_empty() { slot.push_str(" - "); }
            slot.push_str(p);
        }
        (!s.title.is_empty()).then_some(s)
    }
    fn write(&self) -> R<String> {
        let s = self.clone().tidy();
        if s.title.is_empty() { return Err("Say what it is".into()); }
        let when = [s.day.clone(), if s.day.is_empty() { String::new() } else if s.end.is_empty() { s.start.clone() } else { format!("{}-{}", s.start, s.end) }].join(" ");
        let with = |mark: &str, v: &str| if v.is_empty() { String::new() } else { format!("{mark}{v}") };
        let all = [when.trim().to_string(), s.title.clone(), with("at ", &s.place), s.why.clone(), with("tip: ", &s.tip), s.link.clone()];
        Ok(format!("[{}] {}", if s.done { "x" } else { " " }, all.iter().filter(|x| !x.is_empty()).map(String::as_str).collect::<Vec<_>>().join(" · ")))
    }
}

const STEPS: &str = "Days";

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct List { pub file: String, pub name: String, pub pinned: bool, pub items: Vec<Item>, pub mtime: u64 }

fn check_item(e: &crate::home::Entry) -> Option<Item> {
    let t = todo_line(&e.text).filter(|t| !t.text.is_empty())?;
    Some(Item { line: e.line, raw: e.raw.clone(), text: t.text, done: t.done, date: None, treat: None })
}

fn heading_of(text: &str) -> Option<String> { text.lines().find_map(|l| l.strip_prefix("# ")).map(|t| t.trim().to_string()).filter(|t| !t.is_empty()) }

fn stem_of(file: &str) -> String { file.rsplit('/').next().unwrap_or("").trim_end_matches(".md").to_string() }

fn is_plan(l: &str) -> bool { l.strip_prefix("## ").is_some_and(|h| h.trim().eq_ignore_ascii_case("plan")) }

fn plan_text(text: &str) -> String {
    let v = lines(text);
    let Some(s) = v.iter().position(|l| is_plan(l)) else { return String::new() };
    let end = v[s + 1..].iter().position(|l| l.starts_with("## ")).map_or(v.len(), |i| s + 1 + i);
    unesc(v[s + 1..end].join("\n").trim())
}

pub fn parse_trip(file: &str, text: &str) -> Trip {
    let mut t = Trip { file: file.into(), name: heading_of(text).unwrap_or_else(|| stem_of(file)), from: String::new(), to: String::new(), packing: vec![], back: vec![], plan: plan_text(text), mtime: 0, place: String::new(), places: vec![], steps: vec![] };
    for l in text.lines().take_while(|l| !l.starts_with("## ")) {
        if let Some((k, v)) = l.split_once(':') {
            if k.trim().eq_ignore_ascii_case("place") && t.places.is_empty() { t.places = segments(v).into_iter().map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect(); continue; }
            let d = ymd(v.trim()).map(|d| d.format("%Y-%m-%d").to_string()).unwrap_or_default();
            match k.trim().to_lowercase().as_str() { "from" if t.from.is_empty() => t.from = d, "to" if t.to.is_empty() => t.to = d, _ => {} }
        }
    }
    t.place = t.places.first().cloned().unwrap_or_default();
    if t.to.is_empty() { t.to = t.from.clone(); }
    let all = entries(text);
    let under = |heading: &str| all.iter().filter(|e| e.section.eq_ignore_ascii_case(heading)).filter_map(check_item).collect();
    (t.packing, t.back) = (under("packing"), under("bring back"));
    t.steps = all.iter().filter(|e| e.section.eq_ignore_ascii_case(STEPS)).filter_map(Step::read).collect();
    // What has no day yet goes last, and what has no hour stands at the start of its day.
    t.steps.sort_by(|a, b| (a.day.is_empty(), &a.day, &a.start).cmp(&(b.day.is_empty(), &b.day, &b.start)));
    t
}

/// Adds things to `## Bring back`, each unticked. One that is on the list already stays as it is.
pub fn add_back(text: &str, things: &[String]) -> String {
    let mut have: std::collections::HashSet<String> = parse_trip("", text).back.iter().map(|i| i.text.to_lowercase()).collect();
    things.iter().map(|s| clean(s)).filter(|s| !s.is_empty() && have.insert(s.to_lowercase()))
        .fold(text.to_string(), |text, s| add_to_section(&text, "Bring back", &format!("- [ ] {s}")))
}

/// Replaces the body of `## Plan` (adds the section if missing); everything else stays.
pub fn set_plan(text: &str, plan: &str) -> String {
    let mut v = lines(text);
    let body: Vec<String> = esc(plan.trim()).lines().map(|l| l.trim_end().to_string()).collect();
    match v.iter().position(|l| is_plan(l)) {
        Some(s) => {
            let end = v[s + 1..].iter().position(|l| l.starts_with("## ")).map_or(v.len(), |i| s + 1 + i);
            let mut new = vec![String::new()];
            new.extend(body);
            if end < v.len() { new.push(String::new()); }
            v.splice(s + 1..end, new).for_each(drop);
        }
        None => {
            while v.last().is_some_and(|l| l.trim().is_empty()) { v.pop(); }
            v.extend([String::new(), "## Plan".into(), String::new()]);
            v.extend(body);
        }
    }
    join(&v)
}

/// A `trips/<stem>.md` or `lists/<stem>.md` path that stays inside the data folder; also says if it is a trip.
fn md_path(dir: &Path, file: &str) -> R<(PathBuf, bool)> {
    let (kind, stem) = file.strip_suffix(".md").and_then(|f| f.split_once('/')).ok_or(format!("Unknown file: {file}"))?;
    if !["trips", "lists"].contains(&kind) || stem.trim_matches('.').trim().is_empty() || stem.chars().any(|c| "<>:\"/\\|?*".contains(c) || c.is_control()) {
        return Err(format!("Unknown file: {file}"));
    }
    Ok((dir.join(kind).join(format!("{stem}.md")), kind == "trips"))
}

/// Every file of a folder: its name, its text and the `since` of that text.
fn md_files(dir: &Path, kind: &str) -> R<Vec<(String, String, u64)>> {
    let Ok(rd) = fs::read_dir(dir.join(kind)) else { return Ok(vec![]) };
    let mut out = vec![];
    for e in rd.flatten() {
        let p = e.path();
        if p.extension().is_some_and(|x| x == "md") && p.is_file() {
            let stem = p.file_stem().unwrap_or_default().to_string_lossy().to_string();
            if hidden(&stem) { continue; }
            let (text, at) = read_since(&p).unwrap_or_else(|_| (if kind == "lists" { format!("- {UNREADABLE}\n") } else { format!("## Plan\n\n{UNREADABLE}\n") }, 0));
            out.push((format!("{kind}/{stem}.md"), text, at));
        }
    }
    Ok(out)
}

pub fn read_trips_in(dir: &Path) -> R<Vec<Trip>> {
    let mut out: Vec<Trip> = md_files(dir, "trips")?.iter().map(|(f, t, at)| Trip { mtime: *at, ..parse_trip(f, t) }).collect();
    out.sort_by(|a, b| (a.from.is_empty(), &a.from, &a.name).cmp(&(b.from.is_empty(), &b.from, &b.name)));
    Ok(out)
}

pub fn read_lists_in(dir: &Path) -> R<Vec<List>> {
    let mut out: Vec<List> = md_files(dir, "lists")?.into_iter().map(|(file, t, mtime)| {
        let items = entries(&t).iter().filter_map(check_item).collect();
        List { name: heading_of(&t).unwrap_or_else(|| stem_of(&file)), pinned: mind::parse_note("", &t, "").pinned, file, items, mtime }
    }).collect();
    out.sort_by_key(|l| l.name.to_lowercase());
    Ok(out)
}

/// A new file named after `title`, never over another (the archive counts too). Returns `kind/<name>.md`.
fn create_in(dir: &Path, kind: &str, title: &str, body: impl FnOnce(&str) -> String) -> R<String> {
    let title = clean(title);
    let stem = file_stem(&title).trim_start_matches(['_', '.', ' ']).to_string(); // `_` would hide it
    if stem.is_empty() { return Err("Give it a name".into()); }
    let (mut name, mut n) = (stem.clone(), 1);
    while dir.join(kind).join(format!("{name}.md")).exists() || dir.join(kind).join("archive").join(format!("{name}.md")).exists() {
        n += 1;
        name = format!("{stem} {n}");
    }
    write_atomic(&dir.join(kind).join(format!("{name}.md")), &body(&title))?;
    Ok(format!("{kind}/{name}.md"))
}

/// Both dates as they go in the file, or none. A trip with one date is one day long.
fn trip_dates(from: &str, to: &str) -> R<Option<(String, String)>> {
    let f = if from.is_empty() { None } else { Some(ymd(from).ok_or(format!("Bad date: {from}"))?) };
    let t = if to.is_empty() { f } else { Some(ymd(to).ok_or(format!("Bad date: {to}"))?) };
    match (f, t) {
        (Some(f), Some(t)) if t < f => Err("The trip ends before it starts".into()),
        (Some(f), Some(t)) => Ok(Some((f.to_string(), t.to_string()))),
        (None, Some(_)) => Err("Pick the day it starts too".into()),
        _ => Ok(None),
    }
}

/// A new name and new dates. The file keeps its own name, so nothing that points at it breaks.
fn set_trip(file: &str, text: &str, name: &str, from: &str, to: &str) -> R<String> {
    let name = clean(name);
    if name.is_empty() { return Err("Give the trip a name".into()); }
    let now = parse_trip(file, text);
    let dates = trip_dates(from, to)?;
    let mut out = if name == clean(&now.name) { text.to_string() } else { set_title(text, &name) };
    let (from, to) = dates.unwrap_or_default();
    if (&from, &to) != (&now.from, &now.to) {
        for (key, value) in [("From", &from), ("To", &to)] { out = set_key(&out, &["From", "To"], key, value, |v| ymd(v).is_some()); }
    }
    Ok(out)
}

fn set_list(file: &str, text: &str, name: &str) -> R<String> {
    let name = clean(name);
    if name.is_empty() { return Err("Give the list a name".into()); }
    Ok(if name == clean(&heading_of(text).unwrap_or_else(|| stem_of(file))) { text.to_string() } else { set_title(text, &name) })
}

/// `Pinned: yes` under the title, where a note has it. Off takes the line out with the empty one over it, so the file is as it was.
fn set_pinned(text: &str, on: bool) -> String {
    let mut v = lines(text);
    let mut at = v.iter().position(|l| !l.trim().is_empty()).unwrap_or(v.len());
    if v.get(at).is_some_and(|l| l.starts_with("# ")) { at += 1; }
    let i = at + v[at..].iter().take_while(|l| l.trim().is_empty()).count();
    if v.get(i).is_some_and(|l| mind::pin_line(l).is_some()) {
        v.remove(i);
        if i > at { v.remove(i - 1); }
    }
    if on { v.splice(at..at, [String::new(), "Pinned: yes".into()]).for_each(drop); }
    join(&v)
}

/// Makes a list of a note, or a note of a list: one line is one line. The old file is put away with all it held, its ticks too.
/// It is put away first and read there, so no line can come in between. When the new file cannot be made, it goes back.
/// Returns the new file, and where the old one is.
pub fn swap_in(dir: &Path, file: &str) -> R<(String, String)> {
    let kept = match file.strip_prefix("notes/") {
        Some(note) => {
            let stem = note.strip_suffix(".md").ok_or(format!("Unknown file: {file}"))?;
            if !mind::note_path(dir, stem)?.is_file() { return Err("That note is gone. Reload.".into()); }
            mind::archive_note_in(dir, stem)?
        }
        None => {
            let (p, is_trip) = md_path(dir, file)?;
            if is_trip || !p.is_file() { return Err("That list is gone. Reload.".into()); }
            archive_list_in(dir, file)?
        }
    };
    match other_kind(dir, file, &dir.join(&kept)) {
        Ok(new) => Ok((new, kept)),
        Err(e) => Err(put_back_in(dir, &kept, file).err().map_or(e.clone(), |b| format!("{e} It is put away now: {b}"))),
    }
}

/// Makes the list of a note, or the note of a list, from the text in `kept`. `file` is where that text was.
fn other_kind(dir: &Path, file: &str, kept: &Path) -> R<String> {
    let line = |l: &str| item(l).and_then(todo_line).unwrap_or(crate::notes::Todo { text: l.trim().into(), done: false });
    let n = mind::parse_note(&stem_of(file), &read(kept)?, "");
    if file.starts_with("notes/") {
        let items: String = n.body.lines().map(line).filter(|t| !t.text.is_empty()).map(|t| format!("- [{}] {}\n", if t.done { "x" } else { " " }, t.text)).collect();
        return create_in(dir, "lists", &n.title, |t| format!("# {t}\n\n{}{items}", if n.pinned { "Pinned: yes\n\n" } else { "" }));
    }
    let body: Vec<String> = n.body.lines().map(|l| line(l).text).collect();
    Ok(format!("notes/{}.md", mind::save_note_in(dir, "", &n.title, &body.join("\n"), n.pinned)?))
}

/// Changes a trip or list file that is still there.
fn change_in(dir: &Path, file: &str, trip: bool, f: impl FnOnce(&str) -> R<String>) -> R<()> {
    let (p, is_trip) = md_path(dir, file)?;
    if is_trip != trip { return Err(format!("Unknown file: {file}")); }
    if !p.is_file() { return Err(if trip { "That trip is gone. Reload." } else { "That list is gone. Reload." }.into()); }
    edit(&p, "", f)
}

pub fn create_trip_in(dir: &Path, name: &str, from: &str, to: &str) -> R<String> {
    let dates = trip_dates(from, to)?.map_or(String::new(), |(f, t)| format!("From: {f}\nTo: {t}\n"));
    create_in(dir, "trips", name, |n| format!("# {n}\n\n{dates}\n## Packing\n\n## Plan\n\n"))
}

pub fn create_list_in(dir: &Path, name: &str) -> R<String> { create_in(dir, "lists", name, |n| format!("# {n}\n\n")) }

/// Moves a trip or list file to its `archive\` folder, keeping both if the name is taken there. Returns where it is, for Undo.
fn archive_in(dir: &Path, file: &str, trip: bool) -> R<String> {
    let (from, is_trip) = md_path(dir, file)?;
    if is_trip != trip { return Err(if trip { "Only a trip can be put away here" } else { "Only a list can be put away here" }.into()); }
    let to_dir = from.parent().ok_or("Bad file")?.join("archive");
    fs::create_dir_all(&to_dir).map_err(|e| e.to_string())?;
    let stem = stem_of(file);
    let (mut name, mut n) = (stem.clone(), 1);
    while to_dir.join(format!("{name}.md")).exists() { n += 1; name = format!("{stem} {n}"); }
    crate::notes::claim(&from, &to_dir.join(format!("{name}.md"))).map_err(|e| format!("Could not move {}: {e}", from.display()))?;
    Ok(format!("{}/archive/{name}.md", if trip { "trips" } else { "lists" }))
}

pub fn archive_trip_in(dir: &Path, file: &str) -> R<String> { archive_in(dir, file, true) }
pub fn archive_list_in(dir: &Path, file: &str) -> R<String> { archive_in(dir, file, false) }

/// Undo of Put away: `kind/archive/<name>.md` goes back to the name it had, `file`, or a free one after it. A note, a trip or a list.
pub fn put_back_in(dir: &Path, kept: &str, file: &str) -> R<()> {
    let name = |f: &str, folder: &str| -> R<String> {
        let stem = f.strip_prefix(folder).and_then(|x| x.strip_suffix(".md")).filter(|s| !s.is_empty() && !s.contains(['/', '\\', ':']) && *s != "..").ok_or(format!("Unknown file: {f}"))?;
        Ok(stem.to_string())
    };
    let kind = ["notes", "trips", "lists"].into_iter().find(|k| kept.starts_with(&format!("{k}/archive/"))).ok_or(format!("Unknown file: {kept}"))?;
    let (from, stem) = (name(kept, &format!("{kind}/archive/"))?, name(file, &format!("{kind}/"))?);
    let from = dir.join(kind).join("archive").join(format!("{from}.md"));
    if !from.is_file() { return Err("It is not there any more".into()); }
    let (mut to, mut n) = (stem.clone(), 1);
    while dir.join(kind).join(format!("{to}.md")).exists() { n += 1; to = format!("{stem} {n}"); }
    crate::notes::claim(&from, &dir.join(kind).join(format!("{to}.md"))).map_err(|e| format!("Could not move {}: {e}", from.display()))
}

// ---- Commands ----

#[tauri::command(async)]
pub fn life_people() -> R<Vec<Person>> { people_in(&root()) }

#[tauri::command(async)]
pub fn life_person_add(name: String, born: String) -> R<()> {
    let _saving = crate::notes::saving();
    edit(&root().join("people.md"), PEOPLE_START, |t| add_birthday(t, &name, &born))
}

#[tauri::command(async)]
pub fn life_person_set(line: usize, raw: String, name: String, born: String) -> R<String> {
    let _saving = crate::notes::saving();
    let now = rename_in(&root(), line, &raw, &name, &born)?;
    // The faces go by the name.
    let of = |raw: &str| item(raw).and_then(|t| segments(t).first().map(|s| s.to_string())).unwrap_or_default();
    crate::faces::renamed(&of(&raw), &of(&now));
    Ok(now)
}

#[tauri::command(async)]
pub fn life_person_tag(line: usize, raw: String, tag: String) -> R<String> {
    let _saving = crate::notes::saving();
    edit_line(&root().join("people.md"), PEOPLE_START, line, |t| set_tag(t, line, &raw, &tag))
}

/// Somebody new, with no more than a name. Gives the name as the file has it.
#[tauri::command(async)]
pub fn life_person_new(name: String) -> R<String> {
    let _saving = crate::notes::saving();
    name_free(&read(&root().join("people.md"))?, &name, None)?;
    known_in(&root(), &name)
}

#[tauri::command(async)]
pub fn life_person_note(name: String, text: String, since: Option<u64>) -> R<u64> { let _saving = crate::notes::saving(); save_note_in(&root(), &name, &text, since) }

/// `done` and `at` are for Undo: the gift stands again where it was.
#[tauri::command(async)]
pub fn life_gift_add(name: String, text: String, done: Option<bool>, at: Option<usize>) -> R<()> { let _saving = crate::notes::saving(); add_gift(&root(), &name, &text, done.unwrap_or(false), at) }

#[tauri::command(async)]
pub fn life_gift_set(name: String, text: String, new: Option<String>, done: Option<bool>) -> R<()> { let _saving = crate::notes::saving(); set_gift(&root(), &name, &text, new.as_deref(), done) }

#[tauri::command(async)]
pub fn life_gift_remove(name: String, text: String) -> R<()> { let _saving = crate::notes::saving(); change_gifts(&root(), &name, |all| { let at = gift_at(all, &text)?; all.remove(at); Ok(()) }) }

/// Brings a birthday back that left its line: `raw` is the line now, `was` the line before it.
#[tauri::command(async)]
pub fn life_person_back(line: usize, raw: String, was: String) -> R<()> {
    let _saving = crate::notes::saving();
    edit(&root().join("people.md"), PEOPLE_START, |t| line_back(t, line, &raw, &was))
}

#[tauri::command(async)]
pub fn life_person_remove(line: usize, raw: String) -> R<Vec<String>> {
    let _saving = crate::notes::saving();
    let now = chrono::Local::now();
    remove_in(&crate::library::onedrive(), &root(), line, &raw, &now.format("%Y-%m-%d").to_string(), &now.format("%H:%M").to_string())
}

#[tauri::command(async)]
pub fn life_trips() -> R<Vec<Trip>> { read_trips_in(&root()) }

#[tauri::command(async)]
pub fn life_trip_create(name: String, from: String, to: String) -> R<String> { let _saving = crate::notes::saving(); create_trip_in(&root(), &name, &from, &to) }

#[tauri::command(async)]
pub fn life_trip_archive(file: String) -> R<String> { let _saving = crate::notes::saving(); archive_trip_in(&root(), &file) }

#[tauri::command(async)]
pub fn life_trip_plan(file: String, plan: String, since: Option<u64>) -> R<u64> {
    let _saving = crate::notes::saving();
    let (p, is_trip) = md_path(&root(), &file)?;
    if !is_trip || !p.exists() { return Err("That trip is gone. Reload.".into()); }
    check_since(&p, since)?;
    edit(&p, "", |t| Ok(set_plan(t, &plan)))?;
    Ok(mtime(&p))
}

#[tauri::command(async)]
pub fn life_trip_back(file: String, things: Vec<String>) -> R<()> {
    let _saving = crate::notes::saving();
    let (p, is_trip) = md_path(&root(), &file)?;
    if !is_trip || !p.exists() { return Err("That trip is gone. Reload.".into()); }
    edit(&p, "", |t| Ok(add_back(t, &things)))
}

/// Adds things to do. One with the same day, time and name is there already.
#[tauri::command(async)]
pub fn life_trip_steps_add(file: String, steps: Vec<Step>) -> R<()> {
    let _saving = crate::notes::saving();
    change_in(&root(), &file, true, |t| add_steps(t, &steps))
}
pub(crate) fn add_steps(text: &str, steps: &[Step]) -> R<String> {
    steps.iter().try_fold(text.to_string(), |t, s| {
        let new = s.write()?;
        let s = s.clone().tidy();
        if parse_trip("", &t).steps.iter().any(|x| (&x.day, &x.start, x.title.to_lowercase()) == (&s.day, &s.start, s.title.to_lowercase())) { return Ok(t); }
        Ok(add_to_section(&t, STEPS, &format!("- {new}")))
    })
}

/// Another day, time or name for one thing. Its tick and the rest of it stay.
#[tauri::command(async)]
pub fn life_trip_step_set(file: String, line: usize, raw: String, step: Step) -> R<()> {
    let _saving = crate::notes::saving();
    change_in(&root(), &file, true, |t| replace_line(t, line, &raw, &step.write()?))
}

/// One more town of the trip, or with `gone` one less. The others stay.
#[tauri::command(async)]
pub fn life_trip_place(file: String, place: String, gone: Option<bool>) -> R<()> {
    let _saving = crate::notes::saving();
    change_in(&root(), &file, true, |t| Ok(set_place(t, &place, gone == Some(true))))
}
fn set_place(text: &str, place: &str, gone: bool) -> String {
    let (place, mut all) = (clean(place), parse_trip("", text).places);
    let at = all.iter().position(|p| p.to_lowercase() == place.to_lowercase());
    match (at, gone) { (Some(i), true) => { all.remove(i); } (None, false) if !place.is_empty() => all.push(place), _ => return text.into() }
    set_key(text, &["from", "to"], "Place", &all.join(" · "), |_| true)
}

#[tauri::command(async)]
pub fn life_lists() -> R<Vec<List>> { read_lists_in(&root()) }

#[tauri::command(async)]
pub fn life_list_create(name: String) -> R<String> { let _saving = crate::notes::saving(); create_list_in(&root(), &name) }

#[tauri::command(async)]
pub fn life_list_archive(file: String) -> R<String> { let _saving = crate::notes::saving(); archive_list_in(&root(), &file) }

/// A packing item (trips) or list item (lists).
#[tauri::command(async)]
pub fn life_check_add(file: String, text: String) -> R<()> {
    let _saving = crate::notes::saving();
    let (p, is_trip) = md_path(&root(), &file)?;
    if !p.exists() { return Err("That file is gone. Reload.".into()); }
    let text = clean(&text);
    if text.is_empty() { return Err("Nothing to save".into()); }
    let line = format!("- [ ] {text}");
    edit(&p, "", |t| Ok(if is_trip { add_to_section(t, "Packing", &line) } else { crate::plan::add_item(t, &line, false) }))
}

#[tauri::command(async)]
pub fn life_check_set(file: String, line: usize, raw: String, done: bool) -> R<()> {
    let _saving = crate::notes::saving();
    let (p, _) = md_path(&root(), &file)?;
    edit(&p, "", |t| set_done(t, line, &raw, done))
}

#[tauri::command(async)]
pub fn life_check_remove(file: String, line: usize, raw: String) -> R<String> {
    let _saving = crate::notes::saving();
    let (p, _) = md_path(&root(), &file)?;
    crate::recycle::cut(&p, "deleted in Life OS lists", || edit(&p, "", |t| remove_at(t, line, &raw)))
}

/// What is not given stays as it is in the file.
#[tauri::command(async)]
pub fn life_trip_set(file: String, name: Option<String>, from: Option<String>, to: Option<String>) -> R<()> {
    let _saving = crate::notes::saving();
    change_in(&root(), &file, true, |t| {
        let now = parse_trip(&file, t);
        set_trip(&file, t, name.as_ref().unwrap_or(&now.name), from.as_ref().unwrap_or(&now.from), to.as_ref().unwrap_or(&now.to))
    })
}

#[tauri::command(async)]
pub fn life_list_rename(file: String, name: String) -> R<()> {
    let _saving = crate::notes::saving();
    change_in(&root(), &file, false, |t| set_list(&file, t, &name))
}

#[tauri::command(async)]
pub fn life_check_edit(file: String, line: usize, raw: String, text: String) -> R<()> {
    let _saving = crate::notes::saving();
    let (p, _) = md_path(&root(), &file)?;
    edit(&p, "", |t| set_item(t, line, &raw, &clean(&text), ""))
}

#[tauri::command(async)]
pub fn life_list_pin(file: String, on: bool) -> R<()> {
    let _saving = crate::notes::saving();
    change_in(&root(), &file, false, |t| Ok(set_pinned(t, on)))
}

/// Takes every ticked line out of a list. They go to the bin as one thing.
#[tauri::command(async)]
pub fn life_list_clear(file: String) -> R<String> {
    let _saving = crate::notes::saving();
    crate::recycle::cut(&md_path(&root(), &file)?.0, "ticked in Life OS lists", || change_in(&root(), &file, false, |t| Ok(clear_ticked(t))))
}

#[tauri::command(async)]
pub fn life_swap(file: String) -> R<(String, String)> { let _saving = crate::notes::saving(); swap_in(&root(), &file) }

/// Undo of Put away: a note, a trip or a list.
#[tauri::command(async)]
pub fn life_put_back(kept: String, file: String) -> R<()> { let _saving = crate::notes::saving(); put_back_in(&root(), &kept, &file) }

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("life-os-life-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    const PEOPLE: &str = "# People\n\nnote\n\n- Mum · Family · born 1965-12-28 · seen 2026-12-16 · gift: cashmere scarf\n- Sam · Friend · born 03-02\n- Nina\n";

    /// The phone saves all the time while the page reads: a page with an old text never holds the time of a newer one.
    #[test]
    fn a_text_never_comes_with_the_time_of_a_newer_one() {
        use std::{sync::atomic::{AtomicBool, Ordering::Relaxed}, time::{Duration, Instant}};
        let d = tmp("race");
        let trip = d.join("trips").join("Rome.md");
        let put = |i: u32| write_atomic(&trip, &format!("# T\n\n## Plan\n\n{i}\n")).unwrap();
        put(0);
        let (stop, end) = (AtomicBool::new(false), Instant::now() + Duration::from_secs(5));
        let mut old = vec![];
        std::thread::scope(|s| {
            s.spawn(|| for i in 1.. {
                if stop.load(Relaxed) || Instant::now() > end { break; }
                std::thread::sleep(Duration::from_millis(3)); // so no two saves have the same time
                let _saving = crate::notes::saving();
                put(i);
            });
            while Instant::now() < end && old.is_empty() {
                let Ok(t) = read_trips_in(&d) else { continue };
                let _saving = crate::notes::saving();
                // What the page would save over: only a text it really has.
                if check_since(&trip, Some(t[0].mtime)).is_ok() { let now = plan_text(&read(&trip).unwrap()); if now != t[0].plan { old.push((t[0].plan.clone(), now)); } }
            }
            stop.store(true, Relaxed);
        });
        assert!(old.is_empty(), "an old text may be saved over a newer one: {old:?}");
    }

    /// The form shows the name and the birthday. All else that stands in the line stays, in its place.
    #[test]
    fn a_new_date_keeps_the_gift_the_talk_and_the_note() {
        let raw = "- Mum · Family · born 1965-12-28 · seen 2026-12-16 · likes tea · gift: scarf";
        let t = format!("# People\n\n{raw}\n- Sam\n");
        assert_eq!(set_person(&t, 2, raw, "Mum", "1965-12-29").unwrap(), t.replace("12-28", "12-29"));
        assert_eq!(set_person(&t, 2, raw, "Mother", "12-28").unwrap(), t.replace("Mum", "Mother").replace("1965-", ""));
        let without = set_person(&t, 2, raw, "Mum", "").unwrap();
        assert_eq!(without, t.replace(" · born 1965-12-28", ""));
        assert_eq!(line_back(&without, 2, without.lines().nth(2).unwrap(), raw).unwrap(), t, "Undo brings the very line back");
        let one = |raw: &str, name: &str, born: &str| set_person(raw, 0, raw, name, born).unwrap();
        assert_eq!(one("- gift: a hat · gift: tea · Friend · born 05-04", "gift: a hat", "05-05"), "- gift: a hat · gift: tea · Friend · born 05-05\n", "the name is never a part, and a line by hand keeps its order");
        assert_eq!(one("- Nan · born 3 March · gift: tea", "Nan", "03-03"), "- Nan · born 03-03 · gift: tea\n");
        assert_eq!(one("- Nan · seen 2026-01-02 · Family", "Nan", "03-03"), "- Nan · born 03-03 · seen 2026-01-02 · Family\n");
        assert_eq!(one("- Nan · Family · gift: tea", "Nan · x", "03-03"), "- Nan - x · Family · born 03-03 · gift: tea\n");
        assert!(set_person(&t, 2, "- Someone else", "X", "").is_err(), "a changed file stops the edit");
        assert!(set_person(&t, 2, raw, "Mum", "13-40").is_err() && set_person(&t, 2, raw, " ", "12-28").is_err());
    }

    #[test]
    fn a_new_birthday_goes_to_someone_who_has_none() {
        assert_eq!(add_birthday(PEOPLE, "Tom", "1990-05-04").unwrap(), format!("{PEOPLE}- Tom · born 1990-05-04\n"));
        assert_eq!(add_birthday(PEOPLE, "nina", "05-04").unwrap(), PEOPLE.replace("- Nina", "- Nina · born 05-04"));
        for (name, born) in [("mum", "1990-05-04"), (" ", "05-04"), ("Tom", ""), ("Tom", "2999-01-01")] { assert!(add_birthday(PEOPLE, name, born).is_err(), "{name} {born}"); }
    }

    #[test]
    fn a_birthday_goes_on_the_line_of_its_person() {
        let set = |name: &str, born: &str, tag: &str| with_birthday(PEOPLE, name, born, tag);
        let (was, now, name, text) = set("mum", "12-29", "").unwrap();
        assert_eq!((was.as_str(), now.as_str(), name.as_str()), ("1965-12-28", "1965-12-29", "Mum"), "the year that is known stays");
        assert_eq!(text, PEOPLE.replace("1965-12-28", "1965-12-29"), "seen, the gift and the others stay");
        assert!(set("Nina", "1999-05-04", "Friend").unwrap().3.ends_with("- Nina · born 1999-05-04\n"));
        let (was, now, _, text) = set("Tom", "05-04", "Friend").unwrap();
        assert_eq!((was.as_str(), now.as_str(), text), ("", "05-04", format!("{PEOPLE}- Tom · Friend · born 05-04\n")));
        assert_eq!(with_birthday("", "Tom", "05-04", "").unwrap().3, format!("{PEOPLE_START}- Tom · born 05-04\n"));
        assert_eq!(with_birthday("- Ann · born 1993-03-01\n", "Ann", "02-29", "").unwrap().1, "02-29", "1993 had no such day");
        for (name, born) in [("Mum", "1965-12-28"), ("Mum", "13-40"), ("Mum", "2999-01-01"), ("Mum", ""), (" ", "05-04")] { assert!(set(name, born, "").is_err(), "{name} {born}"); }
        assert!(with_birthday("- Sam\n- sam\n", "Sam", "05-04", "").is_err(), "which one?");
        let next = |born: &str| next_birthday(born, ymd("2026-12-23").unwrap()).map(|d| d.to_string()).unwrap_or_default();
        assert_eq!([next("1965-12-28"), next("12-23"), next("05-04"), next("2000-02-29"), next("")], ["2026-12-28", "2026-12-23", "2027-05-04", "2027-02-28", ""]);
    }

    #[test]
    fn people_parse() {
        let p = parse_people(PEOPLE);
        assert_eq!(p.len(), 3);
        assert_eq!((p[0].relation.as_str(), p[0].born.as_str(), p[0].seen.as_str(), p[0].gift.as_str()), ("Family", "1965-12-28", "2026-12-16", "cashmere scarf"));
        assert_eq!(p[1].born, "03-02");
        assert_eq!((p[2].relation.as_str(), p[2].born.as_str()), ("", ""));
        assert_eq!(parse_people("- A · born nonsense\n")[0].born, "");
        assert_eq!(parse_people("- Ä · Gifts: ü, é\n")[0].gift, "ü, é");
    }

    #[test]
    fn a_tag_changes_and_the_rest_of_the_line_stays() {
        let t = "- Mum · Family · born 12-28 · gift: scarf\n- Sam · seen 2026-12-16\n";
        let set = |line: usize, tag: &str| set_tag(t, line, t.lines().nth(line).unwrap(), tag);
        assert_eq!(set(0, "Home · me").unwrap().lines().next(), Some("- Mum · Home - me · born 12-28 · gift: scarf"));
        assert_eq!(set(0, " ").unwrap().lines().next(), Some("- Mum · born 12-28 · gift: scarf"));
        assert_eq!(set(1, "Friend").unwrap().lines().nth(1), Some("- Sam · Friend · seen 2026-12-16"));
        assert!(set(1, "born to run").is_err() && set_tag(t, 1, "- stale", "x").is_err());
    }

    #[test]
    fn a_line_among_the_gifts_that_is_no_gift_stays_in_the_note() {
        let d = std::env::temp_dir().join(format!("life-os-gift-line-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("people")).unwrap();
        fs::write(d.join("people.md"), "# People\n\n- Mum\n").unwrap();
        fs::write(d.join("people/Mum.md"), "# Mum\n\nLikes tea.\n\n## Gift ideas\n\n- [ ] Scarf\n- [~] Teapot, not sure\n- [ ]\n- [x] Book\n").unwrap();
        add_gift(&d, "Mum", "Socks", false, None).unwrap();
        let t = fs::read_to_string(d.join("people/Mum.md")).unwrap();
        assert_eq!(t, "# Mum\n\nLikes tea.\n\n- [~] Teapot, not sure\n\n## Gift ideas\n\n- [ ] Scarf\n- [x] Book\n- [ ] Socks\n");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn gifts_and_the_note_share_a_file_and_never_touch() {
        let d = tmp("gifts");
        fs::write(d.join("people.md"), "# People\n\n- Mum · Family · gift: scarf\n- Sam\n").unwrap();
        fs::create_dir_all(d.join("people")).unwrap();
        fs::write(d.join("people/Mum.md"), "# Mum\n\nLikes tea.\n\n## Gift ideas\n\n- [x] mug\nNo flowers.\n").unwrap();
        let mum = || people_in(&d).unwrap().remove(0);
        let gifts = || mum().gifts.iter().map(|g| format!("{}{}", g.text, if g.done { "!" } else { "" })).collect::<Vec<_>>();
        assert_eq!((mum().note.as_str(), gifts()), ("Likes tea.\n\nNo flowers.", vec!["scarf".to_string(), "mug!".into()]));
        // The idea from the line moves with the first change.
        add_gift(&d, "Mum", "last · minute: trip\nto Rome", false, None).unwrap();
        assert_eq!(gifts(), ["scarf", "mug!", "last - minute: trip to Rome"]);
        assert_eq!(read(&d.join("people.md")).unwrap(), "# People\n\n- Mum · Family\n- Sam\n");
        assert_eq!(mum().note, "Likes tea.\n\nNo flowers.");
        assert!(add_gift(&d, "Mum", "SCARF", false, None).is_err() && add_gift(&d, "Mum", "  ", false, None).is_err() && add_gift(&d, "Nobody", "x", false, None).is_err());
        set_gift(&d, "Mum", "scarf", None, Some(true)).unwrap();
        set_gift(&d, "Mum", "mug", Some("[x] big mug"), None).unwrap();
        assert!(set_gift(&d, "Mum", "gone", None, Some(true)).is_err());
        assert_eq!(gifts(), ["scarf!", "[x] big mug!", "last - minute: trip to Rome"]);
        // The note: his words may look like the heading.
        let at = mum().at;
        let words = "One\n## Gift ideas\n- not a gift\n\n## More";
        save_note_in(&d, "Mum", words, Some(at)).unwrap();
        assert_eq!((mum().note.as_str(), gifts().len()), (words, 3));
        assert!(save_note_in(&d, "Mum", "x", Some(1)).is_err(), "changed since it was read");
        let was = read(&d.join("people/Mum.md")).unwrap();
        save_note_in(&d, "Mum", &format!("{words}\n"), None).unwrap();
        assert_eq!(read(&d.join("people/Mum.md")).unwrap(), was, "the same words, no write");
        assert_eq!(save_note_in(&d, "Sam", "", None).unwrap(), 0);
        assert!(!d.join("people/Sam.md").exists(), "nothing written, no file");
        change_gifts(&d, "Mum", |all| { all.clear(); Ok(()) }).unwrap();
        assert_eq!((mum().note.as_str(), gifts().len()), (words, 0));
        // A name from a face: the same person, or a new line.
        assert_eq!((known_in(&d, "mum").unwrap(), known_in(&d, "Zoë").unwrap()), ("Mum".into(), "Zoë".into()));
        assert!(known_in(&d, " ").is_err() && people_in(&d).unwrap().len() == 3);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_note_follows_its_person_and_goes_to_the_bin_with_the_line() {
        let od = tmp("notes");
        let d = od.join("01_Personal/Life OS");
        fs::create_dir_all(&d).unwrap();
        fs::create_dir_all(d.join("people")).unwrap();
        fs::write(d.join("people.md"), "# People\n\n- Sam · Friend\n- Nina\n").unwrap();
        fs::write(d.join("people/Sam.md"), "# Sam\n\nmum: Ana\n## not a section\n").unwrap();
        assert_eq!(people_in(&d).unwrap()[0].note, "mum: Ana\n## not a section");
        assert!(rename_in(&d, 2, "- Sam · Friend", "nina", "").is_err(), "the name is taken");
        assert!(rename_in(&d, 2, "- stale", "Zed", "").is_err());
        assert_eq!(rename_in(&d, 2, "- Sam · Friend", "Samuel", "").unwrap(), "- Samuel · Friend");
        assert!(!d.join("people/Sam.md").exists());
        assert_eq!(people_in(&d).unwrap()[0].note, "mum: Ana\n## not a section");
        let keys = remove_in(&od, &d, 2, "- Samuel · Friend", "2026-12-22", "01:00").unwrap();
        assert_eq!(keys.len(), 2);
        assert!(!d.join("people/Samuel.md").exists() && !read(&d.join("people.md")).unwrap().contains("Samuel"));
        for k in &keys { crate::recycle::restore_in(&od, k, "2026-12-22", "01:01").unwrap(); }
        assert_eq!(people_in(&d).unwrap()[0].note, "mum: Ana\n## not a section");
        assert!(name_free("- Nina\n", "NINA.", None).is_err());
        let _ = fs::remove_dir_all(&od);
    }

    #[test]
    fn a_person_stays_when_the_note_cannot_go() {
        use std::os::windows::fs::OpenOptionsExt;
        let od = tmp("held-note");
        let d = od.join("01_Personal/Life OS");
        fs::create_dir_all(d.join("people")).unwrap();
        let all = "# People\n\n- Sam · Friend\n";
        fs::write(d.join("people.md"), all).unwrap();
        fs::write(d.join("people/Sam.md"), "# Sam\n\nmum: Ana\n").unwrap();
        let held = fs::OpenOptions::new().read(true).share_mode(1).open(d.join("people/Sam.md")).unwrap(); // as OneDrive does
        assert!(remove_in(&od, &d, 2, "- Sam · Friend", "2026-12-22", "01:00").is_err());
        assert_eq!(read(&d.join("people.md")).unwrap(), all, "he sees an error, so nothing may be gone");
        drop(held);
        assert!(remove_in(&od, &d, 2, "- stale", "2026-12-22", "01:00").is_err() && d.join("people/Sam.md").is_file());
        assert_eq!(remove_in(&od, &d, 2, "- Sam · Friend", "2026-12-22", "01:01").unwrap().len(), 2);
        let _ = fs::remove_dir_all(&od);
    }

    const TRIP: &str = "# Lisbon long weekend\n\nFrom: 2027-01-06\nTo: 2027-01-09\n\n## Packing\n\n- [x] Passport\n- [ ] Charger\n\n## Plan\n\nDay 1: tram 28\n- not a pack item\n\n## Notes\n\nkeep me\n";

    #[test]
    fn trip_parse() {
        let t = parse_trip("trips/Lisbon.md", TRIP);
        assert_eq!((t.name.as_str(), t.from.as_str(), t.to.as_str()), ("Lisbon long weekend", "2027-01-06", "2027-01-09"));
        assert_eq!(t.packing.len(), 2);
        assert!(t.packing[0].done && !t.packing[1].done);
        assert_eq!(t.plan, "Day 1: tram 28\n- not a pack item");
        let u = parse_trip("trips/Day trip.md", "no heading\n");
        assert_eq!((u.name.as_str(), u.from.as_str()), ("Day trip", ""));
    }

    #[test]
    fn bring_back_is_its_own_section() {
        assert!(parse_trip("trips/a.md", TRIP).back.is_empty(), "an old file reads as before");
        let out = add_back(TRIP, &["Passport".into(), " passport ".into(), "Gift for Mum".into(), "".into()]);
        assert!(out.starts_with(TRIP.trim_end()), "the rest stays: {out}");
        assert!(out.ends_with("## Bring back\n\n- [ ] Passport\n- [ ] Gift for Mum\n"), "{out}");
        let t = parse_trip("trips/a.md", &out);
        assert_eq!((t.packing.len(), t.back.len(), t.plan.as_str()), (2, 2, "Day 1: tram 28\n- not a pack item"));
        let ticked = set_done(&out, t.back[0].line, &t.back[0].raw, true).unwrap();
        assert!(parse_trip("trips/a.md", &ticked).back[0].done);
        assert_eq!(add_back(&ticked, &["PASSPORT".into()]), ticked);
    }

    #[test]
    fn trip_edits_keep_other_text() {
        let out = set_plan(TRIP, "New plan\nline 2");
        assert!(out.contains("## Plan\n\nNew plan\nline 2\n\n## Notes\n\nkeep me\n"), "{out}");
        assert!(out.contains("- [ ] Charger\n"));
        let out = set_plan("# T\n\n## Packing\n\n", "x");
        assert!(out.ends_with("## Plan\n\nx\n"), "{out}");
        let out = add_to_section(TRIP, "Packing", "- [ ] Socks");
        assert!(out.contains("- [ ] Charger\n- [ ] Socks\n\n## Plan"), "{out}");
        let t = parse_trip("trips/a.md", &out);
        let s = &t.packing[2];
        let ticked = set_done(&out, s.line, &s.raw, true).unwrap();
        assert!(ticked.contains("- [x] Socks\n"));
        assert_eq!(remove_at(&ticked, s.line, "- [x] Socks").unwrap(), TRIP);
    }

    #[test]
    fn things_to_do_go_into_the_trip_and_come_back_the_same() {
        let old = "# Lisbon\n\nFrom: 2027-05-08\nTo: 2027-05-12\n\n## Packing\n\n- [ ] Hat\n\n## Plan\n\nHotel booked\n";
        let swim = Step { day: "2027-05-10".into(), start: "10:00".into(), end: "11:30".into(), title: "Swim".into(), place: "Carcavelos".into(), why: "Early · it is quiet then.".into(), tip: "Bring water".into(), link: "https://a.test/x".into(), ..Step::default() };
        let t = add_steps(old, &[swim.clone(), Step { title: "Find a hat".into(), ..Step::default() }, Step { day: "2027-05-10".into(), title: "Markets".into(), ..Step::default() }]).unwrap();
        assert!(t.contains("## Days\n\n- [ ] 2027-05-10 10:00-11:30 · Swim · at Carcavelos · Early - it is quiet then. · tip: Bring water · https://a.test/x\n- [ ] Find a hat\n"), "{t}");
        assert_eq!(add_steps(&t, &[swim]).unwrap(), t, "twice is once");
        let r = parse_trip("trips/Lisbon.md", &t);
        assert_eq!(r.steps.iter().map(|s| s.title.as_str()).collect::<Vec<_>>(), ["Markets", "Swim", "Find a hat"]);
        let s = &r.steps[1];
        assert_eq!((s.place.as_str(), s.why.as_str(), s.tip.as_str(), s.link.as_str(), s.end.as_str()), ("Carcavelos", "Early - it is quiet then.", "Bring water", "https://a.test/x", "11:30"));
        assert_eq!((r.plan.as_str(), r.packing.len()), ("Hotel booked", 1));
        // a line by hand, and one with a tick
        let r = parse_trip("", "# X\n\n## Days\n\n- [x] 2027-05-09 9:00 Breakfast\n- 2027-05-08 Museum\n");
        assert_eq!(r.steps.iter().map(|s| (s.day.as_str(), s.start.as_str(), s.title.as_str(), s.done)).collect::<Vec<_>>(), [("2027-05-08", "", "Museum", false), ("2027-05-09", "09:00", "Breakfast", true)]);
        let t = set_place(&t, "Lisbon", false);
        let two = set_place(&t, "Sintra", false);
        assert!(two.contains("Place: Lisbon · Sintra\n"), "{two}");
        assert_eq!((parse_trip("", &two).places.len(), parse_trip("", &two).place.as_str()), (2, "Lisbon"));
        assert_eq!((set_place(&two, "lisbon", false), set_place(&two, "sintra", true)), (two.clone(), t.clone()));
        assert_eq!((parse_trip("", &t).place.as_str(), parse_trip("", &t).from.as_str()), ("Lisbon", "2027-05-08"));
    }

    #[test]
    fn a_trip_gets_a_new_name_and_new_dates() {
        let set = |t: &str, name: &str, from: &str, to: &str| set_trip("trips/Lisbon.md", t, name, from, to);
        let out = set(TRIP, "Porto · long weekend", "2027-02-03", "2027-02-07").unwrap();
        assert_eq!(out, TRIP.replace("# Lisbon long weekend", "# Porto - long weekend").replace("2027-01-06", "2027-02-03").replace("2027-01-09", "2027-02-07"));
        assert_eq!(set(TRIP, "Lisbon long weekend", "2027-01-06", "2027-01-09").unwrap(), TRIP, "nothing changed, nothing written anew");
        let dot = TRIP.replace("Lisbon long weekend", "Lisbon · spring");
        assert_eq!(set(&dot, "Lisbon · spring", "2027-02-03", "2027-02-07").unwrap(), dot.replace("2027-01-06", "2027-02-03").replace("2027-01-09", "2027-02-07"), "his own dot stays");
        let none = set(TRIP, "Lisbon long weekend", "", "").unwrap();
        assert_eq!(none, TRIP.replace("From: 2027-01-06\nTo: 2027-01-09\n", ""));
        let t = parse_trip("trips/a.md", &set(&none, "Lisbon", "2027-02-03", "").unwrap());
        assert_eq!((t.name.as_str(), t.from.as_str(), t.to.as_str(), t.packing.len()), ("Lisbon", "2027-02-03", "2027-02-03", 2));
        // Old and hand-made files: no title, one date only, a line of the user's own that is no date, `From:` in the plan.
        let old = "from: soon\nfrom: 2027-01-06\nTickets: booked\n\n## Plan\n\nFrom: 2020-01-01 I lived there\nTo: 2020-02-02\n";
        assert_eq!(set(old, "Lisbon", "2027-01-06", "2027-01-06").unwrap(), old, "a missing To is the same day");
        assert_eq!(set(old, "Rome", "2027-03-01", "2027-03-04").unwrap(), old.replace("from: 2027-01-06\n", "From: 2027-03-01\nTo: 2027-03-04\n").replacen("from: soon", "# Rome\n\nfrom: soon", 1));
        for (name, from, to) in [(" ", "", ""), ("x", "2027-01-09", "2027-01-06"), ("x", "soon", ""), ("x", "", "2027-01-06")] { assert!(set(TRIP, name, from, to).is_err(), "{name} {from} {to}"); }
    }

    #[test]
    fn a_list_and_its_lines_can_be_corrected() {
        let d = tmp("rename");
        let f = create_list_in(&d, "Restorants to try").unwrap();
        let t = "# Restorants to try\n\nby hand\n- [x] Padela\n  - [ ] Brat\n";
        write_atomic(&d.join(&f), t).unwrap();
        change_in(&d, &f, false, |t| set_list(&f, t, " Restaurants to  try ")).unwrap();
        let l = read_lists_in(&d).unwrap().remove(0);
        assert_eq!((l.name.as_str(), l.file.as_str()), ("Restaurants to try", f.as_str()), "the file keeps its name");
        assert_eq!(set_item(&read(&d.join(&f)).unwrap(), l.items[0].line, &l.items[0].raw, "Padella", "").unwrap(), t.replace("Restorants", "Restaurants").replace("Padela", "Padella"));
        assert_eq!(set_list("lists/Films.md", "- [ ] Up\n", "Films").unwrap(), "- [ ] Up\n");
        assert_eq!(set_list("lists/Films.md", "- [ ] Up\n", "Movies").unwrap(), "# Movies\n\n- [ ] Up\n");
        assert!(set_list(&f, t, " ").is_err());
        for (file, trip) in [("lists/gone.md", false), (f.as_str(), true), ("lists/../habits.md", false)] { assert!(change_in(&d, file, trip, |t| Ok(t.into())).is_err(), "{file}"); }
        assert!(!d.join("lists/gone.md").exists());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_list_is_pinned_and_loses_only_what_is_ticked() {
        let t = "# Films\n\nmy own words\n\n- [x] Up\n- [ ] Heat\n- [X] Ran\n- plain\n";
        let on = set_pinned(t, true);
        assert_eq!(on, t.replacen("# Films\n", "# Films\n\nPinned: yes\n", 1));
        assert!(mind::parse_note("", &on, "").pinned && !mind::parse_note("", t, "").pinned);
        assert_eq!(set_pinned(&on, true), on);
        assert_eq!((set_pinned(&on, false).as_str(), set_pinned(t, false).as_str()), (t, t));
        assert_eq!(set_pinned("# A\nPinned: no\n- [ ] b\n", true), "# A\n\nPinned: yes\n- [ ] b\n");
        assert!(mind::parse_note("", &set_pinned("- [ ] no title\n", true), "").pinned);
        assert_eq!(clear_ticked(&on), "# Films\n\nPinned: yes\n\nmy own words\n\n- [ ] Heat\n- plain\n");
    }

    #[test]
    fn a_note_becomes_a_list_and_back_and_no_word_is_lost() {
        let d = tmp("swap");
        let note = "# Gifts: all\n\nPinned: yes\n\nScarf for Mum\n\n- [x] Tea for Ana\n- A boat\n[~] maybe\n";
        write_atomic(&d.join("notes/Gifts.md"), note).unwrap();
        let (list, kept) = swap_in(&d, "notes/Gifts.md").unwrap();
        assert_eq!((list.as_str(), kept.as_str()), ("lists/Gifts all.md", "notes/archive/Gifts.md"));
        assert_eq!(read(&d.join(&kept)).unwrap(), note, "the note itself is put away as it was");
        assert_eq!(read(&d.join(&list)).unwrap(), "# Gifts: all\n\nPinned: yes\n\n- [ ] Scarf for Mum\n- [x] Tea for Ana\n- [ ] A boat\n- [ ] [~] maybe\n");
        let l = read_lists_in(&d).unwrap().remove(0);
        assert!(l.pinned && l.mtime == crate::notes::mtime(&d.join(&l.file)));
        let (back, kept) = swap_in(&d, &list).unwrap();
        assert_eq!((back.as_str(), kept.as_str()), ("notes/Gifts all.md", "lists/archive/Gifts all.md"));
        assert_eq!(read(&d.join(&back)).unwrap(), "# Gifts: all\n\nPinned: yes\n\nScarf for Mum\nTea for Ana\nA boat\n[~] maybe\n");
        // What cannot be read, is gone or lies elsewhere is not touched.
        fs::write(d.join("notes/Bad.md"), [0xffu8, 0xfe, 0x00, 0xd8]).unwrap();
        for bad in ["notes/Bad.md", "notes/gone.md", "lists/gone.md", "trips/a.md", "notes/../habits.md", "notes/archive/Gifts.md", "people.md"] { assert!(swap_in(&d, bad).is_err(), "{bad}"); }
        assert!(d.join("notes/Bad.md").is_file() && !d.join("lists/Bad.md").exists());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_list_that_cannot_change_keeps_every_line_once() {
        use std::os::windows::fs::OpenOptionsExt;
        let d = tmp("swap-held");
        // Others may read and write it, but nothing can take its name.
        let hold = |f: &str| fs::OpenOptions::new().read(true).share_mode(3).open(d.join(f)).unwrap();
        let (note, list) = ("# Gifts\n\nScarf\nTea\n", "# Films\n\n- [x] Up\n- [ ] Heat\n");
        write_atomic(&d.join("notes/Gifts.md"), note).unwrap();
        write_atomic(&d.join("lists/Films.md"), list).unwrap();
        let there = || { let mut v = vec![]; crate::search::files(&d, &mut v); let mut v: Vec<_> = v.into_iter().map(|f| f.2.strip_prefix(&d).unwrap().to_string_lossy().replace('\\', "/")).collect(); v.sort(); v };
        let all = there();
        // Another program holds the file, so it cannot be put away: nothing is made of it.
        for f in ["notes/Gifts.md", "lists/Films.md"] {
            let held = hold(f);
            assert!(swap_in(&d, f).is_err(), "{f}");
            drop(held);
            assert_eq!(there(), all, "{f}");
        }
        // The new file cannot be made, as its folder is a file: the old one goes back with every line.
        let e = tmp("noroom");
        write_atomic(&e.join("notes/Gifts.md"), note).unwrap();
        fs::write(e.join("lists"), "").unwrap();
        assert!(swap_in(&e, "notes/Gifts.md").is_err());
        assert_eq!(read(&e.join("notes/Gifts.md")).unwrap(), note);
        assert_eq!(fs::read_dir(e.join("notes/archive")).unwrap().count(), 0);
        // Undo after the new list got a line: the note is back, and the list is put away with that line.
        let (made, kept) = swap_in(&d, "notes/Gifts.md").unwrap();
        change_in(&d, &made, false, |t| Ok(format!("{t}- [ ] Late\n"))).unwrap();
        let away = archive_list_in(&d, &made).unwrap();
        put_back_in(&d, &kept, "notes/Gifts.md").unwrap();
        assert_eq!(read(&d.join("notes/Gifts.md")).unwrap(), note);
        assert!(read(&d.join(&away)).unwrap().ends_with("- [ ] Tea\n- [ ] Late\n"));
        // A pin or a clear while the file is held: it waits, but never writes over a line that came in.
        for late in [false, true] {
            write_atomic(&d.join("lists/Films.md"), list).unwrap();
            let (held, f) = (hold("lists/Films.md"), d.join("lists/Films.md"));
            let phone = std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(400));
                if late { fs::write(f, format!("{list}- [ ] Ran\n")).unwrap(); }
                drop(held);
            });
            let did = change_in(&d, "lists/Films.md", false, |t| Ok(clear_ticked(t)));
            phone.join().unwrap();
            let now = read(&d.join("lists/Films.md")).unwrap();
            if late { assert!(did.is_err() && now == format!("{list}- [ ] Ran\n"), "{now}"); } else { assert!(did.is_ok() && now == "# Films\n\n- [ ] Heat\n", "{now}"); }
        }
        for d in [d, e] { let _ = fs::remove_dir_all(d); }
    }

    #[test]
    fn paths_stay_inside() {
        let d = tmp("paths");
        assert!(md_path(&d, "trips/Lisbon.md").is_ok());
        assert!(md_path(&d, "lists/Restaurants.md").is_ok());
        for bad in ["../x.md", "trips/../x.md", "trips/a/b.md", "trips/..md", "people.md", "other/a.md", "trips/a\\b.md", "trips/.md"] {
            assert!(md_path(&d, bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn trips_and_lists_on_disk() {
        let d = tmp("disk");
        let f = create_trip_in(&d, "Lisbon: long/weekend", "2027-01-06", "2027-01-09").unwrap();
        assert_eq!(f, "trips/Lisbon longweekend.md");
        let f2 = create_trip_in(&d, "Lisbon: long/weekend", "", "").unwrap();
        assert_eq!(f2, "trips/Lisbon longweekend 2.md");
        assert!(create_trip_in(&d, "x", "2027-01-09", "2027-01-06").is_err());
        assert!(create_trip_in(&d, "x", "bad", "").is_err());
        let trips = read_trips_in(&d).unwrap();
        assert_eq!(trips.len(), 2);
        assert_eq!(trips[0].from, "2027-01-06"); // dated first
        archive_trip_in(&d, &f).unwrap();
        assert_eq!(read_trips_in(&d).unwrap().len(), 1);
        assert!(archive_trip_in(&d, "lists/a.md").is_err());
        assert!(archive_list_in(&d, "trips/a.md").is_err());
        assert!(archive_trip_in(&d, "../a.md").is_err());
        // The archive name is taken, so a new trip with that name gets a new one.
        assert_eq!(create_trip_in(&d, "Lisbon: long/weekend", "", "").unwrap(), "trips/Lisbon longweekend 3.md");
        let l = create_list_in(&d, "Restaurants to try").unwrap();
        let p = d.join(&l);
        write_atomic(&p, &crate::plan::add_item(&read(&p).unwrap(), "- [ ] Nando's", false)).unwrap();
        let lists = read_lists_in(&d).unwrap();
        assert_eq!((lists[0].name.as_str(), lists[0].items.len()), ("Restaurants to try", 1));
        archive_list_in(&d, &l).unwrap();
        assert!(read_lists_in(&d).unwrap().is_empty());
        assert!(d.join("lists/archive/Restaurants to try.md").exists());
        assert!(archive_list_in(&d, "lists/../x.md").is_err());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn one_unreadable_file_leaves_the_other_trips_lists_and_people() {
        let d = tmp("bad");
        let bad = [0xffu8, 0xfe, 0x00, 0xd8];
        for (k, good) in [("trips", "# Good\n"), ("lists", "# Good\n\n- [ ] a\n")] {
            fs::create_dir_all(d.join(k)).unwrap();
            fs::write(d.join(k).join("Good.md"), good).unwrap();
            fs::write(d.join(k).join("Bad.md"), bad).unwrap();
            fs::write(d.join(k).join("_secret.md"), good).unwrap();
        }
        let t = read_trips_in(&d).unwrap();
        assert_eq!((t.len(), t.iter().find(|t| t.name == "Bad").map(|t| (t.plan.as_str(), t.mtime))), (2, Some((UNREADABLE, 0))));
        let l = read_lists_in(&d).unwrap();
        assert_eq!((l.len(), l[0].items[0].text.as_str()), (2, UNREADABLE));
        fs::create_dir_all(d.join("people")).unwrap();
        fs::write(d.join("people.md"), "- Sam\n- Nina\n").unwrap();
        fs::write(d.join("people/Sam.md"), bad).unwrap();
        fs::write(d.join("people/Nina.md"), "# Nina\n\ntea\n").unwrap();
        let p = people_in(&d).unwrap();
        assert_eq!((p[0].note.as_str(), p[1].note.as_str()), (UNREADABLE, "tea"));
    }

    #[test]
    fn put_away_can_be_taken_back() {
        let d = tmp("back");
        let file = create_list_in(&d, "Films").unwrap();
        let kept = archive_list_in(&d, &file).unwrap();
        assert_eq!(kept, "lists/archive/Films.md");
        put_back_in(&d, &kept, &file).unwrap();
        assert!(d.join("lists/Films.md").is_file() && !d.join("lists/archive/Films.md").exists());
        // The name is taken in both places: nothing is written over.
        let kept = archive_list_in(&d, &file).unwrap();
        fs::write(d.join("lists/Films.md"), "# New\n").unwrap();
        assert_eq!(archive_list_in(&d, &file).unwrap(), "lists/archive/Films 2.md");
        fs::write(d.join("lists/Films.md"), "# Newer\n").unwrap();
        put_back_in(&d, &kept, &file).unwrap();
        assert_eq!(fs::read_to_string(d.join("lists/Films.md")).unwrap(), "# Newer\n");
        assert!(d.join("lists/Films 2.md").is_file());
        for (k, f) in [("lists/archive/../../x.md", "lists/x.md"), ("people/archive/a.md", "people/a.md"), ("lists/archive/Films 2.md", "trips/a.md"), ("lists/archive/Films 2.md", "lists/../a.md"), ("lists/archive/none.md", "lists/none.md")] {
            assert!(put_back_in(&d, k, f).is_err(), "{k} {f}");
        }
        assert_eq!(create_list_in(&d, "_Private").unwrap(), "lists/Private.md");
    }

    #[test]
    fn trip_plan_with_heading_like_line() {
        let out = set_plan(TRIP, "Day 1\n## Evening\nfado");
        assert_eq!(parse_trip("trips/a.md", &out).plan, "Day 1\n## Evening\nfado");
        assert_eq!(set_plan(&out, "Day 1\n## Evening\nfado"), out);
        assert!(out.contains("## Notes\n\nkeep me"), "{out}");
    }
}

/// For fuzz.rs: what this module does with the text of a file.
#[cfg(test)]
pub(crate) fn shake(g: &mut crate::fuzz::Gen, t: &str) {
    let (w, x, d) = (g.word(), g.word(), g.day());
    let (n, raw) = g.line(t);
    let today = NaiveDate::from_ymd_opt(2026, 12, 20).unwrap();
    let all = g.run("parse_people", || parse_people(t)).unwrap_or_default();
    g.run("next_birthday", || { next_birthday(&d, today); for p in all.iter().take(300) { next_birthday(&p.born, today); } });
    g.edit("set_person", t, 1, || set_person(t, n, &raw, &w, &d));
    g.edit("set_tag", t, 1, || set_tag(t, n, &raw, &x));
    g.edit("add_birthday", t, 1, || add_birthday(t, &w, &d));
    g.run("note", || { note_text(t); drop(gifts_of(t)); });
    let gifts = gifts_of(t);
    g.edit("note_file", t, gifts.len() + 1, || Ok(note_file(&w, &note_text(t), &gifts)));
    let trip = g.run("parse_trip", || parse_trip("trips/a.md", t));
    g.edit("add_back", t, 0, || Ok(add_back(t, &[clean(&w), clean(&x)])));
    if let Some(p) = trip { let new = g.edit("set_plan same", t, 0, || Ok(set_plan(t, &p.plan))); g.same("set_plan", &parse_trip("trips/a.md", &new).plan, &p.plan); }
    g.edit("set_trip", t, 3, || set_trip("trips/a.md", t, &w, &d, &d));
    g.edit("set_list", t, 1, || set_list("lists/a.md", t, &w));
    g.edit("set_pinned", t, 1, || Ok(set_pinned(t, true)));
}
