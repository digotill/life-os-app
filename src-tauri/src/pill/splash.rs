//! How a level leaves: the pill closes like water. Its two ends run together to a drop, and the drop splashes. A change
//! in the middle of it brings the full pill back from where it is. `docs/pill.html` has the same steps and numbers.
//! All places are counted from the middle of the pill, to the right and down, in DIPs. Times are in seconds.

use super::liquid::sine;
use super::spring::{self, Spring};

/// The height of the pill, and the size of the drop.
pub const H: f32 = 36.0;
pub const SIZE: f32 = 10.0;
/// One end is there after `LEAD`, the other when the drop splashes, and at `END` all is gone.
const LEAD: f32 = 0.26;
const SPLASH: f32 = 0.36;
const END: f32 = 0.91;
/// The words are gone after this. The height starts a little later than the width.
const WORDS: f32 = 0.14;
const SINK: f32 = 0.05;
/// The drop itself is gone this long into the splash, and runs flat by so much at each side.
const GONE: f32 = 0.12;
const FLAT: f32 = 11.0;
/// The drop forms this far from the middle, on the side the level went to.
const MEET: f32 = 24.0;
/// How hard the droplets are pulled down, how the air slows them, and how long the ring runs.
const FALL: f32 = 700.0;
const SLOW: f32 = 3.0;
const RING: f32 = 0.42;
/// How fast each droplet leaves (right, down), how big it starts, and how long it lives. For a level that went up; mirrored after one that went down.
const BEADS: [[f32; 4]; 10] = [[-175.0, -95.0, 2.2, 0.42], [-120.0, -175.0, 3.4, 0.52], [-85.0, -110.0, 1.8, 0.4], [-52.0, -205.0, 2.6, 0.55], [-18.0, -150.0, 4.2, 0.48], [14.0, -212.0, 2.0, 0.55], [46.0, -165.0, 4.6, 0.52], [84.0, -120.0, 2.2, 0.42], [118.0, -190.0, 3.0, 0.55], [168.0, -100.0, 3.2, 0.45]];
/// The droplets are gone this soon when the pill comes back.
const AWAY: f32 = 0.08;
/// How hard a press against the wall pushes the end of the pill, and how far it gives.
const PUSH: f32 = 220.0;
const FAR: f32 = 4.0;

fn cubic(t: f32) -> f32 { if t < 0.5 { 4.0 * t.powi(3) } else { 1.0 - (2.0 - 2.0 * t).powi(3) / 2.0 } }
fn part(t: f32) -> f32 { t.clamp(0.0, 1.0) }

/// The pill as it is drawn: its two ends, its height, and how much of the words and of the glass shows.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Shape { pub l: f32, pub r: f32, pub h: f32, pub words: f32, pub body: f32 }

impl Shape {
    pub fn full(w: f32) -> Shape { Shape { l: -w / 2.0, r: w / 2.0, h: H, words: 1.0, body: 1.0 } }
    /// 1 for the full pill, 0 for the drop. The shadow goes with it, and the glass turns to water.
    pub fn tall(&self) -> f32 { part((self.h - SIZE) / (H - SIZE)) }
    fn parts(&self) -> [f32; 5] { [self.l, self.r, self.h, self.words, self.body] }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Bead { pub x: f32, pub y: f32, /** Half its length, along `turn`. */ pub long: f32, /** Half its thickness. */ pub size: f32, pub turn: f32, pub shows: f32 }

/// The ring that runs out from where the drop fell: its middle and half its width.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Ring { pub x: f32, pub wide: f32, pub shows: f32 }

/// The pill on its way out, from the shape it had.
#[derive(Clone, Copy)]
struct Close { from: Shape, toward: f32, t: f32 }

impl Close {
    fn meet(&self) -> f32 { (self.from.l + self.from.r) / 2.0 + self.toward * MEET }

    fn shape(&self) -> Shape {
        let (f, t) = (self.from, self.t);
        let (lead, trail) = (cubic(part(t / LEAD)), cubic(part(t / SPLASH)));
        let (pl, pr) = if self.toward > 0.0 { (lead, trail) } else { (trail, lead) };
        let hit = part((t - SPLASH) / GONE);
        let flat = 1.0 - (1.0 - hit).powi(2);
        Shape {
            l: f.l + (self.meet() - SIZE / 2.0 - f.l) * pl - FLAT * flat,
            r: f.r + (self.meet() + SIZE / 2.0 - f.r) * pr + FLAT * flat,
            h: f.h + (SIZE - f.h) * sine(part((t - SINK) / (SPLASH - SINK))) - 0.7 * SIZE * flat,
            words: f.words * (1.0 - sine(part(t / WORDS))),
            body: f.body * (1.0 - hit),
        }
    }

