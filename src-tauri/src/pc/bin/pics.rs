//! The pictures of the bin. Windows makes the small ones, HEIC and videos too when it can, on three threads of their own and the
//! newest wish first: what was scrolled past waits, or is dropped. They stay in `%LOCALAPPDATA%\LifeOSDesktop\bin-thumbs` under a number
//! that says no name, as long as the thing is in the bin and the folder is not too large. A private one is never kept.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex};
use std::time::Duration;

/// Three at once: more make the disk and the page slower, not the pictures faster.
const HANDS: usize = 3;
/// More wait only after a very fast scroll. The oldest wish is not on the screen any more.
const WAITING: usize = 120;
/// The longer side of a small one, and of one that the page itself cannot draw.
const SMALL: usize = 480;
const LARGE: u32 = 400; // four times this, as `picture` counts
/// The store may have so many bytes. When it has more, the oldest go until it has the lower number.
const MOST: u64 = 100 << 20;
const DOWN_TO: u64 = 80 << 20;

/// The web view draws these by itself.
const OWN: &[(&str, &str)] = &[("png", "image/png"), ("jpg", "image/jpeg"), ("jpeg", "image/jpeg"), ("jfif", "image/jpeg"), ("webp", "image/webp"), ("gif", "image/gif"), ("bmp", "image/bmp"), ("avif", "image/avif"), ("ico", "image/x-icon"), ("svg", "image/svg+xml")];
/// For these Windows is asked.
const ASK: &[&str] = &["heic", "heif", "hif", "tif", "tiff", "dng", "cr2", "cr3", "nef", "arw", "raf", "orf", "rw2", "raw", "jxl", "psd"];
const FILMS: &[&str] = &["mp4", "m4v", "mov", "webm", "mkv", "avi", "wmv", "mpg", "mpeg", "3gp", "mts", "m2ts", "flv"];

pub fn own(end: &str) -> Option<&'static str> { OWN.iter().find(|o| o.0 == end).map(|o| o.1) }
pub fn film(end: &str) -> bool { FILMS.contains(&end) }
pub fn pictured(end: &str) -> bool { own(end).is_some() || ASK.contains(&end) || film(end) }

pub fn store() -> PathBuf { PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join(r"LifeOSDesktop\bin-thumbs") }

/// Makes a picture smaller, so that its longer side has `most` points at most. Each new point is the mean of those under it. What
/// is seen through stands on a light grey: a black or a white drawing shows on both. Gives blue, green, red.
fn shrink(from: &[u8], (w, h): (usize, usize), most: usize) -> (Vec<u8>, usize, usize) {
    const PAPER: u32 = 224;
    let k = (w.max(h) as f64 / most as f64).max(1.0);
    let (tw, th) = (((w as f64 / k).round() as usize).max(1), ((h as f64 / k).round() as usize).max(1));
    // A picture without the fourth number has 0 in all of it.
    let solid = from.chunks_exact(4).all(|p| p[3] == 0);
    let span = |at: usize, n: usize, end: usize| { let a = (at * end / n).min(end - 1); a..((at + 1) * end).div_ceil(n).clamp(a + 1, end) };
    let mut out = Vec::with_capacity(tw * th * 3);
    for y in 0..th {
        for x in 0..tw {
            let (rows, cols) = (span(y, th, h), span(x, tw, w));
            let n = (rows.len() * cols.len()) as u32;
            let mut sum = [0u32; 3];
            for r in rows { for p in from[(r * w + cols.start) * 4..(r * w + cols.end) * 4].chunks_exact(4) {
                let through = if solid { 0 } else { PAPER * (255 - p[3] as u32) / 255 };
                for (s, v) in sum.iter_mut().zip(p) { *s += (*v as u32 + through).min(255); }
            } }
            out.extend(sum.map(|s| ((s + n / 2) / n) as u8));
        }
    }
    (out, tw, th)
}

/// Blue, green, red to a JPEG in memory, with Windows' own encoder.
pub(crate) fn jpeg(bgr: &[u8], w: usize, h: usize) -> windows::core::Result<Vec<u8>> {
    use windows::Win32::Graphics::Imaging::*;
    use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER, STREAM_SEEK_END, STREAM_SEEK_SET};
    use windows::Win32::UI::Shell::SHCreateMemStream;
    unsafe {
        let factory: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let stream = SHCreateMemStream(None).ok_or(windows::Win32::Foundation::E_OUTOFMEMORY)?;
        let encoder = factory.CreateEncoder(&GUID_ContainerFormatJpeg, std::ptr::null())?;
        encoder.Initialize(&stream, WICBitmapEncoderNoCache)?;
        let mut frame = None;
        encoder.CreateNewFrame(&mut frame, std::ptr::null_mut())?;
        let frame = frame.ok_or(windows::Win32::Foundation::E_FAIL)?;
        frame.Initialize(None)?;
        frame.SetSize(w as u32, h as u32)?;
        let mut format = GUID_WICPixelFormat24bppBGR;
        frame.SetPixelFormat(&mut format)?;
        frame.WritePixels(h as u32, w as u32 * 3, bgr)?;
        frame.Commit()?;
        encoder.Commit()?;
        let mut size = 0u64;
        stream.Seek(0, STREAM_SEEK_END, Some(&mut size))?;
        stream.Seek(0, STREAM_SEEK_SET, None)?;
        let mut out = vec![0u8; size as usize];
        let mut got = 0u32;
        stream.Read(out.as_mut_ptr().cast(), out.len() as u32, Some(&mut got)).ok()?;
        out.truncate(got as usize);
        Ok(out)
    }
}

