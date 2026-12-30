//! Settings > General: a backup of the Life OS folder as one zip in a folder you pick, made once a day by itself, and a health check that
//! finds OneDrive conflict copies, files that can't be read and leftover temp files. Fixes go through the bin.

use crate::library::{text, trash_move};
use crate::notes::{ms, root};
use serde::Serialize;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

type R<T> = Result<T, String>;

const NAME: &str = "Life OS backup ";

/// Every file under `dir`, folders first walked in name order. A folder that cannot be read stops it: a backup without it
/// must not look whole.
fn files(dir: &Path, out: &mut Vec<PathBuf>) -> R<()> {
    let mut kids = fs::read_dir(dir).and_then(|r| r.map(|e| Ok(e?.path())).collect::<std::io::Result<Vec<_>>>()).map_err(|e| format!("Could not read the folder {}: {e}", dir.display()))?;
    kids.sort();
    for p in kids {
        if p.is_dir() { files(&p, out)?; } else if p.is_file() { out.push(p); }
    }
    Ok(())
}

/// A save's own temp file (`notes::write_atomic` and friends): `<name>.<pid>.<n>.tmp`, `.json.tmp`, `.part`.
fn is_temp(name: &str) -> bool { name.ends_with(".tmp") || name.ends_with(".part") }

// ---- Backup ----

#[derive(Serialize, Debug, PartialEq)]
pub struct Backup { pub path: String, pub size: u64, pub at: u64, pub files: usize }

/// Without the folder there is nothing to copy or check, and "0 files, all good" would be a lie.
fn there(root: &Path) -> R<()> { if root.is_dir() { Ok(()) } else { Err(format!("The Life OS folder is not there. {} {}", crate::homedir::why_gone(root), root.display())) } }

/// When a file was last changed, on this computer's clock, as a zip keeps it: to two seconds, from 1980 on.
fn stamp_of(f: &fs::File) -> Option<zip::DateTime> {
    use chrono::{Datelike, Timelike};
    let t = chrono::DateTime::<chrono::Local>::from(f.metadata().ok()?.modified().ok()?);
    zip::DateTime::from_date_and_time(t.year().try_into().ok()?, t.month() as u8, t.day() as u8, t.hour() as u8, t.minute() as u8, t.second() as u8).ok()
}

/// Zips `root` into `<dir>\Life OS backup <stamp>.zip`, which has its name only once it is whole.
pub fn backup_in(root: &Path, dir: &Path, stamp: &str) -> R<Backup> {
    if !dir.is_absolute() { return Err("Pick a whole folder path, like D:\\Backups".into()); }
    if dir.starts_with(root) { return Err("Pick a folder outside the Life OS folder".into()); }
    there(root)?;
    fs::create_dir_all(dir).map_err(|e| format!("Could not make {}: {e}", dir.display()))?;
    let out = crate::library::free_name(dir, &format!("{NAME}{stamp}.zip"));
    let mut all = vec![];
    files(root, &mut all)?;
    let n = crate::notes::write_whole(&out, |to| {
        let mut z = zip::ZipWriter::new(to);
        let opts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        let mut n = 0;
        for f in all.iter().filter(|f| !f.file_name().is_some_and(|n| is_temp(&n.to_string_lossy()))) {
            let name = text(f.strip_prefix(root).map_err(|e| e.to_string())?);
            let mut bytes = vec![];
            let at = fs::File::open(f).and_then(|mut h| { let at = stamp_of(&h); h.read_to_end(&mut bytes).map(|_| at) }).map_err(|e| format!("Could not read {name}: {e}"))?;
            z.start_file(name, opts.last_modified_time(at.unwrap_or_default())).map_err(|e| e.to_string())?;
            z.write_all(&bytes).map_err(|e| e.to_string())?;
            n += 1;
        }
        z.finish().map_err(|e| e.to_string())?;
        Ok(n)
    })?;
    let md = fs::metadata(&out).map_err(|e| e.to_string())?;
    Ok(Backup { path: text(&out), size: md.len(), at: md.modified().map_or(0, ms), files: n })
}

