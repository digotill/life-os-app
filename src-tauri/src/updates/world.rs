//! News: the world and the picture of the day from Wikipedia, Brazil from Agência Brasil, the UK from the BBC, and other countries from a newsroom of theirs (countries.rs).
//! Wikipedia's editors discuss each story of "In the news", and "Current events" sorts the rest of the day, so people choose first.
//! Wikipedia and Agência Brasil may be read by Claude. The BBC and the newsrooms of the others are links in their own order, and never leave this file but for the page.

use super::countries::Country;
use super::feed::{attr, entries};
use super::net::{self, bare, between, cut, get, json, link, norm, plain, sentences, with, R};
use super::Story;
use chrono::{DateTime, Days, Local, NaiveDate, Utc};
use serde_json::Value;
use std::collections::BTreeMap;

/// A story as its source tells it, before it has its line.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Raw {
    pub id: String,
    /// What it is about, the same tomorrow: a Wikipedia page, a model.
    pub key: String,
    pub url: String, pub source: String, pub topic: String,
    /// The source's own headline, and a few of its sentences.
    pub title: String, pub text: String,
    pub picture: Option<String>,
    /// How much it matters by the list it stands in, when Claude does not choose. 0 is not shown then.
    pub weight: u32,
}

/// The topics the user can press "less of this" on. A fixed list, so the press still works tomorrow.
pub const TOPICS: [&str; 11] = ["War", "Disasters", "World politics", "Politics", "Money", "Health", "Science", "Nature", "Crime and courts", "Culture", "Society"];

// ---- Wikipedia ----

pub struct Shot { pub line: String, pub url: String, pub picture: String, pub credit: String }

pub struct Wiki { pub stories: Vec<Raw>, pub picture: Option<Shot>, /** its front page did not come, only the lists of events */ pub half: bool, /** what the topics choose from: the same stories, and those of sport, art and science that are too small for the world */ pub sides: Vec<Raw> }

/// Stories first by "In the news", then by the lists of today and yesterday.
/// `home`: the countries whose news the page shows.
pub fn wikipedia(now: DateTime<Local>, home: &[&Country]) -> R<Wiki> {
    let today = now.with_timezone(&Utc).date_naive();
    let days = [today, today - Days::new(1)];
    let (front, lists) = std::thread::scope(|t| {
        let lists = days.map(|d| t.spawn(move || get(&events_file(d), &events_page(d), 2).and_then(|s| json(&s)).map(|v| events(v["parse"]["wikitext"].as_str().unwrap_or_default()))));
        // the page of a new day may not be there yet
        let front = days.iter().map(|d| get("featured.json", &d.format("https://en.wikipedia.org/api/rest_v1/feed/featured/%Y/%m/%d").to_string(), 6).and_then(|s| json(&s))).find(|r| r.as_ref().is_ok_and(|v| v["news"].is_array())).unwrap_or(Err("no front page".into()));
        (front, lists.map(|h| h.join().unwrap_or(Err("stopped".into()))))
    });
    if front.is_err() && lists.iter().all(Result::is_err) { return Err("no answer".into()); }
    let half = front.is_err();
    let (news, picture) = front.map(|v| (in_the_news(&v), shot(&v["image"]))).unwrap_or_default();
    let events: Vec<Event> = lists.into_iter().filter_map(Result::ok).flatten().collect();
    let sides = news.iter().cloned().chain(events.iter().filter(|e| ["Sport", "Culture", "Science", "Money", "Health"].contains(&e.topic)).map(side)).collect();
    let events: Vec<Event> = events.into_iter().filter(|e| e.topic != "Sport").collect();
    let pages = intros(&events);
    Ok(Wiki { stories: join(news, events, &pages, home), picture, half, sides })
}

/// An event with the name of what it belongs to: "2–1 in the final" says nothing without its cup.
fn side(e: &Event) -> Raw {
    let title = match &e.story { Some(s) if !norm(&e.title).contains(&norm(s)) => format!("{s}: {}", e.title), _ => e.title.clone() };
    Raw { id: net::id("w", &e.url), key: e.story.clone().unwrap_or_else(|| cut(&e.title, 80)), url: e.url.clone(), source: e.source.clone(), topic: e.topic.into(), text: e.title.clone(), title, picture: None, weight: e.weight }
}