/// The picture Windows has for a file, as a JPEG. The thread must have COM.
fn make(real: &str, large: bool) -> Option<Vec<u8>> {
    let side = if large { LARGE } else { SMALL as u32 / 4 };
    let (bits, w, h) = crate::pill::thumb::picture(Path::new(real), (side, side)).ok()?;
    let (bgr, w, h) = shrink(&bits, (w, h), if large { LARGE as usize * 4 } else { SMALL });
    jpeg(&bgr, w, h).ok().filter(|b| !b.is_empty())
}
/// The same on a thread of its own, for the one that is open.
pub fn large(real: &str) -> Option<Vec<u8>> { crate::recycle::apart(|| with_com(|| make(real, true))) }

fn with_com<T>(f: impl FnOnce() -> T) -> T {
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
    let com = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();
    let done = f();
    if com { unsafe { CoUninitialize() }; }
    done
}

/// One wish: the file, where its picture is kept, and who waits for it.
pub struct Wish { pub real: String, pub kept: Option<PathBuf>, pub done: Box<dyn FnOnce(Option<Vec<u8>>) + Send> }
#[derive(Default)]
struct Line { wishes: Vec<Wish>, hands: usize }
static LINE: Mutex<Line> = Mutex::new(Line { wishes: vec![], hands: 0 });
static NEW: Condvar = Condvar::new();

/// The newest goes last and is taken first. Gives the one that has to go.
fn stand(all: &mut Vec<Wish>, wish: Wish) -> Option<Wish> {
    all.push(wish);
    (all.len() > WAITING).then(|| all.remove(0))
}

pub fn ask(wish: Wish) {
    let mut l = LINE.lock().unwrap_or_else(|e| e.into_inner());
    let out = stand(&mut l.wishes, wish);
    if l.hands < HANDS && l.hands < l.wishes.len() {
        l.hands += 1;
        if std::thread::Builder::new().name("bin pictures".into()).spawn(|| with_com(work)).is_err() { l.hands -= 1; }
    }
    drop(l);
    NEW.notify_one();
    if let Some(o) = out { (o.done)(None); }
}
fn work() {
    loop {
        let mut l = LINE.lock().unwrap_or_else(|e| e.into_inner());
        while l.wishes.is_empty() {
            let (next, late) = NEW.wait_timeout(l, Duration::from_secs(20)).unwrap_or_else(|e| e.into_inner());
            l = next;
            if late.timed_out() && l.wishes.is_empty() { l.hands -= 1; return; }
        }
        let Some(w) = l.wishes.pop() else { continue };
        drop(l);
        let made = make(&w.real, false);
        if let (Some(b), Some(to)) = (&made, &w.kept) { keep(to, b); }
        (w.done)(made);
    }
}

/// Whole or not at all: the window can close in the middle.
fn keep(to: &Path, b: &[u8]) {
    let part = to.with_extension(format!("{:?}.part", std::thread::current().id()));
    if let Some(d) = to.parent() { let _ = fs::create_dir_all(d); }
    if fs::write(&part, b).and_then(|_| fs::rename(&part, to)).is_err() { let _ = fs::remove_file(&part); }
}

