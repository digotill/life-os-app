//! The owner's playlists, one readable file each in `Life OS\media\playlists`. A line is a song by its name, not a file: it plays when a
//! song of that name is in the chosen folders, on either computer, and one that is missing waits there until it comes.
//!   `# Morning run`  `From: https://music.youtube.com/playlist?list=...`
//!   `- Low Tide · by Ana Lima · album Harbour · link https://...`
//! The name of the file stays when the playlist gets another name.
//! For Jarvis: `make`, `add`, and for Undo `drop_list` and `take_out`.

use super::{link, name_of, place, R};
use crate::home::{clean, edit, entries, join, lines, remove_at, segments, set_title};
use crate::notes::{read, root, saving, write_atomic};
use crate::updates::net::norm;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// So many songs one playlist holds.
pub(super) const MOST: usize = 5000;

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone, Default)]
#[serde(default)]
pub struct Track { pub title: String, pub artist: String, pub album: String, /** where it can be heard, "" for none */ pub link: String }
#[derive(Serialize, Debug, PartialEq, Clone)]
pub struct Item { pub line: usize, pub raw: String, #[serde(flatten)] pub track: Track }
#[derive(Serialize, Debug, PartialEq, Clone)]
pub struct Playlist { pub id: String, pub name: String, /** the link it came from, "" for one of his own */ pub from: String, pub songs: Vec<Item> }
/// What `add` wrote: the lines, for `take_out`.
#[derive(Serialize, Debug, PartialEq, Clone, Default)]
pub struct Added { pub lines: Vec<String>, /** they were in it already */ pub had: usize }

fn dir() -> PathBuf { root().join("media").join("playlists") }
fn path(dir: &Path, id: &str) -> R<PathBuf> {
    if id.is_empty() || id.starts_with(['_', '.']) || crate::plan::file_stem(id) != id { return Err("There is no such playlist.".into()); }
    Ok(dir.join(format!("{id}.md")))
}
fn there(dir: &Path, id: &str) -> R<PathBuf> { path(dir, id).and_then(|p| if p.is_file() { Ok(p) } else { Err("This playlist is not there any more.".into()) }) }

fn line_of(t: &Track) -> Option<String> {
    let short = |s: &str| clean(s).chars().take(200).collect::<String>().trim().to_string();
    let title = short(&t.title);
    if title.is_empty() { return None; }
    let mut l = format!("- {title}");
    for (mark, v) in [("by", short(&t.artist)), ("album", short(&t.album)), ("link", link(&t.link).unwrap_or_default())] { if !v.is_empty() { l += &format!(" · {mark} {v}"); } }
    Some(l)
}

fn parse(id: &str, t: &str) -> Playlist {
    let head = |k: &str| t.lines().take_while(|l| crate::notes::item(l).is_none()).find_map(|l| l.strip_prefix(k)).map(|s| s.trim().to_string()).unwrap_or_default();
    let name = head("# ");
    let songs = entries(t).into_iter().filter_map(|e| {
        let parts = segments(&e.text);
        // The first part is the title, also when it reads like something else.
        let (title, rest) = parts.split_first()?;
        let said = |mark: &str| rest.iter().find_map(|p| p.strip_prefix(mark)).map(|s| s.trim().to_string()).unwrap_or_default();
        Some(Item { line: e.line, raw: e.raw.clone(), track: Track { title: title.to_string(), artist: said("by "), album: said("album "), link: link(&said("link ")).unwrap_or_default() } })
    }).collect();
    Playlist { name: if name.is_empty() { id.into() } else { name }, id: id.into(), from: link(&head("From:")).unwrap_or_default(), songs }
}

fn same(t: &Track) -> (String, String, String) { (norm(&t.title), norm(&t.artist), norm(&t.album)) }

/// The songs go under the last one. One that is in the playlist already, with the same artist and album, is not added again.
fn put(t: &str, songs: &[Track]) -> R<(String, Added)> {
    let had = parse("", t).songs;
    let mut seen: std::collections::HashSet<_> = had.iter().map(|i| same(&i.track)).collect();
    let mut out = Added::default();
    for s in songs { if let Some(l) = line_of(s) { if seen.insert(same(&parse("", &l).songs[0].track)) { out.lines.push(l); } else { out.had += 1; } } }
    if had.len() + out.lines.len() > MOST { return Err(format!("A playlist holds {MOST} songs at most.")); }
    let mut v = lines(t);
    let at = match had.last() { Some(i) => i.line + 1, None => { while v.last().is_some_and(|l| l.trim().is_empty()) { v.pop(); } v.push(String::new()); v.len() } };
    v.splice(at..at, out.lines.iter().cloned());
    Ok((join(&v), out))
}

fn make_in(dir: &Path, name: &str, songs: &[Track], from: &str) -> R<String> {
    let name = name_of(name)?;
    let stem = crate::plan::file_stem(name.trim_start_matches(['_', '.', ' ']));
    let stem = if stem.is_empty() { "Playlist".to_string() } else { stem };
    let id = (1..).map(|n| if n == 1 { stem.clone() } else { format!("{stem} ({n})") }).find(|i| !dir.join(format!("{i}.md")).exists()).unwrap_or_default();
    let head = format!("# {name}\n{}", link(from).map(|l| format!("\nFrom: {l}\n")).unwrap_or_default());
    let (text, _) = put(&head, songs)?;
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    write_atomic(&path(dir, &id)?, &text)?;
    Ok(id)
}

fn add_in(dir: &Path, id: &str, songs: &[Track]) -> R<Added> {
    let (p, mut out) = (there(dir, id)?, Added::default());
    edit(&p, "", |t| { let (new, a) = put(t, songs)?; out = a; Ok(new) })?;
    Ok(out)
}

/// Undo of `add`: each line goes once, the last one like it.
fn take_in(dir: &Path, id: &str, gone: &[String]) -> R<()> {
    edit(&there(dir, id)?, "", |t| {
        let mut v = lines(t);
        for g in gone { if let Some(i) = v.iter().rposition(|l| l == g) { v.remove(i); } }
        Ok(join(&v))
    })
}

fn list_in(dir: &Path) -> R<Vec<Playlist>> {
    let mut out = vec![];
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.extension().and_then(|x| x.to_str()) != Some("md") { continue; }
        let id = crate::library::stem(&p);
        if path(dir, &id).is_err() { continue; } // a name that no command could find again
        out.push(parse(&id, &read(&p)?));
    }
    out.sort_by(|a: &Playlist, b| crate::library::natural(&a.name, &b.name).then_with(|| a.id.cmp(&b.id)));
    Ok(out)
}