    fn beads(&self) -> impl Iterator<Item = Bead> + use<> {
        let (meet, toward, t) = (self.meet(), self.toward, self.t - SPLASH);
        BEADS.into_iter().filter(move |b| t > 0.0 && t < b[3]).map(move |[vx, vy, size, life]| {
            let slow = (-SLOW * t).exp();
            // Its speed now: it lies along it, and is longer the faster it goes.
            let (x, y) = (toward * vx * slow, vy + FALL * t);
            let (now, long) = (size * (1.0 - 0.45 * t / life), 1.0 + (x.hypot(y) / 420.0).min(0.5));
            Bead { x: meet + toward * vx * (1.0 - slow) / SLOW, y: vy * t + FALL * t * t / 2.0, long: now * long, size: now / long.sqrt(), turn: y.atan2(x), shows: 1.0 - (t / life).powi(3) }
        })
    }

    fn ring(&self) -> Option<Ring> {
        let k = (self.t - SPLASH) / RING;
        (k > 0.0 && k < 1.0).then(|| Ring { x: self.meet(), wide: 6.0 + 38.0 * (1.0 - (1.0 - k).powi(3)), shows: 0.55 * (1.0 - k).powf(1.5) })
    }
}

/// On the way back: one spring for each number of the shape, and for how long.
struct Back { at: [Spring; 5], t: f32 }

/// The outside of the pill: full, on its way out, or on its way back.
pub struct Shell {
    close: Option<Close>,
    back: Option<Back>,
    /// How far each end gives after a press against the wall.
    push: [Spring; 2],
}

impl Default for Shell { fn default() -> Self { let p = Spring::new(0.0, spring::PUSH, 0.03); Shell { close: None, back: None, push: [p, p] } } }

impl Shell {
    /// The pill now, when it is `w` wide with all its words.
    pub fn shape(&self, w: f32) -> Shape {
        let s = match (&self.back, &self.close) {
            (Some(b), _) => { let [l, r, h, words, body] = b.at.map(|s| s.x); Shape { l, r, h, words: part(words), body: part(body) } }
            (None, Some(c)) => c.shape(),
            _ => Shape::full(w),
        };
        let [a, b] = self.push.map(|p| FAR * (p.x / FAR).tanh());
        Shape { l: s.l - a, r: s.r + b, ..s }
    }

    /// The level stands at 0 or 100% and the key was pressed again: that end of the pill gives a little.
    pub fn bump(&mut self, way: f32) { let p = &mut self.push[usize::from(way > 0.0)]; p.v = (p.v + PUSH).min(PUSH); }

    /// The level leaves. `toward` is where it went last: the drop forms on that side.
    pub fn leave(&mut self, w: f32, toward: f32) {
        self.close = Some(Close { from: self.shape(w), toward, t: 0.0 });
        self.back = None;
    }

    pub fn leaving(&self) -> bool { self.close.is_some() && self.back.is_none() }
    /// All of it is gone.
    pub fn gone(&self) -> bool { self.leaving() && self.close.is_some_and(|c| c.t >= END) }

    /// Something new to say: back to the full pill, with the place and the speed that each part has now.
    pub fn open(&mut self, w: f32) {
        let Some(c) = self.close.filter(|_| self.back.is_none()) else { return };
        const JUST: f32 = 0.004;
        let (now, old, to) = (c.shape().parts(), Close { t: c.t - JUST, ..c }.shape().parts(), Shape::full(w).parts());
        let at = std::array::from_fn(|i| {
            let mut s = Spring::new(now[i], spring::BACK, if i < 3 { 0.05 } else { 0.004 });
            if c.t > JUST { s.v = (now[i] - old[i]) / JUST; }
            s.target = to[i];
            s
        });
        self.back = Some(Back { at, t: 0.0 });
    }

    /// How much of the splash shows: it dries at once when the pill comes back.
    fn wet(&self) -> f32 { self.back.as_ref().map_or(1.0, |b| part(1.0 - b.t / AWAY)) }

    pub fn ring(&self) -> Option<Ring> { self.close.as_ref()?.ring().map(|r| Ring { shows: r.shows * self.wet(), ..r }) }

    pub fn beads(&self) -> impl Iterator<Item = Bead> {
        let more = self.wet();
        self.close.iter().flat_map(|c| c.beads()).map(move |b| Bead { shows: b.shows * more, ..b }).filter(|b| b.shows > 0.0)
    }

    pub fn step(&mut self, dt: f32, w: f32) {
        for p in &mut self.push { p.step(dt); }
        if let Some(c) = &mut self.close { c.t += dt; }
        let Some(b) = &mut self.back else { return };
        b.t += dt;
        for (s, to) in b.at.iter_mut().zip(Shape::full(w).parts()) { s.target = to; s.step(dt); }
        if b.at.iter().all(Spring::settled) { (self.back, self.close) = (None, None); }
    }

    pub fn still(&self) -> bool { self.close.is_none() && self.push.iter().all(Spring::settled) }
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: f32 = 197.0;
    const FRAME: f32 = 1.0 / 240.0;

    fn closing(toward: f32, secs: f32) -> Shell {
        let mut s = Shell::default();
        s.leave(W, toward);
        run(&mut s, secs);
        s
    }
    fn run(s: &mut Shell, secs: f32) { for _ in 0..(secs / FRAME).round() as u32 { s.step(FRAME, W); } }

