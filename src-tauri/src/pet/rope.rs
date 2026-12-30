//! The string that a second cat pulls while the volume changes. It is tied to the end of the pill: louder, and the cat hauls it in, one paw
//! after the other. Softer, and it is pulled along. No window code here.

use super::body::Pose;
use super::draw::*;
use super::toys::THREAD;
use std::f32::consts::{PI, TAU};

/// The way it stands: to the pill at its left, and a little to whoever looks.
pub const PULLS: f32 = -2.45;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rope {
    /// How it goes: 1 it hauls, -1 it is dragged, 0 it holds on. `to` is where that glides.
    pub haul: f32, pub to: f32,
    /// Seconds until it only holds on.
    pub work: f32,
    /// Where the paws are in their round, and how far the string has run through them.
    pub hands: f32,
    /// Where the string is tied, from the point between its feet, in units.
    pub end: (f32, f32),
    /// The sound is off: it has let go.
    pub free: bool,
}
impl Default for Rope { fn default() -> Self { Rope { haul: 0.0, to: 0.0, work: 0.0, hands: 0.0, end: (-46.0, 27.0), free: false } } }

impl Rope {
    /// One step of the volume: up, or down.
    pub fn tug(&mut self, up: bool) { (self.to, self.work, self.free) = (if up { 1.0 } else { -1.0 }, 0.30, false); }

    pub fn step(&mut self, dt: f32) {
        self.work -= dt;
        if self.work <= 0.0 || self.free { self.to = 0.0; }
        self.haul += (self.to - self.haul) * (1.0 - (-16.0 * dt).exp());
        self.hands += self.haul * 2.6 * dt;
    }

    /// Where one paw is: it takes the string far out, and brings it in. The other one is half a round behind.
    fn hand(&self, i: usize) -> [f32; 3] {
        let a = (self.hands + i as f32 * 0.5) * TAU;
        [14.0 + a.cos() * 5.0 - self.haul.max(0.0) * 4.0 + (-self.haul).max(0.0) * 4.0, if i == 0 { 2.6 } else { -2.6 }, 20.0 + a.sin() * 3.2]
    }

    pub fn pose(&self, p: &mut Pose, c: f32, hand: f32) {
        let (up, down) = (self.haul.max(0.0), (-self.haul).max(0.0));
        if self.free {
            // Both paws on its ears, as good as a cat can.
            *p = Pose { sway: hand * 0.6, ears: 1.0, eyes: 0.0, ..Pose::SIT };
            p.feet[0] = [8.0, 8.5, 34.0]; p.feet[1] = [8.0, -8.5, 34.0];
            return;
        }
        // On its hind legs, with its weight against the string.
        let push = (self.hands * TAU * 2.0).sin() * 1.2 * up;
        (p.hip_x, p.hip_z, p.hip_r) = (-4.0 - up * 1.0 + down * 2.0, 14.0 - up * 3.0 + down * 2.0, 9.6);
        (p.chest_x, p.chest_z) = (-3.0 - up * 12.0 + down * 11.0 + push * 1.6, 28.5 - up * 3.5 - down * 3.0);
        (p.head_x, p.head_z, p.pitch) = (4.5 - up * 2.0 + down * 3.0, 15.0, -0.16 * up + 0.05);
        p.tilt = (self.hands * TAU).sin() * 0.10 * up;
        (p.tail, p.curl, p.sway) = (0.10 + down * 0.6, 0.9, hand * 0.35);
        p.feet = [self.hand(0), self.hand(1), [7.0 + up * 5.0, 6.0, 0.0], [7.0 + up * 5.0, -6.0, 0.0]];
        p.ears = 0.45 * up;
        p.eyes = if up > 0.55 { 0.0 } else { 1.0 };
        p.mouth = down * 0.8;
        p.head_z += (c * 2.3).sin() * 0.3;
    }

    /// The string, from the pill over both paws, and what it has hauled in already.
    pub fn parts(&self, out: &mut Vec<Part>) {
        let paw = |i: u8| out.iter().rfind(|p| p.is == Is::Leg(i)).map_or(v(0.0, 20.0, 0.0), |p| p.b + v(0.0, 0.5, 2.5));
        let (a, b) = (paw(0), paw(1));
        let (first, last) = if a.x < b.x { (a, b) } else { (b, a) };
        let tied = v(self.end.0, self.end.1, first.z);
        let slack = 1.5 + (1.0 - self.haul.abs()) * 3.0 + if self.free { 14.0 } else { 0.0 };
        let mut line = vec![];
        let to = if self.free { v(self.end.0 + 12.0, 2.0, first.z) } else { first };
        for i in 0..=6 { let q = i as f32 / 6.0; line.push(mix3(tied, to, q) - v(0.0, (q * PI).sin() * slack, 0.0)); }
        // The rest falls from the paws, and lies in a small heap.
        let mut tail = vec![];
        if !self.free { tail.push(first); }
        let from = if self.free { to } else { last };
        let run = self.hands * 1.4;
        for i in 0..=9 {
            let q = i as f32 / 9.0;
            let foot = v(from.x + 5.0 + (q * 3.0 + run).sin() * 1.2, 2.0, 16.0);
            tail.push(if i < 5 { mix3(from, foot, q * 2.25) } else { let a = (q - 0.5) * 11.0 + run; foot + v(a.cos() * 5.0, a.sin() * 1.8 - 0.4, a.sin() * -3.0) });
        }
        for (n, l) in [line, tail].iter().enumerate() {
            for w in l.windows(2) { out.push(Part { a: w[0], b: w[1], ra: 1.05, rb: 1.05, is: Is::Toy(THREAD), run: 120 + n as u8, melt: 0.0, own: 0.0, ta: 0.0, tb: 0.0 }); }
        }
    }
}
