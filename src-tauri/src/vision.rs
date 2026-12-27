//! The vision board: `vision.md`, one tile per line, and the photos in `vision\`.
//!   - Slow mornings. Strong body.         a word tile
//!   - ![Lisbon](vision/lisbon.jpg)        a photo tile
//! The word of the year comes from year\YYYY.md and is not stored here.
//! Where the pieces hang stands under `## Places`, and an older version reads past it:
//!   120 340 vision/lisbon.jpg           from the left and the top, on a board that is 1200 wide; the last line hangs in front

use crate::notes::{item, read, root, write_atomic};
use crate::plan::{add_item, file_stem, parse_year, remove_line};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fs, io::Read, path::{Path, PathBuf}, sync::Mutex, time::SystemTime};

type R<T> = Result<T, String>;

const MAX: usize = 8 * 1024 * 1024;
const START: &str = "# Vision board\n\nOne tile per line: `- Words` or `- ![caption](vision/photo.jpg)`.\n\n";
const TYPES: [(&str, &str); 5] = [("png", "image/png"), ("jpg", "image/jpeg"), ("jpeg", "image/jpeg"), ("webp", "image/webp"), ("gif", "image/gif")];

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Tile { pub line: usize, pub raw: String, pub text: String, pub photo: Option<String>, /** of a photo: its width and height as it is seen */ pub size: Option<(u32, u32)> }

/// Where a piece hangs. `what` is its words, or `vision/file.jpg` of a photo.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Place { pub x: i32, pub y: i32, pub what: String }

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Board { pub word: String, pub tiles: Vec<Tile>, pub places: Vec<Place> }

fn mime(ext: &str) -> Option<&'static str> { TYPES.iter().find(|(e, _)| *e == ext.to_lowercase()).map(|(_, m)| *m) }

/// `![caption](vision/file.jpg)` into caption and `file.jpg`.
fn photo_of(it: &str) -> Option<(String, String)> {
    let rest = it.strip_prefix("![")?;
    let (cap, tail) = rest.split_once("](")?;
    let f = tail.strip_suffix(')')?.strip_prefix("vision/")?;
    Some((cap.trim().into(), f.into()))
}

pub fn parse_tiles(text: &str) -> Vec<Tile> {
    text.lines().enumerate().filter_map(|(line, l)| {
        let it = item(l)?;
        if it.is_empty() { return None; }
        Some(match photo_of(it) {
            Some((text, f)) => Tile { line, raw: l.into(), text, photo: Some(f), size: None },
            None => Tile { line, raw: l.into(), text: it.into(), photo: None, size: None },
        })
    }).collect()
}

pub(crate) const PLACES: &str = "## Places";

/// `120 340 Slow mornings.` No list mark, so it is no tile.
pub(crate) fn place_of(line: &str) -> Option<Place> {
    let mut p = line.splitn(3, ' ');
    let (x, y, what) = (p.next()?.parse().ok()?, p.next()?.parse().ok()?, p.next()?.trim());
    (!what.is_empty()).then(|| Place { x, y, what: what.into() })
}

/// The lines under `## Places`, up to the next heading: the first one and the one after the last.
fn places_at(v: &[&str]) -> Option<(usize, usize)> {
    let i = v.iter().position(|l| l.trim_end() == PLACES)? + 1;
    Some((i, v[i..].iter().position(|l| l.starts_with("## ")).map_or(v.len(), |n| i + n)))
}

pub fn parse_places(text: &str) -> Vec<Place> {
    let v: Vec<&str> = text.lines().collect();
    places_at(&v).map_or(vec![], |(a, b)| v[a..b].iter().filter_map(|l| place_of(l)).collect())
}

