//! A file of the waiting folder goes into the library, never over another one, and back again. A live photo goes as one thing. It gets the
//! month of its day, with that day as the time of the file, as "Add photos" does. `all.rs` decides what goes, and writes down each move.

use super::book::{bare, Book, Thing};
use super::Dirs;
use crate::library::{move_file, mtime, stem, text, thumb_key};
use crate::photoadd::{date_it, why, Wall};
use chrono::{Local, NaiveDate, NaiveDateTime, TimeZone};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// A file that went: where it waited and where it is.
pub(super) type Went = (String, PathBuf);

fn local(secs: i64) -> NaiveDateTime { Local.timestamp_opt(secs, 0).earliest().map(|t| t.naive_local()).unwrap_or_default() }

/// The month of a thing is the one of the folder it waits in: that was read from the photo as it is written there. `at` is world time, and
/// gives another month when he has travelled to another time zone since. Only what waits without a date has to go by `at`.
fn month(t: &Thing) -> NaiveDateTime {
    let read = || NaiveDate::parse_from_str(&format!("{}-01", t.rel.split('/').nth(1)?), "%Y-%m-%d").ok()?.and_hms_opt(0, 0, 0);
    read().unwrap_or_else(|| local(t.at))
}

pub(super) fn files(t: &Thing) -> impl Iterator<Item = &String> { [&t.rel, &t.film].into_iter().filter(|r| !r.is_empty()) }
pub(super) fn small(dir: &Path, p: &Path) -> Option<PathBuf> { fs::metadata(p).ok().map(|m| dir.join(format!("{}.jpg", thumb_key(&text(p), m.len(), mtime(&m))))) }
/// The large copy beside a small one (`review_small`).
pub(super) fn large(small: &Path) -> PathBuf { small.with_file_name(format!("{}-full.jpg", stem(small))) }
/// Gives a file its day, when it has another one.
pub(super) fn dated(p: &Path, at: i64) -> std::io::Result<()> { if fs::metadata(p).is_ok_and(|m| mtime(&m) / 1000 == at as u64) { return Ok(()); } date_it(&fs::OpenOptions::new().write(true).open(p)?, local(at)) }

/// Gives a file this very moment, in milliseconds.
pub(super) fn dated_ms(p: &Path, at: u64) -> std::io::Result<()> { date_it(&fs::OpenOptions::new().write(true).open(p)?, Local.timestamp_millis_opt(at as i64).earliest().map(|t| t.naive_local()).unwrap_or_default()) }

/// Moves things into the months of the library. `note` hears of each before it goes: when that fails it stays. Gives what went, how many
/// stayed, and why the first one did.
pub(super) fn into(d: &Dirs, b: &mut Book, all: &[Thing], note: &mut dyn FnMut(&[Went]) -> std::io::Result<()>) -> (Vec<Went>, usize, String) {
    let (mut wall, mut went, mut stayed, mut said) = (Wall::bare(d.home.photos.clone()), vec![], 0, String::new());
    for t in all {
        let dir = wall.month(month(t));
        let name = wall.free(&dir, &stem(Path::new(&t.rel)));
        // A film that was taken away by hand is left out.
        let plan: Vec<Went> = files(t).filter(|r| **r == t.rel || d.wait.join(r).is_file()).map(|r| (r.clone(), dir.join(format!("{name}.{}", crate::photoadd::kind(Path::new(r)))))).collect();
        let mut one = vec![];
        let mut run = || -> std::io::Result<()> {
            fs::create_dir_all(&dir)?;
            for (rel, _) in &plan { dated(&d.wait.join(rel), t.at)?; } // before the move: what can go wrong goes wrong while it still lies here
            note(&plan)?;
            for (rel, to) in &plan {
                let from = d.wait.join(rel);
                let old = small(&d.small, &from);
                move_file(&from, to)?;
                one.push((rel.clone(), to.clone()));
                // Its small copy goes along, so the wall has it at once. The large one is not needed there.
                if let Some(old) = old { let _ = fs::remove_file(large(&old)); if let Some(new) = small(&d.home.thumbs, to) { let _ = new.parent().map(fs::create_dir_all); let _ = fs::rename(&old, &new); } }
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

/// Puts files back where they waited. Gives those that stayed. Where a picture stays its film stays too.
pub(super) fn back(d: &Dirs, b: &mut Book, all: &[Went], thumbs: Option<&Path>) -> Vec<Went> {
    let mut stayed: Vec<Went> = vec![];
    let day = all.first().and_then(|(rel, _)| b.get(rel)).map(|t| t.at);
    for (rel, at) in all {
        if stayed.last().is_some_and(|x| bare(&x.0) == bare(rel)) { stayed.push((rel.clone(), at.clone())); continue; }
        let (to, old) = (d.wait.join(rel), thumbs.and_then(|t| small(t, at)));
        let _ = to.parent().map(fs::create_dir_all);
        if move_file(at, &to).is_err() { stayed.push((rel.clone(), at.clone())); continue; }
        if let Some(day) = day { let _ = dated(&to, day); } // in the place of another one it had the time of that one
        if let Some((old, new)) = old.zip(small(&d.small, &to)) { let _ = fs::create_dir_all(&d.small); let _ = fs::rename(old, new); }
        b.came(rel);
    }
    stayed
}

/// Clears small copies that nothing here has any more, after the time that a thing waits in the bin.
pub fn sweep(small: &Path, keys: &std::collections::HashSet<&str>) {
    let old = Duration::from_secs((crate::recycle::KEEP_DAYS as u64 + 1) * 86_400);
    for e in fs::read_dir(small).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if name.get(..16).is_some_and(|k| crate::library::key_ok(k) && !keys.contains(k)) && e.metadata().and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|a| a > old)) { let _ = fs::remove_file(e.path()); }
    }
}
