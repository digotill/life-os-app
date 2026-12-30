//! Finds the faces in a picture and turns each one into 128 numbers: two pictures of one person give numbers that lie close together.
//! Two small models do it, on this computer: YuNet finds (MIT licence), SFace compares (Apache licence). Nothing leaves the laptop.

use rten::{Model, RunOptions, ThreadPool};
use rten_tensor::prelude::*;
use rten_tensor::NdTensor;
use std::path::Path;
use std::sync::Arc;

type R<T> = Result<T, String>;

/// How many numbers say who it is.
pub const LEN: usize = 128;
/// The first model looks at a square of this size.
const LOOK: usize = 640;
/// The second one looks at a face of this size, with the eyes, the nose and the mouth always at these places.
const FACE: usize = 112;
const PLACES: [[f32; 2]; 5] = [[38.2946, 51.6963], [73.5318, 51.5014], [56.0252, 71.7366], [41.5493, 92.3655], [70.7299, 92.2041]];
/// So sure must the first model be. Lower ones are often hands, statues and patterns.
const SURE: f32 = 0.82;
/// Under so many pixels across, a face says too little about whose it is.
const SMALLEST: f32 = 34.0;
/// Nor does one that is so small a part of a large photo: people far away whom nobody knows.
const FAR: f32 = 0.015;

/// 1 is a face that looks this way, 0 one whose nose stands under an eye or beside it.
const SIDEWAYS: f32 = 0.2;

/// One thread for each hand. `gear` sets its speed before each picture: he may be at work while this runs.
pub(crate) struct Pools { all: Vec<RunOptions>, gear: fn() }
impl Pools {
    pub fn new(gear: fn()) -> Self {
        let all = (0..crate::turns::HANDS).map(|_| {
            let mut how = RunOptions::default();
            how.thread_pool = Some(Arc::new(ThreadPool::with_num_threads(1)));
            how
        }).collect();
        Self { all, gear }
    }
    pub fn of(&self, hand: usize) -> RunOptions {
        let how = self.all[hand % self.all.len()].clone();
        if let Some(p) = &how.thread_pool { p.run(self.gear); }
        how
    }
}

/// A picture that stands upright: red, green, blue.
pub struct Pic { pub b: Vec<u8>, pub w: usize, pub h: usize }

/// A face: its box from 0 to 1 of the picture, how good it can be seen (0 to 1), and who it is.
#[derive(Clone, Debug, PartialEq)]
pub struct Face { pub at: [f32; 4], pub good: f32, pub who: Vec<i8> }

struct Spot { x: f32, y: f32, w: f32, h: f32, sure: f32, marks: [[f32; 2]; 5] }

pub struct Finder { find: Model, tell: Model, pools: Pools }

impl Finder {
    pub fn load(dir: &Path, gear: fn()) -> R<Self> {
        let one = |name: &str| Model::load_file(dir.join(name)).map_err(|e| format!("{name} could not be read: {e}"));
        Ok(Self { find: one(super::models::FIND.name)?, tell: one(super::models::TELL.name)?, pools: Pools::new(gear) })
    }

    /// Every face that is large and clear enough, the largest first.
    pub fn faces(&self, hand: usize, p: &Pic) -> R<Vec<Face>> {
        let mut out = vec![];
        for s in self.spots(hand, p)? {
            if s.w.min(s.h) < SMALLEST.max(FAR * p.w.max(p.h) as f32) { continue; }
            let who = self.who(hand, p, &s.marks)?;
            let (w, h) = (p.w as f32, p.h as f32);
            let (l, t) = ((s.x / w).clamp(0.0, 1.0), (s.y / h).clamp(0.0, 1.0));
            let at = [l, t, ((s.x + s.w) / w).clamp(0.0, 1.0) - l, ((s.y + s.h) / h).clamp(0.0, 1.0) - t];
            out.push(Face { at, good: good(&s), who });
        }
        out.sort_by(|a, b| (b.at[2] * b.at[3]).total_cmp(&(a.at[2] * a.at[3])));
        Ok(out)
    }

