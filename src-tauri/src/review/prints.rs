//! A small fingerprint of a picture: is the left one of two neighbours lighter, for 8 x 8 places. A picture that was made smaller or
//! saved again keeps it to a few places. Windows reads the picture itself (WIC), and what it cannot read comes from the small copy.
//! The ones of the library stand in `%LOCALAPPDATA%\LifeOSDesktop\photo-prints.json`, by the key that a changed file loses. They are made once,
//! slowly, and a picture that lies only in the cloud is never opened: its small copy says enough.

use crate::library::{text, Clip};
use crate::notes::write_atomic;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use std::{fs, thread};

/// So many of the 64 places may be another one in the same picture.
pub const NEAR: u32 = 4;
/// Shots of one moment differ more, because something moves.
#[cfg(test)]
pub const ALIKE: u32 = 12;
/// The longer side of what is looked at. Sharpness needs more than the fingerprint.
const SIDE: u32 = 1024;

/// What a look at a picture gives. `print` is none for a picture that is nearly one colour or gets lighter all the way: those look the same.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
pub struct Look { pub print: Option<u64>, pub w: u32, pub h: u32, pub sharp: u32 }

impl Look {
    /// How far two fingerprints are apart. None: one of them has none, or their shapes differ, so one is cut out of the other.
    pub fn far(&self, other: &Look) -> Option<u32> {
        let (a, b) = (self.print?, other.print?);
        let shape = |l: &Look| l.w as f32 / l.h.max(1) as f32;
        let (x, y) = (shape(self), shape(other));
        ((x / y - 1.0).abs() < 0.04).then(|| (a ^ b).count_ones())
    }
    pub fn pixels(&self) -> u64 { u64::from(self.w) * u64::from(self.h) }
}

/// Grey, upright, one byte for each place.
struct Grey { b: Vec<u8>, w: usize, h: usize }

impl Grey {
    /// As it was held: 3 stands on its head, 6 and 8 lie on a side, and the even ones up to 4 and the odd ones after it are mirrored.
    fn turn(self, n: u16) -> Self {
        if n < 2 { return self; }
        let (w, h) = if n > 4 { (self.h, self.w) } else { (self.w, self.h) };
        let from = |x: usize, y: usize| match n { 2 => (self.w - 1 - x, y), 3 => (self.w - 1 - x, self.h - 1 - y), 4 => (x, self.h - 1 - y), 5 => (y, x), 6 => (y, self.h - 1 - x), 7 => (self.w - 1 - y, self.h - 1 - x), _ => (self.w - 1 - y, x) };
        let mut b = Vec::with_capacity(w * h);
        for y in 0..h { for x in 0..w { let (i, j) = from(x, y); b.push(self.b[j * self.w + i]); } }
        Self { b, w, h }
    }
    /// The mean of each of 9 x 8 parts, then whether it is lighter than its right neighbour.
    fn print(&self) -> Option<u64> {
        if self.w < 9 || self.h < 8 { return None; }
        let mut m = [0f32; 72];
        for (i, m) in m.iter_mut().enumerate() {
            let (x, y) = (i % 9, i / 9);
            let (l, r, t, b) = (x * self.w / 9, (x + 1) * self.w / 9, y * self.h / 8, (y + 1) * self.h / 8);
            let sum: u64 = (t..b).map(|y| self.b[y * self.w + l..y * self.w + r].iter().map(|p| u64::from(*p)).sum::<u64>()).sum();
            *m = sum as f32 / ((r - l) * (b - t)) as f32;
        }
        let mean = m.iter().sum::<f32>() / 72.0;
        if m.iter().map(|x| (x - mean).powi(2)).sum::<f32>() / 72.0 < 9.0 { return None; }
        let p: u64 = (0..64).fold(0, |n, i| { let at = i / 8 * 9 + i % 8; n << 1 | u64::from(m[at] > m[at + 1] + 0.5) });
        // A dark room, a white page, a sky that only gets lighter: such a print says nearly nothing, and many pictures would share it.
        (8..=56).contains(&p.count_ones()).then_some(p)
    }
    /// How much neighbours differ from the mean around them. Only two shots of the same thing can be compared by it.
    fn sharp(&self) -> u32 {
        if self.w < 3 || self.h < 3 { return 0; }
        let (mut sum, w) = (0u64, self.w);
        for y in 1..self.h - 1 {
            let at = |y: usize| &self.b[y * w..(y + 1) * w];
            let (up, own, low) = (at(y - 1), at(y), at(y + 1));
            for x in 1..w - 1 { let d = 4 * i32::from(own[x]) - i32::from(own[x - 1]) - i32::from(own[x + 1]) - i32::from(up[x]) - i32::from(low[x]); sum += (d * d) as u64; }
        }
        (sum * 16 / ((self.w - 2) * (self.h - 2)) as u64).min(u64::from(u32::MAX)) as u32
    }
}

