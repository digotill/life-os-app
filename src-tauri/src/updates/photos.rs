//! A photo for a story whose source has none, or that tells of deaths, war or crime: the place it happened in (`happened.rs`), else its topic, from a list picked by hand (`photos.txt`).
//! It does not show the event, so the page says what it shows, who made it and under which licence. All of them stand on Wikimedia Commons;
//! one question for a list of stories gives their addresses, and nothing of a story goes out with it.

use super::{countries, happened};
use super::net::{self, get, json, link, plain, with, R};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

/// What the page says under a photo that is not of the story itself.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Photo { pub what: String, pub by: String, pub licence: String, pub url: String }

/// A photo of the list: its file, what it shows, and the towns it is of.
struct Shot { file: &'static str, what: &'static str, towns: Vec<&'static str> }
/// A place or a topic with its photos. `words`: the names of a country and its towns, the country first; `people`: "Russian", "Putin".
pub struct Set { pub place: bool, id: &'static str, pub words: Vec<&'static str>, pub people: Vec<&'static str>, shots: Vec<Shot> }

pub static SETS: LazyLock<Vec<Set>> = LazyLock::new(|| {
    let list = |s: Option<&'static str>| s.unwrap_or_default().split(';').filter(|w| !w.is_empty()).collect::<Vec<_>>();
    let mut out: Vec<Set> = vec![];
    for l in include_str!("photos.txt").lines().filter(|l| !l.starts_with(';') && !l.is_empty()) {
        let mut p = l.split('|');
        let a = p.next().unwrap_or_default();
        match a.strip_prefix('#').map(|id| (true, id)).or_else(|| a.strip_prefix('=').map(|id| (false, id))) {
            Some((place, id)) => out.push(Set { place, id, words: list(p.next()), people: list(p.next()), shots: vec![] }),
            None => if let Some(s) = out.last_mut() { s.shots.push(Shot { file: a, what: p.next().unwrap_or_default(), towns: list(p.next()) }); }
        }
    }
    out
});

/// The photos that fit a story, the best guess first: `n` says which one of a set begins, so a story keeps its photo and the next one has another.
/// `about`: its texts, the line first. `sad`: deaths, war or crime. Then only the right country counts, and no town where it did not happen;
/// without a sure place it is a calm photo.
pub fn fitting(part: &str, topic: &str, about: &[&str], sad: bool, n: usize) -> Vec<(&'static str, &'static str)> {
    let set = |place: bool, id: &str| SETS.iter().find(|s| s.place == place && s.id == id);
    let home = countries::part(part).and_then(|c| set(true, c.id));
    let there = happened::of(about);
    let place = match (home, there) {
        // the news of a country is from there, but for a story that says outright that it is not
        (Some(h), Some((s, p))) if s.id != h.id => if p >= happened::SURE || (sad && p >= happened::NAMED) { Some(s) } else { Some(h) },
        (Some(h), _) => Some(h),
        (None, Some((s, p))) => Some(s).filter(|_| !sad || p >= happened::NAMED),
        (None, None) => None,
    };
    let own = set(false, super::topics::topic(part).map_or(part, |t| t.photos)).filter(|_| !sad);
    let turned = |l: Vec<&'static Shot>| { let k = l.len(); (0..k).map(move |i| l[(i + n) % k]).collect::<Vec<_>>() };
    let mut out: Vec<&'static Shot> = vec![];
    if let Some(s) = place.filter(|_| own.is_none()) {
        let (here, else_): (Vec<_>, Vec<_>) = s.shots.iter().partition(|x| !x.towns.is_empty() && happened::town(about, &x.towns));
        let (land, towns): (Vec<_>, Vec<_>) = else_.into_iter().partition(|x| x.towns.is_empty());
        out.extend(turned(here));
        if sad { out.extend(turned(land)); } else { out.extend(turned(land.into_iter().chain(towns).collect())); }
    }
    for s in [own, set(false, topic).filter(|_| !sad && own.is_none()), set(false, "calm")].into_iter().flatten() { out.extend(turned(s.shots.iter().collect())); }
    out.into_iter().map(|x| (x.file, x.what)).collect()
}

/// The addresses and makers of these photos, by their names. One that is gone, or too small or too narrow for the page, is not among them.
pub fn ask(files: &BTreeSet<&str>) -> R<BTreeMap<String, (String, Photo)>> {
    let mut out = BTreeMap::new();
    for some in files.iter().copied().collect::<Vec<_>>().chunks(50) {
        let names = some.iter().map(|f| format!("File:{f}")).collect::<Vec<_>>().join("|");
        out.extend(read(&json(&get("photos.json", &with("https://commons.wikimedia.org/w/api.php", &[("action", "query"), ("prop", "imageinfo"), ("iiprop", "url|size|extmetadata"), ("iiextmetadatafilter", "Artist|LicenseShortName"),
            ("iiurlwidth", "1280"), ("titles", &names), ("format", "json"), ("formatversion", "2")]), 4)?)?));
    }
    Ok(out)
}

fn read(v: &Value) -> BTreeMap<String, (String, Photo)> {
    v["query"]["pages"].as_array().into_iter().flatten().filter_map(|p| {
        let i = &p["imageinfo"][0];
        let (w, h) = (i["width"].as_f64()?, i["height"].as_f64()?);
        if w < 800.0 || !(0.7..=2.7).contains(&(w / h)) { return None; }
        let site = |v: &Value| v.as_str().and_then(link).filter(|u| net::host(u).ends_with("wikimedia.org"));
        let said = |k: &str, max: usize| plain(i["extmetadata"][k]["value"].as_str().unwrap_or_default(), max);
        Some((p["title"].as_str()?.strip_prefix("File:")?.to_string(), (site(&i["thumburl"]).or_else(|| site(&i["url"]))?, Photo { what: String::new(), by: said("Artist", 60), licence: said("LicenseShortName", 40), url: site(&i["descriptionurl"])? })))
    }).collect()
}

#[cfg(test)]
pub fn all() -> BTreeSet<&'static str> { SETS.iter().flat_map(|s| s.shots.iter().map(|f| f.file)).collect() }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_country_topic_and_kind_of_news_has_photos() {
        for c in &countries::ALL { assert!(fitting(c.part, "", &[], false, 0).len() >= 4 + 6, "{}", c.id); }
        for t in super::super::topics::TOPICS.iter().map(|t| t.photos).filter(|t| !t.is_empty()).chain(["ai"]) { assert!(SETS.iter().any(|s| !s.place && s.id == t && s.shots.len() >= 2), "{t}"); }
        for t in super::super::world::TOPICS.iter().filter(|t| !["War", "Disasters", "Crime and courts"].contains(t)) { assert!(SETS.iter().any(|s| !s.place && s.id == *t), "{t}"); }
        let mut names = BTreeSet::new();
        for s in SETS.iter() {
            assert!((s.place || !s.shots.is_empty()) && (!s.place || !s.words.is_empty()) && (s.id != "other" || s.shots.is_empty()), "{}", s.id);
            for w in s.words.iter().chain(&s.people) { assert!(names.insert(w) && *w == w.to_lowercase(), "{w} stands twice, or large"); }
            for x in &s.shots {
                assert!(!x.what.is_empty() && x.what.len() < 60 && x.file.rsplit_once('.').is_some_and(|e| ["jpg", "jpeg"].contains(&e.1.to_lowercase().as_str())) && !x.file.contains('_'), "{}", x.file);
                assert!(x.towns.iter().all(|t| s.words.contains(t)), "{} is of a town that its country does not have", x.file);
            }
        }
    }

