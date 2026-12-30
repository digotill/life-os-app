//! Turns a picture, and words, into 1024 numbers each. The model is SigLIP 2 Large by Google (Apache licence, `google/siglip2-large-patch16-256`),
//! made into two files by the Transformers.js project. The one that sees has two bytes a number: its file with one byte is damaged, and points
//! another way. `rten` runs both, as for the faces.

use crate::faces::find::{Pic, Pools};
use crate::faces::models::Model;
use rten::{Model as Net, NodeId};
use rten_tensor::prelude::*;
use rten_tensor::NdTensor;
use serde::Deserialize;
use std::collections::HashMap;
use std::path::Path;

type R<T> = Result<T, String>;

pub const LEN: usize = 1024;
/// The model looks at a square of this size. A wide photo is pressed into it, as it was when the model learned.
const SIDE: usize = 256;
/// So many pieces of words it reads.
const PIECES: usize = 64;
const END: i32 = 1;
const REST: i32 = 0; // fills what is left
const UNKNOWN: i32 = 3;

macro_rules! at { ($f:literal) => { concat!("onnx-community/siglip2-large-patch16-256-ONNX/resolve/c03fb63ddd5fe363212cbd08110f92a35250db6a/", $f) } }
const SEE: Model = Model { name: "see-2.onnx", from: at!("onnx/vision_model_fp16.onnx"), size: 632_433_061, sum: "f7f719385d406bde52e638069d04fc82453deff9df6aad69426375a78450fd1a" };
const READ: Model = Model { name: "read-2.onnx", from: at!("onnx/text_model_int8.onnx"), size: 568_343_664, sum: "e87f841fd9ceca9532f759e976d417374cd20dbe0290eb80203bdd3e001e0ac9" };
const PARTS: Model = Model { name: "pieces-2.json", from: at!("tokenizer.json"), size: 34_363_039, sum: "cb9140fae3ac5122c972d37adf83e1248471a38147ad76f8215c8872c6fd8322" };
/// The files of the model before.
pub const OLD: &[&str] = &["see.onnx", "read.onnx", "pieces.json"];
pub const ALL: &[Model] = &[SEE, READ, PARTS];

struct One { net: Net, input: NodeId, out: NodeId, pools: Pools }

impl One {
    fn load(dir: &Path, name: &str, input: &str, gear: fn()) -> R<Self> {
        let net = crate::thin::open(dir, name).map_err(|e| format!("The photo finder could not be read: {e}"))?;
        let id = |n: &str| net.node_id(n).map_err(|e| e.to_string());
        let (input, out) = (id(input)?, id("pooler_output")?);
        Ok(Self { net, input, out, pools: Pools::new(gear) })
    }
    fn run(&self, hand: usize, x: rten::ValueOrView) -> R<Vec<f32>> {
        let v = self.net.run(vec![(self.input, x)], &[self.out], Some(self.pools.of(hand))).map_err(|e| e.to_string())?;
        let v = v.into_iter().next().and_then(|v| v.into_tensor::<f32>()).ok_or("not numbers")?.to_vec();
        if v.len() == LEN { Ok(v) } else { Err("the model gave something else".into()) }
    }
}

pub struct Seer(One);
impl Seer {
    pub fn load(dir: &Path, gear: fn()) -> R<Self> { One::load(dir, SEE.name, "pixel_values", gear).map(Self) }
    pub fn photo(&self, hand: usize, p: &Pic) -> R<Vec<i8>> { Ok(small(&self.0.run(hand, NdTensor::from_data([1, 3, SIDE, SIDE], square(p)).into())?)) }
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

fn one(v: Vec<f32>) -> Vec<f32> {
    let len = v.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-6);
    v.iter().map(|x| x / len).collect()
}

pub struct Reader { net: One, pieces: Pieces }
impl Reader {
    pub fn load(dir: &Path) -> R<Self> {
        if !crate::faces::models::there(dir, ALL) { return Err("The photo finder is not here yet. The bell in the top bar starts the scan.".into()); }
        Ok(Self { net: One::load(dir, READ.name, "input_ids", || ())?, pieces: Pieces::load(&dir.join(PARTS.name))? })
    }
    /// The numbers of these words, of the length 1.
    pub fn word(&self, words: &str) -> R<Vec<f32>> {
        let mut ids = self.pieces.of(&plain(words));
        ids.truncate(PIECES - 1);
        ids.push(END);
        ids.resize(PIECES, REST);
        let v = self.net.run(0, NdTensor::from_data([1, PIECES], ids).into())?;
        Ok(one(v))
    }
    /// The same for several ways to say one thing, with a `+` between them.
    pub fn ways(&self, ask: &str) -> R<Vec<f32>> {
        let mut sum = vec![0f32; LEN];
        for a in ask.split('+') { for (s, x) in sum.iter_mut().zip(self.word(a)?) { *s += x; } }
        Ok(one(sum))
    }
}

/// The pieces of words the model knows, and which two of them make a longer one: the lower the number, the earlier.
struct Pieces { all: HashMap<String, i32>, join: HashMap<(i32, i32), (u32, i32)> }

impl Pieces {
    fn load(f: &Path) -> R<Self> {
        #[derive(Deserialize)]
        struct File { model: Vocab }
        #[derive(Deserialize)]
        struct Vocab { vocab: HashMap<String, i32>, merges: Vec<(String, String)> }
        let bad = |e: String| format!("The photo finder could not be read: {e}");
        let f: File = serde_json::from_slice(&std::fs::read(f).map_err(|e| bad(e.to_string()))?).map_err(|e| bad(e.to_string()))?;
        Ok(Self::new(f.model.vocab, &f.model.merges))
    }
    fn new(all: HashMap<String, i32>, merges: &[(String, String)]) -> Self {
        let join = merges.iter().enumerate().filter_map(|(n, (a, b))| Some(((*all.get(a)?, *all.get(b)?), (n as u32, *all.get(&format!("{a}{b}"))?)))).collect();
        Self { all, join }
    }
    /// One letter a piece at first, then the pair that comes first in the list grows together, until none is left. `▁` stands for a space.
    fn of(&self, words: &str) -> Vec<i32> {
        let mut v = vec![];
        for c in words.replace(' ', "▁").chars() {
            // A letter it does not know is written as its bytes.
            match self.all.get(&c.to_string()) { Some(id) => v.push(*id), None => v.extend(c.to_string().bytes().map(|b| self.all.get(&format!("<0x{b:02X}>")).copied().unwrap_or(UNKNOWN))) }
        }
        while let Some((_, id, i)) = v.windows(2).enumerate().filter_map(|(i, p)| self.join.get(&(p[0], p[1])).map(|(n, id)| (*n, *id, i))).min() { v[i] = id; v.remove(i + 1); }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_grow_together_in_the_order_of_the_list() {
        let all = ["<pad>", "<eos>", "<bos>", "<unk>", "s", "n", "o", "w", "▁", "no", "sno", "snow", "ow", "▁s", "<0xC3>", "<0xA3>"].iter().enumerate().map(|(i, p)| (p.to_string(), i as i32)).collect();
        let p = Pieces::new(all, &[("n", "o"), ("s", "no"), ("sno", "w"), ("o", "w"), ("▁", "s")].map(|(a, b)| (a.to_string(), b.to_string())));
        assert_eq!(p.of("snow"), [11]);
        assert_eq!(p.of("ow snow"), [12, 8, 11], "the pair that stands first in the list, not the one that stands first in the words");
        assert_eq!(p.of("ãq"), [14, 15, UNKNOWN]);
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
