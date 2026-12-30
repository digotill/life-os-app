//! App updates through winget: what can be updated, one app or all, and holding an app back. With each check every installed
//! app gets who updates it: winget, the Store, its launcher, or nobody we can ask. Every answer is kept in
//! `%LOCALAPPDATA%\LifeOSDesktop\updates.json`, so the page shows it at once and also sees what ran by itself.

use super::{installed::{self, Entry}, win, winget};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use std::time::Duration;

#[derive(Serialize, Deserialize, Clone, Default, Debug, PartialEq)]
#[serde(default)]
pub struct Item {
    id: String,
    name: String,
    version: String,
    available: String,
    /// On hold, winget's own mark: other tools leave it alone too.
    held: bool,
    /// It runs now, so it is left alone.
    running: bool,
    /// Installed for everyone, or not known: Windows may ask for admin.
    admin: bool,
    /// Its own folder is known, so it is certain whether it runs.
    known: bool,
    /// How the last update to this version went, and when; None when it was not tried.
    ok: Option<bool>,
    result: String,
    tried: u64,
}

/// One installed app, and who updates it.
#[derive(Serialize, Deserialize, Clone, Default, Debug, PartialEq)]
#[serde(default)]
pub struct Checked {
    id: String,
    name: String,
    /// "winget", "store", the launcher ("steam", "riot", see `Entry::from`), or "" when nobody can be asked.
    by: String,
    /// winget's id for it, or "".
    winget: String,
}

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct State {
    /// When winget last answered, in ms; 0 never.
    at: u64,
    /// When updates last ran by themselves.
    auto_at: u64,
    /// This computer has no winget.
    missing: bool,
    /// winget's id of the app that updates now, "" for none, and since when. The background writes it too, so the page can say so.
    doing: String,
    doing_at: u64,
    items: Vec<Item>,
    /// Every installed app, from the last check.
    apps: Vec<Checked>,
}

const ASK: Duration = Duration::from_secs(90);
const INSTALL: Duration = Duration::from_secs(30 * 60);

fn file() -> std::path::PathBuf { super::home().join("updates.json") }
fn read() -> State { std::fs::read_to_string(file()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default() }
fn save(s: &State) -> Result<(), String> { crate::notes::write_atomic(&file(), &serde_json::to_string(s).map_err(|e| e.to_string())?) }

/// One winget at a time in this process. winget itself waits for the other process.
static ONE: Mutex<()> = Mutex::new(());

fn letters(s: &str) -> String { s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect() }

/// The installed entries winget means. It cuts a long name with an ellipsis: then the start has to match.
fn same<'a>(name: &str, all: &'a [Entry]) -> Vec<&'a Entry> {
    let low = name.to_lowercase();
    all.iter().filter(|e| match low.strip_suffix('…') { Some(start) => e.name.to_lowercase().starts_with(start.trim_end()), None => e.name.to_lowercase() == low }).collect()
}

