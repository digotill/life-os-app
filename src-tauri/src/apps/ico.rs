//! The pictures that lie in an icon file or in a program, read from the file itself. Windows is not asked for a large one: when
//! there is only a small one, it draws that in the middle of a large picture with a thin frame around it.

use super::icons::{decode, trim, Picture};
use std::path::Path;

/// More than this is no icon.
const MOST: u64 = 32 << 20;

/// The largest picture of a file, without the empty room around it. None: it has no icon, or no picture in it can be read.
pub fn largest(path: &Path) -> Option<(Vec<u8>, usize)> {
    let icon = path.extension().is_some_and(|x| x.eq_ignore_ascii_case("ico"));
    let whole = if icon { std::fs::metadata(path).ok().filter(|m| m.len() < MOST).and_then(|_| std::fs::read(path).ok())? } else { vec![] };
    best(if icon { listed(&whole).into_iter().map(<[u8]>::to_vec).collect() } else { of_program(path) })
}

/// The one with the most to see: a large picture can hold a small icon in the middle of nothing.
fn best(mut all: Vec<Vec<u8>>) -> Option<(Vec<u8>, usize)> {
    all.sort_by_key(|b| std::cmp::Reverse(measure(b)));
    let mut out: Option<(Vec<u8>, usize)> = None;
    for b in &all {
        let Some((side, _)) = measure(b) else { continue };
        if out.as_ref().is_some_and(|o| o.1 >= side as usize) { break; }
        if let Some((px, w, h)) = open(b) && let Some(new) = trim(&px, w, h) && out.as_ref().is_none_or(|o| new.1 > o.1) { out = Some(new); }
    }
    out
}

fn word(b: &[u8], at: usize) -> Option<u16> { Some(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?)) }
fn long(b: &[u8], at: usize) -> Option<u32> { Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?)) }

fn png(b: &[u8]) -> bool { b.starts_with(b"\x89PNG") }

/// How wide a picture is, and how many bits each point has. The list in the file can be wrong, so the picture itself says it.
fn measure(b: &[u8]) -> Option<(u32, u16)> {
    if png(b) { return Some((u32::from_be_bytes(b.get(16..20)?.try_into().ok()?), 32)); }
    (long(b, 0)? == 40).then_some(())?;
    Some((long(b, 4)?, word(b, 14)?))
}

/// The pictures of an icon file: a head of 6 bytes, then 16 for each one, with how long it is and where it begins.
fn listed(b: &[u8]) -> Vec<&[u8]> {
    if word(b, 0) != Some(0) || word(b, 2) != Some(1) { return vec![]; }
    (0..word(b, 4).unwrap_or(0) as usize).filter_map(|i| {
        let (len, from) = (long(b, 6 + i * 16 + 8)? as usize, long(b, 6 + i * 16 + 12)? as usize);
        b.get(from..from.checked_add(len)?)
    }).collect()
}

/// A picture as it lies in the file. One that is no PNG has no head of its own, so it gets that of an icon file with one picture.
fn open(b: &[u8]) -> Option<Picture> {
    if png(b) { return decode(b).ok(); }
    let (side, bits) = measure(b)?;
    let mut file = vec![0, 0, 1, 0, 1, 0, side as u8, side as u8, 0, 0, 1, 0];
    file.extend(bits.to_le_bytes());
    file.extend((b.len() as u32).to_le_bytes());
    file.extend(22u32.to_le_bytes());
    file.extend(b);
    decode(&file).ok()
}

