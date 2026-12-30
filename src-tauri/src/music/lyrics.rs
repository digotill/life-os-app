//! The words of a song (Music > Lyrics), from LRCLIB, a free and open library that needs no account. It is asked for a song once, and only
//! hears the song's title and artist. What it answers is kept on this PC, under a name that does not say the song.

use super::{home, R};
use crate::updates::net;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{fs, path::{Path, PathBuf}, time::{SystemTime, UNIX_EPOCH}};

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
pub struct Word { pub at: f64, pub text: String }
/// Times in seconds. `end` is 0 when nobody wrote it down, and `words` is empty when only the line has a time.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
pub struct Line { pub at: f64, pub end: f64, pub text: String, pub words: Vec<Word> }
/// `quiet`: a song without singing. `plain`: the words without times, when there are no others.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Lyrics { pub id: u64, pub found: bool, pub quiet: bool, pub plain: String, pub lines: Vec<Line> }
/// `not`: the ones that were wrong. `at`: when it was asked, in seconds since 1970.
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Kept { at: u64, not: Vec<u64>, lyrics: Lyrics }

/// A song that has no words there may have some a week later.
const AGAIN: u64 = 7 * 24 * 3600;
const LINES: usize = 600;

// ---- The song ----

/// Small letters and figures only, so two ways to write a title are one.
fn norm(s: &str) -> String { s.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect() }

/// A title without what a video or a shop adds: "(Official Video)", "[4K]", "- Remastered 2011", "(feat. Ana)".
fn bare(title: &str) -> String {
    // Whole words: "Birthday" has an "hd" in it, and "Left Behind" an "ft ".
    let words = |s: &str| s.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(String::from).collect::<Vec<_>>();
    let adds = |w: &String| ["official", "video", "audio", "lyric", "lyrics", "feat", "ft", "4k", "hd", "hq", "explicit", "version"].contains(&w.as_str()) || w.starts_with("remaster") || w.starts_with("visuali");
    let extra = |s: &str| words(s).iter().any(adds) || s.to_lowercase().contains("from \"");
    // After a dash the song itself may stand: "Lana Del Rey - Video Games". What is added ends with such a word, or begins with one that no song does.
    let tail = |s: &str| {
        let w = words(s);
        let end = w.iter().rfind(|w| !w.bytes().all(|b| b.is_ascii_digit()));
        end.is_some_and(adds) || w.first().is_some_and(|w| ["official", "feat", "ft"].contains(&w.as_str()) || w.starts_with("remaster")) || s.to_lowercase().starts_with("from \"")
    };
    let mut out = String::new();
    let mut rest = title;
    while let Some(i) = rest.find(['(', '[']) {
        let close = if rest[i..].starts_with('(') { ')' } else { ']' };
        let Some(j) = rest[i..].find(close).map(|j| i + j) else { break };
        out.push_str(&rest[..i]);
        if !extra(&rest[i + 1..j]) { out.push_str(&rest[i..=j]); }
        rest = &rest[j + 1..];
    }
    out.push_str(rest);
    if let Some((a, b)) = out.rsplit_once(" - ") && tail(b) { out = a.into(); }
    if let Some((a, b)) = out.split_once(" | ") && extra(b) { out = a.into(); }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}
fn singer(artist: &str) -> String {
    let a = artist.trim().trim_end_matches(" - Topic").trim_end_matches("VEVO").trim();
    a.split([',', ';']).next().unwrap_or(a).trim().into()
}

/// What to ask, best first. A video is often called "Artist - Title", and its artist is the name of a channel.
fn asks(title: &str, artist: &str) -> Vec<(String, String)> {
    let (t, a) = (bare(title), singer(artist));
    let mut out = vec![];
    if let Some((left, right)) = t.split_once(" - ").or_else(|| t.split_once(" – ")) { out.push((right.trim().to_string(), left.trim().to_string())); }
    if !a.is_empty() { out.push((t, a)); }
    out.retain(|(t, a)| !norm(t).is_empty() && !norm(a).is_empty());
    out
}

// ---- The answer ----

