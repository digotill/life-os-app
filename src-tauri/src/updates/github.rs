//! The topic GitHub: open projects that many people star right now, and what the user could do with each. Three questions to GitHub's open
//! search, with no account: what came this week, what grew big in the last weeks, and what fits the things they like or Life OS itself.
//! Stars can be bought, so a project with many stars and hardly a copy of it is left out. What was shown once does not come again for a year.

use super::net::{self, bare, cut, get, json, plain, sentences, with, R};
use super::taste;
use super::topics::{Big, Kind};
use super::world::Raw;
use chrono::{Days, Datelike, NaiveDate};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const FOUND: usize = 12;
/// What Life OS is built with: one of them is asked for each day.
const BUILT: [&str; 3] = ["topic:tauri", "topic:svelte", "topic:motion"];

/// A part of Life OS or of the day that a project could serve, by the words that tell it: the first that fits counts.
const USES: [(&str, &str, &[&str]); 16] = [
    ("Gym projects", "It could go into Gym in Life OS.", &["gym", "workout", "exercise", "fitness", "muscle"]),
    ("Pictures and video", "You could make AI pictures or videos with it.", &["comfyui", "text to image", "image generation", "image generator", "text to video", "video generation", "ai video", "ai image", "diffusion", "anime", "upscaling", "upscaler", "video editing", "video editor", "animation channels"]),
    ("Food projects", "It could go into Meals in Life OS.", &["recipe", "nutrition", "meal", "calorie", "cooking", "grocery"]),
    ("Money projects", "It could go into Money in Life OS.", &["budget", "budgeting", "expense", "banking", "personal finance"]),
    ("Music projects", "It could go into Music in Life OS.", &["music", "lyric", "audio player", "song"]),
    ("Photo projects", "It could go into Photos in Life OS.", &["photo", "gallery", "image viewer"]),
    ("For your PC", "You could use it on your laptop.", &["windows 11", "taskbar", "file manager", "file explorer", "launcher", "desktop app", "windows app", "screen recorder", "download manager", "web browser", "windows 10"]),
    ("Voice projects", "It could help Jarvis in Life OS to hear or to speak.", &["voice", "speech", "dictation", "tts", "transcription", "text to speech"]),
    ("Notes and planning", "It could go into Plan in Life OS.", &["calendar", "todo", "note", "note taking", "notion", "task manager", "planner", "pomodoro"]),
    ("Desktop pets", "It could go with the cat in Life OS.", &["cat", "desktop pet", "mascot"]),
    ("Games on GitHub", "It is for games: to play one, or to make one.", &["game", "emulator", "game engine", "unity", "unreal"]),
    ("3D projects", "You could make or show things in 3D with it.", &["3d", "blender", "cad", "gltf", "three js", "threejs"]),
    ("Looks and motion", "It could make Life OS look or move better.", &["ui", "animation", "motion", "shader", "design", "component", "icon", "font", "wallpaper", "interaction"]),
    ("For building apps", "It could help to build Life OS.", &["tauri", "svelte", "claude code", "agent skill", "claude skill", "coding agent", "rust", "webview", "sqlite"]),
    ("AI helpers", "You could try it beside Claude, or take ideas for Jarvis.", &["ai agent", "agent", "llm", "mcp", "local ai", "assistant"]),
    ("Learning", "You could learn from it.", &["course", "tutorial", "learn", "learning", "book", "roadmap"]),
];

/// ` words ` of a text, so that whole words are found.
fn flat(s: &str) -> String { format!(" {} ", taste::words(s).join(" ")) }
/// Made for a Mac, a phone or Linux, and not for Windows too.
fn elsewhere(text: &str) -> bool {
    let low = text.to_lowercase();
    if ["on android", "for android", "for mac", "for ios", "for iphone", "for linux"].iter().any(|w| low.contains(w)) && !["windows and", "and windows", "windows, ", ", windows"].iter().any(|w| low.contains(w)) { return true; }
    let t = flat(text);
    let has = |l: &[&str]| l.iter().any(|w| t.contains(&flat(w)));
    has(&["mac", "macos", "ios", "iphone", "swiftui", "ipad", "apple silicon", "android", "watchos", "linux", "openwrt"]) && !has(&["windows", "web", "cross platform", "npm", "dataset"])
}
/// The first use whose words stand in the project's own words. `None`: nobody knows what it is good for here.
fn usefor(text: &str) -> Option<(&'static str, &'static str)> {
    let t = flat(text);
    USES.iter().filter(|u| u.0 != "For your PC" || !elsewhere(text)).find(|u| u.2.iter().any(|w| t.contains(&flat(w)))).map(|u| (u.0, u.1))
}

