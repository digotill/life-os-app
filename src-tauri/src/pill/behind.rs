//! What is behind the pill, blurred. It is for the days when the blur of Windows draws solid. While the pill shows, a
//! helper thread copies the few pixels behind it, makes them small and soft, and hands them to the pill. The copy stays in
//! memory, is never written to a file, and goes with the pill. The pill is left out of screen copies, so it never sees itself.

use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::Duration;
use windows::Win32::Foundation::RECT;
use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext};

/// How soft, in DIPs: what CSS calls `blur(12px)`.
const BLUR: f32 = 12.0;
/// One cell of the small picture, in DIPs. Under this blur nobody sees that it is small.
const CELL: f32 = 2.0;
/// How often the copy is renewed: while the user dictates, and under a message that stays.
pub const TALK: Duration = Duration::from_millis(250);
pub const STAND: Duration = Duration::from_secs(1);

/// Screen pixels in one cell, at this scale.
pub fn cell(scale: f32) -> u32 { (CELL * scale).round().max(1.0) as u32 }

/// The small, soft picture. `Debug` tells its size only, never what is in it.
#[derive(Clone)]
pub struct Soft {
    /// Which showing of the pill it is for.
    pub id: u64,
    pub w: u32,
    pub h: u32,
    /// Blue, green, red and a full alpha for each cell, top row first.
    pub bgra: Vec<u8>,
    /// The lightest cell, as the grey that is just as light (0 to 255).
    pub lightest: f32,
}

impl std::fmt::Debug for Soft {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "Soft({} x {})", self.w, self.h) }
}

/// The mean of each `cell` x `cell` square, for blue, green and red. The last squares may be cut.
fn small(bgr: &[u8], w: usize, h: usize, cell: usize) -> (Vec<[f32; 3]>, usize, usize) {
    let (sw, sh) = (w.div_ceil(cell), h.div_ceil(cell));
    let mut sum = vec![[0f32; 4]; sw * sh];
    for (i, p) in bgr.chunks_exact(3).take(w * h).enumerate() {
        let s = &mut sum[i / w / cell * sw + i % w / cell];
        for c in 0..3 { s[c] += p[c] as f32; }
        s[3] += 1.0;
    }
    (sum.iter().map(|s| std::array::from_fn(|c| s[c] / s[3].max(1.0))).collect(), sw, sh)
}

/// One pass of a mean over `2 * r + 1` cells along lines of `len` cells that are `step` apart. Past the edge it goes back in, as in a mirror.
fn mean(from: &[[f32; 3]], to: &mut [[f32; 3]], start: usize, len: usize, step: usize, r: isize) {
    let last = len as isize - 1;
    let at = |i: isize| from[start + (if i < 0 { -i - 1 } else if i > last { 2 * last + 1 - i } else { i }).clamp(0, last) as usize * step];
    let mut sum = [0f32; 3];
    for i in -r..=r { let p = at(i); for c in 0..3 { sum[c] += p[c]; } }
    for i in 0..len as isize {
        to[start + i as usize * step] = sum.map(|v| v / (2 * r + 1) as f32);
        let (next, gone) = (at(i + r + 1), at(i - r));
        for c in 0..3 { sum[c] += next[c] - gone[c]; }
    }
}

/// Three means in each direction come very close to a true soft blur of `sigma` cells.
fn soften(p: &mut [[f32; 3]], w: usize, h: usize, sigma: f32) {
    let r = (((4.0 * sigma * sigma + 1.0).sqrt() - 1.0) / 2.0).round().max(1.0) as isize;
    let mut to = p.to_vec();
    for _ in 0..3 {
        for y in 0..h { mean(p, &mut to, y * w, w, 1, r); }
        for x in 0..w { mean(&to, p, x, h, w, r); }
    }
}

/// The soft picture of a copy.
pub fn soft(id: u64, bgr: &[u8], w: u32, h: u32, scale: f32) -> Soft {
    let cell = cell(scale) as usize;
    let (mut p, sw, sh) = small(bgr, w as usize, h as usize, cell);
    soften(&mut p, sw, sh, BLUR * scale / cell as f32);
    let lightest = p.iter().map(|[b, g, r]| super::look::light([*r, *g, *b])).fold(0.0, f32::max);
    let bgra = p.iter().flat_map(|c| [c[0], c[1], c[2], 255.0].map(|v| (v + 0.5) as u8)).collect();
    Soft { id, w: sw as u32, h: sh as u32, bgra, lightest: super::look::grey(lightest) }
}