/// "[01:02.34] Words" is 62.34 and the words. A line may have more than one time.
fn lrc(t: &str) -> Vec<Line> {
    let mut out = vec![];
    for l in t.lines().take(LINES) {
        let (mut rest, mut at) = (l.trim(), vec![]);
        while let Some((stamp, more)) = rest.strip_prefix('[').and_then(|r| r.split_once(']')) {
            let Some(s) = stamp.split_once(':').and_then(|(m, s)| Some(m.trim().parse::<u32>().ok()? as f64 * 60.0 + s.trim().parse::<f64>().ok().filter(|s| (0.0..60.0).contains(s))?)) else { break };
            at.push(s);
            rest = more.trim_start();
        }
        let text = net::plain(rest, 300);
        out.extend(at.into_iter().take(LINES).map(|at| Line { at, text: text.clone(), ..Default::default() }));
    }
    out.sort_by(|a, b| a.at.total_cmp(&b.at));
    out.truncate(LINES);
    out
}

/// A value of the file: 'It''s ', "a \"b\"" or plain letters. None for one that goes on over more lines.
fn said(v: &str) -> Option<String> {
    let v = v.trim();
    if let Some(s) = v.strip_prefix('\'') { return Some(s.strip_suffix('\'')?.replace("''", "'")); }
    if v.starts_with('"') { return serde_json::from_str(v).ok(); }
    (!v.starts_with(['|', '>'])).then(|| v.into())
}
/// The times of each word, from LRCLIB's own small file. Only the shape that it writes is read. None: anything else, and then the plain times do.
fn worded(t: &str) -> Option<Vec<Line>> {
    let mut out: Vec<Line> = vec![];
    let (mut inside, mut base) = (false, None);
    for l in t.lines() {
        if !l.starts_with([' ', '-']) { if inside { break; } inside = l.trim_end() == "lines:"; continue; }
        if !inside { continue; }
        let deep = l.len() - l.trim_start().len();
        let (item, body) = match l.trim_start().strip_prefix("- ") { Some(b) => (true, b), None => (false, l.trim_start()) };
        let (key, v) = body.split_once(':')?;
        let base = *base.get_or_insert(deep); // how far the lines stand in: some files have 0, some 2
        let word = if item { deep > base } else { deep > base + 2 };
        let secs = || v.trim().parse::<f64>().ok().map(|n| n / 1000.0);
        match (key, item) {
            ("text", true) if !word => out.push(Line { text: net::plain(&said(v)?, 300), ..Default::default() }),
            ("text", true) => out.last_mut()?.words.push(Word { text: net::plain(&said(v)?, 80), at: -1.0 }),
            ("start_ms", _) if word => out.last_mut()?.words.last_mut()?.at = secs()?,
            ("start_ms", _) => out.last_mut()?.at = secs()?,
            ("end_ms", _) if !word => out.last_mut()?.end = secs().unwrap_or(0.0),
            _ => {}
        }
        if out.len() > LINES { return None; }
    }
    // Times that go back, or words that are not those of the line, are worth nothing.
    let same = |l: &Line| norm(&l.words.iter().map(|w| w.text.as_str()).collect::<String>()) == norm(&l.text);
    for l in &mut out { if !same(l) || l.words.iter().any(|w| w.at < 0.0) || !l.words.windows(2).all(|w| w[0].at <= w[1].at) { l.words.clear(); } }
    (out.iter().any(|l| !l.text.is_empty()) && out.windows(2).all(|w| w[0].at <= w[1].at)).then_some(out)
}

