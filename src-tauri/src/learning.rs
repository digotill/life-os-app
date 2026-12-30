//! Study guides: read-only JSON, one file per chunk of lessons, in two folders of OneDrive\04_Learning:
//!   Courses\Study\_build        sections Coding (cpp, lua) and Work (everything else)
//!   Uni Learning\_build         section Uni, every course; names from an optional `courses.json` {"abc107": "AI and ML"}
//! The courses a person writes in the app are Markdown, in `learning\` of the Life OS folder: see `own`.
//! The driving theory course comes with the app: see `theory`.
//! Progress is `learning.md` in the Life OS folder, hand-editable:
//!   ## Read     `- client-1-01#3`        a lesson is file name + index (ids repeat, so never keys)
//!               `- my_algebra#t8x2k1` one of your own: the ids of the course and of the lesson
//!   ## Answers  `- client-1-01#3.0`      lesson key + task index whose answer was opened
//!   ## Last     `- client: client-1-01#3` where to continue in each course
//!   ## Time     `- client-1-01#3: 14.5 min` how long the lesson was open and in use before it was read
//! A write adds or replaces only its own line; every other line stays.

use crate::notes::{read, root, write_atomic};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::BTreeMap, fs, path::{Path, PathBuf}};

pub mod own;
pub(crate) mod told;
pub mod theory;

type R<T> = Result<T, String>;

#[derive(Deserialize, Default)]
#[serde(default)]
struct Raw { id: String, title: String, en: String, video: String, body: Vec<Value>, tasks: Vec<Value>, problems: Vec<Value> }

#[derive(Serialize, Debug, PartialEq)]
pub struct Head { pub key: String, pub id: String, pub title: String, pub en: String, pub video: String, pub tasks: usize,
    /// How long it is: its words, and its exercises in code. The page makes a time of it.
    pub words: usize, pub code: usize }

#[derive(Serialize, Debug, PartialEq)]
pub struct Course { pub id: String, pub name: String, pub section: String, pub lessons: Vec<Head>, pub own: bool }

#[derive(Serialize, Debug, PartialEq, Default)]
pub struct Progress { pub read: Vec<String>, pub answers: Vec<String>, pub last: BTreeMap<String, String>, pub time: BTreeMap<String, f64> }

#[derive(Serialize, Debug, Default)]
pub struct Index { pub courses: Vec<Course>, pub problems: Vec<String>, pub progress: Progress }

#[derive(Serialize, Debug)]
pub struct Lesson { pub head: Head, pub body: Vec<Value>, pub tasks: Vec<Value>, pub problems: Vec<Value>, #[serde(skip_serializing_if = "Vec::is_empty")] pub sources: Vec<Value>, #[serde(skip_serializing_if = "Option::is_none")] pub own: Option<own::Own> }

/// OneDrive is two levels above the Life OS folder, so tests that set `OneDrive` read sample data.
fn build_dir() -> PathBuf {
    root().ancestors().nth(2).unwrap_or(Path::new("")).join(r"04_Learning\Courses\Study\_build")
}

fn uni_dir() -> PathBuf {
    root().ancestors().nth(2).unwrap_or(Path::new("")).join(r"04_Learning\Uni Learning\_build")
}

/// The Courses courses `cpp` and `lua` are Coding; the other Courses courses are Work.
fn section_of(id: &str) -> &'static str { if matches!(id, "cpp" | "lua") { "coding" } else { "work" } }

/// `client-1-01` is course `client`, and so is `client#3`.
fn course_id(file: &str) -> &str { file.split(['-', '#']).next().unwrap_or(file) }

fn course_name(id: &str) -> String {
    match id {
        "testserver" => "Test Server".into(),
        "cpp" => "C++".into(),
        "lua" => "Lua".into(),
        _ => { let mut c = id.chars(); c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default() }
    }
}

fn files(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(dir).into_iter().flatten().flatten()
        .filter_map(|e| e.file_name().to_str()?.strip_suffix(".json").filter(|f| *f != "courses").map(String::from)).collect(); // courses.json holds names, not lessons
    v.sort();
    v
}

/// The newest change and the size of all study files, so Ask reads them again only after a change.
pub(crate) fn stamp() -> (std::time::SystemTime, u64) {
    [build_dir(), uni_dir(), own::dir()].iter().flat_map(|d| fs::read_dir(d).into_iter().flatten().flatten()).filter_map(|e| e.metadata().ok())
        .fold((std::time::SystemTime::UNIX_EPOCH, 0), |(t, n), m| (t.max(m.modified().unwrap_or(t)), n + m.len()))
}

fn lessons_of(dir: &Path, file: &str) -> R<Vec<Raw>> {
    let text = fs::read_to_string(dir.join(format!("{file}.json"))).map_err(|e| format!("{file}.json: {e}"))?;
    let v: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| format!("{file}.json: {e}"))?;
    serde_json::from_value(v.get("lessons").cloned().ok_or(format!("{file}.json: no lessons list"))?).map_err(|e| format!("{file}.json: {e}"))
}

