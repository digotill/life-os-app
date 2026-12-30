//! What a title is about: a few lines, its year and its genres, for the top of its page.
//! From sources that ask for no key: AniList for anime and manga, TVmaze for series, the first lines of Wikipedia for films and comics.
//! With the user's own TMDB key, TMDB tells it for films and series. Each answer stays in `%LOCALAPPDATA%\LifeOSDesktop\blurbs.json`, not in OneDrive.

use super::find::{about, get_as, no_list, read as json_of, same, size, text, year_in, R};
use crate::covers::AGENT;
use crate::foryou::{clean, local, norm, UA};
use crate::notes::{read, saving, write_atomic};
use crate::services;
use chrono::Local;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

const MOST: usize = 420; // letters of one text
const KEPT: usize = 600; // titles in the cache
const DAY: i64 = 86_400;

/// `text` is empty when nobody knows the title. `from` is who told it.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Blurb { pub text: String, pub year: u32, pub genres: Vec<String>, pub from: String, pub at: i64 }

/// Whole sentences, as many as fit. One that is too long alone is cut at a word.
fn short(s: &str) -> String {
    let s = clean(s, 2000);
    if s.chars().count() <= MOST { return s; }
    let mut out = String::new();
    for one in sentences(&s) {
        if out.chars().count() + one.chars().count() > MOST { break; }
        if !out.is_empty() { out.push(' '); }
        out.push_str(one);
    }
    if !out.is_empty() { return out; }
    let cut: String = s.chars().take(MOST).collect();
    format!("{}…", cut.rsplit_once(' ').map_or(cut.as_str(), |c| c.0).trim_end_matches([',', ';', ':', '.']))
}

/// A sentence ends at a full stop before a capital letter. Not after an initial or a title, such as "J. K." and "Dr.".
fn sentences(s: &str) -> Vec<&str> {
    let (mut out, mut from) = (vec![], 0);
    for (i, _) in s.match_indices(['.', '!', '?']) {
        let Some(rest) = s[i + 1..].strip_prefix(' ') else { continue };
        let word = s[from..i].rsplit(' ').next().unwrap_or("");
        if word.chars().count() < 2 || ["Dr", "Mr", "Mrs", "Ms", "St", "Jr", "Sr", "vs", "No", "Vol"].contains(&word) || !rest.starts_with(|c: char| c.is_uppercase() || c == '"' || c.is_ascii_digit()) { continue; }
        out.push(&s[from..=i]);
        from = i + 2;
    }
    if from < s.len() { out.push(&s[from..]); }
    out
}

/// The first lines of a Wikipedia page name everybody who made the film. What it is about begins at "follows", "tells", "set in".
fn plot(intro: &str) -> String {
    let flat = clean(intro, 2000);
    let all = sentences(&flat);
    let tells = |s: &str| { let l = s.to_lowercase(); [" follows ", " tells ", " story ", " plot ", " set in ", " centers ", " centres ", " depicts ", " revolves ", " chronicles ", " explores "].iter().any(|w| l.contains(w)) };
    let at = all.iter().position(|s| tells(s)).unwrap_or(0);
    short(&all.iter().skip(at).take(2).copied().collect::<Vec<_>>().join(" "))
}

fn genres(v: &Value) -> Vec<String> { v.as_array().into_iter().flatten().filter_map(Value::as_str).map(|g| clean(g, 24)).filter(|g| !g.is_empty()).take(3).collect() }

fn from_ani(v: &Value, title: &str) -> R<Option<Blurb>> {
    let list = v["data"]["Page"]["media"].as_array().ok_or_else(|| no_list("AniList"))?;
    Ok(list.iter().find(|m| {
        ["english", "romaji", "native"].iter().map(|k| &m["title"][*k]).chain(m["synonyms"].as_array().into_iter().flatten()).filter_map(Value::as_str).any(|n| same(title, n, size(&m["startDate"]["year"])))
    }).map(|m| {
        let said = text(&m["description"]);
        let own = said.split("(Source").next().unwrap_or("").split("<i>Note").next().unwrap_or(""); // who wrote it, and remarks on editions, come after
        Blurb { text: short(own), year: size(&m["startDate"]["year"]), genres: genres(&m["genres"]), from: "AniList".into(), at: 0 }
    }))
}
fn ani(title: &str, kind: &str) -> R<Option<Blurb>> {
    services::turn()?;
    let sort = if kind == "manga" { "type:MANGA,format_not:NOVEL" } else { "type:ANIME" };
    let query = format!("query($s:String){{Page(perPage:10){{media(search:$s,{sort},isAdult:false,sort:SEARCH_MATCH){{title{{english romaji native}} synonyms startDate{{year}} genres description(asHtml:false)}}}}}}");
    let t = services::web("AniList", "blurb-anilist.json", || AGENT.post("https://graphql.anilist.co").config().http_status_as_error(false).build()
        .header("User-Agent", UA).header("Accept", "application/json").send_json(json!({ "query": query, "variables": { "s": title } })))?;
    from_ani(&json_of("AniList", &t)?, title)
}

