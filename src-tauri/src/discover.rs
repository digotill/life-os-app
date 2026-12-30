//! Discover: games the user might want to play, on Games > Discover. Everything comes from Steam's own shop pages, which answer without a key,
//! and Epic's list of free games. Both are asked for the same public lists whoever the user is: no name of a game of his, no taste and no
//! account goes out. What is like the games he plays is worked out here, from the words (tags) Steam gives each game.
//!   `%LOCALAPPDATA%\LifeOSDesktop\discover\games.json`  the lists of the day and some 900 well-known games, so the page opens at once
//!   `…\discover\pictures`                        their pictures, `<id>-wide.jpg` and so on
//! Once a day the lists, once a week the well-known games. Only one of the two processes fetches at a time.

use crate::foryou::{event, norm, steam_ask, steam_new, steam_rows, there, LIKED, SOLD, STEAM_LIST, WISHED};
use crate::notes::write_atomic;
use crate::updates::{countries, net::{self, cut, get, json, link, plain, with, R}};
use chrono::{DateTime, Datelike, Local, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

const API: &str = "https://api.steampowered.com";
const SHOP: &str = "https://store.steampowered.com";
const FILES: &str = "https://shared.akamai.steamstatic.com/store_item_assets/";
const FILMS: &str = "https://video.akamai.steamstatic.com/store_trailers/";

// ---- What is kept ----

/// One game as Steam's shop tells it.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Game {
    pub id: u32, pub name: String, pub text: String, pub maker: String,
    /// The day it came out or comes out, "2027-01-14". With `about` it is only near that day.
    pub date: String, /** "January 2027", when the maker names no day */ pub about: String, /** not out yet */ pub soon: bool, /** early access */ pub early: bool,
    /// Steam's words for it, the most fitting first.
    pub tags: Vec<u32>, /** of 100 people, how many like it */ pub percent: u32, pub reviews: u64,
    pub price: String, pub was: String, /** per cent off */ pub off: u32, /** the last day of the sale */ pub until: String, pub free: bool,
    pub mac: bool, pub linux: bool, pub deck: bool, /** 1 many, 2 one, 9 together, 28 a controller: Steam's numbers */ pub ways: Vec<u32>,
    /// Addresses of its pictures, by their names here: "wide", "tall", "hero", and "shot0" on.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")] pub pics: BTreeMap<String, String>,
    pub film: String, /** a few seconds of it, without sound */ pub clip: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
pub(crate) struct Free { pub title: String, pub until: String, pub url: String, pub pic: String }

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
struct Book {
    /// The day of the lists, the last day they were tried, and the day of the well-known games: counted from the year 1, 0 for never.
    made: i32, tried: i32, known: i32,
    /// The country of the prices.
    country: String, tags: BTreeMap<u32, String>, games: BTreeMap<u32, Game>,
    new: Vec<u32>, soon: Vec<u32>, cheap: Vec<u32>, /** with how many people played at once */ played: Vec<(u32, u64)>, loved: Vec<u32>, free: Vec<Free>,
}

fn dir() -> PathBuf { crate::foryou::local().join("discover") }
fn pictures() -> PathBuf { dir().join("pictures") }
fn file() -> PathBuf { dir().join("games.json") }

/// What a file holds, nothing when there is none. An error when it is held for a moment: that is no empty one.
fn load<T: serde::de::DeserializeOwned + Default>(f: &Path) -> R<T> {
    match fs::read_to_string(f) { Ok(t) => Ok(serde_json::from_str(&t).unwrap_or_default()), Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(T::default()), Err(e) => Err(e.to_string()) }
}

/// The file, read again only when it changed: it has some 2 MB.
fn book() -> std::sync::Arc<Book> {
    type Kept = Option<(std::time::SystemTime, std::sync::Arc<Book>)>;
    static KEPT: Mutex<Kept> = Mutex::new(None);
    let at = fs::metadata(file()).and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH);
    let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((t, b)) = kept.as_ref() && *t == at { return b.clone(); }
    let Ok(b) = load::<Book>(&file()).map(std::sync::Arc::new) else { return Default::default() };
    *kept = Some((at, b.clone()));
    b
}
fn save(b: &Book) -> R<()> { fs::create_dir_all(dir()).map_err(|e| e.to_string())?; write_atomic(&file(), &serde_json::to_string(b).map_err(|e| e.to_string())?) }

// ---- Reading Steam ----

/// Not for the page: adults only, or no game at all.
const NEVER: [u32; 2] = [24904, 9130]; // NSFW, Hentai
pub(crate) fn day(unix: &Value) -> Option<NaiveDate> { DateTime::<Utc>::from_timestamp(unix.as_i64().filter(|t| *t > 0)?, 0).filter(net::sane).map(|d| d.with_timezone(&Local).date_naive()) }

fn read_game(i: &Value) -> Option<Game> {
    let ids = |v: &Value| v.as_array().into_iter().flatten().filter_map(|x| x.as_u64().map(|x| x as u32)).collect::<Vec<_>>();
    let tags: Vec<u32> = i["tags"].as_array().into_iter().flatten().filter_map(|t| t["tagid"].as_u64().map(|t| t as u32)).take(20).collect();
    if i["success"] != 1 || i["type"].as_u64() != Some(0) || ids(&i["content_descriptorids"]).iter().any(|d| [3, 4].contains(d)) || tags.iter().any(|t| NEVER.contains(t)) { return None; }
    let id = i["appid"].as_u64()? as u32;
    let name = plain(&i["name"].as_str()?.replace(['™', '®', '©'], "").replace(['—', '–'], "-"), 120);
    if name.is_empty() { return None; }
    let a = &i["assets"];
    let pic = |kinds: &[&str]| kinds.iter().find_map(|k| link(&format!("{FILES}{}", a["asset_url_format"].as_str()?.replace("${FILENAME}", a[*k].as_str()?))));
    let mut pics = BTreeMap::new();
    for (k, from) in [("wide", &["main_capsule", "header"][..]), ("tall", &["library_capsule_2x", "library_capsule"]), ("hero", &["library_hero_2x", "library_hero"])] { if let Some(u) = pic(from) { pics.insert(k.to_string(), u); } }
    // only the pictures Steam calls fit for everybody
    for (n, s) in i["screenshots"]["all_ages_screenshots"].as_array().into_iter().flatten().take(10).enumerate() {
        if let Some(u) = s["filename"].as_str().and_then(|f| link(&format!("{FILES}{}", f.replacen(".jpg", ".1920x1080.jpg", 1)))) { pics.insert(format!("shot{n}"), u); }
    }
    let film = i["trailers"]["highlights"].as_array().into_iter().flatten().find(|t| t["all_ages"] != false);
    let part = |list: &str, key: &str, is: (&str, &str)| film.and_then(|t| t[list].as_array()?.iter().find(|x| x[is.0] == is.1)).and_then(|x| link(&format!("{FILMS}{}", x[key].as_str()?))).unwrap_or_default();
    let (r, p, d) = (&i["release"], &i["best_purchase_option"], day(&i["release"]["steam_release_date"]));
    let soon = i["is_coming_soon"] == true || r["is_coming_soon"] == true;
    let about = if !soon { String::new() } else {
        match (r["coming_soon_display"].as_str().unwrap_or(""), d) {
            ("date_full", Some(_)) => String::new(),
            ("date_month", Some(d)) => d.format("%B %Y").to_string(),
            ("date_quarter", Some(d)) => format!("{} {}", ["Early", "Spring", "Summer", "Late"][d.month0() as usize / 3], d.year()),
            ("date_year", Some(d)) => d.year().to_string(),
            _ => "No date yet".into(),
        }
    };
    let price = |k: &str| plain(p[k].as_str().unwrap_or(""), 20);
    let off = p["discount_pct"].as_u64().filter(|o| *o <= 100).unwrap_or(0) as u32;
    let s = &i["reviews"]["summary_filtered"];
    let plat = &i["platforms"];
    Some(Game {
        id, name, text: plain(i["basic_info"]["short_description"].as_str().unwrap_or(""), 320), maker: plain(i["basic_info"]["developers"][0]["name"].as_str().unwrap_or(""), 60),
        date: d.map(|d| d.to_string()).unwrap_or_default(), about, soon, early: r["is_early_access"] == true, tags,
        percent: s["percent_positive"].as_u64().filter(|p| *p <= 100).unwrap_or(0) as u32, reviews: s["review_count"].as_u64().unwrap_or(0),
        price: price("formatted_final_price"), was: if off > 0 { price("formatted_original_price") } else { String::new() }, off,
        until: p["active_discounts"].as_array().into_iter().flatten().find_map(|d| day(&d["discount_end_date"])).filter(|_| off > 0).map(|d| d.to_string()).unwrap_or_default(),
        free: i["is_free"] == true, mac: plat["mac"] == true, linux: plat["steamos_linux"] == true, deck: plat["steam_deck_compat_category"].as_u64() == Some(3),
        ways: ids(&i["categories"]["supported_player_categoryids"]).into_iter().chain(ids(&i["categories"]["controller_categoryids"])).filter(|c| [1, 2, 9, 28].contains(c)).collect(),
        pics, film: part("adaptive_trailers", "cdn_path", ("encoding", "hls_h264")), clip: part("microtrailer", "filename", ("type", "video/webm")),
    })
}

