//! What a song says of itself: title, artist, album, number and cover, read from the first bytes of mp3, m4a, flac, ogg and wav.
//! Read only. A file is somebody else's bytes: every length is checked against what is there, and a broken one gives less, never an error.

use base64::Engine;
use std::{fs::File, io::{Read, Seek, SeekFrom}, path::Path};

/// More than this is no list of names and one picture.
const MOST: u64 = 24 << 20;
const TEXT: usize = 300;

#[derive(Default, Debug, PartialEq, Clone)]
pub struct Tags { pub title: String, pub artist: String, pub album: String, /** whose album it is, when that is said */ pub by: String, pub n: u32, pub disc: u32, pub cover: Option<Vec<u8>> }

impl Tags {
    /// One field by its plain name. The first one that says something counts, a second artist joins the first.
    fn set(&mut self, key: &str, value: &str) {
        let v = tidy(value);
        if v.is_empty() { return; }
        let at = match key {
            "title" => &mut self.title,
            "artist" => { if !self.artist.is_empty() && self.artist != v { self.artist = tidy(&format!("{}, {v}", self.artist)); return; } &mut self.artist }
            "album" => &mut self.album,
            "by" => &mut self.by,
            "n" => { if self.n == 0 { self.n = first_number(&v); } return; }
            "disc" => { if self.disc == 0 { self.disc = first_number(&v); } return; }
            _ => return,
        };
        if at.is_empty() { *at = v; }
    }
    /// The front of the album goes before any other picture.
    fn picture(&mut self, front: bool, bytes: &[u8]) { if !bytes.is_empty() && (self.cover.is_none() || front) { self.cover = Some(bytes.to_vec()); } }
}

/// One line without letters that hide or turn text.
fn tidy(s: &str) -> String {
    let s: String = s.chars().filter(|c| !matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}')).map(|c| if c.is_control() { ' ' } else { c }).collect();
    s.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(TEXT).collect()
}
/// `3/12` is 3.
fn first_number(s: &str) -> u32 { s.trim().split(|c: char| !c.is_ascii_digit()).next().and_then(|n| n.parse().ok()).filter(|n| *n < 10_000).unwrap_or(0) }

fn be(b: &[u8]) -> u64 { b.iter().take(8).fold(0, |n, x| n << 8 | u64::from(*x)) }
fn le32(b: &[u8]) -> usize { b.get(..4).map_or(usize::MAX, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize) }
fn part(b: &[u8], at: usize, len: usize) -> Option<&[u8]> { b.get(at..at.checked_add(len)?) }

/// The bytes from `at`, at most `len` of them and never more than `MOST`.
fn bytes(f: &mut (impl Read + Seek), at: u64, len: u64) -> Option<Vec<u8>> {
    if len > MOST { return None; }
    f.seek(SeekFrom::Start(at)).ok()?;
    let mut v = vec![];
    f.take(len).read_to_end(&mut v).ok()?;
    Some(v)
}

/// None when the file cannot be opened now, such as while another program holds it.
pub fn read(p: &Path) -> Option<Tags> { File::open(p).ok().map(|mut f| from(&mut f)) }

/// Known by its first bytes, not by its name.
pub fn from(f: &mut (impl Read + Seek)) -> Tags {
    let mut t = Tags::default();
    let size = f.seek(SeekFrom::End(0)).unwrap_or(0);
    let Some(head) = bytes(f, 0, 12) else { return t };
    let mut at = 0;
    if head.starts_with(b"ID3") && head.len() >= 10 {
        let len = synchsafe(&head[6..10]) + 10;
        if let Some(b) = bytes(f, 0, len) { id3(&b, &mut t); }
        at = len;
    }
    let kind = bytes(f, at, 12).unwrap_or_default();
    if kind.starts_with(b"fLaC") { flac(f, at + 4, &mut t); }
    else if kind.starts_with(b"OggS") { ogg(f, at, &mut t); }
    else if kind.starts_with(b"RIFF") && kind.get(8..12) == Some(b"WAVE") { wav(f, size, &mut t); }
    else if kind.get(4..8) == Some(b"ftyp") { mp4(f, size, &mut t); }
    if t.title.is_empty() && size > 128 && let Some(b) = bytes(f, size - 128, 128) { old(&b, &mut t); }
    t
}

// ---- mp3 ----