/// Reads a picture with what Windows has for it, `side` at most, and says how large that is and how large the whole one is: (bytes, w, h,
/// whole w, whole h). Grey with one byte for each place, or `colour` with three, blue first. The thread must have COM.
fn read(p: &Path, side: u32, colour: bool) -> windows::core::Result<(Vec<u8>, u32, u32, u32, u32)> {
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
        let (format, each) = if colour { (&GUID_WICPixelFormat24bppBGR, 3) } else { (&GUID_WICPixelFormat8bppGray, 1) };
        let plain = factory.CreateFormatConverter()?;
        plain.Initialize(&small, format, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
        let mut b = vec![0u8; fit(w) as usize * fit(h) as usize * each as usize];
        plain.CopyPixels(std::ptr::null(), fit(w) * each, &mut b)?;
        Ok((b, fit(w), fit(h), w, h))
    }
}

/// A small copy as a JPEG, `side` at most, made in here: many times quicker than a start of ffmpeg. One that a phone held on its side stands up in it.
pub fn small(p: &Path, side: u32) -> Option<Vec<u8>> {
    let mut head = vec![];
    fs::File::open(p).ok()?.take(256 << 10).read_to_end(&mut head).ok()?;
    with_com(|| {
        let (b, w, h, ..) = read(p, side, true).ok()?;
        let (b, w, h) = crate::cut::upright(b, (w as usize, h as usize), crate::cut::turned(&head));
        crate::pc::bin::jpeg(&b, w, h).ok()
    })
}

/// Whether two small copies show the very same picture, only sharper or not: the same shape, and each of 32 x 32 places has nearly the same
/// colour. Another shot of that moment, one with a filter and one that is cut differ somewhere. False when one cannot be read.
pub fn same(a: &Path, b: &Path) -> bool {
    const N: usize = 32;
    let places = |p: &Path| {
        let (px, w, h, ..) = with_com(|| read(p, SIDE, true)).ok()?;
        let (w, h) = (w as usize, h as usize);
        if w < N || h < N { return None; }
        let mut m = vec![0f32; N * N * 3];
        for (i, m) in m.iter_mut().enumerate() {
            let (c, x, y) = (i % 3, i / 3 % N, i / 3 / N);
            let (l, r, t, u) = (x * w / N, (x + 1) * w / N, y * h / N, (y + 1) * h / N);
            let sum: u32 = (t..u).flat_map(|y| (l..r).map(move |x| (y * w + x) * 3 + c)).map(|at| u32::from(px[at])).sum();
            *m = sum as f32 / ((r - l) * (u - t)) as f32;
        }
        Some((m, w as f32 / h as f32))
    };
    let Some(((a, x), (b, y))) = places(a).zip(places(b)) else { return false };
    let apart = || a.iter().zip(&b).map(|(a, b)| (a - b).abs());
    (x / y - 1.0).abs() < 0.015 && apart().sum::<f32>() / (a.len() as f32) < 4.0 && apart().fold(0.0, f32::max) < 28.0
}

