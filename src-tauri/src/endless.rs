//! Rows without an end for Watch and Read: "Horror anime", "Best comedy films of the 90s", "Because you liked Frieren", a few at a time as the
//! page is scrolled, and the page of cards that Enter in the search opens. Nobody but the public lists is asked, and only his best titles go out by name:
//!   anime, manga   AniList, no key          films, series   TMDB with his own free key; without one, series from TVmaze and no films
//! `%LOCALAPPDATA%\LifeOSDesktop\endless\<page>.json` holds the rows of the day, so they stand still while he goes up and down, and tomorrow has others.
//! `…\endless\pictures` has their covers for two weeks, `<id>.jpg`. Nothing of it goes to OneDrive.

use crate::foryou::{self, clean, local, norm, AGENT, UA};
use crate::notes::write_atomic;
use crate::services::{key, tmdb, turn, web};
use crate::updates::net;
use chrono::{Datelike, Local};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};
use std::time::Duration;

type R<T> = Result<T, String>;

const NAME: usize = 140; // the longest title, as in foryou.rs
const WIDE: usize = 24; // covers in a row
const MIN: usize = 8; // a row with fewer does not come
const STEP: usize = 5; // rows the page gets at a time
const BACK: usize = 25; // a title of the last so many rows does not come again
const KEEP: Duration = Duration::from_secs(14 * 86_400);

/// One cover. `art` is its address while it is kept here; the page gets the file instead, or nothing when it has not come yet.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Card { id: String, title: String, kind: String, year: u32, why: String, link: String, art: String, /** other names of it, to know it by */ #[serde(skip)] names: Vec<String> }
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Row { key: String, title: String, cards: Vec<Card> }
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Book { day: i32, rows: Vec<Row>, /** what was asked today, also when it gave too few */ asked: HashSet<String> }

// ---- What can be asked ----

