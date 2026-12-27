//! The links, the lists and the choices behind YouTube channels and playlists. No Windows, no internet and no clock in here.
//! Everything that comes from YouTube is data: an id counts only in its exact shape, a title is cleaned before it goes into a line.
//!   Life OS\media\channels.md         `- Blender · channel · UC... · first 3 · most 10`   what the user follows
//!   Life OS\media\channels\<id>.md    `- Title · 2026-12-20 15:00 · 12:34 · <video id>`   its videos; times are UTC

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

type R<T> = Result<T, String>;

// ---- Ids and links ----

fn letters(s: &str) -> bool { s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') }
pub fn video_ok(id: &str) -> bool { id.len() == 11 && letters(id) }
pub fn channel_ok(id: &str) -> bool { id.len() == 24 && id.starts_with("UC") && letters(id) }
/// A list made by someone, the uploads of a channel, or an album. Never the account's own lists and never a mix.
pub fn list_ok(id: &str) -> bool { (13..=64).contains(&id.len()) && letters(id) && ["PL", "UU", "FL", "OLAK5uy_"].iter().any(|s| id.starts_with(s)) }
/// The id of a channel or a playlist, so also a safe file name.
pub fn source_ok(id: &str) -> bool { channel_ok(id) || list_ok(id) }

// The only addresses this part asks. None for a bad id, so it never reaches YouTube.
pub fn feed_url(id: &str) -> Option<String> { channel_ok(id).then(|| format!("https://www.youtube.com/feeds/videos.xml?channel_id={id}")) }
pub fn watch_url(id: &str) -> Option<String> { video_ok(id).then(|| format!("https://www.youtube.com/watch?v={id}")) }
pub fn list_url(id: &str) -> Option<String> { list_ok(id).then(|| format!("https://www.youtube.com/playlist?list={id}")) }
pub fn picture_url(id: &str) -> Option<String> { video_ok(id).then(|| format!("https://i.ytimg.com/vi/{id}/hqdefault.jpg")) }

#[derive(Debug, PartialEq, Clone)]
pub enum Link {
    Video(String),
    /// `UC` and 22 characters.
    Channel(String),
    /// A channel by its name: the whole address, made here. yt-dlp finds the id once.
    Named(String),
    Playlist(String),
}

/// What a pasted link is. A video that is open in a playlist is that video.
pub fn link(pasted: &str) -> R<Link> {
    let not = || "That is not a YouTube link. Paste a link from youtube.com or youtu.be.".to_string();
    let other = || "That YouTube link is not a video, a channel or a playlist.".to_string();
    let l = pasted.trim();
    if l.contains(char::is_whitespace) { return Err(not()); }
    let u = url::Url::parse(l).map_err(|_| not())?;
    let host = u.host_str().unwrap_or("").to_lowercase();
    let host = host.strip_prefix("www.").or_else(|| host.strip_prefix("m.")).unwrap_or(&host);
    let plain = matches!(u.scheme(), "http" | "https") && u.username().is_empty() && u.password().is_none() && u.port().is_none();
    if !plain || !matches!(host, "youtube.com" | "music.youtube.com" | "youtu.be") { return Err(not()); }
    let ask = |key: &str| u.query_pairs().find(|(k, _)| k == key).map(|(_, v)| v.into_owned()).unwrap_or_default();
    // `%C3%A9` back to `é`: a channel's name may have any letters.
    let parts: Vec<String> = u.path_segments().into_iter().flatten().filter(|s| !s.is_empty()).map(|s| url::form_urlencoded::parse(s.as_bytes()).next().map(|(k, _)| k.into_owned()).unwrap_or_default()).collect();
    let parts: Vec<&str> = parts.iter().map(String::as_str).collect();
    let video = |id: &str| if video_ok(id) { Ok(Link::Video(id.into())) } else { Err(other()) };
    if host == "youtu.be" { return if parts.is_empty() { Err(not()) } else { video(parts[0]) }; }
    let named = |a: &[&str]| {
        let mut to = url::Url::parse("https://www.youtube.com/").map_err(|e| e.to_string())?;
        to.path_segments_mut().map_err(|_| other())?.extend(a.iter().chain(&["videos"]));
        Ok(Link::Named(to.into()))
    };
    let name = |s: &str| (1..=60).contains(&s.chars().count()) && s.chars().all(|c| c.is_alphanumeric() || "._-·".contains(c)) && s.chars().any(char::is_alphanumeric);
    match parts[..] {
        [] => Err(not()),
        ["watch"] => video(&ask("v")),
        ["shorts" | "live" | "embed" | "v", id, ..] => video(id),
        ["playlist"] => match ask("list") {
            id if list_ok(&id) => Ok(Link::Playlist(id)),
            id if matches!(id.as_str(), "WL" | "LL" | "LM") => Err("That list belongs to a YouTube account. Life OS never signs in, so it cannot read it.".into()),
            id if id.starts_with("RD") => Err("That is a mix. YouTube makes it up as you go, so there is no list to download.".into()),
            _ => Err(other()),
        },
        ["channel", id, ..] => if channel_ok(id) { Ok(Link::Channel(id.into())) } else { Err(other()) },
        ["c" | "user", n, ..] if name(n) => named(&parts[..2]),
        [at, ..] if at.strip_prefix('@').is_some_and(name) => named(&parts[..1]),
        _ => Err(other()),
    }
}

// ---- Titles ----

/// A title for a line and for the page: one line, no ` · `, none of the marks that turn text around, 200 letters at most.
pub fn clean(title: &str) -> String {
    let s: String = title.chars().map(|c| match c {
        '·' => '-',
        '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}' => ' ',
        c if c.is_control() => ' ',
        c => c,
    }).collect();
    s.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(200).collect::<String>().trim().to_string()
}

/// A title as a file name Windows takes. The id when nothing is left of it.
pub fn file_name(title: &str, id: &str) -> String {
    let s: String = clean(title).chars().map(|c| if r#"\/:*?"<>|"#.contains(c) { ' ' } else { c }).collect();
    let s: String = s.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(120).collect();
    let s = s.trim_matches(['.', ' ']);
    let first = s.split('.').next().unwrap_or("").trim().to_uppercase();
    let device = matches!(first.as_str(), "CON" | "PRN" | "AUX" | "NUL") || (first.len() == 4 && (first.starts_with("COM") || first.starts_with("LPT")) && first.ends_with(|c: char| c.is_ascii_digit()));
    if s.is_empty() || device { id.to_string() } else { s.to_string() }
}

/// `12:34` or `1:02:03`; `-` for a length nobody knows yet.
pub fn clock(secs: u32) -> String {
    let (h, m, s) = (secs / 3600, secs / 60 % 60, secs % 60);
    if secs == 0 { "-".into() } else if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
}
fn secs(clock: &str) -> Option<u32> {
    if clock == "-" { return Some(0); }
    let p: Vec<u32> = clock.split(':').map(|n| n.parse().ok()).collect::<Option<_>>()?;
    match p[..] { [m, s] if s < 60 => m.checked_mul(60)?.checked_add(s), [h, m, s] if m < 60 && s < 60 => h.checked_mul(3600)?.checked_add(m * 60 + s), _ => None }
}

// ---- What the user follows ----

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Kind { Channel, Playlist }

#[derive(Debug, Clone, PartialEq)]
pub struct Source { pub id: String, pub kind: Kind, pub name: String, /** the newest videos that come when it is added */ pub first: u32, /** how many may wait to be watched */ pub most: u32 }

pub const FIRST: u32 = 3;
pub const MOST: u32 = 10;
const SOURCES_START: &str = "# YouTube channels and playlists\n\nOne line each: name, channel or playlist, id. `first` is how many of the newest videos come when a channel is added, `most` is how many may wait to be watched.\n\n";

fn source_line(l: &str) -> Option<Source> {
    let p: Vec<&str> = l.trim_start().strip_prefix("- ")?.split(" · ").map(str::trim).collect();
    let at = (1..p.len().saturating_sub(1)).find(|&i| match p[i] { "channel" => channel_ok(p[i + 1]), "playlist" => list_ok(p[i + 1]), _ => false })?;
    let number = |word: &str, or: u32, max: u32| p[at + 2..].iter().find_map(|x| x.strip_prefix(word)?.trim().parse::<u32>().ok()).unwrap_or(or).min(max);
    let kind = if p[at] == "channel" { Kind::Channel } else { Kind::Playlist };
    Some(Source { id: p[at + 1].into(), kind, name: p[..at].join(" - "), first: number("first ", FIRST, 15), most: number("most ", MOST, 100).max(1) })
}

/// Each channel and playlist once, in the order of the file.
pub fn sources(text: &str) -> Vec<Source> {
    let mut seen = HashSet::new();
    text.lines().filter_map(source_line).filter(|s| seen.insert(s.id.clone())).collect()
}

fn write_source(s: &Source) -> String {
    let name = Some(clean(&s.name)).filter(|n| !n.is_empty()).unwrap_or_else(|| s.id.clone());
    match s.kind { Kind::Channel => format!("- {name} · channel · {} · first {} · most {}", s.id, s.first, s.most), Kind::Playlist => format!("- {name} · playlist · {}", s.id) }
}

/// The file with `s` in it: on its own line when it is there, else at the end. Every other line stays as written.
pub fn put_source(text: &str, s: &Source) -> String {
    let mut lines: Vec<String> = if text.trim().is_empty() { SOURCES_START } else { text }.lines().map(String::from).collect();
    match lines.iter().position(|l| source_line(l).is_some_and(|x| x.id == s.id)) { Some(i) => lines[i] = write_source(s), None => lines.push(write_source(s)) }
    lines.join("\n") + "\n"
}

pub fn drop_source(text: &str, id: &str) -> String {
    let left: Vec<&str> = text.lines().filter(|l| source_line(l).is_none_or(|x| x.id != id)).collect();
    left.join("\n") + "\n"
}

// ---- The videos of one channel or playlist ----

/// Why a video does not come by itself, or where it is.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Mark {
    #[default] #[serde(rename = "")] None,
    Short,
    /// It is live now or has not started.
    Live,
    /// The recording of a live stream.
    Stream,
    /// Longer than 3 hours.
    Long,
    /// In `02_Files\Media\YouTube`, for good.
    Kept,
}
const MARKS: [(&str, Mark); 5] = [("short", Mark::Short), ("live", Mark::Live), ("stream", Mark::Stream), ("long", Mark::Long), ("kept", Mark::Kept)];

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Video { pub id: String, pub title: String, /** `2026-12-20 15:00` in UTC, or empty */ pub at: String, pub secs: u32, pub mark: Mark }

/// `- Title · 2026-12-20 15:00 · 12:34 · <id> · short`; the date and the length are `-` when nobody knows them.
fn video_line(l: &str) -> Option<Video> {
    let mut p: Vec<&str> = l.trim_start().strip_prefix("- ")?.split(" · ").map(str::trim).collect();
    let mark = p.last().and_then(|x| MARKS.iter().find(|m| m.0 == *x)).map(|m| m.1);
    if mark.is_some() { p.pop(); }
    if p.len() < 4 { return None; }
    let id = p.pop().filter(|i| video_ok(i))?.to_string();
    let secs = secs(p.pop()?)?;
    let at = p.pop().map(|d| if chrono::NaiveDateTime::parse_from_str(d, "%Y-%m-%d %H:%M").is_ok() { d } else { "" })?.to_string();
    Some(Video { id, title: p.join(" - "), at, secs, mark: mark.unwrap_or_default() })
}

pub fn videos(text: &str) -> Vec<Video> {
    let mut seen = HashSet::new();
    text.lines().filter_map(video_line).filter(|v| seen.insert(v.id.clone())).collect()
}

pub fn write_videos(name: &str, list: &[Video]) -> String {
    let mut s = format!("# {}\n\nLife OS writes this list. One line for each video: title, date in UTC, length, id.\n\n", clean(name));
    for v in list {
        let title = Some(clean(&v.title)).filter(|t| !t.is_empty()).unwrap_or_else(|| "Video".into());
        let mark = MARKS.iter().find(|m| m.1 == v.mark).map(|m| format!(" · {}", m.0)).unwrap_or_default();
        s.push_str(&format!("- {title} · {} · {} · {}{mark}\n", if v.at.is_empty() { "-" } else { &v.at }, clock(v.secs), v.id));
    }
    s
}

// ---- The feed of a channel ----

#[derive(Debug, Clone, PartialEq)]
pub struct Item { pub id: String, pub title: String, /** `2026-12-20 15:00` in UTC */ pub at: String, pub short: bool }

/// The text between `<tag>` and `</tag>`, the first one in `s`.
fn inside<'a>(s: &'a str, tag: &str) -> Option<&'a str> {
    let from = s.find(&format!("<{tag}>"))? + tag.len() + 2;
    let to = s[from..].find(&format!("</{tag}>"))? + from;
    Some(&s[from..to])
}

