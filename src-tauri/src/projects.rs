//! The groups of the Projects page, one Markdown file each:
//!   projects\<Title>.md   `# Title`, `Area:`, `Colour: Teal`, `Due:`, `## Steps` with `- [ ] step (2026-12-22)`. Older files also
//!                         have `Status:`, `Budget: 3350`, `Spent: 618`. `- [ ] Exam: Final` and `- [ ] Due: Essay` are tasks with a kind.
//!   work\<Name>.md        what the old Work page wrote: `Type: Course`, `Details: Online`, then tasks. Still read. Its first change moves
//!                         it to projects\ (see `settle`), with the old file kept beside it.
//!   <folder>\archive\     put away; never read as active, never deleted
//! Ticking, adding and removing tasks goes through plan.rs (plan_item_*); this file adds the header fields, moving a task,
//! creating and putting away. Every write changes only the lines it is about.

use crate::notes::{item, read, root, write_atomic};
use crate::plan::{add_item, file_stem, list_path, parse_items, remove_line, start_for, Item};
use chrono::NaiveDate;
use serde::Serialize;
use std::{collections::BTreeMap, fs, path::{Path, PathBuf}, time::Duration};

type R<T> = Result<T, String>;

/// A project or a work area. `fields` holds the header lines by lower-case key, `mtime` when its file changed last (0: not known).
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Entry { pub file: String, pub title: String, pub fields: BTreeMap<String, String>, pub items: Vec<Item>, pub mtime: u64 }

const KEYS: [&str; 8] = ["area", "status", "due", "budget", "spent", "type", "details", "colour"];

fn folder_ok(folder: &str) -> R<&'static str> {
    ["projects", "work"].into_iter().find(|f| *f == folder).ok_or(format!("Unknown folder: {folder}"))
}

fn one_line(s: &str) -> String { s.split_whitespace().collect::<Vec<_>>().join(" ") }
fn is_day(s: &str) -> bool { NaiveDate::parse_from_str(s, "%Y-%m-%d").is_ok() }

/// A header line as key and value. `Due: Essay` above the tasks is text someone wrote, not the date of the group.
fn header(l: &str) -> Option<(String, &str)> {
    if item(l).is_some() { return None; }
    let (k, v) = l.split_once(':')?;
    let (k, v) = (k.trim().to_lowercase(), v.trim());
    (KEYS.contains(&k.as_str()) && (k != "due" || v.is_empty() || is_day(v))).then_some((k, v))
}

/// The name of a task that has a kind: it starts with `Exam:` or `Due:` (or `Deadline:`, typed by hand). None for a plain task.
pub fn deadline(text: &str) -> Option<&str> {
    let (k, name) = text.split_once(':')?;
    let (k, name) = (k.trim(), name.trim());
    (!name.is_empty() && ["exam", "due", "deadline"].iter().any(|w| k.eq_ignore_ascii_case(w))).then_some(name)
}

pub fn parse_entry(file: &str, text: &str) -> Entry {
    let mut e = Entry { file: file.into(), title: String::new(), fields: BTreeMap::new(), items: parse_items(text, false), mtime: 0 };
    for l in text.lines() {
        if l.starts_with("## ") { break; }
        if let Some(t) = l.strip_prefix("# ") && e.title.is_empty() { e.title = t.trim().into(); }
        if let Some((k, v)) = header(l) { e.fields.entry(k).or_insert_with(|| v.into()); }
    }
    if e.title.is_empty() { e.title = file.rsplit('/').next().unwrap_or("").trim_end_matches(".md").into(); }
    e
}

pub fn read_in(dir: &Path, folder: &str, archived: bool) -> R<Vec<Entry>> {
    static SEEN: crate::notes::Kept<Entry> = crate::notes::Kept::new();
    let folder = folder_ok(folder)?;
    let (path, prefix) = if archived { (dir.join(folder).join("archive"), format!("{folder}/archive")) } else { (dir.join(folder), folder.to_string()) };
    let Ok(rd) = fs::read_dir(path) else { return Ok(vec![]) };
    let mut out = vec![];
    for e in rd.flatten() {
        let p = e.path();
        if p.extension().is_some_and(|x| x == "md") && p.is_file() {
            let stem = p.file_stem().unwrap_or_default().to_string_lossy().to_string();
            let file = format!("{prefix}/{stem}.md");
            // One file that OneDrive holds does not hide the others. A change reads it first, so nothing is written over it.
            let read = SEEN.of(&e, |t| parse_entry(&file, t)).unwrap_or_else(|_| Entry { title: stem, fields: [("details".to_string(), crate::plan::UNREAD.to_string())].into(), items: vec![], file, mtime: 0 });
            out.push(Entry { mtime: crate::notes::changed(&e), ..read });
        }
    }
    out.sort_by_key(|a| a.title.to_lowercase());
    Ok(out)
}

