//! The owner's own songs as albums. The files are only read: nothing here moves, renames, changes or deletes one.
//! What each song says of itself is kept in this PC's app data, so a thousand songs are read once and then only listed.

use super::{home, tags};
use crate::covers;
use crate::library::{cloud_only, files, mtime, natural, stem, text, thumb_key, Kid};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::{BTreeMap, HashMap, HashSet}, fs, path::{Path, PathBuf}, sync::Mutex, time::{Duration, Instant}};

pub const KINDS: &[&str] = &["mp3", "m4a", "flac", "ogg", "wav"];
/// Folders in folders, as artist, album, disc.
const DEEP: u8 = 6;
/// A picture in a song over this gets a small copy: a page of them in full size is slow to draw.
const BIG: usize = 200 << 10;
pub(super) const OTHER: &str = "Other songs";
pub(super) const MANY: &str = "Many artists";

/// What is kept of one file. A new size or time and it is read again.
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Known { size: u64, mtime: u64, title: String, artist: String, album: String, by: String, n: u32, disc: u32, cover: String }
type Index = BTreeMap<String, Known>;

#[derive(Serialize, Debug, PartialEq, Clone)]
pub struct Song { pub path: String, pub title: String, pub artist: String, /** its own title, when the user gave it another one: playlists know it by that */ #[serde(skip_serializing_if = "String::is_empty")] pub was: String }
#[derive(Serialize, Debug, PartialEq, Clone)]
pub struct Album { pub id: String, pub name: String, pub by: String, pub cover: String, /** its cover came from the web: the name it has among the covers */ pub web: String, pub songs: Vec<Song> }
/// `left` songs are not read yet: the page asks again until it is 0.
#[derive(Serialize, Debug, PartialEq, Default)]
pub struct Shelf { pub folders: usize, /** chosen folders that are not there now */ pub gone: Vec<String>, pub albums: Vec<Album>, pub all: usize, pub left: usize }

fn is_song(p: &Path) -> bool { p.extension().and_then(|e| e.to_str()).is_some_and(|e| KINDS.contains(&e.to_ascii_lowercase().as_str())) }

/// Every song under the chosen folders, once, also when one folder lies in another. Nothing from a private or hidden folder.
fn list(folders: &[PathBuf]) -> Vec<Kid> {
    let mut seen = HashSet::new();
    let mut out = vec![];
    for d in folders {
        let mut all = vec![];
        files(d, DEEP, is_song, &mut all);
        out.extend(all.into_iter().filter(|k| {
            let inside = k.path.strip_prefix(d).unwrap_or(&k.path);
            !inside.components().any(|c| { let c = c.as_os_str().to_string_lossy(); c.starts_with('.') || c.eq_ignore_ascii_case("_private") }) && seen.insert(text(&k.path).to_lowercase())
        }));
    }
    out
}

/// `03 - Low Tide` is song 3, "Low Tide". For a file that says nothing itself.
fn by_name(p: &Path) -> (u32, String) {
    let s = stem(p);
    let digits = s.bytes().take_while(u8::is_ascii_digit).count();
    let rest = s[digits..].trim_start_matches([' ', '.', '-', '_', ')']);
    if (1..=3).contains(&digits) && !rest.is_empty() && rest.len() < s.len() - digits { (s[..digits].parse().unwrap_or(0), rest.into()) } else { (0, s) }
}

fn known(p: &Path, size: u64, time: u64, covers: &Path) -> Option<Known> {
    let t = tags::read(p)?;
    let cover = t.cover.as_deref().and_then(|b| keep(covers, b)).unwrap_or_default();
    Some(Known { size, mtime: time, title: t.title, artist: t.artist, album: t.album, by: t.by, n: t.n, disc: t.disc, cover })
}

/// The picture of an album, kept once however many songs hold it. Its name comes from its bytes.
fn keep(dir: &Path, b: &[u8]) -> Option<String> {
    let kind = covers::kind(b)?;
    let id: String = Sha256::digest(b).iter().take(8).map(|x| format!("{x:02x}")).collect();
    let small = format!("{id}.jpg");
    let own = format!("{id}.{kind}");
    if let Some(have) = [&small, &own].into_iter().find(|n| dir.join(n).is_file()) { return Some(have.clone()); }
    fs::create_dir_all(dir).ok()?;
    let tmp = dir.join(format!("{id}.{}.tmp", std::process::id()));
    fs::write(&tmp, b).ok()?;
    let name = if b.len() > BIG && kind != "gif" && covers::reduce(&tmp, &dir.join(&small)) { let _ = fs::remove_file(&tmp); return Some(small) } else { own };
    if fs::rename(&tmp, dir.join(&name)).is_err() { let _ = fs::remove_file(&tmp); return None; }
    Some(name)
}

/// Reads what is new for at most `time`. Says how many songs are left.
fn learn(all: &[Kid], index: &mut Index, covers: &Path, time: Duration) -> usize {
    let start = Instant::now();
    let mut left = 0;
    for k in all {
        let (path, size, at) = (text(&k.path), k.md.len(), mtime(&k.md));
        if index.get(&path).is_some_and(|x| x.size == size && x.mtime == at) || cloud_only(&k.md) { continue; } // to look into a file that is only online would download it
        if start.elapsed() > time { left += 1; continue; }
        // One that another program holds stands under its file name today, and is read at the next visit.
        if let Some(x) = known(&k.path, size, at, covers) { index.insert(path, x); }
    }
    left
}

fn shelf(all: &[Kid], index: &Index, roots: &[PathBuf], covers: &Path) -> Vec<Album> {
    struct Row { disc: u32, n: u32, by: String, cover: String, song: Song }
    let mut groups: HashMap<String, (String, Vec<Row>)> = HashMap::new();
    for k in all {
        let path = text(&k.path);
        let x = index.get(&path).cloned().unwrap_or_default();
        let (n, name) = by_name(&k.path);
        let dir = k.path.parent().unwrap_or(&k.path);
        // Without a name of its own an album is its folder, but for songs that lie loose in a chosen one.
        let album = match (&x.album, roots.iter().any(|r| r == dir)) { (a, _) if !a.is_empty() => a.clone(), (_, true) => OTHER.into(), _ => dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| OTHER.into()) };
        let key = if album == OTHER { OTHER.into() } else { format!("{}|{}", album.to_lowercase(), if x.by.is_empty() || x.album.is_empty() { text(dir).to_lowercase() } else { x.by.to_lowercase() }) };
        let row = Row { disc: x.disc, n: if x.n > 0 { x.n } else if x.title.is_empty() { n } else { 0 }, by: x.by, cover: x.cover, song: Song { path, title: if x.title.is_empty() { name } else { x.title }, artist: x.artist, was: String::new() } };
        groups.entry(key).or_insert_with(|| (album, vec![])).1.push(row);
    }
    let mut out: Vec<Album> = groups.into_iter().map(|(key, (name, mut rows))| {
        rows.sort_by(|a, b| (a.disc, a.n == 0, a.n).cmp(&(b.disc, b.n == 0, b.n)).then_with(|| natural(&a.song.path, &b.song.path)));
        let by = rows.iter().map(|r| r.by.clone()).find(|b| !b.is_empty()).unwrap_or_else(|| most(&rows.iter().map(|r| r.song.artist.as_str()).collect::<Vec<_>>()));
        let cover = rows.iter().find(|r| !r.cover.is_empty()).map(|r| text(&covers.join(&r.cover))).unwrap_or_default();
        Album { id: thumb_key(&key, 0, 0), by: if name == OTHER { String::new() } else { by }, name, cover, web: String::new(), songs: rows.into_iter().map(|r| r.song).collect() }
    }).collect();
    out.sort_by(|a, b| (a.name == OTHER).cmp(&(b.name == OTHER)).then_with(|| natural(&a.name, &b.name)).then_with(|| natural(&a.by, &b.by)).then_with(|| a.id.cmp(&b.id)));
    out
}

