//! Today's data as plain Markdown in OneDrive\01_Personal\Life OS, so the user and Claude
//! can read and edit it by hand:
//!   goals.md              `- Water: 8`        daily goals and their targets
//!   today\YYYY-MM-DD.md   `## Top 3` checklist and `## Goals` lines like `- Water: 5/8`
//!   todo.md               quick notes join it as `- [ ] text`
//! A write replaces only the Top 3 and Goals sections; anything else in the file stays.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::{fs, io::Write, path::{Path, PathBuf}, time::Duration};

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Todo { pub text: String, pub done: bool }

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Goal { pub name: String, pub done: u32, pub target: u32 }

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
pub struct Day { pub top: Vec<Todo>, pub goals: Vec<Goal> }

const GOALS_START: &str = "# Daily goals\n\n\
One goal per line, as `- Name: target`. Today's page fills a ring for each one.\n\
Change a target here; every day keeps its own progress in `today\\`.\n\n\
- Water: 8\n- Workout: 1\n- Read: 1\n";

pub(crate) fn root() -> PathBuf { crate::homedir::here().join(r"01_Personal\Life OS") }

/// A missing file reads as empty; any other error (locked, not UTF-8) stops the caller, so a write never wipes it.
pub(crate) fn read(p: &Path) -> Result<String, String> {
    raw(p).map(|s| plain(&s))
}

/// A name that starts with `_` or `.` is private or the app's own: no list, search or answer shows it, as Jarvis never opens it.
pub(crate) fn hidden(name: &str) -> bool { name.starts_with(['_', '.']) }

/// Stands where the text of a file would, when that file is locked or not UTF-8. One such file must not empty a whole page,
/// and a save into it is refused, because every save reads the file first.
pub(crate) const UNREADABLE: &str = "This file cannot be read right now. It may be in use, or not be saved as UTF-8.";

/// A list in JSON that is about to be written again. Held by another program it is an error, not an empty list: that would go over it.
pub(crate) fn listed<T: serde::de::DeserializeOwned + Default>(p: &Path) -> Result<T, String> { Ok(serde_json::from_str(&read(p)?).unwrap_or_default()) }

/// Text without the mark at the start and with plain line ends.
pub(crate) fn plain(raw: &str) -> String { raw.trim_start_matches('\u{feff}').replace("\r\n", "\n") }

/// The file as it is on the disk, so Undo can put every byte back. Fails like `read`.
pub(crate) fn raw(p: &Path) -> Result<String, String> {
    use windows_sys::Win32::Foundation::{ERROR_LOCK_VIOLATION, ERROR_SHARING_VIOLATION};
    let held = |e: &std::io::Error| [ERROR_SHARING_VIOLATION, ERROR_LOCK_VIOLATION].iter().any(|n| e.raw_os_error() == Some(*n as i32));
    let at = stamp(p); // before the read: a change in between counts as one
    for tries in 1.. {
        match fs::read_to_string(p) {
            Ok(s) => { was_read(p, at, s.as_bytes()); return Ok(s); }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => break,
            Err(e) if held(&e) && tries < 5 => std::thread::sleep(Duration::from_millis(200)), // OneDrive can hold the file a moment.
            Err(e) => return Err(format!("Could not read {}: {e}", p.display())),
        }
    }
    Ok(String::new())
}

/// Saves run off the window's thread, so a file OneDrive holds never freezes the app.
/// They still go one at a time, as they did on that thread, so two quick edits of one file never lose one.
/// It is a named Windows lock, as the window and the background process save the same files. The thread that
/// holds it may take it again, and Windows frees it when a process ends.
pub(crate) fn saving() -> Saving {
    saving_within(30_000).unwrap_or_else(|| {
        // A save takes milliseconds, so the holder hangs on the disk. Better one save without the lock than none at all.
        crate::dictation::log("another save hangs for 30 s, this one goes on without the save lock");
        Saving::new(std::ptr::null_mut())
    })
}
/// The same, None after `ms`.
pub(crate) fn saving_within(ms: u32) -> Option<Saving> {
    take(lock_here("LifeOSDesktop-saving"), ms)
}
/// The lock with this name for the data folder as it is now, made once for each folder he had.
pub(crate) fn lock_here(name: &str) -> *mut std::ffi::c_void {
    static ALL: std::sync::Mutex<std::collections::BTreeMap<String, usize>> = std::sync::Mutex::new(std::collections::BTreeMap::new());
    let name = format!("Local\\{name}-{}", root().to_string_lossy().replace('\\', "/").to_lowercase());
    let mut all = ALL.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(l) = all.get(&name) { return *l as _; }
    let l = lock_named(&name);
    all.insert(name, l as usize);
    l
}

/// The lock with this name. One made by a program that runs as admin can only be opened with the small right. If Windows
/// refuses that too, the lock has no name and holds for this process alone.
pub(crate) fn lock_named(name: &str) -> *mut std::ffi::c_void {
    use windows_sys::Win32::System::Threading::{CreateMutexW, OpenMutexW, SYNCHRONIZATION_SYNCHRONIZE};
    let name: Vec<u16> = name.encode_utf16().chain([0]).collect();
    unsafe {
        let mut h = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
        if h.is_null() { h = OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, 0, name.as_ptr()); }
        if h.is_null() { h = CreateMutexW(std::ptr::null(), 0, std::ptr::null()); }
        h
    }
}

/// Waits for the lock, None after `ms`. A holder that ended without letting go counts as let go.
pub(crate) fn take(lock: *mut std::ffi::c_void, ms: u32) -> Option<Saving> {
    use windows_sys::Win32::Foundation::{WAIT_ABANDONED, WAIT_OBJECT_0};
    let got = unsafe { windows_sys::Win32::System::Threading::WaitForSingleObject(lock, ms) };
    (got == WAIT_OBJECT_0 || got == WAIT_ABANDONED).then(|| Saving::new(lock))
}

