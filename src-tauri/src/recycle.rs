//! The bin of Life OS (the page Bin, pc/bin.rs, shows it beside the one of Windows): files deleted in Life OS wait in `<OneDrive>\_trash\<day>\` for 7 days, logged in
//! `_trash\manifest.md` (see `library::trash_move`). Here they are listed and put back. After 7 days a day's
//! folder goes to the Windows Recycle Bin. Only `empty`, the button "Empty bin" of the page Bin, deletes for good.
//! Lines deleted in the app (a to-do, a money line, a person) wait here too, as `<file>.lines.json`, and
//! go back into their file where they were.

use crate::library::{free_name, move_file, onedrive, read_manifest, rel, text};
use crate::notes::{raw, saving, write_atomic};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Component, Path, PathBuf};

type R<T> = Result<T, String>;

/// Days a file waits in the bin.
pub const KEEP_DAYS: i64 = 7;

/// The photos that wait for a look (review/) have a bin of their own beside them, on this computer and not in OneDrive. Its keys start
/// with this. A phone sees nothing of it.
pub(crate) const AWAY: &str = "review-bin/";
fn may_see_away() -> bool { crate::in_window() || crate::review::trial() }

/// The folder whose `_trash` holds this one, and its key in there.
fn bin_of(kept: &str) -> (PathBuf, &str) { match kept.strip_prefix(AWAY) { Some(k) => (crate::review::folder(), k), None => (onedrive(), kept) } }
/// Where a thing of either bin lies.
pub(crate) fn place(kept: &str) -> PathBuf { let (od, k) = bin_of(kept); od.join("_trash").join(k) }
/// The log of the bin of the review, and its things as the page Bin and `bin_restore` know them.
pub(crate) fn away_log() -> PathBuf { crate::review::folder().join("_trash").join("manifest.md") }
pub(crate) fn away_list() -> Vec<Binned> {
    if !may_see_away() { return vec![]; }
    let od = crate::review::folder();
    let name = od.file_name().unwrap_or_default().to_string_lossy().into_owned();
    list_in(&od).into_iter().map(|b| { let kept = format!("{AWAY}{}", b.kept); Binned { from: if b.from.is_empty() { name.clone() } else { format!("{name}/{}", b.from) }, id: crate::pc::bin::life_key(&kept), kept, ..b } }).collect()
}

/// One file in the bin.
#[derive(Serialize, Debug, Default, PartialEq, Clone)]
pub struct Binned {
    /// The file name, as it was.
    pub name: String,
    /// Where it was, as a folder under OneDrive with `/`.
    pub from: String,
    /// The day it was deleted, `YYYY-MM-DD`.
    pub day: String,
    /// Its path under `_trash`, the key to restore it.
    pub kept: String,
    /// Why, as the manifest says (`deleted in Life OS clips`).
    pub why: String,
    pub size: u64,
    /// A tool of Make: it waits as a whole folder.
    pub folder: bool,
    /// For deleted lines: the first of them, and how many. Empty and 0 for a file.
    pub text: String,
    pub lines: usize,
    /// The time of the day, `HH:MM`.
    pub time: String,
    /// The days it still waits here: 0 is the last one.
    pub left: i64,
    /// The key the page Bin asks for its picture with. It holds no name.
    pub id: String,
}

/// The moves in the manifest, newest first: `day time | move | from | kept | why | `, and
/// `| lines |` for deleted lines. Other lines are skipped. Gives day, from, kept, why and time.
pub fn moves(manifest: &str) -> Vec<(String, String, String, String, String)> {
    let mut v: Vec<_> = manifest.lines().filter_map(|l| {
        let p: Vec<&str> = l.split(" | ").map(str::trim).collect();
        if p.len() < 5 || (p[1] != "move" && p[1] != "lines") { return None; }
        let (day, time) = p[0].split_once(' ').unwrap_or((p[0], ""));
        (day.len() == 10).then(|| (day.to_string(), p[2].to_string(), p[3].to_string(), p[4].to_string(), time.trim().to_string()))
    }).collect();
    v.reverse();
    v
}

/// Where a thing of the bin was, on this computer. The log holds the whole path, and OneDrive can lie elsewhere on the other computer.
/// The key in the bin has the folders below OneDrive. Another one than those stays as it is written, and nothing goes back there.
fn here(od: &Path, from: &str, kept: &str) -> PathBuf {
    let from = PathBuf::from(from);
    if from.starts_with(od) { return from; }
    let low = |p: &Path| PathBuf::from(p.to_string_lossy().to_lowercase());
    let own = || {
        let dir = Path::new(kept).parent()?.components().skip(1).collect::<PathBuf>(); // without the day
        (safe(kept) && dir.components().next().is_some() && low(from.parent()?).ends_with(low(&dir))).then_some(od.join(dir).join(from.file_name()?))
    };
    own().unwrap_or(from)
}

/// The lines that are back in their file, by the log. Their copy may still lie in the bin: it could not step aside then. A name that
/// a later delete took again counts as new.
fn returned(log: &str) -> std::collections::HashSet<&str> {
    let mut back = std::collections::HashSet::new();
    for p in log.lines().map(|l| l.split(" | ").map(str::trim).collect::<Vec<_>>()).filter(|p| p.len() > 3) {
        match p[1] { "restore" if p[2].ends_with(".lines.json") => { back.insert(p[2]); } "lines" => { back.remove(p[3]); } _ => {} }
    }
    back
}

/// One run of lines a delete took out: where it sat in the file after the delete, and the line above it.
#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
pub struct Block { pub at: usize, pub above: Option<String>, pub lines: Vec<String> }

/// What a delete took out. `whole` is the file before and after, kept when the delete changed more than it took out.
#[derive(Serialize, Deserialize, Debug, PartialEq, Clone, Default)]
pub struct Taken {
    pub blocks: Vec<Block>, pub whole: Option<(String, String)>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub went: Option<Went>,
}

/// Where the things went when the delete was a move. They stand there now, so they leave that list when they come back, whoever asks:
/// the Undo bar and the page Bin.
#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
pub enum Went { Album(crate::shopping::Away), Groceries(Vec<crate::wellbeing::NewGrocery>), Kitchen(crate::wellbeing::PutAway) }

impl Went {
    /// The other file. All of them stand in the folder of the file that the lines left, or below it.
    fn file(&self, dir: &Path) -> PathBuf { dir.join(match self { Self::Album(_) => crate::shopping::FILE, Self::Groceries(_) => "groceries.md", Self::Kitchen(_) => "meals/now.md" }) }
    fn out_of(&self, text: &str) -> String {
        match self { Self::Album(a) => crate::shopping::undo_moved(text, a), Self::Groceries(g) => crate::wellbeing::without(text, g), Self::Kitchen(k) => crate::wellbeing::put_back(text, k) }
    }
}

