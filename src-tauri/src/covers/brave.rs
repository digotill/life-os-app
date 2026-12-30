//! Brave searches the pictures of the whole web, with a key of the user's own and up to `MONTH` times in a month, so what is free is never
//! passed. No list of results is ever written down: only the one chosen picture stays (covers.rs).

use super::{find::{fits, no_list, rest, size, text, Hit, R}, AGENT};
use crate::calendar::dpapi;
use crate::foryou::{local, norm, UA};
use crate::notes::{read, write_atomic};
use crate::services;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Brave gives a credit for about a thousand free searches in each month.
const MONTH: u32 = 950;
const NO_KEY: &str = "A free Brave key finds many more pictures.";
const FULL: &str = "The 950 searches of this month are used. New ones come next month.";
pub(crate) const BAD_KEY: &str = "Brave does not know this key.";

/// Never the key itself.
#[derive(Serialize)]
pub struct Key { on: bool, used: u32, of: u32 }

// ---- The key: sealed by Windows for this user on this machine, like the one for TMDB. ----

fn key_file() -> PathBuf { local().join("brave-key.bin") }
/// Anything else never reaches a header.
fn key_ok(k: &str) -> bool { (20..=120).contains(&k.len()) && k.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b)) }
fn key() -> Option<String> { String::from_utf8(dpapi(&std::fs::read(key_file()).ok()?, false).ok()?).ok().filter(|k| key_ok(k)) }

// ---- The count of the month ----

#[derive(Serialize, Deserialize)]
struct Count { month: String, n: u32 }

fn count_file() -> PathBuf { local().join("brave-count.json") }
fn month() -> String { chrono::Utc::now().format("%Y-%m").to_string() }
/// How many searches of `month` are used. A count that cannot be read stands for a full month: one search too few is better than a bill.
fn used(file: &Path, month: &str) -> u32 {
    match read(file) {
        Ok(t) if t.trim().is_empty() => 0,
        Ok(t) => match serde_json::from_str::<Count>(&t) { Ok(c) if c.month == month => c.n, Ok(_) => 0, Err(_) => MONTH },
        Err(_) => MONTH,
    }
}
/// Takes one search of the month, before it goes out: one that fails counts as well.
fn take(file: &Path, month: &str) -> R<()> {
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let n = used(file, month);
    // written also when it is full, so a broken count is whole again next month
    write_atomic(file, &serde_json::to_string(&Count { month: month.into(), n: (n + 1).min(MONTH) }).map_err(|e| e.to_string())?)?;
    if n >= MONTH { Err(FULL.into()) } else { Ok(()) }
}

pub(super) fn state() -> Key { Key { on: key().is_some(), used: used(&count_file(), &month()), of: MONTH } }

/// Saves the key after Brave has answered to it, which is the first search of it. An empty one takes the saved key away.
pub(super) fn keep(key: &str) -> R<()> {
    let key = key.trim();
    if key.is_empty() { return match std::fs::remove_file(key_file()) { Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()), _ => Ok(()) }; }
    if !key_ok(key) { return Err("That is not a Brave key. Copy the whole key from Brave.".into()); }
    std::fs::create_dir_all(local()).map_err(|e| e.to_string())?;
    ask(key, "sunrise", "1")?;
    crate::notes::write_bytes(&key_file(), &dpapi(key.as_bytes(), true).map_err(|_| "Windows could not protect the key, so it is not saved.")?).map_err(|e| format!("Could not save the key: {e}"))
}

// ---- Brave ----