fn synchsafe(b: &[u8]) -> u64 { b.iter().take(4).fold(0, |n, x| n << 7 | u64::from(x & 0x7f)) }
/// Takes out the 0 that stands after each 0xFF.
fn unsync(b: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() { out.push(b[i]); i += if b[i] == 0xff && b.get(i + 1) == Some(&0) { 2 } else { 1 }; }
    out
}

/// Text after its first byte, which says how it is written. More than one value has a 0 between them.
fn words(how: u8, b: &[u8]) -> String {
    let wide = |b: &[u8], big: bool| {
        let v: Vec<u16> = b.chunks_exact(2).map(|c| if big { u16::from_be_bytes([c[0], c[1]]) } else { u16::from_le_bytes([c[0], c[1]]) }).collect();
        String::from_utf16_lossy(&v)
    };
    match how {
        1 if b.starts_with(&[0xfe, 0xff]) => wide(&b[2..], true),
        1 if b.starts_with(&[0xff, 0xfe]) => wide(&b[2..], false),
        1 => wide(b, false),
        2 => wide(b, true),
        3 => String::from_utf8_lossy(b).into_owned(),
        _ => latin(b),
    }
}
/// Old files say Latin and hold UTF-8 often enough to look.
fn latin(b: &[u8]) -> String { std::str::from_utf8(b).map_or_else(|_| b.iter().map(|c| *c as char).collect(), str::to_string) }

/// Where a text ends that has something after it, and where that starts.
fn end_of(how: u8, b: &[u8]) -> Option<(usize, usize)> {
    if how == 1 || how == 2 { b.chunks_exact(2).position(|c| c == [0, 0]).map(|i| (i * 2, i * 2 + 2)) } else { b.iter().position(|c| *c == 0).map(|i| (i, i + 1)) }
}

fn id3(b: &[u8], t: &mut Tags) {
    let (Some(ver), Some(flags)) = (b.get(3).copied(), b.get(5).copied()) else { return };
    if !(2..=4).contains(&ver) { return; }
    let body = &b[10.min(b.len())..];
    let whole = if flags & 0x80 != 0 && ver < 4 { unsync(body) } else { body.to_vec() };
    let mut at = 0;
    if flags & 0x40 != 0 && ver > 2 { at = if ver == 3 { be(part(&whole, 0, 4).unwrap_or_default()) as usize + 4 } else { synchsafe(part(&whole, 0, 4).unwrap_or_default()) as usize }; }
    let (name_len, head) = if ver == 2 { (3, 6) } else { (4, 10) };
    let named = |at: usize| part(&whole, at, name_len).is_some_and(|n| n.iter().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit()));
    while named(at) {
        let Some(h) = part(&whole, at, head) else { return };
        let mut len = match ver { 2 => be(&h[3..6]), 3 => be(&h[4..8]), _ => synchsafe(&h[4..8]) } as usize;
        // Some programs write version 4 with the numbers of version 3. The right one ends at the next name.
        let plain = be(&h[4..8.min(h.len())]) as usize;
        if ver == 4 && len != plain && !named(at + head + len) && named(at + head + plain) { len = plain; }
        let Some(mut data) = part(&whole, at + head, len) else { return };
        at += head + len;
        let more = if ver == 2 { 0 } else { h[9] };
        let (packed, locked) = match ver { 3 => (more & 0x80 != 0, more & 0x40 != 0), 4 => (more & 0x08 != 0, more & 0x04 != 0), _ => (false, false) };
        if packed || locked { continue; }
        if ver == 4 && more & 0x01 != 0 { data = data.get(4..).unwrap_or_default(); } // its length once more
        let open = if ver == 4 && (more & 0x02 != 0 || flags & 0x80 != 0) { unsync(data) } else { data.to_vec() };
        frame(&h[..name_len], &open, t);
    }
}

fn frame(name: &[u8], b: &[u8], t: &mut Tags) {
    let Some((how, rest)) = b.split_first() else { return };
    let key = match name { b"TIT2" | b"TT2" => "title", b"TPE1" | b"TP1" => "artist", b"TALB" | b"TAL" => "album", b"TPE2" | b"TP2" => "by", b"TRCK" | b"TRK" => "n", b"TPOS" | b"TPA" => "disc", b"APIC" | b"PIC" => "", _ => return };
    if !key.is_empty() {
        for v in words(*how, rest).split('\0') { t.set(key, v.trim_start_matches('\u{feff}')); }
        return;
    }
    // the kind of picture, what it shows, a word on it, then the picture
    let after = if name == b"PIC" { Some(3) } else { end_of(0, rest).map(|e| e.1) };
    let Some((front, rest)) = after.and_then(|n| rest.get(n..)).and_then(<[u8]>::split_first) else { return };
    if let Some((_, n)) = end_of(*how, rest) { t.picture(*front == 3, &rest[n..]); }
}