/// Holds the save lock until it goes. The pointer keeps it on its own thread, which Windows asks for.
pub(crate) struct Saving(*mut std::ffi::c_void);

/// When a file was changed, and its size.
type Stamp = Option<(Option<std::time::SystemTime>, u64)>;
fn stamp(p: &Path) -> Stamp { fs::metadata(p).ok().map(|m| (m.modified().ok(), m.len())) }

thread_local! {
    /// What this thread read since it took the lock: how the file stood, and a number for its words. Another computer can put a new
    /// file there before the save, and a save made from the old words must not go over it.
    static READ: std::cell::RefCell<(u32, std::collections::BTreeMap<PathBuf, (Stamp, u64)>)> = const { std::cell::RefCell::new((0, std::collections::BTreeMap::new())) };
}
fn number(words: &[u8]) -> u64 { use std::hash::{DefaultHasher, Hasher}; let mut h = DefaultHasher::new(); h.write(words); h.finish() }
fn was_read(p: &Path, at: Stamp, words: &[u8]) { READ.with_borrow_mut(|r| if r.0 > 0 { r.1.insert(p.into(), (at, number(words))); }); }

/// The next save of this file puts back what was there, whatever it holds now.
pub(crate) fn put_over(p: &Path) { READ.with_borrow_mut(|r| r.1.remove(p)); }

impl Saving {
    fn new(lock: *mut std::ffi::c_void) -> Self { READ.with_borrow_mut(|r| r.0 += 1); Saving(lock) }
}

impl Drop for Saving {
    fn drop(&mut self) {
        READ.with_borrow_mut(|r| { r.0 -= 1; if r.0 == 0 { r.1.clear(); } });
        if !self.0.is_null() { unsafe { windows_sys::Win32::System::Threading::ReleaseMutex(self.0) }; }
    }
}

thread_local! {
    /// While Jarvis works on this thread: each Markdown file that it saved, as it was before (`watched`).
    static SAVES: std::cell::RefCell<Option<Vec<(PathBuf, String)>>> = const { std::cell::RefCell::new(None) };
}

fn before_save(p: &Path) -> Result<(), String> {
    let new = SAVES.with_borrow(|s| s.as_ref().is_some_and(|s| !s.iter().any(|x| x.0 == p)));
    if !new || p.extension().is_none_or(|x| x != "md") || !p.starts_with(root()) { return Ok(()); }
    let was = raw(p)?;
    SAVES.with_borrow_mut(|s| if let Some(s) = s { s.push((p.into(), was)) });
    Ok(())
}

/// Runs something, and says which Markdown files of the Life OS folder it wrote and how each was before.
pub(crate) fn watched<T>(run: impl FnOnce() -> T) -> (T, Vec<(PathBuf, String)>) {
    SAVES.set(Some(vec![]));
    let got = run();
    (got, SAVES.take().unwrap_or_default())
}

/// Temp file then rename, so OneDrive never syncs half a file.
pub(crate) fn write_atomic(p: &Path, text: &str) -> Result<(), String> {
    write_whole(p, |f| f.write_all(text.as_bytes()).map_err(|e| e.to_string()))
}

/// The same for what is no text, such as a sign-in that Windows locked.
pub(crate) fn write_bytes(p: &Path, bytes: &[u8]) -> Result<(), String> { write_whole(p, |f| f.write_all(bytes).map_err(|e| e.to_string())) }

/// Small enough to look at its words once more.
fn was_small(p: &Path) -> bool { fs::metadata(p).is_ok_and(|m| m.len() < 4 << 20) }

/// What stands in the way of a new file here, in words that say what to do.
fn why(p: &Path) -> Option<&'static str> {
    let m = fs::metadata(p).ok()?;
    if m.is_dir() { Some("A folder has its name. Give that folder another name.") }
    else if m.permissions().readonly() { Some("The file is read-only. Turn that off in its Properties.") }
    else { None }
}

/// A folder that was there and is gone, as with a disk that was pulled out, is not made anew: the empty one would look as if all
/// is lost, and OneDrive would mix the two later.
fn folder_is_there(p: &Path, root: &Path) -> Result<(), String> {
    static SEEN: std::sync::Mutex<Option<PathBuf>> = std::sync::Mutex::new(None);
    if !p.starts_with(root) { return Ok(()); }
    let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
    if root.is_dir() { *seen = Some(root.into()); return Ok(()); }
    if seen.as_deref() != Some(root) { return Ok(()); }
    Err(format!("The Life OS folder is not there. {} Nothing was saved.", crate::homedir::why_gone(root)))
}