/// The text with these places, in this order. Everything else stays as it is, also the place of a piece that is not named:
/// one that was removed comes back to it with Undo.
pub fn set_places(text: &str, new: &[Place]) -> String {
    let mut all: Vec<Place> = parse_places(text).into_iter().filter(|o| !new.iter().any(|n| n.what == o.what)).collect();
    all.extend(new.iter().filter_map(|p| {
        let what = p.what.lines().next().unwrap_or("").trim();
        (!what.is_empty()).then(|| Place { x: p.x.clamp(-400, 1600), y: p.y.clamp(-400, 99_999), what: what.into() })
    }));
    let said = all.iter().map(|p| format!("{} {} {}", p.x, p.y, p.what));
    let v: Vec<&str> = text.lines().collect();
    let mut out: Vec<String> = vec![];
    match places_at(&v) {
        Some((a, b)) => {
            let gap = usize::from(a < b && v[a].trim().is_empty());
            out.extend(v[..a + gap].iter().map(|l| l.to_string()));
            out.extend(said);
            out.extend(v[a + gap..b].iter().filter(|l| place_of(l).is_none()).chain(&v[b..]).map(|l| l.to_string()));
        }
        None => {
            out.extend(v.iter().map(|l| l.to_string()));
            while out.last().is_some_and(|l| l.trim().is_empty()) { out.pop(); }
            out.extend([String::new(), PLACES.into(), String::new()]);
            out.extend(said);
        }
    }
    out.join("\n") + "\n"
}

/// How a phone was held, 1 to 8, from the EXIF part of a JPEG. From 5 on the picture lies on its side in the file.
fn held(b: &[u8]) -> Option<u16> {
    let at = b.windows(6).take(4096).position(|w| w == b"Exif\0\0")? + 6;
    let t = &b[at..];
    let big = t.starts_with(b"MM");
    let two = |i: usize| t.get(i..i + 2).map(|x| if big { u16::from_be_bytes([x[0], x[1]]) } else { u16::from_le_bytes([x[0], x[1]]) });
    let four = |i: usize| t.get(i..i + 4).map(|x| if big { u32::from_be_bytes([x[0], x[1], x[2], x[3]]) } else { u32::from_le_bytes([x[0], x[1], x[2], x[3]]) } as usize);
    let dir = four(4)?;
    (0..usize::from(two(dir)?)).map(|i| dir + 2 + i * 12).find(|&i| two(i) == Some(0x0112)).and_then(|i| two(i + 8))
}

/// Width and height as the picture is seen, from the first bytes of the file. So its paper has its shape before it is read.
fn size_of(b: &[u8]) -> Option<(u32, u32)> {
    let le = |i: usize, n: usize| b.get(i..i + n).map(|x| x.iter().rev().fold(0u32, |a, v| a << 8 | u32::from(*v)));
    let be = |i: usize| b.get(i..i + 4).map(|x| u32::from_be_bytes([x[0], x[1], x[2], x[3]]));
    let (w, h) = if b.starts_with(b"\x89PNG") { (be(16)?, be(20)?) }
        else if b.starts_with(b"GIF8") { (le(6, 2)?, le(8, 2)?) }
        else if b.starts_with(b"\xFF\xD8") { let (w, h) = crate::photos::jpeg_size(b)?; if held(b).is_some_and(|o| (5..=8).contains(&o)) { (h, w) } else { (w, h) } }
        else {
            match b.get(12..16)? {
                b"VP8X" => (le(24, 3)? + 1, le(27, 3)? + 1),
                b"VP8L" => { let v = le(21, 4)?; ((v & 0x3FFF) + 1, (v >> 14 & 0x3FFF) + 1) }
                b"VP8 " => (le(26, 2)? & 0x3FFF, le(28, 2)? & 0x3FFF),
                _ => return None,
            }
        };
    (w > 0 && h > 0).then_some((w, h))
}

/// The sizes that were read once, until their file changes: the board is asked for on three pages.
static SIZES: Mutex<Option<HashMap<PathBuf, (SystemTime, Option<(u32, u32)>)>>> = Mutex::new(None);

fn size_in(dir: &Path, file: &str) -> Option<(u32, u32)> {
    if file.contains(['/', '\\', ':']) || file.starts_with('.') { return None; }
    let p = dir.join("vision").join(file);
    let at = fs::metadata(&p).and_then(|m| m.modified()).ok()?;
    let mut known = SIZES.lock().unwrap_or_else(|e| e.into_inner());
    let known = known.get_or_insert_default();
    if let Some((was, size)) = known.get(&p) && *was == at { return *size; }
    let mut b = vec![];
    fs::File::open(&p).ok()?.take(1 << 20).read_to_end(&mut b).ok()?;
    let size = size_of(&b);
    known.insert(p, (at, size));
    size
}