/// The lines that went from `before` to leave `after`, as runs.
pub fn taken(before: &str, after: &str) -> Taken {
    let a: Vec<&str> = after.lines().collect();
    // A save leaves out the mark that Notepad puts at the start. That is no change of the first line.
    let lines = if after.starts_with('\u{feff}') { before } else { before.trim_start_matches('\u{feff}') };
    let (mut j, mut above, mut open) = (0, None::<&str>, false);
    let mut blocks: Vec<Block> = vec![];
    for l in lines.lines() {
        if j < a.len() && a[j] == l { j += 1; above = Some(l); open = false; continue; }
        match blocks.last_mut() {
            Some(b) if open => b.lines.push(l.into()),
            _ => blocks.push(Block { at: j, above: above.map(String::from), lines: vec![l.into()] }),
        }
        open = true;
    }
    if j == a.len() { Taken { blocks, ..Default::default() } } else { Taken { whole: Some((before.into(), after.into())), ..Default::default() } }
}

/// `text` with the taken lines back where they were: under the same line above if it is still there, else at the same place.
pub fn put_back(text: &str, t: &Taken) -> R<String> {
    if let Some((before, after)) = &t.whole {
        if text.lines().eq(after.lines()) { return Ok(before.clone()); }
        return Err("That file changed since, so those lines can't go back by themselves".into());
    }
    let mut v: Vec<String> = text.lines().map(String::from).collect();
    // The last run first, so the places of the earlier ones still hold.
    for b in t.blocks.iter().rev() {
        let near = b.at.min(v.len());
        let at = match &b.above {
            None => 0,
            Some(a) => (0..v.len()).filter(|&k| &v[k] == a).min_by_key(|&k| k.abs_diff(near.saturating_sub(1))).map_or(near, |k| k + 1),
        };
        v.splice(at..at, b.lines.iter().cloned());
    }
    let mut s = v.join("\n");
    s.push('\n');
    Ok(s)
}

/// Keeps the lines a delete took out of `file` in the bin and logs it. Returns its key for Undo, "" when nothing went.
pub fn keep_lines(od: &Path, file: &Path, before: &str, after: &str, day: &str, time: &str, why: &str) -> R<String> { keep(od, file, taken(before, after), day, time, why) }

fn keep(od: &Path, file: &Path, t: Taken, day: &str, time: &str, why: &str) -> R<String> {
    if t.blocks.is_empty() && t.whole.is_none() { return Ok(String::new()); }
    let _saving = saving();
    let rel_path = file.strip_prefix(od).map_err(|_| "That file is not in the folder of your files".to_string())?;
    let trash = od.join("_trash");
    let manifest = trash.join("manifest.md");
    let mut m = read_manifest(&manifest)?;
    let dir = trash.join(day).join(rel_path.parent().unwrap_or(Path::new("")));
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let stem = crate::library::stem(file);
    let dest = (1..).map(|n| dir.join(if n == 1 { format!("{stem}.lines.json") } else { format!("{stem} ({n}).lines.json") }))
        .find(|p| !p.exists()).unwrap_or_default();
    write_atomic(&dest, &serde_json::to_string_pretty(&t).map_err(|e| e.to_string())?)?;
    let kept = rel(&trash, &dest);
    if !m.is_empty() && !m.ends_with('\n') { m.push('\n'); }
    m.push_str(&format!("{day} {time} | lines | {} | {kept} | {why} | \n", text(file)));
    write_atomic(&manifest, &m)?; // if it fails the copy stays: the lines may not get back into their file either, and the bin lists only what the log names
    Ok(kept)
}

/// Runs a delete that rewrites `file`, and keeps what it took out in the bin. Returns the key for Undo.
/// If the bin can't take it, the file goes back as it was and nothing is deleted.
pub fn cut(file: &Path, why: &str, run: impl FnOnce() -> R<()>) -> R<String> {
    cut_in(&onedrive(), file, why, run)
}
fn cut_in(od: &Path, file: &Path, why: &str, run: impl FnOnce() -> R<()>) -> R<String> { moved_in(od, file, why, None, run) }

/// The same for a delete that was a move: `went` says where the things stand now.
pub fn moved_in(od: &Path, file: &Path, why: &str, went: Option<Went>, run: impl FnOnce() -> R<()>) -> R<String> {
    let _saving = saving();
    // A file that cannot be read is no empty file: Undo would bring back nothing, or empty the file.
    let before = raw(file)?;
    run()?;
    let now = chrono::Local::now();
    let after = raw(file);
    after.clone().and_then(|after| keep(od, file, Taken { went, ..taken(&before, &after) }, &now.format("%Y-%m-%d").to_string(), &now.format("%H:%M").to_string(), why))
        .inspect_err(|_| {
            // A line that came in meanwhile stays.
            let back = match (&after, raw(file)) { (Ok(a), Ok(now)) if now != *a => put_back(&now, &taken(&before, a)).unwrap_or(now), _ => before.clone() };
            crate::notes::put_over(file);
            let _ = write_atomic(file, &back);
        })
}

/// A line as the bin shows it: no list mark, tick box or heading mark.
fn plain(l: &str) -> String {
    let t = l.trim().trim_start_matches('#').trim_start();
    let t = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")).unwrap_or(t);
    t.strip_prefix("[ ] ").or_else(|| t.strip_prefix("[x] ")).or_else(|| t.strip_prefix("[X] ")).unwrap_or(t).to_string()
}

fn read_taken(p: &Path) -> Option<Taken> { serde_json::from_str(&fs::read_to_string(p).ok()?).ok() }

/// A path under `_trash` that stays inside it.
fn safe(rel: &str) -> bool {
    let p = Path::new(rel);
    !rel.is_empty() && p.components().all(|c| matches!(c, Component::Normal(_)))
}

/// The files still in the bin, newest first.
pub fn list_in(od: &Path) -> Vec<Binned> {
    fs::read_to_string(od.join("_trash").join("manifest.md")).map_or(vec![], |m| list_of(od, &m))
}
/// The same from a log that is read already.
pub(crate) fn list_of(od: &Path, log: &str) -> Vec<Binned> {
    let trash = od.join("_trash");
    let (mut seen, back) = (std::collections::HashSet::new(), returned(log));
    let (today, mut since) = (chrono::Local::now().date_naive(), std::collections::HashMap::new());
    moves(log).into_iter().filter_map(|(day, from, kept, why, time)| {
        if !safe(&kept) || back.contains(kept.as_str()) || !seen.insert(kept.clone()) { return None; }
        let md = fs::metadata(trash.join(&kept)).ok().filter(|m| m.is_file() || is_tool(&trash.join(&kept)))?;
        let f = here(od, &from, &kept);
        let name = f.file_name()?.to_string_lossy().into_owned();
        let folder = f.parent().map(|p| text(p.strip_prefix(od).unwrap_or(p))).unwrap_or_default();
        let (text, lines) = if kept.ends_with(".lines.json") {
            let t = read_taken(&trash.join(&kept))?;
            let all: Vec<&String> = t.blocks.iter().flat_map(|b| &b.lines).collect();
            match &t.whole {
                Some(_) => ("Lines from this file".to_string(), 0),
                None => (all.iter().find(|l| !l.trim().is_empty()).map_or(String::new(), |l| plain(l)), all.len()),
            }
        } else { (String::new(), 0) };
        let size = if md.is_dir() { weight(&trash.join(&kept)) } else { md.len() };
        let dir = kept.split(['/', '\\']).next().unwrap_or_default().to_string();
        let left = since.entry(dir).or_insert_with_key(|d| came(&trash, d)).map_or(KEEP_DAYS, |d| KEEP_DAYS - (today - d).num_days()).clamp(0, KEEP_DAYS);
        Some(Binned { name, from: folder, day, id: crate::pc::bin::life_key(&kept), kept, why, size, folder: md.is_dir(), text, lines, time, left })
    }).collect()
}

