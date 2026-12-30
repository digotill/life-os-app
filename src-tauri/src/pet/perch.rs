//! What the pill tells the cats: where it stands, what it shows, how loud he talks and where the volume goes. The thread of the pill writes a few
//! numbers and goes on, it never waits for a cat. Both threads live in the same process.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Shows { #[default] Nothing, Talks, Waits, Done, Volume, Light, Note, Other }
const ALL: [Shows; 8] = [Shows::Nothing, Shows::Talks, Shows::Waits, Shows::Done, Shows::Volume, Shows::Light, Shows::Note, Shows::Other];

/// The pill in pixels of the screen: its middle, its upper and lower edge, and half its width.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Pill { pub shows: Shows, pub voice: f32, pub mid: i32, pub top: i32, pub bottom: i32, pub half: i32 }
/// The last step of the volume, or of the brightness. `steps` is another number after each.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Volume { pub percent: u8, pub up: bool, pub muted: bool, pub steps: u32 }

static PLACE: AtomicU64 = AtomicU64::new(0);
static SAYS: AtomicU32 = AtomicU32::new(0);
/// Percent, muted, up, and how many steps there were.
static LEVEL: AtomicU32 = AtomicU32::new(0);
static LIGHT: AtomicU32 = AtomicU32::new(0);
/// The running focus session: when it began and when it ends, in milliseconds since 1970. 0: none runs.
static FOCUS: (AtomicU64, AtomicU64) = (AtomicU64::new(0), AtomicU64::new(0));

/// The pill stands there and shows this. With each of its pictures.
pub fn stands(p: Pill) {
    let n = |x: i32| x as i16 as u16 as u64;
    PLACE.store(n(p.mid) | n(p.top) << 16 | n(p.bottom) << 32 | n(p.half) << 48, Relaxed);
    let new = p.shows as u32 | ((p.voice.clamp(0.0, 1.0) * 255.0) as u32) << 8;
    if SAYS.swap(new, Relaxed) & 0xff != new & 0xff { super::window::nudge(); }
}
pub fn gone() { if SAYS.swap(0, Relaxed) != 0 { super::window::nudge(); } }

/// He changed the volume. At its top and at its bottom it goes on the same way.
pub fn level(percent: u8, muted: bool) {
    LEVEL.store(step(LEVEL.load(Relaxed), percent, muted), Relaxed); // only the thread of the pill writes
    super::window::nudge();
}
/// The same for the brightness.
pub fn light(percent: u8) {
    LIGHT.store(step(LIGHT.load(Relaxed), percent, false), Relaxed);
    super::window::nudge();
}
/// The note that a focus session will say at its end is planned for then, or it was taken back.
pub fn focus(end: Option<u64>, now: u64) {
    let end = end.unwrap_or(0);
    if FOCUS.1.load(Relaxed) == end { return; }
    if end > 0 { FOCUS.0.store(now, Relaxed); }
    FOCUS.1.store(end, Relaxed);
    super::window::nudge();
}
/// How much of the focus session is left, 1 to 0.
pub fn focus_left(now: u64) -> Option<f32> { left(FOCUS.0.load(Relaxed), FOCUS.1.load(Relaxed), now) }
pub fn focus_end() -> u64 { FOCUS.1.load(Relaxed) }
fn left(from: u64, end: u64, now: u64) -> Option<f32> { (end > now).then(|| ((end - now) as f32 / end.saturating_sub(from).max(1) as f32).min(1.0)) }
fn step(old: u32, percent: u8, muted: bool) -> u32 {
    let last = old & 0xff;
    let up = percent as u32 > last || percent as u32 == last && percent >= 50;
    percent as u32 | (muted as u32) << 8 | (up as u32) << 9 | (old >> 16).wrapping_add(1) << 16
}

pub fn pill() -> Pill {
    let (at, says) = (PLACE.load(Relaxed), SAYS.load(Relaxed));
    let n = |from: u32| (at >> from) as u16 as i16 as i32;
    Pill { shows: ALL.get((says & 0xff) as usize).copied().unwrap_or_default(), voice: (says >> 8 & 0xff) as f32 / 255.0, mid: n(0), top: n(16), bottom: n(32), half: n(48) }
}
pub fn volume() -> Volume { read(LEVEL.load(Relaxed)) }
pub fn brightness() -> Volume { read(LIGHT.load(Relaxed)) }
fn read(n: u32) -> Volume { Volume { percent: n as u8, up: n >> 9 & 1 == 1, muted: n >> 8 & 1 == 1, steps: n >> 16 } }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cats_hear_what_the_pill_says() {
        let p = Pill { shows: Shows::Talks, voice: 1.0, mid: -1200, top: 900, bottom: 972, half: 150 }; // a screen to the left
        stands(p);
        assert_eq!(pill(), p);
        gone();
        assert_eq!(pill().shows, Shows::Nothing);
    }

    #[test]
    fn a_focus_session_runs_down() {
        assert_eq!((left(1000, 5000, 1000), left(1000, 5000, 4000), left(1000, 5000, 5000), left(0, 0, 9)), (Some(1.0), Some(0.25), None, None));
    }

    #[test]
    fn a_step_of_the_volume_has_a_way() {
        let a = step(step(0, 40, false), 42, false);
        assert_eq!(read(a), Volume { percent: 42, up: true, muted: false, steps: 2 });
        assert!(!read(step(a, 38, false)).up && read(step(step(a, 100, false), 100, false)).up && !read(step(step(a, 0, false), 0, false)).up && read(step(a, 42, true)).muted);
    }
}