/// One row that could come: its name on the page, and who is asked what.
#[derive(Clone, Debug)]
struct Ask { title: String, src: Src }
#[derive(Clone, Debug)]
enum Src {
    /// AniList's own words for a list, all of them from the tables below.
    Ani { manga: bool, by: String },
    Tmdb { tv: bool, by: Vec<(&'static str, String)> },
    /// TVmaze: a genre, and how: 0 best known, 1 best rated, else the decade it began in.
    Maze { genre: &'static str, how: u32 },
    /// Titles that people who love this one love too.
    Like { name: String, kind: String },
}

const GENRES: [&str; 14] = ["Action", "Adventure", "Comedy", "Drama", "Fantasy", "Horror", "Mystery", "Psychological", "Romance", "Sci-Fi", "Slice of Life", "Sports", "Supernatural", "Thriller"];
/// AniList's tags, with the words the page says.
const TAGS: [(&str, &str); 22] = [("Isekai", "Another world"), ("School", "School"), ("Cyberpunk", "Cyberpunk"), ("Post-Apocalyptic", "End of the world"), ("Martial Arts", "Martial arts"), ("Samurai", "Samurai"),
    ("Military", "Army"), ("Space", "Space"), ("Detective", "Detective"), ("Super Power", "Super power"), ("Dragons", "Dragon"), ("Vampire", "Vampire"), ("Pirates", "Pirate"), ("Food", "Food"), ("Found Family", "Found family"),
    ("Tragedy", "Sad"), ("Time Manipulation", "Time travel"), ("Video Games", "Video game"), ("Revenge", "Revenge"), ("Magic", "Magic"), ("Survival", "Survival"), ("Historical", "Historical")];
const FILMS: [(u32, &str); 17] = [(28, "Action"), (12, "Adventure"), (16, "Animated"), (35, "Comedy"), (80, "Crime"), (99, "Documentary"), (18, "Drama"), (10751, "Family"), (14, "Fantasy"), (36, "History"), (27, "Horror"), (10402, "Music"), (9648, "Mystery"), (10749, "Romance"), (878, "Sci-fi"), (53, "Thriller"), (10752, "War")];
const SERIES: [(u32, &str); 9] = [(10759, "Action"), (35, "Comedy"), (80, "Crime"), (99, "Documentary"), (18, "Drama"), (10751, "Family"), (9648, "Mystery"), (10765, "Sci-fi and fantasy"), (10768, "War")];
const MAZE: [(&str, &str); 14] = [("Action", "Action"), ("Adventure", "Adventure"), ("Comedy", "Comedy"), ("Crime", "Crime"), ("Drama", "Drama"), ("Fantasy", "Fantasy"), ("History", "History"), ("Horror", "Horror"), ("Medical", "Hospital"), ("Mystery", "Mystery"), ("Romance", "Romance"), ("Science-Fiction", "Sci-fi"), ("Supernatural", "Supernatural"), ("Thriller", "Thriller")];

fn ani_asks(manga: bool, year: i32) -> Vec<(u32, Ask)> {
    let what = if manga { "manga" } else { "anime" };
    let form = if manga { "format:MANGA," } else { "format_in:[TV,ONA,MOVIE]," };
    let themes = GENRES.iter().map(|g| (g.to_string(), format!("genre_in:[\"{g}\"],"))).chain(TAGS.iter().map(|(t, say)| (say.to_string(), format!("tag_in:[\"{t}\"],minimumTagRank:60,"))));
    let mut all = vec![];
    for (say, by) in themes {
        let low = say.to_lowercase();
        let (say, low) = if say == "Sci-Fi" { ("Sci-fi".to_string(), "sci-fi".to_string()) } else { (say, low) };
        let mut add = |tier: u32, title: String, more: String| all.push((tier, Ask { title, src: Src::Ani { manga, by: format!("{form}{by}{more}") } }));
        add(0, format!("{say} {what}"), "sort:POPULARITY_DESC".into());
        add(1, format!("Best rated {low} {what}"), "popularity_greater:15000,sort:SCORE_DESC".into());
        add(2, format!("{say} {what} few people know"), "popularity_greater:3000,popularity_lesser:20000,sort:SCORE_DESC".into());
        for from in (1990..=year).step_by(10) {
            add(if from + 10 > year { 1 } else { 3 }, format!("{say} {what} of the {}", decade(from)), format!("startDate_greater:{from}0000,startDate_lesser:{}0000,sort:POPULARITY_DESC", from + 10));
        }
        if manga {
            add(2, format!("Finished {low} manga"), "status:FINISHED,sort:POPULARITY_DESC".into());
            add(2, format!("{say} from Korea"), "countryOfOrigin:KR,sort:POPULARITY_DESC".into());
        } else {
            add(2, format!("Short {low} anime"), "format:TV,episodes_lesser:14,status:FINISHED,sort:SCORE_DESC,popularity_greater:10000".into());
            add(2, format!("{say} anime films"), "format:MOVIE,sort:POPULARITY_DESC".into());
        }
    }
    all
}
/// "2020s", and "90s" for the last century.
fn decade(from: i32) -> String { if from < 2000 { format!("{}s", from - 1900) } else { format!("{from}s") } }

fn tmdb_asks(tv: bool, year: i32) -> Vec<(u32, Ask)> {
    let (what, list) = if tv { ("series", &SERIES[..]) } else { ("films", &FILMS[..]) };
    let (after, before) = if tv { ("first_air_date.gte", "first_air_date.lte") } else { ("primary_release_date.gte", "primary_release_date.lte") };
    let mut all = vec![];
    for (id, say) in list {
        let low = say.to_lowercase();
        let mut add = |tier: u32, title: String, more: Vec<(&'static str, String)>| {
            let mut by = vec![("with_genres", id.to_string()), ("include_adult", "false".into()), ("language", "en-GB".into())];
            if tv { by.push(("without_genres", "10763,10764,10766,10767".into())); } // news, reality, soaps and talk
            by.extend(more);
            all.push((tier, Ask { title, src: Src::Tmdb { tv, by } }));
        };
        let votes = |n: u32| ("vote_count.gte", n.to_string());
        let sort = |s: &str| ("sort_by", s.to_string());
        add(0, format!("{say} {what}"), vec![sort("popularity.desc"), votes(200)]);
        add(1, format!("Best rated {low} {what}"), vec![sort("vote_average.desc"), votes(if tv { 500 } else { 2000 })]);
        add(2, format!("{say} {what} few people know"), vec![sort("vote_average.desc"), votes(150), ("vote_count.lte", "900".into())]);
        for from in (if tv { 1990 } else { 1970 }..=year).step_by(10) {
            add(if from + 10 > year { 1 } else { 3 }, format!("{say} {what} of the {}", decade(from)), vec![sort("vote_count.desc"), (after, format!("{from}-01-01")), (before, format!("{}-12-31", from + 9))]);
        }
        if !tv { add(2, format!("{say} films under an hour and a half"), vec![sort("vote_count.desc"), ("with_runtime.lte", "90".into()), ("with_runtime.gte", "60".into())]); }
    }
    all
}
fn maze_asks() -> Vec<(u32, Ask)> {
    MAZE.iter().flat_map(|(genre, say)| {
        [(0, format!("{say} series"), 0), (1, format!("Best rated {} series", say.to_lowercase()), 1), (2, format!("{say} series of the 2010s"), 2010), (3, format!("{say} series of the 2000s"), 2000), (3, format!("{say} series of the 90s"), 1990)]
            .map(|(tier, title, how)| (tier, Ask { title, src: Src::Maze { genre, how } }))
    }).collect()
}

/// A number for a word that is the same all day and another one tomorrow.
fn dice(word: &str, day: i32) -> u32 { word.bytes().chain(day.to_le_bytes()).fold(0x811c_9dc5u32, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193)) }

/// All rows of a day in their order: the kinds take turns, what most people look for comes first, and every fourth row is because of a title he loved.
fn deck(page: &str, films: bool, loved: &[(String, String)], day: i32, year: i32) -> Vec<Ask> {
    let mut lanes = if page == "read" { vec![ani_asks(true, year)] } else if films { vec![ani_asks(false, year), tmdb_asks(false, year), tmdb_asks(true, year)] } else { vec![ani_asks(false, year), maze_asks()] };
    for l in &mut lanes { l.sort_by_key(|(tier, a)| (u64::from(*tier) * 0x6000_0000 + u64::from(dice(&a.title, day)), a.title.clone())); }
    let most = lanes.iter().map(Vec::len).max().unwrap_or(0);
    let mut out: Vec<Ask> = (0..most).flat_map(|i| lanes.iter().filter_map(move |l| l.get(i).map(|a| a.1.clone())).collect::<Vec<_>>()).collect();
    let mut likes: Vec<&(String, String)> = loved.iter().filter(|(_, kind)| films || !matches!(kind.as_str(), "movie" | "series")).collect();
    likes.sort_by_key(|l| dice(&l.0, day));
    for (i, (name, kind)) in likes.into_iter().take(30).enumerate() {
        out.insert((1 + i * 4).min(out.len()), Ask { title: format!("Because you liked {name}"), src: Src::Like { name: name.clone(), kind: kind.clone() } });
    }
    out
}

// ---- Asking ----

const SAFE: &str = "isAdult:false,genre_not_in:[\"Hentai\",\"Ecchi\"]";
const FIELDS: &str = "{id title{english romaji} synonyms startDate{year} genres isAdult siteUrl trailer{id site} coverImage{extraLarge}}";

fn anilist(file: &str, query: &str, vars: Value) -> R<Value> {
    if foryou::fake().is_none() { turn()?; } // made-up answers cost AniList nothing
    let t = web("AniList", file, || AGENT.post("https://graphql.anilist.co").config().http_status_as_error(false).timeout_global(Some(Duration::from_secs(15))).build()
        .header("User-Agent", UA).header("Accept", "application/json").send_json(json!({ "query": query, "variables": vars })))?;
    let v: Value = serde_json::from_str(&t).map_err(|_| "AniList gave no list. Try again later.")?;
    if v["data"].is_object() { Ok(v["data"].clone()) } else { Err("AniList gave no list. Try again later.".into()) }
}
fn ani_card(m: &Value, kind: &str) -> Option<Card> {
    if m["isAdult"] != false || m["genres"].as_array().is_some_and(|g| g.iter().any(|x| x == "Hentai" || x == "Ecchi")) { return None; }
    let names: Vec<String> = [&m["title"]["english"], &m["title"]["romaji"]].into_iter().chain(m["synonyms"].as_array().into_iter().flatten()).filter_map(Value::as_str).map(|s| clean(s, NAME)).filter(|s| !s.is_empty()).take(12).collect();
    let film = m["trailer"]["id"].as_str().filter(|i| kind == "anime" && m["trailer"]["site"] == "youtube" && i.len() == 11 && i.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'));
    Some(Card {
        id: format!("anilist-{}", m["id"].as_u64()?), title: names.first()?.clone(), kind: kind.into(), year: m["startDate"]["year"].as_u64().unwrap_or(0) as u32,
        why: clean(&m["genres"].as_array().into_iter().flatten().filter_map(Value::as_str).take(2).collect::<Vec<_>>().join(", "), 48),
        link: film.map(|i| format!("https://www.youtube.com/watch?v={i}")).unwrap_or_default(),
        art: m["coverImage"]["extraLarge"].as_str().filter(|u| u.starts_with("https://s4.anilist.co/")).unwrap_or("").into(), names,
    })
}
fn ani_cards(list: &Value, kind: &str) -> Vec<Card> { list.as_array().into_iter().flatten().filter_map(|m| ani_card(m, kind)).collect() }

fn tmdb_card(m: &Value, sort: &str) -> Option<Card> {
    let (name, own, day, kind) = match sort { "movie" => ("title", "original_title", "release_date", "movie"), "tv" => ("name", "original_name", "first_air_date", "series"), _ => return None };
    if m["adult"] == true { return None; }
    let names: Vec<String> = [&m[name], &m[own]].into_iter().filter_map(Value::as_str).map(|s| clean(s, NAME)).filter(|s| !s.is_empty()).collect();
    let art = m["poster_path"].as_str().filter(|p| p.starts_with('/') && p[1..].bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.')).map(|p| format!("https://image.tmdb.org/t/p/w342{p}"));
    let words: Vec<&str> = m["genre_ids"].as_array().into_iter().flatten().filter_map(Value::as_u64).filter_map(|g| if sort == "tv" { SERIES.iter() } else { FILMS.iter() }.find(|x| u64::from(x.0) == g).map(|x| x.1)).take(2).collect();
    Some(Card { id: format!("{sort}-{}", m["id"].as_u64()?), title: names.first()?.clone(), kind: kind.into(), year: m[day].as_str().and_then(|d| d.get(..4)?.parse().ok()).unwrap_or(0), why: words.join(", "), art: art.unwrap_or_default(), names, ..Card::default() })
}
/// Two pages of 20.
fn tmdb_list(sort: &str, path: &str, by: &[(&str, &str)], key: &str) -> R<Vec<Card>> {
    let one = |n: &str| { let mut q = by.to_vec(); q.push(("page", n)); tmdb(&format!("endless-{sort}.json"), path, &q, key) };
    let (a, b) = std::thread::scope(|s| { let b = s.spawn(|| one("2")); (one("1"), b.join().unwrap_or_else(|_| Err(String::new()))) });
    let of = |v: &Value| v["results"].as_array().into_iter().flatten().filter_map(|m| tmdb_card(m, if sort == "multi" { m["media_type"].as_str()? } else { sort })).collect::<Vec<_>>();
    let mut out = of(&a?);
    if let Ok(b) = b { out.extend(of(&b)); }
    Ok(out)
}

/// The well-known series of TVmaze, for a page without a TMDB key: once a month, and small on the disk.
#[derive(Serialize, Deserialize, Clone, Default)]
struct Show { card: Card, genres: Vec<String>, weight: i64, rating: f64 }
fn maze() -> R<Vec<Show>> {
    let file = dir().join("tvmaze.json");
    let old = || fs::read_to_string(&file).ok().and_then(|t| serde_json::from_str::<Vec<Show>>(&t).ok()).filter(|v| !v.is_empty());
    if fs::metadata(&file).and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|e| e < Duration::from_secs(30 * 86_400))) && let Some(v) = old() { return Ok(v); }
    let mut all = vec![];
    for n in 0..12 {
        if n > 0 { if foryou::fake().is_some() { break; } std::thread::sleep(Duration::from_millis(600)); } // 20 in 10 seconds are fine
        match web("TVmaze", "endless-tvmaze.json", || AGENT.get("https://api.tvmaze.com/shows").config().http_status_as_error(false).build().query("page", n.to_string()).header("User-Agent", UA).call()) {
            Ok(t) => all.extend(serde_json::from_str::<Vec<Value>>(&t).unwrap_or_default().iter().filter_map(maze_show)),
            Err(e) => return old().ok_or(e),
        }
    }
    all.sort_by_key(|s: &Show| -s.weight);
    let _ = fs::create_dir_all(dir());
    let _ = write_atomic(&file, &serde_json::to_string(&all).unwrap_or_default());
    Ok(all)
}
fn maze_show(m: &Value) -> Option<Show> {
    let genres: Vec<String> = m["genres"].as_array().into_iter().flatten().filter_map(Value::as_str).map(Into::into).collect();
    if m["type"] != "Scripted" || genres.iter().any(|g| g == "Adult" || g == "Anime") || m["weight"].as_i64().unwrap_or(0) < 60 { return None; }
    Some(Show { weight: m["weight"].as_i64().unwrap_or(0), rating: m["rating"]["average"].as_f64().unwrap_or(0.0), card: maze_card(m)?, genres })
}
fn maze_card(m: &Value) -> Option<Card> {
    let title = clean(m["name"].as_str()?, NAME);
    if title.is_empty() { return None; }
    Some(Card {
        id: format!("tvmaze-{}", m["id"].as_u64()?), names: vec![title.clone()], title, kind: "series".into(), year: m["premiered"].as_str().and_then(|d| d.get(..4)?.parse().ok()).unwrap_or(0),
        why: clean(&m["genres"].as_array().into_iter().flatten().filter_map(Value::as_str).take(2).collect::<Vec<_>>().join(", "), 48),
        art: m["image"]["medium"].as_str().filter(|u| u.starts_with("https://static.tvmaze.com/")).unwrap_or("").into(), ..Card::default()
    })
}
fn maze_list(all: &[Show], genre: &str, how: u32) -> Vec<Card> {
    let mut l: Vec<&Show> = all.iter().filter(|s| s.genres.iter().any(|g| g == genre) && (how < 1900 || (how..how + 10).contains(&s.card.year))).collect();
    if how == 1 { l.sort_by(|a, b| b.rating.total_cmp(&a.rating)); }
    l.into_iter().take(60).map(|s| s.card.clone()).collect()
}

/// What people who love a film or series love too.
fn tmdb_like(name: &str, kind: &str, key: &str) -> R<Vec<Card>> {
    let sort = if kind == "movie" { "movie" } else { "tv" };
    let v = tmdb("endless-search.json", &format!("search/{sort}"), &[("query", name), ("include_adult", "false"), ("language", "en-GB")], key)?;
    let Some(c) = v["results"].as_array().into_iter().flatten().filter_map(|m| tmdb_card(m, sort)).find(|c| c.names.iter().any(|n| norm(n) == norm(name))) else { return Ok(vec![]) };
    tmdb_more(&c.id, key)
}
fn tmdb_more(id: &str, key: &str) -> R<Vec<Card>> {
    let Some((sort @ ("movie" | "tv"), n)) = id.split_once('-') else { return Ok(vec![]) };
    let n: u64 = n.parse().map_err(|_| "No such title")?;
    tmdb_list(sort, &format!("{sort}/{n}/recommendations"), &[("language", "en-GB")], key)
}

/// The answers to some rows, in their order: AniList gets all of its own as one question, the others go side by side.
fn answers(asks: &[Ask], key: Option<&str>) -> Vec<R<Vec<Card>>> {
    let nobody = || Err::<Vec<Card>, String>("Nobody was asked".into());
    let part = |i: usize, a: &Ask| match &a.src {
        Src::Ani { manga, by } => Some(format!("a{i}:Page(perPage:50){{media(type:{},{SAFE},{by}){FIELDS}}}", if *manga { "MANGA" } else { "ANIME" })),
        Src::Like { name, kind } if matches!(kind.as_str(), "anime" | "manga") => Some(format!("a{i}:Page(perPage:1){{media(search:{},type:{},isAdult:false,sort:SEARCH_MATCH){{recommendations(sort:RATING_DESC,perPage:25){{nodes{{mediaRecommendation{FIELDS}}}}}}}}}", Value::from(name.as_str()), kind.to_uppercase())),
        _ => None,
    };
    let query: String = asks.iter().enumerate().filter_map(|(i, a)| part(i, a)).collect();
    let maze = if asks.iter().any(|a| matches!(a.src, Src::Maze { .. })) { maze() } else { Ok(vec![]) };
    std::thread::scope(|s| {
        let ani = s.spawn(|| if query.is_empty() { Ok(Value::Null) } else { anilist("endless-anilist.json", &format!("{{{query}}}"), json!({})) });
        let rest: Vec<_> = asks.iter().map(|a| s.spawn(|| match (&a.src, key) {
            (Src::Tmdb { tv, by }, Some(k)) => { let sort = if *tv { "tv" } else { "movie" }; Some(tmdb_list(sort, &format!("discover/{sort}"), &by.iter().map(|(a, b)| (*a, b.as_str())).collect::<Vec<_>>(), k)) }
            (Src::Like { name, kind }, Some(k)) if matches!(kind.as_str(), "movie" | "series") => Some(tmdb_like(name, kind, k)),
            (Src::Maze { genre, how }, _) => Some(maze.as_ref().map(|all| maze_list(all, genre, *how)).map_err(Clone::clone)),
            _ => None,
        })).collect();
        let ani = ani.join().unwrap_or_else(|_| nobody().map(|_| Value::Null));
        rest.into_iter().zip(asks).enumerate().map(|(i, (t, a))| match (t.join(), &a.src) {
            (Ok(Some(r)), _) => r,
            (_, Src::Ani { manga, .. }) => ani.as_ref().map(|v| ani_cards(&v[format!("a{i}")]["media"], if *manga { "manga" } else { "anime" })).map_err(Clone::clone),
            (_, Src::Like { kind, .. }) => ani.as_ref().map(|v| v[format!("a{i}")]["media"][0]["recommendations"]["nodes"].as_array().into_iter().flatten().filter_map(|n| ani_card(&n["mediaRecommendation"], kind)).collect()).map_err(Clone::clone),
            _ => nobody(),
        }).collect()
    })
}

// ---- One title once ----

/// A title without its season or part, so a row has "Attack on Titan" once and not five times.
fn base(title: &str, anime: bool) -> String {
    let head = if anime { title.split_once(": ").map_or(title, |x| x.0) } else { title };
    let words: Vec<String> = head.split_whitespace().map(|w| w.to_lowercase().trim_matches(|c: char| !c.is_alphanumeric()).to_string()).filter(|w| !w.is_empty()).collect();
    let nth = |w: &str| w == "final" || (w.starts_with(|c: char| c.is_ascii_digit()) && (w.ends_with("st") || w.ends_with("nd") || w.ends_with("rd") || w.ends_with("th")));
    let end = (1..words.len()).find(|&i| {
        let (w, next) = (words[i].as_str(), words.get(i + 1).map(String::as_str));
        (["season", "part", "cour"].contains(&w) && next.is_some_and(|n| n.chars().all(char::is_numeric) || ["one", "two", "three", "i", "ii", "iii", "iv"].contains(&n))) || (nth(w) && next == Some("season")) || (next.is_none() && (["ii", "iii", "iv"].contains(&w) || (anime && w.len() == 1 && w.bytes().all(|b| b.is_ascii_digit()))))
    }).unwrap_or(words.len());
    norm(&words[..end].join(" "))
}
fn base_of(c: &Card) -> String { base(&c.title, matches!(c.kind.as_str(), "anime" | "manga")) }

/// A row from an answer: nothing he knows, nothing of the last rows, no title twice. None when too little is left.
fn row(ask: &Ask, cards: Vec<Card>, known: &dyn Fn(&str) -> bool, seen: &HashSet<String>) -> Option<Row> {
    let mut here = HashSet::new();
    let own = if let Src::Like { name, .. } = &ask.src { norm(name) } else { String::new() };
    let cards: Vec<Card> = cards.into_iter().filter(|c| {
        let b = base_of(c);
        !c.art.is_empty() && b != own && !seen.contains(&b) && !known(&c.title) && !known(&b) && !c.names.iter().any(|n| known(n)) && here.insert(b)
    }).take(WIDE).collect();
    (cards.len() >= MIN).then(|| Row { key: norm(&ask.title), title: ask.title.clone(), cards })
}

// ---- The files ----

fn dir() -> PathBuf { local().join("endless") }
fn pictures() -> PathBuf { dir().join("pictures") }
fn load(page: &str) -> Book { fs::read_to_string(dir().join(format!("{page}.json"))).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default() }
fn save(page: &str, b: &Book) { let _ = fs::create_dir_all(dir()); if let Ok(t) = serde_json::to_string(b) { let _ = write_atomic(&dir().join(format!("{page}.json")), &t); } }
fn prune() {
    for f in fs::read_dir(pictures()).into_iter().flatten().flatten() {
        if f.metadata().and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|e| e > KEEP)) { let _ = fs::remove_file(f.path()); }
    }
}

