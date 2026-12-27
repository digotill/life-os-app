//! Music (Media > Music): what plays on this PC (`now.rs`), links the owner starts from here, the owner's own songs
//! (`songs.rs`, read by `tags.rs`) and web radio (`radio.rs`).
//! The links and the kept stations are one readable file, `Life OS\media\music.md`:
//!   `## Start`  `- Morning run · https://open.spotify.com/playlist/...`
//!   `## Radio`  `- Harbour FM · https://stream.example/live · country Portugal · kind jazz, soul`
//! The folders with songs belong to this PC, so they are in its settings (`music_folders`). What was heard is kept nowhere.

mod now;
mod radio;
mod songs;
mod tags;

use crate::home::{add_to_section, check, clean, edit, edit_line, entries, join, lines, remove_at, replace_line, segments};
use crate::library::{allow, text};
use crate::notes::root;
use crate::updates::net;
use serde::Serialize;
use std::path::{Path, PathBuf};

pub use {now::*, radio::*};

type R<T> = Result<T, String>;

const START: &str = "# Music\n\nWhat Life OS can start, and the stations you kept. One line each, in this order.\n\n\
- A link: `- Name · https://...`. A Spotify link may also begin with `spotify:`.\n\
- A station: `- Name · https://... · country Portugal · kind jazz`.\n";
const LINKS: &str = "Start";
const RADIO: &str = "Radio";

fn home() -> PathBuf { PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join(r"LifeOSDesktop\music") }
fn file() -> PathBuf { root().join("media").join("music.md") }

#[derive(Serialize, Debug, PartialEq, Clone)]
pub struct Link { pub line: usize, pub raw: String, pub name: String, pub url: String, /** "Spotify" */ pub service: String, /** the picture of the service, "" for none yet */ pub art: String, /** the service was asked and has none */ pub plain: bool }
#[derive(Serialize, Debug, PartialEq, Clone)]
pub struct Station { pub line: usize, pub raw: String, pub name: String, pub url: String, pub country: String, pub kind: String }
#[derive(Serialize, Debug, PartialEq, Default)]
pub struct Lists { pub links: Vec<Link>, pub stations: Vec<Station> }

// ---- Links ----

/// A link that may be opened: https to a normal host, or `spotify:` and plain letters. Anything else is None, so a pasted line never starts a program.
fn link(s: &str) -> Option<String> {
    let s = s.trim();
    if let Some(rest) = s.strip_prefix("spotify:") {
        let parts: Vec<&str> = rest.split(':').collect();
        return (parts.len() >= 2 && s.len() <= 200 && parts.iter().all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b)))).then(|| s.to_string());
    }
    net::link(s)
}

/// `https://open.spotify.com/intl-pt/playlist/abc?si=x` is `playlist` and `abc`.
fn spotify(url: &str) -> Option<(String, String)> {
    let known = |k: &str| ["playlist", "album", "track", "artist", "show", "episode"].contains(&k);
    let plain = |i: &str| !i.is_empty() && i.bytes().all(|b| b.is_ascii_alphanumeric());
    let parts: Vec<String> = match url.strip_prefix("spotify:") {
        Some(rest) => rest.split(':').map(String::from).collect(),
        None => {
            let u = url::Url::parse(url).ok()?;
            if u.host_str() != Some("open.spotify.com") { return None; }
            u.path_segments()?.map(String::from).collect()
        }
    };
    parts.windows(2).find(|w| known(&w[0]) && plain(&w[1])).map(|w| (w[0].clone(), w[1].clone()))
}

fn service(url: &str) -> String {
    let host = net::host(url);
    let is = |h: &str| host == h || host.ends_with(&format!(".{h}"));
    for (h, name) in [("spotify.com", "Spotify"), ("music.youtube.com", "YouTube Music"), ("youtube.com", "YouTube"), ("youtu.be", "YouTube"), ("music.apple.com", "Apple Music"), ("deezer.com", "Deezer"),
        ("tidal.com", "TIDAL"), ("soundcloud.com", "SoundCloud"), ("bandcamp.com", "Bandcamp"), ("mixcloud.com", "Mixcloud"), ("qobuz.com", "Qobuz")] {
        if is(h) { return name.into(); }
    }
    if url.starts_with("spotify:") { "Spotify".into() } else { host }
}

