//! How the pet moves: what it is doing now, and the pose that belongs to this moment. The pose is only a wish; springs carry the body there,
//! so one move flows into the next and nothing ever jumps. No window code here.

use super::body::{Kind, Pose, TAIL};
use super::props::{Prop, Timer};
use super::rope::Rope;
use super::toys::{Kind as Plaything, Toy};
use super::draw::{Frame, Mark, MarkIs, mix, smooth, v};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act { Idle, Walk, Run, Sit, Think, Sleep, Wake, TapLeft, TapRight, TapBoth, Drag, Dizzy, Purr, Stretch, Roll, Play, Pull, Sun, Knead, Dance, Joy, Yawn, Post }
impl Act {
    /// How long it takes. None: as long as it is asked for.
    pub fn lasts(self) -> Option<f32> {
        Some(match self { Act::TapLeft | Act::TapRight => 0.46, Act::TapBoth => 0.56, Act::Wake => 1.0, Act::Stretch => 1.7, Act::Purr => 2.6, Act::Dizzy => 3.0, Act::Joy => 1.7, Act::Yawn => 3.4, Act::Post => 4.2, _ => return None })
    }
}

/// What he can switch off, one by one: its id, its name, when it comes, and the moves that belong to it. The place in this list is what the pet is told,
/// the settings keep the ids. The first ones are at the pill, then those that go with his day (`DAY`), then those with the mouse (`HAND`).
pub const MOVES: [(&str, &str, &str, &[Act]); 23] = [
    ("talk", "On the pill", "You dictate", &[]),
    ("volume", "Pull a string", "The volume changes", &[Act::Pull]),
    ("sun", "Raise the sun", "Brightness changes", &[Act::Sun]),
    ("letter", "Carry post", "A message comes", &[Act::Post]),
    ("timer", "Timer nap", "A focus session runs", &[]),
    ("study", "Walk below", "A focus session runs", &[]),
    ("knead", "Knead", "You type", &[Act::Knead]),
    ("dance", "Dance", "Music plays", &[Act::Dance]),
    ("tired", "Get tired", "Battery under 20%", &[]),
    ("joy", "Jump for joy", "You plug it in", &[Act::Joy]),
    ("hour", "Big stretch", "Each hour you sit", &[Act::Yawn]),
    ("sit", "Sit", "The mouse rests", &[Act::Sit]),
    ("play", "Play", "A little later", &[Act::Play]),
    ("stretch", "Stretch", "Between two games", &[Act::Stretch]),
    ("sleep", "Sleep", "You stay away", &[Act::Sleep]),
    ("tap", "Tap", "You click", &[Act::TapLeft, Act::TapRight]),
    ("print", "Paw print", "You click", &[]),
    ("clap", "Both paws", "You double-click", &[Act::TapBoth]),
    ("hang", "Pull", "You hold and drag", &[Act::Drag]),
    ("roll", "Roll", "You scroll", &[Act::Roll]),
    ("purr", "Purr", "You wiggle it", &[Act::Purr]),
    ("dizzy", "Get dizzy", "You shake it hard", &[Act::Dizzy]),
    ("think", "Wait", "Windows is busy", &[Act::Think]),
];
/// Where the second and the third part of that list begin.
pub const DAY: usize = 5;
pub const HAND: usize = 11;
/// How long it stands still before it does something by itself.
pub const PACES: [(&str, &str, f32); 3] = [("calm", "Calm", 2.0), ("normal", "Normal", 1.0), ("lively", "Lively", 0.5)];

/// What he likes it to do. `off`: a bit for each of MOVES, `toys` for each toy, both for what is switched off. `pace`: a line of PACES.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Likes { pub off: u32, pub toys: u32, pub pace: usize }
impl Default for Likes { fn default() -> Self { Likes { off: 0, toys: 0, pace: 1 } } }
impl Likes {
    pub fn does(&self, act: Act) -> bool { !MOVES.iter().enumerate().any(|(i, m)| self.off >> i & 1 == 1 && m.3.contains(&act)) && (act != Act::Play || Plaything::ALL.iter().any(|k| self.has(*k))) }
    /// This one of MOVES, by its id.
    pub fn on(&self, id: &str) -> bool { MOVES.iter().position(|m| m.0 == id).is_none_or(|i| self.off >> i & 1 == 0) }
    pub fn has(&self, toy: Plaything) -> bool { self.toys >> toy as u32 & 1 == 0 }
}

