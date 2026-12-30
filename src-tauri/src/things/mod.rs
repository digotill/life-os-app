//! Finds photos by what is in them: "snow" gives every photo with snow. It all happens on this computer. `models.rs` of the faces gets the
//! model once, `look.rs` turns a picture and a word into 1024 numbers each, and the ones that point the same way belong together.
//! `run.rs` looks at the photos in the background, from their small copies, so it opens no large file and downloads nothing.
//!
//! What is known stands in `%LOCALAPPDATA%\LifeOSDesktop\things`, never in OneDrive:
//!   seen-2.bin  for each photo its key (16 letters) and its numbers, one byte each
//!   often.json how many photos show each word of words.txt, and the best one
//! A photo behind the PIN is never looked at, and hiding one takes it out of both (hide.rs calls `forget`).

mod look;
mod run;

pub(crate) use run::{start, tidy};

use crate::library::thumbs_dir;
use crate::notes::{lock_named, take, write_atomic, Saving};
use look::LEN;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::io::{Seek, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use std::fs;

type R<T> = Result<T, String>;

#[cfg(test)]
pub(crate) use look::ALL as MODELS;

const KEY: usize = 16;
/// The numbers of another model say something else, so each model has its own file.
pub(crate) const SEEN: &str = "seen-2.bin";
/// The bytes of one photo in it.
const ONE: usize = KEY + LEN;

/// How alike a photo must be to a word he types himself: this share of the best ones, and never under the floor. The first pair is for the
/// photos that show it, the second for those that are like it. Measured with 3,000 public photos and 338 words, numbers in the design notes.
const SURE: (f32, f32) = (0.75, 0.12);
const NEAR: (f32, f32) = (0.5, 0.08);
/// What 137 plain words have in common, for this model only, and how much of it is taken out of a word.
const COMMON: &[u8; LEN] = include_bytes!("common.bin");
const OUT: f32 = 0.64;
/// A ready group needs so many photos that surely show it, or one in so many of a large library. Else it is not there: a word that fits
/// nothing always has a few photos that come near it.
const GROUP: (usize, usize) = (3, 5000);

pub(crate) fn dir() -> PathBuf { thumbs_dir().with_file_name("things") }

/// One line of words.txt: `Graduation|graduate in cap and gown+graduation ceremony|0.071|0.093`. The name, what the model is asked (more than
/// one is made into one), from which likeness on a photo belongs to it, and how alike one is that surely does. Both were measured with public
/// photos, the design notes says how. They hold for this model and this wording only.
pub(crate) struct Word { pub name: &'static str, pub ask: &'static str, from: f32, sure: f32 }

const LIST: &str = include_str!("words.txt");

pub(crate) fn words() -> impl Iterator<Item = Word> {
    LIST.lines().filter_map(|l| {
        let mut p = l.trim().split('|');
        Some(Word { name: p.next()?, ask: p.next()?, from: p.next()?.parse().ok()?, sure: p.next()?.parse().ok()? })
    })
}

/// The lock of a folder, opened once: nothing closes it before the program ends.
fn opened(dir: &Path) -> usize {
    static OPEN: std::sync::Mutex<std::collections::BTreeMap<String, usize>> = std::sync::Mutex::new(std::collections::BTreeMap::new());
    let name = format!("Local\\LifeOSDesktop-things-{}", dir.to_string_lossy().replace('\\', "/").to_lowercase());
    *OPEN.lock().unwrap_or_else(|e| e.into_inner()).entry(name).or_insert_with_key(|n| lock_named(n) as usize)
}

fn lock(dir: &Path) -> R<Saving> {
    take(opened(dir) as _, 20_000).ok_or("The photo finder is busy. Try again in a moment.".into())
}

// ---- What was seen ----

/// The whole file, without a last photo that a power cut left half written.
fn seen(dir: &Path) -> Vec<u8> {
    let mut b = fs::read(dir.join(SEEN)).unwrap_or_default();
    b.truncate(b.len() / ONE * ONE);
    b
}
fn each(seen: &[u8]) -> impl Iterator<Item = (&str, &[u8])> { seen.chunks_exact(ONE).filter_map(|o| Some((std::str::from_utf8(&o[..KEY]).ok()?, &o[KEY..]))) }

/// The photos that were looked at.
pub(crate) fn keys(dir: &Path) -> HashSet<String> { each(&seen(dir)).map(|x| x.0.into()).collect() }
/// So many MB of the model are not here yet.
pub(crate) fn size() -> u64 { crate::faces::models::missing(&run::models(), look::ALL) }

/// Adds photos that were looked at. The lock is held.
fn add(dir: &Path, new: &[(String, Vec<i8>)]) -> R<()> {
    let mut b = Vec::with_capacity(new.len() * ONE);
    for (k, v) in new.iter().filter(|(k, v)| k.len() == KEY && v.len() == LEN) { b.extend(k.as_bytes()); b.extend(v.iter().map(|x| *x as u8)); }
    let go = || -> std::io::Result<()> {
        // Not `append`: Windows does not let such a file be made shorter (Wine does).
        let mut f = fs::OpenOptions::new().write(true).create(true).truncate(false).open(dir.join(SEEN))?;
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
    if b != was { crate::notes::write_whole(&dir.join(SEEN), |f| f.write_all(&b).map_err(|e| e.to_string()))?; }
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

/// How alike the best ones are. With many photos it asks more of them than one lucky hit.
fn best(all: &[f32]) -> f32 {
    let n = (all.len() / 1000).max(5).min(all.len());
    if n == 0 { return 0.0; }
    let mut v = all.to_vec();
    v.select_nth_unstable_by(n - 1, |a, b| b.total_cmp(a));
    v[..n].iter().sum::<f32>() / n as f32
}

/// What the search says: the keys of the photos, the best first. The first `sure` ones show it, the others are only like it.
#[derive(Serialize, Debug, PartialEq, Default)]
pub struct Seen { keys: Vec<String>, sure: usize }

/// Finds what was typed. A photo that is a little like every word fits none of them well, so what all words have in common is taken out of the word first.
/// `ready` is for a word of words.txt: its photos are sure, as they were counted.
fn seek(seen: &[u8], word: &[f32], ready: Option<f32>) -> Seen {
    let own = apart(word);
    let all: Vec<(&str, f32)> = each(seen).map(|(k, v)| (k, alike(v, &own))).collect();
    let top = best(&all.iter().map(|x| x.1).collect::<Vec<_>>());
    let (sure, near) = ((top * SURE.0).max(SURE.1), (top * NEAR.0).max(NEAR.1));
    let mut hit: Vec<_> = all.into_iter().filter(|x| x.1 >= near).collect();
    hit.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(b.0)));
    let mut keys: Vec<String> = match ready {
        Some(from) => find(seen, word, from),
        None => hit.iter().take_while(|x| x.1 >= sure).map(|x| x.0.into()).collect(),
    };
    let sure = keys.len();
    let had: HashSet<&str> = keys.iter().map(String::as_str).collect();
    let more: Vec<String> = hit.iter().filter(|x| !had.contains(x.0)).take((sure * 4).max(24)).map(|x| x.0.into()).collect();
    keys.extend(more);
    Seen { keys, sure }
}

/// The word without most of what all words have in common, with the length 1.
fn apart(word: &[f32]) -> Vec<f32> {
    let len = COMMON.iter().map(|x| f32::from(*x as i8).powi(2)).sum::<f32>().sqrt();
    let v: Vec<f32> = word.iter().zip(COMMON).map(|(w, c)| w - OUT * f32::from(*c as i8) / len).collect();
    let len = v.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-6);
    v.iter().map(|x| x / len).collect()
}