/// `&amp;`, `&#39;` and `&#x27;` back to letters, once.
fn plain(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let Some(end) = rest.find(';').filter(|e| *e <= 10) else { out.push('&'); rest = &rest[1..]; continue };
        let word = &rest[1..end];
        let number = word.strip_prefix('#').and_then(|n| n.strip_prefix(['x', 'X']).map_or_else(|| n.parse().ok(), |h| u32::from_str_radix(h, 16).ok())).and_then(char::from_u32);
        match number.or(match word { "amp" => Some('&'), "lt" => Some('<'), "gt" => Some('>'), "quot" => Some('"'), "apos" => Some('\''), _ => None }) { Some(c) => out.push(c), None => out.push_str(&rest[..=end]) }
        rest = &rest[end + 1..];
    }
    out + rest
}

/// Reads YouTube's own feed of a channel, its newest 15 videos. One that is cut off is refused whole: the videos it
/// misses would look new the next time.
pub fn feed(xml: &str) -> R<Vec<Item>> {
    if !xml.contains("<feed") || !xml.trim_end().ends_with("</feed>") { return Err("YouTube's answer was cut off.".into()); }
    Ok(xml.split("<entry>").skip(1).filter_map(|e| {
        let e = &e[..e.find("</entry>")?];
        let id = inside(e, "yt:videoId").map(str::trim).filter(|i| video_ok(i))?.to_string();
        let at = chrono::DateTime::parse_from_rfc3339(inside(e, "published")?.trim()).ok()?.to_utc().format("%Y-%m-%d %H:%M").to_string();
        // The link of a Short is `/shorts/<id>`, the link of any other video is `/watch?v=<id>`.
        let short = e.contains(&format!("https://www.youtube.com/shorts/{id}"));
        Some(Item { title: clean(&plain(inside(e, "title")?)), id, at, short })
    }).collect())
}

