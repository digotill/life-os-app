//! Songs that fit a playlist, found by Claude (`online.rs`). Its name and the titles and artists of up to 60 of its songs go there,
//! nothing else: no file, no folder, and not what else the owner has.
//! What was found stays on this PC, `%LOCALAPPDATA%\LifeOSDesktop\music\ideas\<playlist>.json`, so a playlist asks by itself only the first
//! time, and again when a week went by and it has other songs.

use super::playlists::{one, Playlist, Track};
use super::{home, R};
use crate::claude::Kind;
use crate::online::Look;
use crate::updates::net::norm;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone, Default)]
#[serde(default)]
pub struct Idea { pub title: String, pub artist: String, pub why: String }
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
struct Kept { at: u64, songs: Vec<String>, items: Vec<Idea> }
#[derive(Serialize, Debug, PartialEq)]
pub struct Ideas { items: Vec<Idea>, /** the page asks for new ones by itself */ due: bool }

/// A playlist with fewer songs says too little.
const LEAST: usize = 3;
const EACH: usize = 6;
/// So many found ones are kept, and not found again.
const KEEP: usize = 60;
const SENT: usize = 60;
const WEEK: u64 = 7 * 86400;

const RULES: &str = "You find songs for a playlist of the person. You get its name, songs that are in it, and songs that were suggested before.\n\
Suggest real songs that fit it in mood, sound and time, by different artists. Mix a few well known ones with some that the person may not know.\n\
Never suggest a song that is in the playlist or was suggested before, also not in another version.\n\
Use the web only to check that a song is real and by that artist. Never put the name of the playlist into a search.\n\
title is only the name of the song. artist is the main artist. why is at most ten words on what makes it fit, about the music.\n\
Leave note empty.";

/// One question for each playlist at a time.
static ASKING: LazyLock<Mutex<HashMap<String, Arc<Mutex<()>>>>> = LazyLock::new(Mutex::default);

fn key(title: &str, artist: &str) -> String { format!("{}|{}", norm(title), norm(artist)) }
fn keys(songs: &[Track]) -> Vec<String> { songs.iter().map(|s| key(&s.title, &s.artist)).collect() }

/// What was found for this playlist. A new one with the name of an old one starts with nothing.
fn kept(f: &Path, songs: &[String]) -> Kept {
    let k: Kept = std::fs::read_to_string(f).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let now: HashSet<&String> = songs.iter().collect();
    if k.songs.iter().filter(|s| now.contains(s)).count() * 2 < k.songs.len() { Kept::default() } else { k }
}
fn due(k: &Kept, songs: &[String], now: u64) -> bool {
    if songs.len() < LEAST { return false; }
    if k.at == 0 { return true; }
    let old: HashSet<&String> = k.songs.iter().collect();
    now.saturating_sub(k.at) > WEEK && songs.iter().any(|s| !old.contains(s))
}
fn shown(k: &Kept, songs: &[String], now: u64) -> Ideas {
    Ideas { items: k.items.iter().filter(|i| !songs.contains(&key(&i.title, &i.artist))).cloned().collect(), due: due(k, songs, now) }
}

/// Songs from all over a long playlist, not only its beginning.
fn spread<T>(all: &[T], most: usize) -> Vec<&T> {
    let n = all.len().min(most);
    (0..n).map(|i| &all[i * all.len() / n]).collect()
}
fn about(name: &str, songs: &[Track], before: &[Idea]) -> String {
    let line = |title: &str, artist: &str| if artist.is_empty() { format!("- {title}") } else { format!("- {title}, by {artist}") };
    let mut t = format!("The playlist: {name}\n\nIn it:\n{}", spread(songs, SENT).iter().map(|s| line(&s.title, &s.artist)).collect::<Vec<_>>().join("\n"));
    if !before.is_empty() { t += &format!("\n\nSuggested before:\n{}", before.iter().map(|i| line(&i.title, &i.artist)).collect::<Vec<_>>().join("\n")); }
    t
}
/// The new ones without those that are in the playlist or were there before.
fn fresh(found: Vec<Value>, songs: &[String], before: &[Idea]) -> Vec<Idea> {
    let mut had: HashSet<String> = songs.iter().cloned().chain(before.iter().map(|i| key(&i.title, &i.artist))).collect();
    found.into_iter().filter_map(|v| serde_json::from_value::<Idea>(v).ok())
        .map(|i| { let one = |s: &str| crate::home::clean(s); Idea { title: one(&i.title), artist: one(&i.artist), why: one(&i.why) } })
        .filter(|i| !i.title.is_empty() && !i.artist.is_empty() && had.insert(key(&i.title, &i.artist))).collect()
}