/// An app runs when a program from its folder runs, from winget's own folder for it, or a program or folder with its name.
/// Many installers do not write down their folder.
fn runs(item: &Item, entries: &[&Entry], programs: &[String]) -> bool {
    let dirs: Vec<String> = entries.iter().filter(|e| installed::own_folder(&e.dir)).map(|e| e.dir.to_lowercase() + r"\").chain([format!(r"\winget\packages\{}_", item.id.to_lowercase())]).collect();
    let names = [letters(item.name.trim_end_matches('…')), letters(item.id.rsplit('.').next().unwrap_or_default())];
    programs.iter().any(|p| {
        let low = p.to_lowercase();
        let file = low.rsplit('\\').next().unwrap_or_default();
        dirs.iter().any(|d| low.contains(d)) || names.contains(&letters(file.trim_end_matches(".exe"))) || low.split('\\').any(|f| letters(f) == names[0])
    })
}

fn look(items: &mut [Item]) {
    let (all, programs) = (installed::registry(), win::processes());
    for i in items {
        let mine = same(&i.name, &all);
        i.admin = mine.is_empty() || mine.iter().any(|e| e.all_users);
        i.known = !mine.is_empty() && mine.iter().all(|e| installed::own_folder(&e.dir));
        i.running = runs(i, &mine, &programs);
    }
}

/// winget leaves an app on hold out of its list, so those come from the hold list, with the version last seen for them.
/// How the last try went stays while the new version is the same, and an app that did update stays for a day.
fn join(rows: Vec<winget::Row>, held: Vec<winget::Row>, before: &[Item], now: u64) -> Vec<Item> {
    let item = |r: winget::Row, held: bool| Item { id: r.id, name: r.name, version: r.version, available: r.available, held, ..Default::default() };
    let seen = |id: &str| before.iter().find(|b| b.id == id).map(|b| b.available.clone()).unwrap_or_default();
    let free = rows.into_iter().filter(|r| winget::is_id(&r.id) && !held.iter().any(|h| h.id == r.id)).map(|r| item(r, false)).collect::<Vec<_>>();
    let mut all: Vec<Item> = free.into_iter().chain(held.iter().filter(|r| winget::is_id(&r.id)).map(|r| Item { available: seen(&r.id), ..item(r.clone(), true) })).collect();
    // An app installed twice has two rows, and the page needs each id once.
    let mut once = std::collections::HashSet::new();
    all.retain(|i| once.insert(i.id.clone()));
    for i in all.iter_mut().filter(|i| !i.held) {
        if let Some(b) = before.iter().find(|b| b.id == i.id && b.available == i.available) { (i.ok, i.result, i.tried) = (b.ok, b.result.clone(), b.tried); }
    }
    all.extend(before.iter().filter(|b| b.ok == Some(true) && now.abs_diff(b.tried) < DAY && !once.contains(&b.id)).cloned());
    all
}

/// Who updates each app. winget comes first: it can update a few apps of the Store and all it installed itself.
fn who(all: &[Entry], known: &[(String, String)]) -> Vec<Checked> {
    let mut by_entry: std::collections::HashMap<&str, &str> = Default::default();
    for (name, id) in known { for e in same(name, all) { by_entry.entry(&e.id).or_insert(id); } }
    all.iter().map(|e| {
        let winget = by_entry.get(e.id.as_str()).copied().unwrap_or_default();
        let by = if !winget.is_empty() { "winget" } else if !e.store.is_empty() { "store" } else if e.command.contains("steam://uninstall/") { "steam" } else if !e.epic.is_empty() { "epic" } else if !["folder", "seen"].contains(&e.from) { e.from } else { "" };
        Checked { id: e.id.clone(), name: e.name.clone(), by: by.into(), winget: winget.into() }
    }).collect()
}

/// The apps on hold. Without an answer from winget the last list still holds, or they would be gone from the page.
fn held(answer: Result<(u32, String), String>, before: &[Item]) -> Vec<winget::Row> {
    match answer {
        Ok((0, text)) => winget::pins(&text),
        _ => before.iter().filter(|i| i.held).map(|i| winget::Row { name: i.name.clone(), id: i.id.clone(), version: i.version.clone(), available: i.available.clone() }).collect(),
    }
}

fn check() -> Result<State, String> {
    let before = read();
    let missing = |e: String| if e == winget::MISSING { Ok(State { missing: true, auto_at: before.auto_at, ..Default::default() }) } else { Err(e) };
    let (code, text) = match winget::run(winget::LIST, ASK) { Ok(r) => r, Err(e) => return missing(e) };
    let rows = winget::upgrades(code, &text).ok_or("Windows' install tool gave no list. Check the internet and try again.")?;
    let held = held(winget::run(winget::PINS, ASK), &before.items);
    let mut known: Vec<(String, String)> = winget::run(winget::KNOWN, ASK).map(|(_, t)| winget::pins(&t)).unwrap_or_default().into_iter().map(|r| (r.name, r.id)).collect();
    // Without an answer the last one still holds: an app does not leave winget.
    if known.is_empty() { known = before.apps.iter().map(|a| (a.name.clone(), a.winget.clone())).collect(); }
    known.extend(rows.iter().chain(&held).map(|r| (r.name.clone(), r.id.clone())));
    known.retain(|(_, id)| winget::is_id(id));
    let apps = who(&installed::entries(), &known);
    let mut items = join(rows, held, &before.items, super::now_ms());
    look(&mut items);
    let state = State { at: super::now_ms(), items, apps, missing: false, ..before };
    save(&state)?;
    Ok(state)
}

/// Why it is left alone now, or None.
fn skip(i: &Item) -> Option<&'static str> {
    if i.held { Some("It is on hold.") } else if i.running { Some("It is running. Close it and try again.") } else { None }
}