fn pause() { if net::fake().is_none() { std::thread::sleep(Duration::from_millis(1200)); } }

/// These games by their numbers, 50 in one question.
fn ask(ids: &[u32], cc: &str) -> R<Vec<Game>> {
    let q = json!({ "ids": ids.iter().map(|i| json!({ "appid": i })).collect::<Vec<_>>(), "context": { "language": "english", "country_code": cc.to_uppercase(), "steam_realm": 1 },
        "data_request": { "include_assets": true, "include_release": true, "include_platforms": true, "include_screenshots": true, "include_trailers": true, "include_tag_count": 20, "include_reviews": true, "include_basic_info": true } });
    let v = json(&get("discover-items.json", &with(&format!("{API}/IStoreBrowseService/GetItems/v1/"), &[("input_json", &q.to_string())]), 8)?)?;
    Ok(v["response"]["store_items"].as_array().ok_or("Steam gave no list")?.iter().filter_map(read_game).collect())
}
/// One of Steam's own lists, 100 games in one question.
fn shop(file: &str, ask: &str) -> R<Vec<crate::foryou::Game>> {
    let t = get(file, &with(STEAM_LIST, &[("input_json", ask)]), 6)?;
    pause();
    steam_rows(&t)
}
fn numbers(l: Vec<crate::foryou::Game>) -> Vec<u32> { l.into_iter().filter(|g| !g.adult).filter_map(|g| g.id.parse().ok()).collect() }
fn list(file: &str, cc: &str, sort: u32, only: Value, start: u32) -> R<Vec<u32>> { shop(file, &steam_ask(sort, only, start, cc)).map(numbers) }
fn read_played(v: &Value) -> Vec<(u32, u64)> { v["response"]["ranks"].as_array().into_iter().flatten().filter_map(|r| Some((r["appid"].as_u64()? as u32, r["peak_in_game"].as_u64()?))).collect() }
fn read_tags(v: &Value) -> BTreeMap<u32, String> { v["response"]["tags"].as_array().into_iter().flatten().filter_map(|t| Some((t["tagid"].as_u64()? as u32, plain(t["name"].as_str()?, 40)))).collect() }

/// Epic's free games of this week. It is no official service and can stop without a word.
pub(crate) fn read_free(v: &Value, now: DateTime<Local>) -> Vec<Free> {
    v["data"]["Catalog"]["searchStore"]["elements"].as_array().into_iter().flatten().filter_map(|g| {
        let title = plain(g["title"].as_str()?, 100);
        let time = |v: &Value| v.as_str().and_then(|t| t.parse::<DateTime<Utc>>().ok()).filter(net::sane);
        let end = g["promotions"]["promotionalOffers"].as_array()?.iter().flat_map(|o| o["promotionalOffers"].as_array().into_iter().flatten()).find_map(|o| {
            let (a, b) = (time(&o["startDate"])?, time(&o["endDate"])?);
            (o["discountSetting"]["discountPercentage"].as_u64() == Some(0) && a <= now && now < b).then_some(b)
        })?.with_timezone(&Local);
        if title.is_empty() || title == "Mystery Game" { return None; }
        let slug = g["catalogNs"]["mappings"][0]["pageSlug"].as_str().or(g["offerMappings"][0]["pageSlug"].as_str()).or(g["productSlug"].as_str()).map(|s| s.trim_end_matches("/home")).filter(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || "-_/".contains(c)));
        let url = slug.and_then(|s| link(&format!("https://store.epicgames.com/en-US/p/{s}"))).or_else(|| link("https://store.epicgames.com/en-US/free-games"))?;
        let pic = ["OfferImageWide", "Thumbnail", "OfferImageTall"].iter().find_map(|t| link(&g["keyImages"].as_array()?.iter().find(|i| i["type"] == *t)?["url"].as_str()?.trim().replace(' ', "%20")))?;
        Some(Free { title, until: end.date_naive().to_string(), url, pic })
    }).collect()
}

// ---- One run ----

/// The made-up number of a free game that Steam does not have. It comes from its name, so its picture is never the one of another week.
fn epic_id(title: &str) -> u32 { norm(title).bytes().fold(0x811c_9dc5u32, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193)) | EPIC }
const EPIC: u32 = 1 << 31; // Steam's own numbers are far under it

const LISTS: usize = 40; // of each list of the day
const WEEK: i32 = 7;

/// The lists come once a day. What did not come is asked again when he opens the page, or on the next day.
fn due(b: &Book, today: i32, asked: bool) -> bool { (b.made != today || (today - b.known).abs() >= WEEK) && (asked || b.tried != today) }

