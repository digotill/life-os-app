//! What the pet plays with when the mouse lies still: a ball of yarn, a mouse, a fish, feathers on a string and a butterfly. Each moves by itself, and the pet with it.

use super::body::{Pose, rgb};
use super::draw::*;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind { Yarn, Mouse, Fish, Feather, Butterfly }
impl Kind { pub const ALL: [Kind; 5] = [Kind::Yarn, Kind::Mouse, Kind::Fish, Kind::Feather, Kind::Butterfly]; }
/// Their ids and names, in the order of `Kind::ALL`.
pub const NAMES: [(&str, &str); 5] = [("yarn", "Ball of yarn"), ("mouse", "Toy mouse"), ("fish", "Fish"), ("feather", "Feathers"), ("butterfly", "Butterfly")];

/// Where it is on the ground before the pet, which way it points, how far it has rolled or beaten its wings, and how big it is now.
#[derive(Clone, Copy, Debug)]
pub struct Toy { pub kind: Kind, pub at: V3, pub way: f32, pub turn: f32, pub show: f32 }

pub const BELL: u8 = 99;
const YARN: u8 = 0;
pub const THREAD: u8 = 1;
const GREY: u8 = 2;
const PINK: u8 = 3;
const FACE: u8 = 4;
const SCALES: u8 = 5;
const FIN: u8 = 6;
const WING: u8 = 7;
const STICK: u8 = 8;
const GOLD: u8 = 9;
const PLUME: u8 = 10;
/// The pill and its level, for the small films.
pub const PILL: u8 = 13;
pub const LEVEL: u8 = 14;

/// The fish: first it lies before it, then the pet falls on its back and hugs it.
fn hugs(t: f32) -> bool { t.rem_euclid(8.0) > 2.6 }

impl Toy {
    pub fn new(kind: Kind) -> Toy { let mut t = Toy { kind, at: v(22.0, 0.0, 0.0), way: 0.0, turn: 0.0, show: 0.0 }; t.go(0.0); t }

    /// Where it is after `t` seconds of play.
    pub fn go(&mut self, t: f32) {
        let was = self.at;
        match self.kind {
            Kind::Yarn => { self.at = v(22.0 + (t * 2.6).sin() * 2.4, (t * 1.3).sin() * 6.0, 0.0); self.turn += (self.at.y - was.y) / 6.5; }
            Kind::Mouse => {
                // It runs a little and stops a little, around the pet.
                let run = t * 0.9 + (t * 1.8).sin() * 0.5;
                let a = run.sin() * 0.45;
                self.at = v(26.0 * a.cos(), 26.0 * a.sin(), 0.0);
                let step = self.at - was;
                if step.len() > 0.02 { let to = step.y.atan2(step.x); self.way += ((to - self.way + PI).rem_euclid(TAU) - PI) * 0.25; }
                self.turn = t;
            }
            Kind::Fish if hugs(t) => { let to = v(6.0, 0.0, 31.0 + (t * 14.0).sin() * 0.8); self.at = mix3(self.at, to, 0.2); self.way = 0.25 + (t * 5.0).sin() * 0.12; self.turn = (t * 14.0).sin() * 0.7; }
            Kind::Feather => { self.at = v(21.0 + (t * 1.5).sin() * 3.0, (t * 1.9).sin() * 9.0, 25.0 + (t * 3.1).sin() * 6.0 + (t * 1.3).cos() * 3.0); self.way = (t * 2.3).sin() * 0.7; self.turn = t; }
            Kind::Fish => { self.at = v(26.0, (t * 0.8).sin() * 1.5, 0.0); self.way = 1.35 + (t * 0.8).sin() * 0.12; self.turn = (t * 9.0).sin() * (0.5 + 0.5 * (t * 1.7).sin()).powi(2); }
            Kind::Butterfly => { self.at = v(27.0 + (t * 1.3).sin() * 4.0, (t * 0.9).sin() * 17.0, 40.0 + (t * 2.1).sin() * 6.0 + (t * 0.7).cos() * 5.0); self.way = 0.9 + (t * 0.9).cos() * 0.8; self.turn = t; }
        }
    }

