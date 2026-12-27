//! His own words, in `words.txt` of the Life OS folder, so the backup has them and both computers share them. It holds only what
//! differs from the start list in the code (`dictation/start.txt`):
//!   [typing]      `what to write = what he types`, his autocorrect pairs
//!   [spelling]    words that get no red line
//!   [words], [prioritise], [commands]   his own lines for speech, as in the start list
//!   [removed]     `section: line`, what he took out. It keeps a line of the start list, or of the old list on another computer, from coming back
//!   [taken over]  the computers whose old list was read. Before 2026-12-26 his lines stood in `dictation/words.txt` of the code.
//! The old list is only read. When one of the files cannot be read right now nothing is written, and the next look tries again.

use super::text::{self, TYPING};
use super::words::{in_section, set_line, without};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

const START: &str = include_str!("../../dictation/start.txt");
const REMOVED: &str = "removed";
const TAKEN: &str = "taken over";
const HEAD: &str = "# Your own words in Life OS. Under [typing]: what to write = what you type. Under [spelling]: words that are right.\n";

type R<T> = Result<T, String>;
type Line = (String, String);

pub(crate) fn path() -> PathBuf { crate::notes::root().join("words.txt") }
fn pc() -> String { std::env::var("COMPUTERNAME").ok().filter(|n| !n.trim().is_empty()).unwrap_or_else(|| "This PC".into()) }

/// Every line of the lists with its section, without what this file keeps for itself. A line before the first section is a fix.
fn entries(text: &str) -> Vec<Line> {
    text::lines(text).into_iter().filter(|(s, _)| s != REMOVED && s != TAKEN)
        .map(|(s, l)| (if s.is_empty() { super::words::WORDS.into() } else { s }, l.to_string())).collect()
}
fn removed(his: &str) -> HashSet<Line> {
    in_section(his, REMOVED).filter_map(|l| l.split_once(": ")).map(|(s, l)| (s.to_string(), l.to_string())).collect()
}

/// The whole list: the start list without what he took out, then his own lines, each one once.
pub(super) fn whole(his: &str) -> String {
    let (gone, mut seen) = (removed(his), HashSet::new());
    let mut all: Vec<(String, Vec<String>)> = vec![];
    for (s, l) in entries(START).into_iter().filter(|e| !gone.contains(e)).chain(entries(his)) {
        if !seen.insert((s.clone(), l.clone())) { continue; }
        match all.iter_mut().find(|(n, _)| *n == s) { Some((_, lines)) => lines.push(l), None => all.push((s, vec![l])) }
    }
    all.iter().map(|(s, l)| format!("[{s}]\n{}\n\n", l.join("\n"))).collect()
}

fn add(his: &str, section: &str, line: &str) -> R<String> {
    if in_section(his, section).any(|l| l == line) { return Ok(his.into()); }
    set_line(if his.trim().is_empty() { HEAD } else { his }, section, None, Some(line))
}
fn drop(his: &str, section: &str, line: &str) -> R<String> {
    if in_section(his, section).any(|l| l == line) { without(his, section, line) } else { Ok(his.into()) }
}

/// His file after the whole list was changed to `after`.
pub(super) fn changed(his: &str, after: &str) -> R<String> {
    let (before, after) = (entries(&whole(his)), entries(after));
    let (was, now): (HashSet<_>, HashSet<_>) = (before.iter().collect(), after.iter().collect());
    let start: HashSet<Line> = entries(START).into_iter().collect();
    let mut t = his.to_string();
    for (s, l) in before.iter().filter(|e| !now.contains(e)) { t = add(&drop(&t, s, l)?, REMOVED, &format!("{s}: {l}"))?; }
    for e in after.iter().filter(|e| !was.contains(e)) {
        t = drop(&t, REMOVED, &format!("{}: {}", e.0, e.1))?;
        if !start.contains(e) { t = add(&t, &e.0, &e.1)?; }
    }
    Ok(t)
}

fn typed(e: &Line) -> Option<String> { (e.0 == TYPING).then(|| e.1.split_once(" = ").map(|x| x.1.trim().to_lowercase())).flatten() }