/// The newest backup in `dir`, if any.
pub fn last_in(dir: &Path) -> Option<Backup> { made_in(dir).max_by_key(|b| b.at) }

fn made_in(dir: &Path) -> impl Iterator<Item = Backup> {
    fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| {
        let n = e.file_name().to_string_lossy().into_owned();
        let md = e.metadata().ok().filter(|m| m.is_file())?;
        (n.starts_with(NAME) && n.ends_with(".zip")).then(|| Backup { path: text(&e.path()), size: md.len(), at: md.modified().map_or(0, ms), files: 0 })
    })
}

/// Where backups go until you pick a folder: next to OneDrive, not in it, so one sync slip can't take both.
fn default_dir() -> PathBuf { PathBuf::from(std::env::var("USERPROFILE").unwrap_or_default()).join("Life OS Desktop backups") }

fn dir_or_default(dir: Option<String>) -> PathBuf { dir.filter(|d| !d.trim().is_empty()).map(PathBuf::from).unwrap_or_else(default_dir) }

#[derive(Serialize)]
pub struct BackupInfo {
    pub dir: String,
    pub last: Option<Backup>,
    /// Since when the one of the day does not work, 0 while it does, and why.
    pub failed: u64,
    pub why: String,
}

#[tauri::command(async)]
pub fn backup_info(dir: Option<String>) -> BackupInfo {
    let d = dir_or_default(dir);
    let day = Daily::read(&daily_path());
    BackupInfo { last: last_in(&d), dir: d.to_string_lossy().into_owned(), failed: day.failed, why: day.why }
}

#[tauri::command(async)]
pub fn backup_now(dir: Option<String>) -> R<Backup> {
    let b = backup_in(&root(), &dir_or_default(dir), &chrono::Local::now().format("%Y-%m-%d %H%M").to_string())?;
    Daily { failed: 0, why: String::new(), ..Daily::read(&daily_path()) }.write(&daily_path());
    Ok(b)
}

/// The Windows folder picker, over the window. None when you cancel.
#[tauri::command(async)]
pub fn backup_pick(window: tauri::WebviewWindow) -> R<Option<String>> {
    let got = crate::picker::pick(&window, crate::picker::Pick { folders: true, many: false, title: "Where should backups go?", types: &[] })?;
    Ok(got.into_iter().next().map(|p| p.to_string_lossy().into_owned()))
}

// ---- The backup of the day, in the background process ----

/// The end of a name that Life OS gave by itself. Only such a file is ever deleted: one made by hand has another end and stays.
const AUTO: &str = " auto.zip";
/// Under this much free room there is none.
const ROOM: u64 = 5 << 30;
/// Nobody saves for this long: no half of two changes gets in.
const QUIET: Duration = Duration::from_secs(600);

/// What the last days brought, in `LifeOSDesktop\backup.json` on this PC.
#[derive(Serialize, serde::Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
struct Daily {
    /// The day of the last try that is done with: a backup, or nothing new to keep.
    done: String,
    /// The first try in a row that did not work, 0 when the last one did, and why.
    failed: u64,
    why: String,
    /// It was said that the disk is full, and there was no room since.
    said_full: bool,
}

fn daily_path() -> PathBuf { PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join(r"LifeOSDesktop\backup.json") }

impl Daily {
    fn read(p: &Path) -> Daily { fs::read(p).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }
    fn write(&self, p: &Path) { let _ = crate::notes::write_atomic(p, &serde_json::to_string_pretty(self).unwrap_or_default()); }
    fn fail(&mut self, now: SystemTime, why: String) {
        if self.failed == 0 { self.failed = ms(now) as u64; }
        self.why = why;
    }
}

