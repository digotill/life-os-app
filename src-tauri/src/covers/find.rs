//! Looks for pictures of a title on the web: for the picker, and for a title that has none.
//! The choice: only sources that any program may ask with no key and no account. Steam's store for games, TVmaze for series, AniList for
//! anime and manga, Open Library for comics, and the first picture of a Wikipedia page for films and the rest. Not iTunes: its terms
//! allow a cover only as an advert for Apple's shop. The picker also shows what `web`
//! finds for the words in its field. Not Bing: it reads only the first word of a program. A game that Steam does not have gets its wide
//! picture from Wallhaven by itself.

use super::brave;
use super::{steam_file, steam_items, steam_list, AGENT};
use crate::foryou::{clean, fake, norm, UA};
use crate::services;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

pub(super) type R<T> = Result<T, String>;

/// One picture: `small` is the preview (`cover_thumb` gets it, so the page loads nothing from the web), and the fallback when the full
/// one will not download. `w` and `h` are the full picture's size, 0 when the source does not say it: those are covers, so they stand.
#[derive(Serialize, Debug, Clone, PartialEq, Default)]
pub struct Hit { pub small: String, pub full: String, pub title: String, pub site: String, pub w: u32, pub h: u32, /** of the very title that was asked for, and of its kind */ pub(super) sure: bool }

#[derive(Serialize, Debug, Default)]
pub struct Found {
    /** the title itself first, whatever its shape, then others of the right shape */ pub hits: Vec<Hit>,
    /** the one to take without a question. A wrong picture is worse than none, so it is of the very title, and of the shape asked for */ pub best: Option<Hit>,
    /** every source answered: without `best` there is none */ pub all: bool,
    /** a source has a title of this name, with or without a picture */ #[serde(skip)] pub known: bool,
}

/// The places these pictures come from. They are told that Life OS asks.
pub(super) const OPEN: [&str; 8] = ["api.openverse.org/", "static.tvmaze.com/", "s4.anilist.co/", "upload.wikimedia.org/", "thumb.wikimedia.org/", "covers.openlibrary.org/", "th.wallhaven.cc/", "w.wallhaven.cc/"];

type Source = fn(&str, &str) -> R<Vec<Hit>>;

pub fn find(title: &str, kind: &str, wide: bool) -> R<Found> {
    let title = clean(title, 140);
    if title.is_empty() { return Err("Type what to look for.".into()); }
    let ask: &[Source] = match kind {
        "game" => &[steam, wiki],
        "show" | "series" => &[tvmaze, wiki],
        "anime" => &[anilist, tvmaze],
        "manga" => &[anilist, library],
        "comic" => &[library, wiki],
        "read" => &[anilist, library, wiki],
        "watch" => &[wiki, tvmaze, anilist], // a listed title with no type
        "movie" => &[wiki],
        "place" => &[super::commons::place],
        "recipe" => &[super::commons::photos, wiki],
        _ => &[wiki, tvmaze],
    };
    let got = std::thread::scope(|s| {
        let all: Vec<_> = ask.iter().map(|go| s.spawn(|| go(&title, kind))).collect();
        all.into_iter().map(|t| t.join().unwrap_or_else(|_| Err("The search stopped.".into()))).collect()
    });
    let mut found = gather(got, wide)?;
    // The top of a page is wider than a small picture: a film or a series with only that looks on, and keeps it when nothing better comes.
    let watch = ["movie", "show", "series", "anime"].contains(&kind);
    if wide && (kind == "game" && found.best.is_none() || watch && found.best.as_ref().is_none_or(|h| h.w < 1600)) {
        match wallhaven(&title, kind, true) {
            Ok(hits) => found.best = hits.into_iter().find(|h| h.h >= 300).map(|h| Hit { sure: true, ..h }).or(found.best),
            Err(_) => found.all = false,
        }
        if found.best.is_none() {
            match brave::wide(&title, kind) {
                Some(Ok(hit)) => found.best = hit,
                Some(Err(_)) => found.all = false,
                None => {} // no key
            }
        }
    }
    Ok(found)
}

pub(super) fn gather(got: Vec<R<Vec<Hit>>>, wide: bool) -> R<Found> {
    let all = got.iter().all(Result::is_ok);
    let failed = got.iter().find_map(|g| g.as_ref().err()).cloned();
    let mut hits: Vec<Hit> = got.into_iter().flatten().flatten().collect();
    let known = hits.iter().any(|h| h.sure);
    let mut seen = HashSet::new();
    hits.retain(|h| !h.full.is_empty() && seen.insert(h.full.clone()));
    if let (true, Some(e)) = (hits.is_empty(), failed) { return Err(format!("{e} You can paste a picture or a link with Ctrl+V.")); }
    hits.sort_by_key(|h| (!h.sure, !fits(h, wide)));
    let best = hits.first().filter(|h| h.sure && fits(h, wide) && (h.h == 0 || h.h >= 300)).cloned();
    hits.truncate(40);
    Ok(Found { hits, best, all, known })
}

/// About the shape of a poster, or of a wide picture: a shop's header is a little too long, a logo far too long.
pub(super) fn fits(h: &Hit, wide: bool) -> bool {
    if h.w == 0 || h.h == 0 { return !wide; }
    let r = f64::from(h.w) / f64::from(h.h);
    if wide { (1.4..2.3).contains(&r) } else { (0.55..0.8).contains(&r) }
}

// ---- The same title ----