pub fn board_in(dir: &Path, word: String) -> R<Board> {
    let text = read(&dir.join("vision.md"))?;
    let mut tiles = parse_tiles(&text);
    for t in &mut tiles { t.size = t.photo.as_deref().and_then(|f| size_in(dir, f)); }
    Ok(Board { word, tiles, places: parse_places(&text) })
}

pub fn save_places_in(dir: &Path, places: &[Place]) -> R<()> {
    let p = dir.join("vision.md");
    let was = read(&p)?;
    let now = set_places(if was.trim().is_empty() { START } else { &was }, places);
    if now == was { Ok(()) } else { write_atomic(&p, &now) }
}

/// A photo file name from a typed one: safe stem, known extension only.
pub fn photo_name(name: &str) -> R<String> {
    let (stem, ext) = name.rsplit_once('.').ok_or("The photo needs a file name ending .png, .jpg, .webp or .gif")?;
    let ext = ext.to_lowercase();
    mime(&ext).ok_or("Only png, jpg, webp and gif photos work")?;
    let stem: String = file_stem(stem).chars().filter(|c| !"[]()".contains(*c)).collect();
    Ok(format!("{}.{ext}", if stem.trim().is_empty() { "photo" } else { stem.trim() }))
}

/// Copies the bytes into `vision\` under a free name and appends the tile line. Returns the stored name.
pub fn add_photo_in(dir: &Path, name: &str, caption: &str, b64: &str) -> R<String> {
    let got = store_photo(dir, "vision", name, b64)?;
    let cap: String = caption.split_whitespace().collect::<Vec<_>>().join(" ").chars().filter(|c| !"[]()".contains(*c)).collect();
    add_tile_in(dir, &format!("![{cap}](vision/{got})"))?;
    Ok(got)
}

/// Saves the bytes in `dir\folder` under a free name. Returns the stored name. The closet shares it.
pub(crate) fn store_photo(dir: &Path, folder: &str, name: &str, b64: &str) -> R<String> {
    let name = photo_name(name)?;
    if b64.len() > MAX * 4 / 3 + 8 { return Err("That photo is over 8 MB".into()); }
    let bytes = STANDARD.decode(b64.trim()).map_err(|_| "The photo did not come through".to_string())?;
    if bytes.is_empty() || bytes.len() > MAX { return Err("A photo must be between 1 byte and 8 MB".into()); }
    let (stem, ext) = name.rsplit_once('.').unwrap_or((&name, ""));
    let folder = dir.join(folder);
    fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let (mut got, mut n) = (name.clone(), 1);
    while folder.join(&got).exists() { n += 1; got = format!("{stem} {n}.{ext}"); }
    fs::write(folder.join(&got), bytes).map_err(|e| e.to_string())?;
    Ok(got)
}

pub fn add_tile_in(dir: &Path, text: &str) -> R<()> {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.is_empty() { return Err("Nothing to save".into()); }
    if text.starts_with("![") && photo_of(&text).is_none() { return Err("Words cannot start with ![".into()); }
    let p = dir.join("vision.md");
    let mut t = read(&p)?;
    if t.trim().is_empty() { t = START.into(); }
    // The first piece goes over the places, not under them.
    let at = if parse_tiles(&t).is_empty() { t.find(&format!("\n{PLACES}")).map_or(t.len(), |i| i + 1) } else { t.len() };
    let (tiles, places) = t.split_at(at);
    write_atomic(&p, &format!("{}{}{places}", add_item(tiles, &format!("- {text}"), true), if places.is_empty() { "" } else { "\n" }))
}

/// A photo as a data URL, for a tile. `file` is the name after `vision/`, never a path.
pub fn photo_url_in(dir: &Path, file: &str) -> R<String> { photo_data_in(dir, "vision", file) }

