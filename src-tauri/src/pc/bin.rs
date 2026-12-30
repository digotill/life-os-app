//! The page Bin: all that was deleted and can still come back, from two places. The Recycle Bin of Windows, of the own user on each
//! disk (`bin/read.rs`), and the bin of Life OS (`recycle.rs`), whose things wait 7 days in `_trash` and go to the first one then.
//!
//! - A thing is looked at (`look.rs`, `serve.rs`) or put back (`back.rs`). For good goes only all at once, with `bin_empty`.
//! - The page knows a thing by its key, `C-ABC123.png` or `L-` and 16 signs. A key counts only while the thing is in the list.
//! - What was behind the PIN is `shut` (`rules.rs`): the page gets a number, and the things only while the PIN is open. No key of one
//!   opens a picture, a text or a way back before that. The PIN and its 5 minutes are those of the private photos (private.rs).
//! - No name goes into a log, and none is written to the disk. Search, Ask and Jarvis read the data folder, never this.
//! - A phone has only `bin_list` and `bin_restore` (link/table.rs), as it always had.

mod back;
mod look;
mod pics;
mod read;
mod rules;
pub(crate) mod serve;

use crate::pc::storage::places::Disk;
use crate::recycle::Binned;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::SystemTime;

pub(crate) use back::MARK;
pub(crate) use pics::jpeg;
use rules::Places;

type R<T> = Result<T, String>;

const LOCKED: &str = "Locked. Enter the PIN.";
const GONE: &str = "It is not in the bin any more.";
/// So many go back with one call. The page asks again for the rest, and shows how far it is.
const AT_ONCE: usize = 50;

/// One thing as the page gets it.
#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Thing {
    pub key: String,
    pub name: String,
    /// The folder it was in, from your own folder on.
    pub from: String,
    /// When it was deleted, in milliseconds since 1970.
    pub at: i64,
    pub size: u64,
    pub folder: bool,
    /// A day of the bin of Life OS that went to Windows after a week, `YYYY-MM-DD`.
    pub day: String,
    /// In the bin of Life OS: the days it still stays there. None in the bin of Windows.
    pub left: Option<i64>,
    /// Deleted lines: the first one, and how many.
    pub text: String,
    pub lines: usize,
}

enum Lies {
    /// The other half of a paper of Documents goes with it.
    Windows { row: read::Row, half: Option<Box<read::Row>> },
    /// Its key in the bin of Life OS.
    Life { kept: String },
}
/// One thing, and what the page never gets.
pub struct One { pub thing: Thing, pub shut: bool, lies: Lies }

impl One {
    /// Where the file lies now.
    fn real(&self) -> String {
        match &self.lies {
            Lies::Windows { row, .. } => row.real.clone(),
            Lies::Life { kept } => crate::recycle::place(kept).to_string_lossy().replace('/', "\\"),
        }
    }
    fn was(&self) -> String {
        match &self.lies { Lies::Windows { row, .. } => row.info.was.clone(), Lies::Life { kept } => crate::recycle::place(kept).to_string_lossy().replace('/', "\\") }
    }
    /// The name of its small picture in the store: a number, and never the same for another file.
    fn picture(&self) -> String {
        let id = match &self.lies { Lies::Windows { row, .. } => row.id, _ => 0 };
        format!("{}.jpg", signs(&format!("{} {id} {} {}", self.thing.key, self.thing.size, self.thing.at)))
    }
}

/// 16 signs that say nothing of the text they come from.
fn signs(of: &str) -> String { Sha256::digest(of.as_bytes())[..8].iter().map(|b| format!("{b:02x}")).collect() }
/// The key of a thing in the bin of Life OS.
pub(crate) fn life_key(kept: &str) -> String { format!("L-{}", signs(kept)) }
/// `C-ABC123.png`, `L-0123456789abcdef`. A letter, a line, and no sign that a path needs.
fn is_key(k: &str) -> bool {
    let b = k.as_bytes();
    b.len() > 2 && b.len() < 300 && b[0].is_ascii_uppercase() && b[1] == b'-' && !k.contains(['/', '\\', ':', '%']) && !k.contains("..") && !k.chars().any(char::is_control)
}