/// The artist of more than half of the songs. A guest on one of them does not make it an album of many.
fn most(artists: &[&str]) -> String {
    let named: Vec<&str> = artists.iter().copied().filter(|a| !a.is_empty()).collect();
    match named.iter().find(|a| named.iter().filter(|b| b == a).count() * 2 > named.len()) { Some(a) => a.to_string(), None if named.is_empty() => String::new(), None => MANY.into() }
}

/// The names the user gave. The song files are never changed: `- Low Tide · C:\Music\track 1.mp3`. A name may hold a dot of its own, so the
/// path begins where a drive or a share does.
pub fn names(t: &str) -> Vec<(String, String)> {
    t.lines().filter_map(crate::notes::item).filter_map(|l| {
        let (at, _) = l.match_indices(SPLIT).find(|(i, _)| { let p = l[i + SPLIT.len()..].as_bytes(); p.starts_with(br"\\") || p.starts_with(b"//") || (p.len() > 2 && p[0].is_ascii_alphabetic() && p[1] == b':' && matches!(p[2], b'\\' | b'/')) })?;
        let (name, path) = (l[..at].trim(), l[at + SPLIT.len()..].trim());
        (!name.is_empty()).then(|| (path.into(), name.into()))
    }).collect()
}
const SPLIT: &str = " · ";
/// The file with this name for this song, or without one when `name` is empty.
pub fn name_it(t: &str, path: &str, name: &str) -> String {
    let mut v: Vec<String> = t.lines().filter(|l| !names(l).iter().any(|(p, _)| super::same(p, path))).map(String::from).collect();
    if !name.is_empty() { v.push(format!("- {name}{SPLIT}{path}")); }
    v.join("\n") + "\n"
}
pub fn rename(albums: &mut [Album], names: &[(String, String)]) {
    if names.is_empty() { return; }
    let by: HashMap<String, &String> = names.iter().map(|(p, n)| (p.to_lowercase(), n)).collect();
    for s in albums.iter_mut().flat_map(|a| &mut a.songs) {
        if let Some(n) = by.get(&s.path.to_lowercase()) && **n != s.title { s.was = std::mem::replace(&mut s.title, n.to_string()); }
    }
}
/// A song in one of these folders.
pub fn is_one(path: &str, folders: &[String]) -> bool { let p = Path::new(path); is_song(p) && !path.contains(['\n', '\r']) && !p.components().any(|c| c == std::path::Component::ParentDir) && folders.iter().any(|d| p.starts_with(d)) }