    fn spots(&self, hand: usize, p: &Pic) -> R<Vec<Spot>> {
        if p.w < 16 || p.h < 16 || p.b.len() < p.w * p.h * 3 { return Ok(vec![]); }
        let z = LOOK as f32 / p.w.max(p.h) as f32;
        // Blue, green, red, each a layer of its own. The rest of the square stays black.
        let mut x = NdTensor::<f32, 4>::zeros([1, 3, LOOK, LOOK]);
        let (w, h) = (((p.w as f32 * z) as usize).clamp(1, LOOK), ((p.h as f32 * z) as usize).clamp(1, LOOK));
        let data = x.data_mut().ok_or("no room")?;
        for v in 0..h {
            for u in 0..w {
                let c = area(p, (u as f32 + 0.5) / z - 0.5, (v as f32 + 0.5) / z - 0.5, 1.0 / z);
                for (k, c) in c.iter().rev().enumerate() { data[(k * LOOK + v) * LOOK + u] = *c; }
            }
        }
        let names: Vec<String> = ["cls", "obj", "bbox", "kps"].iter().flat_map(|k| [8, 16, 32].map(|s| format!("{k}_{s}"))).collect();
        let ids = names.iter().map(|n| self.find.node_id(n).map_err(|e| e.to_string())).collect::<R<Vec<_>>>()?;
        let input = self.find.node_id("input").map_err(|e| e.to_string())?;
        let out = self.find.run(vec![(input, x.into())], &ids, Some(self.pools.of(hand))).map_err(|e| e.to_string())?;
        let out = out.into_iter().map(|v| v.into_tensor::<f32>().map(|t| t.to_vec()).ok_or("not numbers".to_string())).collect::<R<Vec<_>>>()?;
        let mut all = vec![];
        for (n, s) in [8usize, 16, 32].into_iter().enumerate() {
            let (cls, obj, bbox, kps) = (&out[n], &out[3 + n], &out[6 + n], &out[9 + n]);
            let side = LOOK / s;
            for i in 0..side * side {
                let sure = (cls[i].clamp(0.0, 1.0) * obj[i].clamp(0.0, 1.0)).sqrt();
                if sure < SURE { continue; }
                let (c, r, s) = ((i % side) as f32, (i / side) as f32, s as f32);
                let b = &bbox[i * 4..][..4];
                let (cx, cy, w, h) = ((c + b[0]) * s, (r + b[1]) * s, b[2].exp() * s, b[3].exp() * s);
                let marks = std::array::from_fn(|k| [(kps[i * 10 + k * 2] + c) * s / z, (kps[i * 10 + k * 2 + 1] + r) * s / z]);
                all.push(Spot { x: (cx - w / 2.0) / z, y: (cy - h / 2.0) / z, w: w / z, h: h / z, sure, marks });
            }
        }
        // One face is found several times: the surest one stays.
        all.sort_by(|a, b| b.sure.total_cmp(&a.sure));
        let mut kept: Vec<Spot> = vec![];
        for s in all { if kept.iter().all(|k| over(k, &s) < 0.3) { kept.push(s); } }
        Ok(kept)
    }

    fn who(&self, hand: usize, p: &Pic, marks: &[[f32; 2]; 5]) -> R<Vec<i8>> {
        let ([a, b, tx, ty], mut x) = (back(marks), NdTensor::<f32, 4>::zeros([1, 3, FACE, FACE]));
        let step = (a * a + b * b).sqrt();
        let data = x.data_mut().ok_or("no room")?;
        for v in 0..FACE {
            for u in 0..FACE {
                let (fu, fv) = (u as f32, v as f32);
                let c = area(p, a * fu - b * fv + tx, b * fu + a * fv + ty, step);
                for (k, c) in c.iter().enumerate() { data[(k * FACE + v) * FACE + u] = *c; }
            }
        }
        let out = self.tell.run_one(x.into(), Some(self.pools.of(hand))).map_err(|e| e.to_string())?.into_tensor::<f32>().ok_or("not numbers")?.to_vec();
        if out.len() != LEN { return Err("the model gave something else".into()); }
        Ok(small(&out))
    }
}

/// How good a face can be seen: how sure the model is, how large it is, and whether it looks this way.
fn good(s: &Spot) -> f32 {
    let [l, r, nose, ..] = s.marks;
    // Where the nose stands between the eyes: 0.5 is the middle, 0 and 1 are under an eye.
    let (ex, ey) = (r[0] - l[0], r[1] - l[1]);
    let at = ((nose[0] - l[0]) * ex + (nose[1] - l[1]) * ey) / (ex * ex + ey * ey).max(1.0);
    let front = (1.0 - (at - 0.5).abs() * 2.0).clamp(0.0, 1.0);
    let g = ((s.w.min(s.h) - 20.0) / 90.0).clamp(0.05, 1.0) * (0.35 + 0.65 * front) * s.sure;
    // From the side all people look alike to the model: such a face may join someone, it never begins a group.
    if front < SIDEWAYS { g.min(0.1) } else { g }
}

