//! AI: new models that anyone can download, from Hugging Face, with the real sizes of their files, and what the companies and tools
//! themselves say. Whether a model fits is a sum of file sizes and never a promise: nobody ran it on the user's PC, so it "should fit".

use super::editor::Chosen;
use super::feed::entries;
use super::net::{self, bare, cut, get, json, link, plain, sentences, with, R};
use super::world::Raw;
use super::AiStory;
use chrono::{DateTime, Local, NaiveDate, TimeDelta};
use serde_json::Value;
use std::{collections::BTreeMap, sync::LazyLock};

pub const TOPICS: [&str; 4] = ["New models", "Pictures and sound", "AI companies", "AI tools"];

/// What the app knows of a story and Claude never says.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Extra { pub kind: &'static str, pub size_gb: Option<f64>, pub fits: Option<bool>, pub cloud: bool, pub more: Vec<String> }

#[derive(Default)]
pub struct Ai { pub stories: Vec<Raw>, pub extra: BTreeMap<String, Extra>, pub fails: Vec<String> }

/// The graphics card of this PC. One of 16 GB when Windows does not say, and in a test.
#[derive(Clone, Copy)]
struct Card { gb: f64, nvidia: bool }
impl Card {
    fn here() -> Card {
        static CARD: LazyLock<Card> = LazyLock::new(|| {
            let found = if cfg!(test) || crate::apps::pretend() { None } else { crate::apps::win::graphics_card() };
            found.map_or(Card { gb: 16.0, nvidia: false }, |(gb, name)| Card { gb, nvidia: name.to_lowercase().contains("nvidia") })
        });
        *CARD
    }
    /// A model also needs room to think, so its file may take this much: 13.5 of 16 GB. Not tried on the PC yet.
    fn fits(self) -> f64 { self.gb * 27.0 / 32.0 }
    /// Up to here a part sits in normal memory: slow, but it goes.
    fn slow(self) -> f64 { self.gb + 19.0 }
}
const GB: f64 = 1e9;

pub fn all(now: DateTime<Local>) -> Ai {
    let mut out = Ai::default();
    std::thread::scope(|t| {
        let models = t.spawn(move || models(now));
        let feeds: Vec<_> = FEEDS.iter().map(|f| (f.0, t.spawn(move || feed(f, now)))).collect();
        let tools: Vec<_> = TOOLS.iter().map(|x| t.spawn(move || tool(x, now))).collect();
        match models.join().unwrap_or(Err("stopped".into())) {
            Ok(l) => for (r, e) in l { out.extra.insert(r.id.clone(), e); out.stories.push(r); },
            Err(e) => out.fails.push(super::miss("Hugging Face", &e)),
        }
        for (name, h) in feeds {
            match h.join().unwrap_or(Err("stopped".into())) {
                Ok(l) => for r in l { out.extra.insert(r.id.clone(), Extra { kind: "news", ..Extra::default() }); out.stories.push(r); },
                Err(e) => { let n = super::miss(name, &e); if !out.fails.contains(&n) { out.fails.push(n); } }
            }
        }
        for h in tools {
            match h.join().unwrap_or(Err("stopped".into())) {
                Ok(l) => for r in l { out.extra.insert(r.id.clone(), Extra { kind: "tool", ..Extra::default() }); out.stories.push(r); },
                Err(e) => { let n = super::miss("GitHub", &e); if !out.fails.contains(&n) { out.fails.push(n); } }
            }
        }
    });
    out
}

