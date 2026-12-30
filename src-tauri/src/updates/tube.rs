//! What the YouTube channel AI Search tells about (since 23): every model and tool of its videos, not only the biggest.
//! The channel's open feed has the list of a video with it: each thing with its minute and the address of its own page. That page says in a
//! sentence what it is and gives a picture. So no transcript is needed, YouTube does not hand those to a program anyway, and no Claude either.

use super::ai::{Extra, TOPICS};
use super::feed::{date, field};
use super::net::{self, get, host, link, plain, sentences, R};
use super::{taste, world::Raw};
use chrono::{DateTime, Local, TimeDelta};
use serde::{Deserialize, Serialize};
use std::path::Path;

const FEED: &str = "https://www.youtube.com/feeds/videos.xml?channel_id=UCIgnGlGkVRhd4qNFcEwLL4A";
pub const NAME: &str = "AI Search";
/// Its big list comes once a week, so a thing stands here for a week.
const DAYS: i64 = 7;
const MOST: usize = 60;

/// One thing of a video. `kind`: "art", "sound", "space", "model" or "more". `watch`: the video at its minute, `at` that minute: "12:43".
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Find {
    pub name: String, pub what: String, pub kind: String, pub url: String, pub watch: String, pub at: String, pub day: String,
    #[serde(skip_serializing_if = "Option::is_none")] pub picture: Option<String>,
}

/// A video as the feed gives it.
struct Video { id: String, title: String, day: String, text: String }

fn videos(xml: &str, now: DateTime<Local>) -> Vec<Video> {
    xml.split("<entry>").skip(1).filter_map(|e| {
        let id = field(e, "yt:videoId").filter(|i| i.len() == 11 && i.chars().all(|c| c.is_ascii_alphanumeric() || "-_".contains(c)))?;
        let at = date(&field(e, "published")?)?.with_timezone(&Local);
        (TimeDelta::hours(-2)..TimeDelta::days(DAYS)).contains(&now.signed_duration_since(at)).then_some(())?;
        Some(Video { id, title: plain(&field(e, "title")?, 160), day: at.format("%Y-%m-%d").to_string(), text: field(e, "media:description").unwrap_or_default() })
    }).collect()
}

/// "12:43" or "1:02:03" in seconds.
fn seconds(s: &str) -> Option<u32> {
    let p: Vec<u32> = s.split(':').map(|n| n.parse().ok().filter(|n| *n < 600)).collect::<Option<_>>()?;
    (2..=3).contains(&p.len()).then(|| p.iter().fold(0, |a, n| a * 60 + n))
}