/// His file with what the old list of this computer has and it lacks. None when there is nothing to write.
/// What stands in his file counts: a line he took out stays out, and a pair for the same typed word stays as it is there.
fn take_over(his: &str, old: &str, pc: &str) -> R<Option<String>> {
    let old = entries(old);
    if old.is_empty() || in_section(his, TAKEN).any(|l| l == pc) { return Ok(None); }
    let (start, gone, have) = (entries(START), removed(his), entries(&whole(his)));
    let pairs: HashSet<String> = have.iter().filter_map(typed).collect();
    let mut t = his.to_string();
    for e in &old {
        if start.contains(e) || gone.contains(e) || have.contains(e) || typed(e).is_some_and(|w| pairs.contains(&w)) { continue; }
        t = add(&t, &e.0, &e.1)?;
    }
    // Only the first computer says what he took out of the start list. A later one may have an older list, without the newer lines.
    if in_section(his, TAKEN).next().is_none() {
        for e in start.iter().filter(|e| !old.contains(e) && !entries(his).contains(e)) { t = add(&t, REMOVED, &format!("{}: {}", e.0, e.1))?; }
    }
    if t.trim().is_empty() { return Ok(None); } // nothing of his anywhere: no file
    add(&t, TAKEN, pc).map(Some)
}

/// His file as it is now. The caller holds `notes::saving`.
fn read_in(root: &Path, old: &Path, pc: &str) -> R<String> {
    let p = root.join("words.txt");
    let his = crate::notes::read(&p)?; // "" only when there is none
    if in_section(&his, TAKEN).any(|l| l == pc) { return Ok(his); }
    let old = match crate::notes::read(old) { Ok(t) => t, Err(e) => { super::log(&format!("words: the old list cannot be read, later again: {e}")); return Ok(his); } };
    let Some(all) = take_over(&his, &old, pc)? else { return Ok(his) };
    // Without its folder, or while OneDrive holds the file, his words work from the old list, and the next look writes them.
    if !root.is_dir() { return Ok(all); }
    if let Err(e) = crate::notes::write_atomic(&p, &all) { super::log(&format!("words: not taken over yet: {e}")); }
    Ok(all)
}

/// The whole list as it is now, with his own lines.
pub(super) fn read() -> R<String> {
    let _saving = crate::notes::saving();
    read_in(&crate::notes::root(), &text::old_dir().join("words.txt"), &pc()).map(|his| whole(&his))
}

