//! The real icon of each row: read once, kept as a small PNG in `%LOCALAPPDATA%\LifeOSDesktop\app-icons`. It is the largest picture in the
//! file (`ico.rs`), cut to what there is to see, so each one fills the same box. The name of the file holds the app's version, so a
//! new version is read again. The page asks for the rows on screen.
//! A running program and a start-up entry have one too (`Wanted`), also when no list knows them.

use super::find::icon_file;
use super::installed::{own_folder, rows, Entry};
use super::{exe, ico, win};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;
use windows::Win32::Graphics::Imaging::*;

/// Blue, green, red and how much of it shows, already darkened by that. Then how wide and how high.
pub(super) type Picture = (Vec<u8>, usize, usize);

/// The largest one that is kept: twice as sharp as a list needs at 175%.
const SIDE: usize = 128;
/// What Windows gives without a frame when there is nothing larger.
const SMALL: usize = 48;
/// An app without an icon is asked again after this long: the file may have been locked.
const AGAIN: Duration = Duration::from_secs(7 * 24 * 3600);
/// The picture of a program goes after this long, and is read again when somebody asks. No list says which programs are still here.
const OLD: Duration = Duration::from_secs(60 * 24 * 3600);
/// How the picture is cut out. Another number, and each one is read again.
const WAY: u8 = 3;

pub fn dir() -> PathBuf { super::home().join("app-icons") }

fn hash(of: &str) -> String {
    use sha2::Digest;
    sha2::Sha256::digest(format!("{WAY}|{of}").to_lowercase().as_bytes())[..10].iter().map(|b| format!("{b:02x}")).collect()
}
fn name(e: &Entry) -> String { hash(&format!("{}|{}|{}|{}", e.id, e.version, e.icon, e.exe)) }

fn file(e: &Entry) -> PathBuf { dir().join(name(e) + ".png") }

/// The picture, when it was read before.
pub fn saved(e: &Entry) -> Option<String> { let f = file(e); f.is_file().then(|| f.to_string_lossy().into_owned()) }

