//! YouTube channels and playlists that the user follows. The lists are Markdown in `Life OS\media` (see logic.rs), so every
//! computer shows the same ones. The videos stay on the computer that downloaded them.
//! `progress.md` holds where he stopped and what he watched, as `Channels/<video id>`.

pub mod book;
pub mod clean;
pub mod logic;
pub mod work;

pub use work::start;

use crate::library::{allow, text};
use crate::notes::{read, root, saving, write_atomic};
use crate::youtube;
use book::{Book, By, State};
use logic::*;
use serde::Serialize;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

type R<T> = Result<T, String>;

/// `%LOCALAPPDATA%\LifeOSDesktop\youtube`: the videos of this computer, named by their ids, and nothing else of the user's.
pub(crate) fn dir() -> PathBuf { PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join(r"LifeOSDesktop\youtube") }
/// The small pictures of the videos, also of those that are not here.
fn pics() -> PathBuf { dir().join("pics") }
fn sources_file() -> PathBuf { root().join(r"media\channels.md") }
/// Only for the id of a channel or a playlist, so no other text gets into the path.
fn list_file(id: &str) -> R<PathBuf> { if source_ok(id) { Ok(root().join(r"media\channels").join(format!("{id}.md"))) } else { Err("That is not a channel or a playlist.".into()) } }

fn all_sources() -> R<Vec<Source>> { Ok(sources(&read(&sources_file())?)) }
fn list_of(id: &str) -> R<Vec<Video>> { Ok(videos(&read(&list_file(id)?)?)) }

/// Writes the list of one channel or playlist, only when it changed: OneDrive carries each write to the other computers.
fn save_list(id: &str, name: &str, list: &[Video]) -> R<()> {
    let (file, new) = (list_file(id)?, write_videos(name, list));
    if read(&file)? == new { return Ok(()); }
    write_atomic(&file, &new)
}

// ---- For the page ----

#[derive(Serialize, Debug, PartialEq)]
pub struct Shown {
    pub id: String, pub title: String, pub at: String, pub secs: u32, pub mark: Mark,
    /// Its key in progress.md, and its picture.
    pub rel: String, pub art: String,
    /// On this computer: `wait`, `here`, `failed` with why, or `gone`.
    pub state: State, pub why: String,
    pub path: String, pub size: u64,
    /// When it goes to the bin, in seconds since 1970. 0 for one that stays.
    pub leaves: i64,
}
#[derive(Serialize, Debug, PartialEq)]
pub struct Tile { pub id: String, pub kind: Kind, pub name: String, pub first: u32, pub most: u32, /** what is wrong with it */ pub why: String, pub videos: Vec<Shown> }
#[derive(Serialize, Debug, PartialEq)]
pub struct View {
    pub sources: Vec<Tile>,
    /// Videos that are here and that no channel or playlist of the list has any more.
    pub others: Vec<Shown>,
    /// The switch "Download new videos here", and when this computer last looked (seconds since 1970, 0 for never).
    pub here: bool,
    pub checked: i64,
    /// Why nothing comes now, or what does not work.
    pub note: String,
    /// The bytes the videos take here, and how many more may come.
    pub used: u64,
    pub room: u64,
}

fn shown(v: Video, b: &Book, stay: &HashSet<String>) -> Shown {
    let art = Some(pics().join(format!("{}.jpg", v.id))).filter(|p| p.is_file()).map(|p| text(&p)).unwrap_or_default();
    // The file of a kept one has this title, in the library that all computers share. Deleted there, it can come again as any other.
    let name = format!("YouTube/{}.mp4", v.title);
    let file = crate::library::media_dir().join(&name);
    if v.mark == Mark::Kept && let Ok(md) = std::fs::metadata(&file) {
        return Shown { state: State::Here, path: text(&file), size: md.len(), rel: name, id: v.id, title: v.title, at: v.at, secs: v.secs, mark: v.mark, art, why: String::new(), leaves: 0 };
    }
    let o = b.videos.get(&v.id).cloned().unwrap_or_default();
    // A file that somebody took away is not here, whatever the list says.
    let file = work::file_of(&v.id).filter(|_| o.state == State::Here).and_then(|f| Some((std::fs::metadata(&f).ok()?.len(), text(&f))));
    let state = if o.state == State::Here && file.is_none() { State::Gone } else { o.state };
    let (size, path) = file.unwrap_or_default();
    Shown { rel: format!("Channels/{}", v.id), title: v.title, at: v.at, secs: v.secs, mark: v.mark, art, state, why: o.why, path, size, leaves: if o.by == By::Channel && state == State::Here && o.watched > 0 && !stay.contains(&v.id) { o.watched + clean::STAY } else { 0 }, id: v.id }
}