/// Fills a temp file beside `p`, which then takes its name. The words are on the disk before that: when the power goes, the
/// name holds the old file or the new one, never an empty one. When anything fails (a full disk), no half file stays.
pub(crate) fn write_whole<T>(p: &Path, fill: impl FnOnce(&mut fs::File) -> Result<T, String>) -> Result<T, String> {
    before_save(p)?;
    // How it stands now, before the words go to the disk: that can take a second, and OneDrive may bring a new one meanwhile.
    // `MINE` tells that one from a save of this process, which may be written over: whoever reads first holds `saving`.
    static MINE: std::sync::Mutex<std::collections::BTreeMap<PathBuf, Stamp>> = std::sync::Mutex::new(std::collections::BTreeMap::new());
    let mut was = stamp(p);
    folder_is_there(p, &root())?;
    if let Some((at, n)) = READ.with_borrow_mut(|r| r.1.remove(p)) && was.is_some() && at != was && MINE.lock().unwrap_or_else(|e| e.into_inner()).get(p) != Some(&was)
        && fs::read(p).ok().map(|w| number(&w)) != Some(n) { return Err(format!("Could not save {}: It changed meanwhile. Reload.", p.display())); }
    // A sync also puts a new time on a file whose words are the same: that is no change.
    let words = || was_small(p).then(|| fs::read(p).ok()).flatten();
    let had = words();
    if let Some(d) = p.parent() { fs::create_dir_all(d).map_err(|e| e.to_string())?; }
    // A name of its own, so two saves of one file (or foo.md and foo.json) never share a temp file.
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let tmp = p.with_file_name(format!("{}.{}.{}.tmp", p.file_name().unwrap_or_default().to_string_lossy(), std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    // The file is closed at the end of this line: Windows renames no open file.
    let filled = fs::File::create(&tmp).map_err(|e| e.to_string()).and_then(|mut f| { let got = fill(&mut f)?; f.sync_all().map_err(|e| e.to_string())?; Ok(got) });
    let mut last = String::new();
    match filled {
        Ok(got) => for _ in 0..10 {
            {
                let mut mine = MINE.lock().unwrap_or_else(|e| e.into_inner());
                let now = stamp(p);
                if now != was && had.is_some() && had == words() { was = now; }
                if now != was && mine.get(p) != Some(&now) { last = "It changed meanwhile. Reload.".into(); break; }
                match fs::rename(&tmp, p) {
                    Ok(()) => { mine.insert(p.into(), stamp(p)); return Ok(got); }
                    Err(e) => last = why(p).map_or_else(|| e.to_string(), str::to_string),
                }
            }
            std::thread::sleep(Duration::from_millis(250)); // OneDrive can hold the file a moment.
        },
        Err(e) => last = e,
    }
    let _ = fs::remove_file(&tmp);
    Err(format!("Could not save {}: {last}", p.display()))
}

pub(crate) fn ms(t: std::time::SystemTime) -> u64 { t.duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64) }

/// File modified time in ms since 1970; 0 for a missing file.
pub(crate) fn mtime(p: &Path) -> u64 { fs::metadata(p).and_then(|m| m.modified()).map_or(0, ms) }

/// The same for a file in the list of its folder, which holds the time already.
pub(crate) fn changed(e: &fs::DirEntry) -> u64 { e.metadata().and_then(|m| m.modified()).map_or(0, ms) }

/// The text with the `since` its save sends back. The time comes first: a change in between shows up as a conflict, and is not written over.
pub(crate) fn read_since(p: &Path) -> Result<(String, u64), String> {
    let at = mtime(p);
    Ok((read(p)?, at))
}

/// What was read from the files of a folder, by path, with the time and the size each had then. Only a file that changed is
/// read again, so a page with years of files opens like one with weeks. It lives in memory alone.
pub(crate) struct Kept<T>(std::sync::Mutex<std::collections::BTreeMap<PathBuf, (std::time::SystemTime, u64, T)>>);

impl<T: Clone> Kept<T> {
    pub const fn new() -> Self { Self(std::sync::Mutex::new(std::collections::BTreeMap::new())) }

    /// What `f` makes of the text of this file. The time and size come from the folder's own list, so an unchanged file is not even opened.
    pub fn of(&self, e: &fs::DirEntry, f: impl FnOnce(&str) -> T) -> Result<T, String> {
        let p = e.path();
        let stamp = e.metadata().ok().and_then(|m| Some((m.modified().ok()?, m.len()))); // before the read: a change in between is seen next time
        let map = || self.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(st) = stamp && let Some((_, _, v)) = map().get(&p).filter(|k| (k.0, k.1) == st) { return Ok(v.clone()); }
        let v = f(&read(&p)?);
        if let Some((t, n)) = stamp { map().insert(p, (t, n, v.clone())); }
        Ok(v)
    }
}

/// A whole-file save is refused when the file changed since the page read it (`since` is that read's `mtime`). An older time is a
/// change too: a file that OneDrive brings keeps the time it was saved at on the other computer. One that is gone is written anew.
pub(crate) fn check_since(p: &Path, since: Option<u64>) -> Result<(), String> {
    if since.is_some_and(|s| ![0, s].contains(&mtime(p))) { Err("Changed on disk. Reload to see it.".into()) } else { Ok(()) }
}

/// Free text sits under `## ` headings, so a body line that starts with `## ` gets one space in front on save and loses it on read.
pub(crate) fn esc(text: &str) -> String {
    text.lines().map(|l| if l.trim_start_matches(' ').starts_with("## ") { format!(" {l}") } else { l.to_string() }).collect::<Vec<_>>().join("\n")
}

pub(crate) fn unesc(text: &str) -> String {
    text.lines().map(|l| if l.starts_with(' ') && l.trim_start_matches(' ').starts_with("## ") { &l[1..] } else { l }).collect::<Vec<_>>().join("\n")
}

/// A year that a date in a file can have. chrono also reads "+262142", and one day added to that would end the whole app.
pub(crate) fn real(d: &impl chrono::Datelike) -> bool { (1..=9999).contains(&d.year()) }

/// The list item text of `- x`, `* x` or `+ x`, else None.
pub(crate) fn item(line: &str) -> Option<&str> {
    let t = line.trim_start();
    t.strip_prefix(['-', '*', '+'])?.strip_prefix([' ', '\t']).map(str::trim)
}

fn section_kind(line: &str) -> Option<&'static str> {
    let h = line.strip_prefix("## ")?.trim().to_lowercase();
    Some(match h.as_str() { "top 3" => "top", "goals" => "goals", _ => "other" })
}

/// `Water: 5/8`, `Water: 5` or `Water: 8` (in goals.md) into name and numbers.
fn goal_line(s: &str) -> Option<(String, u32, Option<u32>)> {
    let (name, val) = s.rsplit_once(':')?;
    let name = name.trim().trim_matches('*').trim();
    if name.is_empty() { return None; }
    let (a, b) = match val.split_once('/') {
        Some((a, b)) => (a.trim().parse().ok()?, Some(b.trim().parse().ok()?)),
        None => (val.trim().parse().ok()?, None),
    };
    Some((name.to_string(), a, b))
}

pub fn parse_goals(text: &str) -> Vec<Goal> {
    text.lines().filter_map(item).filter_map(goal_line)
        .map(|(name, target, _)| Goal { name, done: 0, target: target.max(1) }).collect()
}

