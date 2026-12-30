//! What one photo says of itself, and whether two are the same picture. First a print of 128 places (is a place lighter than the one to its
//! right, and than the one below it): it finds the few that may be the same among all of them. Then a closer look at both small copies,
//! 64 x 64 places, tells a copy from the next shot of a burst. The time that the camera wrote has the last word: two shots are never one.

use crate::library::{cloud_only, Clip};
use crate::review::{colours, whole};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Read;
use std::path::Path;

/// So many of the 128 places may differ in the same picture. Of 5,000 photos that have nothing to do with each other no two came under 14.
pub const NEAR: u32 = 12;
/// A strong filter with dark corners changes more of them, so up to here only that is asked. 1 of 2.6 million unrelated pairs came under 16.
pub const FILTER: u32 = 20;
/// Two shots of one moment.
pub const ALIKE: u32 = 30;
/// The small copies are at most this long.
const SIDE: u32 = 640;
const N: usize = 64;

/// A photo by its key. `a` and `b` are the print, both 0 when the picture says nearly nothing (one colour). `w` and `h` are of the whole
/// picture, 0 when it lies only in the cloud (`cloud`). `at` is when the camera took it, in ms, 0 when it does not say, and `fine` whether
/// the ms are known too. `place`: it knows where.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Seen {
    pub k: String,
    #[serde(default)] pub a: u64, #[serde(default)] pub b: u64, #[serde(default)] pub r: f32,
    #[serde(default)] pub w: u32, #[serde(default)] pub h: u32,
    #[serde(default)] pub at: i64, #[serde(default)] pub fine: bool, #[serde(default)] pub place: bool, #[serde(default)] pub cloud: bool,
}

impl Seen {
    pub fn far(&self, o: &Seen) -> Option<u32> {
        if (self.a | self.b) == 0 || (o.a | o.b) == 0 || (self.r / o.r - 1.0).abs() > 0.04 { return None; }
        Some((self.a ^ o.a).count_ones() + (self.b ^ o.b).count_ones())
    }
    /// The camera says that these are two shots.
    pub fn two_shots(&self, o: &Seen) -> bool { self.at != 0 && o.at != 0 && if self.fine && o.fine { self.at != o.at } else { self.at / 1000 != o.at / 1000 } }
    pub fn pixels(&self) -> u64 { u64::from(self.w) * u64::from(self.h) }
}

/// How light each place is.
fn light(c: &[u8]) -> Vec<u8> { c.chunks_exact(3).map(|p| ((u32::from(p[0]) * 29 + u32::from(p[1]) * 150 + u32::from(p[2]) * 77) >> 8) as u8).collect() }

/// The mean of each of `w` x `h` parts.
fn parts(g: &[u8], gw: usize, gh: usize, w: usize, h: usize) -> Vec<f32> {
    (0..w * h).map(|i| {
        let (x, y) = (i % w, i / w);
        let (l, t) = (x * gw / w, y * gh / h);
        let (r, b) = (((x + 1) * gw / w).max(l + 1), ((y + 1) * gh / h).max(t + 1));
        let sum: u32 = (t..b).flat_map(|y| &g[y * gw + l..y * gw + r]).map(|p| u32::from(*p)).sum();
        sum as f32 / ((r - l) * (b - t)) as f32
    }).collect()
}

fn print(g: &[u8], w: usize, h: usize) -> Option<(u64, u64)> {
    if w < 9 || h < 9 { return None; }
    let (m, k) = (parts(g, w, h, 9, 8), parts(g, w, h, 8, 9));
    let mean = m.iter().sum::<f32>() / 72.0;
    if m.iter().map(|x| (x - mean).powi(2)).sum::<f32>() / 72.0 < 9.0 { return None; }
    let bits = |f: &dyn Fn(usize) -> bool| (0..64).fold(0u64, |n, i| n << 1 | u64::from(f(i)));
    let a = bits(&|i| { let at = i / 8 * 9 + i % 8; m[at] > m[at + 1] + 0.5 });
    let b = bits(&|i| k[i] > k[i + 8] + 0.5);
    // A sky that only gets lighter: many pictures would share that print.
    (8..=120).contains(&(a.count_ones() + b.count_ones())).then_some((a, b))
}

