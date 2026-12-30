//! Albums: one readable file per album, `Life OS\photos\albums\<Name>.md`:
//!   `# Name`, an optional `Cover: <path>` line, then one `- <path>` line for each thing in it.
//! A photo has its path under the Photos folder, `2024/2024-03/a.jpg`. A clip is `clips/<Game>/a.mp4`, a screenshot
//! `shots/<Game>/a.png`: a version that knows only photos skips those lines and leaves them. Nothing is copied or moved.
//! A private album is the same file in `Photos\_private\albums`, see `hide.rs`, and locked there (`vault.rs`).

use crate::notes::{item, read, root, saving, write_atomic};
use crate::photos::clean_name;
use crate::vault::{album_move, album_read, album_there, album_write};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

type R<T> = Result<T, String>;

#[derive(Serialize, Debug, PartialEq)]
pub struct Album { pub name: String, pub cover: String, pub items: Vec<String> }

pub(crate) fn albums_dir() -> PathBuf { root().join(r"photos\albums") }

pub(crate) fn parse(name: String, md: &str) -> Album {
    let cover = md.lines().find_map(|l| l.strip_prefix("Cover:")).map_or(String::new(), |c| c.trim().to_string());
    Album { name, cover, items: md.lines().filter_map(item).map(str::to_string).collect() }
}

pub(crate) fn list_in(dir: &Path) -> Vec<Album> {
    let mut v: Vec<Album> = files(dir).into_iter()
        .filter_map(|p| Some(parse(p.file_stem()?.to_string_lossy().into_owned(), &album_read(&p).ok()?)))
        .collect();
    v.sort_by(|a, b| crate::library::natural(&a.name, &b.name));
    v
}

/// The file of an album. The name is checked, so it cannot leave the folder.
pub(crate) fn file(dir: &Path, name: &str) -> R<PathBuf> { Ok(dir.join(format!("{}.md", clean_name(name, "md")?))) }

/// Only what the walls show may be in an album: never `_private` or `_review`, never outside the three folders.
pub(crate) fn in_library(rel: &str) -> bool {
    let low = rel.to_lowercase();
    !rel.is_empty() && !rel.contains(['\\', ':', '\n', '\r']) && !low.split('/').any(|p| p.is_empty() || p == ".." || p == "." || p == "_private" || p == "_review")
}

/// Adds things, making the album when it is new. Lines written by hand stay.
pub(crate) fn add_in(dir: &Path, name: &str, rels: &[String]) -> R<()> {
    let f = file(dir, name)?;
    let old = album_read(&f)?;
    let mut have: std::collections::HashSet<String> = parse(String::new(), &old).items.into_iter().collect();
    let mut md = if old.is_empty() { format!("# {}\n\n", clean_name(name, "md")?) } else { old.clone() };
    if !md.ends_with('\n') { md.push('\n'); }
    for r in rels {
        if !in_library(r) { return Err(format!("That cannot go in an album: {r}")); }
        if have.insert(r.clone()) { md.push_str(&format!("- {r}\n")); }
    }
    if md != old { album_write(&f, &md)?; }
    Ok(())
}

/// Rewrites the lines of things and the cover line: `f` gives the new path, or None to take the line out. Every other line stays.
pub(crate) fn map_lines(md: &str, f: &dyn Fn(&str) -> Option<String>) -> String {
    md.split_inclusive('\n').filter_map(|line| {
        let l = line.trim_end_matches('\n');
        let (rel, head) = match (item(l), l.strip_prefix("Cover:")) {
            (Some(r), _) => (r, "- "),
            (None, Some(c)) => (c.trim(), "Cover: "),
            _ => return Some(line.to_string()),
        };
        match f(rel) { Some(n) if n == rel => Some(line.to_string()), Some(n) => Some(format!("{head}{n}\n")), None => None }
    }).collect()
}

/// The album files of a folder.
fn files(dir: &Path) -> Vec<PathBuf> {
    let open = |e: &fs::DirEntry| e.path().extension().is_some_and(|e| e.eq_ignore_ascii_case("md")) && e.path().is_file();
    fs::read_dir(dir).into_iter().flatten().flatten().filter(open).map(|e| e.path()).chain(crate::vault::album_files(dir)).collect()
}

/// Changes every album. One that cannot be read or saved does not stop the others, and is told.
pub(crate) fn each_in(dir: &Path, f: &dyn Fn(&str) -> Option<String>) -> R<()> {
    let mut all = Ok(());
    for p in files(dir) {
        let r = album_read(&p).and_then(|old| { let new = map_lines(&old, f); if new == old { Ok(()) } else { album_write(&p, &new) } });
        all = all.and(r);
    }
    all
}

