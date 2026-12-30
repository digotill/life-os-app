//! Where to watch or read: which licensed service has a title, asked by its name. The app opens the service, it never plays a title itself.
//!   anime, manga   AniList's own links to streaming and reading sites, no key
//!   movie, series  TMDB's watch providers (made by JustWatch), only with the user's own free TMDB key
//! `src/lib/media/services.json` is the fixed list of services. A link to any other address never leaves this module: the page
//! gets the name of such a site and nothing to press.
//! Answers stay in `%LOCALAPPDATA%\LifeOSDesktop\services.json`, not in OneDrive, so a page stands at once and asks the web later.
//! `media\places.md` is the user's: how far they are on a service, `- Frieren · anime · episode 5 · Crunchyroll · 2026-12-23`.

use crate::calendar::dpapi;
use crate::covers;
use crate::foryou::{clean, fake, local, norm, AGENT, UA};
use crate::notes::{item, read, root, saving, write_atomic};
use base64::Engine;
use chrono::{Local, NaiveDate};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

type R<T> = Result<T, String>;

const NAME: usize = 140; // the longest title, as in foryou.rs
const KEPT: usize = 300; // titles in the cache
const EPISODES: usize = 400; // episode links of one title
const DAY: i64 = 86_400;
const FRESH: i64 = 3 * DAY; // asked again after this
const GONE: i64 = 150 * DAY; // thrown away after this
const HEAD: &str = "# Places\n\nHow far you are in what you watch or read on a service. Life OS writes here when you say yes to \"Watched episode 5?\".\n\n";

// ---- The fixed list ----

#[derive(Deserialize)]
struct Service { id: String, name: String, #[serde(rename = "for")] page: String, hosts: Vec<String>, #[serde(rename = "as")] names: Vec<String> }

static LIST: LazyLock<Vec<Service>> = LazyLock::new(|| serde_json::from_str(include_str!("../../src/lib/media/services.json")).expect("services.json"));

fn page_of(kind: &str) -> R<&'static str> {
    match kind { "movie" | "series" | "anime" => Ok("watch"), "manga" => Ok("read"), _ => Err(format!("Unknown kind: {kind}")) }
}

/// The service a name stands for. The whole name counts, so "Paramount+ Amazon Channel" is not Paramount+.
fn by_name(name: &str, page: &str) -> Option<&'static Service> {
    let n = norm(name);
    LIST.iter().find(|s| s.page == page && s.names.iter().any(|a| norm(a) == n))
}

/// The service a link leads to, and the link as https. None for any address that is not on the list.
fn by_link(link: &str, page: &str) -> Option<(&'static Service, String)> {
    if link.len() > 500 || link.contains(char::is_whitespace) { return None; }
    let mut u = url::Url::parse(link).ok()?;
    if u.scheme() == "http" { u.set_scheme("https").ok()?; } // AniList still has old http links
    if u.scheme() != "https" || !u.username().is_empty() || u.password().is_some() || u.port().is_some() { return None; }
    let at = format!("{}{}", u.host_str()?, u.path());
    let s = LIST.iter().find(|s| s.page == page && s.hosts.iter().any(|h| match h.split_once('/') { Some(_) => at.starts_with(h.as_str()), None => at.split('/').next() == Some(h) }))?;
    Some((s, u.into()))
}

// ---- What the page gets ----

/// One service that has the title. `url` is empty when the source names no page of its own: the page of the app makes a search.
/// `how` is sub, free, ads, rent or buy; `country` is one of the list in updates/countries.rs ("gb"), or empty when the source does not say it; `lang` is pt or empty.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Link { service: String, url: String, how: String, country: String, lang: String, note: String }
/// A site that has it and is not on the list: a name to read, never a link.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Other { name: String, how: String, country: String }
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Season { n: u32, episodes: u32 }
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Episode { n: u32, service: String, url: String }

/// `state` is "" for a title that was found, "none" for one that was not, "key" for a film or series with no TMDB key here.
/// `count` is its episodes or chapters, 0 when nobody says; `ended` when no more will come.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Found {
    id: String, title: String, kind: String, name: String, state: String, year: u32, count: u32, ended: bool,
    seasons: Vec<Season>, links: Vec<Link>, others: Vec<Other>, episodes: Vec<Episode>, page: String, art: String, at: i64,
    /// A film or series that was asked for in every country: an answer of before there was a choice knows only two, and is asked again.
    wide: bool,
}

fn no_twins<T: PartialEq>(v: Vec<T>) -> Vec<T> { v.into_iter().fold(vec![], |mut o, x| { if !o.contains(&x) { o.push(x); } o }) }

/// A picture's address, only from the two places the sources keep them.
fn art_ok(u: &str) -> bool { u.len() < 300 && ["https://s4.anilist.co/file/", "https://image.tmdb.org/t/p/"].iter().any(|h| u.starts_with(h)) }

// ---- AniList ----

const ANI: &str = "id title{english romaji} synonyms status startDate{year} episodes chapters isAdult coverImage{large} externalLinks{url site type language notes isDisabled} streamingEpisodes{title url}";

