//! What the pet is made of: its bones as soft shapes, how it stands for each pose, and the coats. All drawings here are our own.
//! Units: the pet is about 75 high while it stands. Its own axes are x forward, y to its left, z up, with the ground at 0.

use super::draw::*;
use super::toys::{BELL, Toy};
use super::wear::{self, OWN, Own};

/// How a kind of animal is built.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind { Cat, Fox, Bunny, Bear, Dog, Panda }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fur { Plain, Tabby, Tuxedo, Calico, Points, White }

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Coat {
    pub id: &'static str, pub name: &'static str, pub kind: Kind, pub fur: Fur,
    /// The coat, its second colour, the inside of the ears, the ring of the eye, the collar.
    pub main: u32, pub more: u32, pub ear: u32, pub eye: u32, pub collar: Option<u32>, pub rim: u32,
    /// What it wears: a line of `wear::WEARS`.
    pub wear: u8,
    /// The colour of that: a line of `wear::DYES`.
    pub dye: u8,
    pub shape: Shape, pub sign: Sign,
}
/// What only this one has.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sign { None, /// A cream belly and paws.
    Cream, /// A heart on its hip.
    Patch, /// White paws under dark legs.
    Mitts, /// One eye of another colour.
    Odd, /// A pale moon on the chest.
    Moon }
/// The measures of one animal, in units. The tail: how long, how thick at its root and at its tip, and how much fluff in between.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Shape { pub plump: f32, /// Half the width of the skull and of the cheeks, and how round the cheeks are.
    pub skull: f32, pub cheek: f32, pub round: f32, /// How far the fur of the cheeks stands out.
    pub tuft: f32, pub ear: Ears, pub tail: [f32; 4], /// The head sits so much deeper between the shoulders.
    pub sink: f32, /// Where the eyes sit on the face, to the side and up. Low ones look younger.
    pub eye: (f32, f32) }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ears { /// How tall, how far apart, how round the tip.
    Up(f32, f32, f32), /// Long ones, and one of them hangs over.
    Lop, Round(f32), Flop }
impl Shape {
    /// A small round head on a slim body.
    pub const fn soft(kind: Kind) -> Shape {
        match kind {
            Kind::Cat => CAT,
            Kind::Fox => Shape { ear: Ears::Up(21.0, 1.0, 2.2), tail: [34.0, 3.6, 3.0, 3.6], ..CAT },
            Kind::Bunny => Shape { ear: Ears::Lop, tail: [2.0, 5.2, 5.2, 0.0], ..CAT },
            Kind::Bear => Shape { plump: 1.05, cheek: 7.0, round: 10.8, ear: Ears::Round(5.8), tail: [2.0, 3.8, 3.8, 0.0], ..CAT },
            Kind::Dog => Shape { plump: 1.02, skull: 3.4, cheek: 6.2, round: 10.4, tuft: 0.0, ear: Ears::Flop, tail: [24.0, 3.8, 2.9, 0.6], sink: 0.8, eye: (0.51, -0.05) },
            Kind::Panda => Shape { ear: Ears::Round(5.6), tail: [38.0, 3.6, 4.2, 2.4], ..CAT },
        }
    }
}
const CAT: Shape = Shape { plump: 0.94, skull: 3.0, cheek: 6.6, round: 10.4, tuft: 0.0, ear: Ears::Up(20.5, 1.2, 1.8), tail: [40.0, 3.4, 3.8, 1.6], sink: 0.0, eye: (0.54, -0.12) };
/// Smaller still, with the lowest eyes.
const KITTEN: Shape = Shape { plump: 0.90, skull: 2.6, ear: Ears::Up(19.5, 1.0, 2.2), tail: [38.0, 3.4, 3.6, 1.4], eye: (0.56, -0.15), ..CAT };
const CREAM: u32 = 0xFBF8F1;
pub const COATS: [Coat; 12] = [
    Coat { id: "coal", name: "Coal", kind: Kind::Cat, fur: Fur::Plain, main: 0x0E0D10, more: 0x1D1B20, ear: 0x4A3B44, eye: 0xF2C14B, collar: None, rim: CREAM, wear: 0, dye: 0, shape: Shape { skull: 2.2, cheek: 5.6, round: 11.0, ear: Ears::Up(21.0, 0.0, 1.8), tail: [50.0, 3.5, 2.7, 0.0], ..CAT }, sign: Sign::None },
    Coat { id: "ginger", name: "Ginger", kind: Kind::Cat, fur: Fur::Tabby, main: 0xF9A24C, more: 0xD9742A, ear: 0xFBC6A4, eye: 0x8FBF5A, collar: None, rim: CREAM, wear: 0, dye: 0, shape: KITTEN, sign: Sign::Cream },
    Coat { id: "tuxedo", name: "Tuxedo", kind: Kind::Cat, fur: Fur::Tuxedo, main: 0x17161B, more: 0xFFFFFF, ear: 0xE7A6A6, eye: 0x8CCB6E, collar: Some(0xD9485A), rim: CREAM, wear: 0, dye: 0, shape: CAT, sign: Sign::None },
    Coat { id: "calico", name: "Calico", kind: Kind::Cat, fur: Fur::Calico, main: 0xFDF7EC, more: 0xE8934A, ear: 0xF5B8B0, eye: 0x6FAE86, collar: None, rim: 0xE4D3BC, wear: 0, dye: 0, shape: KITTEN, sign: Sign::Patch },
    Coat { id: "siamese", name: "Siamese", kind: Kind::Cat, fur: Fur::Points, main: 0xF1E4CF, more: 0x5A4438, ear: 0x7A6054, eye: 0x6CB8EA, collar: None, rim: CREAM, wear: 0, dye: 0, shape: Shape { skull: 2.2, cheek: 6.4, round: 10.8, ear: Ears::Up(20.0, 0.6, 2.2), ..CAT }, sign: Sign::Mitts },
    Coat { id: "storm", name: "Storm", kind: Kind::Cat, fur: Fur::Tabby, main: 0xA3ACBA, more: 0x6D7787, ear: 0xDDB2B4, eye: 0xE9CC55, collar: Some(0x3F8FD6), rim: CREAM, wear: 0, dye: 0, shape: Shape { plump: 0.90, skull: 2.2, cheek: 5.0, round: 11.4, ear: Ears::Up(20.5, 0.4, 2.0), tail: [40.0, 3.6, 4.0, 2.4], ..CAT }, sign: Sign::None },
    Coat { id: "snow", name: "Snow", kind: Kind::Cat, fur: Fur::White, main: 0xFFFDF9, more: 0xF4ECE4, ear: 0xF8BFC4, eye: 0x6FB4E6, collar: Some(0xE88AA2), rim: 0xD8CFC8, wear: 0, dye: 0, shape: Shape { tuft: 1.5, tail: [38.0, 3.4, 3.6, 3.4], ..KITTEN }, sign: Sign::Odd },
    Coat { id: "fox", name: "Fox", kind: Kind::Fox, fur: Fur::Tuxedo, main: 0xF27B3A, more: 0xFFF6EA, ear: 0x43271F, eye: 0x7A4A26, collar: None, rim: CREAM, wear: 0, dye: 0, shape: Shape::soft(Kind::Fox), sign: Sign::None },
    Coat { id: "bunny", name: "Bunny", kind: Kind::Bunny, fur: Fur::White, main: 0xFFF8F1, more: 0xF6E3DA, ear: 0xF7B9C0, eye: 0x6B4636, collar: None, rim: 0xDEC9C0, wear: 0, dye: 0, shape: Shape::soft(Kind::Bunny), sign: Sign::None },
    Coat { id: "bear", name: "Bear", kind: Kind::Bear, fur: Fur::Plain, main: 0xA66F45, more: 0xF0D9BA, ear: 0xF0D9BA, eye: 0x3A241A, collar: None, rim: CREAM, wear: 0, dye: 0, shape: Shape::soft(Kind::Bear), sign: Sign::Moon },
    Coat { id: "puppy", name: "Puppy", kind: Kind::Dog, fur: Fur::Calico, main: 0xFFF5E6, more: 0xB07346, ear: 0xB07346, eye: 0x4A2F20, collar: Some(0x3E8EDE), rim: 0xDCC8AE, wear: 0, dye: 0, shape: Shape::soft(Kind::Dog), sign: Sign::Patch },
    Coat { id: "panda", name: "Red panda", kind: Kind::Panda, fur: Fur::Tuxedo, main: 0xE07038, more: 0xFFF3E4, ear: 0xFFF3E4, eye: 0x3A231A, collar: None, rim: CREAM, wear: 0, dye: 0, shape: Shape::soft(Kind::Panda), sign: Sign::None },
];
/// Collars to pick from: its id, its name, and what it lays over the one of the coat. The place in this list is what the pet is told.
pub const COLLARS: [(&str, &str, Option<Option<u32>>); 10] = [
    ("own", "Its own", None), ("none", "None", Some(None)), ("red", "Red", Some(Some(0xD9485A))), ("orange", "Orange", Some(Some(0xF08A3C))), ("yellow", "Yellow", Some(Some(0xF0C043))),
    ("green", "Green", Some(Some(0x52A86C))), ("blue", "Blue", Some(Some(0x3F8FD6))), ("purple", "Purple", Some(Some(0x8E68CC))), ("pink", "Pink", Some(Some(0xE88AA2))), ("white", "White", Some(Some(0xF7F2EA))),
];
/// All that says how it looks: which animal, its collar, its clothes, and the one he made. One past the last of COATS is his own.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Looks { pub who: usize, pub collar: usize, pub wear: u8, pub dye: u8, pub own: Own }
impl Looks {
    pub fn coat(self) -> Coat { let c = COATS.get(self.who).copied().unwrap_or_else(|| self.own.coat()); Coat { collar: COLLARS[self.collar].2.unwrap_or(c.collar), wear: self.wear, dye: self.dye, ..c } }
}
#[cfg(test)]
pub fn coat(id: &str) -> &'static Coat { COATS.iter().find(|c| c.id == id).unwrap_or(&COATS[1]) }
pub fn rgb(c: u32) -> V3 { v((c >> 16 & 255) as f32 / 255.0, (c >> 8 & 255) as f32 / 255.0, (c & 255) as f32 / 255.0) }