/// The things of one video: the lines "name address", each with its minute, and the chapters that have no address. A video about one thing is one find.
fn list(v: &Video) -> Vec<Find> {
    // what comes after the list is the same under each video: the computer, the microphone
    let text = ["See my X", "Newsletter:", "Here's my equipment"].iter().fold(v.text.as_str(), |t, end| t.split(end).next().unwrap_or(t));
    let paid = text.split_once("sponsor").map(|(_, r)| r.split(['!', '\n']).next().unwrap_or_default().split(". ").next().unwrap_or_default().to_lowercase()).unwrap_or_default();
    let first = |n: &str| n.split_whitespace().next().unwrap_or_default().to_lowercase();
    let (mut links, mut parts): (Vec<(String, String)>, Vec<(String, String)>) = (vec![], vec![]);
    for l in text.lines().map(str::trim) {
        if let Some((t, name)) = l.split_once(' ').filter(|(t, _)| seconds(t).is_some()) {
            let (name, small) = (plain(name, 90), name.to_lowercase());
            if name.is_empty() || small.ends_with(" intro") || ["conclusion", "outro", "intro"].contains(&small.trim()) || (!paid.is_empty() && paid.split_whitespace().any(|w| w.trim_matches(|c: char| !c.is_alphanumeric()) == first(&name))) { continue; }
            parts.push((t.into(), name));
        } else if let Some((name, url)) = l.rsplit_once(' ').filter(|(n, _)| n.chars().count() <= 90 && !n.contains("sponsor")).and_then(|(n, u)| Some((plain(n, 90), link(u)?))) {
            if !name.is_empty() && !["youtu.be", "youtube.com"].contains(&host(&url).as_str()) { links.push((name, url)); }
        }
    }
    let watch = |t: &str| format!("https://www.youtube.com/watch?v={}{}", v.id, seconds(t).filter(|s| *s > 0).map(|s| format!("&t={s}s")).unwrap_or_default());
    let make = |name: &str, url: Option<&str>, t: &str| Find { name: name.into(), url: url.map_or_else(|| watch(t), String::from), watch: watch(t), at: t.into(), day: v.day.clone(), ..Find::default() };
    if links.len() < 5 {
        let what = sentences(&plain(text.split("Thanks to").next().unwrap_or_default().split("\n\n").next().unwrap_or_default(), 300), 3, 200).into_iter().filter(|s| !s.contains('#') && !s.contains("http")).collect::<Vec<_>>().join(" ");
        return vec![Find { what, picture: Some(format!("https://i.ytimg.com/vi/{}/hqdefault.jpg", v.id)), ..make(&v.title, None, "") }];
    }
    // both lists go in the order of the video: the names that agree hold them together, and between two of those as many of one as of the other are the same
    let same = |a: &str, b: &str| { let (a, b) = (net::norm(a), net::norm(b)); !a.is_empty() && !b.is_empty() && (a.starts_with(&b) || b.starts_with(&a) || (a.len().min(b.len()) > 4 && (a.contains(&b) || b.contains(&a)))) };
    let share = |a: &str, b: &str| { let (a, b) = (taste::words(a), taste::words(b)); a.iter().any(|w| w.len() > 4 && b.contains(w)) };
    let mut held: Vec<(usize, usize)> = vec![];
    for (i, l) in links.iter().enumerate() {
        let from = held.last().map_or(0, |h| h.1 + 1);
        if let Some(k) = parts.iter().skip(from).position(|p| same(&l.0, &p.1)) { held.push((i, from + k)); }
    }
    held.push((links.len(), parts.len()));
    let (mut out, mut i, mut k) = (vec![], 0, 0);
    for (hi, hk) in held {
        let (a, b) = (&links[i..hi], &parts[k..hk]);
        let mut of: Vec<Option<usize>> = vec![None; b.len()]; // the link of each chapter
        for (n, l) in a.iter().enumerate() { if let Some(m) = (0..b.len()).find(|m| of[*m].is_none() && share(&l.0, &b[*m].1)) { of[m] = Some(n); } }
        let left: Vec<usize> = (0..a.len()).filter(|n| !of.contains(&Some(*n))).collect();
        let free: Vec<usize> = (0..b.len()).filter(|m| of[*m].is_none()).collect();
        if left.len() == free.len() { for (n, m) in left.iter().zip(&free) { of[*m] = Some(*n); } }
        else if !left.is_empty() { out.extend(left.iter().map(|n| make(&a[*n].0, Some(&a[*n].1), ""))); }
        for (m, p) in b.iter().enumerate() {
            match of[m] { Some(n) => out.push(make(&a[n].0, Some(&a[n].1), &p.0)), None if left.is_empty() => out.push(make(&p.1, None, &p.0)), None => {} } // whose link it is, nobody can say
        }
        if let (Some(l), Some(p)) = (links.get(hi), parts.get(hk)) { out.push(make(&l.0, Some(&l.1), &p.0)); }
        (i, k) = (hi + 1, hk + 1);
    }
    out
}

/// What a page says of itself, when that is a sentence on the thing: many say only what their company is, or nothing.
fn says(page: &str, name: &str) -> String {
    let one = |k: &str| super::feed::heads(page, "meta").into_iter().filter(|h| [format!("\"{k}\""), format!("'{k}'")].iter().any(|n| h.contains(n.as_str()))).find_map(|h| super::feed::attr(h, "meta", "content"));
    ["og:description", "description", "twitter:description"].iter().filter_map(|k| one(k)).map(|t| plain(&t, 500)).find_map(|t| {
        let t = t.split(" Contribute to ").next().unwrap_or(&t).split(" Download, explore files").next().unwrap_or(&t).to_string();
        let (all, latin) = t.chars().filter(|c| c.is_alphabetic()).fold((0, 0), |(a, l), c| (a + 1, l + usize::from((c as u32) < 0x250)));
        let empty = ["DESCRIPTION META TAG", "Contribute to", "We’re on a journey", "We're on a journey", "Made in Notion", "AI platform for", "system cards"].iter().any(|w| t.contains(w));
        (all > 14 && latin * 10 > all * 9 && !empty && net::norm(&t) != net::norm(name)).then(|| sentences(&t, 2, 220).into_iter().scan(0, |n, s| { *n += s.chars().count(); (*n <= 230 || *n == s.chars().count()).then_some(s) }).collect::<Vec<_>>().join(" "))
    }).unwrap_or_default()
}

