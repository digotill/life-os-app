//! The colours of the pill: dark glass with light words, in the light and the dark look. `the design notes` draws the
//! same numbers.

use super::window::Colors;

/// The colour over what is behind, the words, and the ring that grows with the voice. `water` is what the glass turns to
/// when the pill closes to a drop: between tint and words, so it shows on white and on black.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Look { pub tint: u32, pub ink: u32, pub halo: u32, pub water: u32 }

/// The level of the brightness: a warm light.
pub const WARM: u32 = 0xffd08a;
/// How solid the liquid of a level is at the start of its bar. It is whole at its front.
pub const DEEP: f32 = 0.72;

/// Words need this contrast, bars and icons less.
const WORDS: f32 = 4.5;
const BARS: f32 = 3.0;

fn parts(c: u32) -> [f32; 3] { [16, 8, 0].map(|s| ((c >> s) & 255) as f32) }
fn whole(c: [f32; 3]) -> u32 { c.iter().fold(0, |n, v| n << 8 | v.round().clamp(0.0, 255.0) as u32) }
fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] { std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t) }

/// How light a colour is to the eye, 0 to 1, as the web's contrast rule counts it.
pub fn light([r, g, b]: [f32; 3]) -> f32 {
    let line = |v: f32| { let v = v / 255.0; if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } };
    0.2126 * line(r) + 0.7152 * line(g) + 0.0722 * line(b)
}
/// The grey (0 to 255) that is just as light.
pub fn grey(light: f32) -> f32 { 255.0 * if light <= 0.003_130_8 { 12.92 * light } else { 1.055 * light.powf(1.0 / 2.4) - 0.055 } }
fn contrast(a: [f32; 3], b: [f32; 3]) -> f32 {
    let (x, y) = (light(a), light(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// The palette's colour with a third of its strength taken out.
fn calm(c: [f32; 3]) -> [f32; 3] { mix(c, [0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2]; 3], 0.35) }

/// The dark look saves a light pill with dark words. Its dark colour becomes the glass, so the pill is dark there too.
pub fn look(c: Colors) -> Look {
    let light_words = light(parts(c.ink)) > 0.5;
    let tint = if light_words { mix(parts(c.top), parts(c.bottom), 0.5) } else { parts(c.ink) };
    let (tint, ink) = (calm(tint), if light_words { c.ink } else { 0xffffff });
    Look { tint: whole(tint), ink, halo: c.halo, water: whole(mix(tint, parts(ink), 0.38)) }
}

/// How strong the colour has to be for the content to read over `lightest`, the lightest part behind (0 to 255). `words` is
/// how solid the softest words are, None for bars alone. On a dark background it stays thin, so the glass shows.
pub fn firm(l: Look, lightest: f32, words: Option<f32>) -> f32 {
    let (least, need, solid) = words.map_or((0.30, BARS, 1.0), |a| (0.45, WORDS, a));
    (0..).map(|i| least + 0.02 * i as f32).take_while(|a| *a < 0.92).find(|a| reads(l, lightest, *a, solid) >= need).unwrap_or(0.92)
}

/// The contrast of words that are `solid` (0 to 1), over a glass of this strength.
fn reads(l: Look, lightest: f32, strength: f32, solid: f32) -> f32 {
    let glass = mix([lightest; 3], parts(l.tint), strength);
    contrast(mix(glass, parts(l.ink), solid), glass)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the window saves for each palette (+layout.svelte), in the light and in the dark look: top, bottom, words.
    const SAVED: [[u32; 3]; 22] = [
        [0x41131e, 0x2b0d14, 0xffffff], [0xf3a5b1, 0xc78791, 0x2d0f15], [0x6d2916, 0x481b0f, 0xffffff], [0xfca48c, 0xce8773, 0x2e1109],
        [0x613f08, 0x412a05, 0xffffff], [0xe8b371, 0xbe925d, 0x291600], [0x22432a, 0x172d1c, 0xffffff], [0x9bcca4, 0x7fa786, 0x06210d],
        [0x103a42, 0x0b262c, 0xffffff], [0x90c9d5, 0x76a4af, 0x002028], [0x1a3a78, 0x112750, 0xffffff], [0x96beff, 0x7b9cd6, 0x0d1a32],
        [0x732946, 0x4c1b2f, 0xffffff], [0xf8a0bc, 0xcb839a, 0x2c0f1a], [0x36397f, 0x242654, 0xffffff], [0xacb7ff, 0x8d96d5, 0x151831],
        [0x772b20, 0x4f1c16, 0xffffff], [0xfca393, 0xcf8579, 0x2e100c], [0x421f3d, 0x2c1529, 0xffffff], [0xe1a8d8, 0xb98ab1, 0x281125],
        [0x434623, 0x2d2f17, 0xffffff], [0xbec38f, 0x9ba075, 0x1b1d00],
    ];

    #[test]
    fn the_words_read_in_every_palette_and_the_glass_stays_see_through() {
        for [top, bottom, ink] in SAVED {
            let l = look(Colors { top, bottom, ink, halo: 0 });
            assert!(light(parts(l.tint)) < 0.06 && light(parts(l.ink)) > 0.5, "dark glass, light words: {l:x?}");
            for behind in [0.0, 60.0, 128.0, 200.0, 255.0] {
                // Whole words, "Cleaning up" beside the bars, the softer second words of a note, and bars alone.
                for (words, need) in [(Some(1.0), WORDS), (Some(0.85), WORDS), (Some(0.8), WORDS), (None, BARS)] {
                    let a = firm(l, behind, words);
                    let got = reads(l, behind, a, words.unwrap_or(1.0));
                    assert!(got >= need && a <= 0.85, "{l:x?} over {behind}, {words:?}: strength {a}, contrast {got}");
                }
            }
            assert!(firm(l, 20.0, Some(1.0)) < firm(l, 255.0, Some(1.0)) && firm(l, 255.0, None) < firm(l, 255.0, Some(1.0)));
            assert_eq!(firm(l, 20.0, Some(1.0)), 0.45);
        }
    }

    #[test]
    fn the_levels_and_the_drop_show_on_white_and_on_black() {
        for [top, bottom, ink] in SAVED {
            let l = look(Colors { top, bottom, ink, halo: 0 });
            for behind in [0.0, 60.0, 128.0, 200.0, 255.0] {
                // The number beside it makes the glass firm enough for whole words.
                let glass = mix([behind; 3], parts(l.tint), firm(l, behind, Some(1.0)));
                let water = contrast(mix(glass, parts(l.ink), DEEP), glass);
                assert!(water >= BARS && contrast(parts(WARM), glass) >= BARS, "{l:x?} over {behind}: {water}");
            }
            for page in [[0.0; 3], [255.0; 3]] { assert!(contrast(parts(l.water), page) >= BARS, "{l:x?} on {page:?}"); }
        }
    }

    #[test]
    fn calm_keeps_the_colour_but_not_all_of_it() {
        let spread = |c: [f32; 3]| c.iter().fold(0f32, |m, v| m.max(*v)) - c.iter().fold(255f32, |m, v| m.min(*v));
        let c = parts(0x732946);
        assert!((spread(calm(c)) / spread(c) - 0.65).abs() < 0.01);
        assert_eq!(whole(parts(0x123456)), 0x123456);
        for g in [0.0, 8.0, 90.0, 255.0] { assert!((grey(light([g; 3])) - g).abs() < 0.1); }
    }
}
