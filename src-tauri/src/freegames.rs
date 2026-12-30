//! Free now, on Games > Discover: the games Epic gives away this week, and the newest ones that cost nothing at all. Neither source needs a key:
//! Epic's `freeGamesPromotions` and freetogame.com, which asks to be named beside its games. Both get the same question from everybody.
//!   `%LOCALAPPDATA%\LifeOSDesktop\free\games.json`  the last answer of each, so the page shows it at once
//!   `…\free\pictures`                        their pictures, which go with their games
//! The background process asks four times a day at most, in a quiet moment. A source that is silent keeps its last answer.

use crate::discover::{read_free, Free};
use crate::foryou::{norm, quiet};
use crate::notes::write_atomic;
use crate::updates::net::{self, get, json, link, plain, with, R};
use chrono::{Local, NaiveDate};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

/// A game that is free to play for good.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
struct Open { title: String, kind: String, url: String, pic: String }

/// The two answers, each with the time it came. `tried`: the last time both were asked.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
struct Book { tried: i64, epic: Vec<Free>, open: Vec<Open> }

const EVERY: i64 = 6 * 3600;
const OPEN: usize = 10;

fn dir() -> PathBuf { crate::foryou::local().join("free") }
fn pictures() -> PathBuf { dir().join("pictures") }
fn file() -> PathBuf { dir().join("games.json") }
fn load(f: &Path) -> Book { std::fs::read_to_string(f).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default() }

/// The newest ones for a PC, in the order of the site.
fn read_open(v: &Value) -> Vec<Open> {
    v.as_array().into_iter().flatten().filter_map(|g| {
        let title = plain(g["title"].as_str()?, 100);
        if title.is_empty() { return None; }
        Some(Open { title, kind: plain(g["genre"].as_str().unwrap_or(""), 30), url: link(g["game_url"].as_str()?)?, pic: link(g["thumbnail"].as_str()?)? })
    }).take(OPEN).collect()
}

fn run() {
    static ONE: Mutex<()> = Mutex::new(());
    let Ok(_one) = ONE.try_lock() else { return };
    let (mut b, now) = (load(&file()), Local::now());
    if !due(&b, now.timestamp()) || (net::fake().is_none() && !crate::code::online()) { return; }
    b.tried = now.timestamp();
    let here = crate::updates::country().to_uppercase();
    let epic = get("epic.json", &with("https://store-site-backend-static.ak.epicgames.com/freeGamesPromotions", &[("locale", "en-US"), ("country", &here), ("allowCountries", &here)]), 4).and_then(|t| json(&t));
    if let Ok(v) = epic && v["data"].is_object() { b.epic = read_free(&v, now); }
    let open = get("freetogame.json", &with("https://www.freetogame.com/api/games", &[("platform", "pc"), ("sort-by", "release-date")]), 4).and_then(|t| json(&t)).map(|v| read_open(&v));
    if let Ok(l) = open && !l.is_empty() { b.open = l; }
    // the pictures first: then the shelf comes whole
    let all: Vec<(String, &str)> = b.epic.iter().map(|f| (name(&f.title), f.pic.as_str())).chain(b.open.iter().map(|o| (name(&o.title), o.pic.as_str()))).collect();
    for (n, url) in &all { net::picture(&pictures(), n, url); }
    if save(&b).is_ok() { prune(&pictures(), &all.iter().map(|x| x.0.as_str()).collect()); }
}
fn save(b: &Book) -> R<()> { std::fs::create_dir_all(dir()).map_err(|e| e.to_string())?; write_atomic(&file(), &serde_json::to_string(b).map_err(|e| e.to_string())?) }
fn due(b: &Book, now: i64) -> bool { !(b.tried..b.tried + EVERY).contains(&now) } // also when the clock went back
fn name(title: &str) -> String { net::id("free", &norm(title)) }
fn prune(dir: &Path, keep: &HashSet<&str>) {
    for f in std::fs::read_dir(dir).into_iter().flatten().flatten().map(|f| f.path()) {
        let n = crate::library::stem(&f);
        if n.starts_with("free-") && !keep.contains(n.as_str()) { let _ = std::fs::remove_file(f); }
    }
}

/// The background process: looks some minutes after the start and then every 20 minutes if an answer is due.
pub fn start() {
    let _ = std::thread::Builder::new().name("free-games".into()).spawn(|| {
        std::thread::sleep(Duration::from_secs(200));
        loop {
            if net::fake().is_none() && crate::settings::page_on("/games/discover") && quiet() { run(); }
            std::thread::sleep(Duration::from_secs(1200));
        }
    });
}

// ---- The page ----