/// What it makes, by its name and its sentence.
fn kind(name: &str, what: &str) -> &'static str {
    let t = format!(" {} ", taste::words(&format!("{name} {what}")).join(" "));
    let has = |l: &[&str]| l.iter().any(|w| t.contains(&format!(" {w} ")));
    let art = has(&["image", "picture", "photo", "video", "film", "anime", "avatar", "upscale", "stereo", "renderer", "flux", "kling", "seedance", "banana", "ideogram", "comfyui", "style", "cinematic", "try on"]);
    if has(&["robot", "humanoid", "robotic", "math", "theorem", "conjecture", "protein", "biology", "patent", "benchmark", "research", "science", "study", "studie", "cybersecurity"]) { "more" }
    // a model that reads pictures makes none
    else if has(&["gpt", "opus", "sonnet", "qwen", "deepseek", "glm", "kimi", "ling", "llama", "image text to text", "text generation", "coding", "reasoning", "agentic", "language model"]) { "model" }
    else if has(&["voice", "speech", "tts", "music", "audio", "song", "sound", "transcribe", "transcription"]) && !has(&["image", "picture"]) { "sound" }
    else if has(&["3d", "4d", "mesh", "splat", "gaussian", "world", "scene"]) && !has(&["text to video", "image generation"]) { "space" }
    else if art { "art" }
    else if has(&["model", "llm", "gpt", "opus", "sonnet", "gemini", "claude", "mistral", "agent", "token"]) { "model" }
    else { "more" }
}
/// The kinds in the order of the page: pictures and video first.
fn place(k: &str) -> usize { ["art", "sound", "space", "model"].iter().position(|x| *x == k).unwrap_or(4) }

/// The feed. YouTube says "not available" now and then and has it a moment later.
fn feed() -> R<String> {
    let mut last = String::new();
    for wait in [0, 3, 8, 15] {
        if net::fake().is_none() { std::thread::sleep(std::time::Duration::from_secs(wait)); }
        match get("tube.xml", FEED, 4) { Ok(x) if x.contains("<entry>") => return Ok(x), Ok(_) => last = "no videos".into(), Err(e) => last = e }
        if net::fake().is_some() { break; }
    }
    Err(last)
}

/// All of the last week, by kind, what is liked first in each. `known` are those of the pages before: their own pages are not asked again, and
/// they stay when the feed does not come.
pub fn all(pictures: &Path, now: DateTime<Local>, likes: &[String], known: Vec<Find>) -> (Vec<Find>, Option<String>) {
    let (found, bad) = match feed() { Ok(x) => (videos(&x, now).iter().flat_map(list).collect::<Vec<_>>(), None), Err(e) => (vec![], Some(e)) };
    let from = (now - TimeDelta::days(DAYS)).format("%Y-%m-%d").to_string();
    if bad.is_some() { return (known.into_iter().filter(|f| f.day > from).collect(), bad); }
    let mut out: Vec<Find> = vec![];
    for f in found { if out.len() < MOST && !out.iter().any(|o| o.url == f.url || net::norm(&o.name) == net::norm(&f.name)) { out.push(f); } }
    for some in out.chunks_mut(8) { // eight pages at once, so the rest of the page is not held up
        std::thread::scope(|t| for f in some { let known = &known; t.spawn(move || {
            if let Some(k) = known.iter().find(|k| k.url == f.url && !k.what.is_empty()) { (f.what, f.picture, f.kind) = (k.what.clone(), k.picture.clone(), k.kind.clone()); return; }
            let own = f.url != f.watch && host(&f.url) != "x.com";
            let page = own.then(|| net::page("front-tube.html", &f.url)).flatten().unwrap_or_default();
            if own { f.what = says(&page, &f.name); }
            f.kind = kind(&f.name, &f.what).into();
            let shown = f.picture.take().or_else(|| net::shown(&page, &f.url));
            f.picture = shown.and_then(|p| net::small(pictures, &format!("{}-{}", f.day, net::id("v", &f.url)), &p));
        }); });
    }
    out.sort_by_key(|f| (place(&f.kind), taste::hit(likes, &format!("AI {} {}", f.name, f.what)).is_none(), f.what.is_empty()));
    (out, None)
}

