//! A link becomes a recipe: Meals > Discover takes the address of a page or of a video.
//!   A page       most recipe pages carry the whole recipe for search engines (JSON-LD, `"@type": "Recipe"`). No key, nothing leaves but the address.
//!   A video      yt-dlp gives the words under it and its subtitles. Words that stand under "Ingredients" and "Method" are a recipe already.
//!   The rest     goes to Claude with those words, when the owner has a key (online.rs).
//! Nothing is written here: the page shows it, and the owner adds it as any other from Discover.

use crate::claude::Kind;
use crate::online::{Found, Look};
use crate::recipes::{steps, Whole};
use crate::updates::net::{self, cut, plain, R};
use crate::wellbeing::Ingredient;
use crate::youtube;
use serde::Serialize;
use serde_json::{json, Value};
use std::time::Duration;

/// Where a video is, and its words are not on the page.
const VIDEOS: [&str; 7] = ["youtube.com", "youtu.be", "tiktok.com", "instagram.com", "facebook.com", "fb.watch", "vimeo.com"];

/// What a link gave. Without `whole` its `words` wait for Claude.
#[derive(Serialize, Debug, Clone, Default, PartialEq)]
pub struct Linked { pub whole: Option<Whole>, pub url: String, pub words: String, pub pic: String }

// ---- A page ----

/// Every recipe in the page's own JSON-LD, the outer ones first.
fn recipes_in<'a>(v: &'a Value, out: &mut Vec<&'a Value>) {
    match v {
        Value::Array(a) => a.iter().for_each(|x| recipes_in(x, out)),
        Value::Object(o) => {
            let is = |t: &Value| t.as_str() == Some("Recipe");
            if o.get("@type").is_some_and(|t| is(t) || t.as_array().is_some_and(|a| a.iter().any(is))) { out.push(v); }
            for k in ["@graph", "mainEntity", "mainEntityOfPage"] { if let Some(x) = o.get(k) { recipes_in(x, out); } }
        }
        _ => {}
    }
}

/// The lines of a list, a text with line ends, or steps in sections. A step says its `text`, else its `name`.
fn lines(v: &Value) -> Vec<String> {
    match v {
        Value::String(s) => net::unescape(s).replace("</p>", "\n").replace("</li>", "\n").replace("<br", "\n<br").lines().map(|l| plain(l, 2000)).filter(|l| !l.is_empty()).collect(),
        Value::Array(a) => a.iter().flat_map(lines).collect(),
        Value::Object(o) => ["itemListElement", "text", "name"].iter().find_map(|k| o.get(*k).map(lines).filter(|l| !l.is_empty())).unwrap_or_default(),
        _ => vec![],
    }
}

/// `PT1H30M` and `P0DT0H35M` as minutes.
fn minutes(v: &Value) -> Option<u32> {
    let s = v.as_str()?.trim().strip_prefix('P')?;
    let (mut all, mut n, mut clock) = (0u32, String::new(), false);
    for c in s.chars() {
        if c.is_ascii_digit() || c == '.' { n.push(c); continue; }
        if c == 'T' { clock = true; continue; }
        let x = std::mem::take(&mut n).parse::<f32>().unwrap_or(0.0);
        all += (x * match c { 'D' => 1440.0, 'H' => 60.0, 'M' if clock => 1.0, _ => 0.0 }).min(1e6) as u32;
    }
    (1..=6000).contains(&all).then_some(all)
}

fn number(v: &Value) -> Option<u32> {
    match v {
        Value::Number(n) => n.as_u64().map(|n| n as u32),
        Value::Array(a) => a.iter().find_map(number),
        v => v.as_str()?.split(|c: char| !c.is_ascii_digit()).find(|s| !s.is_empty())?.parse().ok(),
    }.filter(|n| (1..=99).contains(n))
}

/// "3 cloves (, minced)" is how one maker of recipe pages writes it, and a line in capitals is a heading.
fn things(l: Vec<String>) -> Vec<Ingredient> {
    l.into_iter().filter(|t| t.chars().any(|c| c.is_lowercase() || c.is_ascii_digit())).map(|t| Ingredient { text: cut(&t.replace(" (, ", ", ("), 160), aisle: "Other".into() }).take(60).collect()
}