/// Takes away the pictures of what is not in the bin any more, and the oldest ones when there are too many.
pub fn tidy(dir: &Path, there: &HashSet<String>) { tidy_to(dir, there, MOST, DOWN_TO); }
/// The same, while the page has its list already.
pub fn tidy_soon(there: HashSet<String>) { std::thread::spawn(move || tidy(&store(), &there)); }
fn tidy_to(dir: &Path, there: &HashSet<String>, most: u64, down_to: u64) {
    let mut left = vec![];
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        let Ok(m) = e.metadata() else { continue };
        if there.contains(&*e.file_name().to_string_lossy()) { left.push((m.modified().ok(), m.len(), e.path())); }
        // A half made one is being written right now.
        else if e.path().extension().is_none_or(|x| x != "part") || m.modified().is_ok_and(|t| t.elapsed().is_ok_and(|a| a > Duration::from_secs(600))) { let _ = fs::remove_file(e.path()); }
    }
    let mut all: u64 = left.iter().map(|x| x.1).sum();
    if all <= most { return; }
    left.sort();
    for (_, size, path) in left {
        if all <= down_to { break; }
        if fs::remove_file(path).is_ok() { all -= size; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{atomic::{AtomicUsize, Ordering::SeqCst}, Arc};

    #[test]
    fn a_picture_gets_small_and_keeps_its_shape() {
        let (b, w, h) = shrink(&[10, 20, 30, 255].repeat(1000 * 500), (1000, 500), 480);
        assert_eq!((w, h, b.len(), &b[..3]), (480, 240, 480 * 240 * 3, &[10, 20, 30][..]));
        assert_eq!(shrink(&[9; 4 * 6], (3, 2), 480).1, 3, "a small one is not made larger");
        assert_eq!(shrink(&[9; 4 * 9000], (1, 9000), 480).1, 1);
        // Without the fourth number it is solid. With it, what is seen through is light grey, and half of it is half.
        assert_eq!(shrink(&[50, 50, 50, 0], (1, 1), 480).0, [50, 50, 50]);
        assert_eq!(shrink(&[0, 0, 0, 0, 100, 100, 100, 255], (2, 1), 480).0, [224, 224, 224, 100, 100, 100]);
        assert_eq!(shrink(&[50, 50, 50, 128, 0, 0, 0, 255], (2, 1), 480).0[..3], [161; 3]);
        let halves: Vec<u8> = (0..8).flat_map(|i| [if i % 4 < 2 { 0 } else { 200 }, 0, 0, 255]).collect();
        assert_eq!(shrink(&halves, (4, 2), 2).0, [0, 0, 0, 200, 0, 0]);
    }

    #[test]
    fn a_jpeg_is_made_in_memory() {
        let b = with_com(|| jpeg(&[30, 90, 210].repeat(64 * 48), 64, 48));
        // Wine may come without this part.
        if let Ok(b) = b { assert!(b.starts_with(&[0xff, 0xd8, 0xff]) && b.ends_with(&[0xff, 0xd9]), "{} bytes", b.len()); } else { println!("no encoder here: {b:?}"); }
    }

    #[test]
    fn the_oldest_wish_goes_when_too_many_wait() {
        let dropped = Arc::new(AtomicUsize::new(0));
        let mut all = vec![];
        for n in 0..WAITING + 5 {
            let d = dropped.clone();
            if let Some(o) = stand(&mut all, Wish { real: n.to_string(), kept: None, done: Box::new(move |b| { assert!(b.is_none()); d.fetch_add(1, SeqCst); }) }) { (o.done)(None); }
        }
        assert_eq!((all.len(), dropped.load(SeqCst), all[0].real.as_str()), (WAITING, 5, "5"));
        assert_eq!(all.pop().unwrap().real, (WAITING + 4).to_string());
    }

    #[test]
    fn everybody_who_asks_gets_an_answer() {
        let (tell, hear) = std::sync::mpsc::channel();
        for n in 0..10 { let tell = tell.clone(); ask(Wish { real: format!(r"C:\not there {n}.png"), kept: None, done: Box::new(move |b| tell.send(b).unwrap()) }); }
        for _ in 0..10 { assert_eq!(hear.recv_timeout(Duration::from_secs(20)).unwrap(), None); }
        assert!(LINE.lock().unwrap().hands <= HANDS);
    }

    #[test]
    fn the_store_keeps_only_what_is_in_the_bin_and_not_too_much() {
        let d = std::env::temp_dir().join(format!("life-os-wbin-store-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        for n in 0..6 {
            keep(&d.join(format!("{n}.jpg")), &[0; 100]);
            fs::File::options().write(true).open(d.join(format!("{n}.jpg"))).unwrap().set_modified(std::time::SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000 + n)).unwrap();
        }
        fs::write(d.join("5.half.part"), "x").unwrap();
        let there: HashSet<String> = (1..6).map(|n| format!("{n}.jpg")).collect();
        tidy_to(&d, &there, 500, 300);
        assert!(!d.join("0.jpg").exists() && d.join("5.half.part").exists() && d.join("1.jpg").exists());
        tidy_to(&d, &there, 400, 300);
        let mut names: Vec<String> = fs::read_dir(&d).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| n.ends_with(".jpg")).collect();
        names.sort();
        assert_eq!(names, ["3.jpg", "4.jpg", "5.jpg"]);
        fs::remove_dir_all(d).unwrap();
    }

    /// Needs the pictures of a real Windows: `cargo test pc::bin -- --ignored`.
    #[test]
    #[ignore]
    fn windows_makes_the_small_picture_of_a_file() {
        let f = std::env::temp_dir().join(format!("$Rlife-os-{}.png", std::process::id()));
        crate::pc::shot::Picture { bgr: [30, 90, 210].repeat(1600 * 1000), w: 1600, h: 1000, left: 0, top: 0 }.save(&f).unwrap();
        let (small, large) = with_com(|| (make(&f.to_string_lossy(), false), make(&f.to_string_lossy(), true)));
        fs::remove_file(&f).unwrap();
        assert!(small.unwrap().starts_with(&[0xff, 0xd8]) && large.unwrap().starts_with(&[0xff, 0xd8]));
    }
}
