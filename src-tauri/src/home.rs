//! Home pages, plain Markdown in OneDrive\01_Personal\Life OS:
//!   cleaning.md   `## Kitchen` then `- Wipe benches + stovetop · every 2 days · last 2026-12-18`
//!   closet.md     `## Items` `- Cream knit [Tops] · photo cream.jpg`. What an older app writes under `## Wishlist` moves to
//!                 shopping.md (shopping.rs); other sections (an old `## Outfits`) are left alone
//! Every write changes only the lines it is about; hand edits elsewhere stay. This file also holds the
//! line helpers life.rs uses.

use crate::notes::{item, read, root, write_atomic};
use chrono::NaiveDate;
use serde::Serialize;
use std::path::Path;

pub(crate) type R<T> = Result<T, String>;

pub(crate) fn ymd(s: &str) -> Option<NaiveDate> { NaiveDate::parse_from_str(s, "%Y-%m-%d").ok() }
pub(crate) fn lines(text: &str) -> Vec<String> { text.lines().map(String::from).collect() }
pub(crate) fn join(v: &[String]) -> String { let mut s = v.join("\n"); s.push('\n'); s }

/// One line of typed text: single spaces, no line breaks, no ` · ` (the field separator), no ends.
pub(crate) fn clean(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ").replace(" · ", " - ").replace('·', "-")
}

/// The line still holds what the window saw; else the file changed under it.
pub(crate) fn check(v: &[String], line: usize, raw: &str) -> R<()> {
    if v.get(line).map(String::as_str) == Some(raw) { Ok(()) } else { Err("The file changed. Reload and try again.".into()) }
}

/// A list item with the `## heading` it sits under (lowercase), its line number and its text.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Entry { pub line: usize, pub raw: String, pub section: String, pub text: String }

pub(crate) fn entries(text: &str) -> Vec<Entry> {
    let mut section = String::new();
    let mut out = vec![];
    for (line, l) in text.lines().enumerate() {
        if let Some(h) = l.strip_prefix("## ") { section = h.trim().to_string(); continue; }
        if let Some(it) = item(l) && !it.is_empty() {
            out.push(Entry { line, raw: l.to_string(), section: section.clone(), text: it.to_string() });
        }
    }
    out
}

pub(crate) fn segments(s: &str) -> Vec<&str> { s.split(" · ").map(str::trim).filter(|p| !p.is_empty()).collect() }

/// A new line goes under the last item of `## heading`; a missing heading is added at the end.
pub(crate) fn add_to_section(text: &str, heading: &str, new: &str) -> String {
    let mut v = lines(text);
    let start = v.iter().position(|l| l.strip_prefix("## ").is_some_and(|h| h.trim().eq_ignore_ascii_case(heading)));
    let Some(start) = start else {
        while v.last().is_some_and(|l| l.trim().is_empty()) { v.pop(); }
        if !v.is_empty() { v.push(String::new()); }
        v.extend([format!("## {heading}"), String::new(), new.to_string()]);
        return join(&v);
    };
    let end = v[start + 1..].iter().position(|l| l.starts_with("## ")).map_or(v.len(), |i| start + 1 + i);
    match (start + 1..end).rev().find(|&i| item(&v[i]).is_some()) {
        Some(i) => v.insert(i + 1, new.to_string()),
        None => v.splice(start + 1..start + 1, [String::new(), new.to_string()]).for_each(drop),
    }
    join(&v)
}

pub(crate) fn replace_line(text: &str, line: usize, raw: &str, new: &str) -> R<String> {
    let mut v = lines(text);
    check(&v, line, raw)?;
    let indent = &raw[..raw.len() - raw.trim_start().len()];
    v[line] = format!("{indent}- {new}");
    Ok(join(&v))
}