/// The chosen stories with what the app itself knows.
pub fn finish(stories: Vec<super::Story>, chosen: &[Chosen], extra: &BTreeMap<String, Extra>) -> Vec<AiStory> {
    stories.into_iter().zip(chosen).map(|(story, c)| {
        let e = extra.get(&story.id).cloned().unwrap_or_default();
        // a model of these companies without a file to download is one in the cloud
        let closed = e.kind == "news" && c.kind == "model" && ["OpenAI", "Anthropic", "Google"].iter().any(|n| c.raw.source.contains(n)) && !open_words(&format!("{} {}", c.raw.title, c.raw.text));
        let kind = if e.kind == "news" && !c.kind.is_empty() { c.kind.clone() } else { e.kind.to_string() };
        AiStory { story, kind: if kind.is_empty() { "news".into() } else { kind }, size_gb: e.size_gb, card_gb: e.size_gb.map(|_| Card::here().gb), fits: e.fits, cloud: (e.cloud || closed).then_some(true) }
    }).collect()
}
fn open_words(s: &str) -> bool { let s = s.to_lowercase(); ["open-weight", "open weight", "open model", "open source", "open-source", "hugging face", "gemma", "gpt-oss", "download the"].iter().any(|w| s.contains(w)) }

// ---- Hugging Face ----

const HF: &str = "https://huggingface.co";
/// Tasks of a model as a kind of story, and in words.
fn task(tag: &str) -> Option<(&'static str, &'static str)> {
    Some(match tag {
        "text-generation" | "image-text-to-text" | "any-to-any" | "text2text-generation" | "video-text-to-text" | "audio-text-to-text" => ("model", "text"),
        "text-to-image" | "image-to-image" | "image-text-to-image" => ("make", "pictures"), "text-to-video" | "image-to-video" | "video-to-video" | "image-text-to-video" => ("make", "video"),
        "text-to-speech" | "text-to-audio" | "audio-to-audio" => ("make", "sound"), "image-to-3d" | "text-to-3d" => ("make", "3D"), "automatic-speech-recognition" => ("model", "speech to text"),
        _ => return None,
    })
}

struct Found { id: String, kind: &'static str, words: &'static str }

/// The new ones of the models that many people look at now. Copies of other models, and what is not for everyone, are left out.
fn trending(v: &Value, today: NaiveDate) -> Vec<Found> {
    v.as_array().into_iter().flatten().filter_map(|m| {
        let id = m["id"].as_str().or(m["modelId"].as_str()).filter(|i| good_id(i))?;
        let tags: Vec<&str> = m["tags"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        let (kind, words) = task(m["pipeline_tag"].as_str()?)?;
        let made: NaiveDate = m["createdAt"].as_str()?.get(..10)?.parse().ok()?;
        let copy = tags.iter().any(|t| ["base_model:quantized:", "base_model:merge:", "base_model:adapter:", "base_model:finetune:"].iter().any(|c| t.starts_with(c)));
        let no = m["private"] == true || copy || tags.contains(&"not-for-all-audiences") || ["uncensored", "nsfw", "abliterated"].iter().any(|w| id.to_lowercase().contains(w));
        (!no && (0..=21).contains(&(today - made).num_days())).then(|| Found { id: id.into(), kind, words })
    }).take(8).collect()
}

/// `maker/name` and nothing else, as it goes into an address.
fn good_id(id: &str) -> bool { id.len() <= 120 && id.split('/').count() == 2 && id.split('/').all(|p| !p.is_empty() && !p.starts_with('.') && p.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))) }

fn models(now: DateTime<Local>) -> R<Vec<(Raw, Extra)>> {
    let list = json(&get("hf-trending.json", &with(&format!("{HF}/api/models"), &[("sort", "trendingScore"), ("direction", "-1"), ("limit", "60")]), 8)?)?;
    if !list.is_array() { return Err("not the format it had before".into()); }
    let found = trending(&list, now.date_naive());
    let out: Vec<_> = std::thread::scope(|t| found.iter().enumerate().map(|(i, f)| t.spawn(move || one(f, i as u32))).collect::<Vec<_>>().into_iter().filter_map(|h| h.join().ok().flatten()).collect());
    if out.is_empty() && !found.is_empty() { Err("no answer about its models".into()) } else { Ok(out) }
}