pub struct Life {
    pub act: Act, pub t: f32, pub clock: f32,
    pub pose: Pose, speed: Pose,
    /// Which way it looks: 0 to the right, against the clock.
    pub heading: f32,
    turning: f32,
    /// Steps in a second, and where in the step it is.
    pub gait: f32, step: f32,
    /// The mouse button is still down: the paw stays.
    pub held: bool,
    /// Where the eyes look, -1 to 1.
    pub look: (f32, f32),
    pub tumble: f32, pub spin: f32,
    /// What it plays with. It pops up, and shrinks away when the play ends.
    pub toy: Option<Toy>, played: usize,
    /// How loud he talks while it stands on the pill, and the string of the one that pulls.
    pub voice: f32, pub rope: Rope,
    pub likes: Likes,
    /// What the second one has with it, and the timer the first one sleeps on.
    pub prop: Prop, pub timer: Timer,
    /// What it is: a puppy wags in another way than a cat.
    pub kind: Kind,
    /// The battery is nearly empty.
    pub tired: bool,
    /// Seconds since each paw pressed a key, and which one is next.
    keys: [f32; 2], next: usize,
    pub beat: Beat,
    /// How far it looks up (under 0) or down from where it sits, and how far it does now.
    pub gaze: f32, eyes_at: f32,
    tail: [[f32; 2]; TAIL], tail_speed: [[f32; 2]; TAIL],
    blink: f32, twitch: f32, flick: f32, seed: u32,
}

/// The time of a song: where in it, in beats, and how long one is. It listens for loud moments, and goes on by itself between them.
#[derive(Clone, Copy, Debug)]
pub struct Beat { at: f32, long: f32, last: f32, mean: f32, was: f32 }
impl Default for Beat { fn default() -> Self { Beat { at: 0.0, long: 0.52, last: 0.0, mean: 0.0, was: 0.0 } } }
impl Beat {
    #[cfg(test)]
    pub fn long(&self) -> f32 { self.long }
    /// `loud`: how loud the speakers are now, 0 to 1.
    pub fn step(&mut self, dt: f32, loud: f32) {
        self.at += dt / self.long;
        self.last += dt;
        let jump = loud > self.mean * 1.22 + 0.012 && self.was <= self.mean * 1.22 + 0.012;
        self.was = loud;
        self.mean += (loud - self.mean) * (1.0 - (-4.0 * dt).exp());
        if !jump || self.last < 0.24 { return; }
        // Half and double times are the same dance.
        let mut long = self.last;
        self.last = 0.0;
        while long > 0.80 { long *= 0.5; }
        if long < 0.40 { long *= 2.0; }
        if (0.40..=0.80).contains(&long) { self.long += (long - self.long) * 0.12; }
        let off = self.at - self.at.round();
        self.at -= off * 0.35;
    }
}

impl Default for Life { fn default() -> Self { Life::new() } }
impl Life {
    pub fn new() -> Life {
        Life { act: Act::Idle, t: 0.0, clock: 0.0, pose: Pose::STAND, speed: Pose::still(), heading: -2.3, turning: 0.0, gait: 1.6, step: 0.0, held: false, look: (0.0, 0.0), tumble: 0.0, spin: 9.0, toy: None, played: 0, voice: 0.0, rope: Rope::default(), likes: Likes::default(), prop: Prop::None, timer: Timer::default(), kind: Kind::Cat, tired: false, keys: [9.0; 2], next: 0, beat: Beat::default(), gaze: 0.0, eyes_at: 0.0,
            tail: [[0.0; 2]; TAIL], tail_speed: [[0.0; 2]; TAIL], blink: 2.0, twitch: 3.0, flick: 4.0, seed: 7 }
    }
    pub fn chance(&mut self, from: f32, to: f32) -> f32 {
        self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        mix(from, to, (self.seed >> 8) as f32 / (1u32 << 24) as f32)
    }
    /// He pressed a key: one paw, and then the other. Which key it was nobody here knows.
    pub fn key(&mut self) { self.keys[self.next] = 0.0; self.next = 1 - self.next; }
    pub fn done(&self) -> bool { self.act.lasts().is_some_and(|d| self.t >= d) }