/// Undo of a tick: the line that now reads `now` is `was` again, to the letter. It may have moved since.
pub(crate) fn line_back(text: &str, line: usize, now: &str, was: &str) -> R<String> {
    let name = |raw: &str| item(raw).and_then(|t| segments(t).first().map(|s| s.to_string()));
    if was.contains(['\n', '\r']) || name(was).is_none() || name(was) != name(now) { return Err("Not the same line".into()); }
    let mut v = lines(text);
    let at = if check(&v, line, now).is_ok() { Some(line) } else { v.iter().position(|l| l == now) };
    v[at.ok_or("The file changed. Nothing was taken back.")?] = was.to_string();
    Ok(join(&v))
}

/// A new `# Title`; a file without one gets it on top.
pub(crate) fn set_title(text: &str, title: &str) -> String {
    let mut v = lines(text);
    match v.iter().position(|l| l.starts_with("# ")) {
        Some(i) => v[i] = format!("# {title}"),
        None => v.splice(..0, [format!("# {title}"), String::new()]).for_each(drop),
    }
    join(&v)
}

/// A new value for a `Key: value` line at the top of a file. An empty value takes the line out, a missing line goes under the
/// last of `keys` or under the title. `reads` says if the app reads that value: a line it does not read is the user's own and stays.
pub(crate) fn set_key(text: &str, keys: &[&str], key: &str, value: &str, reads: fn(&str) -> bool) -> String {
    let mut v = lines(text);
    let end = v.iter().position(|l| l.starts_with("## ")).unwrap_or(v.len());
    let value_of = |l: &str, key: &str| l.split_once(':').filter(|(k, _)| k.trim().eq_ignore_ascii_case(key)).map(|(_, x)| x.trim().to_string());
    let of = |l: &str| value_of(l, key).is_some_and(|x| reads(&x));
    let new = format!("{key}: {value}");
    if value.is_empty() {
        let mut n = 0;
        v.retain(|l| { n += 1; n > end || !of(l) });
    } else if let Some(i) = v[..end].iter().position(|l| of(l)) {
        v[i] = new;
    } else if let Some(i) = v[..end].iter().rposition(|l| keys.iter().any(|k| value_of(l, k).is_some())) {
        v.insert(i + 1, new);
    } else {
        let at = v[..end].iter().position(|l| l.starts_with("# ")).map_or(0, |i| i + 1);
        v.splice(at..at, [String::new(), new]).for_each(drop);
    }
    join(&v)
}

pub(crate) fn remove_at(text: &str, line: usize, raw: &str) -> R<String> {
    let mut v = lines(text);
    check(&v, line, raw)?;
    v.remove(line);
    Ok(join(&v))
}

/// Like `edit` for one line that stays in its place: returns how that line reads now, for Undo.
pub(crate) fn edit_line(p: &Path, start: &str, line: usize, f: impl FnOnce(&str) -> R<String>) -> R<String> {
    let mut now = String::new();
    edit(p, start, |t| { let new = f(t)?; now = new.lines().nth(line).unwrap_or("").to_string(); Ok(new) })?;
    Ok(now)
}

/// Reads `file`, applies `f` (a missing or empty file starts from `start`) and saves the result.
pub(crate) fn edit(p: &Path, start: &str, f: impl FnOnce(&str) -> R<String>) -> R<()> {
    let mut text = read(p)?;
    if text.trim().is_empty() { text = start.into(); }
    write_atomic(p, &f(&text)?)
}

// ---- Cleaning ----

const CLEANING_START: &str = "# Cleaning\n\nOne job per line under its room, as `- Wipe benches · every 2 days · last 2026-12-18`.\nTick a job in the app and its `last` date moves to today.\n\n";

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Job { pub line: usize, pub raw: String, pub room: String, pub name: String, pub every: u32, pub unit: String, pub days: u32, pub last: Option<String> }

/// `every 2 days`, `every week` into (n, unit).
fn interval(s: &str) -> Option<(u32, &'static str)> {
    let w: Vec<&str> = s.split_whitespace().collect();
    let (n, u) = match w.as_slice() { ["every", u] => (1, *u), ["every", n, u] => (n.parse().ok()?, *u), _ => return None };
    let unit = match u.to_lowercase().as_str() { "day" | "days" => "days", "week" | "weeks" => "weeks", _ => return None };
    (n > 0).then_some((n, unit))
}