/// It begins with a box: `[ ]`, `[x]`, or one of another kind such as `[~]`. "[10 min] stretch" does not: those are words.
pub(crate) fn has_box(it: &str) -> bool { let mut c = it.chars(); c.next() == Some('[') && c.nth(1) == Some(']') && c.next().is_none_or(|x| x == ' ' || x == '\t') }

/// `[x] text`, `[ ] text` or plain `text`; None for other boxes like `[~]`.
pub(crate) fn todo_line(it: &str) -> Option<Todo> {
    match it.get(..4).map(|b| b.to_lowercase().replace('\t', " ")).as_deref() {
        Some("[x] ") => Some(Todo { text: it[4..].trim().into(), done: true }),
        Some("[ ] ") => Some(Todo { text: it[4..].trim().into(), done: false }),
        _ if !has_box(it) => Some(Todo { text: it.into(), done: false }),
        _ => None,
    }
}

pub fn parse_day(text: &str) -> Day {
    let mut day = Day::default();
    let mut kind = None;
    for line in text.lines() {
        if line.starts_with("## ") { kind = section_kind(line); continue; }
        let Some(it) = item(line) else { continue };
        match kind {
            Some("top") => day.top.extend(todo_line(it)),
            Some("goals") => if let Some((name, done, target)) = goal_line(it) {
                day.goals.push(Goal { name, done, target: target.unwrap_or(1).max(1) });
            },
            _ => {}
        }
    }
    day.top.retain(|t| !t.text.is_empty());
    day
}

fn render_top(day: &Day) -> String {
    day.top.iter().map(|t| format!("- [{}] {}\n", if t.done { "x" } else { " " }, t.text.replace(['\r', '\n'], " "))).collect()
}

fn render_goals(day: &Day) -> String {
    day.goals.iter().map(|g| format!("- {}: {}/{}\n", g.name.replace(['\r', '\n'], " "), g.done, g.target)).collect()
}

/// Puts the two sections into the existing file text, keeping every other line.
pub fn render_day(existing: &str, title: &str, day: &Day) -> String {
    let mut out = String::new();
    let (mut put_top, mut put_goals) = (false, false);
    let mut skip = None; // the kind of the replaced section we are in
    if existing.trim().is_empty() { out.push_str(&format!("# {title}\n\n")); }
    for line in existing.lines() {
        if line.starts_with("## ") {
            skip = None;
            match section_kind(line) {
                Some("top") if !put_top => { out.push_str(&format!("{line}\n\n{}\n", render_top(day))); put_top = true; skip = Some("top"); continue; }
                // A second list of the same name was read with the first: what stands in it is in the first one now.
                Some(k) if k == "top" && put_top || k == "goals" && put_goals => skip = Some(k),
                Some("goals") if !put_goals => { out.push_str(&format!("{line}\n\n{}\n", render_goals(day))); put_goals = true; skip = Some("goals"); continue; }
                _ => {}
            }
        }
        // Inside a replaced section only items parse_day reads are dropped; any other line stays.
        let parsed = match (skip, item(line)) {
            (Some("top"), Some(it)) => todo_line(it).is_some_and(|t| !t.text.is_empty()),
            (Some("goals"), Some(it)) => goal_line(it).is_some(),
            _ => false,
        };
        if parsed || (skip.is_some() && line.trim().is_empty() && out.ends_with("\n\n")) { continue; }
        out.push_str(line);
        out.push('\n');
    }
    if !out.ends_with("\n\n") && !out.is_empty() { out.push('\n'); }
    if !put_top { out.push_str(&format!("## Top 3\n\n{}\n", render_top(day))); }
    if !put_goals && !day.goals.is_empty() { out.push_str(&format!("## Goals\n\n{}\n", render_goals(day))); } // no empty heading in a new day
    while out.ends_with("\n\n") { out.pop(); }
    out
}

pub(crate) fn day_path(date: &str) -> Result<(PathBuf, NaiveDate), String> {
    // Parsing the date also keeps the path inside today\.
    let d = NaiveDate::parse_from_str(date, "%Y-%m-%d").ok().filter(crate::notes::real).ok_or_else(|| format!("Bad date: {date}"))?;
    Ok((root().join("today").join(format!("{}.md", d.format("%Y-%m-%d"))), d))
}

#[tauri::command(async)]
pub fn read_day(date: String) -> Result<Day, String> {
    Ok(parse_day(&read(&day_path(&date)?.0)?))
}

/// `was` is the day as the page read it. When the file holds something else by now nothing is written, and the page puts its change into
/// that (src/lib/day-save.ts). Gives the day as the file holds it then. A phone is checked before (link/routes.rs), and sends none.
#[tauri::command(async)]
pub fn write_day(date: String, day: Day, was: Option<Day>) -> Result<Day, String> {
    let (p, d) = day_path(&date)?;
    save_day(&p, &d.format("%A %-d %B %Y").to_string(), &day, was)
}
fn save_day(p: &Path, title: &str, day: &Day, was: Option<Day>) -> Result<Day, String> {
    let _saving = saving();
    let now = read(p)?;
    if was.is_some_and(|w| w != parse_day(&now)) { return Err("Changed on disk. Reload to see it.".into()); }
    let new = render_day(&now, title, day);
    write_atomic(p, &new)?;
    Ok(parse_day(&new))
}

#[tauri::command(async)]
pub fn read_goals() -> Result<Vec<Goal>, String> {
    // Only read: a file made here before OneDrive has brought the real one would clash with it. The first change writes it.
    let p = root().join("goals.md");
    Ok(parse_goals(&if p.exists() { read(&p)? } else { GOALS_START.into() }))
}

// ---- Editing goals.md from the Today page. Every other line in the file stays as written. ----

fn goals_text() -> Result<(PathBuf, String), String> {
    let p = root().join("goals.md");
    let t = read(&p)?;
    Ok((p, if t.trim().is_empty() { GOALS_START.into() } else { t }))
}

