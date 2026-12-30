//! The files of book.rs in `calendar\`: reading them all, and each change as one save.

use super::book::{self, Block, Book, Change, When};
use super::{zones, Calendar, Event, More, R};
use crate::notes::{read, root, saving, write_atomic};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

/// Says that the calendar lives here now, and what was copied. Written last, so a copy that stopped half way does not count.
pub const MARK: &str = "copied.md";

pub fn dir() -> PathBuf { root().join("calendar") }

/// True once the calendar lives in these files. It never goes back: a file that OneDrive hides for a moment must not send
/// the pages to Google.
pub fn on() -> bool {
    static ON: AtomicBool = AtomicBool::new(false);
    if !ON.load(Relaxed) && dir().join(MARK).exists() { ON.store(true, Relaxed); }
    ON.load(Relaxed)
}

pub fn new_id() -> String {
    let mut b = [0u8; 12];
    getrandom::fill(&mut b).expect("Windows gave no random bytes");
    b.iter().map(|b| b"abcdefghijklmnopqrstuvwxyz234567"[usize::from(b % 32)] as char).collect()
}

/// The files in the folder that can be a calendar, by name. A folder that cannot be read is an error, never an empty one.
pub fn files_in(dir: &Path) -> R<Vec<PathBuf>> {
    let bad = |e: std::io::Error| format!("Could not read the calendar folder: {e}");
    let kids = match std::fs::read_dir(dir) { Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(vec![]), k => k.map_err(bad)? };
    let mut all = kids.map(|e| Ok(e.map_err(bad)?.path())).collect::<R<Vec<_>>>()?;
    all.retain(|p| { let name = p.file_name().unwrap_or_default().to_string_lossy(); name != MARK && !crate::notes::hidden(&name) && p.extension().is_some_and(|x| x.eq_ignore_ascii_case("md")) });
    all.sort_by_cached_key(|p| (p.as_os_str().len(), p.clone()));
    Ok(all)
}

/// A calendar: its file and what is in it. `copies`: more files of the same calendar, which OneDrive makes when two computers
/// save at once. `book` has the events of all of them, so none is hidden (`Book::join`).
pub struct Cal { pub path: PathBuf, pub book: Book, pub copies: Vec<PathBuf> }

/// Every calendar, the main one first and then by name. A file that cannot be read stops it: days that are missing without a word
/// would look free.
pub fn books_in(dir: &Path) -> R<Vec<Cal>> {
    let mut all: Vec<Cal> = vec![];
    for path in files_in(dir)? {
        let book = Book::parse(&read(&path)?);
        if book.id().is_empty() { continue; }
        match all.iter_mut().find(|c| c.book.id() == book.id()) { Some(c) => { c.book.join(book); c.copies.push(path); } None => all.push(Cal { path, book, copies: vec![] }) }
    }
    all.sort_by_cached_key(|c| (c.book.head("main") != "yes", c.book.name().to_lowercase()));
    Ok(all)
}
pub fn books() -> R<Vec<Cal>> { Ok(books_in(&dir())?.into_iter().filter(|c| c.book.shown()).collect()) }

/// What OneDrive kept twice, in words for the page.
pub fn twice(all: &[Cal]) -> Vec<String> {
    let mut out = vec![];
    for c in all.iter().filter(|c| c.book.shown()) {
        let name = c.book.name();
        if !c.copies.is_empty() { out.push(format!("Two computers changed {name} at the same time, and OneDrive kept {} versions. They show as one calendar. An event that you deleted just before can be back.", c.copies.len() + 1)); }
        let twins = c.book.twins();
        out.extend(twins.iter().take(5).map(|b| format!("{} in {name} is not the same in both versions, so it stands there twice. Delete the wrong one.", b.said())));
        if twins.len() > 5 { out.push(format!("So do {} more events in {name}.", twins.len() - 5)); }
    }
    out
}

pub fn list() -> R<Vec<Calendar>> {
    let mut all: Vec<Calendar> = books()?.iter().map(|c| c.book.calendar()).collect();
    // Something must take new events.
    if !all.iter().any(|c| c.primary && c.writable) { for c in &mut all { c.primary = false; } if let Some(c) = all.iter_mut().find(|c| c.writable) { c.primary = true; } }
    Ok(all)
}

pub fn events(calendars: &[String], from: &str, to: &str) -> R<Vec<Event>> {
    let edge = |t: &str| super::secs(t).ok_or(format!("Bad date: {t}"));
    let (a, z) = (edge(from)?, edge(to)?);
    let mut out: Vec<Event> = books()?.iter().filter(|c| calendars.iter().any(|id| id == c.book.id())).flat_map(|c| c.book.events(a, z)).collect();
    out.sort_by_cached_key(|e| super::secs(&e.start));
    Ok(out)
}