    /// The id of the place that the texts tell of.
    fn at(about: &[&str]) -> &'static str { happened::of(about).map_or("", |s| if s.0.id == "other" { s.0.words[0] } else { s.0.id }) }

    #[test]
    fn a_story_is_where_it_happened_and_not_who_did_it() {
        for (line, id) in [
            ("Five people are killed by Russian attacks in Ukraine.", "ukraine"),
            ("Five people are killed from renewed Russian attacks across the Ukrainian cities of Kyiv and Sloviansk, after a United States-mediated ceasefire.", "ukraine"),
            ("An Israeli air strike just south of Beirut kills a commander.", "lebanon"),
            ("Russia Hammers Kyiv After Christmas Cease-Fire Ends", "ukraine"),
            ("Israel pounds Lebanon’s Bekaa after killing top Hezbollah commander", "lebanon"),
            ("Two women killed by intercepted Houthi missile debris in Riyadh, officials say", "saudi"),
            ("Finland Says Downed Object Was ‘Likely’ a Russian Cruise Missile", "finland"),
            ("Children are killed at an apartment in St. Petersburg, Florida, United States.", "us"),
            ("A crush at a concert of the French rapper in Yaoundé, Cameroon.", "cameroon"),
            ("Ukrainian drones hit a refinery in Russia", "russia"),
            ("US strikes hit Venezuela", "venezuela"),
            ("Two British tourists die in Thailand", "thailand"),
            ("The UN renews its mission in Somalia", "somalia"),
            ("Scores injured as pro-Netanyahu protesters clash with Israeli police", "israel"),
            ("A storm in New Mexico", "us"),
            ("A ship burns in the South China Sea", "red sea"),
            ("A fire in Santa Catarina, Brazil, is out.", "br"),
            ("Serbia blast death toll rises as Russia continues to deny involvement", "serbia"),
            ("Finland accuses Russia of a new airspace violation", "finland"),
            ("Bangladesh’s ousted leader, in exile in India, faces arrest", "bangladesh"),
            ("Shots are heard in Ukraine, Russia said", "ukraine"),
            ("They told us about polish and turkey", ""),
            ("Russian attacks kill five", ""),
            ("Russia and Ukraine trade fire", ""),
        ] { assert_eq!(at(&[line]), id, "{line}"); }
        assert_eq!(at(&["Five people killed by Russian attacks.", "The attacks hit homes in Kharkiv, Ukraine."]), "ukraine", "the text says what the line leaves open");
    }