fn events_file(d: NaiveDate) -> String { d.format("events-%d.json").to_string() }
fn events_page(d: NaiveDate) -> String { with("https://en.wikipedia.org/w/api.php", &[("action", "parse"), ("page", &d.format("Portal:Current_events/%Y_%B_%-d").to_string()), ("prop", "wikitext"), ("format", "json"), ("formatversion", "2")]) }

/// "In the news" of the front page: a sentence each, with the page it is about in bold.
fn in_the_news(v: &Value) -> Vec<Raw> {
    v["news"].as_array().into_iter().flatten().filter_map(|n| {
        let html = n["story"].as_str()?;
        let title = plain(html, 400).replace(" (pictured)", "").replace(" (example pictured)", "");
        let links = n["links"].as_array()?;
        let name = |l: &Value| l["titles"]["normalized"].as_str().or(l["title"].as_str()).unwrap_or_default().replace('_', " ");
        let bold = attr(between(html, "<b", "</b>"), "a", "title").unwrap_or_default();
        let page = links.iter().find(|l| !bold.is_empty() && name(l) == bold).or(links.first())?;
        let url = page["content_urls"]["desktop"]["page"].as_str().and_then(link).filter(|u| net::host(u).ends_with("wikipedia.org"))?;
        if title.chars().count() < 12 { return None; }
        let key = plain(&name(page), 120);
        let small = page["thumbnail"]["source"].as_str().unwrap_or_default();
        let big = page["originalimage"]["width"].as_u64().is_some_and(|w| w > 1000);
        Some(Raw {
            id: net::id("w", &url), key, url, source: "Wikipedia".into(), topic: String::new(), title, text: plain(page["extract"].as_str().unwrap_or_default(), 1200),
            picture: link(&if big { net::wide(small, 960) } else { small.to_string() }), weight: 100,
        })
    }).take(8).collect()
}

/// The picture of the day with its author and licence. Without a licence it is not shown.
fn shot(v: &Value) -> Option<Shot> {
    let small = v["thumbnail"]["source"].as_str()?;
    let big = v["image"]["width"].as_u64().is_some_and(|w| w > 1300);
    let author = plain(v["artist"]["text"].as_str().or(v["artist"]["html"].as_str()).unwrap_or_default(), 80);
    let licence = plain(v["license"]["type"].as_str()?, 40);
    let line = sentences(&plain(v["description"]["html"].as_str().or(v["description"]["text"].as_str())?, 600), 1, 220).pop()?;
    Some(Shot { line, url: link(v["file_page"].as_str()?)?, picture: link(&if big { net::wide(small, 1280) } else { small.to_string() })?, credit: if author.is_empty() { licence } else { format!("{author}, {licence}") } })
}

// ---- Wikipedia's "Current events" ----