fn one(f: &Found, place: u32) -> Option<(Raw, Extra)> {
    let file = |what: &str| format!("hf-{what}-{}.json", f.id.replace('/', "-"));
    let own = get(&file("files"), &format!("{HF}/api/models/{}?blobs=true", f.id), 8).and_then(|s| json(&s)).ok()?;
    let page = get(&format!("hf-readme-{}.md", f.id.replace('/', "-")), &format!("{HF}/{}/raw/main/README.md", f.id), 2).unwrap_or_default();
    // small versions are made by other people, in a repository of their own
    let small = weights(&own).0.is_empty().then(|| {
        let v = get(&file("small"), &with(&format!("{HF}/api/models"), &[("filter", &format!("base_model:quantized:{}", f.id)), ("sort", "downloads"), ("direction", "-1"), ("limit", "20")]), 4).and_then(|s| json(&s)).ok()?;
        let id = v.as_array()?.iter().find(|m| m["tags"].as_array().is_some_and(|t| t.iter().any(|t| t == "gguf")))?["id"].as_str().filter(|i| good_id(i))?.to_string();
        get(&format!("hf-files-{}.json", id.replace('/', "-")), &format!("{HF}/api/models/{id}?blobs=true"), 8).and_then(|s| json(&s)).ok()
    }).flatten();
    let size = size(&own, small.as_ref(), &page);
    let (maker, name) = f.id.split_once('/')?;
    let url = link(&format!("{HF}/{}", f.id))?;
    let text = about(&page);
    let kind = if f.kind == "make" { format!("a new model for {}", f.words) } else if f.words == "text" { "a new open model".into() } else { format!("a new model for {}", f.words) };
    Some((Raw { id: net::id("a", &url), key: f.id.clone(), url, source: "Hugging Face".into(), topic: if f.kind == "make" { TOPICS[1] } else { TOPICS[0] }.into(),
        title: format!("{name} is {kind}, from {maker}"), text, picture: None, weight: 90 - place * if place < 3 { 5 } else { 10 } },
        Extra { kind: f.kind, size_gb: size.0, fits: size.1, cloud: false, more: size.2 }))
}

/// The model's files: those of GGUF, a format for one normal computer, by version and size, and the plain ones by folder.
fn weights(v: &Value) -> (Vec<(String, f64)>, BTreeMap<String, f64>) {
    let (mut gguf, mut plain): (BTreeMap<String, f64>, BTreeMap<String, f64>) = Default::default();
    // Mistral puts the same model twice: `model-….safetensors` and `consolidated.safetensors`
    let twice = v["siblings"].as_array().into_iter().flatten().filter_map(|s| s["rfilename"].as_str()).any(|n| n.starts_with("model") && n.ends_with(".safetensors"));
    for s in v["siblings"].as_array().into_iter().flatten() {
        let (Some(name), Some(size)) = (s["rfilename"].as_str(), s["lfs"]["size"].as_f64().or(s["size"].as_f64())) else { continue };
        let small = name.to_lowercase();
        if let Some(n) = small.strip_suffix(".gguf") {
            // the eyes of a model that sees are an extra file, and a list of its habits is no model
            if n.contains("mmproj") || n.contains("imatrix") { continue; }
            // `…-00001-of-00003`: one version in parts
            let whole = n.rsplit_once("-of-").and_then(|(a, _)| a.rsplit_once('-')).map_or(n, |x| x.0);
            *gguf.entry(whole.to_string()).or_default() += size / GB;
        } else if small.ends_with(".safetensors") && !(twice && small.starts_with("consolidated")) && !["fp16", "fp8", "int8", "int4", "ema", "lora", "onnx"].iter().any(|w| small.contains(w)) {
            *plain.entry(small.rsplit_once('/').map_or(String::new(), |x| x.0.to_string())).or_default() += size / GB;
        }
    }
    (gguf.into_iter().collect(), plain)
}