    #[test]
    fn a_sad_story_gets_the_right_place_or_a_calm_photo() {
        let first = |part: &str, topic: &str, about: &[&str], sad: bool| fitting(part, topic, about, sad, 0)[0].1;
        assert_eq!(first("world", "War", &["Drones hit Kyiv while the UN talks in Geneva."], true), "Dawn over the Dnipro, Kyiv");
        assert!(!first("world", "War", &["Russian attacks in Ukraine kill five."], true).contains("Kyiv"), "no town where it was not said to be");
        for (part, line) in [("world", "Russian attacks kill five."), ("world", "Strikes kill seven in Gaza."), ("world", "Both sides agree to a pause."), ("uk", "Two killed in Togo.")] { assert!(first(part, "War", &[line], true).contains("Titicaca"), "{line}"); }
        for n in 0..9 {
            assert!(!fitting("uk", "UK", &["Man charged with murder after a fight."], true, n).iter().any(|f| f.1.contains("Edinburgh") || f.1.contains("London")));
            assert!(fitting("uk", "UK", &["Detectives look into a fire in Edinburgh."], true, n)[0].1.contains("Edinburgh"));
        }
        assert!(first("uk", "UK", &["British couple found dead in Thailand"], true).contains("Thailand"));
        assert!(first("world", "Health", &["A vaccine works in its large test."], false).contains("hospital"));
        assert!(first("space", "", &["A probe from Japan lands."], false).contains("Milky Way"), "a topic keeps its own");
        assert_ne!(fitting("brazil", "", &[], false, 0)[0], fitting("brazil", "", &[], false, 1)[0]);
    }

    /// Prints the place and the photo of each headline in a file: `LIFEOS_HEADS=<file> cargo test updates_places -- --ignored --nocapture`, a line is `part<tab>headline<tab>text`.
    #[test]
    #[ignore = "reads a file of real headlines"]
    fn updates_places_of_real_headlines() {
        let Some(f) = std::env::var_os("LIFEOS_HEADS") else { return };
        for l in std::fs::read_to_string(f).unwrap().lines() {
            let p: Vec<&str> = l.split('\t').collect();
            let (sad, about) = (happened::grave(p[1], "") || super::super::world::deaths(p[2]), [p[1], p[2]]);
            println!("@ {} | {} | {} | {} | {}", if sad { "SAD" } else { "   " }, at(&about), fitting(p[0], "", &about, sad, 0)[0].1, p[0], p[1].chars().take(170).collect::<String>());
        }
    }

    #[test]
    fn a_photo_has_its_maker_and_the_narrow_ones_stay_out() {
        let one = |title: &str, w: u32, h: u32| serde_json::json!({ "title": title, "imageinfo": [{ "width": w, "height": h, "thumburl": "https://upload.wikimedia.org/c/1280px-A.jpg", "url": "https://upload.wikimedia.org/c/A.jpg",
            "descriptionurl": "https://commons.wikimedia.org/wiki/File:A.jpg", "extmetadata": { "Artist": { "value": "<a href=\"//x\">Sam Ple</a>" }, "LicenseShortName": { "value": "CC BY-SA 4.0" } } }] });
        let got = read(&serde_json::json!({ "query": { "pages": [one("File:A.jpg", 4000, 3000), one("File:Wide.jpg", 9000, 2000), one("File:Small.jpg", 400, 300), { "title": "File:Gone.jpg", "missing": true }] } }));
        assert_eq!(got.keys().collect::<Vec<_>>(), ["A.jpg"]);
        assert_eq!((got["A.jpg"].1.by.as_str(), got["A.jpg"].1.licence.as_str()), ("Sam Ple", "CC BY-SA 4.0"));
        assert!(read(&serde_json::json!({ "error": 5 })).is_empty());
    }
}
