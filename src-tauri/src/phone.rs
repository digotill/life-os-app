//! The phone inbox: your phone adds lines to phone-inbox.md in the Life OS folder (a Shortcut or a small web page,
//! decided later). The background process files each line with the same fixed words as voice capture
//! ("to-do call mum Friday", "spent 12 on lunch", "add milk"; anything else becomes a to-do),
//! then moves it under "## Filed" with what it became. Nothing is dropped. No Claude here: the phone is not trusted to run anything else.

use crate::notes::{read, root, write_atomic};
use std::path::{Path, PathBuf};
use std::time::Duration;

const TITLE: &str = "# Phone inbox";
const FILED: &str = "## Filed";
const KEEP: usize = 100;

pub fn path() -> PathBuf { root().join("phone-inbox.md") }

/// The lines waiting to be filed, and the Filed lines already there.
pub fn split(text: &str) -> (Vec<String>, Vec<String>) {
    let (mut new, mut done, mut filed) = (vec![], vec![], false);
    for l in text.lines() {
        let t = l.trim();
        if t.eq_ignore_ascii_case(FILED) { filed = true; continue; }
        if t.is_empty() || t.eq_ignore_ascii_case(TITLE) { continue; } // any other line is his words, "#5 for the bins" too
        let t = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")).unwrap_or(t).trim();
        if t.is_empty() { continue; }
        if filed { done.push(t.to_string()) } else { new.push(t.to_string()) }
    }
    (new, done)
}

/// The file again: the lines that still wait, then the newest Filed lines first, at most 100.
pub fn rebuild(waiting: &[String], now_filed: &[String], old: &[String]) -> String {
    let list = |v: Vec<&String>| v.iter().map(|l| format!("- {l}\n")).collect::<String>();
    let (wait, done) = (list(waiting.iter().collect()), list(now_filed.iter().rev().chain(old).take(KEEP).collect()));
    format!("{TITLE}\n\n{wait}{}{FILED}\n\n{done}", if wait.is_empty() { "" } else { "\n" })
}

/// `lines` without one of each in `gone`.
fn without(mut lines: Vec<String>, gone: &[(String, String)]) -> Vec<String> {
    for (g, _) in gone { if let Some(i) = lines.iter().position(|l| l == g) { lines.remove(i); } }
    lines
}

/// Files what waits, and returns how many lines moved under Filed. A line that could not be filed (OneDrive holds the to-do
/// file) stays and is tried again. `done` keeps what is filed until the inbox itself is saved, so no line is ever filed twice.
fn file_in(p: &Path, done: &mut Vec<(String, String)>, file: impl Fn(&str) -> Result<String, String>) -> Result<usize, String> {
    let mut failed = Ok(0);
    for line in without(split(&read(p)?).0, done) {
        match file(&line) {
            Ok(what) => { let at = chrono::Local::now().format("%Y-%m-%d %H:%M"); let filed = format!("{at} · {line} → {what}"); done.push((line, filed)); }
            Err(e) => failed = Err(e),
        }
    }
    if done.is_empty() { return failed; }
    let _saving = crate::notes::saving();
    // The phone may have added more while this ran: those wait for the next pass.
    let (now, old) = split(&read(p)?);
    let filed: Vec<String> = done.iter().map(|(_, f)| f.clone()).collect();
    write_atomic(p, &rebuild(&without(now, done), &filed, &old))?;
    done.clear();
    failed.map(|_| filed.len())
}