/// Marks a try of today. None: nothing is due. Else whether the well-known games are due too.
fn begin(b: &mut Book, country: &str, today: i32, asked: bool) -> Option<bool> {
    let moved = b.country != country; // another country, other prices
    let old = moved || (today - b.known).abs() >= WEEK;
    if moved { (b.country, b.known, b.tried) = (country.into(), 0, 0); } // said now: when nothing comes it is no new country each time
    if !due(b, today, asked) { return None; }
    b.tried = today;
    Some(old)
}

/// The lists of the day first, saved at once, so the page has something after a few seconds. Then the well-known games, once a week.
fn run(asked: bool) -> R<()> {
    let today = Local::now().date_naive().num_days_from_ce();
    let mut b = load(&file())?;
    let country = countries::shop(&crate::updates::country()).to_string();
    let Some(old) = begin(&mut b, &country, today, asked) else { return Ok(()) };
    if net::fake().is_none() && !crate::code::online() { return Err("You are offline.".into()); } // nothing was tried, so nothing is saved
    save(&b)?;
    let cc = country.as_str();
    let mut got = 0;
    let mut take = |to: &mut Vec<u32>, r: R<Vec<u32>>| if let Ok(l) = r { got += 1; *to = l; };
    take(&mut b.new, steam_new(Local::now().date_naive(), 45, |ask| shop("discover-new.json", ask), cc).map(numbers));
    take(&mut b.soon, list("discover-soon.json", cc, WISHED, json!({ "coming_soon_only": true }), 0).map(|l| l.into_iter().take(LISTS).collect()));
    take(&mut b.cheap, list("discover-cheap.json", cc, SOLD, json!({ "released_only": true, "price_filters": { "min_discount_percent": 1 } }), 0));
    if let Ok(v) = get("discover-played.json", &with(&format!("{API}/ISteamChartsService/GetMostPlayedGames/v1/"), &[]), 2).and_then(|t| json(&t)) { got += 1; b.played = read_played(&v); }
    if got == 0 { return Err("Steam did not answer.".into()); }
    if let Ok(v) = get("discover-tags.json", &with(&format!("{API}/IStoreService/GetTagList/v1/"), &[("language", "english")]), 2).and_then(|t| json(&t)) { let t = read_tags(&v); if !t.is_empty() { b.tags = t; } }
    let here = cc.to_uppercase();
    if let Ok(v) = get("epic.json", &with("https://store-site-backend-static.ak.epicgames.com/freeGamesPromotions", &[("locale", "en-US"), ("country", &here), ("allowCountries", &here)]), 4).and_then(|t| json(&t)) { b.free = read_free(&v, Local::now()); }
    let day: Vec<u32> = b.new.iter().chain(&b.soon).chain(&b.cheap).copied().chain(b.played.iter().map(|p| p.0)).collect();
    let mut missed = learn(&mut b, &day, cc).err();
    // The page can show from here on. A day where no game came is no day: the next look tries again.
    if missed.is_none() || !b.games.is_empty() { b.made = today; }
    tidy(&mut b);
    save(&b)?;
    first_pictures(&b);
    if old {
        let mut loved = vec![];
        for start in [0, 100, 200, 300, 400] { if let Ok(l) = list("discover-loved.json", cc, LIKED, json!({ "released_only": true }), start) { loved.extend(l); } }
        for start in [0, 100, 200, 300, 400] { if let Ok(l) = list("discover-top.json", cc, SOLD, json!({ "released_only": true }), start) { loved.extend(l); } }
        let mut had = HashSet::new();
        loved.retain(|i| had.insert(*i));
        if !loved.is_empty() {
            missed = missed.or(learn(&mut b, &loved, cc).err());
            b.loved = loved;
            if missed.is_none() { b.known = today; }
            tidy(&mut b);
            save(&b)?;
            first_pictures(&b);
        }
    }
    prune(&b);
    missed.map_or(Ok(()), Err)
}
fn learn(b: &mut Book, ids: &[u32], cc: &str) -> R<()> {
    let mut had = HashSet::new();
    let ids: Vec<u32> = ids.iter().copied().filter(|i| had.insert(*i)).collect();
    let mut last = Ok(());
    for some in ids.chunks(50) {
        match ask(some, cc) { Ok(l) => for g in l { b.games.insert(g.id, g); }, Err(e) => last = Err(e) }
        pause();
    }
    last
}
/// Only games that stand in a list stay.
fn tidy(b: &mut Book) {
    let keep: HashSet<u32> = b.new.iter().chain(&b.soon).chain(&b.cheap).chain(&b.loved).copied().chain(b.played.iter().map(|p| p.0)).collect();
    b.games.retain(|i, _| keep.contains(i));
}

/// One run at a time in both processes. The mark goes with its process, also after a crash.
const BUSY: &str = "Local\\LifeOSDesktop.Discover\0";
fn once(asked: bool) -> R<()> {
    static ONE: Mutex<()> = Mutex::new(());
    let Ok(_one) = ONE.try_lock() else { return Ok(()) };
    if there(BUSY) { return Ok(()); }
    let mark = event(BUSY, true);
    let r = run(asked);
    if let Some(h) = mark { unsafe { windows_sys::Win32::Foundation::CloseHandle(h); } }
    r
}

/// The background process: looks some minutes after the start and then every 20 minutes if today's lists are due.
pub fn start() {
    let _ = std::thread::Builder::new().name("discover".into()).spawn(|| {
        std::thread::sleep(Duration::from_secs(150));
        loop {
            if net::fake().is_none() && crate::settings::page_on("/games/discover") && crate::foryou::quiet() { let _ = once(false); }
            std::thread::sleep(Duration::from_secs(1200));
        }
    });
}

// ---- What he may like ----

/// A game of his, with how much he likes it: hours, or stars. Under zero he did not.
type Own = (String, f64);

/// Everything the page leaves out, what he planned, and what he plays.
struct Mine { known: HashSet<String>, /** not the ones on this PC: nothing offers him what he has */ planned: HashSet<String>, own: Vec<Own> }

fn mine() -> Mine {
    let (stars, planned, mut known) = crate::foryou::his_games().unwrap_or_default();
    let here: Vec<String> = crate::games::installed().into_iter().map(|g| g.name).collect();
    let have: HashSet<String> = here.iter().map(|n| norm(n)).collect();
    known.extend(have.iter().cloned());
    let hours: HashMap<String, f64> = crate::apps::playtime::playtime_list().unwrap_or_default().into_iter().map(|p| (norm(&p.game), p.total as f64 / 3600.0)).collect();
    let mut own: HashMap<String, Own> = HashMap::new();
    for n in here { own.insert(norm(&n), (n, 0.4)); }
    for (t, s) in stars { let w = match s { 0 => 0.6, s => f64::from(s) - 2.5 }; own.insert(norm(&t), (t, w)); }
    for (k, h) in &hours { if let Some(o) = own.get_mut(k) && o.1 > 0.0 { o.1 += (1.0 + h).ln() * 0.6; } }
    Mine { known, planned: planned.iter().map(|t| norm(t)).filter(|t| !have.contains(t)).collect(), own: own.into_values().collect() }
}