/// The line of the goal called `name` (any case).
fn goal_at(lines: &[&str], name: &str) -> Option<usize> {
    lines.iter().position(|l| item(l).and_then(goal_line).is_some_and(|(n, _, _)| n.eq_ignore_ascii_case(name.trim())))
}

fn goal_text(name: &str, target: u32) -> Result<String, String> {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() { return Err("Give the goal a name".into()); }
    if name.chars().count() > 40 { return Err("Keep the name under 40 letters".into()); }
    if !(1..=999).contains(&target) { return Err("A target from 1 to 999".into()); }
    Ok(format!("- {name}: {target}"))
}

pub fn goal_add_in(text: &str, name: &str, target: u32) -> Result<String, String> {
    let line = goal_text(name, target)?;
    let mut v: Vec<&str> = text.lines().collect();
    if goal_at(&v, name).is_some() { return Err(format!("{} is already a goal", name.trim())); }
    let at = v.iter().rposition(|l| item(l).and_then(goal_line).is_some()).map_or(v.len(), |i| i + 1);
    v.insert(at, &line);
    Ok(v.join("\n") + "\n")
}

/// Renames a goal and sets its target, in place. No target: the one that stands there stays.
pub fn goal_set_in(text: &str, old: &str, name: &str, target: Option<u32>) -> Result<String, String> {
    let mut v: Vec<&str> = text.lines().collect();
    let i = goal_at(&v, old).ok_or("That goal is gone. Reload.")?;
    let line = goal_text(name, target.or_else(|| Some(goal_line(item(v[i])?)?.1)).unwrap_or(1))?;
    if !old.trim().eq_ignore_ascii_case(name.trim()) && goal_at(&v, name).is_some() { return Err(format!("{} is already a goal", name.trim())); }
    v[i] = &line;
    Ok(v.join("\n") + "\n")
}

pub fn goal_remove_in(text: &str, name: &str) -> Result<String, String> {
    let mut v: Vec<&str> = text.lines().collect();
    let i = goal_at(&v, name).ok_or("That goal is gone. Reload.")?;
    v.remove(i);
    Ok(v.join("\n") + "\n")
}

#[tauri::command(async)]
pub fn goals_add(name: String, target: u32) -> Result<(), String> {
    let _saving = crate::notes::saving();
    let (p, t) = goals_text()?;
    write_atomic(&p, &goal_add_in(&t, &name, target)?)
}

#[tauri::command(async)]
pub fn goals_set(old: String, name: String, target: Option<u32>) -> Result<(), String> {
    let _saving = crate::notes::saving();
    let (p, t) = goals_text()?;
    write_atomic(&p, &goal_set_in(&t, &old, &name, target)?)
}

/// Returns the bin key, for Undo.
#[tauri::command(async)]
pub fn goals_remove(name: String) -> Result<String, String> {
    let _saving = crate::notes::saving();
    let (p, t) = goals_text()?;
    crate::recycle::cut(&p, "deleted in Life OS daily goals", || write_atomic(&p, &goal_remove_in(&t, &name)?))
}

/// A quick note is an undated to-do, so the To-do page shows it.
#[tauri::command(async)]
pub fn append_inbox(text: String) -> Result<String, String> {
    crate::plan::plan_item_add("todo.md".into(), text.clone(), String::new())?;
    Ok(text.split_whitespace().collect::<Vec<_>>().join(" "))
}

