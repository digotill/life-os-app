//! Photos of Wikimedia Commons: of a place for the card of a trip, and for the words in the picture picker. No key and no account.
//! A trip gets one by itself only when Wikipedia knows its name as a place, and the photo is one that Commons calls good.

use super::find::{fits, get, known_place, no_list, size, text, Hit, R};
use crate::foryou::norm;
use serde_json::Value;
use std::collections::HashSet;
use std::time::Duration;

const API: &str = "https://commons.wikimedia.org/w/api.php";
/// What Commons itself picked as good photos.
const GOOD: &str = r#" incategory:"Quality images|Featured pictures on Wikimedia Commons""#;

/// The photos of a place. The good ones with the name in their title come first, then what else Commons has.
pub(super) fn place(title: &str, _: &str) -> R<Vec<Hit>> {
    let real = known_place(title)?;
    let good = ask(&format!("intitle:\"{}\"{GOOD} filetype:bitmap filew:>1919", plain(title)), real)?;
    let more = if good.len() < 12 { ask(&words(title), false).unwrap_or_default() } else { vec![] };
    Ok(good.into_iter().chain(more).collect())
}
/// What Commons has for these words. It is never taken without a question.
pub(super) fn photos(title: &str, _: &str) -> R<Vec<Hit>> { ask(&words(title), false) }

/// For the words of the user's own in the picker. Not for a title: "Arrival" is a film here, and trains there.
pub(super) fn words_of(words: &str, kind: &str, wide: bool) -> R<Vec<Hit>> {
    if !kind.is_empty() { return Ok(vec![]); }
    Ok(photos(words, "")?.into_iter().filter(|h| named(words, &h.title) && fits(h, wide)).collect())
}
/// Its search also reads the long text of a page, so half of the words must stand in the picture's name.
fn named(words: &str, name: &str) -> bool {
    let split = |s: &str| s.split(|c: char| !c.is_alphanumeric()).map(norm).filter(|w| w.chars().count() > 2 && !["the", "and", "for", "with", "from"].contains(&w.as_str())).map(|w| w.trim_end_matches('s').to_string()).collect::<HashSet<_>>();
    let main = split(words);
    2 * main.intersection(&split(name)).count() >= main.len()
}

fn words(title: &str) -> String { format!("{} filetype:bitmap filew:>999", plain(title)) }
/// The words alone: a quote or a colon would mean something to its search.
fn plain(s: &str) -> String { s.split(|c: char| !(c.is_alphanumeric() || "'’-.".contains(c))).filter(|w| !w.is_empty() && !w.starts_with('-')).collect::<Vec<_>>().join(" ") }