/// One project as GitHub tells it.
#[derive(Debug, Clone, PartialEq)]
struct Repo { full: String, name: String, says: String, words: String, stars: u64, days: i64, made: String, licence: String }

/// Reads a list, without what nobody can use here: no word on what it is, another script, bought stars, cheats and the like.
fn read(v: &Value, day: NaiveDate) -> R<Vec<Repo>> {
    const NO: [&str; 26] = ["nsfw", "uncensored", "jailbreak", "cheat", "aimbot", "crack", "cracked", "keygen", "unlocker", "patched", "airdrop", "sniper", "bypass", "porn", "casino", "betting", "onlyfans", "undetected", "spoofer", "no filter", "exploit", "pentest", "ddos", "seo", "purge", "free download"];
    Ok(v["items"].as_array().ok_or("not the format it had before")?.iter().filter_map(|r| {
        let full = r["full_name"].as_str().filter(|f| f.len() <= 140 && f.split('/').count() == 2 && f.chars().all(|c| c.is_ascii_alphanumeric() || "-_./".contains(c)))?;
        let says = plain(r["description"].as_str()?, 400);
        let (stars, forks) = (r["stargazers_count"].as_u64()?, r["forks_count"].as_u64().unwrap_or(0));
        let letters = says.chars().filter(|c| c.is_alphabetic()).count();
        let latin = says.chars().filter(|c| c.is_alphabetic() && (*c as u32) < 0x250).count();
        let tags = r["topics"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join(" ");
        let words = format!("{} {says} {tags}", full.split_once('/')?.1);
        let t = flat(&words);
        if r["archived"] == true || letters < 12 || latin * 10 < letters * 9 || forks * 50 < stars || NO.iter().any(|w| t.contains(&flat(w))) { return None; }
        let made: NaiveDate = r["created_at"].as_str()?.get(..10)?.parse().ok()?;
        Some(Repo { full: full.into(), name: full.split_once('/')?.1.into(), says, words, stars, days: (day - made).num_days().max(0), made: plain(r["language"].as_str().unwrap_or_default(), 30), licence: plain(r["license"]["spdx_id"].as_str().filter(|l| *l != "NOASSERTION").unwrap_or_default(), 30) })
    }).collect())
}

/// How far up it goes: how fast it grows, then what the user likes and can use. Something for a Mac or an iPhone alone goes down.
fn weight(r: &Repo, likes: &[String]) -> u32 {
    let fast = 6.0 * ((r.stars as f64 / r.days.max(1) as f64) + 1.0).log2();
    let mut w = fast + 10.0;
    if taste::hit(likes, &r.words).is_some() { w += 34.0; }
    if usefor(&r.words).is_some() { w += 22.0; }
    if r.days <= 7 { w += 12.0; }
    if elsewhere(&r.words) { w -= 40.0; }
    w.max(1.0) as u32
}

/// The best ones first, and no more than two for one use: five tools for agents are one piece of news.
fn choose(mut all: Vec<Repo>, likes: &[String], had: &BTreeMap<String, String>) -> Vec<(u32, Repo)> {
    all.sort_by(|a, b| a.full.cmp(&b.full));
    all.dedup_by(|a, b| a.full == b.full);
    let mut all: Vec<(u32, Repo)> = all.into_iter().filter(|r| !had.contains_key(&r.full)).map(|r| (weight(&r, likes), r)).collect();
    all.sort_by_key(|x| std::cmp::Reverse(x.0));
    let mut uses: BTreeMap<&str, usize> = BTreeMap::new();
    let (first, more): (Vec<_>, Vec<_>) = all.into_iter().partition(|(_, r)| { let n = uses.entry(usefor(&r.words).map_or("", |u| u.0)).or_default(); *n += 1; *n <= 2 });
    // the ones over two come after all others, also by their weight
    let least = first.last().map_or(1, |f| f.0);
    first.into_iter().chain(more.into_iter().map(|(w, r)| (w.min(least.saturating_sub(1)), r))).take(FOUND).collect()
}

fn thousands(n: u64) -> String { let s = n.to_string(); s.bytes().enumerate().flat_map(|(i, b)| ((i > 0 && (s.len() - i).is_multiple_of(3)).then_some(',')).into_iter().chain([b as char])).collect() }

/// What one may do with it, in plain words.
fn licence(l: &str) -> String {
    match l {
        "" => "It names no licence, so look at it but do not copy from it.".into(),
        l if ["MIT", "Apache", "BSD", "ISC", "Unlicense", "CC0", "0BSD", "Zlib"].iter().any(|f| l.starts_with(f)) => format!("Its licence, {l}, lets you use it in your own app."),
        l if l.contains("GPL") => format!("It is free to use. With its licence, {l}, an app that you share with its code in it must be open too."),
        l => format!("Its licence is {l}."),
    }
}

/// The project as a story: its own sentence, then what it is good for, how big it is, and what its licence says.
fn story(w: u32, r: &Repo, readme: &str) -> Option<Big> {
    let url = bare(&format!("https://github.com/{}", r.full))?;
    let usefor = usefor(&r.words);
    let age = match r.days { 0 => "on its first day".into(), 1 => "after 1 day".into(), n if n < 60 => format!("after {n} days"), n => format!("after {} months", n / 30) };
    let made = if r.made.is_empty() { String::new() } else { format!(" It is made with {}.", r.made) };
    let mut text = vec![];
    if let Some(u) = usefor { text.push(u.1.to_string()); }
    text.push(format!("It has {} stars {age}.{made}", thousands(r.stars)));
    text.push(licence(&r.licence));
    text.extend(sentences(&super::ai::about(readme), 1, 220).into_iter().filter(|l| !r.says.contains(l.trim_end_matches('.'))));
    let title = cut(&format!("{}: {}", r.name, r.says.trim_start_matches(|c: char| !c.is_alphanumeric())), 170);
    Some(Big { raw: Raw { id: net::id("t", &url), key: format!("t:is:{url}"), url: url.clone(), source: "GitHub".into(), topic: usefor.map_or("GitHub projects", |u| u.0).into(), title, text: text.join(" "), picture: picture(readme, &r.full), weight: w }, kind: Kind::Out, sure: true, open: true })
}

/// The first real picture of its page: no badge, no sign, no chart of its stars.
fn picture(readme: &str, full: &str) -> Option<String> {
    let base = url::Url::parse(&format!("https://raw.githubusercontent.com/{full}/HEAD/")).ok()?;
    let html = super::feed::heads(readme, "img").into_iter().filter_map(|h| super::feed::attr(h, "img", "src"));
    let md = readme.split("](").skip(1).filter_map(|p| p.split([')', ' ']).next()).map(String::from);
    html.chain(md).filter_map(|u| {
        let small = u.to_lowercase();
        let path = small.split(['?', '#']).next().unwrap_or_default();
        if ![".png", ".jpg", ".jpeg", ".webp"].iter().any(|e| path.ends_with(e)) || ["badge", "shields.io", "logo", "icon", "star-history", "sponsor", "avatar", "banner-ad", "qr", "wechat"].iter().any(|w| small.contains(w)) { return None; }
        // the page of a picture on GitHub is not the picture
        let full = base.join(&u).ok()?.to_string();
        net::link(&full.replacen("https://github.com/", "https://raw.githubusercontent.com/", 1).replacen("/blob/", "/", 1).replacen("/raw/", "/", 1))
    }).next()
}

fn search(file: &str, q: &str, day: NaiveDate) -> R<Vec<Repo>> { read(&json(&get(file, &with("https://api.github.com/search/repositories", &[("q", q), ("sort", "stars"), ("order", "desc"), ("per_page", "50")]), 4)?)?, day) }

/// The questions of a day. GitHub takes ten a minute from one address, so of a long list each has its turn.
fn questions(day: NaiveDate, likes: &[String]) -> Vec<(String, String)> {
    let ago = |n: u64| day - Days::new(n);
    let turn = day.num_days_from_ce() as usize;
    let mut out = vec![("gh-new.json".to_string(), format!("stars:>=150 created:>={}", ago(7))), ("gh-big.json".into(), format!("stars:>=2000 created:>={}", ago(45)))];
    let four = likes.len().min(4);
    for i in 0..four { let l = taste::ask(&likes[(turn * four + i) % likes.len()]); out.push((format!("gh-like-{i}.json"), format!("{l} stars:>=200 created:>={}", ago(180)))); }
    out.push(("gh-built.json".into(), format!("{} stars:>=200 created:>={}", BUILT[turn % BUILT.len()], ago(180))));
    out
}

pub fn all(day: NaiveDate, likes: &[String], had: &BTreeMap<String, String>) -> R<Vec<Big>> {
    let (mut found, mut last) = (vec![], None);
    for r in std::thread::scope(|t| questions(day, likes).into_iter().map(|(f, q)| t.spawn(move || search(&f, &q, day))).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap_or(Err("stopped".into()))).collect::<Vec<_>>()) {
        match r { Ok(l) => found.extend(l), Err(e) => last = Some(e) }
    }
    if found.is_empty() && let Some(e) = last { return Err(e); }
    let some = choose(found, likes, had);
    Ok(std::thread::scope(|t| some.iter().map(|(w, r)| t.spawn(move || story(*w, r, &get(&format!("gh-readme-{}.md", r.name), &format!("https://raw.githubusercontent.com/{}/HEAD/README.md", r.full), 2).unwrap_or_default()))).collect::<Vec<_>>().into_iter().filter_map(|h| h.join().ok().flatten()).collect()))
}

