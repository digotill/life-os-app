//! The level of the volume or the brightness, as a liquid in its bar. The liquid always ends at the true level: only its
//! surface moves after a change, and it goes on from where it is. `docs/pill.html` has the same steps and numbers, and
//! `tests/pill-water.json` holds what both must give. Lengths are in DIPs, times in seconds.

use super::spring::{self, Spring};

/// How long the bar is, and how thick when all is calm.
pub const LONG: f32 = 96.0;
pub const THICK: f32 = 6.0;
/// The surface is known at points this far apart.
const CELL: f32 = 2.0;
const CELLS: usize = (LONG / CELL) as usize + 1;
/// How fast a wave runs, how fast it calms, and how hard the surface goes back to flat.
const WAVE: f32 = 170.0;
const DRAG: f32 = 9.0;
const PULL: f32 = 160.0;
/// What one step of 2% pours in, how fast it comes in, how far before the front, and how wide.
const POUR: f32 = 5.0;
const RATE: f32 = 38.0;
const NEAR: f32 = 8.0;
const WIDE: f32 = 6.0;
/// The most that waits to pour in, and how far the surface goes out and in.
const MOST: f32 = 14.0;
const HIGH: f32 = 6.5;
const LOW: f32 = 2.6;
/// How thick it is when the sound is off.
const FILM: f32 = 2.0;
/// The longest tail it leaves behind, and how fast that dries.
const TAIL: f32 = 20.0;
const DRY: f32 = 9.0;
/// A press that changes nothing, as at 100%.
const BUMP: f32 = 5.0;

/// Slow at both ends, 0 to 1.
pub fn sine(t: f32) -> f32 { (1.0 - (std::f32::consts::PI * t).cos()) / 2.0 }

pub struct Liquid {
    /// 0 to 1. None until the first one is known.
    level: Option<f32>,
    muted: bool,
    /// Which way the last change went: 1 up, -1 down.
    pub toward: f32,
    /// How far the surface is out at each point, and its speed.
    out: [f32; CELLS],
    speed: [f32; CELLS],
    pour: f32,
    /// How far the tail reaches past the front.
    tail: f32,
    /// 1 when the sound is off and all has drained.
    dry: Spring,
}

impl Liquid {
    pub fn new() -> Liquid { Liquid { level: None, muted: false, toward: 1.0, out: [0.0; CELLS], speed: [0.0; CELLS], pour: 0.0, tail: 0.0, dry: Spring::new(0.0, spring::DRAIN, 0.004) } }

    /// Where it ends, from the start of the bar.
    pub fn front(&self) -> f32 { self.level.filter(|l| *l > 0.0).map_or(0.0, |l| (LONG * l).max(THICK)) }

    /// This is the level already.
    #[cfg(test)]
    pub fn is(&self, level: f32) -> bool { self.level == Some(level) }

    /// A new level: it is there at once. Some(way) when the press went against the wall: -1 at 0%, 1 at 100%.
    pub fn go(&mut self, level: f32, muted: bool) -> Option<f32> {
        let (old, was) = (self.front(), self.level.replace(level));
        let turned = std::mem::replace(&mut self.muted, muted) != muted;
        self.dry.go(if muted { 1.0 } else { 0.0 }, spring::DRAIN);
        let Some(was) = was else { self.dry.jump(self.dry.target); return None };
        let steps = (level - was) * 50.0;
        if steps != 0.0 {
            self.toward = steps.signum();
            self.feed(steps * POUR);
            // The tail starts where the front was, and a rising front goes over it.
            self.tail = (old + self.tail - self.front()).clamp(0.0, TAIL);
            return None;
        }
        if turned {
            self.toward = if muted { -1.0 } else { 1.0 };
            if !muted { self.feed(BUMP); }
            return None;
        }
        self.feed(BUMP);
        if level > 0.0 && level < 1.0 { return None; }
        self.toward = if level > 0.0 { 1.0 } else { -1.0 };
        Some(self.toward)
    }

    /// More of it to pour in at the front, or to draw out. It comes in over a few pictures, so nothing jumps.
    fn feed(&mut self, by: f32) { self.pour = (self.pour + by).clamp(-MOST, MOST); }

    pub fn step(&mut self, dt: f32) {
        if self.still() { return; }
        self.dry.step(dt);
        self.tail *= (-DRY * dt).exp();
        if self.tail < 0.3 { self.tail = 0.0; }
        let (n, front) = ((dt / 0.002).ceil().max(1.0), self.front());
        let (h, last) = (dt / n, ((front / CELL) as usize).clamp(1, CELLS - 1));
        let pull = (WAVE / CELL).powi(2);
        let near: [f32; CELLS] = std::array::from_fn(|i| (-((i as f32 * CELL - front + NEAR) / WIDE).powi(2)).exp());
        let (u, v) = (&mut self.out, &mut self.speed);
        for _ in 0..n as u32 {
            let now = self.pour * RATE * h;
            self.pour -= now;
            for i in 0..=last { v[i] += (pull * (u[i.saturating_sub(1)] + u[(i + 1).min(last)] - 2.0 * u[i]) - PULL * u[i] - DRAG * v[i]) * h; }
            for i in 0..=last { u[i] += v[i] * h + now * near[i]; }
        }
        // Past the front there is nothing. When it rises, the new part goes on as the front is.
        let (a, b) = (u[last], v[last]);
        u[last + 1..].fill(a);
        v[last + 1..].fill(b);
        if self.pour.abs() < 0.05 && u.iter().all(|x| x.abs() < 0.04) && v.iter().all(|x| x.abs() < 1.5) { self.flat(); }
    }