pub(crate) fn photo_data_in(dir: &Path, folder: &str, file: &str) -> R<String> {
    if file.is_empty() || file.contains(['/', '\\', ':']) || file.starts_with('.') { return Err(format!("Unknown photo: {file}")); }
    let m = file.rsplit_once('.').and_then(|(_, e)| mime(e)).ok_or("Unknown photo type")?;
    let p = dir.join(folder).join(file);
    if fs::metadata(&p).map_err(|_| format!("Missing photo: {file}"))?.len() > MAX as u64 { return Err("That photo is over 8 MB".into()); }
    Ok(format!("data:{m};base64,{}", STANDARD.encode(fs::read(&p).map_err(|e| e.to_string())?)))
}

#[tauri::command(async)]
pub fn vision_board() -> R<Board> {
    let y = chrono::Local::now().format("%Y").to_string();
    let word = parse_year(&read(&root().join("year").join(format!("{y}.md")))?).word;
    board_in(&root(), word)
}

#[tauri::command(async)]
pub fn vision_add_words(text: String) -> R<()> { let _saving = crate::notes::saving(); add_tile_in(&root(), &text) }

#[tauri::command(async)]
pub fn vision_add_photo(name: String, caption: String, data: String) -> R<String> { let _saving = crate::notes::saving(); add_photo_in(&root(), &name, &caption, &data) }

/// A photo the board cannot take as it is (HEIC, TIFF, over 8 MB) goes in as the full size JPEG the photo viewer also uses.
fn needs_jpeg(name: &str, len: u64) -> bool { photo_name(name).is_err() || len > MAX as u64 }

/// Copies one of the Life OS photos onto the board. The photos check keeps it inside Photos and out of `_private`.
#[tauri::command(async)]
pub fn vision_add_from_photos(path: String, key: String) -> R<String> {
    let src = crate::photos::library_files(std::slice::from_ref(&path))?.remove(0);
    let mut name = src.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let mut from = src.clone();
    if needs_jpeg(&name, fs::metadata(&src).map_err(|e| e.to_string())?.len()) {
        from = crate::photos::photo_preview(path, key, true)?.path.into();
        name = format!("{}.jpg", src.file_stem().unwrap_or_default().to_string_lossy());
    }
    let b64 = STANDARD.encode(fs::read(&from).map_err(|e| e.to_string())?);
    let _saving = crate::notes::saving();
    add_photo_in(&root(), &name, "", &b64)
}

#[tauri::command(async)]
pub fn vision_photo(file: String) -> R<String> { photo_url_in(&root(), &file) }

#[tauri::command(async)]
pub fn vision_remove(line: usize, raw: String) -> R<String> {
    let _saving = crate::notes::saving();
    let p = root().join("vision.md");
    crate::recycle::cut(&p, "deleted in Life OS vision board", || write_atomic(&p, &remove_line(&read(&p)?, line, &raw)?))
}

