//! The folder that everything of his hangs in: `01_Personal\Life OS`, `02_Files`, `03_Gaming`, `04_Learning` and `_trash`. It is OneDrive
//! until he picks another one (`home_dir` in settings.json, whole path, on this PC). A PC without OneDrive uses `Documents\Life OS files`.
//! Nothing is ever moved or deleted here: a new choice only makes what is missing. Both processes see it at once.

use serde::Serialize;
use serde_json::{json, Value};
use std::path::{Component, Path, PathBuf};
use std::sync::{atomic::{AtomicBool, Ordering::Relaxed}, Mutex};
use std::time::SystemTime;

type R<T> = Result<T, String>;

const LIFE: &str = r"01_Personal\Life OS";
const OWN: &str = "Life OS files";
/// The public copy (scripts/public) turns this on: there OneDrive holds a folder of its own for the files, `OneDrive\Life OS files`.
/// So it never meets the files of another Life OS on this PC, and does not spread over the OneDrive of a stranger.
pub(crate) const OWN_FOLDER: bool = true;
fn within_onedrive(od: PathBuf) -> PathBuf { if OWN_FOLDER { od.join(OWN) } else { od } }
/// The OneDrive folder itself, chosen by hand, is the folder in it.
fn beside(p: PathBuf, od: Option<PathBuf>) -> PathBuf { if OWN_FOLDER && od.is_some_and(|o| o.components().eq(p.components()) || o.to_string_lossy().trim_end_matches('\\').eq_ignore_ascii_case(&p.to_string_lossy())) { p.join(OWN) } else { p } }

/// Whether the setting counts. Off until lib.rs (`data_context`) knows that this is no test: a debug build, a build with another name,
/// a test window and `cargo test` never look at it, so it can never bring one of them to real data.
static FOLLOW: AtomicBool = AtomicBool::new(false);
pub(crate) fn follow() { FOLLOW.store(true, Relaxed); }

fn var(name: &str) -> PathBuf { PathBuf::from(std::env::var(name).unwrap_or_default()) }

/// The OneDrive folder of this PC, if it has one.
fn onedrive() -> Option<PathBuf> {
    // Right after OneDrive was set up a program may not know the name yet. The registry has it, also when it is not in the usual place.
    std::env::var("OneDrive").ok().filter(|v| !v.is_empty())
        .or_else(|| crate::apps::win::Key::open(crate::apps::win::Hive::User, r"Software\Microsoft\OneDrive").map(|k| k.text("UserFolder")).filter(|v| !v.is_empty())).map(PathBuf::from)
        .or_else(|| Some(var("USERPROFILE").join("OneDrive")).filter(|d| d.is_dir()))
}
fn documents() -> PathBuf { crate::tasks::known(&windows::Win32::UI::Shell::FOLDERID_Documents).unwrap_or_else(|| var("USERPROFILE").join("Documents")).join(OWN) }

/// Where it is without a choice. One who began without OneDrive keeps his files when OneDrive comes later.
fn usual(od: Option<PathBuf>, docs: PathBuf) -> PathBuf {
    match od { Some(o) if o.join(LIFE).is_dir() || !docs.join(LIFE).is_dir() => o, _ => docs }
}

fn chosen(settings: &Value) -> Option<PathBuf> { settings["home_dir"].as_str().map(PathBuf::from).filter(|p| p.is_absolute()) }

type Kept = Option<(Option<(SystemTime, u64)>, PathBuf)>;