fn over(a: &Spot, b: &Spot) -> f32 {
    let w = (a.x + a.w).min(b.x + b.w) - a.x.max(b.x);
    let h = (a.y + a.h).min(b.y + b.h) - a.y.max(b.y);
    if w <= 0.0 || h <= 0.0 { return 0.0; }
    w * h / (a.w * a.h + b.w * b.h - w * h)
}

/// The colour around a place: the mean of as many points as the step to the next place is wide, so a large face stays smooth.
pub fn area(p: &Pic, x: f32, y: f32, step: f32) -> [f32; 3] {
    let n = (step.ceil() as usize).clamp(1, 16);
    let mut c = [0f32; 3];
    for j in 0..n {
        for i in 0..n {
            let off = |k: usize| ((k as f32 + 0.5) / n as f32 - 0.5) * step;
            let o = point(p, x + off(i), y + off(j));
            for k in 0..3 { c[k] += o[k]; }
        }
    }
    c.map(|c| c / (n * n) as f32)
}

/// Between four pixels. Outside the picture it is black.
fn point(p: &Pic, x: f32, y: f32) -> [f32; 3] {
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    let mut c = [0f32; 3];
    for (dx, dy, f) in [(0, 0, (1.0 - fx) * (1.0 - fy)), (1, 0, fx * (1.0 - fy)), (0, 1, (1.0 - fx) * fy), (1, 1, fx * fy)] {
        let (u, v) = (x0 as i64 + dx, y0 as i64 + dy);
        if u < 0 || v < 0 || u >= p.w as i64 || v >= p.h as i64 { continue; }
        let at = (v as usize * p.w + u as usize) * 3;
        for k in 0..3 { c[k] += f32::from(p.b[at + k]) * f; }
    }
    c
}

/// From a place in the small face to its place in the picture: turned, made larger and moved so that the five marks fit best.
fn back(marks: &[[f32; 2]; 5]) -> [f32; 4] {
    let mean = |v: &[[f32; 2]; 5]| [0, 1].map(|k| v.iter().map(|m| m[k]).sum::<f32>() / 5.0);
    let (f, t) = (mean(&PLACES), mean(marks));
    let (mut a, mut b, mut all) = (0f32, 0f32, 0f32);
    for (p, m) in PLACES.iter().zip(marks) {
        let (px, py, mx, my) = (p[0] - f[0], p[1] - f[1], m[0] - t[0], m[1] - t[1]);
        a += px * mx + py * my;
        b += px * my - py * mx;
        all += px * px + py * py;
    }
    let (a, b) = (a / all, b / all);
    [a, b, t[0] - a * f[0] + b * f[1], t[1] - b * f[0] - a * f[1]]
}

/// The numbers as one byte each, all of one length: the length says nothing about who it is.
pub fn small(v: &[f32]) -> Vec<i8> {
    let len = v.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-6);
    // Most are under 0.3, so nearly the whole byte is used. The few larger ones are cut.
    v.iter().map(|x| (x / len * 300.0).round().clamp(-127.0, 127.0) as i8).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_face_is_turned_upright() {
        // The same marks, twice as large, turned by a quarter and moved.
        let marks = PLACES.map(|[x, y]| [-2.0 * y + 300.0, 2.0 * x + 10.0]);
        let [a, b, tx, ty] = back(&marks);
        for (p, m) in PLACES.iter().zip(&marks) {
            assert!((a * p[0] - b * p[1] + tx - m[0]).abs() < 0.01 && (b * p[0] + a * p[1] + ty - m[1]).abs() < 0.01);
        }
    }

    #[test]
    fn a_colour_between_pixels_is_their_mean() {
        let p = Pic { b: vec![0, 0, 0, 200, 100, 50], w: 2, h: 1 };
        assert_eq!(point(&p, 0.5, 0.0), [100.0, 50.0, 25.0]);
        assert_eq!(point(&p, -3.0, 0.0), [0.0; 3]);
        assert_eq!(area(&p, 0.5, 0.0, 1.0)[0], 100.0);
    }

    #[test]
    fn how_loud_the_numbers_are_does_not_count() {
        let a: Vec<f32> = (0..LEN).map(|i| (i as f32).sin()).collect();
        assert_eq!(small(&a), small(&a.iter().map(|x| x * 7.0).collect::<Vec<_>>()));
        assert!(small(&vec![0.0; LEN]).iter().all(|x| *x == 0));
    }
}