    fn flat(&mut self) { (self.out, self.speed, self.pour) = ([0.0; CELLS], [0.0; CELLS], 0.0); }

    /// Nobody sees it any more: the level stays, all motion ends.
    pub fn calm(&mut self) {
        self.flat();
        self.tail = 0.0;
        self.dry.jump(self.dry.target);
    }

    pub fn still(&self) -> bool { self.tail == 0.0 && self.pour == 0.0 && self.dry.settled() && self.out.iter().chain(&self.speed).all(|x| *x == 0.0) }

    /// How solid it is drawn: it goes grey when the sound is off.
    pub fn solid(&self) -> f32 { 1.0 - 0.5 * self.dry.x.clamp(0.0, 1.0) }

    /// Half its thickness at `x`.
    fn half(&self, x: f32) -> f32 {
        let at = (x / CELL).clamp(0.0, (CELLS - 1) as f32);
        let i = (at as usize).min(CELLS - 2);
        let u = self.out[i] + (self.out[i + 1] - self.out[i]) * (at - i as f32);
        let most = if u > 0.0 { HIGH } else { LOW };
        let wet = THICK + most * (u / most).tanh();
        // It runs dry from the front.
        let dry = sine((self.dry.x * 1.6 - 0.6 * (1.0 - (x / self.front().max(1.0)).clamp(0.0, 1.0))).clamp(0.0, 1.0));
        (wet + (FILM - wet) * dry) / 2.0
    }

    /// Its edge as points all around, from the middle of the bar's left end. Empty at 0%.
    pub fn outline(&self) -> Vec<[f32; 2]> {
        let f = self.front();
        if f == 0.0 { return vec![]; }
        let (a, b) = (self.half(0.0), self.half(f));
        let (ra, rb) = (a.min(f / 2.0), b.min(f / 2.0));
        let turn = |i: i32| (i as f32 / 8.0 * std::f32::consts::FRAC_PI_2).sin_cos();
        let mut top: Vec<[f32; 2]> = (0..=8).map(|i| { let (s, c) = turn(i); [ra - ra * c, a * s] }).collect();
        top.extend((((ra + 0.01) / CELL).ceil() as usize..CELLS).map(|i| i as f32 * CELL).take_while(|x| *x < f - rb).map(|x| [x, self.half(x)]));
        top.extend((0..=8).rev().map(|i| { let (s, c) = turn(i); [f - rb + rb * c, b * s] }));
        around(top)
    }

    /// The thin tail that it leaves behind when it draws back.
    pub fn trace(&self) -> Vec<[f32; 2]> {
        if self.tail == 0.0 { return vec![]; }
        let from = (self.front() - 2.0).max(1.0);
        let long = self.front() + self.tail - from;
        around((0..=6).map(|i| i as f32 / 6.0).map(|t| [from + long * t, 0.5 + 1.2 * (1.0 - t).powi(2)]).collect())
    }
}

/// The upper edge, left to right, and the same mirrored back.
fn around(top: Vec<[f32; 2]>) -> Vec<[f32; 2]> { top.iter().map(|[x, y]| [*x, -y]).chain(top.iter().rev().copied()).collect() }