/// The lines of an album that a hide or an unhide takes out: its text before and after, so they can come back.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct Change { pub file: PathBuf, before: String, after: String }

/// What it takes to have none of `rels` named in the albums of `dir`, `but` one. Nothing is written here. An album that
/// cannot be read does not stop the others, and is told: something hidden may still be named in it.
pub(crate) fn without(dir: &Path, rels: &[String], but: Option<&Path>) -> (Vec<Change>, R<()>) {
    let low: std::collections::HashSet<String> = rels.iter().map(|r| r.to_lowercase()).collect();
    let (mut out, mut all) = (vec![], Ok(()));
    for file in files(dir).into_iter().filter(|f| Some(f.as_path()) != but) {
        match album_read(&file) {
            Ok(before) => { let after = map_lines(&before, &|r| (!low.contains(&r.to_lowercase())).then(|| r.to_string())); if after != before { out.push(Change { file, before, after }); } }
            Err(e) => all = all.and(Err(e)),
        }
    }
    (out, all)
}

impl Change {
    #[cfg(test)]
    pub fn made(file: PathBuf, before: &str, after: &str) -> Self { Self { file, before: before.into(), after: after.into() } }

    pub fn write(&self) -> R<()> { album_write(&self.file, &self.after) }

    /// Puts the lines back: `name` says what a thing is called now, or None when its line stays out. An album that was
    /// changed since gets the missing ones at its end, and one that is gone stays gone.
    pub fn put_back(&mut self, name: &dyn Fn(&str) -> Option<String>) -> R<()> {
        if !album_there(&self.file) { return Ok(()); }
        let now = album_read(&self.file)?;
        let new = if now == self.before || now == self.after { map_lines(&self.before, name) } else {
            let items = |md: &str| parse(String::new(), md).items;
            let (still, mut have, mut md) = (items(&self.after), items(&now), now.clone());
            if !md.ends_with('\n') { md.push('\n'); }
            for r in items(&self.before).iter().filter(|r| !still.contains(r)).filter_map(|r| name(r)) {
                if !have.contains(&r) { md += &format!("- {r}\n"); have.push(r); }
            }
            md
        };
        if new != now { album_write(&self.file, &new)?; }
        self.after = new;
        Ok(())
    }
}

/// Where a thing stood in one album when it went to the bin. `above` is the thing over it, and the nearest over it that stayed, "" at
/// the top. None: only the cover line named it.
#[derive(Serialize, Deserialize, Debug, PartialEq)]
struct Stood { album: String, cover: bool, above: Option<(String, String)> }

/// These wait beside the thing in the bin, so its albums belong to it and not to its name: a new photo may get that name meanwhile.
fn stood_file(kept: &Path) -> PathBuf { let mut p = kept.as_os_str().to_owned(); p.push(".albums.json"); p.into() }

/// Things went to the bin: they leave every album. `gone` has the name of each, and its file in the bin. A place that cannot be kept
/// stays in the album as it is.
pub(crate) fn deleted(dir: &Path, gone: &[(String, PathBuf)]) {
    let which: std::collections::HashMap<String, usize> = gone.iter().enumerate().map(|(n, g)| (g.0.to_lowercase(), n)).collect();
    let (changes, _) = without(dir, &gone.iter().map(|g| g.0.clone()).collect::<Vec<_>>(), None);
    let mut stood: Vec<Vec<Stood>> = gone.iter().map(|_| vec![]).collect();
    for c in &changes {
        let (name, a) = (c.file.file_name().unwrap_or_default().to_string_lossy().into_owned(), parse(String::new(), &c.before));
        let cover = which.get(&a.cover.to_lowercase()).copied();
        let mut put = |n: usize, above| if stood[n].last().is_none_or(|s| s.album != name) { stood[n].push(Stood { album: name.clone(), cover: cover == Some(n), above }); };
        let (mut above, mut stays) = (String::new(), String::new());
        for i in a.items {
            match which.get(&i.to_lowercase()) { Some(&n) => put(n, Some((above, stays.clone()))), None => stays = i.clone() }
            above = i;
        }
        if let Some(n) = cover { put(n, None); }
    }
    for ((_, kept), s) in gone.iter().zip(&stood) {
        let f = stood_file(kept);
        if s.is_empty() { let _ = fs::remove_file(&f); continue; } // of an earlier thing that had this place in the bin
        if serde_json::to_string(s).map_err(|e| e.to_string()).and_then(|j| write_atomic(&f, &j)).is_err() { return; }
    }
    for c in &changes { let _ = c.write(); }
}

