//! What the pill shows, in layers: the new content fades in while the old one fades out, so nothing jumps to empty.
//! Each layer has its own spring, so a change in the middle of a change goes on from what is on the screen.

use super::spring::{Spring, OUT, TEXT};

pub struct Layer<T> {
    pub what: T,
    pub fade: Spring,
}

/// The last one is the content now, those before it are on their way out.
pub struct Layers<T>(Vec<Layer<T>>);

/// More than this and the oldest, which is all but gone, is dropped.
const MOST: usize = 3;

impl<T> Default for Layers<T> { fn default() -> Self { Layers(Vec::new()) } }

impl<T> Layers<T> {
    /// Other content: it fades in over the old one, which fades out from where it is.
    pub fn fresh(&mut self, what: T) {
        for l in &mut self.0 { l.fade.go(0.0, OUT); }
        let mut fade = Spring::new(0.0, TEXT, 0.005);
        fade.target = 1.0;
        self.0.push(Layer { what, fade });
        if self.0.len() > MOST { self.0.remove(0); }
    }

    pub fn top(&mut self) -> Option<&mut T> { self.0.last_mut().map(|l| &mut l.what) }
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &Layer<T>> + ExactSizeIterator { self.0.iter() }
    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut Layer<T>> { self.0.iter_mut() }
    pub fn clear(&mut self) { self.0.clear() }
    pub fn settled(&self) -> bool { self.0.len() <= 1 && self.0.iter().all(|l| l.fade.settled()) }

    pub fn step(&mut self, dt: f32) {
        for l in &mut self.0 { l.fade.step(dt); }
        self.0.retain(|l| l.fade.target > 0.0 || !l.fade.settled());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(l: &mut Layers<&str>, frames: usize) { for _ in 0..frames { l.step(1.0 / 120.0); } }
    fn seen(l: &Layers<&str>) -> f32 { l.iter().map(|l| l.fade.x).sum() }

    #[test]
    fn old_text_goes_out_while_the_new_one_comes_in() {
        let mut l = Layers::default();
        l.fresh("a");
        run(&mut l, 60);
        assert!(l.settled());
        l.fresh("b");
        for _ in 0..30 {
            run(&mut l, 1);
            let less = l.iter().map(|l| l.fade.x).fold(1.0, f32::min);
            assert!(seen(&l) > 0.6 && seen(&l) < 1.02, "never empty: {}", seen(&l));
            assert!(l.iter().len() == 1 || less < 0.35, "never two that can be read: {less}");
        }
        assert_eq!(l.iter().map(|l| l.what).collect::<Vec<_>>(), ["b"], "the old one is gone");
        assert!(l.settled());
    }

    #[test]
    fn a_third_text_in_the_middle_starts_from_what_shows() {
        let mut l = Layers::default();
        l.fresh("a");
        run(&mut l, 60);
        l.fresh("b");
        run(&mut l, 5);
        let before: Vec<f32> = l.iter().map(|l| l.fade.x).collect();
        assert!(before.iter().all(|x| *x > 0.1 && *x < 0.9), "{before:?}");
        l.fresh("c");
        assert_eq!(l.iter().map(|l| l.fade.x).collect::<Vec<_>>(), [before[0], before[1], 0.0]);
        run(&mut l, 40);
        assert_eq!((l.top().copied(), l.iter().len()), (Some("c"), 1));
        for t in ["d", "e", "f", "g", "h"] { l.fresh(t); }
        assert_eq!(l.iter().len(), MOST);
    }
}