/// The best one of a list of answers for a song of `len` seconds, 0 when that is not known.
fn best(list: &Value, title: &str, artist: &str, len: f64, not: &[u64]) -> Option<Lyrics> {
    let norm = |s: &str| crate::ask::folded(&norm(s)); // "Aguas De Março" is "Águas de Março": the library is asked that way too
    let like = |a: &str, b: &str| { let (a, b) = (norm(a), norm(b)); !a.is_empty() && !b.is_empty() && (a.contains(&b) || b.contains(&a)) };
    let str = |v: &Value, k: &str| v[k].as_str().unwrap_or_default().to_string();
    list.as_array()?.iter().filter_map(|v| {
        let id = v["id"].as_u64()?;
        if not.contains(&id) || !like(&bare(&str(v, "trackName")), title) || !like(&str(v, "artistName"), artist) { return None; }
        let off = if len > 0.0 { (v["duration"].as_f64().unwrap_or(0.0) - len).abs() } else { 0.0 };
        let (timed, quiet) = (!str(v, "syncedLyrics").is_empty(), v["instrumental"].as_bool() == Some(true));
        if !timed && !quiet && str(v, "plainLyrics").is_empty() { return None; }
        // The times of another recording are wrong for this one. A few seconds can be a longer beginning.
        let fits = off <= 12.0;
        let score = if timed && fits { 100.0 - off * 6.0 + if v["hasWordSync"].as_bool() == Some(true) && off <= 3.0 { 12.0 } else { 0.0 } } else if quiet && off <= 4.0 { 20.0 } else if quiet { return None } else { 10.0 };
        Some((score + if norm(&bare(&str(v, "trackName"))) == norm(title) { 8.0 } else { 0.0 }, fits, id, quiet && !timed, v))
    }).max_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, fits, id, quiet, v)| {
        let timed = if fits { v["lyricsfile"].as_str().filter(|_| v["hasWordSync"].as_bool() == Some(true)).and_then(worded).unwrap_or_else(|| lrc(&str(v, "syncedLyrics"))) } else { vec![] };
        let words = str(v, "plainLyrics");
        let plain = if timed.is_empty() { words.lines().take(LINES).map(|l| net::plain(l, 300)).collect::<Vec<_>>().join("\n") } else { String::new() };
        Lyrics { id, found: true, quiet, plain, lines: timed }
    })
}

fn ask(title: &str, artist: &str, len: f64, not: &[u64]) -> R<Lyrics> {
    let mut found: Option<Lyrics> = None;
    for (t, a) in asks(title, artist) {
        let said = net::get("lyrics.json", &net::with("https://lrclib.net/api/search", &[("track_name", &t), ("artist_name", &a)]), 6).map_err(|_| "No words came. Is there internet?")?;
        let new = best(&net::json(&said)?, &t, &a, len, not);
        if let Some(l) = new { if !l.lines.is_empty() { return Ok(l); } found = found.or(Some(l)); }
    }
    Ok(found.unwrap_or_default())
}

fn dir() -> PathBuf { home().join("lyrics") }
fn place(dir: &Path, title: &str, artist: &str, len: f64) -> PathBuf { dir.join(format!("{}.json", net::id("song", &format!("{}|{}|{}", norm(title), norm(artist), (len / 10.0).round())))) }