/// A thing is back from the bin, where it was `kept`, and is called `rel` now: it stands in its albums again. An album that is gone
/// stays gone, and one that got another cover keeps that.
pub(crate) fn came_back(dir: &Path, kept: &Path, rel: &str) -> R<()> {
    let f = stood_file(kept);
    if !f.is_file() { return Ok(()); }
    let mut all = Ok(());
    for s in serde_json::from_str::<Vec<Stood>>(&read(&f)?).map_err(|e| e.to_string())? {
        let album = dir.join(Path::new(&s.album).file_name().unwrap_or_default());
        if !album.is_file() { continue; }
        all = all.and(read(&album).and_then(|old| { let new = stands(&old, &s, rel); if new == old { Ok(()) } else { write_atomic(&album, &new) } }));
    }
    if all.is_ok() { let _ = fs::remove_file(&f); }
    all
}

fn stands(md: &str, s: &Stood, rel: &str) -> String {
    let mut v: Vec<&str> = md.lines().collect();
    let line = format!("- {rel}");
    let top = |v: &[&str]| v.iter().position(|l| item(l).is_some()).unwrap_or(v.len());
    if let Some((above, stayed)) = &s.above && !v.iter().any(|l| item(l) == Some(rel)) {
        let under = |r: &String| v.iter().position(|l| item(l) == Some(r)).map(|i| i + 1);
        let at = under(above).or_else(|| under(stayed)).unwrap_or(if stayed.is_empty() { top(&v) } else { v.len() });
        v.insert(at, &line);
    }
    let mut t = v.join("\n") + "\n";
    if s.cover && parse(String::new(), md).cover.is_empty() {
        let mut v: Vec<&str> = t.lines().collect();
        let (at, cover) = (top(&v), format!("Cover: {rel}"));
        v.splice(at..at, [cover.as_str(), ""]);
        t = (v.join("\n") + "\n").replace("\n\n\n", "\n\n");
    }
    t
}

pub(crate) fn take_in(dir: &Path, name: &str, rels: &[String]) -> R<()> {
    let f = file(dir, name)?;
    if !album_there(&f) { return Err("That album is not there any more".into()); }
    album_write(&f, &map_lines(&album_read(&f)?, &|r| (!rels.iter().any(|x| x == r)).then(|| r.to_string())))
}

pub(crate) fn cover_in(dir: &Path, name: &str, rel: &str) -> R<()> {
    let f = file(dir, name)?;
    let old = album_read(&f)?;
    if !parse(String::new(), &old).items.iter().any(|i| i == rel) { return Err("That is not in the album".into()); }
    let mut lines: Vec<&str> = old.lines().filter(|l| !l.starts_with("Cover:")).collect();
    let line = format!("Cover: {rel}");
    let at = lines.iter().position(|l| item(l).is_some()).unwrap_or(lines.len());
    lines.splice(at..at, [line.as_str(), ""]);
    album_write(&f, &format!("{}\n", lines.join("\n").replace("\n\n\n", "\n\n")))
}

pub(crate) fn rename_in(dir: &Path, name: &str, to: &str) -> R<String> {
    let (from, new, to) = (file(dir, name)?, file(dir, to)?, clean_name(to, "md")?);
    if !album_there(&from) { return Err("That album is not there any more".into()); }
    if album_there(&new) && to.to_lowercase() != name.to_lowercase() { return Err("An album has that name already.".into()); }
    let old = album_read(&from)?;
    let head = format!("# {name}\n");
    let md = match old.strip_prefix(&head) { Some(rest) => format!("# {to}\n{rest}"), None => old.clone() };
    album_move(&from, &new).map_err(|e| format!("Could not rename it: {e}"))?;
    if md != old { album_write(&new, &md)?; }
    Ok(to)
}

/// A thing was renamed in the app: it keeps its place in every album.
pub(crate) fn renamed(old: &str, new: &str) {
    let _saving = saving();
    // it is renamed already, so an album that cannot be saved must not undo that
    let _ = each_in(&albums_dir(), &|r| Some(if r == old { new.to_string() } else { r.to_string() }));
}

#[tauri::command(async)]
pub fn albums_list() -> Vec<Album> { crate::hide::recover(&crate::hide::Home::here()); list_in(&albums_dir()) }

#[tauri::command(async)]
pub fn album_add(name: String, rels: Vec<String>) -> R<()> { let _saving = saving(); add_in(&albums_dir(), &name, &rels) }