fn from_ani(m: &Value, kind: &str) -> Option<(Found, Vec<String>)> {
    if m["isAdult"] != false { return None; }
    let id = m["id"].as_u64()?;
    let names: Vec<String> = [&m["title"]["english"], &m["title"]["romaji"]].into_iter().chain(m["synonyms"].as_array().into_iter().flatten())
        .filter_map(Value::as_str).map(|s| clean(s, NAME)).filter(|s| !s.is_empty()).take(20).collect();
    let page = page_of(kind).ok()?;
    let n = |k: &str| m[k].as_u64().unwrap_or(0).min(9999) as u32;
    let mut f = Found {
        id: format!("anilist:{id}"), name: names.first()?.clone(), kind: kind.into(), year: m["startDate"]["year"].as_u64().unwrap_or(0) as u32,
        count: if page == "read" { n("chapters") } else { n("episodes") }, ended: matches!(m["status"].as_str(), Some("FINISHED" | "CANCELLED")),
        page: format!("https://anilist.co/{}/{id}", if page == "read" { "manga" } else { "anime" }),
        art: m["coverImage"]["large"].as_str().filter(|u| art_ok(u)).unwrap_or("").into(), ..Found::default()
    };
    for l in m["externalLinks"].as_array().into_iter().flatten() {
        if l["type"] != "STREAMING" || l["isDisabled"] == true { continue; }
        let lang = match l["language"].as_str() { None | Some("" | "English") => "", Some(s) if s.starts_with("Portuguese") => "pt", _ => continue };
        let note = clean(l["notes"].as_str().unwrap_or(""), 40);
        let mut put = |s: &Service, url: String| f.links.push(Link { service: s.id.clone(), url, how: String::new(), country: String::new(), lang: lang.into(), note: note.clone() });
        let site = clean(l["site"].as_str().unwrap_or(""), 40);
        match by_link(l["url"].as_str().unwrap_or(""), page) {
            Some((s, u)) => put(s, u),
            // a service on the list under another address, such as Prime Video at amazon.com: its name counts, not that link
            None => match by_name(&site, page) {
                Some(s) => put(s, String::new()),
                None if !site.is_empty() => f.others.push(Other { name: site, ..Other::default() }),
                None => {}
            }
        }
    }
    f.links = no_twins(f.links);
    f.others = no_twins(f.others);
    for e in m["streamingEpisodes"].as_array().into_iter().flatten().take(EPISODES) {
        let n = e["title"].as_str().and_then(|t| t.trim().strip_prefix("Episode ")).and_then(|t| t.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok());
        if let (Some(n), Some((s, url))) = (n, by_link(e["url"].as_str().unwrap_or(""), page)) && !f.episodes.iter().any(|x| x.n == n) {
            f.episodes.push(Episode { n, service: s.id.clone(), url });
        }
    }
    f.episodes.sort_by_key(|e| e.n);
    Some((f, names))
}

/// Up to 8 titles for a search, or the one with this id.
fn ani(ask: &str, id: Option<u64>, kind: &str) -> R<Vec<(Found, Vec<String>)>> {
    turn()?;
    let sort = if page_of(kind)? == "read" { "MANGA" } else { "ANIME" };
    // a light novel is not what "manga" asks for
    let (head, by, vars) = match id {
        Some(id) => ("$i:Int", "id:$i".to_string(), json!({ "i": id })),
        None => ("$s:String", format!("search:$s,sort:SEARCH_MATCH{}", if sort == "MANGA" { ",format_not:NOVEL" } else { "" }), json!({ "s": ask })),
    };
    let query = format!("query({head}){{Page(perPage:8){{media({by},type:{sort},isAdult:false){{{ANI}}}}}}}");
    let t = web("AniList", if sort == "MANGA" { "services-manga.json" } else { "services-anime.json" }, || {
        AGENT.post("https://graphql.anilist.co").config().http_status_as_error(false).timeout_global(Some(Duration::from_secs(15))).build()
            .header("User-Agent", UA).header("Accept", "application/json").send_json(json!({ "query": query, "variables": vars }))
    })?;
    let v: Value = serde_json::from_str(&t).map_err(|_| "AniList gave no list. Try again later.")?;
    let list = v["data"]["Page"]["media"].as_array().ok_or("AniList gave no list. Try again later.")?;
    Ok(list.iter().filter_map(|m| from_ani(m, kind)).collect())
}

/// AniList allows 30 questions a minute now. This app stops at 20 and says so, and it rests as long as AniList asks it to.
static ASKED: Mutex<(VecDeque<Instant>, Option<Instant>)> = Mutex::new((VecDeque::new(), None));
pub(crate) fn turn() -> R<()> {
    let mut a = ASKED.lock().unwrap_or_else(|e| e.into_inner());
    if a.1.is_some_and(|t| t > Instant::now()) || !turn_at(&mut a.0, Instant::now()) { return Err("AniList needs a short rest. Try again in a minute.".into()); }
    Ok(())
}
fn turn_at(asked: &mut VecDeque<Instant>, now: Instant) -> bool {
    asked.retain(|t| now.duration_since(*t) < Duration::from_secs(60));
    if asked.len() >= 20 { return false; }
    asked.push_back(now);
    true
}

// ---- TMDB ----