/// Worth drawing. All black as the first copy is a protected film, or a screen that gives no copy. Later it is a window that turned black, and the light picture before it must go.
fn new(last: Option<&Soft>, s: &Soft) -> bool { last.map_or(s.lightest > 0.0, |l| !same(l, s)) }

/// Too little changed to draw again.
fn same(a: &Soft, b: &Soft) -> bool { a.bgra.len() == b.bgra.len() && a.bgra.iter().zip(&b.bgra).all(|(x, y)| x.abs_diff(*y) <= 2) }

/// One soft picture of the screen at `r`, now. The thread must be aware of the scale of each screen.
pub fn look_at(id: u64, r: RECT, scale: f32) -> Option<Soft> {
    let (bgr, w, h) = unsafe { crate::pc::shot::copy(r) }?;
    Some(soft(id, &bgr, w, h, scale))
}

/// Copies what is behind until this is dropped.
pub struct Behind { every: Sender<Duration>, now: Duration }

impl Behind {
    pub fn start(id: u64, r: RECT, scale: f32, every: Duration) -> Option<Behind> {
        let (tx, rx) = mpsc::channel();
        std::thread::Builder::new().name("pill blur".into()).spawn(move || {
            unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
            let (mut every, mut last) = (every, None::<Soft>);
            loop {
                if let Some(s) = look_at(id, r, scale) && new(last.as_ref(), &s) {
                    super::send(super::PillEvent::Behind(s.clone()));
                    last = Some(s);
                }
                match rx.recv_timeout(every) {
                    Ok(e) => every = e,
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => return,
                }
            }
        }).ok()?;
        Some(Behind { every: tx, now: every })
    }

    pub fn every(&mut self, d: Duration) {
        if self.now != d { self.now = d; let _ = self.every.send(d); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(w: usize, h: usize, at: impl Fn(usize, usize) -> [u8; 3]) -> Vec<u8> { (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).flat_map(|(x, y)| at(x, y)).collect() }

    #[test]
    fn one_colour_stays_that_colour_to_the_edge() {
        // 805 x 126 is the pill's window at 175%: the cells do not fit a whole number of times.
        let s = soft(7, &picture(805, 126, |_, _| [40, 120, 200]), 805, 126, 1.75);
        assert_eq!((s.id, cell(1.75), s.w, s.h), (7, 4, 202, 32));
        assert!(s.bgra.chunks_exact(4).all(|p| p == [40, 120, 200, 255]));
        let black = soft(7, &[0; 300], 10, 10, 1.0);
        assert!(!new(None, &black) && new(Some(&s), &black) && new(None, &s), "an all black copy is no copy, but a light window can turn black");
    }

    #[test]
    fn letters_melt_and_sides_stay_apart() {
        // Black stripes of 2 pixels on white, as letters are.
        let s = soft(0, &picture(460, 72, |x, _| if x / 2 % 2 == 0 { [255; 3] } else { [0; 3] }), 460, 72, 1.0);
        let row = |s: &Soft| (0..s.w as usize).map(|x| s.bgra[(s.h as usize / 2 * s.w as usize + x) * 4]).collect::<Vec<u8>>();
        let r = row(&s);
        let spread = |r: &[u8]| r.iter().max().unwrap() - r.iter().min().unwrap();
        assert!(spread(&r[20..210]) <= 1 && spread(&r) <= 16, "{r:?}");
        // White at the left, dark at the right: each side keeps its light, with a soft step between.
        let s = soft(0, &picture(460, 72, |x, _| if x < 230 { [250; 3] } else { [10; 3] }), 460, 72, 1.0);
        let r = row(&s);
        assert!(r[0] == 250 && r[r.len() - 1] == 10 && r.windows(2).all(|p| p[0] >= p[1] && p[0] - p[1] < 24), "{r:?}");
        assert!((r[r.len() / 2] as i32 - 130).abs() < 14 && s.lightest > 245.0);
        // As soft as CSS makes it: 84% of the step is done one sigma from the middle.
        let one = r[115 - (BLUR / CELL) as usize] as f32;
        assert!((one - (10.0 + 240.0 * 0.841)).abs() < 14.0, "{one}");
    }

    #[test]
    fn nothing_new_is_not_sent_again() {
        let s = |v: u8| soft(0, &picture(40, 20, |_, _| [v; 3]), 40, 20, 1.0);
        assert!(same(&s(100), &s(101)) && !same(&s(100), &s(110)));
    }
}