/// A calendar by its id. "primary" is the main one.
fn cal(id: &str) -> R<Cal> {
    let main = if id == "primary" { list()?.into_iter().find(|c| c.primary).map(|c| c.id) } else { Some(id.to_string()) };
    books()?.into_iter().find(|c| Some(c.book.id()) == main.as_deref()).ok_or_else(|| "That calendar is not there any more".into())
}

/// Moves a file of the calendar to the bin.
pub fn bin(p: &Path, why: &str) -> R<()> {
    let now = chrono::Local::now();
    crate::library::trash_move(&crate::library::onedrive(), &root(), p, &now.format("%Y-%m-%d").to_string(), &now.format("%H:%M").to_string(), why).map(|_| ())
}

/// Makes one file of what OneDrive kept twice. It comes before each change: an event that he deletes would come back from the
/// other file.
pub fn settle(c: &mut Cal, bin: impl Fn(&Path) -> R<()>) -> R<()> {
    if c.copies.is_empty() { return Ok(()); }
    write_atomic(&c.path, &c.book.text())?;
    while let Some(p) = c.copies.last() { bin(p)?; c.copies.pop(); }
    Ok(())
}

/// The same, to change what is in it.
fn open(id: &str) -> R<Cal> {
    let mut c = cal(id)?;
    if !c.book.calendar().writable { return Err(format!("{} can only be read", c.book.name())); }
    settle(&mut c, |p| bin(p, "a second version that OneDrive made, joined with the first"))?;
    Ok(c)
}
/// Saves the book as it is now. The events that changed since `was` say when.
fn put(p: &Path, was: &Book, b: &mut Book) -> R<()> {
    b.stamp(was, &chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string());
    write_atomic(p, &b.text())
}

fn save<T>(id: &str, f: impl FnOnce(&mut Book) -> R<T>) -> R<T> {
    let _saving = saving();
    let Cal { path, book: mut b, .. } = open(id)?;
    let was = b.clone();
    let got = f(&mut b)?;
    put(&path, &was, &mut b)?;
    Ok(got)
}

/// The times of the page, moments for a clock time, as the file has them, and the zone they are said in. A repeat always keeps
/// the name of its zone, as its other days need the clock of it.
pub fn when(start: &str, end: &str, all_day: bool, zone: &str, repeats: bool) -> R<(When, String)> {
    let bad = || format!("Bad time: {start} to {end}");
    if all_day {
        let d = |s: &str| crate::home::ymd(s).ok_or_else(bad);
        let (a, b) = (d(start)?, d(end)?);
        return if b <= a { Err(bad()) } else { Ok((When::Days(a, b), zone.into())) };
    }
    let m = |s: &str| chrono::DateTime::parse_from_rfc3339(s).map(|t| t.timestamp()).map_err(|_| bad());
    let (a, b) = (m(start)?, m(end)?);
    if b < a { return Err("The end is before the start".into()); }
    let (x, y, said) = zones::walls(zone, a, b);
    if said == zone || !repeats { return Ok((When::Time(x, y), said)); }
    let x = zones::wall(zone, a);
    Ok((When::Time(x, zones::wall(zone, b).max(x)), zone.into()))
}

fn zone(more: Option<&More>) -> String { more.and_then(|m| m.zone.clone()).filter(|z| zones::known(z)).unwrap_or_else(zones::here) }

fn repeat(more: Option<&More>, all_day: bool, zone: &str) -> R<Option<String>> {
    let Some(every) = more.and_then(|m| m.repeat.as_deref()).filter(|e| !e.is_empty()) else { return Ok(None) };
    let freq = match every { "day" => "DAILY", "week" => "WEEKLY", "month" => "MONTHLY", "year" => "YEARLY", _ => return Err("Life OS does not know this repeat".into()) };
    Ok(Some(match more.and_then(|m| m.until.as_deref()).filter(|u| !u.is_empty()) { Some(u) => format!("FREQ={freq};UNTIL={}", book::last_text(u, all_day, zone)?), None => format!("FREQ={freq}") }))
}