/// The size of the whole picture as one sees it, from the first bytes when they say it: to open twelve million pixels for that takes long.
fn size(p: &Path, head: &[u8]) -> (u32, u32) {
    let png = head.starts_with(b"\x89PNG") && head.len() > 24;
    let n = |i: usize| u32::from_be_bytes([head[i], head[i + 1], head[i + 2], head[i + 3]]);
    let own = if png { Some((n(16), n(20))) } else if head.starts_with(&[0xFF, 0xD8]) { crate::photos::jpeg_size(head) } else { None };
    let (w, h) = own.or_else(|| whole(p)).unwrap_or_default();
    if own.is_some() && crate::cut::turned(head) > 4 { (h, w) } else { (w, h) }
}

/// Looks at a photo: its small copy, and the first bytes of the file itself. One that lies only in the cloud is never opened. None: it
/// has no small copy yet and cannot get one now. The thread must have COM.
pub fn look(c: &Clip, thumbs: &Path) -> Option<Seen> {
    let p = Path::new(&c.path);
    let cloud = cloud_only(&fs::metadata(p).ok()?);
    let small = thumbs.join(format!("{}.jpg", c.key));
    let small = if small.is_file() { small } else if cloud { return None } else { match crate::previews::of(p, thumbs, false) { Ok(s) => s, Err(_) => return Some(Seen { k: c.key.clone(), ..Seen::default() }) } };
    let mut s = Seen { k: c.key.clone(), cloud, ..Seen::default() };
    if let Some((c, w, h)) = colours(&small, SIDE) { (s.a, s.b) = print(&light(&c), w, h).unwrap_or_default(); s.r = w as f32 / h.max(1) as f32; }
    if cloud { return Some(s); }
    let mut head = vec![];
    fs::File::open(p).ok()?.take(256 << 10).read_to_end(&mut head).ok()?;
    (s.w, s.h) = size(p, &head);
    let t = crate::cut::taken(&head);
    (s.at, s.fine, s.place) = (t.at, t.fine, t.place);
    Some(s)
}

/// How two small copies differ: in light, in colour, and in the place that differs most once both are as light as each other. Both are made
/// a little soft first, so a copy that was saved badly differs little and a hand that moved differs much. `part` is the same in places of
/// 3 x 3 points: one word in a chat or an arrow drawn on a photo is lost in the 64 x 64.
/// `filter`: one of them is the other one with a filter, as far as the pictures say.
pub struct Apart { pub light: f32, pub colour: f32, pub most: f32, pub part: f32, pub filter: bool }
/// Each place with a little of its neighbours.
fn soft(m: &[f32], w: usize, h: usize) -> Vec<f32> {
    let across: Vec<f32> = (0..w * h).map(|i| { let (x, y) = (i % w, i / w); (m[y * w + x.saturating_sub(1)] + 2.0 * m[i] + m[y * w + (x + 1).min(w - 1)]) / 4.0 }).collect();
    (0..w * h).map(|i| { let (x, y) = (i % w, i / w); (across[y.saturating_sub(1) * w + x] + 2.0 * across[i] + across[(y + 1).min(h - 1) * w + x]) / 4.0 }).collect()
}
pub fn apart(a: &Path, b: &Path) -> Option<Apart> {
    let one = |p: &Path| {
        let (c, w, h) = colours(p, SIDE)?;
        if w < N || h < N { return None; }
        let of = |k: usize| c.iter().skip(k).step_by(3).copied().collect::<Vec<u8>>();
        let [blue, green, red] = [0, 1, 2].map(of);
        let [bl, gr, re] = [&blue, &green, &red].map(|c| parts(c, w, h, 16, 16));
        let hue: Vec<f32> = (0..512).map(|i| if i < 256 { re[i] - gr[i] } else { bl[i - 256] - gr[i - 256] }).collect();
        let g = light(&c);
        let fine = (w >= M && h >= M).then(|| [red, green, blue].map(|c| soft(&parts(&c, w, h, M, M), M, M).iter().map(|v| v / 255.0).collect::<Vec<f32>>()));
        Some((hue, soft(&parts(&g, w, h, N, N), N, N), g, w, h, fine))
    };
    let ((p, a, g, w, h, f), (q, b, g2, w2, h2, f2)) = (one(a)?, one(b)?);
    let mean = |v: &[f32]| v.iter().sum::<f32>() / v.len() as f32;
    let (x, y) = (mean(&a), mean(&b));
    let (n, k) = (w.min(w2) / 3, h.min(h2) / 3);
    let both: Vec<f32> = parts(&g, w, h, n, k).iter().zip(parts(&g2, w2, h2, n, k)).map(|(a, b)| (a - x) - (b - y)).collect();
    let part = soft(&both, n, k).iter().map(|d| d.abs()).fold(0.0, f32::max);
    let (light, colour) = ((x - y).abs(), p.iter().zip(&q).map(|(a, b)| (a - b).abs()).sum::<f32>() / 512.0);
    let filter = edit(light, colour) && f.zip(f2).is_some_and(|(f, f2)| explains(&f, &f2) || explains(&f2, &f));
    Some(Apart { part, light, colour, filter, most: a.iter().zip(&b).map(|(a, b)| ((a - x) - (b - y)).abs()).fold(0.0, f32::max) })
}

