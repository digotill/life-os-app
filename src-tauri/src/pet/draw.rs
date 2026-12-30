//! Draws the pet: soft round shapes in 3D, painted by the processor into a small picture. Each shape only touches the few pixels around
//! itself, so one picture costs well under a millisecond and the graphics chip has nothing to do. No window code here.
//!
//! View space: x to the right, y up, z towards who looks. A `Part` is a cone with round ends, given in that space.

use super::body::{Coat, Fur, Kind, Pose, paint, rgb};
use std::ops::{Add, Mul, Sub};

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct V3 { pub x: f32, pub y: f32, pub z: f32 }
pub const fn v(x: f32, y: f32, z: f32) -> V3 { V3 { x, y, z } }
impl Add for V3 { type Output = V3; fn add(self, o: V3) -> V3 { v(self.x + o.x, self.y + o.y, self.z + o.z) } }
impl Sub for V3 { type Output = V3; fn sub(self, o: V3) -> V3 { v(self.x - o.x, self.y - o.y, self.z - o.z) } }
impl Mul<f32> for V3 { type Output = V3; fn mul(self, k: f32) -> V3 { v(self.x * k, self.y * k, self.z * k) } }
impl V3 {
    pub fn dot(self, o: V3) -> f32 { self.x * o.x + self.y * o.y + self.z * o.z }
    pub fn len(self) -> f32 { self.dot(self).sqrt() }
    pub fn unit(self) -> V3 { self * (1.0 / self.len().max(1e-6)) }
}
/// How far a point is from the middle. `hypot` does the same, but it guards against giant numbers, and that takes many times as long.
pub fn far(x: f32, y: f32) -> f32 { (x * x + y * y).sqrt() }
/// The angle of a point to the right of the middle, as `atan2(y, x)`. Right to a hundred-thousandth, and several times quicker.
pub fn angle(y: f32, x: f32) -> f32 {
    let steep = y.abs() > x;
    let a = if steep { x / y.abs() } else { y.abs() / x.max(1e-9) };
    let s = a * a;
    let r = a * (0.999_977_26 + s * (-0.332_623_47 + s * (0.193_543_46 + s * (-0.116_432_87 + s * (0.052_653_32 - s * 0.011_721_2)))));
    (if steep { std::f32::consts::FRAC_PI_2 - r } else { r }).copysign(y)
}
pub fn mix(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn mix3(a: V3, b: V3, t: f32) -> V3 { a + (b - a) * t }
pub fn smooth(a: f32, b: f32, x: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }

/// Where something stands and which way it looks: its own forward, left and up, seen in view space.
#[derive(Clone, Copy, Debug)]
pub struct Frame { pub at: V3, pub f: V3, pub l: V3, pub u: V3 }
impl Frame {
    pub fn out(&self, p: V3) -> V3 { self.at + self.f * p.x + self.l * p.y + self.u * p.z }
    pub fn turn(&self, d: V3) -> V3 { self.f * d.x + self.l * d.y + self.u * d.z }
    pub fn back(&self, d: V3) -> V3 { v(d.dot(self.f), d.dot(self.l), d.dot(self.u)) }
    /// Turned about its own axes: to the left, nose down, and over to its right side.
    pub fn turned(&self, yaw: f32, pitch: f32, roll: f32) -> Frame {
        let (f, l) = (self.f * yaw.cos() + self.l * yaw.sin(), self.l * yaw.cos() - self.f * yaw.sin());
        let (f, u) = (f * pitch.cos() - self.u * pitch.sin(), self.u * pitch.cos() + f * pitch.sin());
        Frame { at: self.at, f, l: l * roll.cos() + u * roll.sin(), u: u * roll.cos() - l * roll.sin() }
    }
}

/// What a shape is, for its colour.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Is { Body, Head, Snout, Nose, Ear(bool), Leg(u8), Tail, Collar, Worn(u8), Toy(u8) }

impl Is { fn on_head(self) -> bool { matches!(self, Is::Head | Is::Snout | Is::Ear(_) | Is::Nose) } }

/// A run of round shapes that belong together: a leg, a tail, a head. Runs melt into each other, so the outline has no corners.
#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub a: V3, pub b: V3, pub ra: f32, pub rb: f32,
    pub is: Is,
    /// Parts with the same number, one after the other, are one run.
    pub run: u8,
    /// How far the run melts into the rest, and how far its own parts melt together. In units, 0 is a hard edge.
    pub melt: f32, pub own: f32,
    /// How far along the whole limb its ends are, 0 to 1.
    pub ta: f32, pub tb: f32,
}

impl Part {
    /// So far from its middle line it can still be seen, or pull at its neighbours.
    fn reach(&self) -> f32 { self.ra.max(self.rb) + REACH + self.melt * 0.35 }
    /// From where to where it lies in the row at this height, `m` around its middle line. The first is the greater one: nowhere.
    fn wide_at(&self, y: f32, m: f32) -> (f32, f32) {
        let (mut left, mut right) = (f32::MAX, f32::MIN);
        for end in [self.a, self.b] {
            let half = m * m - (y - end.y) * (y - end.y);
            if half >= 0.0 { let half = half.sqrt(); (left, right) = (left.min(end.x - half), right.max(end.x + half)); }
        }
        // The straight sides between the round ends.
        let (bx, by) = (self.b.x - self.a.x, self.b.y - self.a.y);
        let len = (bx * bx + by * by).sqrt();
        if by.abs() > 1e-4 {
            let (nx, ny) = (by / len * m, -bx / len * m);
            for (nx, ny) in [(nx, ny), (-nx, -ny)] {
                let t = (y - self.a.y - ny) / by;
                if (0.0..=1.0).contains(&t) { let x = self.a.x + bx * t + nx; (left, right) = (left.min(x), right.max(x)); }
            }
        }
        (left, right)
    }
}

/// A mark on top of it all: hearts, a Z, a bubble. In units, like the shapes.
#[derive(Clone, Copy, Debug)]
pub struct Mark { pub kind: MarkIs, pub x: f32, pub y: f32, pub size: f32, pub alpha: f32, pub rgb: V3 }
impl Mark { fn reach(&self) -> f32 { self.size * 1.5 + 2.0 } }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MarkIs { Heart, Zed, Star, /// A short stroke that points this way, in degrees.
    Dash(i16), /// A bow like a bracket, open to the left or to the right.
    Bow(bool), Dot, /// A note of a song.
    Tune, /// The print of a paw.
    Paw }