// ---- What was shown ----

fn file(dir: &Path) -> PathBuf { dir.join("github.json") }
/// The projects that were on a page, with their day.
pub fn had(dir: &Path) -> BTreeMap<String, String> { std::fs::read_to_string(file(dir)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default() }
pub fn note<'a>(dir: &Path, urls: impl Iterator<Item = &'a str>, day: NaiveDate) {
    let mut all = had(dir);
    all.retain(|_, d| d.parse::<NaiveDate>().is_ok_and(|d| day - d < chrono::TimeDelta::days(365)));
    let n = all.len();
    all.extend(urls.filter_map(|u| u.strip_prefix("https://github.com/")).map(|u| (u.to_string(), day.to_string())));
    if all.len() != n && let Ok(t) = serde_json::to_string(&all) { let _ = crate::notes::write_atomic(&file(dir), &t); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json as j;

    fn d(s: &str) -> NaiveDate { s.parse().unwrap() }
    fn one(full: &str, says: &str, stars: u64, forks: u64, made: &str) -> Value { j!({ "full_name": full, "description": says, "stargazers_count": stars, "forks_count": forks, "created_at": format!("{made}T08:00:00Z"), "language": "Rust", "license": { "spdx_id": "MIT" }, "topics": [] }) }

    #[test]
    fn bought_stars_and_what_nobody_can_read_stay_out() {
        let l = j!({ "items": [one("sample/lifts", "680 gym exercises in 3D", 1374, 223, "2026-12-20"), one("bad/stars", "A video editor for all of you", 3000, 5, "2026-12-20"), one("bad/cheat", "An aimbot for a sample game", 900, 90, "2026-12-20"),
            one("bad/words", "这是一个示例项目的说明文字内容", 900, 90, "2026-12-20"), one("bad/none", "", 900, 90, "2026-12-20"), one("bad/../x", "Four words of text", 900, 90, "2026-12-20"), {}] });
        assert_eq!(read(&l, d("2026-12-22")).unwrap().iter().map(|r| r.full.as_str()).collect::<Vec<_>>(), ["sample/lifts"]);
        assert!(read(&j!({ "message": "rate limit" }), d("2026-12-22")).is_err());
    }

    #[test]
    fn what_is_liked_and_of_use_goes_first_and_nothing_comes_twice() {
        let day = d("2026-12-22");
        let l = j!({ "items": [one("a/kernel", "A small kernel driver", 4000, 400, "2026-12-15"), one("a/lifts", "Gym exercises in 3D for the web", 1400, 200, "2026-12-15"), one("a/macbar", "A bar for macOS", 4000, 300, "2026-12-15"),
            one("a/agent1", "An AI agent that plans", 9000, 900, "2026-12-15"), one("a/agent2", "An AI agent that writes", 8000, 900, "2026-12-15"), one("a/agent3", "An AI agent that reads", 7000, 900, "2026-12-15"), one("a/lifts", "Gym exercises in 3D for the web", 1400, 200, "2026-12-15")] });
        let names = |had: &BTreeMap<String, String>| choose(read(&l, day).unwrap(), &taste::chosen(&j!({ "news_likes": "gym, 3D" })), had).into_iter().map(|x| x.1.name).collect::<Vec<_>>();
        assert_eq!(names(&BTreeMap::new()), ["lifts", "agent1", "agent2", "kernel", "macbar", "agent3"]);
        assert!(!names(&[("a/lifts".to_string(), "2026-12-01".to_string())].into()).contains(&"lifts".to_string()));
    }

    #[test]
    fn a_story_says_what_it_is_good_for_and_what_one_may_do() {
        let r = read(&j!({ "items": [one("sample/lifts", "680 gym exercises in 3D", 1374, 223, "2026-12-20")] }), d("2026-12-22")).unwrap().remove(0);
        let b = story(50, &r, "# x\n<img src=\"https://img.shields.io/a.png\">\n![shot](docs/shot.png)\n").unwrap();
        assert_eq!((b.raw.title.as_str(), b.raw.url.as_str(), b.raw.topic.as_str()), ("lifts: 680 gym exercises in 3D", "https://github.com/sample/lifts", "Gym projects"));
        assert_eq!(b.raw.text, "It could go into Gym in Life OS. It has 1,374 stars after 2 days. It is made with Rust. Its licence, MIT, lets you use it in your own app.");
        assert_eq!(b.raw.picture.as_deref(), Some("https://raw.githubusercontent.com/sample/lifts/HEAD/docs/shot.png"));
        assert_eq!(picture("![a](https://github.com/sample/lifts/blob/main/a.jpg)", "sample/lifts").as_deref(), Some("https://raw.githubusercontent.com/sample/lifts/main/a.jpg"));
        assert!(licence("").contains("do not copy") && licence("GPL-3.0").contains("must be open too") && thousands(1_234_567) == "1,234,567" && thousands(12) == "12");
        assert_ne!(usefor("Run Windows programs on Android windows 11").map(|u| u.0), Some("For your PC"));
        assert_eq!(usefor("A screen recorder with a voice, for Mac and Windows").map(|u| u.0), Some("For your PC"));
        assert_eq!(usefor("Video skill with recipe cards for video editing").map(|u| u.0), Some("Pictures and video"));
        assert_eq!(usefor("A library for building concatenated strings"), None, "cat is no part of a word");
    }

    #[test]
    fn no_more_questions_than_github_takes() {
        let l: Vec<String> = ["a1", "b1", "c1", "d1", "e1", "f1"].map(String::from).to_vec();
        let (q, next) = (questions(d("2026-12-22"), &l), questions(d("2026-12-23"), &l));
        assert!(q.len() == 7 && q[0].1 == "stars:>=150 created:>=2026-12-15" && q[2].1 != next[2].1);
        assert_eq!(questions(d("2026-12-22"), &[]).len(), 3);
    }

    #[test]
    fn what_was_shown_is_known_for_a_year() {
        let t = super::super::tests::tmp("github");
        note(&t, ["https://github.com/a/b", "https://a.example/x"].into_iter(), d("2026-12-22"));
        note(&t, ["https://github.com/a/c"].into_iter(), d("2026-12-23"));
        assert_eq!(had(&t).keys().map(String::as_str).collect::<Vec<_>>(), ["a/b", "a/c"]);
        note(&t, ["https://github.com/a/d"].into_iter(), d("2027-12-22"));
        assert_eq!(had(&t).len(), 2, "after a year it may come again");
        let _ = std::fs::remove_dir_all(&t);
    }
}
