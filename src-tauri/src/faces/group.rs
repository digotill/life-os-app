//! Puts the faces of one person together. Each group has a middle, the mean of its faces. A face goes to the nearest middle when that is
//! near enough, else it begins a group. Then groups whose middles are near become one, and at last those that were near each other within a
//! few years: a child and the same person grown up look less alike than the years between them. Two groups that are often in one photo
//! are two people, however alike they look: twins, brothers, a father and his son. What the user said stands above all of it: a name, "not
//! this person" and "the same person" are never undone by the numbers.

use super::find::LEN;
use std::collections::{BTreeMap, HashMap, HashSet};

/// So near must a face be to join a group, 1 is the very same. Two people of one family reach about 0.4.
pub const JOIN: f32 = 0.47;
/// A face seen badly must be nearer than that.
pub const UNCLEAR: f32 = 0.05;
/// So near must the middles of two groups be to become one. Middles are calmer than faces, so it takes more.
pub const MERGE: f32 = 0.60;
/// So near must two groups be within a few years. It joins the child, the teenager and the grown-up, each to the next.
pub const LINK: f32 = 0.56;
/// From here on it is worth a question.
const NEARLY: f32 = 0.46;
/// The faces of a group are taken together for this many months, and held against those of at most `FAR` such steps away.
const STEP: u32 = 24;
const FAR: u32 = 4;
/// In so many photos together, two groups are two people. One or two may be a mirror, or a picture on the wall.
const TOGETHER: usize = 3;
/// From here on it is worth a question: "Is this the same person?"
pub const ASK: f32 = 0.42;
/// A face seen less well than this never begins a group.
pub const CLEAR: f32 = 0.16;

/// One face for the grouping: whose it is when that is said already, and the ones it is not.
pub struct One<'a> { pub who: &'a [i8], pub good: f32, pub is: Option<u32>, pub not: &'a [u32], /** faces of one photo have the same number */ pub photo: u32, /** the month it was taken, counted from year 0. 0: not known */ pub month: u32 }

/// The middles of all groups, side by side in memory: with 50,000 photos there are thousands, and each face is held against every one.
/// `unit` has the length 1, so the sum of the products says how near a face is. One that became a part of another is all zeros.
#[derive(Default)]
struct Mids { id: Vec<u32>, n: Vec<usize>, sum: Vec<[f32; LEN]>, unit: Vec<[f32; LEN]>, photos: Vec<HashSet<u32>>, at: HashMap<u32, usize> }

impl Mids {
    fn slot(&mut self, id: u32) -> usize {
        if let Some(i) = self.at.get(&id) { return *i; }
        self.at.insert(id, self.id.len());
        self.id.push(id); self.n.push(0); self.sum.push([0.0; LEN]); self.unit.push([0.0; LEN]); self.photos.push(HashSet::new());
        self.id.len() - 1
    }
    fn add(&mut self, i: usize, who: &[f32; LEN], f: &One) {
        let good = f.good.max(0.05);
        self.photos[i].insert(f.photo);
        for (s, x) in self.sum[i].iter_mut().zip(who) { *s += x * good; }
        self.n[i] += 1;
        self.unit[i] = whole(&self.sum[i]);
    }
    fn take(&mut self, to: usize, from: usize) {
        let gone = std::mem::replace(&mut self.sum[from], [0.0; LEN]);
        for (s, x) in self.sum[to].iter_mut().zip(&gone) { *s += x; }
        self.n[to] += std::mem::take(&mut self.n[from]);
        self.unit[from] = [0.0; LEN];
        let gone = std::mem::take(&mut self.photos[from]);
        self.photos[to].extend(gone);
        self.unit[to] = whole(&self.sum[to]);
        self.at.remove(&self.id[from]);
    }
    /// In how many photos both are.
    fn both(&self, a: usize, b: usize) -> usize { let (a, b) = (&self.photos[a], &self.photos[b]); let (a, b) = if a.len() < b.len() { (a, b) } else { (b, a) }; a.iter().filter(|p| b.contains(p)).count() }
    /// The nearest group that he did not rule out, and that has no other face of the same photo. `own`: the one it is in now.
    fn nearest(&self, who: &[f32; LEN], f: &One, own: Option<u32>) -> Option<(usize, f32)> {
        let mut best: Option<(usize, f32)> = None;
        scan(&self.unit, who, best_of(&mut best, |i| self.n[i] > 0 && !f.not.contains(&self.id[i]) && (own == Some(self.id[i]) || !self.photos[i].contains(&f.photo))));
        best
    }
    /// Every two that are at least so near, each pair once.
    fn pairs(&self, least: f32) -> Vec<(usize, usize, f32)> {
        let mut out = vec![];
        for a in 0..self.id.len() {
            if self.n[a] == 0 { continue; }
            scan(&self.unit[a + 1..], &self.unit[a], |b, l| if l >= least { out.push((a, a + 1 + b, l)); });
        }
        out
    }
}