pub fn parse_jobs(text: &str) -> Vec<Job> {
    entries(text).into_iter().filter_map(|e| {
        let seg = segments(&e.text);
        let name = seg.first()?.to_string();
        let (every, unit) = seg.iter().skip(1).find_map(|s| interval(s))?;
        let last = seg.iter().skip(1).find_map(|s| s.strip_prefix("last ")).and_then(|d| ymd(d.trim())).map(|d| d.format("%Y-%m-%d").to_string());
        let days = every.saturating_mul(if unit == "weeks" { 7 } else { 1 }); // a hand edit can hold any number
        Some(Job { line: e.line, raw: e.raw, room: if e.section.is_empty() { "Other".into() } else { e.section }, name, every, unit: unit.into(), days, last })
    }).collect()
}

fn every_text(n: u32, unit: &str) -> String {
    match (n, unit) { (1, "weeks") => "every week".into(), (1, _) => "every day".into(), (n, u) => format!("every {n} {u}") }
}

/// Moves only the `last` field to `today`, or adds it.
pub fn set_last(text: &str, line: usize, raw: &str, today: &str) -> R<String> {
    let today = ymd(today).ok_or("Bad date")?.format("%Y-%m-%d").to_string();
    let mut seg: Vec<String> = segments(item(raw).ok_or("Not a list item")?).iter().map(|s| s.to_string()).collect();
    match seg.iter().skip(1).position(|s| s.starts_with("last ")).map(|i| i + 1) { // segment 0 is the name
        Some(i) => seg[i] = format!("last {today}"),
        None => seg.push(format!("last {today}")),
    }
    replace_line(text, line, raw, &seg.join(" · "))
}

pub fn job_line(name: &str, n: u32, unit: &str) -> R<String> {
    let name = clean(name);
    if name.is_empty() || !(1..=365).contains(&n) || !["days", "weeks"].contains(&unit) { return Err("Give the job a name and a number from 1 to 365".into()); }
    Ok(format!("{name} · {}", every_text(n, unit)))
}

/// A new name, interval and room; `last` and other parts stay. A new room moves the line under it.
pub fn set_job(text: &str, line: usize, raw: &str, room: &str, name: &str, n: u32, unit: &str) -> R<String> {
    let old = segments(item(raw).ok_or("Not a list item")?).iter().skip(1).filter(|s| interval(s).is_none()).map(|s| s.to_string()).collect::<Vec<_>>();
    let mut new = job_line(name, n, unit)?;
    for s in old { new = format!("{new} · {s}"); }
    let now = entries(text).into_iter().find(|e| e.line == line && e.raw == raw).ok_or("The file changed. Reload and try again.")?;
    let room = clean(room);
    if room.is_empty() || room.eq_ignore_ascii_case(&now.section) { return replace_line(text, line, raw, &new); }
    Ok(add_to_section(&remove_at(text, line, raw)?, &room, &format!("- {new}")))
}

// ---- Closet ----

pub(crate) const CLOSET_START: &str = "# Closet\n\n## Items\n\n## Wishlist\n\n";

/// One closet piece, or a wish of an older app (shopping.rs moves those). Fields after the name, any order: a link, `photo file.jpg`, else the price.
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Piece { pub line: usize, pub raw: String, pub name: String, pub category: String, pub price: String, pub link: String, pub photo: String }

#[derive(Serialize, Debug, Clone, PartialEq, Default)]
pub struct Closet { pub items: Vec<Piece>, pub wishlist: Vec<Piece> }

/// `Cream knit [Tops]` into name and category.
pub(crate) fn name_cat(s: &str) -> (String, String) {
    if let Some(t) = s.strip_suffix(']') && let Some(i) = t.rfind('[') {
        return (t[..i].trim().to_string(), t[i + 1..].trim().to_string());
    }
    (s.trim().to_string(), String::new())
}

