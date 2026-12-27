//! Opens a photo for the face finder, upright and not larger than it needs, and cuts a small round picture out of it for the page.

use super::find::Pic;
use crate::library::{text, Clip};
use std::io::Read;
use std::path::Path;
use std::fs;

/// The longer side of what the finder gets. A face at the back of a group has some 40 pixels then.
const SIDE: u32 = 1600;
/// The side of a face on the page.
const CUT: usize = 256;

/// Windows reads it itself (WIC). The thread must have COM.
fn wic(p: &Path, side: u32) -> windows::core::Result<Pic> {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{E_FAIL, GENERIC_READ};
    use windows::Win32::Graphics::Imaging::*;
    use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
    let wide: Vec<u16> = text(p).replace('/', "\\").encode_utf16().chain([0]).collect();
    unsafe {
        let factory: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let frame = factory.CreateDecoderFromFilename(PCWSTR(wide.as_ptr()), None, GENERIC_READ, WICDecodeMetadataCacheOnDemand)?.GetFrame(0)?;
        let (mut w, mut h) = (0, 0);
        frame.GetSize(&mut w, &mut h)?;
        if w == 0 || h == 0 || u64::from(w) * u64::from(h) > 400_000_000 { return Err(E_FAIL.into()); }
        let fit = |x: u32| if w.max(h) <= side { x } else { (u64::from(x) * u64::from(side) / u64::from(w.max(h))).max(1) as u32 };
        let small = factory.CreateBitmapScaler()?;
        small.Initialize(&frame, fit(w), fit(h), WICBitmapInterpolationModeFant)?;
        let rgb = factory.CreateFormatConverter()?;
        rgb.Initialize(&small, &GUID_WICPixelFormat24bppRGB, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
        let mut b = vec![0u8; fit(w) as usize * fit(h) as usize * 3];
        rgb.CopyPixels(std::ptr::null(), fit(w) * 3, &mut b)?;
        Ok(Pic { b, w: fit(w) as usize, h: fit(h) as usize })
    }
}

/// As it was held: the number says how, as in every photo (cut.rs).
fn turn(p: Pic, n: u16) -> Pic {
    if n < 2 { return p; }
    let (w, h) = if n > 4 { (p.h, p.w) } else { (p.w, p.h) };
    let mut b = Vec::with_capacity(w * h * 3);
    for y in 0..h {
        for x in 0..w {
            let (i, j) = match n { 2 => (p.w - 1 - x, y), 3 => (p.w - 1 - x, p.h - 1 - y), 4 => (x, p.h - 1 - y), 5 => (y, x), 6 => (y, p.h - 1 - x), 7 => (p.w - 1 - y, p.h - 1 - x), _ => (p.w - 1 - y, x) };
            b.extend_from_slice(&p.b[(j * p.w + i) * 3..][..3]);
        }
    }
    Pic { b, w, h }
}

pub fn file(p: &Path) -> Option<Pic> {
    let mut head = vec![];
    fs::File::open(p).ok()?.take(256 << 10).read_to_end(&mut head).ok()?;
    Some(turn(wic(p, SIDE).ok()?, crate::cut::turned(&head)))
}

/// The photo, or its small copy when only the cloud has it. One that Windows cannot read, such as an iPhone photo without the right
/// program, is made a JPEG first: `half` is where that one stands for a moment.
pub fn open(c: &Clip, thumbs: &Path, half: &Path) -> Option<Pic> {
    let small = || file(&thumbs.join(format!("{}.jpg", c.key)));
    if c.cloud { return small(); }
    let p = Path::new(&c.path);
    if !p.is_file() { return None; }
    if let Some(p) = file(p) { return Some(p); }
    let made = crate::photos::make_preview(p, half, true, true).ok().and_then(|()| file(half));
    let _ = fs::remove_file(half);
    made.or_else(small)
}

/// The face in the middle of a square with some room around it, as a JPEG. `at` is its box, from 0 to 1.
pub fn cut(p: &Pic, at: [f32; 4]) -> Option<Vec<u8>> {
    let (w, h) = (p.w as f32, p.h as f32);
    let (cx, cy) = ((at[0] + at[2] / 2.0) * w, (at[1] + at[3] * 0.46) * h);
    let side = ((at[2] * w).max(at[3] * h) * 1.7).min(w).min(h).max(1.0);
    let (l, t) = ((cx - side / 2.0).clamp(0.0, w - side), (cy - side / 2.0).clamp(0.0, h - side));
    let n = CUT.min(side as usize).max(16);
    let step = side / n as f32;
    let mut bgr = Vec::with_capacity(n * n * 3);
    for y in 0..n { for x in 0..n { let c = super::find::area(p, l + (x as f32 + 0.5) * step - 0.5, t + (y as f32 + 0.5) * step - 0.5, step); bgr.extend(c.iter().rev().map(|c| c.round() as u8)); } }
    crate::pc::bin::jpeg(&bgr, n, n).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_photo_held_on_its_side_stands_up() {
        // ab over cd, one colour each
        let p = || Pic { b: [1u8, 2, 3, 4].iter().flat_map(|c| [*c; 3]).collect(), w: 2, h: 2 };
        for (n, want) in [(1, [1, 2, 3, 4]), (3, [4, 3, 2, 1]), (6, [3, 1, 4, 2]), (8, [2, 4, 1, 3])] { assert_eq!(turn(p(), n).b.chunks(3).map(|c| c[0]).collect::<Vec<_>>(), want, "{n}"); }
    }

    #[test]
    fn a_face_at_the_edge_is_cut_whole() {
        crate::review::with_com(|| {
            let p = Pic { b: vec![90; 200 * 100 * 3], w: 200, h: 100 };
            for at in [[0.0, 0.0, 0.1, 0.2], [0.9, 0.8, 0.1, 0.2], [0.0, 0.0, 1.0, 1.0]] {
                let j = cut(&p, at).unwrap();
                let (w, h) = crate::photos::jpeg_size(&j).unwrap();
                assert!(w == h && (16..=100).contains(&w), "{w} {h}");
            }
        });
    }
}
