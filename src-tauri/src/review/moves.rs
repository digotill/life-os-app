//! Keep, delete and hide: a file of the waiting folder goes somewhere, never over another one, and Undo brings it back. A live photo goes
//! as one thing. Keep: the month of its day in the library, with that day as the time of the file, as "Add photos" does. Delete: the bin
//! beside the waiting folder, so on this computer and not in OneDrive. Hide: straight into `Photos\_private`, so OneDrive and the
//! other lists never see it anywhere else.

use super::book::{bare, is_rel, Book, Line, Thing};
use super::Dirs;
use crate::library::{move_file, mtime, stem, text, thumb_key};
use crate::photoadd::{date_it, why, Wall};
use chrono::{Local, NaiveDateTime, TimeZone};
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

type R<T> = Result<T, String>;

/// `n` went. `left` says why some stayed, empty when all went. `undo` is the number that takes it back.
#[derive(Serialize, Debug, Default)]
pub struct Went { pub n: usize, pub left: String, pub undo: usize }
/// What Undo could not bring back, empty when all is back. `again`: another press on Undo tries the rest.
#[derive(Serialize, Debug, Default, PartialEq)]
pub struct Undone { pub left: String, pub again: bool }

/// One press, for Undo. In memory only. What was hidden is forgotten after two minutes, as in Private.
pub(super) enum Past {
    /// Each file: where it was in the waiting folder and where it is. `album` and what came into it.
    Kept { files: Vec<(String, PathBuf)>, album: String, lines: Vec<String> },
    Binned(Vec<String>),
    Swapped(Vec<super::swap::Done>),
    Hidden { files: Vec<(String, PathBuf)>, things: Vec<Thing>, at: Instant },
}
#[derive(Default)]
pub struct Pasts { all: Vec<Option<Past>> }
impl Pasts { pub(super) fn add(&mut self, p: Past) -> usize { self.tidy(); self.all.push(Some(p)); self.all.len() }
    /// Lets go of what is too old to be taken back.
    fn tidy(&mut self) { for p in &mut self.all { if matches!(p, Some(Past::Hidden { at, .. }) if at.elapsed() > UNDO_FOR) { *p = None; } } }
}
const UNDO_FOR: Duration = Duration::from_secs(120);

fn local(secs: i64) -> NaiveDateTime { Local.timestamp_opt(secs, 0).earliest().map(|t| t.naive_local()).unwrap_or_default() }

/// The things with these paths. One that is not there any more is left out, a path that leads elsewhere is refused.
pub(super) fn things(b: &Book, rels: &[String]) -> R<Vec<Thing>> {
    if rels.iter().any(|r| !is_rel(r)) { return Err("That is not in the review".into()); }
    let all: Vec<Thing> = rels.iter().filter_map(|r| b.get(r)).filter(|t| b.file(&t.rel).is_some()).cloned().collect();
    if all.is_empty() && !rels.is_empty() { return Err("They are not here any more".into()); }
    Ok(all)
}
pub(super) fn files(t: &Thing) -> impl Iterator<Item = &String> { [&t.rel, &t.film].into_iter().filter(|r| !r.is_empty()) }
pub(super) fn small(dir: &Path, p: &Path) -> Option<PathBuf> { fs::metadata(p).ok().map(|m| dir.join(format!("{}.jpg", thumb_key(&text(p), m.len(), mtime(&m))))) }
/// The large copy beside a small one (`review_small`).
pub(super) fn large(small: &Path) -> PathBuf { small.with_file_name(format!("{}-full.jpg", stem(small))) }
/// Gives a file its day, when it has another one.
pub(super) fn dated(p: &Path, at: i64) -> std::io::Result<()> { if fs::metadata(p).is_ok_and(|m| mtime(&m) / 1000 == at as u64) { return Ok(()); } date_it(&fs::OpenOptions::new().write(true).open(p)?, local(at)) }

/// Gives a file this very moment, in milliseconds.
pub(super) fn dated_ms(p: &Path, at: u64) -> std::io::Result<()> { date_it(&fs::OpenOptions::new().write(true).open(p)?, Local.timestamp_millis_opt(at as i64).earliest().map(|t| t.naive_local()).unwrap_or_default()) }