macro_rules! pose { ($($name:ident $speed:literal $calm:literal),* $(,)?) => {
    /// Everything that can move, as plain numbers, so any pose glides into any other.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct Pose { $(pub $name: f32,)* pub feet: [[f32; 3]; 4], /// How far each piece of the tail hangs behind: to the side, and up.
        pub bend: [[f32; 2]; TAIL] }
    impl Pose {
        /// Pulls every part to where it should be, each on its own spring: the head and the ears a little late and loose, the feet at once.
        pub fn spring(&mut self, speed: &mut Pose, to: &Pose, pace: f32, dt: f32) {
            let n = (dt * 240.0).ceil().max(1.0);
            let h = dt / n;
            let pull = |x: &mut f32, u: &mut f32, to: f32, quick: f32, calm: f32| {
                let w = pace * quick;
                for _ in 0..n as usize { *u = (*u + w * w * h * (to - *x)) / (1.0 + 2.0 * calm * w * h); *x += *u * h; }
            };
            $(pull(&mut self.$name, &mut speed.$name, to.$name, $speed, $calm);)*
            for i in 0..4 { for k in 0..3 { pull(&mut self.feet[i][k], &mut speed.feet[i][k], to.feet[i][k], 1.6, 0.95); } }
        }
        /// Between two poses: 0 is this one, 1 the other. The films made ahead go round with it (film.rs).
        #[allow(dead_code)]
        pub fn between(&self, to: &Pose, t: f32) -> Pose {
            let mut p = *self;
            $(p.$name = mix(p.$name, to.$name, t);)*
            for (a, b) in p.feet.iter_mut().flatten().zip(to.feet.iter().flatten()) { *a = mix(*a, *b, t); }
            for (a, b) in p.bend.iter_mut().flatten().zip(to.bend.iter().flatten()) { *a = mix(*a, *b, t); }
            p
        }
        pub fn still() -> Pose { Pose { $($name: 0.0,)* feet: [[0.0; 3]; 4], bend: [[0.0; 2]; TAIL] } }
    }
} }
/// Pieces of the tail that move by themselves.
pub const TAIL: usize = 8;
// Its name, how quick it is, and how calm: under 1 it swings a little past before it rests.
// hips and chest: forward and up. head: from the chest. tail: how high, how curled, to which side. tuck: drawn in, as a ball. flip: head over heels.
pose! {
    hip_x 1.0 0.8, hip_y 1.0 0.8, hip_z 1.0 0.62, hip_r 0.9 0.8, chest_x 1.0 0.8, chest_z 1.0 0.62, chest_r 0.9 0.8,
    head_x 0.85 0.62, head_y 0.8 0.6, head_z 0.85 0.52, yaw 0.75 0.7, pitch 0.8 0.55, tilt 0.7 0.5,
    tail 0.55 0.6, curl 0.45 0.6, sway 0.5 0.6, ears 0.95 0.4, eyes 2.2 1.0, mouth 1.4 0.8, lift 1.1 0.8, roll 0.9 0.75, flip 1.0 1.0, squash 0.9 0.32, tuck 1.2 1.0, dizzy 1.5 1.0,
}

