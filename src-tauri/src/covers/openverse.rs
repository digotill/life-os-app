//! Pictures of Openverse, the open index of free pictures that WordPress keeps: for the user's own words in the picture picker, and for a dish.
//! It has an address for programs that needs no key and no account. Each picture has a licence that lets anybody use it, and its name
//! goes with it: who made it and which licence. Without a key it takes few questions a day, so it is asked only when the user looks.

use super::find::{fits, get, no_list, size, text, Hit, R};
use crate::foryou::clean;
use serde_json::Value;
use std::collections::HashSet;
use std::sync::{LazyLock, Mutex};

const API: &str = "https://api.openverse.org/v1/images/";

/// The servers its pictures lie on, from the answers since the start: Flickr, museums and more. They are told that Life OS asks, as
/// Flickr turns a program away that calls itself a browser.
static HOSTS: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(Mutex::default);
fn host(url: &str) -> &str { url.split(['/', '?', '#']).next().unwrap_or("") }
/// Whether Openverse named a picture on this server. `url` without its `https://`.
pub(super) fn gave(url: &str) -> bool { HOSTS.lock().unwrap_or_else(|e| e.into_inner()).contains(host(url)) }

/// Not for the title of a film or a game: nobody gave its poster away.
pub(super) fn words_of(words: &str, kind: &str, wide: bool) -> R<Vec<Hit>> {
    if !["", "recipe", "place"].contains(&kind) { return Ok(vec![]); }
    let v = get("Openverse", 1100, API, &[("q", words), ("page_size", "20"), ("mature", "false"), ("aspect_ratio", if wide { "wide" } else { "tall" })])?;
    Ok(hits(&v)?.into_iter().filter(|h| fits(h, wide)).collect())
}
fn hits(v: &Value) -> R<Vec<Hit>> {
    let Some(list) = v["results"].as_array() else {
        return Err(if v["detail"].as_str().is_some_and(|d| d.contains("throttled")) { "Openverse takes no more questions for now. Try again later.".into() } else { no_list("Openverse") });
    };
    Ok(list.iter().filter(|p| p["mature"] != true).filter_map(|p| {
        let (id, full) = (p["id"].as_str().filter(|i| i.len() == 36 && i.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-'))?, text(&p["url"]));
        let server = host(full.strip_prefix("https://")?).to_string();
        let licence = match p["license"].as_str()? { "cc0" => "CC0".into(), "pdm" => "no copyright".into(), l => format!("CC {} {}", l.to_uppercase(), p["license_version"].as_str().unwrap_or("")) };
        let (name, by) = (clean(p["title"].as_str().unwrap_or(""), 80), clean(p["creator"].as_str().unwrap_or(""), 60));
        let title = [if name.is_empty() { "Picture".into() } else { name }, if by.is_empty() { by } else { format!("by {by}") }, licence.trim().into()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ");
        HOSTS.lock().unwrap_or_else(|e| e.into_inner()).insert(server);
        Some(Hit { small: format!("{API}{id}/thumb/"), full, title, site: "openverse.org".into(), w: size(&p["width"]), h: size(&p["height"]), sure: false })
    }).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn openverse_says_who_made_a_picture_and_its_licence() {
        let one = |id: &str, url: &str, by: Value, licence: &str, mature: bool| json!({ "id": id, "title": "Red tulips", "creator": by, "license": licence, "license_version": "2.0", "url": url, "width": 1600, "height": 900, "mature": mature });
        let id = "0123abcd-0000-4000-8000-00000000abcd";
        let v = json!({ "result_count": 5, "results": [one(id, "https://live.example/a.jpg", json!("Ana"), "by-sa", false), one(id, "https://live.example/b.jpg", Value::Null, "cc0", false),
            one(id, "http://live.example/c.jpg", json!("x"), "by", false), one("../../x", "https://live.example/d.jpg", json!("x"), "by", false), one(id, "https://live.example/e.jpg", json!("x"), "by", true)] });
        let h = hits(&v).unwrap();
        assert_eq!(h.iter().map(|h| h.title.as_str()).collect::<Vec<_>>(), ["Red tulips, by Ana, CC BY-SA 2.0", "Red tulips, CC0"], "no open line, no odd number and nothing for grown-ups");
        assert_eq!((h[0].small.as_str(), h[0].full.as_str(), h[0].w), ("https://api.openverse.org/v1/images/0123abcd-0000-4000-8000-00000000abcd/thumb/", "https://live.example/a.jpg", 1600));
        assert!(gave("live.example/other.jpg") && !gave("live.example.evil/a.jpg") && !gave("shop.example/a.jpg"), "its servers hear the app's own name, others do not");
        assert!(hits(&json!({ "detail": "Request was throttled. Expected available in 9 seconds." })).unwrap_err().contains("no more questions"));
        assert!(hits(&json!({})).is_err() && words_of("Arrival", "movie", true).unwrap().is_empty());
    }
}