fn check_field(key: &str, value: &str) -> R<String> {
    if !KEYS.contains(&key) { return Err(format!("Unknown field: {key}")); }
    let v = one_line(value);
    match key {
        "due" if !v.is_empty() && !is_day(&v) => Err(format!("Bad date: {v}")),
        "colour" if !v.chars().all(|c| c.is_ascii_alphabetic()) => Err(format!("Not a colour: {v}")),
        "budget" | "spent" if !v.is_empty() && v.parse::<f64>().is_err() => Err(format!("Not a number: {v}")),
        _ => Ok(v),
    }
}

fn cap(k: &str) -> String { k[..1].to_uppercase() + &k[1..].to_lowercase() }

/// Sets one header line, adds it after the others, or removes it when `value` is empty. The rest stays.
pub fn set_field(text: &str, key: &str, value: &str) -> R<String> {
    let key = key.to_lowercase();
    let value = check_field(&key, value)?;
    let mut v: Vec<String> = text.lines().map(String::from).collect();
    let end = v.iter().position(|l| l.starts_with("## ") || item(l).is_some()).unwrap_or(v.len());
    let has = |l: &str, k: &str| header(l).is_some_and(|h| h.0 == k);
    let line = format!("{}: {value}", cap(&key));
    // The Work page called the area `Type:`, so a new area takes the place of that line.
    match (0..end).find(|&i| has(&v[i], &key)).or_else(|| (0..end).find(|&i| key == "area" && has(&v[i], "type"))) {
        Some(i) if value.is_empty() => { v.remove(i); }
        Some(i) => v[i] = line,
        None if value.is_empty() => {}
        None => match (0..end).rev().find(|&i| header(&v[i]).is_some()) {
            Some(i) => v.insert(i + 1, line),
            None => {
                let at = v.iter().position(|l| l.starts_with("# ")).map_or(0, |i| i + 1);
                v.splice(at..at, [String::new(), line]);
            }
        },
    }
    let mut s = v.join("\n");
    s.push('\n');
    Ok(s)
}

/// A new name for the group. The file keeps its own name, so links to it stay right.
pub fn set_title(text: &str, title: &str) -> R<String> {
    let title = one_line(title);
    if title.is_empty() { return Err("Give it a name".into()); }
    let mut v: Vec<String> = text.lines().map(String::from).collect();
    let end = v.iter().position(|l| l.starts_with("## ")).unwrap_or(v.len());
    match (0..end).find(|&i| v[i].starts_with("# ")) {
        Some(i) => v[i] = format!("# {title}"),
        None => { v.splice(0..0, [format!("# {title}"), String::new()]); }
    }
    Ok(v.join("\n") + "\n")
}

// ---- The old Work files ----

/// What the kept Work file is called. It is no .md, so no page and no search reads it, and names with `_` in front stay shut for Jarvis.
fn old_copy(stem: &str) -> String { format!("_{stem} (old Work file).txt") }

/// Where a file of work\ went when it is not there any more. None when it did not move.
pub(crate) fn moved_to(old: &Path) -> Option<PathBuf> {
    let folder = old.parent().filter(|p| p.file_name().is_some_and(|n| n == "work"))?;
    let stem = old.file_stem()?.to_string_lossy();
    let home = folder.with_file_name("projects");
    let new = home.join(format!("{stem}.md"));
    (!old.exists() && new.is_file() && home.join(old_copy(&stem)).is_file()).then_some(new)
}

/// The two pages became one: a file of work\ moves to projects\ on its first change. Not one line is touched, so a line number
/// that a page holds still fits, and a copy of the old file stays beside the new one. Returns the file as it is called now.
/// The copy comes first and the move is one step of Windows, so a stop half way leaves the old file where it was.
pub(crate) fn settle(dir: &Path, file: &str) -> R<String> {
    // A tick on the phone can have waited since the file was a goal.
    if file.starts_with("goals/") { return crate::goals::now_at(dir, file).ok_or("That list is gone. Reload.".into()); }
    if !file.starts_with("work/") { return Ok(file.into()); }
    let from = list_path(dir, file)?;
    let stem = from.file_stem().unwrap_or_default().to_string_lossy().to_string();
    if !from.is_file() {
        // It moved after the page read it, or while a change on the phone waited for the laptop.
        return moved_to(&from).map(|_| format!("projects/{stem}.md")).ok_or("That project is gone. Reload.".into());
    }
    let home = dir.join("projects");
    fs::create_dir_all(&home).map_err(|e| e.to_string())?;
    let was = fs::read(&from).map_err(|e| format!("Could not read {}: {e}", from.display()))?;
    let free = |n: &str| !home.join(format!("{n}.md")).exists() && !home.join("archive").join(format!("{n}.md")).exists()
        // A copy with the same text was left by a move that stopped half way.
        && match fs::read(home.join(old_copy(n))) { Ok(c) => c == was, Err(e) => e.kind() == std::io::ErrorKind::NotFound };
    let (mut name, mut n) = (stem.clone(), 1);
    while !free(&name) {
        n += 1;
        if n > 99 { return Err(format!("No free name for {stem} in projects")); }
        name = format!("{stem} {n}");
    }
    let copy = home.join(old_copy(&name));
    fs::write(&copy, &was).map_err(|e| format!("Could not keep the old file: {e}"))?;
    let to = home.join(format!("{name}.md"));
    let mut last = String::new();
    for i in 0..4 {
        if i > 0 { std::thread::sleep(Duration::from_millis(250)); } // OneDrive can hold the file a moment.
        match crate::notes::claim(&from, &to) { Ok(()) => return Ok(format!("projects/{name}.md")), Err(e) => last = e.to_string() }
    }
    let _ = fs::remove_file(&copy);
    Err(format!("Could not move {}: {last}", from.display()))
}

