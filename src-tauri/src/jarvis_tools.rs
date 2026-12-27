//! What Jarvis may change, and how it is taken back.
//! Claude names a tool and what to do with it, jarvis.rs asks the user where that is needed, and `run` does it.
//! Adding is done at once, with Undo. Changing or moving text that exists is only written down: the app does it when
//! the user presses Yes. Nothing here deletes. Each change is a card file in `%LOCALAPPDATA%\LifeOSDesktop\jarvis\cards\`.

use crate::claude::Told;
use crate::jarvis_more as more;
use crate::jarvis_read as look;
use crate::notes::{plain, raw, read, root, saving, write_atomic};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::cell::RefCell;
use std::path::{Component, Path, PathBuf};

type R<T> = Result<T, String>;

/// One card in the chat. `state`: "asks" (waits for Yes), "done" (has Undo), "undone" or "no".
/// `page` opens what it is about.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Card { pub id: String, pub title: String, pub before: String, pub after: String, pub state: String, #[serde(default)] pub page: String }

/// A file as it was and as it is after the card, every byte of it; `before` is empty for a new file.
#[derive(Serialize, Deserialize)]
struct Change { file: String, before: String, after: String }

/// `event`: one that was added. `pauses`: repeats that rest now, each as calendar, id, first and last day.
#[derive(Serialize, Deserialize, Default)]
struct Record { card: Card, changes: Vec<Change>, event: String, #[serde(default)] pauses: Vec<[String; 4]> }

/// Where chats and cards are kept.
pub(crate) fn dir() -> PathBuf {
    // The tests never write among his chats.
    if cfg!(test) && std::env::var_os("LIFEOS_JARVIS_DIR").is_none() { return std::env::temp_dir().join(format!("life-os-jarvis-{}", std::process::id())); }
    std::env::var("LIFEOS_JARVIS_DIR").map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join(r"LifeOSDesktop\jarvis"))
}

fn card_path(id: &str) -> R<PathBuf> {
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric()) { return Err("Unknown card".into()); }
    Ok(dir().join("cards").join(format!("{id}.json")))
}

fn save(r: &Record) -> R<()> { write_atomic(&card_path(&r.card.id)?, &serde_json::to_string(r).map_err(|e| e.to_string())?) }

fn load(id: &str) -> R<Record> { serde_json::from_str(&read(&card_path(id)?)?).map_err(|_| "Unknown card".into()) }

pub(crate) fn card(id: &str) -> Option<Card> { load(id).ok().map(|r| r.card) }

/// A card's name starts with its chat, so a card whose answer was cut off is still found (`cards_of`).
fn new_id() -> String {
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let chat = CHAT.with_borrow(String::clone);
    format!("{chat}x{:x}{:x}{n:x}", chrono::Local::now().timestamp_millis(), std::process::id())
}

/// A tool that reads; the calendar in jarvis_more.rs is another one. The money folder is shut to jarvis_read.rs: its lines hold whole account numbers.
pub(crate) const MONEY: &str = "money";

/// Puts repeating events to rest for some days.
pub(crate) const PAUSE: &str = "pause_event";

thread_local! {
    /// The chat that this thread answers.
    static CHAT: RefCell<String> = const { RefCell::new(String::new()) };
}

/// The file of every card made in a chat, oldest first. They go with the chat (`jarvis::sweep`): each holds whole texts for its Undo.
pub(crate) fn card_files(chat: &str) -> Vec<PathBuf> {
    let start = format!("{chat}x");
    let mut all: Vec<PathBuf> = std::fs::read_dir(dir().join("cards")).into_iter().flatten().flatten().map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "json") && p.file_name().is_some_and(|n| n.to_string_lossy().starts_with(&start))).collect();
    all.sort();
    all
}

/// Every card made in a chat, oldest first.
pub(crate) fn cards_of(chat: &str) -> Vec<Card> { card_files(chat).iter().filter_map(|p| card(&p.file_stem()?.to_string_lossy())).collect() }

