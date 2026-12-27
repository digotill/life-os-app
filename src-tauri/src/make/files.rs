//! Where a tool lives: `tools/<name>/` in the Life OS folder. `tool.html` is the tool as it is now, `versions/<n>.html` all of
//! them, `about.md` says in words what it is and how it became so, and `kept.json` holds the one text that it keeps.
//! Every function takes the folder of the tools, so the tests have one of their own.

use crate::library::{claim, free_name};
use crate::notes::{check_since, mtime, read, read_since, saving, write_atomic};
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

type R<T> = Result<T, String>;

/// What a tool may keep, in bytes (`MOST` in src/lib/make/door.ts).
pub const KEEPS: usize = 1024 * 1024;
/// A page that is longer than this is none.
const LONGEST: usize = 4 * 1024 * 1024;
const GONE: &str = "That tool is not there any more. Reload the page.";

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Version {
    pub n: u32,
    pub day: String,
    /// The version it was made from, 0 for the first one.
    pub from: u32,
    pub wish: String,
    /// What Claude says about it in one line.
    pub said: String,
    /// What was looked at in it, and what was still wrong after the repairs.
    pub points: Vec<String>,
    pub bad: Vec<String>,
    /// Lines somebody wrote by hand. They stay.
    #[serde(skip)]
    rest: Vec<String>,
}

impl Version {
    pub fn new(day: &str, wish: &str, said: &str) -> Version { Version { day: day.into(), wish: wish.into(), said: said.into(), ..Version::default() } }
}

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Tool {
    pub name: String,
    /// The version that `tool.html` holds.
    pub version: u32,
    /// About how many dollars it cost so far.
    pub dollars: f64,
    /// `YYYY-MM-DD HH:MM`.
    pub used: String,
    pub versions: Vec<Version>,
    #[serde(skip)]
    rest: Vec<String>,
}
impl Tool {
    pub fn now(&self) -> Option<&Version> { self.versions.iter().find(|v| v.n == self.version) }
    pub fn at(&mut self, n: u32) -> Option<&mut Version> { self.versions.iter_mut().find(|v| v.n == n) }
}

pub fn home() -> PathBuf { crate::notes::root().join("tools") }

// ---- Names ----