/// A tool of Make is a folder, and the one kind of folder that waits in the bin as a whole.
fn is_tool(p: &Path) -> bool { p.is_dir() && p.join("tool.html").is_file() }
fn weight(d: &Path) -> u64 { fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.metadata().map_or(0, |m| if m.is_dir() { weight(&e.path()) } else { m.len() })).sum() }

/// Moves the folder of a tool into the bin and logs it. Returns its key there.
pub(crate) fn folder_in(od: &Path, dir: &Path, day: &str, time: &str, why: &str) -> R<String> {
    let _saving = saving();
    if !is_tool(dir) || dir.components().any(|c| matches!(c, Component::ParentDir)) { return Err("That is not there any more".into()); }
    let trash = od.join("_trash");
    let to = trash.join(day).join(dir.strip_prefix(od).map_err(|_| "That is not in the folder of your files")?);
    let (above, name) = (to.parent().ok_or("That has no folder")?, to.file_name().unwrap_or_default().to_string_lossy().into_owned());
    fs::create_dir_all(above).map_err(|e| e.to_string())?;
    let (to, manifest) = (free_name(above, &name), trash.join("manifest.md"));
    // The line first, as in `library::trash_many`: without it the folder would be lost in the bin.
    let mut m = read_manifest(&manifest)?;
    let was = m.clone();
    if !m.is_empty() && !m.ends_with('\n') { m.push('\n'); }
    m.push_str(&format!("{day} {time} | move | {} | {} | {why} | \n", text(dir), rel(&trash, &to)));
    write_atomic(&manifest, &m)?;
    if let Err(e) = move_file(dir, &to) { let _ = write_atomic(&manifest, &was); return Err(format!("Could not move it: {e}. Close what uses it and try again.")); }
    Ok(rel(&trash, &to))
}

/// The day a day's folder counts its week from: its own, or the day it came back from the bin of Windows (pc/bin.rs).
fn came(trash: &Path, day: &str) -> Option<chrono::NaiveDate> {
    let read = |s: &str| chrono::NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d").ok();
    let own = read(day)?;
    Some(fs::read_to_string(trash.join(day).join(crate::pc::bin::MARK)).ok().and_then(|t| read(&t)).filter(|d| *d <= chrono::Local::now().date_naive()).map_or(own, |d| d.max(own)))
}

/// The deleted lines of one entry, as they were in their file.
pub(crate) fn lines_of(kept: &str) -> Option<String> {
    if !safe(kept) || !kept.ends_with(".lines.json") { return None; }
    read_taken(&onedrive().join("_trash").join(kept)).map(|t| words(&t))
}
/// A delete that changed more than it took out kept the whole file: then it is the file as it was before.
fn words(t: &Taken) -> String {
    if let Some((before, _)) = &t.whole { return before.clone(); }
    t.blocks.iter().map(|b| b.lines.join("\n")).collect::<Vec<_>>().join("\n\n")
}

/// Puts a file back where it was (a free name if that place is taken) and logs it. Returns where it went.
pub fn restore_in(od: &Path, kept: &str, day: &str, time: &str) -> R<String> {
    let _saving = saving();
    let trash = od.join("_trash");
    if !safe(kept) { return Err("Not a file in the bin".into()); }
    let src = trash.join(kept);
    if !src.is_file() && !is_tool(&src) { return Err("That file is not in the bin any more".into()); }
    let manifest = trash.join("manifest.md");
    let mut m = fs::read_to_string(&manifest).map_err(|e| format!("Could not read the bin log: {e}"))?;
    let from = moves(&m).into_iter().find(|x| x.2 == kept).map(|x| x.1).ok_or("The bin log does not say where it came from")?;
    let from = here(od, &from, kept);
    // Only back into OneDrive, and never through `..`.
    if !from.starts_with(od) || from.components().any(|c| matches!(c, Component::ParentDir)) { return Err("It came from outside the folder of your files".into()); }
    if kept.ends_with(".lines.json") {
        let from = crate::projects::moved_to(&from).unwrap_or(from); // a line of an old Work file goes back where that file is now
        if returned(&m).contains(kept) { return Err("Those lines are back already".into()); }
        let t = read_taken(&src).ok_or("Could not read those lines in the bin")?;
        let was = raw(&from)?;
        let mut files = vec![(from.clone(), match crate::learning::own::back(&from, &was, &t) { Some(s) => s, None => put_back(&was, &t)? }, was)]; // each with its new text and its old one
        if let Some(went) = &t.went {
            let other = went.file(from.parent().unwrap_or(od));
            if other == from { files[0].1 = went.out_of(&files[0].1); } else {
                let was = raw(&other)?;
                let now = went.out_of(&crate::notes::plain(&was));
                if now != crate::notes::plain(&was) { files.push((other, now, was)); }
            }
        }
        let undo = |n: usize| for (f, new, was) in &files[..n] { if raw(f).is_ok_and(|now| now == *new) { let _ = write_atomic(f, was); } };
        for (n, (f, new, _)) in files.iter().enumerate() { write_atomic(f, new).inspect_err(|_| undo(n))?; }
        // Back in their file: the copy steps aside, so the bin stops listing it. OneDrive or a virus scanner can hold it a moment.
        let aside = free_name(src.parent().unwrap_or(&trash), &format!("{}.restored", src.file_name().unwrap_or_default().to_string_lossy()));
        let gone = (0..4).any(|n| { if n > 0 { std::thread::sleep(std::time::Duration::from_millis(250)); } fs::rename(&src, &aside).is_ok() });
        if !m.is_empty() && !m.ends_with('\n') { m.push('\n'); }
        m.push_str(&format!("{day} {time} | restore | {kept} | {} | restored in Life OS | \n", text(&from)));
        // One of the two is enough to say that they are back. With neither, the next press would add them once more.
        if let Err(e) = write_atomic(&manifest, &m) && !gone { undo(files.len()); return Err(e); }
        return Ok(text(&from));
    }
    let dir = from.parent().ok_or("No folder to put it back in")?;
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let dest = if from.exists() { free_name(dir, &from.file_name().unwrap_or_default().to_string_lossy()) } else { from.clone() };
    move_file(&src, &dest).map_err(|e| format!("Could not put it back: {e}"))?;
    if !m.is_empty() && !m.ends_with('\n') { m.push('\n'); }
    m.push_str(&format!("{day} {time} | restore | {kept} | {} | restored in Life OS | \n", text(&dest)));
    let _ = write_atomic(&manifest, &m); // it is back: a log that cannot be written must not say that it failed
    Ok(text(&dest))
}

