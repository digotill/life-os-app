//! What the user decided about the app list, and the games that ran once.
//! The choices are in `Life OS\pc\apps.md`, by name, so both computers share them: `## Games`, `## Not games`, `## Hidden`,
//! `## Taken out` and `## Game folders`, one line each. The games that ran are of this computer alone: `games-seen.json`.

use super::exe::key;
use crate::notes;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Default, Debug, Clone, PartialEq)]
pub struct Mine { pub games: Vec<String>, pub not: Vec<String>, pub hidden: Vec<String>, pub out: Vec<String>, pub folders: Vec<String> }

const GAMES: &str = "Games";
const NOT: &str = "Not games";
const HIDDEN: &str = "Hidden";
const OUT: &str = "Taken out";
const FOLDERS: &str = "Game folders";

/// The tests never write a choice into the real file.
fn file() -> PathBuf { if cfg!(test) { super::home().join("apps.md") } else { notes::root().join("pc").join("apps.md") } }

fn item(line: &str) -> Option<&str> { line.trim().strip_prefix("- ").map(str::trim).filter(|s| !s.is_empty()) }
fn head(line: &str) -> Option<&str> { line.strip_prefix("## ").map(str::trim) }

fn parse(text: &str) -> Mine {
    let (mut m, mut at) = (Mine::default(), String::new());
    for l in text.lines() {
        if let Some(h) = head(l) { at = h.to_string(); continue; }
        let Some(i) = item(l) else { continue };
        match at.as_str() { GAMES => m.games.push(key(i)), NOT => m.not.push(key(i)), HIDDEN => m.hidden.push(key(i)), OUT => m.out.push(key(i)), FOLDERS => m.folders.push(i.into()), _ => {} }
    }
    m
}

/// The text with one line more or one fewer in a section. Everything else stays as it was written, all of it when nothing changes.
fn change(text: &str, section: &str, name: &str, on: bool) -> String {
    let same = |a: &str| if section == FOLDERS { a.trim_end_matches('\\').eq_ignore_ascii_case(name.trim_end_matches('\\')) } else { key(a) == key(name) };
    let mut lines: Vec<String> = if text.trim().is_empty() { vec!["# Apps and games".into()] } else { text.lines().map(String::from).collect() };
    let from = lines.iter().position(|l| head(l) == Some(section));
    let end = from.map(|i| lines[i + 1..].iter().position(|l| head(l).is_some()).map_or(lines.len(), |n| i + 1 + n));
    if let (Some(from), Some(end)) = (from, end) {
        let there: Vec<usize> = (from + 1..end).filter(|&i| item(&lines[i]).is_some_and(same)).collect();
        if on != there.is_empty() { return text.into(); }
        if on {
            let last = (from + 1..end).rev().find(|&i| !lines[i].trim().is_empty()).unwrap_or(from);
            lines.insert(last + 1, format!("- {name}"));
            if last == from { lines.insert(from + 1, String::new()); }
        } else { for i in there.into_iter().rev() { lines.remove(i); } }
    } else if !on { return text.into(); } else { lines.extend([String::new(), format!("## {section}"), String::new(), format!("- {name}")]); }
    lines.join("\n") + "\n"
}

/// Empty when the file does not read: then nothing is hidden. `edit` stops there, so nothing is written over it.
pub fn read() -> Mine { notes::read(&file()).map(|t| parse(&t)).unwrap_or_default() }

fn edit(changes: &[(&str, &str, bool)]) -> Result<(), String> {
    let _one = notes::saving();
    let old = notes::read(&file())?;
    let new = changes.iter().fold(old.clone(), |t, (section, name, on)| change(&t, section, name, *on));
    if new == old { return Ok(()); }
    notes::write_atomic(&file(), &new)
}

/// One choice for a row, by the name it shows.
pub fn mark(name: &str, what: &str) -> Result<(), String> {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    match what {
        "game" => edit(&[(NOT, &name, false), (GAMES, &name, true)]),
        "not-game" => edit(&[(GAMES, &name, false), (NOT, &name, true)]),
        "hide" => edit(&[(HIDDEN, &name, true)]),
        "show" => edit(&[(HIDDEN, &name, false)]),
        "out" => edit(&[(OUT, &name, true)]),
        "back" => edit(&[(OUT, &name, false)]),
        _ => Err(format!("Unknown choice: {what}")),
    }
}