/// What may update while nobody is there: not tried yet, surely closed, and installed for this user only.
fn alone(i: &Item) -> bool { skip(i).is_none() && i.ok.is_none() && i.known && !i.admin }

/// Updates one app of the list. `by_itself`: nobody asked for it.
fn update(id: &str, by_itself: bool) -> Result<State, String> {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let mut item = read().items.into_iter().find(|i| i.id == id).ok_or("It is not in the list any more. Check again.")?;
    look(std::slice::from_mut(&mut item));
    // Left alone is not a result: the page says that it runs or is on hold.
    if skip(&item).is_none() && (!by_itself || alone(&item)) {
        let args = winget::update_args(id, by_itself)?;
        let _ = save(&State { doing: id.into(), doing_at: super::now_ms(), ..read() }); // only a word on the page
        let (ok, result) = match winget::run(&args, INSTALL) {
            Ok((code, text)) => winget::outcome(code, &text, &item.available),
            Err(e) => (false, if e == winget::MISSING { "Windows' install tool is missing on this PC.".into() } else { e }),
        };
        (item.ok, item.result, item.tried) = (Some(ok), result, super::now_ms());
    }
    // Read again: the other process may have written in the meantime.
    let mut state = State { doing: String::new(), doing_at: 0, ..read() };
    if let Some(i) = state.items.iter_mut().find(|i| i.id == id) { *i = item; }
    save(&state)?;
    Ok(state)
}

/// The last answer, with what runs now.
#[tauri::command(async)]
pub fn updates_last() -> State {
    let mut s = read();
    if super::now_ms().abs_diff(s.doing_at) > INSTALL.as_millis() as u64 { s.doing.clear(); } // it was cut off
    look(&mut s.items);
    s
}

#[tauri::command(async)]
pub fn updates_check() -> Result<State, String> {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    check()
}

#[tauri::command(async)]
pub fn updates_run(id: String) -> Result<State, String> { update(&id, false) }

#[tauri::command(async)]
pub fn updates_hold(id: String, on: bool) -> Result<State, String> {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    if !read().items.iter().any(|i| i.id == id) { return Err("It is not in the list any more. Check again.".into()); }
    let (code, text) = winget::run(&winget::pin_args(&id, on)?, ASK).map_err(|e| if e == winget::MISSING { "Windows' install tool is missing on this PC.".into() } else { e })?;
    if code != 0 { return Err(winget::outcome(code, &text, "").1); }
    let mut state = read();
    if let Some(i) = state.items.iter_mut().find(|i| i.id == id) { *i = Item { held: on, ok: None, result: String::new(), ..i.clone() }; }
    save(&state)?;
    Ok(state)
}

// ---- By itself ----

const DAY: u64 = 24 * 3600 * 1000;

const ASK_AGAIN: u64 = DAY / 4;

/// A minute without a touch, on the charger, no full-screen window. An app that runs is left alone anyway, so it need not wait for the night.
fn free(on: bool, idle: Duration, battery: bool, full: bool) -> bool { on && idle >= Duration::from_secs(60) && !battery && !full }

/// Four times a day it asks for new versions. A last time in the future, from a clock that was set back, does not stop it.
fn due(last: u64, now: u64) -> bool { now.abs_diff(last) >= ASK_AGAIN }

/// The time to keep for a try by itself. Without an answer, so with no internet, the next try is in an hour.
fn tried(now: u64, answered: bool) -> u64 { if answered { now } else { now.saturating_sub(ASK_AGAIN - 3600 * 1000) } }

fn free_now() -> bool {
    super::on("updates_auto") && crate::settings::page_on("/pc/apps") && free(true, win::idle(), win::on_battery(), crate::dictation::paste::fullscreen())
}