fn from_maze(v: &Value, title: &str) -> R<Option<Blurb>> {
    Ok(v.as_array().ok_or_else(|| no_list("TVmaze"))?.iter().map(|r| &r["show"]).find_map(|s| {
        let year = year_in(s["premiered"].as_str().unwrap_or(""));
        same(title, s["name"].as_str()?, year).then(|| Blurb { text: short(&text(&s["summary"])), year, genres: genres(&s["genres"]), from: "TVmaze".into(), at: 0 })
    }))
}

fn from_wiki(v: &Value, title: &str, kind: &str) -> R<Option<Blurb>> {
    if v.get("error").is_some() || (v.get("query").is_none() && v.get("batchcomplete").is_none()) { return Err(no_list("Wikipedia")); }
    let mut pages: Vec<&Value> = v["query"]["pages"].as_array().into_iter().flatten().collect();
    pages.sort_by_key(|p| p["index"].as_u64().unwrap_or(99));
    Ok(pages.into_iter().find_map(|p| {
        let line = p["description"].as_str().unwrap_or("");
        (about(line, kind) && same(title, p["title"].as_str()?, year_in(line))).then(|| Blurb { text: plot(&text(&p["extract"])), year: year_in(line), genres: vec![], from: "Wikipedia".into(), at: 0 })
    }))
}
fn wiki(title: &str, kind: &str) -> R<Option<Blurb>> {
    let word = if kind == "movie" { "film" } else { "comic" };
    let v = get_as("Wikipedia", "blurb-wikipedia.json", 300, "https://en.wikipedia.org/w/api.php", &[("action", "query"), ("format", "json"), ("formatversion", "2"), ("generator", "search"), ("gsrsearch", &format!("{title} {word}")), ("gsrlimit", "10"),
        ("prop", "extracts|description"), ("exintro", "1"), ("explaintext", "1"), ("exlimit", "10")])?;
    from_wiki(&v, title, kind)
}

fn ask(title: &str, kind: &str) -> R<Option<Blurb>> {
    if matches!(kind, "movie" | "series") && let Some((said, year)) = services::overview(title, kind) { return Ok(Some(Blurb { text: short(&said), year, genres: vec![], from: "TMDB".into(), at: 0 })); }
    match kind {
        "anime" | "manga" => ani(title, kind),
        "series" => from_maze(&get_as("TVmaze", "blurb-tvmaze.json", 550, "https://api.tvmaze.com/search/shows", &[("q", title)])?, title),
        "movie" | "comic" => wiki(title, kind),
        _ => Err(format!("Unknown kind: {kind}")),
    }
}

fn file() -> PathBuf { local().join("blurbs.json") }
type Cache = HashMap<String, Blurb>;
fn cache(f: &Path) -> Cache { read(f).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default() }
fn keep(f: &Path, key: String, got: Blurb) {
    let _one = saving();
    if read(f).is_err() { return; } // held for a moment: this one is asked again, the others stay
    let mut c = cache(f);
    c.insert(key, got);
    while c.len() > KEPT { let Some(old) = c.iter().min_by_key(|(_, b)| b.at).map(|(k, _)| k.clone()) else { break }; c.remove(&old); }
    if let Ok(t) = serde_json::to_string(&c) { let _ = write_atomic(f, &t); }
}
/// One that was told stays for two months. "Nobody knows it" is asked again after a week.
fn fresh(b: &Blurb, now: i64) -> bool { b.at <= now + DAY && now - b.at < if b.text.is_empty() { 7 * DAY } else { 60 * DAY } }