/// Adds rows until there are `want`, or nothing is left to ask. An error only when nobody answered.
fn fill(b: &mut Book, deck: &[Ask], want: usize, known: &dyn Fn(&str) -> bool, answers: impl Fn(&[Ask]) -> Vec<R<Vec<Card>>>) -> R<bool> {
    let mut left = deck.iter().filter(|a| !b.asked.contains(&norm(&a.title))).cloned().collect::<Vec<_>>();
    while b.rows.len() < want && !left.is_empty() {
        let some: Vec<Ask> = left.drain(..left.len().min(STEP)).collect();
        let got = answers(&some);
        if got.iter().all(R::is_err) { return Err(got.into_iter().find_map(R::err).unwrap_or_default()); }
        for (a, r) in some.iter().zip(got) {
            let Ok(cards) = r else { continue }; // this one is asked again with the next rows
            b.asked.insert(norm(&a.title));
            let seen = b.rows.iter().rev().take(BACK).flat_map(|r| r.cards.iter().map(base_of)).collect();
            if let Some(r) = row(a, cards, known, &seen) { b.rows.push(r); }
        }
    }
    Ok(left.is_empty())
}

// ---- Commands ----

/// The addresses of the pictures the page may ask for, by id: it names a title, never an address.
static ART: LazyLock<Mutex<HashMap<String, String>>> = LazyLock::new(Mutex::default);

