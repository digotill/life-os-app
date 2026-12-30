//! The row under the stories of Updates: the newest lines of the feeds he added himself (`rss_feeds`), a part of an edition. And the anime
//! that airs today (AniList's plan), which stands on the page Watch and is kept in `airing.json`. No word of them goes to Claude.

use super::feed::entries;
use super::net::{self, bare, get, host, json, link, plain, R};
use chrono::{DateTime, Days, Local, NaiveDate, SecondsFormat, TimeDelta, TimeZone, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json as obj, Value};
use std::path::Path;

/// The name of this part in an edition.
pub const FEEDS: &str = "feeds";

// ---- Airing today ----

/// `episode`: "5", or "1 to 7" when they come together. `at`: when the first one airs, in UTC. `mine`: he plans, watched or has it.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Air { pub title: String, pub episode: String, pub at: String, pub url: String, #[serde(skip_serializing_if = "Option::is_none")] pub picture: Option<String>, pub mine: bool }

const AIR: usize = 12;

/// The day of the page as AniList counts, in seconds: from 05:00 to 05:00, as the page itself.
fn span(day: NaiveDate) -> (i64, i64) {
    let at = |d: NaiveDate| d.and_hms_opt(5, 0, 0).and_then(|t| Local.from_local_datetime(&t).earliest()).map_or(0, |t| t.timestamp());
    (at(day), at(day + Days::new(1)))
}

/// The saved list, with its day.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Airs { pub day: String, pub list: Vec<Air> }

/// What airs today, for Watch. `fresh`: asks AniList when the saved list is of another day; without it, it answers at once from the file.
#[tauri::command(async)]
pub fn airing_today(app: tauri::AppHandle, fresh: bool) -> R<Airs> {
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _one = fresh.then(|| ONE.lock().unwrap_or_else(|e| e.into_inner()));
    let (file, pictures, day) = (super::dir().join("airing.json"), super::pictures_dir(), super::edition_day(Local::now().naive_local()));
    let _ = std::fs::create_dir_all(&pictures);
    crate::library::allow(&app, &pictures);
    kept(&file, day, fresh, || airing(day, &pictures))
}
/// The list of `day` from the file, else what `ask` finds. A list of another day is no answer: "today" would be wrong.
fn kept(file: &Path, day: NaiveDate, fresh: bool, ask: impl FnOnce() -> R<Vec<Air>>) -> R<Airs> {
    let day = day.to_string();
    if let Some(a) = std::fs::read_to_string(file).ok().and_then(|t| serde_json::from_str::<Airs>(&t).ok()).filter(|a| a.day == day) { return Ok(a); }
    if !fresh { return Ok(Airs::default()); }
    let a = Airs { day, list: ask().inspect_err(|e| { super::miss("AniList", e); })? };
    let _ = crate::notes::write_atomic(file, &serde_json::to_string(&a).map_err(|e| e.to_string())?);
    Ok(a)
}

/// What airs on this day: his own first, then what most people follow, each group by the clock.
pub fn airing(day: NaiveDate, pictures: &Path) -> R<Vec<Air>> {
    let (from, to) = span(day);
    let page = |n: u32| format!("p{n}:Page(page:{n},perPage:50){{airingSchedules(airingAt_greater:$a,airingAt_lesser:$b,sort:TIME){{airingAt episode media{{id title{{english romaji}} synonyms isAdult genres popularity siteUrl coverImage{{extraLarge}}}}}}}}");
    let question = obj!({ "query": format!("query($a:Int,$b:Int){{{}{}}}", page(1), page(2)), "variables": { "a": from - 1, "b": to } }).to_string();
    let v = json(&net::ask("airing.json", "https://graphql.anilist.co", &question, 4)?)?;
    if !v["data"]["p1"]["airingSchedules"].is_array() { return Err("no list".into()); }
    let all = [&v["data"]["p1"], &v["data"]["p2"]].into_iter().flat_map(|p| p["airingSchedules"].as_array().into_iter().flatten());
    let known = crate::foryou::his_anime();
    let mut list = choose(all, (from, to), |names| names.iter().any(|n| known(n)));
    std::thread::scope(|t| for (a, id, cover) in &mut list { t.spawn(move || a.picture = net::picture(pictures, &format!("{day}-air-{id}"), cover)); });
    Ok(list.into_iter().map(|x| x.0).collect())
}

