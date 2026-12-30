//! The pointer as a toy: a small dark ball with a light line. Over text it becomes an I with round ends, at the edge of a window a double
//! arrow, over a link a paw. Windows itself shows them, so they are there even when nothing of Life OS answers. Only their pictures are made here.

use super::draw::segment;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shape { Ball, Text, Paw, Wide, Tall, Down, Up, Move, No, Cross, Busy, Ahead }
/// Each shape with the number that Windows has for it.
pub const ALL: [(u32, Shape); 14] = [(32512, Shape::Ball), (32513, Shape::Text), (32514, Shape::Busy), (32515, Shape::Cross), (32516, Shape::Ahead), (32642, Shape::Down), (32643, Shape::Up), (32644, Shape::Wide), (32645, Shape::Tall), (32646, Shape::Move), (32648, Shape::No), (32649, Shape::Paw), (32650, Shape::Busy), (32651, Shape::Ball)];

const THICK: f32 = 1.55;
/// How far a place is from the shape, in units: 32 of them are the whole picture, and the middle is where it points.
fn far(shape: Shape, x: f32, y: f32) -> f32 {
    let arrow = |x: f32, y: f32, long: f32| {
        // Along x, a head at each end.
        let x = x.abs();
        segment(x, y, 0.0, 0.0, long, 0.0).min(segment(x, y.abs(), long, 0.0, long - 3.4, 3.4)) - THICK
    };
    let slant = std::f32::consts::FRAC_1_SQRT_2;
    match shape {
        Shape::Ball => x.hypot(y) - 4.6,
        Shape::Text => { let (x, y) = (x.abs(), y.abs()); segment(x, y, 0.0, 0.0, 0.0, 6.0).min(segment(x, y, 0.0, 6.0, 2.4, 7.4)) - THICK * 0.86 }
        Shape::Wide => arrow(x, y, 8.4),
        Shape::Tall => arrow(y, x, 8.4),
        Shape::Down => arrow((x + y) * slant, (y - x) * slant, 8.4),
        Shape::Up => arrow((x - y) * slant, (x + y) * slant, 8.4),
        Shape::Move => arrow(x, y, 8.8).min(arrow(y, x, 8.8)),
        Shape::Cross => segment(x.abs(), y.abs(), 3.4, 0.0, 8.0, 0.0).min(segment(x.abs(), y.abs(), 0.0, 3.4, 0.0, 8.0)).min(x.hypot(y)) - THICK * 0.8,
        Shape::Ahead => segment(x, y, 0.0, -7.0, 0.0, 6.0).min(segment(x.abs(), y, 0.0, -7.0, 4.0, -3.0)) - THICK,
        Shape::No => ((x.hypot(y) - 6.4).abs()).min(segment(x, y, -4.4, -4.4, 4.4, 4.4)) - THICK,
        // Four toes over a soft pad. The middle toes are where it points.
        Shape::Paw => {
            let toe = |cx: f32, cy: f32, r: f32| (x.abs() - cx).hypot(y - cy) - r;
            let pad = segment(x.abs(), y, 0.0, 6.4, 2.1, 8.4) - 2.9;
            toe(2.3, 0.6, 1.95).min(toe(5.7, 4.0, 1.75)).min(pad)
        }
        // Three small balls beside it.
        Shape::Busy => (x.hypot(y) - 4.6).min([-4.2f32, 0.0, 4.2].iter().map(|cx| (x - 1.0 - cx).hypot(y - 9.6) - 1.45).fold(99.0, f32::min)),
    }
}

/// Its picture, `n` pixels wide and high: blue, green, red, solid, top row first.
pub fn picture(shape: Shape, n: usize) -> Vec<u8> {
    let k = 32.0 / n as f32;
    let mut out = vec![0u8; n * n * 4];
    for (i, px) in out.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let d = far(shape, ((i % n) as f32 + 0.5) * k - 16.0, ((i / n) as f32 + 0.5) * k - 16.0);
        let on = |edge: f32| (0.5 - (d - edge) / k).clamp(0.0, 1.0);
        let (line, dark) = (on(1.35), on(0.0));
        // Not multiplied: Windows does that for a pointer.
        let c = (252.0 + (52.0 - 252.0) * dark) as u8;
        px.copy_from_slice(&[c, c, c, (line * 255.0 + 0.5) as u8]);
    }
    out
}