/// The list of a channel with what the feed says now, newest first. What was learned about a video stays.
pub fn join(old: &[Video], feed: &[Item]) -> Vec<Video> {
    let mut list = old.to_vec();
    for i in feed {
        match list.iter_mut().find(|v| v.id == i.id) {
            Some(v) => {
                if v.mark != Mark::Kept { v.title = i.title.clone(); } // the file that was kept has the old title
                v.at = i.at.clone();
            }
            None => list.push(Video { id: i.id.clone(), title: i.title.clone(), at: i.at.clone(), secs: 0, mark: if i.short { Mark::Short } else { Mark::None } }),
        }
    }
    list.sort_by(|a, b| b.at.cmp(&a.at));
    list
}

// ---- What yt-dlp says about a channel or a playlist ----

/// The videos and the name behind an id.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Answer { pub id: String, pub name: String, pub videos: Vec<Video> }

#[derive(Deserialize, Default)]
#[serde(default)]
struct Flat { id: Option<String>, title: Option<String>, channel: Option<String>, channel_id: Option<String>, entries: Vec<Option<FlatVideo>> }
#[derive(Deserialize, Default)]
#[serde(default)]
struct FlatVideo { id: Option<String>, title: Option<String>, duration: Option<f64>, live_status: Option<String> }