/// Left front, right front, left back, right back.
const FEET: [[f32; 3]; 4] = [[10.0, 5.4, 0.0], [10.0, -5.4, 0.0], [-14.0, 4.9, 0.0], [-14.0, -4.9, 0.0]];
impl Pose {
    pub const STAND: Pose = Pose { hip_x: -11.5, hip_y: 0.0, hip_z: 20.5, hip_r: 8.9, chest_x: 6.5, chest_z: 21.0, chest_r: 8.6, head_x: 6.8, head_y: 0.0, head_z: 16.0, yaw: 0.0, pitch: 0.0, tilt: 0.0, tail: 1.0, curl: 0.5, sway: 0.0, ears: 0.0, eyes: 1.0, mouth: 0.0, lift: 0.0, roll: 0.0, flip: 0.0, squash: 1.0, tuck: 0.0, dizzy: 0.0, feet: FEET, bend: [[0.0; 2]; TAIL] };
    pub const SIT: Pose = Pose { hip_x: -6.0, hip_z: 11.0, hip_r: 11.8, chest_x: 1.5, chest_z: 24.0, chest_r: 8.0, head_x: 3.0, head_z: 16.5, tail: -0.12, curl: 1.35, sway: 0.75, feet: [[10.0, 4.1, 0.0], [10.0, -4.1, 0.0], [-0.5, 9.4, 0.4], [-0.5, -9.4, 0.4]], ..Pose::STAND };
    /// Curled up, the chin on the ground.
    pub const SLEEP: Pose = Pose { hip_x: -8.0, hip_z: 9.5, hip_r: 10.5, chest_x: 2.0, chest_z: 9.5, chest_r: 9.0, head_x: 9.0, head_y: 0.0, head_z: 4.5, pitch: 0.16, tilt: 0.06, tail: -0.12, curl: 0.0, sway: 1.25, ears: 0.25, eyes: 0.0, feet: [[9.0, 6.0, 0.0], [9.0, -5.0, 0.0], [-6.0, 7.0, 0.0], [-6.0, -7.0, 0.0]], ..Pose::STAND };
    /// Chest on the ground, the back up.
    pub const BOW: Pose = Pose { hip_x: -11.0, hip_z: 23.0, chest_x: 7.0, chest_z: 12.5, head_x: 8.0, head_z: 12.5, pitch: -0.10, tail: 1.2, curl: 0.6, eyes: 0.0, feet: [[19.0, 5.2, 0.0], [19.0, -5.2, 0.0], [-11.5, 5.2, 0.0], [-11.5, -5.2, 0.0]], ..Pose::STAND };
}

/// The eye looks down at it a little.
pub fn view(heading: f32) -> Frame { view_from(heading, 0.42) }
pub fn view_from(heading: f32, down: f32) -> Frame {
    let ((s, c), (sd, cd)) = (heading.sin_cos(), down.sin_cos());
    Frame { at: v(0.0, 0.0, 0.0), f: v(c, s * sd, -s * cd), l: v(-s, c * sd, -c * cd), u: v(0.0, cd, sd) }
}

/// A soft line through three points.
fn curve(a: V3, b: V3, c: V3, t: f32) -> V3 {
    // The middle point lies on the line, at the half.
    let m = b * 2.0 - (a + c) * 0.5;
    mix3(mix3(a, m, t), mix3(m, c, t), t)
}

/// How big the head is against the one it was drawn with: a little smaller, with all that sits on it.
pub const HEAD: f32 = 0.89;
/// The round face that all of it is drawn on.
const FACE: f32 = 15.6 * HEAD;
/// Half an eye, in parts of the face.
const EYE: f32 = 0.262;

/// Foot, half and tip of a pointed ear on the head. `back`: how far it is laid back.
fn ear_at(ear: Ears, side: f32, back: f32, tuck: f32) -> [V3; 3] {
    let Ears::Up(tall, apart, _) = ear else { return [v(-1.0, side * 9.0, 6.5), v(1.6 - back * 3.0, side * (12.8 + back * 2.0), 15.4 - back * 2.0 - tuck * 3.0), v(9.4 - back * 7.0, side * (14.2 + back * 3.0), 8.6 - tuck * 2.0)] };
    let tall = tall - back * 7.0 - tuck * 12.0;
    [v(0.0, side * (6.8 + apart * 0.7), 4.4), v(-0.6 - back * 3.0, side * (9.4 + apart + back * 1.5), 6.0 + (tall - 6.0) * 0.48), v(-1.4 - back * 8.0, side * (12.2 + apart * 1.2 + back * 5.0), tall)]
}

