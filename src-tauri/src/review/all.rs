//! All that waits goes into Photos: a few at a time, so the window and other programs get their turn, and it can stop after any of them.
//! `added.jsonl` in the waiting folder has a line for each move, written before the file goes, so all of it can be taken back, also after a
//! restart. Three things can happen to one that waits:
//! - It goes into the month of its day (`moves.rs`), never over another file.
//! - It is the same picture as one in the library and clearly larger: it takes the place of that one (`swap.rs`).
//! - The very same file went a moment ago: it goes to the bin beside the waiting folder.

use super::book::{Book, Thing};
use super::moves::{back, files, into, Went};
use super::read::lock;
use super::swap::{back_all, compare, mend, replace, Done};
use crate::library::move_file;
use super::{Dirs, R};
use crate::photoadd::why;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};

const FILE: &str = "added.jsonl";
/// So many go before the others get their turn.
const AT_ONCE: usize = 25;

/// One line. `run` is the moment that its press began, the same for all of them.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(tag = "is", rename_all = "lowercase")]
enum Line { Into { run: String, files: Vec<Went> }, Swap { run: String, #[serde(flatten)] done: Done }, Twice { run: String, kept: Vec<String> } }
impl Line { fn run(&self) -> &str { match self { Self::Into { run, .. } | Self::Swap { run, .. } | Self::Twice { run, .. } => run } } }

fn write(d: &Dirs, l: &Line) -> std::io::Result<()> {
    fs::create_dir_all(&d.wait)?;
    let mut line = serde_json::to_vec(l)?;
    line.push(b'\n');
    // After a line that the power cut off a new one must not go on in it.
    let mut f = fs::OpenOptions::new().read(true).append(true).create(true).open(d.wait.join(FILE))?;
    if super::book::cut_off(&mut f)? { line.insert(0, b'\n'); }
    f.write_all(&line)?;
    f.sync_data()
}
fn list(d: &Dirs) -> Vec<Line> { fs::read(d.wait.join(FILE)).map(|b| String::from_utf8_lossy(&b).lines().filter_map(|l| serde_json::from_str(l).ok()).collect()).unwrap_or_default() }

/// How long the list is. Another number than before: another program moved something.
pub fn long(d: &Dirs) -> u64 { fs::metadata(d.wait.join(FILE)).map_or(0, |m| m.len()) }

/// How far it is: `done` of `all` things.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Far { pub done: usize, pub all: usize }
/// `n` are in Photos now, `better` of them in the place of a smaller one. `twice` were there a second time. `stayed` could not go, and `why`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Added { pub n: usize, pub better: usize, pub twice: usize, pub stayed: usize, pub bytes: u64, pub why: String }

pub struct Move<'a> { pub d: &'a Dirs, pub book: &'a Mutex<Book>, pub go: &'a dyn Fn() -> bool, pub tell: &'a dyn Fn(Far), pub rest: &'a dyn Fn(Duration) }

impl Move<'_> {
    /// The power went, or the program was ended, between two steps. Each file lies in one place then, but a live photo can be in two halves,
    /// and an old photo in the bin while its better one still waits. Only the last lines can be like that.
    fn mend(&self) {
        let (d, l) = (self.d, list(self.d));
        let mut b = lock(self.book);
        let late = &l[l.len().saturating_sub(AT_ONCE * 3)..];
        for files in late.iter().filter_map(|l| match l { Line::Into { files, .. } => Some(files), _ => None }) {
            let (here, gone): (Vec<&Went>, Vec<&Went>) = files.iter().partition(|f| d.wait.join(&f.0).is_file());
            if here.is_empty() || !gone.iter().any(|f| f.1.is_file()) { continue; }
            for (rel, to) in here { if move_file(&d.wait.join(rel), to).is_ok() { b.went(rel); } }
        }
        fn swaps(l: &[Line]) -> Vec<&Done> { l.iter().filter_map(|l| match l { Line::Swap { done, .. } => Some(done), _ => None }).collect() }
        mend(d, &mut b, &swaps(&l), &swaps(late));
    }

    /// At most `most` things and about `room` bytes, the newest first. With `only` just those.
    pub fn all(&self, run: &str, only: Option<&[String]>, most: usize, room: u64) -> Added {
        self.mend();
        let mut due: Vec<Thing> = lock(self.book).waiting().filter(|t| only.is_none_or(|o| files(t).any(|f| o.contains(f)))).cloned().collect();
        due.sort_by(|a, b| b.dated.cmp(&a.dated).then(b.at.cmp(&a.at)));
        due.truncate(most);
        let (mut sum, mut far, mut seen) = (Added::default(), Far { done: 0, all: due.len() }, HashSet::new());
        (self.tell)(far);
        for some in due.chunks(AT_ONCE) {
            if !(self.go)() || sum.bytes >= room { break; }
            let began = Instant::now();
            // To compare takes its time: nothing waits for the book meanwhile.
            let better = compare(self.d, some);
            let went = self.some(run, some, &better, &mut seen, &mut sum);
            far.done += some.len();
            (self.tell)(far);
            // None of them could go: the disk is full, or the folder is away. The others could not either.
            if !went && !sum.why.is_empty() { break; }
            (self.rest)(began.elapsed());
        }
        sum
    }