fn best_of(best: &mut Option<(usize, f32)>, may: impl Fn(usize) -> bool) -> impl FnMut(usize, f32) { move |i, l| if best.is_none_or(|b| l > b.1) && may(i) { *best = Some((i, l)); } }

fn whole(v: &[f32; LEN]) -> [f32; LEN] { let l = v.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-6); v.map(|x| x / l) }
fn unit(who: &[i8]) -> [f32; LEN] { whole(&std::array::from_fn(|i| f32::from(who.get(i).copied().unwrap_or(0)))) }


/// How near `who` is to each of them. Eight numbers at a time where the processor can: this is nearly all of the work.
fn scan(all: &[[f32; LEN]], who: &[f32; LEN], f: impl FnMut(usize, f32)) {
    #[cfg(target_arch = "x86_64")]
    {
        #[target_feature(enable = "avx2,fma")]
        fn wide(all: &[[f32; LEN]], who: &[f32; LEN], f: impl FnMut(usize, f32)) { each::<true>(all, who, f) }
        // SAFETY: only where the processor has both.
        if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") { return unsafe { wide(all, who, f) }; }
    }
    each::<false>(all, who, f)
}
#[inline(always)]
fn each<const FUSE: bool>(all: &[[f32; LEN]], who: &[f32; LEN], mut f: impl FnMut(usize, f32)) {
    for (n, m) in all.iter().enumerate() {
        let mut s = [0f32; 32];
        for (m, w) in m.chunks_exact(32).zip(who.chunks_exact(32)) { for i in 0..32 { s[i] = if FUSE { m[i].mul_add(w[i], s[i]) } else { s[i] + m[i] * w[i] }; } }
        f(n, s.iter().sum());
    }
}

/// What came out: the group of each face, and pairs of groups that may be one person, the likeliest first.
pub struct Groups { pub of: Vec<Option<u32>>, pub ask: Vec<(u32, u32, f32)> }

/// `known`: the groups that the user said something about; they never become one by themselves. `next`: the first free number.
/// `apart`: pairs that he said are two people.
pub fn group(faces: &[One], known: &HashSet<u32>, apart: &HashSet<(u32, u32)>, next: u32) -> Groups {
    let mut of: Vec<Option<u32>> = faces.iter().map(|f| f.is).collect();
    let who: Vec<[f32; LEN]> = faces.iter().map(|f| unit(f.who)).collect();
    let mut mids = Mids::default();
    for ((f, w), g) in faces.iter().zip(&who).zip(&of) { if let Some(g) = g { let i = mids.slot(*g); mids.add(i, w, f); } }
    let mut free = next;
    // The clearest faces first: they make good middles.
    let mut turn: Vec<usize> = (0..faces.len()).filter(|i| of[*i].is_none()).collect();
    turn.sort_by(|a, b| faces[*b].good.total_cmp(&faces[*a].good).then(a.cmp(b)));
    for &i in &turn {
        let f = &faces[i];
        let to = match mids.nearest(&who[i], f, None) {
            Some((g, near)) if near >= join(f) => g,
            _ if f.good >= CLEAR => { free += 1; mids.slot(free - 1) }
            _ => continue,
        };
        mids.add(to, &who[i], f);
        of[i] = Some(mids.id[to]);
    }
    let pair = |a: u32, b: u32| (a.min(b), a.max(b));
    let mut to: HashMap<u32, u32> = HashMap::new();
    // One by one, the two nearest first, until none are near enough. Only what changed is measured again.
    let may = |a: u32, b: u32| !(known.contains(&a) && known.contains(&b)) && !apart.contains(&pair(a, b));
    let key = |x: f32| (x * 1e6) as u32;
    // nearness as a whole number, the two, how many faces they had
    let mut heap: std::collections::BinaryHeap<(u32, u32, u32, usize)> = mids.pairs(MERGE).into_iter().map(|(a, b, l)| (l, a, b)).filter(|(_, a, b)| may(mids.id[*a], mids.id[*b]))
        .map(|(l, a, b)| { let (x, y) = pair(mids.id[a], mids.id[b]); (key(l), x, y, mids.n[a] + mids.n[b]) }).collect();
    while let Some((_, a, b, n)) = heap.pop() {
        let (Some(&i), Some(&j)) = (mids.at.get(&a), mids.at.get(&b)) else { continue };
        if mids.n[i] + mids.n[j] != n || mids.both(i, j) >= TOGETHER { continue; } // one of them changed since, or they are two people
        let (stays, goes) = if known.contains(&b) || (!known.contains(&a) && mids.n[j] > mids.n[i]) { (j, i) } else { (i, j) };
        to.insert(mids.id[goes], mids.id[stays]);
        mids.take(stays, goes);
        let id = mids.id[stays];
        scan(&mids.unit, &mids.unit[stays], |c, l| if l >= MERGE && c != stays && may(id, mids.id[c]) { heap.push((key(l), id, mids.id[c], mids.n[stays] + mids.n[c])); });
    }
    // "Not this person" was said of one that came along with its group: it leaves.
    for (g, f) in of.iter_mut().zip(faces) { *g = g.map(|g| home(&to, g)).filter(|g| f.is.is_some() || !f.not.contains(g)); }
    // The middles are good now: each face that nobody spoke about looks once more for its place.
    for &i in &turn { if let Some((g, near)) = mids.nearest(&who[i], &faces[i], of[i]) { let id = mids.id[g]; if near >= join(&faces[i]) && of[i].is_none_or(|o| o != id && !known.contains(&o)) { of[i] = Some(id); mids.photos[g].insert(faces[i].photo); } } }
    // The same person some years later. The nearest first, and never two who are in one photo.
    let mut maybe = vec![];
    let mut to: HashMap<u32, u32> = HashMap::new();
    for (a, b, l) in years(faces, &who, &of) {
        let (a, b) = pair(home(&to, a), home(&to, b));
        let (Some(&i), Some(&j)) = (mids.at.get(&a), mids.at.get(&b)) else { continue };
        if a == b || !may(a, b) && !known.contains(&a) { continue; }
        let two = mids.both(i, j) > 0;
        if l < LINK || two || !may(a, b) { if !two && !apart.contains(&(a, b)) { maybe.push((a, b, l)); } continue; }
        let (stays, goes) = if known.contains(&b) || (!known.contains(&a) && mids.n[j] > mids.n[i]) { (j, i) } else { (i, j) };
        to.insert(mids.id[goes], mids.id[stays]);
        mids.take(stays, goes);
    }
    for g in of.iter_mut() { *g = g.map(|g| home(&to, g)); }
    let mut ask: Vec<_> = mids.pairs(ASK).into_iter().map(|(a, b, l)| { let (a, b) = pair(mids.id[a], mids.id[b]); (a, b, l) }).filter(|(a, b, _)| !apart.contains(&(*a, *b)) && mids.both(mids.at[a], mids.at[b]) < TOGETHER).collect();
    for (a, b, l) in maybe {
        let (a, b) = pair(home(&to, a), home(&to, b));
        if a != b && !apart.contains(&(a, b)) && !ask.iter().any(|x| (x.0, x.1) == (a, b)) { ask.push((a, b, l)); }
    }
    ask.sort_by(|a, b| b.2.total_cmp(&a.2).then((a.0, a.1).cmp(&(b.0, b.1))));
    Groups { of, ask }
}