    /// The pet looks at it, and now and then a paw goes out.
    pub fn with(&self, p: &mut Pose, t: f32, hand: f32) {
        p.yaw = self.at.y.atan2(self.at.x).clamp(-0.6, 0.6);
        p.head_y = self.at.y * 0.12;
        p.pitch = 0.16;
        p.tilt = (t * 1.9).sin() * 0.06;
        let paw = usize::from(self.at.y < 0.0);
        let bat = |every: f32, long: f32| { let q = t.rem_euclid(every); if q < long { (q / long * PI).sin() } else { 0.0 } };
        let reach = |p: &mut Pose, i: usize, to: V3, k: f32| { let f = &mut p.feet[i]; for (x, y) in f.iter_mut().zip([to.x, to.y, to.z]) { *x = mix(*x, y, k); } };
        match self.kind {
            Kind::Yarn => { let k = bat(0.85, 0.5); reach(p, paw, v(self.at.x - 5.0, self.at.y, 5.0 + 4.0 * k), k); p.chest_x += k * 1.6; p.head_z -= k * 1.5; }
            Kind::Mouse => {
                // Low and still, and then both paws at once.
                let k = bat(2.7, 0.55);
                p.chest_z -= 5.0; p.head_x += 2.0; p.hip_z += 1.5; p.ears = 0.15;
                for (i, side) in [2.6f32, -2.6].into_iter().enumerate() { reach(p, i, v(self.at.x - 4.0, self.at.y + side, 6.0 * k), k); }
                p.lift += k * 2.5; p.chest_x += k * 4.0; p.squash = 1.0 + k * 0.05;
                if t.rem_euclid(2.7) > 2.0 { p.hip_y += (t * 26.0).sin() * 1.0; } // it wiggles before it jumps
            }
            Kind::Fish if hugs(t) => {
                let k = (t * 14.0).sin();
                *p = Pose { sway: p.sway, eyes: 0.0, ..Pose::STAND };
                (p.roll, p.lift, p.hip_z, p.chest_z, p.head_x, p.head_z, p.tail, p.curl, p.pitch) = (hand * PI * 0.86, -8.5, 20.0, 20.0, 14.0, -5.0, 0.0, 0.2, 1.0);
                p.feet = [[8.5, 4.5, 6.5], [8.5, -4.5, 6.5], [-6.0 + k * 2.5, 4.5, 5.0 + k], [-6.0 - k * 2.5, -4.5, 5.0 - k]];
            }
            Kind::Feather => { let k = bat(1.1, 0.6); p.pitch = -0.22; p.chest_z += 1.5; reach(p, paw, v(self.at.x - 3.0, self.at.y * 0.8, self.at.z - 4.0), k); if t.rem_euclid(3.3) < 0.7 { reach(p, 1 - paw, v(self.at.x - 3.0, self.at.y * 0.5, self.at.z - 5.0), k); p.lift += k * 4.0; } p.squash = 1.0 + k * 0.04; }
            Kind::Fish => {
                p.chest_z -= 7.0; p.chest_x += 3.0; p.head_z -= 5.0; p.head_x += 2.0; p.pitch = 0.30;
                let k = (t * 7.0).sin();
                p.feet[0] = [19.0 + k, 6.0, 2.5 + k.max(0.0) * 2.0]; p.feet[1] = [19.0 - k, -6.0, 2.5 + (-k).max(0.0) * 2.0];
                if (t * 0.6).fract() < 0.55 { p.eyes = 0.0; }
            }
            Kind::Butterfly => { let k = bat(1.5, 0.7); p.pitch = -0.30; p.head_z += 1.0; reach(p, paw, v(self.at.x - 4.0, self.at.y * 0.7, self.at.z - 6.0), k); p.chest_z += k * 2.0; p.squash = 1.0 + k * 0.03; }
        }
    }

