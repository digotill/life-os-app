//! All of a picture of the pet in one scene, and a picture as a PNG for the page. No window code here.

use super::body::{Coat, HEAD, build, rgb, view};
use super::draw::{Scene, v};
use super::life::{Act, Life};
use super::props::{Prop, letter};
use super::draw::Canvas;
use std::io::Write;

/// What of its canvas is seen, in units: from the left, from the top, how wide and how high.
pub const SEEN: (f32, f32, f32, f32) = (10.0, 4.0, 116.0, 116.0);

/// All of a picture: its shapes, and the hearts, stars and Zs around it.
pub fn scene(l: &Life, coat: &Coat) -> Scene {
    let mut s = build(&l.pose, coat, l.seen(), l.toy.as_ref());
    if l.act == Act::Pull { l.rope.parts(&mut s.parts); }
    match &l.prop {
        Prop::None => {}
        Prop::Sun(sun) => sun.parts(l.rope.end, &mut s.parts),
        Prop::Letter => hold(&mut s),
    }
    if l.act == Act::Post && l.prop == Prop::None { hold(&mut s); }
    l.timer.parts(&mut s.parts);
    let head = s.frames[1];
    let top = if l.act == Act::Dizzy { head.at + v(0.0, 15.0, 0.0) } else { head.at + head.u * (17.0 * HEAD) };
    s.marks = l.marks(view(l.seen()), (top.x, top.y), if coat.id == "coal" { v(0.97, 0.74, 0.28) } else { rgb(0xF27A8E) });
    s
}

/// The letter in its mouth.
fn hold(s: &mut Scene) { let h = s.frames[1]; letter(h.out(v(13.5, 0.0, -8.0) * HEAD), h.l.y.clamp(-0.4, 0.4) * h.l.x.signum(), &mut s.parts); }

/// How this one looks now: it sits and looks at him. `side` pixels wide: blue, green, red, solid, not multiplied.
pub fn still(coat: &Coat, side: usize) -> Vec<u8> {
    let mut l = Life::new();
    l.kind = coat.kind;
    l.play(Act::Sit);
    for _ in 0..90 { l.step(1.0 / 60.0); }
    let mut c = Canvas::new();
    let scale = side as f32 / SEEN.2;
    c.draw(&scene(&l, coat), scale, coat, &l.pose, l.look);
    cut(&c, side, scale)
}
/// What the page sees of a canvas.
pub fn cut(c: &Canvas, side: usize, scale: f32) -> Vec<u8> {
    let (x0, y0) = ((SEEN.0 * scale) as usize, (SEEN.1 * scale) as usize);
    let mut out = vec![0u8; side * side * 4];
    for y in 0..side.min(c.h.saturating_sub(y0)) { let n = side.min(c.w - x0) * 4; out[y * side * 4..][..n].copy_from_slice(&c.px[((y + y0) * c.w + x0) * 4..][..n]); }
    for p in out.as_chunks_mut::<4>().0 { let a = p[3] as u32; for c in &mut p[..3] { *c = (*c as u32 * 255).checked_div(a).unwrap_or(0).min(255) as u8; } }
    out
}

/// The rows and columns where two pictures are not the same: from the left, from the top, how wide, how high.
fn changed(a: &[u8], b: &[u8], w: usize) -> (usize, usize, usize, usize) {
    let (mut x0, mut x1, mut y0, mut y1) = (w, 0, usize::MAX, 0);
    for (y, (a, b)) in a.chunks_exact(w * 4).zip(b.chunks_exact(w * 4)).enumerate() {
        let (a, b) = (a.as_chunks::<4>().0, b.as_chunks::<4>().0);
        if let Some(l) = (0..w).find(|x| a[*x] != b[*x]) { let r = (0..w).rfind(|x| a[*x] != b[*x]).unwrap_or(l); (x0, x1, y0, y1) = (x0.min(l), x1.max(r + 1), y0.min(y), y + 1); }
    }
    if x1 == 0 { (0, 0, 1, 1) } else { (x0, y0, x1 - x0, y1 - y0) }
}

/// A PNG without any library, moving when there is more than one picture: the bytes are packed by the one that the backups use.
pub fn png(all: &[&[u8]], w: usize, h: usize, rate: u16) -> Vec<u8> {
    let packed = |px: &[u8], (x, y, wide, high): (usize, usize, usize, usize)| {
        let mut rows = Vec::with_capacity((wide * 4 + 1) * high);
        for line in px.chunks_exact(w * 4).skip(y).take(high) { rows.push(0); for p in line[x * 4..][..wide * 4].as_chunks::<4>().0 { rows.extend([p[2], p[1], p[0], p[3]]); } }
        let mut z = flate2::write::ZlibEncoder::new(vec![], flate2::Compression::fast());
        let _ = z.write_all(&rows);
        z.finish().unwrap_or_default()
    };
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut chunk = |name: &[u8; 4], data: &[&[u8]]| {
        let mut crc = flate2::Crc::new();
        out.extend((data.iter().map(|d| d.len()).sum::<usize>() as u32).to_be_bytes());
        crc.update(name); out.extend(name);
        for d in data { crc.update(d); out.extend(*d); }
        out.extend(crc.sum().to_be_bytes());
    };
    let n = |x: usize| (x as u32).to_be_bytes();
    chunk(b"IHDR", &[&n(w), &n(h), &[8, 6, 0, 0, 0]]);
    if all.len() > 1 { chunk(b"acTL", &[&n(all.len()), &n(0)]); }
    let mut count = 0;
    for (i, px) in all.iter().enumerate() {
        let at = if i == 0 { (0, 0, w, h) } else { changed(all[i - 1], px, w) };
        if all.len() > 1 { chunk(b"fcTL", &[&n(count), &n(at.2), &n(at.3), &n(at.0), &n(at.1), &1u16.to_be_bytes(), &rate.to_be_bytes(), &[0, 0]]); count += 1; }
        if i == 0 { chunk(b"IDAT", &[&packed(px, at)]); } else { chunk(b"fdAT", &[&n(count), &packed(px, at)]); count += 1; }
    }
    chunk(b"IEND", &[]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_changed_is_packed_again() {
        let (a, mut b) = (vec![0u8; 8 * 6 * 4], vec![0u8; 8 * 6 * 4]);
        assert_eq!(changed(&a, &b, 8), (0, 0, 1, 1));
        b[(2 * 8 + 3) * 4] = 9; b[(4 * 8 + 5) * 4 + 1] = 9;
        assert_eq!(changed(&a, &b, 8), (3, 2, 3, 3));
    }
}