    pub fn play(&mut self, act: Act) {
        if act == self.act && act.lasts().is_none() { return; }
        // A small squeeze or stretch at the change makes it soft.
        self.speed.squash += match (self.act, act) { (_, Act::Sit | Act::Sleep) | (Act::Run | Act::Roll, _) => -1.3, (_, Act::TapBoth) => 1.8, (_, Act::Purr | Act::Stretch | Act::Wake) => 0.9, _ => 0.0 };
        if self.act == Act::Roll { self.pose.flip = (self.pose.flip + PI).rem_euclid(TAU) - PI; self.speed.flip = 0.0; }
        if act == Act::Roll { self.tumble = 0.0; }
        // Always a surprise, and never the same one twice in a row.
        if act == Act::Play {
            let mut left: Vec<usize> = (0..Plaything::ALL.len()).filter(|i| self.likes.has(Plaything::ALL[*i])).collect();
            if left.len() > 1 { left.retain(|i| *i != self.played); }
            if !left.is_empty() {
                self.played = left[self.chance(0.0, left.len() as f32 - 0.01) as usize];
                self.toy = Some(Toy::new(Plaything::ALL[self.played]));
            }
        }
        self.act = act;
        self.t = 0.0;
    }
    /// Turns towards a direction, the short way.
    pub fn face(&mut self, to: f32, dt: f32, quick: f32) {
        let off = (to - self.heading + PI).rem_euclid(TAU) - PI;
        let k = 1.0 - (-quick * dt).exp();
        self.turning = mix(self.turning, off * k / dt.max(1e-3), 0.3);
        self.heading = (self.heading + off * k + PI).rem_euclid(TAU) - PI;
    }
    /// The heading with the turns that belong to a move.
    pub fn seen(&self) -> f32 {
        self.heading + match self.act { Act::Purr => smooth(0.1, 2.3, self.t) * TAU, Act::Dizzy => smooth(0.0, 0.95, self.t) * 2.0 * TAU, Act::Joy => smooth(0.15, 1.35, self.t) * 2.0 * TAU, _ => 0.0 }
    }

    pub fn step(&mut self, dt: f32) {
        let dt = dt.min(0.05);
        self.clock += dt;
        let tap = matches!(self.act, Act::TapLeft | Act::TapRight | Act::TapBoth);
        if !(self.held && tap && self.t > 0.2) { self.t += dt; }
        self.step = (self.step + self.gait * dt).fract();
        if self.act == Act::Roll { self.tumble += self.spin * dt; }
        if self.clock > self.blink + 0.13 { self.blink = self.clock + self.chance(1.6, 4.8); }
        if self.clock > self.twitch + 0.16 { self.twitch = self.clock + self.chance(2.2, 6.0); }
        if self.clock > self.flick + 0.5 { self.flick = self.clock + self.chance(2.5, 6.5); }
        if let Some(toy) = &mut self.toy {
            if self.act == Act::Play { toy.go(self.t); }
            toy.show += ((self.act == Act::Play) as u8 as f32 - toy.show) * (1.0 - (-dt * if self.act == Act::Play { 9.0 } else { 16.0 }).exp());
            if self.act != Act::Play && toy.show < 0.03 { self.toy = None; }
        }
        if self.act == Act::Pull { self.rope.step(dt); }
        if let Prop::Sun(s) = &mut self.prop { s.step(dt); }
        for k in &mut self.keys { *k += dt; }
        self.eyes_at += (self.gaze - self.eyes_at) * (1.0 - (-5.0 * dt).exp());
        let want = self.wish();
        let pace = match self.act { Act::TapLeft | Act::TapRight | Act::TapBoth => 44.0, Act::Walk | Act::Run | Act::Drag | Act::Roll => 32.0, Act::Sit | Act::Sleep | Act::Think => 11.0, Act::Play | Act::Pull | Act::Dance => 24.0, Act::Knead => 40.0, Act::Sun => 20.0, _ => 17.0 };
        self.pose.spring(&mut self.speed, &want, pace, dt);
        if self.act == Act::Roll { self.pose.flip = self.tumble; self.speed.flip = 0.0; }
        self.pose.squash = self.pose.squash.clamp(0.82, 1.16);
        self.pose.eyes = self.pose.eyes.clamp(0.0, 1.0);
        self.pose.ears = self.pose.ears.clamp(-0.1, 1.0);
        self.tail(dt);
    }