/// Every word in the texts of a lesson. The address of a picture is one, that is close enough.
fn words(all: &[Value]) -> usize {
    all.iter().map(|v| match v {
        Value::String(s) => s.split_whitespace().count(),
        Value::Array(a) => words(a),
        Value::Object(o) => o.values().map(|v| words(std::slice::from_ref(v))).sum(),
        _ => 0,
    }).sum()
}

fn head(file: &str, i: usize, l: &Raw) -> Head {
    Head { key: format!("{file}#{i}"), id: l.id.clone(), title: l.title.clone(), en: if l.en.is_empty() { l.title.clone() } else { l.en.clone() }, video: l.video.clone(), tasks: l.tasks.len(), words: words(&l.body) + words(&l.tasks), code: l.problems.len() }
}

/// Adds every course in `dir`. `names` (Uni) gives display names and puts all courses in the Uni section.
fn scan(ix: &mut Index, dir: &Path, names: Option<&BTreeMap<String, String>>) {
    for f in files(dir) {
        match lessons_of(dir, &f) {
            Err(e) => ix.problems.push(e),
            Ok(ls) => {
                let id = course_id(&f);
                let at = ix.courses.iter().position(|c| c.id == id).unwrap_or_else(|| {
                    let (name, section) = match names {
                        Some(n) => (uni_name(id, n), "uni"),
                        None => (course_name(id), section_of(id)),
                    };
                    ix.courses.push(Course { id: id.into(), name, section: section.into(), lessons: vec![], own: false });
                    ix.courses.len() - 1
                });
                ix.courses[at].lessons.extend(ls.iter().enumerate().map(|(i, l)| head(&f, i, l)));
            }
        }
    }
}

/// `ABC107 · AI and ML`, or just `ABC107` when `courses.json` has no name for it.
fn uni_name(id: &str, names: &BTreeMap<String, String>) -> String {
    let code = id.to_uppercase();
    names.get(id).map(|n| n.trim()).filter(|n| !n.is_empty()).map_or(code.clone(), |n| format!("{code} · {n}"))
}

fn index_in(dir: &Path, uni: &Path, prog: &str) -> Index {
    let mut ix = Index { progress: parse_progress(prog), ..Default::default() };
    if dir.is_dir() { scan(&mut ix, dir, None); } 
    // Nobody misses a folder that was never there. One whose lessons were read before is missed.
    else if [&ix.progress.read, &ix.progress.answers].into_iter().flatten().chain(ix.progress.last.values()).any(|k| !k.starts_with("my_") && course_id(k) != "driving") { ix.problems.push(format!("Study folder not found: {}", dir.display())); }
    if uni.is_dir() { // a missing Uni folder is fine: that section is just empty
        let names = fs::read_to_string(uni.join("courses.json")).ok()
            .and_then(|t| serde_json::from_str::<BTreeMap<String, String>>(t.trim_start_matches('\u{feff}')).ok()).unwrap_or_default();
        scan(&mut ix, uni, Some(&names));
    }
    ix
}

fn lesson_in(dirs: [&Path; 2], key: &str) -> R<Lesson> {
    let (file, i) = key.rsplit_once('#').and_then(|(f, i)| Some((f, i.parse::<usize>().ok()?))).ok_or(format!("Bad lesson key: {key}"))?;
    // the name must be a real file in one of the folders, never a typed path
    let dir = dirs.into_iter().find(|d| files(d).iter().any(|f| f == file)).ok_or(format!("No such file: {file}.json"))?;
    let l = lessons_of(dir, file)?.into_iter().nth(i).ok_or(format!("{file}.json has no lesson {i} now. Go back and reopen."))?;
    Ok(Lesson { head: head(file, i, &l), body: l.body, tasks: l.tasks, problems: l.problems, sources: vec![], own: None })
}