/// The 128 bytes at the end of an mp3 from before there was a better way.
fn old(b: &[u8], t: &mut Tags) {
    if !b.starts_with(b"TAG") { return; }
    let cut = |a: usize, z: usize| latin(b[a..z].split(|c| *c == 0).next().unwrap_or_default());
    t.set("title", &cut(3, 33));
    if t.artist.is_empty() { t.set("artist", &cut(33, 63)); }
    t.set("album", &cut(63, 93));
    if b[125] == 0 && t.n == 0 { t.n = b[126].into(); }
}

// ---- flac and ogg ----

fn flac(f: &mut (impl Read + Seek), mut at: u64, t: &mut Tags) {
    for _ in 0..200 {
        let Some(h) = bytes(f, at, 4).filter(|h| h.len() == 4) else { return };
        let len = be(&h[1..4]);
        match h[0] & 0x7f {
            4 => if let Some(b) = bytes(f, at + 4, len) { comments(&b, t); },
            6 => if let Some(b) = bytes(f, at + 4, len) { shown(&b, t); },
            _ => {}
        }
        if h[0] & 0x80 != 0 { return; }
        at += 4 + len;
    }
}

/// `TITLE=...`, as flac and ogg both write it.
fn comments(b: &[u8], t: &mut Tags) {
    let Some(mut at) = le32(b).checked_add(4) else { return };
    let many = le32(b.get(at..).unwrap_or_default()).min(4000);
    at = at.saturating_add(4);
    for _ in 0..many {
        let len = le32(b.get(at..).unwrap_or_default());
        let Some(one) = part(b, at.saturating_add(4), len) else { return };
        at += 4 + len;
        let Some(eq) = one.iter().position(|c| *c == b'=') else { continue };
        let (key, v) = (String::from_utf8_lossy(&one[..eq]).to_ascii_uppercase(), &one[eq + 1..]);
        let key = match key.as_str() {
            "TITLE" => "title", "ARTIST" => "artist", "ALBUM" => "album", "ALBUMARTIST" | "ALBUM ARTIST" => "by", "TRACKNUMBER" => "n", "DISCNUMBER" => "disc",
            "METADATA_BLOCK_PICTURE" => { if let Ok(p) = base64::engine::general_purpose::STANDARD.decode(v.trim_ascii()) { shown(&p, t); } continue; }
            _ => continue,
        };
        t.set(key, &String::from_utf8_lossy(v));
    }
}

/// A picture as flac keeps it.
fn shown(b: &[u8], t: &mut Tags) {
    let get = || {
        let front = be(part(b, 0, 4)?) == 3;
        let mut at = 4;
        for _ in 0..2 { at += 4 + be(part(b, at, 4)?) as usize; } // its type, and a word on it
        at += 16; // its size and colours
        Some((front, part(b, at + 4, be(part(b, at, 4)?) as usize)?))
    };
    if let Some((front, p)) = get() { t.picture(front, p); }
}

/// The second packet of the first stream has the names. A packet with a picture runs over many pages.
fn ogg(f: &mut (impl Read + Seek), mut at: u64, t: &mut Tags) {
    let (mut packets, mut now, mut stream) = (vec![], vec![], None);
    let mut had = 0u64;
    while packets.len() < 2 && had < MOST {
        let Some(h) = bytes(f, at, 27).filter(|h| h.len() == 27 && h.starts_with(b"OggS")) else { return };
        let Some(sizes) = bytes(f, at + 27, h[26].into()) else { return };
        let len: u64 = sizes.iter().map(|s| u64::from(*s)).sum();
        let of = *stream.get_or_insert(le32(&h[14..18]));
        if of == le32(&h[14..18]) {
            let Some(body) = bytes(f, at + 27 + sizes.len() as u64, len) else { return };
            let mut i = 0;
            for s in &sizes {
                let s = usize::from(*s);
                now.extend_from_slice(part(&body, i, s).unwrap_or_default());
                i += s;
                if s < 255 { packets.push(std::mem::take(&mut now)); }
            }
        }
        had += len + 27;
        at += 27 + sizes.len() as u64 + len;
    }
    let Some(p) = packets.get(1) else { return };
    if let Some(b) = p.strip_prefix(b"\x03vorbis").or_else(|| p.strip_prefix(b"OpusTags")) { comments(b, t); }
    else if packets[0].starts_with(b"\x7fFLAC") && p.len() > 4 { comments(&p[4..], t); }
}