/// All shapes of the pet in this pose. `heading`: 0 looks to the right, and it turns against the clock.
pub fn build(p: &Pose, coat: &Coat, heading: f32, toy: Option<&Toy>) -> Scene { build_in(view(heading), p, coat, toy) }
pub fn build_in(ground: Frame, p: &Pose, coat: &Coat, toy: Option<&Toy>) -> Scene {
    let mut body = ground.turned(0.0, p.flip, p.roll);
    let mid = v(0.0, 0.0, (p.hip_z + p.chest_z) / 2.0);
    body.at = ground.out(mid + v(0.0, 0.0, p.lift)) - body.turn(mid);
    let o = |q: V3| body.out(v(q.x, q.y, q.z * p.squash));
    let kind = coat.kind;
    let shape = coat.shape;
    let plump = shape.plump;
    let mut parts: Vec<Part> = Vec::with_capacity(64);
    let mut run = 0u8;
    // A limb: a line, and how thick it is along it.
    let mut limb = |n: usize, is: Is, melt: f32, at: &dyn Fn(f32) -> V3, thick: &dyn Fn(f32) -> f32| {
        run += 1;
        let mut last = (at(0.0), thick(0.0));
        for i in 1..=n {
            let t = i as f32 / n as f32;
            let next = (at(t), thick(t));
            parts.push(Part { a: last.0, b: next.0, ra: last.1, rb: next.1, is, run, melt, own: 0.0, ta: t - 1.0 / n as f32, tb: t });
            last = next;
        }
    };

    // The trunk is one line from the hips over the chest up into the head.
    let (hip, chest) = (v(p.hip_x, p.hip_y, p.hip_z), v(p.chest_x, 0.0, p.chest_z));
    let head_at = chest + v(p.head_x, p.head_y, p.head_z * (0.4 + 0.6 * HEAD) - shape.sink * (1.0 - p.tuck)); // it sits as deep on the neck as the big one did
    let neck = mix3(chest, head_at, 0.55);
    limb(7, Is::Body, 0.0, &|t| o(if t < 0.62 { mix3(hip, curve(hip, chest, neck, t), smooth(0.0, 0.3, t).max(t)) } else { curve(hip, chest, neck, t) }), &|t| plump * if t < 0.5 { mix(p.hip_r, p.chest_r, smooth(0.0, 1.0, t * 2.0)) } else { mix(p.chest_r, 8.8 * HEAD - shape.sink * 0.55, t * 2.0 - 1.0) });

    for i in 0..4 {
        let f = p.feet[i];
        let (front, side) = (i < 2, if i % 2 == 0 { 1.0 } else { -1.0 });
        let top = if front { v(p.chest_x + 0.5, side * 3.9, p.chest_z - 2.0) } else { v(p.hip_x - 0.5, p.hip_y + side * 4.2, p.hip_z - 2.0) };
        let foot = v(f[0], f[1], f[2] + 4.2);
        // A short leg bows a little and never folds sharply.
        let away = foot - top;
        let slack = (15.0 - away.len()).clamp(0.0, 8.0);
        let knee = mix3(top, foot, 0.5) + v(if front { -0.35 } else { 0.35 } * slack, side * 0.12 * slack, 0.0);
        let toe = foot + v(2.4, 0.0, -0.1);
        limb(6, Is::Leg(i as u8), 4.6, &|t| o(if t < 0.84 { curve(top, knee, foot, t / 0.84) } else { mix3(foot, toe, (t - 0.84) / 0.16) }), &|t| plump * (mix(if front { 5.0 } else { 6.3 }, 3.7, smooth(0.0, 0.66, t)) + 0.65 * smooth(0.66, 0.95, t)));
    }

    // The tail: it leaves the back in its own direction, then curls.
    {
        let [long, base, tip, puff] = shape.tail;
        let long = long * (1.0 - 0.75 * p.tuck);
        let n = if long < 5.0 { 1 } else { 11 };
        let mut at = v(p.hip_x - p.hip_r * 0.62, p.hip_y, p.hip_z + if n == 1 { 1.5 } else { p.hip_r * mix(-0.55, 0.30, smooth(-0.1, 0.6, p.tail)) });
        let mut line = vec![at];
        for i in 0..n {
            let q = (i as f32 + 0.5) / n as f32;
            // Each piece trails the one before it.
            let k = q * (TAIL - 1) as f32;
            let (i0, part) = (k as usize, k.fract());
            // A small sway comes through whole, a hard pull only bends it so far.
            let bend = |c: usize| { let b = mix(p.bend[i0][c], p.bend[(i0 + 1).min(TAIL - 1)][c], part); b / (1.0 + (b / 0.85).powi(4)).powf(0.25) };
            // Out of the back first, then up, and the last part bends over.
            let up = bend(1) + p.tail * mix(0.35, 1.0, smooth(0.0, 0.35, q)) + if p.tail > 0.5 { p.curl * 0.55 * (q - 0.45).max(0.0) * 2.0 } else { p.curl * 0.62 * (q - 0.55).max(0.0) * 2.0 };
            let round = p.sway * 2.7 * q.powf(1.3) + bend(0);
            let (s, c) = (up * std::f32::consts::FRAC_PI_2).sin_cos();
            // Only the direction: a tail that is pulled to the side gets no longer.
            let way = v(-c * round.cos(), c * round.sin() + s.abs() * bend(0) * 0.9, s);
            at = at + way * (long / n as f32 / way.len().max(1e-3));
            if p.roll.abs() < 0.8 && p.flip == 0.0 { at.z = at.z.max(base); }
            line.push(at);
        }
        limb(n, Is::Tail, 7.0, &|t| o(line[(t * n as f32).round() as usize]), &|t| mix(base, tip, smooth(0.0, 0.5, t)) + puff * (smooth(0.10, 0.62, t) - smooth(0.70, 1.0, t)));
    }

    // The head: a soft skull with cheeks, and ears that rise out of it.
    let head = Frame { at: o(head_at), ..body.turned(p.yaw, p.pitch, p.tilt) };
    let h = |x: f32, y: f32, z: f32| head.out(v(x, y, z) * HEAD);
    if coat.collar.is_some() && !wear::at_neck(coat.wear) && p.head_z > 9.0 {
        let c = h(-2.2, 0.0, -13.4);
        limb(12, Is::Collar, 0.0, &|t| { let a = t * std::f32::consts::TAU; c + (head.f * (a.cos() * 9.9) + head.l * (a.sin() * 10.2) - head.u * (a.cos() * 2.2)) * HEAD }, &|_| 1.25);
        limb(1, Is::Toy(BELL), 0.0, &|_| c + (head.f * 11.0 - head.u * 4.0) * HEAD, &|_| 2.1);
    }
    let first = parts.len();
    let run = parts.last().map_or(0, |p| p.run) + 1;
    let mut ball = |a: V3, b: V3, ra: f32, rb: f32, is: Is, run: u8, melt: f32, own: f32| parts.push(Part { a, b, ra: ra * HEAD, rb: rb * HEAD, is, run, melt: melt * HEAD, own, ta: 0.0, tb: 1.0 });
    let (cheek, cr) = (shape.cheek, shape.round);
    ball(h(-0.8, shape.skull, 0.0), h(-0.8, -shape.skull, 0.0), 12.8, 12.8, Is::Head, run, 8.0, 6.0);
    if shape.skull > 2.0 { let c = h(-0.8, 0.0, 2.0); ball(c, c, 12.6, 12.6, Is::Head, run, 8.0, 6.0); } // a round brow over the wide face
    ball(h(2.4, cheek, -4.2), h(2.4, -cheek, -4.2), cr, cr, Is::Head, run, 8.0, 6.0);
    if shape.tuft > 0.0 {
        // The fur of the cheeks, out and a little down.
        for side in [1.0f32, -1.0] {
            let out = side * (cheek + cr);
            ball(h(2.0, out * 0.62, -5.4), h(0.6, out + side * (shape.tuft * 0.62 - 1.0), -9.0 - shape.tuft * 0.30), 6.0, 1.3, Is::Head, run, 8.0, 6.0);
        }
    }
    if kind == Kind::Dog {
        let snout = (11.6, -4.6, 5.4);
        ball(h(snout.0 - 5.0, 0.0, snout.1 + 0.6), h(snout.0, 0.0, snout.1), snout.2 + 2.6, snout.2, Is::Snout, run, 5.0, 6.0);
        let r = 1.4; // as wide as the painted ones of the cats
        let (x, z) = (snout.0 + snout.2 - 0.5, snout.1 + 1.3);
        ball(h(x, 0.5, z), h(x, -0.5, z), r, r, Is::Nose, run + 1, 0.0, 0.0);
    }
    for side in [1.0f32, -1.0] {
        let (back, left) = (p.ears, side > 0.0);
        let run = run + if left { 2 } else { 3 };
        let is = Is::Ear(left);
        match shape.ear {
            Ears::Up(..) => {
                // From a wide foot inside the skull to a small round tip: with the melt its sides curve in as a real ear does.
                let [foot, half, tip] = ear_at(shape.ear, side, back, p.tuck).map(|q| h(q.x, q.y, q.z));
                let end = if let Ears::Up(_, _, r) = shape.ear { r } else { 1.1 };
                ball(foot, half, 8.9, 5.5, is, run, 6.0, 0.0);
                ball(half, tip, 5.5, end, is, run, 6.0, 0.0);
            }
            Ears::Lop => {
                let over = shape.ear == Ears::Lop && side < 0.0;
                let (a, b, c) = if over { (h(-0.5, side * 5.0, 9.0), h(-1.0 - back * 5.0, side * (12.0 + back * 2.0), 23.0 - back * 4.0), h(3.0 - back * 6.0, side * (22.5 + p.bend[1][0] * 3.0), 10.0 - back * 4.0)) } else { (h(-0.5, side * 4.6, 9.0), h(-2.0 - back * 7.0, side * (7.0 + back * 2.0), 24.0 - back * 5.0), h(-4.0 - back * 15.0, side * (8.0 + back * 6.0), 36.0 - back * 16.0)) };
                // Six of seven pieces: the tip is left off, so the ear ends round.
                for i in 0..6 {
                    let (s, e) = (i as f32 / 7.0, (i + 1) as f32 / 7.0);
                    let r = |t: f32| 3.4 + 1.5 * (t * std::f32::consts::PI).sin().powf(0.8) - 0.9 * t;
                    parts_push(&mut ball, curve(a, b, c, s), curve(a, b, c, e), r(s), r(e), is, run);
                }
            }
            Ears::Round(r) => { let c = h(-1.5, side * (9.8 + shape.skull), 11.6); ball(c, c, r, r, is, run, 3.0, 0.0); }
            Ears::Flop => { let w = shape.skull - 3.0; ball(h(-0.5, side * (11.0 + w), 7.6), h(0.5, side * (16.6 + w * 1.6), -5.0), 4.6, 5.2 + w * 0.4, is, run, 2.0, 0.0) }
        }
    }
    // How far along the ear each bit is.
    let count = parts[first..].iter().filter(|p| p.is == Is::Ear(true)).count().max(1) as f32 + (kind == Kind::Bunny) as u8 as f32;
    for want in [true, false] { for (i, p) in parts[first..].iter_mut().filter(|p| p.is == Is::Ear(want)).enumerate() { (p.ta, p.tb) = (i as f32 / count, (i as f32 + 1.0) / count); } }

    wear::parts(p, coat, &o, &head, plump, &mut parts);
    if let Some(toy) = toy { toy.parts(&ground, &mut parts); }

    let away = 1.0 / (1.0 + p.lift.max(0.0) * 0.05);
    let shade = |x: f32, rx: f32, ry: f32, solid: f32| { let g = ground.out(v(x, 0.0, 0.0)); (g.x + 5.0, g.y + 0.5, rx, ry, solid * away) };
    let shadows = vec![shade((p.hip_x + p.chest_x) * 0.5, 21.0, 8.0, 0.24), shade((p.hip_x + p.chest_x) * 0.5, 32.0, 9.0, 0.12)];
    let ears = [1.0f32, -1.0].map(|side| { let [_, _, t] = ear_at(shape.ear, side, p.ears, p.tuck); (h(0.0, t.y * 0.678, 7.0), h(t.x, t.y, t.z + 0.8)) });
    Scene { parts, frames: [body, head], marks: vec![], shadows, face: FACE, ears: if matches!(shape.ear, Ears::Up(..)) { Some(ears) } else { None } }
}
#[allow(clippy::too_many_arguments)]
fn parts_push(ball: &mut dyn FnMut(V3, V3, f32, f32, Is, u8, f32, f32), a: V3, b: V3, ra: f32, rb: f32, is: Is, run: u8) { ball(a, b, ra, rb, is, run, 3.0, 0.0) }

