//! What comes into Music from elsewhere: song files that he picks, the list of songs behind a YouTube link, and the lists in the file that
//! Spotify gives him of his own data. Only names and links of songs come from a service, never the sound: YouTube and Spotify allow no copy.
//! No account is used and nothing is asked of Spotify, which keeps its lists for its own app.

use super::{chosen, playlists::{Track, MOST}, set, R};
use crate::addfiles::{copy_in, Added};
use crate::channels::logic::{list_url, link as yt_link, watch_url, Link as Yt};
use crate::updates::net::{norm, plain};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{io::Read, path::{Path, PathBuf}, time::Duration};

/// A list from elsewhere, before it is a playlist.
#[derive(Serialize, Debug, PartialEq, Clone, Default)]
pub struct Brought { pub name: String, pub from: String, pub songs: Vec<Track> }

// ---- Song files ----

/// Where imported songs go: the first chosen folder that is there, else the folder Music of Windows.
fn home_of(chosen: &[String], music: Option<PathBuf>) -> Option<PathBuf> { chosen.iter().map(PathBuf::from).find(|p| p.is_dir()).or(music) }

/// Copies the songs he picks into his folder of songs. What he picked stays where it is. None on cancel.
#[tauri::command(async)]
pub fn music_import(window: tauri::WebviewWindow) -> R<Option<Added>> {
    let list = chosen();
    let into = home_of(&list, super::first()).ok_or("Choose a folder with songs first.")?;
    let got = crate::picker::pick(&window, crate::picker::Pick { folders: false, many: true, title: "Choose songs to add", types: super::songs::KINDS })?;
    if got.is_empty() { return Ok(None); }
    let n = copy_in(&got, &into)?;
    set(&super::with_folder(list, &into.to_string_lossy()))?; // the folder Music counts from now on
    Ok(Some(n))
}

// ---- YouTube ----

#[derive(Deserialize, Default)]
#[serde(default)]
struct Flat { title: Option<String>, entries: Vec<Option<Entry>> }
#[derive(Deserialize, Default)]
#[serde(default)]
struct Entry { id: Option<String>, title: Option<String>, channel: Option<String>, uploader: Option<String> }

/// The song behind a title of YouTube. A channel "Ana Lima - Topic" is the artist; else a title "Ana Lima - Low Tide" says it itself.
fn song(title: &str, channel: &str) -> (String, String) {
    let topic = channel.strip_suffix(" - Topic");
    let artist = topic.unwrap_or(channel).trim_end_matches("VEVO").trim().to_string();
    let parts = title.split_once(" - ").or_else(|| title.split_once(" – ")).map(|(a, b)| (a.trim(), b.trim())).filter(|(a, b)| !a.is_empty() && !b.is_empty());
    match parts {
        // "Low Tide - Live at the pier": what follows is a remark, not the song.
        Some((_, b)) if topic.is_some() || ["remaster", "live", "acoustic", "radio edit", "single version", "remix", "from ", "instrumental", "demo", "bonus"].iter().any(|w| b.to_lowercase().contains(w)) && norm(title.split(" - ").next().unwrap_or("")) != norm(&artist) => (title.into(), artist),
        Some((a, b)) => (b.into(), a.into()),
        None => (title.into(), artist),
    }
}

fn youtube(json: &str) -> R<Brought> {
    let f: Flat = serde_json::from_str(json.trim()).map_err(|_| "YouTube gave no list for that link.")?;
    let songs: Vec<Track> = f.entries.into_iter().flatten().filter_map(|e| {
        let title = plain(&e.title?, 200);
        if matches!(title.as_str(), "" | "[Private video]" | "[Deleted video]") { return None; }
        let (title, artist) = song(&title, &plain(&e.channel.or(e.uploader).unwrap_or_default(), 200));
        let link = watch_url(&e.id?)?.replacen("www.", "music.", 1);
        Some(Track { title, artist, album: String::new(), link })
    }).take(MOST).collect();
    if songs.is_empty() { return Err("There is no song in this list that anyone may see.".into()); }
    let name = plain(&f.title.unwrap_or_default(), 120);
    Ok(Brought { name: name.strip_prefix("Album - ").unwrap_or(&name).into(), from: String::new(), songs })
}

