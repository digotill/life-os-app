//! Google's own ways in a Takeout. Each picture has a small file with facts beside it, and in that one stands when it was taken, in world
//! time. Finding the right one is the work here, because Google cuts names and numbers them its own way:
//!
//! | the picture | its facts |
//! |---|---|
//! | `IMG_1.jpg` | `IMG_1.jpg.json` or `IMG_1.jpg.supplemental-metadata.json` |
//! | the same, a long name | cut at 46 letters, also in the middle: `a long name.jpg.supplemental-me.json`, `a long na.json` |
//! | `IMG_1(2).jpg` | `IMG_1.jpg(2).json` or `IMG_1.jpg.supplemental-metadata(2).json` |
//! | `IMG_1-edited.jpg` | that of `IMG_1.jpg` |
//! | `IMG_1.MP4`, the film of a live photo | that of `IMG_1.HEIC` |
//!
//! A zip can hold the picture while another one holds its facts, so all zips are asked first, and what they say is kept in the waiting folder
//! for the zips that come another day. Only numbers stand there and no names.

use crate::library::thumb_key;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

const MORE: &str = ".supplemental-metadata";
/// Google writes the word in the language of the account.
const EDITED: &[&str] = &["-edited", "-bewerkt", "-bearbeitet", "-modifié", "-editado", "-ha editado", "-modificato", "-edytowane", "-redigerad", "-redigeret", "-redigert", "-muokattu", "-編集済み"];
/// Where Google cuts a name: from here to its end every shorter piece of it may be the name of the facts.
const CUT: usize = 44;

/// `a.jpg` is `a` and `.jpg`.
pub fn parts(name: &str) -> (&str, &str) { name.rfind('.').filter(|i| *i > 0).map_or((name, ""), |i| name.split_at(i)) }

/// `name(2)` is `name` and 2. A name without a number has 0.
fn number(stem: &str) -> (&str, u32) {
    let of = || -> Option<(&str, u32)> { let (base, n) = stem.strip_suffix(')')?.rsplit_once('(')?; Some((base, n.parse().ok().filter(|n| (1..1000).contains(n))?)) };
    of().filter(|x| !x.0.is_empty()).unwrap_or((stem, 0))
}

/// The name of the one that this is a changed copy of: `IMG_1` for `IMG_1-edited`. Google cuts the word too, when the name is long.
pub fn edited(stem: &str) -> Option<String> {
    let (base, n) = number(stem);
    let low = base.to_lowercase();
    let at = EDITED.iter().find_map(|w| {
        if let Some(b) = low.strip_suffix(w) { return Some(b.len()); }
        let cut = low.rfind('-').filter(|i| base.chars().count() >= CUT && low.len() - i > 2 && w.starts_with(&low[*i..]))?;
        Some(cut)
    }).filter(|at| *at > 0 && base.is_char_boundary(*at))?;
    Some(if n > 0 { format!("{}({n})", &base[..at]) } else { base[..at].to_string() })
}

/// The number of a folder and a name in there without its ending. A picture, its film and its facts have the same one.
pub fn place(folder: &str, stem: &str) -> String { thumb_key(&format!("{folder}/{stem}").to_lowercase(), 0, 0) }
/// `takeout-20260101T101010Z` for all the zips of one Takeout. Two of them, or those of two people, have the same folders and names.
pub fn series(zip: &str) -> String { let p: Vec<&str> = zip.split('-').collect(); p[..if p.len() > 2 { 2 } else { 1 }].join("-").to_lowercase() }