/// The folder now. It is asked for all the time, so settings.json is read again only when it changed.
pub(crate) fn here() -> PathBuf {
    if !FOLLOW.load(Relaxed) { return onedrive().unwrap_or_else(documents); }
    static KEPT: Mutex<Kept> = Mutex::new(None);
    here_in(&crate::settings::path(), &KEPT, || usual(onedrive().map(within_onedrive), documents()))
}
fn here_in(file: &Path, kept: &Mutex<Kept>, usual: impl FnOnce() -> PathBuf) -> PathBuf {
    let stamp = std::fs::metadata(file).ok().and_then(|m| Some((m.modified().ok()?, m.len())));
    let mut kept = kept.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((s, p)) = &*kept && *s == stamp { return p.clone(); }
    match crate::settings::read_in(file) {
        Ok(m) => { let p = chosen(&Value::Object(m)).unwrap_or_else(usual); *kept = Some((stamp, p.clone())); p }
        // Held or damaged is not "no choice": the last one stays, and the next who asks looks again.
        Err(_) => kept.as_ref().map_or_else(usual, |k| k.1.clone()),
    }
}

/// Is this path in a OneDrive folder? They are named "OneDrive" or "OneDrive - Company".
pub(crate) fn synced(p: &Path) -> bool { p.components().any(|c| c.as_os_str().to_string_lossy().to_lowercase().starts_with("onedrive")) }
/// The question after "the folder is not there".
pub(crate) fn why_gone(p: &Path) -> &'static str { if synced(p) { "Is OneDrive running?" } else { "Is its disk connected?" } }
/// The OneDrive folder when his files are somewhere else.
pub(crate) fn other_onedrive() -> Option<PathBuf> { let h = here(); onedrive().filter(|o| *o != h) }

// ---- Settings and the first start ----

#[derive(Serialize)]
pub struct Home { /** the folder now */ path: PathBuf, chosen: bool, /** a folder to offer, when this PC has OneDrive */ onedrive: Option<PathBuf>, /** a folder to offer in Documents */ documents: PathBuf, /** Life OS data is in it already */ used: bool }

fn told() -> Home {
    let path = here();
    Home { chosen: FOLLOW.load(Relaxed) && chosen(&crate::settings::read()).is_some(), onedrive: onedrive().filter(|d| d.is_dir()).map(|o| if FOLLOW.load(Relaxed) { within_onedrive(o) } else { o }), documents: documents(), used: std::fs::read_dir(path.join(LIFE)).is_ok_and(|mut d| d.next().is_some()), path }
}

#[tauri::command(async)]
pub fn home_folder() -> Home { told() }

/// The Windows folder picker, over the window. None when you cancel. Nothing is saved yet.
#[tauri::command(async)]
pub fn home_folder_pick(window: tauri::WebviewWindow) -> R<Option<String>> {
    let got = crate::picker::pick(&window, crate::picker::Pick { folders: true, many: false, title: "Where should your Life OS files live?", types: &[] })?;
    Ok(got.into_iter().next().map(|p| p.to_string_lossy().into_owned()))
}

/// His files live in this folder from now on. What was in the old one stays there.
#[tauri::command(async)]
pub fn home_folder_set(app: tauri::AppHandle, path: String) -> R<Home> {
    let exe = std::env::current_exe().ok().and_then(|e| Some(e.parent()?.to_path_buf())).filter(|d| crate::apps::installed::own_folder(&d.to_string_lossy()));
    let shut: Vec<PathBuf> = ["SystemRoot", "ProgramFiles", "ProgramFiles(x86)", "ProgramW6432", "ProgramData"].into_iter().map(var).chain([var("LOCALAPPDATA").parent().map(Path::to_path_buf).unwrap_or_default()]).filter(|p| p.is_absolute()).collect();
    let base = beside(fits(&path, &shut, exe.as_deref())?, onedrive());
    if remote(&base) { return Err(FAR.into()); }
    if !FOLLOW.load(Relaxed) { return Err("The test window does not change the folder.".into()); }
    let _saving = crate::notes::saving(); // no save of this moment is cut in two
    make(&base)?;
    crate::settings::put("home_dir", json!(base))?;
    // The keys in memory open the papers of the old folder only.
    crate::private::shut(Some(app), true);
    Ok(told())
}

const FAR: &str = "That folder is on another computer. Choose one on this PC.";