/// The letters of a name without what stands in brackets, and the year that stands there: "Heat (1995 film)" is heat, 1995.
fn name_year(s: &str) -> (String, u32) {
    let (mut out, mut inside, mut deep) = (String::new(), String::new(), 0);
    for c in s.chars() {
        match c { '(' | '[' => deep += 1, ')' | ']' if deep > 0 => deep -= 1, _ if deep > 0 => inside.push(c), _ => out.push(c) }
    }
    (norm(&out), year_in(&inside))
}
pub(super) fn year_in(s: &str) -> u32 {
    s.split(|c: char| !c.is_ascii_digit()).filter(|w| w.len() == 4).filter_map(|w| w.parse().ok()).find(|y| (1900..2100).contains(y)).unwrap_or(0)
}
/// Whether `has`, of `year` (0 when nobody says), is the title that was asked for. The names must be the same, and so must the years
/// when both say one; two countries can be a year apart. "Heat 1995" is a file's name for Heat, but "Blade Runner 2049" is a name.
pub(super) fn same(asked: &str, has: &str, year: u32) -> bool {
    let ((want, when), (name, there)) = (name_year(asked), name_year(has));
    let year = if there > 0 { there } else { year };
    if want.is_empty() || name.is_empty() { return false; }
    if want == name { return when == 0 || year == 0 || when.abs_diff(year) <= 1; }
    asked.trim().rsplit_once(' ').is_some_and(|(rest, y)| y.len() == 4 && year > 0 && year_in(y).abs_diff(year) <= 1 && name_year(rest).0 == name)
}

// ---- The web ----