/// What a title is about, from the cache, else from the web. An empty text: nobody knows it. An old answer is better than none.
#[tauri::command(async)]
pub fn title_blurb(title: String, kind: String) -> R<Blurb> {
    let title = clean(&title, 140);
    let kind = if kind == "show" { "series".to_string() } else { kind };
    if title.is_empty() { return Err("Give it a title".into()); }
    let (key, now) = (format!("{kind} {}", norm(&title)), Local::now().timestamp());
    let old = cache(&file()).remove(&key);
    if let Some(b) = &old && fresh(b, now) { return Ok(b.clone()); }
    let got = match ask(&title, &kind) { Ok(g) => Blurb { at: now, ..g.unwrap_or_default() }, Err(e) => return old.ok_or(e) };
    keep(&file(), key, got.clone());
    Ok(got)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn v(s: &str) -> Value { serde_json::from_str(s).unwrap() }

    #[test]
    fn a_long_text_ends_at_a_whole_sentence() {
        let one = "Dr. J. Doe finds a map of 3.5 metres in the attic of the old school. ";
        let got = short(&one.repeat(12));
        assert!(got.chars().count() <= MOST && got.ends_with("school.") && got.starts_with("Dr. J. Doe"), "{got}");
        assert_eq!(short("<p>A <b>small</b> town.</p>"), "A small town.");
        let endless = short(&"word ".repeat(300));
        assert!(endless.ends_with("word…") && endless.chars().count() <= MOST + 1);
    }

    #[test]
    fn a_film_tells_its_story_and_not_who_made_it() {
        let intro = "Heat is a 1995 American film written and directed by A. Person. It stars B. Actor and C. Actor. The film follows a detective who hunts a careful thief. Both men are alone. It was filmed in Los Angeles.";
        assert_eq!(plot(intro), "The film follows a detective who hunts a careful thief. Both men are alone.");
        assert_eq!(plot("Heat is a film. It stars nobody. It made money."), "Heat is a film. It stars nobody.");
        let j = v(r#"{"batchcomplete":true,"query":{"pages":[
            {"title":"A. Person","index":1,"description":"American film director","extract":"A. Person is a director."},
            {"title":"Heat (1986 film)","index":3,"description":"1986 film by Someone","extract":"Old Heat."},
            {"title":"Heat (1995 film)","index":2,"description":"1995 film by A. Person","extract":"It tells of Heat."}]}}"#);
        assert_eq!(from_wiki(&j, "Heat", "movie").unwrap().map(|b| (b.year, b.text)), Some((1995, "It tells of Heat.".into())));
        assert_eq!(from_wiki(&j, "Heat (1986)", "movie").unwrap().map(|b| b.year), Some(1986));
        assert!(from_wiki(&j, "A. Person", "movie").unwrap().is_none() && from_wiki(&v("{}"), "Heat", "movie").is_err());
    }

    #[test]
    fn a_series_and_an_anime_come_by_their_own_name() {
        let maze = v(r#"[{"show":{"name":"Tiny Show Stories","premiered":null,"genres":[],"summary":"<p>Another.</p>"}},{"show":{"name":"Tiny Show","premiered":"2019-03-01","genres":["Drama","Crime"],"summary":"<p><b>Tiny Show</b> is about a small town.</p>"}}]"#);
        let b = from_maze(&maze, "Tiny Show").unwrap().unwrap();
        assert_eq!((b.text.as_str(), b.year, b.genres.join(", ")), ("Tiny Show is about a small town.", 2019, "Drama, Crime".into()));
        let ani = v(r#"{"data":{"Page":{"media":[{"title":{"english":"Tiny Titans","romaji":"Chiisana","native":null},"synonyms":["TT"],"startDate":{"year":2013},"genres":["Action"],"description":"A wall falls.<br><br>\n(Source: Someone)<br><i>Note: two cuts.</i>"}]}}}"#);
        assert_eq!(from_ani(&ani, "tt").unwrap().map(|b| b.text), Some("A wall falls.".into()));
        assert!(from_ani(&ani, "Other").unwrap().is_none() && from_ani(&v("{}"), "x").is_err());
    }

    #[test]
    fn answers_that_cannot_be_read_stay() {
        let f = std::env::temp_dir().join(format!("lifeos-blurbs-{}.json", std::process::id()));
        std::fs::write(&f, [0xFF, 0xFE, 0x00]).unwrap(); // not readable, as a file that another program holds
        keep(&f, "movie heat".into(), Blurb::default());
        assert_eq!(std::fs::read(&f).unwrap(), [0xFF, 0xFE, 0x00]);
        std::fs::remove_file(&f).unwrap();
        keep(&f, "movie heat".into(), Blurb::default());
        assert_eq!(cache(&f).len(), 1);
        let _ = std::fs::remove_file(&f);
    }

    #[test]
    fn an_answer_gets_old_and_an_empty_one_sooner() {
        let now = 100 * DAY;
        let told = Blurb { text: "x".into(), at: now - 30 * DAY, ..Blurb::default() };
        assert!(fresh(&told, now) && !fresh(&Blurb { text: String::new(), ..told.clone() }, now) && !fresh(&Blurb { at: now - 61 * DAY, ..told }, now));
    }
}