pub fn covers_dir() -> PathBuf { home().join("covers") }
fn index_file() -> PathBuf { home().join("songs.json") }

pub fn read(folders: &[String]) -> Shelf {
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    look(&folders.iter().map(PathBuf::from).collect::<Vec<_>>(), &index_file(), &covers_dir(), Duration::from_millis(1500))
}

fn look(folders: &[PathBuf], file: &Path, covers: &Path, time: Duration) -> Shelf {
    let (there, gone): (Vec<PathBuf>, Vec<PathBuf>) = folders.iter().cloned().partition(|d| d.is_dir());
    let mut index: Index = fs::read_to_string(file).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let was = index.clone();
    let all = list(&there);
    let left = learn(&all, &mut index, covers, time);
    // A song that went is forgotten. One on a disk that is not plugged in is kept for when it is.
    let now: HashSet<String> = all.iter().map(|k| text(&k.path)).collect();
    index.retain(|p, _| now.contains(p) || gone.iter().any(|g| Path::new(p).starts_with(g)));
    if index != was && let Ok(t) = serde_json::to_string(&index) { let _ = crate::notes::write_atomic(file, &t); }
    Shelf { folders: folders.len(), gone: gone.iter().map(|g| text(g)).collect(), albums: if left > 0 { vec![] } else { shelf(&all, &index, &there, covers) }, all: all.len(), left }
}

