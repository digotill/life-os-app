//! The topics the user follows: Anime, Games, Football and so on. Each one that is on has its own part of the page, two stories at most.
//! A headline stands there only when it is big: something is out, got its date, won a big prize or set a record, and either a list
//! that people keep says so (Wikipedia, AniList, TVmaze) or two newsrooms tell the same thing. Nothing comes twice: `repeats` knows
//! what any part of the page said in the last two weeks, in any newsroom's words. A topic that is off is not in `TOPICS` for this file:
//! `wanted` leaves it out before the first request.
//! Newsrooms are read as links, like the BBC: their words go to the page and never to Claude. Only what `open` says may go there.

use super::editor::Before;
use super::feed::{entries, Entry};
use super::net::{self, bare, cut, get, json, plain, with, R};
use super::world::{bbc, Raw};
use chrono::{DateTime, Datelike, Days, Local, NaiveDate, TimeDelta};
use serde_json::{json as obj, Value};
use std::collections::{BTreeMap, BTreeSet};

pub struct Topic {
    /// its name in the setting and in the edition; the page has its words
    pub id: &'static str,
    feeds: &'static [&'static Feed],
    /// Words that tell the topic in a feed for more than one, and in Wikipedia's lists.
    words: &'static [&'static str],
    /// What counts here: a football club releases a shirt every week.
    takes: &'static [Kind],
}