/// Under 0 inside a heart that is about 2 wide and high, its point down.
fn heart(x: f32, y: f32) -> f32 {
    let y = y + 0.15 - x.abs() * 0.62;
    far(x, y * 1.12) - 0.86
}

/// The colour of a spot of the pet: flat and clean, with soft drawn patches.
#[inline(always)]
pub fn paint(c: &Coat, p: &Pose, look: (f32, f32), s: &Spot) -> V3 {
    let (main, more, ear) = (rgb(c.main), rgb(c.more), rgb(c.ear));
    let sock = rgb(if c.kind == Kind::Panda { 0x5A352B } else { 0x4A2A22 });
    let brown = rgb(0x4B3A36);
    let fine = s.px * 0.5; // half a pixel, in units
    // The same for things measured in parts of a round limb or of the face.
    let on = |edge: f32, x: f32| smooth(edge - fine / 9.0, edge + fine / 9.0, x);
    let under = |x: f32, edge: f32| 1.0 - on(edge, x);
    // Fur has no hard edges: where two colours meet they run into each other, `w` to each side.
    let fade = |edge: f32, w: f32, x: f32| smooth(edge - w, edge + w, x);
    let within = |x: f32, edge: f32, w: f32| 1.0 - fade(edge, w, x);
    let mut shoulder = None;
    if c.wear == wear::JUMPER && p.tuck < 0.5 && let Some(knit) = wear::knit(c, p, s) { return knit; }
    match s.is {
        Is::Collar => return rgb(c.collar.unwrap_or(0)),
        Is::Toy(BELL) => return rgb(0xF6C445),
        Is::Toy(k) => return super::toys::paint(k, s),
        Is::Worn(k) => return wear::paint(k, s, c),
        Is::Nose => return mix3(rgb(0x2B2020), v(1.0, 1.0, 1.0), 0.75 * (1.0 - smooth(0.0, 0.35, ((s.n.z - 0.62).powi(2) + (s.n.y - 0.1).powi(2)).sqrt()))),
        // A stripe that is widest on the back and runs out to a point on the side.
        // The front legs begin in the same fur, so a bib or a patch runs over them.
        Is::Body | Is::Leg(0 | 1) if s.is == Is::Body || s.t < 0.62 => {
            let (x, z) = (p.chest_x - p.hip_x, p.chest_z - p.hip_z);
            let long = far(x, z).max(0.1);
            let along = ((s.at.x - p.hip_x) * x + (s.at.z - p.hip_z) * z) / long;
            let down = (1.0 - (s.n.z * x - s.n.x * z) / long) * 0.5; // 0 on the back, 1 at the belly
            // On the chest, seen from the front: to its left and up.
            let (cy, cz) = (s.at.y, s.at.z - p.chest_z + 4.6);
            // A round bib that runs out into the fur, on the chest and not between the legs.
            let upright = smooth(0.35, 0.75, z / long); // on all fours the chest is under the head, and has no bib
            let bib = upright * fade(0.55, 0.22, s.n.x) * within(far(cy / 8.0, (cz - 3.4) / 8.6), 0.86, 0.26);
            let coat = match c.fur {
                Fur::Plain => main,
                Fur::White => mix3(main, more, smooth(0.45, 0.9, down)),
                Fur::Tabby => {
                    let band = ((along + 30.0) / 5.4).fract() - 0.5;
                    mix3(main, more, within(band.abs(), 0.20 * (1.0 - down * 1.55).max(-1.0), 0.09))
                }
                Fur::Tuxedo => if c.kind == Kind::Panda { main } else { mix3(main, more, bib.max((1.0 - upright) * within((s.at.y.abs() - (along - long * 0.45).max(0.0) * 0.75) / 12.0, 0.0, 0.11) * fade(0.35, 0.10, down))) },
                // A heart on each hip.
                Fur::Calico if c.sign == Sign::Patch => {
                    let q = mix3(main, more, on(0.15, s.n.y.abs()) * within(heart((s.at.x - p.hip_x - 1.5) / 5.2, (s.n.z * 9.0 - 3.0) / 5.2), 0.0, 0.16));
                    if c.kind == Kind::Cat { mix3(q, brown, within(far(s.at.x - p.chest_x + 1.0, s.at.z - p.chest_z - 5.0) / 12.0, 5.0 / 12.0, 0.11)) } else { q }
                }
                Fur::Calico => {
                    let spot = |x: f32, y: f32, r: f32| within(((s.at.x - x).powi(2) + (s.at.y - y).powi(2) + (s.at.z - 21.0).powi(2) * 0.7).sqrt() / 12.0, r / 12.0, 0.11);
                    let q = mix3(main, more, spot(-9.0, -5.0, 8.5).max(spot(-3.0, 9.0, 6.5)));
                    if c.kind == Kind::Cat { mix3(q, brown, spot(3.5, -8.0, 5.0)) } else { q }
                }
                Fur::Points => mix3(main, more, smooth(-6.0, -20.0, s.at.x) * 0.55),
            };
            let pale = rgb(0xFFF6E8);
            let coat = match c.sign {
                Sign::Cream => mix3(coat, pale, bib.max((1.0 - upright) * fade(0.72, 0.13, down + 0.10 * s.n.x))),
                Sign::Moon => mix3(coat, more, bib * 0.85),
                _ => coat,
            };
            if s.is == Is::Body { return coat; }
            shoulder = Some((coat, upright));
        }
        _ => {}
    }
    match s.is {
        Is::Leg(i) => {
            let pale = rgb(0xFFF6E8);
            let leg = match (c.fur, c.kind) {
                _ if c.sign == Sign::Mitts && s.t > 0.74 => mix3(more, pale, fade(0.84, 0.08, s.t)),
                _ if c.sign == Sign::Cream && s.t > 0.68 => mix3(main, pale, fade(0.79, 0.10, s.t)),
                (_, Kind::Fox) => mix3(main, sock, fade(0.60, 0.20, s.t)),
                (_, Kind::Panda) => mix3(main, sock, fade(0.62, 0.20, s.t)),
                (Fur::Tuxedo, _) => mix3(main, more, fade(0.70, 0.10, s.t)),
                (Fur::Tabby, _) if c.sign != Sign::Cream && i > 1 => { let band = |at: f32| within((s.t - at).abs(), 0.045 * (1.0 - s.side.abs() * 0.4), 0.03); mix3(main, more, band(0.42)) }
                (Fur::Points, _) => mix3(main, more, smooth(0.35, 0.72, s.t)),
                _ => main,
            };
            // Sitting, the hind paws are tucked in beside it in the fur of the body, so that two paws stand in front.
            let sits = smooth(0.35, 0.75, (p.chest_z - p.hip_z) / far(p.chest_x - p.hip_x, p.chest_z - p.hip_z).max(0.1));
            if i > 1 { return mix3(leg, main, sits); }
            return shoulder.map_or(leg, |(coat, up)| mix3(leg, coat, up * (1.0 - smooth(0.26, 0.60, s.t))));
        }
        Is::Tail => {
            return match (c.fur, c.kind) {
                (_, Kind::Panda) => mix3(main, rgb(0xFBE3C6), within(((s.t * 5.0).fract() - 0.5).abs(), 0.21, 0.12)),
                (_, Kind::Fox) => mix3(main, more, fade(0.66, 0.13, s.t - 0.05 * s.side * s.side)),
                (Fur::Tuxedo, _) => mix3(main, more, fade(0.80, 0.08, s.t)),
                (Fur::Tabby, _) => mix3(main, more, within(((s.t * 6.0 + 0.1).fract() - 0.5).abs(), 0.19, 0.10).max(on(0.93, s.t))),
                (Fur::Calico, _) => mix3(more, main, if c.kind == Kind::Dog { fade(0.72, 0.12, s.t) } else { within(s.t, 0.42, 0.12) }),
                (Fur::Points, _) => mix3(main, more, 0.4 + 0.6 * smooth(0.0, 0.30, s.t)),
                _ => main,
            };
        }
        _ => {}
    }

    // The head. Everything is drawn on one round face, so it stays whole however the head turns.
    let f = s.face;
    let (side, up) = (angle(f.y, f.x.max(0.02)), angle(f.z, (1.0 - f.z * f.z).max(0.0).sqrt()));
    let wide = side.abs();
    let mut col = main;
    let ball = |y: f32, z: f32, ry: f32, rz: f32| far((side - y) / ry, (up - z) / rz);
    let twin = |y: f32, z: f32, ry: f32, rz: f32| far((wide - y) / ry, (up - z) / rz);
    let front = on(0.0, f.x);
    match (c.fur, c.kind) {
        (Fur::Tabby, _) => {
            // Three strokes on the brow, thin at their ends.
            let stroke = |x: f32, half: f32, at: f32, long: f32| { let q = ((up - at) / long).abs(); within(x.abs(), half * (1.0 - q * q), 0.03) * under(q, 1.0) };
            let brow = stroke(side, 0.055, 0.72, 0.30).max(stroke(wide - 0.24 - (up - 0.7) * 0.16, 0.05, 0.70, 0.24));
            // And a pale muzzle.
            col = mix3(mix3(col, more, brow * 0.85), mix3(main, rgb(0xFFF6E8), if c.sign == Sign::Cream { 1.0 } else { 0.75 }), front * within(ball(0.0, -0.45, 0.36, 0.26), 0.9, 0.28));
        }
        (Fur::Tuxedo, Kind::Panda) => {
            // Small brows, round cheeks and a muzzle, each with a warm light fur around it, so the orange runs into the white.
            let (brow, cheek, chin) = (twin(0.42, 0.44, 0.17, 0.12), twin(0.88, -0.36, 0.26, 0.26), ball(0.0, -0.45, 0.36, 0.26));
            let near = |w: f32, at: f32| within(brow, at, w).max(within(cheek, at, w)).max(within(chin, at, w)) * front;
            col = mix3(mix3(col, rgb(0xEFA878), near(0.40, 1.1) * 0.7), more, near(0.26, 0.9));
        }
        (Fur::Tuxedo, Kind::Fox) => col = mix3(col, more, front * within(twin(0.80, -0.40, 0.34, 0.30), 0.9, 0.28).max(within(ball(0.0, -0.46, 0.40, 0.28), 0.9, 0.28))),
        (Fur::Tuxedo, _) => col = mix3(col, more, front * within(ball(0.0, -0.60, 0.70, 0.46), 1.0, 0.18).max(within(wide + (up + 0.3) * 0.10, 0.10, 0.09) * within(up, 0.50, 0.20))),
        (Fur::Calico, Kind::Dog) => col = mix3(col, more, front * within(ball(0.50, 0.12, 0.42, 0.50), 1.0, 0.24)),
        (Fur::Calico, _) => { col = mix3(col, more, within(ball(0.98, 0.95, 0.72, 0.52), 1.0, 0.24)); col = mix3(col, brown, within(ball(-0.98, 0.95, 0.72, 0.52), 1.0, 0.24)); }
        (Fur::Points, _) => col = mix3(col, more, 0.80 * (1.0 - smooth(0.35, 1.15, ball(0.0, -0.30, 0.52, 0.46)))),
        (_, Kind::Bear) => col = mix3(col, more, within(ball(0.0, -0.44, 0.40, 0.28), 0.95, 0.24) * front),
        _ => {}
    }
    if let Is::Ear(left) = s.is {
        let coat = match (c.fur, c.kind) {
            (_, Kind::Dog) => more,
            (Fur::Points, _) => mix3(main, more, smooth(0.02, 0.40, s.t)),
            (Fur::Calico, _) => if left { more } else { brown },
            (_, Kind::Fox) => mix3(main, sock, fade(0.55, 0.18, s.t - 0.10 * s.side * s.side)),
            _ => main,
        };
        // The inside, a smaller ear in the ear, only from the front.
        let front = smooth(-0.05, 0.45, s.n.x);
        let inner = match c.kind {
            Kind::Dog => 0.0,
            _ if c.shape.ear == Ears::Lop && !left => 0.0, // the one that hangs shows its back
            Kind::Bunny => within(far(s.side / 0.62, (s.t - 0.52) / 0.42), 0.82, 0.28),
            Kind::Bear | Kind::Panda => within((s.n.y * s.n.y + s.n.z * s.n.z).sqrt(), 0.64, 0.18),
            _ => within(s.side.abs(), 0.56, 0.12) * smooth(0.34, 0.60, s.t) * under(s.t, 0.93),
        };
        // It grows out of the fur of the head, so the two colours have no line between them.
        let grown = match c.shape.ear { Ears::Up(..) | Ears::Lop => smooth(0.0, 0.42, s.t), _ => if c.kind == Kind::Dog { smooth(12.5, 16.0, far(s.at.y, s.at.z) / HEAD) } else { smooth(14.5, 20.0, far(s.at.y, s.at.z) / HEAD) } };
        return mix3(mix3(col, coat, grown), ear, inner * front);
    }
    if f.x < 0.0 { return col; }
    let night = col.dot(v(0.3, 0.6, 0.1)) < 0.3;

    // Round eyes and nothing around them: no blush, no lips. More than that looks like a doll, not like a kitten. One size for every animal.
    let ((ey, ez), size) = (c.shape.eye, EYE);
    let hand = if side < 0.0 { -1.0 } else { 1.0 };
    // Their sine and cosine, for such small angles.
    let (sin, cos) = (|a: f32| a * (1.0 - a * a / 6.0 * (1.0 - a * a / 20.0)), |a: f32| 1.0 - a * a / 2.0 * (1.0 - a * a / 12.0 * (1.0 - a * a / 30.0)));
    let (sy, cy, sz, cz) = (sin(ey) * hand, cos(ey), sin(ez), cos(ez));
    let (dx, dz) = ((f.y * cy - f.x * sy) / size, (f.z * cz - (f.x * cy + f.y * sy) * sz) / size);
    // An eye that is seen from the side is drawn wider that way: so it stays nearly round from everywhere, and never looks cross.
    let near = dx * dx + dz * dz < 6.0; // most of the head is far from it
    let (dx, dz) = if !near { (dx, dz) } else {
        let (ox, oz) = (s.eye.y * cy - s.eye.x * sy, s.eye.z * cz - (s.eye.x * cy + s.eye.y * sy) * sz);
        let (flat, thin) = (far(ox, oz).max(1e-3), s.eye.x * cy * cz + s.eye.y * sy * cz + s.eye.z * sz);
        let (ox, oz) = (ox / flat, oz / flat);
        let out = (dx * ox + dz * oz) * (1.0 - thin.clamp(0.4, 1.0)) * 0.80 * smooth(0.30, 0.62, thin);
        (dx - out * ox, dz - out * oz)
    };
    let soft = s.px / FACE / size * 0.6;
    let disc = |x: f32, z: f32, r: f32| 1.0 - smooth(r - soft, r + soft, far(dx - x, dz - z));
    let open = p.eyes.clamp(0.0, 1.0);
    if !near {
    } else if p.dizzy > 0.5 {
        // Its head spins: a turning curl in each eye.
        let out = far(dx, dz);
        let curl = ((out * 1.9 - dz.atan2(dx) / std::f32::consts::TAU - (p.dizzy - 1.0) * 60.0).rem_euclid(1.0) - 0.5).abs();
        let ink = if night { rgb(c.eye) } else { rgb(0x2A1C1A) };
        col = mix3(col, ink, smooth(0.20 + soft, 0.20 - soft, curl) * disc(0.0, 0.0, 1.05));
    } else if open > 0.12 {
        // It closes from above and from below, to a line a little under the middle.
        let (top, low) = (mix(-0.25, 1.1, open), mix(-0.25, -1.1, open));
        let slit = smooth(top + soft, top - soft, dz - dx * dx * 0.12) * smooth(low - soft, low + soft, dz);
        let ink = rgb(0x17100F);
        let (lx, lz) = (look.0 * 0.12, look.1 * 0.10);
        // A thin ring of colour, a wide dark middle, one round shine.
        let mut e = ink;
        if c.kind == Kind::Cat || c.id == OWN { e = mix3(rgb(if c.sign == Sign::Odd && side < 0.0 { 0xF0B840 } else { c.eye }), ink, disc(lx, lz, 0.73)); }
        e = mix3(e, v(1.0, 1.0, 1.0), disc(lx * 1.3 - 0.22, lz * 1.3 + 0.29, 0.21));
        col = mix3(col, e, disc(0.0, 0.0, 1.0) * slit);
    } else {
        // Shut: a bow up when it is glad, a bow down when it sleeps.
        let dz = if p.head_z < 6.0 && p.tuck < 0.5 { -dz - 0.10 } else { dz };
        let bow = ((far(dx, dz + 0.42) - 0.74).abs() - 0.15).max(-(dz + 0.14));
        col = mix3(col, if night { rgb(c.eye) } else { rgb(0x4A2E2A) }, 1.0 - smooth(-soft, soft, bow));
    }

    // Nothing but a small nose, till it meows.
    let own = c.kind != Kind::Dog;
    let nz = if own { -0.31 } else { -0.34 };
    let m = p.mouth.clamp(0.0, 1.0);
    if m > 0.05 {
        // A kitten's mouth: wide above, round below, two teeth from its upper edge and the tongue in it.
        let (top, half, deep) = (nz - 0.055, 0.16 + 0.05 * m, 0.47 * m);
        let q = (top - up) / deep; // 0 at the upper edge, 1 at the chin
        let edge = |grow: f32| under(wide / (half + grow), (1.0 - q.clamp(0.0, 1.0).powi(3)).sqrt() * (1.0 - 0.25 * q.max(0.0))) * on(-grow * 3.0, q) * under(q, 1.0 + grow);
        let tongue = under(far(side / (half * 0.62), (q - 0.86) / 0.36), 1.0);
        let tooth = under((wide - half * 0.56).abs() / 0.045 + q / 0.36, 1.0);
        let inside = mix3(mix3(rgb(0xB3243A), rgb(0xFF8FA0), tongue), v(1.0, 1.0, 1.0), tooth);
        col = mix3(col, inside, edge(0.0));
    }
    if own {
        let q = far(wide / 0.118, (up - nz) / 0.080) + ((nz - up) * 3.0 + wide * 2.0).max(0.0);
        col = mix3(col, rgb(if !matches!(c.kind, Kind::Cat | Kind::Bunny) { 0x2B2020 } else if night && c.fur == Fur::Plain { 0x946672 } else { 0xEE8794 }), under(q, 1.0));
    }
    col
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each animal has something of its own.
    #[test]
    fn each_one_is_its_own() {
        for (i, a) in COATS.iter().enumerate() { for b in &COATS[..i] { assert!((a.sign, a.shape) != (b.sign, b.shape) || a.kind != b.kind, "{} is built as {}", a.id, b.id); } }
    }

    /// Every animal has eyes of one size, and the orange of the red panda runs into its white.
    #[test]
    fn eyes_of_one_size_and_soft_fur() {
        let front = |id: &str| { let (c, mut k) = (coat(id), Canvas::new()); k.draw(&build(&Pose::STAND, c, -1.57, None), 3.0, c, &Pose::STAND, (0.0, 0.0)); k };
        let wide = |id: &str| { let k = front(id); k.px.chunks(k.w * 4).map(|r| r.chunks(4).filter(|q| q[3] == 255 && q[0] < 32 && q[1] < 32 && q[2] < 40).count()).max().unwrap() };
        let all: Vec<usize> = ["fox", "bunny", "bear", "puppy", "panda"].map(wide).into();
        assert!(all.iter().max().unwrap() - all.iter().min().unwrap() <= 3, "{all:?}");
        let k = front("panda");
        let soft = k.px.chunks(4).filter(|q| q[3] == 255 && q[2] > 205 && (70..205).contains(&q[0])).count();
        assert!(soft > 2200, "hard edges: {soft}");
    }

    /// Eyes and a nose, nothing else. The mouth is there when it opens, red with white teeth.
    #[test]
    fn a_mouth_only_when_it_meows() {
        let (coal, mut p) = (coat("coal"), Pose::STAND);
        let red = |p: &Pose| { let mut c = Canvas::new(); c.draw(&build(p, coal, -1.57, None), 3.0, coal, p, (0.0, 0.0)); c.px.chunks(4).filter(|q| q[2] > 120 && q[1] < 90 && q[3] == 255).count() };
        assert!(red(&p) < 5, "at most an edge of the ring of an eye");
        p.mouth = 1.0;
        assert!(red(&p) > 20);
    }
}