/// The size to show, whether it should fit, and a sentence on it.
fn size(own: &Value, small: Option<&Value>, page: &str) -> (Option<f64>, Option<bool>, Vec<String>) { size_on(Card::here(), own, small, page) }
fn size_on(card: Card, own: &Value, small: Option<&Value>, page: &str) -> (Option<f64>, Option<bool>, Vec<String>) {
    let (fits, has) = (card.fits(), card.gb);
    let round = |n: f64| (n * 10.0).round() / 10.0;
    let (mut gguf, mut plain) = weights(own);
    if gguf.is_empty() && let Some(s) = small { gguf = weights(s).0; }
    // under 3 bits a model forgets too much to be useful
    let useful: Vec<f64> = gguf.iter().filter(|(n, _)| !["q1_", "q2_", "iq1", "iq2", "1bit", "2bit"].iter().any(|b| n.contains(b))).map(|g| g.1).filter(|s| *s > 0.05).collect();
    if let Some(best) = useful.iter().copied().filter(|s| *s <= fits).max_by(f64::total_cmp) {
        return (Some(round(best)), Some(true), vec![format!("The version of {} GB should fit on a graphics card with {has} GB.", round(best))]);
    }
    if let Some(least) = useful.iter().copied().min_by(f64::total_cmp) {
        let line = if least <= card.slow() { format!("Its smallest good version has {} GB. A part would sit in normal memory, so it would be slow.", round(least)) } else { format!("Its smallest good version has {} GB, too much for one graphics card.", round(least)) };
        return (Some(round(least)), Some(false), vec![line]);
    }
    // a folder for each part, and the same model once more as one file beside them: the parts count
    if own["siblings"].as_array().is_some_and(|s| s.iter().any(|f| f["rfilename"] == "model_index.json")) && plain.len() > 1 { plain.remove(""); }
    let total: f64 = plain.values().sum();
    if total < 0.05 { return (None, None, vec![]); }
    let biggest = plain.values().copied().fold(0.0, f64::max);
    // `device="cuda"` in an example is no such wish: the software of AMD cards has the same name for it
    let nvidia = ["\"cuda", "'cuda", ".cuda"].iter().fold(page.to_lowercase(), |p, w| p.replace(w, "")).contains("cuda");
    if total <= fits && nvidia && !card.nvidia { return (Some(round(total)), Some(false), vec!["Its page asks for CUDA, the software of NVIDIA cards.".into()]); }
    if total <= fits { return (Some(round(total)), Some(true), vec![format!("Its files have {} GB and should fit on a graphics card with {has} GB.", round(total))]); }
    // the parts load one after another, so nobody can say from the sizes alone
    if biggest <= fits { return (None, None, vec![format!("Its files have {} GB, and the biggest part {} GB. No small version is out yet.", round(total), round(biggest))]); }
    (Some(round(total)), Some(false), vec![format!("Its files have {} GB. No small version is out yet.", round(total))])
}

/// The first real sentences of a model's page: no table, no badge, no code, no list of links.
pub(super) fn about(page: &str) -> String {
    let page = page.replace('\r', "");
    let body = page.strip_prefix("---").and_then(|r| r.split_once("\n---")).map_or(page.as_str(), |(_, b)| b);
    let (mut out, mut code) = (String::new(), false);
    for p in body.split("\n\n").flat_map(|p| if p.contains("```") { p.lines().collect::<Vec<_>>() } else { vec![p] }) {
        if p.trim_start().starts_with("```") { code = !code; continue; }
        let t = p.trim();
        if code || t.is_empty() || t.starts_with(['#', '|', '>', '[', '!', '-', '*', '<', '=']) && !t.starts_with("**") { continue; }
        let words = plain(&no_marks(t), 600);
        if words.chars().count() < 60 { continue; }
        if !out.is_empty() { out.push(' '); }
        out.push_str(&words);
        if out.len() > 900 { break; }
    }
    cut(&out, 1200)
}