/// The page gets the file of each picture that is on the disk, and asks for the others by id.
fn show(cards: &mut [Card]) {
    let mut art = ART.lock().unwrap_or_else(|e| e.into_inner());
    if art.len() > 20_000 { art.clear(); }
    for c in cards {
        let file = ["jpg", "png", "webp"].iter().map(|x| pictures().join(format!("{}.{x}", c.id))).find(|p| p.is_file()).map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
        let from = std::mem::replace(&mut c.art, file);
        if !from.is_empty() { art.insert(c.id.clone(), from); }
    }
}
fn ready(app: &tauri::AppHandle) { let _ = fs::create_dir_all(pictures()); crate::library::allow(app, &pictures()); }

#[derive(Serialize)]
pub struct View { rows: Vec<Row>, /** nothing comes after these */ end: bool, /** films are missing, as there is no TMDB key */ key: bool }

/// The rows from this place on, five at most. The ones of today are read from the disk, the next are asked for.
#[tauri::command(async)]
pub fn endless_rows(app: tauri::AppHandle, page: String, from: usize) -> R<View> {
    if !["watch", "read"].contains(&page.as_str()) { return Err(format!("Unknown page: {page}")); }
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    ready(&app);
    let (today, key) = (Local::now().date_naive(), key());
    let day = today.num_days_from_ce();
    let (mut b, want) = (load(&page), from + STEP);
    let mut end = false;
    if b.day != day || b.rows.len() < want {
        let old = (b.day != day).then(|| std::mem::replace(&mut b, Book { day, ..Book::default() }));
        let (loved, known) = foryou::his(&page)?;
        let deck = deck(&page, key.is_some(), &loved, day, today.year());
        match fill(&mut b, &deck, want, &known, |a| answers(a, key.as_deref())) {
            Ok(e) => { end = e; save(&page, &b); if old.is_some() { prune(); } }
            Err(e) => match old.filter(|o| o.rows.len() > from) { Some(o) => b = o, None if b.rows.len() > from => {} None => return Err(e) }, // no internet: the rows of the last day stand
        }
    }
    let mut rows: Vec<Row> = b.rows.into_iter().skip(from).take(STEP).collect();
    for r in &mut rows { show(&mut r.cards); }
    Ok(View { end: end && rows.len() < STEP, rows, key: page == "watch" && key.is_none() })
}