pub const LONG: u32 = 3 * 3600;

/// The mark of a video that YouTube calls `live`, with this length.
pub fn judge(live: &str, secs: u32) -> Mark {
    match live { "is_live" | "is_upcoming" => Mark::Live, "was_live" | "post_live" => Mark::Stream, _ if secs > LONG => Mark::Long, _ => Mark::None }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Facts { pub live: String, pub secs: u32, /** in bytes, 0 when YouTube does not say */ pub size: u64 }

/// Reads what `youtube::facts` printed for one video.
pub fn facts(json: &str) -> Option<Facts> {
    let v: serde_json::Value = serde_json::from_str(json.trim().lines().last()?).ok()?;
    let n = |k: &str| v.get(k).and_then(|x| x.as_f64()).filter(|x| x.is_finite() && *x > 0.0);
    Some(Facts { live: v.get("live_status").and_then(|x| x.as_str()).unwrap_or_default().into(), secs: n("duration").map_or(0, |d| d.round() as u32), size: n("filesize").or(n("filesize_approx")).unwrap_or(0.0) as u64 })
}

/// Writes what was learned about a video into a list that has it.
pub fn learn(list: &mut [Video], kind: Kind, id: &str, f: &Facts) {
    for v in list.iter_mut().filter(|v| v.id == id) {
        if f.secs > 0 { v.secs = f.secs; }
        if !matches!(v.mark, Mark::Short | Mark::Kept) { v.mark = mark_in(kind, &f.live, f.secs); }
    }
}

/// The mark of a video in a list of this kind. The user asked for a whole playlist, so the recording of a stream comes with it.
pub fn mark_in(kind: Kind, live: &str, secs: u32) -> Mark {
    match judge(live, secs) { Mark::Stream if kind == Kind::Playlist => if secs > LONG { Mark::Long } else { Mark::None }, m => m }
}

/// Reads `yt-dlp -J --flat-playlist`. A removed or private video of a playlist is left out: there is nothing to download.
pub fn answer(json: &str, kind: Kind) -> R<Answer> {
    let f: Flat = serde_json::from_str(json.trim()).map_err(|_| "yt-dlp gave no list for that link.".to_string())?;
    let ids = match kind { Kind::Channel => [f.channel_id, f.id], Kind::Playlist => [f.id, None] };
    let id = ids.into_iter().flatten().find(|i| match kind { Kind::Channel => channel_ok(i), Kind::Playlist => list_ok(i) }).ok_or("yt-dlp did not find that channel or playlist.")?;
    let title = f.title.unwrap_or_default();
    let name = clean(&match kind { Kind::Channel => f.channel.unwrap_or_else(|| title.trim_end_matches(" - Videos").into()), Kind::Playlist => title });
    let mut seen = HashSet::new();
    let videos = f.entries.into_iter().flatten().filter_map(|e| {
        let id = e.id.filter(|i| video_ok(i) && seen.insert(i.clone()))?;
        let title = clean(&e.title.unwrap_or_default());
        if matches!(title.as_str(), "" | "[Private video]" | "[Deleted video]") { return None; }
        let secs = e.duration.filter(|d| d.is_finite() && *d > 0.0).map_or(0, |d| d.round() as u32);
        let mark = mark_in(Kind::Playlist, &e.live_status.unwrap_or_default(), secs);
        Some(Video { id, title, at: String::new(), secs, mark })
    }).collect();
    Ok(Answer { name: if name.is_empty() { id.clone() } else { name }, id, videos })
}

/// A playlist read again: its new order, with what was known of each video. One that left the playlist stays at the end, so its file keeps its title.
pub fn reorder(old: &[Video], new: Vec<Video>) -> Vec<Video> {
    let had: BTreeMap<&str, &Video> = old.iter().map(|v| (v.id.as_str(), v)).collect();
    let mut list: Vec<Video> = new.into_iter().map(|v| match had.get(v.id.as_str()) {
        Some(o) if o.mark == Mark::Kept => (*o).clone(), // its file has this title
        Some(o) => Video { at: o.at.clone(), secs: if v.secs > 0 { v.secs } else { o.secs }, ..v },
        None => v,
    }).collect();
    let now: HashSet<String> = list.iter().map(|v| v.id.clone()).collect();
    list.extend(old.iter().filter(|v| !now.contains(&v.id)).cloned());
    list
}

/// About how many bytes 1080p takes: 4 to 14 MB a minute, measured on 2026-12-22.
pub fn about(secs: u64) -> u64 { secs * 9_000_000 / 60 }

#[cfg(test)]
mod tests {
    use super::*;

    const UC: &str = "UCaBcDeFgHiJkLmNoPqRsTuV";
    const PL: &str = "PLaBcDeFgHiJkLmNoPqRsTuVwXyZ012345";

    #[test]
    fn a_link_is_a_video_a_channel_or_a_playlist() {
        let id = "aqz-KE-bpKQ";
        for l in ["https://www.youtube.com/watch?v=aqz-KE-bpKQ", " https://youtu.be/aqz-KE-bpKQ?t=5 ", "http://m.youtube.com/watch?v=aqz-KE-bpKQ&t=3", "https://music.youtube.com/watch?v=aqz-KE-bpKQ", "https://www.youtube.com/shorts/aqz-KE-bpKQ", "https://www.youtube.com/live/aqz-KE-bpKQ?si=x", &format!("https://www.youtube.com/watch?v=aqz-KE-bpKQ&list={PL}")] {
            assert_eq!(link(l), Ok(Link::Video(id.into())), "{l}");
        }
        assert_eq!(link(&format!("https://www.youtube.com/playlist?list={PL}&si=x")), Ok(Link::Playlist(PL.into())));
        assert_eq!(link(&format!("https://www.youtube.com/channel/{UC}/videos")), Ok(Link::Channel(UC.into())));
        let named = |s: &str| Ok(Link::Named(format!("https://www.youtube.com/{s}/videos")));
        assert_eq!(link("https://www.youtube.com/@BlenderOfficial/featured"), named("@BlenderOfficial"));
        assert_eq!(link("https://www.youtube.com/c/Some.Name"), named("c/Some.Name"));
        assert_eq!(link("https://www.youtube.com/@S%C3%A9rie"), named("@S%C3%A9rie"), "a letter with an accent goes out as it came");
        for l in ["", "hello", "youtube.com/watch?v=aqz-KE-bpKQ", "https://vimeo.com/1", "https://youtube.com.evil.com/watch?v=aqz-KE-bpKQ", "https://user@youtube.com/@x", "https://youtube.com:99/@abc", "ftp://youtube.com/@abc", "https://youtu.be/", "https://youtube.com", "https://youtu.be/aqz KE", "javascript:alert(1)"] {
            assert!(link(l).unwrap_err().starts_with("That is not a YouTube link"), "{l}");
        }
        for l in ["https://www.youtube.com/watch?v=short", "https://youtu.be/aqz-KE-bpKQx", "https://www.youtube.com/watch?v=--exec=calc", "https://www.youtube.com/channel/UCshort", "https://www.youtube.com/playlist?list=../../x", "https://www.youtube.com/@a%2Fb", "https://www.youtube.com/@%0Aabc", "https://www.youtube.com/@--", "https://www.youtube.com/feed/subscriptions"] {
            assert!(link(l).unwrap_err().starts_with("That YouTube link is not"), "{l}: {:?}", link(l));
        }
        assert!(link("https://www.youtube.com/playlist?list=WL").unwrap_err().contains("never signs in"));
        assert!(link("https://www.youtube.com/playlist?list=RDaqz-KE-bpKQ").unwrap_err().contains("mix"));
    }

    #[test]
    fn a_bad_id_never_reaches_an_address() {
        for id in ["", "UC", "UCaBcDeFgHiJkLmNoPqRsTuV&x=1", "UCaBcDeFgHiJkLmNoPqRsT/..", "xxaBcDeFgHiJkLmNoPqRsTuV", "UCaBcDeFgHiJkLmNoPqRsTu\n"] { assert_eq!(feed_url(id), None, "{id}"); }
        for id in ["", "aqz-KE-bpK", "aqz-KE-bp/Q", "aqz-KE-bpKQ ", "áqz-KE-bpK"] { assert_eq!((watch_url(id), picture_url(id)), (None, None), "{id}"); }
        for id in ["", "WL", "LL", "RDaqz-KE-bpKQxx", "PL../../../../x", "--exec-something"] { assert_eq!(list_url(id), None, "{id}"); }
        assert_eq!(feed_url(UC).unwrap(), format!("https://www.youtube.com/feeds/videos.xml?channel_id={UC}"));
        assert!(watch_url("-qz-KE-bpKQ").is_some() && list_url(PL).is_some());
    }

    #[test]
    fn a_title_stays_one_line_and_never_leaves_its_folder() {
        assert_eq!(clean(" A · B\r\n- [x] C\u{2028}D\u{202e}E \t "), "A - B - [x] C D E");
        assert_eq!(clean(&"x".repeat(500)).len(), 200);
        assert_eq!(file_name("..\\..\\Windows: \"a/b\"?*|<>", "i"), "Windows a b");
        assert_eq!(file_name("Why? Because...", "i"), "Why Because");
        for bad in ["", "...", "///", "CON", "nul.mp4", "com1", "LPT9.x"] { assert_eq!(file_name(bad, "aqz-KE-bpKQ"), "aqz-KE-bpKQ", "{bad}"); }
        let once = file_name("Part 1: the \"end\" · 2", "i");
        assert_eq!(file_name(&once, "i"), once, "the same name comes out again");
    }

    #[test]
    fn channels_are_added_changed_and_removed_and_other_lines_stay() {
        let s = |id: &str, kind, name: &str| Source { id: id.into(), kind, name: name.into(), first: FIRST, most: MOST };
        let t = put_source("", &s(UC, Kind::Channel, "Night · Sky\nLab"));
        assert!(t.starts_with("# YouTube channels and playlists\n") && t.ends_with(&format!("\n- Night - Sky Lab · channel · {UC} · first 3 · most 10\n")), "{t}");
        let t = put_source(&(t + "\nA note of mine.\n"), &s(PL, Kind::Playlist, "Study channel"));
        assert_eq!(sources(&t), [s(UC, Kind::Channel, "Night - Sky Lab"), s(PL, Kind::Playlist, "Study channel")]);
        let t = put_source(&t, &Source { first: 5, most: 20, ..s(UC, Kind::Channel, "Night Sky Lab") });
        assert_eq!((sources(&t)[0].first, sources(&t)[0].most, sources(&t).len()), (5, 20, 2));
        let t = drop_source(&t, UC);
        assert!(t.contains("A note of mine.") && sources(&t) == [s(PL, Kind::Playlist, "Study channel")]);
        // Written by hand: numbers may miss or be wild, a bad id is no channel.
        let t = format!("- A · channel · {UC}\n- B · channel · UCnope\n- A again · channel · {UC}\n- C · playlist · {PL} · first 900 · most 0\n");
        let l = sources(&t);
        assert_eq!((l.len(), l[0].first, l[0].most, l[1].first, l[1].most), (2, 3, 10, 15, 1));
    }

    #[test]
    fn the_list_of_a_channel_reads_as_it_was_written() {
        let v = |id: &str, title: &str, at: &str, secs, mark| Video { id: id.into(), title: title.into(), at: at.into(), secs, mark };
        let l = [v("aqz-KE-bpKQ", "One - two", "2026-12-20 15:00", 754, Mark::None), v("-_abcdefghi", "short", "", 0, Mark::Short), v("abcdefghijk", "Long one", "2026-12-01 03:04", 3 * 3600 + 5, Mark::Long)];
        let t = write_videos("Night\nSky", &l);
        assert!(t.starts_with("# Night Sky\n") && t.contains("\n- One - two · 2026-12-20 15:00 · 12:34 · aqz-KE-bpKQ\n- short · - · - · -_abcdefghi · short\n- Long one · 2026-12-01 03:04 · 3:00:05 · abcdefghijk · long\n"), "{t}");
        assert_eq!(videos(&t), l);
        // A title that tries to be more than one line, or another line.
        let t = write_videos("x", &[v("aqz-KE-bpKQ", "Hi\n- Fake · 2026-01-01 00:00 · 1:00 · abcdefghijk", "2026-12-20 15:00", 5, Mark::None)]);
        assert_eq!(videos(&t).len(), 1);
        assert_eq!(videos(&t)[0].id, "aqz-KE-bpKQ");
        assert!(videos("- a · b\n- x · 2026-12-20 15:00 · 1:99 · aqz-KE-bpKQ\n- x · y · 1:00 · ../../../x\n").is_empty());
        assert_eq!(videos("- x · y · 1:00 · aqz-KE-bpKQ\n")[0].at, "", "a wild date counts as none");
    }

    /// One video of a made-up feed, as YouTube writes it.
    fn entry(id: &str, title: &str, at: &str, path: &str) -> String {
        format!(r#" <entry>
  <id>yt:video:{id}</id>
  <yt:videoId>{id}</yt:videoId>
  <yt:channelId>{UC}</yt:channelId>
  <title>{title}</title>
  <link rel="alternate" href="https://www.youtube.com/{path}{id}"/>
  <author><name>Night Sky Lab</name><uri>https://www.youtube.com/channel/{UC}</uri></author>
  <published>{at}</published>
  <updated>2026-12-22T10:00:00+00:00</updated>
  <media:group>
   <media:title>{title}</media:title>
   <media:content url="https://www.youtube.com/v/{id}?version=3" type="application/x-shockwave-flash" width="640" height="390"/>
   <media:thumbnail url="https://i1.ytimg.com/vi/{id}/hqdefault.jpg" width="480" height="360"/>
   <media:description>See https://www.youtube.com/shorts/other</media:description>
  </media:group>
 </entry>
"#)
    }
    fn whole(entries: &str) -> String {
        format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<feed xmlns:yt=\"http://www.youtube.com/xml/schemas/2015\" xmlns=\"http://www.w3.org/2005/Atom\">\n <title>Night Sky Lab</title>\n <published>2015-01-01T00:00:00+00:00</published>\n{entries}</feed>\n")
    }

    #[test]
    fn a_feed_gives_its_videos_and_a_mark_on_shorts() {
        let xml = whole(&[
            entry("aaaaaaaaaaa", "Rock &amp; roll · it&#39;s &quot;loud&quot;&#10;- [ ] gone &nope; &", "2026-12-20T16:30:00+01:30", "watch?v="),
            entry("bbbbbbbbbbb", "Quick one", "2026-12-19T08:00:00+00:00", "shorts/"),
            entry("../../evil!", "Bad id", "2026-12-18T08:00:00+00:00", "watch?v="),
            entry("ccccccccccc", "No date", "yesterday", "watch?v="),
        ].concat());
        let f = feed(&xml).unwrap();
        assert_eq!(f, [
            Item { id: "aaaaaaaaaaa".into(), title: r#"Rock & roll - it's "loud" - [ ] gone &nope; &"#.into(), at: "2026-12-20 15:00".into(), short: false },
            Item { id: "bbbbbbbbbbb".into(), title: "Quick one".into(), at: "2026-12-19 08:00".into(), short: true },
        ]);
        assert_eq!(plain("&amp;lt;"), "&lt;", "once, not twice");
        assert_eq!(feed(&whole("")), Ok(vec![]), "a channel with no videos");
        for n in [0, 100, xml.len() / 2, xml.len() - 3] { assert!(feed(&xml[..n]).is_err(), "cut off at {n}"); }
        assert!(feed("<html>Sorry</html>").is_err());
    }

    #[test]
    fn a_feed_joins_the_list_and_keeps_what_was_learned() {
        let i = |id: &str, title: &str, at: &str, short| Item { id: id.into(), title: title.into(), at: at.into(), short };
        let old = join(&[], &[i("aaaaaaaaaaa", "A", "2026-12-10 10:00", false), i("bbbbbbbbbbb", "B", "2026-12-12 10:00", true), i("eeeeeeeeeee", "E", "2026-12-01 10:00", false)]);
        assert_eq!(old.iter().map(|v| (v.title.as_str(), v.mark)).collect::<Vec<_>>(), [("B", Mark::Short), ("A", Mark::None), ("E", Mark::None)]);
        let learned: Vec<Video> = old.iter().cloned().map(|v| match v.title.as_str() { "A" => Video { secs: 90, ..v }, "E" => Video { mark: Mark::Kept, ..v }, _ => v }).collect();
        let now = join(&learned, &[i("ccccccccccc", "C", "2026-12-14 10:00", false), i("aaaaaaaaaaa", "A, better", "2026-12-10 10:00", false), i("eeeeeeeeeee", "E, better", "2026-12-01 10:00", false)]);
        assert_eq!(now.iter().map(|v| (v.title.as_str(), v.secs, v.mark)).collect::<Vec<_>>(), [("C", 0, Mark::None), ("B", 0, Mark::Short), ("A, better", 90, Mark::None), ("E", 0, Mark::Kept)]);
    }

    #[test]
    fn what_is_learned_of_a_video_goes_into_its_list() {
        let f = facts("{\"id\": \"aaaaaaaaaaa\", \"duration\": 754.6, \"live_status\": \"not_live\", \"filesize\": null, \"filesize_approx\": 91234567.8}\n").unwrap();
        assert_eq!(f, Facts { live: "not_live".into(), secs: 755, size: 91_234_567 });
        assert_eq!((facts("oops"), facts(""), facts(r#"{"duration":null}"#)), (None, None, Some(Facts::default())));
        let v = |id: &str, mark| Video { id: id.into(), title: "T".into(), at: "".into(), secs: 5, mark };
        let after = |mark, kind, live: &str, secs| { let mut l = vec![v("aaaaaaaaaaa", mark), v("bbbbbbbbbbb", Mark::None)]; learn(&mut l, kind, "aaaaaaaaaaa", &Facts { live: live.into(), secs, size: 0 }); assert_eq!((l[1].secs, l[1].mark), (5, Mark::None)); (l[0].secs, l[0].mark) };
        assert_eq!(after(Mark::None, Kind::Channel, "is_live", 0), (5, Mark::Live));
        assert_eq!(after(Mark::Live, Kind::Channel, "not_live", 60), (60, Mark::None), "a premiere that is over is a video");
        assert_eq!(after(Mark::Live, Kind::Channel, "was_live", 60), (60, Mark::Stream));
        assert_eq!(after(Mark::Live, Kind::Playlist, "was_live", 60), (60, Mark::None));
        assert_eq!(after(Mark::None, Kind::Playlist, "was_live", LONG + 1), (LONG + 1, Mark::Long));
        assert_eq!(after(Mark::None, Kind::Channel, "", LONG), (LONG, Mark::None));
        assert_eq!(after(Mark::Short, Kind::Channel, "not_live", 40), (40, Mark::Short));
        assert_eq!(after(Mark::Kept, Kind::Channel, "was_live", 40), (40, Mark::Kept));
    }

    #[test]
    fn yt_dlp_says_who_a_channel_is_and_what_a_playlist_holds() {
        let a = answer(&format!(r#"{{"id":"@night","title":"Night Sky Lab - Videos","channel":"Night Sky Lab","channel_id":"{UC}","entries":[{{"id":"aqz-KE-bpKQ"}}]}}"#), Kind::Channel).unwrap();
        assert_eq!((a.id.as_str(), a.name.as_str()), (UC, "Night Sky Lab"));
        assert!(answer(r#"{"id":"@night","entries":[]}"#, Kind::Channel).is_err() && answer("no json", Kind::Playlist).is_err());
        let a = answer(&format!(r#"{{"id":"{PL}","title":"Study · mix","entries":[
            {{"id":"aqz-KE-bpKQ","title":"One\n- two","duration":61.4,"live_status":null}}, null, {{"id":"abcdefghijk","title":"[Private video]","duration":null}},
            {{"id":"../../../..","title":"Bad"}}, {{"id":"aqz-KE-bpKQ","title":"Twice"}}, {{"id":"bbbbbbbbbbb","title":"A stream","duration":3600,"live_status":"was_live"}},
            {{"id":"ccccccccccc","title":"Ten hours of rain","duration":36000}}, {{"id":"ddddddddddd","title":"On air","live_status":"is_live"}}]}}"#), Kind::Playlist).unwrap();
        assert_eq!(a.name, "Study - mix");
        assert_eq!(a.videos.iter().map(|v| (v.title.as_str(), v.secs, v.mark)).collect::<Vec<_>>(), [("One - two", 61, Mark::None), ("A stream", 3600, Mark::None), ("Ten hours of rain", 36000, Mark::Long), ("On air", 0, Mark::Live)]);
        assert_eq!(about(600), 90_000_000);
    }

    #[test]
    fn a_playlist_read_again_has_its_new_order_and_loses_nothing() {
        let v = |id: &str, title: &str, secs, mark| Video { id: id.into(), title: title.into(), secs, mark, ..Video::default() };
        let old = [v("aaaaaaaaaaa", "A", 60, Mark::None), v("bbbbbbbbbbb", "B", 70, Mark::Kept), v("ccccccccccc", "C", 80, Mark::None)];
        let new = vec![v("ddddddddddd", "D", 5, Mark::None), v("bbbbbbbbbbb", "B with a new name", 70, Mark::None), v("aaaaaaaaaaa", "A2", 0, Mark::None)];
        assert_eq!(reorder(&old, new), [v("ddddddddddd", "D", 5, Mark::None), v("bbbbbbbbbbb", "B", 70, Mark::Kept), v("aaaaaaaaaaa", "A2", 60, Mark::None), v("ccccccccccc", "C", 80, Mark::None)]);
    }
}