/// How much there is, and when something was last saved, moved or deleted: a folder changes too when a file in it goes.
fn state_of(root: &Path) -> R<(u64, SystemTime)> {
    fn look(dir: &Path, size: &mut u64, last: &mut SystemTime) -> std::io::Result<()> {
        *last = (*last).max(fs::metadata(dir)?.modified()?);
        for e in fs::read_dir(dir)? {
            let e = e?;
            let md = e.metadata()?;
            if md.is_dir() { look(&e.path(), size, last)?; } else { *size += md.len(); *last = (*last).max(md.modified()?); }
        }
        Ok(())
    }
    let (mut size, mut last) = (0, SystemTime::UNIX_EPOCH);
    look(root, &mut size, &mut last).map_err(|e| format!("Could not read the folder {}: {e}", root.display()))?;
    Ok((size, last))
}

/// The files in `dir` that Life OS made by itself, newest first, with their day.
fn own_in(dir: &Path) -> Vec<(chrono::NaiveDateTime, PathBuf)> {
    let mut all: Vec<_> = fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| {
        let n = e.file_name().to_string_lossy().into_owned();
        let at = chrono::NaiveDateTime::parse_from_str(n.strip_prefix(NAME)?.strip_suffix(AUTO)?, "%Y-%m-%d %H%M").ok()?;
        e.file_type().ok()?.is_file().then(|| (at, e.path()))
    }).collect();
    all.sort_by(|a, b| b.cmp(a));
    all
}

/// Which of them go: the newest of each of 7 days stay, then the newest of each of the 4 weeks before.
fn too_many(own: &[(chrono::NaiveDateTime, PathBuf)]) -> Vec<PathBuf> {
    use chrono::Datelike;
    let (mut days, mut weeks, mut out) = (vec![], vec![], vec![]);
    for (at, p) in own {
        let (day, week) = (at.date(), at.date().iso_week());
        if days.contains(&day) { out.push(p.clone()); }
        else if days.len() < 7 { days.push(day); }
        else if weeks.len() < 4 && !weeks.contains(&week) { weeks.push(week); }
        else { out.push(p.clone()); }
    }
    out
}

/// One look: makes the backup of the day when it is time. `free`: the room on the disk of `dir`. True when the disk is full and that is news.
fn daily_in(root: &Path, dir: &Path, at: chrono::NaiveDateTime, now: SystemTime, free: Option<u64>, d: &mut Daily) -> bool {
    let day = at.format("%Y-%m-%d").to_string();
    if d.done == day { return false; }
    let (size, last) = match there(root).and_then(|()| state_of(root)) { Ok(s) => s, Err(e) => { d.fail(now, e); return false; } };
    // A clock that was set back must not stop it for good.
    if now.duration_since(last).is_ok_and(|q| q < QUIET) { return false; }
    let before = made_in(dir).map(|b| b.at).filter(|at| *at <= ms(now)).max(); // one from a clock that ran ahead says nothing
    if before.is_some_and(|b| b >= ms(last)) { *d = Daily { done: day, ..Daily::default() }; return false; }
    if free.is_some_and(|f| f < ROOM + size) {
        d.fail(now, "The disk has too little room, so there is no new backup.".into());
        return !std::mem::replace(&mut d.said_full, true);
    }
    match backup_in(root, dir, &format!("{} auto", at.format("%Y-%m-%d %H%M"))) {
        Ok(_) => {
            *d = Daily { done: day, ..Daily::default() };
            let mut own = own_in(dir);
            own.retain(|o| o.0 <= at); // a clock that was set back finds later ones: they stay, and so does the one just made
            for p in too_many(&own) { let _ = fs::remove_file(p); }
        }
        Err(e) => d.fail(now, e),
    }
    false
}

/// The laptop has the charger, or it is a PC without a battery.
fn powered() -> bool {
    use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    let mut s: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
    unsafe { GetSystemPowerStatus(&mut s) == 0 || s.ACLineStatus != 0 }
}