/// A small copy as blue, green and red for each place, with its width and height. It stands upright already.
pub fn colours(p: &Path, side: u32) -> Option<(Vec<u8>, usize, usize)> { read(p, side, true).ok().map(|(b, w, h, ..)| (b, w as usize, h as usize)) }

/// Runs `f` on a thread that has COM.
pub fn with_com<T>(f: impl FnOnce() -> T) -> T {
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};
    let com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
    let done = f();
    if com { unsafe { CoUninitialize() }; }
    done
}

/// A look at a picture that Windows can read. A small copy of ours stands upright already and says no turn.
pub fn look(p: &Path) -> Option<Look> {
    let mut head = vec![];
    fs::File::open(p).ok()?.take(256 << 10).read_to_end(&mut head).ok()?;
    let (b, gw, gh, w, h) = read(p, SIDE, false).ok()?;
    let turn = crate::cut::turned(&head);
    let grey = Grey { b, w: gw as usize, h: gh as usize }.turn(turn);
    Some(Look { print: grey.print(), sharp: grey.sharp(), w: if turn > 4 { h } else { w }, h: if turn > 4 { w } else { h } })
}

// ---- The library ----

/// The prints of the library, by key. A picture that cannot be read has one without a print, so nobody tries again.
#[derive(Serialize, Deserialize, Default)]
pub struct Prints { made: HashMap<String, Look>, #[serde(skip)] fresh: usize }

impl Prints {
    pub fn load(file: &Path) -> Self { fs::read(file).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }
    pub fn save(&mut self, file: &Path) { if self.fresh > 0 && serde_json::to_string(self).is_ok_and(|t| write_atomic(file, &t).is_ok()) { self.fresh = 0; } }
    pub fn get(&self, key: &str) -> Option<&Look> { self.made.get(key) }
    pub fn put(&mut self, key: &str, l: Look) { self.made.insert(key.into(), l); self.fresh += 1; }
    /// The ones that look the same, by key, with how far they are.
    pub fn near<'a>(&'a self, l: &'a Look) -> impl Iterator<Item = (&'a String, u32)> { self.made.iter().filter_map(|(k, x)| l.far(x).filter(|n| *n <= NEAR).map(|n| (k, n))) }
    /// Forgets what is not in the library any more.
    fn only(&mut self, there: &[Clip]) { let keys: std::collections::HashSet<&str> = there.iter().map(|c| c.key.as_str()).collect(); let had = self.made.len(); self.made.retain(|k, _| keys.contains(k.as_str())); self.fresh += had - self.made.len(); }
}

/// The look of one of the library: from its small copy, else from the file when it lies here. `None`: only the cloud has it.
pub fn of_library(c: &Clip, thumbs: &Path) -> Option<Look> {
    let small = thumbs.join(format!("{}.jpg", c.key));
    // The size of the copy: its shape is all that counts here.
    if let Some(l) = look(&small) { return Some(l); }
    if c.cloud { return None; }
    if let Some(l) = look(Path::new(&c.path)) { return Some(l); }
    crate::previews::of(Path::new(&c.path), thumbs, false).ok().and_then(|p| look(&p)).or(Some(Look::default()))
}

/// How large one of the library is. None: it lies only in the cloud, or nothing here can read it.
pub fn size(c: &Clip) -> Option<(u32, u32)> {
    if c.cloud { return None; }
    size_of(Path::new(&c.path))
}
pub fn size_of(p: &Path) -> Option<(u32, u32)> { with_com(|| read(p, 8, false)).ok().map(|(.., w, h)| (w, h)).or_else(|| super::read::whole(p)) }
pub fn pixels(c: &Clip) -> Option<u64> { size(c).map(|(w, h)| u64::from(w) * u64::from(h)) }