/// A name in this folder that no file has, put away or not. An old Work file will want its own name here one day.
pub(crate) fn free_name(dir: &Path, folder: &str, stem: &str) -> String {
    let taken = |n: &str| [folder, &format!("{folder}/archive"), "work"].iter().any(|f| dir.join(f).join(format!("{n}.md")).exists());
    let (mut name, mut n) = (stem.to_string(), 1);
    while taken(&name) { n += 1; name = format!("{stem} {n}"); }
    name
}

/// A file of this page as it is called now, an old Work file moved first.
fn mine(dir: &Path, file: &str) -> R<String> {
    if !file.starts_with("projects/") && !file.starts_with("work/") { return Err(format!("Unknown file: {file}")); }
    settle(dir, file)
}

// ---- Moving a task ----

/// Puts a task line above the task `above` (its line and text), or after the last one. `plain` as in `parse_items`.
pub fn put_item(text: &str, new: &str, above: Option<&(usize, String)>, plain: bool) -> R<String> {
    let Some((line, raw)) = above else { return Ok(add_item(text, new, plain)) };
    let mut v: Vec<&str> = text.lines().collect();
    if v.get(*line) != Some(&raw.as_str()) { return Err("The file changed. Reload and try again.".into()); }
    v.insert(*line, new);
    Ok(v.join("\n") + "\n")
}

/// Moves one task inside its list or to another: a project or todo.md. The new place is written first: a stop half way
/// leaves a task twice, never gone.
pub fn move_in(dir: &Path, from: &str, line: usize, raw: &str, to: &str, above: Option<(usize, String)>) -> R<()> {
    let main = |f: &str| f == "todo.md";
    if parse_items(raw, main(from)).len() != 1 { return Err("Not a task".into()); }
    let (from, to) = (settle(dir, from)?, settle(dir, to)?);
    let (a, b) = (list_path(dir, &from)?, list_path(dir, &to)?);
    let was = read(&a)?;
    let left = remove_line(&was, line, raw)?; // also for another list: nothing is written for a line that is not there
    if from == to {
        if above.as_ref().is_some_and(|x| x.0 == line) { return Ok(()); }
        let above = above.map(|(l, r)| (if l > line { l - 1 } else { l }, r)); // one line less stands above it now
        return write_atomic(&a, &put_item(&left, raw, above.as_ref(), main(&from))?);
    }
    let there = read(&b)?;
    if !b.is_file() && !main(&to) { return Err("That list is gone. Reload.".into()); }
    let start: &str = if there.is_empty() { start_for(&to) } else { &there };
    // Only todo.md takes a line without a box as a task.
    let new = match item(raw) { Some(t) if !crate::notes::has_box(t) => format!("- [ ] {t}"), _ => raw.trim_start().into() };
    let put = put_item(start, &new, above.as_ref(), main(&to))?;
    write_atomic(&b, &put)?;
    // Read again: the first write can wait a second for OneDrive, and what came into this list meanwhile stays.
    read(&a).and_then(|now| write_atomic(&a, &remove_line(&now, line, raw)?)).inspect_err(|_| {
        if read(&b).is_ok_and(|t| t == put) { let _ = if there.is_empty() { fs::remove_file(&b).map_err(|e| e.to_string()) } else { write_atomic(&b, &there) }; }
    })
}

