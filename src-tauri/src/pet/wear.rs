//! What it wears, and the animal that he makes himself: its build, its pattern and its colours. No window code here.

use super::body::{Coat, Fur, HEAD, Kind, Pose, Shape, Sign, rgb};
use super::draw::*;

/// What it can wear, one at a time: an id, a name, and if it can have another colour. The place in this list is `Coat::wear`,
/// and what the pet is told. New ones go at the end, before the last.
pub const WEARS: [(&str, &str, bool); 17] = [("none", "None", false), ("bow", "Bow", true), ("santa", "Santa hat", false), ("cape", "Cape", true), ("scarf", "Scarf", true), ("jumper", "Jumper", true), ("beanie", "Beanie", true),
    ("flowers", "Flowers", false), ("frog", "Frog hat", false), ("berry", "Strawberry", false), ("party", "Party hat", true), ("wizard", "Wizard hat", true), ("crown", "Crown", false), ("phones", "Headphones", true), ("wings", "Wings", false),
    ("bag", "Backpack", true), ("daily", "One a day", false)];
pub const BOW: u8 = 1;
const SANTA: u8 = 2;
pub const CAPE: u8 = 3;
const SCARF: u8 = 4;
pub const JUMPER: u8 = 5;
const BEANIE: u8 = 6;
const FLOWERS: u8 = 7;
const FROG: u8 = 8;
const BERRY: u8 = 9;
const PARTY: u8 = 10;
const WIZARD: u8 = 11;
const CROWN: u8 = 12;
const PHONES: u8 = 13;
const WINGS: u8 = 14;
const BAG: u8 = 15;
/// Another piece every day. The window makes one of the others of it (`of_day`).
pub const DAILY: u8 = 16;
/// The piece of this day. In December the Santa hat has every third day.
pub fn of_day(day: i32, month: u32) -> u8 { if month == 12 && day.rem_euclid(3) == 0 { SANTA } else { let n = day.rem_euclid(DAILY as i32 - 2) as u8 * 3 % (DAILY - 2); if n == 0 { BOW } else { n + 2 } } }
/// These lie where the collar would be.
pub fn at_neck(wear: u8) -> bool { matches!(wear, CAPE | SCARF | JUMPER) }

/// The colours of the clothes. The first is the one a piece comes with.
pub const DYES: [(&str, &str, u32); 10] = [("own", "Its own", 0), ("red", "Red", 0xD63A48), ("orange", "Orange", 0xF08A3C), ("yellow", "Yellow", 0xF2C64C), ("green", "Green", 0x5BAF74), ("blue", "Blue", 0x4C8FDB), ("purple", "Purple", 0x8E68CC), ("pink", "Pink", 0xF0587C), ("white", "White", 0xF7F2EA), ("black", "Black", 0x33323C)];
/// The colour of what it wears now, and a second one for its seams.
pub fn dyed(c: &Coat) -> (V3, V3) {
    let own = match c.wear { BOW => 0xF0587C, SCARF => 0xE0574F, JUMPER => 0x5C86C9, BEANIE => 0xE9A23B, PARTY => 0x59B7D6, WIZARD => 0x6A55B8, PHONES => 0xF4A6BC, BAG => 0x3FA79A, _ => 0xD63A48 };
    let main = rgb(if c.dye == 0 { own } else { DYES[(c.dye as usize).min(DYES.len() - 1)].2 });
    let light = main.dot(v(0.3, 0.6, 0.1)) > 0.8;
    (main, if light { mix3(main, rgb(0xB9A894), 0.42) } else { mix3(main, rgb(0xFFF6E8), 0.72) })
}