/// Where an icon can come from, the best first. A program without one of its own does not count: Windows would draw a white sheet.
fn sources(e: &Entry, there: impl Fn(&str) -> bool, has: impl Fn(&str) -> bool) -> Vec<String> {
    let icon = icon_file(&e.icon);
    let mut out: Vec<String> = [icon.clone(), e.exe.clone()].into_iter()
        .filter(|p| !p.is_empty() && there(p) && (p.to_lowercase().ends_with(".ico") || !(*p == icon && exe::helper(p, &e.name) && !p.to_lowercase().contains(r"\windows\installer\")) && has(p))).collect();
    out.dedup();
    // Only the shortcut knows it.
    if let Some(l) = e.open.as_ref().map(|o| &o.file).filter(|f| f.to_lowercase().ends_with(".lnk") && !there(&e.exe)) { out.push(l.clone()); }
    out
}

/// The app's own picture in the folder of a Store app, without the coloured square Windows draws behind it. The manifest names
/// it `Assets\Logo.png`, and beside it lie the real ones: `Logo.targetsize-256_altform-unplated.png`. `app`: which one of the
/// package, "" for the first. `any`: also one that was made for a square, when there is no other.
fn logo(dir: &Path, app: &str, any: bool) -> Option<PathBuf> {
    let xml = std::fs::read_to_string(dir.join("AppxManifest.xml")).ok()?;
    let app = xml.split("<Application ").skip(1).find(|a| app.is_empty() || a.contains(&format!("Id=\"{app}\"")))?;
    let name = app.split("Square44x44Logo=\"").nth(1)?.split('"').next()?.replace('/', "\\");
    if name.contains("..") || name.contains(':') { return None; }
    let at = dir.join(name);
    let start = at.file_stem()?.to_string_lossy().to_lowercase();
    std::fs::read_dir(at.parent()?).ok()?.flatten().filter_map(|f| {
        let n = f.file_name().to_string_lossy().to_lowercase();
        let rest = n.strip_prefix(&start)?.strip_suffix(".png")?;
        let size = |s: &str| s.parse::<u32>().ok();
        let rank = match rest.strip_prefix(".targetsize-") {
            Some(r) => match r.strip_suffix("_altform-unplated") { Some(r) => (3, size(r).filter(|n| *n >= 32)?), None => (2, size(r).filter(|n| *n >= 32)?) },
            None if rest.is_empty() => (0, 0),
            None => (1, size(rest.strip_prefix(".scale-")?)?),
        };
        (rank.0 == 3 || any).then(|| (rank, f.path()))
    }).max_by_key(|(n, _)| *n).map(|(_, p)| p)
}

/// A picture of a Store app, cut to what there is to see. Not one in a single tone.
fn package(dir: &Path, app: &str, any: bool) -> Option<(Vec<u8>, usize)> {
    let (px, w, h) = open(&logo(dir, app, any)?).ok()?;
    if one_tone(&px) { None } else { trim(&px, w, h) }
}

/// Only white or only black: on a page of the same tone nobody would see it, so there Windows' own picture with its square stays.
fn one_tone(px: &[u8]) -> bool {
    let seen = || px.chunks(4).filter(|p| p[3] > 60);
    seen().all(|p| p[..3].iter().all(|c| *c > 215)) || seen().all(|p| p[..3].iter().all(|c| *c < 45))
}

/// An old icon has no see-through part, so what is around it comes as pure black. From the edges inward that is empty.
fn around(px: &[u8], w: usize, h: usize) -> Vec<bool> {
    let mut empty = vec![false; w * h];
    let mut todo: Vec<usize> = (0..w * h).filter(|i| i / w == 0 || i / w == h - 1 || i % w == 0 || i % w == w - 1).collect();
    while let Some(i) = todo.pop() {
        if empty[i] || px[i * 4..i * 4 + 4].iter().any(|c| *c != 0) { continue; }
        empty[i] = true;
        if i % w > 0 { todo.push(i - 1); }
        if i % w + 1 < w { todo.push(i + 1); }
        if i >= w { todo.push(i - w); }
        if i + w < w * h { todo.push(i + w); }
    }
    empty
}

/// Straight colours, and no empty edge: what there is to see fills the picture. None when it is all empty.
pub(super) fn trim(px: &[u8], w: usize, h: usize) -> Option<(Vec<u8>, usize)> {
    if w == 0 || h == 0 || px.len() < w * h * 4 { return None; }
    let old = px.iter().skip(3).step_by(4).all(|a| *a == 0) && px.iter().any(|c| *c != 0); // an old icon that says nothing about what shows through
    let empty = if old { around(px, w, h) } else { vec![] };
    let alpha = |x: usize, y: usize| if old { if empty[y * w + x] { 0 } else { 255 } } else { px[(y * w + x) * 4 + 3] };
    let (mut left, mut top, mut right, mut bottom) = (w, h, 0, 0);
    for y in 0..h { for x in 0..w { if alpha(x, y) > 20 { (left, top, right, bottom) = (left.min(x), top.min(y), right.max(x + 1), bottom.max(y + 1)); } } }
    if right <= left { return None; }
    let side = (right - left).max(bottom - top);
    // A square around the middle of what is there. It can reach over the edge: that part stays empty.
    let (from_x, from_y) = ((left + right) as i64 / 2 - side as i64 / 2, (top + bottom) as i64 / 2 - side as i64 / 2);
    let mut out = vec![0u8; side * side * 4];
    for y in 0..side { for x in 0..side {
        let (sx, sy) = (from_x + x as i64, from_y + y as i64);
        if sx < 0 || sy < 0 || sx >= w as i64 || sy >= h as i64 { continue; }
        let (from, to, a) = ((sy as usize * w + sx as usize) * 4, (y * side + x) * 4, alpha(sx as usize, sy as usize) as u32);
        if a == 0 { continue; }
        for c in 0..3 { out[to + c] = (px[from + c] as u32 * 255 / a).min(255) as u8; }
        out[to + 3] = a as u8;
    } }
    Some((out, side))
}

/// No larger than it has to be. Each new point is the middle of those it stands for, so a thin line stays.
fn small(px: Vec<u8>, side: usize) -> (Vec<u8>, usize) {
    if side <= SIDE { return (px, side); }
    // How much of the old points `from..` falls on the new point `i`: the parts at both ends count for less.
    let parts = |i: usize| { let (a, b) = (i as f64 * side as f64 / SIDE as f64, (i + 1) as f64 * side as f64 / SIDE as f64); (a as usize..(b.ceil() as usize).min(side)).map(move |n| (n, b.min(n as f64 + 1.0) - a.max(n as f64))) };
    let mut out = Vec::with_capacity(SIDE * SIDE * 4);
    for y in 0..SIDE { for x in 0..SIDE {
        let (mut sum, mut all) = ([0f64; 4], 0f64);
        for (sy, h) in parts(y) { for (sx, w) in parts(x) {
            let (p, part) = (&px[(sy * side + sx) * 4..][..4], w * h);
            for c in 0..3 { sum[c] += p[c] as f64 * p[3] as f64 * part; }
            sum[3] += p[3] as f64 * part;
            all += part;
        } }
        out.extend((0..3).map(|c| if sum[3] > 0.0 { (sum[c] / sum[3]).round() as u8 } else { 0 }));
        out.push((sum[3] / all).round() as u8);
    } }
    (out, SIDE)
}

/// A small picture in the middle of a thin frame: how Windows shows an icon that has no large one.
fn framed((px, w, h): &Picture) -> bool {
    let there = |x: usize, y: usize| px[(y * w + x) * 4 + 3] > 0;
    let (all, side) = ((0..*h).flat_map(|y| (0..*w).map(move |x| (x, y))).filter(|(x, y)| there(*x, *y)).collect::<Vec<_>>(), *w.min(h));
    let ends = |all: &[(usize, usize)]| Some((all.iter().map(|p| p.0).min()?, all.iter().map(|p| p.1).min()?, all.iter().map(|p| p.0).max()?, all.iter().map(|p| p.1).max()?));
    let Some((left, top, right, bottom)) = ends(&all) else { return false };
    let thick = side / 32 + 1; // of a frame
    let edge = |p: &(usize, usize)| p.0 < left + thick || p.1 < top + thick || p.0 + thick > right || p.1 + thick > bottom;
    let inside: Vec<_> = all.iter().filter(|p| !edge(p)).copied().collect();
    let Some((l, t, r, b)) = ends(&inside) else { return false };
    // The line goes along nearly all of each side, and between it and the icon is empty room on each side.
    let along = |n: usize, of: usize| n * 10 >= of * 8;
    along(right - left, *w) && along(bottom - top, *h)
        && along((left..=right).filter(|x| (top..top + thick).any(|y| there(*x, y))).count(), right - left) && along((left..=right).filter(|x| (bottom + 1 - thick..=bottom).any(|y| there(*x, y))).count(), right - left)
        && along((top..=bottom).filter(|y| (left..left + thick).any(|x| there(x, *y))).count(), bottom - top) && along((top..=bottom).filter(|y| (right + 1 - thick..=right).any(|x| there(x, *y))).count(), bottom - top)
        && [l - left, t - top, right - r, bottom - b].iter().all(|room| *room >= side / 8)
}

/// The best picture a source has. Only an app from the Store, and a shortcut that names no file, are left to Windows.
fn picture(source: &str) -> Option<(Vec<u8>, usize)> {
    let low = source.to_lowercase();
    if !low.starts_with("shell:") {
        let file = if low.ends_with(".lnk") { win::icon_of(source) } else { source.to_string() };
        if let Some(p) = ico::largest(Path::new(&file)) { return Some(p); }
    }
    let big = drawn(source, SIDE)?;
    let (px, w, h) = if framed(&big) { drawn(source, SMALL)? } else { big };
    trim(&px, w, h)
}

/// The picture of a file or an app, as Windows draws it.
fn drawn(source: &str, side: usize) -> Option<Picture> {
    use windows::Win32::Foundation::SIZE;
    use windows::Win32::Graphics::Gdi::*;
    use windows::Win32::UI::Shell::{IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_ICONONLY};
    unsafe {
        let from: IShellItemImageFactory = SHCreateItemFromParsingName(&windows::core::HSTRING::from(source), None).ok()?;
        let bmp = from.GetImage(SIZE { cx: side as i32, cy: side as i32 }, SIIGBF_ICONONLY).ok()?;
        let mut b = BITMAP::default();
        GetObjectW(bmp.into(), size_of::<BITMAP>() as i32, Some((&raw mut b).cast()));
        let (w, h) = (b.bmWidth.max(0), b.bmHeight.abs());
        let mut px = vec![0u8; (w * h * 4) as usize];
        let mut info = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default() }, ..Default::default() };
        let dc = GetDC(None);
        let lines = GetDIBits(dc, bmp, 0, h as u32, Some(px.as_mut_ptr().cast()), &mut info, DIB_RGB_COLORS);
        ReleaseDC(None, dc);
        let _ = DeleteObject(bmp.into());
        (lines == h && h > 0).then_some((px, w as usize, h as usize))
    }
}

/// A picture file.
fn open(path: &Path) -> windows::core::Result<Picture> { decode(&std::fs::read(path)?) }

/// The first picture in the bytes of a picture file.
pub(super) fn decode(file: &[u8]) -> windows::core::Result<Picture> {
    use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
    unsafe {
        let factory: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let stream = factory.CreateStream()?;
        stream.InitializeFromMemory(file)?;
        let frame = factory.CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand)?.GetFrame(0)?;
        let to = factory.CreateFormatConverter()?;
        to.Initialize(&frame, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
        let (mut w, mut h) = (0, 0);
        to.GetSize(&mut w, &mut h)?;
        let mut px = vec![0u8; w as usize * h as usize * 4];
        to.CopyPixels(std::ptr::null(), w * 4, &mut px)?;
        Ok((px, w as usize, h as usize))
    }
}

/// Beside its place first, so a half-written picture never shows.
pub(super) fn write(path: &Path, bgra: &[u8], side: u32) -> windows::core::Result<()> {
    use windows::Win32::Foundation::{E_FAIL, GENERIC_WRITE};
    use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
    let tmp = path.with_extension("tmp");
    unsafe {
        let factory: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let stream = factory.CreateStream()?;
        stream.InitializeFromFilename(&windows::core::HSTRING::from(tmp.as_path()), GENERIC_WRITE.0)?;
        let encoder = factory.CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null())?;
        encoder.Initialize(&stream, WICBitmapEncoderNoCache)?;
        let mut frame = None;
        encoder.CreateNewFrame(&mut frame, std::ptr::null_mut())?;
        let frame = frame.ok_or(E_FAIL)?;
        frame.Initialize(None)?;
        frame.SetSize(side, side)?;
        let mut format = GUID_WICPixelFormat32bppBGRA;
        frame.SetPixelFormat(&mut format)?;
        frame.WritePixels(side, side * 4, bgra)?;
        frame.Commit()?;
        encoder.Commit()?;
    }
    std::fs::rename(&tmp, path).map_err(|_| E_FAIL.into())
}

/// The picture of a row in the list of apps.
fn of_entry(e: &Entry) -> Option<(Vec<u8>, usize)> {
    let (dir, app) = (Path::new(&e.dir), e.store.split('!').nth(1).unwrap_or_default());
    if e.store.is_empty() {
        return sources(e, |p| Path::new(p).is_file(), win::has_icon).iter().find_map(|s| picture(s)).or_else(|| if !e.gone && own_folder(&e.dir) { of_folder(dir, &e.name) } else { None });
    }
    package(dir, app, false).or_else(|| picture(&format!(r"shell:AppsFolder\{}", e.store))).or_else(|| package(dir, app, true))
}

/// The picture of the program that a folder is there for. Only what lies in the folder itself: one below it can be another app.
fn of_folder(dir: &Path, name: &str) -> Option<(Vec<u8>, usize)> { exe::main(&exe::programs(dir, 0), name, true).and_then(|p| ico::largest(&p)) }

/// The picture of a program that no list knows, or of the folder of a Store app: its own, that of its package, or that of the program
/// it belongs to, which lies beside it or in a folder above.
fn of_program(path: &str) -> Option<(Vec<u8>, usize)> {
    let low = path.to_lowercase();
    if let Some(from) = low.find(r"\windowsapps\").map(|i| i + 13) && path.is_char_boundary(from) {
        let end = path[from..].find('\\').map_or(path.len(), |i| from + i);
        if let Some(p) = package(Path::new(&path[..end]), "", true) { return Some(p); }
    }
    ico::largest(Path::new(path)).or_else(|| {
        Path::new(path).ancestors().skip(1).take(4).take_while(|d| own_folder(&d.to_string_lossy())).find_map(|d| of_folder(d, &d.file_name()?.to_string_lossy()))
    })
}

fn none(path: &Path) -> PathBuf { path.with_extension("none") }
/// It was asked not long ago, and has none.
fn has_none(path: &Path) -> bool { none(path).metadata().and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|t| t < AGAIN)) }

