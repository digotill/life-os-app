//! The small picture of a screenshot, clip or recording, as Explorer shows it. Windows makes it, on a thread of its own,
//! so the pill never waits for it. It is not saved here. The page Bin asks for its pictures with the same call.

use std::path::{Path, PathBuf};
use std::time::Duration;
use windows::Win32::Foundation::SIZE;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize, IBindCtx};
use windows::Win32::UI::Shell::{IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_BIGGERSIZEOK, SIIGBF_THUMBNAILONLY};
use windows::core::HSTRING;

/// Blue, green, red and a full alpha for each pixel, top row first. `Debug` tells its size only.
#[derive(Clone)]
pub struct Thumb { pub id: u64, pub w: u32, pub h: u32, pub bgra: Vec<u8> }

impl std::fmt::Debug for Thumb {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "Thumb({} x {})", self.w, self.h) }
}

/// Fills `tw` x `th` with the middle of a picture: each new pixel is the mean of the ones under it.
fn cover(from: &[u8], (w, h): (usize, usize), (tw, th): (usize, usize)) -> Vec<u8> {
    let k = (w as f32 / tw as f32).min(h as f32 / th as f32);
    let (left, top) = ((w as f32 - tw as f32 * k) / 2.0, (h as f32 - th as f32 * k) / 2.0);
    let span = |at: usize, start: f32, end: usize| {
        let a = ((start + at as f32 * k) as usize).min(end - 1);
        a..((start + (at + 1) as f32 * k).round() as usize).clamp(a + 1, end)
    };
    let mut out = Vec::with_capacity(tw * th * 4);
    for y in 0..th {
        let rows = span(y, top, h);
        for x in 0..tw {
            let cols = span(x, left, w);
            let n = (rows.len() * cols.len()) as u32;
            let mut sum = [0u32; 3];
            for r in rows.clone() { for c in cols.clone() { for (s, v) in sum.iter_mut().zip(&from[(r * w + c) * 4..]) { *s += *v as u32; } } }
            out.extend(sum.map(|s| ((s + n / 2) / n) as u8));
            out.push(255);
        }
    }
    out
}

/// A clip can start on a black picture. That tells nothing, so the tick stays.
fn dark(bgra: &[u8]) -> bool { bgra.chunks_exact(4).flat_map(|p| &p[..3]).map(|v| *v as u64).sum::<u64>() < bgra.len() as u64 * 3 / 4 * 8 }

/// The picture Windows has for this file, `size` pixels or a little more. The thread must have COM.
pub(crate) fn picture(path: &Path, (w, h): (u32, u32)) -> windows::core::Result<(Vec<u8>, usize, usize)> {
    unsafe {
        let item: IShellItemImageFactory = SHCreateItemFromParsingName(&HSTRING::from(path.to_string_lossy().replace('/', "\\")), None::<&IBindCtx>)?; // a path with "/" may be refused
        // The size is a box the picture fits in: four times the width, so that a tall one still covers the small frame.
        let bitmap = item.GetImage(SIZE { cx: w as i32 * 4, cy: h as i32 * 4 }, SIIGBF_THUMBNAILONLY | SIIGBF_BIGGERSIZEOK)?;
        let mut size = BITMAP::default();
        GetObjectW(bitmap.into(), size_of::<BITMAP>() as i32, Some(&mut size as *mut _ as *mut _));
        let (bw, bh) = (size.bmWidth.max(0), size.bmHeight.abs());
        let mut info = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: bw, biHeight: -bh, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let mut bits = vec![0u8; bw as usize * bh as usize * 4];
        let dc = GetDC(None);
        let lines = GetDIBits(dc, bitmap, 0, bh as u32, Some(bits.as_mut_ptr() as *mut _), &mut info, DIB_RGB_COLORS);
        ReleaseDC(None, dc);
        let _ = DeleteObject(bitmap.into());
        if lines != bh || bits.is_empty() { return Err(windows::Win32::Foundation::E_FAIL.into()); }
        Ok((bits, bw as usize, bh as usize))
    }
}

/// Sends the picture of `path`, `w` x `h` pixels, to the pill. A new clip may need a moment before Windows can read it.
pub fn fetch(id: u64, path: PathBuf, w: u32, h: u32) {
    let _ = std::thread::Builder::new().name("pill picture".into()).spawn(move || {
        let com = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();
        for wait in [0, 250, 700] {
            std::thread::sleep(Duration::from_millis(wait));
            let Ok((bits, bw, bh)) = picture(&path, (w, h)) else { continue };
            let bgra = cover(&bits, (bw, bh), (w as usize, h as usize));
            if !dark(&bgra) { super::send(super::PillEvent::Picture(Thumb { id, w, h, bgra })); }
            break;
        }
        if com { unsafe { CoUninitialize() }; }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wide_and_a_tall_picture_both_fill_the_frame_from_the_middle() {
        // 8 x 2: the left and the right quarter are 0, the middle is 200.
        let wide: Vec<u8> = (0..16).flat_map(|i| [if (2..6).contains(&(i % 8)) { 200 } else { 0 }; 4]).collect();
        assert_eq!(cover(&wide, (8, 2), (4, 2)), [[200, 200, 200, 255]; 8].concat());
        // 2 x 8, brought to one pixel: only the middle two rows count.
        let tall: Vec<u8> = (0..16).flat_map(|i| [if (6..10).contains(&i) { 90 } else { 10 }; 4]).collect();
        assert_eq!(cover(&tall, (2, 8), (1, 1)), [90, 90, 90, 255]);
        // A smaller one is made bigger.
        assert_eq!(cover(&[7; 4], (1, 1), (3, 2)).len(), 24);
        // The sizes of the pill at 175%, from a screen of 2880 x 1800.
        assert_eq!(cover(&vec![9; 308 * 193 * 4], (308, 193), (77, 46)).len(), 77 * 46 * 4);
    }

    /// Needs the thumbnails of a real Windows: `cargo test pill::thumb -- --ignored`.
    #[test]
    #[ignore]
    fn windows_gives_the_picture_of_a_saved_screenshot() {
        let f = std::env::temp_dir().join(format!("life-os-thumb-{}.png", std::process::id()));
        crate::pc::shot::Picture { bgr: [30, 90, 210].repeat(1600 * 1000), w: 1600, h: 1000, left: 0, top: 0 }.save(&f).unwrap();
        let com = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        let t = std::time::Instant::now();
        let got = picture(&f, (77, 46));
        println!("{} ms, {com:?}", t.elapsed().as_millis());
        std::fs::remove_file(&f).unwrap();
        let (bits, w, h) = got.unwrap();
        assert!(w >= 77 && h >= 46 && cover(&bits, (w, h), (77, 46))[..3].iter().zip([30, 90, 210]).all(|(a, b)| a.abs_diff(b) < 12));
    }

    #[test]
    fn a_black_first_picture_is_left_out() {
        assert!(dark(&[2, 3, 1, 255].repeat(20)) && !dark(&[[2, 3, 1, 255].repeat(20), [255, 255, 255, 255].repeat(4)].concat()));
    }
}
