//! Small films of the pet for its page: each move and each toy, drawn by the code that draws it on the screen. The app only shows them: they are
//! made ahead by `scripts/cat` and lie in static/cat, so the page never waits. A test says when they are older than the drawing.

use super::body::Coat;
use super::draw::{Canvas, Is, Part, mix, mix3, smooth, v};
use super::life::{Act, Life, MOVES};
use super::picture::{SEEN, cut, png, scene};
use super::props::{self, Prop, Timer, print};
use super::rope::PULLS;
use super::toys::{Kind, LEVEL, NAMES, PILL, Toy};

/// Pictures in a second.
const RATE: u32 = 30;
/// In its last pictures it glides into how it stood before the first, so it goes round without a cut.
const MELT: usize = 12;
/// The pill in a film: under its feet, or where the string is tied.
fn pill(of: &str, l: &Life, parts: &mut Vec<Part>) {
    let mut bar = |from: f32, to: f32, y: f32, r: f32, z: f32, is: u8| parts.push(Part { a: v(from, y, z), b: v(to, y, z), ra: r, rb: r, is: Is::Toy(is), run: 130 + is, melt: 0.0, own: 0.0, ta: 0.0, tb: 0.0 });
    match of {
        "talk" => {
            bar(-40.0, 40.0, -12.5, 9.0, -30.0, PILL);
            // The voice, as on the real one.
            for i in 0..9 { let x = (i as f32 - 4.0) * 7.0; let h = 0.6 + 3.8 * l.voice * (l.clock * 9.0 + i as f32 * 1.7).sin().abs(); parts.push(Part { a: v(x, -12.5 - h, 0.0), b: v(x, -12.5 + h, 0.0), ra: 1.1, rb: 1.1, is: Is::Toy(LEVEL), run: 150 + i, melt: 0.0, own: 0.0, ta: 0.0, tb: 0.0 }); }
        }
        "sun" | "letter" => bar(-90.0, l.rope.end.0 - 13.0, l.rope.end.1, 13.0, -20.0, PILL),
        "volume" => bar(-90.0, l.rope.end.0 - 13.0, l.rope.end.1, 13.0, -30.0, PILL),
        _ => {}
    }
}
/// What the films of the pill hear at this moment: his voice, or the volume.
fn hear(of: &str, l: &mut Life, t: f32) {
    match of {
        "talk" => l.voice = 0.55 + 0.45 * (t * 3.0).sin() * (t * 7.3).sin(),
        // Up, up, and a little down again.
        "sun" => if let Prop::Sun(s) = &mut l.prop { if (0.3..2.0).contains(&t) { s.goes(0.10 + (t - 0.3) * 0.5, true); } else if (2.6..3.9).contains(&t) { s.goes(0.95 - (t - 2.6) * 0.72, false); } },
        // Words, a thought, and words again.
        "knead" => if (t % 2.6) < 1.9 && ((t * 30.0) as u32).is_multiple_of(5) { l.key(); },
        "dance" => l.beat.step(1.0 / RATE as f32, 0.0),
        "timer" => l.timer = Timer { show: 1.0, left: if t < 3.5 { 1.0 - t / 3.5 } else { (t - 3.5) * 2.0 } },
        "study" => l.gait = 1.5,
        "volume" => if (0.2..1.9).contains(&t) { l.rope.tug(true); } else if (2.5..3.0).contains(&t) { l.rope.tug(false); },
        _ => {}
    }
}

/// What it does at each moment of a film: from this second on, this move. And how long the film is.
type Story = (Vec<(f32, Act)>, Option<Kind>, f32);
fn story(of: &str) -> Option<Story> {
    use Act::*;
    if let Some(n) = NAMES.iter().position(|t| t.0 == of) { return Some((vec![(0.0, Play)], Some(Kind::ALL[n]), if of == "fish" { 8.0 } else { 5.0 })); }
    let (acts, long) = match of {
        "hello" => (vec![(0.0, Idle), (0.6, TapRight), (1.2, Idle), (1.7, Purr), (4.3, Sit)], 7.4),
        "tap" => (vec![(0.0, TapLeft), (0.47, Idle), (1.0, TapRight), (1.47, Idle)], 2.0),
        "clap" => (vec![(0.0, TapBoth), (0.57, Idle)], 1.4),
        "sun" => (vec![(0.0, Sun)], 5.4),
        "letter" => (vec![(0.0, Sit)], 4.0),
        "timer" => (vec![(0.0, Sleep)], 4.0),
        "study" => (vec![(0.0, Walk)], 4.0),
        "knead" => (vec![(0.0, Knead)], 5.2),
        "dance" => (vec![(0.0, Dance)], 4.16),
        "tired" => (vec![(0.0, Idle), (2.4, Sit)], 5.0),
        "joy" => (vec![(0.0, Joy), (1.7, Idle)], 2.6),
        "hour" => (vec![(0.0, Yawn), (3.4, Idle)], 4.2),
        "print" => (vec![(0.0, Idle), (0.3, TapLeft), (0.8, Idle)], 2.2),
        "stretch" => (vec![(0.0, Stretch), (1.7, Idle)], 2.6),
        "purr" => (vec![(0.0, Purr), (2.6, Idle)], 3.0),
        "dizzy" => (vec![(0.0, Dizzy), (3.0, Idle)], 3.8),
        "sleep" => (vec![(0.0, Sleep)], 4.0),
        "play" => return Some((vec![(0.0, Play)], Some(Kind::Mouse), 5.0)),
        "roll" => (vec![(0.0, Roll), (1.6, Idle)], 2.4),
        "hang" => (vec![(0.0, Drag)], 2.0),
        "think" => (vec![(0.0, Think)], 2.7),
        "sit" => (vec![(0.0, Sit)], 4.0),
        "talk" => (vec![(0.0, TapLeft), (0.47, TapRight), (0.94, TapLeft), (1.41, TapRight), (1.88, TapLeft), (2.35, Idle), (2.7, Purr)], 5.8),
        "volume" => (vec![(0.0, Pull)], 3.8),
        _ => return None,
    };
    debug_assert!(of == "hello" || MOVES.iter().any(|m| m.0 == of));
    Some((acts, None, long))
}