/// Looks every ten minutes, on a thread that lets everything else go first.
pub fn start() {
    std::thread::spawn(|| {
        crate::review::calm();
        loop {
            std::thread::sleep(QUIET);
            if !powered() || crate::dictation::talking() { continue; }
            let at = chrono::Local::now().naive_local();
            let was = Daily::read(&daily_path());
            if was.done == at.format("%Y-%m-%d").to_string() { continue; }
            let dir = dir_or_default(crate::settings::read()["backup_dir"].as_str().map(String::from));
            // The disk of a folder that is not made yet is the one of the folder above it.
            let free = dir.ancestors().find(|d| d.is_dir()).and_then(crate::pc::files::free);
            let mut d = was.clone();
            if daily_in(&root(), &dir, at, SystemTime::now(), free, &mut d) {
                crate::pill::note(crate::pill::Note { line: "Make some room on the disk".into(), open: crate::pill::Open::Page("/settings".into()), ..crate::pill::Note::new(crate::pill::Kind::Script, "backup", "No backup today") });
            }
            if d != was { d.write(&daily_path()); }
        }
    });
}

// ---- Health check ----

#[derive(Serialize, Debug, PartialEq)]
pub struct Issue {
    /// `conflict`, `temp` or `unreadable`.
    pub kind: &'static str,
    /// Under the Life OS folder, with `/`.
    pub path: String,
    /// For a conflict copy: the file it is a copy of.
    pub main: String,
    pub why: String,
    pub size: u64,
    pub at: u64,
    /// For a conflict copy, both texts (the start of each), so you can choose without opening them.
    pub text: String,
    pub main_text: String,
}

/// `todo-DESKTOP-AB12.md` next to `todo.md` is a OneDrive conflict copy: returns `todo.md`.
fn conflict_of(p: &Path) -> Option<PathBuf> {
    let name = p.file_name()?.to_string_lossy().into_owned();
    let (stem, ext) = name.rsplit_once('.').map_or((name.as_str(), ""), |(s, e)| (s, e));
    stem.match_indices('-').map(|(i, _)| i).find_map(|i| {
        let (base, pc) = (&stem[..i], &stem[i + 1..]);
        // Short ones are words of the name itself, as in `Game-PS5`, but for the name of this PC.
        let long = pc.len() >= 5 || std::env::var("COMPUTERNAME").is_ok_and(|n| n.eq_ignore_ascii_case(pc));
        let pc_like = long && pc.chars().any(|c| c.is_ascii_uppercase()) && pc.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-');
        let main = p.with_file_name(if ext.is_empty() { base.to_string() } else { format!("{base}.{ext}") });
        (pc_like && !base.is_empty() && main.is_file()).then_some(main)
    })
}

fn start_of(p: &Path) -> String { fs::read_to_string(p).map(|t| t.chars().take(4000).collect()).unwrap_or_default() }

/// What is wrong in the Life OS folder. `now` decides when a temp file is old (an hour) rather than a save in flight.
pub fn check_in(root: &Path, now: SystemTime) -> Vec<Issue> {
    let mut all = vec![];
    let _ = files(root, &mut all); // what can be read is still checked
    let rel = |p: &Path| text(p.strip_prefix(root).unwrap_or(p));
    // Documents keeps its own: a second key or card from OneDrive may be the only way to a paper (documents/mod.rs).
    all.iter().filter(|p| !crate::documents::owns(p.strip_prefix(root).unwrap_or(p))).filter_map(|p| {
        let md = fs::metadata(p).ok()?;
        let at = md.modified().ok()?;
        let name = p.file_name()?.to_string_lossy().into_owned();
        let base = Issue { kind: "", path: rel(p), main: String::new(), why: String::new(), size: md.len(), at: ms(at), text: String::new(), main_text: String::new() };
        if is_temp(&name) {
            let old = now.duration_since(at).unwrap_or_default() > Duration::from_secs(3600);
            return old.then(|| Issue { kind: "temp", why: "Left over from a save that did not finish. The real file is next to it.".into(), ..base });
        }
        // Two versions of a calendar show as one, and the calendar makes one file of them (calendar/own.rs): to pick one here would lose events.
        if let Some(main) = conflict_of(p).filter(|_| !base.path.starts_with("calendar/")) {
            return Some(Issue { kind: "conflict", main: rel(&main), why: "OneDrive made this copy when two PCs changed the file at once.".into(), text: start_of(p), main_text: start_of(&main), ..base });
        }
        // Only text is read: reading a picture would make OneDrive download every cloud-only file.
        if ![".md", ".json", ".txt"].iter().any(|e| name.ends_with(e)) { return None; }
        match fs::read(p) {
            Err(e) => Some(Issue { kind: "unreadable", why: format!("Can't be read: {e}"), ..base }),
            Ok(b) if std::str::from_utf8(&b).is_err() => Some(Issue { kind: "unreadable", why: "Not plain text, so the app skips it.".into(), ..base }),
            Ok(b) if name.ends_with(".json") && serde_json::from_slice::<serde_json::Value>(&b).is_err() => Some(Issue { kind: "unreadable", why: "This file is damaged, so the app can't read it. OneDrive keeps older versions of it.".into(), ..base }),
            _ => None,
        }
    }).collect()
}