/// One film or series from a search, or None for a row that is neither.
fn from_tmdb(m: &Value, sort: &str) -> Option<(Found, Vec<String>)> {
    if m["adult"] == true { return None; }
    let id = m["id"].as_u64()?;
    let (name, own, day, kind) = match sort { "movie" => ("title", "original_title", "release_date", "movie"), "tv" => ("name", "original_name", "first_air_date", "series"), _ => return None };
    let names: Vec<String> = [&m[name], &m[own]].into_iter().filter_map(Value::as_str).map(|s| clean(s, NAME)).filter(|s| !s.is_empty()).collect();
    let art = m["poster_path"].as_str().filter(|p| p.starts_with('/') && p[1..].bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.')).map(|p| format!("https://image.tmdb.org/t/p/w342{p}"));
    Some((Found {
        id: format!("{sort}:{id}"), name: names.first()?.clone(), kind: kind.into(), year: m[day].as_str().and_then(|d| d.get(..4)?.parse().ok()).unwrap_or(0),
        page: format!("https://www.themoviedb.org/{sort}/{id}/watch"), art: art.unwrap_or_default(), ..Found::default()
    }, names))
}

/// The whole answer for one title: its seasons, and who has it in each country that can be chosen.
fn from_tmdb_one(m: &Value, sort: &str) -> Option<Found> {
    let mut f = from_tmdb(m, sort)?.0;
    f.ended = matches!(m["status"].as_str(), Some("Ended" | "Canceled"));
    f.seasons = m["seasons"].as_array().into_iter().flatten().filter_map(|s| Some(Season { n: s["season_number"].as_u64().filter(|n| (1..=999).contains(n))? as u32, episodes: s["episode_count"].as_u64()?.min(9999) as u32 })).collect();
    f.seasons.sort_by_key(|s| s.n);
    f.wide = true;
    for (code, country) in crate::updates::countries::ALL.iter().map(|c| (c.id.to_uppercase(), c.id)) {
        for (list, how) in [("flatrate", "sub"), ("free", "free"), ("ads", "ads"), ("rent", "rent"), ("buy", "buy")] {
            for p in m["watch/providers"]["results"][code.as_str()][list].as_array().into_iter().flatten().take(40) {
                let name = clean(p["provider_name"].as_str().unwrap_or(""), 40);
                if name.is_empty() { continue; }
                match by_name(&name, "watch") {
                    Some(s) => f.links.push(Link { service: s.id.clone(), how: how.into(), country: country.into(), ..Link::default() }),
                    None => f.others.push(Other { name, how: how.into(), country: country.into() }),
                }
            }
        }
    }
    f.links = no_twins(f.links);
    f.others = no_twins(f.others);
    Some(f)
}

/// `path` is made here from fixed words and a number, never from text. An old key goes in the address, a new one in a header.
pub(crate) fn tmdb(name: &str, path: &str, ask: &[(&str, &str)], key: &str) -> R<Value> {
    let t = web("TMDB", name, || {
        let mut q = AGENT.get(format!("https://api.themoviedb.org/3/{path}")).config().http_status_as_error(false).timeout_global(Some(Duration::from_secs(15))).build()
            .query_pairs(ask.iter().copied()).header("User-Agent", UA).header("Accept", "application/json");
        q = if key.len() == 32 { q.query("api_key", key) } else { q.header("Authorization", format!("Bearer {key}")) };
        q.call()
    })?;
    serde_json::from_str(&t).map_err(|_| "TMDB gave no list. Try again later.".into())
}

fn tmdb_search(ask: &str, sort: &str, key: &str) -> R<Vec<(Found, Vec<String>)>> {
    let v = tmdb(&format!("services-tmdb-{sort}.json"), &format!("search/{sort}"), &[("query", ask), ("include_adult", "false"), ("language", "en-GB")], key)?;
    let list = v["results"].as_array().ok_or("TMDB gave no list. Try again later.")?;
    Ok(list.iter().take(20).filter_map(|m| from_tmdb(m, if sort == "multi" { m["media_type"].as_str()? } else { sort })).collect())
}

fn tmdb_one(sort: &str, id: u64, key: &str) -> R<Found> {
    let v = tmdb(&format!("services-tmdb-{sort}-{id}.json"), &format!("{sort}/{id}"), &[("append_to_response", "watch/providers"), ("language", "en-GB")], key)?;
    from_tmdb_one(&v, sort).ok_or_else(|| "TMDB gave no answer. Try again later.".into())
}

/// What a film or series is about and its year, by TMDB. None without the key, or when it does not know the title.
pub(crate) fn overview(title: &str, kind: &str) -> Option<(String, u32)> {
    let (key, (name, year), sort) = (key()?, split_year(title), if kind == "movie" { "movie" } else { "tv" });
    let v = tmdb(&format!("services-tmdb-{sort}.json"), &format!("search/{sort}"), &[("query", name), ("include_adult", "false"), ("language", "en-GB")], &key).ok()?;
    let list = v["results"].as_array()?;
    let id = best(list.iter().take(20).filter_map(|m| from_tmdb(m, sort)).collect(), name, year)?;
    let said = list.iter().find(|m| m["id"].as_u64() == id_of(&id.id).map(|i| i.1))?["overview"].as_str()?.trim();
    (!said.is_empty()).then(|| (said.to_string(), id.year))
}

// ---- The web ----

/// The body of an answer, 8 MB at most. Its errors are in the app's own words: the ones from the network can hold the key.
pub(crate) fn web(who: &str, name: &str, go: impl FnOnce() -> Result<ureq::http::Response<ureq::Body>, ureq::Error>) -> R<String> {
    let no = || format!("No answer from {who}. Look at your internet.");
    if let Some(d) = fake() { return std::fs::read_to_string(d.join(name)).map_err(|_| no()); }
    let mut res = go().map_err(|_| no())?;
    match res.status().as_u16() {
        200 => {}
        401 if who == "TMDB" => return Err(BAD_KEY.into()),
        401 | 403 | 422 if who == "Brave" => return Err(crate::covers::NO_SUCH_KEY.into()),
        429 => {
            let s = res.headers().get("retry-after").and_then(|v| v.to_str().ok()?.parse::<u64>().ok()).unwrap_or(60).clamp(1, 300);
            if who == "AniList" { ASKED.lock().unwrap_or_else(|e| e.into_inner()).1 = Some(Instant::now() + Duration::from_secs(s)); }
            return Err(format!("{who} needs a short rest. Try again in a minute."));
        }
        _ => return Err(format!("{who} gave no answer. Try again later.")),
    }
    res.body_mut().with_config().limit(8 << 20).read_to_string().map_err(|_| no())
}

/// "Dune (2021)" is the title and the year.
fn split_year(title: &str) -> (&str, u32) {
    let t = title.trim();
    match t.strip_suffix(')').and_then(|r| r.rsplit_once('(')) {
        Some((a, y)) if y.len() == 4 && !a.trim().is_empty() && y.parse::<u32>().is_ok() => (a.trim(), y.parse().unwrap_or(0)),
        _ => (t, 0),
    }
}

/// The search's answer that is this title: the same name first, then one that begins the same way. Never just the first row.
fn best(rows: Vec<(Found, Vec<String>)>, title: &str, year: u32) -> Option<Found> {
    let t = norm(title);
    let score = |f: &Found, names: &[String]| {
        let same = names.iter().any(|n| norm(n) == t);
        let near = t.chars().count() >= 4 && names.iter().any(|n| { let n = norm(n); n.starts_with(&t) || (n.chars().count() >= 4 && t.starts_with(&n)) });
        if !same && !near { 0 } else { 1 + 2 * u8::from(same) + 4 * u8::from(year > 0 && f.year == year) }
    };
    let mut top: Option<(u8, Found)> = None;
    for (f, names) in rows {
        let s = score(&f, &names);
        if s > top.as_ref().map_or(0, |t| t.0) { top = Some((s, f)); }
    }
    top.map(|t| t.1)
}

/// `anilist:21` or `movie:603` or `tv:1399`: a fixed word and a number, so an id never carries anything else into an address.
fn id_of(id: &str) -> Option<(&str, u64)> {
    let (sort, n) = id.split_once(':')?;
    (["anilist", "movie", "tv"].contains(&sort) && n.bytes().all(|b| b.is_ascii_digit())).then_some(())?;
    Some((sort, n.parse().ok()?))
}

/// Who has the title now, from the web.
fn ask(title: &str, kind: &str, id: Option<&str>, key: Option<&str>) -> R<Found> {
    let (name, year) = split_year(title);
    let id = id.and_then(id_of);
    let got = match kind {
        "anime" | "manga" => match id {
            Some(("anilist", n)) => ani("", Some(n), kind)?.into_iter().map(|r| r.0).find(|f| f.id == format!("anilist:{n}")),
            _ => best(ani(name, None, kind)?, name, year),
        },
        _ => {
            let Some(key) = key else { return Ok(Found { title: title.into(), kind: kind.into(), state: "key".into(), ..Found::default() }) };
            let sort = if kind == "movie" { "movie" } else { "tv" };
            match id {
                Some((s, n)) if s == sort => Some(tmdb_one(sort, n, key)?),
                _ => match best(tmdb_search(name, sort, key)?, name, year).and_then(|f| Some(id_of(&f.id)?.1)) { Some(n) => Some(tmdb_one(sort, n, key)?), None => None },
            }
        }
    };
    let mut f = got.unwrap_or_else(|| Found { state: "none".into(), ..Found::default() });
    (f.title, f.kind, f.at) = (title.into(), kind.into(), Local::now().timestamp());
    Ok(f)
}

// ---- What was answered before ----

fn cache_file() -> PathBuf { local().join("services.json") }
fn cache_key(title: &str, kind: &str) -> String { format!("{kind} {}", norm(title)) }
type Cache = HashMap<String, Found>;

/// A broken file is an empty one. Every link is looked at again, as the list of services can have changed since.
fn cache_from(text: &str, now: i64) -> Cache {
    let mut c: Cache = serde_json::from_str::<HashMap<String, Value>>(text).unwrap_or_default().into_iter().filter_map(|(k, v)| Some((k, serde_json::from_value(v).ok()?))).collect();
    c.retain(|_, f| f.at <= now + DAY && now - f.at < GONE);
    for f in c.values_mut() {
        let page = page_of(&f.kind).unwrap_or("");
        f.links.retain(|l| LIST.iter().any(|s| s.id == l.service) && (l.url.is_empty() || by_link(&l.url, page).is_some_and(|(s, _)| s.id == l.service)));
        f.episodes.retain(|e| by_link(&e.url, page).is_some_and(|(s, _)| s.id == e.service));
        if !art_ok(&f.art) { f.art.clear(); }
    }
    c
}
fn cache() -> Cache { cache_from(&read(&cache_file()).unwrap_or_default(), Local::now().timestamp()) }
fn cache_put(f: &Found) {
    let _one = saving();
    let mut c = cache();
    c.insert(cache_key(&f.title, &f.kind), f.clone());
    while c.len() > KEPT { let Some(old) = c.iter().min_by_key(|(_, f)| f.at).map(|(k, _)| k.clone()) else { break }; c.remove(&old); }
    if let Ok(t) = serde_json::to_string(&c) { let _ = write_atomic(&cache_file(), &t); }
}
fn is_fresh(f: &Found, now: i64) -> bool { (f.wide || !f.state.is_empty() || !["movie", "series"].contains(&f.kind.as_str())) && (now - f.at).abs() < if f.state.is_empty() { FRESH } else { DAY } }

// ---- The TMDB key ----

const BAD_KEY: &str = "TMDB does not know this key.";
fn key_file() -> PathBuf { local().join("tmdb-key.bin") }
/// The short key of 32 signs, or the long read token. Anything else never reaches an address or a header.
fn key_ok(k: &str) -> bool {
    (k.len() == 32 && k.bytes().all(|b| b.is_ascii_hexdigit())) || (k.starts_with("eyJ") && (60..=1200).contains(&k.len()) && k.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b)))
}
/// Sealed by Windows for this user on this machine, like the clipboard history. Not in settings.json: a paired phone reads that file.
pub(crate) fn key() -> Option<String> { String::from_utf8(dpapi(&std::fs::read(key_file()).ok()?, false).ok()?).ok().filter(|k| key_ok(k)) }

