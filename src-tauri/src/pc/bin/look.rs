//! What is in a thing of the bin, as far as Life OS can show it itself: the first part of a text, the pages of a PDF, the files in a
//! folder. It is read and never started, and no other program sees it.

use super::rules::{like_a_paper, Places};
use crate::pc::storage::places::{line, Folder};
use serde::Serialize;
use std::collections::{HashSet, VecDeque};
use std::io::Read;

/// So much of a text is shown.
const TEXT: u64 = 64 << 10;
/// So many files of a folder are named, and so many are counted at most.
const NAMED: usize = 200;
const COUNTED: usize = 20_000;
/// A larger PDF is not read into memory.
pub const PDF: u64 = 60 << 20;

#[derive(Serialize, Debug, Default, PartialEq)]
pub struct Peek {
    /// `text`, `pdf`, `folder`, `cloud`, or "" when there are only the facts.
    pub kind: &'static str,
    pub text: String,
    /// The text goes on after this.
    pub cut: bool,
    pub pages: u32,
    pub items: Vec<Item>,
    /// All files in the folder, `more` when there are even more than were counted.
    pub count: usize,
    pub more: bool,
    /// So many in it are private. They have no name here.
    pub shut: usize,
}
#[derive(Serialize, Debug, PartialEq)]
pub struct Item { pub name: String, /** the folder in the folder */ pub from: String, pub size: u64 }

/// These are read as text, as they are written: nothing in a page or a script runs.
const TEXTS: &[&str] = &[
    "txt", "md", "csv", "tsv", "json", "log", "xml", "yaml", "yml", "ini", "cfg", "conf", "toml", "srt", "vtt", "ics", "vcf", "tex", "html", "htm", "css", "js", "mjs", "ts", "tsx", "jsx", "svelte", "vue", "py", "rs", "c", "h", "cpp", "hpp", "cs", "java", "kt", "go", "rb", "php",
    "lua", "sql", "sh", "ps1", "psm1", "bat", "cmd", "reg", "url", "gitignore", "env",
];

pub fn end(name: &str) -> String { name.rsplit_once('.').map(|x| x.1.to_ascii_lowercase()).unwrap_or_default() }

/// The first part of a text file. None when it is no text after all.
fn text(b: &[u8], cut: bool) -> Option<String> {
    let wide = |b: &[u8], one: fn([u8; 2]) -> u16| String::from_utf16_lossy(&b.chunks_exact(2).map(|c| one([c[0], c[1]])).collect::<Vec<_>>());
    if let Some(b) = b.strip_prefix(&[0xff, 0xfe]) { return Some(wide(b, u16::from_le_bytes)); }
    if let Some(b) = b.strip_prefix(&[0xfe, 0xff]) { return Some(wide(b, u16::from_be_bytes)); }
    let b = b.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(b);
    if b.contains(&0) { return None; }
    match std::str::from_utf8(b) {
        Ok(s) => Some(s.into()),
        // Cut in the middle of a letter.
        Err(e) if cut && e.error_len().is_none() => Some(String::from_utf8_lossy(&b[..e.valid_up_to()]).into_owned()),
        // From an old program: each byte is a letter.
        Err(_) => Some(b.iter().map(|c| *c as char).collect()),
    }
}

/// The files in a folder, those on top first. A private one is counted and not entered.
fn folder(real: &str, was: &str, places: &Places, papers: &HashSet<u64>) -> Peek {
    let mut p = Peek { kind: "folder", ..Default::default() };
    let (mut left, mut buf) = (VecDeque::from([String::new()]), Vec::new());
    while let Some(sub) = left.pop_front() {
        let at = |base: &str| if sub.is_empty() { base.to_string() } else { format!("{base}\\{sub}") };
        let mut here = vec![];
        // A folder that Windows keeps shut is passed by.
        let _ = Folder::open(&at(real), true).and_then(|f| f.list(&mut buf, |x| here.push(x)));
        here.sort_by_cached_key(|x| x.name.to_lowercase());
        for x in here {
            if p.count + p.shut + left.len() >= COUNTED { p.more = true; return p; }
            if x.name == super::back::MARK { continue; }
            if places.private(&format!("{}\\{}", at(was), x.name)) || like_a_paper(&x.name, x.end, papers) { p.shut += 1; continue; }
            if x.folder() { if !x.link() { left.push_back(if sub.is_empty() { x.name } else { format!("{sub}\\{}", x.name) }); } continue; }
            p.count += 1;
            if p.items.len() < NAMED { p.items.push(Item { name: x.name, from: sub.replace('\\', "/"), size: x.end }); }
        }
    }
    p
}

