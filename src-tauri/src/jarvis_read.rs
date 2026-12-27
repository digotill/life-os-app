//! What Jarvis reads by itself: the text files of the Life OS folder. Three small tools open a file, find words and list
//! names, and none of them writes.
//! What stays shut: names that start with `_` or `.` (the app's own, private photos, Documents, the small list, the old Health
//! book), the money and the calendar, which have tools of their own, and every picture.
//! A path is walked name by name along what the folders really hold. So `..`, a drive, the short name of a file, a name with a
//! dot behind it or a stream is never found, and a link is not followed at all.

use crate::notes::{hidden, plain, root};
use fancy_regex::{Regex, RegexBuilder};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

type R<T> = Result<T, String>;

pub(crate) const READ: &str = "read_file";
pub(crate) const FIND: &str = "find_words";
pub(crate) const LIST: &str = "list_files";
pub(crate) fn reads(tool: &str) -> bool { [READ, FIND, LIST].contains(&tool) }

const PICTURES: [&str; 13] = ["png", "jpg", "jpeg", "jfif", "webp", "gif", "bmp", "tif", "tiff", "heic", "heif", "avif", "svg"];
/// What one answer of a tool may hold: lines of a file, letters in all, lines with the words, names.
const LINES: usize = 2000;
const LETTERS: usize = 60_000;
const HITS: usize = 200;
const NAMES: usize = 400;
/// A larger file is none that he writes by hand.
const BIG: u64 = 4 << 20;

/// Whether a place inside the folder is shut, by its names from the top.
fn shut(names: &[String]) -> bool {
    let small: Vec<String> = names.iter().map(|n| n.to_lowercase()).collect();
    small.iter().any(|n| hidden(n) || n == "calendar") || small.first().is_some_and(|n| n == "money" || n == "tools") // `tools/`: what Make wrote, and what those tools keep
        || small.last().and_then(|n| n.rsplit_once('.')).is_some_and(|(_, end)| PICTURES.contains(&end))
}

struct Entry { names: Vec<String>, path: PathBuf, folder: bool, size: u64, at: SystemTime }
impl Entry { fn rel(&self) -> String { self.names.join("/") } }

/// What is open in one folder. A link is not there: it could lead out.
fn entries(dir: &Path, above: &[String]) -> Vec<Entry> {
    std::fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| {
        let kind = e.file_type().ok().filter(|k| !k.is_symlink())?;
        let mut names = above.to_vec();
        names.push(e.file_name().into_string().ok()?);
        if shut(&names) { return None; }
        let m = e.metadata().ok()?;
        Some(Entry { names, path: e.path(), folder: kind.is_dir(), size: m.len(), at: m.modified().unwrap_or(SystemTime::UNIX_EPOCH) })
    }).collect()
}

/// Every open file below a place, the newest first.
fn below(top: Entry) -> Vec<Entry> {
    let (mut open, mut files) = (vec![top], vec![]);
    while let Some(e) = open.pop() {
        if e.folder { open.extend(entries(&e.path, &e.names)); } else { files.push(e); }
    }
    files.sort_by(|a, b| b.at.cmp(&a.at).then_with(|| a.names.cmp(&b.names)));
    files
}

/// The place that Claude names, "" for the whole folder.
fn way(home: &Path, asked: &str) -> R<Entry> {
    let no = || format!("Jarvis may not open this: {asked}. Only files of the Life OS folder are open, no picture, not the money and not the calendar: those two have a tool.");
    let mut at = Entry { names: vec![], path: home.to_path_buf(), folder: true, size: 0, at: SystemTime::UNIX_EPOCH };
    let p = asked.trim().replace('\\', "/");
    let base = home.to_string_lossy().replace('\\', "/") + "/";
    let p = match p.get(..base.len()) { Some(head) if head.eq_ignore_ascii_case(&base) => &p[base.len()..], _ => &p };
    if p.starts_with('/') || p.contains(':') { return Err(no()); }
    let names: Vec<String> = p.split('/').filter(|n| !n.is_empty() && *n != ".").map(String::from).collect();
    if shut(&names) { return Err(no()); } // also `..`, which starts with a dot
    for name in names {
        let small = name.to_lowercase();
        at = entries(&at.path, &at.names).into_iter().find(|e| e.names.last().is_some_and(|n| n.to_lowercase() == small))
            .ok_or_else(|| format!("There is no {asked}. {LIST} shows the names."))?;
    }
    Ok(at)
}