/// A Markdown file of the Life OS folder, by its path inside it. Nothing outside, no private or hidden names.
pub(crate) fn inside(rel: &str) -> R<PathBuf> {
    let p = Path::new(rel);
    let no = || format!("Not a file Jarvis may change: {rel}");
    // CLAUDE.md, CLAUDE.local.md and AGENTS.md tell a later Claude Code what to do. "~" is for their short names.
    let name = p.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
    let ok = !rel.contains(':') && name.ends_with(".md") && !["claude", "agents"].contains(&name.split(['.', '~']).next().unwrap_or("").trim())
        && p.components().all(|c| matches!(c, Component::Normal(n) if !n.to_string_lossy().starts_with(['_', '.'])));
    // Before anything touches the disk: Windows calls the computer that a path like \\name\x.md names.
    if !ok { return Err(no()); }
    let full = root().join(p);
    // The calendar has its own tools, and its names go to Claude only through them. `real` below catches a short name of the folder.
    let calendar = |c: &str| c.eq_ignore_ascii_case("calendar");
    if p.components().next().is_some_and(|c| calendar(&c.as_os_str().to_string_lossy())) { return Err(no()); }
    // A link in the folder must not lead a change out of it: the nearest part that exists has to be inside for real.
    let real = full.ancestors().find_map(|a| a.canonicalize().ok());
    if root().canonicalize().is_ok_and(|home| !real.as_ref().is_some_and(|r| r.strip_prefix(home).is_ok_and(|in_it| !in_it.components().next().is_some_and(|c| calendar(&c.as_os_str().to_string_lossy()))))) { return Err(no()); }
    Ok(full)
}

/// The file of a card. The small list is shut to every tool: only `remember` writes its name on a card.
fn target(file: &str) -> R<PathBuf> { if file == more::LIST { Ok(root().join(file)) } else { inside(file) } }

/// The lines in `after` that `before` does not have, as one block.
fn added(before: &str, after: &str) -> Vec<String> {
    let (a, b): (Vec<&str>, Vec<&str>) = (before.lines().collect(), after.lines().collect());
    let head = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let tail = a[head..].iter().rev().zip(b[head..].iter().rev()).take_while(|(x, y)| x == y).count();
    b[head..b.len() - tail].iter().map(|s| s.to_string()).collect()
}

/// Takes the lines a card added out of the file as it is now, so later additions stay.
/// None when the card did more than add one block, or that block is not there once.
fn without(now: &str, before: &str, after: &str) -> Option<String> {
    let block = added(before, after);
    let pure = !block.is_empty() && after.lines().count() == before.lines().count() + block.len();
    if !pure { return None; }
    let mut lines: Vec<&str> = now.lines().collect();
    let at: Vec<usize> = (0..lines.len()).filter(|i| lines[*i..].starts_with(&block.iter().map(String::as_str).collect::<Vec<_>>())).collect();
    let [at] = at[..] else { return None };
    lines.drain(at..at + block.len());
    Some(lines.join("\n") + if now.ends_with('\n') { "\n" } else { "" })
}

/// `text` with the line ends and the mark at the start that the file has.
fn like(file: &str, text: &str) -> String {
    let mark = if file.starts_with('\u{feff}') { "\u{feff}" } else { "" };
    mark.to_string() + &if file.contains("\r\n") { text.replace('\n', "\r\n") } else { text.to_string() }
}

/// Writes them all or none, each as (file, as it is, as it will be): when one fails, the ones before it go back.
fn write_all(writes: &[(PathBuf, String, String)], why: &str) -> R<()> {
    for (i, (p, _, new)) in writes.iter().enumerate() {
        if let Err(e) = crate::recycle::cut(p, why, || write_atomic(p, new)) {
            for (p, old, _) in writes[..i].iter().rev() { write_atomic(p, old).map_err(|e2| format!("{e}. {} could not be put back: {e2}", p.display()))?; }
            return Err(e);
        }
    }
    Ok(())
}

/// Runs an addition and writes its card: `rel` is the file it goes into.
fn add(title: &str, rel: &str, run: impl FnOnce() -> R<()>) -> R<Card> {
    let p = inside(rel)?;
    let _saving = saving(); // nobody else writes in between, so Undo takes back this change and no other
    let before = raw(&p)?;
    run()?;
    let after = raw(&p)?;
    if plain(&after) == plain(&before) { return Err("It was already there, so nothing changed.".into()); }
    done(title, rel, before, after)
}

fn done(title: &str, rel: &str, before: String, after: String) -> R<Card> {
    let shown = added(&plain(&before), &plain(&after)).into_iter().filter(|l| !l.trim().is_empty()).collect::<Vec<_>>().join("\n");
    let card = Card { id: new_id(), title: title.into(), before: String::new(), after: shown, state: "done".into(), page: crate::search::opens(rel, &after, "") };
    save(&Record { card: card.clone(), changes: vec![Change { file: rel.into(), before, after }], ..Default::default() })?;
    Ok(card)
}

