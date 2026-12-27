//! Finds photos by what is in them: "snow" gives every photo with snow. It all happens on this computer. `models.rs` of the faces gets the
//! model once, `look.rs` turns a picture and a word into 768 numbers each, and the ones that point the same way belong together.
//! `run.rs` looks at the photos in the background, from their small copies, so it opens no large file and downloads nothing.
//!
//! What is known stands in `%LOCALAPPDATA%\LifeOSDesktop\things`, never in OneDrive:
//!   seen.bin   for each photo its key (16 letters) and its numbers, one byte each
//!   often.json how many photos show each word of words.txt, and the best one
//! A photo behind the PIN is never looked at, and hiding one takes it out of both (hide.rs calls `forget`).

mod look;
mod run;

pub use run::start;

use crate::faces::run::{now, on, Now};
use crate::library::thumbs_dir;
use crate::notes::{lock_named, take, write_atomic, Saving};
use look::LEN;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::io::{Seek, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::fs;

type R<T> = Result<T, String>;

const KEY: usize = 16;
/// The bytes of one photo in seen.bin.
const ONE: usize = KEY + LEN;

/// How alike a photo and a word must be: this share of the best ones, and never under the floor. The share is for words the model is
/// less sure of, the floor for things that are in no photo. Measured with 1,200 public photos and 30 words: 8 of 10 it shows are right, and it finds 3 of 4.
const SHARE: f32 = 0.5;
const FLOOR: f32 = 0.04;
/// The words under a photo must be surer: nobody asked for them.
const SURE: (f32, f32) = (0.55, 0.05);

pub(crate) fn dir() -> PathBuf { thumbs_dir().with_file_name("things") }

pub(crate) fn words() -> impl Iterator<Item = &'static str> { include_str!("words.txt").lines().map(str::trim).filter(|w| !w.is_empty()) }

fn lock(dir: &Path) -> R<Saving> {
    take(lock_named(&format!("Local\\LifeOSDesktop-things-{}", dir.to_string_lossy().replace('\\', "/").to_lowercase())), 20_000).ok_or("The photo finder is busy. Try again in a moment.".into())
}

// ---- What was seen ----

/// The whole file, without a last photo that a power cut left half written.
fn seen(dir: &Path) -> Vec<u8> {
    let mut b = fs::read(dir.join("seen.bin")).unwrap_or_default();
    b.truncate(b.len() / ONE * ONE);
    b
}
fn each(seen: &[u8]) -> impl Iterator<Item = (&str, &[u8])> { seen.chunks_exact(ONE).filter_map(|o| Some((std::str::from_utf8(&o[..KEY]).ok()?, &o[KEY..]))) }

/// Adds photos that were looked at. The lock is held.
fn add(dir: &Path, new: &[(String, Vec<i8>)]) -> R<()> {
    let mut b = Vec::with_capacity(new.len() * ONE);
    for (k, v) in new.iter().filter(|(k, v)| k.len() == KEY && v.len() == LEN) { b.extend(k.as_bytes()); b.extend(v.iter().map(|x| *x as u8)); }
    let go = || -> std::io::Result<()> {
        // Not `append`: Windows does not let such a file be made shorter (Wine does).
        let mut f = fs::OpenOptions::new().write(true).create(true).truncate(false).open(dir.join("seen.bin"))?;
        let whole = f.metadata()?.len() / ONE as u64 * ONE as u64;
        f.set_len(whole)?;
        f.seek(std::io::SeekFrom::Start(whole))?;
        f.write_all(&b)
    };
    go().map_err(|e| e.to_string())
}

/// Writes the file anew: `to` gives the key a photo has now, None forgets it. The lock is held.
fn only(dir: &Path, to: &dyn Fn(&str) -> Option<String>) -> R<()> {
    let was = seen(dir);
    let mut b = Vec::with_capacity(was.len());
    for (k, v) in each(&was) { if let Some(k) = to(k).filter(|k| k.len() == KEY) { b.extend(k.as_bytes()); b.extend(v); } }
    if b != was { crate::notes::write_whole(&dir.join("seen.bin"), |f| f.write_all(&b).map_err(|e| e.to_string()))?; }
    let mut o = often(dir);
    let old = o.clone();
    for w in &mut o { if !w.key.is_empty() { w.key = to(&w.key).unwrap_or_default(); } }
    if o != old { save_often(dir, &o)?; }
    Ok(())
}

/// Photos were hidden or went. `thumbs` stands beside the folder of this.
pub(crate) fn forget(thumbs: &Path, keys: &HashSet<&str>) {
    let d = thumbs.with_file_name("things");
    if !d.is_dir() { return; }
    let _one = lock(&d);
    let _ = only(&d, &|k| (!keys.contains(k)).then(|| k.into()));
}

/// A better file took the place of a photo, so it has another key: each pair is the old and the new one. What it shows is the same.
pub(crate) fn rekey(dir: &Path, pairs: &[(String, String)]) {
    if pairs.is_empty() || !dir.is_dir() { return; }
    let to: HashMap<&str, &str> = pairs.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    // One that fails is looked at anew under its new key.
    let _one = lock(dir);
    let _ = only(dir, &|k| Some(to.get(k).copied().unwrap_or(k).into()));
}

// ---- What is in them ----

/// How alike the numbers of a photo and of a word are. Those of the word have the length 1.
fn alike(photo: &[u8], word: &[f32]) -> f32 {
    // Eight sums side by side, so the processor does eight at once.
    let (mut dot, mut len) = ([0f32; 8], [0f32; 8]);
    for (p, w) in photo.chunks_exact(8).zip(word.chunks_exact(8)) {
        for i in 0..8 { let x = f32::from(p[i] as i8); dot[i] += x * w[i]; len[i] += x * x; }
    }
    dot.iter().sum::<f32>() / len.iter().sum::<f32>().sqrt().max(1e-6)
}

/// So alike must a photo be to a word, judged by the best ones. With many photos it asks more of them than one lucky hit.
fn from(all: &[f32], (share, floor): (f32, f32)) -> f32 {
    let n = (all.len() / 1000).max(5).min(all.len());
    if n == 0 { return floor; }
    let mut v = all.to_vec();
    v.select_nth_unstable_by(n - 1, |a, b| b.total_cmp(a));
    (v[..n].iter().sum::<f32>() / n as f32 * share).max(floor)
}

/// The keys of the photos that show it, the surest first.
fn find(seen: &[u8], word: &[f32]) -> Vec<String> {
    let all: Vec<(&str, f32)> = each(seen).map(|(k, v)| (k, alike(v, word))).collect();
    let least = from(&all.iter().map(|x| x.1).collect::<Vec<_>>(), (SHARE, FLOOR));
    let mut hit: Vec<_> = all.into_iter().filter(|x| x.1 >= least).collect();
    hit.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(b.0)));
    hit.into_iter().map(|x| x.0.into()).collect()
}