#[derive(Debug, Clone, PartialEq)]
struct Event { topic: &'static str, weight: u32, /** the long story it stands under: "Russo-Ukrainian war" */ story: Option<String>, /** the pages above it, else those in its own line */ pages: Vec<String>, title: String, url: String, source: String }

/// A heading of the page as a topic, and how much such a story counts when nobody chooses. 0: only Claude may take it. Sport is for the topics alone.
fn heading(s: &str) -> Option<(&'static str, u32)> {
    let s = s.to_lowercase();
    [("armed conflict", "War", 60), ("attack", "War", 60), ("disaster", "Disasters", 70), ("international", "World politics", 65), ("politics", "Politics", 40), ("business", "Money", 45), ("health", "Health", 55),
        ("science", "Science", 50), ("law", "Crime and courts", 0), ("arts", "Culture", 0), ("sport", "Sport", 0)].iter().find(|h| s.contains(h.0)).map(|h| (h.1, h.2))
}

/// The events of one day: every line with a link to a newsroom, under the pages it stands below.
fn events(wikitext: &str) -> Vec<Event> {
    let text = drop_pairs(wikitext, "<!--", "-->");
    let mut out: Vec<Event> = vec![];
    let mut topic = None;
    let mut above: Vec<Vec<String>> = vec![];
    for l in text.lines().map(str::trim) {
        let depth = l.bytes().take_while(|b| *b == b'*').count();
        if depth == 0 {
            if let Some(h) = l.strip_prefix("'''").map(|r| r.trim_end_matches('\'')).or_else(|| l.strip_prefix(';')) { topic = heading(h); above.clear(); }
            continue;
        }
        let Some((topic, weight)) = topic else { continue };
        let body = &l[depth..];
        above.truncate(depth - 1);
        let Some((url, paper)) = newsroom(body) else { above.push(pages(body)); continue };
        let body = no_papers(body);
        let title = plain(&unwiki(&body), 400);
        let over: Vec<String> = above.iter().flatten().cloned().collect();
        let (story, pages) = (over.first().cloned(), if over.is_empty() { pages(&body) } else { over });
        if title.chars().count() >= 20 && out.len() < 70 { out.push(Event { topic, weight, story, pages, title, url, source: format!("{paper}, via Wikipedia") }); }
        above.push(vec![]);
    }
    out
}

/// Takes away every `a…b`, also one inside another. One that never ends takes the rest.
fn drop_pairs(s: &str, a: &str, b: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let (mut rest, mut deep) = (s, 0usize);
    loop {
        let (i, j) = (rest.find(a), rest.find(b));
        match (i, j) {
            (Some(i), j) if j.is_none_or(|j| i < j) => { if deep == 0 { out.push_str(&rest[..i]); } deep += 1; rest = &rest[i + a.len()..]; }
            (_, Some(j)) => { if deep == 0 { out.push_str(&rest[..j]); } deep = deep.saturating_sub(1); rest = &rest[j + b.len()..]; }
            _ => { if deep == 0 { out.push_str(rest); } return out; }
        }
    }
}

/// The first `[https://… (Reuters)]` of a line: its address and its name.
fn newsroom(s: &str) -> Option<(String, String)> {
    s.match_indices("[http").find_map(|(i, _)| {
        let inner = s[i + 1..].split(']').next()?;
        let (url, name) = inner.split_once(' ').unwrap_or((inner, ""));
        let url = link(url).filter(|u| !net::host(u).ends_with("wikipedia.org"))?;
        let name = plain(&unwiki(name), 40);
        let name = name.trim_matches(['(', ')', ' ']);
        Some((url.clone(), if name.is_empty() { net::host(&url) } else { name.to_string() }))
    })
}

/// A line without its links to newsrooms. A page can stand inside one: `[https://… ([[Nature]])]`.
fn no_papers(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find("[http") {
        out.push_str(&rest[..i]);
        let mut deep = 0;
        let end = rest[i..].char_indices().find(|(_, c)| { match c { '[' => deep += 1, ']' => deep -= 1, _ => {} } deep == 0 });
        rest = end.map_or("", |(e, _)| &rest[i + e + 1..]);
    }
    out + rest
}

/// The pages a line links to.
fn pages(s: &str) -> Vec<String> {
    s.match_indices("[[").filter_map(|(i, _)| {
        let t = s[i + 2..].split("]]").next()?.split('|').next()?.split('#').next()?.trim();
        (!t.is_empty() && t.len() <= 200 && !t.contains(':')).then(|| net::unescape(t).replace('_', " "))
    }).collect()
}

/// The words of a line without Wikipedia's marks and without the links to newsrooms.
fn unwiki(s: &str) -> String {
    let s = drop_pairs(&drop_pairs(s, "{{", "}}"), "<ref", "</ref>");
    let mut out = String::new();
    let mut rest = s.as_str();
    while let Some(i) = rest.find('[') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        if let Some(r) = rest.strip_prefix("[[") {
            let (inner, after) = r.split_once("]]").unwrap_or((r, ""));
            if !["File:", "Image:", "Category:"].iter().any(|f| inner.starts_with(f)) { out.push_str(inner.rsplit('|').next().unwrap_or(inner)); }
            rest = after;
        } else { out.push('['); rest = &rest[1..]; }
    }
    out.push_str(rest);
    out.replace("'''", "").replace("''", "")
}