/// Fixes one issue: `bin` moves the file to the bin; `use` keeps a conflict copy: the main file goes to the bin and the copy takes its name.
pub fn fix_in(od: &Path, root: &Path, path: &str, how: &str, day: &str, time: &str) -> R<()> {
    let _saving = crate::notes::saving();
    let p = root.join(path);
    if p.components().any(|c| matches!(c, std::path::Component::ParentDir)) || !p.is_file() { return Err("That file is gone. Check again.".into()); }
    if crate::documents::owns(Path::new(path)) { return Err("That belongs to Documents. It stays where it is.".into()); }
    match how {
        "bin" => trash_move(od, root, &p, day, time, "health check in Life OS").map(|_| ()),
        "use" => {
            let main = conflict_of(&p).ok_or("That is not a conflict copy")?;
            let kept = trash_move(od, root, &main, day, time, "replaced by its conflict copy in Life OS")?;
            fs::rename(&p, &main).map_err(|e| {
                let _ = crate::recycle::restore_in(od, &kept, day, time); // the page needs a file with that name
                format!("Could not rename it: {e}")
            })
        }
        _ => Err("Unknown fix".into()),
    }
}

#[tauri::command(async)]
pub fn health_check() -> R<Vec<Issue>> { there(&root())?; Ok(check_in(&root(), SystemTime::now())) }