#[cfg(test)]
mod tests {
    use super::{super::tags::made, *};

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("life-os-songs-{name}-{}-{}", std::process::id(), crate::notes::ms(std::time::SystemTime::now())));
        fs::create_dir_all(&d).unwrap();
        d
    }
    fn put(p: PathBuf, b: &[u8]) { fs::create_dir_all(p.parent().unwrap()).unwrap(); fs::write(p, b).unwrap(); }
    const LONG: Duration = Duration::from_secs(60);

    #[test]
    fn songs_become_albums_in_order() {
        let d = tmp("albums");
        let m = d.join("Music");
        put(m.join("Ana/Harbour/b.mp3"), &made::mp3("Low Tide", "Ana Lima", "Harbour", "2/3"));
        put(m.join("Ana/Harbour/a.mp3"), &made::mp3("High Tide", "Ana Lima, Bo", "Harbour", "3/3"));
        put(m.join("Ana/Harbour/z.flac"), &made::flac(&["TITLE=First Light", "ARTIST=Ana Lima", "ALBUM=Harbour", "TRACKNUMBER=1"], None));
        put(m.join("Field/02. Rain.wav"), &made::wav(&[]));
        put(m.join("Field/01 - Wind.WAV"), &made::wav(&[]));
        put(m.join("loose.ogg"), b"not a song at all");
        put(m.join("Mix/1.mp3"), &made::mp3("One", "Ana", "Mix", "1"));
        put(m.join("Mix/2.mp3"), &made::mp3("Two", "Bo", "Mix", "2"));
        put(m.join("notes.txt"), b"private words");
        put(m.join("_private/x.mp3"), &made::mp3("Hidden", "", "", ""));
        let s = look(&[m.clone(), m.join("Mix"), d.join("USB")], &d.join("songs.json"), &d.join("covers"), LONG);
        let names: Vec<_> = s.albums.iter().map(|a| (a.name.as_str(), a.by.as_str(), a.songs.iter().map(|s| s.title.as_str()).collect::<Vec<_>>())).collect();
        assert_eq!(names, [("Field", "", vec!["Wind", "Rain"]), ("Harbour", "Ana Lima", vec!["First Light", "Low Tide", "High Tide"]), ("Mix", "Many artists", vec!["One", "Two"]), ("Other songs", "", vec!["loose"])]);
        assert_eq!((s.folders, s.gone.len(), s.all, s.left), (3, 1, 8, 0));
        let cover = &s.albums[1].cover;
        assert!(cover.ends_with(".jpg") && fs::read(cover).unwrap() == made::JPG, "{cover}");
        assert_eq!(fs::read_dir(d.join("covers")).unwrap().count(), 1, "one picture for all of them");
        assert_eq!(s.albums[1].id, look(&[m], &d.join("songs.json"), &d.join("covers"), LONG).albums[1].id, "the same album has the same name tomorrow");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_song_gets_another_name_and_its_file_stays() {
        let t = name_it("# Songs\n", r"C:\M\a · b.mp3", "Night · one");
        assert_eq!(t, "# Songs\n- Night · one · C:\\M\\a · b.mp3\n");
        assert_eq!(names(&t), [(r"C:\M\a · b.mp3".to_string(), "Night · one".to_string())]);
        assert_eq!(name_it(&name_it(&t, r"c:\m\A · B.mp3", "Day"), r"\\pc\x.mp3", "Far").lines().count(), 3, "one line for each song");
        assert_eq!(name_it(&t, r"C:\M\a · b.mp3", ""), "# Songs\n");
        assert_eq!(names("- Night · C:/M/a.mp3\n- Day · //pc/b.mp3\n").len(), 2, "as `library::text` writes a path");
        let song = |p: &str| Song { path: p.into(), title: "Track 1".into(), artist: String::new(), was: String::new() };
        let mut a = [Album { id: "1".into(), name: "A".into(), by: String::new(), cover: String::new(), web: String::new(), songs: vec![song(r"C:\M\a · b.mp3"), song(r"C:\M\c.mp3")] }];
        rename(&mut a, &names(&t));
        assert_eq!(a[0].songs.iter().map(|s| (s.title.as_str(), s.was.as_str())).collect::<Vec<_>>(), [("Night · one", "Track 1"), ("Track 1", "")]);
        let f = [r"C:\M".to_string()];
        assert!(is_one(r"C:\M\c.mp3", &f) && !is_one(r"C:\N\c.mp3", &f) && !is_one(r"C:\M\c.txt", &f) && !is_one(r"C:\M\..\c.mp3", &f));
    }

    #[test]
    fn a_song_is_read_once_and_a_thousand_come_in_parts() {
        let d = tmp("parts");
        let (m, file, pics) = (d.join("Music"), d.join("songs.json"), d.join("covers"));
        for i in 0..40 { put(m.join(format!("{i}.mp3")), &made::mp3(&format!("Song {i}"), "Ana", "All", &(i + 1).to_string())); }
        let part = look(std::slice::from_ref(&m), &file, &pics, Duration::ZERO);
        assert!(part.albums.is_empty() && part.left > 30 && part.all == 40, "{} left", part.left);
        assert_eq!(look(std::slice::from_ref(&m), &file, &pics, LONG).albums[0].songs.len(), 40);
        // Known by size and time: with no time at all, all of them are there.
        let again = look(std::slice::from_ref(&m), &file, &pics, Duration::ZERO);
        assert_eq!((again.left, again.albums[0].songs[39].title.as_str()), (0, "Song 39"));
        put(m.join("7.mp3"), &made::mp3("New words", "Ana", "All", "8"));
        fs::remove_file(m.join("8.mp3")).unwrap();
        let now = look(std::slice::from_ref(&m), &file, &pics, LONG);
        assert_eq!((now.all, now.albums[0].songs[7].title.as_str()), (39, "New words"));
        assert!(!fs::read_to_string(&file).unwrap().contains("Song 8\""));
        // A folder that is away for a day keeps what is known of it.
        fs::rename(&m, d.join("away")).unwrap();
        assert_eq!(look(std::slice::from_ref(&m), &file, &pics, LONG).gone.len(), 1);
        fs::rename(d.join("away"), &m).unwrap();
        assert_eq!(look(std::slice::from_ref(&m), &file, &pics, Duration::ZERO).left, 0);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_song_in_use_is_read_the_next_time() {
        use std::os::windows::fs::OpenOptionsExt;
        let d = tmp("held");
        let (m, file, pics) = (d.join("Music"), d.join("songs.json"), d.join("covers"));
        put(m.join("a.mp3"), &made::mp3("Low Tide", "Ana", "Harbour", "1"));
        let held = fs::OpenOptions::new().read(true).share_mode(0).open(m.join("a.mp3")).unwrap();
        let s = look(std::slice::from_ref(&m), &file, &pics, LONG);
        assert_eq!((s.left, s.albums[0].songs[0].title.as_str()), (0, "a"));
        drop(held);
        assert_eq!(look(std::slice::from_ref(&m), &file, &pics, LONG).albums[0].songs[0].title, "Low Tide");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_name_with_a_number_is_told_apart() {
        for (name, n, title) in [("03 - Low Tide.mp3", 3, "Low Tide"), ("1. A.mp3", 1, "A"), ("99 Balloons.mp3", 99, "Balloons"), ("1999.mp3", 0, "1999"), ("07.mp3", 0, "07"), ("4x4.mp3", 0, "4x4")] {
            assert_eq!(by_name(Path::new(name)), (n, title.to_string()), "{name}");
        }
    }
}