/// The games nearest to his, best first, each with the game of his it is most like. His games are only looked up among the known ones.
fn like(games: &BTreeMap<u32, Game>, own: &[Own], ok: impl Fn(&Game) -> bool) -> Vec<(u32, String, f64)> {
    let mut seen: HashMap<u32, f64> = HashMap::new();
    for g in games.values() { for t in &g.tags { *seen.entry(*t).or_default() += 1.0; } }
    let all = games.len() as f64;
    // a word that nearly every game has says little; the first words of a game say the most
    let vec_of = |g: &Game| -> HashMap<u32, f64> {
        let v: Vec<(u32, f64)> = g.tags.iter().enumerate().map(|(n, t)| (*t, (all / seen[t]).ln().max(0.0) / (1.0 + n as f64 * 0.12))).collect();
        let len = v.iter().map(|x| x.1 * x.1).sum::<f64>().sqrt().max(1e-9);
        v.into_iter().map(|(t, w)| (t, w / len)).collect()
    };
    let by: HashMap<String, &Game> = games.values().map(|g| (norm(&g.name), g)).collect();
    let his: Vec<(&Own, HashMap<u32, f64>)> = own.iter().filter_map(|o| Some((o, vec_of(by.get(&norm(&o.0))?)))).collect();
    if !his.iter().any(|h| h.0.1 > 0.0) { return vec![]; }
    let have: HashSet<String> = own.iter().map(|o| norm(&o.0)).collect();
    let mut out: Vec<(u32, String, f64)> = games.values().filter(|g| ok(g) && !have.contains(&norm(&g.name))).filter_map(|g| {
        let v = vec_of(g);
        let parts: Vec<(f64, &str)> = his.iter().map(|(o, w)| (o.1 * v.iter().filter_map(|(t, x)| w.get(t).map(|y| x * y)).sum::<f64>().powi(2), o.0.as_str())).collect();
        let best = parts.iter().max_by(|a, b| a.0.total_cmp(&b.0)).filter(|b| b.0 > 0.0)?;
        // near to one game he loves counts more than a little like all of them
        let sum = best.0 + 0.25 * (parts.iter().map(|p| p.0).sum::<f64>() - best.0);
        Some((g.id, best.1.to_string(), sum * (0.5 + f64::from(g.percent) / 200.0)))
    }).filter(|x| x.2 > 0.0).collect();
    out.sort_by(|a, b| b.2.total_cmp(&a.2).then(a.0.cmp(&b.0)));
    let mut n: HashMap<String, usize> = HashMap::new(); // no more than five because of one game
    out.retain(|x| { let c = n.entry(x.1.clone()).or_default(); *c += 1; *c <= 5 });
    out
}

// ---- The page ----