/// Markdown as plain words: `[text](link)` is its text.
fn no_marks(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find('[') {
        out.push_str(rest[..i].strip_suffix('!').unwrap_or(&rest[..i]));
        let image = rest[..i].ends_with('!');
        match rest[i + 1..].split_once("](").and_then(|(t, r)| Some((t, r.split_once(')')?.1))) {
            Some((t, r)) if !t.contains('\n') => { if !image { out.push_str(t); } rest = r; }
            _ => { out.push('['); rest = &rest[i + 1..]; }
        }
    }
    out.push_str(rest);
    out.replace("**", "").replace("__", "").replace('`', "")
}

// ---- Companies ----

/// Name, sample, address, and what its posts count when Claude does not choose. Every one of them wants its news read.
type Feed = (&'static str, &'static str, &'static str, u32);
const FEEDS: [Feed; 6] = [
    ("OpenAI", "openai.xml", "https://openai.com/news/rss.xml", 60),
    ("Anthropic", "anthropic.xml", "https://www.anthropic.com/sitemap.xml", 60),
    ("Google DeepMind", "deepmind.xml", "https://deepmind.google/blog/rss.xml", 58),
    ("Google", "google-ai.xml", "https://blog.google/technology/ai/rss/", 52),
    ("Mistral", "mistral.xml", "https://mistral.ai/rss.xml", 56),
    ("Hugging Face", "hf-blog.xml", "https://huggingface.co/blog/feed.xml", 0),
];

/// The posts of the last four days. One from before is news that the user saw or never missed.
fn feed(f: &Feed, now: DateTime<Local>) -> R<Vec<Raw>> {
    let text = get(f.1, f.2, 8)?;
    let posts: Vec<(String, String, String, Option<NaiveDate>, Option<String>)> = if f.0 == "Anthropic" { mapped(&text, now)? } else { entries(&text).into_iter().map(|e| (e.title.clone(), e.link.clone(), e.text(1200), e.at.map(|d| d.with_timezone(&Local).date_naive()), e.picture)).collect() };
    if posts.is_empty() && f.0 != "Anthropic" { return Err("no posts".into()); }
    let home = net::host(f.2);
    Ok(posts.into_iter().enumerate().filter_map(|(i, (title, url, text, day, picture))| {
        let url = bare(&url).filter(|u| net::host(u) == home)?;
        let new = day.is_some_and(|d| (-1..=4).contains(&(now.date_naive() - d).num_days()));
        let text = sentences(&text, 8, 400).join(" ");
        new.then(|| Raw { id: net::id("a", &url), key: cut(&title, 80), url, source: f.0.into(), topic: TOPICS[2].into(), title, text, picture, weight: f.3.saturating_sub(i as u32 * 2) })
    }).take(8).collect())
}

/// Anthropic has no feed. Its list for search engines says which posts changed lately, and the head of each says its title, text and day.
fn mapped(xml: &str, now: DateTime<Local>) -> R<Vec<(String, String, String, Option<NaiveDate>, Option<String>)>> {
    if !xml.contains("anthropic.com/news/") { return Err("no posts".into()); } // none in the last days is fine
    Ok(late(xml, now.date_naive()).into_iter().take(8).enumerate().filter_map(|(i, url)| {
        let head = net::page(&format!("anthropic-{i}.html"), &url)?;
        let (title, text, day) = told(&head)?;
        Some((title, url, text, Some(day), net::shown(&head, "https://www.anthropic.com")))
    }).collect())
}
/// The posts that changed in the last five days, the newest first. An old one that was only mended goes out later, by its own day.
fn late(xml: &str, today: NaiveDate) -> Vec<String> {
    let mut all: Vec<(&str, &str)> = xml.split("<url>").skip(1).map(|u| (net::between(u, "<lastmod>", "</lastmod>"), net::between(u, "<loc>", "</loc>")))
        .filter(|(at, url)| url.starts_with("https://www.anthropic.com/news/") && at.get(..10).and_then(|d| d.parse::<NaiveDate>().ok()).is_some_and(|d| (-1..=5).contains(&(today - d).num_days()))).collect();
    all.sort_by(|a, b| b.cmp(a));
    all.into_iter().map(|u| u.1.to_string()).collect()
}
/// What the head of a page says for programs: its title, its text and the day it came out.
fn told(page: &str) -> Option<(String, String, NaiveDate)> {
    let heads = super::feed::heads(page, "meta");
    let of = |name: &str| heads.iter().find(|h| h.contains(&format!("\"{name}\""))).and_then(|h| super::feed::attr(h, "meta", "content")).unwrap_or_default();
    let (title, day) = (plain(&of("og:title"), 200), of("article:published_time").get(..10)?.parse().ok()?);
    (!title.is_empty()).then(|| (title, plain(&of("og:description"), 900), day))
}

// ---- Tools ----

/// Open tools with a feed of their versions. Only Claude may take one of these: a list of fixes is no news by itself.
const TOOLS: [(&str, &str); 4] = [("Ollama", "ollama/ollama"), ("ComfyUI", "comfyanonymous/ComfyUI"), ("Claude Code", "anthropics/claude-code"), ("ROCm", "ROCm/ROCm")];

fn releases(repo: &str) -> R<Vec<super::feed::Entry>> {
    let l = entries(&get(&format!("release-{}.xml", repo.replace('/', "-")), &format!("https://github.com/{repo}/releases.atom"), 6)?);
    if l.is_empty() { Err("no releases".into()) } else { Ok(l) }
}

/// The version in a release's name: "v0.49.3" is 0.49.3. A trial version is none.
fn version(title: &str) -> Option<String> {
    let t = title.to_lowercase();
    if ["rc", "beta", "alpha", "preview", "nightly", "pre-release"].iter().any(|b| t.contains(b)) { return None; }
    let v: String = t.split(|c: char| !(c.is_ascii_digit() || c == '.')).map(|w| w.trim_matches('.')).find(|w| w.contains('.') && w.len() <= 20)?.into();
    Some(v)
}

fn tool(t: &(&str, &str), now: DateTime<Local>) -> R<Vec<Raw>> {
    Ok(releases(t.1)?.into_iter().filter(|e| e.at.is_some_and(|d| now.signed_duration_since(d) < TimeDelta::days(3))).filter_map(|e| {
        let v = version(&e.title)?;
        Some(Raw { id: net::id("a", &e.link), key: format!("{} {v}", t.0), url: e.link.clone(), source: "GitHub".into(), topic: TOPICS[3].into(), title: format!("{} {v} is out", t.0), text: e.text(1500), picture: None, weight: 0 })
    }).take(1).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json as j;

    fn files(l: &[(&str, f64)]) -> Value { j!({ "siblings": l.iter().map(|(n, s)| j!({ "rfilename": n, "size": s * GB })).collect::<Vec<_>>() }) }

    #[test]
    fn the_size_is_that_of_the_best_version_that_fits() {
        let g = files(&[("M-Q8_0.gguf", 32.0), ("M-Q4_K_M.gguf", 18.6), ("M-Q3_K_M.gguf", 12.44), ("M-Q3_K_S.gguf", 10.7), ("M-Q2_K.gguf", 9.0), ("mmproj-F16.gguf", 1.2), ("README.md", 0.0)]);
        assert_eq!(size(&g, None, ""), (Some(12.4), Some(true), vec!["The version of 12.4 GB should fit on a graphics card with 16 GB.".into()]));
        // in parts, and from another repository
        let parts = files(&[("big/M-Q4_K_M-00001-of-00002.gguf", 20.0), ("big/M-Q4_K_M-00002-of-00002.gguf", 9.0), ("big/M-IQ2_M.gguf", 13.0)]);
        let s = size(&files(&[("model.safetensors", 60.0)]), Some(&parts), "");
        assert_eq!((s.0, s.1), (Some(29.0), Some(false)));
        assert!(s.2[0].contains("slow"));
        assert!(size(&files(&[("M-Q4_K_M.gguf", 80.0)]), None, "").2[0].contains("too much"));
    }

    #[test]
    fn another_card_has_another_answer() {
        let (g, big, small) = (files(&[("M-Q8_0.gguf", 20.0), ("M-Q4_K_M.gguf", 6.4)]), Card { gb: 24.0, nvidia: true }, Card { gb: 8.0, nvidia: false });
        assert_eq!((size_on(big, &g, None, "").0, size_on(small, &g, None, "").0), (Some(20.0), Some(6.4)));
        assert!(size_on(small, &g, None, "").2[0].ends_with("with 8 GB."));
        let cuda = files(&[("model.safetensors", 4.0)]);
        assert_eq!((size_on(big, &cuda, None, "You need CUDA 12.").1, size_on(small, &cuda, None, "You need CUDA 12.").1), (Some(true), Some(false)));
        assert_eq!((Card { gb: 16.0, nvidia: false }).fits(), 13.5);
    }

    #[test]
    fn plain_files_are_counted_once() {
        let mut d = files(&[("model.safetensors", 24.0), ("transformer/a-00001-of-00002.safetensors", 6.0), ("transformer/a-00002-of-00002.safetensors", 5.9), ("text_encoder/m.safetensors", 9.0), ("vae/v.safetensors", 0.2), ("vae/v.fp16.safetensors", 0.1)]);
        d["siblings"].as_array_mut().unwrap().push(j!({ "rfilename": "model_index.json", "size": 500 }));
        let s = size(&d, None, "");
        assert_eq!((s.0, s.1), (None, None), "the parts load one after another: no promise");
        assert!(s.2[0].contains("21.1 GB") && s.2[0].contains("11.9 GB"), "{:?}", s.2);
        assert_eq!(size(&files(&[("model.safetensors", 4.0)]), None, "").1, Some(true));
        assert_eq!(size(&files(&[("model.safetensors", 4.0)]), None, "You need CUDA 12.").1, Some(false));
        assert_eq!(size(&files(&[("model.safetensors", 4.0)]), None, "model.to(\"cuda\") if torch.cuda.is_available()").1, Some(true), "an example asks for nothing");
        assert_eq!(size(&files(&[("model-00001-of-00002.safetensors", 4.0), ("model-00002-of-00002.safetensors", 4.0), ("consolidated.safetensors", 8.0)]), None, "").0, Some(8.0));
        assert_eq!(size(&files(&[("consolidated.safetensors", 8.0)]), None, "").0, Some(8.0));
        assert_eq!(size(&files(&[("model.safetensors", 61.0)]), None, "").1, Some(false));
        for none in [j!({}), j!({ "siblings": [] }), j!({ "siblings": [{ "rfilename": "x.gguf" }] }), j!(null)] { assert_eq!(size(&none, None, ""), (None, None, vec![])); }
        for (_, _, l) in [size(&d, None, ""), size(&files(&[("a-Q4_0.gguf", 3.0)]), None, "")] { assert!(!l.concat().contains("run"), "it never says that it runs"); }
    }

    #[test]
    fn only_new_models_of_their_own_are_news() {
        let day = NaiveDate::from_ymd_opt(2026, 12, 22).unwrap();
        let v: Value = serde_json::from_str(include_str!("samples/hf-trending.json")).unwrap();
        assert_eq!(trending(&v, day).iter().map(|f| (f.id.as_str(), f.kind)).collect::<Vec<_>>(), [("sample-lab/Exemplo-30B", "model"), ("sample-lab/Pintura-XL", "make"), ("modelo/Voz-1", "make")]);
        assert!(trending(&j!([{}, null, { "id": "../x", "pipeline_tag": "text-generation", "createdAt": "2026-12-20" }, { "id": "a/b", "pipeline_tag": "text-generation", "createdAt": "é" }]), day).is_empty());
        for bad in ["a", "a/b/c", "a/../b", "a/b?x", "a/ b", "/b", "a/.."] { assert!(!good_id(bad), "{bad}"); }
    }

    #[test]
    fn a_model_page_gives_its_first_sentences() {
        let t = about(include_str!("samples/hf-readme-sample-lab-Exemplo-30B.md"));
        assert_eq!(t, "Exemplo-30B is an open model for code and long texts. It answers in 40 languages and reads up to 256,000 tokens at once. It was trained on public code and on books that are free to use, and it thinks before it answers when you ask it to.");
        for bad in ["", "---", "---\nlicense: mit\n---", "```\nx", "[[[", "![a](b"] { assert_eq!(about(bad), "", "{bad}"); }
        assert_eq!(no_marks("a [b](https://x) ![c](d) `e` **f** [g"), "a b  e f [g");
    }

    #[test]
    fn a_company_post_is_news_for_four_days() {
        let now = "2026-12-22T09:00:00+00:00".parse::<DateTime<chrono::FixedOffset>>().unwrap().with_timezone(&Local);
        let o = feed(&FEEDS[0], now).unwrap();
        assert_eq!(o.iter().map(|r| r.url.as_str()).collect::<Vec<_>>(), ["https://openai.com/index/sample-news"], "an old one and one of another site stay out");
        let a = feed(&FEEDS[1], now).unwrap();
        assert_eq!((a.len(), a[0].title.as_str(), a[0].url.as_str()), (1, "Introducing a sample model", "https://www.anthropic.com/news/sample-model"));
        assert!(a[0].text.starts_with("A made-up text & a second part."));
        assert!(mapped("<html>busy", now).is_err() && mapped("<url><loc>https://www.anthropic.com/news/a</loc><lastmod>2020-01-01</lastmod></url>", now).unwrap().is_empty());
        assert!(late("<url><loc>", now.date_naive()).is_empty() && told("<meta property=\"og:title\" content=\"x\">").is_none() && told("").is_none());
        assert_eq!(late(include_str!("samples/anthropic.xml"), now.date_naive()), ["https://www.anthropic.com/news/sample-model", "https://www.anthropic.com/news/old"], "no page that is no news, and none from long ago");
        for t in &TOOLS { assert!(releases(t.1).is_ok(), "{}", t.0); }
        let t = tool(&TOOLS[1], now).unwrap();
        assert_eq!((t.len(), t[0].title.as_str()), (1, "ComfyUI 0.49.3 is out"));
        for (t, v) in [("v0.49.3", Some("0.49.3")), ("Release v2.1.0 - notes", Some("2.1.0")), ("v0.5.0-rc1", None), ("b7012", None), ("", None), ("7.14.0", Some("7.14.0"))] { assert_eq!(version(t).as_deref(), v, "{t}"); }
    }

    #[test]
    fn a_closed_model_is_in_the_cloud() {
        let c = |source: &str, kind: &str, text: &str| Chosen { raw: Raw { id: "a-1".into(), source: source.into(), text: text.into(), ..Raw::default() }, kind: kind.into(), ..Chosen::default() };
        let story = || super::super::Story { id: "a-1".into(), ..Default::default() };
        let extra = BTreeMap::from([("a-1".to_string(), Extra { kind: "news", ..Extra::default() })]);
        let of = |c: Chosen| finish(vec![story()], &[c], &extra).remove(0);
        assert_eq!((of(c("OpenAI", "model", "A new model.")).cloud, of(c("OpenAI", "model", "An open-weight model.")).cloud, of(c("OpenAI", "news", "x")).cloud), (Some(true), None, None));
        assert_eq!((of(c("Mistral", "model", "x")).kind.as_str(), of(c("Mistral", "", "x")).kind.as_str()), ("model", "news"));
    }
}

/// For fuzz.rs: the news pages.
#[cfg(test)]
pub(super) fn shake(g: &mut crate::fuzz::Gen, t: &str) {
    g.run("told", || drop(told(t)));
    g.run("about", || drop(about(t)));
    g.run("version", || drop(version(t)));
}
