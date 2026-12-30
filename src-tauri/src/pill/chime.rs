//! One soft sound: two wooden notes, made here, so there is no sound file to ship. It plays on the current output at
//! the current volume; nothing of either is changed.

use std::sync::LazyLock;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_FLAGS, SND_LOOP, SND_MEMORY, SND_NODEFAULT};
use windows::core::PCWSTR;

const RATE: u32 = 24_000;

/// One wooden note that begins at `from` and fades out.
fn note(t: f32, from: f32, hz: f32) -> f32 {
    let t = t - from;
    if t < 0.0 { return 0.0; }
    let ring = (t * hz * std::f32::consts::TAU).sin() + 0.25 * (t * hz * 3.0 * std::f32::consts::TAU).sin() * (-t * 40.0).exp();
    ring * (t / 0.004).min(1.0) * (-t * 11.0).exp()
}

/// A mono 16 bit WAV file in memory.
fn wav(secs: f32, at: impl Fn(f32) -> f32) -> Vec<u8> {
    let data: Vec<u8> = (0..(RATE as f32 * secs) as u32).flat_map(|i| ((at(i as f32 / RATE as f32) * 32767.0) as i16).to_le_bytes()).collect();
    let mut w = Vec::with_capacity(44 + data.len());
    w.extend(b"RIFF");
    w.extend((36 + data.len() as u32).to_le_bytes());
    w.extend(b"WAVEfmt ");
    w.extend(16u32.to_le_bytes());
    w.extend([1u16, 1].iter().flat_map(|n| n.to_le_bytes()));
    w.extend([RATE, RATE * 2].iter().flat_map(|n| n.to_le_bytes()));
    w.extend([2u16, 16].iter().flat_map(|n| n.to_le_bytes()));
    w.extend(b"data");
    w.extend((data.len() as u32).to_le_bytes());
    w.extend(data);
    w
}

/// 660 Hz, then 880 Hz.
static WAV: LazyLock<Vec<u8>> = LazyLock::new(|| wav(0.6, |t| (note(t, 0.0, 660.0) + note(t, 0.14, 880.0)) * 0.16 * (1.0 - t / 0.6)));

/// One round of a ring: four notes up and a rest. It ends in silence, so it can go round.
const ROUND: f32 = 2.0;
fn round(t: f32) -> f32 {
    let t = t % ROUND;
    [660.0, 880.0, 990.0, 1320.0].iter().enumerate().map(|(i, hz)| note(t, i as f32 * 0.2, *hz)).sum::<f32>() * (1.0 - t / ROUND)
}
/// How long a ring takes to become loud, in seconds.
pub const RISE: f32 = 16.0;
static SOFT: LazyLock<Vec<u8>> = LazyLock::new(|| wav(RISE, |t| round(t) * (0.08 + 0.42 * t / RISE)));
static LOUD: LazyLock<Vec<u8>> = LazyLock::new(|| wav(ROUND, |t| round(t) * 0.5));

/// Something rings: the soft sound of a note would end that.
static RINGS: AtomicBool = AtomicBool::new(false);

fn start(w: &'static [u8], how: SND_FLAGS) { let _ = unsafe { PlaySoundW(PCWSTR(w.as_ptr().cast()), None, SND_MEMORY | SND_ASYNC | SND_NODEFAULT | how) }; }

pub fn play() { if !RINGS.load(Relaxed) { start(&WAV, SND_FLAGS(0)); } }

/// Rings, over any program and also in a full-screen game: soft at first, and with `loud` as loud as it gets, until `hush`.
pub fn ring(loud: bool) {
    RINGS.store(true, Relaxed);
    if loud { start(&LOUD, SND_LOOP) } else { start(&SOFT, SND_FLAGS(0)) }
}
pub fn hush() {
    if RINGS.swap(false, Relaxed) { let _ = unsafe { PlaySoundW(PCWSTR::null(), None, SND_FLAGS(0)) }; }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_sound_is_a_whole_wav_and_soft() {
        let w = &super::WAV;
        assert_eq!((&w[..4], &w[8..16], &w[36..40]), (&b"RIFF"[..], &b"WAVEfmt "[..], &b"data"[..]));
        assert_eq!(u32::from_le_bytes(w[4..8].try_into().unwrap()) as usize, w.len() - 8);
        assert_eq!(u32::from_le_bytes(w[40..44].try_into().unwrap()) as usize, w.len() - 44);
        let peak = w[44..].chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]]).unsigned_abs()).max().unwrap();
        assert!((3000..12_000).contains(&peak), "{peak}");
    }

    #[test]
    fn a_ring_begins_softly_never_cracks_and_goes_round_in_silence() {
        let peak = |w: &[u8]| w.chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]]).unsigned_abs()).max().unwrap();
        let (soft, loud) = (&super::SOFT[44..], &super::LOUD[44..]);
        let second = super::RATE as usize * 2;
        assert!(peak(&soft[..2 * second]) * 3 < peak(&soft[soft.len() - 2 * second..]));
        assert!((8000..30_000).contains(&peak(loud)), "{}", peak(loud));
        assert!(peak(&loud[loud.len() - 200..]) < 60 && peak(&loud[..8]) < 600);
    }
}
