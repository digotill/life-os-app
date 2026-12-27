//! The room for videos and the cleaning. The user decided on 2026-12-22: a video that came by itself for a channel goes 3 days
//! after he watched it. Everything else stays: a video of a playlist, one he downloaded or kept, and one he did not watch.
//! It works only in `%LOCALAPPDATA%\LifeOSDesktop\youtube`, only on files that this computer's own list knows, and they go to the
//! Windows bin. The title and the picture stay on the page, with a Download button.

use super::book::{Book, By, State};
use super::logic::{video_ok, Kind, Mark, Source, Video};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

type R<T> = Result<T, String>;

/// The videos take 50 GB at most, and 50 GB of the disk stay free.
pub const MOST: u64 = 50_000_000_000;
pub const SPARE: u64 = 50_000_000_000;
/// How long a watched video stays.
pub const STAY: i64 = 3 * 24 * 3600;
/// How a message about room starts, so it is known again.
pub const NO_ROOM: &str = "No room for more videos";

/// How many bytes may still come.
pub fn room(used: u64, free: u64) -> u64 { MOST.saturating_sub(used).min(free.saturating_sub(SPARE)) }

/// Says why a video of `size` bytes does not fit.
pub fn fits(used: u64, free: u64, size: u64) -> R<()> {
    if free < SPARE.saturating_add(size) { Err(format!("{NO_ROOM}: the disk keeps 50 GB free.")) }
    else if used.saturating_add(size) > MOST { Err(format!("{NO_ROOM}: they take 50 GB at most. Watch or delete some.")) }
    else { Ok(()) }
}

/// The bytes that the videos in `folder` take.
pub fn used(folder: &Path) -> u64 { fs::read_dir(folder).into_iter().flatten().flatten().filter_map(|e| e.metadata().ok()).filter(|m| m.is_file()).map(|m| m.len()).sum() }

/// The 3 days start when this computer first sees the tick for watched. Without the tick they stop.
pub fn stamp(b: &mut Book, done: &HashSet<String>, now: i64) {
    for (id, o) in b.videos.iter_mut().filter(|(_, o)| o.state == State::Here) {
        if !done.contains(id) { o.watched = 0; }
        else if o.watched <= 0 || o.watched > now { o.watched = now; } // a clock that was set back starts again
    }
}

/// The ids that stay whatever the list says: all of each playlist, and what the user kept.
pub fn stay(lists: &[(Source, Vec<Video>)]) -> HashSet<String> {
    lists.iter().flat_map(|(s, l)| l.iter().filter(move |v| s.kind == Kind::Playlist || v.mark == Mark::Kept)).map(|v| v.id.clone()).collect()
}

/// The videos whose time is over.
pub fn over(b: &Book, stay: &HashSet<String>, now: i64) -> Vec<String> {
    b.videos.iter().filter(|(id, o)| o.state == State::Here && o.by == By::Channel && o.watched > 0 && now - o.watched >= STAY && !stay.contains(*id)).map(|(id, _)| id.clone()).collect()
}

/// The file of a video, when it is a real file that lies directly in `folder` under exactly this name.
/// Windows sees `A` and `a` as one name and YouTube does not, so the name comes from the folder itself.
pub fn file(folder: &Path, id: &str) -> Option<PathBuf> {
    if !video_ok(id) || !fs::symlink_metadata(folder).ok()?.is_dir() { return None; }
    let name = format!("{id}.mp4");
    let found = fs::read_dir(folder).ok()?.flatten().find(|e| e.file_name().to_str() == Some(&name))?;
    // For a link this says link, not what it leads to.
    found.file_type().ok()?.is_file().then(|| found.path())
}

/// Sends what is over to the bin and gives the ids that went. One that does not go is tried again in the next round.
pub fn clean(folder: &Path, b: &Book, stay: &HashSet<String>, now: i64, bin: impl Fn(&Path) -> R<()>) -> Vec<String> {
    over(b, stay, now).into_iter().filter(|id| file(folder, id).is_some_and(|f| bin(&f).is_ok())).collect()
}

#[cfg(test)]
mod tests {
    use super::super::book::Own;
    use super::*;
    use std::cell::RefCell;