fn lines_of(t: &str) -> usize { t.lines().filter(|l| !l.trim().is_empty()).count() }

/// A change to text that exists: written down only.
fn ask(title: String, before: &str, after: &str, page: String, changes: Vec<Change>) -> R<Card> {
    let card = Card { id: new_id(), title, before: before.into(), after: after.into(), state: "asks".into(), page };
    save(&Record { card: card.clone(), changes, ..Default::default() })?;
    Ok(card)
}

/// `old`, found exactly once in the file.
fn once(text: &str, old: &str, file: &str) -> R<()> {
    match text.matches(old).count() {
        1 => Ok(()),
        0 => Err(format!("That text is not in {file}. Read the file again and copy it exactly.")),
        _ => Err(format!("That text is in {file} more than once. Give more of the lines around it.")),
    }
}

fn change_text(file: &str, old: &str, new: &str) -> R<Card> {
    inside(file)?;
    // Only what Jarvis may read as well: the faults below tell whether a text stands in the file, and no card asks before them.
    let p = look::path(file)?;
    let was = raw(&p)?;
    let text = plain(&was);
    let (old, new) = (old.replace("\r\n", "\n"), new.replace("\r\n", "\n"));
    if old.trim().is_empty() { return Err("Give the exact text to change".into()); }
    once(&text, &old, file)?;
    let after = text.replacen(&old, &new, 1);
    // No delete: a change may not leave fewer lines than it found.
    if new.trim().is_empty() || lines_of(&after) < lines_of(&text) { return Err("Jarvis cannot delete. A change must keep every line.".into()); }
    ask(format!("Change {file}?"), &old, &new, crate::search::opens(file, &after, ""), vec![Change { file: file.into(), after: like(&was, &after), before: was }])
}

fn move_text(from: &str, text: &str, to: &str) -> R<Card> {
    inside(from)?;
    inside(to)?;
    let (a, b) = (look::path(from)?, look::path(to)?); // as in `change_text`
    if a == b { return Err("Those are the same file".into()); }
    let (src_was, dst_was) = (raw(&a)?, raw(&b)?);
    let (src, dst) = (plain(&src_was), plain(&dst_was));
    if dst.is_empty() { return Err(format!("{to} is not there")); }
    let wanted = text.replace("\r\n", "\n");
    let wanted = wanted.trim_end_matches('\n');
    if wanted.trim().is_empty() { return Err("Give the exact lines to move".into()); }
    let block = format!("{wanted}\n");
    let src_nl = if src.ends_with('\n') { src.clone() } else { format!("{src}\n") };
    once(&src_nl, &block, from)?;
    if !(src_nl.starts_with(&block) || src_nl.contains(&format!("\n{block}"))) { return Err("Give whole lines".into()); }
    let left = src_nl.replacen(&block, "", 1);
    let got = format!("{}\n{block}", dst.trim_end_matches('\n'));
    ask(format!("Move from {from} to {to}?"), wanted, wanted, crate::search::opens(to, &got, ""),
        vec![Change { file: to.into(), after: like(&dst_was, &got), before: dst_was }, Change { file: from.into(), after: like(&src_was, &left), before: src_was }])
}

/// "1965-12-28" as "28 December 1965", and "12-28" as "28 December".
fn spoken(born: &str) -> String {
    let (day, how) = if born.len() == 5 { (format!("2000-{born}"), "%-d %B") } else { (born.to_string(), "%-d %B %Y") };
    crate::home::ymd(&day).map(|d| d.format(how).to_string()).unwrap_or_default()
}

/// The page of the day when this birthday comes next.
fn day_page(day: &str) -> String { format!("/calendar/day/?day={day}") }

/// A birthday, for someone in people.md or someone new. It always waits for Yes: a wrong day is not seen until it has passed.
fn set_birthday(name: &str, born: &str, tag: &str) -> R<Card> {
    let was = raw(&inside("people.md")?)?;
    let (old, new, name, after) = crate::life::with_birthday(&plain(&was), name, born, tag)?;
    let known = crate::life::parse_people(&plain(&was)).iter().any(|p| p.name == name);
    let tag = if known || tag.is_empty() { String::new() } else { format!(" · {tag}") };
    let page = crate::life::next_birthday(&new, chrono::Local::now().date_naive()).map(|d| day_page(&d.to_string())).unwrap_or_default();
    ask(format!("{} {name}'s birthday?", if old.is_empty() { "Add" } else { "Change" }), &spoken(&old), &(spoken(&new) + &tag), page,
        vec![Change { file: "people.md".into(), after: like(&was, &after), before: was }])
}