/// The picture is in its file, now or since before.
fn kept(path: &Path, find: impl FnOnce() -> Option<(Vec<u8>, usize)>) -> bool {
    if path.is_file() { return true; }
    if has_none(path) { return false; }
    if find().is_some_and(|(px, side)| { let (px, side) = small(px, side); write(path, &px, side as u32).is_ok() }) { return true; }
    let _ = std::fs::write(none(path), "");
    false
}

/// A running program or a start-up entry.
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Wanted {
    /// The id of its row in the list of apps, when it has one.
    pub app: Option<String>,
    /// Its programs, the best first, or the folder of its Store package.
    pub from: Vec<String>,
}

/// What the page may ask an icon for besides the rows of the list, under a name that Life OS gave it. No path goes to the page, and none
/// comes from it.
static WANTED: Mutex<BTreeMap<String, Wanted>> = Mutex::new(BTreeMap::new());
/// True: it is new, so nobody asked for it yet.
pub fn want(id: String, w: Wanted) -> bool { WANTED.lock().unwrap_or_else(|e| e.into_inner()).insert(id, w.clone()) != Some(w) }

/// Reads these with no page that waits for them. A phone may not ask for one, and shows what is here already.
pub fn soon(ids: Vec<String>) { if !ids.is_empty() { std::thread::spawn(move || look(&ids, &rows(Duration::from_secs(600)))); } }