#[derive(Clone)]
pub struct Scene { pub parts: Vec<Part>, pub frames: [Frame; 2], pub marks: Vec<Mark>, pub shadows: Vec<(f32, f32, f32, f32, f32)>, pub face: f32,
    /// Foot and tip of the pointed ears, so what is drawn in them follows the whole ear.
    pub ears: Option<[(V3, V3); 2]> }

/// What the colour of a spot is asked with: the shape, how far along the limb, the place and the direction in its own axes.
/// `side` is how far it lies from the middle line of the limb, -1 to 1, and `face` its direction from the middle of the head.
pub struct Spot { pub is: Is, pub t: f32, pub at: V3, pub n: V3, pub side: f32, pub face: V3, pub px: f32, /// Where who looks is, seen from the head.
    pub eye: V3 }

/// Blue, green, red, solid: solid already in the colours, as Windows wants it. Top row first.
pub struct Canvas { pub w: usize, pub h: usize, pub px: Vec<u8>, raw: Vec<u8>, all: Run, one: Run,
    /// What stands in the picture now, and at what size.
    was: Option<Was>,
    /// The pixels of each row that are drawn again.
    rows: Vec<(usize, usize)>,
    /// The pieces of the rows of samples that are measured now, with where the present run has touched each, and the number of the first piece of each row.
    spans: Vec<(usize, usize)>, hull: Vec<(usize, usize)>, first: Vec<usize>,
    /// Pixels between two rows of a huge one that have to be painted.
    todo: Vec<bool> }