/// Puts many files back at once, with one write of the log. Gives where each went, none for one that stayed.
pub(crate) fn restore_many(od: &Path, kept: &[String], day: &str, time: &str) -> R<Vec<Option<PathBuf>>> {
    let _saving = saving();
    let (trash, manifest) = (od.join("_trash"), od.join("_trash").join("manifest.md"));
    let mut m = fs::read_to_string(&manifest).map_err(|e| format!("Could not read the bin log: {e}"))?;
    let from: std::collections::HashMap<String, String> = moves(&m).into_iter().rev().map(|x| (x.2, x.1)).collect();
    if !m.is_empty() && !m.ends_with('\n') { m.push('\n'); }
    let back = kept.iter().map(|k| {
        let to = here(od, from.get(k)?, k);
        let (src, dir) = (trash.join(k), to.parent()?);
        if !safe(k) || !src.is_file() || !to.starts_with(od) || to.components().any(|c| matches!(c, Component::ParentDir)) { return None; }
        fs::create_dir_all(dir).ok()?;
        let dest = if to.exists() { free_name(dir, &to.file_name()?.to_string_lossy()) } else { to.clone() };
        move_file(&src, &dest).ok()?;
        m.push_str(&format!("{day} {time} | restore | {k} | {} | restored in Life OS | \n", text(&dest)));
        Some(dest)
    }).collect();
    let _ = write_atomic(&manifest, &m); // they are back: a log that cannot be written must not say that it failed
    Ok(back)
}

/// Day folders (`YYYY-MM-DD`) more than `KEEP_DAYS` before `today`.
pub fn old_days<'a>(names: impl IntoIterator<Item = &'a str>, today: chrono::NaiveDate) -> Vec<String> {
    names.into_iter().filter(|n| {
        chrono::NaiveDate::parse_from_str(n, "%Y-%m-%d").is_ok_and(|d| (today - d).num_days() > KEEP_DAYS)
    }).map(String::from).collect()
}

static CLEARING: std::sync::Mutex<()> = std::sync::Mutex::new(());
/// Sends day folders older than 7 days to the Windows Recycle Bin. Runs behind the list when the bin is opened.
fn clear_old(od: &Path) {
    let trash = od.join("_trash");
    let Ok(rd) = fs::read_dir(&trash) else { return };
    let names: Vec<String> = rd.flatten().filter(|e| e.path().is_dir()).map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    let today = chrono::Local::now().date_naive();
    for d in old_days(names.iter().map(String::as_str), today) {
        if came(&trash, &d).is_some_and(|d| (today - d).num_days() <= KEEP_DAYS) { continue; }
        away(&trash.join(d), &|p| to_windows_bin(p).is_ok());
    }
}
/// A day too large for the bin of Windows goes in parts, so only the one thing that does not fit stays here.
fn away(p: &Path, go: &dyn Fn(&Path) -> bool) {
    if go(p) || !p.is_dir() || is_tool(p) { return; }
    for e in fs::read_dir(p).into_iter().flatten().flatten() { away(&e.path(), go); }
    let _ = fs::remove_dir(p); // an empty one only
}

/// Deletes for good all that waits in the bin of Life OS and in that of the review. Only the page Bin asks for it, after its question.
pub(crate) fn empty() {
    let _one = CLEARING.lock().unwrap_or_else(|e| e.into_inner()); // a day on its way to Windows arrives first, so it goes from there
    empty_in(&onedrive());
    if may_see_away() { empty_in(&crate::review::folder()); crate::review::changed(); }
}
/// The days go, also what no line of the log names. The log stays: the next delete writes on in it, and it lists only what is there.
fn empty_in(od: &Path) {
    let _saving = saving();
    for e in fs::read_dir(od.join("_trash")).into_iter().flatten().flatten() {
        if chrono::NaiveDate::parse_from_str(&e.file_name().to_string_lossy(), "%Y-%m-%d").is_ok() { wipe(&e.path()); }
    }
}
/// Deletes for good, as far as Windows lets it: what another program holds stays. A link goes, and not what it leads to.
pub(crate) fn wipe(p: &Path) {
    let Ok(m) = fs::symlink_metadata(p) else { return };
    if m.is_dir() { for e in fs::read_dir(p).into_iter().flatten().flatten() { wipe(&e.path()); } }
    let mut may = m.permissions();
    #[allow(clippy::permissions_set_readonly_false)] // it goes in the next line
    if may.readonly() { may.set_readonly(false); let _ = fs::set_permissions(p, may); }
    let _ = if m.is_dir() { fs::remove_dir(p) } else { fs::remove_file(p).or_else(|_| fs::remove_dir(p)) }; // a link to a folder is a folder
}

/// Sends a file or a folder to the Windows Recycle Bin.
pub(crate) fn to_windows_bin(file: &Path) -> R<()> { apart(|| trash::delete(file)).map_err(|e| format!("Windows did not take it into the bin: {e}")) }
/// On a new thread. `trash` starts COM its own way and fails where a thread has it in the other one, as threads of commands may.
pub(crate) fn apart<T: Send>(f: impl FnOnce() -> T + Send) -> T { std::thread::scope(|s| s.spawn(f).join().unwrap_or_else(|e| std::panic::resume_unwind(e))) }

#[tauri::command(async)]
pub fn bin_list() -> R<Vec<Binned>> {
    let od = onedrive();
    readable(&od)?;
    let mut l = list_in(&od);
    l.extend(away_list());
    l.sort_by(|a, b| (&b.day, &b.time).cmp(&(&a.day, &a.time)));
    // What was behind the PIN has no name here, on no screen. The page Bin counts it and shows it after the PIN.
    let papers = crate::documents::sizes();
    l.retain(|b| !crate::pc::bin::shut(b, &papers));
    // After the list, on its own thread: sending gigabytes to the Recycle Bin took minutes, and the bin stayed blank until then.
    if !crate::in_window() { return Ok(l); }
    std::thread::spawn(move || { if let Ok(_one) = CLEARING.try_lock() { clear_old(&od); clear_old(&crate::review::folder()); } });
    Ok(l)
}

/// A bin whose log cannot be read (OneDrive holds it) is not an empty bin.
fn readable(od: &Path) -> R<()> {
    match fs::read_to_string(od.join("_trash/manifest.md")) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err("Could not read the bin. Try again in a moment.".into()),
        _ => Ok(()),
    }
}

#[tauri::command(async)]
pub fn bin_restore(kept: String) -> R<String> {
    let _saving = crate::notes::saving(); // the bin's log and the file it goes back into
    let now = chrono::Local::now();
    if kept.starts_with(AWAY) && !may_see_away() { return Err("Not a file in the bin".into()); }
    let (od, key) = bin_of(&kept);
    let to = restore_in(&od, key, &now.format("%Y-%m-%d").to_string(), &now.format("%H:%M").to_string())?;
    if kept.starts_with(AWAY) { crate::review::came_back(&to); }
    else { let _ = crate::library::back_in_albums(&od, &crate::hide::Home::here(), key, &to); } // it is back, also when an album cannot be saved
    Ok(to)
}