pub fn create_in(dir: &Path, folder: &str, title: &str, fields: &[(String, String)], heading: &str) -> R<String> {
    let folder = folder_ok(folder)?;
    let title = one_line(title);
    let stem = file_stem(&title);
    if stem.is_empty() { return Err("Give it a name".into()); }
    let mut head = String::new();
    for (k, v) in fields {
        let k = k.to_lowercase();
        let v = check_field(&k, v)?;
        if !v.is_empty() { head += &format!("{}: {v}\n", cap(&k)); }
    }
    let name = free_name(dir, folder, &stem);
    write_atomic(&dir.join(folder).join(format!("{name}.md")), &format!("# {title}\n\n{head}\n## {heading}\n\n"))?;
    Ok(format!("{folder}/{name}.md"))
}

/// Moves a project to projects\archive\, keeping both if the name is taken there. Returns where it went, for Undo.
pub fn archive_in(dir: &Path, file: &str) -> R<String> {
    let from = list_path(dir, &mine(dir, file)?)?;
    let to_dir = from.parent().ok_or("Bad path")?.join("archive");
    fs::create_dir_all(&to_dir).map_err(|e| e.to_string())?;
    let stem = from.file_stem().unwrap_or_default().to_string_lossy().to_string();
    let mut to = to_dir.join(format!("{stem}.md"));
    let mut n = 1;
    while to.exists() { n += 1; to = to_dir.join(format!("{stem} {n}.md")); }
    crate::notes::claim(&from, &to).map_err(|e| format!("Could not move {}: {e}", from.display()))?;
    Ok(format!("projects/archive/{}", to.file_name().unwrap_or_default().to_string_lossy()))
}

#[tauri::command(async)]
pub fn proj_list(folder: String, archived: bool) -> R<Vec<Entry>> {
    if folder == "projects" && !archived { crate::goals::move_in(&root()); } // what the start could not move, or OneDrive brought since
    read_in(&root(), &folder, archived)
}

#[tauri::command(async)]
pub fn proj_create(folder: String, title: String, fields: Vec<(String, String)>) -> R<String> {
    let _saving = crate::notes::saving();
    let heading = if folder == "work" { "Items" } else { "Steps" };
    create_in(&root(), &folder, &title, &fields, heading)
}

/// Sets a header line, or the name with the key `title`. Returns the file as it is called now, for the next change.
#[tauri::command(async)]
pub fn proj_set(file: String, key: String, value: String) -> R<String> {
    let _saving = crate::notes::saving();
    let file = mine(&root(), &file)?;
    let p = list_path(&root(), &file)?;
    let text = read(&p)?;
    if text.is_empty() { return Err("That file is gone. Reload.".into()); }
    write_atomic(&p, &if key == "title" { set_title(&text, &value) } else { set_field(&text, &key, &value) }?)?;
    Ok(file)
}

#[tauri::command(async)]
pub fn proj_archive(file: String) -> R<String> { let _saving = crate::notes::saving(); archive_in(&root(), &file) }