/// A picture that stands. `tell` is what the colours hang on besides the places: the trunk (hips and chest), and the face.
struct Was { s: Scene, scale: f32, who: Coat, tell: [[f32; 5]; 2] }
/// One run while it is drawn: how far, how near to the eye, which part, and where along it. In rows of plain numbers, so the processor takes four at once.
#[derive(Default)]
struct Run { d: Vec<f32>, z: Vec<f32>, id: Vec<f32>, t: Vec<f32> }
impl Run {
    fn of(n: usize) -> Run { Run { d: vec![FAR; n], z: vec![-FAR; n], id: vec![0.0; n], t: vec![0.0; n] } }
    /// A piece of one row.
    fn row(&mut self, from: usize, n: usize) -> [&mut [f32]; 4] { [&mut self.d[from..][..n], &mut self.z[from..][..n], &mut self.id[from..][..n], &mut self.t[from..][..n]] }
}
/// Are there dots or thin lines on this shape: on toys and clothes, and in the rings of a dizzy face? They would get holes, so there each pixel is painted.
fn lined(is: Is, pose: &Pose) -> bool { matches!(is, Is::Worn(_) | Is::Toy(_)) || pose.dizzy > 0.0 && matches!(is, Is::Head | Is::Snout) }
/// Can the processor do eight at once?
fn quick() -> bool {
    #[cfg(target_arch = "x86_64")]
    { std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma") }
    #[cfg(not(target_arch = "x86_64"))]
    false
}
/// Lays a row of one run into the whole picture, and wipes it for the next run.
fn lay([d, z, id, t]: [&mut [f32]; 4], [od, oz, oi, ot]: [&mut [f32]; 4], soft: f32) {
    // Each row by itself, not as a list: only then the processor knows that none lies over another, and takes eight at once.
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma")]
    #[allow(clippy::too_many_arguments)]
    fn wide(d: &mut [f32], z: &[f32], id: &[f32], t: &[f32], od: &mut [f32], oz: &mut [f32], oi: &mut [f32], ot: &mut [f32], soft: f32) { each(d, z, id, t, od, oz, oi, ot, soft) }
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn each(d: &mut [f32], z: &[f32], id: &[f32], t: &[f32], od: &mut [f32], oz: &mut [f32], oi: &mut [f32], ot: &mut [f32], soft: f32) {
        let n = d.len();
        let (z, id, t, od, oz, oi, ot) = (&z[..n], &id[..n], &t[..n], &mut od[..n], &mut oz[..n], &mut oi[..n], &mut ot[..n]);
        let (melts, thin, most) = (soft / 6.0, 1.0 / soft.max(1e-3), REACH + soft);
        for i in 0..n {
            // Further away than this it changes nothing.
            let (new, old) = (d[i] + (d[i] >= most) as u8 as i32 as f32 * FAR, od[i]);
            let both = (new < 0.0) & (old < 0.0);
            let take = (both & (z[i] > oz[i])) | (!both & (new < old));
            // Without an `if`: with one the processor went back to one place at a time.
            let mask = 0u32.wrapping_sub(take as u32);
            let pick = |new: f32, old: f32| f32::from_bits(new.to_bits() & mask | old.to_bits() & !mask);
            oz[i] = pick(z[i], oz[i]);
            oi[i] = pick(id[i], oi[i]);
            ot[i] = pick(t[i], ot[i]);
            let h = (1.0 - (old - new).abs() * thin).max(0.0);
            od[i] = old.min(new) - h * h * h * melts;
        }
        d.fill(FAR);
    }
    // SAFETY: only where the processor has it.
    #[cfg(target_arch = "x86_64")]
    if quick() { return unsafe { wide(d, z, id, t, od, oz, oi, ot, soft) }; }
    each(d, z, id, t, od, oz, oi, ot, soft)
}

/// The picture reaches this far around the point between the feet, in units.
pub const LEFT: f32 = 66.0;
pub const UP: f32 = 98.0;
pub const DOWN: f32 = 24.0;
const RIM: f32 = 2.7; // the light line around it
const REACH: f32 = 6.0; // where its faint halo ends
const HALO: f32 = 0.13;
const FAR: f32 = 1e6;
/// From this many pixels in a unit on it is a huge one. And so much may two colours differ that look the same.
const HUGE: f32 = 2.4;
const ALIKE: u8 = 8;
/// Samples in each direction for each pixel. Only a small one needs two. From about Normal on it has one, a quarter of the work: its outline is
/// soft by itself, `soften` takes the steps out of the lines inside, and the face is looked at more closely where its colour changes (`pixels`).
fn fine(scale: f32) -> usize { if scale > 1.2 { 1 } else { 2 } }

/// One part, ready to be drawn row by row.
struct Cone { bx: f32, by: f32, lean: f32, per: f32, low: f32, high: f32, ra: f32, slope: f32, az: f32, dz: f32, id: f32, melts: f32, thin: f32, step: f32 }
impl Cone {
    /// Most of the work of a picture is here. Newer processors do eight places at once.
    fn row(&self, x0: f32, y: f32, od: &mut [f32], oz: &mut [f32], oi: &mut [f32], ot: &mut [f32]) {
        #[cfg(target_arch = "x86_64")]
        #[target_feature(enable = "avx2,fma")]
        fn wide(c: &Cone, x0: f32, y: f32, od: &mut [f32], oz: &mut [f32], oi: &mut [f32], ot: &mut [f32]) { c.each(x0, y, od, oz, oi, ot) }
        // SAFETY: only where the processor has it.
        #[cfg(target_arch = "x86_64")]
        if quick() { return unsafe { wide(self, x0, y, od, oz, oi, ot) }; }
        self.each(x0, y, od, oz, oi, ot)
    }
    #[inline(always)]
    fn each(&self, x0: f32, y: f32, od: &mut [f32], oz: &mut [f32], oi: &mut [f32], ot: &mut [f32]) {
        let n = od.len();
        let (oz, oi, ot) = (&mut oz[..n], &mut oi[..n], &mut ot[..n]);
        for i in 0..n {
            let x = x0 + i as i32 as f32 * self.step;
            let t = (((x * self.bx + y * self.by) - (x * self.by - y * self.bx).abs() * self.lean) * self.per).max(self.low).min(self.high);
            let (ox, oy, r) = (x - self.bx * t, y - self.by * t, self.ra + self.slope * t);
            let off2 = ox * ox + oy * oy;
            let d = off2.sqrt() - r;
            let z = self.az + self.dz * t + (r * r - off2).max(0.0).sqrt();
            // Inside, the front one is seen. Outside, in the soft corners, the nearest one.
            let was = od[i];
            let take = ((d < 0.0) & (was < 0.0) & (z > oz[i])) | (!((d < 0.0) & (was < 0.0)) & (d < was));
            oz[i] = if take { z } else { oz[i] };
            oi[i] = if take { self.id } else { oi[i] };
            ot[i] = if take { t } else { ot[i] };
            let h = (1.0 - (was - d).abs() * self.thin).max(0.0);
            od[i] = was.min(d) - h * h * h * self.melts;
        }
    }
}

impl Default for Canvas { fn default() -> Self { Self::new() } }
impl Canvas {
    pub fn new() -> Canvas { Canvas { w: 0, h: 0, px: vec![], raw: vec![], all: Run::default(), one: Run::default(), was: None, rows: vec![], spans: vec![], hull: vec![], first: vec![], todo: vec![] } }

    pub fn size(scale: f32) -> (usize, usize) { ((LEFT * 2.0 * scale).ceil() as usize, ((UP + DOWN) * scale).ceil() as usize) }

    /// `scale`: pixels in a unit. Only what moved since the last picture is drawn again. False: nothing did, and the picture is the same.
    pub fn draw(&mut self, s: &Scene, scale: f32, coat: &Coat, pose: &Pose, look: (f32, f32)) -> bool {
        let mut s = s.clone();
        let mut tell = [[pose.hip_x, pose.hip_z, pose.chest_x, pose.chest_z, 0.0], [pose.eyes, pose.mouth, pose.dizzy * 60.0, look.0, look.1]];
        let (w, h) = Canvas::size(scale);
        let fine = fine(scale);
        let (fw, fh, k) = (w * fine, h * fine, scale * fine as f32);
        if (self.w, self.h) != (w, h) || self.all.d.len() != fw * fh {
            (self.w, self.h, self.was) = (w, h, None);
            self.px = vec![0; w * h * 4];
            (self.all, self.one) = (Run::of(fw * fh), Run::of(fw * fh));
            (self.rows, self.todo) = (vec![(0, w); h], vec![false; w * h]);
        }
        match self.was.take() {
            Some(was) if was.scale == scale && was.who == *coat && was.s.parts.len() == s.parts.len() && was.s.parts.iter().zip(&s.parts).all(|(a, b)| a.is == b.is) => {
                self.rows.fill((w, 0));
                self.hold(&mut s, &mut tell, &was);
                if self.rows.iter().all(|r| r.0 >= r.1) { self.was = Some(was); return false; }
            }
            _ => self.rows.fill((0, w)),
        }
        // A huge one is measured and painted in every second row first. Between them only what does not look the same above and below.
        let turns = if scale > HUGE { 2 } else { 1 };
        self.first.clear();
        self.spans.clear();
        for j in 0..fh {
            self.first.push(self.spans.len());
            let (x0, x1) = self.rows[j / fine];
            if x0 < x1 && j % turns == 0 { self.spans.push((x0 * fine, x1 * fine)); }
        }
        self.measure(&s, fw, fh, k);
        self.finish(&s, scale, coat, pose, look, 0);
        if turns == 2 {
            self.between(&s, pose);
            self.measure(&s, fw, fh, k);
            self.finish(&s, scale, coat, pose, look, 1);
        }
        if fine == 1 { self.soften(&s); }
        for m in &s.marks { self.mark(m, scale); }
        self.was = Some(Was { s, scale, who: *coat, tell });
        true
    }

    /// How far each sample in `spans` lies from the shapes, and which one is seen there.
    fn measure(&mut self, s: &Scene, fw: usize, fh: usize, k: f32) {
        self.first.push(self.spans.len());
        self.hull.clear();
        self.hull.resize(self.spans.len(), (fw, 0));
        for j in 0..fh {
            for &(x0, x1) in &self.spans[self.first[j]..self.first[j + 1]] { self.all.d[j * fw..][x0..x1].fill(FAR); self.all.z[j * fw..][x0..x1].fill(-FAR); }
        }
        let (ux, uy) = (|i: usize| (i as f32 + 0.5) / k - LEFT, |j: usize| UP - (j as f32 + 0.5) / k);
        let col = |x: f32| ((x + LEFT) * k).clamp(0.0, fw as f32) as usize;
        let row = |y: f32| ((UP - y) * k).clamp(0.0, fh as f32) as usize;
        let mut from = 0;
        while from < s.parts.len() {
            let run = s.parts[from].run;
            let to = from + s.parts[from..].iter().take_while(|p| p.run == run).count();
            let (own, soft) = (s.parts[from].own, s.parts[from].melt);
            let mut all = (fh, 0);
            for (id, p) in s.parts.iter().enumerate().take(to).skip(from) {
                let m = p.reach();
                let (y0, y1) = (row(p.a.y.max(p.b.y) + m), row(p.a.y.min(p.b.y) - m));
                let (bx, by) = (p.b.x - p.a.x, p.b.y - p.a.y);
                let len = (bx * bx + by * by).sqrt();
                let dr = p.ra - p.rb;
                // The straight sides of a cone lean, so the nearest point on its axis lies a little towards the thick end.
                let one = len <= dr.abs() + 1e-3;
                let sin = dr / len.max(1e-3);
                let lean = if one { 0.0 } else { sin / (1.0 - sin * sin).sqrt() };
                let whole = if dr > 0.0 { 0.0 } else { 1.0 };
                let (per, id, slope, dz) = (1.0 / (len * len).max(1e-6), id as f32, p.rb - p.ra, p.b.z - p.a.z);
                // One end alone counts when the other lies inside it.
                let (low, high) = if one { (whole, whole) } else { (0.0, 1.0) };
                let melts = if own > 0.0 { own / 6.0 } else { 0.0 };
                let thin = 1.0 / own.max(1e-3);
                let cone = Cone { bx, by, lean, per, low, high, ra: p.ra, slope, az: p.a.z, dz, id, melts, thin, step: 1.0 / k };
                for j in y0..y1 {
                    let pieces = self.first[j]..self.first[j + 1];
                    if pieces.is_empty() { continue; }
                    let (left, right) = p.wide_at(uy(j), m);
                    let (left, right) = (col(left), col(right) + 1);
                    for n in pieces {
                        let (from, to) = self.spans[n];
                        if left >= to || right <= from { continue; }
                        // Whole steps of eight, as the odd places at the end would go one by one.
                        let x0 = left.max(from);
                        let x1 = (x0 + (right.min(to) - x0).next_multiple_of(8)).min(to);
                        if x0 >= x1 { continue; }
                        let [d, z, i, t] = self.one.row(j * fw + x0, x1 - x0);
                        cone.row(ux(x0) - p.a.x, uy(j) - p.a.y, d, z, i, t);
                        let hull = &mut self.hull[n];
                        *hull = (hull.0.min(x0), hull.1.max(x1));
                    }
                    all = (all.0.min(j), all.1.max(j + 1));
                }
            }
            for j in all.0..all.1 {
                for n in self.first[j]..self.first[j + 1] {
                    let (x0, x1) = std::mem::replace(&mut self.hull[n], (fw, 0));
                    if x0 < x1 { lay(self.one.row(j * fw + x0, x1 - x0), self.all.row(j * fw + x0, x1 - x0), soft); }
                }
            }
            from = to;
        }
    }

    /// What moved by about a tenth of a pixel stays where it was, so its pixels need no work. The rows learn where something did move:
    /// the place it left, and the place it came to.
    fn hold(&mut self, s: &mut Scene, tell: &mut [[f32; 5]; 2], Was { s: was, scale, tell: told, .. }: &Was) {
        let scale = *scale;
        let far = 0.12 / scale;
        let near = |a: V3, b: V3, k: f32| { let d = (a - b) * k; d.dot(d) <= far * far };
        let mut held = [true; 2];
        for (i, held) in held.iter_mut().enumerate() {
            let (a, b) = (&s.frames[i], &was.frames[i]);
            // Things on the head lie up to 16 units from its middle.
            *held = near(a.at, b.at, 1.0) && near(a.f, b.f, 16.0) && near(a.u, b.u, 16.0);
            if *held { s.frames[i] = *b; }
        }
        let same = |a: &[f32], b: &[f32], far: f32| a.iter().zip(b).all(|(a, b)| (a - b).abs() <= far);
        let calm = [same(&tell[0], &told[0], far), same(&tell[1], &told[1], 0.01)];
        for i in 0..2 { if calm[i] { tell[i] = told[i]; } }
        let ears = match (&s.ears, &was.ears) { (Some(a), Some(b)) => (0..2).all(|i| near(a[i].0, b[i].0, 1.0) && near(a[i].1, b[i].1, 1.0)), _ => true };
        if ears { s.ears = was.ears; }
        // A line between two parts is seen from this far away.
        let more = 0.42 + 1.5 / scale;
        for (p, q) in s.parts.iter_mut().zip(&was.parts) {
            let steady = match p.is { Is::Toy(k) => k == super::toys::BELL, Is::Body | Is::Leg(0 | 1) => calm[0], Is::Head | Is::Snout | Is::Nose => calm[1], Is::Ear(_) => ears, _ => true };
            if steady && held[p.is.on_head() as usize] && near(p.a, q.a, 1.0) && near(p.b, q.b, 1.0) && (p.ra - q.ra).abs() <= far && (p.rb - q.rb).abs() <= far { *p = *q; continue; }
            for p in [&*p, q] {
                let m = p.reach() + more;
                self.touch(scale, p.a.y.min(p.b.y) - m, p.a.y.max(p.b.y) + m, |y| p.wide_at(y, m));
            }
        }
        for (a, b) in s.shadows.iter_mut().zip(&was.shadows) {
            if same(&[a.0, a.1, a.2, a.3], &[b.0, b.1, b.2, b.3], far * 2.0) && (a.4 - b.4).abs() < 0.002 { *a = *b; continue; }
            for q in [&*a, b] { let wide = q.2 + q.3 * 0.5; self.touch(scale, q.1 - q.3, q.1 + q.3, |_| (q.0 - wide, q.0 + wide)); }
        }
        for m in s.marks.iter().chain(&was.marks) { let r = m.reach(); self.touch(scale, m.y - r, m.y + r, |_| (m.x - r, m.x + r)); }
    }

    /// These pixels are drawn again: from `low` to `high`, and in each row as wide as it says. With a pixel to spare on all sides.
    fn touch(&mut self, scale: f32, low: f32, high: f32, wide: impl Fn(f32) -> (f32, f32)) {
        let at = |q: f32, top: usize| (q * scale).clamp(0.0, top as f32) as usize;
        for y in at(UP - high, self.h).saturating_sub(1)..(at(UP - low, self.h) + 2).min(self.h) {
            let (left, right) = wide((UP - (y as f32 + 0.5) / scale).clamp(low, high));
            if left > right { continue; }
            let row = &mut self.rows[y];
            *row = (row.0.min(at(left + LEFT, self.w).saturating_sub(1)), row.1.max((at(right + LEFT, self.w) + 2).min(self.w)));
        }
    }

    fn finish(&mut self, s: &Scene, scale: f32, coat: &Coat, pose: &Pose, look: (f32, f32), turn: usize) {
        #[cfg(target_arch = "x86_64")]
        #[target_feature(enable = "avx2,fma")]
        fn wide(c: &mut Canvas, s: &Scene, scale: f32, coat: &Coat, pose: &Pose, look: (f32, f32), turn: usize) { c.pixels(s, scale, coat, pose, look, turn) }
        // SAFETY: only where the processor has it.
        #[cfg(target_arch = "x86_64")]
        if quick() { return unsafe { wide(self, s, scale, coat, pose, look, turn) }; }
        self.pixels(s, scale, coat, pose, look, turn)
    }
    #[inline(always)]
    fn pixels(&mut self, s: &Scene, scale: f32, coat: &Coat, pose: &Pose, look: (f32, f32), turn: usize) {
        let fine = fine(scale);
        let (fw, fh, k) = (self.w * fine, self.h * fine, scale * fine as f32);
        let next = fine - 1; // to the other samples of this pixel
        let step = (k * 0.42).round().max(1.0) as usize;
        // The line between two parts is half a pixel wide. With one sample it fills the whole pixel, so it is half as strong.
        let thin = if fine == 1 && scale < HUGE { 0.5 } else { 1.0 };
        let head = s.frames[1];
        let eye = head.back(v(0.0, 0.0, 1.0));
        let rim = rgb(coat.rim);
        let dist = &self.all.d[..fw * fh];
        let some = s.parts.iter().any(|p| lined(p.is, pose));
        // The colours of the face in this row and in the one above. Not a number: none.
        let none = v(f32::NAN, 0.0, 0.0);
        let (mut row, mut above) = (vec![none; self.w + 1], vec![none; self.w + 1]);
        let turns = if scale > HUGE { 2 } else { 1 };
        for y in (turn..self.h).step_by(turns) {
            std::mem::swap(&mut row, &mut above);
            row.fill(none);
            let up = UP - (y as f32 + 0.5) / scale;
            let dim = s.shadows.iter().any(|q| (up - q.1).abs() < q.3);
            // In the first rows of a huge one every second pixel, then those between them.
            let by = if turns > 1 && turn == 0 { 2 } else { 1 };
            for (n, odd) in (self.first[y * fine]..self.first[y * fine + 1]).flat_map(|n| (0..by).map(move |odd| (n, odd))) {
                let (x0, x1) = (self.spans[n].0 / fine, self.spans[n].1 / fine);
                for x in (x0 + (x0 + odd) % by..x1).step_by(by) {
                    let at = y * fine * fw + x * fine;
                    if turn == 1 && !self.todo[at] { continue; }
                    if odd == 1 && x > x0 && x + 1 < x1 && !(some && dist[at] < 0.0 && lined(s.parts[self.all.id[at] as usize].is, pose)) && (dist[at] >= 0.0 || self.all.id[at] == self.all.id[at - 1] && self.all.id[at] == self.all.id[at + 1]) {
                        let of = |x: usize| -> [u8; 4] { self.px[(y * self.w + x) * 4..][..4].try_into().unwrap() };
                        let (a, b) = (of(x - 1), of(x + 1));
                        if a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= ALIKE) { self.px[at * 4..][..4].copy_from_slice(&[0, 1, 2, 3].map(|c| a[c].midpoint(b[c]))); continue; }
                    }
                    let near = dist[at].min(dist[at + next]).min(dist[at + next * fw]).min(dist[at + next * fw + next]) <= REACH;
                    if !near && !dim { self.px[(y * self.w + x) * 4..][..4].fill(0); continue; }
                    let (mut b, mut g, mut r, mut a, mut glow) = (0.0, 0.0, 0.0, 0.0, 0.0f32);
                    // Well inside one part all samples mostly look the same: when two across are alike, the others are not painted.
                    let (mut same, mut first): (Option<V3>, Option<V3>) = (None, None);
                    if near {
                        for (q, &(qx, qy)) in [(0, 0), (1, 1), (1, 0), (0, 1)].iter().take(fine * fine).enumerate() {
                            let (i, j) = (x * fine + qx, y * fine + qy);
                            let at = j * fw + i;
                            let d = dist[at];
                            if d > REACH { continue; }
                            glow += HALO * (1.0 - smooth(0.0, REACH - RIM, d - RIM));
                            let edge = (0.5 - (d - RIM) * k).clamp(0.0, 1.0);
                            if edge <= 0.0 { continue; }
                            if let Some(c) = same { r += c.x; g += c.y; b += c.z; a += 1.0; continue; }
                            let mut c = rim;
                            let skin = (0.5 - d * k * 0.7).clamp(0.0, 1.0);
                            if skin > 0.0 {
                                let (id, t) = (self.all.id[at], self.all.t[at]);
                                let p = &s.parts[id as usize];
                                let place = v((i as f32 + 0.5) / k - LEFT, UP - (j as f32 + 0.5) / k, self.all.z[at]);
                                let axis = mix3(p.a, p.b, t);
                                let own = p.is.on_head();
                                let f = &s.frames[own as usize];
                                let along = v(p.b.x - p.a.x, p.b.y - p.a.y, 0.0).unit();
                                let to = place - axis;
                                // `dx`, `dy`: so far from the sample, in pixels.
                                let toward = |dx: f32, dy: f32| {
                                    let (fx, fy) = ((place.x + dx / k - head.at.x) / s.face, (place.y + dy / k - head.at.y) / s.face);
                                    let m = fx * fx + fy * fy;
                                    let e = if m > 1.0 { let m = m.sqrt(); v(fx / m, fy / m, 0.0) } else { v(fx, fy, (1.0 - m).sqrt()) };
                                    head.back(e)
                                };
                                // A huge one has pixels enough.
                                let drawn = fine == 1 && scale < HUGE && matches!(p.is, Is::Head | Is::Snout);
                                let face = if !own { V3::default() } else if drawn { toward(0.25, -0.25) } else { toward(0.0, 0.0) };
                                let (mut far, mut side) = (mix(p.ta, p.tb, t), (to.x * along.y - to.y * along.x) / mix(p.ra, p.rb, t));
                                if matches!(p.is, Is::Leg(_) | Is::Tail) && !matches!(coat.fur, Fur::Plain | Fur::White) || matches!(p.is, Is::Ear(_)) && coat.kind == Kind::Bunny {
                                    // Where it bends to the eye, one piece hides the next and the way along it would jump. So all pieces near this
                                    // place have a say, the nearest the most: colours that run into each other stay soft.
                                    let (mut sum, mut all) = (0.0, 0.0);
                                    let first = s.parts[..id as usize].iter().rposition(|q| q.is != p.is).map_or(0, |n| n + 1);
                                    for q in s.parts[first..].iter().take_while(|q| q.is == p.is) {
                                        let (way, off) = (q.b - q.a, place - q.a);
                                        let t = (off.dot(way) / way.dot(way).max(1e-3)).clamp(0.0, 1.0);
                                        let (gap, r) = (off - way * t, mix(q.ra, q.rb, t));
                                        let near = gap.dot(gap) / (r * r).max(0.01);
                                        let say = 1.0 / (near * near * near + 1e-3);
                                        (sum, all) = (sum + say * mix(q.ta, q.tb, t), all + say);
                                    }
                                    far = sum / all;
                                }
                                if let (Is::Ear(left), Some(ears)) = (p.is, &s.ears) {
                                    let (a, b) = ears[!left as usize];
                                    let (vx, vy, qx, qy) = (b.x - a.x, b.y - a.y, place.x - a.x, place.y - a.y);
                                    let long = (vx * vx + vy * vy).sqrt().max(1.0);
                                    far = ((qx * vx + qy * vy) / (long * long)).clamp(0.0, 1.0);
                                    side = (qx * vy - qy * vx) / long / (8.0 * (1.0 - far) + 1.0);
                                }
                                // The colours of these hang on neither.
                                let (inner, n) = if matches!(p.is, Is::Leg(2..) | Is::Tail | Is::Head | Is::Snout) { Default::default() } else { (f.back(place - f.at), f.back(to.unit())) };
                                let spot = |face: V3| paint(coat, pose, look, &Spot { is: p.is, t: far, at: inner, n, side, face, px: 1.0 / scale, eye });
                                let mut flat = spot(face);
                                if drawn {
                                    // As the corner to the left and the one above: then the whole pixel has this colour. Else, at an eye or a stripe, four places have a say.
                                    row[x + 1] = flat;
                                    if !((row[x] - flat).len() < 0.03 && (above[x + 1] - flat).len() < 0.03) { flat = (flat + spot(toward(-0.25, -0.25)) + spot(toward(0.25, 0.25)) + spot(toward(-0.25, 0.25))) * 0.25; }
                                }
                                // Nearly flat, as a sticker: a breath of light from above, and a thin line only where one part really lies before another.
                                let mut l = 1.0 + 0.035 * (to.y / mix(p.ra, p.rb, t)).clamp(-1.0, 1.0);
                                let z = self.all.z[at];
                                let mut over = 0.0f32;
                                for n in [at.wrapping_sub(step), at + step, at.wrapping_sub(step * fw), at + step * fw] {
                                    if n >= dist.len() { continue; }
                                    // Mostly it is the same part, and then there is nothing to look up.
                                    if self.all.id[n] == id || dist[n] >= 0.0 || self.all.z[n] - z <= over { continue; }
                                    let other = &s.parts[self.all.id[n] as usize];
                                    if other.run != p.run && !(own && other.is.on_head()) { over = self.all.z[n] - z; }
                                }
                                let line = smooth(2.0, 6.5, over) * thin;
                                l *= 1.0 - 0.15 * line;
                                let dark = flat.dot(v(0.3, 0.6, 0.1)) < 0.2;
                                let ink = flat * l + if dark { v(0.13, 0.13, 0.14) * line } else { V3::default() };
                                c = mix3(rim, ink, skin);
                                if q < 2 && d < -1.5 / k && line <= 0.0 {
                                    c = v(c.x.clamp(0.0, 1.0), c.y.clamp(0.0, 1.0), c.z.clamp(0.0, 1.0));
                                    if let Some(f) = first && (f - c).len() < 0.03 { same = Some(c); }
                                    first = Some(c);
                                }
                            }
                            r += c.x.clamp(0.0, 1.0) * edge; g += c.y.clamp(0.0, 1.0) * edge; b += c.z.clamp(0.0, 1.0) * edge; a += edge;
                        }
                    }
                    let q = 1.0 / (fine * fine) as f32;
                    (r, g, b, a) = (r * q, g * q, b * q, a * q);
                    if a < 1.0 {
                        let (px, py) = ((x as f32 + 0.5) / scale - LEFT, UP - (y as f32 + 0.5) / scale);
                        let mut dark = glow * q;
                        for (sx, sy, rx, ry, solid) in &s.shadows {
                            let (dx, dy) = (px - sx, py - sy);
                            let (ex, ey) = ((dx - dy * 0.5) / rx, dy / ry);
                            if ex * ex + ey * ey >= 1.0 { continue; }
                            dark = 1.0 - (1.0 - dark) * (1.0 - solid * (1.0 - smooth(0.0, 1.0, (ex * ex + ey * ey).sqrt())));
                        }
                        a += dark * (1.0 - a);
                    }
                    let out = &mut self.px[(y * self.w + x) * 4..][..4];
                    for (o, c) in out.iter_mut().zip([b, g, r, a]) { *o = (c * 255.0 + 0.5) as u8; }
                }
            }
        }
    }

    /// The rows between those of a huge one: each pixel takes what lies between the ones above and below. Where these do not look the same, or
    /// belong to two parts, it has to be painted, and `spans` are the pieces to measure for that.
    fn between(&mut self, s: &Scene, pose: &Pose) {
        let some = s.parts.iter().any(|p| lined(p.is, pose));
        let (w, h) = (self.w, self.h);
        self.first.clear();
        self.spans.clear();
        for y in 0..h {
            self.first.push(self.spans.len());
            let (x0, x1) = self.rows[y];
            if y % 2 == 0 || x0 >= x1 { continue; }
            let at = y * w;
            // What both neighbours have. The rest is painted.
            let (a, b) = if y + 1 < h { (self.rows[y - 1].0.max(self.rows[y + 1].0).clamp(x0, x1), self.rows[y - 1].1.min(self.rows[y + 1].1).clamp(x0, x1)) } else { (x1, x1) };
            let b = b.max(a);
            self.todo[at + x0..at + x1].fill(true);
            if a < b {
                let n = b - a;
                let (up, here) = self.px.split_at_mut(at * 4);
                let (here, down) = here.split_at_mut(w * 4);
                let (up, down) = (&up[(at - w + a) * 4..][..n * 4], &down[a * 4..][..n * 4]);
                for ((o, a), b) in here[a * 4..][..n * 4].iter_mut().zip(up).zip(down) { *o = a.midpoint(*b); }
                let (d, id) = (&self.all.d, &self.all.id);
                let (d0, d1, i0, i1) = (&d[at - w + a..][..n], &d[at + w + a..][..n], &id[at - w + a..][..n], &id[at + w + a..][..n]);
                let (up, down) = (up.as_chunks::<4>().0, down.as_chunks::<4>().0);
                for (i, o) in self.todo[at + a..][..n].iter_mut().enumerate() {
                    let off = |c: usize| up[i][c].abs_diff(down[i][c]) > ALIKE;
                    *o = off(0) | off(1) | off(2) | off(3) | ((d0[i] < 0.0) & (d1[i] < 0.0) & (i0[i] != i1[i]));
                }
                if some { for i in at + a..at + b { self.todo[i] |= [i - w, i + w].iter().any(|i| self.all.d[*i] < 0.0 && lined(s.parts[self.all.id[*i] as usize].is, pose)); } }
                for (list, middle) in [(&mut self.all.d, true), (&mut self.all.z, true), (&mut self.all.id, false)] {
                    let (up, here) = list.split_at_mut(at);
                    let (here, down) = here.split_at_mut(w);
                    let (up, here, down) = (&up[at - w + a..][..n], &mut here[a..][..n], &down[a..][..n]);
                    if middle { for i in 0..n { here[i] = (up[i] + down[i]) * 0.5; } } else { here.copy_from_slice(up); }
                }
            }
            // Pieces with a short gap between them are one.
            let mut x = x0;
            while let Some(from) = self.todo[at + x..at + x1].iter().position(|t| *t).map(|n| x + n) {
                let mut to = from + 1;
                while let Some(n) = self.todo[at + to..at + x1.min(to + 12)].iter().position(|t| *t) { to += n + 1; }
                x = (from + (to - from).next_multiple_of(8)).min(x1);
                self.spans.push((from, x));
            }
        }
    }

    /// With one sample for a pixel the line between two shapes has steps. There a pixel takes half of its colour from the four around it.
    fn soften(&mut self, s: &Scene) {
        let w = self.w;
        // The rows as they were, with one more to each side.
        let mut raw = std::mem::take(&mut self.raw);
        raw.resize(self.px.len(), 0);
        for y in 0..self.h {
            if self.rows[y.saturating_sub(1)..(y + 2).min(self.h)].iter().all(|r| r.0 >= r.1) { continue; }
            raw[y * w * 4..][..w * 4].copy_from_slice(&self.px[y * w * 4..][..w * 4]);
        }
        for y in 1..self.h.saturating_sub(1) {
            for x in self.rows[y].0.max(1)..self.rows[y].1.min(w - 1) {
                let at = y * w + x;
                let me = self.all.id[at];
                if self.all.d[at] >= 0.0 || (me == self.all.id[at - 1]) & (me == self.all.id[at + 1]) & (me == self.all.id[at - w]) & (me == self.all.id[at + w]) { continue; }
                let near = [at - 1, at + 1, at - w, at + w];
                if near.iter().all(|n| self.all.id[*n] == me || self.all.d[*n] >= 0.0 || s.parts[self.all.id[*n] as usize].run == s.parts[me as usize].run) { continue; }
                for c in 0..4 { self.px[at * 4 + c] = ((raw[at * 4 + c] as u32 * 4 + near.iter().map(|n| raw[n * 4 + c] as u32).sum::<u32>() + 4) / 8) as u8; }
            }
        }
        self.raw = raw;
    }

    /// Only marks, in a small square picture around a point. Gives how far that point is from its corner, in pixels. `reach`: in units.
    pub fn sign(&mut self, marks: &[Mark], reach: f32, scale: f32) -> usize {
        let half = (reach * scale).ceil() as usize;
        if self.w != half * 2 { (self.w, self.h, self.px) = (half * 2, half * 2, vec![0; half * half * 16]); }
        self.px.fill(0);
        let (dx, dy) = (half as f32 / scale - LEFT, UP - half as f32 / scale);
        for m in marks { self.mark(&Mark { x: m.x + dx, y: m.y + dy, ..*m }, scale); }
        half
    }

    fn mark(&mut self, m: &Mark, scale: f32) {
        let reach = m.reach();
        let col = |x: f32, top: usize| ((x) * scale).clamp(0.0, top as f32) as usize;
        let (x0, x1) = (col(m.x - reach + LEFT, self.w), col(m.x + reach + LEFT, self.w));
        let (y0, y1) = (col(UP - m.y - reach, self.h), col(UP - m.y + reach, self.h));
        for y in y0..y1 {
            for x in x0..x1 {
                let (px, py) = (((x as f32 + 0.5) / scale - LEFT - m.x) / m.size, (UP - (y as f32 + 0.5) / scale - m.y) / m.size);
                let d = m.kind.dist(px, py) * m.size;
                let white = (0.5 - (d - 1.5) * scale).clamp(0.0, 1.0) * m.alpha;
                if white <= 0.0 { continue; }
                let full = (0.5 - d * scale).clamp(0.0, 1.0);
                let c = mix3(v(0.99, 0.98, 0.96), m.rgb, full);
                let o = &mut self.px[(y * self.w + x) * 4..][..4];
                for (o, c) in o.iter_mut().zip([c.z, c.y, c.x, 1.0]) { *o = (c * 255.0 * white + *o as f32 * (1.0 - white) + 0.5) as u8; }
            }
        }
    }
}