fn today() -> String { chrono::Local::now().format("%Y-%m-%d").to_string() }

/// One tool call. Every argument comes from the model, so each is checked here or by the function it goes to.
fn call(name: &str, args: &Value) -> R<Card> {
    let s = |k: &str| args[k].as_str().unwrap_or("").trim().to_string();
    let need = |k: &str| Some(s(k)).filter(|v| !v.is_empty()).ok_or(format!("Missing: {k}"));
    // Written out again, as "2026-1-2" also reads as a date but names another file.
    let day = |d: &str| chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").map(|d| d.format("%Y-%m-%d").to_string()).map_err(|_| "The date must be YYYY-MM-DD".to_string());
    let date = || { let d = s("date"); if d.is_empty() { Ok(today()) } else { day(&d) } };
    match name {
        "add_todo" => {
            let (text, date) = (need("text")?, s("date"));
            let date = if date.is_empty() { date } else { day(&date)? };
            add("Added a to-do", "todo.md", || crate::plan::plan_item_add("todo.md".into(), text, date))
        }
        "add_grocery" => {
            let items: Vec<_> = args["items"].as_array().map(|a| a.iter().filter_map(Value::as_str).map(|t| crate::wellbeing::NewGrocery { aisle: String::new(), text: t.into() }).collect()).unwrap_or_default();
            add("Added to groceries", "groceries.md", || crate::wellbeing::wb_grocery_add(items).map(|_| ()))
        }
        "add_shopping" => {
            let (name, album) = (need("name")?, s("album"));
            let album = crate::shopping::album_for(&crate::shopping::load(&root())?.albums, &name, &album)?;
            let thing = crate::shopping::Typed { name, price: s("price"), link: s("link"), why: s("why"), ..Default::default() };
            add(&if album.is_empty() { "Added to Shopping".into() } else { format!("Added to {album}") }, "shopping.md", || crate::shopping::shopping_add(album, thing).map(|_| ()))
        }
        "add_list_item" => {
            let (file, text) = (need("file")?, need("text")?);
            if !(file.starts_with("lists/") || file.starts_with("trips/")) { return Err("The file must be in lists/ or trips/".into()); }
            add(&format!("Added to {file}"), &file.clone(), || crate::life::life_check_add(file, text))
        }
        "tick_habit" => {
            let (habit, date) = (need("name")?, date()?);
            let known = read(&root().join("habits.md"))?.lines().any(|l| l.trim().strip_prefix("- ").is_some_and(|h| h.trim().eq_ignore_ascii_case(&habit)));
            if !known { return Err(format!("No habit called {habit}. The names are in habits.md.")); }
            add("Ticked a habit", &format!("today/{date}.md"), || crate::plan::plan_habit_set(date.clone(), habit, true))
        }
        "add_spend" => {
            let (what, date) = (need("what")?, date()?);
            let amount = args["amount"].as_f64().filter(|a| *a > 0.0 && a.is_finite()).ok_or("The amount must be a number above 0")?;
            add("Added spending", &format!("money/{}.md", &date[..7]), || crate::money::money_add(date.clone(), -amount, what, String::new()))
        }
        "add_journal" => {
            let (text, date) = (need("text")?, date()?);
            add("Added to your journal", &format!("journal/{date}.md"), || {
                let e = crate::mind::journal_read(date.clone())?;
                let joined = if e.text.is_empty() { text } else { format!("{}\n\n{text}", e.text) };
                crate::mind::journal_save(date.clone(), joined, e.grateful, None).map(|_| ())
            })
        }
        "add_note" => {
            let (title, text) = (need("title")?, need("text")?);
            inside(&format!("notes/{}.md", crate::plan::file_stem(&title)))?; // before it is written, so no note comes without a card
            let _saving = saving();
            let stem = crate::mind::save_note_in(&root(), "", &title, &text, false)?;
            let rel = format!("notes/{stem}.md");
            let after = raw(&inside(&rel)?)?;
            done("Made a note", &rel, String::new(), after)
        }
        "add_event" => {
            let (title, date, time) = (need("title")?, day(&need("date")?)?, s("time"));
            let minutes = args["minutes"].as_u64().filter(|m| (1..=1440).contains(m)).unwrap_or(60) as u32;
            let (start, end, all_day) = crate::capture::times(&date, Some(time.as_str()).filter(|t| !t.is_empty()), minutes)?;
            let e = crate::calendar::calendar_create("primary".into(), title.clone(), start, end, all_day, String::new(), None)?;
            let card = Card { id: new_id(), title: "Added an event".into(), before: String::new(), after: format!("{title} · {date} {time}").trim().to_string(), state: "done".into(), page: day_page(&date) };
            save(&Record { card: card.clone(), event: e.id, ..Default::default() })?;
            Ok(card)
        }
        PAUSE => {
            let back = day(&need("back")?)?;
            let from = Some(s("from")).filter(|f| !f.is_empty()).map_or_else(|| Ok(today()), |f| day(&f))?;
            let last = crate::home::ymd(&back).and_then(|d| d.pred_opt()).map(|d| d.to_string()).filter(|l| *l >= from).ok_or("back must be after from")?;
            let got = crate::calendar::pause_named(&need("name")?, &from, &last)?;
            let mut names: Vec<&str> = got.iter().map(|(_, _, n)| n.as_str()).collect();
            names.dedup();
            let card = Card { id: new_id(), title: "Paused".into(), before: String::new(), after: format!("{} · {from} to {last}", names.join(", ")), state: "done".into(), page: day_page(&from) };
            save(&Record { card: card.clone(), pauses: got.iter().map(|(c, id, _)| [c.clone(), id.clone(), from.clone(), last.clone()]).collect(), ..Default::default() })?;
            Ok(card)
        }
        more::REMEMBER => {
            let was = raw(&target(more::LIST)?)?;
            let (after, line) = more::remember(&plain(&was), &need("text")?)?;
            ask("Remember this?".into(), "", &line, String::new(), vec![Change { file: more::LIST.into(), after: like(&was, &after), before: was }])
        }
        "set_birthday" => set_birthday(&need("name")?, &need("date")?, &s("tag")),
        "change_text" => change_text(&need("file")?, args["old"].as_str().unwrap_or(""), args["new"].as_str().unwrap_or("")),
        "move_text" => move_text(&need("from")?, args["text"].as_str().unwrap_or(""), &need("to")?),
        _ => Err("No such tool".into()),
    }
}