fn read_page(html: &str, url: &str) -> Option<Whole> {
    let all: Vec<Value> = html.split("<script").skip(1).filter(|p| p.split('>').next().is_some_and(|t| t.contains("ld+json")))
        // A line end inside a text is not allowed there, and many pages have one.
        .filter_map(|p| serde_json::from_str(&net::between(p, ">", "</script").replace(|c: char| c.is_control(), " ")).ok()).collect();
    let mut found = vec![];
    all.iter().for_each(|v| recipes_in(v, &mut found));
    found.into_iter().find_map(|r| {
        let name = plain(&net::unescape(r["name"].as_str().unwrap_or("")), 90);
        let ingredients = things([&r["recipeIngredient"], &r["ingredients"]].into_iter().map(lines).find(|l| !l.is_empty())?);
        let method = steps(&lines(&r["recipeInstructions"]).join("\n"));
        if name.is_empty() || method.is_empty() { return None; }
        let time = minutes(&r["totalTime"]).or_else(|| Some(minutes(&r["prepTime"]).unwrap_or(0) + minutes(&r["cookTime"]).unwrap_or(0)).filter(|n| *n > 0));
        let tags = lines(&r["recipeCategory"]).iter().flat_map(|t| t.split(',')).map(|t| plain(t, 30).to_lowercase()).filter(|t| !t.is_empty()).take(2).collect();
        let pic = url::Url::parse(url).ok().and_then(|u| u.join(&net::unescape(&crate::shop::image(r.get("image")))).ok()).filter(|p| p.as_str() != url).and_then(|p| net::link(&p.as_str().replacen("http://", "https://", 1))).unwrap_or_default();
        Some(Whole { name, tags, time, serves: number(&r["recipeYield"]), ingredients, method, source: url.into(), id: if pic.is_empty() { String::new() } else { net::id("link", &pic) }, pic, ..Whole::default() })
    })
}

// ---- A video ----

/// The words of subtitles: no times, no marks, and no line twice, as the ones made by a machine roll.
fn spoken(vtt: &str) -> String {
    let mut out: Vec<String> = vec![];
    for l in vtt.lines().map(str::trim) {
        if l.is_empty() || l.contains("-->") || l.starts_with("WEBVTT") || l.starts_with("NOTE") || l.starts_with("Kind:") || l.starts_with("Language:") || l.bytes().all(|b| b.is_ascii_digit()) { continue; }
        let l = plain(l, 300);
        if !l.is_empty() && out.last() != Some(&l) { out.push(l); }
    }
    out.join(" ")
}

/// Words with a line "Ingredients" and later a line "Method" are a recipe.
fn read_words(title: &str, text: &str, url: &str) -> Option<Whole> {
    let is = |l: &str, all: &[&str]| { let w = net::norm(l.trim_end_matches(':')); all.iter().any(|a| w == net::norm(a)) };
    let all: Vec<&str> = text.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let a = all.iter().position(|l| is(l, &["ingredients", "the ingredients", "you need", "you will need", "what you need"]))?;
    let b = a + 1 + all[a + 1..].iter().position(|l| is(l, &["method", "instructions", "directions", "steps", "preparation", "how to make it", "recipe"]))?;
    // The words under a video end with tags, links and other videos.
    let end = b + 1 + all[b + 1..].iter().position(|l| l.starts_with('#') || l.contains("http")).unwrap_or(all.len() - b - 1);
    let ingredients = things(all[a + 1..b].iter().map(|l| crate::wellbeing::unlist(&plain(l, 160))).filter(|l| l.chars().any(char::is_alphabetic)).collect());
    let method = steps(&all[b + 1..end].join("\n"));
    let name = plain(title.split(['#', '|']).next().unwrap_or(""), 90);
    (!name.is_empty() && ingredients.len() > 1 && !method.is_empty()).then(|| Whole { name, ingredients, method, source: url.into(), ..Whole::default() })
}