/// Each title once, with its id and the address of its cover.
fn choose<'a>(all: impl Iterator<Item = &'a Value>, (from, to): (i64, i64), mine: impl Fn(&[String]) -> bool) -> Vec<(Air, u64, String)> {
    struct One { id: u64, at: i64, first: u64, last: u64, fans: u64, mine: bool, title: String, url: String, cover: String }
    let mut out: Vec<One> = vec![];
    for x in all {
        let m = &x["media"];
        let grown = m["isAdult"] == true || m["genres"].as_array().is_some_and(|g| g.iter().any(|x| x == "Hentai" || x == "Ecchi"));
        let (Some(id), Some(at), Some(n)) = (m["id"].as_u64(), x["airingAt"].as_i64(), x["episode"].as_u64()) else { continue };
        if grown || !(from..to).contains(&at) { continue; }
        if let Some(o) = out.iter_mut().find(|o| o.id == id) { o.first = o.first.min(n); o.last = o.last.max(n); o.at = o.at.min(at); continue; }
        let names: Vec<String> = [&m["title"]["english"], &m["title"]["romaji"]].into_iter().chain(m["synonyms"].as_array().into_iter().flatten()).filter_map(Value::as_str).map(|s| plain(s, 120)).filter(|s| !s.is_empty()).collect();
        let (Some(title), Some(url)) = (names.first().cloned(), m["siteUrl"].as_str().and_then(bare)) else { continue };
        out.push(One { id, at, first: n, last: n, fans: m["popularity"].as_u64().unwrap_or(0), mine: mine(&names), title, url, cover: m["coverImage"]["extraLarge"].as_str().unwrap_or("").into() });
    }
    out.sort_by_key(|o| (!o.mine, std::cmp::Reverse(o.fans)));
    out.truncate(AIR);
    out.sort_by_key(|o| (!o.mine, o.at));
    out.into_iter().map(|o| (Air {
        episode: if o.first == o.last { o.first.to_string() } else { format!("{} to {}", o.first, o.last) },
        at: Utc.timestamp_opt(o.at, 0).single().map(|t| t.to_rfc3339_opts(SecondsFormat::Secs, true)).unwrap_or_default(), title: o.title, url: o.url, picture: None, mine: o.mine,
    }, o.id, o.cover)).collect()
}

// ---- His own feeds ----

/// One line of a feed. `source`: the site it stands on.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Line { pub title: String, pub url: String, pub source: String, /** when it came, "" when the feed does not say */ pub at: String }

/// So many feeds he can add, and so many lines of one stand on a page.
const MOST: usize = 20;
const EACH: usize = 4;
const LINES: usize = 24;

/// The check of `rss_feeds`: whole addresses, over https, none twice.
pub fn valid(v: &Value) -> bool {
    let Some(l) = v.as_array() else { return false };
    l.len() <= MOST && l.iter().all(|u| u.as_str().is_some_and(|u| u.len() <= 500 && link(u).as_deref() == Some(u))) && l.iter().enumerate().all(|(i, u)| !l[..i].contains(u))
}
pub fn chosen(settings: &Value) -> Vec<String> { let v = &settings["rss_feeds"]; if valid(v) { v.as_array().into_iter().flatten().filter_map(Value::as_str).map(String::from).collect() } else { vec![] } }