/// The pictures of a program's own icon: the first one in it, as the Explorer takes it.
fn of_program(path: &Path) -> Vec<Vec<u8>> {
    use windows::Win32::Foundation::{FreeLibrary, HMODULE};
    use windows::Win32::System::LibraryLoader::*;
    use windows::Win32::UI::WindowsAndMessaging::{RT_GROUP_ICON, RT_ICON};
    use windows::core::{BOOL, HSTRING, PCWSTR};
    unsafe extern "system" fn first(from: HMODULE, _: PCWSTR, name: PCWSTR, to: isize) -> BOOL {
        unsafe { *(to as *mut Vec<u8>) = bytes(from, name, RT_GROUP_ICON); }
        false.into()
    }
    /// What lies in the program under this name.
    unsafe fn bytes(from: HMODULE, name: PCWSTR, kind: PCWSTR) -> Vec<u8> {
        unsafe {
            let at = FindResourceW(Some(from), name, kind);
            let (Ok(held), len) = (LoadResource(Some(from), at), SizeofResource(Some(from), at)) else { return vec![] };
            let data = LockResource(held) as *const u8;
            if data.is_null() || len as u64 > MOST { vec![] } else { std::slice::from_raw_parts(data, len as usize).to_vec() }
        }
    }
    unsafe {
        // Only to look into it: nothing of the program runs.
        let Ok(from) = LoadLibraryExW(&HSTRING::from(path), None, LOAD_LIBRARY_AS_DATAFILE | LOAD_LIBRARY_AS_IMAGE_RESOURCE) else { return vec![] };
        let mut group: Vec<u8> = Vec::new();
        let _ = EnumResourceNamesW(Some(from), RT_GROUP_ICON, Some(first), (&raw mut group) as isize);
        // The same head as in an icon file, then 14 bytes for each picture. The last two are its number.
        let all = (0..word(&group, 4).unwrap_or(0) as usize).filter_map(|i| word(&group, 6 + i * 14 + 12)).map(|n| bytes(from, PCWSTR(n as usize as *const u16), RT_ICON)).collect();
        let _ = FreeLibrary(from);
        all
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use super::super::{exe::tmp, icons, win};

    /// A picture as an icon file holds it, painted by `at`: blue, green, red and how much of it shows. The lowest line comes first.
    fn plain(side: usize, at: impl Fn(usize, usize) -> [u8; 4]) -> Vec<u8> {
        let mut b: Vec<u8> = [40u32, side as u32, side as u32 * 2].iter().flat_map(|n| n.to_le_bytes()).collect();
        b.extend([1, 0, 32, 0]);
        b.extend([0; 24]);
        for y in (0..side).rev() { for x in 0..side { b.extend(at(x, y)); } }
        b.extend(vec![0; side.div_ceil(32) * 4 * side]);
        b
    }

    /// An old one with 16 colours: black, red and the fourteen others, and a second picture of what is see-through.
    fn old(side: usize, red: impl Fn(usize, usize) -> bool) -> Vec<u8> {
        let mut b: Vec<u8> = [40u32, side as u32, side as u32 * 2].iter().flat_map(|n| n.to_le_bytes()).collect();
        b.extend([1, 0, 4, 0]);
        b.extend([0; 24]);
        for c in 0..16u8 { b.extend(if c == 1 { [0, 0, 255, 0] } else { [c, c, c, 0] }); }
        let lines = |b: &mut Vec<u8>, bits: usize, at: &dyn Fn(usize, usize) -> u8| for y in (0..side).rev() {
            let mut line = vec![0u8; (side * bits).div_ceil(32) * 4];
            for x in 0..side { line[x * bits / 8] |= at(x, y) << (8 - bits - x * bits % 8); }
            b.extend(line);
        };
        lines(&mut b, 4, &|x, y| red(x, y) as u8);
        lines(&mut b, 1, &|x, y| !red(x, y) as u8);
        b
    }

    fn icon_file(all: &[Vec<u8>]) -> Vec<u8> {
        let mut b = vec![0, 0, 1, 0, all.len() as u8, 0];
        let mut from = 6 + all.len() * 16;
        for p in all { b.extend([0; 8]); b.extend((p.len() as u32).to_le_bytes()); b.extend((from as u32).to_le_bytes()); from += p.len(); } // it says nothing about their size
        for p in all { b.extend(p); }
        b
    }

    /// The largest picture of a file with these in it: its side, and the colour in its corner and its middle.
    fn read(name: &str, all: &[Vec<u8>]) -> Option<(usize, [u8; 4], [u8; 4])> {
        let d = tmp(name);
        let f = d.join("a.ico");
        std::fs::write(&f, icon_file(all)).unwrap();
        let got = win::shell(|| largest(&f)).unwrap().map(|(px, side)| { let at = |n: usize| px[(n * side + n) * 4..][..4].try_into().unwrap(); (side, at(0), at(side / 2)) });
        std::fs::remove_dir_all(d).unwrap();
        got
    }

    const RED: [u8; 4] = [0, 0, 255, 255];
    const BLUE: [u8; 4] = [255, 0, 0, 255];

    #[test]
    fn an_icon_with_only_a_small_picture_fills_its_box() {
        for side in [32, 48] { assert_eq!(read("small", &[plain(side, |_, _| RED)]), Some((side, RED, RED)), "no frame and no room around {side}"); }
        assert_eq!(read("sixteen", &[old(32, |x, _| x >= 4)]).map(|g| (g.0, g.2)), Some((32, RED)), "an old one with 16 colours");
    }

    #[test]
    fn the_largest_picture_in_the_file_is_the_one() {
        let d = tmp("large-png");
        let png = |side: usize, color: [u8; 4]| { let f = d.join("p.png"); win::shell(|| icons::write(&f, &color.repeat(side * side), side as u32).unwrap()).unwrap(); std::fs::read(&f).unwrap() };
        assert_eq!(read("large", &[plain(16, |_, _| RED), png(256, BLUE), plain(48, |_, _| RED)]), Some((256, BLUE, BLUE)));
        assert_eq!(read("broken", &[plain(48, |_, _| RED), png(256, BLUE)[..60].to_vec()]), Some((48, RED, RED)), "one that is cut off does not count");
        assert_eq!(read("none", &[]), None);
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn empty_room_around_an_icon_goes() {
        let inside = |from: usize, to: usize| move |x: usize, y: usize| if (from..to).contains(&x) && (from..to).contains(&y) { RED } else { [0; 4] };
        assert_eq!(read("edges", &[plain(64, inside(14, 50))]), Some((36, RED, RED)));
        // The large picture is a small one in the middle of nothing: the next one shows more.
        let blue = |_: usize, _: usize| BLUE;
        assert_eq!(read("hollow", &[plain(128, inside(52, 76)), plain(48, blue)]), Some((48, BLUE, BLUE)));
    }

    /// A copy of a program of Windows that has no icon.
    fn bare(exe: &Path) {
        std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
        std::fs::copy(Path::new(&std::env::var("SystemRoot").unwrap()).join(r"System32\where.exe"), exe).unwrap();
    }

    /// The same as a program with a window and an icon, put into it the way an app is built: a red one of 16 and a blue one of 48.
    pub fn program(exe: &Path) {
        use windows::Win32::System::LibraryLoader::{BeginUpdateResourceW, EndUpdateResourceW, UpdateResourceW};
        use windows::Win32::UI::WindowsAndMessaging::{RT_GROUP_ICON, RT_ICON};
        use windows::core::{HSTRING, PCWSTR};
        bare(exe);
        let mut b = std::fs::read(exe).unwrap();
        let head = long(&b, 60).unwrap() as usize;
        b[head + 24 + 68] = 2; // exe.rs: `window`
        std::fs::write(exe, b).unwrap();
        let (small, big) = (plain(16, |_, _| RED), plain(48, |_, _| BLUE));
        let mut group = vec![0, 0, 1, 0, 2, 0];
        for (n, p) in [(1u16, &small), (2, &big)] { group.extend([0; 8]); group.extend((p.len() as u32).to_le_bytes()); group.extend(n.to_le_bytes()); }
        unsafe {
            let to = BeginUpdateResourceW(&HSTRING::from(exe), false).unwrap();
            for (kind, n, b) in [(RT_ICON, 1usize, &small), (RT_ICON, 2, &big), (RT_GROUP_ICON, 1, &group)] { UpdateResourceW(to, kind, PCWSTR(n as *const u16), 1033, Some(b.as_ptr().cast()), b.len() as u32).unwrap(); }
            EndUpdateResourceW(to, false).unwrap();
        }
    }

    #[test]
    fn a_program_shows_its_own_icon() {
        let d = tmp("program");
        let exe = d.join("notes.exe");
        bare(&exe);
        assert_eq!(win::shell(|| largest(&exe)).unwrap(), None, "a program without one");
        program(&exe);
        let (px, side) = win::shell(|| largest(&exe)).unwrap().unwrap();
        assert_eq!((side, &px[..4]), (48, &BLUE[..]));
        std::fs::remove_dir_all(d).unwrap();
    }
}

/// For fuzz.rs: an icon file. Windows draws the picture itself.
#[cfg(test)]
pub(super) fn shake_bytes(g: &mut crate::fuzz::Gen, b: &[u8]) { g.run("icon", || for one in listed(b).into_iter().chain([b]) { measure(one); }); }