    /// The tail is a soft chain: only its root is moved, and each next piece follows the one before, a little late.
    fn tail(&mut self, dt: f32) {
        let c = self.clock;
        let flick = { let q = (c - self.flick) / 0.5; if (0.0..1.0).contains(&q) { (q * TAU).sin() * (1.0 - q) } else { 0.0 } };
        let w = self.step * TAU;
        // Slow and never the same twice: two waves that do not fit each other.
        let (side, up) = match self.act {
            Act::Walk => (w.sin() * 0.15, (w * 2.0).cos() * 0.05),
            Act::Run => ((w * 0.5).sin() * 0.10, w.cos() * 0.16),
            Act::Sleep => ((c * 0.7).sin() * 0.07, 0.0),
            // A puppy is glad all the time, in short bursts. A fox and a panda sweep the ground, slow and wide.
            Act::Idle | Act::Sit | Act::Think | Act::Purr if self.kind == Kind::Dog => ((c * 13.0).sin() * (0.12 + 0.26 * smooth(-0.2, 0.5, (c * 0.9).sin())), 0.0),
            Act::Idle | Act::Sit | Act::Think if matches!(self.kind, Kind::Fox | Kind::Panda) => ((c * 1.7).sin() * 0.22 + (c * 0.5).sin() * 0.06, (c * 1.1).sin() * 0.05),
            Act::Sit | Act::Think => ((c * 2.1).sin() * 0.15 + (c * 0.6).sin() * 0.06, (c * 1.25 + 0.8).sin().max(0.0) * 0.07),
            Act::Play => ((c * 5.2).sin() * 0.34, 0.0),
            Act::Purr => ((c * 6.0).sin() * 0.12, 0.0),
            Act::Dance => ((self.beat.at * PI).sin() * 0.36, 0.0),
            Act::Joy => ((c * 11.0).sin() * 0.25, 0.0),
            Act::Roll | Act::Dizzy => (0.0, 0.0),
            _ => ((c * 2.7).sin() * (0.12 + 0.05 * (c * 0.41).sin()) + (c * 0.8).sin() * 0.05, (c * 1.9).sin() * 0.055),
        };
        let root = [side - (self.turning * 0.10).clamp(-0.7, 0.7), up];
        let n = (dt * 240.0).ceil().max(1.0);
        let h = dt / n;
        for _ in 0..n as usize {
            let mut before = root;
            for i in 0..TAIL {
                let far = i as f32 / (TAIL - 1) as f32;
                // Stiff at the root, loose at the tip: the wave runs outwards and grows.
                let (stiff, calm) = (mix(20.0, 11.5, far), mix(0.9, 0.44, far));
                for k in 0..2 {
                    let to = before[k] * 1.20 + if k == 0 && far > 0.55 { flick * 0.22 } else { 0.0 };
                    let u = &mut self.tail_speed[i][k];
                    *u = (*u + stiff * stiff * h * (to - self.tail[i][k])) / (1.0 + 2.0 * calm * stiff * h);
                    self.tail[i][k] = (self.tail[i][k] + *u * h).clamp(-1.5, 1.5);
                }
                before = self.tail[i];
            }
        }
        self.pose.bend = self.tail;
    }

