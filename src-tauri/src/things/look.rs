//! Turns a picture, and words, into 768 numbers each. The model is SigLIP by Google (Apache licence, `google/siglip-base-patch16-224`),
//! as two files with one byte a number, made for the web by the Transformers.js project. `rten` runs it, as for the faces.

use crate::faces::find::Pic;
use crate::faces::models::Model;
use rten::{Model as Net, NodeId, RunOptions, ThreadPool};
use rten_tensor::prelude::*;
use rten_tensor::NdTensor;
use serde::Deserialize;
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

type R<T> = Result<T, String>;

pub const LEN: usize = 768;
/// The model looks at a square of this size. A wide photo is pressed into it, as it was when the model learned.
const SIDE: usize = 224;
/// So many pieces of words it reads.
const PIECES: usize = 64;
const END: i32 = 1; // the end of the words, and what fills the rest
const UNKNOWN: i32 = 2;

macro_rules! at { ($f:literal) => { concat!("Xenova/siglip-base-patch16-224/resolve/4649052661e53c7000355844105f8a1792088239/", $f) } }
const SEE: Model = Model { name: "see.onnx", from: at!("onnx/vision_model_int8.onnx"), size: 94_098_316, sum: "6d00762fcb4aef9bdee1b886fcccc7df466f9eae321e180f97d88e24fa13ac72" };
const READ: Model = Model { name: "read.onnx", from: at!("onnx/text_model_int8.onnx"), size: 110_982_746, sum: "9cb5102160e2a2b90c0a999ed6c2b4090865c9d5aa08f09cd10993ad9b38bd5f" };
const PARTS: Model = Model { name: "pieces.json", from: at!("tokenizer.json"), size: 2_398_744, sum: "4a17c975210be5ab4c36b47d8dae4eefb866dbfb1e676e394aad85dc30a3ae08" };
pub const ALL: &[Model] = &[SEE, READ, PARTS];

struct One { net: Net, input: NodeId, out: NodeId, how: RunOptions }

impl One {
    fn load(f: &Path, input: &str, calm: fn()) -> R<Self> {
        let net = Net::load_file(f).map_err(|e| format!("The photo finder could not be read: {e}"))?;
        let id = |n: &str| net.node_id(n).map_err(|e| e.to_string());
        let (input, out) = (id(input)?, id("pooler_output")?);
        let pool = ThreadPool::with_num_threads(1);
        pool.run(calm);
        let mut how = RunOptions::default();
        how.thread_pool = Some(Arc::new(pool));
        Ok(Self { net, input, out, how })
    }
    fn run(&self, x: rten::ValueOrView) -> R<Vec<f32>> {
        let v = self.net.run(vec![(self.input, x)], &[self.out], Some(self.how.clone())).map_err(|e| e.to_string())?;
        let v = v.into_iter().next().and_then(|v| v.into_tensor::<f32>()).ok_or("not numbers")?.to_vec();
        if v.len() == LEN { Ok(v) } else { Err("the model gave something else".into()) }
    }
}

pub struct Seer(One);
impl Seer {
    pub fn load(dir: &Path, calm: fn()) -> R<Self> { One::load(&dir.join(SEE.name), "pixel_values", calm).map(Self) }
    pub fn photo(&self, p: &Pic) -> R<Vec<i8>> { Ok(small(&self.0.run(NdTensor::from_data([1, 3, SIDE, SIDE], square(p)).into())?)) }
}

/// Red, green and blue as a layer each, from -1 to 1. Each point is the mean of all pixels around its place, the near ones count more.
fn square(p: &Pic) -> Vec<f32> {
    let near = |n: usize| -> Vec<(usize, Vec<f32>)> {
        let step = n as f32 / SIDE as f32;
        let wide = step.max(1.0);
        (0..SIDE).map(|i| {
            let c = (i as f32 + 0.5) * step;
            let (a, b) = (((c - wide).round().max(0.0) as usize).min(n - 1), ((c + wide).round() as usize).clamp(1, n));
            let w: Vec<f32> = (a..b.max(a + 1)).map(|x| (1.0 - ((x as f32 + 0.5 - c) / wide).abs()).max(1e-6)).collect();
            let sum: f32 = w.iter().sum();
            (a, w.into_iter().map(|w| w / sum).collect())
        }).collect()
    };
    if p.w == 0 || p.h == 0 || p.b.len() < p.w * p.h * 3 { return vec![0.0; 3 * SIDE * SIDE]; }
    let (xs, ys) = (near(p.w), near(p.h));
    // First each row gets narrow, then the columns short.
    let mut rows = vec![0f32; p.h * SIDE * 3];
    for y in 0..p.h {
        for (x, (a, w)) in xs.iter().enumerate() {
            let to = &mut rows[(y * SIDE + x) * 3..][..3];
            for (px, w) in p.b[(y * p.w + a) * 3..].chunks_exact(3).zip(w) { for k in 0..3 { to[k] += f32::from(px[k]) * w; } }
        }
    }
    let mut out = vec![0f32; 3 * SIDE * SIDE];
    for (y, (a, w)) in ys.iter().enumerate() {
        for (j, w) in w.iter().enumerate() {
            let row = &rows[(a + j) * SIDE * 3..][..SIDE * 3];
            for x in 0..SIDE { for k in 0..3 { out[(k * SIDE + y) * SIDE + x] += row[x * 3 + k] * w; } }
        }
    }
    for v in &mut out { *v = *v / 127.5 - 1.0; }
    out
}