    const NOW: i64 = 1_766_400_000;
    fn own(by: By, watched: i64) -> Own { Own { of: "UC1".into(), by, state: State::Here, watched, ..Own::default() } }
    fn folder(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("lifeos-clean-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("youtube").join("pics")).unwrap();
        d.join("youtube")
    }
    /// Runs the cleaning and gives the files that went to the bin.
    fn run(dir: &Path, b: &Book, stay: &HashSet<String>) -> Vec<PathBuf> {
        let gone = RefCell::new(vec![]);
        clean(dir, b, stay, NOW, |f| { gone.borrow_mut().push(f.to_path_buf()); fs::remove_file(f).map_err(|e| e.to_string()) });
        gone.into_inner()
    }
    fn put(f: PathBuf) -> PathBuf { fs::write(&f, "x").unwrap(); f }

    #[test]
    fn a_watched_video_of_a_channel_goes_after_three_days_and_nothing_else() {
        let d = folder("each");
        let long = NOW - STAY;
        let mut b = Book::default();
        for (id, o) in [
            ("gone0000000", own(By::Channel, long)),
            ("hand0000000", own(By::Hand, long)),
            ("list0000000", own(By::Playlist, long)),
            ("also0000000", own(By::Channel, long)), // came for a channel and is in a playlist too
            ("kept0000000", own(By::Channel, long)),
            ("early000000", own(By::Channel, long + 1)),
            ("never000000", own(By::Channel, 0)),
            ("wait0000000", Own { state: State::Wait, ..own(By::Channel, long) }),
        ] { b.videos.insert(id.into(), o); }
        let all: Vec<PathBuf> = b.videos.keys().map(|id| put(d.join(format!("{id}.mp4")))).collect();
        // Files that the list does not know, and files that only look like the one that goes.
        let others = ["Holiday.mp4", "other000000.mp4", "gone0000000.mkv", "gone0000000.jpg", "gone0000000.mp4.part", "gone0000000 (2).mp4", "list.json"].map(|n| put(d.join(n)));
        let far = [put(d.join("pics").join("gone0000000.mp4")), put(d.join("pics").join("gone0000000.jpg")), put(d.parent().unwrap().join("gone0000000.mp4"))];
        let s = |id: &str, kind| Source { id: id.into(), kind, name: "N".into(), first: 3, most: 10 };
        let v = |id: &str, mark| Video { id: id.into(), title: "T".into(), at: "".into(), secs: 0, mark };
        let lists = [(s("PL1", Kind::Playlist), vec![v("also0000000", Mark::None)]), (s("UC1", Kind::Channel), vec![v("kept0000000", Mark::Kept), v("gone0000000", Mark::None)])];
        assert_eq!(run(&d, &b, &stay(&lists)), [d.join("gone0000000.mp4")]);
        for f in all.iter().chain(&others).chain(&far) { assert_eq!(f.is_file(), *f != d.join("gone0000000.mp4"), "{}", f.display()); }
        assert!(run(&d, &b, &stay(&lists)).is_empty(), "it is gone already");
    }

    #[test]
    fn no_id_leads_out_of_the_folder() {
        let d = folder("out");
        let out = [put(d.parent().unwrap().join("secret.mp4")), put(d.parent().unwrap().join("abcdefg.mp4"))];
        let mut b = Book::default();
        for id in ["../secret", r"..\secret", r"..\abcdefg", "../abcdefg", r"C:\x\secret", "", ".", "..", "abcdefghij:", "abc/../defg", "abcdefghijkl"] { b.videos.insert(id.into(), own(By::Channel, 1)); }
        assert!(run(&d, &b, &HashSet::new()).is_empty());
        for f in out { assert!(f.is_file(), "{}", f.display()); }
    }

    #[test]
    fn a_folder_a_link_or_other_letters_are_left_alone() {
        let d = folder("kind");
        fs::create_dir_all(d.join("folder00000.mp4")).unwrap();
        let target = put(d.parent().unwrap().join("target.mp4"));
        let _ = std::os::windows::fs::symlink_file(&target, d.join("link0000000.mp4")); // Windows may refuse to make one
        let other = put(d.join("ABCDEFGHIJK.mp4"));
        let mut b = Book::default();
        for id in ["folder00000", "link0000000", "abcdefghijk"] { b.videos.insert(id.into(), own(By::Channel, 1)); }
        assert!(run(&d, &b, &HashSet::new()).is_empty());
        assert!(target.is_file(), "what a link leads to");
        assert!(other.is_file(), "other letters are another video");
        // A folder that is itself a link to somewhere else is not the app's own.
        let elsewhere = d.parent().unwrap().join("elsewhere");
        if std::os::windows::fs::symlink_dir(&d, &elsewhere).is_ok() {
            put(d.join("gone0000000.mp4"));
            assert!(file(&elsewhere, "gone0000000").is_none() && file(&d, "gone0000000").is_some());
        }
    }

    #[test]
    fn the_three_days_start_at_the_tick_and_stop_without_it() {
        let mut b = Book::default();
        for id in ["a", "b"] { b.videos.insert(id.into(), own(By::Channel, 0)); }
        let done = HashSet::from(["a".to_string()]);
        stamp(&mut b, &done, NOW);
        stamp(&mut b, &done, NOW + STAY - 1);
        assert_eq!((b.videos["a"].watched, b.videos["b"].watched), (NOW, 0), "the first sight counts");
        assert!(over(&b, &HashSet::new(), NOW + STAY - 1).is_empty());
        assert_eq!(over(&b, &HashSet::new(), NOW + STAY), ["a"]);
        // He takes the tick away on the last day, and ticks it again later: 3 new days.
        stamp(&mut b, &HashSet::new(), NOW + STAY);
        assert!(over(&b, &HashSet::new(), NOW + 9 * STAY).is_empty());
        stamp(&mut b, &done, NOW + 2 * STAY);
        assert!(over(&b, &HashSet::new(), NOW + 3 * STAY - 1).is_empty() && over(&b, &HashSet::new(), NOW + 3 * STAY) == ["a"]);
        // The clock was wrong and is set back.
        stamp(&mut b, &done, NOW);
        assert_eq!(b.videos["a"].watched, NOW);
    }

    #[test]
    fn a_full_folder_or_a_full_disk_stops_the_next_one() {
        let gb = 1_000_000_000;
        assert_eq!(fits(0, 265 * gb, gb), Ok(()));
        assert_eq!(fits(49 * gb, 265 * gb, gb), Ok(()));
        assert!(fits(49 * gb, 265 * gb, gb + 1).unwrap_err().contains("50 GB at most"));
        assert_eq!(fits(0, 51 * gb, gb), Ok(()));
        assert!(fits(0, 51 * gb - 1, gb).unwrap_err().contains("keeps 50 GB free"));
        assert!(fits(0, 265 * gb, u64::MAX).is_err());
        assert_eq!((room(10 * gb, 265 * gb), room(10 * gb, 60 * gb), room(60 * gb, 265 * gb), room(0, 0)), (40 * gb, 10 * gb, 0, 0));
        let d = folder("used");
        fs::write(d.join("a.mp4"), vec![0; 700]).unwrap();
        fs::write(d.join("pics").join("a.jpg"), vec![0; 50]).unwrap();
        assert_eq!(used(&d), 700);
    }
}