/// The tag (calendar) of an event that was only said: the one that has an event of this name, the one that is named in it, else the
/// one for lectures or for shifts. None: the main one.
pub fn tag_for(title: &str, books: &[Book]) -> Option<String> {
    let split = |s: &str| crate::ask::folded(s).split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(String::from).collect::<Vec<_>>();
    let want = split(title);
    if want.is_empty() { return None; }
    let mine: Vec<(&Book, Vec<String>)> = books.iter().filter(|b| b.calendar().writable && b.shown()).map(|b| (b, split(&b.calendar().name))).collect();
    let says = |any: &[&str]| want.iter().any(|w| any.contains(&w.as_str()));
    let called = |any: &[&str]| mine.iter().find(|(_, n)| n.iter().any(|w| any.contains(&w.as_str())));
    let hit = mine.iter().find(|(b, _)| b.blocks.iter().any(|x| split(&x.title()) == want))
        .or_else(|| mine.iter().find(|(_, n)| !n.is_empty() && n.iter().all(|w| want.contains(w))))
        .or_else(|| says(&["lecture", "lectures", "seminar", "tutorial", "lesson"]).then(|| called(&["uni", "university", "college", "school", "lessons"])).flatten())
        .or_else(|| says(&["shift", "shifts", "rota"]).then(|| called(&["work", "job", "shifts"])).flatten())?;
    Some(hit.0.id().into())
}

fn early(more: Option<&More>, w: When) -> R<()> { book::not_before(more.and_then(|m| m.until.as_deref()).unwrap_or_default(), w) }

pub fn create(calendar: &str, title: &str, start: &str, end: &str, all_day: bool, place: &str, more: Option<&More>) -> R<Event> {
    let zone = zone(more);
    let c = Change { place: Some(place.into()), note: more.and_then(|m| m.note.clone()), repeat: repeat(more, all_day, &zone)?, ..Default::default() };
    let id = new_id();
    let (w, zone) = when(start, end, all_day, &zone, c.repeat.is_some())?;
    if c.repeat.is_some() { early(more, w)?; }
    let tag = if calendar == "primary" { {
        // Not into one that is switched off: the event would be nowhere to see.
        let off = crate::settings::read()["calendars_hidden"].as_array().cloned().unwrap_or_default();
        tag_for(title, &books()?.into_iter().map(|c| c.book).filter(|b| !off.iter().any(|o| o == b.id())).collect::<Vec<_>>())
    } } else { None };
    let calendar = tag.as_deref().unwrap_or(calendar);
    let b = Block::new(&id, title, w, &zone);
    save(calendar, |book| { book.push(b); book.change_main(&id, &c)?; book.one(&id) })
}

/// His note, and under it each line that somebody else wrote since he read it.
pub(super) fn both(was: &str, mine: &str, now: &str) -> String {
    let new: Vec<&str> = now.lines().filter(|l| !l.trim().is_empty() && was.lines().chain(mine.lines()).all(|o| o.trim() != l.trim())).collect();
    if new.is_empty() { mine.into() } else { format!("{}\n{}", mine.trim_end(), new.join("\n")).trim_start().into() }
}

/// What the page wants to change; None stays as it is. `later`: this day of a repeat and all after it.
#[derive(Default)]
pub struct Wish { pub title: Option<String>, pub start: Option<String>, pub end: Option<String>, pub all_day: bool, pub place: Option<String>, pub move_to: Option<String>, pub later: bool, pub more: Option<More> }

pub fn update(calendar: &str, id: &str, w: Wish) -> R<Event> {
    let _saving = saving();
    let Cal { path: p, book: mut b, .. } = open(calendar)?;
    let was = b.clone();
    let mut c = Change { title: w.title, place: w.place, note: w.more.as_ref().and_then(|m| m.note.clone()), ..Default::default() };
    if let (Some(n), Some(was)) = (&mut c.note, w.more.as_ref().and_then(|m| m.note_was.as_ref())) { *n = both(was, n, &b.one(id)?.note); }
    let (now, series) = (b.zone_of(id)?, b.repeats(id)?);
    // An event keeps the zone it has; one that gets a clock time gets the zone of the window, and so does one that had only an offset.
    let zone = if now.is_empty() || (!series && now.starts_with(['+', '-'])) { zone(w.more.as_ref()) } else { now };
    c.repeat = repeat(w.more.as_ref(), w.all_day, &zone)?;
    if c.repeat.is_some() && series { return Err("This event repeats already".into()); }
    if let (Some(s), Some(e)) = (&w.start, &w.end) {
        let (at, zone) = when(s, e, w.all_day, &zone, c.repeat.is_some() || (series && w.later))?;
        if c.repeat.is_some() { early(w.more.as_ref(), at)?; }
        (c.when, c.zone) = (Some(at), Some(zone));
    }
    let id = if w.later { b.change_on(id, &new_id(), &c)? } else { b.change(id, &c)?; id.to_string() };
    let Some(to) = w.move_to.filter(|t| t != b.id()) else { put(&p, &was, &mut b)?; return b.one(&id) };
    let new = new_id();
    let out = b.take(&id, w.later, &new)?;
    let Cal { path: q, book: mut to, .. } = open(&to)?;
    let there = to.clone();
    let id = out.first().map(Block::id).unwrap_or(id);
    for x in out { to.push(x); }
    put(&q, &there, &mut to)?; // the new place first: a stop here leaves it twice, never gone
    put(&p, &was, &mut b)?;
    to.one(&id)
}