/// Moves things into a folder of months. Gives where each file was and is, and why the first one stayed.
fn into(d: &Dirs, b: &mut Book, all: &[Thing], root: &Path, thumbs: Option<&Path>) -> (Vec<(String, PathBuf)>, usize, String) {
    let (mut wall, mut went, mut stayed, mut said) = (Wall::bare(root.to_path_buf()), vec![], 0, String::new());
    for t in all {
        let dir = wall.month(local(t.at));
        let name = wall.free(&dir, &stem(Path::new(&t.rel)));
        let mut one = vec![];
        let mut run = || -> std::io::Result<()> {
            fs::create_dir_all(&dir)?;
            for rel in files(t) {
                let from = d.wait.join(rel);
                if rel != &t.rel && !from.is_file() { continue; } // the film was taken away by hand
                let to = dir.join(format!("{name}.{}", crate::photoadd::kind(&from)));
                let old = small(&d.small, &from);
                dated(&from, t.at)?; // before the move: what can go wrong goes wrong while it still lies here
                move_file(&from, &to)?;
                one.push((rel.clone(), to.clone()));
                // Its small copy goes along, so the wall has it at once. The large one is not needed there, and of a hidden one nothing stays.
                if let Some(old) = old { let _ = fs::remove_file(large(&old)); match thumbs.and_then(|dir| small(dir, &to)) { Some(new) => { let _ = new.parent().map(fs::create_dir_all); let _ = fs::rename(&old, &new); } None => { let _ = fs::remove_file(&old); } } }
            }
            Ok(())
        };
        match run() {
            Ok(()) => { for (rel, _) in &one { b.went(rel); } went.extend(one); }
            Err(e) => {
                stayed += 1;
                if said.is_empty() { said = why(&e); }
                // Half a live photo stays nowhere: the picture comes back.
                for (rel, to) in one { if move_file(&to, &d.wait.join(&rel)).is_err() { b.went(&rel); went.push((rel, to)); } }
                for rel in files(t) { b.came(rel); } // its day may be another one now
            }
        }
    }
    (went, stayed, said)
}
pub(super) fn left(stayed: usize, all: usize, why: &str) -> String { match (stayed, all) { (0, _) => String::new(), (1, 1) => format!("It stayed here. {why}."), (n, all) => format!("{n} of {all} stayed here. {why}.") } }

/// Puts files back where they waited. Gives those that stayed. Where a picture stays its film stays too.
pub(super) fn back(d: &Dirs, b: &mut Book, all: &[(String, PathBuf)], thumbs: Option<&Path>) -> Vec<(String, PathBuf)> {
    let mut stayed: Vec<(String, PathBuf)> = vec![];
    for (rel, at) in all {
        if stayed.last().is_some_and(|x| bare(&x.0) == bare(rel)) { stayed.push((rel.clone(), at.clone())); continue; }
        let (to, old) = (d.wait.join(rel), thumbs.and_then(|t| small(t, at)));
        let _ = to.parent().map(fs::create_dir_all);
        if move_file(at, &to).is_err() { stayed.push((rel.clone(), at.clone())); continue; }
        if let Some((old, new)) = old.zip(small(&d.small, &to)) { let _ = fs::create_dir_all(&d.small); let _ = fs::rename(old, new); }
        b.came(rel);
    }
    stayed
}

pub fn keep(d: &Dirs, b: &mut Book, past: &mut Pasts, rels: &[String], album: &str) -> R<Went> {
    let _saving = crate::notes::saving();
    let all = things(b, rels)?;
    if !album.is_empty() { crate::albums::file(&d.home.albums, album)?; } // a name that Windows does not take is said before anything goes
    let (files, stayed, said) = into(d, b, &all, &d.home.photos, Some(&d.home.thumbs));
    if files.is_empty() { return Err(left(stayed, all.len(), &said)); }
    let mut said = left(stayed, all.len(), &said);
    let mut lines: Vec<String> = vec![];
    if !album.is_empty() {
        lines = files.iter().filter_map(|(_, to)| to.strip_prefix(&d.home.photos).ok().map(text)).collect();
        if let Err(e) = crate::albums::add_in(&d.home.albums, album, &lines) { lines.clear(); said = format!("They are kept, but not in the album: {e}"); }
    }
    Ok(Went { n: all.len() - stayed, left: said, undo: past.add(Past::Kept { files, album: album.into(), lines }) })
}

pub fn delete(d: &Dirs, b: &mut Book, past: &mut Pasts, rels: &[String]) -> R<Went> {
    let all = things(b, rels)?;
    let paths: Vec<PathBuf> = all.iter().flat_map(files).map(|r| d.wait.join(r)).filter(|p| p.is_file()).collect();
    let now = Local::now();
    let (day, time) = (now.format("%Y-%m-%d").to_string(), now.format("%H:%M").to_string());
    let (mut kept, err) = crate::library::trash_many(&d.wait, &d.wait, &paths, &day, &time, "deleted in Life OS Desktop review");
    // A live photo of which one half is held by another program goes nowhere: the other half comes back.
    let went: Vec<&PathBuf> = paths.iter().filter(|p| !p.is_file()).collect();
    if went.len() == kept.len() {
        let half: Vec<String> = all.iter().filter(|t| files(t).any(|r| d.wait.join(r).is_file())).flat_map(files).filter_map(|r| { let p = d.wait.join(r); went.iter().position(|w| **w == p).map(|i| kept[i].clone()) }).collect();
        if !half.is_empty() && crate::recycle::restore_many(&d.wait, &half, &day, &time).is_ok_and(|r| r.iter().all(Option::is_some)) { kept.retain(|k| !half.contains(k)); }
    }
    let mut stayed = 0;
    for t in &all { let mut here = false; for r in files(t) { if d.wait.join(r).is_file() { here = true; } else { b.went(r); } } stayed += usize::from(here); }
    if kept.is_empty() { return Err(if stayed > 0 { left(stayed, all.len(), "Another program has it open") } else { err.unwrap_or_else(|| "They are not here any more".into()) }); }
    Ok(Went { n: all.len() - stayed, left: left(stayed, all.len(), "Another program has it open"), undo: past.add(Past::Binned(kept)) })
}

