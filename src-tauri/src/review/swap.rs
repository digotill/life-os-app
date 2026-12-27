//! A better file takes the place of the one in the library: the same picture, only larger. The old one goes to the bin of OneDrive, and the
//! new one gets its name, its folder and its day, so albums, the order of the wall and names of faces stay as they are. First both are
//! looked at once more, closely. What is not surely the same stays in the review and is shown as "You may have this". A film never takes
//! the place of a photo, nor the other way round.

use super::book::{Book, Line, Thing};
use super::moves::{back, dated_ms, files, large, left, small, Past, Pasts, Went};
use super::{film, prints, Dirs};
use crate::library::{cloud_only, move_file, mtime, text, thumb_key};
use crate::photoadd::{kind, why};
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

type R<T> = Result<T, String>;

/// `doubt` are not surely the same: they wait on the wall now.
#[derive(Serialize, Debug, Default)]
pub struct Swapped { #[serde(flatten)] pub went: Went, pub doubt: usize }

/// The new one and the file in the library that it takes the place of, each with the film of a live photo when both have one.
#[derive(Clone)]
pub struct Pair { new: String, film: Option<(String, Option<PathBuf>)>, old: PathBuf }

/// One that was replaced, for Undo. `files`: where the new ones waited and where they are. `kept`: the old ones in the bin.
/// `names` in the albums and `keys` of the faces: before and after.
pub struct Done { files: Vec<(String, PathBuf)>, kept: Vec<String>, names: (String, String), keys: (String, String) }
impl Done {
    /// There is something left that another press on Undo can bring back.
    pub fn can_go(&self) -> bool { self.files.iter().any(|f| f.1.is_file()) || !self.kept.is_empty() }
}

fn od(d: &Dirs) -> &Path { d.trash.parent().unwrap_or(&d.trash) }
fn key(p: &Path) -> Option<String> { fs::metadata(p).ok().map(|m| thumb_key(&text(p), m.len(), mtime(&m))) }
fn now() -> (String, String) { let n = chrono::Local::now(); (n.format("%Y-%m-%d").to_string(), n.format("%H:%M").to_string()) }

/// Of those that are clearly larger than the one in the library: how many, and the bytes of the old ones and of the new ones.
pub fn sizes(d: &Dirs, b: &Book) -> (usize, u64, u64) {
    b.waiting().filter_map(|t| {
        let old = fs::metadata(d.home.photos.join(&t.twin.as_ref().filter(|w| w.sure && w.larger)?.rel)).ok()?;
        Some((old.len(), files(t).filter_map(|f| b.file(f)).map(|f| f.0).sum::<u64>()))
    }).fold((0, 0, 0), |a, x| (a.0 + 1, a.1 + x.0, a.2 + x.1))
}

/// The film of a live photo in the library: it has the name of its picture.
fn film_of(old: &Path) -> Option<PathBuf> { ["mov", "mp4", "m4v"].iter().map(|e| old.with_extension(e)).find(|p| p.is_file()) }

/// Two films are one when they last as long and begin with the same picture.
fn same_film(d: &Dirs, new: &Path, old: &Path) -> bool {
    let long = |p: &Path| crate::convert::seconds(p).filter(|s| *s > 0.0);
    let one = || Some((long(new)?, long(old)?, crate::previews::of(new, &d.small, true).ok()?, crate::previews::of(old, &d.home.thumbs, true).ok()?));
    one().is_some_and(|(x, y, a, b)| (x - y).abs() < 0.15 && prints::same(&a, &b))
}

/// The pair when the new one is surely the same and better. `seen`: that it is the same he saw himself.
fn pair(d: &Dirs, t: &Thing, seen: bool) -> Option<Pair> {
    let twin = t.twin.as_ref().filter(|w| w.larger && (w.sure || seen))?;
    let (new, old) = (d.wait.join(&t.rel), d.home.photos.join(&twin.rel));
    let (n, o) = (fs::metadata(&new).ok()?, fs::metadata(&old).ok().filter(fs::Metadata::is_file)?);
    let (is_film, cloud, gif) = (film(&t.rel), cloud_only(&o), |p: &Path| kind(p) == "gif");
    if is_film != film(&twin.rel) || gif(&new) != gif(&old) { return None; }
    let better = if is_film { !cloud && n.len() > o.len() && (seen || same_film(d, &new, &old)) } else {
        // What lies only in the cloud is not downloaded. Its small copy says whether it is the same, and its bytes must then say more.
        let pixels = if cloud { None } else { prints::size_of(&old).map(|(w, h)| u64::from(w) * u64::from(h)) };
        let larger = pixels.map_or(kind(&new) == kind(&old) && n.len() * 2 >= o.len() * 3, |p| t.look.pixels() * 2 >= p * 3);
        larger && (seen || {
            let (a, b) = (crate::previews::of(&new, &d.small, true), crate::previews::of(&old, &d.home.thumbs, true));
            a.ok().zip(b.ok()).is_some_and(|(a, b)| prints::same(&a, &b))
        })
    };
    if !better { return None; }
    let film = Some(&t.film).filter(|f| !f.is_empty() && d.wait.join(f).is_file()).map(|f| (f.clone(), film_of(&old)));
    // Both have the moving part: the better one stays, and only when it is the same.
    if let Some((f, Some(was))) = &film { let f = d.wait.join(f); if fs::metadata(&f).ok()?.len() < fs::metadata(was).ok()?.len() || !same_film(d, &f, was) { return None; } }
    Some(Pair { new: t.rel.clone(), film, old })
}

/// Looks at each beside the one in the library. None: not surely the same, or not better.
pub fn compare(d: &Dirs, all: &[Thing], seen: bool) -> Vec<(String, Option<Pair>)> {
    let _ = fs::create_dir_all(&d.small).and_then(|()| fs::create_dir_all(&d.home.thumbs));
    let pairs = prints::many(all, |t| pair(d, t, seen));
    all.iter().map(|t| t.rel.clone()).zip(pairs).collect()
}

pub fn replace(d: &Dirs, b: &mut Book, past: &mut Pasts, looked: Vec<(String, Option<Pair>)>) -> R<Swapped> {
    let _saving = crate::notes::saving();
    let (all, mut doubt, mut pairs) = (looked.len(), 0, Vec::<Pair>::new());
    for (rel, pair) in looked {
        match pair {
            // Two that wait can be the same one: the second is no better than the first.
            Some(p) if !pairs.iter().any(|x| x.old == p.old) => pairs.push(p),
            _ => { b.add(Line::Doubt { rel }).map_err(|e| why(&e))?; doubt += 1; }
        }
    }
    // All old ones go to the bin in one go: its log is written again each time.
    let olds: Vec<PathBuf> = pairs.iter().flat_map(|p| [Some(p.old.clone()), p.film.as_ref().and_then(|f| f.1.clone())]).flatten().collect();
    let times: Vec<Option<u64>> = pairs.iter().map(|p| fs::metadata(&p.old).ok().map(|m| mtime(&m))).collect();
    let was: Vec<Option<String>> = pairs.iter().map(|p| key(&p.old)).collect();
    let (day, time) = now();
    let (kept, _) = crate::library::trash_many(od(d), &d.home.photos, &olds, &day, &time, "a better one took its place in Life OS photos");
    let gone: Vec<&PathBuf> = olds.iter().filter(|p| !p.is_file()).collect();
    let bin = |p: &PathBuf| gone.iter().position(|g| *g == p).and_then(|i| kept.get(i)).cloned();
    let (mut done, mut stayed, mut said) = (vec![], 0, String::new());
    for ((p, at), was) in pairs.iter().zip(times).zip(was) {
        let own: Vec<String> = [bin(&p.old), p.film.as_ref().and_then(|f| f.1.as_ref()).and_then(&bin)].into_iter().flatten().collect();
        let whole = own.len() == 1 + usize::from(p.film.as_ref().is_some_and(|f| f.1.is_some()));
        let mut went: Vec<(String, PathBuf)> = vec![];
        let mut run = || -> std::io::Result<()> {
            if !whole { return Err(std::io::Error::from_raw_os_error(32)); }
            for (rel, old) in [(&p.new, &p.old)].into_iter().chain(p.film.iter().map(|(f, was)| (f, was.as_ref().unwrap_or(&p.old)))) {
                let from = d.wait.join(rel);
                let to = if kind(&from) == kind(old) { old.clone() } else { old.with_extension(kind(&from)) };
                let copy = small(&d.small, &from);
                if let Some(at) = at { dated_ms(&from, at)?; }
                move_file(&from, &to)?;
                went.push((rel.clone(), to.clone()));
                if let Some(c) = copy { let _ = fs::remove_file(large(&c)); if let Some(n) = small(&d.home.thumbs, &to) { let _ = fs::rename(&c, n); } }
            }
            Ok(())
        };
        if let Err(e) = run() {
            stayed += 1;
            if said.is_empty() { said = why(&e); }
            for (rel, to) in went { let _ = move_file(&to, &d.wait.join(&rel)); }
            for rel in std::iter::once(&p.new).chain(p.film.iter().map(|f| &f.0)) { b.came(rel); } // its time may be another one now
            if !own.is_empty() { let _ = crate::recycle::restore_many(od(d), &own, &day, &time); }
            continue;
        }
        for (rel, _) in &went { b.went(rel); }
        let name = |f: &Path| text(f.strip_prefix(&d.home.photos).unwrap_or(f));
        let to = went[0].1.clone();
        done.push(Done { names: (name(&p.old), name(&to)), keys: (was.unwrap_or_default(), key(&to).unwrap_or_default()), files: went, kept: own });
    }
    let mut left = left(stayed, all, &said);
    if let Err(e) = follow(d, &done, false) { left = format!("{left} An album or a face still has the old name: {e}").trim().into(); }
    let n = done.len();
    Ok(Swapped { went: Went { n, left, undo: if n > 0 { past.add(Past::Swapped(done)) } else { 0 } }, doubt })
}

/// What names a photo by its file goes along: albums and what stands beside it when it has another ending now, and its faces.
fn follow(d: &Dirs, done: &[Done], undo: bool) -> R<()> {
    let turn = |p: &(String, String)| if undo { (p.1.clone(), p.0.clone()) } else { p.clone() };
    let names: std::collections::HashMap<String, String> = done.iter().map(|x| turn(&x.names)).filter(|(a, b)| a != b).collect();
    let mut all = Ok(());
    if !names.is_empty() { all = crate::albums::each_in(&d.home.albums, &|r| Some(names.get(r).map_or(r, String::as_str).to_string())); }
    for (a, b) in &names {
        for x in ["json", "xmp", "supplemental-metadata.json"] { let side = |r: &str| d.home.photos.join(format!("{r}.{x}")); if side(a).is_file() { let _ = move_file(&side(a), &side(b)); } }
    }
    let keys: Vec<(String, String)> = done.iter().map(|x| turn(&x.keys)).filter(|(a, b)| !a.is_empty() && !b.is_empty() && a != b).collect();
    crate::things::rekey(&d.prints.with_file_name("things"), &keys);
    all.and(crate::faces::rekey(&d.prints.with_file_name("faces"), &keys))
}

/// Undo: the new ones wait again, and the old ones come out of the bin. What does not come now stays in the list.
pub fn back_all(d: &Dirs, b: &mut Book, all: &mut Vec<Done>) {
    let (day, time) = now();
    for x in all.iter_mut() { let stay = back(d, b, &x.files, Some(&d.home.thumbs)); x.files = stay; }
    let (mut home, held): (Vec<Done>, Vec<Done>) = std::mem::take(all).into_iter().partition(|x| x.files.is_empty());
    let keys: Vec<String> = home.iter().flat_map(|x| x.kept.clone()).collect();
    let came = crate::recycle::restore_many(od(d), &keys, &day, &time).unwrap_or_else(|_| vec![None; keys.len()]);
    let mut at = came.iter();
    for x in &mut home { x.kept.retain(|_| at.next().is_none_or(Option::is_none)); }
    let _ = follow(d, &home, true);
    *all = held.into_iter().chain(home.into_iter().filter(|x| !x.kept.is_empty())).collect();
}