/// Which groups are near each other within a few years, the nearest first. At least one of the two has three faces.
fn years(faces: &[One], who: &[[f32; LEN]], of: &[Option<u32>]) -> Vec<(u32, u32, f32)> {
    let (mut size, mut part): (HashMap<u32, usize>, BTreeMap<(u32, u32), [f32; LEN]>) = Default::default();
    for ((f, w), g) in faces.iter().zip(who).zip(of) {
        let Some(g) = *g else { continue };
        *size.entry(g).or_default() += 1;
        if f.month > 0 { for (s, x) in part.entry((f.month / STEP, g)).or_insert([0.0; LEN]).iter_mut().zip(w) { *s += x * f.good.max(0.05); } }
    }
    let (at, unit): (Vec<(u32, u32)>, Vec<[f32; LEN]>) = part.into_iter().map(|(k, s)| (k, whole(&s))).unzip();
    let mut best: HashMap<(u32, u32), f32> = HashMap::new();
    for (i, (y, g)) in at.iter().enumerate().filter(|(_, x)| size[&x.1] >= 3) {
        // They stand by year, so the ones to look at are side by side.
        let from = at.partition_point(|x| x.0 + FAR < *y);
        let end = at.partition_point(|x| x.0 <= y + FAR);
        scan(&unit[from..end], &unit[i], |n, l| { let o = at[from + n].1; if l >= NEARLY && o != *g { let b = best.entry((o.min(*g), o.max(*g))).or_insert(l); *b = b.max(l); } });
    }
    let mut out: Vec<_> = best.into_iter().map(|((a, b), l)| (a, b, l)).collect();
    out.sort_by(|a, b| b.2.total_cmp(&a.2).then((a.0, a.1).cmp(&(b.0, b.1))));
    out
}

fn join(f: &One) -> f32 { if f.good < CLEAR { JOIN + UNCLEAR } else { JOIN } }

fn home(to: &HashMap<u32, u32>, mut g: u32) -> u32 { while let Some(n) = to.get(&g) { g = *n; } g }

#[cfg(test)]
mod tests {
    use super::*;