#[derive(Default)]
struct Store {
    /// What each `$I` file said, by disk.
    known: HashMap<String, read::Known>,
    windows: HashMap<String, Arc<One>>,
    life: HashMap<String, Arc<One>>,
    /// The log of the bin of Life OS as it was when `life` was read.
    log: Option<(u64, SystemTime)>,
    /// The same for the bin of the photos that wait for a look, and its things.
    away: (Option<(u64, SystemTime)>, HashMap<String, Arc<One>>),
}
static STORE: Mutex<Option<Store>> = Mutex::new(None);
fn store() -> MutexGuard<'static, Option<Store>> { STORE.lock().unwrap_or_else(|e| e.into_inner()) }

/// A thing by its key, when it is in the list and not shut.
fn find(key: &str) -> Option<Arc<One>> {
    if !is_key(key) { return None; }
    let mut s = store();
    let s = s.get_or_insert_default();
    let one = if key.starts_with("L-") { life(s); s.life.get(key) } else { s.windows.get(key) }.cloned()?;
    may(&one, crate::private::is_open()).then_some(one)
}
fn may(one: &One, open: bool) -> bool { !one.shut || open }

// ---- The bin of Life OS ----

/// Was it behind the PIN, or is it out of Search? Then `bin_list` leaves it out, for the phone too.
pub(crate) fn shut(b: &Binned, papers: &HashSet<u64>) -> bool { shut_in(b, &Places::here(), papers) }
fn shut_in(b: &Binned, places: &Places, papers: &HashSet<u64>) -> bool {
    [format!(r"C:\{}\{}", b.from, b.name), format!(r"C:\_trash\{}", b.kept)].iter().any(|p| places.private(p)) || b.lines == 0 && rules::like_a_paper(&b.name, b.size, papers)
}

/// A day and a time of this place on earth, in milliseconds since 1970.
fn moment(day: &str, time: &str) -> i64 {
    use chrono::{Local, NaiveDateTime, TimeZone};
    let at = |t: &str| NaiveDateTime::parse_from_str(&format!("{day} {t}"), "%Y-%m-%d %H:%M").ok().and_then(|t| Local.from_local_datetime(&t).earliest());
    at(time).or_else(|| at("12:00")).map_or(0, |t| t.timestamp_millis())
}
fn of_life(b: Binned, shut: bool, home: &str) -> One {
    let from = if b.kept.starts_with(crate::recycle::AWAY) { b.from } else if b.from.is_empty() { home.into() } else { format!("{home}/{}", b.from) };
    let thing = Thing { key: life_key(&b.kept), at: moment(&b.day, &b.time), name: b.name, from, size: b.size, folder: b.folder, left: Some(b.left), text: b.text, lines: b.lines, ..Default::default() };
    One { thing, shut, lies: Lies::Life { kept: b.kept } }
}
/// Reads the bin of Life OS again when its log changed.
fn life(s: &mut Store) {
    life_in(s, &crate::library::onedrive(), &Places::here(), crate::documents::sizes);
    let log = stamp(&crate::recycle::away_log());
    if s.away.0 != log || log.is_none() {
        for k in s.away.1.keys() { s.life.remove(k); }
        s.away = (log, crate::recycle::away_list().into_iter().map(|b| { let o = of_life(b, false, ""); (o.thing.key.clone(), Arc::new(o)) }).collect());
    }
    for (k, o) in &s.away.1 { s.life.entry(k.clone()).or_insert_with(|| o.clone()); }
}
fn stamp(file: &Path) -> Option<(u64, SystemTime)> { std::fs::metadata(file).ok().and_then(|m| Some((m.len(), m.modified().ok()?))) }
fn life_in(s: &mut Store, od: &Path, places: &Places, papers: impl Fn() -> HashSet<u64>) {
    let file = od.join("_trash").join("manifest.md");
    let log = stamp(&file);
    if log.is_some() && s.log == log { return; }
    // OneDrive can hold it a moment. The list stays as it was then, and the next one who asks reads it again.
    let Ok(text) = crate::notes::raw(&file) else { s.log = None; return };
    let papers = papers();
    s.life = crate::recycle::list_of(od, &text).into_iter().map(|b| { let shut = shut_in(&b, places, &papers); let o = of_life(b, shut, &places.label); (o.thing.key.clone(), Arc::new(o)) }).collect();
    s.log = log;
}