#[tauri::command(async)]
pub fn health_fix(path: String, how: String) -> R<()> {
    let now = chrono::Local::now();
    fix_in(&crate::library::onedrive(), &root(), &path, &how, &now.format("%Y-%m-%d").to_string(), &now.format("%H:%M").to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("life-os-health-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn a_backup_holds_every_file_but_temp_ones() {
        let d = tmp("backup");
        let root = d.join("OneDrive/01_Personal/Life OS");
        fs::create_dir_all(root.join("notes")).unwrap();
        fs::write(root.join("todo.md"), "# To-do\n").unwrap();
        fs::write(root.join("notes/a.md"), "hi").unwrap();
        fs::write(root.join("todo.md.1.2.tmp"), "half").unwrap();
        assert!(backup_in(&root, &root.join("b"), "x").is_err(), "not inside the folder it backs up");
        assert!(backup_in(&root, Path::new("rel"), "x").is_err());
        assert!(backup_in(&d.join("Gone"), &d.join("Backups"), "x").is_err() && !d.join("Backups").exists(), "no empty backup of a folder that is not there");
        let b = backup_in(&root, &d.join("Backups"), "2026-12-21 2200").unwrap();
        assert!(b.path.ends_with("Life OS backup 2026-12-21 2200.zip") && b.files == 2 && b.size > 0);
        let mut z = zip::ZipArchive::new(fs::File::open(&b.path).unwrap()).unwrap();
        let mut names: Vec<String> = (0..z.len()).map(|i| z.by_index(i).unwrap().name().unwrap().to_string()).collect();
        names.sort();
        assert_eq!(names, ["notes/a.md", "todo.md"]);
        let again = backup_in(&root, &d.join("Backups"), "2026-12-21 2200").unwrap();
        assert!(again.path.ends_with("2200 (2).zip"), "never over an old backup");
        assert!(last_in(&d.join("Backups")).is_some());
        assert!(last_in(&d.join("none")).is_none());
    }

    /// The backup comes back: every byte and every day of all the sample files, unpacked into an empty folder.
    #[test]
    fn a_backup_unpacks_to_the_same_files() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/sample");
        let d = tmp("back");
        let b = backup_in(&root, &d, "2026-12-23 0300").unwrap();
        let back = d.join("back");
        zip::ZipArchive::new(fs::File::open(&b.path).unwrap()).unwrap().extract(&back).unwrap();
        let (mut had, mut got) = (vec![], vec![]);
        files(&root, &mut had).unwrap();
        files(&back, &mut got).unwrap();
        let under = |v: &[PathBuf], r: &Path| v.iter().map(|p| text(p.strip_prefix(r).unwrap())).collect::<Vec<_>>();
        assert_eq!(under(&had, &root), under(&got, &back));
        assert!(had.len() > 100 && b.files == had.len());
        let mut z = zip::ZipArchive::new(fs::File::open(&b.path).unwrap()).unwrap();
        for (a, b) in had.iter().zip(&got) {
            assert!(fs::read(a).unwrap() == fs::read(b).unwrap(), "{}", a.display());
            let kept = z.by_name(&text(a.strip_prefix(&root).unwrap())).unwrap().last_modified();
            assert_eq!(kept, stamp_of(&fs::File::open(a).unwrap()), "{}", a.display());
        }
    }

    #[test]
    fn a_backup_with_a_missing_folder_is_no_backup() {
        let d = tmp("missing");
        assert!(backup_in(&d.join("not here"), &d.join("Backups"), "x").is_err());
        assert!(last_in(&d.join("Backups")).is_none(), "and nothing that looks like one is left");
    }

    fn at(day: &str) -> chrono::NaiveDateTime { chrono::NaiveDateTime::parse_from_str(&format!("{day} 0300"), "%Y-%m-%d %H%M").unwrap() }

    /// A backup by itself: once a day, not while he works, not without news, not on a full disk. One made by hand never goes.
    #[test]
    fn the_backup_of_the_day() {
        let d = tmp("daily");
        let (root, dir) = (d.join("Life OS"), d.join("Backups"));
        fs::create_dir_all(root.join("notes")).unwrap();
        fs::create_dir_all(&dir).unwrap();
        fs::write(root.join("notes/a.md"), "hi").unwrap();
        let (mut s, later, lots) = (Daily::default(), SystemTime::now() + Duration::from_secs(700), Some(100 << 30));
        assert!(!daily_in(&root, &dir, at("2026-12-01"), SystemTime::now(), lots, &mut s) && own_in(&dir).is_empty(), "he works");
        assert!(daily_in(&root, &dir, at("2026-12-01"), later, Some(1 << 30), &mut s), "a full disk is said");
        assert!(!daily_in(&root, &dir, at("2026-12-01"), later, Some(1 << 30), &mut s) && s.failed == ms(later) as u64, "once, and since then");
        daily_in(&root, &dir, at("2026-12-02"), later + QUIET, Some(1 << 30), &mut s);
        assert!(s.failed == ms(later) as u64 && own_in(&dir).is_empty());
        daily_in(&root, &dir, at("2026-12-03"), later, lots, &mut s);
        assert!(own_in(&dir).len() == 1 && s == Daily { done: "2026-12-03".into(), ..Daily::default() });
        daily_in(&root, &dir, at("2026-12-04"), later, lots, &mut s);
        assert!(own_in(&dir).len() == 1 && s.done == "2026-12-04", "nothing is new");
        daily_in(&d.join("Gone"), &dir, at("2026-12-05"), later, lots, &mut s);
        assert_eq!(s.failed, ms(later) as u64);
        assert_eq!(Daily::read(&d.join("none.json")), Daily::default());
    }

    /// A year back or ahead by mistake: no backup goes for it, and the next one still comes.
    #[test]
    fn a_wrong_clock_costs_no_backup() {
        let d = tmp("clock");
        let (root, dir) = (d.join("Life OS"), d.join("Backups"));
        fs::create_dir_all(&root).unwrap();
        fs::create_dir_all(&dir).unwrap();
        fs::write(root.join("a.md"), "hi").unwrap();
        for n in 0..60 { fs::write(dir.join(format!("{NAME}{} auto.zip", (at("2026-10-01") + chrono::Duration::days(n)).format("%Y-%m-%d %H%M"))), "x").unwrap(); }
        for f in fs::read_dir(&dir).unwrap().flatten() { fs::File::options().write(true).open(f.path()).unwrap().set_modified(SystemTime::now() + Duration::from_secs(400 * 86400)).unwrap(); }
        let (mut s, later, lots) = (Daily::default(), SystemTime::now() + Duration::from_secs(700), Some(100 << 30));
        daily_in(&root, &dir, at("2025-10-05"), later, lots, &mut s);
        assert_eq!((own_in(&dir).len(), own_in(&dir)[60].0), (61, at("2025-10-05")), "the new one is made, none goes");
    }

    #[test]
    fn seven_days_and_four_weeks_stay_and_all_that_he_made_himself() {
        let d = tmp("keep");
        let first = at("2026-10-01");
        for n in 0..60 {
            let day = first + chrono::Duration::days(n);
            fs::write(d.join(format!("{NAME}{} auto.zip", day.format("%Y-%m-%d %H%M"))), "x").unwrap();
            for p in too_many(&own_in(&d)) { fs::remove_file(p).unwrap(); } // as it goes day by day
            let own = own_in(&d);
            assert!(own.len() <= 11 && own[0].0 == day, "{n}");
        }
        for by_hand in ["Life OS backup 2026-10-02 0300.zip", "Life OS backup 2026-10-02 0300 (2).zip", "Life OS backup before auto.zip", "auto.zip"] { fs::write(d.join(by_hand), "x").unwrap(); }
        let own = own_in(&d);
        assert_eq!((own.len(), too_many(&own).len()), (11, 0));
        assert!((own[0].0 - own[10].0).num_days() >= 27, "{:?}", own.iter().map(|o| o.0.date()).collect::<Vec<_>>());
    }

    /// A program that has the copy open stops its rename. The main file is back in its place then, not only in the bin.
    #[test]
    fn a_copy_that_is_held_leaves_the_main_file() {
        use std::os::windows::fs::OpenOptionsExt;
        let d = tmp("held");
        let root = d.join("OneDrive/01_Personal/Life OS");
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("todo.md"), "main").unwrap();
        fs::write(root.join("todo-DESKTOP-AB12.md"), "copy").unwrap();
        let held = fs::OpenOptions::new().read(true).share_mode(1).open(root.join("todo-DESKTOP-AB12.md")).unwrap();
        assert!(fix_in(&d.join("OneDrive"), &root, "todo-DESKTOP-AB12.md", "use", "2026-12-21", "22:00").is_err());
        assert_eq!(fs::read_to_string(root.join("todo.md")).unwrap(), "main");
        drop(held);
        fix_in(&d.join("OneDrive"), &root, "todo-DESKTOP-AB12.md", "use", "2026-12-21", "22:00").unwrap();
        assert_eq!(fs::read_to_string(root.join("todo.md")).unwrap(), "copy");
    }

    #[test]
    fn finds_conflict_copies_temp_files_and_unreadable_ones() {
        let d = tmp("check");
        let od = d.join("OneDrive");
        let root = od.join("01_Personal/Life OS");
        fs::create_dir_all(root.join("today")).unwrap();
        fs::write(root.join("todo.md"), "main").unwrap();
        fs::write(root.join("todo-DESKTOP-AB12.md"), "copy").unwrap();
        fs::create_dir_all(root.join("calendar")).unwrap();
        for n in ["Demo.md", "Demo-DESKTOP-AB12.md"] { fs::write(root.join("calendar").join(n), "# Demo\n").unwrap(); } // these show as one
        fs::write(root.join("today/2026-12-21.md"), "day").unwrap(); // dashes, but no copy
        fs::write(root.join("Game.md"), "a").unwrap();
        fs::write(root.join("Game-PS5.md"), "b").unwrap(); // a name of its own
        fs::write(root.join("old.md.1.2.tmp"), "x").unwrap();
        fs::write(root.join("bad.md"), [0xff, 0xfe, 0x00]).unwrap();
        fs::write(root.join("bad.json"), "{ nope").unwrap();
        let later = SystemTime::now() + Duration::from_secs(7200);
        let v = check_in(&root, later);
        let got: Vec<(&str, &str)> = v.iter().map(|i| (i.kind, i.path.as_str())).collect();
        assert_eq!(got, [("unreadable", "bad.json"), ("unreadable", "bad.md"), ("temp", "old.md.1.2.tmp"), ("conflict", "todo-DESKTOP-AB12.md")]);
        assert_eq!((v[3].main.as_str(), v[3].text.as_str(), v[3].main_text.as_str()), ("todo.md", "copy", "main"));
        assert!(check_in(&root, SystemTime::now()).iter().all(|i| i.kind != "temp"), "a fresh temp file may be a save in flight");
        // Keep the copy: the main file waits in the bin, the copy takes its name.
        fix_in(&od, &root, "todo-DESKTOP-AB12.md", "use", "2026-12-21", "22:00").unwrap();
        assert_eq!(fs::read_to_string(root.join("todo.md")).unwrap(), "copy");
        assert!(!root.join("todo-DESKTOP-AB12.md").exists());
        assert_eq!(crate::recycle::list_in(&od).len(), 1);
        fix_in(&od, &root, "old.md.1.2.tmp", "bin", "2026-12-21", "22:01").unwrap();
        assert!(!root.join("old.md.1.2.tmp").exists());
        assert!(fix_in(&od, &root, "../x", "bin", "2026-12-21", "22:02").is_err());
        assert!(fix_in(&od, &root, "todo.md", "use", "2026-12-21", "22:02").is_err(), "not a copy");
    }

    /// A second key that OneDrive made may be the only way to a paper.
    #[test]
    fn nothing_of_documents_goes_to_the_bin() {
        let d = tmp("sealed");
        let od = d.join("OneDrive");
        let root = od.join("01_Personal/Life OS");
        fs::create_dir_all(root.join("_documents/_gone")).unwrap();
        let all = ["code.key", "code-DESKTOP-AB12.key", "0123456789abcdef.card", "0123456789abcdef-DESKTOP-AB12.card", "0123456789abcdef.file", "0123456789abcdef-DESKTOP-AB12.file", "code.key.1.2.tmp", "_gone/0123456789abcdef.card", "_gone/0123456789abcdef-DESKTOP-AB12.card"];
        for f in all { fs::write(root.join("_documents").join(f), [0xff, 0x00]).unwrap(); }
        assert_eq!(check_in(&root, SystemTime::now() + Duration::from_secs(7200)), []);
        for f in all { for how in ["bin", "use"] { for dir in ["_documents", "_Documents", "./_documents"] {
            assert!(fix_in(&od, &root, &format!("{dir}/{f}"), how, "2026-12-24", "22:00").is_err(), "{how} {dir}/{f}");
        } } }
        for f in all { assert!(root.join("_documents").join(f).is_file(), "{f}"); }
    }
}

/// For fuzz.rs: the check of a whole folder.
#[cfg(test)]
pub(crate) fn shake(od: &Path) { check_in(&od.join("01_Personal").join("Life OS"), SystemTime::now()); }
