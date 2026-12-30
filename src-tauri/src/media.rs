//! Phase 7 data, plain Markdown in OneDrive\01_Personal\Life OS\media\:
//!   watch.md   `## Watching`, `## To watch`, `## Watched`; `- Severance · show · S2E4 · ★5 · 2026-11-30`
//!   games.md   `## Playing`, `## Backlog`, `## Finished`; `- Valheim · PC · 40h · ★4`
//!   reading.md `## Reading`, `## To read`, `## Read`; `- Berserk · manga`
//! The pages use only the plan section (To watch, Backlog, To read). Finishing one moves it into the rated history
//! (history.rs); `tidy` moves lines left in the other two sections the same way, so nothing written there is lost.
//! A line is `Title · tag · S2E4 · 40h · ★4 · date`, the parts after the title in any order.
//! Every write changes only the lines it is about; hand edits elsewhere stay.
//! Read is manga and comics. A line of the type `book` from before stays in its file and shows nowhere (`is_book`).

use crate::history;
use crate::notes::{item, read, root, write_atomic};
use chrono::NaiveDate;
use serde::Serialize;
use std::path::{Path, PathBuf};

type R<T> = Result<T, String>;

/// One list line. `line` and `raw` let a write find it again. `tag` is movie or show (watch) or the platform (games).
#[derive(Serialize, Debug, Clone, PartialEq, Default)]
pub struct Entry {
    pub section: String, pub line: usize, pub raw: String, pub title: String, pub tag: String,
    pub progress: Option<String>, pub hours: Option<f64>, pub rating: u8, pub date: Option<String>, pub extra: Vec<String>,
}

/// Start text, then the active, queued and finished section names.
fn spec(file: &str) -> R<(&'static str, [&'static str; 3])> {
    match file {
        "watch" => Ok(("# Watch\n\n## Watching\n\n## To watch\n\n## Watched\n", ["Watching", "To watch", "Watched"])),
        "games" => Ok(("# Games\n\n## Playing\n\n## Backlog\n\n## Finished\n", ["Playing", "Backlog", "Finished"])),
        "reading" => Ok(("# Reading\n\n## Reading\n\n## To read\n\n## Read\n", ["Reading", "To read", "Read"])),
        _ => Err(format!("Unknown file: {file}")),
    }
}

/// The fixed names only, so a typed name never reaches the path.
fn path(dir: &Path, file: &str) -> R<PathBuf> { spec(file)?; Ok(dir.join("media").join(format!("{file}.md"))) }

fn ymd(s: &str) -> Option<NaiveDate> { NaiveDate::parse_from_str(s, "%Y-%m-%d").ok().filter(crate::notes::real) }

fn progress_of(s: &str) -> Option<(u32, u32)> {
    let (a, b) = s.strip_prefix('S')?.split_once('E')?;
    Some((a.parse().ok()?, b.parse().ok()?))
}

fn parse_entry(section: &str, line: usize, raw: &str, body: &str) -> Option<Entry> {
    let mut parts = body.split('·').map(str::trim);
    let title = parts.next().filter(|t| !t.is_empty())?;
    let mut e = Entry { section: section.into(), line, raw: raw.into(), title: title.into(), ..Entry::default() };
    for p in parts.filter(|p| !p.is_empty()) {
        if let Some(r) = p.strip_prefix('★').and_then(|r| r.trim().parse::<u8>().ok()).filter(|r| (1..=5).contains(r)) { e.rating = r; }
        else if let Some(d) = ymd(p) { e.date = Some(d.format("%Y-%m-%d").to_string()); }
        else if let Some((s, n)) = progress_of(p) { e.progress = Some(format!("S{s}E{n}")); }
        else if let Some(h) = p.strip_suffix('h').and_then(|h| h.trim().parse::<f64>().ok()).filter(|h| h.is_finite() && *h >= 0.0) { e.hours = Some(h); }
        else if e.tag.is_empty() { e.tag = p.into(); }
        else { e.extra.push(p.into()); }
    }
    Some(e)
}

fn render(e: &Entry) -> String {
    let mut p = vec![e.title.clone()];
    if !e.tag.is_empty() { p.push(e.tag.clone()); }
    p.extend(e.progress.clone());
    p.extend(e.hours.map(|h| format!("{h}h")));
    p.extend(e.extra.iter().cloned());
    if e.rating > 0 { p.push(format!("★{}", e.rating)); }
    p.extend(e.date.clone());
    format!("- {}", p.join(" · "))
}