/// The first sentences of the pages the events stand under, in one request.
fn intros(events: &[Event]) -> BTreeMap<String, String> {
    let mut names: Vec<&str> = vec![];
    for e in events.iter().filter(|e| e.weight > 0) { if let Some(p) = e.pages.last() && !names.contains(&p.as_str()) && names.len() < 20 { names.push(p); } }
    if names.is_empty() { return BTreeMap::new(); }
    let url = with("https://en.wikipedia.org/w/api.php", &[("action", "query"), ("prop", "extracts"), ("exintro", "1"), ("explaintext", "1"), ("exlimit", "20"), ("redirects", "1"), ("titles", &names.join("|")), ("format", "json"), ("formatversion", "2")]);
    get("intros.json", &url, 4).and_then(|s| json(&s)).map(|v| read_intros(&v)).unwrap_or_default()
}
fn read_intros(v: &Value) -> BTreeMap<String, String> {
    let mut out: BTreeMap<String, String> = v["query"]["pages"].as_array().into_iter().flatten().filter_map(|p| Some((p["title"].as_str()?.to_string(), plain(p["extract"].as_str()?, 700)))).filter(|p| !p.1.is_empty()).collect();
    for r in v["query"]["redirects"].as_array().into_iter().flatten().chain(v["query"]["normalized"].as_array().into_iter().flatten()) {
        if let (Some(from), Some(to)) = (r["from"].as_str(), r["to"].as_str()) && let Some(t) = out.get(to).cloned() { out.insert(from.into(), t); }
    }
    out
}

/// One list of both. An event that stands under a page of "In the news" is that story's newest fact.
fn join(mut news: Vec<Raw>, events: Vec<Event>, pages: &BTreeMap<String, String>, home: &[&Country]) -> Vec<Raw> {
    let first = news.len();
    for e in events {
        if let Some(n) = news[..first].iter_mut().find(|n| e.pages.iter().any(|p| norm(p) == norm(&n.key))) {
            if n.topic.is_empty() { n.topic = e.topic.into(); }
            if n.text.len() < 2000 { n.text = format!("{} {}", n.text, e.title); }
            continue;
        }
        if news.iter().any(|n| n.url == e.url) || news.len() >= first + 32 { continue; }
        let about = e.pages.last().and_then(|p| pages.get(p)).map(|t| sentences(t, 3, 300).join(" ")).unwrap_or_default();
        let key = e.story.unwrap_or_else(|| cut(&e.title, 80)); // a country named in the line is no story
        news.push(Raw { id: net::id("w", &e.url), key, url: e.url, source: e.source, topic: e.topic.into(), text: format!("{} {about}", e.title).trim().to_string(), title: e.title, picture: None, weight: e.weight });
    }
    for n in &mut news {
        if n.topic.is_empty() { n.topic = guess(&format!("{} {}", n.title, n.key)).into(); }
        n.weight = reach(n, home);
    }
    news
}

/// A topic by the words of a headline, for a story that stands under no heading.
fn guess(s: &str) -> &'static str {
    let s = s.to_lowercase();
    [("Disasters", &["earthquake", "flood", "cyclone", "typhoon", "hurricane", "landslide", "crash", "fire", "eruption", "storm", "collapse"][..]), ("War", &["war", "attack", "strike", "offensive", "ceasefire", "military", "troops", "bomb"]),
        ("Politics", &["election", "president", "prime minister", "parliament", "referendum"]), ("Science", &["spacecraft", "nasa", "physics", "scientists", "telescope", "nobel"]), ("Culture", &["award", "film", "prize", "album", "wins the", "championship", "cup"])]
        .iter().find(|(_, w)| w.iter().any(|w| s.split(|c: char| !c.is_alphanumeric()).any(|x| x == *w || x.strip_suffix('s') == Some(w)) || (w.contains(' ') && s.contains(w)))).map_or("World politics", |g| g.0)
}