/// The file that a path names, for a tool that changes its text: only what is open here.
pub(crate) fn path(file: &str) -> R<PathBuf> { way(&root(), file).map(|e| e.path) }

/// The words of a text file. None for a file of another kind.
fn words(e: &Entry) -> Option<String> {
    if e.size > BIG { return None; }
    let t = String::from_utf8(std::fs::read(&e.path).ok()?).ok()?;
    (!t.contains('\0')).then(|| plain(&t))
}

fn read_file(home: &Path, file: &str, from: usize) -> R<(String, String)> {
    let e = way(home, file)?;
    if e.folder { return Err(format!("{file} is a folder. {LIST} shows what is in it.")); }
    let text = words(&e).ok_or_else(|| format!("{file} is no text file, or it is too large to open."))?;
    if text.trim().is_empty() { return Ok((e.rel(), "This file is empty.".into())); }
    let (mut out, mut next) = (String::new(), None);
    for (i, l) in text.lines().enumerate().skip(from.max(1) - 1) {
        if i + 1 >= from.max(1) + LINES || (!out.is_empty() && out.len() + l.len() > LETTERS) { next = Some(i + 1); break; }
        out += &cut(l, LETTERS);
        out.push('\n');
    }
    if out.is_empty() { return Err(format!("{file} has only {} lines.", text.lines().count())); }
    if let Some(n) = next { out += &format!("[The file goes on. Read it again with from_line {n}.]"); }
    Ok((e.rel(), out))
}

fn cut(l: &str, most: usize) -> String { if l.chars().count() > most { l.chars().take(most).collect::<String>() + "…" } else { l.into() } }

/// Capital letters do not count. What is no pattern is searched as it stands.
fn pattern(find: &str) -> R<Regex> {
    if find.trim().is_empty() { return Err("Give the words to find.".into()); }
    let make = |p: &str| RegexBuilder::new(p).case_insensitive(true).backtrack_limit(100_000).build();
    make(find).or_else(|_| make(&fancy_regex::escape(find))).map_err(|_| "Those words cannot be searched. Use fewer.".into())
}

fn find_words(home: &Path, find: &str, place: &str) -> R<String> {
    let (want, top) = (pattern(find)?, way(home, place)?);
    let (mut out, mut hits, mut more) = (String::new(), 0, 0);
    for e in below(top) {
        for (i, l) in words(&e).unwrap_or_default().lines().enumerate() {
            if !want.is_match(l).map_err(|_| "This pattern is too hard. Use plain words.")? { continue; }
            if hits == HITS || out.len() > LETTERS { more += 1; continue; }
            hits += 1;
            out += &format!("{}:{}: {}\n", e.rel(), i + 1, cut(l.trim(), 400));
        }
    }
    if hits == 0 { return Ok("No line has these words.".into()); }
    if more > 0 { out += &format!("[{more} more lines have them. Use more words, or look in one folder.]"); }
    Ok(out)
}

fn list_files(home: &Path, place: &str, name: &str) -> R<String> {
    let name = name.trim().trim_matches('*').to_lowercase();
    let files: Vec<Entry> = below(way(home, place)?).into_iter().filter(|e| e.names.last().is_some_and(|n| n.to_lowercase().contains(&name))).collect();
    if files.is_empty() { return Ok("There is no such file.".into()); }
    let mut out: String = files.iter().take(NAMES).map(|e| e.rel() + "\n").collect();
    if files.len() > NAMES { out += &format!("[{} older files are not in this list. Look in one folder, or give a part of the name.]", files.len() - NAMES); }
    Ok(out)
}

/// One look: what Claude gets, and the file that was opened, for the names under the answer.
pub(crate) fn look(tool: &str, args: &Value) -> R<(String, Option<String>)> { look_in(&root(), tool, args) }