/// The folder he means, or in words why it cannot be. `shut`: folders of Windows and of programs. `app`: where the app itself lies.
fn fits(typed: &str, shut: &[PathBuf], app: Option<&Path>) -> R<PathBuf> {
    use crate::captures::within;
    let typed = typed.trim();
    if typed.starts_with(r"\\") || typed.starts_with("//") { return Err(FAR.into()); }
    let mut p: PathBuf = Path::new(typed).components().collect();
    if !p.is_absolute() || p.components().any(|c| matches!(c, Component::ParentDir)) { return Err(r"Choose a whole folder path, such as D:\Life OS files.".into()); }
    if p.to_string_lossy().chars().count() > 120 { return Err("That path is too long for Windows. Choose a shorter one.".into()); }
    // He may point at the data folder itself, as when he brings his files from another PC.
    if p.to_string_lossy().to_lowercase().ends_with(&format!(r"\{}", LIFE.to_lowercase())) && let Some(up) = p.ancestors().nth(2) { p = up.to_path_buf(); }
    if p.parent().is_none() { return Err("Choose a folder, not a whole disk.".into()); }
    if shut.iter().any(|s| within(&p, s) || within(s, &p)) { return Err(r"Windows and other apps keep their files there. Choose a folder of its own, such as Documents\Life OS files.".into()); }
    if app.is_some_and(|a| within(&p, a)) { return Err("The app itself is in that folder. Choose another one for your files.".into()); }
    Ok(p)
}

/// A disk of another computer with a letter of its own.
fn remote(p: &Path) -> bool {
    use windows_sys::Win32::Storage::FileSystem::GetDriveTypeW;
    const REMOTE: u32 = 4;
    let disk: Vec<u16> = p.ancestors().last().unwrap_or(p).to_string_lossy().encode_utf16().chain([0]).collect();
    unsafe { GetDriveTypeW(disk.as_ptr()) == REMOTE }
}

