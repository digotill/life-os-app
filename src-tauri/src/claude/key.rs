//! The key for Claude, that the user types on the page of Jarvis and nowhere else. Windows seals it for this user on this machine, in a file
//! outside the Life OS folder: no backup, no OneDrive, no phone. It never goes back to a page, into a log or into an error.

use super::{used, Ask, Door, Fault, Kind};
use crate::calendar::dpapi;
use crate::foryou::local;
use serde::Serialize;
use std::io::Write;
use std::path::{Path, PathBuf};

type R<T> = Result<T, String>;

fn file() -> PathBuf { local().join("claude-key.bin") }
/// Anything else never reaches a header.
fn fits(k: &str) -> bool { k.starts_with("sk-ant-") && (20..=400).contains(&k.len()) && k.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b)) }

fn open(f: &Path) -> Option<String> { String::from_utf8(dpapi(&std::fs::read(f).ok()?, false).ok()?).ok().filter(|k| fits(k)) }
pub(super) fn key() -> Option<String> { open(&file()) }
/// Whether anything can be asked at all. Something that runs by itself looks here first. A file that Windows cannot open for this
/// user is no key.
pub(crate) fn there() -> bool { key().is_some() }

/// Seals the key and puts it in its file. An empty one takes the saved key out.
fn keep(f: &Path, key: &str) -> R<()> {
    let key = key.trim();
    if key.is_empty() { return match std::fs::remove_file(f) { Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(format!("The key could not be taken out: {e}")), _ => Ok(()) }; }
    if !fits(key) { return Err("That is not a key for Claude. Copy the whole key. It starts with sk-ant-.".into()); }
    // Without LOCALAPPDATA the path has no start, and the key would land wherever the app runs.
    if !f.is_absolute() { return Err("Windows does not say where the key can be kept, so it is not saved.".into()); }
    let sealed = dpapi(key.as_bytes(), true).map_err(|_| "Windows could not protect the key, so it is not saved.")?;
    crate::notes::write_whole(f, |f| f.write_all(&sealed).map_err(|e| e.to_string())).map_err(|e| format!("The key could not be saved: {e}"))
}

/// What Settings shows. Never the key itself.
#[derive(Serialize)]
pub struct Key { on: bool, month: Vec<used::Line> }

#[tauri::command(async)]
pub fn claude_key() -> Key { Key { on: there(), month: used::month() } }

#[tauri::command(async)]
pub fn claude_key_set(key: String) -> R<()> { keep(&file(), &key) }

/// One tiny question, which costs nearly nothing, and whether the key works, in plain words.
#[tauri::command(async)]
pub fn claude_key_check() -> R<String> { check(super::door()) }

pub(super) fn check(door: Result<Door, Fault>) -> R<String> {
    match door.and_then(|d| d.ask(Ask::new(Kind::Check, "", "Say OK.", 30), &|| false)) {
        // Sixteen tokens can be too few for its answer, and the key works all the same.
        Ok(_) | Err(Fault::Long | Fault::Refused) => Ok("The key works.".into()),
        Err(f) => Err(f.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MADE_UP: &str = "sk-ant-made-up_0123456789";

    #[test]
    fn the_key_is_sealed_on_the_disk_and_goes_when_it_is_taken_out() {
        let f = std::env::temp_dir().join(format!("lifeos-claude-{}", std::process::id())).join("claude-key.bin");
        keep(&f, &format!("  {MADE_UP}\n")).unwrap();
        assert_eq!(open(&f).as_deref(), Some(MADE_UP));
        assert!(!String::from_utf8_lossy(&std::fs::read(&f).unwrap()).contains("made-up"), "never as text");
        // A wrong one changes nothing, and the message does not repeat it.
        let e = keep(&f, "my secret words").unwrap_err();
        assert!(!e.contains("secret") && open(&f).is_some());
        std::fs::write(&f, "sealed on another computer").unwrap();
        assert!(open(&f).is_none(), "a file alone is no key");
        keep(&f, "").unwrap();
        keep(&f, "").unwrap();
        assert!(open(&f).is_none());
        let loose = Path::new("lifeos-no-folder").join("claude-key.bin");
        assert!(keep(&loose, MADE_UP).unwrap_err().contains("not saved") && !loose.exists());
        let _ = std::fs::remove_dir(f.parent().unwrap());
    }

    #[test]
    fn only_a_key_reaches_a_header() {
        assert!(fits(MADE_UP));
        for k in ["", "sk-ant-short", "sk-other-0123456789abcdef", "sk-ant-0123456789 abcdef", "sk-ant-0123456789\r\nX-Other: 1", &format!("sk-ant-{}", "a".repeat(400))] { assert!(!fits(k), "{k:?}"); }
    }

    #[test]
    fn what_settings_gets_has_no_key() {
        let t = serde_json::to_string(&Key { on: true, month: vec![] }).unwrap();
        assert_eq!(t, r#"{"on":true,"month":[]}"#);
    }
}