/// Everything the user follows. A list that cannot be read shows its channel with no videos.
#[tauri::command(async)]
pub fn channels_list(app: tauri::AppHandle) -> R<View> {
    allow(&app, &dir());
    let b = work::book()?;
    let lists: Vec<(Source, Vec<Video>)> = all_sources()?.into_iter().map(|s| { let l = list_of(&s.id).unwrap_or_default(); (s, l) }).collect();
    let stay = clean::stay(&lists);
    let sources: Vec<Tile> = lists.into_iter().map(|(s, l)| Tile { why: b.sources.get(&s.id).map(|x| x.why.clone()).unwrap_or_default(), videos: l.into_iter().map(|v| shown(v, &b, &stay)).collect(), id: s.id, kind: s.kind, name: s.name, first: s.first, most: s.most }).collect();
    let has = |id: &str| sources.iter().any(|s| s.videos.iter().any(|v| v.id == id));
    let others = b.videos.iter().filter(|(id, o)| o.state == State::Here && !has(id)).map(|(id, o)| {
        // The list of a channel stays when the user stops following it, and it has the title.
        let known = list_of(&o.of).unwrap_or_default().into_iter().find(|v| v.id == *id);
        shown(known.unwrap_or_else(|| Video { id: id.clone(), title: id.clone(), at: String::new(), secs: 0, mark: Mark::None }), &b, &stay)
    }).filter(|v| !v.path.is_empty()).collect();
    let (used, free) = work::space();
    Ok(View { used, room: clean::room(used, free), others, sources, here: b.here == Some(true), checked: b.sources.values().map(|s| s.checked).max().unwrap_or(0), note: work::doing().note })
}