pub fn folder(path: &str, on: bool) -> Result<(), String> { edit(&[(FOLDERS, path, on)]) }

// ---- Games that ran ----

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Seen { pub exe: String, pub name: String }

fn seen_file() -> PathBuf { super::home().join("games-seen.json") }

/// Where a program was when it ran as a game. One that moved away is left out by the finder.
pub fn seen() -> Vec<Seen> { std::fs::read_to_string(seen_file()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default() }

pub fn remember(exe: &str, name: &str) { remember_in(&seen_file(), exe, name) }
fn remember_in(f: &std::path::Path, exe: &str, name: &str) {
    let Ok(text) = notes::read(f) else { return }; // held for a moment: the list is not written over
    let mut all: Vec<Seen> = serde_json::from_str(&text).unwrap_or_default();
    if all.iter().any(|s| s.exe.eq_ignore_ascii_case(exe)) { return; }
    all.push(Seen { exe: exe.into(), name: name.into() });
    if let Ok(t) = serde_json::to_string_pretty(&all) { let _ = notes::write_atomic(f, &t); }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_of_games_that_cannot_be_read_stays() {
        let f = std::env::temp_dir().join(format!("lifeos-seen-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&f);
        remember_in(&f, r"D:\a.exe", "A");
        assert!(std::fs::read_to_string(&f).unwrap().contains("a.exe"));
        std::fs::write(&f, [0xFF, 0xFE, 0x00]).unwrap(); // not readable, as a file that another program holds
        remember_in(&f, r"D:\b.exe", "B");
        assert_eq!(std::fs::read(&f).unwrap(), [0xFF, 0xFE, 0x00]);
        let _ = std::fs::remove_file(&f);
    }

    #[test]
    fn a_choice_is_one_line_and_the_rest_stays() {
        let one = change("", GAMES, "PuneXGames", true);
        assert_eq!(one, "# Apps and games\n\n## Games\n\n- PuneXGames\n");
        let two = change(&change(&one, HIDDEN, "Rustup: the Rust toolchain installer", true), GAMES, "Erakantos", true);
        assert_eq!(two, "# Apps and games\n\n## Games\n\n- PuneXGames\n- Erakantos\n\n## Hidden\n\n- Rustup: the Rust toolchain installer\n");
        let m = parse(&two);
        assert_eq!((m.games.len(), m.hidden.as_slice()), (2, &["rustup the rust toolchain installer".to_string()][..]));
        assert_eq!(change(&two, GAMES, "erakantos", true), two); // it is there already
        assert_eq!(change(&change(&two, GAMES, "Erakantos", false), HIDDEN, "Rustup: the Rust toolchain installer", false), "# Apps and games\n\n## Games\n\n- PuneXGames\n\n## Hidden\n\n");
        // What the user wrote by hand stays, and a version does not matter.
        let own = "# My apps\nA note.\n\n## Hidden\n- Python 3.13.1 (64-bit)\n\n## Other\n- x\n";
        assert_eq!(change(own, HIDDEN, "Python 3.14.0 (64-bit)", false), "# My apps\nA note.\n\n## Hidden\n\n## Other\n- x\n");
        assert_eq!(change(own, NOT, "Paint", true), format!("{own}\n## Not games\n\n- Paint\n"));
        assert_eq!(parse(&change(own, FOLDERS, r"D:\Old Games", true)).folders, [r"D:\Old Games"]);
        assert_eq!(change(&change(own, FOLDERS, r"D:\Old Games", true), FOLDERS, r"d:\old games\", true), change(own, FOLDERS, r"D:\Old Games", true));
    }
}

/// For fuzz.rs: what this module does with the text of a file.
#[cfg(test)]
pub(super) fn shake(g: &mut crate::fuzz::Gen, t: &str) {
    let w = g.word();
    g.run("mine", || drop(parse(t)));
    g.edit("mine on", t, 1, || Ok(change(t, "Hidden", &w, true)));
    g.edit("mine off", t, 1, || Ok(change(t, "Hidden", &w, false)));
}