// ---- Progress file ----

const START: &str = "# Learning progress\n\nThe Learning page keeps this. Each line is a lesson as `file#number`; delete a line to mark it unread.\n";

fn parse_progress(text: &str) -> Progress {
    let mut p = Progress::default();
    let mut sec = "";
    for line in text.lines() {
        if let Some(h) = line.strip_prefix("## ") { sec = h.trim(); continue; }
        let Some(it) = crate::notes::item(line) else { continue };
        match sec {
            "Read" => p.read.push(it.into()),
            "Answers" => p.answers.push(it.into()),
            "Last" => if let Some((c, k)) = it.split_once(':') { p.last.insert(c.trim().into(), k.trim().into()); },
            "Time" => if let Some((k, m)) = it.rsplit_once(':').and_then(|(k, m)| Some((k.trim(), minutes(m)?))) { p.time.insert(k.into(), m); },
            _ => {}
        }
    }
    p
}

/// `14.5 min`, or `14` typed by hand.
fn minutes(s: &str) -> Option<f64> { s.trim().trim_end_matches("min").trim().parse().ok().filter(|m: &f64| m.is_finite() && *m >= 0.0) }

/// Puts `- entry` at the end of `## sec`, replacing the line that starts with `replace` when given. Creates the section.
fn put(text: &str, sec: &str, entry: &str, replace: Option<&str>) -> String {
    let mut v: Vec<String> = text.lines().map(String::from).collect();
    let head = format!("## {sec}");
    let line = format!("- {entry}");
    let Some(s) = v.iter().position(|l| l.trim_end() == head) else {
        while v.last().is_some_and(|l| l.is_empty()) { v.pop(); }
        v.extend([String::new(), head, line]);
        return v.join("\n") + "\n";
    };
    let end = v[s + 1..].iter().position(|l| l.starts_with("## ")).map_or(v.len(), |n| s + 1 + n);
    let mut last_item = s;
    for i in s + 1..end {
        let Some(it) = crate::notes::item(&v[i]) else { continue };
        if it == entry { return text.to_string(); }
        if replace.is_some_and(|r| it.starts_with(r)) { v[i] = line; return v.join("\n") + "\n"; }
        last_item = i;
    }
    v.insert(last_item + 1, line);
    v.join("\n") + "\n"
}

/// Takes the line of `entry` out of `## sec`.
fn drop(text: &str, sec: &str, entry: &str) -> String {
    let mut inside = false;
    let kept: Vec<&str> = text.lines().filter(|l| {
        if let Some(h) = l.strip_prefix("## ") { inside = h.trim() == sec; }
        !(inside && crate::notes::item(l) == Some(entry))
    }).collect();
    if kept.len() == text.lines().count() { text.into() } else { kept.join("\n") + "\n" }
}