/// Makes the prints that are missing, one after another. `go`: false ends it. `rest` waits after each one, for as long as it says.
/// `share` hears each new one. False: it did not come to the end.
pub fn all(library: &[Clip], thumbs: &Path, prints: &Mutex<Prints>, file: &Path, go: &dyn Fn() -> bool, rest: &dyn Fn(Duration), share: &dyn Fn(&Clip, Look)) -> bool {
    let p = || prints.lock().unwrap_or_else(|e| e.into_inner());
    p().only(library);
    let mut saved = Instant::now();
    let done = with_com(|| {
        for c in library.iter().filter(|c| !super::film(&c.path)) {
            if p().get(&c.key).is_some() { continue; }
            if !go() { return false; }
            let began = Instant::now();
            if let Some(l) = of_library(c, thumbs) { p().put(&c.key, l); share(c, l); }
            if saved.elapsed() > Duration::from_secs(60) { p().save(file); saved = Instant::now(); }
            rest(began.elapsed());
        }
        true
    });
    p().save(file);
    done
}

/// Gives this thread the least priority there is, also for the disk.
pub fn calm() {
    use windows_sys::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_MODE_BACKGROUND_BEGIN};
    unsafe { SetThreadPriority(GetCurrentThread(), THREAD_MODE_BACKGROUND_BEGIN) };
}

pub fn file() -> PathBuf { crate::library::thumbs_dir().with_file_name("photo-prints.json") }