fn piece_of(e: crate::home::Entry) -> Option<Piece> {
    let seg = segments(&e.text);
    let (name, category) = name_cat(seg.first()?);
    if name.is_empty() { return None; }
    let rest = &seg[1..];
    let link = rest.iter().find(|s| s.starts_with("http://") || s.starts_with("https://")).map(|s| s.to_string()).unwrap_or_default();
    let photo = rest.iter().find_map(|s| s.strip_prefix("photo ")).map(|s| s.trim().to_string()).unwrap_or_default();
    let price = rest.iter().find(|s| **s != link && !s.starts_with("photo ")).map(|s| s.to_string()).unwrap_or_default();
    Some(Piece { line: e.line, raw: e.raw, name, category, price, link, photo })
}

/// Other sections (the user's old `## Outfits`) are never read and never written.
pub fn parse_closet(text: &str) -> Closet {
    let mut c = Closet::default();
    for e in entries(text) {
        let wish = match e.section.to_lowercase().as_str() { "items" => false, "wishlist" => true, _ => continue };
        if let Some(p) = piece_of(e) { if wish { c.wishlist.push(p) } else { c.items.push(p) } }
    }
    c
}

/// A typed link may lack its scheme (`shop.com/coat`): add https. Other schemes stay and fail the web check.
pub(crate) fn with_scheme(link: &str) -> String {
    let l: String = link.split_whitespace().collect();
    if l.is_empty() || l.contains("://") { l } else { format!("https://{l}") }
}

/// No commas or ` · ` in a name. A link must be http(s) with no spaces.
pub fn piece_line(name: &str, category: &str, price: &str, link: &str, photo: &str) -> R<String> {
    let name = clean(name).replace(',', " ");
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() { return Err("Give it a name".into()); }
    let cat = clean(category).replace(['[', ']'], "");
    let mut out = if cat.is_empty() { name } else { format!("{name} [{cat}]") };
    let link = with_scheme(link);
    if !link.is_empty() && !is_web(&link) { return Err("A link must start with http:// or https://".into()); }
    let photo = clean(photo);
    for extra in [clean(price), link, if photo.is_empty() { photo } else { format!("photo {photo}") }] { if !extra.is_empty() { out = format!("{out} · {extra}"); } }
    Ok(out)
}

pub(crate) fn is_web(u: &str) -> bool { (u.starts_with("https://") || u.starts_with("http://")) && !u.contains(char::is_whitespace) }

/// New details for a piece, in its place. Parts of a hand-written line that the app does not read stay at its end.
pub fn set_piece(text: &str, line: usize, raw: &str, new: &str) -> R<String> {
    let c = parse_closet(text);
    let old = c.items.iter().chain(&c.wishlist).find(|p| p.line == line && p.raw == raw).ok_or("The file changed. Reload and try again.")?;
    let mut out = new.to_string();
    for s in segments(item(raw).ok_or("Not a list item")?).iter().skip(1) {
        if *s != old.price && *s != old.link && s.strip_prefix("photo ").is_none_or(|f| f.trim() != old.photo) { out = format!("{out} · {s}"); }
    }
    replace_line(text, line, raw, &out)
}

// ---- Commands ----

#[tauri::command(async)]
pub fn home_cleaning() -> R<Vec<Job>> { Ok(parse_jobs(&read(&root().join("cleaning.md"))?)) }

#[tauri::command(async)]
pub fn home_job_add(room: String, name: String, n: u32, unit: String) -> R<()> {
    let _saving = crate::notes::saving();
    let line = format!("- {}", job_line(&name, n, &unit)?);
    let room = clean(&room);
    let room = if room.is_empty() { "Whole house".into() } else { room };
    edit(&root().join("cleaning.md"), CLEANING_START, |t| Ok(add_to_section(t, &room, &line)))
}

#[tauri::command(async)]
pub fn home_job_set(line: usize, raw: String, room: String, name: String, n: u32, unit: String) -> R<()> {
    let _saving = crate::notes::saving();
    edit(&root().join("cleaning.md"), CLEANING_START, |t| set_job(t, line, &raw, &room, &name, n, &unit))
}

#[tauri::command(async)]
pub fn home_job_done(line: usize, raw: String, today: String) -> R<String> {
    let _saving = crate::notes::saving();
    edit_line(&root().join("cleaning.md"), CLEANING_START, line, |t| set_last(t, line, &raw, &today))
}