fn ask(search: &str, sure: bool) -> R<Vec<Hit>> {
    let go = || get("Wikimedia Commons", 300, API, &[("action", "query"), ("format", "json"), ("formatversion", "2"), ("generator", "search"), ("gsrnamespace", "6"), ("gsrsearch", search), ("gsrlimit", "30"),
        ("prop", "imageinfo"), ("iiprop", "url|size|mime"), ("iiurlwidth", "1920")]);
    let mut v = go()?;
    // it asks to come again soon
    for wait in [1, 3] { if v["error"]["code"] == "cirrussearch-too-busy-error" { std::thread::sleep(Duration::from_secs(wait)); v = go()?; } }
    hits(&v, sure)
}
fn hits(v: &Value, sure: bool) -> R<Vec<Hit>> {
    if v.get("error").is_some() || (v.get("query").is_none() && v.get("batchcomplete").is_none()) { return Err(no_list("Wikimedia Commons")); }
    let mut pages: Vec<&Value> = v["query"]["pages"].as_array().into_iter().flatten().collect();
    pages.sort_by_key(|p| p["index"].as_u64().unwrap_or(99));
    Ok(pages.into_iter().filter_map(|p| {
        let i = &p["imageinfo"][0];
        if !matches!(i["mime"].as_str()?, "image/jpeg" | "image/png" | "image/webp") { return None; }
        // 1920 and 330 are two of the widths its server makes. A file that is smaller comes as it is.
        let full = [&i["thumburl"], &i["url"]].into_iter().map(text).find(|u| u.starts_with("https://"))?;
        let name = text(&p["title"]);
        let name = name.strip_prefix("File:").and_then(|n| n.rsplit_once('.')).map_or(name.as_str(), |n| n.0).to_string();
        Some(Hit { small: full.replace("/1920px-", "/330px-"), full, title: name, site: "commons.wikimedia.org".into(), w: size(&i["width"]), h: size(&i["height"]), sure })
    }).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Made up in the form the source writes about, not taken from it.
    const PAGE: &str = r#"{"batchcomplete":true,"query":{"pages":[
        {"pageid":2,"ns":6,"title":"File:Sampleton harbour. Dusk.jpg","index":2,"imageinfo":[{"size":9,"width":6000,"height":4000,"thumburl":"https://upload.wikimedia.org/c/thumb/a/ab/S.jpg/1920px-S.jpg","url":"https://upload.wikimedia.org/c/a/ab/S.jpg","mime":"image/jpeg"}]},
        {"pageid":1,"ns":6,"title":"File:Sampleton tram.jpg","index":1,"imageinfo":[{"width":1200,"height":1800,"url":"https://upload.wikimedia.org/c/a/ab/T.jpg","mime":"image/jpeg"}]},
        {"pageid":3,"ns":6,"title":"File:Sampleton map.svg","index":3,"imageinfo":[{"width":900,"height":900,"url":"https://upload.wikimedia.org/c/a/ab/M.svg","mime":"image/svg+xml"}]},
        {"pageid":4,"ns":6,"title":"File:Gone.jpg","index":4}]}}"#;

    #[test]
    fn commons_gives_photos_in_its_order_with_a_small_one() {
        let v: Value = serde_json::from_str(PAGE).unwrap();
        let h = hits(&v, true).unwrap();
        assert_eq!(h.iter().map(|h| (h.title.as_str(), h.w, h.h)).collect::<Vec<_>>(), [("Sampleton tram", 1200, 1800), ("Sampleton harbour. Dusk", 6000, 4000)], "no drawing and no page without a file");
        assert_eq!((h[1].full.as_str(), h[1].small.as_str()), ("https://upload.wikimedia.org/c/thumb/a/ab/S.jpg/1920px-S.jpg", "https://upload.wikimedia.org/c/thumb/a/ab/S.jpg/330px-S.jpg"));
        assert_eq!(h[0].small, h[0].full, "a small file is its own preview");
        assert!(hits(&serde_json::from_str("{}").unwrap(), true).is_err(), "no answer is not an empty one");
        assert!(hits(&serde_json::from_str(r#"{"batchcomplete":true}"#).unwrap(), true).unwrap().is_empty());
    }

    #[test]
    fn a_trip_takes_the_first_good_photo_that_lies() {
        let v: Value = serde_json::from_str(PAGE).unwrap();
        let best = |sure: bool| super::super::find::gather(vec![hits(&v, sure)], true).unwrap().best.map(|h| h.title);
        assert_eq!(best(true).as_deref(), Some("Sampleton harbour. Dusk"));
        assert_eq!(best(false), None, "a name that is no place gets no photo by itself");
    }

    #[test]
    fn half_of_the_words_stand_in_the_name() {
        for (name, yes) in [("Field of red tulips near Keukenhof", true), ("Tulip field, red", true), ("Odeon Newport", false), ("Red bus", false)] { assert_eq!(named("the red tulips field", name), yes, "{name}"); }
        assert!(words_of("Arrival", "movie", true).unwrap().is_empty());
    }

    #[test]
    fn no_sign_of_a_name_changes_the_question() {
        assert_eq!(plain("St. John's: \"old\" -town (2027)"), "St. John's old 2027");
        assert_eq!(plain("São Paulo & Rio"), "São Paulo Rio");
    }
}