// ---- The bin of Windows ----

fn user() -> String { if crate::apps::pretend() { "me".into() } else { crate::pc::activity::real::me().and_then(|id| read::user(&id)).unwrap_or_default() } }
fn disks() -> Vec<Disk> { crate::pc::storage::disks() }
/// In a test build the made-up disk "T:" has a made-up user.
fn places() -> Places { if crate::apps::pretend() { Places::new(r"T:\Users\test\OneDrive", r"T:\Users\test\OneDrive\01_Personal\Life OS", r"T:\Users\test\AppData\Local\LifeOSDesktop", r"T:\Users\test") } else { Places::here() } }

/// The rows of all disks as things. The two halves of a paper of Documents are one.
fn sort(rows: Vec<read::Row>, places: &Places, papers: &HashSet<u64>) -> Vec<One> {
    let mut papers = papers.clone();
    // Papers that Life OS sent here after a week: the photo one came from may lie here too.
    papers.extend(rows.iter().filter(|r| places.paper(&r.info.was).is_some_and(|p| p.1 == "file")).map(|r| r.info.size));
    let mut cards: HashMap<String, read::Row> = HashMap::new();
    let mut rest = vec![];
    for r in rows { match places.paper(&r.info.was).filter(|p| p.1 == "card").map(|p| p.0.to_string()) { Some(id) => if let Some(twice) = cards.insert(id, r) { rest.push(twice); }, None => rest.push(r) } }
    let mut all: Vec<One> = vec![];
    for r in rest {
        let half = places.paper(&r.info.was).map(|p| p.0.to_string()).and_then(|id| cards.remove(&id));
        all.push(one(r, half, places, &papers));
    }
    all.extend(cards.into_values().map(|c| one(c, None, places, &papers)));
    all
}
fn one(row: read::Row, half: Option<read::Row>, places: &Places, papers: &HashSet<u64>) -> One {
    let was = &row.info.was;
    let (dir, name) = was.rsplit_once('\\').unwrap_or(("", was));
    let shut = places.private(was) || !row.folder && rules::like_a_paper(name, row.info.size, papers);
    // The name of a paper is in its card, so all of them have the same one here.
    let paper = places.paper(was).is_some();
    let thing = Thing {
        key: row.key.clone(), name: if paper { "A document".into() } else { name.into() }, from: if paper { "Documents".into() } else { places.shown(if dir.ends_with(':') { &was[..3] } else { dir }) },
        at: row.info.at, size: row.info.size, folder: row.folder, day: places.day(was).filter(|d| d.1 && row.folder).map(|d| d.0).unwrap_or_default(), ..Default::default()
    };
    One { thing, shut, lies: Lies::Windows { row, half: half.map(Box::new) } }
}

/// Reads all bins again. Gives how many things of Windows cannot be read, and what each disk said that did not let us in.
fn look_again(s: &mut Store) -> (usize, Vec<String>) {
    let (user, places) = (user(), places());
    let (mut rows, mut odd, mut failed) = (vec![], 0, vec![]);
    if user.is_empty() { failed.push("Windows did not say who is signed in.".into()); }
    else {
        for d in disks() {
            match read::read(&d, &user, s.known.entry(d.id.clone()).or_default()) { Ok((r, n)) => { rows.extend(r); odd += n; } Err(e) => failed.push(e) }
        }
    }
    s.windows = sort(rows, &places, &crate::documents::sizes()).into_iter().map(|o| (o.thing.key.clone(), Arc::new(o))).collect();
    // The log alone does not say all: a day leaves for Windows without a word in it, and a photo can be a paper of Documents by now.
    s.log = None;
    s.away.0 = None;
    life(s);
    (odd, failed)
}

