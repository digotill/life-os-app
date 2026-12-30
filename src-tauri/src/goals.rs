//! The big goals had a page of their own once: `goals\<Title>.md` with `# Title`, `Area:`, `By: 2027-02-17` and steps. Each open one
//! becomes a project, once and by itself, and its old file is never touched. A finished one stays where it is.
//!   projects\<Title>.md                 the same lines in the same places, `By:` is `Due:` now, and `From: goals/<Title>.md` at the end
//!   goals\_<Title> (now a project).txt  the mark: which project it became. With it a goal never moves again, also when that project is gone
//! The project is written first. Without the mark (a stop in between, or a mark that OneDrive brings later) its `From:` line says that it is here.
//! Two computers that move the same goal write the same bytes under the same names, so OneDrive has nothing to keep apart.

use crate::notes::{hidden, item, raw, read, root, saving, write_atomic, Kept};
use crate::plan::{file_stem, parse_items};
use crate::projects::{free_name, parse_entry, set_field, set_title};
use chrono::NaiveDate;
use std::{fs, io::ErrorKind, path::{Path, PathBuf}};

type R<T> = Result<T, String>;

/// The last line of a project that was a goal starts with this.
pub(crate) const FROM: &str = "From: goals/";

fn by_of(l: &str) -> Option<&str> {
    let (k, v) = l.split_once(':')?;
    (k.trim().eq_ignore_ascii_case("by") && NaiveDate::parse_from_str(v.trim(), "%Y-%m-%d").is_ok()).then(|| v.trim())
}

/// A step is open, or there are none yet.
fn open(text: &str) -> bool {
    let steps = parse_items(text, false);
    !text.trim().is_empty() && (steps.is_empty() || steps.iter().any(|s| !s.done))
}

fn title_of(stem: &str, text: &str) -> String {
    text.lines().filter_map(|l| l.strip_prefix("# ")).map(str::trim).find(|t| !t.is_empty()).unwrap_or(stem).into()
}

/// The goal as a project. No line moves, so a tick that waited on the phone still fits.
fn project_of(stem: &str, file: &str, text: &str) -> R<String> {
    let by = text.lines().find_map(by_of);
    let area = text.lines().filter_map(|l| l.split_once(':')).find(|(k, _)| k.trim().eq_ignore_ascii_case("area")).map_or("", |(_, v)| v.trim());
    let mut v: Vec<String> = text.lines().map(String::from).collect();
    let head = v.iter().position(|l| l.starts_with("## ") || item(l).is_some()).unwrap_or(v.len());
    if let Some(l) = v[..head].iter_mut().find(|l| by_of(l).is_some()) { *l = format!("Due: {}", by.unwrap_or_default()); }
    let mut t = v.join("\n") + "\n";
    // A goal was read from any line, a project is read from its head: what stood further down is said again on top.
    let has = |t: &str, k: &str, want: &str| want.is_empty() || parse_entry(file, t).fields.get(k).is_some_and(|x| x == want);
    if !has(&t, "due", by.unwrap_or_default()) { t = set_field(&t, "due", by.unwrap_or_default())?; }
    if !has(&t, "area", area) { t = set_field(&t, "area", area)?; }
    let title = title_of(stem, text);
    if parse_entry(file, &t).title != title { t = set_title(&t, &title)?; }
    Ok(format!("{}\n\n{FROM}{stem}.md\n", t.trim_end()))
}

fn mark(dir: &Path, stem: &str) -> PathBuf { dir.join("goals").join(format!("_{stem} (now a project).txt")) }

/// The files of a folder that end in .md, by name. One that is not there is empty, any other trouble stops the caller.
fn stems(dir: &Path) -> R<Vec<String>> {
    let rd = match fs::read_dir(dir) { Ok(rd) => rd, Err(e) if e.kind() == ErrorKind::NotFound => return Ok(vec![]), Err(e) => return Err(e.to_string()) };
    let mut v = vec![];
    for e in rd {
        let p = e.map_err(|e| e.to_string())?.path();
        let stem = p.file_stem().unwrap_or_default().to_string_lossy().to_string();
        if p.extension().is_some_and(|x| x == "md") && !hidden(&stem) && p.is_file() { v.push(stem); }
    }
    v.sort();
    Ok(v)
}