/// Made lighter, stronger in colour or black and white: that is an edit, and he may want both.
fn edit(light: f32, colour: f32) -> bool { light > 1.5 || colour > 2.0 }

/// The places a side in which a filter is looked for: fine enough that a hand or a face that moved shows.
const M: usize = 128;
/// What a filter may do to a place: its three colours in any mix, a curve, darker corners, and more or less than what is around it.
const WAYS: usize = 9;
const LEFT: f32 = 0.18;
const LEFT_MOST: f32 = 1.2;
const DETAIL: f32 = 0.95;
const NONE: f32 = 0.6 / 255.0;
const LEFT_PLAIN: f32 = 0.05;

/// Whether a filter over `a` gives the light of `b`: the best one is worked out, and next to nothing may be left. `LEFT` and `LEFT_MOST`
/// are shares of how much the light in `b` goes up and down, and the fine lines of both must go together (`DETAIL`). Tried on 300 photos
/// with 20 filters, saved in another size: 98 in 100 pass. Of 5,000 unrelated photos no two. Of films of people who sit still, taken a
/// quarter of a second to three seconds apart, 4 in 100 would pass, so the time of the camera is asked first (`verdict`).
fn explains(a: &[Vec<f32>; 3], b: &[Vec<f32>; 3]) -> bool {
    let lum = |c: &[Vec<f32>; 3]| -> Vec<f32> { (0..M * M).map(|i| 0.301 * c[0][i] + 0.586 * c[1][i] + 0.113 * c[2][i]).collect() };
    let (y, t) = (lum(a), lum(b));
    let round = around(&y);
    let at = |i: usize| (i as f32 / (M - 1) as f32 * 2.0 - 1.0).powi(2) / 2.0;
    let row = |i: usize| { let (l, far) = (y[i], at(i % M) + at(i / M)); [1.0, a[0][i], a[1][i], a[2][i], l * l, l * l * l, far, far * l, round[i]] };
    let mut m = [[0f64; WAYS + 1]; WAYS];
    for (i, t) in t.iter().enumerate() {
        let r = row(i);
        for j in 0..WAYS { for k in 0..WAYS { m[j][k] += f64::from(r[j] * r[k]); } m[j][WAYS] += f64::from(r[j] * t); }
    }
    for (j, r) in m.iter_mut().enumerate() { r[j] += 1e-3; }
    let w = solve(m);
    let made: Vec<f32> = (0..M * M).map(|i| row(i).iter().zip(&w).map(|(a, b)| f64::from(*a) * b).sum::<f64>() as f32).collect();
    let rest: Vec<f32> = t.iter().zip(&made).map(|(a, b)| a - b).collect();
    let goes = spread(&t).max(1e-3);
    if spread(&rest) >= LEFT * goes || rest.iter().fold(0f32, |m, v| m.max(v.abs())) >= LEFT_MOST * goes { return false; }
    let lines = |v: &[f32]| -> Vec<f32> { v.iter().zip(soft(&soft(v, M, M), M, M)).map(|(a, b)| a - b).collect() };
    let (p, q) = (lines(&made), lines(&t));
    // A fog or a wall has no lines, only what the JPG did to it. Then nearly nothing may be left.
    if spread(&q) < NONE { return spread(&rest) < LEFT_PLAIN * goes; }
    let both = p.iter().zip(&q).map(|(a, b)| a * b).sum::<f32>() / p.len() as f32;
    both > DETAIL * spread(&p) * spread(&q)
}
fn spread(v: &[f32]) -> f32 { let m = v.iter().sum::<f32>() / v.len() as f32; (v.iter().map(|x| (x - m).powi(2)).sum::<f32>() / v.len() as f32).sqrt() }
/// How light it is around each place: 16 x 16 means with soft steps between them.
fn around(y: &[f32]) -> Vec<f32> {
    const K: usize = 16;
    let step = M / K;
    let m: Vec<f32> = (0..K * K).map(|i| (0..step * step).map(|j| y[(i / K * step + j / step) * M + i % K * step + j % step]).sum::<f32>() / (step * step) as f32).collect();
    let on = |v: usize| { let p = ((v as f32 + 0.5) / step as f32 - 0.5).clamp(0.0, (K - 1) as f32); (p as usize, (p as usize + 1).min(K - 1), p.fract()) };
    (0..M * M).map(|i| {
        let ((l, r, x), (t, b, y)) = (on(i % M), on(i / M));
        let line = |k: usize| m[k * K + l] * (1.0 - x) + m[k * K + r] * x;
        line(t) * (1.0 - y) + line(b) * y
    }).collect()
}
/// The weights that fit best: a small set of equations, solved from the largest number down.
fn solve(mut m: [[f64; WAYS + 1]; WAYS]) -> [f64; WAYS] {
    for i in 0..WAYS {
        let top = (i..WAYS).max_by(|a, b| m[*a][i].abs().total_cmp(&m[*b][i].abs())).unwrap_or(i);
        m.swap(i, top);
        let r = m[i];
        for (j, l) in m.iter_mut().enumerate() { if j != i { let f = l[i] / r[i]; for (x, y) in l.iter_mut().zip(&r) { *x -= f * y; } } }
    }
    std::array::from_fn(|i| m[i][WAYS] / m[i][i])
}

