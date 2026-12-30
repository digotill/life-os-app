//! Makes the groups: which photos are the same picture and which is the best of them, which are one
//! shot in other colours, and which are nearly the same.

use super::look::{Is, Seen, ALIKE, FILTER, NEAR};
use super::Pair;
use crate::library::Clip;
use crate::photoadd::film;
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// The best one comes first. `loses` is what only another one has, "" when nothing is lost.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Same { pub keys: Vec<String>, #[serde(default)] pub loses: String }
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Groups { #[serde(default)] pub same: Vec<Same>, #[serde(default)] pub near: Vec<Vec<String>>, #[serde(default)] pub colour: Vec<Vec<String>> }

impl Groups {
    pub fn keys(&self) -> impl Iterator<Item = &str> { self.same.iter().flat_map(|s| &s.keys).chain(self.near.iter().chain(&self.colour).flatten()).map(String::as_str) }
    /// Takes photos out. A group whose best one went is no group any more: the next look makes it again.
    pub fn only(&mut self, there: &dyn Fn(&str) -> bool) -> bool {
        let was = self.clone();
        self.same.retain(|s| s.keys.first().is_some_and(|k| there(k)));
        for l in self.same.iter_mut().map(|s| &mut s.keys).chain(&mut self.near).chain(&mut self.colour) { l.retain(|k| there(k)); }
        self.same.retain(|s| s.keys.len() > 1);
        self.near.retain(|n| n.len() > 1);
        self.colour.retain(|n| n.len() > 1);
        *self != was
    }
}

/// The film of a live photo is a few seconds long. The page has the same rule (joinLive in album-logic.ts).
const LIVE: u64 = 40 << 20;
/// Each photo with the film that belongs to it, and each other film alone.
pub fn things(library: &[Clip]) -> Vec<(&Clip, Option<&Clip>)> {
    let bare = |p: &str| Path::new(p).with_extension("").to_string_lossy().replace('\\', "/").to_lowercase();
    let low = |p: &str| p.replace('\\', "/").to_lowercase();
    let films: HashMap<String, &Clip> = library.iter().filter(|c| c.size <= LIVE && film(Path::new(&c.path))).map(|c| (bare(&c.path), c)).collect();
    let mut had: HashSet<&str> = HashSet::new();
    let mut out: Vec<(&Clip, Option<&Clip>)> = vec![];
    // Of IMG_1.HEIC and IMG_1.JPG the film is that of the HEIC.
    let mut photos: Vec<&Clip> = library.iter().filter(|c| !film(Path::new(&c.path))).collect();
    photos.sort_by_key(|c| !heic(c));
    for c in photos {
        let f = films.get(&low(&c.path)).or_else(|| films.get(&bare(&c.path))).copied().filter(|f| !had.contains(f.key.as_str()));
        if let Some(f) = f { had.insert(&f.key); }
        out.push((c, f));
    }
    out.extend(library.iter().filter(|c| film(Path::new(&c.path)) && !had.contains(c.key.as_str())).map(|c| (c, None)));
    out
}
fn ends(c: &Clip) -> String { Path::new(&c.path).extension().unwrap_or_default().to_string_lossy().to_lowercase() }
fn heic(c: &Clip) -> bool { matches!(ends(c).as_str(), "heic" | "heif") }

/// Their prints are only near enough for the same shot with a strong filter.
pub fn far(a: Option<&Seen>, b: Option<&Seen>) -> bool { a.zip(b).and_then(|(a, b)| a.far(b)).is_some_and(|f| f > NEAR) }

/// The pairs that need a closer look: their prints are near each other, or both files are as long to the byte. A little further apart
/// only when the camera does not say that they are two shots: that leaves out nearly every burst. `go` is asked now and then,
/// false ends it with None.
pub fn maybe(all: &[(&Clip, Option<&Seen>)], go: &dyn Fn() -> bool) -> Option<Vec<(usize, usize)>> {
    let mut out: HashSet<(usize, usize)> = HashSet::new();
    let mut size: HashMap<u64, Vec<usize>> = HashMap::new();
    for (i, (c, _)) in all.iter().enumerate() { if c.size > 0 { size.entry(c.size).or_default().push(i); } }
    for l in size.values().filter(|l| l.len() < 50) { for (n, i) in l.iter().enumerate() { for j in &l[n + 1..] { if film(Path::new(&all[*i].0.path)) == film(Path::new(&all[*j].0.path)) { out.insert((*i, *j)); } } } }
    // In the order of their shape, so each is only held against the ones that could have been the same picture. 50,000 photos: some seconds.
    let mut l: Vec<(f32, u64, u64, usize)> = all.iter().enumerate().filter_map(|(i, (_, s))| s.filter(|s| (s.a | s.b) != 0 && s.r > 0.0).map(|s| (s.r, s.a, s.b, i))).collect();
    l.sort_by(|x, y| x.0.total_cmp(&y.0));
    for (n, x) in l.iter().enumerate() {
        if n % 500 == 0 && !go() { return None; }
        for y in l[n + 1..].iter().take_while(|y| y.0 <= x.0 * 1.04) {
            let n = (x.1 ^ y.1).count_ones() + (x.2 ^ y.2).count_ones();
            if n <= NEAR || n <= FILTER && all[x.3].1.zip(all[y.3].1).is_some_and(|(a, b)| !a.two_shots(b)) { out.insert((x.3.min(y.3), x.3.max(y.3))); }
        }
    }
    let mut out: Vec<_> = out.into_iter().collect();
    out.sort_unstable();
    Some(out)
}

struct Join(Vec<usize>);
impl Join {
    fn new(n: usize) -> Self { Self((0..n).collect()) }
    fn top(&mut self, mut i: usize) -> usize { while self.0[i] != i { self.0[i] = self.0[self.0[i]]; i = self.0[i]; } i }
    fn join(&mut self, a: usize, b: usize) { let (a, b) = (self.top(a), self.top(b)); self.0[a.max(b)] = a.min(b); }
    /// Those with more than one, in the order of their first one.
    fn all(mut self) -> Vec<Vec<usize>> {
        let mut by: Vec<Vec<usize>> = vec![vec![]; self.0.len()];
        for i in 0..self.0.len() { let t = self.top(i); by[t].push(i); }
        by.into_iter().filter(|l| l.len() > 1).collect()
    }
}

/// How near a file is to the camera: the HEIC of a phone, then any other file with the time of the shot, then one that a program saved without it.
fn from_camera(c: &Clip, s: &Seen) -> u8 { if s.at == 0 { 0 } else if heic(c) { 2 } else { 1 } }
fn kind(c: &Clip) -> String { let e = ends(c); match e.as_str() { "jpeg" => "jpg".into(), "heif" => "heic".into(), _ => e } }

/// Which of these shots of one moment stay when he cleans them all: the best one, each that looks like none of those that stay, and each
/// that `own` says: he put it in an album. A row of small steps, from one shot to the next, so never ends in one photo.
pub fn stay(l: &[Shot], own: &dyn Fn(&Clip) -> bool) -> Vec<bool> {
    let mut order = ranked(l);
    order.sort_by_key(|i| !own(l[*i].0)); // and else it stays as it is
    let mut stays = vec![false; l.len()];
    for i in order { stays[i] = own(l[i].0) || !(0..l.len()).any(|k| stays[k] && l[i].2.far(l[k].2).is_some_and(|f| f <= ALIKE)); }
    stays
}

type Shot<'a> = (&'a Clip, Option<&'a Clip>, &'a Seen);