/// The words of a song. `other`: the ones that came are wrong, so the next best ones, for good.
#[tauri::command(async)]
pub fn music_lyrics(title: String, artist: String, len: f64, other: bool) -> R<Lyrics> {
    let f = place(&dir(), &title, &artist, len);
    let mut kept: Kept = fs::read_to_string(&f).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    if !other && kept.at > 0 && (kept.lyrics.found || now.saturating_sub(kept.at) < AGAIN) { return Ok(kept.lyrics); }
    if other && kept.lyrics.found { kept.not.push(kept.lyrics.id); }
    let mut lyrics = ask(&title, &artist, len, &kept.not)?;
    // After the last one the first comes again.
    if other && !lyrics.found && !kept.not.is_empty() { kept.not.clear(); lyrics = ask(&title, &artist, len, &[])?; }
    kept.at = now;
    kept.lyrics = lyrics.clone();
    let _ = fs::create_dir_all(dir()).and_then(|()| fs::write(&f, serde_json::to_string(&kept).unwrap_or_default()));
    Ok(lyrics)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_is_asked_without_what_a_video_adds() {
        for (t, want) in [("Low Tide (Official Video)", "Low Tide"), ("Low Tide [4K] (feat. Ana)", "Low Tide"), ("Low Tide - Remastered 2011", "Low Tide"), ("Low Tide (Part 2)", "Low Tide (Part 2)"), ("Low (Tide", "Low (Tide"), ("Ana - Video Games (Official Video)", "Ana - Video Games"), ("Ana - Happy Birthday", "Ana - Happy Birthday"), ("Left (Left Behind)", "Left (Left Behind)"), ("Low Tide - 2011 Remaster", "Low Tide"), ("Low Tide - Official Video HD", "Low Tide"), ("Low Tide - From \"The Pier\"", "Low Tide"), ("Maré - Alta", "Maré - Alta"), ("", "")] { assert_eq!(bare(t), want, "{t}"); }
        assert_eq!((singer("The Small Hours - Topic"), singer("AnaVEVO"), singer("Ana, Rui")), ("The Small Hours".into(), "Ana".into(), "Ana".into()));
        assert_eq!(asks("Ana - Low Tide (Lyrics)", "Some Channel"), [("Low Tide".to_string(), "Ana".to_string()), ("Ana - Low Tide".into(), "Some Channel".into())]);
        assert!(asks("Low Tide", "").is_empty() && asks("!!", "??").is_empty());
    }

    #[test]
    fn the_times_of_lines_are_read() {
        let l = lrc("[ar: Ana]\n[00:01.50] One & two\r\n[00:03.00]\n[01:10.2][00:05] Again\n[xx] no\nnothing\n");
        assert_eq!(l.iter().map(|l| (l.at, l.text.as_str())).collect::<Vec<_>>(), [(1.5, "One & two"), (3.0, ""), (5.0, "Again"), (70.2, "Again")]);
        assert_eq!(lrc(&("[00:01]".repeat(5000) + "la")).len(), LINES, "anybody can write there: one line with thousands of times");
        assert!(lrc("").is_empty() && lrc("[é:é] x\n[00:99.0] y").is_empty());
    }

    const FILE: &str = "version: '1.0'\nmetadata:\n  title: Low Tide\nlines:\n- text: It's a low tide\n  start_ms: 0\n  end_ms: 2000\n  words:\n  - text: 'It''s '\n    start_ms: 0\n  - text: \"a \"\n    start_ms: 300\n  - text: 'low '\n    start_ms: 700\n  - text: tide\n    start_ms: 1200\n- text: ''\n  start_ms: 2100\n- text: Go home\n  start_ms: 3000\n  words:\n  - text: Stay\n    start_ms: 3000\nplain: |-\n  It's a low tide\n  - text: x\n";

    #[test]
    fn the_times_of_words_are_read_and_wrong_ones_left_out() {
        let l = worded(FILE).unwrap();
        assert_eq!(l.len(), 3);
        assert_eq!(l[0].words.iter().map(|w| (w.at, w.text.as_str())).collect::<Vec<_>>(), [(0.0, "It's"), (0.3, "a"), (0.7, "low"), (1.2, "tide")]);
        assert_eq!((l[0].end, l[1].text.as_str(), l[2].at, l[2].words.len()), (2.0, "", 3.0, 0));
        for bad in ["", "lines:\n", "lines:\n- text: |-\n", "lines:\n- text: a\n  start_ms: 5\n- text: b\n  start_ms: 2\n", "lines:\n  nonsense\n"] { assert!(worded(bad).is_none(), "{bad}"); }
    }

    #[test]
    fn the_answer_that_fits_the_length_is_taken() {
        let v = |id: u64, title: &str, len: f64, timed: bool, plain: &str| serde_json::json!({ "id": id, "trackName": title, "artistName": "The Small Hours", "duration": len, "instrumental": false, "hasWordSync": false, "plainLyrics": plain, "syncedLyrics": if timed { serde_json::json!("[00:01.00] Hey") } else { Value::Null } });
        let all = Value::Array(vec![v(1, "Orbit", 200.0, true, "Hey"), v(2, "Orbit", 181.0, true, "Hey"), v(3, "Orbit", 180.0, false, "Hey"), v(4, "Another", 180.0, true, "Hey"), v(5, "Orbit", 180.0, false, "")]);
        let take = |len, not: &[u64]| best(&all, "Orbit", "Small Hours", len, not);
        assert_eq!(take(180.0, &[]).unwrap().id, 2);
        let plain = take(180.0, &[2]).unwrap();
        assert_eq!((plain.found, plain.lines.len(), plain.plain.as_str()), (true, 0, "Hey"), "the times of a song 20 s longer are wrong");
        assert_eq!(take(180.0, &[1, 2, 3]), None);
        assert!(best(&all, "Orbit", "Somebody else", 180.0, &[]).is_none() && best(&Value::Null, "Orbit", "x", 0.0, &[]).is_none());
        let said = Value::Array(vec![v(6, "Aguas De Março", 186.0, true, "Hey")]);
        assert_eq!(best(&said, "Águas de Marco", "The Small Hours", 186.0, &[]).unwrap().id, 6);
        assert_ne!(place(Path::new(""), "Orbit", "a", 180.0), place(Path::new(""), "Orbit", "a", 260.0));
    }
}

/// For fuzz.rs.
#[cfg(test)]
pub(super) fn shake(t: &str, w: &str) {
    bare(w); singer(w); asks(w, w); lrc(t); lrc(&format!("[{w}]{w}")); worded(t); said(w);
}