/// One byte a number. The largest gives the size, as only the direction counts.
pub fn small(v: &[f32]) -> Vec<i8> {
    let top = v.iter().fold(1e-6f32, |m, x| m.max(x.abs()));
    v.iter().map(|x| (x / top * 127.0).round() as i8).collect()
}

/// Small letters, no signs, one space between two words.
pub fn plain(s: &str) -> String {
    s.to_lowercase().chars().map(|c| if c.is_alphanumeric() { c } else { ' ' }).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ")
}

pub struct Reader { net: One, pieces: Pieces }
impl Reader {
    pub fn load(dir: &Path) -> R<Self> {
        if !crate::faces::models::there(dir, ALL) { return Err("The photo finder is not here yet. Press Find things on the Photos page.".into()); }
        Ok(Self { net: One::load(&dir.join(READ.name), "input_ids", || ())?, pieces: Pieces::load(&dir.join(PARTS.name))? })
    }
    /// The numbers of these words, of the length 1.
    pub fn word(&self, words: &str) -> R<Vec<f32>> {
        let mut ids = self.pieces.of(&plain(words));
        ids.truncate(PIECES - 1);
        ids.resize(PIECES, END);
        let v = self.net.run(NdTensor::from_data([1, PIECES], ids).into())?;
        let len = v.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-6);
        Ok(v.iter().map(|x| x / len).collect())
    }
}

/// The pieces of words the model knows, each with how likely it is.
struct Pieces { all: HashMap<String, (i32, f64)>, longest: usize, unknown: f64 }

impl Pieces {
    fn load(f: &Path) -> R<Self> {
        #[derive(Deserialize)]
        struct File { model: Vocab }
        #[derive(Deserialize)]
        struct Vocab { vocab: Vec<(String, f64)> }
        let bad = |e: String| format!("The photo finder could not be read: {e}");
        let f: File = serde_json::from_slice(&std::fs::read(f).map_err(|e| bad(e.to_string()))?).map_err(|e| bad(e.to_string()))?;
        Ok(Self::new(f.model.vocab))
    }
    fn new(v: Vec<(String, f64)>) -> Self {
        let longest = v.iter().map(|x| x.0.chars().count()).max().unwrap_or(1);
        let unknown = v.iter().fold(0f64, |m, x| m.min(x.1)) - 10.0;
        // The first three are signs, no words.
        Self { all: v.into_iter().enumerate().skip(3).map(|(i, (p, s))| (p, (i as i32, s))).collect(), longest, unknown }
    }
    /// The likeliest way to cut the words into pieces. Before each word stands `▁`.
    fn of(&self, words: &str) -> Vec<i32> {
        let c: Vec<char> = words.split(' ').flat_map(|w| std::iter::once('▁').chain(w.chars())).collect();
        // For each place: the best sum up to there, where its last piece began, and which it was.
        let mut best = vec![(f64::NEG_INFINITY, 0usize, UNKNOWN); c.len() + 1];
        best[0].0 = 0.0;
        for a in 0..c.len() {
            let mut p = String::new();
            for b in a + 1..=c.len().min(a + self.longest) {
                p.push(c[b - 1]);
                let (id, s) = match self.all.get(&p) { Some(x) => *x, None if b == a + 1 => (UNKNOWN, self.unknown), None => continue };
                let s = best[a].0 + s;
                if s > best[b].0 { best[b] = (s, a, id); }
            }
        }
        let (mut out, mut at) = (vec![], c.len());
        while at > 0 { let (_, a, id) = best[at]; if id != UNKNOWN || out.last() != Some(&UNKNOWN) { out.push(id); } at = a; }
        out.reverse();
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_are_cut_into_the_likeliest_pieces() {
        let v = ["<pad>", "</s>", "<unk>", "▁", "▁snow", "man", "▁snowman", "s", "▁a"].iter().zip([0.0, 0.0, 0.0, -3.0, -5.0, -6.0, -12.0, -4.0, -2.0]).map(|(p, s)| (p.to_string(), s)).collect();
        let p = Pieces::new(v);
        assert_eq!(p.of("snowman"), [4, 5]);
        assert_eq!(p.of("a snow"), [8, 4]);
        assert_eq!(p.of("snowqz"), [4, UNKNOWN], "signs it does not know are one");
        assert_eq!(plain("  Snow, & SEA! "), "snow sea");
    }

    #[test]
    fn a_picture_is_pressed_into_the_square() {
        // The left half is black, the right half white: so it is in the square, whatever the size was.
        for (w, h) in [(640, 480), (100, 300), (1, 1)] {
            let p = Pic { b: (0..w * h).flat_map(|i| [if i % w * 2 < w { 0 } else { 255 }; 3]).collect(), w, h };
            let s = square(&p);
            assert_eq!(s.len(), 3 * SIDE * SIDE);
            if w > 1 { for k in 0..3 { let row = &s[(k * SIDE + 100) * SIDE..][..SIDE]; assert!((row[20] + 1.0).abs() < 1e-3 && (row[200] - 1.0).abs() < 1e-3, "{w} {h}"); } }
        }
    }
}