    #[test]
    fn it_closes_to_a_drop_and_the_drop_splashes() {
        assert_eq!(closing(1.0, 0.0).shape(W), Shape::full(W), "it starts as the pill is");
        let (mut s, mut last) = (closing(1.0, 0.0), Shape::full(W));
        while !s.gone() {
            s.step(FRAME, W);
            let now = s.shape(W);
            assert!(now.r - now.l >= SIZE - 0.01 && (now.h >= SIZE - 0.01 || now.body < 1.0), "never a sliver: {now:?}");
            assert!(now.r - now.l >= now.h - 0.5 || now.body == 0.0 || now.h < SIZE + 9.0, "a capsule lies, it never stands: {now:?}");
            assert!((now.l - last.l).abs() < 8.0 && (now.r - last.r).abs() < 8.0 && now.words <= last.words && now.body <= last.body && now.h <= last.h, "no jump");
            last = now;
        }
        assert!(last.body == 0.0 && last.words == 0.0 && s.beads().count() == 0, "nothing is left");
        let drop = closing(1.0, SPLASH).shape(W);
        assert!((drop.l - (MEET - 5.0)).abs() < 0.2 && (drop.r - (MEET + 5.0)).abs() < 0.2 && drop.tall() < 0.01 && drop.body > 0.9, "{drop:?}");
        assert_eq!(closing(1.0, 0.15).shape(W).words, 0.0);
        // The left end leads after a level that went up, the right end after one that went down.
        let (up, down) = (closing(1.0, 0.15).shape(W), closing(-1.0, 0.15).shape(W));
        assert!(up.l + W / 2.0 > W / 2.0 - up.r + 10.0 && (up.l + down.r).abs() < 0.01 && (up.r + down.l).abs() < 0.01, "{up:?} {down:?}");
    }

    #[test]
    fn no_droplet_is_cut_off_at_the_edge_of_the_window() {
        for toward in [1.0, -1.0] {
            // The widest level is far narrower than this.
            for w in [W, 240.0] {
                let (mut s, mut seen) = (Shell::default(), 0);
                s.leave(w, toward);
                while !s.gone() {
                    s.step(FRAME, w);
                    for b in s.beads() {
                        seen += 1;
                        assert!(b.y - b.long > -35.0 && b.y + b.long < 35.0 && b.x.abs() + b.long < 229.0, "{b:?}");
                    }
                }
                assert!(seen > 5 * 60);
            }
        }
        let far: Vec<Bead> = closing(1.0, SPLASH + 0.2).beads().collect();
        assert!(far.len() == BEADS.len() && far.iter().filter(|b| b.y < 0.0).count() > far.len() / 2);
        assert!(far.iter().map(|b| (b.size * 100.0) as i32).collect::<std::collections::HashSet<_>>().len() > 4, "of different sizes");
    }

    #[test]
    fn a_press_at_any_moment_brings_it_back_within_100_ms_and_with_no_jump() {
        for i in 0..90 {
            let mut s = closing(1.0, i as f32 * 0.01);
            let before = s.shape(W);
            s.open(W);
            assert_eq!(s.shape(W), before, "from where it is");
            assert!(!s.leaving());
            s.step(1.0 / 120.0, W);
            let next = s.shape(W);
            assert!((next.l - before.l).abs() < 30.0 && (next.h - before.h).abs() < 8.0, "{i}: {before:?} {next:?}");
            run(&mut s, 0.1 - 1.0 / 120.0);
            let now = s.shape(W);
            assert!((now.l + W / 2.0).abs() < 1.0 && (now.r - W / 2.0).abs() < 1.0 && (now.h - H).abs() < 0.5 && now.words > 0.98 && now.body > 0.98, "{i}: {now:?}");
            assert_eq!(s.beads().count(), 0);
            run(&mut s, 0.3);
            assert!(s.still() && s.shape(W) == Shape::full(W));
        }
    }

    #[test]
    fn it_can_leave_again_while_it_comes_back() {
        let mut s = closing(1.0, 0.2);
        s.open(W);
        run(&mut s, 0.02);
        let half = s.shape(W);
        s.leave(W, -1.0);
        assert_eq!(s.shape(W), half);
        run(&mut s, END + 0.01);
        assert!(s.gone());
    }

    #[test]
    fn a_wall_gives_a_little_and_a_held_key_no_more() {
        let mut s = Shell::default();
        s.bump(1.0);
        let most = |s: &mut Shell, keys: u32| (0..60).map(|i| { if i % 8 == 0 && i / 8 < keys { s.bump(1.0); } s.step(FRAME * 2.0, W); s.shape(W).r - W / 2.0 }).fold(0.0, f32::max);
        let one = most(&mut s, 1);
        assert!(one > 1.5 && one < FAR && s.shape(W).l == -W / 2.0, "{one}");
        assert!(most(&mut s, 60) <= FAR);
        run(&mut s, 1.0);
        assert!(s.still());
        s.bump(-1.0);
        run(&mut s, 0.03);
        assert!(s.shape(W).l < -W / 2.0 - 1.0 && s.shape(W).r == W / 2.0);
    }
}
