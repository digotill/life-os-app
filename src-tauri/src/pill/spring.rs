//! A damped spring. Used for every pill motion, so motion can be interrupted
//! and always starts from where the value is now.

/// How a move feels: how hard the spring pulls, and its damping (1 = no swing).
#[derive(Clone, Copy, Debug)]
pub struct Feel(pub f32, pub f32);

// The times are for 90% of the way and for the stop, at 120 frames a second. The tests below hold them.
/// 67 ms, 283 ms. It comes a little too big, once, and settles.
pub const COME: Feel = Feel(1600.0, 0.65);
/// 100 ms, 267 ms.
pub const LEAVE: Feel = Feel(1600.0, 1.0);
/// 75 ms, 350 ms for a level.
const WIDTH: f32 = 1300.0;
/// 100 ms, 233 ms.
pub const TEXT: Feel = Feel(1600.0, 1.0);
/// 50 ms, 133 ms. Words that make room for others: gone before the new ones can be read, so two never lie on each other.
pub const OUT: Feel = Feel(6400.0, 1.0);
/// 100 ms, 292 ms.
pub const POP: Feel = Feel(700.0, 0.65);
/// 50 ms, 133 ms. A pill that was closing comes back.
pub const BACK: Feel = OUT;
/// The liquid drains when the sound goes off, the sun turns with the light, and an end of the pill gives at 0 and 100%.
pub const DRAIN: Feel = Feel(260.0, 1.0);
pub const TURN: Feel = Feel(160.0, 0.7);
pub const PUSH: Feel = Feel(900.0, 0.5);

/// The width goes this far past its end, once, and comes back: a twentieth of the way, and never more than `most` DIPs.
/// A pill that gets narrower goes no further.
pub fn past(way: f32, most: f32) -> Feel {
    let o = ((0.05 * way).min(most) / way.max(1.0)).clamp(0.005, 1.0).ln();
    Feel(WIDTH, -o / std::f32::consts::PI.hypot(o))
}

#[derive(Clone, Copy, Debug)]
pub struct Spring {
    pub x: f32,
    pub v: f32,
    pub target: f32,
    k: f32,
    c: f32,
    eps: f32,
}

impl Spring {
    /// `eps` is the "close enough" distance.
    pub fn new(x: f32, Feel(k, zeta): Feel, eps: f32) -> Self {
        Spring { x, v: 0.0, target: x, k, c: 2.0 * zeta * k.sqrt(), eps }
    }

    /// Off to a new target with another feel. Place and speed stay, so a move that is turned round halfway never jumps.
    pub fn go(&mut self, target: f32, Feel(k, zeta): Feel) {
        (self.target, self.k, self.c) = (target, k, 2.0 * zeta * k.sqrt());
    }

    /// Fixed 2 ms sub-steps keep it stable and the same at 60, 120 or 144 Hz.
    pub fn step(&mut self, dt: f32) {
        let n = (dt / 0.002).ceil().max(1.0);
        let h = dt / n;
        for _ in 0..n as u32 {
            self.v += (-self.k * (self.x - self.target) - self.c * self.v) * h;
            self.x += self.v * h;
        }
        if self.settled() {
            self.x = self.target;
            self.v = 0.0;
        }
    }

    pub fn settled(&self) -> bool {
        (self.x - self.target).abs() < self.eps && self.v.abs() < self.eps * 10.0
    }

