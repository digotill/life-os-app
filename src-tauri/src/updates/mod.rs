//! Updates: a small daily newspaper. One edition a day, made in the background at the first start after 05:00, saved as
//! `%LOCALAPPDATA%\LifeOSDesktop\updates\2026-12-22.json`. After that it does not change. Weather, an official warning and "Claude has a
//! problem now" are in `weather.json` beside it, and new every hour while the page is used.
//!   net.rs, feed.rs   one source at a time, over https, with limits; its text made plain
//!   world.rs          the world and the picture of the day from Wikipedia, Brazil from Agência Brasil, the UK from the BBC, others from theirs
//!   countries.rs      whose home news the page shows (`news_countries`), with a newsroom for each
//!   ai.rs             new models from Hugging Face with their real file sizes, company news, tools
//!   editor.rs         the one question to Claude a day: public text in, checked lines out
//!   small.rs, lists.rs  "Good to know", and the big games that are out, much cheaper or free
//!   topics.rs         the topics he follows, what is big in them, and the rule that nothing comes twice
//!   places.rs         the saved cities, and which one is here; warnings.rs: the official warnings for it
//!   fresh.rs          the weather and the other things that do not wait for the next edition
//! Every source may fail. Its name then stands in `failed` and the rest of the page is made. The page only reads the files.

mod ai;
pub mod countries;
mod editor;
mod feed;
pub mod fresh;
mod lists;
#[cfg(test)]
mod live;
pub mod net;
pub mod places;
pub mod small;
pub mod topics;
mod warnings;
mod world;

use crate::library::allow;
use crate::notes::{root, write_atomic};
use chrono::{DateTime, Days, Local, NaiveDate, NaiveDateTime, Timelike};
use ai::{Ai, Extra};
use countries::Country;
use editor::{Before, Chosen, Section, Seen};
pub use net::sane;
use net::{fake, R};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};
use std::fs;
use tauri::Emitter;
use world::Raw;

// ---- What the page gets ----

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct Story {
    pub id: String, pub line: String, pub topic: String, pub url: String, pub source: String,
    #[serde(skip_serializing_if = "Option::is_none")] pub picture: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")] pub is_new: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct AiStory {
    #[serde(flatten)] pub story: Story,
    /// "model", "tool", "news" or "make".
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")] pub size_gb: Option<f64>,
    /// The memory of the graphics card it was measured against.
    #[serde(skip_serializing_if = "Option::is_none")] pub card_gb: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")] pub fits: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")] pub cloud: Option<bool>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Line {
    pub id: String, pub kind: String, pub line: String,
    #[serde(skip_serializing_if = "Option::is_none")] pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")] pub points: Option<Vec<f64>>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Out {
    pub id: String, /** "out", "sale", "cheaper" or "free" */ pub kind: String, pub title: String, pub line: String,
    #[serde(skip_serializing_if = "Option::is_none")] pub cover: Option<String>,
    /// How much cheaper it is, in per cent.
    #[serde(skip_serializing_if = "Option::is_none")] pub off: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")] pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")] pub until: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
pub struct Warning { pub line: String, pub url: String, pub from: String }
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
pub struct Picture { pub line: String, pub file: String, pub credit: String, pub url: String }
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
pub struct Night { pub question: String, pub answer: String }

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct Edition {
    pub date: String, pub made_at: String, pub minutes: u32,
    #[serde(skip_serializing_if = "Option::is_none")] pub warning: Option<Warning>,
    #[serde(skip_serializing_if = "Option::is_none")] pub one: Option<Story>,
    pub world: Vec<Story>, pub brazil: Vec<Story>, pub uk: Vec<Story>, pub ai: Vec<AiStory>, pub good: Vec<Line>, pub out: Vec<Out>,
    /// The news of the chosen countries, but for Brazil and the UK, which had a list of their own before there was a choice: by the names in countries.rs.
    pub home: Vec<Followed>,
    /// The topics he follows. One without a story had nothing big; one that is not here did not come.
    pub topics: Vec<Followed>,
    #[serde(skip_serializing_if = "Option::is_none")] pub picture: Option<Picture>,
    #[serde(skip_serializing_if = "Option::is_none")] pub night: Option<Night>,
    /// The parts still being made, by their names here: "one", "world", "brazil", "uk", "ai", "good", "out", "picture", and the topics and the other countries by theirs.
    pub waiting: Vec<String>,
    /// The parts that were made for this day, also those with nothing in them. What he turns on later is not here, and is made then.
    pub made: Vec<String>,
    /// The parts that did not come, by the same names, and after them the sources that did not answer, as people know them: "BBC".
    pub failed: Vec<String>,
    /// Why Claude chose nothing today, such as no key. The news are the sources' own headlines then.
    #[serde(skip_serializing_if = "Option::is_none")] pub claude: Option<String>,
}

/// One topic or country of the page: its name in `topics.rs` or `countries.rs`, and two stories at most.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Followed { pub id: String, pub stories: Vec<Story> }

/// The parts of a page before there were topics.
const PARTS: [&str; 8] = ["one", "world", "brazil", "uk", "ai", "good", "out", "picture"];
const GOOD: usize = 4;
/// The big story and two more of the world: only the biggest, and what touches the chosen countries. The page shows them all as "News".
const WORLD: usize = 3;
/// A topic is a small part: only the biggest.
const TOPIC: usize = 2;

impl Edition {
    /// Every story, with the AI ones as stories.
    fn stories(&self) -> impl Iterator<Item = &Story> { self.one.iter().chain(&self.world).chain(&self.brazil).chain(&self.uk).chain(self.home.iter().flat_map(|h| &h.stories)).chain(self.ai.iter().map(|a| &a.story)).chain(self.topics.iter().flat_map(|t| &t.stories)) }
    fn empty(&self) -> bool { self.stories().next().is_none() && self.good.is_empty() && self.out.is_empty() && self.picture.is_none() && self.topics.is_empty() }

    fn has(&self, part: &str) -> bool {
        match part {
            "one" => self.one.is_some(), "world" => !self.world.is_empty(), "brazil" => !self.brazil.is_empty(), "uk" => !self.uk.is_empty(),
            "ai" => !self.ai.is_empty(), "good" => !self.good.is_empty(), "out" => !self.out.is_empty(), "picture" => self.picture.is_some(),
            id => self.topics.iter().any(|t| t.id == id) || self.home.iter().any(|h| h.id == id && !h.stories.is_empty()),
        }
    }
    /// The stories that stand in this part. The big one is of the world.
    fn of(&self, part: &str) -> Vec<&Story> {
        match part {
            "world" => self.one.iter().chain(&self.world).collect(), "brazil" => self.brazil.iter().collect(), "uk" => self.uk.iter().collect(),
            "ai" => self.ai.iter().map(|a| &a.story).collect(), id => self.topics.iter().chain(&self.home).filter(|t| t.id == id).flat_map(|t| &t.stories).collect(),
        }
    }

    /// Reading time: a quiet reader takes 150 words a minute, and a picture a few seconds.
    fn count_minutes(&mut self) {
        let words = |s: &str| s.split_whitespace().count();
        let n: usize = self.stories().map(|s| words(&s.line) + s.is_new.as_deref().map_or(0, words) + if s.picture.is_some() { 8 } else { 0 }).sum::<usize>()
            + self.good.iter().map(|l| words(&l.line)).sum::<usize>() + self.out.iter().map(|o| words(&o.title) + words(&o.line)).sum::<usize>()
            + self.picture.as_ref().map_or(0, |p| words(&p.line) + 15);
        self.minutes = (n as u32).div_ceil(150).clamp(1, 9);
    }
}

// ---- The saved file ----

/// One day's file: the page, and what only this program needs.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
struct Saved {
    edition: Edition,
    /// "Tell me more", by story id. Written in the same run, so a press needs no internet.
    more: BTreeMap<String, Vec<String>>,
    /// What each story is about, with the line it got and its source's headline, so a later edition knows what is new.
    seen: BTreeMap<String, Seen>,
    /// Each source that failed, with its part.
    fails: Vec<(String, String)>,
    starts: u32,
    tried_at: i64,
    /// Claude was asked for this day. Saved before the question, so not even a crash asks twice.
    asked: bool,
}

const KEEP_DAYS: u64 = 14;
/// A run that was cut off goes on by itself this often, then only after a rest.
const STARTS: u32 = 3;
const REST: i64 = 2 * 3600;
/// "Check again" by hand asks only the sources that failed, once an hour at most.
const AGAIN: i64 = 3600;

fn dir() -> PathBuf { PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join("LifeOSDesktop").join("updates") }
fn pictures_dir() -> PathBuf { dir().join("pictures") }
fn day_file(dir: &Path, day: NaiveDate) -> PathBuf { dir.join(format!("{day}.json")) }

/// The day an edition belongs to. Before 05:00 it is still yesterday's.
fn edition_day(now: NaiveDateTime) -> NaiveDate { if now.hour() < 5 { now.date() - Days::new(1) } else { now.date() } }

fn load(dir: &Path, day: NaiveDate) -> Option<Saved> { serde_json::from_str(&fs::read_to_string(day_file(dir, day)).ok()?).ok() }
fn save(dir: &Path, day: NaiveDate, s: &Saved) -> R<()> { write_atomic(&day_file(dir, day), &serde_json::to_string(s).map_err(|e| e.to_string())?) }

/// The editions of the last two weeks, newest first. `to` is the last day that counts.
fn before(dir: &Path, to: NaiveDate) -> impl Iterator<Item = (NaiveDate, Saved)> { (0..KEEP_DAYS).filter_map(move |n| { let d = to - Days::new(n); Some((d, load(dir, d)?)) }) }

/// What this part of the program made itself and is two weeks old goes: the day files and their pictures. Nothing else in the folder is touched.
fn prune(dir: &Path, today: NaiveDate) {
    let old = |name: &str| name.get(..10).and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok()).is_some_and(|d| d + Days::new(KEEP_DAYS) < today);
    for (d, ends) in [(dir.to_path_buf(), &[".json"][..]), (dir.join("pictures"), &[".jpg", ".png", ".webp"])] {
        for f in fs::read_dir(d).into_iter().flatten().flatten() {
            let name = f.file_name().to_string_lossy().into_owned();
            if old(&name) && ends.iter().any(|e| name.ends_with(e)) { let _ = fs::remove_file(f.path()); }
        }
    }
}

