//! A better file takes the place of the one in the library: the same picture, only larger. The old one goes to the bin of OneDrive, and the
//! new one gets its name, its folder and its day, so albums, the order of the wall and names of faces stay as they are. First both are
//! looked at once more, closely. What is not surely the same is added beside it. A film never takes the place of a photo, nor the other way
//! round.

use super::book::{Book, Thing};
use super::moves::{back, dated_ms, large, small, Went};
use super::{film, prints, Dirs};
use crate::library::{cloud_only, move_file, mtime, text, thumb_key};
use crate::photoadd::kind;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

type R<T> = Result<T, String>;

/// The new one and the file in the library that it takes the place of, each with the film of a live photo when both have one.
#[derive(Clone)]
pub struct Pair { new: String, film: Option<(String, Option<PathBuf>)>, old: PathBuf }

/// One that was replaced, as it stands in the list of moves. `files`: where the new ones waited and where they are. `kept`: the old ones in the bin.
/// `names` in the albums and `keys` of the faces: before and after.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Done { pub files: Vec<Went>, pub kept: Vec<String>, names: (String, String), keys: (String, String) }
fn od(d: &Dirs) -> &Path { d.trash.parent().unwrap_or(&d.trash) }
fn key(p: &Path) -> Option<String> { fs::metadata(p).ok().map(|m| thumb_key(&text(p), m.len(), mtime(&m))) }
fn now() -> (String, String) { let n = chrono::Local::now(); (n.format("%Y-%m-%d").to_string(), n.format("%H:%M").to_string()) }

/// The film of a live photo in the library: it has the name of its picture.
fn film_of(old: &Path) -> Option<PathBuf> { ["mov", "mp4", "m4v"].iter().map(|e| old.with_extension(e)).find(|p| p.is_file()) }

/// Two films are one when they last as long and begin with the same picture.
fn same_film(d: &Dirs, new: &Path, old: &Path) -> bool {
    let long = |p: &Path| crate::convert::seconds(p).filter(|s| *s > 0.0);
    let one = || Some((long(new)?, long(old)?, crate::previews::of(new, &d.small, true).ok()?, crate::previews::of(old, &d.home.thumbs, true).ok()?));
    one().is_some_and(|(x, y, a, b)| (x - y).abs() < 0.15 && prints::same(&a, &b))
}

/// The pair when the new one is surely the same and better.
fn pair(d: &Dirs, t: &Thing) -> Option<Pair> {
    let twin = t.twin.as_ref().filter(|w| w.larger)?;
    let (new, old) = (d.wait.join(&t.rel), d.home.photos.join(&twin.rel));
    let (n, o) = (fs::metadata(&new).ok()?, fs::metadata(&old).ok().filter(fs::Metadata::is_file)?);
    let (is_film, cloud, gif) = (film(&t.rel), cloud_only(&o), |p: &Path| kind(p) == "gif");
    if is_film != film(&twin.rel) || gif(&new) != gif(&old) { return None; }
    let better = if is_film { !cloud && n.len() > o.len() && same_film(d, &new, &old) } else {
        // What lies only in the cloud is not downloaded. Its small copy says whether it is the same, and its bytes must then say more.
        let pixels = if cloud { None } else { prints::size_of(&old).map(|(w, h)| u64::from(w) * u64::from(h)) };
        let larger = pixels.map_or(kind(&new) == kind(&old) && n.len() * 2 >= o.len() * 3, |p| t.look.pixels() * 2 >= p * 3);
        larger && {
            let (a, b) = (crate::previews::of(&new, &d.small, true), crate::previews::of(&old, &d.home.thumbs, true));
            a.ok().zip(b.ok()).is_some_and(|(a, b)| prints::same(&a, &b))
        }
    };
    if !better { return None; }
    let film = Some(&t.film).filter(|f| !f.is_empty() && d.wait.join(f).is_file()).map(|f| (f.clone(), film_of(&old)));
    // Both have the moving part: the better one stays, and only when it is the same.
    if let Some((f, Some(was))) = &film { let f = d.wait.join(f); if fs::metadata(&f).ok()?.len() < fs::metadata(was).ok()?.len() || !same_film(d, &f, was) { return None; } }
    Some(Pair { new: t.rel.clone(), film, old })
}