/// Changes the whole list through `f` and writes what is his. Gives the whole list as it is after that.
pub(super) fn change(f: impl FnOnce(&str) -> R<String>) -> R<String> {
    let _saving = crate::notes::saving();
    change_in(&crate::notes::root(), &text::old_dir().join("words.txt"), &pc(), f)
}
fn change_in(root: &Path, old: &Path, pc: &str, f: impl FnOnce(&str) -> R<String>) -> R<String> {
    if !root.is_dir() { return Err(format!("The Life OS folder is not there. {}", crate::homedir::why_gone(root))); }
    let his = read_in(root, old, pc)?;
    let new = changed(&his, &f(&whole(&his))?)?;
    if new != his { crate::notes::write_atomic(&root.join("words.txt"), &new)?; }
    Ok(whole(&new))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dictation::words::{add_spelling, add_typing};
    use std::fs;

    const MINE: &str = "\n[typing]\nbecause = bc\nto-morrow = tmrw\n\n[spelling]\nFrieren\nlast\n";
    /// The start list with the line ends the tests write: git on Windows gives it others.
    fn start() -> String { START.replace("\r\n", "\n") }
    /// The old list as it was in the code, with his lines under it.
    fn old() -> String { format!("{}{MINE}", start()) }
    fn has(his: &str, section: &str) -> Vec<String> { in_section(&whole(his), section).map(String::from).collect() }

    struct Dirs { root: PathBuf, old: PathBuf }
    fn dirs(name: &str, old: Option<&str>) -> Dirs {
        let d = std::env::temp_dir().join(format!("life-os-words-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("Life OS")).unwrap();
        if let Some(t) = old { fs::write(d.join("old.txt"), t).unwrap(); }
        Dirs { root: d.join("Life OS"), old: d.join("old.txt") }
    }
    impl Dirs {
        fn read(&self, pc: &str) -> R<String> { read_in(&self.root, &self.old, pc) }
        fn file(&self) -> Option<String> { fs::read_to_string(self.root.join("words.txt")).ok() }
        fn change(&self, pc: &str, f: impl FnOnce(&str) -> R<String>) -> R<String> { change_in(&self.root, &self.old, pc, f) }
    }

    #[test]
    fn the_old_list_of_the_code_and_the_start_list_are_the_same() {
        let mut was: Vec<_> = entries(include_str!("../../dictation/words.txt"));
        was.retain(|(s, _)| s != TYPING && s != text::SPELLING); // on his laptop his own lines may stand in it
        for e in entries(START) { assert!(was.contains(&e), "{e:?} is not in words.txt, so a first start would take it for one he removed"); }
    }

    #[test]
    fn his_lines_are_taken_over_once_and_the_old_file_stays() {
        let d = dirs("once", Some(&old()));
        let his = d.read("LAPTOP").unwrap();
        assert_eq!((has(&his, TYPING), has(&his, "spelling")), (vec!["because = bc".to_string(), "to-morrow = tmrw".into()], vec!["Frieren".to_string(), "last".into()]));
        assert_eq!(d.file().unwrap(), his);
        assert!(!his.contains("Erakantos") && !his.contains("[removed]"), "the start list stays in the code: {his}");
        assert!(has(&his, "words").iter().any(|l| l.starts_with("Erakantos = ")) && has(&his, "commands").len() > 20);
        assert_eq!(d.read("LAPTOP").unwrap(), his, "a second time changes nothing");
        assert_eq!(fs::read_to_string(&d.old).unwrap(), old());
        // One he takes out stays out, also when its marker line is lost and the old list is read again.
        d.change("LAPTOP", |t| without(t, TYPING, "because = bc")).unwrap();
        let his = d.read("LAPTOP").unwrap();
        assert_eq!(has(&his, TYPING), ["to-morrow = tmrw"]);
        fs::write(d.root.join("words.txt"), his.replace("[taken over]\nLAPTOP\n", "")).unwrap();
        assert_eq!(has(&d.read("LAPTOP").unwrap(), TYPING), ["to-morrow = tmrw"]);
    }

    #[test]
    fn a_computer_that_updates_later_adds_its_own_and_brings_nothing_back() {
        let d = dirs("later", Some(&old()));
        d.read("LAPTOP").unwrap();
        d.change("LAPTOP", |t| without(t, "spelling", "Frieren")).unwrap();
        d.change("LAPTOP", |t| add_typing(t, "bc", "before Christ")).unwrap(); // the old pair gave way
        // The other one has the same old list and a word more, and lacks a line of the start list: it may only be older.
        let there = format!("{}Mochi\n", old().replace("bossa = bossa|bosa|bóssa|bosser\n", ""));
        assert!(!there.contains("bossa = "));
        fs::write(&d.old, there).unwrap();
        let his = d.read("DESKTOP").unwrap();
        assert_eq!(has(&his, "spelling"), ["last", "Mochi"]);
        assert_eq!(has(&his, TYPING), ["to-morrow = tmrw", "before Christ = bc"]);
        assert!(has(&his, "words").iter().any(|l| l.starts_with("bossa = ")));
        assert_eq!(d.read("DESKTOP").unwrap(), his);
        // A pair with other words for the same typed one: the one in his file counts.
        fs::write(&d.old, format!("{START}\n[typing]\nbecause of = BC\n")).unwrap();
        assert_eq!(has(&d.read("THIRD").unwrap(), TYPING), ["to-morrow = tmrw", "before Christ = bc"]);
    }

    #[test]
    fn a_word_of_the_start_list_that_he_took_out_does_not_come_back() {
        // Taken out in the old list, and one of its lines changed.
        let d = dirs("start", Some(&start().replace("samba = samba|sambah|sam ba|sambba\n", "").replace("github = git hub\n", "GitHub = git hub\n")));
        let his = d.read("LAPTOP").unwrap();
        let words = has(&his, "words");
        assert!(!words.iter().any(|l| l.starts_with("samba")) && !words.contains(&"github = git hub".to_string()) && words.contains(&"GitHub = git hub".to_string()), "{his}");
        // Taken out now, and put in again.
        d.change("LAPTOP", |t| without(t, "prioritise", "Valheim")).unwrap();
        assert!(!has(&d.read("LAPTOP").unwrap(), "prioritise").contains(&"Valheim".to_string()));
        d.change("LAPTOP", |t| set_line(t, "prioritise", None, Some("Valheim"))).unwrap();
        let his = d.read("LAPTOP").unwrap();
        assert!(has(&his, "prioritise").contains(&"Valheim".to_string()) && !his.contains("Valheim"), "it is the one of the start list again");
    }

    #[test]
    fn nothing_is_written_while_a_file_cannot_be_read() {
        // The old list is locked: his file is not made, and the next look takes it over.
        let d = dirs("locked", None);
        fs::create_dir(&d.old).unwrap(); // a folder cannot be read as a file
        assert_eq!((d.read("LAPTOP").unwrap(), d.file()), (String::new(), None));
        d.change("LAPTOP", |t| add_spelling(t, "Mochi")).unwrap(); // he adds one meanwhile
        fs::remove_dir(&d.old).unwrap();
        fs::write(&d.old, old()).unwrap();
        assert_eq!(has(&d.read("LAPTOP").unwrap(), "spelling"), ["Mochi", "Frieren", "last"]);
        // His own file is no text: it is neither read as empty nor written.
        let bad = [0xff, 0xfe, 0x00, 0x41];
        fs::write(d.root.join("words.txt"), bad).unwrap();
        assert!(d.read("LAPTOP").is_err() && d.change("LAPTOP", |t| add_spelling(t, "Kimchi")).is_err());
        assert_eq!(fs::read(d.root.join("words.txt")).unwrap(), bad);
        // Without the Life OS folder his words still work, and no folder is made for them.
        fs::remove_dir_all(&d.root).unwrap();
        assert_eq!(has(&d.read("LAPTOP").unwrap(), "spelling"), ["Frieren", "last"]);
        assert!(d.change("LAPTOP", |t| add_spelling(t, "Kimchi")).is_err() && !d.root.exists());
    }

    #[test]
    fn no_file_without_words_of_his() {
        for old in [Some(START), Some(""), None] {
            let d = dirs("none", old);
            assert_eq!((d.read("LAPTOP").unwrap(), d.file()), (String::new(), None), "{old:?}");
        }
        let d = dirs("fresh", None);
        d.change("LAPTOP", |t| add_spelling(t, "Mochi")).unwrap();
        d.change("LAPTOP", |t| add_spelling(t, "Mochi")).unwrap();
        assert_eq!(d.file().unwrap(), format!("{HEAD}\n[spelling]\nMochi\n"));
    }

    #[test]
    fn hand_edits_and_odd_words_stay() {
        let hand = "# mine\r\n\r\n[typing]\r\nremoved: x = rx\r\n[old section]\r\nkeep me\r\n";
        let t = changed(hand, &add_typing(&whole(hand), "e", "every: day, last · 🙂").unwrap()).unwrap();
        assert!(t.starts_with("# mine\r\n\r\n[typing]\r\nremoved: x = rx\r\nevery: day, last · 🙂 = e\r\n") && t.contains("[old section]\r\nkeep me\r\n"), "{t}");
        let t = changed(&t, &without(&whole(&t), TYPING, "removed: x = rx").unwrap()).unwrap();
        assert_eq!(has(&t, TYPING), ["every: day, last · 🙂 = e"]);
        assert!(removed(&t).contains(&(TYPING.into(), "removed: x = rx".into())));
    }
}
