//! Covers for the owner's own albums whose songs hold none: MusicBrainz knows the album, the Cover Art Archive has its picture. Both are
//! free and need no account. They hear the name of the album and its artist, nothing else, once a second at most.
//! A picture is kept with the other covers, as `media\covers\album-<artist>-<album>.<ext>`. One that is there is never replaced, and
//! a name in `off.md` never gets one.

use super::{home, songs::{Album, MANY, OTHER}, R};
use crate::covers;
use crate::updates::net::{self, norm};
use serde_json::Value;
use std::{collections::BTreeMap, path::{Path, PathBuf}, sync::Mutex, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};

/// An album that nobody has a picture of may have one a month later.
const AGAIN: u64 = 30 * 24 * 3600;
/// After an answer such as "busy" they get their rest.
const REST: Duration = Duration::from_secs(600);
type Tried = BTreeMap<String, u64>;

fn file() -> PathBuf { home().join("sleeves.json") }
fn tried(f: &Path) -> Tried { std::fs::read_to_string(f).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default() }
fn now() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs()) }

/// The name of its picture. "album-" keeps it apart from a film of the same name.
fn slug(a: &Album) -> String { crate::foryou::slug(&format!("album {} {}", a.by, a.name)) }
/// Only an album with a name and an artist can be told from another one.
fn known(a: &Album) -> bool { a.name != OTHER && !a.by.is_empty() && !norm(&a.name).is_empty() }

/// Gives each album without a picture the one that was found, and says which ones to look for.
pub fn fill(albums: &mut [Album]) -> Vec<(String, String, String)> { fill_in(albums, &covers::dir(), &tried(&file()), now()) }
fn fill_in(albums: &mut [Album], dir: &Path, tried: &Tried, now: u64) -> Vec<(String, String, String)> {
    let mut have = None; // the folder is read once, and only when an album needs it
    let mut out = vec![];
    for a in albums.iter_mut().filter(|a| a.cover.is_empty() && known(a)) {
        let s = slug(a);
        match have.get_or_insert_with(|| covers::scan(dir)).get(&s) {
            Some(art) if !art.poster.is_empty() => { a.cover = art.poster.clone(); a.web = s; }
            Some(art) if art.off => {}
            _ if tried.get(&s).is_some_and(|t| (*t..t + AGAIN).contains(&now)) => {}
            _ => out.push((s, a.by.clone(), a.name.clone())),
        }
    }
    out
}

/// Looks for these pictures, one after another, one run at a time. `found` is called when some came.
pub fn look(want: Vec<(String, String, String)>, found: impl Fn() + Send + 'static) {
    static ONE: Mutex<Option<Instant>> = Mutex::new(None); // when they last did not answer
    if want.is_empty() { return; }
    std::thread::spawn(move || {
        let Ok(mut rest) = ONE.try_lock() else { return };
        if rest.is_some_and(|t| t.elapsed() < REST) || (net::fake().is_none() && !crate::code::online()) { return; }
        let (mut done, mut n) = (tried(&file()), 0);
        for (slug, by, name) in want {
            match one(&by, &name) {
                Ok(Some(b)) if covers::keep_new(&slug, &b).unwrap_or(false) => { n += 1; if n == 1 || n % 10 == 0 { found(); } }
                Ok(_) => { done.insert(slug, now()); let _ = std::fs::create_dir_all(home()); let _ = crate::notes::write_atomic(&file(), &serde_json::to_string(&done).unwrap_or_default()); }
                Err(_) => { *rest = Some(Instant::now()); break; }
            }
        }
        if n > 1 { found(); }
    });
}

/// The picture of one album. `None`: they answered, and nobody has it.
fn one(by: &str, name: &str) -> R<Option<Vec<u8>>> {
    let by = if by == MANY { "Various Artists" } else { by };
    let url = net::with("https://musicbrainz.org/ws/2/release-group/", &[("query", &question(by, name)), ("fmt", "json"), ("limit", "8")]);
    let mut answer = Err(String::new());
    for wait in [1100, 4000, 8000] { // it often says "busy" once
        if net::fake().is_none() { std::thread::sleep(Duration::from_millis(wait)); }
        answer = net::get("musicbrainz.json", &url, 4).and_then(|t| net::json(&t));
        if answer.is_ok() || net::fake().is_some() { break; }
    }
    // The picture goes over the same way as every other cover. An album without one is a 404, so the next of the same name is asked.
    for id in pick(&answer?, by, name) {
        if let Some(b) = net::bytes("sleeve.jpg", &format!("https://coverartarchive.org/release-group/{id}/front-500"))? { return Ok(Some(b)); }
    }
    Ok(None)
}