/// The step each one stands on, 0 the highest: the largest one opens a step, and all that are at most `by` times smaller stand on it with it.
/// To ask two at a time whether they are "about the same" is no order (a is like b, b is like c, but a is not like c), and a sort by that
/// stops the whole app.
fn steps(v: &[f64], by: f64) -> Vec<usize> {
    let mut l: Vec<usize> = (0..v.len()).collect();
    l.sort_by(|a, b| v[*b].total_cmp(&v[*a]));
    let (mut out, mut step, mut top) = (vec![0; v.len()], 0, f64::INFINITY);
    for (n, i) in l.into_iter().enumerate() {
        if n == 0 { top = v[i]; } else if top > v[i] * by { step += 1; top = v[i]; }
        out[i] = step;
    }
    out
}

/// The best one first. What makes one better: more pixels, then of two kinds the one of the camera, however large the file is that was made from it, then less thrown away when it was saved, then a day, a place, a film, and a name without "(2)".
fn ranked(l: &[Shot]) -> Vec<usize> {
    // The newer kinds need half the bytes. And a file of the camera itself beats one that a program saved again, if that is not much larger.
    let worth = |x: &Shot| x.0.size as f64 * if ["heic", "heif", "avif", "webp"].contains(&ends(x.0).as_str()) { 2.0 } else { 1.0 } * if x.2.at != 0 { 1.5 } else { 1.0 };
    let copy = |c: &Clip| { let n = c.name.to_lowercase(); n.ends_with(')') || n.contains("copy") || n.contains("edited") };
    // One that lies in the cloud does not say its pixels: it counts as large as the one whose file is most like its own.
    let worth: Vec<f64> = l.iter().map(worth).collect();
    let known: Vec<usize> = (0..l.len()).filter(|i| l[*i].2.w > 0).collect();
    let pixels = |i: usize| if l[i].2.w > 0 { l[i].2.pixels() } else { known.iter().min_by(|a, b| (worth[**a] - worth[i]).abs().total_cmp(&(worth[**b] - worth[i]).abs())).map_or(0, |k| l[*k].2.pixels()) };
    let large = steps(&(0..l.len()).map(|i| pixels(i) as f64).collect::<Vec<_>>(), 1.02);
    let mut on: Vec<Vec<usize>> = vec![vec![]; l.len()];
    for (i, s) in large.iter().enumerate() { on[*s].push(i); }
    let (mut camera, mut fine) = (vec![0; l.len()], vec![0; l.len()]);
    for step in on {
        // Only between two kinds does it matter which one the camera made.
        let kinds: HashSet<String> = step.iter().filter(|i| l[**i].2.w > 0).map(|i| kind(l[*i].0)).collect();
        if kinds.len() > 1 { for i in &step { camera[*i] = from_camera(l[*i].0, l[*i].2); } }
        for (i, f) in step.iter().zip(steps(&step.iter().map(|i| worth[*i]).collect::<Vec<_>>(), 1.03)) { fine[*i] = f; }
    }
    let mut order: Vec<usize> = (0..l.len()).collect();
    order.sort_by_cached_key(|&i| {
        let (c, film, s) = l[i];
        (large[i], Reverse(camera[i]), fine[i], s.at == 0, !s.place, film.is_none(), copy(c), c.path.len(), c.path.clone())
    });
    order
}

