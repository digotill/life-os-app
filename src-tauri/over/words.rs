//! What Life OS and its small helper say to each other: numbers in a piece of memory that both see. The pictures of the cat lie behind them.
//! Both programs take in this very file. Another shape of it needs another `AGE`: then an old helper finds nothing, ends, and Settings asks again.

use std::sync::atomic::{AtomicI32, AtomicU32, Ordering::{Acquire, Relaxed, Release}};

const AGE: u32 = 1;
/// The names of the memory and of the bell, for the Life OS with this process number.
pub fn names(pid: u32) -> [String; 2] { ["", ".bell"].map(|s| format!("Local\\LifeOSDesktop.Over.{AGE}.{pid}{s}")) }
/// The window of the helper that shows the cat. By it Life OS knows that the helper runs.
pub const CAT: &str = "LifeOSDesktop.OverCat";

/// The numbers have this room at the start. After them two pictures of the cat, each at most this big, so one can be made while the other shows.
pub const HEAD: usize = 4096;
pub const PICTURE: usize = 1024 * 1024 * 4;
pub const ALL: usize = HEAD + 2 * PICTURE;

/// A few numbers that belong together. One side writes, the other never sees half of a change.
#[repr(C)]
pub struct Told<const N: usize> { turn: AtomicU32, n: [AtomicI32; N] }
impl<const N: usize> Told<N> {
    pub fn say(&self, n: [i32; N]) {
        let turn = self.turn.load(Relaxed);
        self.turn.store(turn.wrapping_add(1), Relaxed);
        std::sync::atomic::fence(Release);
        for (to, n) in self.n.iter().zip(n) { to.store(n, Relaxed); }
        self.turn.store(turn.wrapping_add(2), Release);
    }
    /// What was said, when it is another thing than at `heard`. A turn that is not even is being written: it is read at the next ring of the bell.
    pub fn hear(&self, heard: &mut u32) -> Option<[i32; N]> {
        for _ in 0..100 {
            let turn = self.turn.load(Acquire);
            if turn == *heard { return None; }
            let n = std::array::from_fn(|i| self.n[i].load(Relaxed));
            std::sync::atomic::fence(Acquire);
            if turn.is_multiple_of(2) && self.turn.load(Relaxed) == turn { *heard = turn; return Some(n); }
            std::hint::spin_loop();
        }
        None
    }
}

#[repr(C)]
pub struct Words {
    /// The window of the helper, once it is ready. Windows leaves its pill out of screen copies. And it can show the pill at all.
    pub ready: Told<3>,
    /// Shows or not, its place and size in pixels, and which of the two pictures.
    pub cat: Told<6>,
    /// Shows or not, its place and size, the handle of what Life OS draws on, and which one this is, counted up.
    pub pill: Told<7>,
    /// Where the pill takes clicks: half its width and height around the middle. And what the window is cut to: a box, and how round. All 0: nowhere.
    pub click: Told<7>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_thing_is_heard_once_and_never_by_halves() {
        let t: &'static Told<2> = Box::leak(Box::new(Told { turn: AtomicU32::new(0), n: [const { AtomicI32::new(0) }; 2] }));
        let mut heard = 0;
        assert_eq!(t.hear(&mut heard), None);
        t.say([4, 5]);
        assert_eq!((t.hear(&mut heard), t.hear(&mut heard)), (Some([4, 5]), None));
        let writes = std::thread::spawn(move || for i in 0..200_000 { t.say([i, -i]) });
        while !writes.is_finished() { if let Some([a, b]) = t.hear(&mut heard) { assert_eq!(a, -b); } }
        writes.join().unwrap();
        assert!(size_of::<Words>() <= HEAD);
    }
}