pub fn start() {
    std::thread::spawn(|| loop {
        std::thread::sleep(Duration::from_secs(120));
        if !free_now() { continue; }
        if due(read().auto_at, super::now_ms()) {
            let asked = { let _one = ONE.lock().unwrap_or_else(|e| e.into_inner()); check() };
            let state = State { auto_at: tried(super::now_ms(), asked.is_ok()), ..asked.clone().unwrap_or_else(|_| read()) };
            if save(&state).is_err() || asked.is_err() { continue; }
        }
        // One that ran at the check may be closed by now. The user may come back in the middle: the next app waits for the next quiet minute.
        let mut state = read();
        if !state.items.iter().any(|i| i.ok.is_none() && !i.held) { continue; }
        look(&mut state.items);
        for i in state.items.iter().filter(|i| alone(i)) { if !free_now() { break; } let _ = update(&i.id, true); }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(name: &str, id: &str, to: &str) -> winget::Row { winget::Row { name: name.into(), id: id.into(), version: "1".into(), available: to.into() } }
    fn entry(name: &str, dir: &str, all_users: bool) -> Entry { Entry { name: name.into(), dir: dir.into(), all_users, ..Default::default() } }

    #[test]
    fn an_app_on_hold_shows_once_and_keeps_its_new_version() {
        let before = [Item { id: "A.Chat".into(), available: "3".into(), ..Default::default() }];
        let items = join(vec![row("Notes", "A.Notes", "2"), row("Notes 1", "A.Notes", "2"), row("Chat", "A.Chat", "3"), row("Found", r"ARP\Machine\X64\Found", "9")], vec![row("Chat", "A.Chat", "")], &before, 0);
        assert_eq!(items.iter().map(|i| (i.id.as_str(), i.available.as_str(), i.held)).collect::<Vec<_>>(), [("A.Notes", "2", false), ("A.Chat", "3", true)]);
    }

    #[test]
    fn every_app_has_one_who_updates_it() {
        let all = [
            entry("Paint Notes", "", true), entry("A Very Long Name Indeed", "", false), Entry { store: "T.Term_x!App".into(), ..entry("Term", "", false) }, Entry { store: "P.Photos_x!App".into(), ..entry("Photos", "", false) },
            Entry { command: r#""C:\Steam\steam.exe" steam://uninstall/7"#.into(), ..entry("Kart", "", true) }, Entry { epic: "Sugar".into(), ..entry("Sugar", "", false) }, entry("Own Way", "", true),
            Entry { from: "riot", ..entry("Snow", "", false) }, Entry { from: "folder", ..entry("Tiles", "", false) },
        ];
        let all: Vec<Entry> = all.into_iter().enumerate().map(|(i, e)| Entry { id: format!("{i}"), ..e }).collect();
        let known = [("paint notes", "E.Paint"), ("A Very Long…", "E.Long"), ("Term", "E.Term"), ("Not Here", "E.Part")].map(|(a, b)| (a.to_string(), b.to_string()));
        assert_eq!(who(&all, &known).iter().map(|c| (c.by.as_str(), c.winget.as_str())).collect::<Vec<_>>(), [("winget", "E.Paint"), ("winget", "E.Long"), ("winget", "E.Term"), ("store", ""), ("steam", ""), ("epic", ""), ("", ""), ("riot", ""), ("", "")]);
    }

    #[test]
    fn a_saved_list_of_the_last_version_still_reads() {
        let s: State = serde_json::from_str(r#"{"at":5,"auto_at":0,"missing":false,"items":[{"id":"A.B","name":"B"}]}"#).unwrap();
        assert_eq!((s.at, s.items.len(), s.apps.len()), (5, 1, 0));
    }

    #[test]
    fn a_running_app_is_found_by_folder_by_wingets_folder_or_by_name() {
        let all = [entry("Paint Notes", r"C:\Program Files\PaintNotes", true), entry("Paint Notes Extra Long Edition", "", false), entry("Broken", r"C:\Program Files", true)];
        let it = |name: &str, id: &str| Item { name: name.into(), id: id.into(), ..Default::default() };
        let run = |i: &Item, p: &str| runs(i, &same(&i.name, &all), &[p.to_string()]);
        let notes = it("paint notes", "Example.PN");
        assert!(run(&notes, r"C:\program files\paintnotes\bin\helper.exe"));
        assert!(!run(&notes, r"C:\Program Files\PaintNotesOther\x.exe"));
        assert!(run(&notes, "PaintNotes.exe"));
        assert!(run(&it("Node Tool.js", "Example.NodeTool.LTS"), r"C:\Program Files\nodetooljs\node.exe"));
        assert!(run(&it("uv", "astral-sh.uv"), r"C:\Users\x\AppData\Local\Microsoft\WinGet\Packages\astral-sh.uv_Microsoft.Winget.Source_8wekyb3d8bbwe\tool.exe"));
        // A folder that is not the app's own would say that everything runs.
        assert!(!run(&it("Broken", "Example.Broken"), r"C:\Program Files\Other\other.exe"));
        assert_eq!(same("Paint Notes Extra…", &all).len(), 1);
    }

    #[test]
    fn a_result_stays_until_there_is_a_newer_version() {
        let tried = |id: &str, to: &str, ok: bool| Item { id: id.into(), available: to.into(), ok: Some(ok), result: "said".into(), tried: 5, ..Default::default() };
        let before = [tried("A.Same", "2", false), tried("A.Newer", "2", false), tried("A.Done", "2", true), tried("A.Gone", "2", false)];
        let rows = || vec![row("Same", "A.Same", "2"), row("Newer", "A.Newer", "3")];
        let got = |now: u64| join(rows(), vec![], &before, now).into_iter().map(|i| (i.id, i.ok)).collect::<Vec<_>>();
        assert_eq!(got(6), [("A.Same".into(), Some(false)), ("A.Newer".into(), None), ("A.Done".into(), Some(true))]);
        assert_eq!(got(5 + DAY).len(), 2);
    }

    #[test]
    fn by_itself_only_an_app_that_is_surely_closed_and_needs_nobody() {
        let good = Item { known: true, ..Default::default() };
        assert!(alone(&good));
        for bad in [Item { known: false, ..good.clone() }, Item { admin: true, ..good.clone() }, Item { ok: Some(false), ..good.clone() }, Item { running: true, ..good.clone() }, Item { held: true, ..good.clone() }] { assert!(!alone(&bad), "{bad:?}"); }
    }

    #[test]
    fn without_an_answer_the_holds_stay_and_the_next_try_is_in_an_hour() {
        let before = [Item { id: "A.Chat".into(), held: true, ..Default::default() }, Item { id: "A.Notes".into(), ..Default::default() }];
        assert_eq!(held(Err("slow".into()), &before).iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["A.Chat"]);
        assert_eq!(held(Ok((1, String::new())), &before).len(), 1);
        assert!(held(Ok((0, "There are no pins configured.".into())), &before).is_empty());
        let last = tried(9 * DAY, false);
        assert!(!due(last, 9 * DAY + 3500 * 1000) && due(last, 9 * DAY + 3600 * 1000));
        assert_eq!(tried(9 * DAY, true), 9 * DAY);
    }

    #[test]
    fn a_held_or_running_app_is_left_alone() {
        assert_eq!(skip(&Item::default()), None);
        assert!(skip(&Item { held: true, ..Default::default() }).is_some() && skip(&Item { running: true, ..Default::default() }).is_some());
    }

    #[test]
    fn updates_by_themselves_wait_for_the_switch_a_quiet_minute_and_power() {
        let rest = Duration::from_secs(60);
        assert!(free(true, rest, false, false) && !free(false, rest, false, false));
        assert!(!free(true, Duration::from_secs(59), false, false) && !free(true, rest, true, false) && !free(true, rest, false, true));
        assert!(due(0, ASK_AGAIN) && !due(1, ASK_AGAIN));
        assert!(due(9 * DAY, DAY)); // the clock was set back
    }

    /// Asks the real winget for its list and changes nothing: `cargo test the_real_updates_read -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn the_real_updates_read() {
        for args in [winget::LIST, winget::PINS, winget::KNOWN] {
            let t = std::time::Instant::now();
            let (code, text) = winget::run(args, ASK).unwrap();
            println!("{args:?}: 0x{code:08X} in {:?}, {} lines", t.elapsed(), text.lines().count());
            if args[0] == "upgrade" {
                let mut items = join(winget::upgrades(code, &text).expect("a list"), vec![], &[], 0);
                look(&mut items);
                for i in items { println!("  {} | {} | {} to {} | running {} | admin {}", i.name, i.id, i.version, i.available, i.running, i.admin); }
            }
            if args[0] == "list" {
                let known = winget::pins(&text).into_iter().map(|r| (r.name, r.id)).collect::<Vec<_>>();
                for c in who(&installed::entries(), &known) { println!("  {} | {} {}", c.name, if c.by.is_empty() { "nobody" } else { &c.by }, c.winget); }
            }
        }
    }
}