// ---- m4a ----

/// The box `name` between two places: where its inside starts and ends.
fn find(f: &mut (impl Read + Seek), mut at: u64, end: u64, name: &[u8]) -> Option<(u64, u64)> {
    for _ in 0..2000 {
        if at + 8 > end { return None; }
        let h = bytes(f, at, 16).filter(|h| h.len() >= 8)?;
        let (head, len) = match be(&h[..4]) { 1 => (16, be(h.get(8..16)?)), 0 => (8, end - at), n => (8, n) };
        if len < head { return None; }
        let to = at.checked_add(len)?.min(end);
        if &h[4..8] == name { return Some((at + head, to)); }
        at = to;
    }
    None
}

fn mp4(f: &mut (impl Read + Seek), size: u64, t: &mut Tags) {
    let mut place = || {
        let (a, z) = find(f, 0, size, b"moov")?;
        let (a, z) = find(f, a, z, b"udta")?;
        let (a, z) = find(f, a, z, b"meta")?;
        let list = find(f, a + 4, z, b"ilst").or_else(|| find(f, a, z, b"ilst"))?; // four empty bytes first, but for a few programs
        bytes(f, list.0, list.1 - list.0)
    };
    let Some(b) = place() else { return };
    let boxes = |b: &[u8]| {
        let (mut at, mut out) = (0, vec![]);
        while let Some(h) = part(b, at, 8) {
            let len = be(&h[..4]) as usize;
            if len < 8 || at + len > b.len() { break; }
            out.push((at + 8, at + len));
            at += len;
        }
        out
    };
    for (a, z) in boxes(&b) {
        let name = &b[a - 4..a];
        let item = &b[a..z];
        for (x, y) in boxes(item) {
            if &item[x - 4..x] != b"data" { continue; }
            let Some(v) = item[x..y].get(8..) else { continue };
            let pair = |i: usize| part(v, i, 2).map_or(0, |n| be(n) as u32);
            match name {
                b"\xa9nam" => t.set("title", &String::from_utf8_lossy(v)),
                b"\xa9ART" => t.set("artist", &String::from_utf8_lossy(v)),
                b"\xa9alb" => t.set("album", &String::from_utf8_lossy(v)),
                b"aART" => t.set("by", &String::from_utf8_lossy(v)),
                b"trkn" => t.n = pair(2),
                b"disk" => t.disc = pair(2),
                b"covr" => t.picture(false, v),
                _ => {}
            }
        }
    }
}

// ---- wav ----

fn wav(f: &mut (impl Read + Seek), size: u64, t: &mut Tags) {
    let mut at = 12;
    for _ in 0..500 {
        let Some(h) = bytes(f, at, 8).filter(|h| h.len() == 8) else { return };
        let len = le32(&h[4..8]) as u64;
        match &h[..4] {
            b"LIST" => if let Some(b) = bytes(f, at + 8, len).filter(|b| b.starts_with(b"INFO")) {
                let mut i = 4;
                while let Some(h) = part(&b, i, 8) {
                    let n = le32(&h[4..8]);
                    let key = match &h[..4] { b"INAM" => "title", b"IART" => "artist", b"IPRD" => "album", b"ITRK" | b"IPRT" => "n", _ => "" };
                    let Some(v) = part(&b, i + 8, n) else { break };
                    t.set(key, latin(v).trim_end_matches('\0'));
                    i += 8 + n + n % 2;
                }
            },
            b"id3 " | b"ID3 " => if let Some(b) = bytes(f, at + 8, len).filter(|b| b.starts_with(b"ID3")) { id3(&b, t); },
            _ => {}
        }
        at += 8 + len + len % 2;
        if at >= size { return; }
    }
}