/// One place in a row: the game, and the few words under it. `why` is a word for the page: "like Hades", "played 92731".
#[derive(Serialize, Debug, Clone, PartialEq, Default)]
pub struct Card { #[serde(flatten)] game: Game, why: String, /** pictures that are on the disk already, by name */ here: BTreeMap<String, String>, /** where a free game is given away */ url: String, planned: bool }
#[derive(Serialize, Debug, Clone, PartialEq, Default)]
pub struct Row { id: String, cards: Vec<Card> }
#[derive(Serialize, Debug, Clone, PartialEq, Default)]
pub struct Kind { id: u32, name: String, n: usize }
#[derive(Serialize, Debug, Default)]
pub struct View { made: String, today: String, /** a run goes on, here or in the background */ busy: bool, top: Vec<Card>, rows: Vec<Row>, kinds: Vec<Kind>, tags: BTreeMap<u32, String> }

const ROW: usize = 24;
/// The kinds to look through, by Steam's numbers, with a plain name where Steam's is not one.
const KINDS: [(u32, &str); 16] = [(19, "Action"), (21, "Adventure"), (122, "Role playing"), (1742, "Good story"), (1695, "Open world"), (1716, "Roguelike"), (1774, "Shooter"), (9, "Strategy"), (1625, "Platformer"),
    (1664, "Puzzle"), (1685, "Together"), (1662, "Survival"), (1667, "Horror"), (599, "Simulation"), (699, "Racing"), (97376, "Cosy")];
/// Not a kind of game but a program that Steam sells.
const TOOLS: [u32; 3] = [87, 1445, 84];

/// How much less it costs today. The lists can be a week old, and a sale that ended is no sale.
fn off(g: &Game, today: NaiveDate) -> u32 { if g.until.parse::<NaiveDate>().is_ok_and(|d| d < today) { 0 } else { g.off } }

/// Games by number, each with its few words.
type Places = Vec<(u32, String)>;
fn lay(b: &Book, m: &Mine, today: NaiveDate) -> (Places, Vec<(&'static str, Places)>) {
    let fresh = |g: &Game| !m.known.contains(&norm(&g.name)) && g.pics.contains_key("wide") && !g.tags.iter().take(5).any(|t| TOOLS.contains(t));
    let all = |ids: &[u32]| ids.iter().filter_map(|i| b.games.get(i)).filter(|g| fresh(g)).collect::<Vec<_>>();
    let on = |g: &Game| g.date.parse::<NaiveDate>().ok();
    let liked = |g: &Game| g.percent as f64 / 100.0 * (1.0 + g.reviews as f64).ln();
    let mut had: HashSet<u32> = HashSet::new();
    let mut take = |l: Vec<(u32, String)>| -> Vec<(u32, String)> { l.into_iter().filter(|x| had.insert(x.0)).take(ROW).collect() };

    let mut new: Vec<&Game> = all(&b.new).into_iter().filter(|g| !g.soon && g.percent >= 70 && g.reviews >= 50 && on(g).is_some_and(|d| (0..=60).contains(&(today - d).num_days()))).collect();
    new.sort_by(|a, b| liked(b).total_cmp(&liked(a)).then(a.id.cmp(&b.id)));
    let mut soon: Vec<&Game> = all(&b.soon).into_iter().filter(|g| g.soon && !g.film.is_empty() && on(g).is_none_or(|d| d >= today)).collect();
    // with a day first, in their order; then those with only a month or a year, the most awaited first
    soon.sort_by_key(|g| if g.about.is_empty() { (0, g.date.clone()) } else { (1, String::new()) });
    let mut cheap: Vec<&Game> = all(&b.cheap).into_iter().chain(all(&b.loved)).filter(|g| off(g, today) >= 50 && g.percent >= 80 && g.reviews >= 3000).collect();
    cheap.sort_by(|a, b| b.reviews.cmp(&a.reviews).then(a.id.cmp(&b.id)));
    cheap.dedup_by_key(|g| g.id);
    let wish: Vec<(u32, String)> = b.games.values().filter(|g| m.planned.contains(&norm(&g.name)) && (off(g, today) >= 25 || (!g.soon && on(g).is_some_and(|d| (0..=14).contains(&(today - d).num_days()))))).map(|g| (g.id, "plan".into())).collect();
    let near = like(&b.games, &m.own, |g| fresh(g) && !g.soon && g.percent >= 80 && g.reviews >= 500);
    let plain = |l: Vec<&Game>| l.into_iter().map(|g| (g.id, String::new())).collect::<Vec<_>>();
    let played: Vec<(u32, String)> = b.played.iter().filter(|p| b.games.get(&p.0).is_some_and(|g| fresh(g) && g.percent >= 60)).map(|p| (p.0, format!("played {}", p.1))).collect();

    // On top: what he may like, what is new, what comes and what is cheap, in turn.
    let hero = |i: u32| b.games[&i].pics.contains_key("hero") && !b.games[&i].text.is_empty();
    let near: Vec<(u32, String)> = near.into_iter().map(|(i, w, _)| (i, format!("like {w}"))).collect();
    let mut turns = [near.clone(), plain(new.iter().copied().filter(|g| g.reviews >= 300).collect()), plain(soon.clone()), plain(cheap.clone())].map(|l| l.into_iter().filter(|x| hero(x.0)).collect::<Vec<_>>().into_iter());
    let (mut top, mut up): (Vec<(u32, String)>, HashSet<u32>) = Default::default();
    for n in 0..12 { if top.len() < 6 && let Some(x) = turns[n % 4].find(|x| !up.contains(&x.0)) { up.insert(x.0); top.push(x); } }

    let wish = take(wish);
    let _ = take(top.clone()); // what stands on top is not in a row under it too
    let rows = vec![("wish", wish), ("like", take(near)), ("new", take(plain(new))), ("soon", take(plain(soon))), ("played", take(played)), ("cheap", take(plain(cheap)))];
    let mut rows: Vec<(&'static str, Vec<(u32, String)>)> = rows.into_iter().filter(|r| r.1.len() >= if r.0 == "wish" { 1 } else { 4 }).collect();
    // one or two of his plan make no row: they lead the next one
    if rows.len() > 1 && rows[0].0 == "wish" && rows[0].1.len() < 3 { let wish = rows.remove(0).1; rows[0].1.splice(0..0, wish); }
    (top, rows)
}

/// Which pictures of these are on the disk.
fn here(names: &HashMap<String, String>, id: u32) -> BTreeMap<String, String> { ["wide", "tall", "hero"].iter().filter_map(|k| Some((k.to_string(), names.get(&format!("{id}-{k}"))?.clone()))).collect() }
fn on_disk() -> HashMap<String, String> {
    fs::read_dir(pictures()).into_iter().flatten().flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|x| x != "tmp")).map(|p| (crate::library::stem(&p), crate::library::text(&p))).collect()
}
fn card(b: &Book, disk: &HashMap<String, String>, m: Option<&Mine>, id: u32, why: String, today: NaiveDate) -> Option<Card> {
    let mut game = b.games.get(&id)?.clone();
    if game.off > 0 && off(&game, today) == 0 { (game.price, game.off) = (std::mem::take(&mut game.was), 0); game.until.clear(); }
    Some(Card { here: here(disk, id), planned: m.is_some_and(|m| m.planned.contains(&norm(&game.name))), game, why, url: String::new() })
}
fn view(b: &Book, m: &Mine, today: NaiveDate, busy: bool) -> View {
    let disk = on_disk();
    let cards = |l: Vec<(u32, String)>| l.into_iter().filter_map(|(i, w)| card(b, &disk, Some(m), i, w, today)).collect::<Vec<_>>();
    let (top, rows) = lay(b, m, today);
    let mut top = cards(top);
    let mut rows: Vec<Row> = rows.into_iter().map(|(id, l)| Row { id: id.into(), cards: cards(l) }).collect();
    let by: HashMap<String, u32> = b.games.values().map(|g| (norm(&g.name), g.id)).collect();
    let free: Vec<Card> = b.free.iter().filter(|f| f.until.parse::<NaiveDate>().is_ok_and(|d| d >= today) && { let t = norm(&f.title); !m.known.contains(&t) || m.planned.contains(&t) }).map(|f| {
        let c = by.get(&norm(&f.title)).and_then(|i| card(b, &disk, Some(m), *i, String::new(), today));
        // one that Steam does not have opens in Epic's shop; its number is made up, so its picture has a name
        let mut c = c.unwrap_or_else(|| { let id = epic_id(&f.title); Card { game: Game { id, name: f.title.clone(), pics: BTreeMap::from([("wide".to_string(), f.pic.clone())]), ..Game::default() }, here: here(&disk, id), ..Card::default() } });
        (c.why, c.url) = (format!("free {}", f.until), f.url.clone());
        c
    }).collect();
    // the free ones go first among the cheap ones
    if !free.is_empty() {
        for r in &mut rows { r.cards.retain(|c| free.iter().all(|f| f.game.id != c.game.id)); }
        rows.retain(|r| !r.cards.is_empty());
        let cheap = rows.iter().position(|r| r.id == "cheap").map(|n| rows.remove(n).cards).unwrap_or_default();
        for c in &mut top { if let Some(f) = free.iter().find(|f| f.game.id == c.game.id) { (c.why, c.url) = (f.why.clone(), f.url.clone()); } }
        rows.insert(rows.iter().position(|r| r.id == "new").map_or(rows.len(), |n| n + 1), Row { id: "cheap".into(), cards: free.into_iter().chain(cheap).collect() });
    }
    let kinds = KINDS.iter().filter_map(|(id, name)| { let n = of_kind(b, m, *id).len(); (n >= 8).then(|| Kind { id: *id, name: name.to_string(), n }) }).collect();
    let mut tags = BTreeMap::new();
    for c in top.iter().map(|c| c.game.id).chain(rows.iter().flat_map(|r| r.cards.iter().map(|c| c.game.id))) { for t in b.games.get(&c).into_iter().flat_map(|g| &g.tags) { if let Some(n) = b.tags.get(t) { tags.insert(*t, n.clone()); } } }
    View { made: NaiveDate::from_num_days_from_ce_opt(b.made).filter(|_| b.made > 0).map(|d| d.to_string()).unwrap_or_default(), today: today.to_string(), busy, top, rows, kinds, tags }
}
/// The well-known games of one kind that he does not have, the most liked first.
fn of_kind<'a>(b: &'a Book, m: &Mine, tag: u32) -> Vec<&'a Game> {
    let mut l: Vec<&Game> = b.games.values().filter(|g| !g.soon && g.percent >= 75 && g.reviews >= 300 && g.tags.iter().take(8).any(|t| *t == tag) && !g.tags.iter().take(5).any(|t| TOOLS.contains(t)) && !m.known.contains(&norm(&g.name))).collect();
    l.sort_by(|a, b| (b.percent as f64 * (b.reviews as f64).ln()).total_cmp(&(a.percent as f64 * (a.reviews as f64).ln())).then(a.id.cmp(&b.id)));
    l
}

#[tauri::command(async)]
pub fn discover_list(app: tauri::AppHandle) -> View {
    let _ = fs::create_dir_all(pictures());
    crate::library::allow(&app, &pictures());
    view(&book(), &mine(), Local::now().date_naive(), there(BUSY))
}