/// `until`: the last day it is given away, "" for one that stays free.
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Card { title: String, until: String, kind: String, url: String, pic: String }

/// What Epic gives away first, then the others. None that is over, none he has, none twice.
fn cards(b: &Book, have: &HashSet<String>, today: NaiveDate, pic: impl Fn(&str) -> String) -> Vec<Card> {
    let mut had = have.clone();
    let epic = b.epic.iter().filter(|f| f.until.parse::<NaiveDate>().is_ok_and(|d| d >= today)).map(|f| Card { title: f.title.clone(), until: f.until.clone(), kind: String::new(), url: f.url.clone(), pic: pic(&f.title) });
    let open = b.open.iter().map(|o| Card { title: o.title.clone(), until: String::new(), kind: o.kind.clone(), url: o.url.clone(), pic: pic(&o.title) });
    epic.chain(open).filter(|c| had.insert(norm(&c.title))).collect()
}

/// The saved answers. Before the first one the window asks itself, and the page looks again: `null` until then.
#[tauri::command(async)]
pub fn free_games(app: tauri::AppHandle) -> Option<Vec<Card>> {
    let _ = std::fs::create_dir_all(pictures());
    crate::library::allow(&app, &pictures());
    let b = load(&file());
    if b.tried == 0 { std::thread::spawn(run); return None; }
    let have = crate::games::installed().iter().map(|g| norm(&g.name)).collect();
    let pic = |t: &str| ["jpg", "png", "webp"].iter().map(|x| pictures().join(format!("{}.{x}", name(t)))).find(|p| p.is_file()).map(|p| crate::library::text(&p)).unwrap_or_default();
    Some(cards(&b, &have, Local::now().date_naive(), pic))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn free(title: &str, until: &str) -> Free { Free { title: title.into(), until: until.into(), url: "https://e.example/".into(), pic: "https://a.example/p.jpg".into() } }

    #[test]
    fn the_site_is_read_and_a_bad_line_left_out() {
        let l = read_open(&json(&get("freetogame.json", "", 1).unwrap()).unwrap());
        assert_eq!(l.iter().map(|o| (o.title.as_str(), o.kind.as_str(), o.url.as_str())).collect::<Vec<_>>(), [("Sample Arena", "Shooter", "https://www.freetogame.com/open/sample-arena"), ("Paper & Sails", "Courses", "https://www.freetogame.com/open/paper-sails")]);
        assert!(read_open(&Value::Null).is_empty() && read_open(&serde_json::json!({ "status": 0 })).is_empty());
    }

    #[test]
    fn what_ends_comes_first_and_nothing_he_has() {
        let open = |t: &str| Open { title: t.into(), kind: "RPG".into(), url: "https://f.example/".into(), pic: String::new() };
        let b = Book { tried: 1, epic: vec![free("Moss", "2026-12-26"), free("Lantern", "2026-12-27"), free("Mine", "2027-01-02")], open: vec![open("Arena"), open("LANTERN"), open("Sails")] };
        let l = cards(&b, &HashSet::from([norm("Mine")]), "2026-12-27".parse().unwrap(), |t| t.to_lowercase());
        assert_eq!(l.iter().map(|c| (c.title.as_str(), c.until.as_str(), c.pic.as_str())).collect::<Vec<_>>(), [("Lantern", "2026-12-27", "lantern"), ("Arena", "", "arena"), ("Sails", "", "sails")]);
    }

    #[test]
    fn it_asks_four_times_a_day_at_most() {
        let b = Book { tried: 100_000, ..Book::default() };
        assert!(due(&Book::default(), 100_000) && !due(&b, 100_000 + EVERY - 1) && due(&b, 100_000 + EVERY) && due(&b, 99_999));
    }

    #[test]
    fn a_picture_goes_with_its_game() {
        let d = std::env::temp_dir().join(format!("life-os-free-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let (a, b) = (name("One"), name("Two"));
        for n in [a.as_str(), b.as_str(), "other"] { std::fs::write(d.join(format!("{n}.jpg")), "x").unwrap(); }
        prune(&d, &HashSet::from([a.as_str()]));
        let left = |n: &str| d.join(format!("{n}.jpg")).is_file();
        assert!(left(&a) && !left(&b) && left("other"));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// The two real sources, once: `LIFEOS_UPDATES_LIVE=1 cargo test free_live -- --ignored --nocapture`.
    #[test]
    #[ignore = "asks the real services"]
    fn free_live() {
        run();
        let b = load(&file());
        println!("{:?}\n{:?}", b.epic, b.open);
        assert!(b.open.len() == OPEN && std::fs::read_dir(pictures()).unwrap().count() >= OPEN / 2);
    }
}