pub fn segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let (qx, qy, dx, dy) = (px - ax, py - ay, bx - ax, by - ay);
    let t = ((qx * dx + qy * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    ((qx - dx * t).powi(2) + (qy - dy * t).powi(2)).sqrt()
}
impl MarkIs {
    fn dist(self, x: f32, y: f32) -> f32 {
        match self {
            MarkIs::Heart => {
                let x = x.abs();
                let y = y + 0.55;
                if x + y > 1.0 { ((x - 0.25).powi(2) + (y - 0.75).powi(2)).sqrt() - 0.3536 }
                else { let m = 0.5 * (x + y).max(0.0); (x.powi(2) + (y - 1.0).powi(2)).min((x - m).powi(2) + (y - m).powi(2)).sqrt() * (x - y).signum() }
            }
            MarkIs::Zed => segment(x, y, -0.5, 0.55, 0.5, 0.55).min(segment(x, y, 0.5, 0.55, -0.5, -0.55)).min(segment(x, y, -0.5, -0.55, 0.5, -0.55)) - 0.17,
            MarkIs::Dash(deg) => { let (s, c) = (deg as f32).to_radians().sin_cos(); segment(x, y, 0.0, 0.0, c, s) - 0.2 }
            MarkIs::Bow(right) => { let x = if right { x } else { -x }; ((x + 1.7).hypot(y) - 2.0).abs().max(y.abs() - 1.0) - 0.12 }
            MarkIs::Dot => x.hypot(y) - 0.8,
            // A round drop with its point up, bent a little.
            MarkIs::Paw => {
                let toe = |tx: f32, ty: f32| { let (dx, dy) = ((x.abs() - tx) / 0.21, (y - ty) / 0.28); (far(dx, dy) - 1.0) * 0.21 };
                // Three round pads make the big one.
                let big = (far(x / 0.44, (y + 0.28) / 0.36) - 1.0) * 0.36;
                big.min(far(x.abs() - 0.27, y + 0.46) - 0.24).min(toe(0.24, 0.50)).min(toe(0.66, 0.16))
            }
            MarkIs::Tune => (far((x + 0.28) * 0.85, y + 0.72) - 0.36).min(segment(x, y, 0.02, -0.7, 0.02, 0.9) - 0.09).min(segment(x, y, 0.02, 0.9, 0.52, 0.42) - 0.12),
            MarkIs::Star => {
                let a = (x.atan2(y) + std::f32::consts::TAU).rem_euclid(std::f32::consts::TAU / 5.0) - std::f32::consts::PI / 5.0;
                let r = (x * x + y * y).sqrt();
                (r * a.cos() - 0.42 - 0.38 * (a.abs() / (std::f32::consts::PI / 5.0)).powi(2) * 0.9) * 0.8 - 0.05
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::{body::{COATS, build}, life::{Act, Life}};

    /// Only what moved is drawn again, and it must look as if all of it were.
    #[test]
    fn thin_lines_of_a_huge_one_are_painted_in_full() {
        let (still, dizzy) = (Pose::STAND, Pose { dizzy: 1.0, ..Pose::STAND });
        assert!(lined(Is::Worn(9), &still) && lined(Is::Toy(0), &still) && !lined(Is::Head, &still) && !lined(Is::Body, &dizzy) && lined(Is::Head, &dizzy));
    }

    #[test]
    fn a_picture_that_was_mended_looks_like_a_new_one() {
        for (who, acts) in [(0, [Act::Idle, Act::Play, Act::Sleep]), (1, [Act::Sit, Act::Purr, Act::Walk]), (8, [Act::Dizzy, Act::Stretch, Act::Think]), (10, [Act::TapLeft, Act::Roll, Act::Idle])] {
            let scale = if who == 8 { 4.2 } else if who == 10 { 0.7 } else { 1.28 }; // a huge one, and a small one with four samples
            let dressed = Coat { wear: [3, 13, 5, 14][who % 4], ..COATS[who] };
            let (coat, mut l, mut old) = (if who == 1 { &COATS[who] } else { &dressed }, Life::new(), Canvas::new());
            for act in acts {
                l.play(act);
                for n in 1..=90 {
                    l.step(1.0 / 60.0);
                    let mut s = build(&l.pose, coat, l.seen(), l.toy.as_ref());
                    s.marks = l.marks(super::super::body::view(l.seen()), (0.0, 60.0), v(1.0, 0.0, 0.0));
                    old.draw(&s, scale, coat, &l.pose, l.look);
                    if n % 30 != 0 { continue; }
                    let mut new = Canvas::new();
                    assert!(new.draw(&s, scale, coat, &l.pose, l.look));
                    // Sharp edges may lie a tenth of a pixel apart, but nothing old may be left standing.
                    let off = old.px.chunks(4).zip(new.px.chunks(4)).filter(|(a, b)| a.iter().zip(*b).any(|(a, b)| a.abs_diff(*b) > 90)).count();
                    assert!(off <= 6, "{} {act:?} {n}: {off} pixels", coat.name);
                }
            }
            let s = build(&l.pose, coat, l.seen(), None);
            old.draw(&s, scale, coat, &l.pose, l.look);
            assert!(!old.draw(&s, scale, coat, &l.pose, l.look), "nothing moved, so there is nothing to draw");
        }
    }
}