/// The newest lines of the last week, the newest first, and the sites that did not answer.
pub fn feeds(urls: &[String], now: DateTime<Local>) -> (Vec<Line>, Vec<String>) {
    let got: Vec<(String, R<Vec<(i64, Line)>>)> = std::thread::scope(|t| {
        let jobs: Vec<_> = urls.iter().map(|u| t.spawn(move || get(&format!("{}.xml", net::id("feed", u)), u, 6).and_then(|x| {
            let mut all = entries(&x);
            // The address of the site itself: its page says where its feed is.
            if all.is_empty() && let Some(at) = inside(&x, u) { all = entries(&get(&format!("{}-in.xml", net::id("feed", u)), &at, 6)?); }
            if all.is_empty() { return Err("no lines".into()); }
            Ok(lines(all, &host(u), now))
        }))).collect();
        urls.iter().map(|u| host(u)).zip(jobs.into_iter().map(|j| j.join().unwrap_or(Err("stopped".into())))).collect()
    });
    let (mut out, mut fails) = (vec![], vec![]);
    for (name, r) in got { match r { Ok(l) => out.extend(l), Err(e) => { super::miss(&name, &e); if !fails.contains(&name) { fails.push(name); } } } }
    out.sort_by_key(|(at, _)| std::cmp::Reverse(*at)); // stable: what has no time keeps the order of its feed
    out.dedup_by(|a, b| a.1.url == b.1.url);
    (out.into_iter().map(|x| x.1).take(LINES).collect(), fails)
}
/// The feed that a web page names, whole: `<link rel="alternate" type="application/rss+xml" href="/feed">`.
fn inside(page: &str, url: &str) -> Option<String> {
    let at = super::feed::heads(page, "link").into_iter().filter(|h| h.contains("application/rss+xml") || h.contains("application/atom+xml")).find_map(|h| super::feed::attr(h, "link", "href"))?;
    let root = format!("https://{}", url.strip_prefix("https://")?.split(['/', '?', '#']).next()?);
    link(&if at.starts_with("//") { format!("https:{at}") } else if at.starts_with('/') { format!("{root}{at}") } else if at.contains("://") { at.replacen("http://", "https://", 1) } else { format!("{root}/{at}") })
}
fn lines(all: Vec<super::feed::Entry>, source: &str, now: DateTime<Local>) -> Vec<(i64, Line)> {
    let mut l: Vec<(i64, Line)> = all.into_iter().filter(|e| e.at.is_none_or(|at| (TimeDelta::hours(-2)..TimeDelta::days(7)).contains(&now.signed_duration_since(at)))).map(|e| {
        (e.at.map_or(0, |a| a.timestamp()), Line { title: plain(&e.title, 200), url: e.link, source: source.into(), at: e.at.map(|a| a.to_utc().to_rfc3339_opts(SecondsFormat::Secs, true)).unwrap_or_default() })
    }).collect();
    l.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
    l.truncate(EACH);
    l
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_site_says_where_its_feed_is() {
        let page = |href: &str| format!(r#"<html><head><link rel="stylesheet" href="/a.css"><link rel="alternate" type="application/rss+xml" title="All" href="{href}"></head>"#);
        let of = |href: &str| inside(&page(href), "https://news.example/world?x=1");
        for (href, want) in [("/feed", "https://news.example/feed"), ("https://b.example/rss.xml", "https://b.example/rss.xml"), ("http://b.example/rss", "https://b.example/rss"), ("//b.example/rss", "https://b.example/rss"), ("feed.xml", "https://news.example/feed.xml")] { assert_eq!(of(href).as_deref(), Some(want), "{href}"); }
        assert_eq!(inside("<html><head></head>", "https://news.example/"), None);
    }

    #[test]
    fn his_own_anime_stands_first_and_each_one_once() {
        let v = json(include_str!("samples/airing.json")).unwrap();
        let got = choose(v["data"]["p1"]["airingSchedules"].as_array().unwrap().iter(), (1000, 90_000), |n| n.iter().any(|n| n == "Umi no Machi"));
        let say: Vec<String> = got.iter().map(|(a, _, _)| format!("{} {} {}", a.title, a.episode, a.mine)).collect();
        assert_eq!(say, ["Sea Town 5 true", "Copper Moon 1 to 3 false", "Paper Lantern 12 false"], "no adult one, none of another day");
        assert_eq!((got[1].0.at.as_str(), got[1].0.url.as_str()), ("1970-01-01T01:00:00Z", "https://anilist.co/anime/2"));
        let many: Vec<Value> = (0..30).map(|i| obj!({ "airingAt": 5000 - i, "episode": 1, "media": { "id": i, "title": { "romaji": format!("T{i}") }, "popularity": i, "siteUrl": "https://anilist.co/anime/1" } })).collect();
        let got = choose(many.iter(), (0, 9999), |_| false);
        assert!(got.len() == AIR && got[0].0.title == "T29" && got[AIR - 1].0.title == "T18", "the loved ones, by the clock");
        let (a, b) = span("2026-12-22".parse().unwrap());
        assert_eq!(b - a, 86400);
    }

    #[test]
    fn what_airs_is_asked_once_a_day() {
        let t = super::super::tests::tmp("airing");
        let (file, d) = (t.join("airing.json"), |s: &str| s.parse::<NaiveDate>().unwrap());
        let one = || Ok(vec![Air { title: "Sea Town".into(), ..Air::default() }]);
        assert_eq!(kept(&file, d("2026-12-22"), false, || panic!("asked")).unwrap(), Airs::default());
        assert!(kept(&file, d("2026-12-22"), true, || Err("offline".into())).is_err() && !file.exists());
        assert_eq!(kept(&file, d("2026-12-22"), true, one).unwrap().list.len(), 1);
        assert_eq!(kept(&file, d("2026-12-22"), true, || panic!("asked")).unwrap().day, "2026-12-22");
        assert!(kept(&file, d("2026-12-23"), false, one).unwrap().list.is_empty(), "yesterday's list is not today's");
        let _ = std::fs::remove_dir_all(&t);
    }

    #[test]
    fn a_feed_gives_its_newest_lines_and_a_silent_one_its_name() {
        let now = DateTime::parse_from_rfc3339("2026-12-22T08:00:00Z").unwrap().with_timezone(&Local);
        // the sample stands under the name that this address gives
        let (l, fails) = feeds(&["https://blog.example/feed.xml".into(), "https://www.gone.example/rss".into()], now);
        assert_eq!(l.iter().map(|l| l.title.as_str()).collect::<Vec<_>>(), ["Newest", "Second", "Third", "Fourth"], "four of each, none of last month");
        assert_eq!((l[0].source.as_str(), l[0].at.as_str(), &fails[..]), ("blog.example", "2026-12-22T06:05:00Z", &["gone.example".to_string()][..]));
    }

    #[test]
    fn only_whole_https_addresses_are_kept() {
        assert!(valid(&obj!([])) && valid(&obj!(["https://blog.example/feed.xml"])));
        for bad in [obj!("x"), obj!(["http://blog.example/a"]), obj!(["https://a.example/1", "https://a.example/1"]), obj!(["javascript:alert(1)"]), obj!([5]), obj!(vec!["https://a.example/"; 21])] { assert!(!valid(&bad), "{bad}"); }
        assert_eq!(chosen(&obj!({ "rss_feeds": ["https://a.example/1"] })).len(), 1);
        assert!(chosen(&obj!({})).is_empty() && chosen(&obj!({ "rss_feeds": ["file:///c:/x"] })).is_empty());
    }
}