/// The seconds since 1970 of all pictures in the zips, by the number of the folder and the name of the file with the facts.
#[derive(Serialize, Deserialize, Default)]
pub struct Facts { named: HashMap<String, i64>, /** any with this stem, for the film of a live photo, by its `place` */ stems: HashMap<String, i64>, #[serde(skip)] fresh: bool }
/// The file with the facts `name` and the number `n`, all in small letters.
fn told(folder: &str, name: &str, n: u32) -> String { thumb_key(&format!("{folder}/{name}"), n.into(), 1) }

impl Facts {
    /// What earlier zips said.
    pub fn load(file: &Path) -> Self { std::fs::read(file).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }
    pub fn save(&mut self, file: &Path) -> std::io::Result<()> {
        if !std::mem::take(&mut self.fresh) { return Ok(()); }
        crate::notes::write_atomic(file, &serde_json::to_string(self)?).map_err(std::io::Error::other)
    }
    /// When the one with this `place` was taken.
    pub fn when(&self, place: &str) -> Option<i64> { self.stems.get(place).copied() }
    /// One file `name` of `folder` ending in `.json`. False: it says nothing of a picture, as the one of an album.
    pub fn add(&mut self, folder: &str, name: &str, text: &[u8]) -> bool {
        #[derive(Deserialize)]
        struct Time { timestamp: serde_json::Value }
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Fact { photo_taken_time: Time }
        let Ok(f) = serde_json::from_slice::<Fact>(text) else { return false };
        let Some(at) = f.photo_taken_time.timestamp.as_str().and_then(|s| s.parse::<i64>().ok()).or_else(|| f.photo_taken_time.timestamp.as_i64()) else { return false };
        let (folder, name) = (folder.to_lowercase(), name.to_lowercase());
        let (base, n) = number(name.strip_suffix(".json").unwrap_or(&name));
        let own = (2..=MORE.len()).rev().find_map(|i| base.strip_suffix(&MORE[..i])).unwrap_or(base);
        let stem = parts(own).0;
        self.stems.entry(place(&folder, &if n > 0 { format!("{stem}({n})") } else { stem.to_string() })).or_insert(at);
        self.named.insert(told(&folder, base, n), at);
        self.fresh = true;
        true
    }

    /// It has a file with facts of its own. The film of a live photo has none.
    pub fn has(&self, folder: &str, name: &str) -> bool {
        let (folder, name) = (folder.to_lowercase(), name.to_lowercase());
        let (stem, ext) = parts(&name);
        let (base, n) = number(stem);
        self.named_as(&folder, &name, 0).or_else(|| (n > 0).then(|| self.named_as(&folder, &format!("{base}{ext}"), n)).flatten()).is_some()
    }