/// The user pressed a button on a card: `yes` does a waiting change, not `yes` turns it down or undoes it.
/// Every file is checked first, so a card is done whole or not at all.
pub(crate) fn press(id: &str, yes: bool) -> R<Card> {
    let _one = {
        static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
        ONE.lock().unwrap_or_else(|e| e.into_inner())
    };
    let mut r = load(id)?;
    match (r.card.state.as_str(), yes) {
        ("asks", false) => r.card.state = "no".into(),
        ("asks", true) => {
            let _saving = saving();
            let mut writes = vec![];
            // The new place first: a stop half way leaves a line twice, never gone.
            for c in &r.changes {
                let p = target(&c.file)?;
                if raw(&p)? != c.before { return Err(format!("{} changed since. Ask Jarvis again.", c.file)); }
                writes.push((p, c.before.clone(), c.after.clone()));
            }
            write_all(&writes, "changed by Jarvis")?;
            r.card.state = "done".into();
        }
        ("done", false) => {
            if !r.pauses.is_empty() {
                for [calendar, id, from, to] in &r.pauses {
                    // One that he took away in the calendar already is no fault.
                    if let Err(e) = crate::calendar::calendar_pause_off(calendar.clone(), id.clone(), from.clone(), to.clone()) && crate::calendar::calendar_pauses(calendar.clone(), id.clone())?.contains(&(from.clone(), to.clone())) { return Err(e); }
                }
            } else if !r.event.is_empty() {
                crate::calendar::calendar_delete("primary".into(), r.event.clone(), None)?;
            } else {
                let _saving = saving();
                let mut writes = vec![];
                // Backwards, so a move puts the line back before it leaves the new place.
                for c in r.changes.iter().rev() {
                    let p = target(&c.file)?;
                    let now = raw(&p)?;
                    let back = if now == c.after { c.before.clone() } else { like(&now, &without(&plain(&now), &plain(&c.before), &plain(&c.after)).ok_or("Changed since. Undo it in the app")?) };
                    writes.push((p, now, back));
                }
                match &writes[..] {
                    // A file the card made goes to the trash.
                    [(p, now, back)] if back.is_empty() && *now == r.changes[0].after => {
                        let od = root().ancestors().nth(2).map(Path::to_path_buf).ok_or("No OneDrive folder")?;
                        let now = chrono::Local::now();
                        crate::library::trash_move(&od, &root(), p, &now.format("%Y-%m-%d").to_string(), &now.format("%H:%M").to_string(), "undone in Jarvis")?;
                    }
                    _ => write_all(&writes, "undone in Jarvis")?,
                }
            }
            r.card.state = "undone".into();
        }
        _ => return Ok(r.card),
    }
    save(&r)?;
    Ok(r.card)
}