    fn wish(&self) -> Pose {
        let (c, t) = (self.clock, self.t);
        let breath = (c * 2.3).sin();
        // Which side of it is turned to whoever looks.
        let hand = if self.heading.cos() <= 0.0 { 1.0 } else { -1.0 };
        let off = (-FRAC_PI_2 - self.heading + PI).rem_euclid(TAU) - PI;
        let mut p = Pose::STAND;
        // A foot on its way: on the ground it goes back evenly, in the air it swings forward in a bow.
        let stride = |q: f32, long: f32, high: f32| { let q = q.rem_euclid(1.0); if q < 0.56 { [long * (1.0 - 2.0 * q / 0.56), 0.0] } else { let s = (q - 0.56) / 0.44; [long * (2.0 * smooth(0.0, 1.0, s) - 1.0), high * (s * PI).sin()] } };
        let walk = |p: &mut Pose, long: f32, high: f32| {
            for (i, at) in [0.0, 0.5, 0.56, 0.06].into_iter().enumerate() { let s = stride(self.step + at, long, high); p.feet[i][0] += s[0]; p.feet[i][2] += s[1]; }
            let w = self.step * TAU;
            let bob = (w * 2.0).sin();
            p.hip_z += bob * 1.0; p.chest_z -= bob * 0.6; p.head_x += (w * 2.0 + 0.7).sin() * 0.5;
            p.hip_y = w.sin() * 0.9; p.tilt = w.sin() * 0.05; p.squash = 1.0 + (w * 2.0 + 0.5).sin() * 0.018;
        };
        let bow = |p: &mut Pose| { let b = Pose::BOW; (p.hip_x, p.hip_z, p.chest_x, p.chest_z, p.head_x, p.head_z, p.pitch, p.tail, p.curl, p.feet) = (b.hip_x, b.hip_z, b.chest_x, b.chest_z, b.head_x, b.head_z, b.pitch, b.tail, b.curl, b.feet); };
        let nap = |p: &mut Pose| { *p = Pose { eyes: p.eyes, ..Pose::SLEEP }; p.sway *= hand; p.yaw = (off * 0.4).clamp(-0.4, 0.4); let b = (c * 1.5).sin(); p.hip_z += b * 0.35; p.hip_r += b * 0.35; p.head_z += b * 0.2; };
        match self.act {
            Act::Idle | Act::Purr | Act::TapLeft | Act::TapRight | Act::TapBoth => { p.head_z += breath * 0.35; p.chest_z += breath * 0.25; p.yaw = (off * 0.4).clamp(-0.3, 0.3); p.sway = hand * 0.20; p.curl = 0.42 + (c * 1.35).sin() * 0.16; }
            Act::Walk => walk(&mut p, 6.0, 4.6),
            Act::Run => {
                let w = self.step * TAU;
                let (s, k) = w.sin_cos();
                (p.hip_x, p.hip_z, p.chest_x, p.chest_z, p.head_x, p.head_z) = (-10.5 - s * 2.0, 18.0 + k * 2.2, 6.5 + s * 2.0, 18.0 - k * 1.8, 9.0, 14.5);
                p.lift = s.max(0.0) * 4.0;
                for (i, lag) in [0.0, 0.5, 0.0, 0.45].into_iter().enumerate() {
                    let (s, k) = (w - lag).sin_cos();
                    let way = if i < 2 { 1.0 } else { -1.0 };
                    p.feet[i][0] += way * s * 9.5; p.feet[i][2] = (way * k).max(0.0) * 5.0;
                }
                (p.squash, p.ears, p.tail, p.curl, p.hip_r) = (1.0 + s * 0.045, 0.38, 0.55, 0.35, 8.4);
            }
            Act::Sit | Act::Think => {
                p = Pose::SIT; p.sway *= hand; p.yaw = off.clamp(-0.55, 0.55);
                p.chest_z += breath * 0.35; p.head_z += breath * 0.2; p.hip_r += breath * 0.15;
                // Now and then it says something, without a sound.
                let say = (c / 9.0).fract() * 9.0;
                if self.act == Act::Sit && t > 0.6 && say < 0.75 { let k = smooth(0.0, 0.12, say) * (1.0 - smooth(0.55, 0.75, say)); p.mouth = k; p.pitch = -0.14 * k; if k > 0.3 { p.eyes = 0.0; } }
                if self.act == Act::Think { let s = (c * 2.4).sin(); p.tilt = s * 0.22; p.head_y = -s * 1.4; }
            }
            Act::Play => { p = Pose::SIT; p.sway *= hand; if let Some(toy) = &self.toy { toy.with(&mut p, t, hand); } }
            Act::Pull => self.rope.pose(&mut p, c, hand),
            Act::Sun => if let Prop::Sun(s) = &self.prop { s.pose(&mut p, c, hand); },
            // Low over its paws, and one of them comes down with each key.
            Act::Knead => {
                p = Pose::SIT; p.sway *= hand; p.yaw = (off * 0.5).clamp(-0.35, 0.35);
                (p.chest_z, p.chest_x, p.head_z, p.head_x, p.pitch) = (21.0, 3.5, 13.5, 5.0, 0.20);
                for (i, side) in [4.6f32, -4.6].into_iter().enumerate() {
                    let q = self.keys[i] / 0.20;
                    let up = if q < 1.0 { (q * PI).sin() } else { 0.0 };
                    p.feet[i] = [15.0 + up * 1.5, side, up * 8.0];
                    p.tilt += up * side * 0.018; p.head_z += up * 0.9; p.chest_z += up * 0.8;
                }
                p.eyes = if (c * 0.23).fract() < 0.35 { 0.0 } else { 1.0 };
            }
            // From one foot to the other, and the head nods on the beat.
            Act::Dance => {
                let a = self.beat.at;
                let (side, down) = ((a * PI).sin(), 1.0 - (a * PI).cos().abs());
                p.hip_y = side * 2.6; p.head_y = -side * 1.6; p.tilt = side * 0.24; p.yaw = (off * 0.4).clamp(-0.3, 0.3);
                p.hip_z -= down * 1.6; p.chest_z -= down * 1.2; p.head_z -= down * 2.6; p.pitch = down * 0.10;
                p.squash = 1.0 - down * 0.03;
                for (i, way) in [1.0f32, -1.0, -1.0, 1.0].into_iter().enumerate() { p.feet[i][2] = (side * way).max(0.0) * if i < 2 { 7.0 } else { 3.0 }; }
                (p.tail, p.curl) = (0.95, 0.7);
                p.eyes = if (a / 8.0).fract() < 0.55 { 0.0 } else { 1.0 };
            }
            // Round and round in the air.
            Act::Joy => {
                let hop = ((t * 1.75).fract() * PI).sin() * (1.0 - smooth(1.45, 1.7, t));
                p.lift = hop * 9.0; p.squash = 1.0 + (hop - 0.4) * 0.09;
                p.feet[0][2] = hop * 7.0; p.feet[1][2] = hop * 7.0; p.chest_z += hop * 4.0;
                (p.tail, p.curl, p.mouth, p.eyes) = (1.15, 0.5, 0.9, if hop > 0.5 { 0.0 } else { 1.0 });
            }
            // A long stretch, and then the widest yawn it has.
            Act::Yawn => if t < 1.6 { bow(&mut p); p.eyes = 0.0; p.chest_z -= smooth(0.3, 0.9, t); p.tail += (c * 5.0).sin() * 0.06; for f in &mut p.feet[..2] { f[0] += smooth(0.3, 0.9, t) * 2.0; } } else {
                p = Pose::SIT; p.sway *= hand; p.yaw = off.clamp(-0.55, 0.55);
                let k = smooth(1.8, 2.1, t) * (1.0 - smooth(2.8, 3.1, t));
                p.mouth = k * 1.5; p.pitch = -0.22 * k; p.ears = 0.6 * k; if k > 0.3 { p.eyes = 0.0; }
            },
            Act::Sleep => if t < 0.5 { p = Pose::SIT; p.sway *= hand; p.eyes = 0.4; } else { nap(&mut p); p.eyes = 0.0; },
            // It holds the letter up to him, and hops a little for joy.
            Act::Post => { p = Pose::SIT; p.sway *= hand; p.yaw = off.clamp(-0.55, 0.55); let hop = (t * 7.0).sin().max(0.0) * (1.0 - smooth(0.8, 1.0, t)); p.lift = hop * 4.0; p.pitch = -0.10 + (c * 2.2).sin() * 0.05; p.tail += 0.5 * smooth(0.0, 0.4, t); }
            Act::Wake => { if t < 0.15 { nap(&mut p); } else if t < 0.75 { bow(&mut p); } p.eyes = if t < 0.55 { 0.0 } else { 1.0 }; }
            Act::Stretch => if t < 1.35 { bow(&mut p); p.eyes = 0.0; p.tail += (c * 5.0).sin() * 0.06; p.chest_z -= smooth(0.3, 0.8, t) * 1.0; p.feet[0][0] += smooth(0.3, 0.8, t) * 1.5; p.feet[1][0] += smooth(0.3, 0.8, t) * 1.5; },
            Act::Drag => { let was = p.feet; walk(&mut p, 5.0, 4.0); let feet = p.feet; bow(&mut p); p.feet[2] = feet[2]; p.feet[3] = feet[3]; let _ = was; (p.hip_z, p.chest_z, p.head_z) = (20.5, 14.5, 14.0); p.ears = 0.15; }
            Act::Roll => {
                p = Pose { hip_x: -3.5, hip_z: 13.0, hip_r: 11.0, chest_x: 3.5, chest_z: 13.5, chest_r: 10.6, head_x: 3.0, head_z: 3.5, pitch: 0.7, ears: 0.7, tail: -1.0, curl: -1.2, tuck: 1.0, eyes: 0.0, feet: [[7.0, 4.0, 3.0], [7.0, -4.0, 3.0], [1.0, 5.0, 1.0], [1.0, -5.0, 1.0]], ..Pose::STAND };
                p.flip = self.tumble;
            }
            Act::Dizzy => if t < 0.95 { walk(&mut p, 7.0, 5.0); p.ears = 0.4; p.dizzy = 1.0; } else if t < 2.5 {
                // Over on its back, paws in the air.
                let k = (c * 8.0).sin() * 1.3;
                (p.roll, p.lift, p.hip_z, p.chest_z, p.head_x, p.head_z, p.tail, p.curl, p.pitch) = (hand * PI * 0.88, -8.5, 20.0, 20.0, 13.5, -7.5, 0.0, 0.0, 1.15);
                p.dizzy = 1.0;
                p.feet = [[8.0 + k, 5.0, 4.0], [6.0 - k, -5.0, 4.5], [-11.0 - k, 5.0, 4.0], [-9.0 + k, -5.0, 4.5]];
            } else { p = Pose::SIT; p.sway *= hand; },
        }
        // The paw comes up, and comes down on the ball in front of it.
        if matches!(self.act, Act::TapLeft | Act::TapRight | Act::TapBoth) {
            let both = self.act == Act::TapBoth;
            let paws = [both || self.act == Act::TapLeft, both || self.act == Act::TapRight];
            for (i, _) in paws.iter().enumerate().filter(|p| *p.1) {
                let side = if i == 0 { 1.0 } else { -1.0 };
                if t < 0.09 { p.feet[i] = [17.0, side * 4.4, 17.0]; } else if t < 0.33 { p.feet[i] = [21.0, side * if both { 3.6 } else { 1.6 }, 0.0]; }
            }
            if t < 0.09 { p.chest_z += 2.5; p.head_z += 1.0; p.squash = 1.05; if both { p.lift = 5.0; p.chest_z += 3.0; } }
            else if t < 0.33 { p.chest_x += 3.0; p.chest_z -= 4.5; p.pitch = 0.14; p.tail = 1.15; p.squash = 0.94; }
        }
        if self.act == Act::Purr { p.eyes = 0.0; p.pitch = -0.12; p.head_y = (c * 42.0).sin() * 0.28; p.tilt = (c * 3.0).sin() * 0.10; for (i, at) in [0.0, 0.5, 0.5, 0.0].into_iter().enumerate() { p.feet[i][2] += ((c * 2.6 + at) * TAU).sin().max(0.0) * 2.2; } }
        // Into a turn the head goes first and the hips swing out.
        if matches!(self.act, Act::Idle | Act::Walk | Act::Run) {
            let b = (self.turning * 0.10).clamp(-1.0, 1.0);
            p.yaw += b * 0.4; p.tilt -= b * 0.14; p.hip_y -= b * 1.6;
        }
        if self.eyes_at.abs() > 0.01 && matches!(self.act, Act::Sit | Act::Idle | Act::Walk) { p.pitch += self.eyes_at; p.head_z -= self.eyes_at * 5.0; }
        // It hears him: the head goes with the voice.
        if self.voice > 0.02 && p.tuck == 0.0 { p.head_z += (c * 8.5).sin().abs() * 2.4 * self.voice; p.tilt += (c * 4.25).sin() * 0.16 * self.voice; }
        // Nearly out of power: all of it hangs, and the eyes fall shut again and again.
        if self.tired && !matches!(self.act, Act::Sleep | Act::Joy | Act::Dizzy) && p.tuck == 0.0 {
            p.head_z -= 2.5; p.pitch += 0.14; p.ears += 0.45; p.tail *= 0.35;
            if p.eyes > 0.5 { p.eyes = if (c * 0.33).fract() < 0.16 { 0.0 } else { 0.52 }; }
        }
        // Now and then its head tips to one side, as if it asks something. A bunny shakes its tail instead.
        if matches!(self.act, Act::Idle | Act::Sit) {
            let ask = smooth(0.90, 0.97, (c * 0.43).sin());
            if self.kind == Kind::Bunny { p.hip_y += (c * 24.0).sin() * 1.3 * ask; } else { p.tilt += hand * 0.20 * ask; }
        }
        // Before it plays it wiggles, as a kitten does before a jump.
        if self.act == Act::Play && t < 0.8 { p.hip_y += (t * 25.0).sin() * 2.0 * smooth(0.0, 0.15, t) * (1.0 - smooth(0.55, 0.8, t)); }
        if p.dizzy > 0.0 { p.dizzy = 1.0 + (t * 1.1).fract() / 60.0; }
        if p.eyes > 0.5 && self.clock > self.blink { p.eyes = 0.0; }
        if self.clock > self.twitch { p.ears += 0.35; }
        p
    }