    pub fn jump(&mut self, x: f32) {
        self.x = x;
        self.v = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(s: &mut Spring, hz: f32, secs: f32) {
        for _ in 0..(hz * secs) as u32 {
            s.step(1.0 / hz);
        }
    }

    /// Milliseconds to 90% of the way and to the stop, and how far past the end it went, in percent of the way.
    fn times(feel: Feel, from: f32, to: f32, eps: f32) -> (i32, i32, f32) {
        let mut s = Spring::new(from, feel, eps);
        s.target = to;
        let (mut near, mut far) = (0, 0f32);
        for frame in 1..=240 {
            s.step(1.0 / 120.0);
            let way = (s.x - from) / (to - from);
            let ms = (frame as f32 * 1000.0 / 120.0).round() as i32;
            far = far.max(way - 1.0);
            if near == 0 && way >= 0.9 { near = ms; }
            if s.settled() { return (near, ms, far * 100.0); }
        }
        panic!("never stopped");
    }

    #[test]
    fn each_move_takes_its_time_and_no_more() {
        for (name, feel, from, to, eps, near, stop, far) in [
            ("come", COME, 0.0, 1.0, 0.002, 67, 283, 7.0), ("leave", LEAVE, 1.0, 0.0, 0.002, 100, 267, 0.0), ("width", past(161.0, 9.0), 36.0, 197.0, 0.05, 75, 350, 5.0), ("widest", past(384.0, 0.0), 36.0, 420.0, 0.05, 92, 325, 0.5), ("narrower", past(-60.0, 9.0), 197.0, 137.0, 0.05, 92, 283, 0.5),
            ("text", TEXT, 0.0, 1.0, 0.005, 100, 233, 0.0), ("out", OUT, 1.0, 0.0, 0.005, 50, 133, 0.0), ("pop", POP, 0.4, 1.0, 0.005, 100, 292, 7.0),
        ] {
            let got = times(feel, from, to, eps);
            assert_eq!((got.0, got.1), (near, stop), "{name}: 90% and stop");
            assert!(got.2 <= far, "{name} goes {}% too far", got.2);
        }
        // What they were before, so the table in the report stays true.
        assert_eq!(times(Feel(320.0, 0.62), 0.0, 1.0, 0.002).1, 608);
    }

    #[test]
    fn a_move_turned_round_halfway_keeps_its_place_and_speed() {
        // It leaves for 50 ms, then something new is said.
        let mut s = Spring::new(1.0, LEAVE, 0.002);
        s.target = 0.0;
        run(&mut s, 120.0, 0.05);
        let (x, v) = (s.x, s.v);
        assert!(x > 0.2 && x < 0.8 && v < -5.0, "{x} {v}");
        s.go(1.0, COME);
        assert_eq!((s.x, s.v), (x, v));
        s.step(1.0 / 120.0);
        assert!((s.x - x).abs() < 0.12, "no jump: {x} to {}", s.x);
        run(&mut s, 120.0, 0.4);
        assert_eq!(s.x, 1.0);
        // The other way: it comes for 50 ms, then has to go.
        let mut s = Spring::new(0.0, COME, 0.002);
        s.target = 1.0;
        run(&mut s, 120.0, 0.05);
        s.go(0.0, LEAVE);
        run(&mut s, 120.0, 0.4);
        assert_eq!(s.x, 0.0);
    }

    #[test]
    fn settles_on_target() {
        let mut s = Spring::new(0.0, Feel(300.0, 0.7), 0.001);
        s.target = 1.0;
        run(&mut s, 120.0, 1.5);
        assert!(s.settled());
        assert_eq!(s.x, 1.0);
    }

    #[test]
    fn underdamped_overshoots_then_returns() {
        let mut s = Spring::new(0.0, Feel(300.0, 0.6), 0.001);
        s.target = 1.0;
        let mut max: f32 = 0.0;
        for _ in 0..240 {
            s.step(1.0 / 120.0);
            max = max.max(s.x);
        }
        assert!(max > 1.02 && max < 1.2, "overshoot {max}");
    }

    #[test]
    fn same_motion_at_any_frame_rate() {
        let (mut a, mut b) = (Spring::new(0.0, Feel(400.0, 0.8), 0.01), Spring::new(0.0, Feel(400.0, 0.8), 0.01));
        a.target = 100.0;
        b.target = 100.0;
        run(&mut a, 60.0, 0.1);
        run(&mut b, 120.0, 0.1);
        assert!((a.x - b.x).abs() < 0.5, "{} vs {}", a.x, b.x);
    }

    #[test]
    fn huge_frame_gap_stays_stable() {
        let mut s = Spring::new(0.0, Feel(500.0, 0.8), 0.01);
        s.target = 50.0;
        s.step(0.5);
        assert!(s.x.is_finite() && (s.x - 50.0).abs() < 5.0);
    }
}