/// A name that Windows takes for a folder, and that can never lead anywhere else.
pub fn safe(name: &str) -> String {
    let plain: String = name.chars().map(|c| if "<>:\"/\\|?*".contains(c) || c.is_control() || c.is_whitespace() { ' ' } else { c }).collect();
    let plain = plain.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(60).collect::<String>();
    let plain = plain.trim_start_matches(['.', '_', ' ']).trim_end_matches(['.', ' ']).to_string();
    let first = plain.split('.').next().unwrap_or("").trim().to_uppercase();
    // Names of old devices: Windows opens the device and not the folder.
    let device = matches!(first.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$") || (first.chars().count() == 4 && (first.starts_with("COM") || first.starts_with("LPT")) && first.chars().last().is_some_and(|c| c.is_ascii_digit() || "¹²³".contains(c)));
    if plain.is_empty() { "Tool".into() } else if device { format!("{plain} tool") } else { plain }
}

/// The folder of a tool that is there. A name that `safe` would change was never one of ours.
pub fn dir(home: &Path, name: &str) -> R<PathBuf> {
    let d = home.join(name);
    let real = fs::symlink_metadata(&d).is_ok_and(|m| m.is_dir() && !m.file_type().is_symlink());
    if name.is_empty() || safe(name) != name || !real || !d.join("tool.html").is_file() { return Err(GONE.into()); }
    Ok(d)
}

fn free(home: &Path, name: &str) -> String {
    let there = |n: &str| home.join(n).exists();
    if !there(name) { return name.into(); }
    (2..).map(|n| format!("{name} {n}")).find(|n| !there(n)).unwrap_or_default()
}

// ---- about.md ----

const ABOUT: &str = "about.md";

/// A field is one line, whatever stands in it: `\n` is a line break, and `\\` a backslash.
fn esc(t: &str) -> String { t.replace('\\', r"\\").replace("\r\n", "\n").replace(['\n', '\r'], r"\n") }
fn unesc(t: &str) -> String {
    let (mut o, mut all) = (String::with_capacity(t.len()), t.chars());
    while let Some(c) = all.next() {
        if c != '\\' { o.push(c); continue; }
        match all.next() { Some('n') => o.push('\n'), Some('\\') | None => o.push('\\'), Some(x) => o.extend(['\\', x]) }
    }
    o
}

pub fn render(t: &Tool) -> String {
    let mut o = format!("# {}\n\n- version: {}\n- cost: ${:.4}\n", t.name, t.version, t.dollars);
    if !t.used.is_empty() { o += &format!("- used: {}\n", t.used); }
    for l in &t.rest { o += l; o.push('\n'); }
    for v in &t.versions {
        o += &format!("\n## Version {}\n\n- day: {}\n", v.n, v.day);
        if v.from > 0 { o += &format!("- from version: {}\n", v.from); }
        o += &format!("- wish: {}\n", esc(&v.wish));
        if !v.said.is_empty() { o += &format!("- made: {}\n", esc(&v.said)); }
        for p in &v.points { o += &format!("- looked at: {}\n", esc(p)); }
        for p in &v.bad { o += &format!("- still wrong: {}\n", esc(p)); }
        for l in &v.rest { o += l; o.push('\n'); }
    }
    o
}

pub fn parse(name: &str, text: &str) -> Tool {
    let mut t = Tool { name: name.into(), ..Tool::default() };
    for l in text.lines() {
        if let Some(n) = l.strip_prefix("## Version ").and_then(|n| n.trim().parse().ok()) { t.versions.push(Version { n, ..Version::default() }); continue; }
        if l.trim().is_empty() || (l.starts_with("# ") && t.versions.is_empty()) { continue; }
        let field = l.strip_prefix("- ").and_then(|f| f.split_once(": ").or_else(|| f.strip_suffix(':').map(|k| (k, "")))).map(|(k, v)| (k, v.trim()));
        let known = match (t.versions.last_mut(), field) {
            (None, Some(("version", v))) => v.parse().map(|n| t.version = n).is_ok(),
            (None, Some(("cost", v))) => v.trim_start_matches('$').parse().map(|n: f64| t.dollars = if n.is_finite() { n.max(0.0) } else { 0.0 }).is_ok(),
            (None, Some(("used", v))) => { t.used = v.into(); true }
            (Some(x), Some(("day", v))) => { x.day = v.into(); true }
            (Some(x), Some(("from version", v))) => v.parse().map(|n| x.from = n).is_ok(),
            (Some(x), Some(("wish", v))) => { x.wish = unesc(v); true }
            (Some(x), Some(("made", v))) => { x.said = unesc(v); true }
            (Some(x), Some(("looked at", v))) => { x.points.push(unesc(v)); true }
            (Some(x), Some(("still wrong", v))) => { x.bad.push(unesc(v)); true }
            _ => false,
        };
        if !known { t.versions.last_mut().map_or(&mut t.rest, |x| &mut x.rest).push(l.into()); }
    }
    t
}

fn about(d: &Path) -> R<Tool> { Ok(parse(&d.file_name().unwrap_or_default().to_string_lossy(), &read(&d.join(ABOUT))?)) }
fn put(d: &Path, t: &Tool) -> R<()> { write_atomic(&d.join(ABOUT), &render(t)) }
fn page(d: &Path, n: u32) -> PathBuf { d.join("versions").join(format!("{n}.html")) }

/// Changes `about.md` as it is on the disk now.
fn edit<T>(d: &Path, f: impl FnOnce(&mut Tool) -> R<T>) -> R<T> {
    let mut t = about(d)?;
    let was = render(&t);
    let got = f(&mut t)?;
    if render(&t) != was { put(d, &t)?; }
    Ok(got)
}

// ---- What the page asks for ----

pub fn list(home: &Path) -> Vec<Tool> {
    let mut all: Vec<Tool> = fs::read_dir(home).into_iter().flatten().flatten()
        .filter_map(|e| dir(home, &e.file_name().into_string().ok()?).ok())
        // One that cannot be read now, because OneDrive holds it, still shows with its name.
        .map(|d| about(&d).unwrap_or_else(|_| Tool { name: d.file_name().unwrap_or_default().to_string_lossy().into_owned(), ..Tool::default() })).collect();
    all.sort_by(|a, b| b.used.cmp(&a.used).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    all
}

pub fn one(home: &Path, name: &str) -> R<Tool> { about(&dir(home, name)?) }

pub fn html(home: &Path, name: &str) -> R<String> { read(&dir(home, name)?.join("tool.html")) }

/// `tool.html` as somebody changed it by hand is a version too, before anything is written over it.
fn settle(d: &Path, day: &str) -> R<Tool> {
    let (now, t) = (read(&d.join("tool.html"))?, about(d)?);
    if read(&page(d, t.version)).is_ok_and(|v| v == now) { return Ok(t); }
    let n = next(d, &t);
    write_atomic(&page(d, n), &now)?;
    edit(d, |t| { t.versions.push(Version { n, from: t.version, ..Version::new(day, "Changed by hand.", "") }); t.version = n; Ok(t.clone()) })
}

/// The number for a new version. Never one that has a page already.
fn next(d: &Path, t: &Tool) -> u32 {
    let on_disk = fs::read_dir(d.join("versions")).into_iter().flatten().flatten().filter_map(|e| e.path().file_stem()?.to_str()?.parse::<u32>().ok()).max().unwrap_or(0);
    t.versions.iter().map(|v| v.n).max().unwrap_or(0).max(on_disk) + 1
}

/// A new version, saved as soon as it is whole. Without `name` it is a new tool, called by its title. Gives the tool's name and the number.
pub fn save(home: &Path, name: Option<&str>, title: &str, html: &str, new: Version, stamp: &str) -> R<(String, u32)> {
    if html.len() > LONGEST { return Err("That tool got too long to keep. Ask for a smaller one.".into()); }
    let _saving = saving();
    let (d, n) = match name {
        Some(name) => { let d = dir(home, name)?; let t = settle(&d, &new.day)?; let n = next(&d, &t); (d, n) }
        None => (home.join(free(home, &safe(title))), 1),
    };
    let called = d.file_name().unwrap_or_default().to_string_lossy().into_owned();
    // Its page first and `tool.html` last: closed in between, the tool is still the one from before.
    write_atomic(&page(&d, n), html)?;
    let mut t = about(&d)?;
    t.versions.push(Version { n, from: if name.is_some() { t.version } else { 0 }, ..new });
    (t.version, t.used) = (n, stamp.into());
    put(&d, &t)?;
    write_atomic(&d.join("tool.html"), html)?;
    Ok((called, n))
}

/// The repaired page of the version that was just made: the same wish, so the same number.
pub fn mend(home: &Path, name: &str, n: u32, html: &str) -> R<()> {
    let _saving = saving();
    let d = dir(home, name)?;
    if html.len() > LONGEST || !page(&d, n).is_file() { return Err(GONE.into()); }
    write_atomic(&page(&d, n), html)?;
    if about(&d)?.version == n { write_atomic(&d.join("tool.html"), html)?; }
    Ok(())
}

/// What the look found.
pub fn note(home: &Path, name: &str, n: u32, points: &[String], bad: &[String]) -> R<()> {
    let _saving = saving();
    edit(&dir(home, name)?, |t| { if let Some(v) = t.at(n) { (v.points, v.bad) = (points.to_vec(), bad.to_vec()); } Ok(()) })
}
pub fn note_cost(home: &Path, name: &str, dollars: f64) -> R<()> {
    let _saving = saving();
    edit(&dir(home, name)?, |t| { t.dollars += dollars; Ok(()) })
}

/// Shows another version of it: a step back, or forward again. Nothing goes.
pub fn step(home: &Path, name: &str, to: u32, day: &str) -> R<Tool> {
    let _saving = saving();
    let d = dir(home, name)?;
    settle(&d, day)?;
    let html = read(&page(&d, to))?;
    if html.is_empty() { return Err("That version is not there any more.".into()); }
    write_atomic(&d.join("tool.html"), &html)?;
    edit(&d, |t| { t.version = to; Ok(t.clone()) })
}

pub fn opened(home: &Path, name: &str, stamp: &str) -> R<()> {
    let _saving = saving();
    edit(&dir(home, name)?, |t| { t.used = stamp.into(); Ok(()) })
}

pub fn rename(home: &Path, name: &str, to: &str) -> R<String> {
    if to.trim().is_empty() { return Err("A tool needs a name.".into()); }
    let (_saving, to) = (saving(), safe(to));
    let d = dir(home, name)?;
    if to == name { return Ok(to); }
    let same = to.to_lowercase() == name.to_lowercase();
    if !same && home.join(&to).exists() { return Err(format!("There is a tool \"{to}\" already. Choose another name.")); }
    claim(&d, &home.join(&to)).map_err(|e| format!("Could not rename it: {e}"))?;
    let d = home.join(&to);
    let _ = about(&d).and_then(|t| put(&d, &t)); // the folder is the name: a heading that cannot be written must not say that it failed
    Ok(to)
}

/// A second one with all versions and what it keeps. What it cost stays with the first.
pub fn copy(home: &Path, name: &str, stamp: &str) -> R<String> {
    let _saving = saving();
    let d = dir(home, name)?;
    let to = free(home, name);
    let new = home.join(&to);
    let all = || -> R<()> {
        let e = |e: std::io::Error| e.to_string();
        fs::create_dir_all(new.join("versions")).map_err(e)?;
        for f in fs::read_dir(d.join("versions")).into_iter().flatten().flatten().filter(|f| f.path().extension().is_some_and(|x| x == "html")) { fs::copy(f.path(), new.join("versions").join(f.file_name())).map_err(e)?; }
        if d.join("kept.json").is_file() { fs::copy(d.join("kept.json"), new.join("kept.json")).map_err(e)?; }
        put(&new, &Tool { name: to.clone(), dollars: 0.0, used: stamp.into(), ..about(&d)? })?;
        // Last: a folder without it is no tool yet.
        fs::copy(d.join("tool.html"), new.join("tool.html")).map_err(e)?;
        Ok(())
    };
    all().map_err(|e| format!("Could not copy it: {e}"))?;
    Ok(to)
}

/// What a tool kept, and the `since` that its next `keep` sends back. `odd`: the file holds something else, and the tool starts with nothing.
#[derive(Serialize, Debug, PartialEq)]
pub struct Kept { pub text: String, pub since: u64, pub odd: bool }

/// Fails when the file cannot be read now. Then the tool must not start: its first save would replace what stands there.
pub fn kept(home: &Path, name: &str) -> R<Kept> {
    let (t, since) = read_since(&dir(home, name)?.join("kept.json"))?;
    let text = if t.trim().is_empty() { Some(String::new()) } else { serde_json::from_str::<serde_json::Value>(&t).ok().and_then(|v| v["kept"].as_str().map(String::from)) };
    Ok(Kept { odd: text.is_none(), text: text.unwrap_or_default(), since })
}

/// Gives the new `since`. When another computer kept something since the tool read it, that stays, and what this one had goes beside it.
pub fn keep(home: &Path, name: &str, text: &str, since: u64) -> R<u64> {
    if text.len() > KEEPS { return Err("A tool can keep 1 MB at most.".into()); }
    let _saving = saving();
    let p = dir(home, name)?.join("kept.json");
    let new = serde_json::json!({ "kept": text }).to_string() + "\n";
    if read(&p)? == new { return Ok(mtime(&p)); }
    let aside = |name: &str| free_name(p.parent().unwrap_or(home), name);
    if let Err(e) = check_since(&p, Some(since)) {
        write_atomic(&aside("kept, the other one.json"), &new)?;
        return Err(e);
    }
    // The first save over a file that holds something else puts that aside.
    if kept(home, name)?.odd { claim(&p, &aside("kept, not readable.json")).map_err(|e| e.to_string())?; }
    write_atomic(&p, &new)?;
    Ok(mtime(&p))
}

/// A copy of the tool for another app, in a folder that was chosen for that. What it keeps stays here.
/// The same tool handed over before, and not changed since, is not copied again.
pub fn hand_over(home: &Path, name: &str, to: &Path) -> R<PathBuf> {
    let d = dir(home, name)?;
    let html = read(&d.join("tool.html"))?;
    let new = (1..100).map(|n| to.join(if n == 1 { name.to_string() } else { format!("{name} {n}") }))
        .find(|p| !p.exists() || read(&p.join("tool.html")).is_ok_and(|t| t == html)).ok_or("That folder is full of copies of this tool.")?;
    write_atomic(&new.join("tool.html"), &html)?;
    write_atomic(&new.join(ABOUT), &read(&d.join(ABOUT))?)?;
    Ok(new)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The tool opens, keeps one text and closes.
    fn put_in(h: &Path, name: &str, text: &str) -> R<u64> { keep(h, name, text, kept(h, name)?.since) }
    fn text(h: &Path, name: &str) -> String { kept(h, name).unwrap().text }

    pub fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("life-os-make-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }
    fn wish(w: &str) -> Version { Version::new("2026-12-25", w, "Made.") }

    #[test]
    fn a_name_never_leads_out_of_the_folder() {
        for (from, to) in [("Tea timer", "Tea timer"), ("../../x", "x"), (r"..\a/b:c*?", "a b c"), ("  a\n b. ", "a b"), ("...", "Tool"), ("", "Tool"), ("_hidden", "hidden"), (".git", "git"), ("con", "con tool"), ("COM1", "COM1 tool"), ("LPT².txt", "LPT².txt tool"), ("Combo", "Combo"), ("Água \u{1F375}", "Água \u{1F375}")] { assert_eq!(safe(from), to, "{from:?}"); }
        assert_eq!(safe(&"x".repeat(300)).chars().count(), 60);
        for n in ["Tea timer", "../../x", "a. b", "NUL", "_ _x", &"y ".repeat(99)] { let s = safe(n); assert_eq!(safe(&s), s, "the same again"); }
        let h = tmp("names");
        fs::write(h.join("tool.html"), "x").unwrap();
        fs::create_dir_all(h.join("tools/ok")).unwrap();
        fs::write(h.join("tools/ok/tool.html"), "x").unwrap();
        let t = h.join("tools");
        assert!(dir(&t, "ok").is_ok());
        for bad in ["..", ".", "", "../tools/ok", "ok/", r"ok\..\ok", "nope", "ok/versions"] { assert!(dir(&t, bad).is_err(), "{bad}"); }
    }

    #[test]
    fn about_reads_back_as_it_was_and_keeps_lines_of_others() {
        let mut t = Tool { name: "Tea".into(), version: 2, dollars: 0.1234, used: "2026-12-25 10:00".into(), ..Tool::default() };
        t.versions.push(Version { n: 1, wish: "a timer\nwith \\n and - wish: x\n## Version 9\n\nC:\\new \\".into(), points: vec!["An empty field gives no error.".into()], ..wish("") });
        t.versions.push(Version { n: 2, from: 1, bad: vec!["wide".into()], said: String::new(), ..wish("bigger: much") });
        let text = render(&t);
        assert_eq!(parse("Tea", &text), t);
        assert!(text.starts_with("# Tea\n\n- version: 2\n- cost: $0.1234\n- used: 2026-12-25 10:00\n\n## Version 1\n"));
        let by_hand = text.replace("- used:", "My own words\n- used:").replace("- from version: 1", "- from version: 1\n- for: Mum");
        let again = render(&parse("Tea", &by_hand));
        assert!(again.contains("My own words\n") && again.contains("- for: Mum\n"));
        assert_eq!(render(&parse("Tea", &again)), again);
        assert_eq!(parse("x", "").versions.len(), 0);
    }

    #[test]
    fn each_change_is_a_version_and_a_step_back_loses_nothing() {
        let h = tmp("steps");
        let (name, n) = save(&h, None, "Tea: timer", "<p>1", wish("a timer"), "2026-12-25 10:00").unwrap();
        assert_eq!((name.as_str(), n), ("Tea timer", 1));
        assert_eq!(save(&h, None, "tea timer", "<p>x", wish("another"), "2026-12-25 09:00").unwrap().0, "tea timer 2", "Windows takes both for one name");
        assert_eq!(save(&h, Some(&name), "Other title", "<p>2", wish("bigger"), "2026-12-25 10:01").unwrap(), (name.clone(), 2));
        assert_eq!(html(&h, &name).unwrap(), "<p>2");
        assert_eq!(step(&h, &name, 1, "2026-12-25").unwrap().version, 1);
        assert_eq!(html(&h, &name).unwrap(), "<p>1");
        // From there on another way, and the second version is still there.
        assert_eq!(save(&h, Some(&name), "", "<p>3", wish("red"), "2026-12-25 10:02").unwrap().1, 3);
        let t = one(&h, &name).unwrap();
        assert_eq!(t.versions.iter().map(|v| (v.n, v.from)).collect::<Vec<_>>(), [(1, 0), (2, 1), (3, 1)]);
        assert_eq!(step(&h, &name, 2, "d").and_then(|_| html(&h, &name)).unwrap(), "<p>2");
        assert!(step(&h, &name, 9, "d").is_err());
        assert_eq!(html(&h, &name).unwrap(), "<p>2", "a step that fails changes nothing");
        // Changed by hand: a version of its own before the next one is written.
        fs::write(h.join(&name).join("tool.html"), "<p>by hand").unwrap();
        assert_eq!(save(&h, Some(&name), "", "<p>5", wish("blue"), "2026-12-25 10:03").unwrap().1, 5);
        assert_eq!(step(&h, &name, 4, "d").and_then(|_| html(&h, &name)).unwrap(), "<p>by hand");
        mend(&h, &name, 5, "<p>five").unwrap();
        assert_eq!(html(&h, &name).unwrap(), "<p>by hand", "a repair of a version that does not show");
        assert_eq!(step(&h, &name, 5, "d").and_then(|_| html(&h, &name)).unwrap(), "<p>five");
        for _ in 0..2 { note(&h, &name, 5, &["It opens.".into()], &[]).unwrap(); note_cost(&h, &name, 0.25).unwrap(); }
        let t = one(&h, &name).unwrap();
        assert!((t.dollars - 0.5).abs() < 1e-9 && t.now().unwrap().points == ["It opens."]);
        assert_eq!(list(&h).iter().map(|t| t.name.as_str()).collect::<Vec<_>>(), ["Tea timer", "tea timer 2"], "the last used first");
    }

    #[test]
    fn rename_and_copy_take_all_along() {
        let h = tmp("moves");
        let (a, _) = save(&h, None, "A", "<p>1", wish("a"), "2026-12-25 10:00").unwrap();
        save(&h, None, "B", "<p>b", wish("b"), "2026-12-25 10:00").unwrap();
        put_in(&h, &a, "é \"1\"\n").unwrap();
        note_cost(&h, &a, 0.3).unwrap();
        assert!(rename(&h, &a, "b").unwrap_err().contains("already"));
        assert!(rename(&h, &a, " ").is_err() && rename(&h, "../A", "C").is_err());
        let c = rename(&h, &a, "../C/d").unwrap();
        assert_eq!((c.as_str(), text(&h, &c).as_str(), kept(&h, &a).is_err()), ("C d", "é \"1\"\n", true));
        assert_eq!(rename(&h, &c, "c D").unwrap(), "c D");
        let two = copy(&h, "c D", "2026-12-25 11:00").unwrap();
        let t = one(&h, &two).unwrap();
        assert_eq!((two.as_str(), t.dollars, t.versions.len(), text(&h, &two).as_str()), ("c D 2", 0.0, 1, "é \"1\"\n"));
        put_in(&h, &two, "other").unwrap();
        assert_eq!(text(&h, "c D"), "é \"1\"\n");
        assert_eq!(step(&h, &two, 1, "d").unwrap().version, 1);
    }

    #[test]
    fn a_tool_keeps_one_text_of_a_megabyte() {
        let h = tmp("keeps");
        let (a, _) = save(&h, None, "A", "<p>1", wish("a"), "2026-12-25 10:00").unwrap();
        assert_eq!(text(&h, &a), "");
        put_in(&h, &a, &"x".repeat(KEEPS)).unwrap();
        assert!(put_in(&h, &a, &"é".repeat(KEEPS / 2 + 1)).is_err());
        assert_eq!(text(&h, &a).len(), KEEPS);
        assert!(put_in(&h, "..", "x").is_err() && put_in(&h, "B", "x").is_err());
        // A file that somebody broke is said, and never written over.
        fs::write(h.join("A/kept.json"), "{ broken").unwrap();
        assert_eq!(kept(&h, &a).map(|k| (k.text, k.odd)), Ok((String::new(), true)));
        put_in(&h, &a, "new").unwrap();
        assert_eq!((text(&h, &a).as_str(), fs::read_to_string(h.join("A/kept, not readable.json")).unwrap().as_str()), ("new", "{ broken"));
    }

    #[test]
    fn a_tool_that_is_open_on_two_computers_loses_nothing() {
        use std::os::windows::fs::OpenOptionsExt;
        let h = tmp("two");
        let (a, _) = save(&h, None, "A", "<p>1", wish("a"), "2026-12-25 10:00").unwrap();
        let here = kept(&h, &a).unwrap().since;
        let here = keep(&h, &a, "one", here).unwrap();
        let here = keep(&h, &a, "one, two", here).unwrap();
        // The other computer goes on with it, and its file comes in with the time it was saved at there.
        let p = h.join("A/kept.json");
        fs::write(&p, "{\"kept\":\"one, two, three from there\"}").unwrap();
        fs::File::options().write(true).open(&p).unwrap().set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_millis(here - 5000)).unwrap();
        assert!(keep(&h, &a, "one, two, three from here", here).unwrap_err().starts_with("Changed on disk"));
        assert_eq!(text(&h, &a), "one, two, three from there");
        assert!(fs::read_to_string(h.join("A/kept, the other one.json")).unwrap().contains("three from here"), "what stood here is kept beside it");
        // OneDrive holds the file: that is not "nothing kept", and nothing is written over.
        let hold = fs::File::options().read(true).share_mode(0).open(&p).unwrap();
        assert!(kept(&h, &a).is_err() && keep(&h, &a, "", 0).is_err());
        drop(hold);
        assert_eq!((text(&h, &a).as_str(), h.join("A/kept, not readable.json").exists()), ("one, two, three from there", false));
    }

    #[test]
    fn another_app_gets_the_tool_and_never_what_it_keeps() {
        let (h, to) = (tmp("hand"), tmp("hand-to"));
        let (a, _) = save(&h, None, "A", "<p>1", wish("a"), "2026-12-25 10:00").unwrap();
        put_in(&h, &a, "private").unwrap();
        let one = hand_over(&h, &a, &to).unwrap();
        let mut names: Vec<_> = fs::read_dir(&one).unwrap().flatten().map(|e| e.file_name().into_string().unwrap()).collect();
        names.sort();
        assert_eq!((one.clone(), names), (to.join("A"), vec!["about.md".to_string(), "tool.html".to_string()]));
        assert_eq!(hand_over(&h, &a, &to).unwrap(), one);
        fs::write(one.join("tool.html"), "<p>worked on there").unwrap();
        assert_eq!(hand_over(&h, &a, &to).unwrap(), to.join("A 2"), "work that was done there is never written over");
    }
}