/// Not while the phone link is off in the code: then the lines stay in the file as they are.
/// Runs in the background process: when the file changes (OneDrive brings the phone's lines) and every 10 minutes.
pub fn start() {
    if !crate::link::ON { return; }
    std::thread::spawn(|| {
        use notify::{RecursiveMode, Watcher};
        let (tx, rx) = std::sync::mpsc::channel();
        let p = path();
        let mut watcher = notify::recommended_watcher(move |e: notify::Result<notify::Event>| {
            if e.is_ok_and(|e| e.paths.iter().any(|x| x.file_name().is_some_and(|n| n.eq_ignore_ascii_case("phone-inbox.md")))) {
                let _ = tx.send(());
            }
        }).ok();
        if let (Some(w), Some(dir)) = (watcher.as_mut(), p.parent()) { let _ = w.watch(dir, RecursiveMode::NonRecursive); }
        let mut done = vec![];
        loop {
            if let Err(e) = file_in(&path(), &mut done, crate::capture::file_line) { eprintln!("phone inbox: {e}"); }
            let _ = rx.recv_timeout(Duration::from_secs(600));
            // OneDrive writes in steps: wait until it settles, so a half-synced file is not read.
            std::thread::sleep(Duration::from_secs(5));
            while rx.try_recv().is_ok() {}
        }
    });
}

#[tauri::command(async)]
pub fn phone_info() -> serde_json::Value {
    let (waiting, filed) = split(&read(&path()).unwrap_or_default());
    serde_json::json!({ "path": path(), "exists": path().exists(), "waiting": waiting.len(), "filed": filed.into_iter().take(5).collect::<Vec<_>>() })
}

/// Makes the file, empty, so the phone has something to add to.
#[tauri::command(async)]
pub fn phone_create() -> Result<(), String> {
    let _saving = crate::notes::saving();
    if path().exists() { return Ok(()); }
    write_atomic(&path(), &rebuild(&[], &[], &[]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_wait_then_move_under_filed() {
        let t = "# Phone inbox\n\n- to-do call mum friday\nspent 12 on lunch\n\n## Filed\n\n- 2026-12-20 10:00 · add milk → Groceries: Milk\n";
        let (new, old) = split(t);
        assert_eq!(new, ["to-do call mum friday", "spent 12 on lunch"]);
        assert_eq!(old, ["2026-12-20 10:00 · add milk → Groceries: Milk"]);
        let out = rebuild(&["still here".into()], &["a → A".into(), "b → B".into()], &old);
        assert_eq!(split(&out), (vec!["still here".to_string()], vec!["b → B".to_string(), "a → A".to_string(), old[0].clone()]));
        let many: Vec<String> = (0..150).map(|i| i.to_string()).collect();
        assert_eq!(split(&rebuild(&[], &many, &[])).1.len(), KEEP);
    }

    #[test]
    fn no_line_is_filed_twice_or_dropped() {
        use std::os::windows::fs::OpenOptionsExt;
        let p = std::env::temp_dir().join(format!("life-os-phone-{}.md", std::process::id()));
        std::fs::write(&p, "# Phone inbox\n\n- add milk\n- #5 for the bins\n- busy\n\n## Filed\n").unwrap();
        let (seen, busy) = (std::cell::RefCell::new(vec![]), std::cell::Cell::new(true));
        let file = |l: &str| { if l == "busy" && busy.get() { return Err("held".to_string()); } seen.borrow_mut().push(l.to_string()); Ok(l.to_uppercase()) };
        let mut done = vec![];
        // OneDrive holds the inbox, so it can be read but not saved.
        let held = std::fs::OpenOptions::new().read(true).share_mode(1).open(&p).unwrap();
        assert!(file_in(&p, &mut done, file).is_err());
        drop(held);
        // The same words again are a line of their own.
        let more = std::fs::read_to_string(&p).unwrap().replace("- busy\n", "- busy\n- add milk\n");
        std::fs::write(&p, more).unwrap();
        assert!(file_in(&p, &mut done, file).is_err(), "one line still waits");
        assert_eq!(*seen.borrow(), ["add milk", "#5 for the bins", "add milk"]);
        assert_eq!(split(&read(&p).unwrap()).0, ["busy"]);
        busy.set(false);
        assert_eq!(file_in(&p, &mut done, file), Ok(1));
        let (new, filed) = split(&read(&p).unwrap());
        assert!(new.is_empty() && filed.len() == 4 && done.is_empty());
        std::fs::remove_file(&p).unwrap();
    }
}