/// The songs behind the link of a YouTube or YouTube Music playlist: their names, artists and links.
#[tauri::command(async)]
pub fn music_link_look(url: String) -> R<Brought> {
    let id = match yt_link(&url)? { Yt::Playlist(id) => id, _ => return Err("That is not the link of a playlist.".into()) };
    let ask = list_url(&id).ok_or("That is not the link of a playlist.")?;
    let said = crate::youtube::ask(&["-J", "--flat-playlist"], &ask, false, Duration::from_secs(120)).map_err(|e| {
        if e.contains("does not exist") || e.to_lowercase().contains("private") { "YouTube shows this playlist to you alone. Set it to Unlisted there, then try again.".to_string() } else { crate::youtube::explain(&e) }
    })?;
    Ok(Brought { from: format!("https://music.youtube.com/playlist?list={id}"), ..youtube(&said)? })
}

// ---- The file from Spotify ----

fn word<'a>(v: &'a Value, k: &str) -> &'a str { v[k].as_str().unwrap_or_default() }
fn track(title: &str, artist: &str, album: &str, uri: &str) -> Option<Track> {
    let title = plain(title, 200);
    let link = super::spotify(uri).filter(|(k, _)| k == "track").map(|(_, i)| format!("https://open.spotify.com/track/{i}")).unwrap_or_default();
    (!title.is_empty()).then(|| Track { title, artist: plain(artist, 200), album: plain(album, 200), link })
}

/// `Playlist1.json` has his playlists, `YourLibrary.json` the songs he liked. Anything else in the file is left alone.
fn spotify(v: &Value) -> Vec<Brought> {
    let list = |v: &Value| v.as_array().cloned().unwrap_or_default();
    let mut out: Vec<Brought> = list(&v["playlists"]).iter().map(|p| Brought {
        name: plain(word(p, "name"), 120), from: String::new(),
        songs: list(&p["items"]).iter().filter_map(|i| { let t = &i["track"]; track(word(t, "trackName"), word(t, "artistName"), word(t, "albumName"), word(t, "trackUri")) }).take(MOST).collect(),
    }).collect();
    out.push(Brought { name: "Liked songs".into(), from: String::new(), songs: list(&v["tracks"]).iter().filter_map(|t| track(word(t, "track"), word(t, "artist"), word(t, "album"), word(t, "uri"))).take(MOST).collect() });
    out.retain(|b| !b.songs.is_empty() && !b.name.is_empty());
    out
}

fn from_file(p: &Path) -> R<Vec<Brought>> {
    const BIG: u64 = 60 << 20;
    let f = std::fs::File::open(p).map_err(|e| format!("This file does not open: {e}"))?;
    let mut out = vec![];
    if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("zip")) {
        let mut z = zip::ZipArchive::new(f).map_err(|_| "This zip does not open.")?;
        for i in 0..z.len() {
            let Ok(file) = z.by_index(i) else { continue };
            let name = file.name().map_err(|e| e.to_string())?.rsplit(['/', '\\']).next().unwrap_or_default().to_string();
            if !(name.starts_with("Playlist") || name == "YourLibrary.json") || !name.ends_with(".json") { continue; }
            let mut t = String::new();
            if file.take(BIG).read_to_string(&mut t).is_ok() && let Ok(v) = serde_json::from_str(&t) { out.extend(spotify(&v)); }
        }
    } else {
        let mut t = String::new();
        f.take(BIG).read_to_string(&mut t).map_err(|_| "This file cannot be read.")?;
        out = spotify(&serde_json::from_str(t.trim_start_matches('\u{feff}')).map_err(|_| "This is not the file from Spotify.")?);
    }
    if out.is_empty() { Err("There are no playlists in this file. Choose the zip from Spotify, or Playlist1.json in it.".into()) } else { Ok(out) }
}