#[cfg(test)]
pub mod made {
    //! Small songs of no sound, made for the tests.
    pub const JPG: &[u8] = &[0xFF, 0xD8, 0xFF, 0xE0, 1, 2, 3, 0xFF, 0x00, 9];

    fn safe(n: usize) -> [u8; 4] { [(n >> 21) as u8 & 0x7f, (n >> 14) as u8 & 0x7f, (n >> 7) as u8 & 0x7f, n as u8 & 0x7f] }
    pub fn frame(ver: u8, name: &str, data: &[u8]) -> Vec<u8> {
        let len = data.len();
        let mut v = name.as_bytes().to_vec();
        match ver { 2 => v.extend(&(len as u32).to_be_bytes()[1..]), 3 => v.extend((len as u32).to_be_bytes()), _ => v.extend(safe(len)) }
        if ver > 2 { v.extend([0, 0]); }
        v.extend(data);
        v
    }
    pub fn id3(ver: u8, flags: u8, frames: &[Vec<u8>]) -> Vec<u8> {
        let mut body = frames.concat();
        body.extend([0; 20]); // the empty end that most programs leave
        [b"ID3".to_vec(), vec![ver, 0, flags], safe(body.len()).to_vec(), body, vec![0xff, 0xfb, 0x90, 0x00], vec![0; 200]].concat()
    }
    pub fn text(s: &str) -> Vec<u8> { [&[3], s.as_bytes()].concat() }
    pub fn mp3(title: &str, artist: &str, album: &str, n: &str) -> Vec<u8> {
        id3(4, 0, &[frame(4, "TIT2", &text(title)), frame(4, "TPE1", &text(artist)), frame(4, "TALB", &text(album)), frame(4, "TRCK", &text(n)), frame(4, "APIC", &[&[0][..], b"image/jpeg\0", &[3], b"\0", JPG].concat())])
    }
    pub fn comments(list: &[&str]) -> Vec<u8> {
        let mut v = [&4u32.to_le_bytes()[..], b"test", &(list.len() as u32).to_le_bytes()].concat();
        for c in list { v.extend((c.len() as u32).to_le_bytes()); v.extend(c.as_bytes()); }
        v
    }
    pub fn picture(kind: u32, b: &[u8]) -> Vec<u8> {
        [&kind.to_be_bytes()[..], &10u32.to_be_bytes(), b"image/jpeg", &2u32.to_be_bytes(), b"ok", &[0; 16], &(b.len() as u32).to_be_bytes(), b].concat()
    }
    pub fn flac(list: &[&str], pic: Option<&[u8]>) -> Vec<u8> {
        let block = |kind: u8, b: &[u8]| [&[kind][..], &(b.len() as u32).to_be_bytes()[1..], b].concat();
        [b"fLaC".to_vec(), block(0, &[0; 34]), pic.map(|p| block(6, &picture(3, p))).unwrap_or_default(), block(0x84, &comments(list)), vec![0xff, 0xf8, 0, 0]].concat()
    }
    /// Pages of at most `most` pieces, so a long packet runs on over the next page.
    pub fn ogg(packets: &[Vec<u8>], most: usize) -> Vec<u8> {
        let mut out = vec![];
        let mut pieces: Vec<Vec<u8>> = vec![];
        for p in packets { for c in p.chunks(255) { pieces.push(c.to_vec()); } if p.len() % 255 == 0 { pieces.push(vec![]); } }
        for page in pieces.chunks(most) {
            out.extend(b"OggS\0\0"); out.extend([0; 8]); out.extend(7u32.to_le_bytes()); out.extend([0; 8]); out.push(page.len() as u8);
            out.extend(page.iter().map(|p| p.len() as u8));
            for p in page { out.extend(p); }
        }
        out
    }
    pub fn boxed(name: &[u8], b: &[u8]) -> Vec<u8> { [&(b.len() as u32 + 8).to_be_bytes()[..], name, b].concat() }
    pub fn m4a(items: &[(&[u8], Vec<u8>)]) -> Vec<u8> {
        let list: Vec<u8> = items.iter().flat_map(|(n, v)| boxed(n, &boxed(b"data", &[&[0, 0, 0, 1, 0, 0, 0, 0][..], v].concat()))).collect();
        [boxed(b"ftyp", b"M4A \0\0\0\0"), boxed(b"mdat", &[7; 5000]), boxed(b"moov", &[boxed(b"mvhd", &[0; 100]), boxed(b"udta", &boxed(b"meta", &[vec![0; 4], boxed(b"hdlr", &[0; 25]), boxed(b"ilst", &list)].concat()))].concat())].concat()
    }
    pub fn wav(info: &[(&str, &str)]) -> Vec<u8> {
        let chunk = |n: &str, b: &[u8]| { let mut v = [n.as_bytes(), &(b.len() as u32).to_le_bytes(), b].concat(); if b.len() % 2 == 1 { v.push(0); } v };
        let list = info.iter().flat_map(|(k, v)| chunk(k, &[v.as_bytes(), b"\0"].concat())).collect::<Vec<u8>>();
        let body = [b"WAVE".to_vec(), chunk("fmt ", &[1, 0, 1, 0, 0x40, 0x1f, 0, 0, 0x40, 0x1f, 0, 0, 1, 0, 8, 0]), chunk("data", &[128; 801]), chunk("LIST", &[b"INFO".to_vec(), list].concat())].concat();
        chunk("RIFF", &body)
    }
}