pub(crate) fn tools() -> Vec<Value> {
    let text = json!({ "type": "string" });
    let date = json!({ "type": "string", "description": "YYYY-MM-DD" });
    let tool = |name: &str, about: &str, props: Value, required: &[&str]| json!({ "name": name, "description": about, "input_schema": { "type": "object", "properties": props, "required": required } });
    vec![
        tool("add_todo", "Add a to-do. date is its due day, if any.", json!({ "text": text, "date": date }), &["text"]),
        tool("add_event", "Add a calendar event. time is HH:MM, left out for a whole day.", json!({ "title": text, "date": date, "time": text, "minutes": { "type": "integer" } }), &["title", "date"]),
        tool(PAUSE, "Let repeating events rest for some days, when they say something is off or on a break for a while. name is a word of the event, or the name of a calendar for everything that repeats in it. from is the first day off, today if left out. back is the first day it is on again: for \"until the 4th\" that is the 4th. It does not tell you the names of the events; the card shows them.", json!({ "name": text, "from": date, "back": date }), &["name", "back"]),
        tool("add_note", "Make a new note.", json!({ "title": text, "text": text }), &["title", "text"]),
        tool("add_journal", "Add a paragraph to the journal of a day, today if no date.", json!({ "text": text, "date": date }), &["text"]),
        tool("add_grocery", "Add food and other things for the kitchen to the groceries list.", json!({ "items": { "type": "array", "items": text } }), &["items"]),
        tool("add_shopping", "Put one thing the person wants to buy into Shopping, for anything that is no food. album as in shopping.md, left out when not sure. price, link and why only when the person gave them.", json!({ "name": text, "album": text, "price": text, "link": text, "why": text }), &["name"]),
        tool("add_list_item", "Add an item to a list file in lists/, or to the packing list of a trip file in trips/.", json!({ "file": text, "text": text }), &["file", "text"]),
        tool("tick_habit", "Mark a habit as done for a day, today if no date. name exactly as in habits.md.", json!({ "name": text, "date": date }), &["name"]),
        tool("add_spend", "Write down money spent.", json!({ "amount": { "type": "number" }, "what": text, "date": date }), &["amount", "what"]),
        tool("set_birthday", "Set or change the birthday of a person, also of someone new. Look in people.md first and give the name as it stands there. date is YYYY-MM-DD, or MM-DD when the year is not known. tag is only for someone new, such as Family or Friend. It waits for the person to press Yes.", json!({ "name": text, "date": text, "tag": text }), &["name", "date"]),
        tool("change_text", "Change text that is in a .md file. old must be in the file exactly once. It waits for the person to press Yes. It cannot delete lines.", json!({ "file": text, "old": text, "new": text }), &["file", "old", "new"]),
        tool("move_text", "Move whole lines from one .md file to the end of another. It waits for the person to press Yes.", json!({ "from": text, "text": text, "to": text }), &["from", "text", "to"]),
        tool(MONEY, "Read the person's money: bank lines with their kind, and with no month and no word also the plan and the balances. month is YYYY-MM. find is a part of a line or a kind.", json!({ "month": text, "find": text }), &[]),
        tool(more::DAYS, "Read the names and times of the person's calendar events, from one day to another, 92 days at most. For every question about their calendar or their free time. They may not allow it; then say so.", json!({ "from": date, "to": date }), &["from"]),
        tool(more::REMEMBER, "Put one short line on the small list of what the person wants you to remember, only when they ask for it. Never about health and never about people. It waits for the person to press Yes.", json!({ "text": text }), &["text"]),
    ]
}

/// What a tool gives back to Claude, and the card it made.
pub(crate) struct Did { pub told: Told, pub card: Option<Card> }

/// One call of a tool of this file, or of the two that read the money and the calendar.
pub(crate) fn run(chat: &str, name: &str, args: &Value) -> Did {
    CHAT.set(chat.into());
    let given = |k: &str| args[k].as_str().unwrap_or("").trim();
    let made = match name {
        MONEY => return book(crate::money::for_jarvis(given("month"), given("find"))),
        more::DAYS => return book(more::days_out(given("from"), given("to"))),
        _ => call(name, args),
    };
    let text = match &made {
        Ok(c) if c.state == "asks" => "Not done yet. The person sees the change and must press Yes. Do not say it is done.".into(),
        // The names of events are only for him, also when Jarvis may not look into the calendar.
        Ok(_) if name == PAUSE => "Done. The card shows them what rests, and has Undo.".into(),
        Ok(c) => format!("Done: {}: {}", c.title, c.after),
        Err(e) => e.clone(),
    };
    Did { told: Told { text, bad: made.is_err() }, card: made.ok() }
}

