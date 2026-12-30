//! What the pill said, newest first: the bell lists it under "Earlier", and a reminder looks here so that it is not said
//! again after a restart. On this computer only: `%LOCALAPPDATA%\LifeOSDesktop\said.json`.

use super::note::{Kind, Note, Open, PLAYED};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

const KEEP: usize = 50;
const DAYS: u64 = 7;

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Said {
    pub topic: String,
    pub kind: Kind,
    pub title: String,
    pub line: String,
    /// The page its click opens; empty for none.
    pub page: String,
    /// Unix milliseconds.
    pub at: u64,
    /// False: the pill never got to show it.
    pub shown: bool,
    /// The window in front was Life OS: it says this one, large, in its middle.
    #[serde(default)]
    pub here: bool,
}

fn path() -> PathBuf { crate::settings::path().with_file_name("said.json") }

fn read_in(p: &Path) -> Vec<Said> { crate::notes::read(p).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default() }

/// Answers to a key and device notes are no news once they showed. The card after a game tells of these very notes.
fn worth(n: &Note, shown: bool) -> bool { n.topic != PLAYED && (!shown || !n.answer && n.kind != Kind::Device) }

fn add_in(p: &Path, notes: &[(Note, bool)], now: u64) -> Result<(), String> {
    let new = notes.iter().rev().filter(|(n, shown)| worth(n, *shown)).map(|(n, shown)| Said {
        topic: n.topic.clone(), kind: n.kind, title: n.title.clone(), line: n.line.clone(), at: now, shown: *shown, here: n.here,
        page: match &n.open { Open::Page(p) => p.clone(), _ => String::new() },
    });
    let mut all: Vec<Said> = new.collect();
    if all.is_empty() { return Ok(()); }
    crate::notes::read(p)?; // held for a moment: what was said is not written over
    all.extend(read_in(p).into_iter().filter(|s| now.saturating_sub(s.at) < DAYS * 86_400_000));
    all.truncate(KEEP);
    crate::notes::write_atomic(p, &serde_json::to_string(&all).map_err(|e| e.to_string())?)
}

/// Called by the pill's own thread only, so two writes never meet.
pub fn add(notes: &[(Note, bool)]) {
    if let Err(e) = add_in(&path(), notes, super::unix_ms()) { eprintln!("said.json: {e}"); }
}

pub fn topics() -> Vec<String> { read_in(&path()).into_iter().map(|s| s.topic).collect() }

#[tauri::command(async)]
pub fn pill_said() -> Vec<Said> { read_in(&path()) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_that_cannot_be_read_stays() {
        let p = std::env::temp_dir().join(format!("lifeos-said-held-{}.json", std::process::id()));
        std::fs::write(&p, [0xFF, 0xFE, 0x00]).unwrap(); // not readable, as a file that another program holds
        assert!(add_in(&p, &[(Note::new(Kind::Script, "s", "A script waits"), true)], 1).is_err());
        assert_eq!(std::fs::read(&p).unwrap(), [0xFF, 0xFE, 0x00]);
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn the_list_is_newest_first_short_and_without_answers() {
        let p = std::env::temp_dir().join(format!("lifeos-said-{}.json", std::process::id()));
        let n = |t: &str| Note { open: Open::Page("/".into()), ..Note::new(Kind::Event, t, t) };
        const DAY: u64 = 86_400_000;
        add_in(&p, &[(n("old"), true)], 100 * DAY).unwrap();
        let answer = Note { answer: true, ..Note::new(Kind::Saved, "saved", "saved") };
        add_in(&p, &[(n("a"), true), (answer, true), (Note::new(Kind::Device, "d", "d"), true), (n("b"), false)], 108 * DAY).unwrap();
        let stopped = Note { answer: true, ..Note::new(Kind::Saved, "stopped", "Recording saved") };
        let all = read_in(&p);
        assert_eq!(all.iter().map(|s| (s.topic.as_str(), s.shown, s.page.as_str())).collect::<Vec<_>>(), [("b", false, "/"), ("a", true, "/")]);
        add_in(&p, &[(stopped, false)], 108 * DAY).unwrap();
        assert_eq!(read_in(&p)[0].topic, "stopped", "what the pill counted is on the list");
        for i in 0..60 { add_in(&p, &[(n(&i.to_string()), true)], 108 * DAY + i).unwrap(); }
        assert_eq!((read_in(&p).len(), read_in(&p)[0].topic.as_str()), (KEEP, "59"));
        std::fs::write(&p, "{ half a fi").unwrap();
        assert!(read_in(&p).is_empty(), "a broken file starts again");
        let _ = std::fs::remove_file(&p);
    }
}