/// Looks for the lists of today when they are not here yet. It comes back at once and the page asks again; an error says that there is no internet.
#[tauri::command(async)]
pub fn discover_fresh() -> R<bool> {
    let (b, today) = (book(), Local::now().date_naive().num_days_from_ce());
    if there(BUSY) { return Ok(true); }
    if !due(&b, today, true) { return Ok(false); }
    if net::fake().is_none() && !crate::code::online() { return Err("You are offline.".into()); }
    std::thread::spawn(|| once(true));
    std::thread::sleep(Duration::from_millis(150)); // so the next question finds it at work
    Ok(true)
}

#[tauri::command(async)]
pub fn discover_kind(tag: u32) -> Vec<Card> {
    let (b, m, disk, today) = (book(), mine(), on_disk(), Local::now().date_naive());
    of_kind(&b, &m, tag).into_iter().take(120).filter_map(|g| card(&b, &disk, Some(&m), g.id, String::new(), today)).collect()
}

/// Known games by a part of their name, for the field. Nothing is asked for it.
#[tauri::command(async)]
pub fn discover_find(q: String) -> Vec<Card> {
    let (b, q, disk, today) = (book(), norm(&q), on_disk(), Local::now().date_naive());
    if q.chars().count() < 2 { return vec![]; }
    let mut l: Vec<&Game> = b.games.values().filter(|g| norm(&g.name).contains(&q)).collect();
    l.sort_by_key(|g| (!norm(&g.name).starts_with(&q), std::cmp::Reverse(g.reviews)));
    l.into_iter().take(5).filter_map(|g| card(&b, &disk, None, g.id, String::new(), today)).collect()
}

/// The page of one game: what is known at once, what it needs from the PC, and others like it.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Needs { size: String, memory: String, graphics: String, asked: i32 }
#[derive(Serialize, Debug, Default)]
pub struct Page { needs: Option<Needs>, like: Vec<Card>, tags: Vec<String> }

/// "60 GB", from the lines the maker wrote.
fn needs(v: &Value) -> Needs {
    let html = v["pc_requirements"]["minimum"].as_str().unwrap_or("");
    let of = |names: &[&str]| names.iter().find_map(|n| html.split_once(&format!("<strong>{n}:</strong>")).map(|x| plain(x.1.split("</li>").next().unwrap_or(""), 90))).unwrap_or_default();
    // "12 GB RAM", "60 GB available space": only the size, and nothing when it is no size
    let amount = |s: String| { let w: Vec<&str> = s.split_whitespace().collect(); w.windows(2).find(|w| w[0].parse::<f64>().is_ok() && ["GB", "MB", "TB"].contains(&w[1].trim_end_matches([',', '.']))).map(|w| format!("{} {}", w[0], w[1].trim_end_matches([',', '.']))).unwrap_or_default() };
    let spaced = |s: String| { let mut o = String::new(); let mut last = ' '; for c in s.chars() { if c.is_alphabetic() && last.is_ascii_digit() { o.push(' '); } o.push(c); last = c; } o };
    Needs { size: amount(spaced(of(&["Storage", "Hard Drive", "Hard Disk Space"]))), memory: amount(spaced(of(&["Memory"]))), graphics: cut(&of(&["Graphics", "Video Card"]), 60), asked: 0 }
}

#[tauri::command(async)]
pub fn discover_game(id: u32) -> Page {
    let (b, m, disk, today) = (book(), mine(), on_disk(), Local::now().date_naive().num_days_from_ce());
    let Some(g) = b.games.get(&id) else { return Page::default() };
    // the same two words Steam puts first, or it is no other game like this one
    let like = like(&b.games, &[(g.name.clone(), 1.0)], |x| x.id != id && !x.soon && x.percent >= 75 && x.reviews >= 300 && x.pics.contains_key("wide") && !m.known.contains(&norm(&x.name)) && norm(&x.name) != norm(&g.name));
    let page = |needs| Page { needs, tags: g.tags.iter().take(5).filter_map(|t| b.tags.get(t).cloned()).collect(), like: like_cards(&b, &disk, &m, &like) };
    let file = dir().join("needs.json");
    let all: BTreeMap<u32, Needs> = load(&file).unwrap_or_default();
    if let Some(n) = all.get(&id).filter(|n| today - n.asked < 30) { return page(Some(n.clone())); }
    let Ok(v) = get("discover-needs.json", &with(&format!("{SHOP}/api/appdetails"), &[("appids", &id.to_string()), ("l", "english")]), 3).and_then(|t| json(&t)) else { return page(all.get(&id).cloned()) };
    let d = &v[id.to_string()]["data"];
    if !d.is_object() { return page(all.get(&id).cloned()); }
    let n = Needs { asked: today, ..needs(d) };
    static ONE: Mutex<()> = Mutex::new(()); // only for the save: a slow answer for one game must not hold up the page of the next
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    if let Ok(mut all) = load::<BTreeMap<u32, Needs>>(&file) {
        all.retain(|_, n| today - n.asked < 30);
        all.insert(id, n.clone());
        let _ = serde_json::to_string(&all).map(|t| write_atomic(&file, &t));
    }
    page(Some(n))
}
fn like_cards(b: &Book, disk: &HashMap<String, String>, m: &Mine, like: &[(u32, String, f64)]) -> Vec<Card> { like.iter().take(12).filter_map(|x| card(b, disk, Some(m), x.0, String::new(), Local::now().date_naive())).collect() }

// ---- Pictures ----

fn ok_name(what: &str) -> bool { ["wide", "tall", "hero"].contains(&what) || what.strip_prefix("shot").is_some_and(|n| n.parse::<u8>().is_ok_and(|n| n < 10)) }
fn picture(b: &Book, id: u32, what: &str) -> Option<String> {
    if !ok_name(what) { return None; }
    let url = match b.games.get(&id) { Some(g) => g.pics.get(what)?.clone(), None => b.free.iter().find(|f| epic_id(&f.title) == id).filter(|_| what == "wide")?.pic.clone() };
    net::picture(&pictures(), &format!("{id}-{what}"), &url)
}
/// One picture of a game: the file, fetched the first time. None when it cannot come.
#[tauri::command(async)]
pub fn discover_picture(id: u32, what: String) -> Option<String> { picture(&book(), id, &what) }

/// What comes stands upright on the page, as a poster does.
fn shape(b: &Book, row: &str, id: u32) -> &'static str { if row == "soon" && b.games.get(&id).is_some_and(|g| g.pics.contains_key("tall")) { "tall" } else { "wide" } }