    /// False: not one of them went.
    fn some(&self, run: &str, some: &[Thing], better: &[super::swap::Pair], seen: &mut HashSet<String>, sum: &mut Added) -> bool {
        let (d, run) = (self.d, run.to_string());
        let mut b = lock(self.book);
        let was = sum.n + sum.twice;
        // Meanwhile he may have taken one away.
        let some: Vec<&Thing> = some.iter().filter(|t| files(t).any(|f| d.wait.join(f).is_file())).collect();
        let size = |t: &Thing| files(t).filter_map(|f| fs::metadata(d.wait.join(f)).ok()).map(|m| m.len()).sum::<u64>();
        let sizes: Vec<u64> = some.iter().map(|t| size(t)).collect();
        let twice: Vec<String> = some.iter().filter(|t| !t.parts.is_empty() && !t.parts.iter().fold(false, |new, p| seen.insert(p.sum.clone()) || new)).flat_map(|t| files(t)).cloned().collect();
        if !twice.is_empty() {
            let now = chrono::Local::now();
            let paths: Vec<_> = twice.iter().map(|r| d.wait.join(r)).filter(|p| p.is_file()).collect();
            let (kept, _) = crate::library::trash_many(&d.wait, &d.wait, &paths, &now.format("%Y-%m-%d").to_string(), &now.format("%H:%M").to_string(), "the same photo came twice");
            sum.twice += kept.len();
            for r in &twice { if !d.wait.join(r).is_file() { b.went(r); } }
            if !kept.is_empty() && let Err(e) = write(d, &Line::Twice { run: run.clone(), kept }) { sum.why = why(&e); }
        }
        let better = replace(d, &mut b, better, &mut |done| write(d, &Line::Swap { run: run.clone(), done: done.clone() })).len();
        (sum.n, sum.better) = (sum.n + better, sum.better + better);
        let rest: Vec<Thing> = some.iter().filter(|t| !twice.contains(&t.rel) && d.wait.join(&t.rel).is_file()).map(|t| (*t).clone()).collect();
        let (_, stayed, said) = into(d, &mut b, &rest, &mut |plan| write(d, &Line::Into { run: run.clone(), files: plan.to_vec() }));
        sum.n += rest.len() - stayed;
        sum.stayed += stayed;
        if stayed > 0 { sum.why = said; }
        sum.bytes += some.iter().zip(sizes).filter(|(t, _)| !d.wait.join(&t.rel).is_file()).map(|x| x.1).sum::<u64>();
        sum.n + sum.twice > was
    }

    /// Takes a run back, or with "" all of them: the files wait again, and the ones that were replaced come out of the bin. What he moved,
    /// renamed or deleted since stays as it is. Gives how many things came back and how many did not.
    pub fn back(&self, run: &str) -> (usize, usize) {
        self.mend();
        let mut all: Vec<Line> = list(self.d).into_iter().filter(|l| run.is_empty() || l.run() == run).collect();
        all.reverse();
        let (mut far, mut home, mut stayed) = (Far { done: 0, all: all.len() }, 0, 0);
        // Another size than the one that came: he edited it since, or it is another photo with that name.
        let sizes = lock(self.book).sizes();
        let other = |f: &Went| sizes.get(&f.0.to_lowercase()).is_some_and(|s| fs::metadata(&f.1).is_ok_and(|m| m.len() != *s));
        for some in all.chunks(AT_ONCE) {
            if !(self.go)() { break; }
            let began = Instant::now();
            {
                let mut b = lock(self.book);
                for l in some {
                    match l {
                        // One that waits never went, or is back already.
                        Line::Into { files, .. } => {
                            if files.iter().any(|f| self.d.wait.join(&f.0).is_file()) { continue; }
                            let there: Vec<Went> = files.iter().filter(|f| f.1.is_file()).cloned().collect();
                            if there.is_empty() || there.iter().any(other) || !back(self.d, &mut b, &there, Some(&self.d.home.thumbs)).is_empty() { stayed += 1; } else { home += 1; }
                        }
                        Line::Swap { done, .. } => {
                            if done.files.iter().any(|f| self.d.wait.join(&f.0).is_file()) { continue; }
                            if done.files.iter().any(other) { stayed += 1; continue; }
                            match back_all(self.d, &mut b, vec![done.clone()]) { 0 => stayed += 1, n => home += n }
                        }
                        Line::Twice { kept, .. } => {
                            let now = chrono::Local::now();
                            let there: Vec<String> = kept.iter().filter(|k| self.d.wait.join("_trash").join(k).is_file()).cloned().collect();
                            if there.is_empty() { continue; }
                            for p in crate::recycle::restore_many(&self.d.wait, &there, &now.format("%Y-%m-%d").to_string(), &now.format("%H:%M").to_string()).unwrap_or_default().into_iter().flatten() { b.came(&crate::library::rel(&self.d.wait, &p)); home += 1; }
                        }
                    }
                }
            }
            far.done += some.len();
            (self.tell)(far);
            (self.rest)(began.elapsed());
        }
        (home, stayed)
    }
}

/// The run that began last, for those who say "the last one".
pub fn last(d: &Dirs) -> R<String> { list(d).last().map(|l| l.run().to_string()).ok_or("Nothing was added yet".into()) }

/// The pictures and films that came this way, by their path in the library.
pub fn came(d: &Dirs) -> Vec<String> {
    let rel = |p: &Path| crate::library::rel(&d.home.photos, p);
    let mut l: Vec<String> = list(d).iter().filter_map(|l| match l { Line::Into { files, .. } => files.first(), Line::Swap { done, .. } => done.files.first(), Line::Twice { .. } => None }).map(|f| rel(&f.1)).collect();
    l.sort();
    l.dedup();
    l
}