/// Where a service tells the picture of one of its links, without an account.
fn oembed(url: &str) -> Option<String> {
    if let Some((kind, id)) = spotify(url) { return Some(net::with("https://open.spotify.com/oembed", &[("url", &format!("https://open.spotify.com/{kind}/{id}"))])); }
    let at = |base: &str, url: &str| Some(net::with(base, &[("format", "json"), ("url", url)]));
    match service(url).as_str() {
        // It knows its songs by the address of the other site.
        "YouTube Music" => at("https://www.youtube.com/oembed", &url.replacen("https://music.youtube.com", "https://www.youtube.com", 1)),
        "YouTube" => at("https://www.youtube.com/oembed", url),
        "SoundCloud" => at("https://soundcloud.com/oembed", url),
        "Deezer" => at("https://api.deezer.com/oembed", url),
        "TIDAL" => at("https://oembed.tidal.com/", url),
        _ => None,
    }
}

fn pictures() -> PathBuf { home().join("links") }
fn picture_of(dir: &Path, url: &str) -> (String, bool) {
    let id = net::id("link", url);
    let f = ["jpg", "png", "webp"].iter().map(|x| dir.join(format!("{id}.{x}"))).find(|p| p.is_file());
    (f.map(|p| text(&p)).unwrap_or_default(), dir.join(format!("{id}.none")).is_file())
}

/// Asks the service once for the picture of a link. "" when it has none: then the tile is drawn.
fn fetch_picture(dir: &Path, url: &str) -> R<String> {
    let none = |dir: &Path| { let _ = std::fs::create_dir_all(dir); let _ = std::fs::write(dir.join(format!("{}.none", net::id("link", url))), ""); Ok(String::new()) };
    let (have, plain) = picture_of(dir, url);
    if !have.is_empty() || plain { return Ok(have); }
    let Some(ask) = oembed(url) else { return none(dir) };
    let said = net::get("music-oembed.json", &ask, 1).map_err(|_| "The service did not answer.")?; // it is asked again another day
    match net::json(&said).ok().and_then(|v| v["thumbnail_url"].as_str().map(String::from)) {
        Some(pic) => net::picture(dir, &net::id("link", url), &pic).ok_or_else(|| "The picture did not come.".into()),
        None => none(dir),
    }
}

// ---- The file ----

fn parse(t: &str, pics: &Path) -> Lists {
    let mut out = Lists::default();
    for e in entries(t) {
        let parts = segments(&e.text);
        // The first part is a name in the owner's words, also when it reads like something else.
        let Some((name, rest)) = parts.split_first() else { continue };
        let radio = e.section.eq_ignore_ascii_case(RADIO);
        let Some((at, url)) = rest.iter().enumerate().find_map(|(i, p)| Some((i, if radio { net::link_with_port(p) } else { link(p) }?))) else { continue };
        let said = |mark: &str| rest[at + 1..].iter().find_map(|p| p.strip_prefix(mark)).map(|s| s.trim().to_string()).unwrap_or_default();
        let (line, raw, name) = (e.line, e.raw.clone(), name.to_string());
        if radio {
            out.stations.push(Station { line, raw, name, country: said("country "), kind: said("kind "), url });
        } else if e.section.eq_ignore_ascii_case(LINKS) {
            let (art, plain) = picture_of(pics, &url);
            out.links.push(Link { line, raw, name, service: service(&url), art, plain, url });
        }
    }
    out
}

fn name_of(s: &str) -> R<String> {
    let n: String = clean(s).chars().take(120).collect();
    if n.trim().is_empty() { Err("Give it a name.".into()) } else { Ok(n.trim().into()) }
}

fn add_link(t: &str, name: &str, url: &str) -> R<String> {
    let name = name_of(name)?;
    let url = link(url).ok_or("That is not a link Life OS can open. It begins with https:// or spotify:")?;
    if let Some(l) = parse(t, Path::new("")).links.iter().find(|l| l.url == url) { return Err(format!("This link is here already: {}.", l.name)); }
    Ok(add_to_section(t, LINKS, &format!("- {name} · {url}")))
}

fn add_station(t: &str, name: &str, url: &str, country: &str, kind: &str) -> R<String> {
    let name = name_of(name)?;
    let url = net::link_with_port(url).ok_or("This station cannot play here.")?;
    if parse(t, Path::new("")).stations.iter().any(|s| s.url == url) { return Ok(t.into()); } // pressed twice
    let more: String = [("country", country), ("kind", kind)].iter().map(|(k, v)| (k, clean(v))).filter(|(_, v)| !v.is_empty()).map(|(k, v)| format!(" · {k} {v}")).collect();
    Ok(add_to_section(t, RADIO, &format!("- {name} · {url}{more}")))
}