/// The name of an edited copy, by this app, Google Photos ("-edited") or an iPhone (IMG_E1234).
fn edited(c: &Clip) -> bool {
    let n = Path::new(&c.path).file_stem().unwrap_or_default().to_string_lossy().to_lowercase();
    n.contains("edited") || n.strip_prefix("img_e").is_some_and(|r| r.starts_with(|c: char| c.is_ascii_digit()))
}

/// `part`: one of them differs in a small part.
fn loses(best: (&Clip, Option<&Clip>, &Seen), others: &[(&Clip, Option<&Clip>, &Seen)], part: bool) -> &'static str {
    let other = |f: &dyn Fn(&(&Clip, Option<&Clip>, &Seen)) -> bool| others.iter().any(f);
    // To the byte the same file: then all is the same but the day of the file.
    let twin = |o: &(&Clip, Option<&Clip>, &Seen)| o.0.size == best.0.size;
    // A film belongs to a photo by its name only, so another film can be about something else.
    if other(&|o| o.1.is_some_and(|f| best.1.is_none_or(|b| b.size != f.size))) { return "film"; }
    if part { return "part"; }
    if other(&|o| !twin(o) && edited(o.0) != edited(best.0)) { return "edit"; }
    // The day of a file is no day of a shot: it changes with a copy.
    if best.2.at == 0 && other(&|o| o.2.at != 0 && !twin(o)) { return "day"; }
    if !best.2.place && !best.2.cloud && other(&|o| o.2.place && !twin(o)) { return "place"; }
    if other(&|o| !twin(o) && (o.2.w == 0 || best.2.w == 0)) { return "size"; }
    // A HEIC is nearly always what the camera wrote, also when the other file has more pixels or its own time can't be read.
    if !heic(best.0) && other(&|o| !twin(o) && heic(o.0)) { return "first"; }
    // It has more pixels, or the time of the shot, but the other file holds more: he looks at both himself.
    if other(&|o| o.0.size as f64 > best.0.size as f64 * 1.03 && (kind(o.0) == kind(best.0) || from_camera(best.0, best.2) <= from_camera(o.0, o.2))) { return "more"; }
    ""
}