/// Renames `from` to `to` only when nothing is there: Windows says no otherwise, so nothing is ever replaced.
pub(crate) fn claim(from: &Path, to: &Path) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    let wide = |p: &Path| {
        let mut w: Vec<u16> = p.as_os_str().encode_wide().map(|c| if c == u16::from(b'/') { u16::from(b'\\') } else { c }).collect();
        // Windows takes a path of 260 letters or more only in this form.
        if w.len() > 240 && w.get(1) == Some(&u16::from(b':')) { w = r"\\?\".encode_utf16().chain(w).collect(); }
        w.push(0);
        w
    };
    crate::previews::patient(|| if unsafe { windows_sys::Win32::Storage::FileSystem::MoveFileExW(wide(from).as_ptr(), wide(to).as_ptr(), 0) } != 0 { Ok(()) } else { Err(std::io::Error::last_os_error()) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_in_brackets_are_words() {
        let t = |s: &str| todo_line(s).map(|t| (t.text, t.done));
        assert_eq!([t("[10 min] Stretch"), t("[x] Tea"), t("[ ] [Dr] call"), t("[")], [Some(("[10 min] Stretch".into(), false)), Some(("Tea".into(), true)), Some(("[Dr] call".into(), false)), Some(("[".into(), false))]);
        assert_eq!([t("[~] maybe"), t("[ ]"), t("[x]")], [None, None, None]);
    }

    #[test]
    fn saves_wait_for_each_other_and_one_thread_may_nest() {
        let n = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0));
        let all: Vec<_> = (0..4).map(|_| {
            let n = n.clone();
            std::thread::spawn(move || for _ in 0..50 {
                let _one = saving();
                let was = n.load(std::sync::atomic::Ordering::SeqCst);
                drop(saving());
                std::thread::yield_now();
                n.store(was + 1, std::sync::atomic::Ordering::SeqCst); // lost if another thread got in
            })
        }).collect();
        for t in all { t.join().unwrap(); }
        assert_eq!(n.load(std::sync::atomic::Ordering::SeqCst), 200);
    }

    #[test]
    fn a_save_that_breaks_off_keeps_the_old_file_and_leaves_nothing() {
        let d = std::env::temp_dir().join(format!("life-os-whole-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let p = d.join("todo.md");
        write_atomic(&p, "old").unwrap();
        let full = write_whole::<()>(&p, |f| { f.write_all(b"ne").unwrap(); Err("There is not enough space on the disk".into()) });
        assert!(full.unwrap_err().contains("not enough space"));
        assert_eq!(fs::read_to_string(&p).unwrap(), "old");
        // A line that comes in from the phone while the words go to a slow disk stays.
        let late = write_whole(&p, |f| { fs::write(&p, "old and a line").unwrap(); f.write_all(b"new").map_err(|e| e.to_string()) });
        assert!(late.unwrap_err().contains("changed meanwhile"));
        assert_eq!(fs::read_to_string(&p).unwrap(), "old and a line");
        // A sync puts a new time on it and leaves the words: the save goes on.
        let touched = write_whole(&p, |f| { std::thread::sleep(Duration::from_millis(20)); fs::write(&p, "old and a line").unwrap(); f.write_all(b"newer").map_err(|e| e.to_string()) });
        assert!(touched.is_ok(), "{touched:?}");
        write_atomic(&p, "new").unwrap();
        assert_eq!(fs::read_to_string(&p).unwrap(), "new");
        assert_eq!(fs::read_dir(&d).unwrap().count(), 1, "no temp file stays");
    }

    #[test]
    fn a_day_that_changed_since_it_was_read_is_not_written_over() {
        let p = std::env::temp_dir().join(format!("life-os-day-{}.md", std::process::id()));
        let line = |text: &str, done| Todo { text: text.into(), done };
        let day = |top: Vec<Todo>| Day { top, goals: vec![] };
        let read_as = save_day(&p, "T", &day(vec![line("First", false)]), Some(Day::default())).unwrap();
        // The phone adds a line. Then Overview ticks "First" in the list it read before.
        fs::write(&p, "# T\n\n## Top 3\n- [ ] First\n- [ ] From the phone\n\n## Goals\n\nMy own words\n").unwrap();
        assert!(save_day(&p, "T", &day(vec![line("First", true)]), Some(read_as)).unwrap_err().starts_with("Changed on disk"));
        let now = parse_day(&fs::read_to_string(&p).unwrap());
        assert_eq!(now.top.len(), 2, "the line from the phone is still there");
        let both = day(vec![line("First", true), line("From the phone", false)]);
        assert_eq!(save_day(&p, "T", &both, Some(now)), Ok(both.clone()));
        assert!(fs::read_to_string(&p).unwrap().contains("My own words"));
        assert!(save_day(&p, "T", &both, None).is_ok(), "a phone is checked before");
    }

    #[test]
    fn a_file_that_came_from_the_other_computer_is_not_written_over() {
        let p = std::env::temp_dir().join(format!("life-os-came-{}.md", std::process::id()));
        fs::write(&p, "mine").unwrap();
        let since = mtime(&p);
        assert!(check_since(&p, Some(since)).is_ok() && check_since(&p, None).is_ok());
        let at = |ms: u64| fs::File::options().write(true).open(&p).unwrap().set_modified(std::time::UNIX_EPOCH + Duration::from_millis(ms)).unwrap();
        at(since + 2000);
        assert!(check_since(&p, Some(since)).is_err());
        at(since - 60_000); // saved there a minute before this one was read here, and OneDrive took its time
        assert!(check_since(&p, Some(since)).unwrap_err().starts_with("Changed on disk"));
        assert!(check_since(&p, Some(0)).is_err(), "there was none when the page was opened");
        fs::remove_file(&p).unwrap();
        assert!(check_since(&p, Some(since)).is_ok(), "gone: the words are written anew");
    }

    #[test]
    fn a_file_held_for_a_moment_is_still_read_and_saved() {
        use std::os::windows::fs::OpenOptionsExt;
        let p = std::env::temp_dir().join(format!("life-os-held-{}.md", std::process::id()));
        fs::write(&p, "mine").unwrap();
        let hold = || { let f = fs::OpenOptions::new().read(true).share_mode(0).open(&p).unwrap(); std::thread::spawn(move || { std::thread::sleep(Duration::from_millis(300)); drop(f); }) };
        let t = hold();
        assert_eq!(read(&p).unwrap(), "mine");
        t.join().unwrap();
        let t = hold();
        write_atomic(&p, "new").unwrap();
        t.join().unwrap();
        assert_eq!(fs::read_to_string(&p).unwrap(), "new");
        fs::remove_file(&p).unwrap();
    }

    #[test]
    fn a_refused_or_hung_save_lock_stops_nobody() {
        // An event has the name already, so Windows refuses a lock with it.
        let name = format!("Local\\LifeOSDesktop-test-{}", std::process::id());
        let wide: Vec<u16> = name.encode_utf16().chain([0]).collect();
        assert!(!unsafe { windows_sys::Win32::System::Threading::CreateEventW(std::ptr::null(), 0, 0, wide.as_ptr()) }.is_null());
        let lock = lock_named(&name) as usize;
        assert!(lock != 0);
        let other = move || std::thread::spawn(move || take(lock as _, 50).is_some()).join().unwrap();
        let held = take(lock as _, 50);
        assert!(held.is_some() && take(lock as _, 50).is_some(), "the thread that holds it may take it again");
        assert!(!other(), "gives up after the wait");
        drop(held);
        assert!(other());
    }

    fn sample() -> Day {
        Day {
            top: vec![Todo { text: "Send the report".into(), done: false }, Todo { text: "Call the plumber".into(), done: true }],
            goals: vec![Goal { name: "Water".into(), done: 5, target: 8 }, Goal { name: "Workout".into(), done: 0, target: 1 }],
        }
    }

    #[test]
    fn goals_are_added_renamed_and_removed_in_place() {
        let t = "# Daily goals\n\nA note of mine.\n\n- Water: 8\n- Read: 1\n\nMore notes.\n";
        let t = goal_add_in(t, "  Walk   outside ", 2).unwrap();
        assert_eq!(t, "# Daily goals\n\nA note of mine.\n\n- Water: 8\n- Read: 1\n- Walk outside: 2\n\nMore notes.\n");
        assert!(goal_add_in(&t, "water", 3).is_err(), "names are unique, any case");
        assert!(goal_add_in(&t, "", 3).is_err() && goal_add_in(&t, "X", 0).is_err());
        let t = goal_set_in(&t, "WATER", "Water", Some(10)).unwrap();
        assert_eq!(goal_set_in(&t, "Water", "Water", None).unwrap(), t, "a new name brings no old target along");
        assert!(t.contains("- Water: 10\n- Read: 1"));
        assert!(goal_set_in(&t, "Read", "Water", Some(1)).is_err(), "no rename onto another goal");
        let t = goal_remove_in(&t, "read").unwrap();
        assert_eq!(parse_goals(&t).iter().map(|g| g.name.as_str()).collect::<Vec<_>>(), ["Water", "Walk outside"]);
        assert!(t.contains("A note of mine.") && t.contains("More notes."));
        assert!(goal_remove_in(&t, "read").is_err());
        assert_eq!(goal_add_in("", "Water", 8).unwrap(), "- Water: 8\n");
    }

    #[test]
    fn round_trip_new_file() {
        let text = render_day("", "Thursday 17 December 2026", &sample());
        assert!(text.starts_with("# Thursday 17 December 2026\n\n## Top 3\n\n- [ ] Send the report\n- [x] Call the plumber\n"));
        assert!(text.contains("## Goals\n\n- Water: 5/8\n- Workout: 0/1"));
        assert_eq!(parse_day(&text), sample());
    }

    #[test]
    fn write_keeps_hand_edits() {
        let hand = "# My day\n\nSlept badly.\n\n## Goals\n\n- Water: 1/8\n\n## Top 3\n\n* [X] Old\n- plain item\n\nA hand note.\n\n## Notes\n\n- keep me\n";
        let got = parse_day(hand);
        assert_eq!(got.top, vec![Todo { text: "Old".into(), done: true }, Todo { text: "plain item".into(), done: false }]);
        assert_eq!(got.goals, vec![Goal { name: "Water".into(), done: 1, target: 8 }]);
        let text = render_day(hand, "x", &sample());
        assert!(text.contains("Slept badly."));
        assert!(text.contains("## Notes\n\n- keep me"));
        assert!(text.contains("- [x] Call the plumber\n\nA hand note.\n\n## Notes"), "{text}");
        assert!(!text.contains("Old"));
        assert_eq!(parse_day(&text), sample());
        // Writing twice changes nothing.
        assert_eq!(render_day(&text, "x", &sample()), text);
    }

    #[test]
    fn a_list_that_stands_twice_does_not_grow_with_each_save() {
        let two = "# Day\n\n## Top 3\n\n- [ ] One\n\n## Top 3\n\n- [x] Two\n\nBy hand.\n\n## Goals\n\n- Water: 1/8\n\n## Goals\n\n- Read: 1/1\n";
        let day = parse_day(two);
        assert_eq!((day.top.len(), day.goals.len()), (2, 2));
        let new = render_day(two, "x", &day);
        assert!(parse_day(&new) == day && new.contains("By hand."), "{new}");
        assert_eq!(render_day(&new, "x", &day), new);
    }

    #[test]
    fn goals_file() {
        let g = parse_goals("# Daily goals\n\nSome text: here\n- Water: 8\n- **Read**: 1\n- Bad: lots\n- Zero: 0\n");
        assert_eq!(g.iter().map(|g| (g.name.as_str(), g.target)).collect::<Vec<_>>(), vec![("Water", 8), ("Read", 1), ("Zero", 1)]);
        assert_eq!(parse_goals(GOALS_START).len(), 3);
    }

    #[test]
    fn read_errors_are_not_empty() {
        let dir = std::env::temp_dir().join(format!("life-os-notes-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        assert_eq!(read(&dir.join("missing.md")), Ok(String::new()));
        let bad = dir.join("bad.md");
        fs::write(&bad, [0xff, 0xfe, 0x00, 0xd8]).unwrap();
        assert!(read(&bad).is_err());
        assert!(read(&dir).is_err()); // a folder, like a locked file, is an error, not empty
        let _ = fs::remove_file(&bad);
    }

    #[test]
    fn headings_match_exactly_and_odd_items_stay() {
        let hand = "## Topics\n\n- [ ] not a todo\n\n## Goals for 2027\n\n- Run: 1/1\n\n## Top 3\n\n- [ ] Real\n- [~] maybe\n\n## Goals\n\n- Water: 1/8\n- Meditate\n";
        let got = parse_day(hand);
        assert_eq!(got.top, vec![Todo { text: "Real".into(), done: false }]);
        assert_eq!(got.goals, vec![Goal { name: "Water".into(), done: 1, target: 8 }]);
        let text = render_day(hand, "x", &sample());
        for keep in ["- [ ] not a todo", "- Run: 1/1", "- [~] maybe", "- Meditate"] { assert!(text.contains(keep), "{keep} lost:\n{text}"); }
        assert!(!text.contains("Real") && !text.contains("Water: 1/8"));
        assert_eq!(parse_day(&text), sample());
    }

    #[test]
    fn bad_dates_rejected() {
        assert!(day_path("../../x").is_err());
        assert!(day_path("2026-12-17").is_ok());
    }

    fn place(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("life-os-save-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    /// Another program holds the file for longer than a save waits: it says so, nothing changes, and later it works.
    #[test]
    fn a_held_file_is_never_wiped() {
        use std::os::windows::fs::OpenOptionsExt;
        let p = place("held").join("todo.md");
        fs::write(&p, "- [ ] old\n").unwrap();
        let hold = fs::OpenOptions::new().read(true).share_mode(0).open(&p).unwrap();
        let from = std::time::Instant::now();
        assert!(read(&p).is_err() && listed::<Vec<String>>(&p).is_err(), "never an empty text");
        assert!(write_atomic(&p, "new").is_err() && from.elapsed() < Duration::from_secs(5));
        drop(hold);
        assert_eq!((read(&p).unwrap().as_str(), fs::read_dir(p.parent().unwrap()).unwrap().count()), ("- [ ] old\n", 1));
        write_atomic(&p, "new").unwrap();
        assert_eq!(read(&p).unwrap(), "new");
    }

    #[test]
    fn a_folder_or_a_read_only_file_in_the_way_is_said() {
        let d = place("way");
        fs::create_dir_all(d.join("a.md/in")).unwrap();
        assert!(write_atomic(&d.join("a.md"), "x").unwrap_err().contains("A folder has its name"));
        assert!(d.join("a.md/in").is_dir());
        let p = d.join("b.md");
        fs::write(&p, "old").unwrap();
        let mut may = fs::metadata(&p).unwrap().permissions();
        may.set_readonly(true);
        fs::set_permissions(&p, may.clone()).unwrap();
        // Newer Windows may go over such a file, an older one says no. Never half a file, and the no tells what to do.
        match write_atomic(&p, "new") { Ok(()) => assert_eq!(read(&p).unwrap(), "new"), Err(e) => assert!(e.contains("read-only") && read(&p).unwrap() == "old", "{e}") }
        #[allow(clippy::permissions_set_readonly_false)]
        may.set_readonly(false);
        let _ = fs::set_permissions(&p, may);
        assert_eq!(fs::read_dir(&d).unwrap().count(), 2, "no half file stays");
    }

    /// The other computer's file arrives between the read and the save: the save says no. The same words with a new time are no change.
    #[test]
    fn a_file_that_came_after_the_read_stays() {
        let p = place("between").join("a.md");
        let other = |t: &str, n: u64| { fs::write(&p, t).unwrap(); fs::File::options().write(true).open(&p).unwrap().set_modified(std::time::SystemTime::now() + Duration::from_secs(n)).unwrap(); };
        other("one", 1);
        let _saving = saving();
        let t = read(&p).unwrap();
        other("one and more", 2);
        assert!(write_atomic(&p, &format!("{t} two")).unwrap_err().contains("changed meanwhile"));
        assert_eq!(read(&p).unwrap(), "one and more");
        other("one and more", 3);
        write_atomic(&p, "two").unwrap();
        read(&p).unwrap();
        for t in ["three", "four"] { write_atomic(&p, t).unwrap(); }
        assert_eq!(read(&p).unwrap(), "four");
    }

    #[test]
    fn a_folder_that_went_away_is_not_made_anew() {
        let d = place("gone").join("Life OS");
        assert!(folder_is_there(&d.join("a.md"), &d).is_ok(), "the first start makes it");
        fs::create_dir_all(&d).unwrap();
        assert!(folder_is_there(&d.join("a.md"), &d).is_ok());
        fs::remove_dir(&d).unwrap();
        assert!(folder_is_there(&d.join("a.md"), &d).unwrap_err().contains("not there"));
    }

    /// The window and the background process add to one file at the same time: this test starts itself twice more.
    #[test]
    fn two_programs_lose_no_line() {
        const WHO: &str = "LIFEOS_SAVE_TEST";
        let add = |p: &Path, who: &str| for n in 0..40 {
            let _saving = saving();
            let t = read(p).unwrap();
            write_atomic(p, &format!("{t}- {who} {n}\n")).unwrap();
        };
        if let Some(v) = std::env::var_os(WHO) { let v = v.to_string_lossy().into_owned(); let (who, p) = v.split_once('|').unwrap(); return add(Path::new(p), who); }
        let p = place("two").join("a.md");
        let kids: Vec<_> = ["b", "c"].map(|who| std::process::Command::new(std::env::current_exe().unwrap()).args(["--exact", "notes::tests::two_programs_lose_no_line"])
            .env(WHO, format!("{who}|{}", p.display())).stdout(std::process::Stdio::null()).spawn().unwrap()).into();
        add(&p, "a");
        for mut k in kids { assert!(k.wait().unwrap().success()); }
        let t = read(&p).unwrap();
        for who in ["a", "b", "c"] { for n in 0..40 { assert!(t.lines().any(|l| l == format!("- {who} {n}")), "{who} {n} is lost"); } }
        assert_eq!(t.lines().count(), 120);
    }

    #[test]
    fn saves_of_one_file_do_not_share_a_temp_file() {
        let dir = std::env::temp_dir().join(format!("life-os-atomic-{}", std::process::id()));
        let p = dir.join("a.md");
        let hs: Vec<_> = (0..8).map(|i| { let p = p.clone(); std::thread::spawn(move || write_atomic(&p, &format!("text {i}\n"))) }).collect();
        for h in hs { h.join().unwrap().unwrap(); }
        assert!(read(&p).unwrap().starts_with("text "));
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1, "no temp file stays");
    }
}

/// For fuzz.rs: what this module does with the text of a file.
#[cfg(test)]
pub(crate) fn shake(g: &mut crate::fuzz::Gen, t: &str) {
    g.run("parse_goals", || drop(parse_goals(t)));
    let day = g.run("parse_day", || parse_day(t)).unwrap_or_default();
    let (w, x) = (g.word(), g.word());
    let again = g.edit("render_day", t, 0, || Ok(render_day(t, "Title", &day)));
    // The page sends back what it got: the day it reads then must be the same one.
    if parse_day(&again).top != day.top { g.bad.push(format!("render_day changes the top 3 of {:?}", &t.chars().take(60).collect::<String>())); }
    g.edit("render_day other", t, day.top.len() + day.goals.len(), || Ok(render_day(t, "Title", &Day { top: vec![Todo { text: w.clone(), done: true }], goals: vec![] })));
    g.edit("goal_add", t, 0, || goal_add_in(t, &w, u32::MAX));
    g.edit("goal_set", t, 1, || goal_set_in(t, &x, &w, Some(0)));
    g.edit("goal_remove", t, 1, || goal_remove_in(t, &x));
    if let Some(d) = parse_goals(t).first() { g.edit("goal_set own", t, 1, || goal_set_in(t, &d.name, &w, None)); g.edit("goal_remove own", t, 1, || goal_remove_in(t, &d.name)); }
    g.same("esc", &unesc(&esc(t)), t);
    g.run("day_path", || drop(day_path(&w)));
}