#[derive(Serialize)]
pub struct Windows {
    /// The same as last time: then nothing has changed, and `things` stays away.
    pub stamp: String,
    pub things: Option<Vec<Thing>>,
    /// So many things in the bin have a broken note.
    pub odd: usize,
    /// So many private things are in both bins together.
    pub shut: usize,
    pub failed: Vec<String>,
}

/// What is in the Recycle Bin of Windows, without the private things. `seen` is the stamp of the list that the page has.
#[tauri::command(async)]
pub fn bin_windows(seen: String) -> R<Windows> {
    let mut s = store();
    let s = s.get_or_insert_default();
    let (odd, failed) = look_again(s);
    if s.windows.is_empty() && failed.len() == disks().len().max(1) { return Err(failed.join(" ")); }
    let mut open: Vec<&Arc<One>> = s.windows.values().filter(|o| !o.shut).collect();
    open.sort_by(|a, b| a.thing.key.cmp(&b.thing.key));
    let mut h = std::hash::DefaultHasher::new();
    open.iter().for_each(|o| (&o.thing.key, o.thing.at, o.thing.size).hash(&mut h));
    let stamp = format!("{:x}-{}", h.finish(), open.len());
    let shut = s.windows.values().chain(s.life.values()).filter(|o| o.shut).count();
    let there: HashSet<String> = s.windows.values().chain(s.life.values()).filter(|o| !o.shut).map(|o| o.picture()).collect();
    pics::tidy_soon(there);
    Ok(Windows { things: (stamp != seen).then(|| open.iter().map(|o| o.thing.clone()).collect()), stamp, odd, shut, failed })
}

/// The private things of both bins, while the PIN is open.
#[tauri::command(async)]
pub fn bin_private() -> R<Vec<Thing>> {
    if !crate::private::is_open() { return Err(LOCKED.into()); }
    let mut s = store();
    let s = s.get_or_insert_default();
    look_again(s);
    let v = s.windows.values().chain(s.life.values()).filter(|o| o.shut).map(|o| o.thing.clone()).collect();
    // The time was over while it looked.
    if crate::private::is_open() { Ok(v) } else { Err(LOCKED.into()) }
}

/// What is in one thing, as far as it can be shown here.
#[tauri::command(async)]
pub fn bin_peek(key: String) -> R<look::Peek> {
    let one = find(&key).ok_or(GONE)?;
    if let Lies::Life { kept } = &one.lies && !one.thing.text.is_empty() { return Ok(look::Peek { kind: "text", text: crate::recycle::lines_of(kept).ok_or(GONE)?, ..Default::default() }); }
    // A paper of Documents shows only in its album: put it back to see it.
    if one.thing.name == "A document" && one.shut { return Ok(look::Peek::default()); }
    let mut papers = crate::documents::sizes();
    if one.shut { papers.clear(); }
    Ok(look::into(&one.real(), &one.was(), &one.thing.name, &places(), &papers))
}

/// Where one thing went, or why it stays.
#[derive(Serialize, Debug, Default, PartialEq)]
pub struct Back { pub key: String, pub name: String, pub folder: String, pub error: String }

/// Puts things back where they were. Each one gets its own answer.
#[tauri::command(async)]
pub fn bin_back(keys: Vec<String>) -> Vec<Back> {
    let _saving = crate::notes::saving(); // the files it goes back between, and the log of the bin
    keys.into_iter().take(AT_ONCE).map(|key| match find(&key).ok_or(GONE.to_string()).and_then(|o| put(&o)) {
        Ok((folder, name)) => {
            if let Some(s) = store().as_mut() { s.windows.remove(&key); s.life.remove(&key); }
            Back { key, name, folder, error: String::new() }
        }
        Err(error) => Back { key, error, ..Default::default() },
    }).collect()
}