/// One newsroom. `whole`: all of its feed is about the topic. `open`: its words may be read by Claude, as those of NASA, which are nobody's.
struct Feed { file: &'static str, name: &'static str, url: &'static str, whole: bool, open: bool }
const fn feed(file: &'static str, name: &'static str, url: &'static str, whole: bool) -> Feed { Feed { file, name, url, whole, open: false } }

static ANN: Feed = feed("t-ann.xml", "Anime News Network", "https://www.animenewsnetwork.com/news/rss.xml?ann-edition=us", true);
static MAL: Feed = feed("t-mal.xml", "MyAnimeList", "https://myanimelist.net/rss/news.xml", true);
static GEMATSU: Feed = feed("t-gematsu.xml", "Gematsu", "https://www.gematsu.com/feed", true);
static EUROGAMER: Feed = feed("t-eurogamer.xml", "Eurogamer", "https://www.eurogamer.net/feed/news", true);
static PLAYSTATION: Feed = feed("t-playstation.xml", "PlayStation Blog", "https://blog.playstation.com/feed/", true);
static XBOX: Feed = feed("t-xbox.xml", "Xbox Wire", "https://news.xbox.com/en-us/feed/", true);
static VARIETY: Feed = feed("t-variety.xml", "Variety", "https://variety.com/feed/", false);
static DEADLINE: Feed = feed("t-deadline.xml", "Deadline", "https://deadline.com/feed/", false);
static BBC_ARTS: Feed = feed("t-bbc-arts.xml", "BBC News", "https://feeds.bbci.co.uk/news/entertainment_and_arts/rss.xml", false);
static NME: Feed = feed("t-nme.xml", "NME", "https://www.nme.com/news/music/feed", true);
static BILLBOARD: Feed = feed("t-billboard.xml", "Billboard", "https://www.billboard.com/feed/", true);
static ARS: Feed = feed("t-ars.xml", "Ars Technica", "https://feeds.arstechnica.com/arstechnica/index", false);
static VERGE: Feed = feed("t-verge.xml", "The Verge", "https://www.theverge.com/rss/index.xml", false);
static BBC_TECH: Feed = feed("t-bbc-tech.xml", "BBC News", "https://feeds.bbci.co.uk/news/technology/rss.xml", false);
static BBC_SCIENCE: Feed = feed("t-bbc-science.xml", "BBC News", "https://feeds.bbci.co.uk/news/science_and_environment/rss.xml", false);
static GUARDIAN_SCIENCE: Feed = feed("t-guardian-science.xml", "The Guardian", "https://www.theguardian.com/science/rss", false);
static NASA: Feed = Feed { open: true, ..feed("t-nasa.xml", "NASA", "https://www.nasa.gov/news-release/feed/", true) };
static SPACE: Feed = feed("t-space.xml", "Space.com", "https://www.space.com/feeds/all", true);
static SPACENEWS: Feed = feed("t-spacenews.xml", "SpaceNews", "https://spacenews.com/feed/", true);
static BBC_FOOTBALL: Feed = feed("t-bbc-football.xml", "BBC Sport", "https://feeds.bbci.co.uk/sport/football/rss.xml", true);
static GUARDIAN_FOOTBALL: Feed = feed("t-guardian-football.xml", "The Guardian", "https://www.theguardian.com/football/rss", true);
static BBC_F1: Feed = feed("t-bbc-f1.xml", "BBC Sport", "https://feeds.bbci.co.uk/sport/formula1/rss.xml", true);
static AUTOSPORT: Feed = feed("t-autosport.xml", "Autosport", "https://www.autosport.com/rss/f1/news/", true);
static GUARDIAN_F1: Feed = feed("t-guardian-f1.xml", "The Guardian", "https://www.theguardian.com/sport/formulaone/rss", true);
static GUARDIAN_BOOKS: Feed = feed("t-guardian-books.xml", "The Guardian", "https://www.theguardian.com/books/rss", true);
static LITHUB: Feed = feed("t-lithub.xml", "Literary Hub", "https://lithub.com/feed/", true);
static GSMARENA: Feed = feed("t-gsmarena.xml", "GSMArena", "https://www.gsmarena.com/rss-news-reviews.php3", true);
static TOMS: Feed = feed("t-toms.xml", "Tom's Hardware", "https://www.tomshardware.com/feeds/all", true);

/// Every topic of its own, in the order of the card. The words of the page are in `src/lib/updates/topics.ts`, a test holds the two together.
pub static TOPICS: [Topic; 11] = {
    use Kind::*;
    const ALL: &[Kind] = &[Out, Date, Prize, Record];
    [
        Topic { id: "anime", feeds: &[&ANN, &MAL], words: &["anime", "manga"], takes: ALL },
        Topic { id: "games", feeds: &[&GEMATSU, &EUROGAMER, &PLAYSTATION, &XBOX], words: &["video game", "video games", "game awards", "nintendo", "playstation", "xbox"], takes: ALL },
        Topic { id: "films", feeds: &[&VARIETY, &DEADLINE, &BBC_ARTS], words: &["film", "films", "movie", "movies", "series", "season", "box office", "oscar", "oscars", "academy award", "academy awards", "emmy", "emmys", "bafta", "golden globe", "golden globes", "palme d or", "netflix", "disney", "hbo", "pixar", "actor", "actress", "director"], takes: ALL },
        Topic { id: "music", feeds: &[&NME, &BILLBOARD, &BBC_ARTS], words: &["music", "album", "albums", "song", "songs", "single", "singer", "band", "tour", "concert", "grammy", "grammys", "brit awards", "eurovision", "spotify", "chart"], takes: ALL },
        Topic { id: "tech", feeds: &[&ARS, &VERGE, &BBC_TECH], words: &["apple", "google", "microsoft", "amazon", "meta", "samsung", "sony", "tesla", "intel", "nvidia", "amd", "chip", "chips", "software", "windows", "browser", "robot", "robots", "headset", "smart", "app", "internet", "computer", "battery", "startup"], takes: ALL },
        Topic { id: "science", feeds: &[&BBC_SCIENCE, &GUARDIAN_SCIENCE], words: &["science", "scientists", "scientist", "researchers", "physics", "chemistry", "medicine", "biology", "fossil", "fossils", "dinosaur", "vaccine", "species", "dna", "nobel", "archaeologists", "telescope", "malaria", "cancer", "nature", "hottest", "warmest"], takes: &[Out, Prize, Record] },
        Topic { id: "space", feeds: &[&NASA, &SPACE, &SPACENEWS], words: &["nasa", "esa", "spacex", "spacecraft", "rocket", "moon", "mars", "orbit", "astronaut", "astronauts", "asteroid", "comet", "space station", "lunar", "satellite", "spaceflight"], takes: ALL },
        Topic { id: "football", feeds: &[&BBC_FOOTBALL, &GUARDIAN_FOOTBALL], words: &["football", "fifa", "uefa", "premier league", "champions league", "fa cup", "la liga", "serie a", "ballon d or", "world cup", "copa america", "libertadores", "brasileirão"], takes: &[Prize, Record] },
        Topic { id: "f1", feeds: &[&BBC_F1, &AUTOSPORT, &GUARDIAN_F1], words: &["formula one", "formula 1", "f1", "grand prix"], takes: ALL },
        Topic { id: "books", feeds: &[&GUARDIAN_BOOKS, &LITHUB, &BBC_ARTS], words: &["book", "books", "novel", "novels", "author", "writer", "booker", "pulitzer", "literature", "poet", "poetry"], takes: ALL },
        Topic { id: "phones", feeds: &[&GSMARENA, &TOMS, &VERGE, &ARS], words: &["phone", "phones", "iphone", "ipad", "galaxy", "pixel", "android", "ios", "laptop", "laptops", "macbook", "tablet", "gpu", "cpu", "ryzen", "radeon", "geforce", "rtx", "snaperagon", "monitor", "processor", "steam deck"], takes: ALL },
    ]
};
pub fn topic(id: &str) -> Option<&'static Topic> { TOPICS.iter().find(|t| t.id == id) }

// ---- The choice of the user ----

/// The parts of the page that he can turn on and off, besides the topics. "news" is the big story, the world and the chosen countries.
const PARTS: [&str; 5] = ["news", "ai", "out", "good", "picture"];
/// On until he chooses: all there was, and the two he named.
const FIRST: [&str; 7] = ["news", "ai", "out", "anime", "games", "good", "picture"];

/// Whether this may be the setting `updates_topics`: names of parts, in their order, each once.
pub fn valid(v: &Value) -> bool {
    v.as_array().is_some_and(|l| { let mut had = BTreeSet::new(); l.iter().all(|t| t.as_str().is_some_and(|t| (PARTS.contains(&t) || topic(t).is_some()) && had.insert(t))) })
}

/// The parts to make, by their names in the edition; `home` are those of the countries. What is off is not here, so nothing of it is asked for.
pub fn wanted(setting: &Value, home: &[&'static str]) -> Vec<String> {
    let on: Vec<&str> = match setting.as_array() { Some(l) => l.iter().filter_map(Value::as_str).collect(), None => FIRST.to_vec() };
    let mut out: Vec<String> = vec![];
    for t in on {
        let parts = if t == "news" { [&["one", "world"], home].concat() } else { vec![t] };
        for p in parts { if (PARTS.contains(&t) || topic(t).is_some()) && !out.iter().any(|o| o == p) { out.push(p.to_string()); } }
    }
    out
}

// ---- What is big ----

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind { /** it is there today */ Out, /** its day is known now */ Date, Prize, Record }

/// Small letters and one space between words, with one at each end, so whole words are found: " the oscars ".
fn small(s: &str) -> String { format!(" {} ", s.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")) }
fn has(said: &str, words: &[&str]) -> bool { words.iter().any(|w| said.contains(&format!(" {w} "))) }

/// What makes a headline big, or None. By words, as no newsroom marks it. Talk about a thing is no news of it: a review, a list, a rumour, a question.
pub fn big(title: &str, day: NaiveDate) -> Option<Kind> {
    const TALK: [&str; 35] = ["review", "reviews", "how to", "everything we know", "what we know", "everything you need", "deal", "deals", "discount", "rumour", "rumours", "rumor", "rumors", "leak", "leaks", "leaked", "opinion", "interview", "podcast", "quiz", "preview", "reportedly", "could", "might", "ranked", "explained", "recap", "hands on", "obituary", "dies", "nominations", "nominated", "odds", "shortlist", "longlist"];
    const STARTS: [&str; 24] = ["best", "top", "how", "why", "what", "when", "where", "which", "who", "is", "are", "can", "should", "will", "watch", "listen", "opinion", "live", "every", "inside", "meet", "from", "after", "if"];
    const PRIZE: [&str; 34] = ["award", "awards", "prize", "oscar", "oscars", "grammy", "grammys", "nobel", "booker", "pulitzer", "bafta", "baftas", "emmy", "emmys", "ballon d or", "golden globe", "golden globes", "palme d or", "golden lion", "eurovision", "cup", "title", "championship", "championships", "champions league", "premier league", "trophy", "medal", "game of the year", "album of the year", "grand prix", "final", "world champion", "world champions"];
    const WON: [&str; 17] = ["wins", "won", "awarded", "crowned", "becomes", "become", "clinches", "clinch", "seals", "secures", "lifts", "lift", "takes home", "goes to", "beats", "beat", "defeats"];
    const BREAKS: [&str; 28] = ["break", "breaks", "broke", "breaking", "broken", "sets", "set", "smashes", "hits", "new", "high", "highest", "lowest", "fastest", "longest", "most", "biggest", "largest", "sells", "sales", "world", "all time", "box office", "attendance", "hottest", "warmest", "earns", "ever"];
    const COMES: [&str; 35] = ["launch", "launches", "launching", "launched", "premiered", "release", "releases", "releasing", "released", "premiere", "premieres", "premiering", "debut", "debuts", "arrive", "arrives", "arriving", "open", "opens", "begins", "starts", "returns", "return", "coming", "comes", "hits", "lands", "streams", "slated", "scheduled", "due", "out", "announced", "delayed", "opening"];
    const OUT: [&str; 27] = ["out now", "now available", "available now", "now out", "is out", "are out", "out today", "released", "releases", "launches", "launched", "arrives", "premieres", "premiered", "debuts", "debuted", "unveils", "unveiled", "introduces", "goes on sale", "starts today", "lands", "landed", "discover", "discovers", "discovered", "lifts off"];
    /// What comes out all the time around a thing, and is not the thing.
    const PART: [&str; 19] = ["statement", "trailer", "teaser", "update", "patch", "screenshots", "demo", "report", "clip", "footage", "poster", "visual", "beta", "video", "photos", "results", "schedule", "lineup", "discount"];

    let t = small(title);
    let first = t.split_whitespace().next()?;
    let second = t.split_whitespace().nth(1).unwrap_or_default();
    // "10 games to play": a list. "2026 Booker Prize" and "10 million copies" are none
    let list = first.len() < 4 && first.bytes().all(|b| b.is_ascii_digit()) && !["million", "billion", "years"].contains(&second);
    if title.trim_end().ends_with('?') || STARTS.contains(&first) || list || has(&t, &TALK) { return None; }
    // "beat Exampton to win the cup" is a win, "want to win the cup" is a wish
    let hopes = (t.contains(" to win ") && !has(&t, &["beat", "beats", "defeat", "defeats"])) || has(&t, &["can win", "must win", "hopes", "bid", "wants", "draw"]);
    if !hopes && has(&t, &PRIZE) && (has(&t, &WON) || t.contains(" win ")) { return Some(Kind::Prize); }
    let many = has(&t, &["million copies", "million sold", "million players", "billion"]) && has(&t, &["passes", "crosses", "tops", "hits", "reaches", "sells", "sold", "surpasses", "earns"]);
    if many || (t.contains(" record ") && !has(&t, &["record label", "record deal", "record store", "record company"]) && has(&t, &BREAKS)) { return Some(Kind::Record); }
    let when = when(title, day);
    if has(&t, &COMES) {
        match when {
            Some(When::On(d)) if d > day => return Some(Kind::Date),
            Some(When::On(d)) if day - d <= TimeDelta::days(2) => return if has(&t, &PART) { None } else { Some(Kind::Out) },
            Some(When::Later) => return Some(Kind::Date),
            Some(When::On(_)) => return None, // it speaks of an old day
            None => {}
        }
    }
    if has(&t, &["release date", "launch date", "premiere date", "opening date"]) { return Some(Kind::Date); }
    (has(&t, &OUT) && !has(&t, &PART)).then_some(Kind::Out)
}

const MONTHS: [&str; 12] = ["january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december"];
fn month(w: &str) -> Option<u32> { let w = w.to_lowercase(); MONTHS.iter().position(|m| *m == w || (w.len() == 3 && m.starts_with(&w)) || (w == "sept" && *m == "september")).map(|i| i as u32 + 1) }

#[derive(Debug, PartialEq)]
enum When { On(NaiveDate), /** a month, a season or a year to come */ Later }

/// The day a headline names: "March 5", "5 March 2027", "in March", "spring 2027". Without a year it is the nearest such day.
fn when(title: &str, day: NaiveDate) -> Option<When> {
    let w: Vec<&str> = title.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let number = |i: Option<usize>| i.and_then(|i| w.get(i)).and_then(|x| x.trim_end_matches(|c: char| c.is_alphabetic()).parse::<u32>().ok());
    let year = |i: usize| number(Some(i)).filter(|y| (2000..=2100).contains(y)).map(|y| y as i32);
    for (i, x) in w.iter().enumerate() {
        let Some(m) = month(x) else { continue };
        let one = |n: Option<u32>| n.filter(|d| (1..=31).contains(d));
        let (d, y) = match (one(number(Some(i + 1))), one(number(i.checked_sub(1)))) { (Some(d), _) => (Some(d), year(i + 2)), (None, Some(d)) => (Some(d), year(i + 1)), _ => (None, year(i + 1)) };
        // "may" is a word too: only with a number beside it
        if m == 5 && d.is_none() && y.is_none() { continue; }
        let y0 = y.unwrap_or(day.year());
        let Some(d) = d else {
            // a month alone: this one is as good as now, one that is over belongs to the next year
            return Some(if y.is_some_and(|y| (y, m) < (day.year(), day.month())) { When::On(NaiveDate::from_ymd_opt(y0, m, 1)?) } else { When::Later });
        };
        let at = NaiveDate::from_ymd_opt(y0, m, d)?;
        // "January 9" in December is the one to come, "December 24" in January the one that was
        let near = if y.is_some() { at } else if day - at > TimeDelta::days(183) { NaiveDate::from_ymd_opt(y0 + 1, m, d)? } else if at - day > TimeDelta::days(183) { NaiveDate::from_ymd_opt(y0 - 1, m, d)? } else { at };
        return Some(When::On(near));
    }
    let t = small(title);
    if has(&t, &["today", "tonight"]) { return Some(When::On(day)); }
    let next = day.year() + 1;
    if has(&t, &["next year", "next month", "next week", "tomorrow", &next.to_string(), &(next + 1).to_string()]) { return Some(When::Later); }
    has(&t, &["this spring", "this summer", "this autumn", "this fall", "this winter", "next spring", "next summer", "next autumn", "next fall"]).then_some(When::Later)
}

// ---- Nothing twice ----

/// The names in a headline, without the words that every newsroom chooses for itself, and the number of a second or third part.
fn names(title: &str) -> (BTreeSet<String>, BTreeSet<u32>) {
    const DROP: &str = " the and for with from into over under after before of in on at to by as an is are was be its it his her their this that these than then about out up off new now today tonight tomorrow yesterday next this first more \
launch launches launched launching release releases released releasing premiere premieres premiered premiering debut debuts debuted arrive arrives arrived arriving open opens begin begins start starts started return returns coming comes come hits hit lands landed available streams streaming slated scheduled set sets due gets get got reveals revealed reveal announces announced announce confirms confirmed unveils unveiled introduces brings heads date dates day window delayed delay goes sale \
wins win won award awards awarded prize takes take home crowned becomes become clinches clinch seals secures beats beat defeats final title best record records breaks break broke broken breaking smashes passes crosses tops reaches sells sold million billion copies players fastest highest biggest most ever \
anime manga game games video film films movie movies tv show series season part cour volume album single song book novel phone smartphone official officially globally global worldwide world exclusive edition full ps4 ps5 xbox pc switch steam crunchyroll netflix disney prime hbo max has have had will says said ";
    const UNITS: &str = " million billion years year goals goal days day hours months weeks percent points point times copies games players people episodes gb tb inch year-old ";
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    // "3-1" is a score: its two numbers are no part of a series
    let text: String = title.split_whitespace().filter(|w| !w.trim_matches(|c: char| !c.is_alphanumeric()).split_once(['-', '–']).is_some_and(|(a, b)| digits(a) && digits(b))).flat_map(|w| [w, " "]).collect();
    let words: Vec<&str> = text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let at = |i: usize| words.get(i).copied().unwrap_or_default().to_lowercase();
    let (mut out, mut numbers) = (BTreeSet::new(), BTreeSet::new());
    for (i, raw) in words.iter().enumerate() {
        let w = &at(i);
        if let Some(n) = part_number(w, raw.chars().all(|c| "IVX".contains(c))) {
            let by_month = month(&at(i + 1)).is_some() || (i > 0 && month(&at(i - 1)).is_some());
            if i > 0 && n > 0 && n < 100 && !by_month && !UNITS.contains(&format!(" {} ", at(i + 1))) { numbers.insert(n); }
            continue;
        }
        if w.chars().count() < 2 || DROP.contains(&format!(" {w} ")) || month(w).is_some() && w != "may" && w != "march" { continue; }
        // "scientists" and "scientist" are one
        out.insert(w.strip_suffix('s').filter(|s| s.len() > 3 && !s.ends_with('s')).unwrap_or(w).to_string());
    }
    (out, numbers)
}
/// "2", "2nd", "second" and "II" are one number.
fn part_number(w: &str, roman: bool) -> Option<u32> {
    if let Ok(n) = w.trim_end_matches(|c: char| c.is_alphabetic()).parse::<u32>() && ["", "st", "nd", "rd", "th"].contains(&w.trim_start_matches(|c: char| c.is_ascii_digit())) { return Some(n); }
    if roman && w.len() > 1 { return ["ii", "iii", "iv", "v", "vi", "vii", "viii", "ix", "x", "xi", "xii", "xiii", "xiv", "xv", "xvi"].iter().position(|r| *r == w).map(|i| i as u32 + 2); }
    ["second", "third", "fourth", "fifth", "sixth"].iter().position(|r| *r == w).map(|i| i as u32 + 2)
}

/// Whether two headlines tell of the same thing, each in its own words: most of the names of the shorter one stand in the other.
/// "Lantern Quest 2" and "Lantern Quest 3" are two things.
pub fn same(a: &str, b: &str) -> bool {
    let ((a, an), (b, bn)) = (names(a), names(b));
    if !an.is_empty() && !bn.is_empty() && an.is_disjoint(&bn) { return false; }
    let (both, less, more) = (a.intersection(&b).count(), a.len().min(b.len()), a.len().max(b.len()));
    match less { 0 => false, 1 => both == 1 && more <= 4, _ => both >= 2 && both * 5 >= less * 3 }
}

/// Something the page said before, or says now in another part.
#[derive(Debug, Clone, PartialEq)]
pub struct Told { pub key: String, pub title: String, pub kind: Option<Kind> }

/// Whether a story was told: the story itself, or the same event in other words. One thing may come again: what had only its day
/// is out now.
pub fn repeats(key: &str, title: &str, kind: Option<Kind>, told: &[Told]) -> bool {
    told.iter().any(|t| t.key == key || (same(&t.title, title) && !(t.kind == Some(Kind::Date) && kind == Some(Kind::Out))))
}

/// All that the pages of the last two weeks said, for `repeats`. A shop's price is no news of the game itself.
pub fn told(before: &Before) -> Vec<Told> { before.iter().flat_map(|(k, (_, s))| telling(k, &s.line, &s.title)).collect() }
/// The same for one story: by its line on the page and by its source's own headline.
pub fn telling(key: &str, line: &str, title: &str) -> Vec<Told> {
    if ["sale ", "free ", "money"].iter().any(|p| key.starts_with(p)) { return vec![]; }
    let kind = kind_in(key);
    [line, title].into_iter().filter(|t| !t.is_empty()).map(|t| Told { key: key.into(), title: t.into(), kind }).collect()
}
/// A story's name in the saved file says that it had only its day: "t:date:https://…".
fn kind_in(key: &str) -> Option<Kind> { key.starts_with("t:date:").then_some(Kind::Date) }
fn key(kind: Kind, of: &str) -> String { format!("t:{}:{of}", if kind == Kind::Date { "date" } else { "is" }) }

/// A headline that is big. `sure`: a list that people keep says so, and one source is enough.
#[derive(Debug, Clone, PartialEq)]
pub struct Big { pub raw: Raw, pub kind: Kind, pub sure: bool, pub open: bool }

/// The biggest of one topic, `most` of them: one story for one event, told by a sure list or by two newsrooms, and nothing that was told.
pub fn pick(all: Vec<Big>, told: &[Told], most: usize) -> Vec<Big> {
    let mut groups: Vec<Vec<Big>> = vec![];
    for b in all {
        match groups.iter_mut().find(|g| g.iter().any(|x| x.raw.url == b.raw.url || same(&x.raw.title, &b.raw.title))) { Some(g) => g.push(b), None => groups.push(vec![b]) }
    }
    let rooms = |g: &[Big]| g.iter().map(|b| b.raw.source.trim_end_matches(", via Wikipedia")).collect::<BTreeSet<_>>().len();
    let mut good: Vec<(u32, Big)> = groups.into_iter().filter_map(|g| {
        let (n, sure) = (rooms(&g), g.iter().any(|b| b.sure));
        // each headline of the event is held against what was told: another one may have the words of last week
        if (n < 2 && !sure) || g.iter().any(|b| repeats(&b.raw.key, &b.raw.title, Some(b.kind), told)) { return None; }
        let weight = n as u32 * 30 + g.iter().map(|b| b.raw.weight).max().unwrap_or(0) + if g[0].kind == Kind::Date { 0 } else { 20 };
        let names: Vec<String> = g.iter().map(|b| b.raw.source.clone()).collect::<BTreeSet<_>>().into_iter().collect();
        let mut one = g.iter().find(|b| b.sure).unwrap_or(&g[0]).clone();
        if one.raw.text.is_empty() { one.raw.text = g.iter().filter(|b| b.open == one.open).map(|b| b.raw.text.clone()).max_by_key(String::len).unwrap_or_default(); }
        if one.raw.picture.is_none() { one.raw.picture = g.iter().find_map(|b| b.raw.picture.clone()); }
        if n > 1 { one.raw.text = format!("{} Told by {}.", one.raw.text, names.join(" and ")).trim().to_string(); }
        one.raw.weight = weight;
        Some((weight, one))
    }).collect();
    good.sort_by_key(|g| std::cmp::Reverse(g.0)); // stable: the order of the sources stays within one weight
    good.truncate(most);
    good.into_iter().map(|g| g.1).collect()
}

// ---- The sources ----

/// What the topics that are due found: the big ones of each, not yet compared with the page, and who did not answer.
#[derive(Default)]
pub struct Found { pub of: BTreeMap<&'static str, Vec<Big>>, pub fails: Vec<(&'static str, String)>, /** topics with one source at least that answered */ pub heard: BTreeSet<&'static str> }

/// The answers of the sources as they came.
#[derive(Default)]
pub struct Got { feeds: Vec<(&'static Feed, R<Vec<Entry>>)>, anime: Option<R<Vec<Big>>>, series: Option<R<Vec<Big>>> }

/// Asks the sources of these topics, all at once and each one once.
pub fn fetch(due: &[&'static Topic], now: DateTime<Local>) -> Got {
    let day = now.date_naive();
    let mut feeds: Vec<&'static Feed> = vec![];
    for f in due.iter().flat_map(|t| t.feeds) { if !feeds.iter().any(|x| x.file == f.file) { feeds.push(f); } }
    let is_due = |id: &str| due.iter().any(|t| t.id == id);
    std::thread::scope(|t| {
        let anime = is_due("anime").then(|| t.spawn(move || anilist(day)));
        let series = is_due("films").then(|| t.spawn(move || tvmaze(day)));
        let jobs: Vec<_> = feeds.iter().map(|f| t.spawn(move || get(f.file, f.url, 6).map(|x| entries(&x)).and_then(|l| if l.is_empty() { Err("no stories".to_string()) } else { Ok(l) }))).collect();
        let feeds = feeds.iter().zip(jobs).map(|(f, j)| (*f, j.join().unwrap_or(Err("stopped".into())))).collect();
        let own = |h: Option<std::thread::ScopedJoinHandle<R<Vec<Big>>>>| h.map(|h| h.join().unwrap_or(Err("stopped".into())));
        Got { feeds, anime: own(anime), series: own(series) }
    })
}

/// What is big in the answers. `wiki` is what Wikipedia's front page and lists have today; None when they did not come.
pub fn sort(due: &[&'static Topic], got: Got, wiki: Option<&[Raw]>, now: DateTime<Local>) -> Found {
    let day = now.date_naive();
    let mut out = Found::default();
    for (id, name, own) in [("anime", "AniList", got.anime), ("films", "TVmaze", got.series)] {
        match own { Some(Ok(l)) => { out.heard.insert(id); out.of.entry(id).or_default().extend(l); } Some(Err(e)) => out.fails.push((id, super::miss(name, &e))), None => {} }
    }
    let mut missed = BTreeSet::new(); // a feed that two topics read is named in the log once
    for t in due {
        let list = out.of.entry(t.id).or_default();
        if let Some(w) = wiki { out.heard.insert(t.id); list.extend(w.iter().filter(|r| has(&small(&format!("{} {}", r.title, r.key)), t.words)).filter_map(|r| from_wiki(r, t, day))); }
        for (f, r) in got.feeds.iter().filter(|(f, _)| t.feeds.iter().any(|x| x.file == f.file)) {
            match r {
                Ok(l) => { out.heard.insert(t.id); list.extend(l.iter().filter_map(|e| from_feed(e, f, t, now))); }
                Err(e) => { if missed.insert(f.file) { super::miss(f.name, e); } out.fails.push((t.id, f.name.into())); }
            }
        }
    }
    out
}

/// A headline of a newsroom of the last two days, when it is big and about the topic.
fn from_feed(e: &Entry, f: &Feed, t: &Topic, now: DateTime<Local>) -> Option<Big> {
    let age = e.at.map_or(TimeDelta::zero(), |at| now.signed_duration_since(at));
    if age > TimeDelta::hours(48) || age < TimeDelta::hours(-2) || !(f.whole || has(&small(&e.title), t.words)) { return None; }
    let title = plain(&e.title, 200);
    let kind = big(&title, now.date_naive()).filter(|k| t.takes.contains(k))?;
    let url = bare(&e.link)?;
    let text = net::sentences(&e.text(700), 4, 240).into_iter().filter(|l| !l.ends_with("Read more") && !l.to_lowercase().contains("appeared first on")).collect::<Vec<_>>().join(" ");
    Some(Big { raw: Raw { id: net::id("t", &url), key: key(kind, &url), url, source: f.name.into(), topic: String::new(), title, text, picture: None, weight: 0 }, kind, sure: false, open: f.open && !bbc(&e.link) })
}

/// A line of Wikipedia: people there chose it already.
fn from_wiki(r: &Raw, t: &Topic, day: NaiveDate) -> Option<Big> {
    let kind = big(&r.title, day).filter(|k| t.takes.contains(k))?;
    Some(Big { raw: Raw { id: net::id("t", &r.url), key: key(kind, &r.url), topic: String::new(), weight: 50, ..r.clone() }, kind, sure: true, open: true })
}

// AniList: every season it is told how many people follow a title. No account and no name goes there.
/// So many people have it in their list when a new season is big.
const FOLLOWED: u64 = 40_000;
fn anilist(day: NaiveDate) -> R<Vec<Big>> {
    let n = |d: NaiveDate| d.year() * 10000 + d.month() as i32 * 100 + d.day() as i32;
    let query = "query($a:FuzzyDateInt,$b:FuzzyDateInt){Page(perPage:30){media(type:ANIME,isAdult:false,genre_not_in:[\"Hentai\",\"Ecchi\"],format_in:[TV,ONA,MOVIE],startDate_greater:$a,startDate_lesser:$b,sort:POPULARITY_DESC){title{english romaji} startDate{year month day} popularity episodes genres format siteUrl bannerImage}}}";
    let v = json(&net::ask("t-anilist.json", "https://graphql.anilist.co", &obj!({ "query": query, "variables": { "a": n(day - Days::new(2)), "b": n(day + Days::new(1)) } }).to_string(), 2)?)?;
    v["data"]["Page"]["media"].as_array().map(|l| l.iter().filter_map(|m| season(m, day)).collect()).ok_or("no list".into())
}
fn season(m: &Value, day: NaiveDate) -> Option<Big> {
    if m["isAdult"] == true || m["popularity"].as_u64()? < FOLLOWED { return None; }
    let d = |k: &str| m["startDate"][k].as_u64().map(|n| n as u32);
    let at = NaiveDate::from_ymd_opt(d("year")? as i32, d("month")?, d("day")?).filter(|d| (0..=1).contains(&(day - *d).num_days()))?;
    let name = plain(m["title"]["english"].as_str().or(m["title"]["romaji"].as_str())?, 120);
    let url = bare(m["siteUrl"].as_str()?)?;
    let film = m["format"] == "MOVIE";
    let genres = m["genres"].as_array().into_iter().flatten().filter_map(Value::as_str).take(3).collect::<Vec<_>>().join(", ");
    let text = [m["episodes"].as_u64().filter(|_| !film).map(|n| format!("It has {n} episodes.")), (!genres.is_empty()).then(|| format!("Its kinds: {}.", plain(&genres, 80))), m["popularity"].as_u64().map(|p| format!("About {} people on AniList follow it.", thousands(p)))].into_iter().flatten().collect::<Vec<_>>().join(" ");
    Some(made(url, "AniList", format!("{name} {}.", came(film, at == day)), text, m["bannerImage"].as_str().and_then(net::link), 60))
}
fn came(film: bool, today: bool) -> &'static str { match (film, today) { (true, true) => "is out today", (true, false) => "came out yesterday", (false, true) => "starts today", (false, false) => "started yesterday" } }
/// "52,000", rounded: it changes every minute.
fn thousands(n: u64) -> String { format!("{},000", (n + 500) / 1000) }

// TVmaze: its plan of a day, for streaming and for television. `weight` says how many people look at a series there, 100 at most.
const LOVED: i64 = 95;
fn tvmaze(day: NaiveDate) -> R<Vec<Big>> {
    let (mut out, mut last) = (vec![], None);
    for d in [day, day - Days::new(1)] {
        for (file, base, more) in [("web", "https://api.tvmaze.com/schedule/web", None), ("us", "https://api.tvmaze.com/schedule", Some(("country", "US")))] {
            let date = d.to_string();
            let words: Vec<(&str, &str)> = [("date", date.as_str())].into_iter().chain(more).collect();
            match get(&format!("t-tvmaze-{file}-{}.json", if d == day { "0" } else { "1" }), &with(base, &words), 8).and_then(|t| json(&t)) {
                Ok(v) => out.extend(v.as_array().into_iter().flatten().filter_map(|e| start(e, d == day))),
                Err(e) => last = Some(e),
            }
        }
    }
    match last { Some(e) if out.is_empty() => Err(e), _ => Ok(out) }
}
/// The first episode of a season of a series that many people love. Anime has its own topic.
fn start(e: &Value, today: bool) -> Option<Big> {
    let show = if e["show"].is_object() { &e["show"] } else { &e["_embedded"]["show"] };
    if e["number"].as_u64()? != 1 || show["weight"].as_i64()? < LOVED || !matches!(show["type"].as_str(), Some("Scripted" | "Animation")) || show["language"] == "Japanese" { return None; }
    let name = plain(show["name"].as_str()?, 120);
    let line = match e["season"].as_u64()? { 1 => format!("{name}, a new series, {}.", came(false, today)), n => format!("Season {n} of {name} {}.", came(false, today)) };
    let on = plain(show["webChannel"]["name"].as_str().or(show["network"]["name"].as_str()).unwrap_or_default(), 60);
    let genres = show["genres"].as_array().into_iter().flatten().filter_map(Value::as_str).take(3).collect::<Vec<_>>().join(", ");
    let text = [(!on.is_empty()).then(|| format!("It is on {on}.")), (!genres.is_empty()).then(|| format!("Its kinds: {}.", plain(&genres, 80)))].into_iter().flatten().collect::<Vec<_>>().join(" ");
    Some(made(bare(show["url"].as_str()?)?, "TVmaze", line, text, None, 40))
}
/// A line this app wrote itself from a number and a name: it needs no Claude.
fn made(url: String, source: &str, title: String, text: String, picture: Option<String>, weight: u32) -> Big {
    Big { raw: Raw { id: net::id("t", &url), key: key(Kind::Out, &format!("{url} {}", cut(&title, 60))), url, source: source.into(), topic: String::new(), title, text, picture, weight }, kind: Kind::Out, sure: true, open: false }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> NaiveDate { s.parse().unwrap() }
    fn today() -> NaiveDate { d("2026-12-22") }
    fn now() -> DateTime<Local> { today().and_hms_opt(8, 0, 0).unwrap().and_local_timezone(Local).unwrap() }
    fn story(source: &str, title: &str, sure: bool) -> Big {
        let url = format!("https://{}.example/{}", source.to_lowercase().replace(' ', ""), title.to_lowercase().replace(' ', "-"));
        let kind = big(title, today()).unwrap_or_else(|| panic!("{title}"));
        Big { raw: Raw { id: net::id("t", &url), key: key(kind, &url), url, source: source.into(), title: title.into(), ..Raw::default() }, kind, sure, open: false }
    }
    fn lines(l: &[Big]) -> Vec<&str> { l.iter().map(|b| b.raw.title.as_str()).collect() }

    #[test]
    fn only_what_is_out_dated_won_or_a_record_is_big() {
        use Kind::*;
        for (title, kind) in [
            ("Paper Lantern Season 3 starts today", Out), ("Moss Kingdom 2 is out now on PC", Out), ("Otter unveils the Pebble 5 phone", Out), ("Sample Probe lands on an asteroid", Out), ("Copper Cart launches December 21", Out),
            ("Moss Kingdom 2 launches March 5, 2027", Date), ("Paper Lantern Anime Reveals April 5 Premiere", Date), ("The Glass Coast returns in spring 2027", Date), ("Harbour Cats film delayed to 2028", Date), ("Moss Kingdom 2 release date announced", Date), ("Silver Orchard premieres 9 January", Date),
            ("Ana Exemplo wins the Sample Prize for literature", Prize), ("The Quiet Orchard won Game of the Year", Prize), ("Sampleland beats Exampleland 2–1 in the final", Prize), ("Sampleton win the League Cup", Prize), ("2026 Sample Cup: Sampleton lifts the trophy", Prize),
            ("The Glass Coast breaks the box office record", Record), ("Moss Kingdom passes 10 million copies sold", Record), ("2026 is the hottest year on record", Record),
        ] { assert_eq!(big(title, today()), Some(kind), "{title}"); }
        for small in ["", "?", "Review: Moss Kingdom 2 is out now", "10 games to play over the holidays", "Best phones released this year", "When does The Glass Coast return?", "How the Sample Prize is won", "Sampleton want to win the League Cup", "Nominations for the Sample Awards are out now",
            "Moss Kingdom 2 could launch in March", "Harbour Cats gets a new trailer", "Otter releases statement about its phone", "Singer signs a record deal", "Copper Cart launched on March 5, 2024", "Exampton sack their manager", "Rumour: Pebble 6 launches in May", "The day in pictures"] { assert_eq!(big(small, today()), None, "{small}"); }
    }

    #[test]
    fn a_day_is_read_with_the_year_it_must_have() {
        assert_eq!(when("Out January 9", today()), Some(When::On(d("2027-01-09"))));
        assert_eq!(when("Out 9th January 2028", today()), Some(When::On(d("2028-01-09"))));
        assert_eq!(when("Out December 24", d("2027-01-03")), Some(When::On(d("2026-12-24"))));
        assert_eq!((when("In March", today()), when("It may come", today()), when("Out May 5", today())), (Some(When::Later), None, Some(When::On(d("2027-05-05")))));
        assert_eq!((when("31 February", today()), when("Season 2", today()), when("Out in 2027", today())), (None, None, Some(When::Later)));
    }

    #[test]
    fn one_event_is_known_in_the_words_of_two_newsrooms() {
        for (a, b) in [
            ("Moss Kingdom 2 launches March 5, 2027", "Moss Kingdom 2 gets a March release date"), ("Paper Lantern Season 3 Anime Reveals April 5 Premiere", "'Paper Lantern' 3rd Season Premieres on April 5"), ("Paper Lantern III is out now", "Paper Lantern 3 launches today"),
            ("Sampleton beat Exampton to win Sample League Cup", "Sampleton win League Cup final as Exampton fade late"), ("Ana Exemplo wins the Nobel Prize in literature", "Nobel literature prize goes to Ana Exemplo"), ("Big Sample Two", "Big Sample Two launches today"), ("Sampleton 3-1 Exampton: Cup final report", "Sampleton beat Exampton in Cup final"),
        ] { assert!(same(a, b) && same(b, a), "{a} | {b}"); }
        for (a, b) in [
            ("Lantern Quest 2 is out now", "Lantern Quest 3 is out now"), ("Moss Kingdom 2 launches March 5", "Copper Cart launches March 5"), ("Ana Exemplo wins the Nobel Prize in physics", "Bruno Modelo wins the Nobel Prize in medicine"), ("Season 2 starts today", "Season 2 starts today"), ("", "Moss Kingdom"), ("The Glass Coast returns", "The Quiet Coast returns"),
        ] { assert!(!same(a, b), "{a} | {b}"); }
    }

    #[test]
    fn nothing_that_was_told_comes_again() {
        let told = telling("t:is:https://a.example/1", "The game Moss Kingdom 2 is here.", "Moss Kingdom 2 is out now");
        assert!(repeats("t:is:https://a.example/1", "Something else", None, &told), "the story itself");
        assert!(repeats("x", "Moss Kingdom 2 launches today on PC", Some(Kind::Out), &told), "another newsroom");
        assert!(!repeats("x", "Moss Kingdom 3 launches today on PC", Some(Kind::Out), &told));
        // its day was told last week. That it is out is news, that it has a day is not
        let dated = telling("t:date:https://a.example/2", "", "Copper Moon launches December 22");
        assert!(!repeats("x", "Copper Moon is out now", Some(Kind::Out), &dated) && repeats("x", "Copper Moon gets a release date", Some(Kind::Date), &dated));
        assert!(!repeats("x", "Copper Moon is out now", Some(Kind::Out), &telling("sale 1 £5", "Copper Moon", "")), "a sale is no news of the game");
        // a story of another part, with only the line that the page had
        assert!(repeats("x", "Sampleland beats Exampleland in the Sample Cup final", None, &telling("2026 Sample Cup", "Sampleland wins the Sample Cup against Exampleland.", "")));
    }

    #[test]
    fn a_story_needs_two_newsrooms_or_a_list_that_people_keep() {
        let all = || vec![story("One", "Copper Cart is out now", false), story("One", "Moss Kingdom 2 launches March 5, 2027", false), story("Two", "Moss Kingdom 2 gets a March release date", false), story("AniList", "Paper Lantern Season 3 starts today.", true),
            story("One", "Harbour Lights breaks the sales record", false), story("One", "Harbour Lights sets sales record in a week", false)];
        let p = pick(all(), &[], 6);
        assert_eq!(lines(&p), ["Moss Kingdom 2 launches March 5, 2027", "Paper Lantern Season 3 starts today."], "one newsroom twice is one newsroom");
        assert!(p[0].raw.text.ends_with("Told by One and Two."));
        assert_eq!(pick(all(), &[], 1).len(), 1);
        // the other newsroom's words were on the page last week: the whole event is known
        let told = telling("t:date:x", "", "Moss Kingdom 2 gets a March release date");
        assert_eq!(lines(&pick(all(), &told, 6)), ["Paper Lantern Season 3 starts today."]);
        assert!(pick(vec![], &told, 2).is_empty());
    }

    #[test]
    fn a_topic_that_is_off_is_never_asked_for() {
        assert_eq!(wanted(&Value::Null, &["brazil", "uk"]), ["one", "world", "brazil", "uk", "ai", "out", "anime", "games", "good", "picture"]);
        assert_eq!(wanted(&obj!(["f1", "news", "f1", "gossip", 5]), &["us"]), ["f1", "one", "world", "us"]);
        assert!(wanted(&obj!([]), &["us"]).is_empty());
        assert!(valid(&obj!([])) && valid(&obj!(["f1", "news"])) && !valid(&obj!(["f1", "f1"])) && !valid(&obj!(["gossip"])) && !valid(&obj!("f1")) && !valid(&Value::Null));
        let got = fetch(&[topic("anime").unwrap()], now());
        assert_eq!(got.feeds.iter().map(|f| f.0.name).collect::<Vec<_>>(), ["Anime News Network", "MyAnimeList"]);
        assert!(got.anime.is_some() && got.series.is_none());
        let none = fetch(&[], now());
        assert!(none.feeds.is_empty() && none.anime.is_none() && none.series.is_none());
        // a feed that two topics read is asked once
        let two = fetch(&[topic("tech").unwrap(), topic("phones").unwrap()], now());
        assert_eq!(two.feeds.iter().map(|f| f.0.file).collect::<BTreeSet<_>>().len(), two.feeds.len());
    }

    #[test]
    fn the_sources_are_read() {
        let due: Vec<&Topic> = ["anime", "games", "films", "football", "books"].iter().map(|t| topic(t).unwrap()).collect();
        let cup = Raw { title: "2026 Sample Cup: Sampleland beats Exampleland 2–1 in the final of the FIFA tournament.".into(), url: "https://a.example/cup".into(), source: "ESPN, via Wikipedia".into(), ..Raw::default() };
        let mut f = sort(&due, fetch(&due, now()), Some(&[cup]), now());
        let mut of = |t: &str| lines(&pick(f.of.remove(t).unwrap(), &[], 9)).iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(of("anime"), ["Copper Moon Season 2 starts today.", "Mizu no Machi came out yesterday.", "Paper Lantern Season 3 Anime Reveals April 5 Premiere"]);
        assert_eq!(of("games"), ["Big Sample Two is out now", "Moss Kingdom 2 launches March 5, 2027"], "a story of last week and one that only one newsroom has are not there");
        assert_eq!(of("films"), ["Season 4 of The Glass Coast starts today.", "Night Ferry, a new series, started yesterday."]);
        assert_eq!(of("football"), ["2026 Sample Cup: Sampleland beats Exampleland 2–1 in the final of the FIFA tournament.", "Sampleton beat Exampton to win Sample League Cup"]);
        assert!(of("books").is_empty() && f.heard.contains("books"), "Wikipedia answered, so there is nothing big: {:?}", f.fails);
        assert_eq!(f.fails.iter().filter(|x| x.0 == "books").map(|x| x.1.as_str()).collect::<BTreeSet<_>>(), ["BBC News", "The Guardian", "Literary Hub"].into());
        // without Wikipedia nobody answered for books
        assert!(!sort(&due, fetch(&due, now()), None, now()).heard.contains("books"));
    }
}