fn look_in(home: &Path, tool: &str, args: &Value) -> R<(String, Option<String>)> {
    let s = |k: &str| args[k].as_str().unwrap_or("");
    match tool {
        READ => read_file(home, s("file"), args["from_line"].as_u64().unwrap_or(1) as usize).map(|(file, text)| (text, Some(file))),
        FIND => find_words(home, s("words"), s("place")).map(|t| (t, None)),
        LIST => list_files(home, s("place"), s("name")).map(|t| (t, None)),
        _ => Err("No such tool".into()),
    }
}

pub(crate) fn tools() -> Vec<Value> {
    let text = |about: &str| json!({ "type": "string", "description": about });
    let place = text("A folder or a file, such as journal or lists/Food.md. Left out: everywhere.");
    let tool = |name: &str, about: &str, props: Value, required: &[&str]| json!({ "name": name, "description": about, "input_schema": { "type": "object", "properties": props, "required": required } });
    vec![
        tool(READ, "Open a text file of the person's Life OS folder and get its lines as they stand. The path is from that folder, such as notes/Ideas.md. A long file comes in parts: from_line says where to go on.", json!({ "file": text("The path from the folder."), "from_line": { "type": "integer" } }), &["file"]),
        tool(FIND, "Find every line that has these words, in all files or in one place. Each line comes with its file and number, the files changed last first. Use it before you open files, to know which one. words is plain text or a regular expression, and capital letters do not count: write a|b for one of two words, for example in English and in Portuguese.", json!({ "words": text("Plain words or a regular expression."), "place": place }), &["words"]),
        tool(LIST, "The names of the files, the ones changed last first. name keeps those with this part in their name, such as 2026-12.", json!({ "place": place, "name": text("A part of the name.") }), &[]),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A made-up Life OS folder, with something in each place that has to stay shut.
    fn home(name: &str) -> PathBuf {
        let top = std::env::temp_dir().join(format!("lifeos-look-{name}-{}", std::process::id()));
        let home = top.join("Life OS");
        let put = |p: PathBuf, t: &str| { std::fs::create_dir_all(p.parent().unwrap()).unwrap(); std::fs::write(p, t).unwrap(); };
        for f in ["todo.md", "notes/Kite ideas.md", "journal/2026-12-22.md", "Money notes.md", "notes/money/plan.md"] { put(home.join(f), &format!("# {f}\r\n\r\nThe zebra is open in {f}\r\n")); }
        for f in ["_jarvis.md", "_health/health.md", "_documents/a.md", "notes/_private/a.md", ".claude/x.md", "money/2026-12.md", "money/deep/a.md", "calendar/Work.md", "notes/Calendar/a.md", "tools/Tea timer/about.md", "tools/Tea timer/kept.json", "notes/pic.PNG", "notes/pic.svg"] { put(home.join(f), "The zebra is shut"); }
        put(top.join("outside.md"), "The zebra is outside");
        std::fs::write(home.join("notes/data.bin"), [0u8, 159, 146, 150]).unwrap();
        home
    }

    #[test]
    fn every_shut_place_stays_shut_in_all_three() {
        let h = home("shut");
        let see = |tool: &str, args: Value| look_in(&h, tool, &args);
        for bad in ["_jarvis.md", "_JARVIS.md", "_health/health.md", "_documents/a.md", "notes/_private/a.md", ".claude/x.md", "money/2026-12.md", "Money/2026-12.md", "MONEY\\deep\\a.md", "money", "money./2026-12.md", "money /2026-12.md", "MONEY~1/2026-12.md", "CLAUDE~1/x.md",
            "calendar/Work.md", "notes/calendar/a.md", "tools", "Tools/Tea timer/about.md", "tools/Tea timer/kept.json", "notes/pic.PNG", "notes/pic.svg", "notes/pic.svg.", "../outside.md", "notes/../../outside.md", "notes/../todo.md", "C:/x.md", "/etc/hosts", r"\\pc\share\x.md", "//pc/share/x.md", "todo.md:stream", "todo.md::$DATA", "TODO~1.MD"] {
            for (tool, key) in [(READ, "file"), (FIND, "place"), (LIST, "place")] {
                let mut args = json!({ "words": "zebra" });
                args[key] = bad.into();
                assert!(see(tool, args).is_err(), "{tool} {bad}");
            }
        }
        let (all, names) = (see(FIND, json!({ "words": "zebra" })).unwrap().0, see(LIST, json!({})).unwrap().0);
        assert!(!all.contains("shut") && !all.contains("outside") && all.lines().count() == 5, "{all}");
        assert!(names.lines().count() == 6 && names.contains("notes/data.bin") && names.contains("notes/money/plan.md") && !names.to_lowercase().contains("pic."), "{names}");
        // The whole path is the same file, and so is one with other capital letters.
        let whole = h.join("notes").join("Kite ideas.md").to_string_lossy().into_owned();
        for ok in ["notes/Kite ideas.md", r"notes\kite IDEAS.md", "./notes/Kite ideas.md", &whole] { assert_eq!(see(READ, json!({ "file": ok })).unwrap(), ("# notes/Kite ideas.md\n\nThe zebra is open in notes/Kite ideas.md\n".into(), Some("notes/Kite ideas.md".into())), "{ok}"); }
        assert!(see(READ, json!({ "file": "notes" })).unwrap_err().contains("folder") && see(READ, json!({ "file": "notes/data.bin" })).unwrap_err().contains("no text") && see("delete_file", json!({})).is_err());
        let top = h.parent().unwrap();
        assert!(top.ends_with(format!("lifeos-look-shut-{}", std::process::id())));
        std::fs::remove_dir_all(top).unwrap();
    }

    #[test]
    fn a_link_leads_nowhere() {
        let h = home("link");
        let (far, dir) = (h.parent().unwrap().join("far"), h.join("notes").join("far"));
        std::fs::create_dir_all(&far).unwrap();
        std::fs::write(far.join("x.md"), "The zebra is far").unwrap();
        // A junction needs no right of an admin, a link does: whichever this computer makes.
        let made = std::os::windows::fs::symlink_dir(&far, &dir).is_ok() || std::process::Command::new("cmd").args(["/C", "mklink", "/J"]).arg(&dir).arg(&far).output().is_ok_and(|o| o.status.success());
        if made && std::fs::symlink_metadata(&dir).is_ok_and(|m| m.file_type().is_symlink()) {
            assert!(look_in(&h, READ, &json!({ "file": "notes/far/x.md" })).is_err());
            assert!(!look_in(&h, FIND, &json!({ "words": "zebra" })).unwrap().0.contains("far"));
            let _ = std::fs::remove_dir(&dir); // the link alone
        } else { println!("no link can be made here"); }
    }

    #[test]
    fn a_long_file_comes_in_parts_and_a_bad_pattern_is_plain_words() {
        let h = home("long");
        std::fs::write(h.join("notes/Long.md"), (1..=2500).map(|n| format!("line {n}\n")).collect::<String>()).unwrap();
        let read = |from: u64| look_in(&h, READ, &json!({ "file": "notes/Long.md", "from_line": from }));
        let first = read(1).unwrap().0;
        assert!(first.starts_with("line 1\n") && first.contains("line 2000\n") && first.ends_with("from_line 2001.]") && !first.contains("line 2001\n"));
        let rest = read(2001).unwrap().0;
        assert!(rest.starts_with("line 2001\n") && rest.ends_with("line 2500\n"));
        assert!(read(9000).unwrap_err().contains("2500 lines"));
        std::fs::write(h.join("notes/Odd.md"), "Is it (open\nSÃO JOÃO\n").unwrap();
        let find = |w: &str| look_in(&h, FIND, &json!({ "words": w })).unwrap().0;
        assert_eq!((find("(open").as_str(), find("são|zzz").as_str()), ("notes/Odd.md:1: Is it (open\n", "notes/Odd.md:2: SÃO JOÃO\n"));
        assert!(find("line").ends_with("[2300 more lines have them. Use more words, or look in one folder.]") && find("nobody wrote this") == "No line has these words.");
        assert!(look_in(&h, FIND, &json!({ "words": " " })).is_err());
        assert_eq!(look_in(&h, LIST, &json!({ "place": "journal", "name": "*2026-12*" })).unwrap().0, "journal/2026-12-22.md\n");
    }
}