#[cfg(test)]
mod tests {
    use super::{from, made::*, Tags};
    use base64::Engine;
    use std::io::Cursor;

    fn of(b: &[u8]) -> Tags { from(&mut Cursor::new(b)) }
    fn said(t: &Tags) -> (&str, &str, &str, &str, u32, u32) { (&t.title, &t.artist, &t.album, &t.by, t.n, t.disc) }

    #[test]
    fn an_mp3_of_each_age_is_read() {
        let t = of(&mp3("Água de março", "Ana Lima", "Harbour", "3/12"));
        assert_eq!((said(&t), t.cover.as_deref()), (("Água de março", "Ana Lima", "Harbour", "", 3, 0), Some(JPG)));
        // version 3: text in two bytes a letter, plain numbers for the lengths
        let wide = |s: &str| [vec![1, 0xff, 0xfe], s.encode_utf16().flat_map(u16::to_le_bytes).collect()].concat();
        let pic = [&[1][..], b"image/png\0", &[3, 0xff, 0xfe, b'x', 0, 0, 0], JPG].concat();
        let t = of(&id3(3, 0, &[frame(3, "TIT2", &wide("Tide ☂")), frame(3, "TXXX", &[0; 300]), frame(3, "TPE2", &wide("Many")), frame(3, "TPOS", b"\x002/2"), frame(3, "APIC", &pic)]));
        assert_eq!((said(&t), t.cover.as_deref()), (("Tide ☂", "", "", "Many", 0, 2), Some(JPG)));
        // version 2 has names of three letters
        let t = of(&id3(2, 0, &[frame(2, "TT2", b"\0Caf\xe9"), frame(2, "TRK", b"\x0007"), frame(2, "PIC", &[&b"\0JPG\0\0"[..], JPG].concat())]));
        assert_eq!((said(&t), t.cover.as_deref()), (("Café", "", "", "", 7, 0), Some(JPG)));
        // the oldest: at the very end
        let mut b = vec![0xff; 400];
        let mut tail = [b"TAG".to_vec(), vec![0; 125]].concat();
        tail[3..7].copy_from_slice(b"Song"); tail[33..36].copy_from_slice(b"Ana"); tail[126] = 9;
        b.extend(&tail);
        assert_eq!(said(&of(&b)), ("Song", "Ana", "", "", 9, 0));
    }

    #[test]
    fn odd_mp3_are_read_too() {
        // the front goes before another picture, wherever it stands
        let pic = |kind: u8, b: &[u8]| frame(4, "APIC", &[&[0][..], b"image/jpeg\0", &[kind], b"\0", b].concat());
        assert_eq!(of(&id3(4, 0, &[pic(4, b"back"), pic(3, b"front"), pic(0, b"other")])).cover.as_deref(), Some(&b"front"[..]));
        // version 4 with the lengths of version 3, as one well known player wrote it
        let long = "x".repeat(200);
        let odd = [b"TIT2".to_vec(), 201u32.to_be_bytes().to_vec(), vec![0, 0], text(&long)].concat();
        assert_eq!(said(&of(&id3(4, 0, &[odd, frame(4, "TALB", &text("After"))]))), (long.as_str(), "", "After", "", 0, 0));
        // a 0 after each 0xFF, in the whole of version 3
        let raw = frame(3, "TIT2", &[1, 0xff, 0xfe, b'O', 0, b'k', 0]);
        let sync: Vec<u8> = raw.iter().flat_map(|c| if *c == 0xff { vec![0xff, 0] } else { vec![*c] }).collect();
        assert_eq!(said(&of(&id3(3, 0x80, &[sync]))).0, "Ok");
        // two artists, a line break, and a letter that turns the text
        assert_eq!(said(&of(&id3(4, 0, &[frame(4, "TPE1", &text("Ana\0Bo\0Ana, Bo")), frame(4, "TIT2", &text("a\nb\u{202e}c"))]))), ("a bc", "Ana, Bo", "", "", 0, 0));
    }