/// One day of a repeat stays away and "" comes back; `calendar_undelete` brings it back. An event, and with `later` a repeat from
/// this day on, goes to the bin, which gives its key.
pub fn delete(calendar: &str, id: &str, later: bool) -> R<String> {
    let _saving = saving();
    let Cal { path: p, book: mut b, .. } = open(calendar)?;
    let was = b.clone();
    if b.repeats(id)? && !later { b.skip(id)?; put(&p, &was, &mut b)?; return Ok(String::new()); }
    b.remove(id)?;
    crate::recycle::cut(&p, "deleted in Life OS calendar", || put(&p, &was, &mut b))
}

pub fn undelete(calendar: &str, id: &str) -> R<()> { save(calendar, |b| b.unskip(id)) }

/// The rule of a repeat with its last day as a plain date, "" for an event without one.
pub fn rule(calendar: &str, id: &str) -> R<String> { let b = cal(calendar)?.book; Ok(b.blocks[b.main(id)?].rule()) }
pub fn end(calendar: &str, id: &str, last: &str) -> R<()> { save(calendar, |b| b.end(id, last)) }

/// Both days, the first and the last one off.
pub fn pauses(calendar: &str, id: &str) -> R<Vec<(String, String)>> {
    let b = cal(calendar)?.book;
    Ok(b.blocks[b.main(id)?].pauses().into_iter().map(|(a, z)| (a.to_string(), z.to_string())).collect())
}
pub fn pause(calendar: &str, id: &str, from: &str, to: &str) -> R<()> {
    let line = book::pause_text(from, to)?;
    save(calendar, |b| { let i = b.main(id)?; if b.blocks[i].all("pause").contains(&line.as_str()) { return Err("It pauses then already".into()); } b.blocks[i].add("pause", &line); Ok(()) })
}
pub fn pause_off(calendar: &str, id: &str, from: &str, to: &str) -> R<()> {
    let line = book::pause_text(from, to)?;
    save(calendar, |b| { let i = b.main(id)?; if b.blocks[i].take_out("pause", &line) { Ok(()) } else { Err("That pause is gone already".into()) } })
}

/// The days from today on that were taken out one by one, each with its id for `undelete`.
pub fn left_out(calendar: &str, id: &str) -> R<Vec<(String, String)>> {
    Ok(cal(calendar)?.book.left_out(id, chrono::Local::now().date_naive())?.into_iter().map(|(d, id)| (d.to_string(), id)).collect())
}

/// A pause said in words: the repeats with these words in their name, or in a calendar of this name, that have a day in this
/// time. Returns (calendar, id, name) of each.
pub fn pause_named(words: &str, from: &str, to: &str) -> R<Vec<(String, String, String)>> {
    let _saving = saving();
    let mut all: Vec<Book> = books()?.into_iter().map(|c| c.book).filter(|b| b.calendar().writable).collect();
    let was = all.clone();
    let out = pause_in(all.iter_mut(), words, from, to)?;
    for (b, was) in all.iter_mut().zip(&was).filter(|(b, was)| b != was) { put(&open(was.id())?.path, was, b)?; }
    Ok(out)
}
pub fn pause_in<'a>(books: impl Iterator<Item = &'a mut Book>, words: &str, from: &str, to: &str) -> R<Vec<(String, String, String)>> {
    let line = book::pause_text(from, to)?;
    let end = crate::home::ymd(to).and_then(|d| d.succ_opt()).unwrap_or_default().to_string();
    let (a, z) = (super::secs(from).unwrap_or_default(), super::secs(&end).unwrap_or_default());
    let split = |s: &str| crate::ask::folded(s).split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(String::from).collect::<Vec<_>>();
    let want = split(words);
    if want.is_empty() { return Err("Say which event".into()); }
    let mut out = vec![];
    for b in books {
        let whole = split(&b.name()) == want;
        let days = b.events(a, z);
        let me = b.id().to_string();
        for x in b.blocks.iter_mut().filter(|x| !x.get("repeat").is_empty()) {
            let (id, name) = (x.id(), split(&x.title()));
            if !(whole || want.iter().all(|w| name.contains(w))) || !days.iter().any(|e| e.recurring_id == id) { continue; }
            x.add("pause", &line);
            out.push((me.clone(), id, x.title()));
        }
    }
    if out.is_empty() { return Err("Nothing that repeats has this name and a day then. Ask them what it is called in their calendar.".into()); }
    Ok(out)
}