/// What comes now, and a number that changes when the page should read everything again.
#[derive(Serialize, Debug)]
pub struct Going { #[serde(flatten)] pub doing: work::Doing, pub stamp: u64 }

#[tauri::command(async)]
pub fn channels_now() -> Going { Going { doing: work::doing(), stamp: crate::notes::mtime(&work::book_file()).wrapping_add(crate::notes::mtime(&sources_file())) } }

/// What a link would bring: shown before the user says yes.
#[derive(Serialize, Debug, Clone)]
pub struct Look { pub id: String, pub kind: Kind, pub name: String, /** how many videos of a playlist can come */ pub count: usize, /** about how many bytes they take */ pub size: u64, /** how many may still come */ pub room: u64, /** he follows it already */ pub had: bool }

/// The last answer, so adding takes the name and the videos from here and never from the page.
static LOOKED: Mutex<Option<Answer>> = Mutex::new(None);
fn looked() -> std::sync::MutexGuard<'static, Option<Answer>> { LOOKED.lock().unwrap_or_else(|e| e.into_inner()) }

/// Finds the channel or the playlist behind a link. A channel by its name needs yt-dlp once, for the id.
#[tauri::command(async)]
pub fn channels_look(link: String) -> R<Look> {
    let ask = |url: &str, more: &[&str], kind| {
        let mut a = vec!["-J", "--flat-playlist"];
        a.extend(more);
        youtube::ask(&a, url, false, Duration::from_secs(120)).map_err(|e| youtube::explain(&e)).and_then(|t| answer(&t, kind))
    };
    let (found, kind) = match logic::link(&link)? {
        Link::Video(_) => return Err("That is one video, not a channel or a playlist.".into()),
        Link::Playlist(id) => (ask(&list_url(&id).ok_or("That is not a playlist.")?, &[], Kind::Playlist)?, Kind::Playlist),
        Link::Named(url) => (Answer { videos: vec![], ..ask(&url, &["--playlist-items", "1"], Kind::Channel)? }, Kind::Channel),
        Link::Channel(id) => {
            let url = format!("https://www.youtube.com/channel/{id}/videos");
            (Answer { videos: vec![], ..ask(&url, &["--playlist-items", "1"], Kind::Channel)? }, Kind::Channel)
        }
    };
    let come: Vec<&Video> = found.videos.iter().filter(|v| v.mark == Mark::None).collect();
    let (used, free) = work::space();
    let l = Look { room: clean::room(used, free), id: found.id.clone(), kind, name: found.name.clone(), count: come.len(), size: about(come.iter().map(|v| u64::from(v.secs)).sum()), had: all_sources()?.iter().any(|s| s.id == found.id) };
    *looked() = Some(found);
    Ok(l)
}

/// Follows what `channels_look` found last.
#[tauri::command(async)]
pub fn channels_add(id: String) -> R<()> {
    let found = looked().clone().filter(|a| a.id == id && source_ok(&id)).ok_or("Paste the link again.")?;
    let kind = if channel_ok(&id) { Kind::Channel } else { Kind::Playlist };
    {
        let _saving = saving();
        let had = read(&sources_file())?;
        if kind == Kind::Playlist { save_list(&id, &found.name, &reorder(&list_of(&id)?, found.videos))?; }
        let old = sources(&had);
        if !old.iter().any(|s| s.id == id) { write_atomic(&sources_file(), &put_source(&had, &Source { id: id.clone(), kind, name: found.name, first: FIRST, most: MOST }))?; }
        // The computer where the first one is added downloads the new videos. The others have the switch.
        let list = list_of(&id)?;
        work::change(|b| {
            if old.is_empty() && b.here.is_none() { b.here = Some(true); }
            b.asked = true;
            if kind == Kind::Playlist { b.all(&id, &list); } // he pressed "Download all"
        })?;
    }
    work::wake();
    Ok(())
}

/// The switch "Download new videos here", for this computer alone.
#[tauri::command(async)]
pub fn channels_here(on: bool) -> R<()> {
    work::change(|b| { b.here = Some(on); if !on { b.stop(None); } })?;
    if on { work::wake(); }
    Ok(())
}

/// Downloads one video that the user pressed Download for. It never goes by itself.
#[tauri::command(async)]
pub fn channels_get(id: String) -> R<()> {
    let of = all_sources()?.into_iter().find(|s| list_of(&s.id).is_ok_and(|l| l.iter().any(|v| v.id == id))).ok_or("That video is not in the lists any more.")?;
    youtube::ytdlp().ok_or(youtube::MISSING)?;
    work::change(|b| { work::look_for_files(b); b.want(&id, &of.id, By::Hand) })?;
    work::wake();
    Ok(())
}

/// "Download all" of a playlist, on this computer.
#[tauri::command(async)]
pub fn channels_all(id: String) -> R<()> {
    let list = list_of(&id)?;
    youtube::ytdlp().ok_or(youtube::MISSING)?;
    work::change(|b| { work::look_for_files(b); b.all(&id, &list) })?;
    work::wake();
    Ok(())
}

/// Deletes a video of this computer. It goes to the Windows bin, and comes back only with Download.
#[tauri::command(async)]
pub fn channels_drop(id: String) -> R<()> {
    let file = clean::file(&dir(), &id).ok_or("That video is not on this computer any more.")?;
    work::bin(&file)?;
    work::change(|b| b.left(&id))
}

/// Moves a video into `02_Files\Media\YouTube` under its title, where the downloads by hand are. It never goes by itself.
#[tauri::command(async)]
pub fn channels_keep(id: String) -> R<()> {
    let from = clean::file(&dir(), &id).ok_or("That video is not on this computer any more.")?;
    // First it is the user's, so whatever goes wrong after this, nothing cleans it.
    let of = work::change(|b| b.videos.get_mut(&id).map(|o| { o.by = By::Hand; o.of.clone() }))?.ok_or("That video is not in the list of this computer.")?;
    let with: Vec<(String, String)> = all_sources()?.into_iter().map(|s| (s.id, s.name)).chain([(of, String::new())]).collect();
    let title = with.iter().find_map(|(s, _)| list_of(s).ok()?.into_iter().find(|v| v.id == id)).map(|v| v.title).unwrap_or_default();
    let folder = crate::library::media_dir().join("YouTube");
    std::fs::create_dir_all(&folder).map_err(|e| format!("Could not make the YouTube folder: {e}"))?;
    let to = crate::library::free_name(&folder, &format!("{}.mp4", file_name(&title, &id)));
    if std::fs::rename(&from, &to).is_err() {
        // Another disk: a whole copy first, then the old one goes.
        let part = to.with_extension("part");
        std::fs::copy(&from, &part).and_then(|_| std::fs::rename(&part, &to)).map_err(|e| { let _ = std::fs::remove_file(&part); format!("Could not move it: {e}") })?;
        let _ = std::fs::remove_file(&from);
    }
    let _ = std::fs::copy(pics().join(format!("{id}.jpg")), to.with_extension("jpg"));
    let name = crate::library::stem(&to);
    {
        let _saving = saving();
        for (s, source) in with.iter().filter(|(_, name)| !name.is_empty()) {
            let mut l = list_of(s)?;
            for v in l.iter_mut().filter(|v| v.id == id) { v.mark = Mark::Kept; v.title = name.clone(); }
            save_list(s, source, &l)?;
        }
        work::change(|b| b.left(&id))?;
    }
    // Where he stopped goes with it.
    let was = crate::library::progress_list()?.into_iter().find(|p| p.rel == format!("Channels/{id}"));
    was.map_or(Ok(()), |p| crate::library::progress_set(format!("YouTube/{name}.mp4"), p.pos, p.done))
}

/// Stops the videos that still wait: all of a channel or a playlist, or one that the user asked for.
#[tauri::command(async)]
pub fn channels_stop(id: String) -> R<()> {
    work::change(|b| if source_ok(&id) { b.stop(Some(&id)) } else if let Some(o) = b.videos.get_mut(&id).filter(|o| o.state == State::Wait) { o.state = State::Gone })
}

/// The two numbers of a channel. What is not given stays.
#[tauri::command(async)]
pub fn channels_set(id: String, first: Option<u32>, most: Option<u32>) -> R<()> {
    let _saving = saving();
    let had = read(&sources_file())?;
    let s = sources(&had).into_iter().find(|s| s.id == id).ok_or("That channel is not in the list any more.")?;
    write_atomic(&sources_file(), &put_source(&had, &Source { first: first.unwrap_or(s.first).min(15), most: most.unwrap_or(s.most).clamp(1, 100), ..s }))
}

/// Stops following. The line waits in the bin for Undo, and the videos stay where they are.
#[tauri::command(async)]
pub fn channels_remove(id: String) -> R<String> {
    let _saving = saving();
    let key = crate::recycle::cut(&sources_file(), "deleted in Life OS watch", || write_atomic(&sources_file(), &drop_source(&read(&sources_file())?, &id)))?;
    let _ = work::change(|b| { b.stop(Some(&id)); b.sources.remove(&id) }); // when he follows it again, its newest videos come again
    Ok(key)
}

/// For fuzz.rs: what this module does with the text of a file.
#[cfg(test)]
pub(crate) fn shake(g: &mut crate::fuzz::Gen, t: &str) {
    let w = g.word();
    g.run("link", || drop(link(&w)));
    g.run("words", || { clean(&w); file_name(&w, &w); });
    let all = g.run("sources", || sources(t)).unwrap_or_default();
    if let Some(s) = all.first() { g.edit("put_source", t, 1, || Ok(put_source(t, s))); }
    let v = g.run("videos", || videos(t)).unwrap_or_default();
    g.run("write_videos", || drop(write_videos(&w, &v)));
    g.run("feed", || drop(feed(t)));
    g.run("json", || { facts(t); drop(answer(t, Kind::Channel)); });
}