/// People died or were hurt: such a story gets no picture, also when Claude did not mark it.
pub fn deaths(s: &str) -> bool {
    const WORDS: &[&str] = &["dead", "death", "deaths", "die", "dies", "died", "dying", "kill", "kills", "killed", "killing", "killings", "murder", "murdered", "massacre", "injured", "wounded", "casualties", "victim", "victims", "bodies", "funeral", "assassinated", "assassination", "suicide", "executed", "shooting", "stabbing", "genocide", "famine",
        "morto", "mortos", "morta", "mortas", "morte", "mortes", "morre", "morrem", "morreu", "morreram", "matou", "matam", "ferido", "feridos", "feridas", "vítima", "vítimas", "assassinato", "assassinado", "homicídio", "homicídios", "feminicídio", "feminicídios", "óbito", "óbitos", "corpos", "chacina", "velório"];
    s.to_lowercase().split(|c: char| !c.is_alphanumeric()).any(|w| WORDS.contains(&w))
}

/// How much a story of the world counts when nobody chooses: more when it names home, and nothing when it is small and far away.
fn reach(r: &Raw, home: &[&Country]) -> u32 {
    const BIG: [&str; 20] = ["united states", "china", "russia", "ukraine", "european union", "europe", "nato", "united nations", "world health organization", "world bank", "federal reserve", "white house", "worldwide", "global", "pandemic", "tariffs", "oil price", "world leaders", "climate summit", "nobel"];
    let said = format!(" {} {} ", r.title, r.key).to_lowercase().replace(|c: char| !c.is_alphanumeric(), " ");
    let has = |l: &[&str]| l.iter().any(|w| said.contains(&format!(" {w} ")));
    if r.weight == 0 { 0 } else if home.iter().any(|c| has(c.words)) { r.weight + 100 } else if has(&BIG) { r.weight } else { 0 }
}

// ---- Brazil ----

/// Agência Brasil gives the whole text. Sport and the world stand in other places.
pub fn brazil() -> R<Vec<Raw>> {
    let xml = get("agenciabrasil.xml", "https://agenciabrasil.ebc.com.br/rss/ultimasnoticias/feed.xml", 6)?;
    let all = entries(&xml);
    if all.is_empty() { return Err("no stories".into()); }
    Ok(all.iter().filter_map(|e| {
        let url = bare(&e.link).filter(|u| net::host(u).ends_with("ebc.com.br"))?;
        let (topic, weight) = match url.split('/').nth(3).unwrap_or_default() {
            "esportes" | "internacional" | "loterias" | "radioagencia-nacional" => return None,
            "economia" => ("Money", 60), "politica" => ("Politics", 50), "saude" => ("Health", 65), "justica" => ("Crime and courts", 40), "meio-ambiente" => ("Nature", 55),
            "cultura" => ("Culture", 20), "educacao" => ("Society", 50), "pesquisa-e-inovacao" => ("Science", 45), _ => ("Society", 45),
        };
        if e.title.to_lowercase().contains("mega-sena") { return None; }
        Some(Raw { id: net::id("b", &url), key: cut(&e.title, 80), url, source: "Agência Brasil".into(), topic: topic.into(), title: e.title.clone(), text: e.text(1500), picture: None, weight })
    }).collect())
}

// ---- The other countries ----

/// A page of the BBC, also when Wikipedia names it as where its own line comes from.
pub fn bbc(url: &str) -> bool { let h = net::host(url); h.ends_with("bbc.co.uk") || h.ends_with("bbc.com") }