#[tauri::command(async)]
pub fn home_job_remove(line: usize, raw: String) -> R<String> {
    let _saving = crate::notes::saving();
    let p = root().join("cleaning.md");
    crate::recycle::cut(&p, "deleted in Life OS cleaning", || edit(&p, CLEANING_START, |t| remove_at(t, line, &raw)))
}

#[tauri::command(async)]
pub fn home_closet() -> R<Closet> { Ok(parse_closet(&read(&root().join("closet.md"))?)) }

#[tauri::command(async)]
pub fn home_closet_add(name: String, category: String, price: String, link: String, photo: String) -> R<()> {
    let _saving = crate::notes::saving();
    let line = format!("- {}", piece_line(&name, &category, &price, &link, &photo)?);
    edit(&root().join("closet.md"), CLOSET_START, |t| Ok(add_to_section(t, "Items", &line)))
}

#[tauri::command(async)]
pub fn home_closet_remove(line: usize, raw: String) -> R<String> {
    let _saving = crate::notes::saving();
    let p = root().join("closet.md");
    crate::recycle::cut(&p, "deleted in Life OS closet", || edit(&p, CLOSET_START, |t| remove_at(t, line, &raw)))
}

/// Saves a piece's photo in `closet\` and returns its name for `home_closet_add`.
#[tauri::command(async)]
pub fn home_closet_photo_add(name: String, data: String) -> R<String> { let _saving = crate::notes::saving(); crate::vision::store_photo(&root(), "closet", &name, &data) }

#[tauri::command(async)]
pub fn home_closet_photo(file: String) -> R<String> { crate::vision::photo_data_in(&root(), "closet", &file) }

/// Takes a Done back: `raw` is the line now, `was` the line before it.
#[tauri::command(async)]
pub fn home_job_undone(line: usize, raw: String, was: String) -> R<()> {
    let _saving = crate::notes::saving();
    edit(&root().join("cleaning.md"), CLEANING_START, |t| line_back(t, line, &raw, &was))
}

/// New details for a piece. Returns how its line reads now, for Undo.
#[tauri::command(async)]
#[allow(clippy::too_many_arguments)]
pub fn home_closet_set(line: usize, raw: String, name: String, category: String, price: String, link: String, photo: String) -> R<String> {
    let _saving = crate::notes::saving();
    let new = piece_line(&name, &category, &price, &link, &photo)?;
    edit_line(&root().join("closet.md"), CLOSET_START, line, |t| set_piece(t, line, &raw, &new))
}