/// Looks at each beside the one in the library. Gives those that are better. Of two for one place only the first.
pub fn compare(d: &Dirs, all: &[Thing]) -> Vec<Pair> {
    let _ = fs::create_dir_all(&d.small).and_then(|()| fs::create_dir_all(&d.home.thumbs));
    apart(prints::many(all, |t| pair(d, t)).into_iter().flatten())
}
/// No old file stands in two pairs: a picture as jpg and as heic can share one film, and that goes to the bin only once.
fn apart(all: impl Iterator<Item = Pair>) -> Vec<Pair> {
    let mut taken = std::collections::HashSet::new();
    all.filter(|p| {
        let olds: Vec<PathBuf> = std::iter::once(p.old.clone()).chain(p.film.as_ref().and_then(|f| f.1.clone())).collect();
        let free = !olds.iter().any(|o| taken.contains(o));
        if free { taken.extend(olds); }
        free
    }).collect()
}

/// Stands in the log of the bin beside an old one. `mend` finds by it those that a power cut left there.
const WHY: &str = "a better one took its place in Photos";

/// Puts each in the place of its old one. `note` hears of each while its old one is in the bin and before the new one goes: when that
/// fails the old one comes back. One that could not go still waits.
pub fn replace(d: &Dirs, b: &mut Book, pairs: &[Pair], note: &mut dyn FnMut(&Done) -> std::io::Result<()>) -> Vec<Done> {
    let _saving = crate::notes::saving();
    // All old ones go to the bin in one go: its log is written again each time.
    let olds: Vec<PathBuf> = pairs.iter().flat_map(|p| [Some(p.old.clone()), p.film.as_ref().and_then(|f| f.1.clone())]).flatten().collect();
    let times: Vec<Option<u64>> = pairs.iter().map(|p| fs::metadata(&p.old).ok().map(|m| mtime(&m))).collect();
    let was: Vec<Option<String>> = pairs.iter().map(|p| key(&p.old)).collect();
    let (day, time) = now();
    let (kept, _) = crate::library::trash_each(od(d), &d.home.photos, &olds, &day, &time, WHY);
    let bin = |p: &PathBuf| kept.iter().find(|k| k.0 == *p).map(|k| k.1.clone());
    let mut done = vec![];
    for ((p, at), was) in pairs.iter().zip(times).zip(was) {
        let own: Vec<String> = [bin(&p.old), p.film.as_ref().and_then(|f| f.1.as_ref()).and_then(&bin)].into_iter().flatten().collect();
        let whole = own.len() == 1 + usize::from(p.film.as_ref().is_some_and(|f| f.1.is_some()));
        let name = |f: &Path| text(f.strip_prefix(&d.home.photos).unwrap_or(f));
        let mut went: Vec<Went> = vec![];
        let run = || -> std::io::Result<Done> {
            if !whole { return Err(std::io::Error::from_raw_os_error(32)); }
            let files: Vec<Went> = [(&p.new, &p.old)].into_iter().chain(p.film.iter().map(|(f, was)| (f, was.as_ref().unwrap_or(&p.old))))
                .map(|(rel, old)| { let k = kind(Path::new(rel)); (rel.clone(), if k == kind(old) { old.clone() } else { old.with_extension(k) }) }).collect();
            if let Some(at) = at { for (rel, _) in &files { dated_ms(&d.wait.join(rel), at)?; } }
            let (to, m) = (&files[0].1, fs::metadata(d.wait.join(&p.new))?);
            let one = Done { names: (name(&p.old), name(to)), keys: (was.unwrap_or_default(), thumb_key(&text(to), m.len(), mtime(&m))), kept: own.clone(), files };
            note(&one)?;
            for (rel, to) in &one.files {
                let from = d.wait.join(rel);
                let copy = small(&d.small, &from);
                move_file(&from, to)?;
                went.push((rel.clone(), to.clone()));
                if let Some(c) = copy { let _ = fs::remove_file(large(&c)); if let Some(n) = small(&d.home.thumbs, to) { let _ = fs::rename(&c, n); } }
            }
            Ok(one)
        };
        let Ok(one) = run() else {
            for (rel, to) in went { let _ = move_file(&to, &d.wait.join(&rel)); }
            let own_day = b.get(&p.new).map(|t| t.at);
            for rel in std::iter::once(&p.new).chain(p.film.iter().map(|f| &f.0)) { if let Some(at) = own_day { let _ = super::moves::dated(&d.wait.join(rel), at); } b.came(rel); }
            if !own.is_empty() { let _ = crate::recycle::restore_many(od(d), &own, &day, &time); }
            continue;
        };
        for (rel, _) in &one.files { b.went(rel); }
        done.push(one);
    }
    let _ = follow(d, &done, false);
    done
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

/// What a power cut left between two steps: an old one in the bin whose new one did not come. The old one goes back to its place, so nothing
/// happened, and the new one waits. `noted` are all in the list of moves, `late` the last ones of them.
pub fn mend(d: &Dirs, b: &mut Book, noted: &[&Done], late: &[&Done]) {
    let (day, time) = now();
    let lies = |k: &String| d.trash.join(k).is_file();
    let mut home: Vec<String> = vec![];
    for x in late.iter().filter(|x| x.kept.iter().any(lies)) {
        if x.files.iter().all(|f| f.1.is_file() && !d.wait.join(&f.0).is_file()) { let _ = follow(d, &[(*x).clone()], false); continue; }
        if !x.files.iter().any(|f| d.wait.join(&f.0).is_file()) { continue; } // he took it away since
        let there: Vec<Went> = x.files.iter().filter(|f| f.1.is_file() && !d.wait.join(&f.0).is_file()).cloned().collect();
        if back(d, b, &there, Some(&d.home.thumbs)).is_empty() { home.extend(x.kept.iter().cloned()); }
    }
    // The cut came before the line: only the log of the bin knows.
    let known: std::collections::HashSet<&String> = noted.iter().flat_map(|x| &x.kept).collect();
    let log = crate::library::read_manifest(&d.trash.join("manifest.md")).unwrap_or_default();
    home.extend(crate::recycle::moves(&log).into_iter().filter(|m| m.3 == WHY && !known.contains(&m.2) && !Path::new(&m.1).exists() && lies(&m.2)).map(|m| m.2));
    if !home.is_empty() { let _ = crate::recycle::restore_many(od(d), &home, &day, &time); }
}

/// The new ones wait again, and the old ones come out of the bin. One whose old file is not in the bin any more stays: else he had none.
/// Gives how many came back.
pub fn back_all(d: &Dirs, b: &mut Book, all: Vec<Done>) -> usize {
    let (day, time) = now();
    let bin = d.trash.clone();
    let mut home: Vec<Done> = vec![];
    for x in all {
        if x.kept.iter().any(|k| !bin.join(k).is_file()) || x.files.iter().any(|f| !f.1.is_file()) { continue; }
        if back(d, b, &x.files, Some(&d.home.thumbs)).is_empty() { home.push(x); }
    }
    let keys: Vec<String> = home.iter().flat_map(|x| x.kept.clone()).collect();
    let _ = crate::recycle::restore_many(od(d), &keys, &day, &time);
    let _ = follow(d, &home, true);
    home.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_pictures_never_take_one_film() {
        let of = |new: &str, old: &str, film: Option<&str>| Pair { new: new.into(), film: film.map(|f| (format!("{new}.mov"), Some(f.into()))), old: old.into() };
        let left = apart([of("a", "1.jpg", Some("1.mov")), of("b", "1.heic", Some("1.mov")), of("c", "1.mov", None), of("d", "1.jpg", None), of("e", "2.jpg", None)].into_iter());
        assert_eq!(left.iter().map(|p| p.new.as_str()).collect::<Vec<_>>(), ["a", "e"]);
    }
}