/// What the page shows first, before it is opened: the large ones on top and the beginning of each row.
fn first_pictures(b: &Book) {
    let (top, rows) = lay(b, &mine(), Local::now().date_naive());
    let jobs: Vec<(u32, &str)> = top.iter().map(|x| (x.0, "hero")).chain(rows.iter().flat_map(|r| r.1.iter().map(|x| (x.0, shape(b, r.0, x.0))))).chain(b.free.iter().map(|f| (epic_id(&f.title), "wide"))).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| for _ in 0..4 { s.spawn(|| while let Some((i, k)) = jobs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) { picture(b, *i, k); }); });
}
/// Pictures of games that left the lists go, and those of a page he opened after a month. 
fn prune(b: &Book) {
    let free: HashSet<u32> = b.free.iter().map(|f| epic_id(&f.title)).collect();
    for f in fs::read_dir(pictures()).into_iter().flatten().flatten().map(|f| f.path()) {
        let name = crate::library::stem(&f);
        let Some((id, what)) = name.split_once('-').and_then(|(i, w)| Some((i.parse::<u32>().ok()?, w))) else { continue };
        let age = fs::metadata(&f).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).map_or(0, |d| d.as_secs() / 86400);
        if (age >= 1 && !b.games.contains_key(&id) && !free.contains(&id)) || (age >= 30 && what.starts_with("shot")) || age >= 90 { let _ = fs::remove_file(&f); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day_of(s: &str) -> NaiveDate { s.parse().unwrap() }
    fn game(id: u32, name: &str, tags: &[u32], percent: u32) -> Game {
        Game { id, name: name.into(), text: "Two lines about it.".into(), tags: tags.into(), percent, reviews: 5000, date: "2020-01-01".into(), film: "f".into(), pics: ["wide", "hero", "tall"].iter().map(|k| (k.to_string(), format!("https://a.example/{id}-{k}.jpg"))).collect(), ..Game::default() }
    }
    fn nobody() -> Mine { Mine { known: HashSet::new(), planned: HashSet::new(), own: vec![] } }

    #[test]
    fn a_free_game_has_its_last_day() {
        let at = |s: &str| s.parse::<DateTime<Utc>>().unwrap().with_timezone(&Local);
        let v = json(&get("epic.json", "", 1).unwrap()).unwrap();
        let l = read_free(&v, at("2026-12-22T08:00:00Z"));
        assert_eq!(l.iter().map(|f| (f.title.as_str(), f.until.clone(), f.url.as_str())).collect::<Vec<_>>(), [("Sample Quest", at("2026-12-24T16:00:00Z").date_naive().to_string(), "https://store.epicgames.com/en-US/p/sample-quest-1a2b")], "not next week's, not one that is only cheaper");
        assert!(read_free(&v, at("2027-01-22T08:00:00Z")).is_empty() && read_free(&Value::Null, at("2026-12-22T08:00:00Z")).is_empty());
    }

    #[test]
    fn a_game_is_read_from_the_shop() {
        let l = ask(&[1, 2, 3, 4], "gb").unwrap();
        assert_eq!(l.iter().map(|g| g.name.as_str()).collect::<Vec<_>>(), ["Copper Cart: Remade - Gold", "Moss Kingdom 2"], "nothing for adults only, and no tool pack");
        let (a, b) = (&l[0], &l[1]);
        assert_eq!((a.price.as_str(), a.was.as_str(), a.off, a.percent, a.reviews, a.maker.as_str()), ("£5.99", "£11.99", 50, 96, 12345, "Sample Works"));
        assert_eq!(a.pics["wide"], "https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/1/capsule_616x353.jpg?t=1");
        assert_eq!(a.pics["shot0"], "https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/1/ss_a.1920x1080.jpg?t=1");
        assert!(a.film.ends_with("/1/hls.m3u8") && a.clip.ends_with("/1/micro.webm") && a.deck && a.linux && !a.mac && !a.soon);
        assert_eq!((b.soon, b.about.as_str(), b.price.as_str(), b.off), (true, "March 2027", "", 0));
    }

    #[test]
    fn what_he_plays_leads_to_what_is_like_it() {
        let mut b = Book::default();
        // 1 to 3: a kind of his. 10 to 19: another kind. Nearly all have the word 99.
        for g in [game(1, "Hades", &[5, 6, 99], 98), game(2, "Near One", &[5, 6, 99], 90), game(3, "Half Near", &[5, 7, 99], 90)] { b.games.insert(g.id, g); }
        for i in 10..20 { b.games.insert(i, game(i, &format!("Far {i}"), &[8, 9, 99], 99)); }
        let got = like(&b.games, &[("Hades".into(), 2.0)], |_| true);
        assert_eq!(got.iter().map(|x| (x.0, x.1.as_str())).collect::<Vec<_>>(), [(2, "Hades"), (3, "Hades")], "his own is not in it, and a word that all have says nothing");
        assert!(like(&b.games, &[("Unknown".into(), 2.0)], |_| true).is_empty());
        assert!(like(&b.games, &[("Hades".into(), -1.0)], |_| true).is_empty(), "a game he did not like leads nowhere");
        for i in 30..40 { b.games.insert(i, game(i, &format!("Same {i}"), &[5, 6, 99], 90)); }
        assert_eq!(like(&b.games, &[("Hades".into(), 2.0)], |_| true).len(), 5, "no more than five because of one game");
    }

    #[test]
    fn the_page_has_no_game_twice_and_none_of_his() {
        let today = day_of("2026-12-27");
        let mut b = Book::default();
        for i in 1..=40u32 {
            let mut g = game(i, &format!("Game {i}"), &[i % 5, 50], 90);
            match i { 1..=10 => { g.date = "2026-12-20".into(); b.new.push(i); }
                11..=20 => { (g.soon, g.date, g.percent) = (true, format!("2027-01-{:02}", 31 - i), 0); b.soon.push(i); }
                21..=30 => { (g.off, g.until) = (60, "2027-01-02".into()); b.cheap.push(i); }
                _ => b.played.push((i, 1000 - u64::from(i))) }
            b.games.insert(i, g);
        }
        b.games.get_mut(&22).unwrap().until = "2026-12-26".into();
        let mut m = nobody();
        m.known.insert(norm("Game 1"));
        m.planned.insert(norm("Game 23"));
        let (top, rows) = lay(&b, &m, today);
        let ids: Vec<&str> = rows.iter().map(|r| r.0).collect();
        assert_eq!(ids, ["new", "soon", "played", "cheap"]);
        let mut all: Vec<u32> = rows.iter().flat_map(|r| r.1.iter().map(|x| x.0)).collect();
        let n = all.len(); all.sort(); all.dedup();
        assert_eq!(all.len(), n, "a game stands in one row");
        assert!(!all.contains(&1) && !all.contains(&22), "his own, and a sale that is over");
        assert_eq!(rows[0].1[0], (23, "plan".to_string()), "one he planned has a lower price: it leads the first row");
        assert!(top.len() == 6 && rows.iter().all(|r| r.1.iter().all(|x| x.1 == "plan" || !top.contains(x))));
        assert!(rows[2].1[0].1.starts_with("played 9"));
        assert!(b.games[&rows[1].1[0].0].date < b.games[&rows[1].1[1].0].date, "the nearest day first");
        assert!(lay(&Book::default(), &nobody(), today).1.is_empty());
        assert_eq!((shape(&b, "soon", 11), shape(&b, "new", 2), shape(&b, "soon", 999)), ("tall", "wide", "wide"));
    }

    #[test]
    fn a_free_game_keeps_its_own_number() {
        let free = |t: &str| Free { title: t.into(), until: "2027-01-02".into(), url: "https://e.example/".into(), pic: format!("https://a.example/{t}.jpg") };
        let id = |b: &Book, t: &str| view(b, &nobody(), day_of("2026-12-27"), false).rows[0].cards.iter().find(|c| c.game.name == t).unwrap().game.id;
        let (a, b) = (Book { free: vec![free("One"), free("Two")], ..Book::default() }, Book { free: vec![free("Two"), free("Three")], ..Book::default() });
        assert_eq!(id(&a, "Two"), id(&b, "Two"), "the picture of a game is found again under it");
        assert!(id(&a, "One") != id(&b, "Three") && id(&a, "One") >= EPIC, "the first of next week is not the first of this week");
    }

    #[test]
    fn a_sale_that_ended_shows_the_old_price_again() {
        let mut b = Book::default();
        b.games.insert(7, Game { price: "£5.00".into(), was: "£20.00".into(), off: 75, until: "2027-01-04".into(), ..game(7, "Moss", &[1], 90) });
        let mut m = nobody();
        m.planned.insert(norm("Moss"));
        let at = |d: &str| { let c = card(&b, &HashMap::new(), None, 7, String::new(), day_of(d)).unwrap().game; (c.price, c.was, c.off, lay(&b, &m, day_of(d)).1.len()) };
        assert_eq!(at("2027-01-04"), ("£5.00".into(), "£20.00".into(), 75, 1));
        assert_eq!(at("2027-01-05"), ("£20.00".into(), String::new(), 0, 0), "and it leads no row as a cheaper one of his plan");
    }

    #[test]
    fn a_free_game_of_his_plan_is_told_once() {
        let today = day_of("2026-12-27");
        let mut b = Book { free: vec![Free { title: "Moss".into(), until: "2027-01-02".into(), url: "https://e.example/".into(), pic: "https://a.example/m.jpg".into() }], ..Book::default() };
        b.games.insert(7, Game { off: 75, until: "2027-01-04".into(), ..game(7, "Moss", &[1], 90) });
        let mut m = nobody();
        m.known.insert(norm("Moss"));
        assert!(view(&b, &m, today, false).rows.is_empty(), "he has it");
        m.planned.insert(norm("Moss"));
        let v = view(&b, &m, today, false);
        assert_eq!(v.rows.iter().flat_map(|r| r.cards.iter().map(|c| (r.id.as_str(), c.why.as_str()))).collect::<Vec<_>>(), [("cheap", "free 2027-01-02")]);
    }

    #[test]
    fn the_lists_come_once_a_day() {
        let b = Book { made: 100, tried: 100, known: 98, ..Book::default() };
        assert!(!due(&b, 100, true) && due(&b, 101, false) && due(&b, 105, true));
        assert!(!due(&Book { tried: 101, ..b.clone() }, 101, false), "tried today: only he asks again");
        assert!(due(&Book { tried: 101, ..b }, 101, true) && due(&Book::default(), 5, false));
    }

    #[test]
    fn a_shop_that_does_not_answer_is_asked_once_a_day() {
        let mut b = Book { made: 100, tried: 100, known: 100, country: "gb".into(), ..Book::default() };
        assert_eq!(begin(&mut b, "gb", 100, true), None);
        assert_eq!(begin(&mut b, "pt", 100, false), Some(true), "another country has other prices");
        // Nothing came. The background looks again every 20 minutes.
        assert_eq!(begin(&mut b, "pt", 100, false), None);
        assert_eq!((begin(&mut b, "pt", 100, true), begin(&mut b, "pt", 101, false)), (Some(true), Some(true)), "he asks, or it is the next day");
        let mut first = Book::default();
        assert_eq!((begin(&mut first, "gb", 100, false), begin(&mut first, "gb", 100, false)), (Some(true), None));
    }

    #[test]
    fn a_held_file_is_not_an_empty_one() {
        use std::os::windows::fs::OpenOptionsExt;
        let f = std::env::temp_dir().join(format!("lifeos-discover-{}.json", std::process::id()));
        let _ = fs::remove_file(&f);
        assert_eq!(load(&f), Ok(Book::default()));
        fs::write(&f, "{\"made\":5}").unwrap();
        let held = fs::OpenOptions::new().read(true).share_mode(0).open(&f).unwrap();
        assert!(load::<Book>(&f).is_err());
        drop(held);
        assert_eq!(load::<Book>(&f).unwrap().made, 5);
        let _ = fs::remove_file(&f);
    }

    #[test]
    fn needs_and_names_are_read() {
        let v = json!({ "pc_requirements": { "minimum": "<ul><li><strong>Memory:</strong> 12 GB RAM<br></li><li><strong>Graphics:</strong> Sample 1060 3GB</li><li><strong>Storage:</strong> 60GB available space</li></ul>" } });
        let n = needs(&v);
        assert_eq!((n.size.as_str(), n.memory.as_str(), n.graphics.as_str()), ("60 GB", "12 GB", "Sample 1060 3GB"));
        assert_eq!(needs(&json!({ "pc_requirements": [] })), Needs::default());
        assert!(ok_name("wide") && ok_name("shot3") && !ok_name("shot10") && !ok_name("../wide") && !ok_name("shot"));
        assert_eq!(read_played(&json!({ "response": { "ranks": [{ "appid": 7, "peak_in_game": 12 }, { "appid": 8 }] } })), [(7, 12)]);
    }

    /// The real shops, once: `LIFEOS_UPDATES_LIVE=1 cargo test discover_live -- --ignored`. It leaves its files in LOCALAPPDATA.
    #[test]
    #[ignore]
    fn discover_live() {
        run(true).unwrap();
        let b = book();
        let m = Mine { known: ["hades", "celeste"].map(norm).into(), planned: HashSet::new(), own: vec![("Hades".into(), 3.0), ("Celeste".into(), 2.0), ("ELDEN RING".into(), 2.5), ("Forza Horizon 5".into(), 2.0)] };
        let v = view(&b, &m, Local::now().date_naive(), false);
        for r in &v.rows { println!("## {} {}", r.id, r.cards.iter().map(|c| format!("{} ({} {}% {} {})", c.game.name, c.why, c.game.percent, c.game.date, c.game.price)).collect::<Vec<_>>().join(", ")); }
        println!("top {:?}\nkinds {:?}\n{} games", v.top.iter().map(|c| &c.game.name).collect::<Vec<_>>(), v.kinds.iter().map(|k| format!("{} {}", k.name, k.n)).collect::<Vec<_>>(), b.games.len());
        for c in v.top.iter().take(2) { for n in 0..10 { picture(&b, c.game.id, &format!("shot{n}")); } }
        let pages: BTreeMap<u32, Page> = v.top.iter().map(|c| (c.game.id, discover_game(c.game.id))).collect();
        let kinds: BTreeMap<u32, Vec<Card>> = v.kinds.iter().take(3).map(|k| (k.id, of_kind(&b, &m, k.id).into_iter().take(120).filter_map(|g| card(&b, &HashMap::new(), None, g.id, String::new(), Local::now().date_naive())).collect())).collect();
        fs::write(dir().join("page.json"), json!({ "view": v, "pages": pages, "kinds": kinds }).to_string()).unwrap();
        assert!(v.rows.len() >= 5 && v.top.len() >= 4);
    }
}