    /// When the picture `name` of `folder` was taken, in seconds since 1970.
    pub fn of(&self, folder: &str, name: &str) -> Option<i64> {
        let (folder, name) = (folder.to_lowercase(), name.to_lowercase());
        let (stem, ext) = parts(&name);
        let (base, n) = number(stem);
        // Its whole name first: `a(1).jpg` can be the name that its owner gave it.
        let own = [(stem.to_string(), 0), (base.to_string(), n)].into_iter().take(if n > 0 { 2 } else { 1 });
        let first = edited(stem).map(|e| { let (b, n) = number(&e); (b.to_string(), n) });
        own.chain(first).find_map(|(base, n)| self.named_as(&folder, &format!("{base}{ext}"), n)).or_else(|| self.when(&place(&folder, stem)))
            .or_else(|| self.when(&place(&folder, &edited(stem)?)))
    }
    fn named_as(&self, folder: &str, name: &str, n: u32) -> Option<i64> {
        let whole = format!("{name}{MORE}");
        // From the whole name to the picture's own, then the cut ones.
        let ends = whole.char_indices().map(|x| x.0).chain([whole.len()]).filter(|i| *i >= name.len().min(CUT)).collect::<Vec<_>>();
        ends.into_iter().rev().find_map(|i| self.named.get(&told(folder, &whole[..i], n)).copied())
    }
    #[cfg(test)]
    pub fn len(&self) -> usize { self.named.len() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts(names: &[&str]) -> Facts {
        let mut f = Facts::default();
        for (i, n) in names.iter().enumerate() { assert!(f.add("Takeout/Google Photos/Photos from 2019", n, format!(r#"{{"title":"x","photoTakenTime":{{"timestamp":"{}","formatted":"x"}},"geoData":{{}}}}"#, 1000 + i).as_bytes()), "{n}"); }
        f
    }
    fn of(f: &Facts, name: &str) -> Option<i64> { f.of("Takeout/Google Photos/Photos from 2019", name).map(|t| t - 1000) }

    #[test]
    fn every_odd_name_finds_its_facts() {
        // Google cuts the name of the facts at 46 letters and that of the picture at 51 with its ending.
        let long = "a very long name of a picture that my dad typed one day.jpg"; // 59 letters
        let cut = format!("{}.jpg", &long[..47]);
        for (json, picture) in [
            ("IMG_1.jpg.json", "IMG_1.jpg"), ("IMG_1.jpg.supplemental-metadata.json", "IMG_1.jpg"), ("IMG_1.jpg.json", "IMG_1.JPG"),
            ("PXL_20230405_101112123.MOTION-02.ORIGINAL.jpg.s.json", "PXL_20230405_101112123.MOTION-02.ORIGINAL.jpg"), ("PXL_20230405_101112123.PORTRAIT.jpg.supplemen.json", "PXL_20230405_101112123.PORTRAIT.jpg"),
            (&format!("{}.json", &long[..46]), &cut), ("1a2b3c4d-5e6f-7a8b-9c0d-1e2f3a4b5c6d.jpg.supple.json", "1a2b3c4d-5e6f-7a8b-9c0d-1e2f3a4b5c6d.jpg"),
            ("IMG_1.jpg(2).json", "IMG_1(2).jpg"), ("IMG_1.jpg.supplemental-metadata(2).json", "IMG_1(2).jpg"), ("IMG_1(2).jpg.json", "IMG_1(2).jpg"),
            ("IMG_1.jpg.json", "IMG_1-edited.jpg"), ("IMG_1.jpg(3).json", "IMG_1-edited(3).jpg"), ("IMG_1.HEIC.supplemental-metadata.json", "IMG_1-bewerkt.jpg"), ("IMG_1.JPG.json", "IMG_1-BEARBEITET.JPG"),
            ("IMG_1.HEIC.json", "IMG_1.MP4"), ("IMG_1.HEIC.supplemental-metadata(1).json", "IMG_1(1).MOV"), ("IMG_1.heic.supplemental-meta.json", "IMG_1.mov"),
            ("Vakantie 2019 – strand & zee.jpg.json", "Vakantie 2019 – strand & zee.jpg"),
            ("Очень длинное имя фотограф.json", "Очень длинное имя фотографии моего отца.jpg"),
        ] { assert_eq!(of(&facts(&[json]), picture), Some(0), "{picture} has {json}"); }
        // Another picture's facts are never taken.
        for (json, picture) in [
            ("IMG_1.jpg.json", "IMG_1(1).jpg"), ("IMG_1.jpg(1).json", "IMG_1.jpg"), ("IMG_1.jpg.json", "IMG_10.jpg"), ("IMG_10.jpg.json", "IMG_1.jpg"), ("IMG_1.jpg.json", "IMG_1-edited(1).jpg"),
            ("a very long name.json", &cut), ("IMG_1.jpg.json", "-edited.jpg"), ("IMG_1.jpg.json", ""),
        ] { assert_eq!(of(&facts(&[json]), picture), None, "{picture} does not have {json}"); }
    }

    #[test]
    fn two_that_look_alike_keep_their_own() {
        let f = facts(&["IMG_1.jpg.json", "IMG_1.jpg(1).json", "IMG_1.jpg(2).json", "IMG_1(1).jpg.json"]);
        assert_eq!(["IMG_1.jpg", "IMG_1(2).jpg", "IMG_1-edited.jpg", "IMG_1-edited(2).jpg", "IMG_1(1).jpg"].map(|n| of(&f, n)), [Some(0), Some(2), Some(0), Some(2), Some(3)]);
        // The same name in another folder is another picture.
        assert_eq!(f.of("Takeout/Google Photos/Sea", "IMG_1.jpg"), None);
    }

    #[test]
    fn a_file_that_is_no_fact_says_nothing() {
        let mut f = Facts::default();
        for t in [r#"{"title":"Sea","description":"","access":"protected"}"#, r#"{"photoTakenTime":{"timestamp":"soon"}}"#, r#"{"photoTakenTime":{}}"#, "[1,2]", "", "{"] { assert!(!f.add("Sea", "metadata.json", t.as_bytes()), "{t}"); }
        assert_eq!(f.len(), 0);
        assert!(f.add("Sea", "a.jpg.json", br#"{"photoTakenTime":{"timestamp":1234}}"#) && f.of("sea", "A.jpg") == Some(1234));
    }

    #[test]
    fn an_edited_one_knows_its_first() {
        assert_eq!(["IMG_1-edited", "IMG_1-edited(2)", "IMG_1", "-edited", "a-ed", "IMG_1-modifié"].map(edited), [Some("IMG_1".into()), Some("IMG_1(2)".into()), None, None, None, Some("IMG_1".into())]);
        // Cut off in the middle of the word.
        assert_eq!(edited("a very long name of a picture that my dad ty-ed").as_deref(), Some("a very long name of a picture that my dad ty"));
    }
}