/// The ones of the last days as stories for the topic AI: those whose page says what they are.
pub fn stories(finds: &[Find], now: DateTime<Local>, likes: &[String]) -> Vec<(Raw, Extra)> {
    let from = (now - TimeDelta::days(3)).format("%Y-%m-%d").to_string();
    finds.iter().filter(|f| f.day >= from && !f.what.is_empty() && f.url != f.watch).enumerate().map(|(i, f)| {
        let (kind, topic, base) = match f.kind.as_str() { "art" => ("make", TOPICS[1], 74), "sound" => ("make", TOPICS[1], 60), "space" => ("make", TOPICS[1], 54), "model" => ("news", TOPICS[0], 62), _ => ("news", TOPICS[2], 10) };
        let liked = taste::hit(likes, &format!("AI {} {}", f.name, f.what)).map_or(0, |_| 8);
        let more = if f.at.is_empty() { format!("{NAME} shows it in its video.") } else { format!("{NAME} shows it in its video, at {}.", f.at) };
        (Raw { id: net::id("a", &f.url), key: f.name.clone(), url: f.url.clone(), source: host(&f.url), topic: topic.into(), title: headline(f), text: f.what.clone(), picture: None, weight: (base + liked as u32).saturating_sub(i as u32 / 2).max(1) },
            Extra { kind, more: vec![more], ..Extra::default() })
    }).collect()
}
/// "Martel generates …" says its name itself; other sentences get it in front.
fn headline(f: &Find) -> String {
    let first = sentences(&f.what, 1, 170).pop().unwrap_or_default();
    if net::norm(&first).contains(&net::norm(&f.name)) { first } else { net::cut(&format!("{}: {first}", f.name), 200) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn now() -> DateTime<Local> { "2026-12-22T09:00:00+00:00".parse::<DateTime<chrono::FixedOffset>>().unwrap().with_timezone(&Local) }

    #[test]
    fn every_thing_of_a_video_comes_with_its_page_and_its_minute() {
        let v = videos(include_str!("samples/tube.xml"), now());
        assert_eq!(v.len(), 2, "the video of last month is over");
        let l = list(&v[0]);
        assert_eq!(l.iter().map(|f| (f.name.as_str(), f.at.as_str())).collect::<Vec<_>>(), [("Pintura 4", "01:05"), ("Audit Sample", "02:10"), ("Skater", "03:00"), ("Voz 2 and Voz Live", "06:40"), ("Mundo 3D", "08:00"), ("Exemplo 9B", "1:02:03")], "no word of who paid, and a name said in another way keeps its minute");
        assert_eq!((l[0].url.as_str(), l[0].watch.as_str()), ("https://pintura.example/4", "https://www.youtube.com/watch?v=sampleVid01&t=65s"));
        assert_eq!((l[2].url == l[2].watch, l[5].watch.ends_with("&t=3723s")), (true, true), "one without a page of its own leads into the video");
        let one = list(&v[1]);
        assert_eq!((one.len(), one[0].name.as_str(), one[0].what.as_str(), one[0].watch.as_str()), (1, "Pintura 4 is here", "Pintura 4 review and tutorial. Free picture maker.", "https://www.youtube.com/watch?v=sampleVid02"));
        assert!(videos("<entry><yt:videoId>x</yt:videoId>", now()).is_empty() && seconds("12").is_none() && seconds("a:b").is_none());
    }

    #[test]
    fn a_page_says_what_it_is_or_nothing() {
        let page = |d: &str| format!("<head><meta property=\"og:description\" content=\"{d}\"></head>");
        assert_eq!(says(&page("Text model with 5B parameters. Download, explore files and run it."), "x"), "Text model with 5B parameters.");
        assert_eq!(says(&page("A tool that draws hands well. Contribute to a/b development by creating an account."), "x"), "A tool that draws hands well.");
        for bad in ["", "Contribute to a/b development by creating an account on GitHub.", "DESCRIPTION META TAG", "这是一个示例项目的说明文字内容示例项目", "Pintura Four Point Zero"] { assert_eq!(says(&page(bad), "Pintura Four Point Zero"), "", "{bad}"); }
    }

    #[test]
    fn pictures_and_video_come_first() {
        for (n, w, k) in [("Kling 9", "", "art"), ("A", "Turns a text into anime videos", "art"), ("B", "A speech model that answers at once", "sound"), ("C", "Makes 3D worlds from one image", "space"), ("Qwen 9", "", "model"), ("D", "A humanoid robot learns to skate in a video", "more"), ("E", "", "more"), ("Otter 9", "An everyday model with image and video input for coding", "model"), ("F", "Image-Text-to-Text model with 9B parameters.", "model")] { assert_eq!(kind(n, w), k, "{n} {w}"); }
        let t = super::super::tests::tmp("tube");
        let (l, bad) = all(&t, now(), &["AI pictures".into()], vec![]);
        assert!(bad.is_none() && l.len() == 7 && l[0].kind == "art" && l.iter().all(|f| !f.kind.is_empty()), "{l:#?}");
        assert!(l.iter().any(|f| f.picture.is_some()));
        let s = stories(&l, now(), &[]);
        assert!(!s.is_empty() && s.iter().all(|(r, e)| r.weight > 0 && TOPICS.contains(&r.topic.as_str()) && e.more[0].starts_with("AI Search shows it")));
        let _ = std::fs::remove_dir_all(&t);
    }
}