/// One playlist by its id, for the ideas.
pub(super) fn one(id: &str) -> R<Playlist> { Ok(parse(id, &read(&there(&dir(), id)?)?)) }

/// Makes a playlist and gives its id. `from` is the link it came from, or "".
pub(crate) fn make(name: &str, songs: &[Track], from: &str) -> R<String> { let _saving = saving(); make_in(&dir(), name, songs, from) }
/// Adds songs that are not in it yet.
pub(crate) fn add(id: &str, songs: &[Track]) -> R<Added> { let _saving = saving(); add_in(&dir(), id, songs) }
/// Undo of `add`, with the lines it gave.
pub(crate) fn take_out(id: &str, gone: &[String]) -> R<()> { let _saving = saving(); take_in(&dir(), id, gone) }
/// The playlist waits in the bin for 7 days. Gives its key there, for `bin_restore`. No song file is touched.
pub(crate) fn drop_list(id: &str) -> R<String> {
    let _saving = saving();
    let p = there(&dir(), id)?;
    crate::recycle::cut(&p, "deleted in Life OS music", || std::fs::remove_file(&p).map_err(|e| e.to_string()))
}

// ---- Commands ----

#[tauri::command(async)]
pub fn music_playlists() -> R<Vec<Playlist>> { list_in(&dir()) }
#[tauri::command(async)]
pub fn music_playlist_make(name: String, songs: Vec<Track>, from: String) -> R<String> { make(&name, &songs, &from) }
#[tauri::command(async)]
pub fn music_playlist_add(id: String, songs: Vec<Track>) -> R<Added> { add(&id, &songs) }
#[tauri::command(async)]
pub fn music_playlist_out(id: String, gone: Vec<String>) -> R<()> { take_out(&id, &gone) }
#[tauri::command(async)]
pub fn music_playlist_rename(id: String, name: String) -> R<()> {
    let _saving = saving();
    let name = name_of(&name)?;
    edit(&there(&dir(), &id)?, "", |t| Ok(set_title(t, &name)))
}
#[tauri::command(async)]
pub fn music_playlist_move(id: String, line: usize, raw: String, to: usize, to_raw: String) -> R<()> {
    let _saving = saving();
    edit(&there(&dir(), &id)?, "", |t| place(t, line, &raw, to, &to_raw))
}
/// One song goes off the list, into the bin. Gives its key there, for Undo.
#[tauri::command(async)]
pub fn music_playlist_take(id: String, line: usize, raw: String) -> R<String> {
    let _saving = saving();
    let p = there(&dir(), &id)?;
    crate::recycle::cut(&p, "deleted in Life OS music", || edit(&p, "", |t| remove_at(t, line, &raw)))
}
#[tauri::command(async)]
pub fn music_playlist_delete(id: String) -> R<String> { drop_list(&id) }