/// The project that this goal became already, on a try that stopped half way or on the other computer.
fn made(dir: &Path, stem: &str, name: &str) -> R<Option<String>> {
    let from = format!("{FROM}{stem}.md");
    for folder in ["projects", "projects/archive"] {
        for p in stems(&dir.join(folder))? {
            match read(&dir.join(folder).join(format!("{p}.md"))) {
                Ok(t) => if t.lines().any(|l| l.trim_end() == from) { return Ok(Some(format!("{folder}/{p}.md"))); },
                Err(e) => if p.starts_with(name) { return Err(e); } // it can be the one: later
            }
        }
    }
    Ok(None)
}

/// `any`: a finished one too.
fn one(dir: &Path, stem: &str, any: bool) -> R<()> {
    if mark(dir, stem).try_exists().map_err(|e| e.to_string())? { return Ok(()); }
    let text = read(&dir.join("goals").join(format!("{stem}.md")))?;
    if !(any || open(&text)) { return Ok(()); }
    let name = match file_stem(&title_of(stem, &text)) { n if n.is_empty() => stem.to_string(), n => n };
    let file = match made(dir, stem, &name)? {
        Some(f) => f,
        None => {
            let f = format!("projects/{}.md", free_name(dir, "projects", &name));
            write_atomic(&dir.join(&f), &project_of(stem, &f, &text)?)?;
            f
        }
    };
    write_atomic(&mark(dir, stem), &format!("{file}\n"))
}

/// Each open goal that is no project yet becomes one. A goal that cannot be read or written now waits for the next time.
pub(crate) fn move_in(dir: &Path) {
    static SEEN: Kept<bool> = Kept::new();
    let Ok(rd) = fs::read_dir(dir.join("goals")) else { return };
    let mut wait: Vec<String> = rd.flatten().filter_map(|e| {
        let stem = e.file_name().to_string_lossy().strip_suffix(".md")?.to_string();
        (!hidden(&stem) && e.path().is_file() && !mark(dir, &stem).exists() && SEEN.of(&e, open) == Ok(true)).then_some(stem)
    }).collect();
    if wait.is_empty() { return; } // nearly always: no lock is taken for a look
    wait.sort();
    let _saving = saving();
    for stem in wait { if let Err(e) = one(dir, &stem, false) { crate::dictation::log(&format!("a goal waits to become a project: {e}")); } }
}

/// A goal that was put away comes back as a project, also a finished one: nothing else would show it.
pub(crate) fn back(dir: &Path, file: &str) -> R<String> {
    if let Some(stem) = file.strip_prefix("goals/").and_then(|f| f.strip_suffix(".md")) { one(dir, stem, true)?; }
    Ok(now_at(dir, file).unwrap_or_else(|| file.into()))
}

pub(crate) fn start() { std::thread::spawn(|| move_in(&root())); }