/// Its colours: an id, a name, the colour.
pub const FURS: [(&str, &str, u32); 14] = [
    ("coal", "Black", 0x17161B), ("grey", "Grey", 0x929BA9), ("silver", "Silver", 0xD5DAE2), ("white", "White", 0xFFFDF9), ("cream", "Cream", 0xF1E4CF), ("yellow", "Yellow", 0xF5CE62), ("ginger", "Ginger", 0xF6963C),
    ("rust", "Rust", 0xC9572E), ("brown", "Brown", 0x9A6844), ("cocoa", "Cocoa", 0x5A4438), ("pink", "Pink", 0xF4A6BC), ("lilac", "Lilac", 0xB79CE0), ("blue", "Blue", 0x7FA8E8), ("mint", "Mint", 0x8FD0B5),
];
pub const EYES: [(&str, &str, u32); 9] = [("amber", "Amber", 0xF2C14B), ("green", "Green", 0x8CCB6E), ("jade", "Jade", 0x3FA583), ("sky", "Sky", 0x6CB8EA), ("blue", "Blue", 0x3F7FE0), ("violet", "Violet", 0x9A72E0), ("pink", "Pink", 0xEE7FA8), ("copper", "Copper", 0xC9743A), ("silver", "Silver", 0xC8D2DC)];
pub const BUILDS: [(&str, &str, Kind); 6] = [("cat", "Cat", Kind::Cat), ("fox", "Fox", Kind::Fox), ("bunny", "Bunny", Kind::Bunny), ("bear", "Bear", Kind::Bear), ("puppy", "Puppy", Kind::Dog), ("panda", "Red panda", Kind::Panda)];
pub const PATTERNS: [(&str, &str, Fur); 5] = [("plain", "Plain", Fur::Plain), ("stripes", "Stripes", Fur::Tabby), ("socks", "Socks", Fur::Tuxedo), ("patches", "Patches", Fur::Calico), ("mask", "Mask", Fur::Points)];
/// Its id among the animals.
pub const OWN: &str = "own";

/// The animal he made: a place in each of the lists above.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Own { pub build: u8, pub pattern: u8, pub main: u8, pub more: u8, pub eye: u8 }
impl Default for Own { fn default() -> Self { Own { build: 0, pattern: 2, main: 11, more: 3, eye: 5 } } }
impl Own {
    pub fn coat(self) -> Coat {
        let at = |i: u8, n: usize| (i as usize).min(n - 1);
        let (main, more) = (FURS[at(self.main, FURS.len())].2, FURS[at(self.more, FURS.len())].2);
        let light = rgb(main).dot(v(0.3, 0.6, 0.1)) > 0.86;
        let soft = mix3(rgb(main), rgb(0xF7A9B4), 0.62);
        let soft = if (soft - rgb(main)).len() < 0.12 { mix3(soft, v(1.0, 0.94, 0.92), 0.55) } else { soft };
        let ear = [soft.x, soft.y, soft.z].iter().fold(0, |n, c| n << 8 | (c * 255.0) as u32);
        Coat { id: OWN, name: "My own", kind: BUILDS[at(self.build, BUILDS.len())].2, fur: PATTERNS[at(self.pattern, PATTERNS.len())].2, main, more, ear, eye: EYES[at(self.eye, EYES.len())].2, collar: None, rim: if light { 0xD8CFC8 } else { 0xFBF8F1 }, wear: 0, dye: 0, shape: Shape::soft(BUILDS[at(self.build, BUILDS.len())].2), sign: Sign::None }
    }
}

/// How each bit of it is painted.
const DYE: u8 = 0;
const SEAM: u8 = 1;
const FLUFF: u8 = 2;
const BENT: u8 = 3; // the wings of a bow: darker towards the knot
const RED: u8 = 4;
const GREEN: u8 = 5;
const EYE: u8 = 6;
const SEEDS: u8 = 7;
const LEAF: u8 = 8;
const GOLD: u8 = 9;
const GEM: u8 = 10;
const BANDS: u8 = 11;
const STARS: u8 = 12;
const FEATHER: u8 = 13;
const DARK: u8 = 14;
const STRAP: u8 = 15;
const PETAL: u8 = 20; // and the two after it, each another colour