/// Looks into one thing. `real` is where it lies now, `was` where it was.
pub fn into(real: &str, was: &str, name: &str, places: &Places, papers: &HashSet<u64>) -> Peek {
    let Some(it) = line(real) else { return Peek::default() };
    if it.link() { return Peek::default(); }
    if it.folder() { return folder(real, was, places, papers); }
    // To read it would bring it down again.
    if it.away() { return Peek { kind: "cloud", ..Default::default() }; }
    let end = end(name);
    if end == "pdf" && it.end <= PDF {
        let pages = std::fs::read(real).ok().and_then(|b| crate::documents::pdf::pages(&b).ok()).unwrap_or(0);
        return if pages > 0 { Peek { kind: "pdf", pages, ..Default::default() } } else { Peek::default() };
    }
    if !TEXTS.contains(&end.as_str()) { return Peek::default(); }
    let mut b = vec![];
    let read = std::fs::File::open(real).and_then(|f| f.take(TEXT).read_to_end(&mut b));
    let cut = it.end > TEXT;
    match read.ok().and_then(|_| text(&b, cut)) { Some(text) => Peek { kind: "text", text, cut, ..Default::default() }, None => Peek::default() }
}

#[cfg(test)]
mod tests {
    use super::super::rules::tests::places;
    use super::*;
    use std::fs;

    #[test]
    fn a_text_is_read_whatever_wrote_it() {
        assert_eq!(text("Café 🌊".as_bytes(), false).unwrap(), "Café 🌊");
        assert_eq!(text(&"Café".as_bytes()[..4], true).unwrap(), "Caf");
        assert_eq!(text(b"Caf\xe9", false).unwrap(), "Café");
        assert_eq!(text(&[0xff, 0xfe, b'H', 0, b'i', 0], false).unwrap(), "Hi");
        assert_eq!(text(&[0xfe, 0xff, 0, b'H', 0, b'i'], false).unwrap(), "Hi");
        assert_eq!(text(b"\xef\xbb\xbfHi", false).unwrap(), "Hi");
        assert_eq!(text(b"MZ\0\0", false), None);
        assert_eq!(text(b"", false).unwrap(), "");
    }

    #[test]
    fn a_folder_names_its_files_and_only_counts_the_private_ones() {
        let d = std::env::temp_dir().join(format!("life-os-wbin-look-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        for (f, t) in [("b.txt", "12"), ("2026/a.jpg", "123"), ("2026/deep/c.jpg", "1"), ("_private/secret.jpg", "1"), ("_private/more/secret2.jpg", "1"), ("2026/scan.pdf", "1234567"), (".back", "2026-12-20")] {
            fs::create_dir_all(d.join(f).parent().unwrap()).unwrap();
            fs::write(d.join(f), t).unwrap();
        }
        let real = d.to_string_lossy().into_owned();
        let p = into(&real, r"T:\Users\test\OneDrive\02_Files\Pictures\Photos", "Photos", &places(), &HashSet::from([7]));
        assert_eq!(p.items.iter().map(|i| (i.name.as_str(), i.from.as_str(), i.size)).collect::<Vec<_>>(), [("b.txt", "", 2), ("a.jpg", "2026", 3), ("c.jpg", "2026/deep", 1)]);
        assert_eq!((p.kind, p.count, p.shut, p.more), ("folder", 3, 2, false));
        assert!(!format!("{p:?}").contains("secret"));
        assert_eq!(into(&format!(r"{real}\b.txt"), r"T:\b.txt", "b.txt", &places(), &HashSet::new()).text, "12");
        // A program or a picture has no text, even when it is short, and a script is only read.
        for (name, kind) in [("a.exe", ""), ("a.jpg", ""), ("run.ps1", "text")] { fs::write(d.join(name), "x").unwrap(); assert_eq!(into(&format!(r"{real}\{name}"), "", name, &places(), &HashSet::new()).kind, kind, "{name}"); }
        assert_eq!(into(&format!(r"{real}\none.txt"), "", "none.txt", &places(), &HashSet::new()), Peek::default());
        fs::remove_dir_all(d).unwrap();
    }
}