/// The file for the picture of a program. A program that changed gets another one.
fn program_file(path: &str) -> PathBuf {
    let changed = std::fs::metadata(path).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
    dir().join(format!("p-{}.png", hash(&format!("{path}|{changed}"))))
}

/// Its picture, when it was read before. None as long as a better source was not asked yet.
pub fn ready(w: &Wanted, all: &[Entry]) -> Option<String> {
    let row = w.app.as_ref().and_then(|id| all.iter().find(|e| e.id == *id)).map(file);
    row.into_iter().chain(w.from.iter().map(|p| program_file(p))).find(|f| !has_none(f)).filter(|f| f.is_file()).map(|f| f.to_string_lossy().into_owned())
}

/// The icons with these names. An empty answer: it has none, so the page draws a sign. No answer: nobody knows the name now.
#[tauri::command(async)]
pub fn app_icons(app: tauri::AppHandle, ids: Vec<String>) -> HashMap<String, Option<String>> {
    use tauri::Manager;
    let _ = app.asset_protocol_scope().allow_directory(dir(), true); // Activity can be the first page to show one
    look(&ids, &rows(Duration::from_secs(600)))
}

fn look(ids: &[String], all: &[Entry]) -> HashMap<String, Option<String>> {
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let _ = std::fs::create_dir_all(dir());
    let wanted = WANTED.lock().unwrap_or_else(|e| e.into_inner()).clone();
    win::shell(|| ids.iter().take(60).filter_map(|id| {
        let w = wanted.get(id);
        let row = all.iter().find(|e| e.id == *w.and_then(|w| w.app.as_ref()).unwrap_or(id));
        if row.is_none() && w.is_none() { return None; }
        let own = row.filter(|e| kept(&file(e), || of_entry(e))).map(file);
        let got = own.or_else(|| w?.from.iter().find(|p| kept(&program_file(p), || of_program(p))).map(|p| program_file(p)));
        Some((id.clone(), got.map(|f| f.to_string_lossy().into_owned())))
    }).collect()).unwrap_or_default()
}