/// Its clothes, over the finished body. `o` brings a place of the body into the picture, `head` is the frame of the head.
pub fn parts(p: &Pose, coat: &Coat, o: &dyn Fn(V3) -> V3, head: &Frame, plump: f32, out: &mut Vec<Part>) {
    // Rolled up as a ball it has them under itself.
    if coat.wear == 0 || p.tuck >= 0.5 { return; }
    let h = |x: f32, y: f32, z: f32| head.out(v(x, y, z) * HEAD);
    let mut run = 59u8;
    let mut put = |new: bool, is: u8, a: V3, b: V3, ra: f32, rb: f32, own: f32, ta: f32, tb: f32| { run += new as u8; out.push(Part { a, b, ra, rb, is: Is::Worn(is), run, melt: 0.0, own, ta, tb }); };
    // A ring of `n` pieces: around the neck, or around the head at a height.
    let neck = |i: usize, n: usize, wide: f32| { let a = i as f32 / n as f32 * std::f32::consts::TAU; h(-2.2 + a.cos() * 9.9 * wide, a.sin() * 10.2 * wide, -13.4 - a.cos() * 2.2) };
    let low = |q: V3| q - head.u * 1.4;
    let round = |i: usize, n: usize, wide: f32, z: f32| { let a = i as f32 / n as f32 * std::f32::consts::TAU; h(1.4 + a.cos() * wide, a.sin() * wide, z - a.cos() * 1.6) };
    // The trunk: a line from the hips to the chest, and what is up from the back.
    let (hip, chest) = (v(p.hip_x, p.hip_y, p.hip_z), v(p.chest_x, 0.0, p.chest_z));
    let along = (chest - hip).unit();
    let over = v(-along.z, 0.0, along.x);
    let curled = p.head_z <= 9.0;
    // A hat is a little smaller between long ears.
    let k = if coat.kind == Kind::Bunny { 0.8 } else { 1.0 };
    const TOP: f32 = 14.2; // where the brow ends
    match coat.wear {
        CAPE => {
            // It lies on the back from the neck to behind the hips, and the free end goes with the wind of the tail. A tail that stands up comes
            // out behind it, one on the ground lies under its seam: never through it.
            let wind = p.bend[1];
            let up = smooth(0.0, 0.45, p.tail);
            let sits = smooth(0.35, 0.8, along.z);
            let end = mix(mix(1.5, 9.5, sits), -4.6, up);
            let floor = mix(mix(5.0, 11.0, sits), 3.0, up);
            let at = |side: f32, t: f32| {
                let r = plump * mix(p.chest_r * 0.74, p.hip_r, smooth(0.0, 0.5, t)) + 0.7 + 1.2 * smooth(0.6, 1.0, t) + side.abs() * mix(1.0, 3.0, smooth(0.3, 0.8, t)); // over the thighs too
                let turn = side * mix(0.70, mix(1.65, 1.20, sits.max(up)), smooth(0.0, 0.7, t));
                let free = smooth(0.62, 1.0, t) * sits.max(up); // asleep it lies on it as a blanket
                // Its corners hang lower than its middle.
                let base = mix3(chest + along * 4.6, hip - along * (end + side * side * mix(1.0, 4.0, sits.max(up))), t);
                let mut q = base + over * (turn.cos() * r + free * (1.0 + wind[1].abs() * 4.0)) + v(0.0, turn.sin() * r * (1.0 + free * 0.20) + free * wind[0] * 7.0, 0.0);
                q.z = q.z.max(floor);
                o(q)
            };
            // Close together, so that the cloth has no ridges.
            let (wide, n) = (5i32, 6);
            for j in -wide..=wide {
                let side = j as f32 / wide as f32;
                for i in 0..n { let (a, b) = (i as f32 / n as f32, (i + 1) as f32 / n as f32); put(j == -wide && i == 0, DYE, at(side, a), at(side, b), 3.1, 3.1, 5.0, a, b); }
            }
            // The seam, so that the edge is one line.
            for j in -wide..wide { put(false, DYE, at(j as f32 / wide as f32, 1.0), at((j + 1) as f32 / wide as f32, 1.0), 3.1, 3.1, 5.0, 1.0, 1.0); }
            if !curled { for i in 0..12 { put(i == 0, DYE, low(neck(i, 12, 1.02)), low(neck(i + 1, 12, 1.02)), 1.6 * HEAD, 1.6 * HEAD, 0.0, 0.0, 0.0); } }
        }
        SCARF if !curled => {
            // The two ends hang from a knot at the side of the chest and follow late.
            let lag = p.bend[2][0] * 3.0;
            for (n, (y, long)) in [(3.4, 13.0), (7.0, 10.0)].into_iter().enumerate() {
                let (a, b) = (h(7.0, 4.6, -14.6), h(7.6, y + lag, -14.6 - long));
                put(n == 0, BANDS, a, b, 2.0, 2.9, 0.0, 0.0, 1.0);
            }
            for i in 0..14 { put(i == 0, BANDS, low(neck(i, 14, 1.06)), low(neck(i + 1, 14, 1.06)), 2.9 * HEAD, 2.9 * HEAD, 0.0, i as f32 * 0.5, (i + 1) as f32 * 0.5); }
            put(true, DYE, h(7.6, 4.6, -14.4), h(7.6, 4.6, -15.4), 2.7, 2.7, 0.0, 0.0, 0.0);
        }
        // The jumper itself is the fur in another colour (body.rs), so nothing can go through it. Here is its thick neck.
        JUMPER if !curled => for i in 0..12 { put(i == 0, SEAM, low(neck(i, 12, 1.0)), low(neck(i + 1, 12, 1.0)), 2.3 * HEAD, 2.3 * HEAD, 0.0, 0.0, 0.0); },
        SANTA => {
            let wide = 7.4 * k;
            // The red bag leans over, and its tip hangs beside the ear with the way the head goes.
            let lag = p.bend[2][0] * 4.0;
            let mut last = (h(1.5, 0.0, TOP), wide * 0.96);
            for (i, (x, y, z, r)) in [(0.6, -0.4, 4.4, 6.6), (-1.0, -2.2, 9.0, 4.9), (-2.2, -6.4, 12.4, 3.4), (-2.0, -11.6, 12.6, 2.4), (-1.2, -15.6, 9.4, 1.8)].into_iter().enumerate() {
                let next = (h(x, y * k + lag * i as f32 * 0.25, TOP + z * k), r * k);
                put(i == 0, RED, last.0, next.0, last.1 * HEAD, next.1 * HEAD, 2.0, i as f32 / 5.0, (i + 1) as f32 / 5.0);
                last = next;
            }
            put(true, FLUFF, last.0, last.0, 3.3 * HEAD, 3.3 * HEAD, 0.0, 0.0, 0.0);
            for i in 0..10 { put(i == 0, FLUFF, round(i, 10, wide, TOP), round(i + 1, 10, wide, TOP), 2.5 * HEAD, 2.5 * HEAD, 0.0, 0.0, 0.0); }
        }
        BEANIE => {
            let wide = 8.0 * k;
            put(true, DYE, h(1.0, 0.0, TOP + 0.4), h(0.4, 0.0, TOP + 3.6 * k), 8.4 * k * HEAD, 7.0 * k * HEAD, 3.0, 0.0, 1.0);
            put(true, FLUFF, h(0.2, 0.0, TOP + 12.6 * k), h(0.2, 0.0, TOP + 12.6 * k), 3.6 * HEAD, 3.6 * HEAD, 0.0, 0.0, 0.0);
            for i in 0..12 { put(i == 0, SEAM, round(i, 12, wide, TOP + 0.4), round(i + 1, 12, wide, TOP + 0.4), 2.2 * HEAD, 2.2 * HEAD, 0.0, 0.0, 0.0); }
        }
        FROG => {
            put(true, GREEN, h(1.6, 3.2 * k, TOP + 0.6), h(1.6, -3.2 * k, TOP + 0.6), 7.4 * k * HEAD, 7.4 * k * HEAD, 3.0, 0.0, 1.0);
            for side in [1.0f32, -1.0] {
                put(false, GREEN, h(2.4, side * 5.6 * k, TOP + 6.6 * k), h(2.4, side * 5.6 * k, TOP + 6.6 * k), 3.9 * k * HEAD, 3.9 * k * HEAD, 3.0, 0.0, 0.0);
                put(true, EYE, h(4.6, side * 5.8 * k, TOP + 7.2 * k), h(4.6, side * 5.8 * k, TOP + 7.2 * k), 2.7 * k * HEAD, 2.7 * k * HEAD, 0.0, 0.0, 0.0);
            }
        }
        BERRY => {
            put(true, SEEDS, h(1.4, 0.0, TOP - 0.2), h(0.6, 0.0, TOP + 5.6 * k), 8.6 * k * HEAD, 5.4 * k * HEAD, 3.0, 0.0, 1.0);
            for i in 0..5 { let a = i as f32 / 5.0 * std::f32::consts::TAU + 0.3; put(i == 0, LEAF, h(0.4, 0.0, TOP + 10.6 * k), h(0.4 + a.cos() * 5.2 * k, a.sin() * 5.2 * k, TOP + 8.8 * k), 1.7 * k, 1.0 * k, 1.0, 0.0, 1.0); }
            put(false, LEAF, h(0.4, 0.0, TOP + 10.6 * k), h(-0.4, -1.4, TOP + 14.6 * k), 1.2 * k, 1.0 * k, 0.0, 0.0, 1.0);
        }
        PARTY => {
            // A little to one side, as after a long party.
            let tip = h(-0.4, -4.4 * k, TOP + 17.0 * k);
            put(true, BANDS, h(1.6, -1.0, TOP + 0.6), tip, 6.4 * k * HEAD, 1.0, 0.0, 0.0, 3.0);
            put(true, FLUFF, tip, tip, 3.0 * HEAD, 3.0 * HEAD, 0.0, 0.0, 0.0);
        }
        WIZARD => {
            let lag = p.bend[2][0] * 3.0;
            for i in 0..14 { put(i == 0, DYE, round(i, 14, 11.0 * k, TOP + 0.6), round(i + 1, 14, 11.0 * k, TOP + 0.6), 1.5 * HEAD, 1.5 * HEAD, 0.0, 0.0, 0.0); }
            put(false, DYE, h(1.4, 0.0, TOP + 0.8), h(1.4, 0.0, TOP + 0.8), 9.4 * k * HEAD * 0.92, 9.4 * k * HEAD * 0.92, 2.0, 0.0, 0.0);
            let mut last = (h(1.2, 0.0, TOP + 3.0), 7.0);
            for (i, (x, y, z, r)) in [(0.4, 0.0, 10.0, 4.8), (-1.0, -1.6 - lag * 0.5, 16.0, 3.0), (-1.6, -5.4 - lag, 20.0, 1.3)].into_iter().enumerate() {
                let next = (h(x, y * k, TOP + z * k), r * k);
                put(i == 0, STARS, last.0, next.0, last.1 * k * HEAD, next.1 * HEAD, 2.0, i as f32 / 3.0, (i + 1) as f32 / 3.0);
                last = next;
            }
            for i in 0..12 { put(i == 0, GOLD, round(i, 12, 7.0 * k, TOP + 3.4), round(i + 1, 12, 7.0 * k, TOP + 3.4), 1.1 * HEAD, 1.1 * HEAD, 0.0, 0.0, 0.0); }
        }
        CROWN => {
            let wide = 6.6 * k;
            for i in 0..12 { put(i == 0, GOLD, round(i, 12, wide, TOP + 1.6), round(i + 1, 12, wide, TOP + 1.6), 1.9 * HEAD, 1.9 * HEAD, 0.0, 0.0, 0.0); }
            for i in 0..6 { put(false, GOLD, round(i, 6, wide, TOP + 2.0), round(i, 6, wide * 1.12, TOP + 7.4 * k), 2.3 * HEAD, 0.9 * HEAD, 0.0, 0.0, 1.0); }
            for i in 0..6 { let at = round(i, 6, wide * 1.14, TOP + 8.0 * k); put(i == 0, GEM, at, at, 1.4 * HEAD, 1.4 * HEAD, 0.0, 0.0, 0.0); }
        }
        FLOWERS => {
            // Eight flowers around the brow, each of five petals and a yellow middle, on a green stem.
            let wide = 9.2;
            for i in 0..12 { put(i == 0, LEAF, round(i, 12, wide, TOP - 1.4), round(i + 1, 12, wide, TOP - 1.4), 1.1, 1.1, 0.0, 0.0, 1.0); }
            for i in 0..8 {
                let a = i as f32 / 8.0 * std::f32::consts::TAU + 0.18;
                let (out, side) = (v(a.cos() * 0.86, a.sin() * 0.86, 0.5), v(-a.sin(), a.cos(), 0.0));
                let up = v(-a.cos() * 0.5, -a.sin() * 0.5, 0.86);
                let at = v(1.4 + a.cos() * wide, a.sin() * wide, TOP - 0.8 - a.cos() * 1.6) + out;
                let big = if i % 2 == 0 { 1.0 } else { 0.8 };
                for j in 0..5 { let b = j as f32 / 5.0 * std::f32::consts::TAU; let q = at + (side * b.sin() + up * b.cos()) * (2.0 * big); let q = h(q.x, q.y, q.z); put(j == 0, PETAL + (i % 3) as u8, q, q, 1.45 * big, 1.45 * big, 0.0, 0.0, 0.0); }
                let q = at + out * 1.1;
                put(true, GOLD, h(q.x, q.y, q.z), h(q.x, q.y, q.z), 1.1 * big, 1.1 * big, 0.0, 0.0, 0.0);
            }
        }
        PHONES => {
            // The ears of a puppy hang where the cups go, so they lie over them.
            let far = if coat.kind == Kind::Dog { 17.4 } else { 15.4 };
            let band = |i: usize| { let a = (i as f32 / 10.0 - 0.5) * std::f32::consts::PI; let out = 1.0 + 0.14 * (a * 2.0).sin().powi(2); h(3.4, a.sin() * far * out, 0.5 + a.cos() * out * if coat.kind == Kind::Dog { 16.4 } else { 18.4 }) };
            for i in 0..10 { put(i == 0, SEAM, band(i), band(i + 1), 1.8, 1.8, 0.0, 0.0, 0.0); }
            for side in [1.0f32, -1.0] {
                put(true, DARK, h(1.6, side * (far - 1.6), -0.6), h(1.6, side * (far - 0.4), -0.6), 5.2, 5.2, 0.0, 0.0, 0.0);
                put(true, DYE, h(1.6, side * far, -0.6), h(1.6, side * (far + 1.4), -0.6), 5.0, 4.2, 0.0, 0.0, 0.0);
            }
        }
        WINGS => {
            // Two small ones between the shoulders, that beat a little when it moves.
            let root = mix3(hip, chest, 0.72) + over * (plump * p.chest_r * 0.86);
            let beat = (p.bend[2][1] * 0.8).clamp(-0.5, 0.5);
            for side in [1.0f32, -1.0] {
                for (i, (open, long, r)) in [(1.05, 23.0, 3.1), (0.62, 20.0, 2.8), (0.18, 15.0, 2.5)].into_iter().enumerate() {
                    let a = open + beat;
                    let way = v(0.0, side * 0.80, 0.0) + over * (0.62 * a.cos() + 0.2) - along * (0.60 - a * 0.72) + v(0.0, 0.0, a * 0.62);
                    put(i == 0, FEATHER, o(root + v(0.0, side * 2.0, 0.0)), o(root + v(0.0, side * 2.0, 0.0) + way.unit() * long), 3.0, r, 2.0, 0.0, 1.0);
                }
            }
        }
        BAG => {
            let mid = mix3(hip, chest, 0.62);
            let r = plump * p.chest_r;
            let at = |up: f32, y: f32, out: f32| o(mid + along * up + over * (r + out) + v(0.0, y, 0.0));
            // Three soft rolls make the bag, with a pocket and a flap.
            for (i, (up, wide, thick)) in [(-5.0, 3.4, 5.4), (0.4, 4.0, 5.6), (5.2, 3.0, 5.0)].into_iter().enumerate() { put(i == 0, DYE, at(up, wide, 4.2), at(up, -wide, 4.2), thick, thick, 3.0, 0.0, 1.0); }
            put(true, SEAM, at(-3.4, 2.6, 8.4), at(-3.4, -2.6, 8.4), 3.0, 3.0, 0.0, 0.0, 1.0);
            put(true, GOLD, at(2.6, 0.0, 10.0), at(2.6, 0.0, 10.0), 1.2, 1.2, 0.0, 0.0, 0.0);
            // A strap around each shoulder.
            for side in [1.0f32, -1.0] {
                let strap = |i: usize| { let a = (i as f32 / 7.0) * std::f32::consts::PI; mid + along * (4.8 - (i as f32 / 7.0) * 1.4) + over * (a.cos() * (r + 2.4)) + v(0.0, side * (3.4 + a.sin() * (r - 0.4)), 0.0) };
                for i in 0..7 { put(i == 0, STRAP, o(strap(i)), o(strap(i + 1)), 1.5, 1.5, 0.0, 0.0, 0.0); }
            }
        }
        BOW => {
            // Before one ear, as a cat in a picture book.
            let at = if coat.kind == Kind::Bunny { v(7.6, 9.6, 10.0) } else { v(7.4, 9.4, 10.6) };
            let (flat, up, k) = (v(-0.2, 0.86, -0.46), v(0.0, 0.46, 0.86), 0.95);
            let q = |x: f32, z: f32| { let w = at + flat * (x * k) + up * (z * k); h(w.x + 0.6, w.y, w.z) };
            for (n, side) in [1.0f32, -1.0].into_iter().enumerate() {
                put(n == 0, BENT, q(side * 1.0, 0.0), q(side * 6.6, 1.9), 1.5 * k, 2.5 * k, 1.0, 0.0, 1.0);
                put(false, BENT, q(side * 1.0, 0.0), q(side * 6.6, -1.9), 1.5 * k, 2.5 * k, 1.0, 0.0, 1.0);
            }
            put(true, BENT, q(0.0, 0.9), q(0.0, -0.9), 2.0 * k, 2.0 * k, 0.0, 0.0, 0.0);
        }
        _ => {}
    }
}