fn look_in(f: &Path, list: &Playlist, now: u64, ask: impl FnOnce(String) -> R<Vec<Value>>) -> R<Ideas> {
    let tracks: Vec<Track> = list.songs.iter().map(|s| s.track.clone()).collect();
    let songs = keys(&tracks);
    if songs.len() < LEAST { return Err("Add three songs first.".into()); }
    let before = kept(f, &songs);
    let new = fresh(ask(about(&list.name, &tracks, &before.items))?, &songs, &before.items);
    // By itself after a week the new ones come first. The ones of More stand under what is on the page.
    let itself = due(&before, &songs, now);
    let mut items = if itself { [new, before.items].concat() } else { [before.items, new].concat() };
    if itself { items.truncate(KEEP); } else { items.drain(..items.len().saturating_sub(KEEP)); }
    let k = Kept { at: now, songs, items };
    if let Some(d) = f.parent() { std::fs::create_dir_all(d).map_err(|e| e.to_string())?; }
    crate::notes::write_atomic(f, &serde_json::to_string(&k).map_err(|e| e.to_string())?)?;
    Ok(shown(&k, &k.songs, now))
}

/// What was found for a playlist. `look` asks for more and takes up to a few minutes. Someone who leaves the page and comes back gets
/// the answer of the first question, not a second one.
#[tauri::command(async)]
pub fn music_ideas(id: String, look: bool) -> R<Ideas> {
    let list = one(&id)?;
    let f = home().join("ideas").join(format!("{id}.json"));
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let songs = || keys(&list.songs.iter().map(|s| s.track.clone()).collect::<Vec<_>>());
    if !look { return Ok(shown(&kept(&f, &songs()), &songs(), now)); }
    let mine = ASKING.lock().unwrap_or_else(|e| e.into_inner()).entry(id.clone()).or_default().clone();
    let one_at_a_time = match mine.try_lock() {
        Ok(g) => g,
        Err(_) => {
            // The one before is still at it. What it brings is the answer.
            let was = kept(&f, &songs());
            let g = mine.lock().unwrap_or_else(|e| e.into_inner());
            let k = kept(&f, &songs());
            if k != was { return Ok(shown(&k, &songs(), now)); }
            g
        }
    };
    let r = look_in(&f, &list, now, |about| {
        let text = json!({ "type": "string" });
        Look { kind: Kind::Songs, rules: RULES, about, item: json!({ "title": text, "artist": text, "why": text }), most: EACH, searches: 3, pages: 0, near: None, early: None }.run(&format!("songs {id}")).map(|f| f.items)
    });
    drop(one_at_a_time);
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::playlists::Item;

    fn list(songs: &[&str]) -> Playlist {
        let track = |s: &str| { let (t, a) = s.split_once('|').unwrap(); Track { title: t.into(), artist: a.into(), ..Track::default() } };
        Playlist { id: "Run".into(), name: "Run".into(), from: String::new(), songs: songs.iter().enumerate().map(|(i, s)| Item { line: i, raw: String::new(), track: track(s) }).collect() }
    }
    fn found(songs: &[&str]) -> Vec<Value> { songs.iter().map(|s| { let (t, a) = s.split_once('|').unwrap(); json!({ "title": t, "artist": a, "why": "Fits" }) }).collect() }
    fn names(i: &Ideas) -> Vec<&str> { i.items.iter().map(|i| i.title.as_str()).collect() }

    #[test]
    fn more_goes_under_and_nothing_comes_twice() {
        let d = std::env::temp_dir().join(format!("life-os-ideas-{}-{}", std::process::id(), crate::notes::ms(SystemTime::now())));
        let f = d.join("ideas").join("Run.json");
        let l = list(&["A|One", "B|Two", "C|Three"]);
        assert!(due(&kept(&f, &[]), &["a".into(), "b".into(), "c".into()], 1000));
        let r = look_in(&f, &l, 1000, |q| { assert!(q.contains("- A, by One") && !q.contains("Suggested before")); Ok(found(&["D|Four", "a|ONE", "D|Four", "E|Five"])) }).unwrap();
        assert_eq!((names(&r), r.due), (vec!["D", "E"], false));
        let r = look_in(&f, &l, 2000, |q| { assert!(q.contains("Suggested before:\n- D, by Four")); Ok(found(&["E|Five", "F|Six"])) }).unwrap();
        assert_eq!(names(&r), ["D", "E", "F"]);
        // a failure keeps what was there
        assert!(look_in(&f, &l, 3000, |_| Err("Offline".into())).is_err());
        // one that is in the playlist by now is not shown, and after a week with other songs new ones come first
        let l = list(&["A|One", "B|Two", "C|Three", "D|Four"]);
        let songs = keys(&l.songs.iter().map(|s| s.track.clone()).collect::<Vec<_>>());
        assert_eq!(names(&shown(&kept(&f, &songs), &songs, 3000)), ["E", "F"]);
        assert!(!due(&kept(&f, &songs), &songs, 3000) && due(&kept(&f, &songs), &songs, 2001 + WEEK));
        assert_eq!(names(&look_in(&f, &l, 2001 + WEEK, |_| Ok(found(&["G|Seven"]))).unwrap()), ["G", "E", "F"]);
        // another playlist under the same name knows nothing of it
        assert_eq!(kept(&f, &["x|y".into()]), Kept::default());
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn a_long_playlist_sends_songs_from_all_of_it() {
        let all: Vec<usize> = (0..1000).collect();
        let s = spread(&all, SENT);
        assert_eq!((s.len(), *s[0], *s[59]), (60, 0, 983));
        assert_eq!(spread(&all[..2], SENT), [&0, &1]);
        assert!(look_in(Path::new("x"), &list(&["A|One"]), 1, |_| panic!()).is_err());
    }
}
