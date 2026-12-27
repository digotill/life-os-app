//! Puts the faces of one person together. Each group has a middle, the mean of its faces. A face goes to the nearest middle when that is
//! near enough, else it begins a group. Then groups whose middles are near become one. What the user said stands above all of it: a name, "not
//! this person" and "the same person" are never undone by the numbers.

use super::find::LEN;
use std::collections::{HashMap, HashSet};

/// So near must a face be to join a group, 1 is the very same. Two people of one family reach about 0.4.
pub const JOIN: f32 = 0.47;
/// A face seen badly must be nearer than that.
pub const UNCLEAR: f32 = 0.05;
/// So near must the middles of two groups be to become one. Middles are calmer than faces, so it takes more.
pub const MERGE: f32 = 0.60;
/// From here on it is worth a question: "Is this the same person?"
pub const ASK: f32 = 0.42;
/// A face seen less well than this never begins a group.
pub const CLEAR: f32 = 0.16;

/// One face for the grouping: whose it is when that is said already, and the ones it is not.
pub struct One<'a> { pub who: &'a [i8], pub good: f32, pub is: Option<u32>, pub not: &'a [u32] }

#[derive(Clone)]
struct Mid { sum: [f32; LEN], len: f32, n: usize }

impl Mid {
    fn new() -> Self { Self { sum: [0.0; LEN], len: 0.0, n: 0 } }
    fn add(&mut self, who: &[i8], good: f32) {
        let l = length(who);
        for (s, x) in self.sum.iter_mut().zip(who) { *s += f32::from(*x) / l * good; }
        self.n += 1;
        self.len = self.sum.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-6);
    }
    fn near(&self, who: &[f32]) -> f32 { if self.n == 0 { return 0.0; } self.sum.iter().zip(who).map(|(a, b)| a * b).sum::<f32>() / self.len }
    fn like(&self, o: &Mid) -> f32 { if self.n == 0 || o.n == 0 { return 0.0; } self.sum.iter().zip(&o.sum).map(|(a, b)| a * b).sum::<f32>() / self.len / o.len }
    fn take(&mut self, o: &Mid) {
        for (s, x) in self.sum.iter_mut().zip(&o.sum) { *s += x; }
        self.n += o.n;
        self.len = self.sum.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-6);
    }
}

fn length(who: &[i8]) -> f32 { who.iter().map(|x| f32::from(*x).powi(2)).sum::<f32>().sqrt().max(1e-6) }
fn unit(who: &[i8]) -> Vec<f32> { let l = length(who); who.iter().map(|x| f32::from(*x) / l).collect() }

/// What came out: the group of each face, and pairs of groups that may be one person, the likeliest first.
pub struct Groups { pub of: Vec<Option<u32>>, pub ask: Vec<(u32, u32, f32)> }

/// `known`: the groups that the user said something about; they never become one by themselves. `next`: the first free number.
/// `apart`: pairs that he said are two people.
pub fn group(faces: &[One], known: &HashSet<u32>, apart: &HashSet<(u32, u32)>, next: u32) -> Groups {
    let mut of: Vec<Option<u32>> = faces.iter().map(|f| f.is).collect();
    let mut mids: HashMap<u32, Mid> = HashMap::new();
    for (f, g) in faces.iter().zip(&of) { if let Some(g) = g { mids.entry(*g).or_insert_with(Mid::new).add(f.who, f.good.max(0.05)); } }
    let mut free = next;
    // The clearest faces first: they make good middles.
    let mut turn: Vec<usize> = (0..faces.len()).filter(|i| of[*i].is_none()).collect();
    turn.sort_by(|a, b| faces[*b].good.total_cmp(&faces[*a].good).then(a.cmp(b)));
    for &i in &turn {
        let f = &faces[i];
        match nearest(&mids, f) {
            Some((g, near)) if near >= join(f) => { mids.get_mut(&g).unwrap().add(f.who, f.good); of[i] = Some(g); }
            _ if f.good >= CLEAR => { let mut m = Mid::new(); m.add(f.who, f.good); mids.insert(free, m); of[i] = Some(free); free += 1; }
            _ => {}
        }
    }
    let pair = |a: u32, b: u32| (a.min(b), a.max(b));
    let mut to: HashMap<u32, u32> = HashMap::new();
    // One by one, the two nearest first, until none are near enough. Only what changed is measured again.
    let may = |a: u32, b: u32| !(known.contains(&a) && known.contains(&b)) && !apart.contains(&pair(a, b));
    let mut heap: std::collections::BinaryHeap<(u32, u32, u32, usize)> = Default::default(); // nearness as a whole number, the two, how many faces they had
    let key = |x: f32| (x * 1e6) as u32;
    let mut ids: Vec<u32> = mids.keys().copied().collect();
    ids.sort_unstable();
    for (n, a) in ids.iter().enumerate() { for b in &ids[n + 1..] { let l = mids[a].like(&mids[b]); if l >= MERGE && may(*a, *b) { heap.push((key(l), *a, *b, mids[a].n + mids[b].n)); } } }
    while let Some((_, a, b, n)) = heap.pop() {
        if !mids.contains_key(&a) || !mids.contains_key(&b) || mids[&a].n + mids[&b].n != n { continue; } // one of them changed since
        let (stays, goes) = if known.contains(&b) || (!known.contains(&a) && mids[&b].n > mids[&a].n) { (b, a) } else { (a, b) };
        let gone = mids.remove(&goes).unwrap();
        mids.get_mut(&stays).unwrap().take(&gone);
        to.insert(goes, stays);
        for (c, m) in &mids { if *c != stays { let l = mids[&stays].like(m); if l >= MERGE && may(stays, *c) { heap.push((key(l), stays, *c, mids[&stays].n + m.n)); } } }
    }
    // "Not this person" was said of one that came along with its group: it leaves.
    for (g, f) in of.iter_mut().zip(faces) { *g = g.map(|g| home(&to, g)).filter(|g| f.is.is_some() || !f.not.contains(g)); }
    // The middles are good now: each face that nobody spoke about looks once more for its place.
    for &i in &turn { if let Some((g, near)) = nearest(&mids, &faces[i]) { if near >= join(&faces[i]) && of[i].is_none_or(|o| o != g && !known.contains(&o)) { of[i] = Some(g); } } }
    let mut ask = vec![];
    let mut ids: Vec<u32> = mids.keys().copied().collect();
    ids.sort_unstable();
    for (n, a) in ids.iter().enumerate() { for b in &ids[n + 1..] { let l = mids[a].like(&mids[b]); if l >= ASK && !apart.contains(&pair(*a, *b)) { ask.push((*a, *b, l)); } } }
    ask.sort_by(|a, b| b.2.total_cmp(&a.2));
    Groups { of, ask }
}