/// Tried on photos and films: every copy that was saved again passes, of shots where the hand moved a little 2 in 100, a little
/// more none. The looser one is for two that the camera says are one shot.
const SAME: f32 = 12.0;
const SAME_SHOT: f32 = 30.0;
/// More than this in one small part: another word, or something drawn on it. Tried on made-up chats and pictures: copies that
/// were made smaller and saved badly came to 9.5, one other word to 17 and more.
const PART: f32 = 12.0;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Is { Same, /** the same but for a small part: they stand together, and the press for all leaves them */ Part, /** the same shot with a filter or in other colours */ Colour, Near, Other }

/// `bytes`: both files are as long to the byte.
pub fn verdict(a: &Seen, b: &Seen, bytes: bool, x: &Apart) -> Is {
    if x.filter && !a.two_shots(b) { return Is::Colour; }
    if x.light > 24.0 || x.most > 60.0 { return Is::Other; }
    if edit(x.light, x.colour) { return Is::Near; }
    let known = a.at != 0 && b.at != 0;
    if a.two_shots(b) { return Is::Near; }
    let same = if x.part < PART { Is::Same } else { Is::Part };
    if bytes && x.most < SAME { return same; }
    // Every shot of a burst has the same size, so another size at the same second is a copy.
    let shot = known && ((a.fine && b.fine) || (a.w > 0 && b.w > 0 && a.pixels() != b.pixels()));
    if x.most < if shot { SAME_SHOT } else { SAME } { same } else { Is::Near }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::review::made;

    fn tmp() -> std::path::PathBuf { let d = std::env::temp_dir().join(format!("life-os-doubles-look-{}", std::process::id())); let _ = fs::remove_dir_all(&d); fs::create_dir_all(&d).unwrap(); d }

    #[test]
    fn a_copy_is_the_same_and_a_part_that_changed_is_not() {
        let d = tmp();
        let put = |n: &str, b: Vec<u8>| { let p = d.join(n); fs::write(&p, b).unwrap(); p };
        let jpeg = |b: &[u8], w, h| crate::review::with_com(|| crate::pc::bin::jpeg(b, w, h).unwrap());
        let (a, small, other) = (put("a.jpg", made(1, 1200, 900)), put("b.jpg", made(1, 800, 600)), put("c.jpg", made(4, 1200, 900)));
        let far = |x: &Path, y: &Path| crate::review::with_com(|| apart(x, y)).unwrap();
        assert!(far(&a, &small).most < SAME && far(&a, &other).most > 60.0);
        assert!(far(&a, &small).part < PART);
        // Two chats with one other word, and a thin line drawn on a photo: too small for the 64 x 64, and not one picture.
        let chat = |n: usize| { let mut b = vec![250u8; 1170 * 2532 * 3]; for l in 0..14 { for y in 0..34 { for x in 0..500 { let on = (x / 9 * 7 + l * 5 + if l == 7 && x < 30 { n } else { 0 }) % 3 == 0; if on { b[((300 + l * 150 + y) * 1170 + 100 + x) * 3..][..3].fill(20); } } } } b };
        let (one, two) = (put("e.jpg", jpeg(&chat(0), 1170, 2532)), put("f.jpg", jpeg(&chat(1), 1170, 2532)));
        let x = far(&one, &two);
        // Windows makes pictures smaller more smoothly than Wine, so there the 64 x 64 may see the word too. Never the same, with a time or without.
        assert!(x.part > PART, "{} {}", x.most, x.part);
        let shot = Seen { at: 5_100, fine: true, ..Seen::default() };
        assert_ne!(verdict(&Seen::default(), &Seen::default(), false, &x), Is::Same);
        assert_eq!(verdict(&shot, &shot, false, &x), Is::Part, "{} {}", x.most, x.part);
        let mut b = crate::review::scene(1, 1200, 900);
        for i in 0..400 { for y in 0..5 { b[((200 + i / 3 + y) * 1200 + 300 + i) * 3..][..3].fill(255); } }
        let x = far(&a, &put("g.jpg", jpeg(&b, 1200, 900)));
        assert!(x.part > PART, "{} {}", x.most, x.part);
        // An eye that shut: a small dark part.
        let mut b = crate::review::scene(1, 1200, 900);
        for y in 400..460 { for x in 500..570 { b[(y * 1200 + x) * 3..][..3].fill(20); } }
        let eye = far(&a, &put("d.jpg", jpeg(&b, 1200, 900)));
        assert!(eye.most > SAME, "{}", eye.most);
        let (g, w, h) = crate::review::with_com(|| colours(&a, SIDE)).unwrap();
        let (g2, w2, h2) = crate::review::with_com(|| colours(&small, SIDE)).unwrap();
        let (g, g2) = (light(&g), light(&g2));
        let of = |p: Option<(u64, u64)>| { let (a, b) = p.unwrap(); Seen { a, b, r: 1.33, ..Seen::default() } };
        assert!(of(print(&g, w, h)).far(&of(print(&g2, w2, h2))).unwrap() <= NEAR);
        assert_eq!(print(&[90; 300 * 200], 300, 200), None, "one colour says nothing");
        assert_eq!(Seen::default().far(&Seen::default()), None);
        assert_eq!(size(&a, &fs::read(&a).unwrap()), (1200, 900));
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn two_shots_are_never_one_however_alike_they_look() {
        let (clear, soft) = (Apart { light: 0.3, colour: 1.0, most: 3.0, part: 4.0, filter: false }, Apart { light: 0.3, colour: 1.0, most: 20.0, part: 9.0, filter: false });
        let at = |at: i64, fine: bool, w: u32| Seen { at, fine, w, h: w, ..Seen::default() };
        assert_eq!(verdict(&at(5_100, true, 100), &at(5_300, true, 100), false, &clear), Is::Near, "a burst");
        assert_eq!(verdict(&at(5_000, false, 100), &at(8_000, false, 100), false, &clear), Is::Near);
        assert_eq!(verdict(&at(5_100, true, 100), &at(5_100, true, 100), false, &soft), Is::Same, "one shot that was saved badly");
        assert_eq!(verdict(&at(5_100, true, 100), &at(5_000, false, 50), false, &soft), Is::Same, "a smaller copy of that second");
        assert_eq!(verdict(&at(5_000, false, 100), &at(5_000, false, 100), false, &soft), Is::Near, "maybe a burst of a camera that counts no ms");
        assert_eq!(verdict(&at(5_100, true, 100), &at(0, false, 50), false, &clear), Is::Same, "a copy that forgot its day");
        assert_eq!(verdict(&at(0, false, 100), &at(0, false, 50), false, &soft), Is::Near);
        assert_eq!(verdict(&at(0, false, 0), &at(0, false, 0), true, &clear), Is::Same);
        assert_eq!(verdict(&at(5_100, true, 100), &at(5_300, true, 100), true, &clear), Is::Near, "as long to the byte by chance");
        assert_eq!(verdict(&at(0, false, 1), &at(0, false, 1), true, &Apart { light: 0.0, colour: 0.0, most: 90.0, part: 90.0, filter: false }), Is::Other);
        // Black and white, and far lighter than any copy.
        let tone = |filter: bool| Apart { light: 40.0, colour: 9.0, most: 90.0, part: 90.0, filter };
        assert_eq!(verdict(&at(5_100, true, 100), &at(5_100, true, 100), false, &tone(true)), Is::Colour);
        assert_eq!(verdict(&at(5_100, true, 100), &at(0, false, 50), false, &tone(true)), Is::Colour, "an app that forgot the day");
        assert_eq!(verdict(&at(5_100, true, 100), &at(5_300, true, 100), false, &tone(true)), Is::Other, "the next shot of a burst");
        assert_eq!(verdict(&at(0, false, 100), &at(0, false, 100), false, &tone(false)), Is::Other);
    }

    #[test]
    fn a_filter_is_known_and_a_picture_that_moved_is_not_one() {
        let d = std::env::temp_dir().join(format!("life-os-doubles-filter-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        // Blue, green, red of each place, in another size than the first one, as an app saves it.
        let put = |n: &str, seed: u32, (w, h): (usize, usize), f: &dyn Fn([f32; 3], f32) -> [f32; 3]| {
            let mut b = crate::review::scene(seed, w, h);
            for (i, p) in b.chunks_exact_mut(3).enumerate() {
                let (x, y) = ((i % w) as f32 / w as f32 * 2.0 - 1.0, (i / w) as f32 / h as f32 * 2.0 - 1.0);
                let c = f([p[0], p[1], p[2]].map(|v| f32::from(v) / 255.0), (x * x + y * y) / 2.0);
                for (p, c) in p.iter_mut().zip(c) { *p = (c * 255.0).clamp(0.0, 255.0) as u8; }
            }
            let to = d.join(n);
            fs::write(&to, crate::review::with_com(|| crate::pc::bin::jpeg(&b, w, h).unwrap())).unwrap();
            to
        };
        let far = |x: &Path, y: &Path| crate::review::with_com(|| apart(x, y)).unwrap();
        let none = Seen::default();
        let (big, small) = ((1200, 900), (900, 675));
        let a = put("a.jpg", 1, big, &|c, _| c);
        let grey = |c: [f32; 3]| c[0] * 0.11 + c[1] * 0.59 + c[2] * 0.3;
        let filters: [(&str, &dyn Fn([f32; 3], f32) -> [f32; 3]); 5] = [
            ("black and white", &|c, _| [grey(c); 3]),
            ("warm", &|c, _| [c[0] * 0.8, c[1], c[2] * 1.1]),
            ("faded", &|c, _| c.map(|v| 0.16 + v * 0.7)),
            ("lighter", &|c, _| c.map(|v| v.powf(0.7))),
            ("old, with dark corners", &|c, far| { let g = grey(c) * (1.0 - 0.45 * far); [g * 0.7, g * 0.9, g] }),
        ];
        for (n, f) in filters { assert_eq!(verdict(&none, &none, false, &far(&a, &put("b.jpg", 1, small, f))), Is::Colour, "{n}"); }
        assert_eq!(verdict(&none, &none, false, &far(&a, &put("c.jpg", 1, small, &|c, _| c))), Is::Same, "a copy is no filter");
        // Another picture in black and white, and a thing that moved while it was also made grey.
        assert_ne!(verdict(&none, &none, false, &far(&a, &put("d.jpg", 4, small, &|c, _| [grey(c); 3]))), Is::Colour);
        let mut b = crate::review::scene(1, 1200, 900);
        for p in b.chunks_exact_mut(3) { let g = grey([p[0], p[1], p[2]].map(f32::from)) as u8; p.fill(g); }
        b.rotate_right(24 * 3 + 16 * 1200 * 3);
        let moved = d.join("e.jpg");
        fs::write(&moved, crate::review::with_com(|| crate::pc::bin::jpeg(&b, 1200, 900).unwrap())).unwrap();
        assert_ne!(verdict(&none, &none, false, &far(&a, &moved)), Is::Colour);
        fs::remove_dir_all(&d).unwrap();
    }
}