fn ask(key: &str, words: &str, count: &str) -> R<Value> {
    take(&count_file(), &month())?;
    rest("Brave", 1100);
    let words: String = words.chars().take(300).collect();
    let t = services::web("Brave", "cover-brave.json", || AGENT.get("https://api.search.brave.com/res/v1/images/search").config().http_status_as_error(false).build()
        .query("q", &words).query("count", count).query("safesearch", "strict").header("X-Subscription-Token", key).header("Accept", "application/json").header("User-Agent", UA).call())?;
    serde_json::from_str(&t).map_err(|_| no_list("Brave"))
}
/// It has no filter for the shape, so a hundred are asked for: the ones of the right shape come first, each group in Brave's order.
fn hits(v: &Value, wide: bool) -> R<Vec<Hit>> {
    let list = v["results"].as_array().ok_or_else(|| no_list("Brave"))?;
    let mut hits: Vec<Hit> = list.iter().filter_map(|r| {
        let (full, small) = (text(&r["properties"]["url"]), text(&r["thumbnail"]["src"]));
        if !full.starts_with("http") || !small.starts_with("https://") { return None; }
        // Some pictures come without a size. Their preview has the same shape.
        let (w, h) = [&r["properties"], &r["thumbnail"]].map(|p| (size(&p["width"]), size(&p["height"]))).into_iter().find(|s| s.0 > 0 && s.1 > 0).unwrap_or_default();
        Some(Hit { small, full, title: text(&r["title"]), site: text(&r["source"]).trim_start_matches("www.").into(), w, h, sure: false })
    }).collect();
    hits.sort_by_key(|h| (h.w == 0, !fits(h, wide)));
    hits.truncate(60);
    Ok(hits)
}
/// What Brave has for these words, `None` without a key.
fn search(words: &str, wide: bool) -> Option<R<Vec<Hit>>> { Some(ask(&key()?, words, "100").and_then(|v| hits(&v, wide))) }
/// For the picker: the words as they stand in its field. Its error is the line that says why there are not more.
pub(super) fn words_of(words: &str, _: &str, wide: bool) -> R<Vec<Hit>> { search(words, wide).unwrap_or_else(|| Err(NO_KEY.into())) }
/// What the search is asked for, and the words of which one must stand in the title of a picture. A film often has a plain word for a name
/// ("Heat wallpaper"), so its picture must speak of a film.
fn about(kind: &str) -> (&'static str, &'static [&'static str]) {
    match kind {
        "movie" => ("movie", &["movie", "film"]),
        "show" | "series" => ("tv series", &["series", "show", "tv", "season"]),
        "anime" => ("anime", &["anime"]),
        _ => ("video game", &["game", "games", "gameplay", "wallpaper", "wallpapers", "screenshot"]),
    }
}
/// A wide picture of a title that nothing else has. It comes without a question, so its title must have the exact name.
pub(super) fn wide(name: &str, kind: &str) -> Option<R<Option<Hit>>> { Some(search(&format!("{name} {} wallpaper", about(kind).0), true)?.map(|h| titled(h, name, about(kind).1).into_iter().next())) }
/// The large ones whose title has the whole name, word for word, and one of the words `of`.
fn titled(hits: Vec<Hit>, name: &str, of: &[&str]) -> Vec<Hit> {
    let words = |s: &str| s.split(|c: char| !c.is_alphanumeric()).map(norm).filter(|w| !w.is_empty()).collect::<Vec<_>>();
    let want = words(name);
    hits.into_iter().filter(|h| {
        let t = words(&h.title);
        h.w >= 1280 && !want.is_empty() && t.windows(want.len()).any(|w| w == want) && t.iter().any(|w| of.contains(&w.as_str()))
    }).map(|h| Hit { sure: true, ..h }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_right_shape_comes_first_with_the_size_of_the_picture() {
        // Made up in the form Brave writes about, not taken from it.
        let v: Value = serde_json::from_str(r#"{"type":"images","results":[
            {"type":"image_result","title":"Tall","source":"www.one.test","thumbnail":{"src":"https://imgs.search.brave.com/a"},"properties":{"url":"https://one.test/a.jpg","width":1000,"height":1500}},
            {"title":"Wide","source":"two.test","thumbnail":{"src":"https://imgs.search.brave.com/b","width":500,"height":281},"properties":{"url":"https://two.test/b.jpg","width":1920,"height":1080}},
            {"title":"No size","source":"two.test","thumbnail":{"src":"https://imgs.search.brave.com/c","width":500,"height":281},"properties":{"url":"https://two.test/c.jpg"}},
            {"title":"Nothing said","source":"two.test","thumbnail":{"src":"https://imgs.search.brave.com/d"},"properties":{"url":"https://two.test/d.jpg"}},
            {"title":"No picture","source":"two.test","thumbnail":{},"properties":{}}]}"#).unwrap();
        let names = |wide| hits(&v, wide).unwrap().iter().map(|h| h.title.clone()).collect::<Vec<_>>().join(", ");
        assert_eq!(names(true), "Wide, No size, Tall, Nothing said");
        assert_eq!(names(false), "Tall, Wide, No size, Nothing said");
        let one = hits(&v, false).unwrap().remove(0);
        assert_eq!((one.small.as_str(), one.full.as_str(), one.site.as_str(), one.w, one.h), ("https://imgs.search.brave.com/a", "https://one.test/a.jpg", "one.test", 1000, 1500));
        assert!(hits(&serde_json::json!({ "type": "ErrorResponse" }), true).is_err());
    }

    #[test]
    fn the_free_searches_of_a_month_are_never_passed() {
        let f = std::env::temp_dir().join(format!("lifeos-brave-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&f);
        assert_eq!(used(&f, "2026-12"), 0);
        for _ in 0..MONTH { take(&f, "2026-12").unwrap(); }
        assert_eq!(take(&f, "2026-12").unwrap_err(), FULL);
        assert_eq!((used(&f, "2026-12"), used(&f, "2027-01")), (MONTH, 0));
        take(&f, "2027-01").unwrap();
        assert_eq!(used(&f, "2027-01"), 1);
        // A broken count is a full month, and only this one.
        std::fs::write(&f, "{\"month\":").unwrap();
        assert!(take(&f, "2027-01").is_err() && take(&f, "2027-02").is_ok());
        let _ = std::fs::remove_file(&f);
    }

    #[test]
    fn only_a_key_reaches_a_header() {
        assert!(key_ok("BSAmadeUp-key_0123456789abcdef"));
        for k in ["", "short", "BSA made up key 0123456789", "BSAmadeup0123456789\r\nX-Other: 1", &"a".repeat(121)] { assert!(!key_ok(k), "{k:?}"); }
    }

    #[test]
    fn a_title_must_have_the_whole_name_and_be_of_a_game() {
        let hit = |title: &str, w: u32| Hit { title: title.into(), w, h: w * 9 / 16, ..Hit::default() };
        let got = titled(vec![hit("Tiny Blocks HD wallpaper", 1920), hit("Tiny Blockstone wallpaper", 1920), hit("How to stack tiny blocks", 1920), hit("Tiny Blocks gameplay", 640), hit("Best of TINY-BLOCKS: the game", 1280)], "Tiny Blocks", about("game").1);
        assert_eq!(got.iter().map(|h| h.title.as_str()).collect::<Vec<_>>(), ["Tiny Blocks HD wallpaper", "Best of TINY-BLOCKS: the game"]);
        assert!(got.iter().all(|h| h.sure));
        let film = titled(vec![hit("Heat wallpaper", 1920), hit("Heat movie wallpaper", 1920), hit("Heatwave movie", 1920)], "Heat", about("movie").1);
        assert_eq!(film.iter().map(|h| h.title.as_str()).collect::<Vec<_>>(), ["Heat movie wallpaper"]);
    }
}
