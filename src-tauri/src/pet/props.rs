//! What the cats have to do with the rest of Life OS, as things in the picture: the sun that rises with the brightness, the letter of a
//! message, the timer it sleeps on, and the print of its paw. No window code here.

use super::body::{Pose, rgb};
use super::draw::*;
use super::toys::{LEVEL, PILL};
use std::f32::consts::{PI, TAU};

const SUN: u8 = 20;
const RAY: u8 = 21;
const PAPER: u8 = 22;
const FOLD: u8 = 23;
const SEAL: u8 = 24;

/// The colour of a spot of these things. None: it is not one of them.
pub fn paint(k: u8, s: &Spot) -> Option<V3> {
    Some(match k {
        SUN => mix3(rgb(0xFFD04A), rgb(0xFF8A3C), 1.0 - s.t),
        RAY => mix3(rgb(0xFFC23C), rgb(0xFF7E36), 1.0 - s.t),
        PAPER => rgb(0xFFF8EA),
        FOLD => rgb(0xD9BE9A),
        SEAL => rgb(0xE8506E),
        _ => return None,
    })
}
fn dot(at: V3, r: f32, is: u8, run: u8, t: f32) -> Part { bar(at, at, r, is, run, t) }
fn bar(a: V3, b: V3, r: f32, is: u8, run: u8, t: f32) -> Part { Part { a, b, ra: r, rb: r, is: Is::Toy(is), run, melt: 0.0, own: 0.0, ta: t, tb: t } }

/// What it has with it.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Prop { #[default] None, Sun(Sun), Letter }

/// The brightness as a sun behind the end of the pill. `high`: how far up it is.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Sun { pub high: f32, pub to: f32, /// 1 it cheers, -1 it goes to sleep. `ends`: seconds until it only looks.
    pub joy: f32, pub way: f32, pub ends: f32, pub turn: f32 }
impl Sun {
    pub fn new(level: f32) -> Sun { Sun { high: level, to: level, joy: 0.0, way: 0.0, ends: 0.0, turn: 0.0 } }
    pub fn goes(&mut self, level: f32, up: bool) { (self.to, self.way, self.ends) = (level, if up { 1.0 } else { -1.0 }, if up { 0.5 } else { 1.2 }); }
    pub fn step(&mut self, dt: f32) {
        self.ends -= dt;
        if self.ends <= 0.0 { self.way = if self.high < 0.2 { -1.0 } else { 0.0 }; }
        self.high += (self.to - self.high) * (1.0 - (-14.0 * dt).exp());
        self.joy += (self.way - self.joy) * (1.0 - (-10.0 * dt).exp());
        self.turn += dt * (0.4 + self.joy.max(0.0) * 1.6);
    }
    /// Up on its hind legs with both paws to the sun, or its head sinks and it falls asleep.
    pub fn pose(&self, p: &mut Pose, c: f32, hand: f32) {
        let (up, down) = (self.joy.max(0.0), (-self.joy).max(0.0));
        let look = mix(-0.02, -0.30, self.high) * (1.0 - down);
        *p = Pose { sway: hand * 0.7, pitch: look, ..Pose::SIT };
        let hop = (c * 13.0).sin().abs();
        (p.hip_z, p.chest_z, p.lift) = (p.hip_z + up * 3.5, p.chest_z + up * 5.0, up * hop * 3.6);
        for (i, side) in [1.0f32, -1.0].into_iter().enumerate() {
            let wave = (c * 13.0 + i as f32 * PI).sin() * 2.0;
            let to = [14.0, side * 14.0, 35.0 + wave];
            for (k, to) in to.into_iter().enumerate() { p.feet[i][k] = mix(p.feet[i][k], to, up); }
        }
        p.mouth = up * 0.9;
        p.squash = 1.0 + up * (hop - 0.5) * 0.05;
        p.tail += up * 0.5;
        // Heavier and heavier.
        p.eyes = if down > 0.35 { 0.0 } else { 1.0 };
        p.pitch += down * (0.34 + (c * 1.8).sin() * 0.05);
        p.head_z -= down * 3.5; p.chest_z -= down * 3.0; p.tilt = down * 0.16 * hand; p.ears = down * 0.4;
    }
    pub fn parts(&self, end: (f32, f32), out: &mut Vec<Part>) {
        let r = 8.4;
        let at = v(end.0 - 5.0, end.1 - 6.0 + self.high * 52.0, -26.0);
        // Near the ground it is red, high up it is gold.
        let gold = smooth(0.0, 0.6, self.high);
        for i in 0..8 {
            let a = i as f32 * TAU / 8.0 + self.turn;
            let (s, c) = a.sin_cos();
            let far = r + 3.4 + (self.turn * 5.0 + i as f32 * 2.0).sin() * 0.4 + self.joy.max(0.0) * 1.2;
            out.push(bar(at + v(c * far, s * far, 0.0), at + v(c * (far + 2.6), s * (far + 2.6), 0.0), 1.3, RAY, 180 + i, gold));
        }
        out.push(dot(at, r, SUN, 190, gold));
    }
}

/// A letter in its mouth. `at`: the place of the mouth in the picture, `lean`: how the head is tilted.
pub fn letter(at: V3, lean: f32, out: &mut Vec<Part>) {
    let (s, c) = lean.sin_cos();
    let q = |x: f32, y: f32, z: f32| at + v(x * c - y * s, x * s + y * c - 5.2, 6.0 + z);
    for (i, y) in [-3.4, -1.2, 1.2, 3.4].into_iter().enumerate() { out.push(bar(q(-7.2, y, 0.0), q(7.2, y, 0.0), 1.8, PAPER, 195, i as f32)); }
    for side in [1.0f32, -1.0] { out.push(bar(q(side * 7.4, 4.0, 2.0), q(0.0, -0.8, 2.0), 0.5, FOLD, 196, 0.0)); }
    out.push(dot(q(0.0, -0.4, 4.0), 1.9, SEAL, 197, 0.0));
}

/// The timer lies on the ground, and it lies on the timer: a pill that empties. `show`: how much of it is there, `left`: how much of the time.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Timer { pub show: f32, pub left: f32 }
/// How high its back is, in units.
pub const TIMER: f32 = 13.0;
impl Timer {
    pub fn parts(&self, out: &mut Vec<Part>) {
        let k = self.show;
        if k < 0.06 { return; }
        let y = -TIMER * k + 4.0 * k;
        let half = 27.0 * k;
        out.push(bar(v(-half, y, -8.0), v(half, y, -8.0), 7.4 * k, PILL, 200, 0.0));
        out.push(bar(v(-half + 1.0, y - 0.6, 22.0), v(-half + 1.0 + (half * 2.0 - 2.0) * self.left.clamp(0.0, 1.0), y - 0.6, 22.0), 2.0 * k, LEVEL, 201, 0.0));
    }
}

/// The print of a paw. `age` 0 to 1.
pub fn print(age: f32, (x, y): (f32, f32), size: f32, out: &mut Vec<Mark>) {
    let k = smooth(0.0, 0.10, age) * (1.0 + 0.18 * (1.0 - smooth(0.08, 0.24, age)));
    if k > 0.0 { out.push(Mark { kind: MarkIs::Paw, x, y, size: size * k, alpha: 1.0 - smooth(0.45, 1.0, age), rgb: rgb(0xF27A8E) }); }
}
