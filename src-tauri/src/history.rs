//! What the user has already watched, read or played, rated from 1 to 5 stars. Plain Markdown in OneDrive\01_Personal\Life OS\media\:
//!   watched.md  `- Heat · movie · ★5 · 2026-11-30 · rewatch soon`    read.md  `- Berserk · manga · ★5 · 2026-10-02`    played.md  `- Celeste · ★5 · 2026-08-09`
//! The parts after the title come in any order: a type word, `★n`, a date, anything else is the note.
//! Every write changes only the line it is about; hand edits elsewhere stay.

use crate::media::is_book;
use crate::notes::{item, read, root, write_atomic};
use chrono::NaiveDate;
use serde::Serialize;
use std::path::{Path, PathBuf};

type R<T> = Result<T, String>;

#[derive(Serialize, Debug, Clone, PartialEq, Default)]
pub struct Entry { pub line: usize, pub raw: String, pub title: String, pub tag: String, pub rating: u8, pub date: Option<String>, pub note: String }

/// File title and the type words allowed for that kind. `played` has no types.
fn spec(kind: &str) -> R<(&'static str, &'static [&'static str])> {
    match kind {
        "watched" => Ok(("# Watched\n\n", &["movie", "series", "anime"])),
        "read" => Ok(("# Read\n\n", &["manga", "comic", "book"])),
        "played" => Ok(("# Played\n\n", &[])),
        _ => Err(format!("Unknown history: {kind}")),
    }
}

/// The three fixed names only, so a typed name never reaches the path.
pub(crate) fn path(dir: &Path, kind: &str) -> R<PathBuf> { spec(kind)?; Ok(dir.join("media").join(format!("{kind}.md"))) }

fn ymd(s: &str) -> Option<String> { NaiveDate::parse_from_str(s, "%Y-%m-%d").ok().map(|d| d.format("%Y-%m-%d").to_string()) }

fn parse_entry(types: &[&str], line: usize, raw: &str, body: &str) -> Option<Entry> {
    let mut parts = body.split('·').map(str::trim);
    let title = parts.next().filter(|t| !t.is_empty())?;
    let mut e = Entry { line, raw: raw.into(), title: title.into(), ..Entry::default() };
    let mut note = vec![];
    for p in parts.filter(|p| !p.is_empty()) {
        if let Some(r) = p.strip_prefix('★').and_then(|r| r.trim().parse::<u8>().ok()).filter(|r| (1..=5).contains(r) && e.rating == 0) { e.rating = r; } // a second one stays, in the note
        else if e.date.is_none() && let Some(d) = ymd(p) { e.date = Some(d); }
        else if e.tag.is_empty() && types.contains(&p.to_lowercase().as_str()) { e.tag = p.to_lowercase(); }
        else { note.push(p); }
    }
    e.note = note.join(" · ");
    Some(e)
}

fn render(e: &Entry) -> String {
    let mut p = vec![e.title.clone()];
    if !e.tag.is_empty() { p.push(e.tag.clone()); }
    if e.rating > 0 { p.push(format!("★{}", e.rating)); }
    p.extend(e.date.clone());
    if !e.note.is_empty() { p.push(e.note.clone()); }
    format!("- {}", p.join(" · "))
}

pub fn parse(kind: &str, text: &str) -> R<Vec<Entry>> {
    let types = spec(kind)?.1;
    Ok(text.lines().enumerate().filter_map(|(i, l)| parse_entry(types, i, l, item(l)?)).collect())
}

fn lines(text: &str) -> Vec<String> { text.lines().map(String::from).collect() }
fn join(v: &[String]) -> String { let mut s = v.join("\n"); s.push('\n'); s }
fn clean(s: &str) -> String { s.replace('·', "-").split_whitespace().collect::<Vec<_>>().join(" ") }

/// The line still holds what the window saw; else the file changed under it.
fn find(kind: &str, text: &str, line: usize, raw: &str) -> R<Entry> {
    parse(kind, text)?.into_iter().find(|e| e.line == line && e.raw == raw).ok_or_else(|| "The file changed. Reload and try again.".into())
}

/// Checks the typed fields and builds the entry they describe.
fn build(kind: &str, title: &str, tag: &str, rating: u8, date: &str, note: &str) -> R<Entry> {
    let title = clean(title);
    if title.is_empty() { return Err("Give it a title".into()); }
    let tag = clean(tag).to_lowercase();
    if !tag.is_empty() && (is_book(&tag) || !spec(kind)?.1.contains(&tag.as_str())) { return Err(format!("Unknown type: {tag}")); }
    if rating > 5 { return Err("Rate from 1 to 5".into()); }
    let date = if date.trim().is_empty() { None } else { Some(ymd(date.trim()).ok_or(format!("Bad date: {date}"))?) };
    Ok(Entry { title, tag, rating, date, note: clean(note), ..Entry::default() })
}

pub fn add(kind: &str, text: &str, e: Entry) -> R<String> {
    let mut v = lines(if text.trim().is_empty() { spec(kind)?.0 } else { text });
    while v.last().is_some_and(|l| l.trim().is_empty()) && v.len() > 2 { v.pop(); }
    v.push(render(&e));
    Ok(join(&v))
}

/// Adds `e` as what he says now. A title that is there already, of the same kind, keeps its one line: the new stars and day count,
/// and those of before go into its note.
pub(crate) fn put_in(kind: &str, text: &str, mut e: Entry) -> R<String> {
    let same = |x: &Entry| x.title.to_lowercase() == e.title.to_lowercase() && is_book(&x.tag) == is_book(&e.tag) && (x.tag.is_empty() || e.tag.is_empty() || x.tag == e.tag);
    let Some(x) = parse(kind, text)?.into_iter().rfind(same) else { return add(kind, text, e) };
    let mut v = lines(text);
    let mut now = x.clone();
    if e.rating > 0 { std::mem::swap(&mut now.rating, &mut e.rating); }
    if e.date.is_some() { std::mem::swap(&mut now.date, &mut e.date); }
    if now == x && e.note.is_empty() && (e.tag.is_empty() || e.tag == x.tag) { return Ok(text.to_string()); }
    v[x.line] = render(&now);
    e.title = x.title;
    // What was there before is now what comes in, so nothing of it is lost.
    let t = join(&v);
    merge_line(&t, now, e)
}

/// Adds `e`, unless a line with the same title is there already: then that line only gains what it lacks
/// (rating, date, type, note), so moving the same item in twice never makes two lines or drops a part.
/// A rating or date that differs from the line's own goes into its note ("also ★3 2020-01-01"), so neither is lost.
pub(crate) fn merge_in(kind: &str, text: &str, e: Entry) -> R<String> {
    let Some(x) = parse(kind, text)?.into_iter().find(|x| x.title.eq_ignore_ascii_case(&e.title) && is_book(&x.tag) == is_book(&e.tag)) else { return add(kind, text, e) };
    merge_line(text, x, e)
}
fn merge_line(text: &str, mut x: Entry, mut e: Entry) -> R<String> {
    let mut also = vec![];
    if x.rating != 0 && e.rating != 0 && x.rating != e.rating { also.push(format!("★{}", e.rating)); }
    if let (Some(a), Some(b)) = (&x.date, &e.date) { if a != b { also.push(b.clone()); } }
    if !also.is_empty() { let a = format!("also {}", also.join(" ")); e.note = if e.note.is_empty() { a } else { format!("{a} · {}", e.note) }; }
    let was = x.clone();
    if x.rating == 0 { x.rating = e.rating; }
    if x.date.is_none() { x.date = e.date; }
    if x.tag.is_empty() { x.tag = e.tag; }
    if x.note.is_empty() { x.note = e.note; } else if !e.note.is_empty() && !x.note.contains(&e.note) { x.note = format!("{} · {}", x.note, e.note); }
    if x == was { return Ok(text.to_string()); }
    let mut v = lines(text);
    v[x.line] = render(&x);
    Ok(join(&v))
}

pub fn edit(kind: &str, text: &str, line: usize, raw: &str, mut e: Entry) -> R<String> {
    let was = find(kind, text, line, raw)?;
    if e.note == clean(&was.note) { e.note = was.note; } // a note he did not touch stays to the letter
    let mut v = lines(text);
    v[line] = render(&e);
    Ok(join(&v))
}

/// 0 clears the rating. Everything else on the line stays as written.
pub fn rate(kind: &str, text: &str, line: usize, raw: &str, rating: u8) -> R<String> {
    if rating > 5 { return Err("Rate from 1 to 5".into()); }
    let mut e = find(kind, text, line, raw)?;
    e.rating = rating;
    let mut v = lines(text);
    v[line] = render(&e);
    Ok(join(&v))
}

pub fn remove(kind: &str, text: &str, line: usize, raw: &str) -> R<String> {
    find(kind, text, line, raw)?;
    let mut v = lines(text);
    v.remove(line);
    Ok(join(&v))
}

fn change(kind: &str, f: impl FnOnce(&str) -> R<String>) -> R<()> {
    let p = path(&root(), kind)?;
    write_atomic(&p, &f(&read(&p)?)?)
}

/// The lines the page shows: all but the books of before (media.rs), which stay in the file.
fn listed(kind: &str, text: &str) -> R<Vec<Entry>> { parse(kind, text).map(|v| v.into_iter().filter(|e| !is_book(&e.tag)).collect()) }

#[tauri::command(async)]
pub fn history_list(kind: String) -> R<Vec<Entry>> { listed(&kind, &read(&path(&root(), &kind)?)?) }

#[tauri::command(async)]
pub fn history_add(kind: String, title: String, tag: String, rating: u8, date: String, note: String) -> R<()> {
    let _saving = crate::notes::saving();
    let e = build(&kind, &title, &tag, rating, &date, &note)?;
    change(&kind, |t| put_in(&kind, t, e))
}

#[tauri::command(async)]
#[allow(clippy::too_many_arguments)]
pub fn history_edit(kind: String, line: usize, raw: String, title: String, tag: String, rating: u8, date: String, note: String) -> R<()> {
    let _saving = crate::notes::saving();
    let e = build(&kind, &title, &tag, rating, &date, &note)?;
    change(&kind, |t| edit(&kind, t, line, &raw, e))
}

#[tauri::command(async)]
pub fn history_rate(kind: String, line: usize, raw: String, rating: u8) -> R<()> { let _saving = crate::notes::saving(); change(&kind, |t| rate(&kind, t, line, &raw, rating)) }

#[tauri::command(async)]
pub fn history_remove(kind: String, line: usize, raw: String) -> R<String> {
    let _saving = crate::notes::saving();
    crate::recycle::cut(&path(&root(), &kind)?, "deleted in Life OS history", || change(&kind, |t| remove(&kind, t, line, &raw)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: &str = "# Watched\n\nmy own words\n\n- Heat · movie · ★5 · 2026-11-30 · rewatch soon\n- ★4 Hand note\n- Dune · 2026-01-02 · ANIME · ★3 · a · b\n";

    fn at(text: &str, title: &str) -> Entry { parse("watched", text).unwrap().into_iter().find(|e| e.title == title).unwrap() }

    #[test]
    fn parses_parts_in_any_order() {
        let e = at(W, "Dune");
        assert_eq!((e.tag.as_str(), e.rating, e.date.as_deref(), e.note.as_str()), ("anime", 3, Some("2026-01-02"), "a · b"));
        assert_eq!(render(&e), "- Dune · anime · ★3 · 2026-01-02 · a · b");
        assert_eq!(at(W, "Heat").note, "rewatch soon");
        assert_eq!(parse("watched", W).unwrap().len(), 3);
        let twice = "- Heat · movie · ★5 · 2020-01-01 · ★3 · 2026-11-30";
        assert_eq!(render(&at(twice, "Heat")), "- Heat · movie · ★5 · 2020-01-01 · ★3 · 2026-11-30", "seen twice: neither date nor rating is lost");
        assert_eq!(parse("played", "- Celeste · movie\n").unwrap()[0].note, "movie"); // played has no types
    }

    #[test]
    fn add_rate_edit_remove_keep_other_lines() {
        let e = build("watched", " Arrival ", "Movie", 4, "2026-12-20", "slow · good").unwrap();
        assert_eq!(render(&e), "- Arrival · movie · ★4 · 2026-12-20 · slow - good");
        let t = add("watched", W, e).unwrap();
        assert!(t.starts_with(W) && t.ends_with("- Arrival · movie · ★4 · 2026-12-20 · slow - good\n"));
        assert!(add("read", "", build("read", "Berserk", "manga", 0, "", "").unwrap()).unwrap().starts_with("# Read\n\n- Berserk · manga\n"));
        let h = at(W, "Heat");
        let r = rate("watched", W, h.line, &h.raw, 2).unwrap();
        assert_eq!(r, W.replace("★5", "★2"));
        assert!(rate("watched", W, h.line, &h.raw, 6).is_err());
        assert!(rate("watched", W, h.line, "stale", 2).is_err());
        let x = edit("watched", W, h.line, &h.raw, build("watched", "Heat", "", 0, "", "").unwrap()).unwrap();
        assert_eq!(x, W.replace("- Heat · movie · ★5 · 2026-11-30 · rewatch soon", "- Heat"));
        let d = at(W, "Dune");
        let x = edit("watched", W, d.line, &d.raw, build("watched", "Dune 2", "anime", 3, "2026-01-02", &d.note).unwrap()).unwrap();
        assert!(x.ends_with("- Dune 2 · anime · ★3 · 2026-01-02 · a · b\n"), "a new title leaves the note alone: {x}");
        assert_eq!(remove("watched", W, h.line, &h.raw).unwrap(), W.replace("- Heat · movie · ★5 · 2026-11-30 · rewatch soon\n", ""));
    }

    #[test]
    fn a_title_that_is_there_keeps_one_line() {
        let put = |t: &str, title: &str, tag: &str, r: u8, d: &str| put_in("watched", t, build("watched", title, tag, r, d, "").unwrap()).unwrap();
        let one = put("", "Tiny Show", "series", 0, "2026-12-01");
        assert_eq!(put(&one, "Tiny Show", "series", 0, "2026-12-01"), one, "the same twice changes nothing");
        assert!(put(&one, "tiny show", "", 4, "2026-12-02").ends_with("- Tiny Show · series · ★4 · 2026-12-02 · also 2026-12-01\n"));
        assert!(put("- Heat · movie · ★5 · 2026-11-30\n", "Heat", "movie", 3, "2026-12-02").ends_with("- Heat · movie · ★3 · 2026-12-02 · also ★5 2026-11-30\n"));
        assert_eq!(put("- Avatar · movie\n", "Avatar", "anime", 0, "").lines().count(), 2, "another kind is another title");
        let w = put(W, "Heat", "movie", 5, "2026-11-30");
        assert_eq!(w, W);
    }

    #[test]
    fn merge_in_adds_new_and_fills_gaps_once() {
        let n = merge_in("watched", W, build("watched", "Arrival", "movie", 4, "2026-12-01", "").unwrap()).unwrap();
        assert!(n.starts_with(W) && n.ends_with("- Arrival · movie · ★4 · 2026-12-01\n"));
        // Heat is there with ★5: an old ★3 line does not overwrite it; its rating, date and note go into the note
        let h = merge_in("watched", W, build("watched", "heat", "movie", 3, "2020-01-01", "cinema").unwrap()).unwrap();
        assert!(h.contains("- Heat · movie · ★5 · 2026-11-30 · rewatch soon · also ★3 2020-01-01 · cinema\n"), "{h}");
        assert_eq!(merge_in("watched", &h, build("watched", "Heat", "", 3, "2020-01-01", "cinema").unwrap()).unwrap(), h);
        assert_eq!(merge_in("watched", &h, build("watched", "Heat", "", 0, "", "cinema").unwrap()).unwrap(), h);
        let bare = "# Played\n\n- Celeste\n";
        assert_eq!(merge_in("played", bare, Entry { title: "Celeste".into(), rating: 4, date: Some("2026-08-09".into()), note: "PC · 12h".into(), ..Entry::default() }).unwrap(), "# Played\n\n- Celeste · ★4 · 2026-08-09 · PC · 12h\n");
    }

    #[test]
    fn a_book_of_before_is_hidden_and_never_swallows_a_manga() {
        let t = "# Read\n\n- Dune · book · ★5\n- Berserk · manga · ★5\n";
        assert_eq!(listed("read", t).unwrap().iter().map(|e| e.title.as_str()).collect::<Vec<_>>(), ["Berserk"]);
        assert!(build("read", "Circe", "book", 0, "", "").is_err());
        let m = merge_in("read", t, build("read", "Dune", "comic", 4, "", "").unwrap()).unwrap();
        assert_eq!(m, format!("{t}- Dune · comic · ★4\n"));
    }

    #[test]
    fn bad_input_is_refused() {
        assert!(build("watched", "  ", "", 0, "", "").is_err());
        assert!(build("watched", "x", "manga", 0, "", "").is_err());
        assert!(build("played", "x", "movie", 0, "", "").is_err());
        assert!(build("watched", "x", "", 6, "", "").is_err());
        assert!(build("watched", "x", "", 1, "2026-13-01", "").is_err());
        for bad in ["../x", "watch", "", "goals"] { assert!(path(Path::new("C:/data"), bad).is_err(), "{bad}"); }
    }
}

/// For fuzz.rs: what this module does with the text of a file.
#[cfg(test)]
pub(crate) fn shake(g: &mut crate::fuzz::Gen, t: &str) {
    let (w, x, d) = (g.word(), g.word(), g.day());
    for kind in ["watched", "read", "played"] {
        let Some(Ok(all)) = g.run("parse", || parse(kind, t)) else { continue };
        let k = g.below(all.len());
        let (n, raw) = all.get(k).map_or_else(|| g.line(t), |e| (e.line, e.raw.clone()));
        let tag = spec(kind).unwrap().1.first().unwrap_or(&"");
        g.edit("add", t, 0, || add(kind, t, build(kind, &w, tag, 3, "2026-12-20", &x)?));
        g.edit("merge_in", t, 1, || merge_in(kind, t, build(kind, &w, tag, 3, &d, &x)?));
        g.edit("edit", t, 1, || edit(kind, t, n, &raw, build(kind, &w, tag, 3, &d, &x)?));
        g.edit("rate", t, 1, || rate(kind, t, n, &raw, 5));
        g.edit("remove", t, 1, || remove(kind, t, n, &raw));
    }
}