fn question(by: &str, name: &str) -> String {
    let q = |s: &str| s.replace(['"', '\\'], " ");
    format!("releasegroup:\"{}\" AND artist:\"{}\"", q(bare(name)), q(by))
}
/// "Night Bus (Deluxe Edition)" is the album "Night Bus". A name that is all in brackets stays.
fn bare(name: &str) -> &str {
    match name.split_once(['(', '[']) { Some((a, _)) if !a.trim().is_empty() => a.trim(), _ => name.trim() }
}

/// The ids of the albums with exactly this name and this artist, at most three. A wrong cover is worse than none.
fn pick(v: &Value, by: &str, name: &str) -> Vec<String> {
    let same = |a: &str, b: &str| norm(a) == norm(b);
    v["release-groups"].as_array().into_iter().flatten().filter(|g| {
        let title = g["title"].as_str().unwrap_or("");
        let artists: Vec<&str> = g["artist-credit"].as_array().into_iter().flatten().filter_map(|c| c["name"].as_str()).collect();
        (same(title, name) || same(title, bare(name))) && (artists.iter().any(|a| same(a, by)) || same(&artists.concat(), by))
    }).filter_map(|g| g["id"].as_str()).filter(|id| id.len() == 36 && id.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-')).take(3).map(String::from).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn album(name: &str, by: &str, cover: &str) -> Album { Album { id: String::new(), name: name.into(), by: by.into(), cover: cover.into(), web: String::new(), songs: vec![] } }

    #[test]
    fn only_the_album_itself_gives_its_cover() {
        let v: Value = serde_json::from_str(include_str!("../updates/samples/musicbrainz.json")).unwrap();
        assert_eq!(pick(&v, "Kilo Harbour", "Night Bus (Deluxe Edition)"), ["11111111-1111-1111-1111-111111111111", "44444444-4444-4444-4444-444444444444"]);
        assert!(pick(&v, "Somebody Else", "Night Bus").is_empty() && pick(&v, "Kilo Harbour", "Night").is_empty());
        assert_eq!(question("A \"B\"", "Night Bus [Live]"), "releasegroup:\"Night Bus\" AND artist:\"A  B \"");
        assert_eq!(bare("(What's the Story)"), "(What's the Story)");
        assert!(one("Kilo Harbour", "Night Bus").unwrap().is_some() && one("Kilo Harbour", "Gone").unwrap().is_none());
    }

    #[test]
    fn a_picture_of_its_own_wins_and_one_he_took_off_stays_off() {
        let dir = std::env::temp_dir().join(format!("lifeos-sleeves-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("album-kilo-harbour-night-bus.jpg"), b"x").unwrap();
        std::fs::write(dir.join("off.md"), "- album-ana-winter\n").unwrap();
        let mut all = vec![album("Night Bus", "Kilo Harbour", ""), album("Night Bus", "Kilo Harbour", "own.jpg"), album("Winter", "Ana", ""), album("New", "Ana", ""), album("Asked", "Ana", ""), album("Loose", "", ""), album(OTHER, "", "")];
        let want = fill_in(&mut all, &dir, &Tried::from([("album-ana-asked".into(), 1000)]), 2000);
        assert!(all[0].cover.ends_with("album-kilo-harbour-night-bus.jpg") && all[0].web == "album-kilo-harbour-night-bus");
        assert!(all[1].cover == "own.jpg" && all[1].web.is_empty() && all[2].cover.is_empty());
        assert_eq!(want.iter().map(|w| w.0.as_str()).collect::<Vec<_>>(), ["album-ana-new"]);
        assert_eq!(fill_in(&mut all[4..5], &dir, &Tried::from([("album-ana-asked".into(), 1000)]), 1000 + AGAIN).len(), 1, "a month later it is asked again");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