fn video(url: &str) -> R<Linked> {
    let ask = ["--no-playlist", "--skip-download", "--write-subs", "--write-auto-subs", "--sub-langs", "en.*,en", "--print", "%(.{title,description,thumbnail,requested_subtitles})j"];
    let said = match net::fake() { Some(_) => net::get("recipe-video.json", url, 1)?, None => youtube::ask(&ask, url, false, Duration::from_secs(60)).map_err(|e| shut(&e))? };
    let v = said.lines().find(|l| l.starts_with('{')).and_then(|l| net::json(l).ok()).ok_or("That video says nothing about itself.")?;
    let (title, about) = (v["title"].as_str().unwrap_or(""), v["description"].as_str().unwrap_or(""));
    let pic = net::link(v["thumbnail"].as_str().unwrap_or("")).unwrap_or_default();
    if let Some(mut w) = read_words(title, about, url) {
        if !pic.is_empty() { (w.id, w.pic) = (net::id("link", &pic), pic); }
        return Ok(Linked { whole: Some(w), url: url.into(), ..Linked::default() });
    }
    // What is said in it, where the words under it are none.
    let heard = v["requested_subtitles"].as_object().and_then(|s| s.values().find(|x| x["ext"] == "vtt")).and_then(|s| net::get("recipe-video.vtt", s["url"].as_str()?, 4).ok()).map(|t| spoken(&t)).unwrap_or_default();
    Ok(Linked { url: url.into(), words: format!("Title: {}\n\nUnder the video: {}\n\nSaid in the video: {}", cut(title, 200), about.chars().take(4000).collect::<String>(), cut(&heard, 12_000)), pic, whole: None })
}

fn shut(e: &str) -> String {
    let low = e.to_lowercase();
    if e == youtube::MISSING { return e.into(); }
    if low.contains("login") || low.contains("log in") || low.contains("cookies") && !low.contains("not a bot") { return "That one opens only with an account, and Life OS uses none.".into(); }
    youtube::explain(e)
}

fn is_video(url: &str) -> bool { let h = net::host(url); VIDEOS.iter().any(|v| h == *v || h.ends_with(&format!(".{v}"))) }

// ---- Claude ----

const RULES: &str = "You get the address of a page or a video about cooking, and often the words that stand there or are said in it. Give back the one recipe that it shows, for the private recipe app of one person. \
Open the page when you have no words of it. Change nothing about the dish. Write it in full in your own words: ingredients one by one with metric amounts, then short steps with one act in each. \
Where it gives no amount, put a sensible one and write \"about\" before it. Say each time in the step itself, as \"8 minutes\" or \"30 seconds\", because the app makes a timer from it. \
why is one short sentence about the dish. minutes is the whole time, 0 when nobody can tell. tags are one or two small words. When it shows no recipe, give no thing back and say so in note.";

fn look(url: &str, words: &str) -> Look {
    let (text, texts, number) = (json!({ "type": "string" }), json!({ "type": "array", "items": { "type": "string" } }), json!({ "type": "integer" }));
    let words = if words.is_empty() { "None yet: open the page.".to_string() } else { words.chars().take(18_000).collect() };
    Look { kind: Kind::Recipes, rules: RULES, about: format!("The address: {url}\n\nIts words:\n{words}"), item: json!({ "name": text, "why": text, "minutes": number, "serves": number, "tags": texts, "ingredients": texts, "steps": texts, "link": text }), most: 1, searches: 1, pages: 2, near: None, early: None }
}

// ---- Commands ----

/// The recipe behind a link. Without `whole` the page asks `recipes_ask_link` with the same words.
#[tauri::command(async)]
pub fn recipes_link(url: String) -> R<Linked> {
    let url = net::link(&url).ok_or("The app opens only links that start with https://")?;
    if net::fake().is_none() && !crate::code::online() { return Err("You are offline.".into()); }
    if is_video(&url) { return video(&url); }
    // A page that does not answer an app may still answer Claude.
    let page = net::get("recipe-page.html", &url, 6).unwrap_or_default();
    Ok(Linked { whole: read_page(&page, &url), url, ..Linked::default() })
}