/// 1 up to this edge, 0 behind it, soft by `w` to each side.
fn within(x: f32, edge: f32, w: f32) -> f32 { 1.0 - smooth(edge - w, edge + w, x) }

/// The jumper: the fur of the trunk and of the front legs, in wool. None: here is fur, below its hem and its cuffs.
pub fn knit(c: &Coat, p: &Pose, s: &Spot) -> Option<V3> {
    let (main, seam) = dyed(c);
    match s.is {
        Is::Body => {
            let (x, z) = (p.chest_x - p.hip_x, p.chest_z - p.hip_z);
            let long = (x * x + z * z).sqrt().max(0.1);
            let along = ((s.at.x - p.hip_x) * x + (s.at.z - p.hip_z) * z) / long;
            // The hem before the hips, and one pale stripe around the middle.
            let hem = long * 0.12;
            if along < hem { return None; }
            let stripe = within((along - hem - 7.6).abs(), 1.25, 0.35);
            Some(mix3(main, seam, stripe.max(within(along, hem + 2.6, 0.3))))
        }
        Is::Leg(0 | 1) if s.t < 0.60 => Some(mix3(main, seam, 1.0 - within(s.t, 0.49, 0.02))),
        _ => None,
    }
}

/// The colour of a spot of its clothes.
pub fn paint(k: u8, s: &Spot, c: &Coat) -> V3 {
    let (main, seam) = dyed(c);
    let deep = mix3(main, v(0.25, 0.05, 0.15), 0.30);
    match k {
        DYE => main,
        SEAM => seam,
        BENT => mix3(main, deep, smooth(0.45, 0.0, s.t)),
        BANDS => mix3(main, seam, within(((s.t * 2.0).fract() - 0.5).abs(), 0.22, 0.10)),
        RED => rgb(0xD63A48),
        GREEN => rgb(0x7CC36A),
        LEAF => rgb(0x5DA653),
        EYE => mix3(rgb(0xFFFFFF), rgb(0x1B1716), within((s.n.y * s.n.y + (s.n.z - 0.05).powi(2)).sqrt() + if s.n.x < 0.0 { 9.0 } else { 0.0 }, 0.52, 0.10)),
        SEEDS => {
            // Pale seeds, each row half a step on.
            let (a, up) = (s.n.y.atan2(s.n.x) * 1.9, s.t * 2.6 + s.n.z * 1.1);
            let row = up.floor();
            let (x, z) = ((a + if row.rem_euclid(2.0) > 0.5 { 0.5 } else { 0.0 }).rem_euclid(1.0) - 0.5, up - row - 0.5);
            mix3(rgb(0xE8434F), rgb(0xFFE7A8), within((x * 1.6).hypot(z), 0.15, 0.08))
        }
        STARS => {
            let (a, up) = (s.n.y.atan2(s.n.x) * 1.3 + 0.35, s.t * 3.4);
            let row = up.floor();
            let (x, z) = ((a + if row.rem_euclid(2.0) > 0.5 { 0.5 } else { 0.0 }).rem_euclid(1.0) - 0.5, up - row - 0.5);
            mix3(main, rgb(0xFFDB6B), within(x.hypot(z), 0.17, 0.08))
        }
        GOLD => rgb(0xF6C445),
        GEM => rgb(0xE8506A),
        FEATHER => mix3(rgb(0xDDE6F4), rgb(0xFFFFFF), smooth(0.0, 0.6, s.t)),
        DARK => rgb(0x3A3842),
        STRAP => rgb(0x8F5B3E),
        PETAL => rgb(0xF48FB1),
        21 => rgb(0xFFF7F0),
        22 => rgb(0xB79CE0),
        _ => rgb(0xFFFBF4),
    }
}