#[tauri::command(async)]
pub fn proj_move(file: String, line: usize, raw: String, to: String, above: Option<(usize, String)>) -> R<()> {
    let _saving = crate::notes::saving();
    move_in(&root(), &file, line, &raw, &to, above)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("life-os-proj-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn parse_fields_and_steps() {
        let t = "# Leo's party\n\nArea: Event\nstatus: Doing\nDue: 2027-01-02\nBudget: 3350\nnote: hi\n\n## Steps\n\n- [x] Book hall (2026-12-20)\n- [ ] Cake\nArea: later\n";
        let e = parse_entry("projects/Leo's party.md", t);
        assert_eq!(e.title, "Leo's party");
        assert_eq!(e.fields["status"], "Doing");
        assert_eq!(e.fields["area"], "Event");
        assert!(!e.fields.contains_key("note"));
        assert_eq!(e.items.len(), 2);
        assert_eq!(e.items[0].date.as_deref(), Some("2026-12-20"));
        assert_eq!(parse_entry("work/Sales.md", "Type: Work\n").title, "Sales");
    }

    #[test]
    fn set_field_keeps_hand_edits() {
        let t = "# P\n\nArea: Home\n\nMy own note.\n\n## Steps\n\n- [ ] a\n";
        let t2 = set_field(t, "status", "Doing").unwrap();
        assert_eq!(t2, "# P\n\nArea: Home\nStatus: Doing\n\nMy own note.\n\n## Steps\n\n- [ ] a\n");
        assert_eq!(set_field(&t2, "status", "Done").unwrap(), t2.replace("Doing", "Done"));
        assert_eq!(set_field(&t2, "status", "").unwrap(), t);
        assert_eq!(set_field("# P\n\n## Steps\n", "spent", "618").unwrap(), "# P\n\nSpent: 618\n\n## Steps\n");
        assert!(set_field(t, "due", "soon").is_err());
        assert!(set_field(t, "spent", "lots").is_err());
        assert!(set_field(t, "title", "x").is_err());
        assert!(set_field(t, "colour", "#12968c").is_err());
        assert_eq!(set_field(t, "colour", "Teal").unwrap(), "# P\n\nArea: Home\nColour: Teal\n\nMy own note.\n\n## Steps\n\n- [ ] a\n");
        // A line after the first item is never taken for a header.
        assert_eq!(set_field("# P\n- [ ] a\nArea: x\n", "area", "y").unwrap(), "# P\n\nArea: y\n- [ ] a\nArea: x\n");
    }

    #[test]
    fn create_list_archive_safe() {
        let d = tmp("flow");
        let f = create_in(&d, "projects", "Move: house?", &[("Area".into(), "Home".into()), ("Budget".into(), "".into()), ("Due".into(), "2027-01-02".into())], "Steps").unwrap();
        assert_eq!(f, "projects/Move house.md");
        assert_eq!(create_in(&d, "projects", "Move house", &[], "Steps").unwrap(), "projects/Move house 2.md");
        let got = read_in(&d, "projects", false).unwrap();
        assert_eq!(got.len(), 2);
        assert_eq!(got.iter().find(|e| e.file == f).unwrap().fields["due"], "2027-01-02");
        assert!(got.iter().all(|e| e.mtime > 0 && e.mtime == crate::notes::mtime(&d.join(&e.file))), "the page sorts by the time of the file");
        assert_eq!(archive_in(&d, &f).unwrap(), "projects/archive/Move house.md");
        assert_eq!(read_in(&d, "projects", false).unwrap().len(), 1);
        assert_eq!(read_in(&d, "projects", true).unwrap()[0].file, "projects/archive/Move house.md");
        assert_eq!(create_in(&d, "projects", "Move house", &[], "Steps").unwrap(), "projects/Move house 3.md"); // archived names stay taken
        assert!(archive_in(&d, "projects/../x.md").is_err());
        assert!(archive_in(&d, "goals/x.md").is_err());
        assert!(archive_in(&d, "todo.md").is_err());
        assert!(create_in(&d, "goals", "x", &[], "Steps").is_err());
        assert!(create_in(&d, "work", "..", &[], "Items").is_err());
        assert!(create_in(&d, "work", "x", &[("Due".into(), "nope".into())], "Items").is_err());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_name_changes_and_the_file_stays() {
        assert_eq!(set_title("# Old\n\nArea: Home\n", "  New \n name ").unwrap(), "# New name\n\nArea: Home\n");
        assert_eq!(set_title("Area: Home\n\n## Steps\n\n# not a title\n", "New").unwrap(), "# New\n\nArea: Home\n\n## Steps\n\n# not a title\n");
        assert!(set_title("# Old\n", " ").is_err());
    }

    #[test]
    fn words_of_a_task_give_its_kind() {
        assert_eq!(deadline("Exam: Final"), Some("Final"));
        assert_eq!(deadline("due:Essay: part two"), Some("Essay: part two"));
        assert_eq!(deadline("Deadline : Q1 plan"), Some("Q1 plan"));
        for plain in ["Exam", "Exam:", "Due: ", "Example: a", "Call mum", ""] { assert_eq!(deadline(plain), None, "{plain}"); }
    }

    // ---- The move of the old Work files ----

    /// As Notepad on Windows saves it, with lines that no page can read as a task.
    const BROKEN: &str = "\u{feff}# UX Design Certificate\r\n\r\nType: Course\r\nDetails: Online \u{b7} Module 4 of 8\r\nDue: ask about the essay\r\n\r\n## Items\r\n\r\n\
        - [ ] Module 4 quiz (2026-12-24)\r\n- [ ] EXAM: Final (2026-12-22)\r\n- [x] Due: Essay (2026-13-45)\r\n-[ ] no space\r\n- [] empty box\r\nExam: no list mark\r\n  * [ ] inner step\r\n\r\n## My notes\r\n\r\nRoom 12, bring a pen";

    fn work(name: &str, file: &str, text: &str) -> PathBuf {
        let d = tmp(name);
        fs::create_dir_all(d.join("work")).unwrap();
        fs::write(d.join("work").join(file), text).unwrap();
        d
    }
    fn names(d: &Path) -> Vec<String> {
        let mut v: Vec<String> = fs::read_dir(d.join("projects")).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into()).collect();
        v.sort();
        v
    }

    #[test]
    fn a_work_file_moves_whole_and_leaves_a_copy() {
        let d = work("settle", "UX Design Certificate.md", BROKEN);
        let old = read_in(&d, "work", false).unwrap().remove(0);
        assert_eq!(names(&d), Vec::<String>::new(), "reading moves nothing");
        assert_eq!(old.items.iter().map(|i| i.text.as_str()).collect::<Vec<_>>(), ["Module 4 quiz", "EXAM: Final", "Due: Essay (2026-13-45)", "inner step"]);
        assert!(!old.fields.contains_key("due"), "a line that is no date is not the date of the group");

        assert_eq!(settle(&d, "work/UX Design Certificate.md").unwrap(), "projects/UX Design Certificate.md");
        assert!(read_in(&d, "work", false).unwrap().is_empty());
        assert_eq!(fs::read_to_string(d.join("projects/UX Design Certificate.md")).unwrap(), BROKEN, "every byte moved");
        assert_eq!(fs::read(d.join("projects/_UX Design Certificate (old Work file).txt")).unwrap(), BROKEN.as_bytes(), "every byte kept");
        let new = read_in(&d, "projects", false).unwrap();
        assert_eq!(new.len(), 1, "the copy is no project");
        assert_eq!((&new[0].title, &new[0].fields, &new[0].items), (&old.title, &old.fields, &old.items), "lines and places as before");

        // The first change writes plain line ends and touches one line.
        let text = read(&d.join("projects/UX Design Certificate.md")).unwrap();
        let next = crate::plan::set_done(&text, old.items[0].line, &old.items[0].raw, true).unwrap();
        assert_eq!(next, crate::notes::plain(BROKEN).replace("- [ ] Module 4 quiz", "- [x] Module 4 quiz") + "\n");
        // A date for the group leaves the line someone wrote.
        let next = set_field(&next, "due", "2027-01-15").unwrap();
        assert!(next.contains("\nDue: 2027-01-15\nDue: ask about the essay\n"), "{next}");
        assert_eq!(parse_entry("projects/a.md", &next).fields["due"], "2027-01-15");
        // A new area takes the place of the old type.
        assert!(set_field(&next, "area", "Uni").unwrap().contains("\n\nArea: Uni\nDetails:"));

        // A page that still holds the old path is led to the new file.
        assert_eq!(settle(&d, "work/UX Design Certificate.md").unwrap(), "projects/UX Design Certificate.md");
        assert_eq!(moved_to(&d.join("work/UX Design Certificate.md")), Some(d.join("projects/UX Design Certificate.md")));
        assert_eq!(moved_to(&d.join("goals/UX Design Certificate.md")), None);
        assert!(settle(&d, "work/Never there.md").is_err());
        assert!(settle(&d, "work/../todo.md").is_err());
        assert_eq!(settle(&d, "todo.md").unwrap(), "todo.md");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_work_file_never_lands_on_another() {
        let d = work("clash", "Thesis.md", "# Thesis\n\n## Items\n\n- [ ] Exam: Defence\n");
        for f in ["projects/Thesis.md", "projects/archive/Thesis 2.md"] {
            fs::create_dir_all(d.join(f).parent().unwrap()).unwrap();
            fs::write(d.join(f), "# Mine\n").unwrap();
        }
        fs::write(d.join("projects/_Thesis 3 (old Work file).txt"), "kept from before").unwrap();
        assert_eq!(settle(&d, "work/Thesis.md").unwrap(), "projects/Thesis 4.md");
        assert_eq!(fs::read_to_string(d.join("projects/Thesis.md")).unwrap(), "# Mine\n");
        assert_eq!(fs::read_to_string(d.join("projects/_Thesis 3 (old Work file).txt")).unwrap(), "kept from before");
        // It went to another name, so the old path leads nowhere, never into the wrong project.
        assert!(settle(&d, "work/Thesis.md").is_err());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_move_that_stopped_half_way_goes_on() {
        let d = work("half", "Sales.md", "# Sales\n");
        fs::create_dir_all(d.join("projects")).unwrap();
        fs::write(d.join("projects/_Sales (old Work file).txt"), "# Sales\n").unwrap();
        assert_eq!(settle(&d, "work/Sales.md").unwrap(), "projects/Sales.md");
        assert_eq!(names(&d), ["Sales.md", "_Sales (old Work file).txt"]);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_file_that_is_not_text_moves_too_and_nothing_is_lost() {
        let d = work("bytes", "Odd.md", "");
        fs::write(d.join("work/Odd.md"), b"# Odd\r\n\xff\xfe\r\n").unwrap();
        settle(&d, "work/Odd.md").unwrap();
        assert_eq!(fs::read(d.join("projects/Odd.md")).unwrap(), b"# Odd\r\n\xff\xfe\r\n");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_work_file_is_put_away_among_the_projects() {
        let d = work("away", "Sales.md", "# Sales team\n\nType: Work\n");
        assert_eq!(archive_in(&d, "work/Sales.md").unwrap(), "projects/archive/Sales.md");
        assert_eq!(read_in(&d, "projects", true).unwrap()[0].title, "Sales team");
        assert!(d.join("projects/_Sales (old Work file).txt").is_file());
        // A new project of the same name gets one of its own.
        assert_eq!(create_in(&d, "projects", "Sales", &[], "Steps").unwrap(), "projects/Sales 2.md");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_task_moves_to_its_place() {
        let d = work("task", "UX.md", "# UX\r\n\r\n## Items\r\n\r\n- [ ] quiz (2026-12-24)\r\n  - [x] Exam: Final\r\n- [ ] read\r\n");
        fs::create_dir_all(d.join("projects")).unwrap();
        fs::write(d.join("projects/Hall.md"), "# Hall\n\n## Steps\n\n- [ ] paint\n- [ ] dry\n\n## Notes\n\n- a list of mine\n").unwrap();
        let hall = || fs::read_to_string(d.join("projects/Hall.md")).unwrap();
        let ux = || fs::read_to_string(d.join("projects/UX.md")).unwrap();
        // Above a task of another group: tick and date go along, the inner step stands on its own.
        move_in(&d, "work/UX.md", 5, "  - [x] Exam: Final", "projects/Hall.md", Some((5, "- [ ] dry".into()))).unwrap();
        assert_eq!(hall(), "# Hall\n\n## Steps\n\n- [ ] paint\n- [x] Exam: Final\n- [ ] dry\n\n## Notes\n\n- a list of mine\n");
        assert_eq!(ux(), "# UX\n\n## Items\n\n- [ ] quiz (2026-12-24)\n- [ ] read\n");
        // To the end of a group, with the old path of a page that has not read again.
        move_in(&d, "projects/Hall.md", 4, "- [ ] paint", "work/UX.md", None).unwrap();
        assert_eq!(ux(), "# UX\n\n## Items\n\n- [ ] quiz (2026-12-24)\n- [ ] read\n- [ ] paint\n");
        // Inside a group, down and up.
        move_in(&d, "projects/UX.md", 4, "- [ ] quiz (2026-12-24)", "projects/UX.md", Some((6, "- [ ] paint".into()))).unwrap();
        assert_eq!(ux(), "# UX\n\n## Items\n\n- [ ] read\n- [ ] quiz (2026-12-24)\n- [ ] paint\n");
        move_in(&d, "projects/UX.md", 6, "- [ ] paint", "projects/UX.md", Some((4, "- [ ] read".into()))).unwrap();
        move_in(&d, "projects/UX.md", 4, "- [ ] paint", "projects/UX.md", Some((4, "- [ ] paint".into()))).unwrap();
        assert_eq!(ux(), "# UX\n\n## Items\n\n- [ ] paint\n- [ ] read\n- [ ] quiz (2026-12-24)\n");
        // What the page saw is not there any more, or is no task: nothing is written.
        let (a, b) = (ux(), hall());
        assert!(move_in(&d, "projects/UX.md", 5, "- [ ] gone", "projects/Hall.md", None).is_err());
        assert!(move_in(&d, "projects/UX.md", 5, "- [ ] read", "projects/Hall.md", Some((5, "- [ ] gone".into()))).is_err());
        assert!(move_in(&d, "projects/UX.md", 5, "- [ ] read", "projects/Gone.md", None).is_err());
        assert!(move_in(&d, "projects/UX.md", 0, "# UX", "projects/Hall.md", None).is_err());
        assert!(move_in(&d, "projects/UX.md", 5, "- [ ] read", "../todo.md", None).is_err());
        assert_eq!((ux(), hall()), (a, b));
        assert!(!d.join("projects/Gone.md").exists());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_task_moves_between_the_main_list_and_projects() {
        let d = tmp("main");
        fs::create_dir_all(d.join("projects")).unwrap();
        fs::write(d.join("projects/Hall.md"), "# Hall\n\n## Steps\n\n- [x] paint (2026-12-24)\n").unwrap();
        fs::write(d.join("projects/Run.md"), "# Run\n\nArea: Health\n\n## Steps\n\n- [ ] shoes\n").unwrap();
        let text = |f: &str| fs::read_to_string(d.join(f)).unwrap();
        // The main list has no file yet: it starts as the first to-do would start it.
        move_in(&d, "projects/Hall.md", 4, "- [x] paint (2026-12-24)", "todo.md", None).unwrap();
        assert_eq!(text("todo.md"), format!("{}- [x] paint (2026-12-24)\n", start_for("todo.md")));
        assert_eq!(text("projects/Hall.md"), "# Hall\n\n## Steps\n\n");
        // A line without a box is a to-do in todo.md only, so it gets one on its way out.
        fs::write(d.join("todo.md"), "- call mum\n- [ ] post\n").unwrap();
        move_in(&d, "todo.md", 0, "- call mum", "projects/Run.md", Some((6, "- [ ] shoes".into()))).unwrap();
        assert_eq!(text("projects/Run.md"), "# Run\n\nArea: Health\n\n## Steps\n\n- [ ] call mum\n- [ ] shoes\n");
        assert_eq!(text("todo.md"), "- [ ] post\n");
        move_in(&d, "projects/Run.md", 7, "- [ ] shoes", "projects/Hall.md", None).unwrap();
        assert_eq!(text("projects/Hall.md"), "# Hall\n\n## Steps\n\n- [ ] shoes\n");
        assert!(move_in(&d, "todo.md", 0, "- [ ] post", "projects/Gone.md", None).is_err());
        assert_eq!(text("todo.md"), "- [ ] post\n");
        let _ = fs::remove_dir_all(&d);
    }

    /// A task stands in one list, whatever goes wrong: a file that another program holds or changed, or one that cannot be written.
    #[test]
    fn a_task_that_cannot_move_is_neither_lost_nor_doubled() {
        use std::os::windows::fs::OpenOptionsExt;
        let d = tmp("held");
        fs::create_dir_all(d.join("projects")).unwrap();
        let (main, hall) = ("- [ ] post\n- [ ] call mum\n", "# Hall\n\n## Steps\n\n- [ ] paint\n");
        let fresh = || { fs::write(d.join("todo.md"), main).unwrap(); fs::write(d.join("projects/Hall.md"), hall).unwrap(); };
        let both = || (fs::read_to_string(d.join("todo.md")).unwrap(), fs::read_to_string(d.join("projects/Hall.md")).unwrap());
        let go = || move_in(&d, "todo.md", 1, "- [ ] call mum", "projects/Hall.md", None);
        let same = (main.to_string(), hall.to_string());
        // Held for reading by another program, so nothing can take its name: first the new place, then the old one.
        for f in ["projects/Hall.md", "todo.md"] {
            fresh();
            let held = fs::OpenOptions::new().read(true).share_mode(1).open(d.join(f)).unwrap();
            assert!(go().is_err(), "{f}");
            drop(held);
            assert_eq!(both(), same, "{f}");
        }
        // Held for a moment only, as OneDrive does: the move waits.
        fresh();
        let held = fs::OpenOptions::new().read(true).share_mode(1).open(d.join("todo.md")).unwrap();
        let wait = std::thread::spawn(move || { std::thread::sleep(Duration::from_millis(400)); drop(held); });
        go().unwrap();
        wait.join().unwrap();
        assert_eq!(both(), ("- [ ] post\n".into(), format!("{hall}- [ ] call mum\n")));
        // The list got a line while the new place was held: that line stays, and the task does not move.
        fresh();
        let held = fs::OpenOptions::new().read(true).share_mode(1).open(d.join("projects/Hall.md")).unwrap();
        let (f, late) = (d.join("todo.md"), format!("- [ ] from the phone\n{main}"));
        let phone = std::thread::spawn({ let late = late.clone(); move || { std::thread::sleep(Duration::from_millis(400)); fs::write(f, late).unwrap(); drop(held); } });
        assert!(go().is_err());
        phone.join().unwrap();
        assert_eq!(both(), (late, hall.to_string()));
        // Changed before: refused, and nothing is written.
        fresh();
        fs::write(d.join("todo.md"), "- [ ] call mum\n").unwrap();
        assert!(go().is_err());
        assert_eq!(both(), ("- [ ] call mum\n".into(), hall.to_string()));
        // The main list is not there yet and the old place cannot be written: no list is left behind.
        fresh();
        fs::remove_file(d.join("todo.md")).unwrap();
        let held = fs::OpenOptions::new().read(true).share_mode(1).open(d.join("projects/Hall.md")).unwrap();
        assert!(move_in(&d, "projects/Hall.md", 4, "- [ ] paint", "todo.md", None).is_err());
        drop(held);
        assert!(!d.join("todo.md").exists() && fs::read_to_string(d.join("projects/Hall.md")).unwrap() == hall);
        assert_eq!(fs::read_dir(&d).unwrap().count() + fs::read_dir(d.join("projects")).unwrap().count(), 2, "no half file stays");
        let _ = fs::remove_dir_all(&d);
    }
}

/// For fuzz.rs: what this module does with the text of a file.
#[cfg(test)]
pub(crate) fn shake(g: &mut crate::fuzz::Gen, t: &str) {
    let (w, d) = (g.word(), g.day());
    let (n, raw) = g.line(t);
    g.run("parse_entry", || drop(parse_entry("projects/a.md", t)));
    g.run("deadline", || drop(deadline(t).map(String::from)));
    for k in KEYS { let v = if k == "due" { d.clone() } else { w.clone() }; g.edit("set_field", t, 1, || set_field(t, k, &v)); }
    g.edit("set_title", t, 1, || set_title(t, &w));
    g.edit("put_item", t, 0, || put_item(t, "- [ ] new", Some(&(n, raw.clone())), true));
}
