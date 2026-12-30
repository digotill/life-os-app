//! The small paw prints where he clicks: each in a window of its own that lets every click through, and gone in under a second.

use super::{draw::Canvas, props::print, window::Pane};
use windows::Win32::Foundation::POINT;

/// So many at once. A quicker hand takes the oldest one.
const MOST: usize = 4;
/// How long one stays, in seconds.
const LASTS: f32 = 0.9;
/// Its size in units, against the pet.
const SIZE: f32 = 10.0;

struct One { pane: Pane, canvas: Canvas, at: (f32, f32), age: f32, scale: f32 }
#[derive(Default)]
pub struct Prints(Vec<One>);

impl Prints {
    /// He clicked there.
    pub fn put(&mut self, x: f32, y: f32, scale: f32) {
        let i = if self.0.len() < MOST { let Some(pane) = Pane::new(true) else { return }; self.0.push(One { pane, canvas: Canvas::new(), at: (x, y), age: 0.0, scale }); self.0.len() - 1 }
            else { (0..self.0.len()).max_by(|a, b| self.0[*a].age.total_cmp(&self.0[*b].age)).unwrap_or(0) };
        let one = &mut self.0[i];
        (one.at, one.age, one.scale) = ((x, y), 0.0, scale);
    }

    /// True while one is there.
    pub fn step(&mut self, dt: f32) -> bool {
        let mut any = false;
        for one in self.0.iter_mut().filter(|o| o.age < LASTS) {
            one.age += dt;
            if one.age >= LASTS { one.pane.hide(); one.canvas = Canvas::new(); continue; }
            any = true;
            let mut marks = vec![];
            print(one.age / LASTS, (0.0, 0.0), SIZE, &mut marks);
            let half = one.canvas.sign(&marks, SIZE * 1.6, one.scale);
            // Beside the point of the pointer, so that the pointer does not hide it.
            let at = POINT { x: (one.at.0 + 5.0 * one.scale) as i32 - half as i32, y: (one.at.1 + 9.0 * one.scale) as i32 - half as i32 };
            one.pane.show(&one.canvas, at, 255);
        }
        any
    }
    pub fn hide(&mut self) { self.0.clear(); }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_print_comes_and_goes_and_there_are_never_many() {
        let mut p = Prints::default();
        assert!(!p.step(0.016));
        for i in 0..9u8 { p.put(300.0 + i as f32, 200.0, 1.2); assert!(p.step(0.016)); }
        assert_eq!(p.0.len(), MOST);
        assert!(p.0.iter().all(|o| o.canvas.px.iter().any(|b| *b > 200)));
        for _ in 0..60 { p.step(0.016); }
        assert!(!p.step(0.016) && p.0.iter().all(|o| o.canvas.px.is_empty()), "nothing stays in memory");
    }
}