/// One question, `gap` milliseconds after the last one to the same source.
pub(super) fn get(who: &'static str, gap: u64, url: &str, ask: &[(&str, &str)]) -> R<Value> { get_as(who, &format!("cover-{}.json", who.to_lowercase().replace(' ', "-")), gap, url, ask) }
/// The same, with the name of the made-up answer that a test window reads.
pub(super) fn get_as(who: &'static str, file: &str, gap: u64, url: &str, ask: &[(&str, &str)]) -> R<Value> {
    rest(who, gap);
    let t = services::web(who, file, || AGENT.get(url).config().http_status_as_error(false).build()
        .query_pairs(ask.iter().copied()).header("User-Agent", UA).header("Accept", "application/json").call())?;
    read(who, &t)
}
pub(super) fn read(who: &str, text: &str) -> R<Value> { serde_json::from_str(text).map_err(|_| no_list(who)) }
pub(super) fn no_list(who: &str) -> String { format!("{who} gave no list. Try again later.") }

pub(super) fn rest(who: &'static str, gap: u64) {
    static NEXT: LazyLock<Mutex<HashMap<&str, Instant>>> = LazyLock::new(Mutex::default);
    if fake().is_some() { return; }
    let now = Instant::now();
    let at = {
        let mut next = NEXT.lock().unwrap_or_else(|e| e.into_inner());
        let at = next.get(who).copied().unwrap_or(now).max(now);
        next.insert(who, at + Duration::from_millis(gap));
        at
    };
    std::thread::sleep(at - now);
}

pub(super) fn text(v: &Value) -> String { v.as_str().unwrap_or("").to_string() }
pub(super) fn size(v: &Value) -> u32 { v.as_u64().and_then(|n| u32::try_from(n).ok()).unwrap_or(0) }

// ---- Steam: what its own shop shows for these words. It names no limit for this address. ----

fn steam(title: &str, _: &str) -> R<Vec<Hit>> {
    let games = steam_list(&get("Steam", 500, "https://store.steampowered.com/api/storesearch/", &[("term", title), ("l", "english"), ("cc", "gb")])?)?;
    if games.is_empty() { return Ok(vec![]); }
    let items = steam_items(&games.iter().map(|g| g.0.as_str()).collect::<Vec<_>>()).map_err(|_| no_list("Steam"))?;
    Ok(steam_hits(&games, &read("Steam", &items)?, title))
}
fn steam_hits(games: &[(String, String)], items: &Value, title: &str) -> Vec<Hit> {
    let item = |id: &str| items["response"]["store_items"].as_array()?.iter().find(|i| i["appid"].as_u64().is_some_and(|n| n.to_string() == id));
    games.iter().filter_map(|(id, name)| Some((item(id)?, name))).flat_map(|(i, name)| {
        [("library_capsule_2x", "library_capsule", 600, 900), ("main_capsule", "", 616, 353), ("header", "", 460, 215)].into_iter().filter_map(move |(file, small, w, h)| {
            let full = steam_file(i, file)?;
            Some(Hit { small: steam_file(i, small).unwrap_or_else(|| full.clone()), full, title: name.clone(), site: "steampowered.com".into(), w, h, sure: same(title, name, 0) })
        })
    }).collect()
}

// ---- TVmaze: 20 questions in 10 seconds. Its data is free under CC BY-SA, which asks for its name: the picker shows it. ----

fn tvmaze(title: &str, _: &str) -> R<Vec<Hit>> {
    let shows = maze_shows(&get("TVmaze", 550, "https://api.tvmaze.com/search/shows", &[("q", title)])?, title)?;
    // All the pictures of the one that is meant, the wide ones too. Without them its main poster is still here.
    let Some((id, one)) = shows.iter().find(|s| s.1.sure).or(shows.first()) else { return Ok(vec![]) };
    let more = get("TVmaze", 550, &format!("https://api.tvmaze.com/shows/{id}/images"), &[]).map(|v| maze_pictures(&v, one)).unwrap_or_default();
    Ok(more.into_iter().chain(shows.iter().map(|s| s.1.clone())).collect())
}
fn maze_shows(v: &Value, title: &str) -> R<Vec<(u64, Hit)>> {
    Ok(v.as_array().ok_or_else(|| no_list("TVmaze"))?.iter().map(|r| &r["show"]).filter(|s| !s["genres"].as_array().is_some_and(|g| g.iter().any(|x| x == "Adult"))).filter_map(|s| {
        let name = text(&s["name"]);
        let sure = same(title, &name, year_in(s["premiered"].as_str().unwrap_or("")));
        Some((s["id"].as_u64()?, Hit { small: text(&s["image"]["medium"]), full: text(&s["image"]["original"]), title: name, site: "tvmaze.com".into(), sure, ..Hit::default() }))
    }).collect())
}
fn maze_pictures(v: &Value, show: &Hit) -> Vec<Hit> {
    let mut all: Vec<&Value> = v.as_array().into_iter().flatten().filter(|p| p["type"] == "poster" || p["type"] == "background").collect();
    all.sort_by_key(|p| p["main"] != true);
    let few = |sort: &str| all.iter().filter(|p| p["type"] == sort).take(12).collect::<Vec<_>>();
    few("poster").into_iter().chain(few("background")).map(|p| {
        let (big, small) = (&p["resolutions"]["original"], &p["resolutions"]["medium"]["url"]);
        Hit { small: text(if small.is_string() { small } else { &big["url"] }), full: text(&big["url"]), w: size(&big["width"]), h: size(&big["height"]), ..show.clone() }
    }).collect()
}

// ---- AniList: free for a program that sells nothing, 30 questions a minute. `services::turn` keeps all of Life OS under that. ----

fn anilist(title: &str, kind: &str) -> R<Vec<Hit>> {
    services::turn()?;
    let sort = if matches!(kind, "manga" | "read") { "type:MANGA,format_not:NOVEL" } else { "type:ANIME" };
    let query = format!("query($s:String){{Page(perPage:10){{media(search:$s,{sort},isAdult:false,sort:SEARCH_MATCH){{title{{english romaji native}} synonyms startDate{{year}} coverImage{{extraLarge large}} bannerImage}}}}}}");
    let t = services::web("AniList", "cover-anilist.json", || AGENT.post("https://graphql.anilist.co").config().http_status_as_error(false).build()
        .header("User-Agent", UA).header("Accept", "application/json").send_json(json!({ "query": query, "variables": { "s": title } })))?;
    ani_hits(&read("AniList", &t)?, title)
}
fn ani_hits(v: &Value, title: &str) -> R<Vec<Hit>> {
    let list = v["data"]["Page"]["media"].as_array().ok_or_else(|| no_list("AniList"))?;
    Ok(list.iter().flat_map(|m| {
        let names: Vec<&str> = ["english", "romaji", "native"].iter().map(|k| &m["title"][*k]).chain(m["synonyms"].as_array().into_iter().flatten()).filter_map(Value::as_str).collect();
        let sure = names.iter().any(|n| same(title, n, size(&m["startDate"]["year"])));
        let cover = Hit { small: text(&m["coverImage"]["large"]), full: text(&m["coverImage"]["extraLarge"]), title: names.first().copied().unwrap_or("").into(), site: "anilist.co".into(), sure, ..Hit::default() };
        // the banner of its page is a long strip, all there is of a manga that lies
        let banner = m["bannerImage"].as_str().map(|b| Hit { small: b.into(), full: b.into(), w: 1900, h: 400, ..cover.clone() });
        [Some(cover), banner].into_iter().flatten()
    }).collect())
}

// ---- Open Library: one question a second. A cover by its own number has no limit. ----

fn library(title: &str, _: &str) -> R<Vec<Hit>> {
    book_hits(&get("Open Library", 1100, "https://openlibrary.org/search.json", &[("q", title), ("fields", "title,cover_i,first_publish_year,subject"), ("limit", "30")])?, title)
}
fn book_hits(v: &Value, title: &str) -> R<Vec<Hit>> {
    let docs = v["docs"].as_array().ok_or_else(|| no_list("Open Library"))?;
    // a novel can have the name of a comic
    let drawn = |d: &Value| d["subject"].as_array().is_some_and(|l| l.iter().filter_map(Value::as_str).map(str::to_lowercase).any(|s| ["comic", "graphic novel", "manga"].iter().any(|w| s.contains(w))));
    Ok(docs.iter().filter(|d| drawn(d)).map(|d| {
        let name = text(&d["title"]);
        let at = |s: &str| d["cover_i"].as_u64().map(|n| format!("https://covers.openlibrary.org/b/id/{n}-{s}.jpg")).unwrap_or_default();
        Hit { small: at("M"), full: at("L"), sure: same(title, &name, size(&d["first_publish_year"])), title: name, site: "openlibrary.org".into(), ..Hit::default() }
    }).collect())
}

// ---- Wikipedia: the first picture of a page, the poster of a film or the cover or name of a game. One question after the other. ----

fn wiki(title: &str, kind: &str) -> R<Vec<Hit>> {
    let word = match kind { "movie" => " film", "show" | "series" => " television series", "game" => " video game", "comic" | "read" => " comic", _ => "" };
    let v = get("Wikipedia", 300, "https://en.wikipedia.org/w/api.php", &[("action", "query"), ("format", "json"), ("formatversion", "2"), ("generator", "search"), ("gsrsearch", &format!("{title}{word}")), ("gsrlimit", "15"),
        ("prop", "pageimages|description"), ("piprop", "thumbnail"), ("pithumbsize", "960"), ("pilimit", "15"), ("pilicense", "any")])?;
    wiki_hits(&v, title, kind)
}
fn wiki_hits(v: &Value, title: &str, kind: &str) -> R<Vec<Hit>> {
    if v.get("error").is_some() || (v.get("query").is_none() && v.get("batchcomplete").is_none()) { return Err(no_list("Wikipedia")); }
    let mut pages: Vec<&Value> = v["query"]["pages"].as_array().into_iter().flatten().filter(|p| about(p["description"].as_str().unwrap_or(""), kind)).collect();
    pages.sort_by_key(|p| p["index"].as_u64().unwrap_or(99));
    Ok(pages.into_iter().map(|p| {
        let (name, t) = (text(&p["title"]), &p["thumbnail"]);
        let full = text(&t["source"]);
        let sure = same(title, &name, year_in(p["description"].as_str().unwrap_or("")));
        // 330 is one of the sizes its server keeps ready, like 960
        Hit { small: full.replace("/960px-", "/330px-"), full, title: name, site: "wikipedia.org".into(), w: size(&t["width"]), h: size(&t["height"]), sure }
    }).collect())
}
/// Whether Wikipedia has a page of this very name with a place on the map: "Porto", and not "Mum's birthday".
pub(super) fn known_place(name: &str) -> R<bool> {
    on_map(&get("Wikipedia", 300, "https://en.wikipedia.org/w/api.php", &[("action", "query"), ("format", "json"), ("formatversion", "2"), ("redirects", "1"), ("titles", name), ("prop", "coordinates")])?)
}
fn on_map(v: &Value) -> R<bool> {
    let pages = v["query"]["pages"].as_array().ok_or_else(|| no_list("Wikipedia"))?;
    Ok(pages.iter().any(|p| p["coordinates"].as_array().is_some_and(|c| !c.is_empty())))
}
/// Whether the short line under a page's name speaks of a title of this kind, and not of the people who made one.
pub(super) fn about(line: &str, kind: &str) -> bool {
    let words: &[&str] = match kind {
        "movie" => &["film"], "show" | "series" => &["television", "tv", "series", "sitcom"], "game" => &["game"],
        "comic" | "read" => &["comic", "comics", "graphic", "manga", "webcomic"], "watch" => &["film", "television", "tv", "series", "sitcom", "anime"], _ => return true,
    };
    const PEOPLE: [&str; 20] = ["director", "filmmaker", "actor", "actress", "producer", "composer", "writer", "screenwriter", "critic", "artist", "cartoonist", "designer", "studio", "company", "developer", "publisher", "distributor", "character", "soundtrack", "award"];
    let line = line.to_lowercase();
    let said: Vec<&str> = line.split(|c: char| !c.is_alphanumeric()).collect();
    said.iter().any(|w| words.contains(w)) && !said.iter().any(|w| PEOPLE.contains(w))
}

// ---- The picker's field: a title of Life OS with its kind, or words of the user's own with none ----

type Words = fn(&str, &str, bool) -> R<Vec<Hit>>;
/// The sources that take free words, by the name the page asks them with, in the order of the picker. A new one goes in this list.
const WEB: [(&str, Words); 4] = [("brave", brave::words_of), ("wallhaven", wallhaven), ("commons", super::commons::words_of), ("openverse", super::openverse::words_of)];

pub fn web(source: &str, words: &str, kind: &str, wide: bool) -> R<Vec<Hit>> {
    let words = clean(words, 140);
    if words.is_empty() { return Err("Type what to look for.".into()); }
    WEB.iter().find(|w| w.0 == source).ok_or("There is no such source.")?.1(if kind.is_empty() && source != "brave" { no_format(&words) } else { &words }, kind, wide)
}

/// Typed words without the ones at both ends that only say what sort of picture it is: no picture there has them on its page.
fn no_format(words: &str) -> &str {
    const FORMAT: [&str; 20] = ["16:9", "9:16", "2:3", "4k", "8k", "hd", "1080p", "wallpaper", "wallpapers", "background", "poster", "posters", "cover", "covers", "picture", "pictures", "image", "images", "game", "games"];
    let mut w = words.trim();
    while let Some((rest, _)) = w.rsplit_once(' ').filter(|x| FORMAT.contains(&x.1.to_lowercase().as_str())) { w = rest.trim_end(); }
    while let Some((_, rest)) = w.split_once(' ').filter(|x| FORMAT.contains(&x.0.to_lowercase().as_str())) { w = rest.trim_start(); }
    w
}

// ---- Wallhaven: wallpapers, 45 questions a minute without a key. `purity=100` is the sort that anybody may see, nothing else is ever asked for. ----
// Its search takes every picture that has the words somewhere: "One Piece" is a manga and a swimsuit. So a title is looked up as a tag, and
// only pictures with that very tag come back, the ones seen most first. A title with no tag of its own gets none.

fn wallhaven(words: &str, kind: &str, wide: bool) -> R<Vec<Hit>> {
    let (word, groups): (&str, &[&str]) = match kind {
        "game" => ("game", &["Games"]),
        "movie" => ("movie", &["Movies"]),
        "show" | "series" => ("tv series", &["Television", "Movies", "Series"]),
        "anime" | "manga" => (kind, &["Series", "Characters"]),
        "comic" => ("comic", &["Comic Books & Graphic Novels", "Series", "Literature"]),
        "read" => ("", &["Series", "Comic Books & Graphic Novels", "Literature"]),
        "watch" => ("", &["Movies", "Television", "Series"]),
        _ => ("", &[]),
    };
    let list = |file: &str, q: &str, sort: &str| get_as("Wallhaven", file, 300, "https://wallhaven.cc/api/v1/search", &[("q", q), ("purity", "100"), ("ratios", if wide { "16x9" } else { "portrait" }), ("sorting", sort)]);
    let ids = |v: &Value| v["data"].as_array().into_iter().flatten().filter_map(|p| p["id"].as_str()).filter(|i| i.bytes().all(|b| b.is_ascii_alphanumeric())).take(3).map(str::to_string).collect::<Vec<_>>();
    let mut found = list("cover-wallhaven.json", format!("{words} {word}").trim(), "relevance")?;
    if ids(&found).is_empty() && !word.is_empty() { found = list("cover-wallhaven.json", words, "relevance")?; }
    let page = |id: &str| get_as("Wallhaven", "cover-wallhaven-one.json", 300, &format!("https://wallhaven.cc/api/v1/w/{id}"), &[]);
    for id in ids(&found) {
        let Some(t) = tag_of(&page(&id)?, words, groups) else { continue };
        let mut all = list("cover-wallhaven-tag.json", &format!("id:{t}"), "views")?;
        // a mixed picture is seen by the friends of all its titles, so it stands first
        if ids(&all).first().is_some_and(|i| page(i).is_ok_and(|p| mixed(&p))) { all["data"].as_array_mut().map(|l| l.remove(0)); }
        return wall_hits(&all, wide);
    }
    if groups.is_empty() { wall_hits(&found, wide) } else { Ok(vec![]) }
}
/// A poster with the figures of many films and games is a picture of none of them.
fn mixed(v: &Value) -> bool {
    v["data"]["tags"].as_array().is_some_and(|l| l.iter().filter(|t| ["Movies", "Games", "Television", "Series"].iter().any(|g| t["category"] == *g)).count() > 5)
}
/// The tag of this picture that is the title itself: by its name, else by one of its other names. With `groups` only one of those sorts, the first that fits.
fn tag_of(v: &Value, title: &str, groups: &[&str]) -> Option<u64> {
    let plain = |s: &str| norm(s.split('(').next().unwrap_or("")).replace(' ', "");
    let want = plain(title);
    let tags: Vec<&Value> = v["data"]["tags"].as_array().into_iter().flatten().filter(|t| t["purity"] == "sfw").collect();
    let hit = |by: &dyn Fn(&Value) -> bool| if groups.is_empty() { tags.iter().find(|t| by(t)).copied() } else { groups.iter().find_map(|g| tags.iter().find(|t| t["category"] == *g && by(t)).copied()) };
    if want.is_empty() { return None; }
    hit(&|t| plain(t["name"].as_str().unwrap_or("")) == want).or_else(|| hit(&|t| t["alias"].as_str().unwrap_or("").split(',').any(|a| plain(a) == want)))?["id"].as_u64()
}
fn wall_hits(v: &Value, wide: bool) -> R<Vec<Hit>> {
    let list = v["data"].as_array().ok_or_else(|| no_list("Wallhaven"))?;
    // One that is too big to download would be kept as its small preview. `large` is cut to 16:9, so a poster takes the one that is whole.
    Ok(list.iter().filter(|p| p["purity"] == "sfw" && p["file_size"].as_u64().is_some_and(|n| n <= super::BIG)).map(|p| {
        Hit { small: text(&p["thumbs"][if wide { "large" } else { "original" }]), full: text(&p["path"]), site: "wallhaven.cc".into(), w: size(&p["dimension_x"]), h: size(&p["dimension_y"]), ..Hit::default() }
    }).filter(|h| !h.small.is_empty() && !h.full.is_empty() && fits(h, wide)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &str) -> Value { serde_json::from_str(s).unwrap() }
    fn hit(title: &str, w: u32, h: u32, sure: bool) -> Hit { Hit { full: format!("https://x.test/{title}/{w}x{h}.jpg"), title: title.into(), w, h, sure, ..Hit::default() } }

    #[test]
    fn only_the_very_title_is_the_same() {
        for (asked, has, year) in [("Heat", "Heat (1995 film)", 0), ("Heat (1995)", "Heat", 1995), ("Heat 1995", "Heat (1995 film)", 1995), ("Heat (1996)", "Heat", 1995), ("Blade Runner 2049", "Blade Runner 2049", 2017),
            ("Tom Clancy's Rainbow Six Siege", "Tom Clancy’s Rainbow Six® Siege", 0), ("Pokemon Snap", "Pokémon Snap", 1999), ("進撃の巨人", "進撃の巨人", 2013)] { assert!(same(asked, has, year), "{asked} is {has}"); }
        for (asked, has, year) in [("Heat (1995)", "Heat (1986 film)", 0), ("Heat 1995", "Heat", 0), ("Heat 1995", "Heat", 1986), ("Heat", "Heatwave", 0), ("Tiny Racers", "Tiny Racers 2", 0), ("Blade Runner 2049", "Blade Runner", 1982), ("!!!", "", 0), ("Heat", "", 0)] {
            assert!(!same(asked, has, year), "{asked} is not {has} {year}");
        }
    }

    #[test]
    fn the_best_is_the_title_itself_in_the_right_shape() {
        let (other, poster, wide, logo) = (hit("Heatwave", 1000, 1500, false), hit("Heat", 250, 370, true), hit("Heat", 1280, 720, true), hit("Heat", 960, 200, true));
        let go = |l: &[&Hit], w: bool| gather(vec![Ok(l.iter().map(|h| (*h).clone()).collect())], w).unwrap();
        let f = go(&[&wide, &other, &logo, &poster], false);
        assert_eq!((f.best.as_ref(), f.hits.iter().map(|h| h.w).collect::<Vec<_>>(), f.all, f.known), (Some(&poster), vec![250, 1280, 960, 1000], true, true));
        assert_eq!(go(&[&poster, &logo, &wide], true).best.as_ref(), Some(&wide));
        for l in [&[&other, &logo][..], &[&other], &[&hit("Heat", 100, 150, true)]] { assert!(go(l, false).best.is_none(), "{l:?}"); }
        assert!(go(&[&hit("Heat", 0, 0, true)], false).best.is_some() && go(&[&hit("Heat", 0, 0, true)], true).best.is_none(), "a cover of no known size stands");
        // a page with no picture says that there is such a film
        let bare = Hit { full: String::new(), ..poster.clone() };
        assert!(go(&[&bare], false).known && go(&[&bare], false).hits.is_empty() && !go(&[&other], false).known);
    }

    #[test]
    fn a_source_that_is_down_is_not_an_empty_answer() {
        let down = || Err("AniList needs a short rest. Try again in a minute.".to_string());
        assert!(gather(vec![Ok(vec![]), down()], false).unwrap_err().ends_with("Ctrl+V."));
        assert!(!gather(vec![down(), Ok(vec![hit("Heat", 0, 0, true)])], false).unwrap().all);
        let none = gather(vec![Ok(vec![]), Ok(vec![])], false).unwrap();
        assert!(none.all && none.hits.is_empty() && none.best.is_none());
        assert!(find("  ", "movie", false).is_err());
        for bad in ["null", "{}", "[]", "\"busy\"", r#"{"errors":[{"status":500}],"data":null}"#, r#"{"error":{"code":"maxlag"}}"#] {
            assert!(wiki_hits(&v(bad), "Heat", "movie").is_err() && ani_hits(&v(bad), "Heat").is_err() && book_hits(&v(bad), "Heat").is_err(), "{bad}");
            assert!(steam_list(&v(bad)).is_err() && (bad == "[]" || maze_shows(&v(bad), "Heat").is_err()), "{bad}");
        }
    }

    // The samples are made up in the form each source writes about, not taken from it.

    #[test]
    fn steam_gives_each_game_in_three_shapes() {
        let games = steam_list(&v(r#"{"total":3,"items":[{"type":"app","name":"Hades II","id":2},{"type":"app","name":"Hades","id":1,"tiny_image":"x"},{"type":"app","name":"Gone","id":9}]}"#)).unwrap();
        assert_eq!(games[1], ("1".to_string(), "Hades".to_string()));
        let items = v(r#"{"response":{"store_items":[
            {"appid":1,"name":"Hades","assets":{"asset_url_format":"steam/apps/1/${FILENAME}?t=5","main_capsule":"capsule_616x353.jpg","header":"header.jpg","library_capsule":"library_600x900.jpg","library_capsule_2x":"library_600x900_2x.jpg"}},
            {"appid":2,"name":"Hades II","assets":{"asset_url_format":"steam/apps/2/${FILENAME}","header":"header.jpg"}},{"id":9,"success":15}]}}"#);
        let hits = steam_hits(&games, &items, "Hades");
        assert_eq!(hits.iter().map(|h| (h.title.as_str(), h.w, h.sure)).collect::<Vec<_>>(), [("Hades II", 460, false), ("Hades", 600, true), ("Hades", 616, true), ("Hades", 460, true)]);
        assert!(hits[1].full.ends_with("/steam/apps/1/library_600x900_2x.jpg?t=5") && hits[1].small.ends_with("/library_600x900.jpg?t=5") && hits[2].small == hits[2].full);
        assert_eq!(gather(vec![Ok(hits.clone())], true).unwrap().best.unwrap().w, 616);
        assert_eq!(gather(vec![Ok(hits)], false).unwrap().best.unwrap().w, 600);
        assert!(steam_list(&v(r#"{"total":0,"items":[]}"#)).unwrap().is_empty());
    }

    #[test]
    fn tvmaze_gives_the_posters_and_the_wide_pictures_of_a_show() {
        let shows = maze_shows(&v(r#"[{"score":1.2,"show":{"id":7,"name":"Tiny Show Stories","genres":[],"premiered":null,"image":null}},{"score":1,"show":{"id":8,"name":"X","genres":["Adult"],"image":null}},
            {"score":0.9,"show":{"id":5,"name":"Tiny Show","genres":["Drama"],"premiered":"2019-03-01","image":{"medium":"https://static.tvmaze.com/m/5.jpg","original":"https://static.tvmaze.com/o/5.jpg"}}}]"#), "Tiny Show (2019)").unwrap();
        assert_eq!(shows.iter().map(|s| (s.0, s.1.sure)).collect::<Vec<_>>(), [(7, false), (5, true)]);
        let all = maze_pictures(&v(r#"[{"id":1,"type":"background","main":false,"resolutions":{"original":{"url":"https://static.tvmaze.com/o/b.jpg","width":1920,"height":1080}}},
            {"id":2,"type":"poster","main":false,"resolutions":{"original":{"url":"https://static.tvmaze.com/o/2.jpg","width":680,"height":1000},"medium":{"url":"https://static.tvmaze.com/m/2.jpg","width":210,"height":295}}},
            {"id":3,"type":"poster","main":true,"resolutions":{"original":{"url":"https://static.tvmaze.com/o/5.jpg","width":1000,"height":1500},"medium":{"url":"https://static.tvmaze.com/m/5.jpg","width":210,"height":295}}},
            {"id":4,"type":"banner","main":false,"resolutions":{"original":{"url":"https://static.tvmaze.com/o/n.jpg","width":758,"height":140}}},{"id":6,"type":null,"main":false,"resolutions":{}}]"#), &shows[1].1);
        assert_eq!(all.iter().map(|h| (h.w, h.sure)).collect::<Vec<_>>(), [(1000, true), (680, true), (1920, true)], "the main poster first, no banner");
        assert!(all[0].small.ends_with("/m/5.jpg") && all[2].small.ends_with("/o/b.jpg"));
        assert!(maze_shows(&v("[]"), "x").unwrap().is_empty() && maze_pictures(&v("null"), &shows[1].1).is_empty());
    }

    #[test]
    fn anilist_knows_a_title_by_all_its_names() {
        let j = v(r#"{"data":{"Page":{"media":[
            {"title":{"english":"Tiny Titans Season 2","romaji":"Chiisana Kyojin 2","native":null},"synonyms":[],"startDate":{"year":2021},"coverImage":{"extraLarge":"https://s4.anilist.co/2.jpg","large":"https://s4.anilist.co/2m.jpg"},"bannerImage":null},
            {"title":{"english":null,"romaji":"Chiisana Kyojin","native":"小さな巨人"},"synonyms":["Tiny Titans"],"startDate":{"year":2019},"coverImage":{"extraLarge":"https://s4.anilist.co/1.jpg","large":"https://s4.anilist.co/1m.jpg"},"bannerImage":"https://s4.anilist.co/b1.jpg"}]}}}"#);
        for name in ["Tiny Titans", "chiisana kyojin", "小さな巨人", "Tiny Titans (2019)"] { assert_eq!(gather(vec![ani_hits(&j, name)], false).unwrap().best.unwrap().full, "https://s4.anilist.co/1.jpg", "{name}"); }
        let wide = gather(vec![ani_hits(&j, "Tiny Titans")], true).unwrap();
        assert!(wide.best.is_none() && wide.hits.iter().any(|h| h.full.ends_with("/b1.jpg")), "a strip is there to choose, and never taken");
        assert!(ani_hits(&v(r#"{"data":{"Page":{"media":[]}}}"#), "x").unwrap().is_empty());
    }

    #[test]
    fn open_library_gives_comics_and_no_novel_of_the_same_name() {
        let hits = book_hits(&v(r#"{"numFound":3,"docs":[{"title":"Saga","cover_i":1,"first_publish_year":1950,"subject":["Fiction"]},{"title":"Saga, Volume 2","cover_i":12,"subject":["Comic books, strips"]},
            {"title":"Saga","cover_i":11,"first_publish_year":2012,"subject":["Graphic novels","Space"]},{"title":"Saga","first_publish_year":2014,"subject":["Comics & graphic novels"]}]}"#), "Saga").unwrap();
        assert_eq!(hits.iter().map(|h| (h.full.as_str(), h.sure)).collect::<Vec<_>>(), [("https://covers.openlibrary.org/b/id/12-L.jpg", false), ("https://covers.openlibrary.org/b/id/11-L.jpg", true), ("", true)]);
        assert!(book_hits(&v(r#"{"numFound":0,"docs":[]}"#), "x").unwrap().is_empty());
    }

    #[test]
    fn wikipedia_gives_the_page_of_the_film_and_not_of_its_director() {
        let j = v(r#"{"batchcomplete":true,"query":{"pages":[
            {"pageid":3,"ns":0,"title":"Jo Example","index":1,"description":"American film director","thumbnail":{"source":"https://upload.wikimedia.org/jo.jpg","width":600,"height":900}},
            {"pageid":2,"ns":0,"title":"Heat (1986 film)","index":3,"description":"1986 film by Someone","thumbnail":{"source":"https://upload.wikimedia.org/w/en/h86.jpg","width":255,"height":384}},
            {"pageid":1,"ns":0,"title":"Heat (1995 film)","index":2,"description":"1995 film by Someone Else","thumbnail":{"source":"https://upload.wikimedia.org/w/en/thumb/h/960px-h.jpg","width":960,"height":1440}},
            {"pageid":4,"ns":0,"title":"Heat","index":4,"description":"Energy in transfer","thumbnail":{"source":"https://upload.wikimedia.org/sun.jpg","width":960,"height":960}}]}}"#);
        let best = |t: &str| gather(vec![wiki_hits(&j, t, "movie")], false).unwrap().best.map(|h| h.title);
        assert_eq!([best("Heat"), best("Heat (1986)"), best("Heat 1995"), best("Heat 2"), best("Jo Example")], [Some("Heat (1995 film)".into()), Some("Heat (1986 film)".into()), Some("Heat (1995 film)".into()), None, None]);
        let hits = wiki_hits(&j, "Heat", "movie").unwrap();
        assert_eq!((hits.len(), hits[0].small.as_str(), hits[1].small.as_str()), (2, "https://upload.wikimedia.org/w/en/thumb/h/330px-h.jpg", "https://upload.wikimedia.org/w/en/h86.jpg"));
        assert!(wiki_hits(&v(r#"{"batchcomplete":true}"#), "Heat", "movie").unwrap().is_empty(), "nothing found is an answer");
        for (line, kind, yes) in [("Online game platform", "game", true), ("American video game developer", "game", false), ("Film series", "movie", true), ("American comic book series", "comic", true), ("Fictional comic book character", "comic", false), ("Gambling town", "game", false), ("City", "", true)] { assert_eq!(about(line, kind), yes, "{line}"); }
    }

    #[test]
    fn wallhaven_gives_what_has_the_shape_and_may_be_seen_by_anybody() {
        let one = |id: &str, purity: &str, size: u64, w: u32, h: u32| format!(r#"{{"id":"{id}","purity":"{purity}","dimension_x":{w},"dimension_y":{h},"file_size":{size},"path":"https://w.wallhaven.cc/full/{id}.jpg","thumbs":{{"large":"https://th.wallhaven.cc/lg/{id}.jpg","original":"https://th.wallhaven.cc/orig/{id}.jpg"}}}}"#);
        let j = v(&format!(r#"{{"data":[{},{},{},{},{}],"meta":{{"total":5}}}}"#, one("a", "sfw", 9, 1920, 1080), one("b", "sketchy", 9, 1920, 1080), one("c", "sfw", 99 << 20, 7680, 4320), one("d", "sfw", 9, 2000, 3000), one("e", "sfw", 9, 800, 3000)));
        let hits = wall_hits(&j, true).unwrap();
        assert_eq!(hits.iter().map(|h| (h.full.as_str(), h.small.as_str(), h.w, h.h, h.sure)).collect::<Vec<_>>(), [("https://w.wallhaven.cc/full/a.jpg", "https://th.wallhaven.cc/lg/a.jpg", 1920, 1080, false)]);
        assert_eq!(wall_hits(&j, false).unwrap().iter().map(|h| h.small.as_str()).collect::<Vec<_>>(), ["https://th.wallhaven.cc/orig/d.jpg"], "a strip is no poster");
        assert!(wall_hits(&v(r#"{"data":[]}"#), true).unwrap().is_empty() && wall_hits(&v(r#"{"error":"Too Many"}"#), true).is_err() && web("wallhaven", "  ", "", true).is_err() && web("bing", "x", "", true).is_err());
        for host in ["https://w.wallhaven.cc/full/a.jpg", "https://th.wallhaven.cc/lg/a.jpg"] { assert!(OPEN.iter().any(|h| host.trim_start_matches("https://").starts_with(h))); }
    }

    #[test]
    fn only_a_place_on_the_map_is_a_place() {
        assert!(on_map(&v(r#"{"batchcomplete":true,"query":{"pages":[{"pageid":1,"title":"Sampleton","coordinates":[{"lat":38.7,"lon":-9.1,"primary":true,"globe":"earth"}]}]}}"#)).unwrap());
        for no in [r#"{"batchcomplete":true,"query":{"pages":[{"pageid":1,"title":"Birthday"}]}}"#, r#"{"batchcomplete":true,"query":{"pages":[{"title":"Qwxz","missing":true}]}}"#] { assert!(!on_map(&v(no)).unwrap(), "{no}"); }
        assert!(on_map(&v("{}")).is_err());
    }

    #[test]
    fn words_that_only_say_the_format_go_and_the_others_stay() {
        for (typed, asked) in [("Hypixel game 16:9 wallpaper", "Hypixel"), ("4K red tulips field", "red tulips field"), ("a game of chess", "a game of chess"), ("Re:Zero anime", "Re:Zero anime"), ("Wallpaper", "Wallpaper")] { assert_eq!(no_format(typed), asked); }
    }

    #[test]
    fn a_title_is_one_tag_by_its_name_then_by_another_name() {
        let t = v(r#"{"data":{"tags":[{"id":1,"name":"SkyBlock","alias":"hypixel,Minecraft","category":"Games","purity":"sfw"},{"id":2,"name":"Minecraft","alias":"","category":"Games","purity":"sfw"},
            {"id":3,"name":"Dune (series)","alias":"","category":"Literature","purity":"sfw"},{"id":4,"name":"Dune (movie)","alias":"dune part 2","category":"Movies","purity":"sfw"},{"id":5,"name":"one-piece swimsuit","alias":"","category":"Clothing","purity":"sfw"},
            {"id":6,"name":"Baldur's Gate 3","alias":"","category":"Games","purity":"sketchy"}]}}"#);
        let games: &[&str] = &["Games"];
        for (title, groups, want) in [("Minecraft", games, Some(2)), ("Hypixel", games, Some(1)), ("Dune", &["Movies"][..], Some(4)), ("Dune", games, None), ("dune", &[][..], Some(3)), ("One Piece", &[][..], None), ("Baldurs Gate 3", games, None), ("", &[][..], None)] {
            assert_eq!(tag_of(&t, title, groups), want, "{title}");
        }
        assert_eq!(tag_of(&v(r#"{"error":"Nothing here"}"#), "Dune", games), None);
        let many = |n: usize| v(&format!(r#"{{"data":{{"tags":[{}]}}}}"#, vec![r#"{"category":"Movies"}"#; n].join(",")));
        assert!(!mixed(&t) && !mixed(&many(5)) && mixed(&many(6)));
    }

    /// What the picker and a folder of clips get on the real web, written as a list to look at: `LIFEOS_LOOK=<file> cargo test live_picker -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn live_picker_has_pictures() {
        let (mut bad, mut look) = (vec![], vec![]);
        let mut keep = |name: String, hits: &[Hit]| look.push(json!({ "name": name, "hits": hits }));
        for (words, kind, wide) in [("Roblox", "game", true), ("Valheim", "game", true), ("Dune", "movie", false), ("Arrival", "movie", false), ("Cowboy Bebop", "anime", false), ("One Piece", "manga", false), ("Severance", "show", true),
            ("Hypixel game 16:9 wallpaper", "", true), ("Rio de Janeiro Christ the Redeemer", "", true), ("red tulips field", "", true), ("neon city at night", "", true), ("golden retriever puppy", "", false)] {
            for (source, _) in &WEB[1..] { // Brave needs a key
                let at = Instant::now();
                let got = web(source, words, kind, wide);
                println!("{words} [{kind}] wide {wide}, {source}: {:?} in {} ms", got.as_ref().map(Vec::len), at.elapsed().as_millis());
                match got {
                    Ok(l) => { for h in l.iter().take(1) { if let Err(e) = super::super::fetch(&h.small, 3 << 20).and_then(|_| super::super::fetch(&h.full, super::super::BIG)) { bad.push(format!("{words}: {e}")); } } keep(format!("{words} {source}"), &l) }
                    Err(e) => bad.push(format!("{words}, {source}: {e}")),
                }
            }
        }
        for title in ["Hypixel", "Minecraft", "Roblox", "Fortnite", "Valorant"] {
            std::thread::sleep(Duration::from_secs(8)); // Wikipedia rests after a few quick questions
            match find(title, "game", true) { Ok(f) => { println!("{title} by itself: {:?}, all {}", f.best.as_ref().map(|h| &h.full), f.all); keep(format!("{title} by itself"), &f.best.into_iter().collect::<Vec<_>>()) } Err(e) => bad.push(format!("{title}: {e}")) }
        }
        if let Some(p) = std::env::var_os("LIFEOS_LOOK") { std::fs::write(p, serde_json::to_string(&look).unwrap()).unwrap(); }
        assert!(bad.is_empty(), "{bad:#?}");
    }
    /// Asks every source on the real web: `cargo test live_sources -- --ignored --nocapture`. It says which one does not answer.
    #[test]
    #[ignore]
    fn live_sources_answer() {
        let mut bad = vec![];
        for (title, kind, go) in [("Valheim", "game", steam as Source), ("Severance", "series", tvmaze), ("Frieren", "anime", anilist), ("Watchmen", "comic", library), ("Heat (1995)", "movie", wiki), ("Roblox", "game", wiki)] {
            let got = go(title, kind).and_then(|h| if h.iter().any(|h| h.sure && !h.full.is_empty()) { super::super::fetch(&h[0].small, 3 << 20).map(|_| h.len()) } else { Err("no picture of this title".into()) });
            println!("{title}: {got:?}");
            if let Err(e) = got { bad.push(format!("{title}: {e}")); }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }
}