/// Keeps where the pieces hang, from the one at the back to the one in front.
#[tauri::command(async)]
pub fn vision_places(places: Vec<Place>) -> R<()> { let _saving = crate::notes::saving(); save_places_in(&root(), &places) }

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("life-os-vision-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn tiles_parse() {
        let t = "# Vision\n\nintro\n\n- Slow mornings. Strong body.\n- ![Lisbon](vision/lisbon.jpg)\n* A home (2027)\n-\n- ![bad](elsewhere/x.png)\n";
        let v = parse_tiles(t);
        assert_eq!(v.len(), 4);
        assert_eq!(v[1].photo.as_deref(), Some("lisbon.jpg"));
        assert_eq!(v[1].text, "Lisbon");
        assert_eq!(v[2].text, "A home (2027)");
        assert_eq!(v[3].photo, None); // a photo line outside vision\ stays as text
    }

    #[test]
    fn what_goes_in_as_a_jpeg() {
        assert!(!needs_jpeg("a.JPG", 10) && !needs_jpeg("b.png", MAX as u64));
        assert!(needs_jpeg("c.HEIC", 10) && needs_jpeg("d.jpg", MAX as u64 + 1));
    }

    #[test]
    fn photo_names_are_safe() {
        assert_eq!(photo_name("My Trip.JPG").unwrap(), "My Trip.jpg");
        assert_eq!(photo_name("..\\..\\evil.png").unwrap(), "evil.png");
        assert_eq!(photo_name("a:b[1](x).webp").unwrap(), "ab1x.webp");
        assert_eq!(photo_name(".png").unwrap(), "photo.png");
        assert!(photo_name("run.exe").is_err());
        assert!(photo_name("noext").is_err());
        assert!(photo_name("x.svg").is_err());
    }

    #[test]
    fn add_photo_and_read_back() {
        let d = tmp("photo");
        std::fs::write(d.join("vision.md"), "# Vision board\n\n- Calm words\n\nMy note.\n").unwrap();
        let b64 = STANDARD.encode([1u8, 2, 3]);
        assert_eq!(add_photo_in(&d, "a/b.png", "Sea (blue)", &b64).unwrap(), "ab.png");
        assert_eq!(add_photo_in(&d, "ab.png", "", &b64).unwrap(), "ab 2.png");
        let t = fs::read_to_string(d.join("vision.md")).unwrap();
        assert!(t.contains("- Calm words\n- ![Sea blue](vision/ab.png)\n- ![](vision/ab 2.png)\n\nMy note.\n"), "{t}");
        assert!(photo_url_in(&d, "ab.png").unwrap().starts_with("data:image/png;base64,AQID"));
        for bad in ["../vision.md", "..\\x.png", "C:x.png", ".hidden.png", "", "vision.md"] { assert!(photo_url_in(&d, bad).is_err(), "{bad}"); }
        // Nor from the Closet, whose lines are typed by hand too: a hidden photo is no picture of a coat.
        for bad in [r"..\..\..\02_Files\Pictures\Photos\_private\2024\2024-03\a.jpg", "_private/a.jpg", r"C:\Photos\_private\a.jpg"] { assert!(photo_data_in(&d, "closet", bad).unwrap_err().starts_with("Unknown photo"), "{bad}"); }
        assert!(add_photo_in(&d, "x.png", "", "!!!").is_err());
        assert!(add_photo_in(&d, "x.png", "", &STANDARD.encode(vec![0u8; MAX + 1])).is_err());
        assert!(!d.join("vision").join("x.png").exists());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn words_added_and_removed_keep_hand_edits() {
        let d = tmp("words");
        add_tile_in(&d, "  Slow   mornings ").unwrap();
        assert!(add_tile_in(&d, "![x](y)").is_err());
        assert!(add_tile_in(&d, "  ").is_err());
        let p = d.join("vision.md");
        let t = fs::read_to_string(&p).unwrap();
        assert!(t.ends_with("- Slow mornings\n"), "{t}");
        let tile = &parse_tiles(&t)[0];
        write_atomic(&p, &remove_line(&t, tile.line, &tile.raw).unwrap()).unwrap();
        assert_eq!(parse_tiles(&fs::read_to_string(&p).unwrap()).len(), 0);
        let _ = fs::remove_dir_all(&d);
    }

    fn at(x: i32, y: i32, what: &str) -> Place { Place { x, y, what: what.into() } }

    #[test]
    fn places_stand_apart_and_an_old_file_reads_as_before() {
        let old = "# Vision board\n\nMy intro.\n\n- Slow mornings. Strong body.\n- ![Lisbon](vision/lisbon.jpg)\n\n## Why\n\n12 34 is no place here.\n";
        assert!(parse_places(old).is_empty());
        let new = set_places(old, &[at(40, 60, "vision/lisbon.jpg"), at(400, 20, "Slow mornings. Strong body.")]);
        assert!(new.starts_with(old), "his own lines, byte for byte: {new}");
        assert_eq!(parse_places(&new), [at(40, 60, "vision/lisbon.jpg"), at(400, 20, "Slow mornings. Strong body.")]);
        let bare = |t: &str| parse_tiles(t).into_iter().map(|t| (t.line, t.raw)).collect::<Vec<_>>();
        assert_eq!(bare(&new), bare(old), "no place is a tile");
        assert_eq!(set_places(&new, &parse_places(&new)), new, "the same places change nothing");
    }

    #[test]
    fn one_place_changes_and_the_others_and_his_lines_stay() {
        let t = "- a\n- b\n\n## Places\n\n10 20 a\n30 40 b\nI moved b on Sunday.\n50 60 gone\n\n## More\n\n70 80 a\n";
        let new = set_places(t, &[at(-9999, 7, "a")]);
        assert_eq!(parse_places(&new), [at(30, 40, "b"), at(50, 60, "gone"), at(-400, 7, "a")], "the last one hangs in front");
        assert!(new.contains("I moved b on Sunday.\n") && new.ends_with("\n## More\n\n70 80 a\n"), "{new}");
    }

    #[test]
    fn words_that_look_like_something_else_keep_their_place() {
        for w in ["120 340 steps", "a: b", "a \u{b7} b", "- 3 4 x", "![x](y)", "\u{1f600}", "caf\u{e9}", "## Places", "last every photo", &"long ".repeat(60).trim().to_string()] {
            let new = set_places("- x\n", &[at(1, 2, w)]);
            assert_eq!(parse_places(&new), [at(1, 2, w)], "{w}");
            assert_eq!(parse_tiles(&new).len(), 1, "{w}");
        }
        assert_eq!(parse_places(&set_places("- x\n", &[at(1, 2, " "), at(3, 4, "x\n- y")])), [at(3, 4, "x")]);
        // Two pieces with the same words: each keeps a place.
        assert_eq!(parse_places(&set_places("- x\n- x\n", &[at(1, 2, "x"), at(3, 4, "x")])).len(), 2);
    }

    #[test]
    fn places_and_pieces_live_in_one_file() {
        let d = tmp("places");
        save_places_in(&d, &[at(5, 6, "word of the year")]).unwrap();
        add_tile_in(&d, "Calm").unwrap();
        add_tile_in(&d, "Sea").unwrap();
        let p = d.join("vision.md");
        let t = fs::read_to_string(&p).unwrap();
        assert!(t.find("- Calm\n- Sea\n").unwrap() < t.find("\n## Places\n").unwrap(), "{t}");
        let b = board_in(&d, "Calm".into()).unwrap();
        assert_eq!((b.tiles.len(), b.places), (2, vec![at(5, 6, "word of the year")]));
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_photo_says_its_shape_before_it_is_read() {
        let jpeg = |exif: &[u8]| [&[0xFF, 0xD8][..], exif, &[0xFF, 0xC0, 0, 11, 8, 0, 200, 1, 44, 1, 1, 0x11, 0, 0, 0]].concat();
        assert_eq!(size_of(&jpeg(&[])), Some((300, 200)));
        let turned = |o: u8| [&[0xFF, 0xE1, 0, 34][..], b"Exif\0\0MM\0*\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0", &[o], b"\0\0\0\0\0\0"].concat();
        assert_eq!(size_of(&jpeg(&turned(6))), Some((200, 300)), "a phone that was held upright");
        assert_eq!(size_of(&jpeg(&turned(3))), Some((300, 200)));
        assert_eq!(size_of(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\x01\x2c\0\0\0\xc8"), Some((300, 200)));
        assert_eq!(size_of(b"GIF89a\x2c\x01\xc8\0"), Some((300, 200)));
        assert_eq!(size_of(b"RIFF\0\0\0\0WEBPVP8X\0\0\0\0\0\0\0\0\x2b\x01\0\xc7\0\0"), Some((300, 200)));
        for bad in [&b""[..], b"\xFF\xD8", b"\x89PNG", b"RIFF\0\0\0\0WEBP", &[0; 40]] { assert_eq!(size_of(bad), None); }
        let d = tmp("size");
        add_photo_in(&d, "a.gif", "", &STANDARD.encode(b"GIF89a\x2c\x01\xc8\0")).unwrap();
        assert_eq!(board_in(&d, String::new()).unwrap().tiles[0].size, Some((300, 200)));
        assert_eq!((size_in(&d, "../vision.md"), size_in(&d, "none.jpg")), (None, None));
        let _ = fs::remove_dir_all(&d);
    }
}