/// Only the name changes. What follows stays as it is written.
fn rename(t: &str, line: usize, raw: &str, name: &str) -> R<String> {
    let name = name_of(name)?;
    let was = crate::notes::item(raw).ok_or("Not a line of the list")?;
    let rest = was.split_once(" · ").map(|(_, r)| r).ok_or("Not a line of the list")?;
    replace_line(t, line, raw, &format!("{name} · {rest}"))
}

/// The line takes the place of `to`, one of the same list. The ones between move up or down by one.
fn place(t: &str, line: usize, raw: &str, to: usize, to_raw: &str) -> R<String> {
    let mut v = lines(t);
    check(&v, line, raw)?;
    check(&v, to, to_raw)?;
    let all = entries(t);
    let part = |n: usize| all.iter().find(|e| e.line == n).map(|e| e.section.to_lowercase());
    if part(line).is_none() || part(line) != part(to) { return Err("Not the same list".into()); }
    let l = v.remove(line);
    v.insert(to, l);
    Ok(join(&v))
}

// ---- Commands ----

/// The links and the stations.
#[tauri::command(async)]
pub fn music_lists(app: tauri::AppHandle) -> R<Lists> {
    let d = pictures();
    let _ = std::fs::create_dir_all(&d);
    allow(&app, &d);
    Ok(parse(&crate::notes::read(&file())?, &d))
}

#[tauri::command(async)]
pub fn music_start_add(name: String, url: String) -> R<()> {
    let _saving = crate::notes::saving();
    edit(&file(), START, |t| add_link(t, &name, &url))
}

#[tauri::command(async)]
pub fn music_station_add(name: String, url: String, country: String, kind: String) -> R<()> {
    let _saving = crate::notes::saving();
    edit(&file(), START, |t| add_station(t, &name, &url, &country, &kind))
}

/// Returns how the line reads now, for Undo.
#[tauri::command(async)]
pub fn music_rename(line: usize, raw: String, name: String) -> R<String> {
    let _saving = crate::notes::saving();
    edit_line(&file(), START, line, |t| rename(t, line, &raw, &name))
}

#[tauri::command(async)]
pub fn music_move(line: usize, raw: String, to: usize, to_raw: String) -> R<()> {
    let _saving = crate::notes::saving();
    edit(&file(), START, |t| place(t, line, &raw, to, &to_raw))
}

/// The line waits in the bin for 7 days. Returns its key there, for Undo.
#[tauri::command(async)]
pub fn music_remove(line: usize, raw: String) -> R<String> {
    let _saving = crate::notes::saving();
    crate::recycle::cut(&file(), "deleted in Life OS music", || edit(&file(), START, |t| remove_at(t, line, &raw)))
}

/// The picture a service gives for one of its links, kept on this PC.
#[tauri::command(async)]
pub fn music_start_picture(url: String) -> R<String> { fetch_picture(&pictures(), &link(&url).ok_or("Not a link")?) }

/// Opens a link in its app or in the browser. A Spotify one goes to Spotify when that is on this PC.
#[tauri::command(async)]
pub fn music_open(url: String) -> R<()> {
    let url = link(&url).ok_or("Only https and spotify links open")?;
    let to = spotify(&url).filter(|_| crate::settings::reg(&["query", r"HKCR\spotify", "/v", "URL Protocol"]).is_some()).map_or(url, |(kind, id)| format!("spotify:{kind}:{id}"));
    crate::apps::win::launch(&to, "", "")
}

// ---- Own songs ----

#[derive(Serialize, Debug, PartialEq)]
pub struct Folder { pub path: String, pub there: bool }
/// `first` is the folder Music of Windows, until it is chosen. Nothing in it is read before that.
#[derive(Serialize, Debug, PartialEq)]
pub struct Folders { pub chosen: Vec<Folder>, pub first: String }