fn book(text: R<String>) -> Did {
    let bad = text.is_err();
    Did { told: Told { text: text.unwrap_or_else(|e| e), bad }, card: None }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn undo_takes_out_only_what_was_added() {
        let (before, after) = ("# To-do\n\n- [ ] A\n", "# To-do\n\n- [ ] A\n- [ ] milk\n");
        // A later addition stays.
        assert_eq!(without("# To-do\n\n- [ ] A\n- [ ] milk\n- [ ] eggs\n", before, after).unwrap(), "# To-do\n\n- [ ] A\n- [ ] eggs\n");
        assert_eq!(added(before, after), ["- [ ] milk"]);
        // A ticked habit is a changed line, not an added block.
        assert_eq!(without("- [x] Read\nmore\n", "- [ ] Read\n", "- [x] Read\n"), None);
        // The same line written by hand: which one is Jarvis's is a guess, so neither goes.
        assert_eq!(without("# To-do\n\n- [ ] A\n- [ ] milk\n- [ ] milk\n", before, after), None);
        assert_eq!(like("\u{feff}a\r\nb\r\n", "a\nc\n"), "\u{feff}a\r\nc\r\n");
    }

    #[test]
    fn a_pause_needs_a_day_to_come_back_and_tells_no_names() {
        let call = |args: Value| call(PAUSE, &args).map(|_| ()).unwrap_err();
        assert!(call(json!({ "name": "work" })).contains("back"));
        assert!(call(json!({ "back": "2027-01-04" })).contains("name"));
        assert!(call(json!({ "name": "work", "from": "2027-01-04", "back": "2027-01-04" })).contains("after"));
        assert!(call(json!({ "name": "work", "from": "2026-12-24", "back": "the 4th" })).contains("YYYY-MM-DD"));
        // Old cards have no list of pauses.
        assert!(serde_json::from_str::<Record>(r#"{"card":{"id":"a","title":"","before":"","after":"","state":"done"},"changes":[],"event":"e"}"#).unwrap().pauses.is_empty());
        let me = include_str!("jarvis_tools.rs");
        let says = &me[me.find("Ok(_) if name == PAUSE").unwrap()..];
        assert!(!says[..says.find('\n').unwrap()].contains("after"), "the card's words hold the names of events");
    }

    #[test]
    fn only_markdown_inside_the_folder() {
        for bad in ["calendar/Work.md", "Calendar/Work.md", "CALENDAR/new.md", "../x.md", "C:/x.md", "/x.md", r"\\pc\x.md", "_app-settings.json", "_private/a.md", "../../02_Files/Pictures/Photos/_private/albums/Sea.md", "_health/health.md", "_Health/health.md", "notes/../_health/health.md", "notes/../../x.md", "CLAUDE.md", "notes/agents.md", "notes/Claude.local.md", "notes/CLAUDE~1.MD", r"\\words.example\s\x.md", "//words.example/s/x.md", "a.txt", ".hidden.md", "x.md:stream"] {
            assert!(inside(bad).is_err(), "{bad}");
        }
        assert!(inside(more::LIST).is_err() && change_text(more::LIST, "a", "b").is_err() && move_text("todo.md", "a", more::LIST).is_err(), "only the tool of the small list writes on it");
        assert!(target(more::LIST).is_ok() && target("_app-settings.json").is_err() && target("_health/health.md").is_err());
        for ok in ["todo.md", "notes/Claude tips.md", "notes/Gift ideas.md", r"lists\Food.md"] { assert!(inside(ok).is_ok(), "{ok}"); }
    }

    #[test]
    fn a_change_never_tells_what_stands_in_the_money() {
        for f in ["money/2026-12.md", "Money/2026-12.md", r"MONEY\2026-12.md"] {
            for e in [change_text(f, "a", "b"), move_text(f, "a", "todo.md"), move_text("todo.md", "a", f)] {
                let e = e.unwrap_err();
                assert!(e.contains("may not open") || e.contains("There is no todo.md"), "{f}: {e}"); // the second: a computer without the folder
            }
        }
    }

    #[test]
    fn what_a_tool_read_is_an_answer_and_no_card() {
        let shut = book(Err("shut".into()));
        assert!(shut.told.bad && shut.told.text == "shut" && shut.card.is_none());
        assert!(!json!(tools()).to_string().contains("ealth book"), "the old Health book is shut: no tool reads it");
        assert!(call(MONEY, &json!({})).is_err() && call(more::DAYS, &json!({})).is_err(), "they are not among the tools that change something");
        let none = run("5", "delete_file", &json!({ "file": "todo.md" }));
        assert!(none.told.bad && none.card.is_none() && new_id().starts_with("5x"), "a card is found by the chat of its thread");
    }

    /// Yes, Undo and a failed write, on a copy of tests/sample: run by hand with OneDrive and LIFEOS_JARVIS_DIR set to it.
    #[test]
    #[ignore]
    fn on_a_copy() {
        assert!(std::env::var("LIFEOS_JARVIS_DIR").is_ok() && !root().to_string_lossy().contains(r"\you\OneDrive\01_"), "point OneDrive at a copy");
        let (a, b) = (root().join(r"notes\Test a.md"), root().join(r"notes\Test b.md"));
        let (was_a, was_b) = ("\u{feff}# A\r\n\r\none\r\ntwo\r\n", "# B\n\nx\n");
        let put = || { write_atomic(&a, was_a).unwrap(); write_atomic(&b, was_b).unwrap(); };
        put();
        let c = change_text("notes/Test a.md", "one\ntwo", "one\n2\n3").unwrap();
        assert_eq!((raw(&a).unwrap().as_str(), press(&c.id, true).unwrap().state.as_str()), (was_a, "done"));
        assert_eq!(raw(&a).unwrap(), "\u{feff}# A\r\n\r\none\r\n2\r\n3\r\n");
        assert_eq!((press(&c.id, false).unwrap().state.as_str(), raw(&a).unwrap().as_str()), ("undone", was_a));
        let m = move_text("notes/Test a.md", "two", "notes/Test b.md").unwrap();
        press(&m.id, true).unwrap();
        assert_eq!((raw(&a).unwrap().as_str(), raw(&b).unwrap().as_str()), ("\u{feff}# A\r\n\r\none\r\n", "# B\n\nx\ntwo\n"));
        press(&m.id, false).unwrap();
        assert_eq!((raw(&a).unwrap().as_str(), raw(&b).unwrap().as_str()), (was_a, was_b));
        // A birthday waits for Yes, keeps the rest of the line, and goes back as it was. Someone new gets a line, which Undo takes out.
        let p = root().join("people.md");
        let was = raw(&p).unwrap();
        for (name, date) in [("Leo", "01-04"), ("Tom Test", "05-04")] {
            let c = call("set_birthday", &json!({ "name": name, "date": date, "tag": "Friend" })).unwrap();
            assert!(c.state == "asks" && c.page.starts_with("/calendar/day/?day=") && raw(&p).unwrap() == was, "{c:?}");
            press(&c.id, true).unwrap();
            assert_ne!(raw(&p).unwrap(), was);
            press(&c.id, false).unwrap();
            assert_eq!(raw(&p).unwrap(), was);
        }
        // The second file cannot be written (a folder is in its place): the first goes back.
        let bad = root().join(r"notes\Test dir.md");
        std::fs::create_dir_all(&bad).unwrap();
        assert!(write_all(&[(b.clone(), was_b.into(), "new\n".into()), (bad, String::new(), "x".into())], "test").is_err());
        assert_eq!(raw(&b).unwrap(), was_b);
        assert!(call("tick_habit", &json!({ "name": "Stretch", "date": "2026-12-18" })).unwrap_err().contains("already there"));
    }

    #[test]
    fn a_birthday_is_said_in_words() {
        assert_eq!([spoken("1965-12-28"), spoken("02-29"), spoken("")], ["28 December 1965", "29 February", ""]);
        let old: Card = serde_json::from_str(r#"{"id":"1","title":"t","before":"","after":"a","state":"done"}"#).unwrap();
        assert!(old.page.is_empty(), "a card from before has no page");
    }

    #[test]
    fn every_tool_says_what_it_takes_and_none_deletes() {
        assert_eq!(tools().len(), 16);
        assert!(tools().iter().all(|t| t["input_schema"]["type"] == "object" && t["input_schema"]["required"].is_array() && t["description"].as_str().is_some_and(|d| !d.to_lowercase().contains("delete a"))));
    }
}