/// Its pictures: blue, green, red, solid, not multiplied, each `side` wide.
pub fn pictures(of: &str, coat: &Coat, side: usize) -> Option<(Vec<Vec<u8>>, usize, usize)> {
    let (acts, toy, long) = story(of)?;
    let mut l = Life::new();
    let act = |l: &mut Life, a: Act| {
        l.play(a);
        if let Some(k) = toy && l.toy.is_none_or(|t| t.kind != k) { l.toy = Some(Toy::new(k)); }
        match of {
            "sun" => { (l.heading, l.rope.end.0) = (PULLS, -34.0); if l.prop == Prop::None { l.prop = Prop::Sun(props::Sun::new(0.1)); } }
            "letter" => { l.prop = Prop::Letter; l.rope.end.0 = -36.0; }
            "timer" => l.timer = Timer { show: 1.0, left: 1.0 },
            "study" => l.heading = -2.7,
            "tired" => l.tired = true,
            _ => {}
        }
        l.kind = coat.kind;
        if a == Act::Pull { (l.heading, l.rope.end.0) = (PULLS, -36.0); }
        l.gait = 2.0;
        if a == Act::Roll { l.spin = 9.0; }
    };
    // What lasts begins in its middle, the others from standing.
    let lasts = acts.len() == 1;
    act(&mut l, if lasts { acts[0].1 } else { Act::Idle });
    let scale = side as f32 / SEEN.2;
    let (w, h) = (side, (SEEN.3 * scale) as usize);
    let mut c = Canvas::new();
    let mut take = |l: &Life| {
        let mut s = scene(l, coat);
        pill(of, l, &mut s.parts);
        if of == "print" && l.act != Act::TapLeft { let age = (l.clock - 1.35) / 0.9; if (0.0..1.0).contains(&age) { print(age, (-24.0, -4.0), 9.0, &mut s.marks); } }
        c.draw(&s, scale, coat, &l.pose, l.look);
        cut(&c, side, scale)
    };
    let step = |l: &mut Life| for _ in 0..60 / RATE { l.step(1.0 / 60.0) };
    let before = if lasts { 3 * RATE as usize } else { RATE as usize };
    let mut first = vec![];
    for i in 0..before { if i + MELT >= before { first.push((l.pose, l.toy)); } step(&mut l); }
    let n = (long * RATE as f32) as usize;
    let (mut all, mut next) = (Vec::with_capacity(n), 0);
    for i in 0..n {
        while !lasts && acts.get(next).is_some_and(|a| i as f32 / RATE as f32 >= a.0) { act(&mut l, acts[next].1); next += 1; }
        if l.act == Act::Roll { l.spin = 9.0 * (1.0 - i as f32 / RATE as f32 / 1.6).max(0.0).sqrt() + 0.6; }
        hear(of, &mut l, i as f32 / RATE as f32);
        let own = (l.pose, l.toy);
        if let Some(k) = (i + MELT).checked_sub(n) {
            let part = smooth(0.0, 1.0, (k + 1) as f32 / (MELT + 1) as f32);
            l.pose = l.pose.between(&first[k].0, part);
            if let (Some(a), Some(b)) = (&mut l.toy, &first[k].1) { (a.at, a.way) = (mix3(a.at, b.at, part), mix(a.way, b.way, part)); }
        }
        all.push(take(&l));
        (l.pose, l.toy) = own;
        step(&mut l);
    }
    Some((all, w, h))
}

pub fn film(of: &str, coat: &Coat, side: usize) -> Option<Vec<u8>> { let (all, w, h) = pictures(of, coat, side)?; Some(png(&all.iter().map(Vec::as_slice).collect::<Vec<_>>(), w, h, RATE as u16)) }

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::body::COATS;

    #[test]
    fn each_move_and_each_toy_has_a_film_that_moves_and_goes_round() {
        for of in MOVES.iter().map(|m| m.0).chain(NAMES.iter().map(|n| n.0)).chain(["hello"]) {
            let (all, w, h) = pictures(of, &COATS[1], 56).unwrap_or_else(|| panic!("no film of {of}"));
            assert!(all.len() >= 40 && all.iter().all(|p| p.len() == w * h * 4), "{of}");
            let off = |a: &[u8], b: &[u8]| a.iter().zip(b).map(|(a, b)| a.abs_diff(*b) as u32).sum::<u32>() / (w * h) as u32;
            assert!(all.iter().any(|p| off(p, &all[0]) > 0), "{of} stands still");
            // From the last to the first is no bigger step than any other.
            let most = all.windows(2).map(|p| off(&p[0], &p[1])).max().unwrap();
            assert!(off(&all[all.len() - 1], &all[0]) <= most + 2, "{of} jumps: {} after {most}", off(&all[all.len() - 1], &all[0]));
        }
        assert!(pictures("nothing", &COATS[0], 56).is_none());
        let f = film("clap", &COATS[0], 56).unwrap();
        assert!(f.starts_with(b"\x89PNG") && f.windows(4).any(|w| w == b"acTL"));
    }
}
