//! What plays in any player on this PC, as Windows itself lists it for the media keys.
//! Windows says when something changes, so nothing is asked in a loop. It listens only while a page shows it.
//! It stays in memory: no file, no log, no Search, and no phone. Life OS plays films and songs too and is not in this list.

use super::R;
use crate::updates::net;
use base64::Engine;
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, sync::{atomic::{AtomicU32, Ordering::Relaxed}, mpsc, LazyLock, Mutex, MutexGuard}, time::Duration};
use tauri::Emitter;
use windows::Foundation::TypedEventHandler;
use windows::Media::Control::{GlobalSystemMediaTransportControlsSession as Session, GlobalSystemMediaTransportControlsSessionManager as Manager, GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status};
use windows::Storage::Streams::DataReader;

/// The page hears this with the whole list each time something changed.
const HEARD: &str = "music-now";
/// Stands at the end of the title that Life OS gives Windows for its own sound (`src/lib/media/player.svelte.ts`): a letter nobody sees.
const OURS: char = '\u{2063}';
const COVER_MAX: u64 = 4 << 20;

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Default)]
#[serde(default)]
pub struct Can { pub play: bool, pub pause: bool, pub next: bool, pub prev: bool }
/// `pos` and `len` in seconds; `pos` was true at `at`, in ms since 1970. `len` is 0 when the player does not tell its time.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Player { pub id: String, pub app: String, pub title: String, pub artist: String, pub album: String, /** for `music_now_cover` */ pub cover: String, pub playing: bool, pub pos: f64, pub len: f64, pub at: u64, pub rate: f64, pub can: Can }

// ---- Rules ----

/// Is this our own sound? Windows may list the web view under its own name, so its words are looked at too.
fn ours(id: &str, title: &str, artist: &str) -> bool {
    let id = id.to_lowercase();
    ["life-os", "lifeos", "life os"].iter().any(|n| id.contains(n)) || title.contains(OURS) || artist.contains(OURS)
        || artist == "tauri.localhost" || ((id.contains("webview") || id.is_empty()) && title.ends_with("Life OS"))
}

/// A name for the few players whose number says nothing, and the plain part of any other: `SpotifyAB.SpotifyMusic_x!Spotify` is Spotify.
fn named(id: &str) -> String {
    let low = id.to_lowercase();
    for (part, name) in [("spotify", "Spotify"), ("cinhimbnkkaeohfgghhklpknlkffjgod", "YouTube Music"), ("applemusic", "Apple Music"), ("zunemusic", "Media Player"), ("zunevideo", "Films & TV"), ("msedge", "Edge"), ("microsoftedge", "Edge"),
        ("chrome", "Chrome"), ("308046b0af4a39cb", "Firefox"), ("firefox", "Firefox"), ("tidal", "TIDAL"), ("deezer", "Deezer"), ("vlc", "VLC")] {
        if low.contains(part) { return name.into(); }
    }
    let end = id.rsplit(['!', '\\', '/']).next().unwrap_or(id);
    let end = end.strip_suffix(".exe").or_else(|| end.strip_suffix(".EXE")).unwrap_or(end);
    let name = net::plain(end.rsplit('.').next().unwrap_or(end), 40);
    let odd = name.chars().count() < 2 || name.eq_ignore_ascii_case("app") || (name.len() > 12 && name.bytes().all(|b| b.is_ascii_hexdigit()));
    let mut rest = name.chars(); // letters, never bytes: "École" begins with two of those
    match rest.next() { Some(first) if !odd => first.to_uppercase().collect::<String>() + rest.as_str(), _ => "Another player".into() }
}

/// The one that plays comes first, then the one that Windows holds for the present one, then as Windows lists them.
fn sort(list: &mut [Player], first: &str) { list.sort_by_key(|p| (!p.playing, p.id != first)); }

/// Windows counts time in tenths of a microsecond, and days from 1601.
fn secs(t: i64) -> f64 { (t as f64 / 1e7).max(0.0) }
fn ms(t: i64) -> u64 { u64::try_from(t / 10_000 - 11_644_473_600_000).unwrap_or(0) }

// ---- Windows ----

/// The answer of a player, or nothing after 3 seconds: one that hangs must not hold up the others.
macro_rules! soon {
    ($op:expr) => {{
        let (tx, rx) = mpsc::channel();
        $op.ok().and_then(|op| { op.when(move |_| { let _ = tx.send(()); }).ok()?; rx.recv_timeout(Duration::from_secs(3)).ok()?; op.GetResults().ok() })
    }};
}