#[cfg(test)]
mod tests {
    use super::*;

    fn t(title: &str, artist: &str) -> Track { Track { title: title.into(), artist: artist.into(), ..Default::default() } }
    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("life-os-lists-{name}-{}-{}", std::process::id(), crate::notes::ms(std::time::SystemTime::now())));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn a_playlist_is_made_grows_and_shrinks_again() {
        let d = tmp("grow");
        let id = make_in(&d, "Morning: run?", &[t("Low Tide", "Ana"), t("low tide", "ANA"), t(" ", "x")], "https://music.youtube.com/playlist?list=PL1").unwrap();
        assert_eq!((id.as_str(), make_in(&d, "Morning: run?", &[], "").unwrap().as_str()), ("Morning run", "Morning run (2)"));
        let text = || std::fs::read_to_string(d.join("Morning run.md")).unwrap();
        assert_eq!(text(), "# Morning: run?\n\nFrom: https://music.youtube.com/playlist?list=PL1\n\n- Low Tide · by Ana\n");
        let was = text();
        let a = add_in(&d, &id, &[t("Low Tide", "Ana"), t("Low Tide", "Bo"), Track { album: "Harbour".into(), link: "https://a.example/x".into(), ..t("Two", "Ana") }]).unwrap();
        assert_eq!((a.lines.len(), a.had), (2, 1), "the same name by another is another song");
        let l = list_in(&d).unwrap();
        assert_eq!((l.len(), l[0].name.as_str(), l[0].from.as_str(), l[0].songs[2].track.clone()), (2, "Morning: run?", "https://music.youtube.com/playlist?list=PL1", Track { title: "Two".into(), artist: "Ana".into(), album: "Harbour".into(), link: "https://a.example/x".into() }));
        take_in(&d, &id, &a.lines).unwrap();
        assert_eq!(text(), was, "Undo leaves it as it was");
        add_in(&d, "Morning run (2)", &[t("First", "")]).unwrap();
        assert_eq!(std::fs::read_to_string(d.join("Morning run (2).md")).unwrap(), "# Morning: run?\n\n- First\n");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn words_that_look_like_fields_stay_a_title() {
        for bad in ["by Ana", "album one · by x", "link https://a.example/x", "## Radio", "From: here", "[ ] ok", "a\nb", "🎧", "# x"] {
            let (text, _) = put("# X\n", &[Track { title: bad.into(), artist: "by album · link".into(), album: "by you".into(), link: String::new() }]).unwrap();
            let p = parse("X", &text);
            assert_eq!((p.name.as_str(), p.songs.len()), ("X", 1), "{text}");
            assert_eq!((p.songs[0].track.title.clone(), p.songs[0].track.artist.as_str(), p.songs[0].track.album.as_str()), (clean(bad), "by album - link", "by you"), "{text}");
        }
        assert_eq!(parse("X", "# X\n\n- A · my own words · by Ana\n").songs[0].track, t("A", "Ana"));
        assert!(line_of(&Track { link: "javascript:alert(1)".into(), ..t("A", "") }).unwrap() == "- A");
    }

    #[test]
    fn only_a_file_of_the_folder_is_a_playlist() {
        let d = tmp("names");
        for bad in ["", "..", r"..\music", "../music", r"C:\x", "a/b", "_private", ".x", "NUL"] { assert!(path(&d, bad).is_err(), "{bad}"); }
        assert!(add_in(&d, "Gone", &[t("A", "")]).is_err() && !d.join("Gone.md").exists(), "a deleted one does not come back by itself");
        assert_eq!(make_in(&d, "???", &[], "").unwrap(), "Playlist");
        assert_eq!(make_in(&d, "_private", &[], "").unwrap(), "private");
        assert!(make_in(&d, " ", &[], "").is_err());
        let _ = std::fs::remove_dir_all(&d);
    }
}