/// One picture: the file, fetched the first time. None when it cannot come.
#[tauri::command(async)]
pub fn endless_picture(id: String) -> Option<String> {
    let url = ART.lock().unwrap_or_else(|e| e.into_inner()).get(&id).cloned()?;
    if let Some(d) = foryou::fake() { let to = pictures().join(format!("{id}.jpg")); return fs::copy(d.join("picture.jpg"), &to).ok().map(|_| to.to_string_lossy().into_owned()); }
    net::picture(&pictures(), &id, &url)
}

#[derive(Serialize, Default)]
pub struct Finds { cards: Vec<Card>, /** the title the others are like */ like: String, more: Vec<Card>, /** films were not looked for */ key: bool, problem: String }

/// Everything with this name, and what is like the first of it.
#[tauri::command(async)]
pub fn endless_find(app: tauri::AppHandle, text: String, page: String) -> R<Finds> {
    let (text, manga) = (clean(&text, 100), match page.as_str() { "read" => true, "watch" => false, _ => return Err(format!("Unknown page: {page}")) });
    if text.chars().count() < 2 { return Err("Type 2 letters or more".into()); }
    ready(&app);
    let (kind, key) = (if manga { "manga" } else { "anime" }, key());
    let query = format!("query($s:String){{Page(perPage:30){{media(search:$s,type:{},isAdult:false,format_not_in:[MUSIC,NOVEL],sort:SEARCH_MATCH){{recommendations(sort:RATING_DESC,perPage:20){{nodes{{mediaRecommendation{FIELDS}}}}} {}}}}}}}", kind.to_uppercase(), &FIELDS[1..FIELDS.len() - 1]);
    let (ani, other) = std::thread::scope(|s| {
        let other = s.spawn(|| match &key {
            _ if manga => Ok(vec![]),
            Some(k) => tmdb_list("multi", "search/multi", &[("query", &text), ("include_adult", "false"), ("language", "en-GB")], k),
            None => web("TVmaze", "endless-tvmaze-find.json", || AGENT.get("https://api.tvmaze.com/search/shows").config().http_status_as_error(false).build().query("q", &text).header("User-Agent", UA).call())
                .map(|t| serde_json::from_str::<Vec<Value>>(&t).unwrap_or_default().iter().filter(|h| !h["show"]["genres"].as_array().is_some_and(|g| g.iter().any(|g| g == "Adult" || g == "Anime"))).filter_map(|h| maze_card(&h["show"])).collect()),
        });
        (anilist("endless-find.json", &query, json!({ "s": text })), other.join().unwrap_or_else(|_| Ok(vec![])))
    });
    let problem = ani.as_ref().err().or(other.as_ref().err()).cloned().unwrap_or_default();
    if ani.is_err() && (manga || other.is_err()) { return Err(problem); }
    let media = ani.map(|v| v["Page"]["media"].clone()).unwrap_or_default();
    let mut cards = ani_cards(&media, kind);
    cards.extend(other.unwrap_or_default());
    let mut cards = order(cards, &text);
    // what is like the first one that has something like it
    let first = cards.first().cloned().unwrap_or_default();
    let mut more: Vec<Card> = match first.id.strip_prefix("anilist-") {
        Some(id) => media.as_array().into_iter().flatten().filter(|m| m["id"].as_u64() == id.parse().ok()).flat_map(|m| m["recommendations"]["nodes"].as_array().into_iter().flatten().filter_map(|n| ani_card(&n["mediaRecommendation"], kind))).collect(),
        None => key.as_deref().map(|k| tmdb_more(&first.id, k).unwrap_or_default()).unwrap_or_default(),
    };
    let mut seen: HashSet<String> = cards.iter().map(base_of).collect();
    more.retain(|c| !c.art.is_empty() && seen.insert(base_of(c)));
    more.truncate(WIDE);
    show(&mut cards); show(&mut more);
    Ok(Finds { like: if more.is_empty() { String::new() } else { first.title }, cards, more, key: !manga && key.is_none(), problem })
}