/// The keys of the photos that show it, the surest first. `least` is the first number of a word in words.txt.
fn find(seen: &[u8], word: &[f32], least: f32) -> Vec<String> {
    let mut hit: Vec<(&str, f32)> = each(seen).map(|(k, v)| (k, alike(v, word))).filter(|x| x.1 >= least).collect();
    hit.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(b.0)));
    hit.into_iter().map(|x| x.0.into()).collect()
}

/// A word of words.txt: in how many photos, and the one that shows it best. None when it is no group.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
struct Often { name: String, n: usize, key: String }

fn often(dir: &Path) -> Vec<Often> { fs::read(dir.join("often.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }
fn save_often(dir: &Path, o: &[Often]) -> R<()> { write_atomic(&dir.join("often.json"), &serde_json::to_string(o).map_err(|e| e.to_string())?) }

/// Counts anew how often each word is seen. `known` are the numbers of the words. It takes seconds with 50,000 photos, so the lock is only
/// held to save: hiding a photo waits for it. When one was hidden meanwhile, the next count says it.
fn count(dir: &Path, known: &[Vec<f32>]) -> R<()> { count_then(dir, known, || ()) }
fn count_then(dir: &Path, known: &[Vec<f32>], meanwhile: impl FnOnce()) -> R<()> {
    let stands = || fs::metadata(dir.join(SEEN)).and_then(|m| Ok((m.modified()?, m.len()))).ok();
    let was = stands();
    let b = seen(dir);
    let all: Vec<Often> = words().zip(known).map(|(word, w)| {
        let (mut n, mut surely, mut best) = (0, 0, ("", 0f32));
        for (k, v) in each(&b) {
            let s = alike(v, w);
            n += usize::from(s >= word.from);
            surely += usize::from(s >= word.sure);
            if s > best.1 { best = (k, s); }
        }
        let there = surely >= GROUP.0.max(b.len() / ONE / GROUP.1);
        Often { name: word.name.into(), n: if there { n } else { 0 }, key: if there { best.0.into() } else { String::new() } }
    }).collect();
    meanwhile();
    let _one = lock(dir)?;
    if stands() != was { return Ok(()); }
    save_often(dir, &all)
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Top { name: String, key: String, n: usize }

/// The most frequent things, each with another photo.
fn top(dir: &Path) -> Vec<Top> {
    let mut had = HashSet::new();
    groups(dir).into_iter().filter(|w| had.insert(w.key.clone())).take(8).collect()
}

/// Every group with its count, the largest first. `n` is what `things_find` of its name calls sure: both count from the same limit.
fn groups(dir: &Path) -> Vec<Top> {
    let mut o = often(dir);
    o.retain(|w| w.n > 1 && !w.key.is_empty());
    o.sort_by(|a, b| b.n.cmp(&a.n).then(a.name.cmp(&b.name)));
    o.into_iter().map(|w| Top { name: w.name, key: w.key, n: w.n }).collect()
}

/// What one photo shows, the surest first.
fn of(dir: &Path, key: &str, known: &[Vec<f32>]) -> Vec<String> {
    let b = seen(dir);
    let Some((_, v)) = each(&b).find(|x| x.0 == key) else { return vec![] };
    let mut all: Vec<(f32, String)> = often(dir).into_iter().zip(words()).zip(known).filter_map(|((o, w), n)| { let sure = alike(v, n) / w.from; (o.n > 0 && sure >= 1.0).then_some((sure, o.name)) }).collect();
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    all.into_iter().take(4).map(|x| x.1).collect()
}

/// The model that reads words is half a gigabyte and takes a second or two to load. It stays for the next search and leaves memory after two
/// quiet minutes.
static READER: Mutex<Option<(look::Reader, Instant)>> = Mutex::new(None);
const QUIET: Duration = Duration::from_secs(120);

fn read(words: &str) -> R<Vec<f32>> {
    let mut r = READER.lock().unwrap_or_else(|e| e.into_inner());
    if r.is_none() {
        *r = Some((look::Reader::load(&run::models())?, Instant::now()));
        std::thread::spawn(|| loop {
            std::thread::sleep(QUIET / 4);
            let mut r = READER.lock().unwrap_or_else(|e| e.into_inner());
            if r.as_ref().is_none_or(|(_, used)| used.elapsed() > QUIET) { *r = None; return; }
        });
    }
    let Some((reader, used)) = r.as_mut() else { return Err("The photo finder is busy. Try again in a moment.".into()) };
    *used = Instant::now();
    reader.word(words)
}

/// The words he looked for since the start, so each is read once.
static ASKED: Mutex<Vec<(String, Vec<f32>)>> = Mutex::new(vec![]);

#[tauri::command(async)]
pub fn things_find(words: String) -> R<Seen> {
    let words = look::plain(&words);
    if words.is_empty() { return Ok(Seen::default()); }
    let b = seen(&dir());
    if b.is_empty() { return Err("Life OS has not looked at your photos yet. The bell in the top bar starts the scan.".into()); }
    // A ready group, or its name typed: the same photos as were counted.
    if let Some((w, n)) = self::words().zip(run::known(&run::models())).find(|(w, _)| look::plain(w.name) == words) { return Ok(seek(&b, &n, Some(w.from))); }
    let mut asked = ASKED.lock().unwrap_or_else(|e| e.into_inner());
    let word = match asked.iter().find(|a| a.0 == words) {
        Some(a) => a.1.clone(),
        None => {
            let n = read(&words)?;
            if asked.len() > 200 { asked.remove(0); }
            asked.push((words, n.clone()));
            n
        }
    };
    drop(asked);
    Ok(seek(&b, &word, None))
}

#[tauri::command(async)]
pub fn things_top() -> Vec<Top> { top(&dir()) }

#[tauri::command(async)]
pub fn things_groups() -> Vec<Top> { groups(&dir()) }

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
        assert_eq!(find(&b, &way(0), 0.5), [key(1), key(3)], "the surest first");
        assert_eq!(seek(&b, &way(0), None).keys, [key(1), key(3)]);
        assert_eq!(seek(&b, &way(0), Some(0.9)), Seen { keys: vec![key(1), key(3)], sure: 1 }, "a ready group keeps its limit, and what is like it comes after");
        assert!(seek(&b, &way(5), None).keys.is_empty() && seek(&[], &way(0), None) == Seen::default());
        // The same for the words that are counted. Two photos make no group.
        let known: Vec<_> = (0..words().count()).map(way).collect();
        count(&d, &known).unwrap();
        assert!(top(&d).is_empty() && of(&d, &key(1), &known).is_empty());
        add(&d, &[(key(5), photo(&[0])), (key(6), photo(&[1]))]).unwrap();
        count(&d, &known).unwrap();
        let name: Vec<_> = words().take(3).map(|w| w.name).collect();
        assert_eq!(top(&d).iter().map(|t| (t.name.as_str(), t.key.clone(), t.n)).collect::<Vec<_>>(), [(name[1], key(2), 3), (name[0], key(1), 3)].into_iter().collect::<std::collections::BTreeSet<_>>().into_iter().collect::<Vec<_>>());
        for (g, (w, n)) in groups(&d).iter().map(|g| (g, words().zip(&known).find(|x| x.0.name == g.name).unwrap())) { assert_eq!(seek(&seen(&d), n, Some(w.from)).sure, g.n, "the card and the open group say the same"); }
        assert_eq!(groups(&d).len(), 2);
        let mut both = of(&d, &key(3), &known);
        both.sort();
        let mut want = vec![name[0], name[1]];
        want.sort_unstable();
        assert_eq!(both, want);
        assert!(of(&d, &key(9), &known).is_empty() && of(&d, &key(1), &[]).is_empty());
        fs::remove_dir_all(d.parent().unwrap()).unwrap();
    }

    #[test]
    fn each_line_of_the_words_is_whole() {
        let lines = LIST.lines().filter(|l| !l.trim().is_empty()).count();
        assert!(lines > 60 && words().count() == lines, "a line without its two numbers would be left out");
        assert_eq!(words().map(|w| look::plain(w.name)).collect::<HashSet<_>>().len(), lines);
        for w in words() { assert!(w.from >= 0.05 && w.sure >= w.from && w.sure < 0.5 && w.ask.split('+').all(|a| look::plain(a) == a && !a.is_empty()), "{}", w.name); }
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
        // The same while the words are counted, which takes no lock.
        let known: Vec<_> = (0..words().count()).map(way).collect();
        count(&d, &known).unwrap();
        let best = top(&d)[0].key.clone();
        count_then(&d, &known, || forget(&d.with_file_name("thumbs"), &HashSet::from([best.as_str()]))).unwrap();
        assert!(!often(&d).iter().any(|w| w.key == best));
        add(&d, &[(best, photo(&[0]))]).unwrap();
        let old = each(&seen(&d)).next().unwrap().0.to_string();
        rekey(&d, &[(old.clone(), key(77))]);
        let b = seen(&d);
        assert!(each(&b).count() == 3 && each(&b).any(|x| x.0 == key(77)) && !each(&b).any(|x| x.0 == old));
        fs::remove_dir_all(d.parent().unwrap()).unwrap();
    }

    #[test]
    fn the_lock_of_a_folder_is_opened_once() {
        let (a, b) = (tmp("lock-a"), tmp("lock-b"));
        assert_eq!(opened(&a), opened(&a), "it is asked for every few seconds");
        assert_ne!(opened(&a), opened(&b));
    }

    #[test]
    fn a_photo_cut_off_by_a_power_cut_costs_only_itself() {
        let d = tmp("cut");
        add(&d, &[(key(1), photo(&[0])), (key(2), photo(&[0]))]).unwrap();
        let f = d.join(SEEN);
        let b = fs::read(&f).unwrap();
        fs::write(&f, &b[..b.len() - 20]).unwrap();
        assert_eq!(each(&seen(&d)).count(), 1);
        add(&d, &[(key(3), photo(&[1]))]).unwrap();
        assert_eq!(each(&seen(&d)).map(|x| x.0.to_string()).collect::<Vec<_>>(), [key(1), key(3)]);
        fs::remove_dir_all(d.parent().unwrap()).unwrap();
    }
}