/// `library` with the look of each, newest first as the wall. A film has none.
pub fn groups(all: &[(&Clip, Option<&Clip>, Option<&Seen>)], pairs: &[Pair]) -> Groups {
    let none = Seen::default();
    let at: HashMap<&str, usize> = all.iter().enumerate().map(|(i, x)| (x.0.key.as_str(), i)).collect();
    let full = |i: usize| (all[i].0, all[i].1, all[i].2.unwrap_or(&none));
    let best_first = |l: &[usize]| -> Vec<usize> { ranked(&l.iter().map(|i| full(*i)).collect::<Vec<_>>()).into_iter().map(|n| l[n]).collect() };
    let mut is: HashMap<(usize, usize), Is> = HashMap::new();
    for p in pairs { if let (Some(&a), Some(&b)) = (at.get(p.a.as_str()), at.get(p.b.as_str())) { is.insert((a.min(b), a.max(b)), p.is); } }
    let how = |a: usize, b: usize| is.get(&(a.min(b), a.max(b))).copied().unwrap_or(Is::Other);
    let mut j = Join::new(all.len());
    for ((a, b), _) in is.iter().filter(|x| matches!(x.1, Is::Same | Is::Part)) { j.join(*a, *b); }
    let (mut out, mut stands): (Vec<(usize, Same)>, Vec<usize>) = (vec![], (0..all.len()).collect());
    for mut l in j.all() {
        // Only what is the same as the best one itself goes with it: of a long row of small steps the two ends are two pictures.
        while l.len() > 1 {
            l = best_first(&l);
            let best = l[0];
            let (own, rest): (Vec<usize>, Vec<usize>) = l[1..].iter().partition(|i| matches!(how(best, **i), Is::Same | Is::Part));
            if !own.is_empty() {
                for i in &own { stands[*i] = best; }
                let lost = loses(full(best), &own.iter().map(|i| full(*i)).collect::<Vec<_>>(), own.iter().any(|i| how(best, *i) == Is::Part));
                out.push((best, Same { keys: std::iter::once(best).chain(own).map(|i| all[i].0.key.clone()).collect(), loses: lost.into() }));
            }
            l = rest;
        }
    }
    out.sort_by_key(|x| x.0);
    // One shot in other colours: again only what goes with the best one itself, or an edit would tie two shots together.
    let mut j = Join::new(all.len());
    let mut tones: HashSet<(usize, usize)> = HashSet::new();
    for ((a, b), _) in is.iter().filter(|x| *x.1 == Is::Colour) { let (a, b) = (stands[*a], stands[*b]); if a != b { j.join(a, b); tones.insert((a.min(b), a.max(b))); } }
    let mut colour: Vec<Vec<usize>> = vec![];
    for mut l in j.all() {
        while l.len() > 1 {
            l = best_first(&l);
            let best = l[0];
            let (own, rest): (Vec<usize>, Vec<usize>) = l[1..].iter().partition(|i| tones.contains(&(best.min(**i), best.max(**i))));
            if !own.is_empty() { colour.push(std::iter::once(best).chain(own).collect()); }
            l = rest;
        }
    }
    // The first one of them stands for all of them among the shots that are nearly the same.
    let mut first = stands.clone();
    let to: HashMap<usize, usize> = colour.iter().flat_map(|l| l.iter().map(|i| (*i, l[0]))).collect();
    for i in &mut first { if let Some(t) = to.get(i) { *i = *t; } }
    let stands = first;
    let mut j = Join::new(all.len());
    for ((a, b), _) in is.iter().filter(|x| matches!(x.1, Is::Same | Is::Part | Is::Near)) { j.join(stands[*a], stands[*b]); }
    // The shots of one moment: at most 10 seconds after another one, and much alike.
    let mut l: Vec<(i64, usize)> = (0..all.len()).filter(|i| stands[*i] == *i && all[*i].2.is_some() && !film(Path::new(&all[*i].0.path))).map(|i| { let s = full(i); (if s.2.at != 0 { s.2.at } else { s.0.mtime as i64 }, i) }).collect();
    l.sort_unstable();
    for (n, (t, i)) in l.iter().enumerate() {
        for (_, k) in l[..n].iter().rev().take_while(|x| t - x.0 <= 10_000).take(60) { if full(*i).2.far(full(*k).2).is_some_and(|f| f <= ALIKE) { j.join(*i, *k); break; } }
    }
    // Those that stand for a group of doubles are in here alone.
    let mut near: Vec<Vec<usize>> = j.all().into_iter().map(|l| l.into_iter().filter(|i| stands[*i] == *i).collect::<Vec<_>>()).filter(|l| l.len() > 1).collect();
    let when = |i: usize| { let s = full(i); if s.2.at != 0 { s.2.at } else { s.0.mtime as i64 } };
    for l in &mut near { l.sort_by_key(|i| when(*i)); }
    for l in [&mut near, &mut colour] { l.sort_by_key(|l| std::cmp::Reverse(when(l[0]))); }
    let [near, colour] = [near, colour].map(|l| l.into_iter().map(|l| l.into_iter().map(|i| all[i].0.key.clone()).collect()).collect());
    Groups { same: out.into_iter().map(|x| x.1).collect(), near, colour }
}