/// A word of words.txt: in how many photos, from which likeness on, and the photo that shows it best.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
struct Often { name: String, n: usize, from: f32, key: String }

fn often(dir: &Path) -> Vec<Often> { fs::read(dir.join("often.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }
fn save_often(dir: &Path, o: &[Often]) -> R<()> { write_atomic(&dir.join("often.json"), &serde_json::to_string(o).map_err(|e| e.to_string())?) }

/// Counts anew how often each word is seen. `known` are the numbers of the words.
fn count(dir: &Path, known: &[Vec<f32>]) -> R<()> {
    let _one = lock(dir)?;
    let b = seen(dir);
    let all: Vec<Often> = words().zip(known).map(|(name, w)| {
        let s: Vec<(&str, f32)> = each(&b).map(|(k, v)| (k, alike(v, w))).collect();
        let from = from(&s.iter().map(|x| x.1).collect::<Vec<_>>(), SURE);
        let best = s.iter().filter(|x| x.1 >= from).max_by(|a, b| a.1.total_cmp(&b.1));
        Often { name: name.into(), n: s.iter().filter(|x| x.1 >= from).count(), from, key: best.map(|x| x.0.into()).unwrap_or_default() }
    }).collect();
    save_often(dir, &all)
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Top { name: String, key: String, n: usize }

/// The most frequent things, each with another photo.
fn top(dir: &Path) -> Vec<Top> {
    let mut o = often(dir);
    o.retain(|w| w.n > 1 && !w.key.is_empty());
    o.sort_by(|a, b| b.n.cmp(&a.n).then(a.name.cmp(&b.name)));
    let mut had = HashSet::new();
    o.into_iter().filter(|w| had.insert(w.key.clone())).take(8).map(|w| Top { name: w.name, key: w.key, n: w.n }).collect()
}

/// What one photo shows, the surest first.
fn of(dir: &Path, key: &str, known: &[Vec<f32>]) -> Vec<String> {
    let b = seen(dir);
    let Some((_, v)) = each(&b).find(|x| x.0 == key) else { return vec![] };
    let mut all: Vec<(f32, String)> = often(dir).into_iter().zip(known).filter_map(|(w, n)| { let sure = alike(v, n) / w.from; (sure >= 1.0).then_some((sure, w.name)) }).collect();
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    all.into_iter().take(4).map(|x| x.1).collect()
}

#[derive(Serialize)]
pub struct State { on: bool, #[serde(flatten)] now: Now }

#[tauri::command(async)]
pub fn things_state() -> State { let d = dir(); State { on: on(&d), now: now(&d) } }

/// Begins, or goes on. The program in the background sees it within seconds.
#[tauri::command(async)]
pub fn things_start() -> R<()> {
    let d = dir();
    fs::create_dir_all(&d).and_then(|()| fs::write(d.join("on"), "")).map_err(|e| e.to_string())
}

#[tauri::command(async)]
pub fn things_stop() -> R<()> { match fs::remove_file(dir().join("on")) { Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()), _ => Ok(()) } }

/// The words he looked for since the start, so the model is read once for each.
static ASKED: Mutex<Vec<(String, Vec<f32>)>> = Mutex::new(vec![]);

#[tauri::command(async)]
pub fn things_find(words: String) -> R<Vec<String>> {
    let words = look::plain(&words);
    if words.is_empty() { return Ok(vec![]); }
    let b = seen(&dir());
    if b.is_empty() { return Err("Life OS has not looked at your photos yet. Press Find things on the Photos page.".into()); }
    let mut asked = ASKED.lock().unwrap_or_else(|e| e.into_inner());
    let word = match asked.iter().find(|a| a.0 == words) {
        Some(a) => a.1.clone(),
        None => {
            let n = look::Reader::load(&run::models())?.word(&words)?;
            if asked.len() > 200 { asked.remove(0); }
            asked.push((words, n.clone()));
            n
        }
    };
    drop(asked);
    Ok(find(&b, &word))
}

#[tauri::command(async)]
pub fn things_top() -> Vec<Top> { top(&dir()) }

#[tauri::command(async)]
pub fn things_of(key: String) -> Vec<String> { of(&dir(), &key, &run::known(&run::models())) }

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("life-os-things-{name}-{}", std::process::id())).join("things");
        let _ = fs::remove_dir_all(d.parent().unwrap());
        fs::create_dir_all(&d).unwrap();
        d
    }
    pub fn key(n: usize) -> String { format!("{n:016x}") }
    /// A made-up direction for thing `n`.
    pub fn way(n: usize) -> Vec<f32> { (0..LEN).map(|i| if i % 128 == n { 1.0 / 6f32.sqrt() } else { 0.0 }).collect() }
    fn photo(things: &[usize]) -> Vec<i8> { look::small(&things.iter().fold(vec![0.01; LEN], |v, t| v.iter().zip(way(*t)).map(|(a, b)| a + b).collect::<Vec<f32>>())) }

    #[test]
    fn a_word_finds_its_photos_and_a_thing_in_none_finds_nothing() {
        let d = tmp("find");
        add(&d, &[(key(1), photo(&[0])), (key(2), photo(&[1])), (key(3), photo(&[0, 1])), (key(4), photo(&[2]))]).unwrap();
        let b = seen(&d);
        assert_eq!(find(&b, &way(0)), [key(1), key(3)], "the surest first");
        assert!(find(&[], &way(0)).is_empty() && from(&[], (SHARE, FLOOR)) == FLOOR);
        assert!(from(&[0.01; 9], (SHARE, FLOOR)) == FLOOR);
        // The same for the words that are counted.
        let known: Vec<_> = (0..words().count()).map(way).collect();
        count(&d, &known).unwrap();
        let name: Vec<_> = words().take(3).collect();
        assert_eq!(top(&d).iter().map(|t| (t.name.as_str(), t.key.clone(), t.n)).collect::<Vec<_>>(), [(name[1], key(2), 2), (name[0], key(1), 2)].into_iter().collect::<std::collections::BTreeSet<_>>().into_iter().collect::<Vec<_>>());
        let mut both = of(&d, &key(3), &known);
        both.sort();
        let mut want = vec![name[0], name[1]];
        want.sort_unstable();
        assert_eq!(both, want);
        assert!(of(&d, &key(9), &known).is_empty() && of(&d, &key(1), &[]).is_empty());
        fs::remove_dir_all(d.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_hidden_photo_leaves_no_trace_and_a_better_file_keeps_what_was_seen() {
        let d = tmp("trace");
        add(&d, &(1..5).map(|n| (key(n), photo(&[0]))).collect::<Vec<_>>()).unwrap();
        count(&d, &(0..words().count()).map(way).collect::<Vec<_>>()).unwrap();
        let best = top(&d)[0].key.clone();
        forget(&d.with_file_name("thumbs"), &HashSet::from([best.as_str()]));
        for e in fs::read_dir(&d).unwrap().flatten() { assert!(!String::from_utf8_lossy(&fs::read(e.path()).unwrap()).contains(&best)); }
        assert!(top(&d).is_empty() && each(&seen(&d)).count() == 3);
        let old = each(&seen(&d)).next().unwrap().0.to_string();
        rekey(&d, &[(old.clone(), key(77))]);
        let b = seen(&d);
        assert!(each(&b).count() == 3 && each(&b).any(|x| x.0 == key(77)) && !each(&b).any(|x| x.0 == old));
        fs::remove_dir_all(d.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_photo_cut_off_by_a_power_cut_costs_only_itself() {
        let d = tmp("cut");
        add(&d, &[(key(1), photo(&[0])), (key(2), photo(&[0]))]).unwrap();
        let f = d.join("seen.bin");
        let b = fs::read(&f).unwrap();
        fs::write(&f, &b[..b.len() - 20]).unwrap();
        assert_eq!(each(&seen(&d)).count(), 1);
        add(&d, &[(key(3), photo(&[1]))]).unwrap();
        assert_eq!(each(&seen(&d)).map(|x| x.0.to_string()).collect::<Vec<_>>(), [key(1), key(3)]);
        fs::remove_dir_all(d.parent().unwrap()).unwrap();
    }
}