/// Opens a web link in the default browser. Only http(s), so a typed line cannot start a program.
#[tauri::command]
pub fn open_link(url: String) -> R<()> {
    if !is_web(&url) { return Err("Only http and https links open".into()); }
    std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", &url]).spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_job_is_edited_in_place_or_moves_room() {
        let t = "# Cleaning\n\n## Kitchen\n\n- Mop floor · every week · last 2026-12-01 · use the blue mop\n- Oven · every 4 weeks\n\n## Bathroom\n\n- Towels · every 5 days\n";
        let raw = "- Mop floor · every week · last 2026-12-01 · use the blue mop";
        let got = set_job(t, 4, raw, "kitchen", "Mop the floor", 2, "weeks").unwrap();
        assert!(got.contains("## Kitchen\n\n- Mop the floor · every 2 weeks · last 2026-12-01 · use the blue mop\n- Oven"), "{got}");
        let got = set_job(t, 4, raw, "Bathroom", "Mop floor", 1, "weeks").unwrap();
        assert!(got.contains("## Kitchen\n\n- Oven") && got.contains("- Towels · every 5 days\n- Mop floor · every week · last 2026-12-01"), "{got}");
        assert_eq!(parse_jobs(&got).len(), 3);
        assert!(set_job(t, 4, "- gone", "", "X", 1, "days").is_err());
    }

    const CLEAN: &str = "# Cleaning\n\nnote\n\n## Kitchen\n\n- Wipe benches + stovetop · every 2 days · last 2026-12-18\n- Mop floor · every week\n\n## Bathroom\n\n- Scrub shower · every 2 weeks · last 2026-12-01\n- junk line without interval\n";

    #[test]
    fn jobs_parse() {
        let j = parse_jobs(CLEAN);
        assert_eq!(j.len(), 3);
        assert_eq!((j[0].room.as_str(), j[0].name.as_str(), j[0].days, j[0].last.as_deref()), ("Kitchen", "Wipe benches + stovetop", 2, Some("2026-12-18")));
        assert_eq!((j[1].every, j[1].unit.as_str(), j[1].last.clone()), (1, "weeks", None));
        assert_eq!((j[2].room.as_str(), j[2].days), ("Bathroom", 14));
        assert_eq!(parse_jobs("- Roof · every 4000000000 weeks\n")[0].days, u32::MAX);
    }

    #[test]
    fn tick_changes_only_its_line() {
        let j = parse_jobs(CLEAN);
        let out = set_last(CLEAN, j[0].line, &j[0].raw, "2026-12-19").unwrap();
        assert_eq!(out, CLEAN.replace("last 2026-12-18", "last 2026-12-19"));
        let out = set_last(CLEAN, j[1].line, &j[1].raw, "2026-12-19").unwrap();
        assert!(out.contains("- Mop floor · every week · last 2026-12-19\n"));
        assert!(set_last(CLEAN, j[0].line, "- other", "2026-12-19").is_err());
        assert!(set_last(CLEAN, j[0].line, &j[0].raw, "nope").is_err());
        let named = "- last of the dishes · every 3 days\n";
        assert_eq!(set_last(named, 0, "- last of the dishes · every 3 days", "2026-12-19").unwrap(), "- last of the dishes · every 3 days · last 2026-12-19\n");
        assert_eq!(parse_jobs(named)[0].last, None);
    }

    #[test]
    fn a_done_job_can_be_taken_back_to_the_letter() {
        // Lines as the user's file has them: never done, done before, a date nobody can read, his own words, an indent.
        let old = "# Cleaning\n\nnote\n\n## Kitchen\n\n- Mop floor · every week\n- Oven · every 4 weeks · last 2026-12-01 · blue mop\n* Bins  ·  every 2 days · last week\n  - Sink · every 3 days · last 2026-12-10\n";
        for j in parse_jobs(old) {
            let done = set_last(old, j.line, &j.raw, "2026-12-19").unwrap();
            let now = done.lines().nth(j.line).unwrap().to_string();
            assert_ne!(now, j.raw);
            assert_eq!(line_back(&done, j.line, &now, &j.raw).unwrap(), old, "{}", j.name);
            // A job added above it since: the line is found where it stands now.
            let moved = done.replace("## Kitchen\n\n", "## Bath\n\n- Tub · every week\n\n## Kitchen\n\n");
            assert_eq!(line_back(&moved, j.line, &now, &j.raw).unwrap(), old.replace("## Kitchen\n\n", "## Bath\n\n- Tub · every week\n\n## Kitchen\n\n"));
        }
        let j = &parse_jobs(old)[0];
        assert!(line_back(old, j.line, "- Mop floor · every week · last 2026-12-19", &j.raw).is_err(), "changed since: nothing is written");
        assert!(line_back(old, j.line, &j.raw, "- Something else").is_err());
        assert!(line_back(old, j.line, &j.raw, "- Mop floor\n- And more").is_err());
    }

    #[test]
    fn add_job_in_room_or_new_room() {
        let out = add_to_section(CLEAN, "Kitchen", "- Clean oven · every 4 weeks");
        assert!(out.contains("- Mop floor · every week\n- Clean oven · every 4 weeks\n\n## Bathroom"), "{out}");
        let out = add_to_section(CLEAN, "Car", "- Wash · every 2 weeks");
        assert!(out.ends_with("without interval\n\n## Car\n\n- Wash · every 2 weeks\n"), "{out}");
        assert_eq!(job_line("  Wash   car · x ", 1, "days").unwrap(), "Wash car - x · every day");
        assert!(job_line("", 1, "days").is_err());
        assert!(job_line("a", 0, "days").is_err() && job_line("a", 366, "days").is_err() && job_line("a", 365, "weeks").is_ok());
        assert!(job_line("a", 1, "months").is_err());
        let empty = add_to_section(CLEANING_START, "Kitchen", "- a · every 2 days");
        assert!(empty.ends_with("## Kitchen\n\n- a · every 2 days\n"));
    }

    const CLOSET: &str = "# Closet\n\n## Items\n\n- Cream knit [Tops] · photo cream.jpg\n- White sneakers [Shoes]\n\n## Wishlist\n\n- Linen dress · £45 · https://example.com/d · photo dress.png\n- Boots [Shoes]\n\n## Outfits\n\n- 2026-12-21: Cream knit, White sneakers\n";

    #[test]
    fn closet_parse() {
        let c = parse_closet(CLOSET);
        assert_eq!(c.items.len(), 2);
        assert_eq!((c.items[0].name.as_str(), c.items[0].category.as_str(), c.items[0].photo.as_str()), ("Cream knit", "Tops", "cream.jpg"));
        assert_eq!((c.wishlist[0].price.as_str(), c.wishlist[0].link.as_str(), c.wishlist[0].photo.as_str()), ("£45", "https://example.com/d", "dress.png"));
        assert_eq!(c.wishlist[1].price, "");
    }

    #[test]
    fn closet_write() {
        assert_eq!(piece_line("Linen, dress", "", "£45", "https://x.y", "d.png").unwrap(), "Linen dress · £45 · https://x.y · photo d.png");
        assert_eq!(piece_line("Hat", "Accessories", "", "", "").unwrap(), "Hat [Accessories]");
        assert!(piece_line(" , ", "", "", "", "").is_err());
        assert!(piece_line("Hat", "", "", "file:///c:/x", "").is_err());
        assert_eq!(piece_line("Hat", "", "", " shop.com/hat ", "").unwrap(), "Hat · https://shop.com/hat", "a link without a scheme gets https");
        let out = add_to_section(CLOSET, "Items", "- Hat [Accessories]");
        assert!(out.contains("- White sneakers [Shoes]\n- Hat [Accessories]\n"), "{out}");
        assert!(out.ends_with("## Outfits\n\n- 2026-12-21: Cream knit, White sneakers\n"), "old outfit lines stay");
    }

    #[test]
    fn a_piece_gets_new_details_in_its_place() {
        let p = &parse_closet(CLOSET).items[0];
        let out = set_piece(CLOSET, p.line, &p.raw, &piece_line("Cream jumper", "Outerwear", "", "", "new.webp").unwrap()).unwrap();
        assert_eq!(out, CLOSET.replace("- Cream knit [Tops] · photo cream.jpg", "- Cream jumper [Outerwear] · photo new.webp"));
        assert!(set_piece(CLOSET, p.line, "- other", "Hat").is_err());
        // Words the user wrote behind the price are no field of the form: they stay.
        let t = "## Wishlist\n\n- Coat · £90 · size 12 · https://a.b/c · photo  c.png · in green\n";
        let w = &parse_closet(t).wishlist[0];
        assert_eq!(set_piece(t, w.line, &w.raw, "Coat · £70").unwrap(), "## Wishlist\n\n- Coat · £70 · size 12 · in green\n");
        // An old outfit line is not a piece.
        assert!(set_piece(CLOSET, 14, "- 2026-12-21: Cream knit, White sneakers", "Hat").is_err());
    }

    #[test]
    fn only_web_links_open() {
        assert!(is_web("https://example.com/a?b=1"));
        assert!(!is_web("file:///c:/windows/notepad.exe") && !is_web("https://a b") && !is_web("calc.exe"));
    }

    #[test]
    fn closet_start_has_all_sections() {
        let out = add_to_section(CLOSET_START, "Items", "- Hat");
        assert!(out.contains("## Items\n\n- Hat\n"), "{out}");
        assert_eq!(parse_closet(&out).items.len(), 1);
    }
}