/// The numbers that `tests/pill-water.test.mjs` takes from the page for the same play.
#[cfg(test)]
pub fn numbers(play: &[(f32, bool, u32)]) -> Vec<f32> {
    let mut l = Liquid::new();
    for (level, muted, frames) in play { l.go(*level, *muted); for _ in 0..*frames { l.step(1.0 / 120.0); } }
    let halves = [0.0, 16.0, 32.0, 48.0, 64.0, 80.0, 96.0].map(|x| l.half(x));
    [l.front(), l.tail, l.dry.x].into_iter().chain(halves).chain(l.outline().into_iter().chain(l.trace()).flatten()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 1.0 / 120.0;

    fn at(level: f32) -> Liquid { let mut l = Liquid::new(); l.go(level, false); l }
    fn run(l: &mut Liquid, secs: f32) { for _ in 0..(secs / FRAME).round() as u32 { l.step(FRAME); } }
    /// Where it ends as drawn, and its thickest place there.
    fn drawn(l: &Liquid) -> (f32, f32) { l.outline().iter().fold((0.0, 0.0), |(x, y), p| (p[0].max(x), (2.0 * p[1]).max(y))) }

    #[test]
    fn it_ends_at_the_new_level_at_once_and_all_the_time() {
        let mut l = at(0.5);
        assert!(l.still() && drawn(&l) == (48.0, THICK), "the first level just stands there: {:?}", drawn(&l));
        for (i, level) in [0.52, 0.54, 0.9, 0.3, 0.02, 0.0, 1.0].into_iter().enumerate() {
            l.go(level, false);
            for _ in 0..i * 7 {
                assert!((drawn(&l).0 - if level > 0.0 { (LONG * level).max(THICK) } else { 0.0 }).abs() < 0.001, "{level}: {:?}", drawn(&l));
                l.step(FRAME);
            }
        }
    }

    #[test]
    fn up_swells_at_the_front_and_the_wave_runs_away_from_it() {
        let mut l = at(0.5);
        l.go(0.52, false);
        assert_eq!(drawn(&l).1, THICK, "nothing jumps in the first picture");
        run(&mut l, 0.075);
        assert!(drawn(&l).1 > THICK + 1.5 && l.out[24] > 3.0 * l.out[8].abs(), "{:?}", drawn(&l));
        run(&mut l, 0.15);
        let top = (0..24).max_by(|a, b| l.out[*a].total_cmp(&l.out[*b])).unwrap();
        assert!(top < 16, "the wave has left the front: {top}");
        run(&mut l, 1.2);
        assert!(l.still() && drawn(&l).1 == THICK);
    }

    #[test]
    fn faster_is_bigger_with_a_limit() {
        let thick = |keys: usize, gap: f32| {
            let (mut l, mut most) = (at(0.2), 0f32);
            for i in 1..=keys { l.go(0.2 + 0.02 * i as f32, false); for _ in 0..(gap / FRAME) as u32 { l.step(FRAME); most = most.max(drawn(&l).1); } }
            most
        };
        let (one, slow, fast) = (thick(1, 0.2), thick(20, 0.2), thick(20, 0.034));
        assert!(one > THICK + 1.5 && slow < fast, "{one} {slow} {fast}");
        let mut l = at(0.0);
        l.go(1.0, false);
        run(&mut l, 0.05);
        assert!(drawn(&l).1 <= THICK + HIGH, "the bar never fills the pill");
    }

    #[test]
    fn down_draws_back_and_leaves_a_thin_tail_that_dries() {
        let mut l = at(0.6);
        for i in 1..=8 { l.go(0.6 - 0.02 * i as f32, false); run(&mut l, 0.034); }
        let trace = l.trace();
        let (end, half) = trace.iter().fold((0f32, 0f32), |(x, y), p| (x.max(p[0]), y.max(p[1])));
        assert!(end > l.front() + 3.0 && end <= l.front() + TAIL && half < THICK / 3.0, "{end} {half}");
        assert!(2.0 * l.half(l.front()) < THICK - 1.5, "thin at the front");
        l.go(0.6, false);
        assert!(l.trace().is_empty(), "the front is past it again");
        l.go(0.0, false);
        run(&mut l, 0.6);
        assert!(l.trace().is_empty() && l.outline().is_empty());
    }

    #[test]
    fn mute_drains_from_the_front_and_keeps_the_place() {
        let mut l = at(0.5);
        assert_eq!(l.go(0.5, true), None);
        run(&mut l, 0.1);
        assert!(l.half(46.0) < l.half(4.0) - 0.5, "{} {}", l.half(46.0), l.half(4.0));
        run(&mut l, 0.6);
        assert!(l.still() && drawn(&l) == (48.0, FILM) && l.solid() == 0.5);
        l.go(0.5, false);
        run(&mut l, 1.5);
        assert!(l.still() && drawn(&l) == (48.0, THICK) && l.solid() == 1.0);
    }

    #[test]
    fn a_press_against_the_wall_is_answered() {
        for (level, way) in [(1.0, Some(1.0)), (0.0, Some(-1.0)), (0.5, None)] {
            let mut l = at(level);
            assert_eq!(l.go(level, false), way);
            assert!(!l.still());
        }
        // The level that a mute key leaves is no wall.
        assert_eq!(at(1.0).go(1.0, true), None);
        let mut l = at(1.0);
        for _ in 0..200 { l.go(1.0, false); l.step(FRAME); }
        assert!(drawn(&l).1 <= THICK + HIGH);
        run(&mut l, 1.5);
        assert!(l.still(), "a held key leaves nothing that goes on");
    }

    #[test]
    fn it_is_calm_when_the_pill_is_gone_and_the_same_at_any_frame_rate() {
        let mut l = at(0.5);
        l.go(0.3, true);
        l.step(FRAME);
        l.calm();
        assert!(l.still() && l.is(0.3) && drawn(&l).1 == FILM);
        let play = |hz: f32| { let mut l = at(0.5); l.go(0.6, false); for _ in 0..(hz * 0.1) as u32 { l.step(1.0 / hz); } drawn(&l).1 };
        assert!((play(60.0) - play(120.0)).abs() < 0.2 && (play(140.0) - play(120.0)).abs() < 0.2);
    }
}