    #[test]
    fn flac_and_ogg_are_read() {
        let names = ["TITLE=Low Tide", "artist=Ana Lima", "ARTIST=Bo Reis", "Album=Harbour", "ALBUMARTIST=Ana Lima", "TRACKNUMBER=04", "DISCNUMBER=1", "no sign", "=", "GENRE=Jazz"];
        let t = of(&flac(&names, Some(JPG)));
        assert_eq!((said(&t), t.cover.as_deref()), (("Low Tide", "Ana Lima, Bo Reis", "Harbour", "Ana Lima", 4, 1), Some(JPG)));
        let big = [JPG, &vec![5; 90_000]].concat();
        let pic = format!("METADATA_BLOCK_PICTURE={}", base64::engine::general_purpose::STANDARD.encode(picture(3, &big)));
        let list = ["TITLE=Low Tide", &pic, "TRACKNUMBER=4/9"];
        for (first, start) in [(&b"\x01vorbis"[..], &b"\x03vorbis"[..]), (b"OpusHead", b"OpusTags")] {
            let t = of(&ogg(&[first.to_vec(), [start, &comments(&list)].concat(), vec![1; 700]], 200));
            assert_eq!((said(&t), t.cover.as_ref()), (("Low Tide", "", "", "", 4, 0), Some(&big)));
        }
    }

    #[test]
    fn m4a_and_wav_are_read() {
        let t = of(&m4a(&[(b"\xa9nam", "Maré".as_bytes().to_vec()), (b"\xa9ART", b"Ana".to_vec()), (b"aART", b"Many".to_vec()), (b"\xa9alb", b"Harbour".to_vec()), (b"trkn", vec![0, 0, 0, 5, 0, 9, 0, 0]), (b"disk", vec![0, 0, 0, 2, 0, 2]), (b"covr", JPG.to_vec())]));
        assert_eq!((said(&t), t.cover.as_deref()), (("Maré", "Ana", "Harbour", "Many", 5, 2), Some(JPG)));
        assert_eq!(said(&of(&wav(&[("INAM", "Rain"), ("IART", "Ana"), ("ISFT", "x"), ("IPRD", "Field"), ("ITRK", "2")]))), ("Rain", "Ana", "Field", "", 2, 0));
    }

    /// Cut at any place, or with any byte turned round, a file gives less and never stops the app.
    #[test]
    fn a_broken_song_never_breaks_the_reader() {
        let pic = format!("METADATA_BLOCK_PICTURE={}", base64::engine::general_purpose::STANDARD.encode(picture(3, JPG)));
        let all = [mp3("A", "B", "C", "1"), id3(3, 0xc0, &[frame(3, "TIT2", b"\x01\xff\xfeA\0")]), id3(2, 0, &[frame(2, "PIC", b"\0JPG\0x")]), flac(&["TITLE=A"], Some(JPG)), ogg(&[b"\x01vorbis".to_vec(), [b"\x03vorbis".to_vec(), comments(&["TITLE=A", &pic])].concat()], 1), m4a(&[(b"\xa9nam", b"A".to_vec()), (b"trkn", vec![0])]), wav(&[("INAM", "A")])];
        for b in &all {
            for cut in 0..b.len().min(700) { let _ = of(&b[..cut]); }
            for i in 0..b.len().min(700) { for x in [0u8, 0xff, 0x7f] { let mut b = b.clone(); b[i] = x; let _ = of(&b); } }
        }
        for b in [&b""[..], b"ID3", b"fLaC", b"OggS", b"RIFF1234WAVE", b"\0\0\0\x08ftypM4A ", &[0xff; 300]] { assert_eq!(of(b).title, ""); }
    }
}