/// What changed: the list of players, a song, or only the time and the buttons.
#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Ring { Time, Song, All }
struct Heard { of: Session, tokens: [Option<i64>; 3] }
impl Drop for Heard {
    fn drop(&mut self) {
        let [a, b, c] = self.tokens;
        if let Some(t) = a { let _ = self.of.RemoveMediaPropertiesChanged(t); }
        if let Some(t) = b { let _ = self.of.RemovePlaybackInfoChanged(t); }
        if let Some(t) = c { let _ = self.of.RemoveTimelinePropertiesChanged(t); }
    }
}
struct Watch { manager: Manager, tokens: [Option<i64>; 2], heard: Vec<Heard>, ring: mpsc::Sender<Ring>, last: Vec<Player> }
impl Drop for Watch {
    fn drop(&mut self) {
        if let Some(t) = self.tokens[0] { let _ = self.manager.RemoveSessionsChanged(t); }
        if let Some(t) = self.tokens[1] { let _ = self.manager.RemoveCurrentSessionChanged(t); }
    }
}
static WATCH: Mutex<Option<Watch>> = Mutex::new(None);
/// Goes up each time the page stops listening. An answer that was still on its way then begins to listen to nothing.
static STOPS: AtomicU32 = AtomicU32::new(0);
fn watch() -> MutexGuard<'static, Option<Watch>> { WATCH.lock().unwrap_or_else(|e| e.into_inner()) }

/// The words and the cover of each player, and the covers themselves under a short name: the page asks for one only once.
#[derive(Default)]
struct Kept { words: HashMap<String, (String, String, String, String)>, covers: Vec<(String, String)>, names: HashMap<String, String> }
static KEPT: LazyLock<Mutex<Kept>> = LazyLock::new(Mutex::default);
fn kept() -> MutexGuard<'static, Kept> { KEPT.lock().unwrap_or_else(|e| e.into_inner()) }

fn manager() -> Option<Manager> { soon!(Manager::RequestAsync()) }
/// The players with a name each. Two windows of one program get a number.
fn sessions(m: &Manager) -> Vec<(String, Session)> {
    let mut n: HashMap<String, u32> = HashMap::new();
    let list: Vec<Session> = m.GetSessions().map(|v| v.into_iter().collect()).unwrap_or_default();
    list.into_iter().filter_map(|s| {
        let id = s.SourceAppUserModelId().ok()?.to_string();
        let k = n.entry(id.clone()).and_modify(|k| *k += 1).or_insert(1);
        Some((if *k > 1 { format!("{id}#{k}") } else { id }, s))
    }).collect()
}

/// The name that Windows shows for a program, as in the Start menu.
fn shell_name(id: &str) -> Option<String> {
    use windows::Win32::System::Com::{CoInitializeEx, CoTaskMemFree, IBindCtx, COINIT_MULTITHREADED};
    use windows::Win32::UI::Shell::{IShellItem, SHCreateItemFromParsingName, SIGDN_NORMALDISPLAY};
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let item: IShellItem = SHCreateItemFromParsingName(&windows::core::HSTRING::from(format!(r"shell:AppsFolder\{id}")), None::<&IBindCtx>).ok()?;
        let p = item.GetDisplayName(SIGDN_NORMALDISPLAY).ok()?;
        let name = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as _));
        name.map(|n| net::plain(&n, 40)).filter(|n| !n.is_empty() && n != id)
    }
}

fn picture(props: &windows::Media::Control::GlobalSystemMediaTransportControlsSessionMediaProperties) -> Option<(String, String)> {
    let stream = soon!(props.Thumbnail().ok()?.OpenReadAsync())?;
    let size = stream.Size().ok().filter(|n| (1..=COVER_MAX).contains(n))? as u32;
    let r = DataReader::CreateDataReader(&stream.GetInputStreamAt(0).ok()?).ok()?;
    soon!(r.LoadAsync(size))?;
    let mut b = vec![0u8; r.UnconsumedBufferLength().ok()? as usize];
    r.ReadBytes(&mut b).ok()?;
    let kind = match crate::covers::kind(&b) { Some("jpg") => "jpeg", Some(k) => k, None if b.starts_with(b"BM") => "bmp", None => return None };
    let data = format!("data:image/{kind};base64,{}", base64::engine::general_purpose::STANDARD.encode(&b));
    Some((net::id("now", &data), data))
}