// ---- Places ----

/// How far the user is in a title: the last episode watched or chapter read. `season` is 0 for a title with none.
#[derive(Serialize, Debug, Clone, PartialEq, Default)]
pub struct Place { title: String, kind: String, season: u32, number: u32, service: String, date: String, #[serde(skip)] extra: Vec<String> }

fn places_file() -> PathBuf { root().join("media").join("places.md") }
fn ymd(s: &str) -> bool { NaiveDate::parse_from_str(s, "%Y-%m-%d").is_ok() }

fn place_of(line: &str) -> Option<Place> {
    let mut parts = item(line)?.split('·').map(str::trim);
    let mut p = Place { title: parts.next().filter(|t| !t.is_empty())?.into(), ..Place::default() };
    for x in parts.filter(|x| !x.is_empty()) {
        let low = x.to_lowercase();
        let word = |w: &str| low.strip_prefix(w).and_then(|n| n.trim().parse::<u32>().ok());
        let both = low.strip_prefix('s').and_then(|r| r.split_once('e')).and_then(|(s, e)| Some((s.parse::<u32>().ok()?, e.parse::<u32>().ok()?)));
        if p.kind.is_empty() && page_of(&low).is_ok() { p.kind = low; }
        else if let Some((s, e)) = both { (p.season, p.number) = (s, e); }
        else if let Some(n) = word("episode").or_else(|| word("chapter")) { p.number = n; }
        else if ymd(x) { p.date = x.into(); }
        else if p.service.is_empty() && let n = norm(x) && let Some(s) = LIST.iter().find(|s| norm(&s.name) == n) { p.service = s.id.clone(); }
        else { p.extra.push(x.into()); }
    }
    (!p.kind.is_empty() && p.number > 0).then_some(p)
}

fn place_line(p: &Place) -> String {
    let at = if p.season > 0 { format!("S{}E{}", p.season, p.number) } else { format!("{} {}", if p.kind == "manga" { "chapter" } else { "episode" }, p.number) };
    let name = LIST.iter().find(|s| s.id == p.service).map(|s| s.name.clone());
    let all: Vec<String> = [p.title.clone(), p.kind.clone(), at].into_iter().chain(name).chain(p.extra.iter().cloned()).chain((!p.date.is_empty()).then(|| p.date.clone())).collect();
    format!("- {}", all.join(" · "))
}

/// The file with this title's one line changed, added, or taken out when `number` is 0. Every other line stays as it is.
fn place_set(text: &str, mut p: Place) -> String {
    let mut out: Vec<String> = if text.trim().is_empty() { HEAD.lines().map(String::from).collect() } else { text.lines().map(String::from).collect() };
    let same = |l: &String| place_of(l).is_some_and(|o| o.kind == p.kind && norm(&o.title) == norm(&p.title));
    match out.iter().position(same) {
        Some(i) if p.number == 0 => { out.remove(i); }
        Some(i) => { p.extra = place_of(&out[i]).unwrap_or_default().extra; out[i] = place_line(&p); }
        None if p.number > 0 => out.push(place_line(&p)),
        None => {}
    }
    out.join("\n") + "\n"
}

// ---- Commands ----

fn asked(title: &str, kind: &str) -> R<String> {
    page_of(kind)?;
    let t = clean(title, NAME);
    if t.is_empty() { Err("Give it a title".into()) } else { Ok(t) }
}

/// What is known of a title without the web.
#[tauri::command(async)]
pub fn services_saved(title: String, kind: String) -> R<Option<Found>> {
    Ok(cache().remove(&cache_key(&asked(&title, &kind)?, &kind)))
}

/// Who has a title. The web is asked only when the last answer is over 3 days old, or for another `id` than that one.
#[tauri::command(async)]
pub fn services_find(title: String, kind: String, id: Option<String>) -> R<Found> {
    let title = asked(&title, &kind)?;
    let old = cache().remove(&cache_key(&title, &kind));
    if let Some(o) = &old && is_fresh(o, Local::now().timestamp()) && id.as_ref().is_none_or(|i| *i == o.id) { return Ok(o.clone()); }
    let id = id.or_else(|| old.as_ref().map(|o| o.id.clone()));
    let f = ask(&title, &kind, id.as_deref(), key().as_deref())?;
    if f.state == "key" { return Ok(old.unwrap_or(f)); }
    cache_put(&f);
    Ok(f)
}

#[derive(Serialize)]
pub struct Hits { rows: Vec<Found>, /** films and series were not looked for */ key: bool, problem: String }

/// Titles by name, for the search on Watch and Read. Nothing of it is saved.
#[tauri::command(async)]
pub fn services_search(text: String, page: String) -> R<Hits> {
    let text = clean(&text, 100);
    if text.chars().count() < 2 { return Err("Type 2 letters or more".into()); }
    let (mut rows, mut problem, mut no_key) = (vec![], String::new(), false);
    let mut take = |r: R<Vec<(Found, Vec<String>)>>| match r { Ok(v) => rows.extend(v), Err(e) => problem = e };
    match page.as_str() {
        "read" => take(ani(&text, None, "manga")),
        "watch" => {
            take(ani(&text, None, "anime"));
            match key() { Some(k) => take(tmdb_search(&text, "multi", &k)), None => no_key = true }
        }
        _ => return Err(format!("Unknown page: {page}")),
    }
    if rows.is_empty() && !problem.is_empty() { return Err(problem); }
    let rows = fill(order(rows, &text), |sort, id| tmdb_one(sort, id, &key().ok_or(BAD_KEY)?));
    let mut seen = PICTURES.lock().unwrap_or_else(|e| e.into_inner());
    if seen.len() > 500 { seen.clear(); }
    for f in &rows { seen.insert(f.id.clone(), f.art.clone()); }
    Ok(Hits { rows, key: no_key, problem })
}

/// A search of TMDB does not say who has a title, so each film and series is asked for on its own, all at once.
/// The one that gives no answer stays in the list and says so ("late"): never that no service has it.
fn fill(rows: Vec<Found>, one: impl Fn(&str, u64) -> R<Found> + Sync) -> Vec<Found> {
    let full = |f: Found| match id_of(&f.id) {
        Some((sort @ ("movie" | "tv"), id)) => match one(sort, id) {
            Ok(n) => Found { title: f.title, ..n },
            Err(_) => Found { state: "late".into(), ..f },
        },
        _ => f,
    };
    std::thread::scope(|s| rows.into_iter().map(|f| s.spawn(|| full(f))).collect::<Vec<_>>().into_iter().filter_map(|t| t.join().ok()).collect())
}

/// The same name first, then the ones that begin so. An anime that TMDB has as a series too comes once, as the anime.
fn order(rows: Vec<(Found, Vec<String>)>, text: &str) -> Vec<Found> {
    let t = norm(text);
    let rank = |names: &[String]| names.iter().map(|n| { let n = norm(n); if n == t { 0 } else if n.starts_with(&t) { 1 } else { 2 } }).min().unwrap_or(2);
    let anime: Vec<(String, u32)> = rows.iter().filter(|(f, _)| f.kind == "anime").flat_map(|(f, names)| names.iter().map(|n| (norm(n), f.year))).collect();
    let mut rows: Vec<(u8, Found)> = rows.into_iter().filter(|(f, names)| f.kind != "series" || !names.iter().any(|n| anime.contains(&(norm(n), f.year)))).map(|(mut f, names)| { f.title = f.name.clone(); (rank(&names), f) }).collect();
    rows.sort_by_key(|(r, _)| *r);
    rows.into_iter().map(|(_, f)| f).take(8).collect()
}

/// The pictures of the last searches, by id: a page names a title, never an address.
static PICTURES: LazyLock<Mutex<HashMap<String, String>>> = LazyLock::new(Mutex::default);

/// A title's own picture as a `data:` URL, small enough for a list.
#[tauri::command(async)]
pub fn services_picture(id: String) -> R<String> {
    let url = PICTURES.lock().unwrap_or_else(|e| e.into_inner()).get(&id).cloned().or_else(|| cache().into_values().find(|f| f.id == id).map(|f| f.art)).filter(|u| art_ok(u)).ok_or("No picture")?;
    let b = match fake() { Some(d) => std::fs::read(d.join("picture.jpg")).map_err(|e| e.to_string())?, None => covers::fetch(&url, 2 << 20)? };
    let k = covers::kind(&b).ok_or("Not a picture")?;
    Ok(format!("data:image/{};base64,{}", if k == "jpg" { "jpeg" } else { k }, base64::engine::general_purpose::STANDARD.encode(&b)))
}

#[tauri::command(async)]
pub fn services_places() -> R<Vec<Place>> { Ok(read(&places_file())?.lines().filter_map(place_of).collect()) }

/// How far the user is now. `number` 0 takes the line out.
#[tauri::command(async)]
pub fn services_place_set(title: String, kind: String, season: u32, number: u32, service: String, date: String) -> R<()> {
    let title = asked(&title, &kind)?;
    if season > 999 || number > 99_999 { return Err("That number is too big".into()); }
    if !ymd(&date) { return Err("That is not a date".into()); }
    let _one = saving();
    let old = read(&places_file())?;
    if number == 0 && old.trim().is_empty() { return Ok(()); }
    write_atomic(&places_file(), &place_set(&old, Place { title, kind, season, number, service, date, extra: vec![] }))
}

/// Whether a TMDB key is saved. The key itself never goes back to a page.
#[tauri::command(async)]
pub fn services_key() -> bool { key().is_some() }

/// Saves the key after TMDB has said yes to it. An empty one takes the saved key away.
#[tauri::command(async)]
pub fn services_key_set(key: String) -> R<()> {
    let key = key.trim();
    if key.is_empty() { return match std::fs::remove_file(key_file()) { Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()), _ => Ok(()) }; }
    if !key_ok(key) { return Err("That is not a TMDB key. Copy the whole key from TMDB.".into()); }
    tmdb("services-tmdb-key.json", "configuration", &[], key)?;
    std::fs::create_dir_all(local()).map_err(|e| e.to_string())?;
    crate::notes::write_bytes(&key_file(), &dpapi(key.as_bytes(), true).map_err(|_| "Windows could not protect the key, so it is not saved.")?).map_err(|e| format!("Could not save the key: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    macro_rules! made_up { ($n:literal) => { serde_json::from_str::<Value>(include_str!(concat!("../../tests/fixtures/services/", $n))).unwrap() } }
    fn anis(v: Value, kind: &str) -> Vec<(Found, Vec<String>)> { v["data"]["Page"]["media"].as_array().unwrap().iter().filter_map(|m| from_ani(m, kind)).collect() }
    fn rows(v: Value, sort: &str) -> Vec<(Found, Vec<String>)> { v["results"].as_array().unwrap().iter().filter_map(|m| from_tmdb(m, if sort == "multi" { m["media_type"].as_str()? } else { sort })).collect() }
    fn link(service: &str, url: &str) -> Link { Link { service: service.into(), url: url.into(), ..Link::default() } }

    #[test]
    fn every_service_leads_only_to_itself() {
        let raw: Vec<Value> = serde_json::from_str(include_str!("../../src/lib/media/services.json")).unwrap();
        assert_eq!(raw.len(), LIST.len());
        let mut ids = std::collections::HashSet::new();
        for (s, r) in LIST.iter().zip(&raw) {
            assert!(ids.insert(&s.id) && ["watch", "read"].contains(&s.page.as_str()), "{}", s.id);
            assert!(by_name(&s.name, &s.page).is_some_and(|x| x.id == s.id), "{}", s.id);
            for k in ["home", "search"] {
                if let Some(u) = r[k].as_str() { assert!(u.starts_with("https://") && by_link(u, &s.page).is_some_and(|(x, l)| x.id == s.id && l == u), "{u}"); }
            }
        }
    }

    #[test]
    fn a_link_off_the_list_goes_nowhere() {
        let ok = |u: &str| by_link(u, "watch").map(|(s, l)| (s.id.clone(), l));
        assert_eq!(ok("http://www.netflix.com/title/1"), Some(("netflix".into(), "https://www.netflix.com/title/1".into())));
        assert_eq!(ok("https://www.amazon.co.uk/gp/video/detail/B0"), Some(("prime".into(), "https://www.amazon.co.uk/gp/video/detail/B0".into())));
        for u in [
            "https://www.netflix.com.evil.example/", "https://evil.example/www.netflix.com", "https://me@www.netflix.com/", "https://www.netflix.com:8443/", "https://www.netflix.com@evil.example/",
            "ftp://www.netflix.com/", "file:///C:/Windows/notepad.exe", "javascript:alert(1)", "//www.netflix.com/", "", "netflix", "https://www.amazon.co.uk/dp/B0", "https://www.amazon.co.uk/gp/video/../../dp/B0",
            "https://www.amazon.co.uk/gp/video/%2e%2e/%2e%2e/dp/B0", "https://www.bbc.co.uk/news", "https://www.netflix.com/a b", "https://mangaplus.shueisha.co.jp/titles/1", "https://www.youtube.com/watch?v=x",
        ] { assert_eq!(ok(u), None, "{u}"); }
        assert_eq!(ok(&format!("https://www.netflix.com/{}", "a".repeat(600))), None);
    }

    #[test]
    fn anilist_gives_safe_links_and_only_names_the_rest() {
        let got = anis(made_up!("anime.json"), "anime");
        assert_eq!(got.iter().map(|r| r.0.id.as_str()).collect::<Vec<_>>(), ["anilist:901", "anilist:902"], "no adult title, none without a name or a number");
        let f = &got[0].0;
        assert_eq!((f.name.as_str(), f.year, f.count, f.ended, f.page.as_str()), ("The Lantern Road", 2023, 12, true, "https://anilist.co/anime/901"));
        assert_eq!(f.links, [link("crunchyroll", "https://www.crunchyroll.com/the-lantern-road"), Link { note: "Dub only".into(), ..link("netflix", "https://www.netflix.com/title/901") }, link("prime", "")]);
        assert_eq!(f.others.iter().map(|o| o.name.as_str()).collect::<Vec<_>>(), ["Free Anime Here", "No link"]);
        assert_eq!(f.episodes.iter().map(|e| (e.n, e.service.as_str())).collect::<Vec<_>>(), [(1, "crunchyroll"), (2, "crunchyroll")]);
        assert!(got[1].0.art.is_empty() && got[1].0.links.is_empty() && got[1].0.count == 0 && !got[1].0.ended);
        let m = &anis(made_up!("manga.json"), "manga")[0].0;
        assert_eq!(m.links.iter().map(|l| (l.service.as_str(), l.lang.as_str())).collect::<Vec<_>>(), [("mangaplus", ""), ("mangaplus", "pt"), ("viz", "")]);
        assert!(m.others.is_empty() && m.page.ends_with("/manga/951"));
    }

    #[test]
    fn tmdb_says_who_has_it_in_each_country() {
        let f = from_tmdb_one(&made_up!("tmdb-tv-7001.json"), "tv").unwrap();
        assert_eq!(f.links.iter().map(|l| (l.service.as_str(), l.how.as_str(), l.country.as_str())).collect::<Vec<_>>(), [("netflix", "sub", "gb"), ("iplayer", "free", "gb"), ("apple", "buy", "gb"), ("globoplay", "sub", "br")]);
        assert_eq!(f.others.iter().map(|o| (o.name.as_str(), o.how.as_str(), o.country.as_str())).collect::<Vec<_>>(), [("Paramount+ Amazon Channel", "sub", "gb"), ("Sky Store", "buy", "gb"), ("Hulu", "sub", "us")]);
        assert_eq!(f.seasons, [Season { n: 1, episodes: 8 }, Season { n: 2, episodes: 6 }]);
        assert!(f.ended && f.links.iter().all(|l| l.url.is_empty()), "TMDB has no link into a service");
        assert_eq!((f.kind.as_str(), f.art.as_str(), f.page.as_str()), ("series", "https://image.tmdb.org/t/p/w342/abcDEF123.jpg", "https://www.themoviedb.org/tv/7001/watch"));
    }

    #[test]
    fn a_title_is_found_by_its_name_and_year_never_by_luck() {
        let tv = || rows(made_up!("tmdb-tv.json"), "tv");
        let id = |t: &str| { let (n, y) = split_year(t); best(tv(), n, y).map(|f| f.id) };
        assert_eq!(id("harbour lights").as_deref(), Some("tv:7001"));
        assert_eq!(id("Harbour Lights (1994)").as_deref(), Some("tv:7002"));
        assert_eq!(id("Harbour").as_deref(), Some("tv:7001"), "the start of the name is enough");
        assert_eq!(id("Some Other Thing"), None);
        assert_eq!(id("Ha"), None, "two letters say too little");
        let a = || anis(made_up!("anime.json"), "anime");
        assert_eq!(best(a(), "Toukou no michi", 0).unwrap().id, "anilist:901");
        assert_eq!(best(a(), "The Lantern Road Season 2", 0).unwrap().id, "anilist:902");
        assert_eq!((split_year("Dune (2021)"), split_year("(2021)"), split_year("Dune (part)")), (("Dune", 2021), ("(2021)", 0), ("Dune (part)", 0)));
    }

    #[test]
    fn an_id_is_a_fixed_word_and_a_number() {
        assert_eq!(id_of("tv:1399"), Some(("tv", 1399)));
        for s in ["", "tv", "tv:", "tv:1/../../x", "tv:-1", "person:4", "tv:99999999999999999999999", "tv:1?x=1"] { assert_eq!(id_of(s), None, "{s}"); }
    }

    #[test]
    fn a_search_shows_an_anime_once() {
        let mut all = anis(made_up!("anime.json"), "anime");
        all.extend(rows(made_up!("tmdb-multi.json"), "multi"));
        assert_eq!(order(all.clone(), "lantern road").iter().map(|f| f.id.as_str()).collect::<Vec<_>>(), ["anilist:901", "anilist:902", "tv:7001", "movie:7101"]);
        let got = order(all, "Harbour");
        assert_eq!(got.iter().map(|f| f.id.as_str()).take(2).collect::<Vec<_>>(), ["movie:7101", "tv:7001"], "the same name stands first");
        assert_eq!(got[0].title, "Harbour");
    }

    #[test]
    fn a_found_film_says_who_has_it_or_that_nobody_told() {
        let row = |id: &str| Found { id: id.into(), title: "Lantern".into(), name: "Lantern".into(), ..Found::default() };
        let one = |sort: &str, id: u64| if id == 2 { Err("no".into()) } else { Ok(Found { id: format!("{sort}:{id}"), name: "Lantern".into(), links: vec![link("netflix", "")], ..Found::default() }) };
        let v = fill(vec![row("anilist:9"), row("movie:1"), row("tv:2")], one);
        assert_eq!(v.iter().map(|f| f.id.as_str()).collect::<Vec<_>>(), ["anilist:9", "movie:1", "tv:2"], "the order stays");
        assert_eq!((v[0].links.len(), v[0].state.as_str()), (0, ""), "AniList said it all already");
        assert_eq!((v[1].links.len(), v[1].title.as_str()), (1, "Lantern"));
        assert_eq!((v[2].state.as_str(), v[2].title.as_str()), ("late", "Lantern"));
    }

    #[test]
    fn a_broken_or_old_cache_gives_only_what_is_good() {
        let now = 2_000_000_000;
        assert!(cache_from("", now).is_empty() && cache_from("{\"a\":", now).is_empty() && cache_from("[]", now).is_empty());
        let good = Found { title: "A".into(), kind: "anime".into(), at: now - DAY, links: vec![link("netflix", "https://www.netflix.com/1"), link("netflix", "https://www.crunchyroll.com/1"), link("gone", ""), link("prime", "")],
            episodes: vec![Episode { n: 1, service: "crunchyroll".into(), url: "https://evil.example/1".into() }], art: "https://evil.example/a.jpg".into(), ..Found::default() };
        let text = json!({ "a": good, "b": Found { at: now - GONE, ..good.clone() }, "c": { "at": "x" }, "d": 4, "e": Found { at: now + 9 * DAY, ..good.clone() } }).to_string();
        let c = cache_from(&text, now);
        assert_eq!(c.keys().collect::<Vec<_>>(), ["a"]);
        assert_eq!(c["a"].links, [link("netflix", "https://www.netflix.com/1"), link("prime", "")]);
        assert!(c["a"].episodes.is_empty() && c["a"].art.is_empty());
        assert!(is_fresh(&c["a"], now) && !is_fresh(&c["a"], now + 3 * DAY) && !is_fresh(&c["a"], now - 400 * DAY));
        assert!(!is_fresh(&Found { state: "none".into(), at: now, ..Found::default() }, now + DAY), "a title that was not found is asked for sooner");
        let film = Found { kind: "movie".into(), at: now, ..Found::default() };
        assert!(!is_fresh(&film, now) && is_fresh(&Found { wide: true, ..film.clone() }, now) && is_fresh(&Found { state: "none".into(), ..film }, now), "an answer that knows two countries only");
        assert_eq!(cache_key("Pokémon: Ash", "anime"), cache_key("pokemon ash", "anime"));
    }

    #[test]
    fn only_a_real_key_goes_on() {
        assert!(key_ok("0123456789abcdef0123456789ABCDEF") && key_ok(&format!("eyJ{}.{}", "a".repeat(80), "b".repeat(80))));
        for k in ["", "short", "0123456789abcdef0123456789abcdeg", "0123456789abcdef0123456789abcde&", "eyJabc", &format!("eyJ{}\r\nX: 1", "a".repeat(80))] { assert!(!key_ok(k), "{k}"); }
    }

    #[test]
    fn a_place_reads_and_changes_only_its_own_line() {
        let old = "# Places\n\nmy words\n\n- The Lantern Road · anime · episode 4 · Crunchyroll · with Ana · 2026-12-20\n- Paper Harbour · manga · chapter 12\n- broken line\n* Harbour Lights · series · S2E3 · 2026-12-01\n- Zero · anime · episode 0\n";
        let got: Vec<Place> = old.lines().filter_map(place_of).collect();
        assert_eq!(got.iter().map(|p| (p.title.as_str(), p.season, p.number, p.service.as_str())).collect::<Vec<_>>(), [("The Lantern Road", 0, 4, "crunchyroll"), ("Paper Harbour", 0, 12, ""), ("Harbour Lights", 2, 3, "")]);
        let p = |t: &str, k: &str, season, number| Place { title: t.into(), kind: k.into(), season, number, service: "crunchyroll".into(), date: "2026-12-23".into(), extra: vec![] };
        let new = place_set(old, p("the lantern road", "anime", 0, 5));
        assert!(new.contains("- the lantern road · anime · episode 5 · Crunchyroll · with Ana · 2026-12-23\n- Paper Harbour"), "{new}");
        assert_eq!(new.lines().count(), old.lines().count());
        let new = place_set(old, p("Harbour Lights", "series", 2, 4));
        assert!(new.contains("- Harbour Lights · series · S2E4 · Crunchyroll · 2026-12-23\n- Zero"), "{new}");
        assert_eq!(place_set(old, p("Paper Harbour", "manga", 0, 0)), old.replace("- Paper Harbour · manga · chapter 12\n", ""));
        assert_eq!(place_set(old, p("Nobody", "manga", 0, 0)), old);
        assert_eq!(place_set("", p("New", "manga", 0, 1)), format!("{HEAD}- New · manga · chapter 1 · Crunchyroll · 2026-12-23\n"));
    }

    #[test]
    fn anilist_is_asked_twenty_times_a_minute_at_most() {
        let (mut v, t) = (VecDeque::new(), Instant::now());
        for _ in 0..20 { assert!(turn_at(&mut v, t)); }
        assert!(!turn_at(&mut v, t + Duration::from_secs(59)) && turn_at(&mut v, t + Duration::from_secs(60)));
    }
}

/// For fuzz.rs: what this module does with the text of a file.
#[cfg(test)]
pub(crate) fn shake(g: &mut crate::fuzz::Gen, t: &str) {
    let (w, d) = (g.word(), g.day());
    g.run("words", || { split_year(&w); id_of(&w); by_link(&w, "watch"); place_of(&w); });
    g.run("cache_from", || cache_from(t, i64::from(i32::MAX)).len());
    g.edit("place_set", t, 1, || Ok(place_set(t, Place { title: "Tiny".into(), kind: "anime".into(), season: 1, number: u32::MAX, date: d.clone(), ..Place::default() })));
}