fn join(f: &One) -> f32 { if f.good < CLEAR { JOIN + UNCLEAR } else { JOIN } }

fn home(to: &HashMap<u32, u32>, mut g: u32) -> u32 { while let Some(n) = to.get(&g) { g = *n; } g }

fn nearest(mids: &HashMap<u32, Mid>, f: &One) -> Option<(u32, f32)> {
    let u = unit(f.who);
    mids.iter().filter(|(g, _)| !f.not.contains(g)).map(|(g, m)| (*g, m.near(&u))).max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A made-up face of person `p`: near to the others of `p`, by `n` a little different.
    fn face(p: u32, n: u32) -> Vec<i8> {
        let rnd = |k: u32| { let x = k.wrapping_mul(0x9E37_79B9) ^ (k >> 7).wrapping_mul(0x85EB_CA6B); (x.wrapping_mul(0xC2B2_AE35) >> 24) as f32 - 127.5 };
        super::super::find::small(&(0..LEN as u32).map(|i| rnd(p * 1000 + i) + 0.7 * rnd(p * 1000 + 77_000 + n * 131 + i)).collect::<Vec<_>>())
    }
    fn one<'a>(who: &'a [i8], is: Option<u32>, not: &'a [u32]) -> One<'a> { One { who, good: 0.8, is, not } }
    fn none() -> HashSet<(u32, u32)> { HashSet::new() }

    #[test]
    fn each_person_is_one_group() {
        let all: Vec<Vec<i8>> = (0..30).map(|i| face(i % 3, i)).collect();
        let g = group(&all.iter().map(|f| one(f, None, &[])).collect::<Vec<_>>(), &HashSet::new(), &none(), 5);
        for i in 0..30 { assert_eq!(g.of[i], g.of[i % 3], "{i}"); assert!(g.of[i].unwrap() >= 5); }
        assert_eq!(g.of[..3].iter().collect::<HashSet<_>>().len(), 3);
    }

    #[test]
    fn what_he_said_stands() {
        let all: Vec<Vec<i8>> = (0..12).map(|i| face(i % 2, i)).collect();
        // The first has the name 1. The third is the same person for the numbers, and he said that it is not.
        let mut of: Vec<One> = all.iter().map(|f| one(f, None, &[])).collect();
        of[0].is = Some(1);
        of[2].not = &[1];
        let g = group(&of, &HashSet::from([1]), &none(), 10);
        assert_eq!((g.of[0], g.of[4], g.of[10]), (Some(1), Some(1), Some(1)), "the others find the name");
        assert_ne!(g.of[2], Some(1));
        // Two names never become one by themselves, and are asked about until he says that they are two people.
        of[2] = one(&all[2], Some(2), &[]);
        let two = |apart: &HashSet<(u32, u32)>| group(&of, &HashSet::from([1, 2]), apart, 10);
        assert_eq!((two(&none()).of[0], two(&none()).of[2]), (Some(1), Some(2)));
        assert!(two(&none()).ask.iter().any(|a| (a.0, a.1) == (1, 2)));
        assert!(two(&HashSet::from([(1, 2)])).ask.is_empty());
    }

    #[test]
    fn a_face_seen_badly_begins_no_group() {
        let (a, b) = (face(1, 1), face(1, 2));
        let bad = |is| One { who: &a, good: 0.05, is, not: &[] };
        assert_eq!(group(&[bad(None)], &HashSet::new(), &none(), 1).of, [None]);
        assert_eq!(group(&[bad(None), one(&b, None, &[])], &HashSet::new(), &none(), 1).of, [Some(1), Some(1)], "but it joins one");
    }
}