fn color_ok(c: &str) -> bool { c.len() == 7 && c.starts_with('#') && c[1..].chars().all(|x| x.is_ascii_hexdigit()) }

pub fn add(name: &str, color: &str) -> R<Calendar> {
    let _saving = saving();
    if name.trim().is_empty() { return Err("Give it a name".into()); }
    if !color_ok(color) { return Err("That is no colour".into()); }
    let all = books()?;
    if all.iter().any(|c| c.book.calendar().name.to_lowercase() == book::title_of(name).to_lowercase()) { return Err("There is one with this name already".into()); }
    let b = Book::new(&new_id(), name, color, all.is_empty());
    write_atomic(&path_for(&dir(), name), &b.text())?;
    Ok(b.calendar())
}

pub fn rename(calendar: &str, name: &str) -> R<()> {
    if name.trim().is_empty() { return Err("Give it a name".into()); }
    let _saving = saving();
    // The name is his own, also of a calendar that he can only read.
    let mut c = cal(calendar)?;
    c.book.rename(name);
    write_atomic(&c.path, &c.book.text())
}

/// A calendar with all that is in it goes to the bin. Returns its key there, for Undo. The main one stays: new events go into it.
pub fn remove(calendar: &str) -> R<String> {
    let _saving = saving();
    let mut c = cal(calendar)?;
    if list()?.iter().any(|x| x.primary && x.id == c.book.id()) { return Err(format!("{} is your main calendar, so it stays", c.book.name())); }
    settle(&mut c, |p| bin(p, "a second version that OneDrive made, joined with the first"))?;
    let now = chrono::Local::now();
    crate::library::trash_move(&crate::library::onedrive(), &root(), &c.path, &now.format("%Y-%m-%d").to_string(), &now.format("%H:%M").to_string(), "deleted in Life OS calendar")
}

/// A free file name for a calendar.
pub fn path_for(dir: &Path, name: &str) -> PathBuf {
    let stem = Some(crate::plan::file_stem(name)).filter(|s| !s.is_empty() && !crate::notes::hidden(s) && !format!("{s}.md").eq_ignore_ascii_case(MARK)).unwrap_or_else(|| "Calendar".into());
    crate::library::free_name(dir, &format!("{stem}.md"))
}

/// Whether he may start with an empty calendar: `Err` says why not. Files or a sign-in of before mean that he has events
/// somewhere, and an empty calendar would cut the link to them on every computer. What cannot be looked at is an error too.
pub fn may_be_empty() -> R<()> { empty_in(&root(), crate::calendar::google::used()?) }
pub fn not_here(root: &Path) -> String { format!("Your Life OS folder is not here yet. {}", if crate::homedir::synced(root) { "Wait until OneDrive is done." } else { "Is its disk connected?" }) }
pub fn empty_in(root: &Path, google: bool) -> R<()> {
    let dir = root.join("calendar");
    let there = |p: &Path| p.try_exists().map_err(|e| format!("Could not look for {}: {e}", p.display()));
    if !there(root)? { return Err(not_here(root)); }
    if google { return Err("Google Calendar was used with Life OS. Bring those events in.".into()); }
    if there(&dir.join(MARK))? || there(&dir.join("_google.json"))? || !files_in(&dir)?.is_empty() { return Err("There are calendar files in Life OS already. Nothing was changed. Wait until OneDrive is done, then look here again.".into()); }
    Ok(())
}

/// A first calendar of his own, only by its own button.
pub fn start_empty() -> R<()> {
    let _saving = saving();
    if on() { return Ok(()); }
    may_be_empty()?;
    let name = crate::settings::read()["user_name"].as_str().map(str::trim).filter(|n| !n.is_empty()).unwrap_or("My calendar").to_string();
    write_atomic(&path_for(&dir(), &name), &Book::new(&new_id(), &name, "#7986cb", true).text())?;
    write_atomic(&dir().join(MARK), "# The calendar\n\nIt began empty, by the button on the Calendar page.\n")
}