    /// Hearts, stars and Zs around it. `head`: the top of its head in the picture.
    pub fn marks(&self, ground: Frame, head: (f32, f32), tone: super::draw::V3) -> Vec<Mark> {
        let (x, y) = head;
        let mut out = vec![];
        match self.act {
            // The paw lands: a few short strokes around it.
            Act::TapLeft | Act::TapRight | Act::TapBoth if (0.10..0.36).contains(&self.t) => {
                let side = match self.act { Act::TapLeft => 1.6, Act::TapRight => -1.6, _ => 0.0 };
                let paw = ground.out(v(25.0, side, 0.0));
                let way = if self.heading.cos() <= 0.0 { 215 } else { 325 };
                let q = smooth(0.10, 0.30, self.t);
                for i in -2..=2 {
                    let deg = way + i * 34;
                    let (s, c) = (deg as f32).to_radians().sin_cos();
                    out.push(Mark { kind: MarkIs::Dash(deg), x: paw.x + c * (6.5 + q * 4.0), y: paw.y + s * (5.5 + q * 3.0), size: 3.6, alpha: 1.0 - smooth(0.24, 0.36, self.t), rgb: v(0.25, 0.25, 0.28) });
                }
            }
            Act::Think => for i in 0..8 {
                let a = i as f32 * TAU / 8.0;
                let lit = ((self.t * 1.1 - i as f32 / 8.0).rem_euclid(1.0) * 1.2).min(1.0);
                out.push(Mark { kind: MarkIs::Dot, x: x + a.sin() * 4.6, y: y + 11.0 + a.cos() * 4.6, size: 1.05, alpha: 1.0 - lit * 0.8, rgb: v(0.36, 0.36, 0.40) });
            },
            // Each heart rises on its own way, grows at first and fades at the end.
            Act::Purr => {
                // It hums: small bows at both sides.
                let hum = smooth(0.1, 0.3, self.t) * (1.0 - smooth(2.2, 2.5, self.t));
                for (right, far) in [(true, 0.0), (true, 1.0), (false, 0.0), (false, 1.0)] {
                    let way = if right { 1.0 } else { -1.0 };
                    out.push(Mark { kind: MarkIs::Bow(right), x: way * (29.0 + far * 4.0 + (self.clock * 30.0).sin() * 0.7), y: 25.0, size: 5.0 + far * 1.6, alpha: hum * (0.55 - far * 0.2), rgb: v(0.50, 0.50, 0.54) });
                }
                for i in 0..5 {
                let q = (self.t - i as f32 * 0.36) / 1.15;
                if !(0.0..1.0).contains(&q) { continue; }
                let side = [-1.0, 0.8, -0.35, 1.15, 0.2][i];
                out.push(Mark { kind: MarkIs::Heart, x: x + side * 15.0 + (q * 5.0 + i as f32).sin() * 2.0, y: y - 4.0 + q * 22.0, size: 4.6 * smooth(0.0, 0.25, q), alpha: 1.0 - smooth(0.65, 1.0, q), rgb: tone });
                }
            }
            Act::Sleep if self.t > 1.4 => for i in 0..3 {
                let q = ((self.t - 1.4) / 3.0 + i as f32 / 3.0).fract();
                out.push(Mark { kind: MarkIs::Zed, x: x + 11.0 + q * 11.0 + (q * 6.0).sin() * 1.2, y: y + 1.0 + q * 24.0, size: 2.4 + q * 2.6, alpha: smooth(0.0, 0.2, q) * (1.0 - smooth(0.7, 1.0, q)), rgb: v(0.45, 0.45, 0.50) });
            },
            Act::Dizzy if (0.9..2.9).contains(&self.t) => for i in 0..4 {
                let a = self.t * 4.2 + i as f32 * TAU / 4.0;
                out.push(Mark { kind: MarkIs::Star, x: x + a.cos() * 15.0, y: y + 5.0 + a.sin() * 4.0, size: 3.6 + a.sin() * -0.6, alpha: smooth(0.9, 1.1, self.t) * (1.0 - smooth(2.6, 2.9, self.t)), rgb: v(0.97, 0.76, 0.24) });
            },
            // Notes fly up from it, one with each second beat.
            Act::Dance => for i in 0..3 {
                let q = (self.beat.at / 6.0 + i as f32 / 3.0).fract();
                let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                out.push(Mark { kind: MarkIs::Tune, x: x + side * (17.0 + (q * 7.0).sin() * 3.0), y: y - 8.0 + q * 26.0, size: 4.4 * smooth(0.0, 0.2, q), alpha: smooth(0.0, 0.15, q) * (1.0 - smooth(0.65, 1.0, q)), rgb: tone });
            },
            Act::Joy => for i in 0..6 {
                let q = (self.t - 0.1 - i as f32 * 0.16) / 0.8;
                if !(0.0..1.0).contains(&q) { continue; }
                let (s, k) = (i as f32 * 2.4).sin_cos();
                out.push(Mark { kind: if i % 2 == 0 { MarkIs::Heart } else { MarkIs::Star }, x: k * (16.0 + q * 16.0), y: 30.0 + s * 16.0 + q * 16.0, size: 4.4 * smooth(0.0, 0.2, q), alpha: 1.0 - smooth(0.6, 1.0, q), rgb: if i % 2 == 0 { tone } else { v(0.97, 0.76, 0.24) } });
            },
            _ => {}
        }
        out
    }
}