fn read(m: &Manager, list: &[(String, Session)], song: bool) -> Vec<Player> {
    let mut out = vec![];
    for (id, s) in list {
        let had = kept().words.get(id).cloned().filter(|_| !song);
        let (title, artist, album, cover) = had.unwrap_or_else(|| {
            let Some(p) = soon!(s.TryGetMediaPropertiesAsync()) else { return Default::default() };
            let word = |h: windows::core::Result<windows::core::HSTRING>| h.map(|h| h.to_string()).unwrap_or_default();
            let (title, artist) = (word(p.Title()), word(p.Artist()));
            // Our own sound is known by its marks, so its words are looked at before they are made plain.
            let words = if ours(id, &title, &artist) { (OURS.to_string(), String::new(), String::new(), String::new()) } else {
                let cover = picture(&p);
                let key = cover.as_ref().map(|c| c.0.clone()).unwrap_or_default();
                if let Some(c) = cover { let mut k = kept(); if !k.covers.iter().any(|x| x.0 == c.0) { k.covers.push(c); if k.covers.len() > 8 { k.covers.remove(0); } } }
                (net::plain(&title, 200), net::plain(&artist, 200), net::plain(&word(p.AlbumTitle()), 200), key)
            };
            kept().words.insert(id.clone(), words.clone());
            words
        });
        if title == OURS.to_string() || title.is_empty() { continue; } // without a title there is nothing to show
        let Ok(info) = s.GetPlaybackInfo() else { continue };
        let is = |b: windows::core::Result<bool>| b.unwrap_or(false);
        let c = info.Controls().ok();
        let (can, both) = c.map(|c| (Can { play: is(c.IsPlayEnabled()), pause: is(c.IsPauseEnabled()), next: is(c.IsNextEnabled()), prev: is(c.IsPreviousEnabled()) }, is(c.IsPlayPauseToggleEnabled()))).unwrap_or_default();
        let t = s.GetTimelineProperties().ok();
        let (start, end, pos, at) = t.map(|t| (t.StartTime().map_or(0, |x| x.Duration), t.EndTime().map_or(0, |x| x.Duration), t.Position().map_or(0, |x| x.Duration), t.LastUpdatedTime().map_or(0, |x| x.UniversalTime))).unwrap_or_default();
        let plain = id.split('#').next().unwrap_or(id);
        let app = { let known = kept().names.get(plain).cloned(); known.unwrap_or_else(|| { let n = shell_name(plain).unwrap_or_else(|| named(plain)); kept().names.insert(plain.into(), n.clone()); n }) };
        let rate = info.PlaybackRate().and_then(|r| r.Value()).ok().filter(|r| (0.1..=8.0).contains(r)).unwrap_or(1.0);
        out.push(Player { id: id.clone(), app, title, artist, album, cover, playing: info.PlaybackStatus().is_ok_and(|s| s == Status::Playing), pos: secs(pos - start), len: secs(end - start), at: ms(at), rate, can: Can { play: can.play || both, pause: can.pause || both, ..can } });
    }
    let first = m.GetCurrentSession().and_then(|s| s.SourceAppUserModelId()).map(|h| h.to_string()).unwrap_or_default();
    sort(&mut out, &first);
    out
}

/// Listens to each player that is there now.
fn listen(w: &mut Watch, list: &[(String, Session)]) {
    w.heard.clear();
    for (_, s) in list {
        let (a, b, c) = (w.ring.clone(), w.ring.clone(), w.ring.clone());
        w.heard.push(Heard { tokens: [
            s.MediaPropertiesChanged(&TypedEventHandler::new(move |_, _| { let _ = a.send(Ring::Song); Ok(()) })).ok(),
            s.PlaybackInfoChanged(&TypedEventHandler::new(move |_, _| { let _ = b.send(Ring::Time); Ok(()) })).ok(),
            s.TimelinePropertiesChanged(&TypedEventHandler::new(move |_, _| { let _ = c.send(Ring::Time); Ok(()) })).ok(),
        ], of: s.clone() });
    }
}