fn chosen() -> Vec<String> { crate::settings::read()["music_folders"].as_array().into_iter().flatten().filter_map(|v| v.as_str()).map(String::from).collect() }
/// The check for the settings file: whole paths, a few of them.
pub fn valid_folders(v: &serde_json::Value) -> bool { v.as_array().is_some_and(|a| a.len() <= 20 && a.iter().all(|p| p.as_str().is_some_and(|p| p.len() < 400 && !p.starts_with(r"\\?\") && Path::new(p).is_absolute()))) }

fn same(a: &str, b: &str) -> bool { let n = |s: &str| s.replace('/', "\\").trim_end_matches('\\').to_lowercase(); n(a) == n(b) }
fn with_folder(mut list: Vec<String>, path: &str) -> Vec<String> { if !list.iter().any(|p| same(p, path)) { list.push(path.into()); } list }

/// A whole disk, Windows or the programs hold no list of songs, and looking through them would take minutes.
fn wide(p: &Path) -> bool {
    let up = |v: &str| std::env::var(v).ok().filter(|s| !s.is_empty()).map(PathBuf::from);
    p.parent().is_none() || ["SystemRoot", "ProgramFiles", "ProgramFiles(x86)", "ProgramData", "LOCALAPPDATA", "USERPROFILE", "OneDrive"].iter().filter_map(|v| up(v)).any(|d| same(&d.to_string_lossy(), &p.to_string_lossy()))
}

fn set(list: &[String]) -> R<Folders> {
    crate::settings::put("music_folders", serde_json::json!(list))?;
    Ok(music_folders())
}
fn add_folder(p: &Path) -> R<Folders> {
    if wide(p) { return Err("That folder holds more than music. Choose the folder the songs are in.".into()); }
    set(&with_folder(chosen(), &p.to_string_lossy()))
}
fn first() -> Option<PathBuf> {
    // A test window has a music folder of its own.
    if net::fake().is_some() { return std::env::var_os("USERPROFILE").map(|p| PathBuf::from(p).join("Music")).filter(|p| p.is_dir()); }
    crate::tasks::known(&windows::Win32::UI::Shell::FOLDERID_Music).filter(|p| p.is_dir())
}

#[tauri::command(async)]
pub fn music_folders() -> Folders {
    let list = chosen();
    let first = first().map(|p| p.to_string_lossy().into_owned()).filter(|p| !list.iter().any(|c| same(c, p))).unwrap_or_default();
    Folders { first, chosen: list.into_iter().map(|path| Folder { there: Path::new(&path).is_dir(), path }).collect() }
}

/// `first`: the folder Music of Windows. Else Windows' own window to choose one. Nothing is added on cancel.
#[tauri::command(async)]
pub fn music_folder_add(window: tauri::WebviewWindow, first: bool) -> R<Folders> {
    if first { return self::first().map_or_else(|| Err("Windows has no folder Music.".into()), |p| add_folder(&p)); }
    match crate::picker::pick(&window, crate::picker::Pick { folders: true, many: false, title: "Choose a folder with music", types: &[] })?.first() { Some(p) => add_folder(p), None => Ok(music_folders()) }
}

/// Off the list. The folder and its songs stay as they are.
#[tauri::command(async)]
pub fn music_folder_remove(folder: String) -> R<Folders> { set(&chosen().into_iter().filter(|p| !same(p, &folder)).collect::<Vec<_>>()) }

/// The albums in the chosen folders. While `left` is not 0 it is asked again, and reads on.
#[tauri::command(async)]
pub fn music_songs(app: tauri::AppHandle) -> songs::Shelf {
    let list = chosen();
    if list.is_empty() { return Default::default(); }
    let _ = std::fs::create_dir_all(songs::covers_dir());
    allow(&app, &songs::covers_dir());
    for d in &list { allow(&app, Path::new(d)); }
    songs::read(&list)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "# Music\n\nmine\n\n## Start\n\n- Run · https://open.spotify.com/playlist/37abc\n- https://a.b · spotify:album:9x\n- Deep · work · https://music.youtube.com/playlist?list=PL1 · my own words\n- no link here\n- Bad · javascript:alert(1)\n\n## Radio\n\n- Harbour FM · https://s.example.org/live · country Portugal · kind jazz, soul\n- Old · http://s.example.org/old\n\n## Mine\n\n- Other · https://c.d/e\n";

    #[test]
    fn the_file_is_read_and_strange_lines_stay_out() {
        let l = parse(FILE, Path::new(""));
        assert_eq!(l.links.iter().map(|l| (l.name.as_str(), l.service.as_str())).collect::<Vec<_>>(), [("Run", "Spotify"), ("https://a.b", "Spotify"), ("Deep", "YouTube Music")]);
        assert_eq!(l.stations.iter().map(|s| (s.name.as_str(), s.country.as_str(), s.kind.as_str())).collect::<Vec<_>>(), [("Harbour FM", "Portugal", "jazz, soul")]);
        assert_eq!(parse("", Path::new("")), Lists::default());
    }

    #[test]
    fn words_that_look_like_fields_stay_a_name() {
        let mut t = START.to_string();
        for (i, name) in ["kind jazz", "country Brazil · best", "https://x.example/", "## Radio", "[ ] ok", "a\nb", "🎧", &"x".repeat(300)].iter().enumerate() {
            t = add_link(&t, name, &format!("https://open.spotify.com/album/{i}")).unwrap();
            t = add_station(&t, name, &format!("https://s.example.org/{i}"), "country kind · x", "kind country\ny").unwrap();
        }
        let l = parse(&t, Path::new(""));
        assert_eq!((l.links.len(), l.stations.len()), (8, 8), "{t}");
        assert_eq!((l.links[1].name.as_str(), l.links[5].name.as_str(), l.links[7].name.len()), ("country Brazil - best", "a b", 120));
        assert!(l.stations.iter().all(|s| s.country == "country kind - x" && s.kind == "kind country y"), "{t}");
        assert!(t.starts_with(START));
        for bad in ["", "  ", "\n"] { assert!(add_link(&t, bad, "https://a.example/x").is_err()); }
        assert!(add_link(&t, "Again", "https://open.spotify.com/album/0").unwrap_err().contains("here already"));
        assert_eq!(add_station(&t, "Again", "https://s.example.org/0", "", "").unwrap(), t);
    }

    #[test]
    fn only_https_and_spotify_open() {
        for ok in ["https://open.spotify.com/playlist/37abc?si=1", "spotify:playlist:37abc", "spotify:user:ana.b-c:playlist:1", " https://music.youtube.com/watch?v=a "] { assert!(link(ok).is_some(), "{ok}"); }
        for bad in ["", "http://open.spotify.com/x", "file:///c:/windows", "spotify:", "spotify:playlist", "spotify:playlist:a b", "spotify:playlist:1\" --x", "spotify:a:%22", "tidal://x", "javascript:alert(1)", "C:\\a.exe", "https://a@b.example/", "ms-settings:x", "https://localhost/x"] { assert!(link(bad).is_none(), "{bad}"); }
        let at = |u: &str| spotify(u).map(|(k, i)| format!("{k} {i}"));
        assert_eq!(at("https://open.spotify.com/intl-pt/album/9X?si=2").as_deref(), Some("album 9X"));
        assert_eq!(at("spotify:user:ana:playlist:77").as_deref(), Some("playlist 77"));
        for other in ["https://open.spotify.com/", "https://spotify.com.evil.example/album/1", "https://music.youtube.com/album/1"] { assert_eq!(at(other), None, "{other}"); }
        assert!(oembed("https://music.youtube.com/watch?v=a").unwrap().ends_with("url=https%3A%2F%2Fwww.youtube.com%2Fwatch%3Fv%3Da"));
        assert_eq!(oembed("spotify:album:9X").unwrap(), "https://open.spotify.com/oembed?url=https%3A%2F%2Fopen.spotify.com%2Falbum%2F9X");
        assert_eq!((oembed("https://ana.bandcamp.com/album/x"), service("https://ana.bandcamp.com/album/x").as_str(), service("https://www.radio.example/x").as_str()), (None, "Bandcamp", "radio.example"));
    }

    #[test]
    fn a_new_name_and_a_new_place_change_only_their_line() {
        let t = rename(FILE, 8, "- Deep · work · https://music.youtube.com/playlist?list=PL1 · my own words", "Calm · hour").unwrap();
        assert_eq!(t, FILE.replace("- Deep · work", "- Calm - hour · work"));
        assert!(rename(FILE, 8, "- gone", "X").is_err() && rename(FILE, 8, "- Deep · work · https://music.youtube.com/playlist?list=PL1 · my own words", " ").is_err());
        let (a, b) = ("- Run · https://open.spotify.com/playlist/37abc", "- no link here");
        let down = place(FILE, 6, a, 9, b).unwrap();
        assert_eq!(lines(&down)[8..10], [b.to_string(), a.to_string()]);
        assert_eq!(place(&down, 9, a, 6, "- https://a.b · spotify:album:9x").unwrap(), FILE, "and back again");
        assert!(place(FILE, 6, a, 14, "- Harbour FM · https://s.example.org/live · country Portugal · kind jazz, soul").is_err(), "a link is no station");
        assert!(place(FILE, 6, a, 9, "- gone").is_err());
    }

    #[test]
    fn a_folder_with_more_than_music_is_not_taken() {
        assert!(wide(Path::new(r"C:\")) && !wide(Path::new(r"D:\Songs")));
        assert_eq!(with_folder(vec![r"D:\Songs".into()], r"d:\songs\"), [r"D:\Songs"]);
        assert!(valid_folders(&serde_json::json!([r"D:\Songs"])) && !valid_folders(&serde_json::json!(["Songs"])) && !valid_folders(&serde_json::json!("D:\\Songs")) && !valid_folders(&serde_json::json!([3])));
    }
}