fn heading<'a>(l: &'a str, names: &[&'static str; 3]) -> Option<&'static str> {
    let h = l.strip_prefix("## ")?.trim();
    names.iter().find(|n| n.eq_ignore_ascii_case(h)).copied()
}

pub fn parse(file: &str, text: &str) -> R<Vec<Entry>> {
    let names = spec(file)?.1;
    let mut sec = None;
    let mut out = vec![];
    for (i, l) in text.lines().enumerate() {
        if l.starts_with("## ") { sec = heading(l, &names); continue; }
        if let (Some(s), Some(b)) = (sec, item(l)) && let Some(e) = parse_entry(s, i, l, b) { out.push(e); }
    }
    Ok(out)
}

fn lines(text: &str) -> Vec<String> { text.lines().map(String::from).collect() }
fn join(v: &[String]) -> String { let mut s = v.join("\n"); s.push('\n'); s }

/// He reads manga and comics here, no books. What an older version saved with this type stays in the file, and no page, search or
/// question gets it.
pub(crate) fn is_book(tag: &str) -> bool { tag.trim().eq_ignore_ascii_case("book") }
/// The same for a whole line of one of the media lists: `- Dune · book · ★5`.
pub(crate) fn book_line(file: &str, line: &str) -> bool {
    ["media/reading.md", "reading.md", "media/read.md", "media/for-you.md", "media/not-for-me.md"].iter().any(|f| file.eq_ignore_ascii_case(f)) && line.split('·').skip(1).any(is_book)
}

fn clean(s: &str) -> String { s.replace('·', "-").split_whitespace().collect::<Vec<_>>().join(" ") }

/// The line still holds what the window saw; else the file changed under it.
fn find(file: &str, text: &str, line: usize, raw: &str) -> R<Entry> {
    parse(file, text)?.into_iter().find(|e| e.line == line && e.raw == raw).ok_or_else(|| "The file changed. Reload and try again.".into())
}

/// A new line goes under the last line of its section; a missing section is added at the end.
fn put(v: &mut Vec<String>, names: &[&'static str; 3], section: &str, new: String) {
    let Some(s) = v.iter().position(|l| heading(l, names) == Some(section)) else {
        while v.last().is_some_and(|l| l.trim().is_empty()) { v.pop(); }
        v.extend([String::new(), format!("## {section}"), String::new(), new]);
        return;
    };
    let end = v[s + 1..].iter().position(|l| l.starts_with("## ")).map_or(v.len(), |i| s + 1 + i);
    match (s + 1..end).rev().find(|&i| !v[i].trim().is_empty()) {
        Some(i) => v.insert(i + 1, new),
        None => {
            let at = if v.get(s + 1).is_some_and(|l| l.trim().is_empty()) { s + 2 } else { s + 1 };
            let blank_before = at == s + 1;
            v.insert(at.min(v.len()), new);
            if blank_before { v.insert(s + 1, String::new()); }
            if v.get(at + usize::from(blank_before) + 1).is_some_and(|l| l.starts_with("## ")) { v.insert(at + usize::from(blank_before) + 1, String::new()); }
        }
    }
}

fn tag_name(t: &str) -> String { t.trim().to_lowercase() }
pub fn add(file: &str, text: &str, title: &str, tag: &str) -> R<String> {
    let (start, names) = spec(file)?;
    let title = clean(title);
    if title.is_empty() { return Err("Give it a title".into()); }
    let tag = clean(tag);
    let tag = if file == "watch" {
        match tag.to_lowercase().as_str() { t @ ("movie" | "show" | "anime") => t.to_string(), _ => return Err("Choose movie, show or anime".into()) }
    } else if file == "reading" {
        match tag.to_lowercase().as_str() { t @ ("" | "manga" | "comic") => t.to_string(), _ => return Err("Choose manga or comic".into()) }
    } else { tag };
    let known = tag_name(&tag);
    // Planned already, or in the middle of it: a second line would only be a double.
    if parse(file, text)?.iter().any(|x| x.section != names[2] && x.title.to_lowercase() == title.to_lowercase() && (x.tag.is_empty() || known.is_empty() || tag_name(&x.tag) == known)) { return Ok(text.into()); }
    let e = Entry { title, tag, ..Entry::default() };
    let mut v = lines(if text.trim().is_empty() { start } else { text });
    put(&mut v, &names, names[1], render(&e));
    Ok(join(&v))
}

fn replace(v: &mut [String], e: &Entry) { v[e.line] = render(e); }

/// A show or an anime: both are counted in episodes.
fn episodic(tag: &str) -> bool { tag.eq_ignore_ascii_case("show") || tag.eq_ignore_ascii_case("anime") }

/// `kind` is "ep" (S2E9 to S2E10) or "season" (S2E4 to S3E1). A show with no progress counts as S1E1.
pub fn step(file: &str, text: &str, line: usize, raw: &str, kind: &str) -> R<String> {
    let mut e = find(file, text, line, raw)?;
    if file != "watch" || !episodic(&e.tag) { return Err("Only a show or anime has episodes".into()); }
    let (s, n) = progress_of(e.progress.as_deref().unwrap_or("S1E1")).unwrap_or((1, 1));
    e.progress = Some(match kind { "ep" => format!("S{s}E{}", n + 1), "season" => format!("S{}E1", s + 1), _ => return Err(format!("Unknown step: {kind}")) });
    let mut v = lines(text);
    replace(&mut v, &e);
    Ok(join(&v))
}

/// 0 clears the rating. Only a finished line can be rated.
pub fn rate(file: &str, text: &str, line: usize, raw: &str, rating: u8) -> R<String> {
    let mut e = find(file, text, line, raw)?;
    if rating > 5 { return Err("Rate from 1 to 5".into()); }
    if e.section != spec(file)?.1[2] { return Err("Finish it before rating it".into()); }
    e.rating = rating;
    let mut v = lines(text);
    replace(&mut v, &e);
    Ok(join(&v))
}

/// Hours played; 0 clears them.
pub fn set_hours(file: &str, text: &str, line: usize, raw: &str, hours: f64) -> R<String> {
    let mut e = find(file, text, line, raw)?;
    if file != "games" { return Err("Only a game has hours".into()); }
    if !hours.is_finite() || !(0.0..10000.0).contains(&hours) { return Err("Hours must be from 0 to 9999".into()); }
    e.hours = (hours > 0.0).then_some((hours * 10.0).round() / 10.0);
    let mut v = lines(text);
    replace(&mut v, &e);
    Ok(join(&v))
}

pub fn remove(file: &str, text: &str, line: usize, raw: &str) -> R<String> {
    find(file, text, line, raw)?;
    let mut v = lines(text);
    v.remove(line);
    Ok(join(&v))
}

/// Moves a line to the end of another section. A line the move does not need to change stays as written.
pub fn move_to(file: &str, text: &str, line: usize, raw: &str, to: &str, date: &str) -> R<String> {
    let names = spec(file)?.1;
    let to = *names.iter().find(|n| n.eq_ignore_ascii_case(to)).ok_or(format!("Unknown section: {to}"))?;
    let e = find(file, text, line, raw)?;
    if e.section == to { return Ok(text.to_string()); }
    let mut n = e.clone();
    if to == names[2] { n.date = Some(ymd(date).ok_or(format!("Bad date: {date}"))?.format("%Y-%m-%d").to_string()); }
    else { n.date = None; }
    if to == names[0] && file == "watch" && episodic(&n.tag) && n.progress.is_none() { n.progress = Some("S1E1".into()); }
    let mut v = lines(text);
    v.remove(line);
    put(&mut v, &names, to, if n == e { raw.to_string() } else { render(&n) });
    Ok(join(&v))
}

// ---- Into the rated history ----

/// The history list (history.rs) that finished lines of this file go to.
fn history_kind(file: &str) -> R<&'static str> {
    match file { "watch" => Ok("watched"), "reading" => Ok("read"), "games" => Ok("played"), _ => Err(format!("Unknown file: {file}")) }
}

/// A line as a history line: the type where the history knows it (a show is a series), every other part kept in the note.
fn to_history(file: &str, e: &Entry, date: Option<String>) -> history::Entry {
    let t = e.tag.to_lowercase();
    let known: &[&str] = match file { "watch" => &["movie", "series", "anime"], "reading" => &["manga", "comic", "book"], _ => &[] };
    let tag = if file == "watch" && t == "show" { "series".to_string() } else if known.contains(&t.as_str()) { t } else { String::new() };
    let mut note = vec![];
    if tag.is_empty() && !e.tag.is_empty() { note.push(e.tag.clone()); }
    note.extend(e.hours.map(|h| format!("{h}h")));
    note.extend(e.progress.clone());
    note.extend(e.extra.iter().cloned());
    history::Entry { title: e.title.clone(), tag, rating: e.rating, date: date.or_else(|| e.date.clone()), note: note.join(" · "), ..history::Entry::default() }
}

/// Lines in the active section go to the end of the plan section as written; lines in the finished section go into
/// the history text. Returns the two new texts and how many lines moved.
pub fn tidy(file: &str, text: &str, hist: &str) -> R<(String, String, usize)> {
    let names = spec(file)?.1;
    let kind = history_kind(file)?;
    let (mut h, mut gone, mut back) = (hist.to_string(), vec![], vec![]);
    for e in parse(file, text)? {
        if e.section == names[0] { back.push(e.raw.clone()); }
        else if e.section == names[2] { h = history::merge_in(kind, &h, to_history(file, &e, None))?; }
        else { continue; }
        gone.push(e.line);
    }
    if gone.is_empty() { return Ok((text.to_string(), h, 0)); }
    let (mut v, mut cut) = (Vec::<String>::new(), false);
    for (i, l) in lines(text).into_iter().enumerate() {
        if gone.binary_search(&i).is_ok() { cut = true; continue; }
        if cut && l.trim().is_empty() && v.last().is_some_and(|p| p.trim().is_empty()) { continue; } // no double blank where lines left
        cut = false;
        v.push(l);
    }
    for r in back { put(&mut v, &names, names[1], r); }
    Ok((join(&v), h, gone.len()))
}

/// Takes a planned line out and adds it to the history, dated `date`, unrated: the history row rates it.
pub fn done(file: &str, text: &str, hist: &str, line: usize, raw: &str, date: &str) -> R<(String, String)> {
    let e = find(file, text, line, raw)?;
    let d = ymd(date).ok_or(format!("Bad date: {date}"))?.format("%Y-%m-%d").to_string();
    let h = history::put_in(history_kind(file)?, hist, to_history(file, &e, Some(d)))?;
    let mut v = lines(text);
    v.remove(line);
    Ok((join(&v), h))
}

/// What `done` changed: the planned line, and the history line as it was (none: it is new) and as it is, "" when all of it stood there already.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Ticked { line: usize, raw: String, was: Option<String>, now: String }

fn ticked(file: &str, before: &str, after: &str, line: usize, raw: &str) -> R<Ticked> {
    let (kind, old) = (history_kind(file)?, lines(before));
    let (all, title) = (history::parse(kind, after)?, raw.trim_start_matches("- ").split(" · ").next().unwrap_or(""));
    // Ticked twice on one day, its line in the history stays as it is.
    let Some(e) = all.iter().find(|e| !old.contains(&e.raw)).or_else(|| all.iter().rev().find(|e| e.title == title)) else { return Ok(Ticked { line, raw: raw.into(), was: None, now: String::new() }) };
    let was = if old.len() == lines(after).len() { old.get(e.line).cloned() } else { None };
    Ok(Ticked { line, raw: raw.into(), was, now: e.raw.clone() })
}

/// Takes `done` back. The title may have got its stars since, so its line is known by its name and kind too: a film and a series can have one name.
pub fn undone(file: &str, text: &str, hist: &str, t: &Ticked) -> R<(String, String)> {
    let (names, kind) = (spec(file)?.1, history_kind(file)?);
    let (mut v, mut h) = (lines(text), lines(hist));
    if let Some(now) = history::parse(kind, &t.now)?.pop() {
        let all = history::parse(kind, hist)?;
        let at = all.iter().rev().find(|e| e.raw == t.now).or_else(|| all.iter().rev().find(|e| e.title == now.title && e.tag == now.tag)).ok_or("It is not in the list any more.")?.line;
        match &t.was { Some(w) => h[at] = w.clone(), None => { h.remove(at); } }
    }
    let own = v.iter().take(t.line).rev().find_map(|l| heading(l, &names));
    if t.line <= v.len() && own == Some(names[1]) { v.insert(t.line, t.raw.clone()); } else { put(&mut v, &names, names[1], t.raw.clone()); }
    Ok((join(&v), if t.now.is_empty() { hist.into() } else { join(&h) }))
}

// ---- Commands ----

/// The history file is written first, so a stop half way leaves the line in both files, never in neither. Should the second
/// write fail, the history is put back as it was: pressed again, the line would stand there twice.
fn both(file: &str, f: impl FnOnce(&str, &str) -> R<(String, String)>) -> R<()> { both_in(&root(), file, f) }
fn both_in(d: &Path, file: &str, f: impl FnOnce(&str, &str) -> R<(String, String)>) -> R<()> {
    let (p, hp) = (path(d, file)?, history::path(d, history_kind(file)?)?);
    let (t, h) = (read(&p)?, read(&hp)?);
    let (t2, h2) = f(&t, &h)?;
    if h2 != h { write_atomic(&hp, &h2)?; }
    if t2 != t { write_atomic(&p, &t2).inspect_err(|_| if h2 != h && read(&hp).is_ok_and(|now| now == h2) { let _ = write_atomic(&hp, &h); })?; }
    Ok(())
}

/// Run when a page opens: empties the active and finished sections the pages no longer show (see `tidy`).
#[tauri::command(async)]
pub fn media_tidy(file: String) -> R<usize> {
    let _saving = crate::notes::saving();
    let mut n = 0;
    both(&file, |t, h| { let (a, b, k) = tidy(&file, t, h)?; n = k; Ok((a, b)) })?;
    Ok(n)
}

#[tauri::command(async)]
pub fn media_done(file: String, line: usize, raw: String, date: String) -> R<Ticked> {
    let _saving = crate::notes::saving();
    let mut back = None;
    both(&file, |t, h| { let (a, b) = done(&file, t, h, line, &raw, &date)?; back = Some(ticked(&file, h, &b, line, &raw)?); Ok((a, b)) })?;
    back.ok_or_else(|| "Nothing changed.".into())
}

#[tauri::command(async)]
pub fn media_undone(file: String, ticked: Ticked) -> R<()> { let _saving = crate::notes::saving(); both(&file, |t, h| undone(&file, t, h, &ticked)) }

fn change(file: &str, f: impl FnOnce(&str) -> R<String>) -> R<()> {
    let p = path(&root(), file)?;
    write_atomic(&p, &f(&read(&p)?)?)
}

/// The lines the page shows: all but the books of before.
fn listed(file: &str, text: &str) -> R<Vec<Entry>> { parse(file, text).map(|v| v.into_iter().filter(|e| !is_book(&e.tag)).collect()) }

#[tauri::command(async)]
pub fn media_list(file: String) -> R<Vec<Entry>> { listed(&file, &read(&path(&root(), &file)?)?) }

#[tauri::command(async)]
pub fn media_add(file: String, title: String, tag: String) -> R<()> { let _saving = crate::notes::saving(); change(&file, |t| add(&file, t, &title, &tag)) }

#[tauri::command(async)]
pub fn media_move(file: String, line: usize, raw: String, to: String, date: String) -> R<()> { let _saving = crate::notes::saving(); change(&file, |t| move_to(&file, t, line, &raw, &to, &date)) }

#[tauri::command(async)]
pub fn media_step(file: String, line: usize, raw: String, kind: String) -> R<()> { let _saving = crate::notes::saving(); change(&file, |t| step(&file, t, line, &raw, &kind)) }

#[tauri::command(async)]
pub fn media_rate(file: String, line: usize, raw: String, rating: u8) -> R<()> { let _saving = crate::notes::saving(); change(&file, |t| rate(&file, t, line, &raw, rating)) }

/// Where a show stands, such as "S2E5".
pub(crate) fn media_at(file: String, line: usize, raw: String, progress: String) -> R<()> {
    let _saving = crate::notes::saving();
    change(&file, |t| {
        let mut e = find(&file, t, line, &raw)?;
        if file != "watch" || !episodic(&e.tag) { return Err("Only a show or anime has episodes".into()); }
        e.progress = Some(progress);
        let mut v = lines(t);
        replace(&mut v, &e);
        Ok(join(&v))
    })
}

#[tauri::command(async)]
pub fn media_hours(file: String, line: usize, raw: String, hours: f64) -> R<()> { let _saving = crate::notes::saving(); change(&file, |t| set_hours(&file, t, line, &raw, hours)) }

#[tauri::command(async)]
pub fn media_remove(file: String, line: usize, raw: String) -> R<String> {
    let _saving = crate::notes::saving();
    crate::recycle::cut(&path(&root(), &file)?, "deleted in Life OS media", || change(&file, |t| remove(&file, t, line, &raw)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: &str = "# Watch\n\nnotes by hand\n\n## Watching\n\n- Severance · show · S2E4\n- Dune · movie\n\n## To watch\n\n- Andor · show\n\n## Watched\n\n- Heat · movie · ★5 · 2026-11-30\n- Hand note\n";

    fn at(file: &str, text: &str, title: &str) -> Entry { parse(file, text).unwrap().into_iter().find(|e| e.title == title).unwrap() }

    #[test]
    fn planned_twice_stands_there_once() {
        let one = add("games", "", "Terraria", "").unwrap();
        assert_eq!(add("games", &one, "terraria", "").unwrap(), one);
        assert_eq!(add("watch", W, "Andor", "show").unwrap(), W);
        assert_ne!(add("watch", W, "Andor", "movie").unwrap(), W, "another kind is another title");
        assert_ne!(add("watch", W, "Heat", "movie").unwrap(), W, "watched before, and planned again");
    }

    #[test]
    fn finished_twice_after_a_save_that_failed_stands_in_the_history_once() {
        use std::os::windows::fs::OpenOptionsExt;
        let d = std::env::temp_dir().join(format!("life-os-media-both-{}", std::process::id()));
        std::fs::create_dir_all(d.join("media")).unwrap();
        let plan = d.join("media").join("watch.md");
        std::fs::write(&plan, W).unwrap();
        let e = at("watch", W, "Andor");
        let press = || both_in(&d, "watch", |t, h| done("watch", t, h, e.line, &e.raw, "2026-12-25"));
        let held = std::fs::OpenOptions::new().read(true).share_mode(1).open(&plan).unwrap(); // others may read it, and no more
        assert!(press().is_err() && read(&plan).unwrap() == W);
        drop(held);
        press().unwrap();
        let h = read(&history::path(&d, "watched").unwrap()).unwrap();
        assert_eq!(h.matches("Andor").count(), 1, "{h}");
        assert!(!read(&plan).unwrap().contains("Andor"));
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn parses_parts_in_any_order() {
        let e = at("watch", "## Watched\n- Severance · show · S2E10 · ★4 · 2026-11-30\n", "Severance");
        assert_eq!((e.tag.as_str(), e.progress.as_deref(), e.rating, e.date.as_deref(), e.section.as_str()), ("show", Some("S2E10"), 4, Some("2026-11-30"), "Watched"));
        let g = at("games", "## finished\n* Valheim · PC · 40.5h · ★4 · Co-op\n", "Valheim");
        assert_eq!((g.tag.as_str(), g.hours, g.rating, g.extra.clone()), ("PC", Some(40.5), 4, vec!["Co-op".to_string()]));
        assert_eq!(render(&g), "- Valheim · PC · 40.5h · Co-op · ★4");
    }

    #[test]
    fn a_book_of_before_stays_in_the_file_and_shows_nowhere() {
        let t = "# Reading\n\n## To read\n\n- Dune · book\n- Berserk · manga\n- Saga\n";
        assert_eq!(listed("reading", t).unwrap().iter().map(|e| e.title.as_str()).collect::<Vec<_>>(), ["Berserk", "Saga"]);
        let more = add("reading", t, "Vagabond", "manga").unwrap();
        assert!(more.contains("- Dune · book\n") && more.ends_with("- Vagabond · manga\n"));
        assert!(add("reading", t, "Circe", "book").is_err());
        assert!(book_line("media/read.md", "- Dune · BOOK · ★5") && !book_line("media/read.md", "- The Book of Books · manga") && !book_line("notes/a.md", "- Dune · book"));
    }

    #[test]
    fn ignores_lines_outside_known_sections() {
        let t = "- loose\n## Ideas\n- Nope · show\n## Watching\n- Yes\n";
        assert_eq!(parse("watch", t).unwrap().len(), 1);
    }

    #[test]
    fn episode_steps() {
        let e = at("watch", W, "Severance");
        assert!(step("watch", W, e.line, "x", "ep").is_err());
        assert!(step("watch", W, e.line, &e.raw, "ep").unwrap().contains("- Severance · show · S2E5\n"));
        let t = "## Watching\n- Show · show · S2E9\n";
        assert!(step("watch", t, 1, "- Show · show · S2E9", "ep").unwrap().contains("S2E10"));
        assert!(step("watch", t, 1, "- Show · show · S2E9", "season").unwrap().contains("S3E1"));
        let d = at("watch", W, "Dune");
        assert!(step("watch", W, d.line, &d.raw, "ep").is_err());
        let bare = "## Watching\n- Bare · show\n";
        assert!(step("watch", bare, 1, "- Bare · show", "ep").unwrap().contains("S1E2"));
    }

    #[test]
    fn move_keeps_hand_edits_and_dates() {
        let e = at("watch", W, "Severance");
        let out = move_to("watch", W, e.line, &e.raw, "watched", "2026-12-19").unwrap();
        assert!(out.contains("notes by hand") && out.contains("- Hand note"));
        assert!(out.contains("- Heat · movie · ★5 · 2026-11-30\n- Hand note\n- Severance · show · S2E4 · 2026-12-19\n"), "{out}");
        assert!(!out.contains("- Severance · show · S2E4\n"));
        let a = at("watch", W, "Andor");
        let out = move_to("watch", W, a.line, &a.raw, "Watching", "").unwrap();
        assert!(out.contains("- Dune · movie\n- Andor · show · S1E1\n\n## To watch"), "{out}");
        // back from Watched drops the date
        let h = at("watch", W, "Heat");
        let out = move_to("watch", W, h.line, &h.raw, "To watch", "").unwrap();
        assert!(out.contains("- Andor · show\n- Heat · movie · ★5\n"), "{out}");
    }

    #[test]
    fn untouched_line_moves_verbatim() {
        let t = "## Backlog\n-   Odd   ·  PC  ·  ★3\n\n## Playing\n";
        let e = at("games", t, "Odd");
        let out = move_to("games", t, e.line, &e.raw, "Playing", "").unwrap();
        assert!(out.contains("## Playing\n-   Odd   ·  PC  ·  ★3\n") || out.contains("## Playing\n\n-   Odd"), "{out}");
    }

    #[test]
    fn move_into_empty_or_missing_section() {
        let t = "## Playing\n\n## Backlog\n- A · PC\n";
        let e = at("games", t, "A");
        let out = move_to("games", t, e.line, &e.raw, "Playing", "").unwrap();
        assert_eq!(out, "## Playing\n\n- A · PC\n\n## Backlog\n");
        let t2 = "## Backlog\n- A · PC\n";
        let e = at("games", t2, "A");
        assert_eq!(move_to("games", t2, e.line, &e.raw, "Finished", "2026-12-19").unwrap(), "## Backlog\n\n## Finished\n\n- A · PC · 2026-12-19\n");
        assert!(move_to("games", t2, e.line, &e.raw, "Nowhere", "").is_err());
        assert!(move_to("games", t2, e.line, &e.raw, "Finished", "soon").is_err());
    }

    #[test]
    fn add_rate_hours_remove() {
        let out = add("watch", "", "  Dark  ·  Matter ", "Show").unwrap();
        assert_eq!(out, "# Watch\n\n## Watching\n\n## To watch\n\n- Dark - Matter · show\n\n## Watched\n");
        assert!(add("watch", &out, "X", "book").is_err());
        let a = add("watch", "", "Frieren", "Anime").unwrap();
        assert!(a.contains("- Frieren · anime\n"));
        let e = at("watch", &a, "Frieren");
        assert!(step("watch", &a, e.line, &e.raw, "ep").unwrap().contains("- Frieren · anime · S1E2\n"));
        assert!(add("watch", &out, "  ", "movie").is_err());
        assert!(add("games", "", "Hades", "").unwrap().contains("## Backlog\n\n- Hades\n"));
        let h = at("watch", W, "Heat");
        assert!(rate("watch", W, h.line, &h.raw, 3).unwrap().contains("- Heat · movie · ★3 · 2026-11-30"));
        assert!(rate("watch", W, h.line, &h.raw, 6).is_err());
        let d = at("watch", W, "Dune");
        assert!(rate("watch", W, d.line, &d.raw, 3).is_err());
        let g = "## Playing\n- Valheim · PC · 40h\n";
        assert!(set_hours("games", g, 1, "- Valheim · PC · 40h", 41.25).unwrap().contains("PC · 41.3h"));
        assert_eq!(set_hours("games", g, 1, "- Valheim · PC · 40h", 41.5).unwrap(), "## Playing\n- Valheim · PC · 41.5h\n");
        assert_eq!(set_hours("games", g, 1, "- Valheim · PC · 40h", 0.0).unwrap(), "## Playing\n- Valheim · PC\n");
        assert!(set_hours("games", g, 1, "- Valheim · PC · 40h", f64::NAN).is_err());
        assert_eq!(remove("games", g, 1, "- Valheim · PC · 40h").unwrap(), "## Playing\n");
        assert!(remove("games", g, 1, "stale").is_err());
    }

    #[test]
    fn tidy_moves_active_to_plan_and_finished_to_history() {
        let hist = "# Watched\n\n- Heat · movie · ★5 · 2026-11-30\n";
        let (t, h, n) = tidy("watch", W, hist).unwrap();
        assert_eq!(n, 4);
        assert_eq!(t, "# Watch\n\nnotes by hand\n\n## Watching\n\n## To watch\n\n- Andor · show\n- Severance · show · S2E4\n- Dune · movie\n\n## Watched\n\n");
        assert_eq!(h, hist.to_string() + "- Hand note\n"); // Heat was there already; the hand line comes over as it reads
        assert_eq!(tidy("watch", &t, &h).unwrap(), (t.clone(), h.clone(), 0));
        let (g, gh, _) = tidy("games", "## Playing\n- Hades II · PC · 12h\n## Finished\n- Valheim · PC · 40h · Co-op · ★4 · 2026-01-02\n- Old · Switch\n", "").unwrap();
        assert_eq!(g, "## Playing\n## Finished\n\n## Backlog\n\n- Hades II · PC · 12h\n"); // no Backlog yet: it is added at the end
        assert_eq!(gh, "# Played\n\n- Valheim · ★4 · 2026-01-02 · PC · 40h · Co-op\n- Old · Switch\n");
        let (_, sh, _) = tidy("watch", "## Watched\n- Dark · show · S3E8 · ★4\n", "").unwrap();
        assert_eq!(sh, "# Watched\n\n- Dark · series · ★4 · S3E8\n");
    }

    #[test]
    fn done_moves_a_planned_line_to_the_history() {
        let a = at("watch", W, "Andor");
        let (t, h) = done("watch", W, "# Watched\n\n", a.line, &a.raw, "2026-12-20").unwrap();
        assert!(!t.contains("Andor") && t.contains("- Dune · movie"));
        assert_eq!(h, "# Watched\n\n- Andor · series · 2026-12-20\n");
        assert!(done("watch", W, "", a.line, "stale", "2026-12-20").is_err());
        assert!(done("watch", W, "", a.line, &a.raw, "soon").is_err());
        assert!(add("reading", "", "Berserk", "Manga").unwrap().contains("## To read\n\n- Berserk · manga\n"));
        assert!(add("reading", "", "X", "movie").is_err());
    }

    #[test]
    fn a_tick_is_taken_back_with_its_stars() {
        let a = at("watch", W, "Andor");
        for hist in ["# Watched\n\n- Heat · movie · ★5\n", "# Watched\n\n- Andor · series · ★4 · 2024-01-02\n- Heat · movie\n", "# Watched\n\n- Andor · series · 2026-12-20\n"] {
            let (t, h) = done("watch", W, hist, a.line, &a.raw, "2026-12-20").unwrap();
            let back = ticked("watch", hist, &h, a.line, &a.raw).unwrap();
            assert_eq!(undone("watch", &t, &h, &back).unwrap(), (W.to_string(), hist.to_string()));
            let e = history::parse("watched", &h).unwrap().into_iter().find(|e| e.title == "Andor").unwrap();
            let rated = history::rate("watched", &h, e.line, &e.raw, 2).unwrap();
            assert_eq!(undone("watch", &t, &rated, &back).unwrap(), (W.to_string(), hist.to_string()));
            assert!(undone("watch", &t, "# Watched\n", &back).is_err());
        }
        // A film with its name stands under it: that one keeps its line.
        let hist = "# Watched\n\n- Andor · series · ★4 · 2024-01-02\n- Andor · movie · ★5\n";
        let (t, h) = done("watch", W, hist, a.line, &a.raw, "2026-12-20").unwrap();
        let back = ticked("watch", hist, &h, a.line, &a.raw).unwrap();
        let e = history::parse("watched", &h).unwrap().into_iter().find(|e| e.tag == "series").unwrap();
        let rated = history::rate("watched", &h, e.line, &e.raw, 2).unwrap();
        assert_eq!(undone("watch", &t, &rated, &back).unwrap(), (W.to_string(), hist.to_string()));
    }

    #[test]
    fn a_tick_of_a_title_finished_today_takes_it_off_the_plan() {
        let (plan, hist) = ("# Watch\n\n## To watch\n\n- Heat · movie\n", "# Watched\n\n- Heat · movie · ★5 · 2026-12-20\n");
        let e = at("watch", plan, "Heat");
        let (t, h) = done("watch", plan, hist, e.line, &e.raw, "2026-12-20").unwrap();
        assert_eq!((t.contains("Heat"), h.as_str()), (false, hist));
        let back = ticked("watch", hist, &h, e.line, &e.raw).unwrap();
        assert_eq!(undone("watch", &t, &h, &back).unwrap(), (plan.to_string(), hist.to_string()));
    }

    #[test]
    fn paths_stay_inside_media() {
        let d = Path::new("C:/data");
        assert!(path(d, "watch").unwrap().ends_with("media/watch.md"));
        for bad in ["../x", "watch.md", "", "goals", "..\\watch"] { assert!(path(d, bad).is_err(), "{bad}"); }
    }
}

/// For fuzz.rs: what this module does with the text of a file.
#[cfg(test)]
pub(crate) fn shake(g: &mut crate::fuzz::Gen, t: &str) {
    let (w, x, d) = (g.word(), g.word(), g.day());
    let (n, raw) = g.line(t);
    for file in ["watch", "games", "reading"] {
        let own = g.run("parse", || parse(file, t));
        let Some(Ok(all)) = own else { continue };
        let k = g.below(all.len());
        let (n, raw) = all.get(k).map_or((n, raw.clone()), |e| (e.line, e.raw.clone()));
        g.edit("add", t, 0, || add(file, t, &w, &x));
        g.edit("step", t, 1, || step(file, t, n, &raw, "episode"));
        g.edit("rate", t, 1, || rate(file, t, n, &raw, 5));
        g.edit("set_hours", t, 1, || set_hours(file, t, n, &raw, f64::MAX));
        g.edit("remove", t, 1, || remove(file, t, n, &raw));
        g.edit("move_to", t, 1, || move_to(file, t, n, &raw, "Done", &d));
        if t.len() < 50_000 { g.run("tidy", || drop(tidy(file, t, t))); } // once for an old file: each line looks through the whole history
        g.run("done", || drop(done(file, t, t, n, &raw, &d)));
    }
    g.run("progress_of", || { progress_of(&w); });
}