/// The parts that are on, by their names in the edition.
fn wanted(settings: &serde_json::Value, home: &[&'static Country]) -> Vec<String> { topics::wanted(&settings["updates_topics"], &home.iter().map(|c| c.part).collect::<Vec<_>>()) }

/// The parts that this day has. A page of an older version did not write them down: it has all there were.
fn made(s: &Saved) -> Vec<String> {
    if !s.edition.made.is_empty() || s.edition.made_at.is_empty() { return s.edition.made.clone(); }
    PARTS.iter().filter(|p| !s.edition.waiting.iter().any(|w| w == *p)).map(|p| p.to_string()).collect()
}

/// The parts to make now, of those that are on (`want`): all of a new day, the rest of a run that was cut off, what was turned on since,
/// or by hand those with a source that failed.
fn due(s: Option<&Saved>, now: i64, by_hand: bool, want: &[String]) -> Vec<String> {
    let Some(s) = s else { return want.to_vec() };
    let made = made(s);
    let waits = |p: &&String| s.edition.waiting.contains(p);
    let rest = by_hand || s.starts < STARTS || now - s.tried_at > REST;
    let some: Vec<String> = want.iter().filter(|p| if waits(p) { rest } else { !made.contains(p) }).cloned().collect();
    if !some.is_empty() || want.iter().any(|p| waits(&p)) || !by_hand || now - s.tried_at < AGAIN { return some; }
    want.iter().filter(|p| s.fails.iter().any(|(part, _)| part == *p)).cloned().collect()
}

// ---- Less of this ----

const LESS_DAYS: i64 = 30;
fn less_file(dir: &Path) -> PathBuf { dir.join("less.json") }

/// The topics hidden now, in small letters, each with the day of the press.
fn hidden(dir: &Path, today: NaiveDate) -> BTreeMap<String, NaiveDate> {
    let all: BTreeMap<String, NaiveDate> = fs::read_to_string(less_file(dir)).ok().and_then(|t| serde_json::from_str::<BTreeMap<String, String>>(&t).ok()).unwrap_or_default()
        .into_iter().filter_map(|(t, d)| Some((t, d.parse().ok()?))).collect();
    all.into_iter().filter(|(_, d)| (0..LESS_DAYS).contains(&(today - *d).num_days())).collect()
}

fn less(dir: &Path, topic: &str, back: bool, today: NaiveDate) -> R<()> {
    let topic = net::plain(topic, 40).to_lowercase();
    if topic.is_empty() { return Err("That topic cannot be hidden".into()); }
    let mut all = hidden(dir, today);
    if back { all.remove(&topic); } else { all.insert(topic, today); }
    let text: BTreeMap<String, String> = all.into_iter().map(|(t, d)| (t, d.to_string())).collect();
    write_atomic(&less_file(dir), &serde_json::to_string(&text).map_err(|e| e.to_string())?)
}

// ---- What the page asks for ----

/// The page as the user sees it: without the topics he hid, and with what is new since the morning.
fn view(mut e: Edition, hidden: &BTreeMap<String, NaiveDate>) -> Edition {
    let off = |s: &Story| hidden.contains_key(&s.topic.to_lowercase());
    for v in [&mut e.world, &mut e.brazil, &mut e.uk].into_iter().chain(e.home.iter_mut().map(|h| &mut h.stories)) { v.retain(|s| !off(s)); }
    e.ai.retain(|a| !off(&a.story));
    if e.one.as_ref().is_some_and(&off) { e.one = if e.world.is_empty() { None } else { Some(e.world.remove(0)) }; }
    e
}

/// The newest edition, today's or an older one with its own date. None when none was made yet.
fn newest(dir: &Path, today: NaiveDate) -> Option<Saved> {
    let (d, mut s) = before(dir, today).find(|(_, s)| !s.edition.made_at.is_empty())?;
    if d < today { s.edition.waiting.clear(); } // a run of another day that was cut off: nothing more of it comes
    Some(s)
}

fn find(dir: &Path, today: NaiveDate, id: &str) -> Option<(NaiveDate, Story, Vec<String>)> {
    before(dir, today).find_map(|(d, s)| { let story = s.edition.stories().find(|x| x.id == id)?.clone(); Some((d, story, s.more.get(id).cloned().unwrap_or_default())) })
}

/// Tells this window when a file here changes, whichever process wrote it. One watcher, made at the first question.
fn listen(app: &tauri::AppHandle) {
    static WATCHER: OnceLock<Option<notify::RecommendedWatcher>> = OnceLock::new();
    let app = app.clone();
    WATCHER.get_or_init(move || {
        use notify::Watcher;
        let d = dir();
        fs::create_dir_all(&d).ok()?;
        let mut w = notify::recommended_watcher(move |e: notify::Result<notify::Event>| {
            for p in e.into_iter().filter(|e| !e.kind.is_access()).flat_map(|e| e.paths) {
                for name in tells(&p.file_name().unwrap_or_default().to_string_lossy()) { let _ = app.emit(name, ()); }
            }
        }).ok()?;
        w.watch(&d, notify::RecursiveMode::NonRecursive).ok()?;
        Some(w)
    });
}

/// The events for a file that changed. The warning and "Claude has a problem" are on the page too, and come with the weather.
fn tells(file: &str) -> &'static [&'static str] {
    match file { "weather.json" => &["updates-weather", "updates-changed"], f if f.len() == 15 && f.ends_with(".json") => &["updates-changed"], _ => &[] }
}

#[tauri::command(async)]
pub fn updates_today(app: tauri::AppHandle) -> Option<Edition> {
    listen(&app);
    let (d, today) = (dir(), edition_day(Local::now().naive_local()));
    let _ = fs::create_dir_all(pictures_dir());
    allow(&app, &pictures_dir());
    fresh::look();
    Some(fresh::lay(view(newest(&d, today)?.edition, &hidden(&d, today))))
}

/// Starts today's edition, or asks again for the parts that did not come. The background process does it; with none, this window does.
/// An error says that there is no internet: Windows can say that there is, by the network of a virtual machine.
#[tauri::command(async)]
pub fn updates_make(app: tauri::AppHandle) -> R<()> {
    listen(&app);
    if fake().is_none() && let Some(h) = crate::foryou::event(ASK, false) {
        use windows_sys::Win32::{Foundation::CloseHandle, System::Threading::SetEvent};
        unsafe { SetEvent(h); CloseHandle(h); }
    } else {
        std::thread::spawn(|| once(true));
    }
    if fake().is_some() || crate::code::online() { Ok(()) } else { Err("You are offline.".into()) }
}

/// Up to four more lines on a story. They were made with the edition.
#[tauri::command(async)]
pub fn updates_more(id: String) -> Vec<String> { find(&dir(), edition_day(Local::now().naive_local()), &id).map(|f| f.2).unwrap_or_default() }

/// Hides a topic for 30 days, or shows it again with `back`.
#[tauri::command(async)]
pub fn updates_less(topic: String, back: Option<bool>) -> R<()> { less(&dir(), &topic, back.unwrap_or(false), edition_day(Local::now().naive_local())) }

/// Puts a story into Notes and gives the note's name. A second press finds the first note.
#[tauri::command(async)]
pub fn updates_keep(id: String) -> R<String> {
    let (day, story, more) = find(&dir(), edition_day(Local::now().naive_local()), &id).ok_or("That story is gone. Reload.")?;
    let _saving = crate::notes::saving();
    keep(&root(), day, &story, &more)
}

fn keep(root: &Path, day: NaiveDate, s: &Story, more: &[String]) -> R<String> {
    let from = format!("From {}, {}: {}", s.source, day.format("%-d %B %Y"), s.url);
    if let Some(n) = crate::mind::notes_in(root)?.into_iter().find(|n| n.body.contains(&from)) { return Ok(n.file); }
    let lines: String = more.iter().map(|l| format!("- {l}\n")).collect();
    let body = format!("{}\n\n{}{from}", s.line, if lines.is_empty() { String::new() } else { lines + "\n" });
    crate::mind::save_note_in(root, "", &net::cut(s.line.trim_end_matches('.'), 70), &crate::notes::esc(&body), false)
}

// ---- One run ----

/// Makes the parts that are due. True when something was made.
fn run(by_hand: bool) -> R<bool> {
    let now = Local::now();
    let (d, day) = (dir(), edition_day(now.naive_local()));
    let mut old = load(&d, day);
    let by_hand = old.as_mut().is_some_and(|s| key_came(s, crate::claude::key::there())) || by_hand;
    let settings = crate::settings::read();
    let home = countries::chosen(&settings["news_countries"]);
    let want = wanted(&settings, &home);
    let parts = due(old.as_ref(), now.timestamp(), by_hand, &want);
    if parts.is_empty() { return Ok(false); }
    if fake().is_none() && !crate::code::online() { return Err("You are offline. Life OS looks again when you have internet.".into()); } // nothing was tried
    let mut s = old.unwrap_or_default();
    begin(&mut s, &parts, now);
    save(&d, day, &s)?;
    let desk = Desk { dir: d.clone(), day, now, home, saved: Mutex::new(s) };
    std::thread::scope(|t| { t.spawn(fresh::renew); desk.make(&parts); });
    let mut s = desk.saved.into_inner().unwrap_or_else(|e| e.into_inner());
    // no source answered at all, as on a train with a sign-in page: this was no edition, and the next look tries again
    if s.edition.empty() { s.edition.made_at.clear(); s.edition.made.clear(); s.edition.waiting = want; }
    save(&d, day, &s)?;
    prune(&d, day);
    Ok(true)
}

fn begin(s: &mut Saved, parts: &[String], now: DateTime<Local>) {
    s.edition.made = made(s).into_iter().filter(|p| !parts.contains(p)).collect();
    s.edition.date = edition_day(now.naive_local()).to_string();
    if s.edition.made_at.is_empty() { s.edition.made_at = now.format("%Y-%m-%dT%H:%M:%S%:z").to_string(); }
    s.edition.waiting = parts.to_vec();
    s.fails.retain(|(part, _)| !parts.contains(part));
    s.starts += 1;
    s.tried_at = now.timestamp();
}

/// The page was made without a key, and now there is one: Claude may choose at once.
fn key_came(s: &mut Saved, there: bool) -> bool {
    let came = there && s.edition.claude.as_deref() == Some(crate::claude::NO_KEY);
    if came { s.tried_at = 0; }
    came
}

/// What did not come: the parts that have nothing because of it, then each source once. Claude has a line of its own.
fn failed(s: &Saved) -> Vec<String> {
    let mut out: Vec<String> = PARTS.iter().copied().chain(topics::TOPICS.iter().map(|t| t.id)).chain(countries::ALL.iter().map(|c| c.part).filter(|c| !PARTS.contains(c))).filter(|p| !s.edition.has(p) && s.fails.iter().any(|(part, _)| part == p)).map(String::from).collect();
    for (_, f) in &s.fails { if !out.contains(f) && f != "Claude" { out.push(f.clone()); } }
    out
}

/// Where an edition is put together. Each part is saved when it is ready, and the page hears of it.
struct Desk { dir: PathBuf, day: NaiveDate, now: DateTime<Local>, /** the countries whose news the page shows */ home: Vec<&'static Country>, saved: Mutex<Saved> }

impl Desk {
    /// A part is ready: `put` lays it on the page. `fails` are the sources that did not answer.
    fn ready(&self, part: &str, fails: Vec<String>, put: impl FnOnce(&mut Saved)) {
        let mut s = self.saved.lock().unwrap_or_else(|e| e.into_inner());
        put(&mut s);
        s.edition.waiting.retain(|p| p != part);
        if !s.edition.made.iter().any(|p| p == part) { s.edition.made.push(part.into()); }
        s.fails.extend(fails.into_iter().map(|f| (part.to_string(), f)));
        s.edition.failed = failed(&s);
        s.edition.count_minutes();
        let _ = save(&self.dir, self.day, &s);
    }

    /// The time for what is said of "today": a page made after midnight is still the page of the day before.
    fn at(&self) -> DateTime<Local> {
        if self.now.date_naive() <= self.day { return self.now; }
        self.day.and_hms_opt(23, 59, 0).and_then(|t| t.and_local_timezone(Local).latest()).unwrap_or(self.now)
    }

    fn make(&self, parts: &[String]) {
        let due = |p: &str| parts.iter().any(|x| x == p);
        let follow: Vec<&'static topics::Topic> = parts.iter().filter_map(|p| topics::topic(p)).collect();
        let found = std::thread::scope(|t| {
            for c in parts.iter().filter_map(|p| countries::part(p)).filter(|c| c.room.is_some()) { t.spawn(move || self.home(c)); }
            if due("good") { t.spawn(|| self.good()); }
            if due("out") { t.spawn(|| self.out()); }
            (!follow.is_empty() || ["one", "world", "brazil", "ai", "picture"].iter().any(|p| due(p))).then(|| self.news(&due, &follow))
        });
        // the topics come last: then all other parts stand, and nothing of them is said again
        if let Some((found, said)) = found { self.follow(&follow, found, &said); }
    }

    /// The newsroom of one country: links in its own order, never a word of it to Claude.
    fn home(&self, c: &'static Country) {
        let mut told = topics::told(&self.earlier());
        told.extend(self.beside(c.part));
        match world::home(c, &|line| topics::repeats("", line, None, &told)) {
            Ok(l) => self.ready(c.part, vec![], |s| {
                for (x, _) in &l { s.seen.insert(format!("bbc {}", x.id), Seen { line: x.line.clone(), title: String::new() }); }
                let stories: Vec<Story> = l.iter().map(|x| x.0.clone()).collect();
                if c.part == "uk" { s.edition.uk = stories; } else { s.edition.home.retain(|h| h.id != c.part); s.edition.home.push(Followed { id: c.part.into(), stories }); }
                s.more.extend(l.into_iter().map(|(x, more)| (x.id, more)));
            }),
            Err(e) => self.ready(c.part, vec![miss(c.room.as_ref().map_or("", |r| r.name).trim_end_matches(" News"), &e)], |_| {}),
        }
    }

    /// The small lines. What was said on another day is not said again.
    fn good(&self) {
        let (cities, here) = fresh::mine();
        let lat = cities.first().filter(|_| here).map_or(51.5, |c| c.lat);
        #[cfg(test)] let mine = small::Mine { lat, ..small::Mine::made_up() };
        #[cfg(not(test))] let mine = small::mine(places::country(&cities, &places::windows_zone()), lat);
        let (mut lines, fails) = small::all(&mine, self.at());
        let before = self.earlier();
        lines.retain(|(_, once)| once.as_ref().is_none_or(|k| !before.contains_key(k)));
        let mut had = std::collections::BTreeSet::new();
        lines.retain(|(l, _)| had.insert(l.id.clone())); // the plain rate goes when its big change stands before it
        // the exchange rate is always there, so it takes the last place
        let rate = lines.iter().position(|(l, _)| l.kind == "money").map(|i| lines.remove(i));
        lines.truncate(GOOD - usize::from(rate.is_some()));
        lines.extend(rate);
        self.ready("good", fails, |s| if !lines.is_empty() {
            for (l, once) in &lines { if let Some(k) = once { s.seen.insert(k.clone(), Seen { line: l.line.clone(), title: String::new() }); } }
            s.edition.good = lines.into_iter().map(|l| l.0).collect();
        });
    }

    /// The big games: out today, much cheaper or free.
    fn out(&self) {
        #[cfg(test)] let titles = lists::Titles { games: vec!["Planned Sample".into()], have: vec![] };
        #[cfg(not(test))] let titles = lists::Titles::read();
        let before = self.earlier();
        let country = places::country(&fresh::mine().0, &places::windows_zone());
        let (mut items, fails) = lists::all(&titles, &self.dir, &country, self.at(), &|k| before.contains_key(k));
        lists::covers(&mut items, &self.dir, self.day);
        self.ready("out", fails, |s| if !items.is_empty() {
            for (o, k) in &items { s.seen.insert(k.clone(), Seen { line: o.title.clone(), title: String::new() }); }
            s.edition.out = items.into_iter().map(|i| i.0).collect();
        });
    }

    /// What the other parts of this day say, in their lines and in their sources' headlines.
    fn beside(&self, part: &str) -> Vec<topics::Told> {
        let s = self.lock();
        let own: Vec<&str> = s.edition.of(part).iter().map(|x| x.line.as_str()).collect();
        s.seen.iter().filter(|(_, x)| !own.contains(&x.line.as_str())).flat_map(|(k, x)| topics::telling(k, &x.line, &x.title)).collect()
    }

    /// Lays the topics, one after the other in his order: what is big, two of each, and nothing that any part said now or in the last two weeks.
    /// `said` has Claude's choice for the topics it was asked about.
    fn follow(&self, due: &[&'static topics::Topic], mut found: topics::Found, said: &BTreeMap<&'static str, Vec<Chosen>>) {
        let before = topics::told(&self.earlier());
        for t in due {
            let fails: Vec<String> = found.fails.iter().filter(|(id, _)| *id == t.id).map(|f| f.1.clone()).collect::<BTreeSet<_>>().into_iter().collect();
            if !found.heard.contains(t.id) { self.ready(t.id, fails, |_| {}); continue; }
            // after "Check again" what stands there since the morning stays, and only the rest of its room is free
            let old: Vec<Story> = self.lock().edition.of(t.id).into_iter().cloned().collect();
            let mut told: Vec<topics::Told> = before.iter().cloned().chain(self.beside(t.id)).chain(old.iter().flat_map(|s| topics::telling(&s.id, &s.line, ""))).collect();
            let mut list: Vec<Chosen> = vec![];
            for b in found.of.remove(t.id).unwrap_or_default() {
                if old.len() + list.len() >= TOPIC { break; }
                let c = match said.get(t.id).filter(|_| b.open) { Some(l) => match l.iter().find(|c| c.raw.id == b.raw.id) { Some(c) => c.clone(), None => continue }, None => editor::as_it_is(&b.raw) };
                if topics::repeats(&b.raw.key, &b.raw.title, Some(b.kind), &told) || topics::repeats("", &c.line, Some(b.kind), &told) { continue; }
                told.extend(topics::telling(&b.raw.key, &c.line, &b.raw.title));
                list.push(c);
            }
            let new = self.stories(&list);
            self.ready(t.id, fails, |s| {
                note(s, &list);
                s.edition.topics.retain(|x| x.id != t.id);
                s.edition.topics.push(Followed { id: t.id.into(), stories: old.into_iter().chain(new).collect() });
            });
        }
    }

    /// All that Claude may read: the sources first, all at once, then the one question, then the pictures. The topics are only found here
    /// and laid at the end: gives back what is big in them, and Claude's words for it.
    fn news(&self, due: &(dyn Fn(&str) -> bool + Sync), follow: &[&'static topics::Topic]) -> (topics::Found, BTreeMap<&'static str, Vec<Chosen>>) {
        let hidden = hidden(&self.dir, self.day);
        let shown = |r: &Raw| !hidden.contains_key(&r.topic.to_lowercase());
        let wiki_due = due("one") || due("world") || due("picture") || !follow.is_empty();
        let (wiki, brazil, ai, got) = std::thread::scope(|t| {
            let got = t.spawn(|| topics::fetch(follow, self.now));
            let ai = t.spawn(|| if due("ai") { ai::all(self.now) } else { Ai::default() });
            let brazil = t.spawn(|| if due("brazil") { world::brazil() } else { Ok(vec![]) });
            (wiki_due.then(|| world::wikipedia(self.now, &self.home)), brazil.join().unwrap_or(Err("stopped".into())), ai.join().unwrap_or_default(), got.join().unwrap_or_default())
        });
        let mut sides = None;
        let (mut shot, mut raws) = (None, [vec![], vec![], ai.stories]);
        let mut fails = [vec![], vec![], ai.fails];
        match wiki { Some(Ok(w)) => { if w.half { fails[0].push(miss("Wikipedia", "no front page")); } shot = w.picture; raws[0] = w.stories; sides = Some(w.sides); } Some(Err(e)) => fails[0].push(miss("Wikipedia", &e)), None => {} }
        match brazil { Ok(b) => raws[1] = b, Err(e) => fails[1].push(miss("Agência Brasil", &e)) }
        for r in &mut raws { r.retain(shown); }
        let before = self.earlier();
        let told = topics::told(&before);
        let mut found = topics::sort(follow, got, sides.as_deref(), self.now);
        for t in follow { found.fails.extend(fails[0].iter().map(|f| (t.id, f.clone()))); }
        // some more than have room: what another part of the page says goes at the end
        for l in found.of.values_mut() { *l = topics::pick(std::mem::take(l), &told, TOPIC * 3); }
        let open: Vec<(&'static str, Vec<Raw>)> = found.of.iter().map(|(id, l)| (*id, l.iter().filter(|b| b.open).map(|b| b.raw.clone()).collect::<Vec<_>>())).filter(|o| !o.1.is_empty()).collect();
        if due("picture") {
            let f = fails[0].clone();
            let p = shot.and_then(|s| Some(Picture { file: net::picture(&self.dir.join("pictures"), &format!("{}-{}", self.day, net::id("p", &s.url)), &s.picture)?, line: s.line, credit: s.credit, url: s.url }));
            self.ready("picture", f, |s| if p.is_some() { s.edition.picture = p; });
        }
        let [world, brazil, models] = raws;
        let topics = editor::world_topics();
        let mut sections = vec![];
        if due("one") || due("world") { sections.push(Section { name: "world", raws: &world, most: WORLD, topics }); }
        if due("brazil") { sections.push(Section { name: "brazil", raws: &brazil, most: 2, topics }); }
        if due("ai") { sections.push(Section { name: "ai", raws: &models, most: 5, topics: &ai::TOPICS }); }
        for (id, raws) in &open { sections.push(Section { name: id, raws, most: TOPIC, topics: &[] }); }
        let mut chosen = self.ask(&sections, &before);
        for s in sections.iter().filter(|s| topics::topic(s.name).is_none()) {
            let mut list = chosen.remove(s.name).unwrap_or_default();
            // a story comes again only with something new, and what another part says is not said here
            let beside = self.beside(s.name);
            list.retain(|c| c.is_new.is_some() || ![&beside, &told].iter().any(|t| topics::repeats("", &c.raw.title, None, t) || topics::repeats("", &c.line, None, t)));
            for c in &mut list { if let Some(e) = ai.extra.get(&c.raw.id) { c.more.truncate(4 - e.more.len().min(4)); c.more.extend(e.more.iter().cloned()); } }
            let mut fails = std::mem::take(&mut fails[match s.name { "world" => 0, "brazil" => 1, _ => 2 }]);
            if self.lock().edition.claude.is_some() && !s.raws.is_empty() { fails.push("Claude".into()); }
            self.lay(s.name, list, fails, &ai.extra);
        }
        (found, chosen)
    }

    /// Claude's choice where it held up, the sources' own headlines for the rest. Claude is asked once a day; when it could not even
    /// start, "Check again" may ask it again.
    fn ask(&self, sections: &[Section], before: &Before) -> BTreeMap<&'static str, Vec<Chosen>> {
        let mut out = BTreeMap::new();
        let any = sections.iter().any(|s| !s.raws.is_empty()); // a morning with no internet does not use up the day's question
        let asked = { let mut s = self.lock(); let asked = s.asked; s.asked = asked || any; s.edition.claude = None; let _ = save(&self.dir, self.day, &s); asked };
        if !asked && any {
            match editor::ask(sections, before, &self.home) {
                Ok(o) => out = o,
                Err(e) => { let e = e.to_string(); miss("Claude", &e); let mut s = self.lock(); s.asked = false; s.edition.claude = Some(e); }
            }
        }
        // what Claude chose this morning stays: "Check again" for one silent source must not put bare headlines in its place
        let stays = |name: &str| asked && self.lock().edition.has(name);
        for s in sections.iter().filter(|s| topics::topic(s.name).is_none()) { if out.get(s.name).is_none_or(Vec::is_empty) && !stays(s.name) { out.insert(s.name, editor::plain_pick(s, before)); } }
        out
    }
    fn lock(&self) -> std::sync::MutexGuard<'_, Saved> { self.saved.lock().unwrap_or_else(|e| e.into_inner()) }

    /// The chosen ones as the page shows them, with their pictures, but none for a story about deaths.
    fn stories(&self, list: &[Chosen]) -> Vec<Story> {
        list.iter().map(|c| Story {
            id: c.raw.id.clone(), line: c.line.clone(), topic: c.topic.clone(), url: c.raw.url.clone(), source: c.raw.source.clone(), is_new: c.is_new.clone(),
            picture: c.raw.picture.as_ref().filter(|_| !c.deaths).and_then(|p| net::picture(&self.dir.join("pictures"), &format!("{}-{}", self.day, c.raw.id), p)),
        }).collect()
    }

    /// Puts a list on the page: its pictures first.
    fn lay(&self, part: &str, list: Vec<Chosen>, fails: Vec<String>, extra: &BTreeMap<String, Extra>) {
        let stories = self.stories(&list);
        let put = |s: &mut Saved, stories: Vec<Story>| {
            note(s, &list);
            match part {
                "world" => { let mut all = stories.into_iter(); s.edition.one = all.next(); s.edition.world = all.take(WORLD - 1).collect(); }
                "brazil" => s.edition.brazil = stories,
                _ => s.edition.ai = ai::finish(stories, &list, extra),
            }
        };
        // nothing came: what is there from this morning stays
        self.ready(part, fails.clone(), |s| if !stories.is_empty() { put(s, stories) });
        if part == "world" { self.ready("one", fails, |_| {}); }
    }

    /// What the pages of the last two weeks said, by what it was about: the newest line of each, with its day.
    fn earlier(&self) -> Before {
        let mut out = Before::new();
        for (d, s) in before(&self.dir, self.day - Days::new(1)) {
            let when = match (self.day - d).num_days() { 1 => "yesterday".to_string(), 2..=6 => d.format("%A").to_string(), _ => d.format("%-d %B").to_string() };
            for (k, v) in s.seen { out.entry(k).or_insert_with(|| (when.clone(), v)); }
        }
        out
    }
}

/// Keeps the four more lines of each story, and what it was about.
fn note(s: &mut Saved, list: &[Chosen]) {
    for c in list { s.more.insert(c.raw.id.clone(), c.more.clone()); s.seen.insert(c.raw.key.clone(), Seen { line: c.line.clone(), title: c.raw.title.clone() }); }
}

/// A source that did not answer: why goes to the log, its name to the page.
fn miss(name: &str, why: &str) -> String { crate::dictation::log(&format!("updates, {name}: {why}")); name.into() }

static RUNNING: AtomicBool = AtomicBool::new(false);
/// One run at a time in this process; the page asks the background process when that one is there.
fn once(by_hand: bool) {
    if RUNNING.swap(true, Relaxed) { return; }
    if let Err(e) = run(by_hand) { crate::dictation::log(&format!("updates: {e}")); }
    RUNNING.store(false, Relaxed);
}

const ASK: &str = "Local\\LifeOSDesktop.Updates\0"; // set by the page's button

/// The background process: looks a minute after the start and then every 10 minutes if today's edition is due, and at once when
/// the page asks. It waits while the user dictates, plays or watches a film.
pub fn start() {
    use windows_sys::Win32::{Foundation::WAIT_OBJECT_0, System::Threading::WaitForSingleObject};
    let _ = std::thread::Builder::new().name("updates".into()).spawn(|| {
        let Some(h) = crate::foryou::event(ASK, true) else { return };
        let mut wait = 60_000;
        loop {
            let asked = unsafe { WaitForSingleObject(h, wait) } == WAIT_OBJECT_0;
            wait = 600_000;
            if asked || (fake().is_none() && crate::settings::page_on("/updates") && crate::foryou::quiet()) { once(asked); }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("life-os-updates-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }
    fn d(s: &str) -> NaiveDate { s.parse().unwrap() }
    fn at(s: &str) -> NaiveDateTime { NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M").unwrap() }
    fn story(id: &str, topic: &str) -> Story { Story { id: id.into(), line: format!("Line of {id}."), topic: topic.into(), url: format!("https://a.example/{id}"), source: "Wikipedia".into(), ..Story::default() } }

    #[test]
    fn a_day_starts_at_five() {
        assert_eq!(edition_day(at("2026-12-22 04:59")), d("2026-12-21"));
        assert_eq!(edition_day(at("2026-12-22 05:00")), d("2026-12-22"));
        assert_eq!(edition_day(at("2027-01-01 00:10")), d("2026-12-31"));
    }

    #[test]
    fn an_edition_is_made_once_and_only_what_is_missing_is_asked_again() {
        let want = PARTS.map(String::from);
        let due = |s: Option<&Saved>, now: i64, by_hand: bool| super::due(s, now, by_hand, &want);
        assert_eq!(due(None, 0, false), PARTS);
        let mut s = Saved { starts: 1, tried_at: 1000, edition: Edition { made_at: "x".into(), ..Edition::default() }, ..Saved::default() };
        assert!(due(Some(&s), 90_000, false).is_empty(), "a whole edition does not change");
        assert!(due(Some(&s), 90_000, true).is_empty(), "also by hand, when every source came");
        s.fails = vec![("uk".into(), "BBC".into()), ("good".into(), "GitHub".into())];
        assert!(due(Some(&s), 90_000, false).is_empty());
        assert_eq!(due(Some(&s), 90_000, true), ["uk", "good"]);
        assert!(due(Some(&s), 1000 + 60, true).is_empty(), "once an hour at most");
        // cut off in the middle: the rest is made at the next look, but not in circles
        s.edition.waiting = vec!["ai".into()];
        assert_eq!(due(Some(&s), 1000, false), ["ai"]);
        s.starts = STARTS;
        assert!(due(Some(&s), 1000 + 600, false).is_empty());
        assert_eq!(due(Some(&s), 1000 + REST + 1, false), ["ai"]);
    }

    #[test]
    fn a_topic_turned_on_later_is_made_at_once_and_one_that_is_off_never() {
        let want = |l: &[&str]| l.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        // a page of a version without topics has all parts of its time
        let mut s = Saved { starts: 1, tried_at: 1000, edition: Edition { made_at: "x".into(), ..Edition::default() }, ..Saved::default() };
        assert_eq!(super::due(Some(&s), 1001, false, &want(&["world", "anime", "ai"])), ["anime"]);
        begin(&mut s, &want(&["anime"]), Local::now());
        assert_eq!((s.edition.made.len(), &s.edition.waiting[..]), (PARTS.len(), &["anime".to_string()][..]));
        // off again before it was made: nothing is left to do
        assert!(super::due(Some(&s), 1001, false, &want(&["world", "ai"])).is_empty());
        s.edition.waiting.clear();
        s.edition.made.push("anime".into());
        assert!(super::due(Some(&s), 1001, true, &want(&["anime", "world"])).is_empty(), "a quiet topic was made too");
        s.fails = vec![("anime".into(), "AniList".into())];
        assert!(super::due(Some(&s), 90_000, true, &want(&["world"])).is_empty(), "a topic that is off is not asked again");
        assert!(super::due(None, 0, true, &[]).is_empty());
    }

    #[test]
    fn a_source_that_failed_is_named_and_so_is_an_empty_part() {
        let mut s = Saved { edition: Edition { uk: vec![story("u", "UK")], ..Edition::default() }, ..Saved::default() };
        s.fails = [("uk", "BBC"), ("ai", "Mistral"), ("ai", "Hugging Face"), ("good", "GitHub"), ("ai", "GitHub")].map(|(p, f)| (p.to_string(), f.to_string())).to_vec();
        assert_eq!(failed(&s), ["ai", "good", "BBC", "Mistral", "Hugging Face", "GitHub"]);
        // Claude says why in a line of its own, and may choose as soon as there is a key
        s.fails.push(("uk".into(), "Claude".into()));
        (s.edition.claude, s.tried_at) = (Some(crate::claude::NO_KEY.into()), 1000);
        assert!(!failed(&s).contains(&"Claude".to_string()));
        assert!(!key_came(&mut s, false) && key_came(&mut s, true));
        assert_eq!(super::due(Some(&s), 1001 + AGAIN, true, &["uk".to_string()]), ["uk"]);
        s.edition.claude = Some(crate::claude::SPENT.into());
        assert!(!key_came(&mut s, true), "only a key that was missing");
    }

    #[test]
    fn the_page_gets_the_names_of_the_contract() {
        let e = Edition { date: "2026-12-22".into(), made_at: "2026-12-22T07:02:00-03:00".into(), one: Some(Story { is_new: Some("New since Monday: x.".into()), ..story("w", "War") }),
            ai: vec![AiStory { story: story("a", "New models"), kind: "model".into(), size_gb: Some(12.4), card_gb: Some(16.0), fits: Some(true), cloud: None }], ..Edition::default() };
        let v = serde_json::to_value(&e).unwrap();
        assert!(v["madeAt"].is_string() && v["one"]["isNew"].is_string() && v["one"].get("picture").is_none() && v.get("warning").is_none() && v.get("night").is_none());
        assert_eq!((v["ai"][0]["sizeGb"].as_f64(), v["ai"][0]["fits"].as_bool(), v["ai"][0]["line"].as_str(), v["ai"][0].get("cloud")), (Some(12.4), Some(true), Some("Line of a."), None));
        for list in ["world", "brazil", "uk", "good", "out", "waiting", "failed"] { assert!(v[list].is_array(), "{list}"); }
        assert_eq!(serde_json::from_value::<Edition>(v).unwrap(), e);
    }

    #[test]
    fn a_file_that_is_broken_or_from_another_version_never_stops_the_page() {
        let t = tmp("files");
        for bad in ["", "{", "[]", "null", "{\"edition\":5}"] { fs::write(day_file(&t, d("2026-12-22")), bad).unwrap(); assert!(newest(&t, d("2026-12-22")).is_none(), "{bad}"); }
        fs::write(day_file(&t, d("2026-12-22")), r#"{"edition":{"date":"2026-12-22","madeAt":"x","new field":1,"world":[{"id":"w"}]},"other":true}"#).unwrap();
        assert_eq!(newest(&t, d("2026-12-22")).unwrap().edition.world[0].id, "w");
        // the last page stays until there is a new one, for two weeks
        assert_eq!(newest(&t, d("2026-12-24")).unwrap().edition.date, "2026-12-22");
        assert!(newest(&t, d("2027-01-20")).is_none());
        // a run that was cut off is over on the next day, so no part of it waits for ever
        save(&t, d("2026-12-22"), &Saved { edition: Edition { made_at: "x".into(), waiting: vec!["ai".into()], ..Edition::default() }, ..Saved::default() }).unwrap();
        assert_eq!(newest(&t, d("2026-12-22")).unwrap().edition.waiting, ["ai"]);
        assert!(newest(&t, d("2026-12-23")).unwrap().edition.waiting.is_empty());
        fs::write(day_file(&t, d("2026-12-22")), r#"{"edition":{"date":"2026-12-22","madeAt":"x"}}"#).unwrap();
        // a day that only began has nothing to show
        save(&t, d("2026-12-23"), &Saved { edition: Edition { waiting: vec!["uk".into()], ..Edition::default() }, ..Saved::default() }).unwrap();
        assert_eq!(newest(&t, d("2026-12-23")).unwrap().edition.date, "2026-12-22");
        let _ = fs::remove_dir_all(&t);
    }

    #[test]
    fn less_of_this_lasts_30_days_and_can_be_taken_back() {
        let t = tmp("less");
        let page = || Edition { one: Some(story("1", "War")), world: vec![story("2", "Science"), story("3", "war")], uk: vec![story("4", "UK")], ..Edition::default() };
        less(&t, " War ", false, d("2026-12-22")).unwrap();
        let v = view(page(), &hidden(&t, d("2027-01-20")));
        assert_eq!((v.one.unwrap().id, v.world.len(), v.uk.len()), ("2".into(), 0, 1));
        assert!(hidden(&t, d("2027-01-21")).is_empty(), "30 days are over");
        assert!(less(&t, "<b></b>", false, d("2026-12-22")).is_err());
        less(&t, "war", true, d("2026-12-23")).unwrap();
        assert!(hidden(&t, d("2026-12-23")).is_empty());
        fs::write(less_file(&t), "{\"war\":\"soon\",").unwrap();
        assert!(hidden(&t, d("2026-12-23")).is_empty(), "a broken list hides nothing");
        let _ = fs::remove_dir_all(&t);
    }

    fn morning(day: &str) -> DateTime<Local> { d(day).and_hms_opt(8, 0, 0).unwrap().and_local_timezone(Local).unwrap() }

    /// A whole edition from the saved samples, as the background makes it from the real answers.
    pub(super) fn made(t: &Path, day: &str, parts: &[&str]) -> Saved {
        let desk = Desk { dir: t.to_path_buf(), day: d(day), now: morning(day), home: countries::chosen(&serde_json::Value::Null), saved: Mutex::new(load(t, d(day)).unwrap_or_default()) };
        let parts: Vec<String> = parts.iter().map(|p| p.to_string()).collect();
        begin(&mut desk.lock(), &parts, Local::now());
        desk.make(&parts);
        drop(desk);
        load(t, d(day)).unwrap()
    }

    #[test]
    fn a_whole_edition_is_made_from_the_sources() {
        let t = tmp("whole");
        let s = made(&t, "2026-12-22", &PARTS);
        let e = &s.edition;
        assert!(e.waiting.is_empty() && e.failed.is_empty(), "{:?} {:?}", e.waiting, e.failed);
        let one = e.one.as_ref().unwrap();
        assert_eq!((one.line.as_str(), one.topic.as_str(), one.picture.as_deref()), ("A landslide destroys two villages in Sampleland and kills at least 23 people.", "Disasters", None), "no picture on a story about deaths");
        assert!(e.world.len() == WORLD - 1 && e.world.iter().all(|w| w.id != one.id));
        assert!(e.world.iter().any(|w| w.picture.as_deref().is_some_and(|p| p.contains("/pictures/2026-12-22-w-"))));
        assert_eq!((e.brazil.len(), e.uk.len()), (2, 2));
        assert_eq!(s.more[&one.id].len(), 4);
        // the app's own numbers stand beside Claude's words
        let m = &e.ai[0];
        assert_eq!((m.kind.as_str(), m.size_gb, m.fits, m.story.source.as_str()), ("model", Some(12.4), Some(true), "Hugging Face"), "{:#?}", e.ai);
        assert!(s.more[&m.story.id].last().unwrap().contains("should fit") && e.ai.len() <= 5);
        assert_eq!(e.ai.iter().map(|a| a.kind.as_str()).collect::<Vec<_>>(), ["model", "news", "make"]);
        assert!(e.picture.as_ref().unwrap().file.contains("/pictures/2026-12-22-p-") && e.minutes >= 1);
        assert!(s.asked && e.claude.is_none());
        assert_eq!(e.good.iter().map(|l| l.kind.as_str()).collect::<Vec<_>>(), ["leak", "driver", "space", "money"], "the rate is always there");
        assert_eq!(e.out.iter().map(|o| (o.kind.as_str(), o.title.as_str(), o.cover.is_some())).collect::<Vec<_>>(), [("out", "Big Sample Two", false), ("cheaper", "Sample Legends", false), ("free", "Sample Quest", true)]);
        // each picture can go to a paired phone, and only public text would have gone to Claude: no BBC, no city, none of his lists
        for p in e.world.iter().chain(&e.brazil).filter_map(|w| w.picture.as_deref()).chain(e.out.iter().filter_map(|o| o.cover.as_deref())).chain([e.picture.as_ref().unwrap().file.as_str()]) { assert!(crate::link::routes::public_file(p).is_some(), "{p}"); }
        let sent = editor::SENT.lock().unwrap().join("\n");
        assert!(sent.contains("Sampleland") && sent.contains("huggingface.co"));
        let bbc = e.uk.iter().flat_map(|u| [u.line.clone(), u.url.clone()].into_iter().chain(s.more[&u.id].clone()));
        for private in bbc.chain(["bbc.co", "BBC", "Planned Sample"].map(String::from)).chain(small::Mine::made_up().services) { assert!(!sent.contains(&private), "{private}"); }
        // Mistral did not answer in the morning and does now: Claude's choice is not thrown away for bare headlines
        let mut cut = s.clone();
        cut.fails = vec![("ai".into(), "Mistral".into())];
        save(&t, d("2026-12-22"), &cut).unwrap();
        let again = made(&t, "2026-12-22", &["ai"]);
        assert_eq!((&again.edition.ai, &again.more), (&e.ai, &s.more));
        assert!(again.edition.waiting.is_empty() && again.edition.failed.is_empty());
        // the next day has the same samples: Claude's choice stands, and a long story says what is new
        let n = made(&t, "2026-12-23", &["one", "world", "good"]);
        assert_eq!(n.edition.good.iter().map(|l| l.kind.as_str()).collect::<Vec<_>>(), ["tool", "money"], "what had no room comes now, the rest is said once, but for the rate");
        assert!(n.edition.one.unwrap().is_new.unwrap().starts_with("New since yesterday: "));
        assert!(n.edition.uk.is_empty(), "only the parts that were due");
        let _ = fs::remove_dir_all(&t);
    }

    #[test]
    fn another_country_has_its_own_part_and_no_word_of_it_goes_to_claude() {
        let t = tmp("country");
        let s = made(&t, "2026-12-22", &["one", "world", "ie", "fr"]);
        assert_eq!(s.edition.of("ie").iter().map(|x| x.line.as_str()).collect::<Vec<_>>(), ["New sample hospital opens its doors"]);
        assert!(s.edition.made.contains(&"ie".to_string()) && s.edition.uk.is_empty() && s.edition.has("ie") && !s.edition.has("fr"));
        assert!(["fr", "franceinfo"].iter().all(|f| s.edition.failed.iter().any(|x| x == f)), "{:?}", s.edition.failed);
        assert!(!editor::SENT.lock().unwrap().join("\n").contains("sample hospital"));
        assert!(view(s.edition, &[("ireland".to_string(), d("2026-12-22"))].into()).home.iter().all(|h| h.stories.is_empty()), "less of this");
        // a country that was chosen later is made for the same day
        assert_eq!(super::due(Some(&Saved { edition: Edition { made_at: "x".into(), ..Edition::default() }, ..Saved::default() }), 9, false, &["uk".to_string(), "us".to_string()]), ["us"]);
        let _ = fs::remove_dir_all(&t);
    }

    #[test]
    fn the_topics_say_what_is_big_and_nothing_twice() {
        let t = tmp("topics");
        // the big games part has the same game: the topic Games does not say it again
        let s = made(&t, "2026-12-22", &["out", "games", "anime", "football", "books"]);
        let e = &s.edition;
        let of = |s: &Saved, id: &str| s.edition.of(id).iter().map(|x| x.line.clone()).collect::<Vec<_>>();
        assert_eq!(e.topics.iter().map(|t| t.id.as_str()).collect::<Vec<_>>(), ["games", "anime", "football", "books"], "{:?}", e.failed);
        assert!(e.out.iter().any(|o| o.title == "Big Sample Two"));
        assert_eq!(of(&s, "games"), ["Moss Kingdom 2 launches March 5, 2027."]);
        assert_eq!(of(&s, "anime"), ["Copper Moon Season 2 starts today.", "Mizu no Machi came out yesterday."], "two at most");
        assert_eq!(of(&s, "football"), ["Sampleton beat Exampton to win Sample League Cup."]);
        assert!(of(&s, "books").is_empty() && e.waiting.is_empty() && e.failed.iter().any(|f| f == "Literary Hub") && !e.failed.iter().any(|f| f == "books"), "a quiet topic is there with nothing in it: {:?}", e.failed);
        let anime = e.of("anime")[0];
        assert!(anime.picture.is_some() && anime.topic.is_empty() && s.more[&anime.id].iter().any(|l| l == "About 62,000 people on AniList follow it."), "{:?}", s.more[&anime.id]);
        assert_eq!(find(&t, d("2026-12-22"), &anime.id).unwrap().1.line, anime.line, "it can be opened and kept like every story");
        // a newsroom's words never go to Claude
        let sent = editor::SENT.lock().unwrap().join("\n");
        for private in ["Moss Kingdom", "Exampton", "Paper Lantern", "Sample Anime"] { assert!(!sent.contains(private), "{private}"); }
        // the next day has the same feeds: only what had no room yesterday comes
        let n = made(&t, "2026-12-23", &["games", "anime", "football"]);
        assert_eq!((of(&n, "games"), of(&n, "anime"), of(&n, "football")), (vec![], vec!["Paper Lantern Season 3 Anime Reveals April 5 Premiere.".to_string()], vec![]));
        let _ = fs::remove_dir_all(&t);
    }

    #[test]
    fn a_page_made_after_midnight_speaks_of_its_own_day() {
        let desk = |h: u32, day: &str| Desk { dir: PathBuf::new(), day: d(day), now: d("2026-12-23").and_hms_opt(h, 30, 0).unwrap().and_local_timezone(Local).unwrap(), home: vec![], saved: Mutex::default() };
        assert_eq!(desk(0, "2026-12-22").at().naive_local(), at("2026-12-22 23:59"));
        assert_eq!(desk(8, "2026-12-23").at().naive_local(), at("2026-12-23 08:30"));
    }

    #[test]
    fn a_story_is_kept_once_as_a_note() {
        let t = tmp("keep");
        let s = Story { line: "Floods in Sul: 40,000 people left their homes.".into(), ..story("w-1", "Disasters") };
        let name = keep(&t, d("2026-12-22"), &s, &["The rain began on Sunday.".into(), "## Help is on its way.".into()]).unwrap();
        assert_eq!(keep(&t, d("2026-12-22"), &s, &[]).unwrap(), name);
        let n = crate::mind::notes_in(&t).unwrap();
        assert_eq!(n.len(), 1);
        assert!(n[0].body.starts_with("Floods in Sul: 40,000 people left their homes.\n\n- The rain began") && n[0].body.ends_with("From Wikipedia, 22 December 2026: https://a.example/w-1"), "{}", n[0].body);
        let _ = fs::remove_dir_all(&t);
    }

    #[test]
    fn only_old_files_of_its_own_go() {
        let t = tmp("prune");
        fs::create_dir_all(t.join("pictures")).unwrap();
        for f in ["2026-12-01.json", "2026-12-20.json", "weather.json", "less.json", "2026-12-01 mine.txt", "pictures/2026-12-01-w-1.jpg", "pictures/2026-12-20-w-1.jpg", "pictures/other.jpg"] { fs::write(t.join(f), "x").unwrap(); }
        prune(&t, d("2026-12-22"));
        let mut left: Vec<String> = fs::read_dir(&t).unwrap().chain(fs::read_dir(t.join("pictures")).unwrap()).flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        left.sort();
        assert_eq!(left, ["2026-12-01 mine.txt", "2026-12-20-w-1.jpg", "2026-12-20.json", "less.json", "other.jpg", "pictures", "weather.json"]);
        let _ = fs::remove_dir_all(&t);
    }

    #[test]
    fn a_change_is_told_by_the_file_that_changed() {
        assert_eq!(tells("2026-12-22.json"), ["updates-changed"]);
        assert_eq!(tells("weather.json"), ["updates-weather", "updates-changed"]);
        for f in ["2026-12-22.json.12.0.tmp", "less.json", "pictures", ""] { assert!(tells(f).is_empty(), "{f}"); }
    }
}