/// Waits for Windows to say something, and ends when nobody listens any more: then the last sender is gone.
fn wait(app: tauri::AppHandle, rx: mpsc::Receiver<Ring>) {
    while let Ok(mut what) = rx.recv() {
        std::thread::sleep(Duration::from_millis(60)); // a new song rings three or four times
        while let Ok(r) = rx.try_recv() { if r > what { what = r; } }
        let Some(m) = watch().as_ref().map(|w| w.manager.clone()) else { return };
        let list = sessions(&m);
        if what == Ring::All && let Some(w) = watch().as_mut() { listen(w, &list); }
        let now = read(&m, &list, what > Ring::Time);
        let mut w = watch();
        let Some(w) = w.as_mut() else { return };
        if w.last != now { w.last = now.clone(); let _ = app.emit(HEARD, now); }
    }
}

/// A song plays: in a music player, or in Life OS itself. A film or a call in a browser is none. Asked now and then, so it holds the list of Windows open.
pub(crate) fn song() -> bool {
    static LIST: Mutex<Option<Manager>> = Mutex::new(None);
    if made_up().is_some() { return false; }
    let m = { let mut l = LIST.lock().unwrap_or_else(|e| e.into_inner()); if l.is_none() { *l = manager(); } l.clone() };
    let Some(m) = m else { return false };
    m.GetSessions().is_ok_and(|v| v.into_iter().any(|s| {
        if !s.GetPlaybackInfo().and_then(|i| i.PlaybackStatus()).is_ok_and(|s| s == Status::Playing) { return false; }
        let id = s.SourceAppUserModelId().map(|h| h.to_string()).unwrap_or_default();
        plays_music(&id) || ours(&id, "", "") && soon!(s.TryGetMediaPropertiesAsync()).and_then(|p| p.Title().ok()).is_some_and(|t| t.to_string().contains(OURS))
    }))
}
fn plays_music(id: &str) -> bool { ["Spotify", "YouTube Music", "Apple Music", "Media Player", "TIDAL", "Deezer"].contains(&named(id).as_str()) || ["foobar", "winamp", "musicbee", "aimp", "itunes"].iter().any(|n| id.to_lowercase().contains(n)) }

// ---- The test window ----

/// It never shows what really plays: its players stand in a file, and a press changes that file.
fn made_up() -> Option<std::path::PathBuf> { net::fake().map(|d| d.join("music-now.json")) }
fn made_up_list(f: &std::path::Path) -> Vec<Player> {
    let mut v: Vec<Player> = std::fs::read_to_string(f).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    sort(&mut v, "");
    v
}

// ---- Commands ----

/// The players now, and from here on each change comes as an event, until `music_now_stop`.
#[tauri::command(async)]
pub fn music_now(app: tauri::AppHandle) -> Vec<Player> {
    if let Some(f) = made_up() { return made_up_list(&f); }
    let stops = STOPS.load(Relaxed);
    let Some(m) = watch().as_ref().map(|w| w.manager.clone()).or_else(manager) else { return vec![] };
    let list = sessions(&m);
    let now = read(&m, &list, true);
    let mut at = watch();
    if at.is_none() && STOPS.load(Relaxed) == stops {
        let (ring, rx) = mpsc::channel();
        let (a, b) = (ring.clone(), ring.clone());
        let mut w = Watch { tokens: [
            m.SessionsChanged(&TypedEventHandler::new(move |_, _| { let _ = a.send(Ring::All); Ok(()) })).ok(),
            m.CurrentSessionChanged(&TypedEventHandler::new(move |_, _| { let _ = b.send(Ring::Time); Ok(()) })).ok(),
        ], manager: m, heard: vec![], ring, last: vec![] };
        listen(&mut w, &list);
        *at = Some(w);
        std::thread::spawn(move || wait(app, rx));
    }
    if let Some(w) = at.as_mut() { w.last = now.clone(); }
    now
}

/// No page shows it any more: Windows is told to stop, and what was heard is forgotten.
#[tauri::command(async)]
pub fn music_now_stop() {
    // Counted and taken in one go: `music_now` looks at the number while it holds the same lock.
    let was = { let mut w = watch(); STOPS.fetch_add(1, Relaxed); w.take() };
    drop(was);
    let mut k = kept();
    k.words.clear();
    k.covers.clear();
}