/// Undo of a delete of many: one write of the log for all. Gives how many stayed in the bin. Only for things of the app's own bin.
#[tauri::command(async)]
pub fn bin_restore_many(kept: Vec<String>) -> R<usize> {
    if kept.iter().any(|k| k.starts_with(AWAY)) { return Err("Not a file in the bin".into()); }
    let _saving = crate::notes::saving();
    let (od, now, home) = (onedrive(), chrono::Local::now(), crate::hide::Home::here());
    let back = restore_many(&od, &kept, &now.format("%Y-%m-%d").to_string(), &now.format("%H:%M").to_string())?;
    for (k, to) in kept.iter().zip(&back) { if let Some(to) = to { let _ = crate::library::back_in_albums(&od, &home, k, &text(to)); } }
    Ok(back.iter().filter(|b| b.is_none()).count())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("life-os-bin-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn the_windows_bin_works_from_a_thread_that_checked_the_spelling() {
        use windows::Win32::System::Com::*;
        std::thread::spawn(|| unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED); // as spell.rs does
            let ours = || CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok(); // as `trash` does
            assert_eq!((ours(), apart(ours)), (false, true));
        }).join().unwrap();
    }

    #[test]
    fn a_log_that_cannot_be_read_is_not_an_empty_bin() {
        let od = tmp("unread");
        assert!(readable(&od).is_ok(), "nothing was ever deleted");
        fs::create_dir_all(od.join("_trash")).unwrap();
        fs::write(od.join("_trash/manifest.md"), [0xff, 0xfe, 0x00]).unwrap();
        assert!(readable(&od).is_err());
    }

    #[test]
    fn lists_what_is_still_there_and_restores_it() {
        let od = tmp("restore");
        let clip = od.join("03_Gaming/Clips/Game/a.mp4");
        fs::create_dir_all(clip.parent().unwrap()).unwrap();
        fs::write(&clip, "x").unwrap();
        let kept = crate::library::trash_move(&od, &od.join("03_Gaming"), &clip, "2026-12-19", "10:30", "deleted in Life OS clips").unwrap();
        let l = list_in(&od);
        assert_eq!(l.len(), 1);
        assert_eq!((l[0].name.as_str(), l[0].from.as_str(), l[0].day.as_str(), l[0].kept.as_str()), ("a.mp4", "03_Gaming/Clips/Game", "2026-12-19", kept.as_str()));
        // A new a.mp4 took its place meanwhile: the old one comes back next to it.
        fs::write(&clip, "new").unwrap();
        let back = restore_in(&od, &kept, "2026-12-20", "09:00").unwrap();
        assert!(back.ends_with("a (2).mp4"));
        assert_eq!(fs::read_to_string(&clip).unwrap(), "new");
        assert!(list_in(&od).is_empty(), "restored: gone from the bin");
        let m = fs::read_to_string(od.join("_trash/manifest.md")).unwrap();
        assert!(m.lines().last().unwrap().starts_with("2026-12-20 09:00 | restore | "));
        assert!(restore_in(&od, &kept, "2026-12-20", "09:01").is_err(), "already back");
    }

    #[test]
    fn many_come_back_with_one_write_and_one_that_is_gone_says_so() {
        let od = tmp("many");
        let files: Vec<PathBuf> = ["a.jpg", "b.jpg", "c.jpg"].iter().map(|n| { let p = od.join("2024/2024-08").join(n); fs::create_dir_all(p.parent().unwrap()).unwrap(); fs::write(&p, n).unwrap(); p }).collect();
        let kept = crate::library::trash_many(&od, &od, &files, "2026-12-19", "10:30", "x").0;
        assert_eq!(kept.len(), 3);
        fs::remove_file(od.join("_trash").join(&kept[1])).unwrap(); // somebody else took it
        fs::write(&files[2], "new").unwrap(); // and a new one stands in the place of this
        let asked: Vec<String> = kept.iter().cloned().chain(["../manifest.md".into(), "2026-12-19/nobody.jpg".into()]).collect();
        let back = restore_many(&od, &asked, "2026-12-20", "09:00").unwrap();
        assert_eq!(back.iter().map(|p| p.as_ref().map(|p| p.file_name().unwrap().to_string_lossy().into_owned())).collect::<Vec<_>>(), [Some("a.jpg".into()), None, Some("c (2).jpg".into()), None, None]);
        assert_eq!((fs::read_to_string(&files[0]).unwrap(), fs::read_to_string(&files[2]).unwrap()), ("a.jpg".into(), "new".into()));
        assert!(list_in(&od).is_empty());
        assert_eq!(restore_many(&od, &kept, "2026-12-20", "09:01").unwrap(), [None, None, None], "only once");
        fs::remove_dir_all(&od).unwrap();
    }

    #[test]
    fn never_leaves_the_bin_or_onedrive() {
        let od = tmp("safe");
        assert!(restore_in(&od, "../x", "2026-12-20", "09:00").is_err());
        assert!(restore_in(&od, "/etc/x", "2026-12-20", "09:00").is_err());
        let trash = od.join("_trash/2026-12-19");
        fs::create_dir_all(&trash).unwrap();
        fs::write(trash.join("b.txt"), "x").unwrap();
        fs::write(od.join("_trash/manifest.md"), "2026-12-19 10:00 | move | /elsewhere/b.txt | 2026-12-19/b.txt | why | \n").unwrap();
        assert!(restore_in(&od, "2026-12-19/b.txt", "2026-12-20", "09:00").is_err());
        assert!(trash.join("b.txt").is_file());
    }

    #[test]
    fn a_file_that_cannot_be_read_loses_nothing_to_a_delete() {
        let od = tmp("odd-letters");
        let f = od.join("01_Personal/Life OS/todo.md");
        fs::create_dir_all(f.parent().unwrap()).unwrap();
        // Saved by another program with letters that are not UTF-8.
        fs::write(&f, b"- [ ] Caf\xe9\n- [ ] Milk\n").unwrap();
        let ran = std::cell::Cell::new(false);
        assert!(cut_in(&od, &f, "x", || { ran.set(true); Ok(()) }).is_err() && !ran.get(), "nothing is deleted that the bin cannot keep");
        assert!(list_in(&od).is_empty());
        // Broken by the delete itself: the words of before are back.
        fs::write(&f, "- [ ] Milk\n").unwrap();
        assert!(cut_in(&od, &f, "x", || { fs::write(&f, [0xff]).unwrap(); Ok(()) }).is_err());
        assert_eq!(fs::read_to_string(&f).unwrap(), "- [ ] Milk\n");
    }

    #[test]
    fn a_list_that_cannot_be_read_or_logged_loses_nothing() {
        let od = tmp("held");
        let f = od.join("a.md");
        fs::write(&f, [0xFF, 0xFE, 0x00]).unwrap(); // not readable as text, as a file that OneDrive holds
        assert!(cut_in(&od, &f, "x", || panic!("nothing is deleted")).is_err());
        fs::write(&f, "a\nb\n").unwrap();
        fs::create_dir_all(od.join("_trash/manifest.md")).unwrap(); // a log that cannot be written
        assert!(cut_in(&od, &f, "x", || write_atomic(&f, "a\n")).is_err());
        assert_eq!(fs::read_to_string(&f).unwrap(), "a\nb\n", "the line is back");
        fs::remove_dir(od.join("_trash/manifest.md")).unwrap();
        fs::write(od.join("_trash/manifest.md"), "").unwrap();
        cut_in(&od, &f, "x", || write_atomic(&f, "a\n")).unwrap();
        assert_eq!(list_in(&od)[0].text, "b");
        let _ = fs::remove_dir_all(&od);
    }

    #[test]
    fn deleted_lines_wait_in_the_bin_and_go_back_where_they_were() {
        let od = tmp("lines");
        let f = od.join("01_Personal/Life OS/todo.md");
        fs::create_dir_all(f.parent().unwrap()).unwrap();
        let before = "# To-do\n\n- [ ] Milk\n- [ ] Bread\n- [ ] Eggs\n";
        let after = "# To-do\n\n- [ ] Milk\n- [ ] Eggs\n";
        fs::write(&f, after).unwrap();
        let kept = keep_lines(&od, &f, before, after, "2026-12-21", "10:00", "deleted in Life OS to-dos").unwrap();
        assert!(kept.ends_with("todo.lines.json"), "{kept}");
        let l = list_in(&od);
        assert_eq!((l[0].text.as_str(), l[0].lines, l[0].from.as_str()), ("Bread", 1, "01_Personal/Life OS"));
        // Meanwhile a new line went on top: Bread still goes back under Milk.
        fs::write(&f, "# To-do\n\n- [ ] Call Sam\n- [ ] Milk\n- [ ] Eggs\n").unwrap();
        restore_in(&od, &kept, "2026-12-21", "10:01").unwrap();
        assert_eq!(fs::read_to_string(&f).unwrap(), "# To-do\n\n- [ ] Call Sam\n- [ ] Milk\n- [ ] Bread\n- [ ] Eggs\n");
        assert!(list_in(&od).is_empty(), "back: gone from the bin");
        assert!(restore_in(&od, &kept, "2026-12-21", "10:02").is_err(), "only once");
        assert_eq!(keep_lines(&od, &f, "a\n", "a\n", "2026-12-21", "10:03", "x").unwrap(), "", "nothing went, nothing kept");
        let k1 = keep_lines(&od, &f, "a\nb\n", "a\n", "2026-12-21", "10:04", "x").unwrap();
        let k2 = keep_lines(&od, &f, "a\nc\n", "a\n", "2026-12-21", "10:05", "x").unwrap();
        assert!(k1 != k2 && k2.ends_with("todo (2).lines.json"), "{k2}");
        assert_eq!(list_in(&od).len(), 2);
    }

    #[test]
    fn lines_that_are_back_are_never_added_again() {
        use std::os::windows::fs::OpenOptionsExt;
        let od = tmp("twice");
        let (f, log) = (od.join("todo.md"), od.join("_trash/manifest.md"));
        let hold = |p: &Path| fs::OpenOptions::new().read(true).share_mode(1).open(p).unwrap(); // others may read it, and no more
        let bread = || { fs::write(&f, "- Milk\n- Bread\n").unwrap(); cut_in(&od, &f, "x", || write_atomic(&f, "- Milk\n")).unwrap() };
        let now = || fs::read_to_string(&f).unwrap();
        // Another program holds the copy in the bin, so it cannot step aside.
        let k = bread();
        let held = hold(&od.join("_trash").join(&k));
        restore_in(&od, &k, "2026-12-25", "10:00").unwrap();
        assert!(list_in(&od).is_empty(), "the log says that they are back");
        assert!(restore_in(&od, &k, "2026-12-25", "10:00").is_err() && now() == "- Milk\n- Bread\n", "once: {}", now());
        drop(held);
        assert!(restore_in(&od, &k, "2026-12-25", "10:01").is_err() && now() == "- Milk\n- Bread\n");
        // The log cannot be written, but the copy is out of the way: they are back, and that is said.
        let k = bread();
        let held = hold(&log);
        assert!(restore_in(&od, &k, "2026-12-25", "10:02").is_ok() && list_in(&od).is_empty());
        assert!(restore_in(&od, &k, "2026-12-25", "10:02").is_err() && now() == "- Milk\n- Bread\n");
        drop(held);
        // Neither of the two: then they are not back, and wait for the next press.
        let k = bread();
        let held = [hold(&log), hold(&od.join("_trash").join(&k))];
        assert!(restore_in(&od, &k, "2026-12-25", "10:03").is_err() && now() == "- Milk\n");
        drop(held);
        restore_in(&od, &k, "2026-12-25", "10:04").unwrap();
        assert_eq!(now(), "- Milk\n- Bread\n");
        // The same place in the bin for a later delete is a new one.
        let line = |t: &str, k: &str| format!("2026-12-25 {t} | {} | {k} | why | \n", if t < "11" { "lines | C:/od/todo.md" } else { "restore | a" });
        let (a, b) = (line("10:00", "a.lines.json"), "2026-12-25 11:00 | restore | a.lines.json | C:/od/todo.md | x | \n");
        assert!(returned(&a).is_empty() && returned(&format!("{a}{b}")).contains("a.lines.json") && returned(&format!("{a}{b}{a}")).is_empty());
        let _ = fs::remove_dir_all(&od);
    }

    #[test]
    fn what_was_moved_leaves_the_other_list_when_it_comes_back() {
        let od = tmp("moved");
        let (shop, food, kitchen) = (od.join("shopping.md"), od.join("groceries.md"), od.join("meals/now.md"));
        let now = |f: &Path| fs::read_to_string(f).unwrap();
        // A thing of Shopping went to the groceries.
        let (was, list) = ("# Shopping\n\n## Tech\n\n- [ ] Milk\n", "# Groceries\n\n## Dairy\n\n- [ ] Eggs\n");
        fs::write(&shop, was).unwrap();
        fs::write(&food, list.replace("- [ ] Eggs\n", "- [ ] Eggs\n- [ ] Milk\n")).unwrap();
        let milk = crate::wellbeing::NewGrocery { aisle: "Dairy".into(), text: "Milk".into() };
        let k = moved_in(&od, &shop, "x", Some(Went::Groceries(vec![milk])), || write_atomic(&shop, "# Shopping\n\n## Tech\n\n")).unwrap();
        restore_in(&od, &k, "2026-12-25", "10:00").unwrap();
        assert_eq!((now(&shop).as_str(), now(&food).as_str()), (was, list));
        // What was bought went into the kitchen.
        let (bought, eaten) = ("# Groceries\n\n## Dairy\n\n- [ ] Eggs\n- [x] Milk\n", "# Kitchen\n\n## Cupboard\n\n- [ ] Rice\n");
        fs::write(&food, bought).unwrap();
        write_atomic(&kitchen, &format!("{eaten}- [ ] Milk\n")).unwrap();
        let away = crate::wellbeing::PutAway { new: vec!["Milk".into()], ..Default::default() };
        let k = moved_in(&od, &food, "x", Some(Went::Kitchen(away)), || write_atomic(&food, list)).unwrap();
        // The kitchen cannot be written: then the list stays as it is too, and the next press does both.
        let held = { use std::os::windows::fs::OpenOptionsExt; fs::OpenOptions::new().read(true).share_mode(1).open(&kitchen).unwrap() };
        assert!(restore_in(&od, &k, "2026-12-25", "10:01").is_err() && now(&food) == list);
        drop(held);
        restore_in(&od, &k, "2026-12-25", "10:02").unwrap();
        assert_eq!((now(&food).as_str(), now(&kitchen).as_str()), (bought, eaten));
        // An entry of an older version says nothing of it, and reads as before.
        assert_eq!(serde_json::from_str::<Taken>(r#"{"blocks":[],"whole":null}"#).unwrap(), Taken::default());
        assert!(!serde_json::to_string(&Taken::default()).unwrap().contains("went"));
        let _ = fs::remove_dir_all(&od);
    }

    #[test]
    fn what_the_bin_cannot_take_goes_back_beside_what_came_in() {
        use std::os::windows::fs::OpenOptionsExt;
        let od = tmp("full");
        let (f, m) = (od.join("list.md"), od.join("_trash/manifest.md"));
        fs::create_dir_all(m.parent().unwrap()).unwrap();
        fs::write(&m, "").unwrap();
        let (before, after) = ("# Films\n\n- [x] Up\n- [ ] Heat\n", "# Films\n\n- [ ] Heat\n");
        for (late, end) in [(None, before.to_string()), (Some("- [ ] from the phone\n"), format!("{before}- [ ] from the phone\n"))] {
            fs::write(&f, before).unwrap();
            let held = fs::OpenOptions::new().read(true).share_mode(1).open(&m).unwrap();
            // The phone writes while the bin is asked. It waits for the cut, as other tests can hold the save lock for longer than any sleep.
            let (went, gone) = std::sync::mpsc::channel();
            let phone = std::thread::spawn({ let f = f.clone(); move || if let Some(l) = late {
                gone.recv().unwrap();
                std::thread::sleep(std::time::Duration::from_millis(200));
                fs::write(f, format!("{after}{l}")).unwrap();
            } });
            assert!(cut_in(&od, &f, "x", || { write_atomic(&f, after)?; let _ = went.send(()); Ok(()) }).is_err());
            drop(held);
            phone.join().unwrap();
            assert_eq!(fs::read_to_string(&f).unwrap(), end);
            assert!(list_in(&od).is_empty());
        }
        fs::write(&f, before).unwrap();
        let kept = cut_in(&od, &f, "x", || write_atomic(&f, after)).unwrap();
        fs::write(&f, format!("{after}- [ ] Ran\n")).unwrap();
        restore_in(&od, &kept, "2026-12-23", "10:00").unwrap();
        assert_eq!(fs::read_to_string(&f).unwrap(), format!("{before}- [ ] Ran\n"), "Undo of a clear keeps the new line");
        let _ = fs::remove_dir_all(&od);
    }

    #[test]
    fn runs_of_lines_and_edits_are_taken_apart() {
        let t = taken("a\nx\ny\nb\nz\n", "a\nb\n");
        assert_eq!(t.blocks, vec![
            Block { at: 1, above: Some("a".into()), lines: vec!["x".into(), "y".into()] },
            Block { at: 2, above: Some("b".into()), lines: vec!["z".into()] },
        ]);
        assert_eq!(put_back("a\nb\n", &t).unwrap(), "a\nx\ny\nb\nz\n");
        let top = taken("x\na\n", "a\n");
        assert_eq!(put_back("new\na\n", &top).unwrap(), "x\nnew\na\n", "the first line goes back on top");
        // A delete that also changed a line keeps the whole file, and goes back only if nothing changed since.
        let marked = taken("\u{feff}# To-do\r\nx\r\nb\r\n", "# To-do\nb\n"); // the first save of a file from Notepad
        assert_eq!(put_back("# To-do\nb\nnew\n", &marked).unwrap(), "# To-do\nx\nb\nnew\n");
        let w = taken("a\nb\nc\n", "a\nB\n");
        assert!(w.whole.is_some() && w.blocks.is_empty());
        assert_eq!((words(&w), words(&t)), ("a\nb\nc\n".into(), "x\ny\n\nz".into()), "to look at, it is text and never the file that holds it");
        assert_eq!(put_back("a\nB\n", &w).unwrap(), "a\nb\nc\n");
        assert!(put_back("a\nB\nnew\n", &w).is_err());
    }

    #[test]
    fn only_days_past_a_week_go() {
        let today = chrono::NaiveDate::from_ymd_opt(2026, 12, 21).unwrap();
        assert_eq!(old_days(["2026-12-13", "2026-12-14", "2026-12-20", "notes", "2026-13-01"], today), vec!["2026-12-13"]);
    }

    #[test]
    fn an_emptied_bin_loses_its_days_and_nothing_else() {
        let od = std::env::temp_dir().join(format!("life-os-emptied-{}", std::process::id()));
        let _ = fs::remove_dir_all(&od);
        let put = |p: &str| { let f = od.join(p); fs::create_dir_all(f.parent().unwrap()).unwrap(); fs::write(&f, "x").unwrap(); f };
        for p in ["02_Files/stays.txt", "_trash/notes/stays.txt", "_trash/2026-12-20/02_Files/deep/a.txt", "_trash/2026-12-20/no line of the log.txt"] { put(p); }
        let held = put("_trash/2026-12-21/b.txt");
        let mut only_read = fs::metadata(&held).unwrap().permissions();
        only_read.set_readonly(true);
        fs::set_permissions(&held, only_read).unwrap();
        let log = "2026-12-20 10:00 | move | /x/02_Files/deep/a.txt | 2026-12-20/02_Files/deep/a.txt | why | \n";
        fs::write(od.join("_trash/manifest.md"), log).unwrap();
        assert_eq!(list_in(&od).len(), 1);
        empty_in(&od);
        assert!(list_in(&od).is_empty() && !od.join("_trash/2026-12-20").exists() && !od.join("_trash/2026-12-21").exists());
        assert!(od.join("02_Files/stays.txt").is_file() && od.join("_trash/notes/stays.txt").is_file());
        assert_eq!(fs::read_to_string(od.join("_trash/manifest.md")).unwrap(), log);
        fs::remove_dir_all(&od).unwrap();
    }

    #[test]
    fn reads_moves_newest_first() {
        let m = "2026-12-01 10:00 | move | /a | 2026-12-01/a | x | \nrandom\n2026-12-02 11:00 | restore | 2026-12-01/a | /a | r | \n2026-12-03 12:00 | move | /b | 2026-12-03/b | y | ";
        let v = moves(m);
        assert_eq!(v.iter().map(|x| x.2.as_str()).collect::<Vec<_>>(), ["2026-12-03/b", "2026-12-01/a"]);
        assert_eq!((v[0].0.as_str(), v[0].4.as_str()), ("2026-12-03", "12:00"));
    }

    #[test]
    fn a_day_that_came_back_from_windows_waits_a_week_again() {
        let od = tmp("again");
        let ago = |n: i64| (chrono::Local::now().date_naive() - chrono::Duration::days(n)).to_string();
        let (old, now) = (ago(30), ago(2));
        let mut log = String::new();
        for d in [&old, &now] {
            fs::create_dir_all(od.join("_trash").join(d)).unwrap();
            fs::write(od.join("_trash").join(d).join("a.txt"), "x").unwrap();
            log += &format!("{d} 10:00 | move | {}/a.txt | {d}/a.txt | deleted in Life OS | \n", text(&od));
        }
        fs::write(od.join("_trash/manifest.md"), log).unwrap();
        let left = |od: &Path| list_in(od).iter().map(|b| b.left).collect::<Vec<_>>();
        assert_eq!(left(&od), [5, 0]);
        fs::write(od.join("_trash").join(&old).join(crate::pc::bin::MARK), format!("{}\n", ago(1))).unwrap();
        assert_eq!(left(&od), [5, 6]);
        clear_old(&od);
        assert!(od.join("_trash").join(&old).join("a.txt").is_file(), "it does not leave again at once");
        // A mark that says nothing, or a day that is not there yet, does not count.
        for odd in ["", "soon", &ago(-3)] { fs::write(od.join("_trash").join(&old).join(crate::pc::bin::MARK), odd).unwrap(); assert_eq!(left(&od), [5, 0], "{odd}"); }
        let _ = fs::remove_dir_all(&od);
    }

    #[test]
    fn a_tool_waits_in_the_bin_as_one_and_comes_back_whole() {
        let od = tmp("tool");
        let t = od.join("01_Personal/Life OS/tools/Tea timer");
        fs::create_dir_all(t.join("versions")).unwrap();
        for (f, x) in [("tool.html", "<p>1"), ("kept.json", "{}"), ("versions/1.html", "<p>1")] { fs::write(t.join(f), x).unwrap(); }
        assert!(folder_in(&od, t.parent().unwrap(), "2026-12-25", "10:00", "x").is_err(), "no other folder");
        let kept = folder_in(&od, &t, "2026-12-25", "10:00", "deleted in Life OS make").unwrap();
        assert!(!t.exists());
        let l = list_in(&od);
        assert_eq!((l.len(), l[0].name.as_str(), l[0].from.as_str(), l[0].size, l[0].folder), (1, "Tea timer", "01_Personal/Life OS/tools", 10, true));
        assert!(restore_in(&od, &kept, "2026-12-25", "10:01").unwrap().ends_with("tools/Tea timer"));
        assert_eq!(fs::read_to_string(t.join("versions/1.html")).unwrap(), "<p>1");
        assert!(list_in(&od).is_empty());
        // The second one of a day, while a new one stands in its place.
        let kept = folder_in(&od, &t, "2026-12-25", "10:02", "x").unwrap();
        fs::create_dir_all(&t).unwrap();
        fs::write(t.join("tool.html"), "<p>new").unwrap();
        assert!(restore_in(&od, &kept, "2026-12-25", "10:03").unwrap().ends_with("tools/Tea timer (2)"));
    }

    #[test]
    fn what_the_other_computer_deleted_comes_back() {
        let od = std::env::temp_dir().join("lifeos-bin-two-pcs");
        let _ = fs::remove_dir_all(&od);
        let put = |p: &str| { let f = od.join("_trash").join(p); fs::create_dir_all(f.parent().unwrap()).unwrap(); fs::write(f, "x").unwrap(); };
        put("2026-12-01/03_Gaming/Clips/Game/a (2).mp4"); put("2026-12-01/03_Gaming/Clips/Game/b.mp4"); put("2026-12-01/other.txt"); put("2026-12-01/02_Files/c.txt");
        let there = r"D:\Cloud\OneDrive";
        let line = |from: &str, kept: &str| format!("2026-12-01 10:00 | move | {from} | {kept} | deleted in Life OS clips | \n");
        let log = [line(&format!(r"{there}\03_Gaming\Clips\Game\a.mp4"), "2026-12-01/03_Gaming/Clips/Game/a (2).mp4"), line(&format!(r"{there}\03_gaming\clips\Game\b.mp4"), "2026-12-01/03_Gaming/Clips/Game/b.mp4"),
            line(r"D:\Elsewhere\other.txt", "2026-12-01/other.txt"), line(r"D:\Elsewhere\c.txt", "2026-12-01/02_Files/c.txt")].concat();
        fs::write(od.join("_trash/manifest.md"), log).unwrap();
        assert!(list_in(&od).iter().filter(|b| b.name.ends_with(".mp4")).all(|b| b.from == "03_Gaming/Clips/Game"));
        let to = restore_in(&od, "2026-12-01/03_Gaming/Clips/Game/a (2).mp4", "2026-12-02", "10:00").unwrap();
        assert!(Path::new(&to) == od.join("03_Gaming/Clips/Game/a.mp4") && od.join("03_Gaming/Clips/Game/a.mp4").is_file());
        let many = restore_many(&od, &["2026-12-01/03_Gaming/Clips/Game/b.mp4".into(), "2026-12-01/02_Files/c.txt".into()], "2026-12-02", "10:00").unwrap();
        assert!(many[0].is_some() && many[1].is_none() && od.join("03_Gaming/Clips/Game/b.mp4").is_file());
        assert!(restore_in(&od, "2026-12-01/other.txt", "2026-12-02", "10:00").is_err(), "that one was never in OneDrive");
        let _ = fs::remove_dir_all(&od);
    }

    #[test]
    fn a_day_too_large_for_windows_goes_in_parts() {
        let d = std::env::temp_dir().join("lifeos-bin-parts");
        let _ = fs::remove_dir_all(&d);
        for f in ["day/a/small.txt", "day/a/big.mp4", "day/b/c/two.txt"] { let f = d.join(f); fs::create_dir_all(f.parent().unwrap()).unwrap(); fs::write(f, "x").unwrap(); }
        // Windows takes no folder with the big one in it.
        let has_big = |p: &Path| p.join("big.mp4").exists() || p.join("a/big.mp4").exists() || p.ends_with("big.mp4");
        away(&d.join("day"), &|p| !has_big(p) && if p.is_dir() { fs::remove_dir_all(p).is_ok() } else { fs::remove_file(p).is_ok() });
        assert!(d.join("day/a/big.mp4").is_file() && !d.join("day/a/small.txt").exists() && !d.join("day/b").exists());
        let _ = fs::remove_dir_all(&d);
    }
}

/// For fuzz.rs: what this module does with the text of a file.
#[cfg(test)]
pub(crate) fn shake(g: &mut crate::fuzz::Gen, t: &str) {
    let w = g.word();
    let n = t.lines().count();
    let (from, len) = (g.below(n), g.below(4));
    let after: String = t.lines().enumerate().filter(|(i, _)| !(from..from + len).contains(i)).map(|(_, l)| format!("{l}\n")).collect();
    let back = g.run("taken", || put_back(&after, &taken(t, &after)));
    if let Some(Ok(b)) = back { g.same("taken and back", &b, t); }
    g.run("moves", || drop(moves(t)));
    g.run("returned", || returned(t).len());
    g.run("words", || { plain(&w); safe(&w); old_days([w.as_str()], chrono::NaiveDate::from_ymd_opt(2026, 12, 20).unwrap()); });
}