/// The project that a goal became, for a change that was made while it was a goal still.
pub(crate) fn now_at(dir: &Path, file: &str) -> Option<String> {
    let stem = file.strip_prefix("goals/")?.strip_suffix(".md")?;
    if stem.contains(['/', '\\', ':']) { return None; }
    let to = raw(&mark(dir, stem)).ok()?.trim().to_string();
    (!to.is_empty() && dir.join(&to).is_file()).then_some(to)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::projects::{read_in, settle, Entry};
    use std::os::windows::fs::OpenOptionsExt;

    const RUN: &str = "# Run my first 10k\n\nArea: Health\nBy: 2027-02-17\n\n## Steps\n\n- [x] Shoes (2026-12-01)\n- [ ] Sign up (2026-12-22)\n";

    fn tmp(name: &str, goals: &[(&str, &str)]) -> PathBuf {
        let d = std::env::temp_dir().join(format!("life-os-goals-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("goals")).unwrap();
        for (f, t) in goals { fs::write(d.join("goals").join(f), t).unwrap(); }
        d
    }
    fn all(d: &Path) -> Vec<Entry> { read_in(d, "projects", false).unwrap() }
    fn names(d: &Path) -> Vec<String> { all(d).into_iter().map(|e| e.file).collect() }
    fn text(d: &Path, f: &str) -> String { fs::read_to_string(d.join(f)).unwrap() }

    #[test]
    fn the_sample_goals_become_projects_with_all_they_have() {
        let sample = [
            ("Pass algorithms exam.md", include_str!("../../tests/sample/01_Personal/Life OS/goals/Pass algorithms exam.md")),
            ("Run my first 10k.md", include_str!("../../tests/sample/01_Personal/Life OS/goals/Run my first 10k.md")),
            ("Save an emergency fund.md", include_str!("../../tests/sample/01_Personal/Life OS/goals/Save an emergency fund.md")),
        ];
        let d = tmp("sample", &sample);
        move_in(&d);
        let got = all(&d);
        assert_eq!(got.iter().map(|e| (e.title.as_str(), e.fields["area"].as_str(), e.fields["due"].as_str())).collect::<Vec<_>>(),
            [("Pass algorithms exam", "Uni", "2027-01-22"), ("Run my first 10k", "Health", "2027-02-17"), ("Save an emergency fund", "Money", "2026-12-30")]);
        for (e, (f, t)) in got.iter().zip(sample) {
            assert_eq!(e.items, parse_items(t.replace("\r\n", "\n").as_str(), false), "each step with its tick, its date and its line");
            assert_eq!(text(&d, &format!("goals/{f}")), t, "the old file is untouched");
        }
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn never_twice_also_when_the_project_is_renamed_put_away_or_deleted() {
        let d = tmp("twice", &[("Run.md", RUN)]);
        move_in(&d);
        move_in(&d);
        let f = "projects/Run my first 10k.md";
        assert_eq!(names(&d), [f]);
        fs::write(d.join(f), set_title(&text(&d, f), "Marathon").unwrap()).unwrap();
        move_in(&d);
        assert_eq!(all(&d)[0].title, "Marathon");
        crate::projects::archive_in(&d, f).unwrap();
        move_in(&d);
        assert!(names(&d).is_empty());
        fs::remove_file(d.join("projects/archive/Run my first 10k.md")).unwrap();
        move_in(&d);
        assert!(names(&d).is_empty() && text(&d, "goals/Run.md") == RUN);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_project_with_the_same_name_is_not_touched() {
        let d = tmp("name", &[("A.md", "# Hall\n\n- [ ] a\n"), ("B.md", "# Hall\n\n- [ ] b\n")]);
        for f in ["projects/Hall.md", "projects/archive/Hall 2.md", "work/Hall 3.md"] { let p = d.join(f); fs::create_dir_all(p.parent().unwrap()).unwrap(); fs::write(p, "# Hall\n\nmine\n").unwrap(); }
        move_in(&d);
        assert_eq!(names(&d), ["projects/Hall 4.md", "projects/Hall 5.md", "projects/Hall.md"]);
        for f in ["projects/Hall.md", "projects/archive/Hall 2.md", "work/Hall 3.md"] { assert_eq!(text(&d, f), "# Hall\n\nmine\n"); }
        assert!(text(&d, "projects/Hall 4.md").contains("- [ ] a") && all(&d)[0].title == "Hall");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_stop_half_way_goes_on_without_a_double() {
        let d = tmp("half", &[("Run.md", RUN)]);
        fs::write(d.join("projects"), "in the way").unwrap(); // the project cannot be written
        move_in(&d);
        assert!(!mark(&d, "Run").exists(), "no mark without its project");
        fs::remove_file(d.join("projects")).unwrap();
        move_in(&d);
        // The project was written and used, the mark was not.
        fs::remove_file(mark(&d, "Run")).unwrap();
        let f = "projects/Run my first 10k.md";
        fs::write(d.join(f), text(&d, f).replace("- [ ] Sign up", "- [x] Sign up")).unwrap();
        move_in(&d);
        assert_eq!((names(&d), text(&d, "goals/_Run (now a project).txt")), (vec![f.to_string()], format!("{f}\n")));
        assert!(text(&d, f).contains("- [x] Sign up"));
        // The same after it was put away.
        fs::remove_file(mark(&d, "Run")).unwrap();
        crate::projects::archive_in(&d, f).unwrap();
        move_in(&d);
        assert!(names(&d).is_empty() && mark(&d, "Run").exists());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn two_computers_write_the_same() {
        let (a, b) = (tmp("a", &[("Run.md", RUN)]), tmp("b", &[("Run.md", RUN)]));
        move_in(&a);
        move_in(&b);
        for f in ["projects/Run my first 10k.md", "goals/_Run (now a project).txt"] { assert_eq!(text(&a, f), text(&b, f)); }
        // The window and the background process at once.
        let c = tmp("c", &[("Run.md", RUN), ("Sea.md", "# Sea\n")]);
        std::thread::scope(|s| for _ in 0..4 { s.spawn(|| move_in(&c)); });
        assert_eq!(names(&c), ["projects/Run my first 10k.md", "projects/Sea.md"]);
        for d in [a, b, c] { let _ = fs::remove_dir_all(&d); }
    }

    #[test]
    fn a_file_that_cannot_be_read_waits_and_stops_no_other() {
        let d = tmp("held", &[("Run.md", RUN), ("Sea.md", "# Sea\n\n- [ ] swim\n")]);
        let held = fs::OpenOptions::new().read(true).share_mode(0).open(d.join("goals/Run.md")).unwrap();
        fs::write(d.join("goals/Odd.md"), b"# Odd\n\xff\xfe\n").unwrap();
        move_in(&d);
        assert_eq!(names(&d), ["projects/Sea.md"]);
        drop(held);
        move_in(&d);
        assert_eq!(names(&d), ["projects/Run my first 10k.md", "projects/Sea.md"]);
        // A project that cannot be read can be the one that this goal became: no second one is made.
        fs::remove_file(mark(&d, "Run")).unwrap();
        let held = fs::OpenOptions::new().read(true).share_mode(0).open(d.join("projects/Run my first 10k.md")).unwrap();
        move_in(&d);
        drop(held);
        assert!(!mark(&d, "Run").exists() && names(&d).len() == 2);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_finished_goal_stays_and_one_without_steps_moves() {
        let d = tmp("done", &[("Done.md", "# Done\n\n- [x] a\n"), ("New.md", "# New\n\nBy: 2027-01-02\n"), ("Empty.md", "")]);
        fs::create_dir_all(d.join("goals/archive")).unwrap();
        fs::write(d.join("goals/archive/Old.md"), "# Old\n\n- [ ] a\n").unwrap();
        move_in(&d);
        assert_eq!(names(&d), ["projects/New.md"]);
        assert!(!mark(&d, "Done").exists());
        // Restore in the Bin brings a finished one back as a project.
        fs::write(d.join("goals/archive/Past.md"), "# Past\n\n- [x] a\n").unwrap();
        let f = crate::shelf::restore_in(&d, "goals/archive/Past.md").unwrap();
        assert_eq!((back(&d, &f).unwrap(), back(&d, "notes/a.md").unwrap()), ("projects/Past.md".into(), "notes/a.md".into()));
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn lines_typed_by_hand_come_along() {
        let hand = "Why: my own words\nBY: 2027-03-01\n\n- [ ] Exam: a · b (c)\n\n## Notes\n\nArea: Health\n- last of every photo\n\u{1f600}\n";
        let t = project_of("Run: far", "projects/x.md", hand).unwrap();
        let e = parse_entry("projects/x.md", &t);
        assert_eq!((e.title.as_str(), e.fields["due"].as_str(), e.fields["area"].as_str(), e.items[0].text.as_str()), ("Run: far", "2027-03-01", "Health", "Exam: a · b (c)"));
        for l in hand.lines().filter(|l| !l.starts_with("BY")) { assert!(t.lines().any(|x| x == l), "{l}"); }
        // A date that is no date is a line of his own.
        assert!(project_of("a", "projects/a.md", "# a\n\nBy: spring\n").unwrap().contains("By: spring\n"));
    }

    #[test]
    fn a_change_that_waited_on_the_phone_finds_the_project() {
        let d = tmp("phone", &[("Run.md", RUN)]);
        assert!(settle(&d, "goals/Run.md").is_err(), "it did not move yet");
        move_in(&d);
        let f = settle(&d, "goals/Run.md").unwrap();
        let old = &parse_items(RUN, false)[1];
        assert!(crate::plan::set_done(&text(&d, &f), old.line, &old.raw, true).unwrap().contains("- [x] Sign up"));
        for bad in ["goals/../todo.md", "goals/Sea.md", "goals/a\\b.md"] { assert!(settle(&d, bad).is_err(), "{bad}"); }
        let _ = fs::remove_dir_all(&d);
    }
}

/// For fuzz.rs: what this module does with the text of a file.
#[cfg(test)]
pub(crate) fn shake(g: &mut crate::fuzz::Gen, t: &str) {
    g.run("goal", || { open(t); title_of("a", t); drop(project_of("a", "projects/a.md", t)); for l in t.lines().take(500) { by_of(l); } });
}