pub fn hide(d: &Dirs, b: &mut Book, past: &mut Pasts, rels: &[String]) -> R<Went> {
    let _saving = crate::notes::saving();
    let all = things(b, rels)?;
    let (files, stayed, said) = into(d, b, &all, &d.home.private(), None);
    if files.is_empty() { return Err(left(stayed, all.len(), &said)); }
    let gone: Vec<String> = all.iter().filter(|t| b.file(&t.rel).is_none()).map(|t| t.rel.clone()).collect();
    // Its name must not stay in the list of this folder.
    let things = b.forget(&gone).map_err(|e| format!("They are hidden, but their names still stand in the review: {e}"))?;
    Ok(Went { n: all.len() - stayed, left: left(stayed, all.len(), &said), undo: past.add(Past::Hidden { files, things, at: Instant::now() }) })
}

/// Takes one press back. What does not come now, as another program has it open, comes with the next press on Undo.
pub fn undo(d: &Dirs, b: &mut Book, past: &mut Pasts, n: usize) -> R<Undone> {
    let _saving = crate::notes::saving();
    past.tidy();
    let slot = past.all.get_mut(n.wrapping_sub(1)).filter(|p| p.is_some()).ok_or("It is too late to undo that")?;
    let (stayed, gone, mut said) = match slot.as_mut().ok_or("It is too late to undo that")? {
        Past::Kept { files, album, lines } => {
            let all = files.len();
            let stay = back(d, b, files, Some(&d.home.thumbs));
            // The files come first: an album that has another name by now must not hold them.
            let still: Vec<String> = stay.iter().filter_map(|(_, p)| p.strip_prefix(&d.home.photos).ok().map(text)).collect();
            let out: Vec<String> = lines.iter().filter(|l| !still.contains(l)).cloned().collect();
            let there = !out.is_empty() && crate::albums::file(&d.home.albums, album).is_ok_and(|f| f.is_file());
            let said = if there { crate::albums::take_in(&d.home.albums, album, &out).err() } else { None };
            if said.is_none() { *lines = still; }
            *files = stay;
            (files.iter().filter(|f| f.1.is_file()).count(), all, said.map(|e| format!("They are back, but the album {album} still has them: {e}")).unwrap_or_default())
        }
        Past::Binned(kept) => {
            let (now, all) = (Local::now(), kept.len());
            let went = match crate::recycle::restore_many(&d.wait, kept, &now.format("%Y-%m-%d").to_string(), &now.format("%H:%M").to_string()) { Ok(went) => went, Err(left) => return Ok(Undone { left, again: true }) };
            for p in went.iter().flatten() { b.came(&crate::library::rel(&d.wait, p)); }
            let mut at = went.iter();
            kept.retain(|_| at.next().is_some_and(Option::is_none));
            (kept.iter().filter(|k| d.wait.join("_trash").join(k).is_file()).count(), all, String::new())
        }
        Past::Swapped(all) => {
            let n = all.len();
            super::swap::back_all(d, b, all);
            (all.iter().filter(|x| x.can_go()).count(), n, String::new())
        }
        Past::Hidden { files, things, .. } => {
            let all = files.len();
            *files = back(d, b, files, None);
            // Only of what is back: the name of one that is still hidden stands nowhere.
            for t in things.iter().filter(|t| b.file(&t.rel).is_some() && b.get(&t.rel).is_none()).cloned().collect::<Vec<_>>() { if let Err(e) = b.add(Line::Thing(t)) { return Ok(Undone { left: why(&e), again: true }); } }
            (files.iter().filter(|f| f.1.is_file()).count(), all, String::new())
        }
    };
    let lost = match slot { Some(Past::Kept { files, .. } | Past::Hidden { files, .. }) => files.len(), Some(Past::Binned(k)) => k.len(), Some(Past::Swapped(l)) => l.len(), None => 0 } - stayed;
    if stayed > 0 { said = format!("{stayed} of {gone} did not come back. Another program has it open. Press Undo again."); }
    let again = !said.is_empty();
    if !again { *slot = None; }
    if lost > 0 && said.is_empty() { said = format!("{lost} of {gone} did not come back. Someone moved it since."); }
    Ok(Undone { left: said, again })
}

/// Clears small copies that nothing here has any more, after the time that a thing waits in the bin.
pub fn sweep(small: &Path, keys: &std::collections::HashSet<&str>) {
    let old = Duration::from_secs((crate::recycle::KEEP_DAYS as u64 + 1) * 86_400);
    for e in fs::read_dir(small).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if name.get(..16).is_some_and(|k| crate::library::key_ok(k) && !keys.contains(k)) && e.metadata().and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|a| a > old)) { let _ = fs::remove_file(e.path()); }
    }
}