    /// A made-up face of person `p`: near to the others of `p`, by `n` a little different.
    fn face(p: u32, n: u32) -> Vec<i8> {
        let rnd = |k: u32| { let x = k.wrapping_mul(0x9E37_79B9) ^ (k >> 7).wrapping_mul(0x85EB_CA6B); (x.wrapping_mul(0xC2B2_AE35) >> 24) as f32 - 127.5 };
        super::super::find::small(&(0..LEN as u32).map(|i| rnd(p * 1000 + i) + 0.7 * rnd(p * 1000 + 77_000 + n * 131 + i)).collect::<Vec<_>>())
    }
    fn one<'a>(who: &'a [i8], is: Option<u32>, not: &'a [u32]) -> One<'a> { One { who, good: 0.8, is, not, photo: next(), month: 0 } }
    fn next() -> u32 { use std::sync::atomic::*; static N: AtomicU32 = AtomicU32::new(1000); N.fetch_add(1, Ordering::Relaxed) }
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
        let bad = |is| One { who: &a, good: 0.05, is, not: &[], photo: next(), month: 0 };
        assert_eq!(group(&[bad(None)], &HashSet::new(), &none(), 1).of, [None]);
        assert_eq!(group(&[bad(None), one(&b, None, &[])], &HashSet::new(), &none(), 1).of, [Some(1), Some(1)], "but it joins one");
    }

    /// Two faces mixed: `x` of the one, the rest of the other.
    fn mix(a: &[i8], b: &[i8], x: f32) -> Vec<i8> { super::super::find::small(&a.iter().zip(b).map(|(a, b)| f32::from(*a) * x + f32::from(*b) * (1.0 - x)).collect::<Vec<_>>()) }

    #[test]
    fn twins_are_two_people_when_they_stand_in_one_photo() {
        // Two who look alike: more than enough for one group.
        let twin = |p: u32, n: u32| mix(&mix(&face(9, 1), &face(p, 1), 0.62), &face(100 + n, n), 0.72);
        let all: Vec<Vec<i8>> = (0..16).map(|n| twin(1 + n % 2, n)).collect();
        let sorted = |photo: &dyn Fn(u32) -> u32| group(&all.iter().enumerate().map(|(n, w)| One { photo: photo(n as u32), ..one(w, None, &[]) }).collect::<Vec<_>>(), &HashSet::new(), &none(), 1);
        let many = |g: &Groups| g.of.iter().flatten().collect::<HashSet<_>>().len();
        assert_eq!(many(&sorted(&|n| n)), 1, "each alone in a photo, they look like one");
        // In four photos both are there, in the others one of them.
        let g = sorted(&|n| if n < 8 { n / 2 } else { n });
        assert!(many(&g) == 2 && (0..16).all(|n| g.of[n] == g.of[n % 2]), "{:?}", g.of);
        assert!(g.ask.is_empty(), "no question about two who stand side by side");
        // A mirror in one photo makes no second person.
        assert_eq!(many(&sorted(&|n| if n < 2 { 0 } else { n })), 1);
    }

    #[test]
    fn a_child_grows_up_in_one_group() {
        // Three ages, each only a little like the one before, 15 photos each.
        let child = face(1, 1);
        let teen = mix(&child, &face(2, 1), 0.45);
        let grown = mix(&teen, &face(3, 1), 0.36);
        let all: Vec<Vec<i8>> = (0..45).map(|n| mix([&child, &teen, &grown][n as usize / 15], &face(200 + n, n), 0.53)).collect();
        let sorted = |when: &dyn Fn(u32) -> u32, apart: &HashSet<(u32, u32)>, known: &HashSet<u32>, is: &dyn Fn(u32) -> Option<u32>| group(&all.iter().zip(0..).map(|(w, n)| One { month: when(n), ..one(w, is(n), &[]) }).collect::<Vec<_>>(), known, apart, 10);
        let many = |g: &Groups| g.of.iter().flatten().collect::<HashSet<_>>().len();
        let year = |n: u32| (2000 + n / 15 * 6) * 12 + 5;
        assert_eq!(many(&sorted(&|_| 0, &none(), &HashSet::new(), &|_| None)), 3, "without the day, three people");
        assert_eq!(many(&sorted(&year, &none(), &HashSet::new(), &|_| None)), 1);
        assert_eq!(many(&sorted(&|n| year(n) * 2 - 2000 * 12, &none(), &HashSet::new(), &|_| None)), 3, "too many years between them");
        // He said that they are two: a mother and her daughter.
        let two = sorted(&year, &HashSet::from([(1, 2)]), &HashSet::from([1, 2]), &|n| match n { 0..3 => Some(1), 40.. => Some(2), _ => None });
        assert!(two.of[0] == Some(1) && *two.of.last().unwrap() == Some(2) && !two.ask.iter().any(|a| (a.0, a.1) == (1, 2)));
    }
}