#[tauri::command(async)]
pub fn album_take(name: String, rels: Vec<String>) -> R<()> { let _saving = saving(); take_in(&albums_dir(), &name, &rels) }

#[tauri::command(async)]
pub fn album_cover(name: String, rel: String) -> R<()> { let _saving = saving(); cover_in(&albums_dir(), &name, &rel) }

#[tauri::command(async)]
pub fn album_rename(name: String, to: String) -> R<String> { let _saving = saving(); rename_in(&albums_dir(), &name, &to) }

/// Only the album's file goes to the bin, never a picture or a clip. Returns its bin key, for Undo.
#[tauri::command(async)]
pub fn album_delete(name: String) -> R<String> {
    let _saving = saving();
    let dir = albums_dir();
    let f = file(&dir, &name)?;
    if !f.is_file() { return Err("That album is not there any more".into()); }
    Ok(crate::library::bin_files(&dir, &[f], "deleted in Life OS albums")?.remove(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("life-os-albums-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }
    fn s(v: &[&str]) -> Vec<String> { v.iter().map(|x| x.to_string()).collect() }

    #[test]
    fn add_cover_take_rename_and_hand_lines_stay() {
        let d = tmp("flow");
        add_in(&d, "Sea", &s(&["2024/2024-03/a.jpg", "2024/2024-03/b.jpg", "2024/2024-03/a.jpg"])).unwrap();
        fs::write(d.join("Sea.md"), fs::read_to_string(d.join("Sea.md")).unwrap() + "my own note\n").unwrap();
        add_in(&d, "Sea", &s(&["2023/2023-12/c.jpg"])).unwrap();
        cover_in(&d, "Sea", "2024/2024-03/b.jpg").unwrap();
        cover_in(&d, "Sea", "2024/2024-03/a.jpg").unwrap();
        assert!(cover_in(&d, "Sea", "2024/2024-03/zz.jpg").is_err());
        assert_eq!(list_in(&d), [Album { name: "Sea".into(), cover: "2024/2024-03/a.jpg".into(), items: s(&["2024/2024-03/a.jpg", "2024/2024-03/b.jpg", "2023/2023-12/c.jpg"]) }]);
        // a renamed photo keeps its place, as photo and as cover
        each_in(&d, &|r| Some(if r == "2024/2024-03/a.jpg" { "2024/2024-03/sea.jpg".into() } else { r.into() })).unwrap();
        // a hidden photo leaves
        each_in(&d, &|r| (r != "2024/2024-03/b.jpg").then(|| r.into())).unwrap();
        let a = &list_in(&d)[0];
        assert_eq!((a.cover.as_str(), &a.items), ("2024/2024-03/sea.jpg", &s(&["2024/2024-03/sea.jpg", "2023/2023-12/c.jpg"])));
        add_in(&d, "Hills", &[]).unwrap();
        assert!(rename_in(&d, "Sea", "Hills").is_err());
        fs::write(d.join("Bad.md"), [0xFF, 0xFE, 0x00]).unwrap();
        assert!(each_in(&d, &|r| (r != "2023/2023-12/c.jpg").then(|| r.into())).is_err(), "an album that cannot be read is told");
        assert!(!fs::read_to_string(d.join("Sea.md")).unwrap().contains("c.jpg"), "and the others are changed all the same");
        assert_eq!(rename_in(&d, "Sea", " Coast ").unwrap(), "Coast");
        let md = fs::read_to_string(d.join("Coast.md")).unwrap();
        assert!(md.starts_with("# Coast\n") && md.contains("my own note\n"), "{md}");
    }

    #[test]
    fn private_review_and_outside_paths_and_bad_names_are_refused() {
        let d = tmp("bad");
        for r in ["_private/2024/a.jpg", "_PRIVATE/a.jpg", "_review/blurry/a.jpg", "../a.jpg", "C:/a.jpg", "/a.jpg", "2024\\a.jpg", ""] { assert!(add_in(&d, "A", &s(&[r])).is_err(), "{r:?}"); }
        for n in ["", "../x", "a/b", "CON"] { assert!(add_in(&d, n, &[]).is_err(), "{n:?}"); }
        assert!(list_in(&d).is_empty());
    }
}

/// For fuzz.rs: what this module does with the text of a file.
#[cfg(test)]
pub(crate) fn shake(g: &mut crate::fuzz::Gen, t: &str) {
    let w = g.word();
    g.run("parse", || drop(parse("a".into(), t)));
    g.run("in_library", || in_library(&w));
    g.edit("map_lines", t, 0, || Ok(map_lines(t, &|p| Some(p.to_string()))));
}