/// The cover that belongs to a player's `cover`, as a `data:` picture. "" when it is gone.
#[tauri::command(async)]
pub fn music_now_cover(key: String) -> String { kept().covers.iter().find(|c| c.0 == key).map(|c| c.1.clone()).unwrap_or_default() }

/// "play", "pause", "next" or "prev" in one player. Returns whose it was.
#[tauri::command(async)]
pub fn music_now_do(app: tauri::AppHandle, id: String, what: String) -> R<String> {
    if !["play", "pause", "next", "prev"].contains(&what.as_str()) { return Err("Unknown button".into()); }
    if let Some(f) = made_up() {
        let mut v = made_up_list(&f);
        let p = v.iter_mut().find(|p| p.id == id).ok_or(NOBODY)?;
        let id = p.id.clone();
        match what.as_str() { "play" => p.playing = true, "pause" => p.playing = false, _ => p.title = format!("{} {what}", p.title) }
        std::fs::write(&f, serde_json::to_string(&v).unwrap_or_default()).map_err(|e| e.to_string())?;
        let _ = app.emit(HEARD, made_up_list(&f));
        return Ok(id);
    }
    let m = watch().as_ref().map(|w| w.manager.clone()).or_else(manager).ok_or(NOBODY)?;
    let list = sessions(&m);
    let s = &list.iter().find(|s| s.0 == id).ok_or("That player is closed.")?.1;
    let done = match what.as_str() { "play" => soon!(s.TryPlayAsync()), "pause" => soon!(s.TryPauseAsync()), "next" => soon!(s.TrySkipNextAsync()), _ => soon!(s.TrySkipPreviousAsync()) };
    if done == Some(true) { Ok(id) } else { Err("The player did not answer.".into()) }
}
const NOBODY: &str = "No player is open.";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn our_own_sound_is_not_another_player() {
        for (id, title, artist) in [("life-os.exe", "Heat", ""), ("app.lifeos.desktop", "Heat", ""), (r"C:\x\life-os\msedgewebview2.exe", "x", ""), ("msedgewebview2.exe", "Low Tide\u{2063}", "Ana"), ("msedgewebview2.exe", "Watch · Life OS", ""), ("x", "Watch", "tauri.localhost")] { assert!(ours(id, title, artist), "{id} {title}"); }
        for (id, title, artist) in [("Spotify.exe", "Life", "Ana"), ("Chrome", "How to build a Life OS", "Ana"), ("msedgewebview2.exe", "A call", "Teams"), ("", "Song", "")] { assert!(!ours(id, title, artist), "{id} {title}"); }
    }

    #[test]
    fn a_player_has_a_name_people_know() {
        for (id, name) in [("Spotify.exe", "Spotify"), ("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify", "Spotify"), ("Chrome", "Chrome"), ("MSEdge", "Edge"), ("308046B0AF4A39CB", "Firefox"), ("Microsoft.ZuneMusic_8wekyb3d8bbwe!Microsoft.ZuneMusic", "Media Player"), (r"C:\Tools\foobar2000.exe", "Foobar2000"), ("Some.Player_abc!App", "Another player"), ("", "Another player"), ("AB12CD34EF56AB12", "Another player"), (r"C:\Tools\école.exe", "École"), ("École", "École"), ("É", "Another player"), ("音楽", "音楽"), ("ßa", "SSa")] { assert_eq!(named(id), name, "{id}"); }
    }

    #[test]
    fn the_cat_dances_to_songs_and_not_to_a_lecture() {
        assert!(["SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify", "Spotify.exe", r"C:\Tools\foobar2000.exe"].iter().all(|id| plays_music(id)));
        assert!(["Chrome", "MSEdge", "308046B0AF4A39CB", "VLC", ""].iter().all(|id| !plays_music(id)));
    }

    #[test]
    fn the_one_that_plays_is_first() {
        let p = |id: &str, playing| Player { id: id.into(), playing, ..Default::default() };
        let mut v = vec![p("a", false), p("b", false), p("c", true), p("d", true)];
        sort(&mut v, "b");
        assert_eq!(v.iter().map(|p| p.id.as_str()).collect::<String>(), "cdba".chars().map(|c| if c == 'b' { 'b' } else { c }).collect::<String>());
        assert_eq!((secs(15_000_000), secs(-5), ms(116_444_736_000_000_000), ms(0)), (1.5, 0.0, 0, 0));
    }
}