/// The playlists in the file of his own data that Spotify sent him. Nothing is added yet. Empty on cancel.
#[tauri::command(async)]
pub fn music_spotify_file(window: tauri::WebviewWindow) -> R<Vec<Brought>> {
    match crate::picker::pick(&window, crate::picker::Pick { folders: false, many: false, title: "Choose the file from Spotify", types: &["zip", "json"] })?.first() { Some(p) => from_file(p), None => Ok(vec![]) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_of_youtube_becomes_a_song_and_its_artist() {
        for (title, channel, is) in [
            ("Low Tide", "Ana Lima - Topic", ("Low Tide", "Ana Lima")), ("Ana Lima - Low Tide (Official Video)", "AnaLimaVEVO", ("Low Tide (Official Video)", "Ana Lima")),
            ("Low Tide - Remastered 2011", "Ana Lima", ("Low Tide - Remastered 2011", "Ana Lima")), ("Ana Lima - Low Tide (Live)", "Ana Lima", ("Low Tide (Live)", "Ana Lima")),
            ("One - Two", "Ana Lima - Topic", ("One - Two", "Ana Lima")), ("Low Tide", "", ("Low Tide", "")), (" - x", "Bo", (" - x", "Bo")),
        ] { assert_eq!(song(title, channel), (is.0.to_string(), is.1.to_string()), "{title}"); }
    }

    #[test]
    fn a_list_of_youtube_has_no_hidden_videos_and_links_made_here() {
        let b = youtube(r#"{"title":"Album - Harbour","entries":[{"id":"abcdefghijk","title":"Low <b>Tide</b>","channel":"Ana - Topic"},null,{"id":"abcdefghijl","title":"[Private video]"},{"id":"bad id","title":"X"},{"id":"abcdefghijm","title":"Bo - Two","uploader":"Any"}]}"#).unwrap();
        assert_eq!((b.name.as_str(), b.songs.iter().map(|s| (s.title.as_str(), s.artist.as_str(), s.link.as_str())).collect::<Vec<_>>()), ("Harbour", vec![("Low Tide", "Ana", "https://music.youtube.com/watch?v=abcdefghijk"), ("Two", "Bo", "https://music.youtube.com/watch?v=abcdefghijm")]));
        assert!(youtube("{}").is_err() && youtube("no").is_err());
    }

    #[test]
    fn the_file_from_spotify_gives_its_playlists_and_nothing_else() {
        let v = serde_json::json!({ "playlists": [
            { "name": "Run", "items": [{ "track": { "trackName": "Low Tide", "artistName": "Ana", "albumName": "Harbour", "trackUri": "spotify:track:9x" }, "episode": null }, { "track": null, "episode": { "episodeName": "A talk" } }] },
            { "name": "Empty", "items": [] }] });
        let one = Track { title: "Low Tide".into(), artist: "Ana".into(), album: "Harbour".into(), link: "https://open.spotify.com/track/9x".into() };
        assert_eq!(spotify(&v), [Brought { name: "Run".into(), from: String::new(), songs: vec![one] }]);
        assert_eq!(spotify(&serde_json::json!({ "tracks": [{ "artist": "Bo", "album": "", "track": "Two", "uri": "javascript:x" }] }))[0].songs[0].link, "");
        let d = std::env::temp_dir().join(format!("life-os-spotify-{}-{}", std::process::id(), crate::notes::ms(std::time::SystemTime::now())));
        std::fs::create_dir_all(&d).unwrap();
        let mut z = zip::ZipWriter::new(std::fs::File::create(d.join("my.zip")).unwrap());
        for (name, text) in [("Spotify Account Data/Playlist1.json", v.to_string()), ("Spotify Account Data/Payments.json", "{\"playlists\":[{\"name\":\"no\",\"items\":[]}]}".into())] {
            z.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
            std::io::Write::write_all(&mut z, text.as_bytes()).unwrap();
        }
        z.finish().unwrap();
        assert_eq!(from_file(&d.join("my.zip")).unwrap(), spotify(&v));
        std::fs::write(d.join("x.json"), "[]").unwrap();
        assert!(from_file(&d.join("x.json")).unwrap_err().contains("no playlists"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn songs_go_into_the_first_folder_that_is_there() {
        let here = std::env::temp_dir();
        assert_eq!(home_of(&[r"Q:\gone".into(), here.to_string_lossy().into_owned()], None), Some(here.clone()));
        assert_eq!(home_of(&[], Some(here.clone())), Some(here));
        assert_eq!(home_of(&[], None), None);
    }
}