    /// Its shapes, on the ground of the pet.
    pub fn parts(&self, ground: &Frame, out: &mut Vec<Part>) {
        let k = self.show.clamp(0.0, 1.1);
        if k < 0.05 { return; }
        let here = Frame { at: ground.out(self.at), ..ground.turned(self.way, 0.0, 0.0) };
        let mut run = 100u8;
        let mut put = |new: bool, is: u8, a: V3, b: V3, ra: f32, rb: f32, melt: f32, t: f32| {
            run += new as u8;
            out.push(Part { a: here.out(a * k), b: here.out(b * k), ra: ra * k, rb: rb * k, is: Is::Toy(is), run, melt, own: 0.0, ta: t, tb: t });
        };
        match self.kind {
            Kind::Yarn => {
                // A loose end lies behind it.
                let mut last = v(0.0, 2.0, 1.2);
                for i in 1..=7 { let q = i as f32; let next = v(-0.4 * q + (q * 1.3 + self.turn).sin() * 1.3, 2.0 + q * 1.9, 1.0); put(i == 1, THREAD, last, next, 0.95, 0.95, 0.0, 0.0); last = next; }
                put(true, YARN, v(0.0, 0.0, 6.0), v(0.0, 0.01, 6.0), 6.2, 6.2, 0.0, self.turn);
            }
            Kind::Mouse => {
                let mut last = v(-6.0, 0.0, 2.6);
                for i in 1..=6 { let q = i as f32; let next = v(-6.0 - q * 1.9, (self.turn * 9.0 - q * 0.9).sin() * 0.42 * q, 2.0); put(i == 1, PINK, last, next, 0.8, 0.7, 0.0, 0.0); last = next; }
                put(true, GREY, v(-2.6, 0.0, 4.0), v(4.6, 0.0, 3.2), 4.6, 2.3, 0.0, 0.0);
                for side in [2.7, -2.7] { put(true, GREY, v(1.4, side, 7.0), v(1.0, side, 7.2), 2.1, 2.1, 1.0, 0.0); put(true, PINK, v(2.4, side * 1.04, 7.1), v(2.4, side * 1.04, 7.1), 1.15, 1.15, 0.0, 0.0); }
                // The key that winds it up.
                put(true, GOLD, v(-1.6, 0.0, 8.2), v(-1.6, 0.0, 11.0), 0.7, 0.7, 0.0, 0.0);
                for side in [1.9f32, -1.9] { let a = self.turn * 9.0; put(true, GOLD, v(-1.6 + side * a.cos(), side * a.sin(), 12.0), v(-1.6 + side * a.cos(), side * a.sin(), 12.6), 1.5, 1.5, 0.0, 0.0); }
                put(true, PINK, v(7.2, 0.0, 3.4), v(7.2, 0.0, 3.4), 0.95, 0.95, 0.0, 0.0);
                for side in [1.7, -1.7] { put(true, FACE, v(5.0, side, 4.8), v(5.0, side, 4.8), 0.72, 0.72, 0.0, 0.0); }
            }
            Kind::Fish => {
                let s = self.turn * 2.2;
                put(true, FIN, v(-5.5, s * 0.6, 3.4), v(-10.5, s + 2.9, 3.8), 1.2, 2.3, 2.0, 0.0);
                put(true, FIN, v(-5.5, s * 0.6, 3.4), v(-10.5, s - 2.9, 3.0), 1.2, 2.3, 2.0, 0.0);
                put(true, SCALES, v(-5.0, s * 0.5, 3.6), v(0.8, 0.0, 4.2), 1.8, 4.4, 1.5, 0.0);
                put(false, SCALES, v(0.8, 0.0, 4.2), v(4.6, -s * 0.2, 4.0), 4.4, 3.0, 1.5, 0.0);
                for side in [2.6, -2.6] { put(true, FACE, v(4.6, side, 5.8), v(4.6, side, 5.8), 0.85, 0.85, 0.0, 0.0); }
            }
            Kind::Feather => {
                let mut last = v(0.0, 0.0, 1.0);
                for i in 1..=8 { let q = i as f32 / 8.0; let next = v(-q * 5.0, -self.at.y * q * q * 0.9, 1.0 + q * 52.0); put(i == 1, STICK, last, next, 0.42, 0.42, 0.0, 0.0); last = next; }
                for (i, lean) in [-0.75f32, 0.0, 0.75].into_iter().enumerate() {
                    let a = lean + (self.turn * 7.0 + i as f32).sin() * 0.16;
                    let end = |r: f32| v(0.6 * (1.0 - lean.abs()), a.sin() * r, -a.cos() * r);
                    put(true, PLUME + i as u8, end(1.0), end(7.0), 1.1, 3.1, 0.0, 0.0);
                    put(false, PLUME + i as u8, end(7.0), end(13.0), 3.1, 0.8, 0.0, 1.0);
                }
                put(true, STICK, v(0.8, 0.0, 0.2), v(0.8, 0.0, 0.6), 1.5, 1.5, 0.0, 0.0);
            }
            Kind::Butterfly => {
                let up = (self.turn * 15.0).sin() * 0.75 + 0.35;
                for side in [1.0f32, -1.0] {
                    let w = |x: f32, r: f32| v(x, side * r * up.cos(), r * up.sin());
                    put(true, WING, w(0.6, 1.0), w(3.6, 6.6), 1.0, 3.5, 1.2, 0.0);
                    put(true, WING, w(-0.6, 1.0), w(-3.2, 5.2), 1.0, 2.7, 1.2, 1.0);
                }
                put(true, STICK, v(-3.0, 0.0, -0.4), v(3.4, 0.0, 0.4), 0.8, 1.1, 0.0, 0.0);
            }
        }
    }
}

/// The colour of a spot of a toy.
pub fn paint(k: u8, s: &Spot) -> V3 {
    if let Some(c) = super::props::paint(k, s) { return c; }
    match k {
        YARN => {
            // Threads wound in two directions, which turn with the ball.
            let (y, z) = (s.n.y * s.t.cos() + s.n.z * s.t.sin(), s.n.z * s.t.cos() - s.n.y * s.t.sin());
            let thread = if z > s.n.x * 0.4 { s.n.x * 3.4 + y * 1.6 } else { y * 3.4 - s.n.x * 1.4 };
            mix3(rgb(0xE25573), rgb(0xF6A3B4), smooth(0.34, 0.44, ((thread).fract().abs() - 0.5).abs()))
        }
        THREAD => rgb(0xE25573),
        GREY => rgb(0xA9AEBB),
        PINK => rgb(0xF29AA8),
        FACE => rgb(0x2A2228),
        GOLD => rgb(0xF0B93A),
        10 => rgb(0x2FA79B),
        11 => rgb(0xE8517F),
        12 => rgb(0xF6A63C),
        SCALES => mix3(rgb(0x4FB4DE), rgb(0xD9F1FA), smooth(0.28, 0.40, s.side)),
        FIN => rgb(0x3A93BD),
        PILL => rgb(0x4A1624),
        LEVEL => rgb(0xFFF6EE),
        WING => mix3(rgb(if s.t > 0.5 { 0x5B8DEF } else { 0x7FB0FF }), rgb(0xDCEBFF), smooth(0.45, 0.25, (s.side * s.side + 0.1).sqrt())),
        _ => rgb(0x4B3A36),
    }
}