fn put(one: &One) -> R<(String, String)> {
    let places = places();
    let said = |path: &str| { let (dir, name) = path.rsplit_once('\\').unwrap_or(("", path)); (places.shown(if dir.ends_with(':') { &path[..3] } else { dir }), name.to_string()) };
    match &one.lies {
        Lies::Life { kept } => crate::recycle::bin_restore(kept.clone()).map(|to| { let to = to.replace('/', "\\"); let (dir, name) = to.rsplit_once('\\').unwrap_or(("", &to)); (Places::here().shown(dir), name.to_string()) }),
        Lies::Windows { row, half } => {
            let disk = |r: &read::Row| disks().into_iter().find(|d| r.info.was.get(..2).is_some_and(|w| w.eq_ignore_ascii_case(&d.id))).ok_or("The disk it was on is not there. It is still in the bin.".to_string());
            let d = disk(row)?;
            put_windows(&d, row, half.as_deref(), &places).map(|to| if places.paper(&row.info.was).is_some() { ("Documents".into(), one.thing.name.clone()) } else { said(&to) })
        }
    }
}

fn put_windows(d: &Disk, row: &read::Row, half: Option<&read::Row>, places: &Places) -> R<String> {
    // A paper goes back among the papers, not among the deleted ones: there its week is over, and it would leave again. First the
    // paper, then the card that names it.
    if places.paper(&row.info.was).is_some() {
        let to = |r: &read::Row| { let (dir, name) = r.info.was.rsplit_once('\\').unwrap_or_default(); let up = if dir.to_lowercase().ends_with(r"\_gone") { &dir[..dir.len() - 6] } else { dir }; format!("{up}\\{name}") };
        let done = back::put(d, row, &to(row), false)?;
        if let Some(h) = half { back::put(d, h, &to(h), false)?; }
        return Ok(done);
    }
    // A day of the bin of Life OS begins its week again.
    if let Some((day, whole)) = places.day(&row.info.was) {
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        let dir = if whole { row.real.clone() } else { d.on(&format!("{}{day}", &row.info.was[..row.info.was.to_ascii_lowercase().find(r"\_trash\").map_or(0, |i| i + 8)])) };
        if whole && row.folder || !whole && std::fs::create_dir_all(&dir).is_ok() { let _ = std::fs::write(Path::new(&dir).join(MARK), today); }
        if whole { return back::put(d, row, &row.info.was, false).map_err(|e| if e.contains("there already") { "Life OS has things of that day in its bin already, so this stays here.".into() } else { e }); }
    }
    back::put(d, row, &row.info.was, true)
}

/// What stays after `bin_empty`: another program holds it.
#[derive(Serialize)]
pub struct Emptied { pub left: usize, pub failed: Vec<String> }

/// Empties the bin of Life OS and that of Windows on every disk of the page, the private things too. Nothing of it comes back.
#[tauri::command(async)]
pub fn bin_empty() -> Emptied {
    crate::review::remember();
    crate::recycle::empty(); // first: a day that goes to Windows meanwhile is in the second one
    let user = user();
    for d in disks() { empty_windows(&d, &user); }
    let mut s = store();
    let s = s.get_or_insert_default();
    let (odd, failed) = look_again(s);
    Emptied { left: s.windows.len() + s.life.len() + odd, failed }
}
/// Windows empties its own bin, without a window. Its answer is an error for an empty one too, so the caller looks what is left.
fn empty_windows(d: &Disk, user: &str) {
    use windows::{core::HSTRING, Win32::UI::Shell::{SHEmptyRecycleBinW, SHERB_NOCONFIRMATION, SHERB_NOPROGRESSUI, SHERB_NOSOUND}};
    if user.is_empty() { return; }
    if d.made_up() {
        for e in std::fs::read_dir(d.on(&format!(r"{}\$Recycle.Bin\{user}", d.id))).into_iter().flatten().flatten() { crate::recycle::wipe(&e.path()); }
    } else if !crate::apps::pretend() && !cfg!(test) { // a test never comes near a real bin
        crate::apps::win::shell(|| unsafe { let _ = SHEmptyRecycleBinW(None, &HSTRING::from(format!(r"{}\", d.id)), SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND); });
    }
}

#[cfg(test)]
mod tests {
    use super::read::tests::{disk, note, put as fill, DAY};
    use super::rules::tests::places as made_up;
    use super::*;
    use std::fs;

    fn all(t: &Disk, papers: &HashSet<u64>) -> Vec<One> {
        let mut v = sort(read::read(t, "me", &mut Default::default()).unwrap().0, &made_up(), papers);
        v.sort_by(|a, b| a.thing.key.cmp(&b.thing.key));
        v
    }
    const PAPERS: &str = r"T:\Users\test\OneDrive\01_Personal\Life OS\_documents\_gone";

    #[test]
    fn private_things_are_shut_and_only_counted() {
        let (d, t, bin) = disk("shut");
        fill(&bin, "AAAAAA.png", r"T:\Users\test\Downloads\cat.png", b"cat", DAY);
        fill(&bin, "BBBBBB.jpg", r"T:\Users\test\OneDrive\02_Files\Pictures\Photos\_private\2026\secret.jpg", b"secret", DAY);
        fill(&bin, "CCCCCC.jpg", r"T:\Users\test\Downloads\Passport scan.jpg", b"the paper", DAY); // what a paper came from
        fill(&bin, "DDDDDD.card", &format!(r"{PAPERS}\0123456789abcdef.card"), b"sealed card", DAY);
        fill(&bin, "EEEEEE.file", &format!(r"{PAPERS}\0123456789abcdef.file"), &[1; 40], DAY);
        fill(&bin, "FFFFFF.pdf", r"T:\Users\test\Downloads\Visa.pdf", &[2; 40], DAY); // what the paper in the bin came from
        fill(&bin, "GGGGGG.txt", r"T:\Users\test\Desktop\Life OS documents code.txt", b"code", DAY);
        let v = all(&t, &HashSet::from([9]));
        assert_eq!(v.iter().map(|o| (o.thing.key.as_str(), o.shut)).collect::<Vec<_>>(), [("T-AAAAAA.png", false), ("T-BBBBBB.jpg", true), ("T-CCCCCC.jpg", true), ("T-EEEEEE.file", true), ("T-FFFFFF.pdf", true), ("T-GGGGGG.txt", true)]);
        // The two halves of a paper are one thing, and its name says nothing.
        assert_eq!((v[3].thing.name.as_str(), v[3].thing.from.as_str()), ("A document", "Documents"));
        for o in &v { assert_eq!((may(o, false), may(o, true)), (!o.shut, true)); }
        // The name of a kept picture says nothing either.
        assert!(v.iter().all(|o| { let p = o.picture(); p.len() == 20 && p.ends_with(".jpg") && p[..16].bytes().all(|b| b.is_ascii_hexdigit()) }));
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn an_emptied_bin_has_nothing_of_this_user_and_all_of_another() {
        let (d, t, bin) = disk("empty");
        fill(&bin, "AAAAAA.png", r"T:\Users\test\Downloads\cat.png", b"cat", DAY);
        fs::create_dir_all(bin.join("$RBBBBBB/deep")).unwrap();
        fs::write(bin.join("$RBBBBBB/deep/a.txt"), "a").unwrap();
        fs::write(bin.join("$IBBBBBB"), "no note").unwrap();
        let other = d.join(r"$Recycle.Bin\other");
        fs::create_dir_all(&other).unwrap();
        fill(&other, "CCCCCC.png", r"T:\Users\other\a.png", b"1", DAY);
        empty_windows(&t, "");
        assert_eq!(fs::read_dir(&bin).unwrap().count(), 4, "nobody signed in: nothing goes");
        empty_windows(&t, "me");
        assert_eq!((fs::read_dir(&bin).unwrap().count(), fs::read_dir(&other).unwrap().count()), (0, 2));
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_paper_goes_back_with_both_halves() {
        let (d, t, bin) = disk("paper");
        fill(&bin, "DDDDDD.card", &format!(r"{PAPERS}\0123456789abcdef.card"), b"sealed card", DAY);
        fill(&bin, "EEEEEE.file", &format!(r"{PAPERS}\0123456789abcdef.file"), &[1; 68], DAY);
        let v = all(&t, &HashSet::new());
        let Lies::Windows { row, half } = &v[0].lies else { panic!() };
        put_windows(&t, row, half.as_deref(), &made_up()).unwrap();
        let dir = d.join(r"Users\test\OneDrive\01_Personal\Life OS\_documents");
        assert!(dir.join("0123456789abcdef.card").is_file() && dir.join("0123456789abcdef.file").is_file() && !dir.join("_gone").exists());
        assert!(all(&t, &HashSet::new()).is_empty());
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_day_of_the_apps_bin_begins_its_week_again() {
        let (d, t, bin) = disk("day");
        let was = r"T:\Users\test\OneDrive\_trash\2026-12-01";
        for (n, at) in [("AAAAAA", DAY), ("BBBBBB", DAY + 1)] {
            fs::create_dir_all(bin.join(format!("$R{n}/02_Files"))).unwrap();
            fs::write(bin.join(format!("$R{n}/02_Files/a.txt")), "a").unwrap();
            fs::write(bin.join(format!("$I{n}")), note(2, was, 1, at)).unwrap();
        }
        fill(&bin, "CCCCCC.txt", &format!(r"{was}\02_Files\b.txt"), b"b", DAY);
        let v = all(&t, &HashSet::new());
        assert_eq!((v[0].thing.day.as_str(), v[2].thing.day.as_str(), v[0].thing.from.as_str(), v[0].shut), ("2026-12-01", "", "OneDrive/_trash", false));
        let go = |o: &One| { let Lies::Windows { row, half } = &o.lies else { panic!() }; put_windows(&t, row, half.as_deref(), &made_up()) };
        assert_eq!(go(&v[0]).unwrap(), was);
        let dir = d.join(r"Users\test\OneDrive\_trash\2026-12-01");
        assert_eq!(fs::read_to_string(dir.join(MARK)).unwrap(), chrono::Local::now().format("%Y-%m-%d").to_string());
        // The same day a second time stays where it is, and one file of that day goes into it.
        assert!(go(&v[1]).unwrap_err().contains("that day"));
        go(&v[2]).unwrap();
        assert!(dir.join(r"02_Files\a.txt").is_file() && dir.join(r"02_Files\b.txt").is_file());
        assert_eq!(all(&t, &HashSet::new()).len(), 1);
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_key_is_no_path() {
        for k in ["C-ABC123.png", "C-ABC123", "L-0123456789abcdef", "D-A1B2C3.tar.gz"] { assert!(is_key(k), "{k}"); }
        for k in ["", "C-", "c-ABC123", "C:ABC", r"C-a\b", "C-a/b", "C-..", "C-a:b", "C-%2F", "C-a\nb", "CABC123", "2026-12-20/a.png"] { assert!(!is_key(k), "{k}"); }
        assert!(is_key(&life_key("2026-12-20/02_Files/a.png")));
    }

    #[test]
    fn the_apps_own_bin_shuts_the_same_things() {
        let b = |from: &str, name: &str| Binned { name: name.into(), from: from.into(), kept: format!("2026-12-20/{from}/{name}"), size: 9, ..Default::default() };
        let p = Places::new(r"C:\x\OneDrive", r"C:\x\OneDrive\01_Personal\Life OS", r"C:\x\AppData\Local\LifeOSDesktop", r"C:\x");
        let shut = |b: &Binned| shut_in(b, &p, &HashSet::from([9]));
        for (from, name) in [("02_Files/Pictures/Photos/_private/2026", "a.txt"), ("01_Personal/Life OS/_body", "body.md"), ("01_Personal/Life OS", "_app-settings.json"), ("02_Files/Pictures/Photos", "scan.jpg")] { assert!(shut(&b(from, name)), "{from}/{name}"); }
        for (from, name) in [("02_Files/Pictures/Photos/_review", "a.txt"), ("01_Personal/Life OS", "todo.md"), ("03_Gaming/Clips", "a.mp4")] { assert!(!shut(&b(from, name)), "{from}/{name}"); }
        assert!(!shut(&Binned { size: 10, ..b("02_Files/Pictures/Photos", "scan.jpg") }));
    }

    #[test]
    fn the_apps_own_bin_is_read_again_and_never_lost() {
        let od = std::env::temp_dir().join(format!("life-os-bin-life-{}", std::process::id()));
        let day = chrono::Local::now().format("%Y-%m-%d").to_string();
        let trash = od.join("_trash");
        fs::create_dir_all(trash.join(&day).join("Pics")).unwrap();
        fs::write(trash.join(&day).join("Pics/scan.jpg"), b"the paper").unwrap();
        let log = trash.join("manifest.md");
        fs::write(&log, format!("{day} 10:00 | move | {} | {day}/Pics/scan.jpg | test\n", od.join("Pics/scan.jpg").to_string_lossy())).unwrap();
        let p = Places::new(r"C:\x\OneDrive", r"C:\x\OneDrive\01_Personal\Life OS", r"C:\x\AppData\Local\LifeOSDesktop", r"C:\x");
        let mut s = Store::default();
        let go = |s: &mut Store, papers: &[u64]| { life_in(s, &od, &p, || papers.iter().copied().collect()); s.life.values().map(|o| o.shut).collect::<Vec<_>>() };
        assert_eq!(go(&mut s, &[]), [false]);
        // It is a paper in Documents now. The log is the same, so the page has to ask for all of it, as `look_again` does.
        assert_eq!(go(&mut s, &[9]), [false]);
        s.log = None;
        assert_eq!(go(&mut s, &[9]), [true]);
        // A log that cannot be read, here a folder in its place, takes nothing off the list and is not remembered.
        fs::rename(&log, trash.join("away")).unwrap();
        fs::create_dir(&log).unwrap();
        s.log = None;
        assert_eq!((go(&mut s, &[9]), s.log), (vec![true], None));
        fs::remove_dir(&log).unwrap();
        fs::rename(trash.join("away"), &log).unwrap();
        // The day left for Windows and the log says nothing of it.
        fs::remove_file(trash.join(&day).join("Pics/scan.jpg")).unwrap();
        s.log = None;
        assert!(go(&mut s, &[9]).is_empty());
        fs::remove_dir_all(od).unwrap();
    }

    #[test]
    fn a_moment_is_one_of_this_place() {
        let (a, b) = (moment("2026-12-20", "10:00"), moment("2026-12-20", "10:01"));
        assert_eq!(b - a, 60_000);
        assert_eq!((moment("2026-12-20", ""), moment("no day", "10:00")), (moment("2026-12-20", "12:00"), 0));
    }

    /// The real bin of this Windows, with one file that this test made and deleted itself: `cargo test pc::bin -- --ignored`.
    /// It reads no other name out loud and puts back nothing else.
    #[test]
    #[ignore = "Wine has no Recycle Bin of the shell: run it on Windows"]
    fn windows_gives_back_what_this_test_deleted() {
        let dir = std::env::temp_dir().join(format!("life-os-real-bin-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let dir = std::path::PathBuf::from(crate::pc::storage::places::long(&dir.to_string_lossy()));
        let file = dir.join("made by the test.txt");
        fs::write(&file, "here again").unwrap();
        crate::recycle::to_windows_bin(&file).unwrap();
        assert!(!file.exists());
        let me = read::user(&crate::pc::activity::real::me().unwrap()).unwrap();
        let d = Disk::real(&file.to_string_lossy()[..2]);
        let rows = read::read(&d, &me, &mut Default::default()).unwrap().0;
        let mine: Vec<_> = rows.iter().filter(|r| r.info.was.eq_ignore_ascii_case(&file.to_string_lossy())).collect();
        assert_eq!(mine.len(), 1, "the file that was just deleted is there once");
        assert!((chrono::Utc::now().timestamp_millis() - mine[0].info.at).abs() < 60_000 && mine[0].info.size == 10);
        fs::write(&file, "a new one").unwrap();
        let to = back::put(&d, mine[0], &mine[0].info.was, true).unwrap();
        assert!(to.ends_with("made by the test (2).txt"));
        assert_eq!((fs::read_to_string(&to).unwrap(), fs::read_to_string(&file).unwrap()), ("here again".into(), "a new one".into()));
        assert!(!Path::new(&mine[0].real).exists() && !Path::new(&mine[0].note).exists());
        fs::remove_dir_all(dir).unwrap();
    }
}