fn good(key: &str) -> R<()> {
    let ok = key.rsplit_once('#').is_some_and(|(f, n)| !f.is_empty() && f.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_') && !n.is_empty() && n.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '.'));
    if ok { Ok(()) } else { Err(format!("Bad lesson key: {key}")) }
}

/// Adds to the time of a lesson.
fn time_in(path: &Path, key: &str, add: f64) -> R<()> {
    good(key)?;
    if !(add > 0.0 && add <= 60.0) { return Err("That is no time for a lesson.".into()); }
    let mut text = read(path)?;
    if text.trim().is_empty() { text = START.into(); }
    let was = parse_progress(&text).time.get(key).copied().unwrap_or_default();
    write_atomic(path, &put(&text, "Time", &format!("{key}: {:.1} min", was + add), Some(&format!("{key}:"))))
}

fn mark_in(path: &Path, kind: &str, key: &str) -> R<()> {
    good(key)?;
    let mut text = read(path)?;
    if text.trim().is_empty() { text = START.into(); }
    let next = match kind {
        "read" => put(&text, "Read", key, None),
        "unread" => drop(&text, "Read", key),
        "answer" => put(&text, "Answers", key, None),
        "last" => { let c = course_id(key); put(&text, "Last", &format!("{c}: {key}"), Some(&format!("{c}:"))) }
        _ => return Err(format!("Unknown mark: {kind}")),
    };
    if next == text { Ok(()) } else { write_atomic(path, &next) }
}

// ---- Commands ----

fn prog_path() -> PathBuf { root().join("learning.md") }

#[tauri::command(async)]
pub fn learning_index() -> R<Index> {
    let mut ix = index_in(&build_dir(), &uni_dir(), &read(&prog_path())?);
    let (courses, problems) = own::courses_in(&own::dir());
    ix.courses.push(theory::course());
    ix.courses.extend(courses);
    ix.problems.extend(problems);
    Ok(ix)
}

#[tauri::command(async)]
pub fn learning_lesson(key: String) -> R<Lesson> {
    if let Some(l) = theory::lesson(&key) { return l; }
    own::lesson_in(&own::dir(), &key).unwrap_or_else(|| lesson_in([&build_dir(), &uni_dir()], &key))
}

/// `kind` is `read` or `unread` (key `file#3`), `answer` (key `file#3.0`) or `last` (key `file#3`).
#[tauri::command(async)]
pub fn learning_mark(kind: String, key: String) -> R<()> { let _saving = crate::notes::saving(); mark_in(&prog_path(), &kind, &key) }

/// `min` more minutes with this lesson.
#[tauri::command(async)]
pub fn learning_time(key: String, min: f64) -> R<()> { let _saving = crate::notes::saving(); time_in(&prog_path(), &key, min) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_adds_up_and_every_other_line_stays() {
        let p = tmp("time").join("learning.md");
        fs::write(&p, "# Mine\n\n## Read\n- client-1-01#3\n\n## Time\n- client-1-01#3: 12\n- a thought: of mine\n").unwrap();
        time_in(&p, "client-1-01#3", 2.25).unwrap();
        time_in(&p, "my_algebra#t8x2k1", 0.5).unwrap();
        time_in(&p, "client-1-01#30", 4.0).unwrap();
        let t = fs::read_to_string(&p).unwrap();
        assert!(t.starts_with("# Mine\n\n## Read\n- client-1-01#3\n\n## Time\n- client-1-01#3: 14.2 min\n- a thought: of mine\n"), "{t}");
        let g = parse_progress(&t);
        assert_eq!((g.time["my_algebra#t8x2k1"], g.time["client-1-01#30"], g.time.len(), g.read.len()), (0.5, 4.0, 3, 1));
        for (k, m) in [("../x#1", 1.0), ("a#1", 0.0), ("a#1", f64::NAN), ("a#1", 900.0)] { assert!(time_in(&p, k, m).is_err()); }
        assert_eq!(fs::read_to_string(&p).unwrap(), t);
    }

    #[test]
    fn a_lesson_knows_how_long_it_is() {
        assert_eq!(words(&[serde_json::json!({"p": "one two three", "ul": ["four", "five six"]}), serde_json::json!({"n": 3})]), 6);
    }

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("life-os-learning-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }
    fn sample() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/sample/04_Learning/Courses/Study/_build") }
    fn uni() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/sample/04_Learning/Uni Learning/_build") }
    fn no_uni() -> PathBuf { PathBuf::from("no-such-uni-folder") }

    #[test]
    fn a_lesson_read_by_mistake_is_unread_again() {
        let p = tmp("unread").join("learning.md");
        for k in ["cpp-1#1", "cpp-1#11"] { mark_in(&p, "read", k).unwrap(); }
        mark_in(&p, "answer", "cpp-1#1").unwrap();
        mark_in(&p, "unread", "cpp-1#1").unwrap();
        let now = parse_progress(&read(&p).unwrap());
        assert_eq!((now.read, now.answers), (vec!["cpp-1#11".to_string()], vec!["cpp-1#1".to_string()]));
        let text = read(&p).unwrap();
        mark_in(&p, "unread", "cpp-1#1").unwrap();
        assert_eq!(read(&p).unwrap(), text, "nothing to take out");
    }

    #[test]
    fn sections_split_the_courses() {
        let ix = index_in(&sample(), &uni(), "");
        let sec: Vec<_> = ix.courses.iter().map(|c| (c.id.as_str(), c.section.as_str())).collect();
        assert_eq!(sec, [("client", "work"), ("cpp", "coding"), ("lua", "coding"), ("server", "work"), ("testserver", "work"), ("demo", "uni")]);
        assert!(ix.problems.is_empty(), "{:?}", ix.problems); // courses.json and a missing Uni folder are not problems
        let demo = ix.courses.last().unwrap();
        assert_eq!(demo.name, "DEMO · Demo course"); // name from courses.json
        assert_eq!((demo.lessons[0].key.as_str(), demo.lessons[0].en.as_str(), demo.lessons[1].key.as_str()), ("demo-00#0", "Start here", "demo-01#0"));
        assert!(index_in(&sample(), &no_uni(), "").courses.iter().all(|c| c.section != "uni"));
    }

    #[test]
    fn uni_names_and_ignored_files() {
        let d = tmp("uni");
        let w = |n: &str, t: &str| fs::write(d.join(n), t).unwrap();
        let one = r#"{"lessons":[{"id":"1","title":"T"}]}"#;
        w("abc109-01.json", one); w("abc109-00.json", one); w("abc124-01.json", one);
        w("courses.json", r#"{"abc109":"Databases"}"#); w("agent-brief.md", "x"); w("notes.txt", "x");
        let ix = index_in(&no_uni(), &d, "");
        let c: Vec<_> = ix.courses.iter().map(|c| (c.name.as_str(), c.lessons.len())).collect();
        assert_eq!(c, [("ABC109 · Databases", 2), ("ABC124", 1)]); // no name: just the upper-case code
        assert_eq!(ix.courses[0].lessons[0].key, "abc109-00#0"); // 00 sorts first
        assert!(ix.problems.is_empty(), "nobody misses the Courses folder here: {:?}", ix.problems);
        w("courses.json", "{ not json");
        assert_eq!(index_in(&no_uni(), &d, "").courses[0].name, "ABC109"); // bad names file: fall back, no crash
        assert!(mark_in(&d.join("learning.md"), "read", "abc109-01#0").is_ok());
        assert!(mark_in(&d.join("learning.md"), "last", "abc109-01#0").is_ok());
        assert_eq!(parse_progress(&fs::read_to_string(d.join("learning.md")).unwrap()).last["abc109"], "abc109-01#0");
        assert!(lesson_in([&no_uni(), &d], "abc124-01#0").is_ok());
        assert!(lesson_in([&no_uni(), &d], "courses#0").is_err());
    }

    #[test]
    fn courses_in_file_order() {
        let ix = index_in(&sample(), &no_uni(), "");
        let names: Vec<_> = ix.courses.iter().map(|c| (c.id.as_str(), c.name.as_str())).collect();
        assert_eq!(names, [("client", "Client"), ("cpp", "C++"), ("lua", "Lua"), ("server", "Server"), ("testserver", "Test Server")]);
        assert!(ix.problems.is_empty());
        let client = &ix.courses[0].lessons;
        assert_eq!((client[0].key.as_str(), client[0].en.as_str()), ("client-1-01#0", "OBS recording tutorial"));
        assert_eq!(client.len(), 14); // 7 + 7: the second file follows the first
        assert_eq!(client[7].key, "client-1-02#0");
    }

    #[test]
    fn repeated_ids_get_own_keys() {
        let ix = index_in(&sample(), &no_uni(), "");
        let s = &ix.courses.iter().find(|c| c.id == "server").unwrap().lessons;
        assert_eq!((s[1].id.as_str(), s[2].id.as_str()), ("01.01.01", "01.01.01"));
        assert_ne!(s[1].key, s[2].key);
    }

    #[test]
    fn missing_tasks_and_bad_file() {
        let d = tmp("bad");
        fs::write(d.join("a-1.json"), r#"{"lessons":[{"id":"1","title":"T","body":[{"p":"x"}]}]}"#).unwrap();
        fs::write(d.join("b-1.json"), "{ not json").unwrap();
        fs::write(d.join("c-1.json"), r#"{"other":1}"#).unwrap();
        let ix = index_in(&d, &no_uni(), "");
        assert_eq!(ix.courses.len(), 1);
        assert_eq!((ix.courses[0].lessons[0].tasks, ix.courses[0].lessons[0].en.as_str()), (0, "T")); // en falls back to title
        assert_eq!(ix.problems.len(), 2);
        assert!(ix.problems[0].starts_with("b-1.json"));
        assert_eq!(lesson_in([&d, &uni()], "a-1#0").unwrap().tasks.len(), 0);
        assert!(index_in(&d.join("nope"), &no_uni(), "## Read\n- a-1#0\n").problems[0].starts_with("Study folder not found"));
        for never in ["", "## Read\n- my_algebra#t8x2k1\n## Last\n- my_algebra: my_algebra#t8x2k1\n", "## Read\n- driving#margins1\n## Last\n- driving: driving#margins1\n"] { assert!(index_in(&d.join("nope"), &no_uni(), never).problems.is_empty()); }
    }

    #[test]
    fn lesson_keys_stay_in_the_folder() {
        let d = sample();
        assert!(lesson_in([&d, &uni()], "client-1-01#0").unwrap().body.len() > 1);
        assert!(lesson_in([&d, &uni()], "client-1-01#99").is_err());
        assert!(lesson_in([&d, &uni()], "..\\..\\x#0").is_err());
        assert!(lesson_in([&d, &uni()], "client-1-01").is_err());
    }

    #[test]
    fn problems_reach_the_lesson() {
        let d = sample();
        assert_eq!(index_in(&d, &no_uni(), "").courses.iter().filter(|c| c.id == "cpp" || c.id == "lua").map(|c| c.name.as_str()).collect::<Vec<_>>(), ["C++", "Lua"]);
        let l = lesson_in([&d, &uni()], "lua-1-01#0").unwrap();
        assert_eq!((l.problems.len(), l.problems[0]["lang"].as_str()), (1, Some("lua")));
        assert!(lesson_in([&d, &uni()], "client-1-01#0").unwrap().problems.is_empty());
        let p = lesson_in([&d, &uni()], "demo-01#0").unwrap().problems; // a Uni lesson, found without naming its folder
        assert_eq!((p[0]["lang"].as_str(), p[0]["tests"].as_str().unwrap().contains("def test_")), (Some("python"), true));
    }

    #[test]
    fn progress_keeps_other_lines() {
        let d = tmp("prog");
        let p = d.join("learning.md");
        mark_in(&p, "read", "client-1-01#0").unwrap();
        mark_in(&p, "read", "client-1-01#0").unwrap(); // twice is one line
        mark_in(&p, "answer", "client-1-01#0.1").unwrap();
        mark_in(&p, "last", "client-1-01#1").unwrap();
        mark_in(&p, "last", "client-1-01#2").unwrap();
        mark_in(&p, "last", "server-1-01#0").unwrap();
        let hand = fs::read_to_string(&p).unwrap().replace("## Answers", "My note stays\n\n## Answers");
        fs::write(&p, hand).unwrap();
        mark_in(&p, "read", "client-1-01#1").unwrap();
        let text = fs::read_to_string(&p).unwrap();
        assert!(text.contains("My note stays"));
        let pr = parse_progress(&text);
        assert_eq!(pr.read, ["client-1-01#0", "client-1-01#1"]);
        assert_eq!(pr.answers, ["client-1-01#0.1"]);
        assert_eq!(pr.last["client"], "client-1-01#2");
        assert_eq!(pr.last["server"], "server-1-01#0");
        assert_eq!(text.matches("client:").count(), 1);
        for (k, key) in [("last", "my_algebra#t8x2k1"), ("answer", "my_algebra#t8x2k1.0"), ("read", "driving#margins1")] { mark_in(&p, k, key).unwrap(); }
        assert_eq!(parse_progress(&fs::read_to_string(&p).unwrap()).last["my_algebra"], "my_algebra#t8x2k1");
        assert!(mark_in(&p, "read", "..\\x#1").is_err());
        assert!(mark_in(&p, "read", "nohash").is_err());
    }
}

/// For fuzz.rs: what this module does with the text of a file.
#[cfg(test)]
pub(crate) fn shake(g: &mut crate::fuzz::Gen, t: &str) {
    let (w, x) = (g.word(), g.word());
    g.run("parse_progress", || parse_progress(t).read.len());
    g.edit("put", t, 1, || Ok(put(t, "Read", "a-1#0", Some("a-1"))));
    g.run("drop", || self::drop(t, "Read", &w));
    g.run("names", || { course_id(&w); course_name(&x); });
    g.run("lesson", || serde_json::from_str::<Vec<Raw>>(t).is_ok());
    own::shake(g, t);
    theory::shake(g, t);
}