/// Looks at many at once, on as many threads as the laptop can spare. One place for each.
pub fn many<T: Sync, O: Send + Clone>(of: &[T], f: impl Fn(&T) -> Option<O> + Sync) -> Vec<Option<O>> {
    let n = thread::available_parallelism().map_or(2, |n| n.get() / 2).clamp(1, 4);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let out = Mutex::new(vec![None; of.len()]);
    thread::scope(|s| for _ in 0..n.min(of.len()) {
        s.spawn(|| with_com(|| loop {
            let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let Some(x) = of.get(i) else { break };
            let l = f(x);
            out.lock().unwrap_or_else(|e| e.into_inner())[i] = l;
        }));
    });
    out.into_inner().unwrap_or_else(|e| e.into_inner())
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A made-up picture: soft waves that `seed` moves, so two seeds are two pictures. `blur` 1 is sharp.
    pub fn scene(seed: u32, w: usize, h: usize, blur: usize) -> Vec<u8> {
        let s = seed as f32;
        let mut b = vec![0u8; w * h * 3];
        for y in 0..h {
            for x in 0..w {
                let (u, v) = (x as f32 / w as f32, y as f32 / h as f32);
                let wave = (u * (5.0 + s % 7.0) + s).sin() + (v * (4.0 + s % 5.0) + s * 1.7).cos() + ((u + v) * (3.0 + s % 3.0) - s).sin();
                let fine = if (x / blur / 3 + y / blur / 3).is_multiple_of(2) { 14.0 / blur as f32 } else { 0.0 };
                let g = (120.0 + wave * 38.0 + fine).clamp(0.0, 255.0);
                b[(y * w + x) * 3..][..3].copy_from_slice(&[(g * 0.8) as u8, g as u8, (g * 0.9 + 20.0).min(255.0) as u8]);
            }
        }
        b
    }
    pub fn jpeg(seed: u32, w: usize, h: usize, blur: usize) -> Vec<u8> { with_com(|| crate::pc::bin::jpeg(&scene(seed, w, h, blur), w, h).unwrap()) }

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("life-os-prints-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }
    fn see(d: &Path, name: &str, b: &[u8]) -> Look { let p = d.join(name); fs::write(&p, b).unwrap(); with_com(|| look(&p)).unwrap() }

    #[test]
    fn a_smaller_copy_has_the_same_print_and_another_picture_has_not() {
        let d = tmp("print");
        let big = see(&d, "a.jpg", &jpeg(1, 1200, 900, 1));
        assert_eq!((big.w, big.h), (1200, 900));
        for (w, h) in [(1200, 900), (640, 480), (320, 240)] { assert!(big.far(&see(&d, "b.jpg", &jpeg(1, w, h, 1))).unwrap() <= NEAR, "{w}"); }
        for seed in 2..9 { assert!(big.far(&see(&d, "c.jpg", &jpeg(seed, 1200, 900, 1))).unwrap() > ALIKE, "{seed}"); }
        // A part that was cut out is another picture, and one colour has no print at all.
        assert_eq!(big.far(&see(&d, "d.jpg", &jpeg(1, 900, 900, 1))), None);
        let flat = with_com(|| crate::pc::bin::jpeg(&vec![90; 300 * 200 * 3], 300, 200).unwrap());
        assert_eq!(see(&d, "e.jpg", &flat).print, None);
        // Lighter from left to right: many pictures of a sky or a wall would share that one.
        let sky: Vec<u8> = (0..200).flat_map(|_| (0..300).flat_map(|x| [250 - (x / 2) as u8; 3])).collect();
        assert_eq!(see(&d, "g.jpg", &with_com(|| crate::pc::bin::jpeg(&sky, 300, 200).unwrap())).print, None);
        fs::write(d.join("f.jpg"), "words").unwrap();
        assert_eq!(with_com(|| look(&d.join("f.jpg"))), None);
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn the_sharp_one_of_two_is_known() {
        let d = tmp("sharp");
        let (sharp, soft) = (see(&d, "a.jpg", &jpeg(3, 1000, 750, 1)), see(&d, "b.jpg", &jpeg(3, 1000, 750, 4)));
        assert!(sharp.sharp > soft.sharp * 2, "{sharp:?} {soft:?}");
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_picture_that_was_held_on_its_side_is_turned() {
        let g = |b: &[u8], w, h| Grey { b: b.to_vec(), w, h };
        let abc = || g(b"abcdef", 3, 2); // abc over def
        for (n, want, w) in [(1, b"abcdef", 3), (2, b"cbafed", 3), (3, b"fedcba", 3), (4, b"defabc", 3), (5, b"adbecf", 2), (6, b"daebfc", 2), (7, b"fcebda", 2), (8, b"cfbead", 2)] {
            let t = abc().turn(n);
            assert_eq!((t.b.as_slice(), t.w), (&want[..], w), "{n}");
        }
    }

    #[test]
    fn the_library_is_looked_at_once() {
        let d = tmp("library");
        let (thumbs, file) = (d.join("thumbs"), d.join("prints.json"));
        fs::create_dir_all(&thumbs).unwrap();
        let lib = d.join("Photos/2019/2019-07");
        fs::create_dir_all(&lib).unwrap();
        fs::write(lib.join("here.jpg"), jpeg(1, 400, 300, 1)).unwrap();
        fs::write(lib.join("cloud.jpg"), "it must not be opened").unwrap();
        fs::write(lib.join("bare.jpg"), "nor this one").unwrap();
        let mut all_of = crate::photos::scan_library(&d.join("Photos"));
        for c in &mut all_of { c.cloud = c.name != "here"; }
        let cloud = all_of.iter().find(|c| c.name == "cloud").unwrap().key.clone();
        fs::write(thumbs.join(format!("{cloud}.jpg")), jpeg(2, 200, 150, 1)).unwrap();
        let told = std::cell::RefCell::new(vec![]);
        let prints = Mutex::new(Prints::load(&file));
        let run = || all(&all_of, &thumbs, &prints, &file, &|| true, &|_| {}, &|c, l| told.borrow_mut().push((c.key.clone(), l.print.is_some())));
        assert!(run());
        assert!(told.borrow().len() == 2 && told.borrow().contains(&(cloud, true)), "the cloud one from its small copy, the bare one not at all: {told:?}");
        told.borrow_mut().clear();
        assert!(run() && told.borrow().is_empty(), "nothing is made twice");
        assert_eq!(Prints::load(&file).made.len(), 2);
        // One that is gone is forgotten.
        assert!(all(&all_of[..0], &thumbs, &prints, &file, &|| true, &|_| {}, &|_, _| {}));
        assert_eq!(Prints::load(&file).made.len(), 0);
        fs::remove_dir_all(&d).unwrap();
    }
}