#[tauri::command(async)]
pub fn recipes_ask_link(id: String, url: String, words: String) -> R<Found> {
    let url = net::link(&url).ok_or("That is no link")?;
    let mut found = match net::fake() {
        Some(_) => Found { items: net::get("recipes-claude.json", "", 1).and_then(|t| net::json(&t)).map_err(|_| crate::claude::NO_KEY)?["items"].as_array().into_iter().flatten().take(1).cloned().collect(), note: String::new() },
        None => look(&url, &words).run(&id)?,
    };
    for i in &mut found.items { i["link"] = url.clone().into(); } // the page he gave, whatever else was read
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_with_a_recipe_for_search_engines_is_read_whole() {
        let l = recipes_link("https://food.example/soup?x=1".into()).unwrap();
        let w = l.whole.unwrap();
        assert_eq!((w.name.as_str(), w.time, w.serves, w.tags.clone()), ("Leek & potato soup", Some(45), Some(4), vec!["soup".to_string()]));
        assert_eq!(w.ingredients.iter().map(|i| i.text.as_str()).collect::<Vec<_>>(), ["2 leeks, (sliced)", "500g potatoes", "1l vegetable stock"]);
        assert_eq!(w.method, ["Fry the leeks for 10 minutes.", "Add the potatoes & the stock.", "Simmer for 20 minutes, then blend."]);
        assert_eq!((w.source.as_str(), w.pic.as_str(), w.id.starts_with("link-")), ("https://food.example/soup?x=1", "https://food.example/img/soup.jpg", true));
        assert!(read_page("<html><script type=\"application/ld+json\">{\"@type\":\"Article\"}</script></html>", "https://a.example/").is_none());
        assert!(recipes_link("http://192.168.0.1/x".into()).is_err());
    }

    #[test]
    fn times_and_numbers_are_read_as_pages_write_them() {
        assert_eq!(["PT1H30M", "P0DT0H35M", "PT90M", "P1D", "P3M", "soon", "PT0S"].map(|t| minutes(&json!(t))), [Some(90), Some(35), Some(90), Some(1440), None, None, None]);
        assert_eq!([json!("Serves 4 to 6"), json!(["2", "2 people"]), json!(3), json!("some"), json!(1200)].map(|v| number(&v)), [Some(4), Some(2), Some(3), None, None]);
        assert_eq!(lines(&json!([{ "@type": "HowToSection", "name": "Dough", "itemListElement": [{ "text": "Mix." }, { "name": "Rest." }] }, "Bake."])), ["Mix.", "Rest.", "Bake."]);
    }

    #[test]
    fn words_under_a_video_are_a_recipe_when_they_say_so() {
        let w = read_words("Garlic noodles 🍜 #easy", "So good!\n\nIngredients:\n- 200 g noodles\n- 4 cloves garlic\n\nMethod\n1. Boil the noodles for 8 minutes\n2. Fry the garlic\n\n#noodles #fyp", "https://www.tiktok.com/@a/video/1").unwrap();
        assert_eq!((w.name.trim(), w.ingredients.len(), w.method.clone()), ("Garlic noodles 🍜", 2, vec!["Boil the noodles for 8 minutes".to_string(), "Fry the garlic".into()]));
        assert!(read_words("My day", "Just talking about ingredients and method", "https://a.example/").is_none());
        assert_eq!(spoken("WEBVTT\nKind: captions\n\n1\n00:00:01.000 --> 00:00:02.000\nadd <c>the</c> garlic\n\n00:00:02.000 --> 00:00:03.000\nadd the garlic\nand stir"), "add the garlic and stir");
    }

    #[test]
    fn a_video_without_a_written_recipe_waits_with_its_words() {
        assert!(is_video("https://vm.tiktok.com/abc/") && is_video("https://m.youtube.com/watch?v=1") && !is_video("https://nottiktok.com/x"));
        let l = recipes_link("https://www.tiktok.com/@a/video/1".into()).unwrap();
        assert!(l.whole.is_none() && l.words.contains("One pan pasta") && l.words.contains("boil the pasta"), "{}", l.words);
        let f = recipes_ask_link("t".into(), l.url.clone(), l.words).unwrap();
        assert_eq!((f.items.len(), f.items[0]["link"].as_str()), (1, Some("https://www.tiktok.com/@a/video/1")));
    }
}