/// The same name first, then the ones that begin so, then the rest as they came. An anime that is a series elsewhere too comes once, as the anime.
fn order(cards: Vec<Card>, text: &str) -> Vec<Card> {
    let t = norm(text);
    let rank = |c: &Card| c.names.iter().map(|n| { let n = norm(n); if n == t { 0 } else if n.starts_with(&t) { 1 } else if n.contains(&t) { 2 } else { 3 } }).min().unwrap_or(3);
    let anime: HashSet<(String, u32)> = cards.iter().filter(|c| c.kind == "anime").flat_map(|c| c.names.iter().map(|n| (norm(n), c.year))).collect();
    let mut out: Vec<Card> = cards.into_iter().filter(|c| c.kind == "anime" || c.kind == "manga" || !c.names.iter().any(|n| anime.contains(&(norm(n), c.year)))).collect();
    out.sort_by_key(rank);
    let mut seen = HashSet::new();
    out.retain(|c| seen.insert(c.id.clone()));
    out.truncate(60);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(title: &str, kind: &str) -> Card { Card { id: format!("x-{}", norm(title)), title: title.into(), kind: kind.into(), year: 2020, art: "https://s4.anilist.co/a.jpg".into(), names: vec![title.into()], ..Card::default() } }
    fn ask(title: &str) -> Ask { Ask { title: title.into(), src: Src::Maze { genre: "Drama", how: 0 } } }
    fn many(of: &str, n: usize) -> Vec<Card> { (0..n).map(|i| card(&format!("{of} title {}", ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l"][i]), "series")).collect() }

    #[test]
    fn a_title_comes_once_and_not_once_for_each_season() {
        for t in ["Attack on Titan Season 2", "Attack on Titan Season 3 Part 2", "Attack on Titan Final Season", "Attack on Titan", "Attack on Titan 2nd Season"] { assert_eq!(base(t, true), "attackontitan", "{t}"); }
        assert_eq!(base("Overlord II", true), "overlord");
        assert_eq!(base("Made in Abyss: Dawn of the Deep Soul", true), "madeinabyss");
        assert_eq!(base("Mission: Impossible", false), "missionimpossible");
        assert_eq!(base("Open Season", false), "openseason");
        assert_eq!(base("Part of Your World", false), "partofyourworld");
        assert_eq!(base("91 Days", true), "91days");
    }

    #[test]
    fn a_row_leaves_out_what_he_knows_and_what_just_was_there() {
        let mut all = many("New", 10);
        all.push(card("Tiny Show Season 2", "anime"));
        all.push(card("Seen above", "series"));
        let r = row(&ask("Drama series"), all.clone(), &|t| norm(t) == "tinyshow", &HashSet::from(["seenabove".to_string()])).unwrap();
        assert_eq!(r.cards.len(), 10);
        assert!(row(&ask("Drama series"), all[..7].to_vec(), &|_| false, &HashSet::new()).is_none(), "too few for a row");
    }

    #[test]
    fn the_rows_of_a_day_go_on_and_on_and_never_come_twice() {
        for (page, films) in [("watch", true), ("watch", false), ("read", false)] {
            let loved = [("Frieren".to_string(), "anime".to_string()), ("Dune".to_string(), "movie".to_string())];
            let d = deck(page, films, &loved, 740_000, 2026);
            assert!(d.len() > 200, "{page}: {}", d.len());
            let names: HashSet<String> = d.iter().map(|a| norm(&a.title)).collect();
            assert_eq!(names.len(), d.len(), "{page}: a name comes twice");
            assert_eq!(d[1].title.starts_with("Because you liked"), true);
            assert_eq!(d.iter().any(|a| a.title.ends_with("Dune")), films, "a film needs the key");
            assert_ne!(d[2].title, deck(page, films, &loved, 740_001, 2026)[2].title, "tomorrow has another order");
        }
    }

    #[test]
    fn more_rows_are_added_and_a_source_that_fails_is_asked_again() {
        let deck: Vec<Ask> = ["One", "Two", "Three", "Four", "Five", "Six", "Seven"].map(ask).to_vec();
        let mut b = Book::default();
        assert!(fill(&mut b, &deck, 5, &|_| false, |a| a.iter().map(|_| Err("No answer".into())).collect()).is_err());
        assert!(b.rows.is_empty() && b.asked.is_empty());
        fill(&mut b, &deck, 4, &|_| false, |a| a.iter().map(|a| if a.title == "Two" { Err("No answer".into()) } else { Ok(many(&a.title, 9)) }).collect()).unwrap();
        assert_eq!(b.rows.iter().map(|r| r.title.as_str()).collect::<Vec<_>>(), ["One", "Three", "Four", "Five"]);
        assert!(fill(&mut b, &deck, 9, &|_| false, |a| a.iter().map(|a| Ok(many(&a.title, 9))).collect()).unwrap(), "nothing is left");
        assert_eq!(b.rows.iter().map(|r| r.title.as_str()).collect::<Vec<_>>(), ["One", "Three", "Four", "Five", "Two", "Six", "Seven"]);
    }

    #[test]
    fn the_name_he_typed_stands_first() {
        let l = order(vec![card("One Piece Film: Red", "anime"), card("A One Piece Story", "series"), card("One Piece", "series"), card("ONE PIECE", "anime")], "one piece");
        assert_eq!(l.iter().map(|c| c.title.as_str()).collect::<Vec<_>>(), ["ONE PIECE", "One Piece Film: Red", "A One Piece Story"]);
    }

    #[test]
    fn answers_are_read_and_nothing_for_adults_comes() {
        let a = json!({ "id": 7, "title": { "english": "Lantern <b>Road</b>", "romaji": "Akari" }, "isAdult": false, "genres": ["Drama", "Mystery", "Music"], "startDate": { "year": 2021 }, "coverImage": { "extraLarge": "https://s4.anilist.co/file/a.jpg" }, "trailer": { "id": "abcdefghijk", "site": "youtube" } });
        let c = ani_card(&a, "anime").unwrap();
        assert_eq!((c.id.as_str(), c.title.as_str(), c.why.as_str(), c.year, c.link.as_str()), ("anilist-7", "Lantern Road", "Drama, Mystery", 2021, "https://www.youtube.com/watch?v=abcdefghijk"));
        assert!(ani_card(&json!({ "id": 7, "title": { "romaji": "X" }, "isAdult": true }), "anime").is_none());
        assert!(tmdb_card(&json!({ "id": 7, "title": "X", "adult": true }), "movie").is_none());
        let f = tmdb_card(&json!({ "id": 9, "title": "Y", "release_date": "1999-01-02", "genre_ids": [27, 35], "poster_path": "/a.jpg" }), "movie").unwrap();
        assert_eq!((f.id.as_str(), f.why.as_str(), f.year, f.art.as_str()), ("movie-9", "Horror, Comedy", 1999, "https://image.tmdb.org/t/p/w342/a.jpg"));
        assert!(tmdb_card(&json!({ "id": 9, "title": "Y", "poster_path": "/../evil" }), "movie").unwrap().art.is_empty());
    }

    /// Asks the real services: `cargo test endless_live -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn endless_live() {
        for page in ["watch", "read"] {
            let mut b = Book::default();
            fill(&mut b, &deck(page, false, &[("Frieren: Beyond Journey's End".into(), "anime".into()), ("Berserk".into(), "manga".into())].into_iter().filter(|l: &(String, String)| (l.1 == "manga") == (page == "read")).collect::<Vec<_>>(), 1, 2026), 10, &|_| false, |a| answers(a, None)).unwrap();
            for r in &b.rows { println!("{} ({}): {}", r.title, r.cards.len(), r.cards.iter().take(5).map(|c| c.title.as_str()).collect::<Vec<_>>().join(" / ")); }
            assert!(b.rows.len() >= 10);
        }
    }
}
