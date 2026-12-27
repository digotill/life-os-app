//! One soft sound: two wooden notes, made here, so there is no sound file to ship. It plays on the current output at
//! the current volume; nothing of either is changed.

use std::sync::LazyLock;
use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};
use windows::core::PCWSTR;

const RATE: u32 = 24_000;

/// A mono 16 bit WAV file in memory: 660 Hz, then 880 Hz, each fading out.
static WAV: LazyLock<Vec<u8>> = LazyLock::new(|| {
    let note = |t: f32, from: f32, hz: f32| {
        let t = t - from;
        if t < 0.0 { return 0.0; }
        let ring = (t * hz * std::f32::consts::TAU).sin() + 0.25 * (t * hz * 3.0 * std::f32::consts::TAU).sin() * (-t * 40.0).exp();
        ring * (t / 0.004).min(1.0) * (-t * 11.0).exp()
    };
    let samples = (0..RATE * 6 / 10).map(|i| i as f32 / RATE as f32).map(|t| ((note(t, 0.0, 660.0) + note(t, 0.14, 880.0)) * 0.16 * (1.0 - t / 0.6) * 32767.0) as i16);
    let data: Vec<u8> = samples.flat_map(i16::to_le_bytes).collect();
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
});

pub fn play() {
    let _ = unsafe { PlaySoundW(PCWSTR(WAV.as_ptr().cast()), None, SND_MEMORY | SND_ASYNC | SND_NODEFAULT) };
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
}