/// Makes what is missing, and tries whether a file can be written there.
fn make(base: &Path) -> R<()> {
    let life = base.join(LIFE);
    let test = life.join(format!(".life-os-{}.tmp", std::process::id()));
    std::fs::create_dir_all(&life).and_then(|()| std::fs::write(&test, "")).and_then(|()| std::fs::remove_file(&test))
        .map_err(|e| format!("Life OS cannot write in that folder. Choose another one. {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("life-os-home-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn a_test_never_follows_the_setting() {
        assert!(!FOLLOW.load(Relaxed));
        assert_eq!(crate::notes::root(), here().join(LIFE));
        // Only one place turns it on, after the look at the data, and never for a test.
        let lib = include_str!("lib.rs");
        assert_eq!(lib.matches("homedir::follow()").count(), 1);
        let (look, on) = (lib.find("if on_real_data(test,").unwrap(), lib.find("if !test { homedir::follow(); }").unwrap());
        assert!(look < on);
    }

    #[test]
    fn a_new_choice_counts_at_once_and_a_broken_file_changes_nothing() {
        let d = tmp("choice");
        let (file, kept) = (d.join("settings.json"), Mutex::new(None));
        let now = || here_in(&file, &kept, || PathBuf::from(r"C:\Users\x\OneDrive"));
        assert_eq!(now(), Path::new(r"C:\Users\x\OneDrive"));
        fs::write(&file, r#"{"home_dir":"D:\\Mine"}"#).unwrap();
        assert_eq!(now(), Path::new(r"D:\Mine"));
        fs::write(&file, r#"{"home_dir":"D:\\"#).unwrap();
        assert_eq!(now(), Path::new(r"D:\Mine"), "a damaged file is not a choice");
        for none in [r#"{"home_dir":"Mine"}"#, r#"{"home_dir":7,"a":1}"#, "{}"] { fs::write(&file, none).unwrap(); assert_eq!(now(), Path::new(r"C:\Users\x\OneDrive"), "{none}"); }
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn without_onedrive_it_is_documents_and_stays_there() {
        let d = tmp("usual");
        let (od, docs) = (d.join("OneDrive"), d.join("Documents").join(OWN));
        assert_eq!(usual(Some(od.clone()), docs.clone()), od);
        assert_eq!(usual(None, docs.clone()), docs);
        fs::create_dir_all(docs.join(LIFE)).unwrap();
        assert_eq!(usual(Some(od.clone()), docs.clone()), docs, "OneDrive came later");
        fs::create_dir_all(od.join(LIFE)).unwrap();
        assert_eq!(usual(Some(od.clone()), docs), od);
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn the_public_copy_stays_out_of_the_files_of_another_life_os() {
        let od = PathBuf::from(r"C:\Users\x\OneDrive");
        let own = if OWN_FOLDER { od.join(OWN) } else { od.clone() };
        assert_eq!(within_onedrive(od.clone()), own);
        for typed in [r"C:\Users\x\OneDrive", r"c:\users\x\onedrive"] { assert_eq!(beside(typed.into(), Some(od.clone())).ends_with(OWN), OWN_FOLDER, "{typed}"); }
        assert_eq!(beside(r"D:\Mine".into(), Some(od)), Path::new(r"D:\Mine"));
    }

    #[test]
    fn a_folder_that_cannot_be_is_said_in_words() {
        let shut = [r"C:\Windows", r"C:\Program Files", r"C:\Users\x\AppData"].map(PathBuf::from);
        let ask = |p: &str| fits(p, &shut, Some(Path::new(r"C:\Apps\life-os")));
        for (ok, is) in [(r"D:\Mine\", r"D:\Mine"), (r"D:/Mine/All", r"D:\Mine\All"), (r"C:\Users\x\Documents\Life OS files", r"C:\Users\x\Documents\Life OS files"), (r"D:\Mine\01_personal\Life OS", r"D:\Mine"), (r"C:\Windows old", r"C:\Windows old"), (r"C:\Apps", r"C:\Apps")] { assert_eq!(ask(ok).unwrap().to_string_lossy(), is, "{ok}"); }
        for (bad, says) in [("", "whole folder path"), ("Mine", "whole folder path"), (r"\Mine", "whole folder path"), ("D:Mine", "whole folder path"), (r"D:\Mine\..\Other", "whole folder path"), (r"\\pc\share", "another computer"), ("//pc/share", "another computer"), (r"D:\", "whole disk"), (r"C:\windows\x", "Windows and other apps"), (r"C:\Users\x", "Windows and other apps"), (r"C:\Users\x\AppData\Local\LifeOSDesktop", "Windows and other apps"), (r"C:\Apps\life-os\data", "app itself")] { assert!(ask(bad).unwrap_err().contains(says), "{bad}"); }
        assert!(ask(&format!(r"D:\{}", "x".repeat(130))).unwrap_err().contains("too long"));
    }

    #[test]
    fn a_choice_makes_only_what_is_missing() {
        let d = tmp("make");
        fs::create_dir_all(d.join(LIFE)).unwrap();
        fs::write(d.join(LIFE).join("todo.md"), "mine").unwrap();
        make(&d).unwrap();
        assert_eq!(fs::read_to_string(d.join(LIFE).join("todo.md")).unwrap(), "mine");
        assert_eq!(fs::read_dir(d.join(LIFE)).unwrap().count(), 1, "the try leaves nothing");
        make(&d.join("new")).unwrap();
        assert!(d.join("new").join(LIFE).is_dir());
        assert!(make(&d.join(LIFE).join("todo.md")).unwrap_err().contains("cannot write"));
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn it_knows_a_onedrive_folder_by_its_name() {
        assert!(synced(Path::new(r"C:\Users\x\OneDrive\01_Personal")) && synced(Path::new(r"D:\OneDrive - Work")) && !synced(Path::new(r"D:\Life OS files")));
        assert!(why_gone(Path::new(r"C:\Users\x\OneDrive")).contains("OneDrive") && why_gone(Path::new(r"D:\Mine")).contains("disk"));
    }
}
