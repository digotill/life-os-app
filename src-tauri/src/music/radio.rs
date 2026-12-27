//! Web radio: the open list of Radio Browser, asked only when the owner looks for a station. No key, no account.
//! What comes back is data: short plain text and one https address each. No picture of a station is fetched.

use super::R;
use crate::updates::net::{get_as, json, link_with_port, plain, with};
use serde::Serialize;
use serde_json::Value;

/// The list is on several computers under names of their own, and one may be away.
const PLACES: &[&str] = &["all.api", "de1.api", "de2.api", "fi1.api"];
const MOST: usize = 30;

#[derive(Serialize, Debug, PartialEq, Clone)]
pub struct Found { pub name: String, pub url: String, pub country: String, pub kind: String, /** thousand bits a second, 0 when not known */ pub rate: u64 }
/// `mute` stations fit too, but cannot play here: no https, or a kind of sound the window does not know.
#[derive(Serialize, Debug, PartialEq, Default)]
pub struct Stations { pub list: Vec<Found>, pub mute: usize }

fn sound(s: &Value) -> Option<String> {
    let list = |u: &str| { let p = u.split(['?', '#']).next().unwrap_or_default().to_ascii_lowercase(); [".m3u8", ".m3u", ".pls", ".asx", ".xspf"].iter().any(|x| p.ends_with(x)) };
    if s["hls"].as_u64() == Some(1) || s["codec"].as_str().is_some_and(|c| c.eq_ignore_ascii_case("WMA")) { return None; }
    ["url_resolved", "url"].iter().filter_map(|k| link_with_port(s[*k].as_str()?)).find(|u| !list(u))
}

fn read(answer: &Value) -> Stations {
    let mut out = Stations::default();
    for s in answer.as_array().into_iter().flatten() {
        let word = |k: &str, n: usize| plain(s[k].as_str().unwrap_or_default(), n);
        let name = word("name", 80);
        if name.is_empty() || s["lastcheckok"].as_u64() == Some(0) { continue; }
        let Some(url) = sound(s) else { out.mute += 1; continue };
        if out.list.len() == MOST || out.list.iter().any(|f| f.url == url) { continue; }
        let kind = word("tags", 200).split(',').map(str::trim).filter(|t| !t.is_empty()).take(3).collect::<Vec<_>>().join(", ");
        out.list.push(Found { name, url, country: word("country", 60), kind: plain(&kind, 60), rate: s["bitrate"].as_u64().filter(|n| *n < 2000).unwrap_or(0) });
    }
    out
}

/// `by` is "name", "country" or "kind".
#[tauri::command(async)]
pub fn music_radio_find(text: String, by: String) -> R<Stations> {
    let word = match by.as_str() { "name" => "name", "country" => "country", "kind" => "tag", _ => return Err("Unknown choice".into()) };
    let text = plain(&text, 80);
    if text.chars().count() < 2 { return Err("Write 2 letters or more.".into()); }
    let text = if word == "tag" { text.to_lowercase() } else { text };
    let ask = |p: &&str| get_as("LifeOSDesktop", "music-radio.json", &with(&format!("https://{p}.radio-browser.info/json/stations/search"), &[(word, &text), ("hidebroken", "true"), ("order", "clickcount"), ("reverse", "true"), ("limit", "80")]), 2);
    let start = std::time::Instant::now();
    PLACES.iter().take_while(|_| start.elapsed().as_secs() < 15).find_map(|p| json(&ask(p).ok()?).ok()).map(|v| read(&v)).ok_or_else(|| "The list of stations did not answer. Try again.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stations_become_short_plain_lines() {
        let v = serde_json::json!([
            { "name": " Harbour <b>FM</b> ·\u{202e} live\n", "url": "http://x.example/a.pls", "url_resolved": "https://s.example.org/live", "country": "Portugal", "tags": "jazz,soul,,night,more", "bitrate": 128, "lastcheckok": 1, "hls": 0, "favicon": "https://evil.example/x.png" },
            { "name": "With a port", "url": "https://s.example.org:8443/a", "url_resolved": "", "tags": "" },
            { "name": "Twice", "url_resolved": "https://s.example.org/live" },
            { "name": "No lock", "url": "http://x.example/a", "url_resolved": "http://x.example/a" },
            { "name": "Parts", "url_resolved": "https://x.example/a.m3u8?x=1" },
            { "name": "Parts too", "url_resolved": "https://x.example/b", "hls": 1 },
            { "name": "Home", "url_resolved": "https://192.168.1.1/a" },
            { "name": "", "url_resolved": "https://x.example/c" },
            { "name": "Down", "url_resolved": "https://x.example/d", "lastcheckok": 0 },
            3, null
        ]);
        let s = read(&v);
        assert_eq!(s.list, [
            Found { name: "Harbour FM - live".into(), url: "https://s.example.org/live".into(), country: "Portugal".into(), kind: "jazz, soul, night".into(), rate: 128 },
            Found { name: "With a port".into(), url: "https://s.example.org:8443/a".into(), country: String::new(), kind: String::new(), rate: 0 },
        ]);
        assert_eq!(s.mute, 4);
        for odd in [serde_json::json!({}), serde_json::json!("x"), Value::Null] { assert_eq!(read(&odd), Stations::default()); }
        assert_eq!(read(&Value::Array((0..90).map(|i| serde_json::json!({ "name": "S", "url": format!("https://s.example.org/{i}") })).collect())).list.len(), MOST);
    }

    #[test]
    fn a_wrong_question_is_not_sent() {
        assert!(music_radio_find("a".into(), "name".into()).is_err() && music_radio_find("jazz".into(), "url".into()).is_err());
    }
}