/// Pictures of apps that went and of old versions.
pub fn tidy(all: &[Entry]) {
    let keep: std::collections::HashSet<String> = all.iter().map(name).collect();
    for f in std::fs::read_dir(dir()).into_iter().flatten().flatten() {
        let stem = f.path().file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let fresh = || f.metadata().and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|t| t < OLD));
        if !(keep.contains(&stem) || stem.starts_with("p-") && fresh()) { let _ = std::fs::remove_file(f.path()); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::installed::Open;

    #[test]
    fn a_small_icon_loses_its_empty_edge() {
        // 3 x 2 pixels in the middle of 8 x 8, half see-through: its colours were darkened by that.
        let mut px = vec![0u8; 8 * 8 * 4];
        for (x, y) in [(3, 3), (4, 3), (5, 3), (3, 4), (4, 4), (5, 4)] { px[(y * 8 + x) * 4..][..4].copy_from_slice(&[64, 32, 0, 128]); }
        let (out, side) = trim(&px, 8, 8).unwrap();
        assert_eq!((side, out.len()), (3, 36));
        assert!(out.chunks(4).filter(|p| p[3] > 0).all(|p| p == [127, 63, 0, 128]) && out.chunks(4).filter(|p| p[3] > 0).count() == 6);
        assert_eq!(trim(&[0; 64], 4, 4), None);
        // An old icon has no see-through part at all.
        assert_eq!(trim(&[9, 9, 9, 0].repeat(16), 4, 4), Some(([9, 9, 9, 255].repeat(16), 4)));
        // A small one in a black frame: the frame is empty, a black part inside it is not.
        let mut small = vec![0u8; 6 * 6 * 4];
        for (x, y) in [(2, 2), (3, 2), (4, 2), (2, 3), (4, 3), (2, 4), (3, 4), (4, 4)] { small[(y * 6 + x) * 4..][..4].copy_from_slice(&[9, 9, 9, 0]); }
        let (out, side) = trim(&small, 6, 6).unwrap();
        assert_eq!((side, out.chunks(4).filter(|p| p[3] == 255).count(), &out[4 * 4..4 * 4 + 4]), (3, 9, &[0, 0, 0, 255][..]));
        // At the edge the square reaches over it.
        let mut wide = vec![0u8; 4 * 4 * 4];
        for x in 0..4 { wide[x * 4 + 3] = 255; }
        assert_eq!(trim(&wide, 4, 4).unwrap().1, 4);
    }

    #[test]
    fn a_large_icon_gets_smaller_and_keeps_its_colours() {
        let half = |side: usize| (0..side * side).flat_map(|i| if i % side < side / 2 { [10, 20, 30, 255] } else { [0; 4] }).collect::<Vec<u8>>();
        let (px, side) = small(half(256), 256);
        assert_eq!((side, px.len(), &px[..4], &px[63 * 4..63 * 4 + 4], px[64 * 4 + 3]), (128, 128 * 128 * 4, &[10, 20, 30, 255][..], &[10, 20, 30, 255][..], 0));
        let (px, _) = small(half(200), 200); // no whole number of old points in each new one: the edge is half there, in the same colour
        assert!(px[63 * 4 + 3] == 255 && px[64 * 4 + 3] == 0 && px.chunks(4).filter(|p| p[3] > 0).all(|p| p[..3] == [10, 20, 30]));
        assert_eq!(small(half(48), 48), (half(48), 48), "a small one stays as it is");
    }

    #[test]
    fn a_thin_frame_around_a_small_icon_is_seen() {
        let paint = |side: usize, at: &dyn Fn(usize, usize) -> bool| -> Picture { ((0..side * side).flat_map(|i| if at(i % side, i / side) { [90, 90, 90, 120] } else { [0; 4] }).collect(), side, side) };
        let line = |x: usize, y: usize, n: usize| x == n || y == n || x == 127 - n || y == 127 - n;
        let mid = |x: usize, y: usize| (52..76).contains(&x) && (52..76).contains(&y);
        assert!(framed(&paint(128, &|x, y| line(x, y, 0) || mid(x, y))));
        let in_it = |x: usize, y: usize| (2..126).contains(&x) && (2..126).contains(&y);
        assert!(framed(&paint(128, &|x, y| in_it(x, y) && line(x, y, 2) || mid(x, y))), "also a little inside the edge");
        assert!(!framed(&paint(128, &mid)) && !framed(&paint(128, &|_, _| true)) && !framed(&paint(128, &|_, _| false)));
        let ring = |x: usize, y: usize| { let (x, y) = (x as i32 * 2 - 127, y as i32 * 2 - 127); (118 * 118..=127 * 127).contains(&(x * x + y * y)) };
        assert!(!framed(&paint(128, &|x, y| ring(x, y) || mid(x, y))), "a round one is the icon itself");
        assert!(!framed(&paint(128, &|x, y| line(x, y, 0) || (6..122).contains(&x) && (6..122).contains(&y))), "so is one that fills its line");
    }

    #[test]
    fn the_best_source_comes_first() {
        let e = |icon: &str, exe: &str| Entry { name: "Notes".into(), icon: icon.into(), exe: exe.into(), open: Some(Open { file: r"C:\S\Notes.lnk".into(), ..Default::default() }), ..Default::default() };
        let of = |e: &Entry| sources(e, |p| !p.contains("none"), |p| !p.contains("bare"));
        assert_eq!(of(&e(r"C:\N\n.ico", r"C:\N\n.exe")), [r"C:\N\n.ico", r"C:\N\n.exe"]);
        assert_eq!(of(&e("\"C:\\N\\n.exe\",0", r"C:\N\n.exe")), [r"C:\N\n.exe"]);
        assert_eq!(of(&e(r"C:\N\unins000.exe", r"C:\N\n.exe")), [r"C:\N\n.exe"]); // an uninstaller's picture is not the app's
        assert_eq!(of(&e(r"C:\Windows\Installer\{1}\setup.exe", r"C:\N\bare.exe")), [r"C:\Windows\Installer\{1}\setup.exe"]);
        assert!(of(&e("", r"C:\N\bare.exe")).is_empty());
        assert_eq!(of(&e("", r"C:\none\n.exe")), [r"C:\S\Notes.lnk"]);
        assert_ne!(name(&Entry { version: "1".into(), ..Default::default() }), name(&Entry { version: "2".into(), ..Default::default() }));
    }

    #[test]
    fn a_store_app_shows_its_picture_without_the_square() {
        let d = exe::tmp("logo");
        std::fs::create_dir_all(d.join("Assets")).unwrap();
        std::fs::write(d.join("AppxManifest.xml"), r#"<Package><Applications><Application Id="Tool" EntryPoint="x"><uap:VisualElements Square44x44Logo="Assets\Tool.png"/></Application><Application Id="App" EntryPoint="y"><uap:VisualElements BackgroundColor="blue" Square44x44Logo="Assets/Logo.png"/></Application></Applications></Package>"#).unwrap();
        for f in ["Logo.scale-200.png", "Logo.targetsize-24_altform-unplated.png", "Logo.targetsize-48_altform-unplated.png", "Logo.targetsize-256_altform-unplated.png", "Logo.targetsize-256.png", "LogoWide.targetsize-300_altform-unplated.png"] { std::fs::write(d.join("Assets").join(f), "x").unwrap(); }
        assert_eq!(logo(&d, "App", false).unwrap().file_name().unwrap(), "Logo.targetsize-256_altform-unplated.png");
        assert_eq!((logo(&d, "Tool", true), logo(&d, "None", true)), (None, None), "no such picture, no such app");
        // Only pictures for a square: they are the last choice.
        for f in ["Tool.png", "Tool.scale-100.png", "Tool.scale-400.png", "Tool.targetsize-16.png"] { std::fs::write(d.join("Assets").join(f), "x").unwrap(); }
        assert_eq!((logo(&d, "Tool", false), logo(&d, "", true).unwrap().file_name().unwrap().to_str()), (None, Some("Tool.scale-400.png")));
        std::fs::remove_dir_all(d).unwrap();
        assert!(one_tone(&[255, 255, 255, 255, 0, 0, 0, 0]) && one_tone(&[9, 9, 9, 200]) && !one_tone(&[255, 255, 255, 255, 200, 90, 10, 255]));
    }

    #[test]
    fn a_program_no_list_knows_has_the_icon_of_what_it_belongs_to() {
        let d = exe::tmp("belongs");
        let at = |p: &str| d.join(p).to_string_lossy().into_owned();
        let of = |p: &str| { let p = at(p); win::shell(|| of_program(&p)).unwrap() };
        ico::tests::program(&d.join(r"Studio\studio.exe"));
        exe::fake(&d.join(r"Studio\bin\x64\worker.exe"), true, 10); // the made-up ones have no icon
        exe::fake(&d.join(r"Lone\bin\lone.exe"), true, 10);
        let studio = of(r"Studio\studio.exe");
        assert!(studio.is_some());
        assert_eq!(of(r"Studio\bin\x64\worker.exe"), studio, "a helper two folders below");
        assert_eq!(of(r"Lone\bin\lone.exe"), None, "another app's icon is worse than a letter");
        // An app of the list whose entry names no program with an icon has the one in its folder.
        let e = Entry { name: "Studio".into(), dir: at("Studio"), ..Default::default() };
        assert_eq!(win::shell(|| of_entry(&e)).unwrap(), studio);
        // A Store app whose program has no icon: the picture is in the package.
        let pack = d.join(r"WindowsApps\Maker.Tool_1.0_x64__abc");
        std::fs::create_dir_all(pack.join("Assets")).unwrap();
        std::fs::write(pack.join("AppxManifest.xml"), r#"<Package><Applications><Application Id="App"><uap:VisualElements Square44x44Logo="Assets\Logo.png"/></Application></Applications></Package>"#).unwrap();
        win::shell(|| write(&pack.join(r"Assets\Logo.scale-200.png"), &[200, 90, 10, 255].repeat(16), 4).unwrap()).unwrap();
        exe::fake(&pack.join(r"app\tool.exe"), true, 10);
        for p in [r"WindowsApps\Maker.Tool_1.0_x64__abc\app\tool.exe", r"WindowsApps\Maker.Tool_1.0_x64__abc"] { assert_eq!(of(p), Some(([200, 90, 10, 255].repeat(16), 4)), "{p}"); }
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_picture_that_was_read_shows_at_once() {
        let d = exe::tmp("ready");
        let (a, b) = (d.join("a.png"), d.join("b.png"));
        assert!(!kept(&a, || None) && has_none(&a) && !kept(&a, || panic!("asked again")));
        assert!(win::shell(|| kept(&b, || Some(([1, 2, 3, 255].repeat(4), 2)))).unwrap() && kept(&b, || panic!("read twice")));
        assert_eq!(ready(&Wanted { app: Some("u:Nobody".into()), from: vec![r"C:\none\never-asked.exe".into()] }, &[]), None);
        assert!(look(&["u:Nobody".into()], &[]).is_empty(), "a name nobody knows gets no answer");
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_picture_is_written_whole() {
        let d = exe::tmp("picture");
        let f = d.join("a.png");
        win::shell(|| write(&f, &[1, 2, 3, 200].repeat(9), 3).unwrap()).unwrap();
        let raw = std::fs::read(&f).unwrap();
        assert!(raw.starts_with(b"\x89PNG") && raw.ends_with(b"IEND\xaeB`\x82"));
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 1); // no half file stays
        let (px, w, h) = win::shell(|| open(&f).unwrap()).unwrap();
        assert_eq!((w, h, px.len(), px[3]), (3, 3, 36, 200));
        assert!(px[2] <= 3, "darkened by what shows through, as Windows' own pictures are");
        std::fs::remove_dir_all(d).unwrap();
    }

    /// Reads this computer's own icons into their folder: `cargo test the_real_icons_read -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn the_real_icons_read() {
        let all = rows(Duration::ZERO);
        let t = std::time::Instant::now();
        let mut got = HashMap::new();
        for some in all.chunks(8) { got.extend(look(&some.iter().map(|e| e.id.clone()).collect::<Vec<_>>(), &all)); }
        println!("{} rows in {:?}, {} with an icon, in {}", all.len(), t.elapsed(), got.values().flatten().count(), dir().display());
        for e in all.iter().filter(|e| got.get(&e.id).is_none_or(|p| p.is_none())) { println!("  no icon: {}{}", e.name, if e.tool { " (a tool)" } else if e.gone { " (gone)" } else { "" }); }
    }
}