/// Whether a headline is about something that touches life in this country. None for sport, stars and a single crime.
fn touches(title: &str, c: &Country) -> Option<bool> {
    const SMALL: [&str; 31] = ["football", "cup", "league", "strictly", "celebrity", "actor", "actress", "singer", "royal", "king", "prince", "princess", "murder", "stabbing", "stabbed", "jailed", "guilty", "trial", "court", "arrested", "charged", "inquest", "tributes", "missing", "body", "crash", "cat", "dog", "photos", "quiz", "watch"];
    const BIG: [&str; 58] = ["government", "minister", "ministers", "parliament", "mps", "election", "budget", "tax", "taxes", "inflation", "prices", "price", "rates", "rate", "economy", "wages", "wage", "pay", "jobs", "unemployment", "bank", "energy", "bills", "nhs", "doctors", "nurses", "hospitals", "vaccine", "flu", "strike", "strikes", "trains", "rail", "flights", "airport", "airports", "roads", "storm", "flood", "floods", "snow", "heatwave", "warning", "visa", "visas", "immigration", "migration", "passport", "border", "eu", "brexit", "students", "universities", "schools", "rent", "housing", "law", "police"];
    let t = title.to_lowercase();
    if !c.english {
        // short words stand alone, long ones also inside another: "Gesundheitsreform"
        let has = |l: &[&str]| l.iter().any(|w| if w.chars().count() < 5 { t.split(|c: char| !c.is_alphanumeric()).any(|x| x == *w) } else { t.contains(w) });
        return if has(c.small) { None } else { Some(has(c.big)) };
    }
    if !deaths(title) && { let t = format!(" {} ", t.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")); c.big.iter().any(|w| t.contains(&format!(" {w} "))) } { return Some(true); }
    let words: Vec<&str> = t.split(|c: char| !c.is_alphanumeric()).collect();
    let has = |l: &[&str]| l.iter().any(|w| words.contains(w));
    if has(&SMALL) || deaths(title) { None } else { Some(has(&BIG)) }
}

/// Two of a country's newsroom at most: the first ones that touch life there, else its first one that is not small. The headline is a link, and its own
/// short text is the only "more". `told` says whether a headline was on the page before.
pub fn home(c: &Country, told: &dyn Fn(&str) -> bool) -> R<Vec<(Story, Vec<String>)>> {
    let room = c.room.as_ref().ok_or("no newsroom")?;
    let all = entries(&get(room.file, room.url, 4)?);
    if all.is_empty() { return Err("no stories".into()); }
    let news: Vec<(Option<bool>, (Story, Vec<String>))> = all.iter().filter_map(|e| {
        let url = bare(&e.link).filter(|u| { let h = net::host(u); room.hosts.iter().any(|x| h == *x || h.ends_with(&format!(".{x}"))) && room.paths.iter().any(|p| u.contains(p)) })?;
        let more = e.text(300);
        Some((touches(&e.title, c), (Story { id: net::id("u", &url), line: e.title.clone(), topic: c.name.into(), url, source: room.name.into(), ..Story::default() }, if more.is_empty() || more == e.title { vec![] } else { vec![more] })))
    }).collect();
    let news: Vec<_> = news.into_iter().filter(|n| !told(&n.1.0.line)).collect();
    let some = |want: bool, n: usize| news.iter().filter(|x| x.0 == Some(want)).take(n).map(|x| x.1.clone()).collect::<Vec<_>>();
    let big = some(true, 2);
    Ok(if big.is_empty() { some(false, 1) } else { big })
}

#[cfg(test)]
mod tests {
    use super::super::countries::{chosen, of};
    use super::*;

    #[test]
    fn the_front_page_gives_whole_sentences() {
        let v: Value = serde_json::from_str(include_str!("samples/featured.json")).unwrap();
        let n = in_the_news(&v);
        assert_eq!(n.len(), 3, "one without a page is left out");
        assert_eq!(n[0].title, "A landslide in Sampleland destroys two villages and at least 23 people are killed.");
        assert_eq!((n[0].key.as_str(), n[0].url.as_str()), ("2026 Sampleland landslide", "https://en.wikipedia.org/wiki/2026_Sampleland_landslide"), "the page in bold, not the first link");
        assert!(n[0].text.starts_with("On 21 December 2026") && n[0].picture.as_deref().unwrap().contains("/960px-"));
        let p = shot(&v["image"]).unwrap();
        assert_eq!((p.line.as_str(), p.credit.as_str()), ("A kingfisher dives into the River Sample.", "Ana Exemplo, CC BY-SA 4.0"));
        assert!(p.picture.contains("/1280px-") && p.url.starts_with("https://commons.wikimedia.org/"));
        for bad in [serde_json::json!({}), serde_json::json!({ "news": 5, "image": 5 }), serde_json::json!({ "news": [{}, { "story": "x", "links": [] }, null], "image": { "thumbnail": { "source": "http://x" } } })] { assert!(in_the_news(&bad).is_empty() && shot(&bad["image"]).is_none()); }
    }

    #[test]
    fn the_events_of_a_day_are_read_from_the_page() {
        let v: Value = serde_json::from_str(include_str!("samples/events-22.json")).unwrap();
        let e = events(v["parse"]["wikitext"].as_str().unwrap());
        assert_eq!(e.iter().map(|e| e.topic).collect::<Vec<_>>(), ["War", "War", "Disasters", "Disasters", "Money", "World politics", "Science", "Crime and courts", "Sport"], "{e:#?}");
        assert_eq!(e[0].title, "Negotiators of both sides agree to a pause of ten days from 24 December.");
        assert_eq!((e[0].pages[0].as_str(), e[0].source.as_str(), e[0].url.as_str()), ("Sample–Example war", "Reuters, via Wikipedia", "https://www.reuters.com/world/sample-pause-2026-12-22/"));
        assert_eq!(e[1].pages, ["Sample–Example war", "Northern front"]);
        assert_eq!(e[4].source, "example-news.com, via Wikipedia", "a link without a name gets its host");
        assert_eq!((e[6].source.as_str(), e[6].pages.len()), ("Nature, via Wikipedia", 1), "a page inside a link to a newsroom");
        assert!(e[6].title.ends_with("for three years.") && e[7].url == "https://www.theguardian.com/x", "http is not taken");
        assert_eq!(side(&e[8]).title, "2026 Sample Cup: Sampleland beats Exampleland 2–1 in the final.");
    }

    #[test]
    fn a_broken_page_never_stops_the_news() {
        for bad in ["", "'''Armed conflicts", "'''Business'''\n*x [https://a.example/ ([[y", "'''Business'''\n*", "'''Business'''\n*****[[a", "'''Business'''\n*[http", "'''Business'''\n*[https://x.example/ (A", "{{{{", "<!-- never ends\n*x", "'''Business'''\n*ação [[ção|çã]] [javascript:x (y)]"] { let _ = events(bad); }
        assert_eq!(unwiki("a {{b {{c}} d}} e [[File:x.jpg|y]][[p|q]] ''r'' [1] <ref name=x>z</ref>"), "a  e q r [1] ");
        assert_eq!(drop_pairs("a}}b{{c", "{{", "}}"), "ab");
        assert!(read_intros(&serde_json::json!({ "query": 1 })).is_empty());
    }

    #[test]
    fn one_event_is_one_story() {
        let v: Value = serde_json::from_str(include_str!("samples/featured.json")).unwrap();
        let e = |s: &str| events(serde_json::from_str::<Value>(s).unwrap()["parse"]["wikitext"].as_str().unwrap());
        let mut all = e(include_str!("samples/events-22.json"));
        all.extend(e(include_str!("samples/events-21.json")));
        let pages = read_intros(&serde_json::from_str(include_str!("samples/intros.json")).unwrap());
        let s = join(in_the_news(&v), all, &pages, &chosen(&Value::Null));
        assert_eq!(s.iter().filter(|r| r.key.contains("landslide")).count(), 1);
        assert_eq!(s[0].topic, "Disasters");
        assert!(s[0].text.contains("Rescue teams reach the second village"), "the newest fact is in the text for Claude");
        let war = s.iter().find(|r| r.key == "Sample–Example war").unwrap();
        assert!(war.text.contains("The war began in 2024."), "with what the page says about it: {}", war.text);
        assert_eq!((s[1].topic.as_str(), s[2].topic.as_str()), ("Politics", "Science"));
    }

    #[test]
    fn brazil_and_the_uk_are_read_from_their_feeds() {
        let b = brazil().unwrap();
        assert_eq!(b.iter().map(|r| r.topic.as_str()).collect::<Vec<_>>(), ["Money", "Health", "Society"], "no sport, no lottery, no other site");
        assert_eq!(b[1].title, "Vacinação contra a gripe começa em janeiro em todo o país");
        assert!(b[1].text.contains("40 milhões de doses") && !b[1].text.contains('<'));
        let u = home(of("gb").unwrap(), &|_| false).unwrap();
        assert_eq!(u.iter().map(|s| s.0.line.as_str()).collect::<Vec<_>>(), ["Trains return on the Sample line after a week", "Schools & colleges get a new timetable"], "in the BBC's order");
        assert_eq!((u[0].0.url.as_str(), u[0].1.len(), u[0].0.picture.clone()), ("https://www.bbc.co.uk/news/articles/c0sample001o", 1, None));
        assert_eq!(home(of("gb").unwrap(), &|t| t.starts_with("Trains")).unwrap()[0].0.line, "Schools & colleges get a new timetable", "what was told makes room for the next one");
    }

    #[test]
    fn each_country_knows_its_own_big_words() {
        let t = |c: &str, l: [&str; 3]| l.map(|x| touches(x, of(c).unwrap()));
        assert_eq!(t("us", ["Supreme Court ends the tariffs", "Two die as a hurricane lands", "A lake is for sale"]), [Some(true), None, Some(false)]);
        assert_eq!(t("de", ["Die Gesundheitsreform kommt 2027", "Mann bei Unfall verletzt", "Ein ruhiger See"]), [Some(true), None, Some(false)], "\"die\" is no death in German");
        assert_eq!(t("fr", ["Le gouvernement présente le budget", "Un homme tué à Exempleville", "Un lac tranquille"]), [Some(true), None, Some(false)]);
        assert_eq!(t("pt", ["Orçamento: o que muda nos impostos", "Dois mortos em colisão", "Um lago calmo"]), [Some(true), None, Some(false)]);
        assert_eq!(t("es", ["El Gobierno sube las pensiones", "Un detenido por asesinato", "Un lago tranquilo"]), [Some(true), None, Some(false)]);
        // the newsroom of another country: only the pages about home, as links with its own short text
        let l = home(of("ie").unwrap(), &|_| false).unwrap();
        assert_eq!(l.iter().map(|x| (x.0.line.as_str(), x.0.topic.as_str(), x.0.source.as_str())).collect::<Vec<_>>(), [("New sample hospital opens its doors", "Ireland", "RTÉ News")]);
        assert!(l[0].1.len() == 1 && l[0].0.picture.is_none() && home(of("fr").unwrap(), &|_| false).is_err());
    }

    #[test]
    fn what_is_small_and_far_away_is_no_news() {
        let r = |title: &str, weight: u32| reach(&Raw { title: title.into(), weight, ..Raw::default() }, &chosen(&Value::Null));
        assert_eq!((r("A landslide in Sampleland destroys two villages.", 100), r("The Blue Party wins the election in Exampleland.", 40)), (0, 0));
        assert_eq!((r("The United Kingdom and Sampleland open their borders.", 40), r("A storm reaches São Paulo.", 70), r("Russia and Ukraine agree to a pause.", 60), r("A court in London closes.", 0)), (140, 170, 60, 0));
        assert_eq!(r("The Londoner newspaper ends.", 40), 0, "whole words only");
        assert_eq!(["Rail strike in January is off", "Budget: what it means for you", "Man jailed for a theft", "Two die on the A1", "A quiet lake is for sale"].map(|t| touches(t, of("gb").unwrap())), [Some(true), Some(true), None, None, Some(false)]);
        assert_eq!(reach(&Raw { title: "Schools close in Ireland.".into(), weight: 40, ..Raw::default() }, &chosen(&serde_json::json!(["ie"]))), 140, "home is what was chosen");
    }

    #[test]
    fn a_story_about_deaths_is_known_by_its_words() {
        for yes in ["At least 23 people are killed.", "Dois mortos em acidente", "The DEATH of a king", "Três vítimas"] { assert!(deaths(yes), "{yes}"); }
        for no in ["A deadline for the deal", "Skills for the future", "Mortgage rates fall", "Vacinação começa"] { assert!(!deaths(no), "{no}"); }
    }
}
