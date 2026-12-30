//! Moves photos, clips and screenshots into `Photos\_private` and back. `private.rs` holds the PIN and asks for it.
//! Each step, and what is on the disk when the app stops there, is in the design notes.
//! Everything hidden stands under `Photos\_private`, clips and screenshots too: up to v12 the app lists only the folders of
//! years there, so an older version never shows a hidden clip. In the Clips folder it would.

use crate::albums::{map_lines, without, Change};
use crate::library::{free_name, gaming, mtime, move_file, stem, text, thumb_key, thumbs_dir};
use crate::notes::saving;
use crate::vault::{album_move, album_read, album_there, album_write, taken, there};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::fs;

type R<T> = Result<T, String>;

/// The folders all this works in. A test has its own.
pub(crate) struct Home { pub photos: PathBuf, pub clips: PathBuf, pub shots: PathBuf, /** The other folders of clips and screenshots, each with what its files begin with in an album: `clips/~Clipchamp/`. */ pub others: Vec<(String, PathBuf)>, pub albums: PathBuf, pub thumbs: PathBuf }

impl Home {
    pub fn here() -> Self {
        let others = ["clips", "shots"].iter().flat_map(|k| crate::captures::all(k).unwrap_or_default()).filter(|f| f.head.contains('~')).map(|f| (f.head, f.dir)).collect();
        Self { photos: crate::photos::photos_dir(), clips: gaming("clips").unwrap_or_default(), shots: gaming("shots").unwrap_or_default(), others, albums: crate::albums::albums_dir(), thumbs: thumbs_dir() }
    }
    pub fn private(&self) -> PathBuf { self.photos.join("_private") }
    pub fn private_albums(&self) -> PathBuf { self.private().join("albums") }
    /// One for each computer: OneDrive brings the folder to the other one, which must not end the work of this one.
    fn note(&self) -> PathBuf {
        let old = self.private().join(format!("moving-{}.json", std::env::var("COMPUTERNAME").unwrap_or_default()));
        // It names what is private, so it stays out of OneDrive once things are locked.
        if old.is_file() || !crate::vault::on() { old } else { self.thumbs.with_file_name("moving.json") }
    }
    /// A move is not ended yet.
    pub(crate) fn moving(&self) -> bool { self.note().is_file() }

    /// The file of a thing, on the walls or hidden. `rel` is its name in an album: `2024/2024-03/a.jpg`, `clips/<Game>/a.mp4`.
    pub fn place(&self, rel: &str, hidden: bool) -> PathBuf {
        if !hidden && let Some((dir, r)) = self.others.iter().find_map(|(head, dir)| Some((dir, rel.strip_prefix(head.as_str())?))) { return dir.join(r.replace('/', "\\")); }
        let (dir, r) = match rel.split_once('/') {
            _ if hidden => (self.private(), rel),
            Some(("clips", r)) => (self.clips.clone(), r),
            Some(("shots", r)) => (self.shots.clone(), r),
            _ => (self.photos.clone(), rel),
        };
        dir.join(r.replace('/', "\\"))
    }

    /// The name of the thing at `path`, when it is one that the walls (or, `hidden`, the private folder) show.
    pub fn rel(&self, path: &str, hidden: bool) -> Option<String> {
        let p = Path::new(path);
        let of = |dir: &Path, head: &str| p.strip_prefix(dir).ok().map(|r| format!("{head}{}", text(r)));
        let rel = if hidden { of(&self.private(), "") } else { self.others.iter().find_map(|(head, dir)| of(dir, head)).or_else(|| of(&self.clips, "clips/").or_else(|| of(&self.shots, "shots/")).or_else(|| of(&self.photos, ""))) }?;
        let (parts, ext) = (rel.split('/').collect::<Vec<_>>(), p.extension()?.to_str()?.to_lowercase());
        let kinds = match (parts[0], parts.len()) {
            ("clips", 2..=7) => crate::library::VIDEO,
            ("shots", 2..=7) => crate::library::IMAGE,
            (y, 3) if y.len() == 4 && y.bytes().all(|b| b.is_ascii_digit()) => crate::photos::KINDS,
            _ => return None,
        };
        (crate::albums::in_library(&rel) && kinds.contains(&ext.as_str()) && if hidden { there(p) } else { p.is_file() }).then_some(rel)
    }

    /// All of them, or an error before anything goes.
    pub fn rels(&self, paths: &[String], hidden: bool) -> R<Vec<String>> {
        paths.iter().map(|p| self.rel(p, hidden).ok_or_else(|| if hidden { "One of them is not hidden any more".into() } else { "One of them is not there any more".to_string() })).collect()
    }

    /// Every file to move, with its new name. What describes a thing takes the same name: Google's `a.jpg.json` holds its place and people.
    fn plan(&self, rels: &[(String, Option<String>)], hide: bool) -> Vec<Move> {
        let (mut names, mut before) = (HashSet::new(), HashSet::new());
        rels.iter().map(|(rel, was)| {
            let (from, dir) = (self.place(rel, !hide), self.place(rel, hide).parent().map(Path::to_path_buf).unwrap_or_default());
            let tail = from.extension().map_or(String::new(), |e| format!(".{}", e.to_string_lossy()));
            let mut all = vec![(from.clone(), tail.clone())];
            all.extend(crate::photos::sidecars_but(&from, &before).into_iter().filter(|(p, _)| !before.contains(p)));
            let low = |p: &Path| text(p).to_lowercase();
            let name = stem(&from);
            let new = (1..).map(|n| if n == 1 { name.clone() } else { format!("{name} ({n})") })
                .find(|s| all.iter().all(|(_, t)| { let to = dir.join(format!("{s}{t}")); !taken(&to) && !names.contains(&low(&to)) })).unwrap_or_default();
            let files: Vec<(PathBuf, PathBuf)> = all.into_iter().map(|(p, t)| { let to = dir.join(format!("{new}{t}")); (p, to) }).collect();
            names.extend(files.iter().map(|f| low(&f.1)));
            before.extend(files.iter().map(|f| f.0.clone()));
            Move { rel: rel.clone(), to: rel.rsplit_once('/').map_or(String::new(), |(d, _)| format!("{d}/{new}{tail}")), was: was.clone(), files }
        }).collect()
    }
}

/// One thing: its name now and then, the name it had in the lines that come back, and its files, itself first.
#[derive(Serialize, Deserialize)]
struct Move { rel: String, to: String, was: Option<String>, files: Vec<(PathBuf, PathBuf)> }

impl Move {
    fn stays(&self) -> bool { self.files[0].0.is_file() }
    fn went(&self) -> bool { !self.stays() && self.files[0].1.is_file() }

    /// On a hide what describes the thing goes first, and when one cannot go nothing goes: hidden things are not hidden again,
    /// so it would stay outside for good. On the way back it comes after.
    fn carry(&self, hide: bool) -> io::Result<()> {
        if let Some(d) = self.files[0].1.parent() { fs::create_dir_all(d)?; }
        let (thing, sides) = (&self.files[..1], &self.files[1..]);
        if !hide { move_file(&thing[0].0, &thing[0].1)?; step(); }
        let order: Vec<_> = if hide { sides.iter().chain(thing).collect() } else { sides.iter().collect() };
        for (n, (from, to)) in order.iter().enumerate() {
            match move_file(from, to) {
                Ok(()) => step(),
                Err(_) if !hide => {} // `settle` tries once more
                Err(e) => { for (from, to) in &order[..n] { let _ = move_file(to, from); } return Err(e); }
            }
        }
        Ok(())
    }
}

/// What is to move. `lines` come back to the albums of the side the things go to: that is how Undo gives them their places.
#[derive(Default, Clone)]
pub(crate) struct Job { pub hide: bool, /** its name now, and the one it has in `lines` */ pub rels: Vec<(String, Option<String>)>, /** the file of an album that goes along */ pub album: Option<(PathBuf, PathBuf)>, pub lines: Vec<Change> }

/// The note on the disk while things move: enough to put everything right after a stop.
#[derive(Serialize, Deserialize)]
struct Note { hide: bool, moves: Vec<Move>, album: Option<(PathBuf, PathBuf)>, out: Vec<Change>, back: Vec<Change> }

/// What became of a job, and the one that takes it back.
pub(crate) struct Went { pub gone: usize, pub stayed: Vec<io::Error>, /** something hidden may still be named in an album */ pub named: R<()>, pub back: Job }

/// A place where the app can stop. A test stops at each.
fn step() { #[cfg(test)] tests::stop(); }

fn open_note(f: &Path, new: bool) -> io::Result<fs::File> {
    use std::os::windows::fs::OpenOptionsExt;
    fs::OpenOptions::new().read(true).write(true).create(new).truncate(new).share_mode(0).open(f) // while it is open, no other program takes it for an old one
}

impl Note {
    /// Puts right what a stop or an open file left half done. It may run twice.
    fn settle(&mut self, home: &Home) -> R<()> {
        let mut all = Ok(());
        for m in &self.moves {
            let went = m.went();
            if !went && !m.stays() { continue; }
            for (from, to) in &m.files[1..] {
                let (a, b) = if went { (from, to) } else { (to, from) };
                if a.is_file() && !b.exists() { all = all.and(move_file(a, b).map_err(|e| e.to_string())); }
            }
            if went && !self.hide { for (from, to) in &m.files { crate::vault::let_go(from, to); step(); } }
        }
        let stays: HashSet<String> = self.moves.iter().filter(|m| m.stays()).map(|m| m.rel.to_lowercase()).collect();
        let low: HashSet<String> = self.moves.iter().map(|m| m.rel.to_lowercase()).collect();
        for c in &mut self.out { all = all.and(c.put_back(&|r| { let l = r.to_lowercase(); (!low.contains(&l) || stays.contains(&l)).then(|| r.to_string()) })); step(); }
        for c in &mut self.back { all = all.and(c.put_back(&|r| match self.moves.iter().find(|m| m.was.as_deref() == Some(r)) { Some(m) => m.went().then(|| m.to.clone()), None => Some(r.to_string()) })); step(); }
        let Some((from, to)) = &self.album else { return all };
        // Its lines get the new names. Going out, the album goes last, and only when nothing in it is hidden any more.
        let here = if self.hide { to } else { from };
        if !album_there(here) { return all; }
        let old = album_read(here)?;
        let new = map_lines(&old, &|r| Some(self.moves.iter().find(|m| m.rel == r && m.went()).map_or(r, |m| &m.to).to_string()));
        if new != old { album_write(here, &new)?; step(); }
        let hidden = crate::albums::parse(String::new(), &new).items.iter().any(|r| there(&home.place(r, true)));
        if !self.hide && from != to && !hidden {
            fs::create_dir_all(&home.albums).map_err(|e| e.to_string())?;
            album_move(from, &free_name(&home.albums, &to.file_name().unwrap_or_default().to_string_lossy())).map_err(|e| e.to_string())?;
            step();
        }
        all
    }
}

/// Ends what a stop left half done. One look at the disk when there is nothing.
pub(crate) fn recover(home: &Home) {
    if home.note().is_file() { let _saving = saving(); let _ = ended(home); }
}

/// The same under the lock. An error when the last one cannot be ended yet.
fn ended(home: &Home) -> R<()> {
    let f = home.note();
    if !f.is_file() { return Ok(()); }
    let mut file = open_note(&f, false).map_err(|_| "Life OS is still moving other files. Try again in a moment.")?;
    let mut b = vec![];
    io::Read::read_to_end(&mut file, &mut b).map_err(|e| e.to_string())?;
    // The note is whole on the disk before anything moves, so half a note means that nothing did.
    if let Ok(mut note) = serde_json::from_slice::<Note>(&b) && let Err(e) = note.settle(home) {
        let old = file.metadata().and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|e| e.as_secs() > 600));
        if !old { return Err(format!("The last move is not ended yet. {e}")); }
        drop(file); // what is wrong does not pass by itself. The note stays for a look, and hiding goes on.
        return move_file(&f, &free_name(&home.private(), "not-ended.json")).map_err(|e| e.to_string());
    }
    drop(file);
    fs::remove_file(&f).map_err(|e| e.to_string())
}

/// Things that come back stand open beside their locked files first, each with what describes it. The locked ones go when all is outside.
/// It can take a while for a long film, so nobody waits for the save lock.
fn open_again(home: &Home, rels: &[(String, Option<String>)]) -> R<()> {
    for (rel, _) in rels {
        let p = home.place(rel, true);
        for f in std::iter::once(p.clone()).chain(crate::photos::sidecars(&p).into_iter().map(|s| s.0)) {
            if there(&f) { crate::vault::unlock_file(&f).map_err(|e| format!("It is still hidden. {}", crate::vault::why(&e)))?; }
        }
    }
    Ok(())
}

/// Hides things, or brings them back. One that cannot move stays, with its lines and what describes it, and the others go on.
pub(crate) fn shift(home: &Home, job: Job) -> R<Went> {
    let _hands = crate::vault::hands()?; // from the first open copy until the last locked one is gone
    if !job.hide { open_again(home, &job.rels)?; }
    let _saving = saving(); // a scan of the phone's program saves its list before or after all of this
    ended(home)?;
    let hide = job.hide;
    if job.rels.iter().any(|(r, _)| !home.place(r, !hide).is_file()) { return Err("One of them is not there any more".into()); }
    let mut album = job.album;
    let moves = home.plan(&job.rels, hide);
    let but = album.as_ref().map(|a| a.0.clone());
    let (out, mut named) = without(&if hide { home.albums.clone() } else { home.private_albums() }, &job.rels.into_iter().map(|r| r.0).collect::<Vec<_>>(), but.as_deref());
    let was: Vec<PathBuf> = moves.iter().map(|m| m.files[0].0.clone()).collect();
    let keys = if hide { keys_of(&was) } else { vec![] }; // while they are still where they were

    let mut note = Note { hide, moves, album: album.clone(), out, back: job.lines };
    let private = |e: io::Error| format!("Cannot write in the private folder, so nothing moved. {e}");
    fs::create_dir_all(home.private_albums()).map_err(private)?;
    if let Some(d) = home.note().parent() { fs::create_dir_all(d).map_err(private)?; }
    let mut file = open_note(&home.note(), true).map_err(private)?;
    file.write_all(&serde_json::to_vec(&note).map_err(|e| e.to_string())?).and_then(|()| file.sync_all()).map_err(private)?;
    step();
    if hide { block(&keys); forget_previews(&home.thumbs, &keys); crate::photos::forget_cached(&home.thumbs, &was); step(); }
    // Its name first: the album shows nowhere while its things go.
    let album_went = match &album {
        Some((from, to)) if hide && from != to => { let r = to.parent().map_or(Ok(()), fs::create_dir_all).and_then(|()| album_move(from, to)); step(); r }
        _ => Ok(()),
    };
    if let Err(e) = album_went { allow(&keys); drop(file); let _ = fs::remove_file(home.note()); return Err(format!("The album could not move. {}", why(&e, 1))); }
    for c in &note.out { named = named.and(c.write()); step(); }
    let stayed: Vec<io::Error> = note.moves.iter().filter_map(|m| m.carry(hide).err()).collect();
    let end = note.settle(home);
    drop(file);
    if end.is_ok() { let _ = fs::remove_file(home.note()); } // otherwise the next look tries again
    named = named.and(end);

    let gone: Vec<&Move> = note.moves.iter().filter(|m| m.went()).collect();
    if hide {
        forget_previews(&home.thumbs, &keys); // one that was being made just then
        allow(&keys_of(&note.moves.iter().filter(|m| m.stays()).map(|m| m.files[0].0.clone()).collect::<Vec<_>>()));
    } else { allow(&keys_of(&gone.iter().map(|m| m.files[0].1.clone()).collect::<Vec<_>>())); }
    if album.as_ref().is_some_and(|(_, to)| !album_there(to)) { album = None; }
    let back = Job { hide: !hide, rels: gone.iter().map(|m| (m.to.clone(), Some(m.rel.clone()))).collect(), album: album.map(|(a, b)| (b, a)), lines: note.out };
    Ok(Went { gone: back.rels.len(), stayed, named, back })
}

/// Why a file could not move, in words of the app. Never its name.
pub(crate) fn why(e: &io::Error, n: usize) -> String {
    let it = if n > 1 { "them" } else { "it" };
    match e.raw_os_error() { Some(32 | 33) => format!("Another program has {it} open."), Some(5) => format!("Windows does not let {it} go. Another program may have {it} open."), _ => format!("Windows says: {e}") }
}

// ---- What else shows a thing: its previews ----

/// The previews of hidden things, by key. The window can be making one at the moment its clip is hidden.
static HIDDEN: Mutex<Option<HashSet<String>>> = Mutex::new(None);
fn keys<T>(f: impl FnOnce(&mut HashSet<String>) -> T) -> T { f(HIDDEN.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_default()) }
fn block(new: &[String]) { keys(|k| k.extend(new.iter().cloned())); }
fn allow(old: &[String]) { keys(|k| old.iter().for_each(|o| { k.remove(o); })); }

/// After a preview is in its place: takes it away again when its thing was hidden meanwhile.
pub(crate) fn kept(key: &str, copy: &Path) -> R<()> {
    if !keys(|k| k.contains(key)) { return Ok(()); }
    let _ = fs::remove_file(copy);
    Err("That is hidden now".into())
}

fn keys_of(files: &[PathBuf]) -> Vec<String> {
    files.iter().filter_map(|p| { let md = fs::metadata(p).ok()?; Some(thumb_key(&text(p), md.len(), mtime(&md))) }).collect()
}

/// The previews Life OS made, so a hidden thing leaves no small copy behind.
fn forget_previews(dir: &Path, keys: &[String]) {
    let keys: HashSet<&str> = keys.iter().map(String::as_str).collect();
    if keys.is_empty() { return; }
    crate::faces::forget(dir, &keys);
    crate::things::forget(dir, &keys);
    crate::doubles::forget(dir, &keys);
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        if e.file_name().to_string_lossy().get(..16).is_some_and(|k| keys.contains(k)) { let _ = fs::remove_file(e.path()); }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::library::scan_clips;
    use crate::photos::scan_library;
    use std::cell::Cell;
    use std::collections::BTreeMap;

    thread_local! { static LEFT: Cell<Option<u32>> = const { Cell::new(None) }; }
    /// Ends the work as if the power went, after so many steps. Nothing that comes after runs.
    pub fn stop() {
        let Some(n) = LEFT.get() else { return };
        LEFT.set(n.checked_sub(1));
        if n == 0 { std::panic::resume_unwind(Box::new("stop")); }
    }
    /// True when it was stopped before it was done.
    pub fn until(n: u32, go: impl FnOnce()) -> bool {
        LEFT.set(Some(n));
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(go));
        LEFT.set(None);
        r.is_err()
    }

    pub const PHOTO: &str = "2024/2024-03/secret-a.jpg";
    pub const CLIP: &str = "clips/Halo/secret-b.mp4";
    pub const SHOT: &str = "shots/Halo/secret-c.png";
    pub const OTHER: &str = "2024/2024-03/open.jpg";
    /// Each thing with the files that describe it.
    pub const THINGS: [(&str, &[&str]); 3] = [(PHOTO, &["2024/2024-03/secret-a.jpg.json", "2024/2024-03/secret-a.xmp"]), (CLIP, &["clips/Halo/secret-b.vtt"]), (SHOT, &["shots/Halo/secret-c.jxr"])];

    fn put(f: &Path, words: &str) { fs::create_dir_all(f.parent().unwrap()).unwrap(); fs::write(f, words).unwrap(); }
    /// Made-up files in a new folder. Each holds its own name, so it is known wherever it goes.
    pub fn home(name: &str) -> Home {
        static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let d = std::env::temp_dir().join(format!("life-os-hide-{name}-{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
        let _ = fs::remove_dir_all(&d);
        let h = Home { photos: d.join("Photos"), clips: d.join("Clips"), shots: d.join("Shots"), others: vec![], albums: d.join(r"Life OS\photos\albums"), thumbs: d.join(r"local\thumbs") };
        for (thing, sides) in THINGS { for r in std::iter::once(&thing).chain(sides) { put(&h.place(r, false), r); } }
        put(&h.place(OTHER, false), OTHER);
        put(&h.albums.join("Sea.md"), &format!("# Sea\n\nCover: {PHOTO}\n\n- {PHOTO}\n- {OTHER}\n- {CLIP}\n- {SHOT}\nmy own line\n"));
        h
    }
    pub fn job(hide: bool, rels: &[&str]) -> Job { Job { hide, rels: rels.iter().map(|r| (r.to_string(), None)).collect(), ..Job::default() } }
    pub fn all(hide: bool) -> Job { job(hide, &[PHOTO, CLIP, SHOT]) }
    pub fn base(h: &Home) -> PathBuf { h.photos.parent().unwrap().to_path_buf() }

    /// Every file, by its path from the folder of the test.
    fn tree(h: &Home) -> Vec<(String, String)> {
        fn walk(d: &Path, out: &mut Vec<PathBuf>) { for e in fs::read_dir(d).into_iter().flatten().flatten() { if e.path().is_dir() { walk(&e.path(), out) } else { out.push(e.path()) } } }
        let mut files = vec![];
        walk(&base(h), &mut files);
        files.iter().map(|f| (text(f.strip_prefix(base(h)).unwrap()), fs::read_to_string(f).unwrap_or_default())).collect()
    }
    /// Where each made-up file is now, by its first name. Every one is there, and only once.
    fn whole(h: &Home, at: &str) -> BTreeMap<String, PathBuf> {
        let mut want: Vec<&str> = THINGS.iter().flat_map(|(t, s)| std::iter::once(t).chain(s.iter())).copied().chain([OTHER]).collect();
        let mut found: Vec<(String, PathBuf)> = tree(h).into_iter().filter(|(_, words)| want.contains(&words.as_str())).map(|(p, words)| (words, base(h).join(p))).collect();
        found.sort();
        want.sort_unstable();
        assert_eq!(found.iter().map(|f| f.0.as_str()).collect::<Vec<_>>(), want, "{at}: a file is lost or there twice");
        found.into_iter().collect()
    }
    fn hidden(h: &Home, p: &Path) -> bool { p.starts_with(h.private()) }
    /// All is well: what describes a thing is beside it, no album that is not private names a hidden thing, the note is gone.
    fn right(h: &Home, at: &str) -> BTreeMap<String, PathBuf> {
        let now = whole(h, at);
        assert!(!h.note().exists(), "{at}: the note is still there");
        for (thing, sides) in THINGS {
            for s in sides {
                assert_eq!(now[*s].parent(), now[thing].parent(), "{at}: {s} is not beside its thing");
                assert!(now[*s].file_name().unwrap().to_string_lossy().starts_with(&stem(&now[thing])), "{at}: {s} has another name");
            }
        }
        for a in crate::albums::list_in(&h.albums) {
            for r in a.items.iter().chain(Some(&a.cover).filter(|c| !c.is_empty())) { assert!(h.place(r, false).is_file(), "{at}: the album {} names {r}, which is not there", a.name); }
        }
        now
    }
    fn sea(h: &Home) -> Vec<String> { crate::albums::list_in(&h.albums).into_iter().find(|a| a.name == "Sea").map_or(vec![], |a| a.items) }

    /// Runs `go` once for each place where it can stop. `check` looks at the disk after the next start.
    fn at_each_stop(name: &str, make: impl Fn() -> (Home, Job), check: impl Fn(&Home, &BTreeMap<String, PathBuf>, bool, &str)) {
        for n in 0.. {
            let (h, job) = make();
            let stopped = until(n, || { shift(&h, job).unwrap(); });
            let at = format!("{name}, stop {n}");
            whole(&h, &at); // before the next start too: nothing is lost
            recover(&h);
            let now = right(&h, &at);
            recover(&h); // and once more changes nothing
            assert_eq!(right(&h, &at), now);
            check(&h, &now, stopped, &at);
            let _ = fs::remove_dir_all(base(&h));
            if !stopped { assert!(n > 5, "{name} has only {n} steps"); return; }
        }
    }

    #[test]
    fn a_hide_can_stop_anywhere() {
        // With a name that is taken there as well: then all its files take the next name.
        for taken in [false, true] {
            at_each_stop("hide", || {
                let h = home("stop-hide");
                if taken { put(&h.place(PHOTO, true), "another photo"); }
                (h, all(true))
            }, |h, now, stopped, at| {
                for t in [PHOTO, CLIP, SHOT] {
                    assert_eq!(sea(h).iter().any(|r| r == t), !hidden(h, &now[t]), "{at}: {t} has its line when it is not hidden");
                    if !stopped { assert!(hidden(h, &now[t])); }
                }
                assert!(sea(h).contains(&OTHER.to_string()));
                if taken { assert!(tree(h).iter().any(|f| f.1 == "another photo"), "{at}: the one that had the name is still there"); }
                // What the stop left is hidden by asking once more.
                let left: Vec<&str> = [PHOTO, CLIP, SHOT].into_iter().filter(|t| !hidden(h, &now[*t])).collect();
                if !left.is_empty() { assert_eq!(shift(h, job(true, &left)).unwrap().gone, left.len()); }
                assert!(THINGS.iter().all(|(t, _)| hidden(h, &right(h, at)[*t])));
            });
        }
    }

    #[test]
    fn an_unhide_can_stop_anywhere() {
        at_each_stop("unhide", || {
            let h = home("stop-unhide");
            shift(&h, all(true)).unwrap();
            put(&h.private_albums().join("Secret.md"), &format!("# Secret\n\n- {PHOTO}\n- {CLIP}\n- {SHOT}\n"));
            (h, all(false))
        }, |h, now, stopped, at| {
            let secret = &crate::albums::list_in(&h.private_albums())[0].items;
            for t in [PHOTO, CLIP, SHOT] {
                assert_eq!(secret.iter().any(|r| r == t), hidden(h, &now[t]), "{at}: {t}");
                if !stopped { assert!(!hidden(h, &now[t])); }
            }
        });
    }

    #[test]
    fn an_undo_can_stop_anywhere() {
        let before = fs::read_to_string(home("text").albums.join("Sea.md")).unwrap();
        at_each_stop("undo of a hide", || { let h = home("stop-undo"); let j = shift(&h, all(true)).unwrap().back; (h, j) }, |h, now, stopped, at| {
            for t in [PHOTO, CLIP, SHOT] { assert_eq!(sea(h).iter().any(|r| r == t), !hidden(h, &now[t]), "{at}: {t}"); }
            if !stopped { assert_eq!(fs::read_to_string(h.albums.join("Sea.md")).unwrap(), before, "the album is as it was, with its cover"); }
        });
        at_each_stop("undo of an unhide", || { let h = home("stop-undo2"); shift(&h, all(true)).unwrap(); let j = shift(&h, all(false)).unwrap().back; (h, j) }, |h, now, stopped, _| {
            if !stopped { assert!([PHOTO, CLIP, SHOT].iter().all(|t| hidden(h, &now[*t]))); }
        });
    }

    #[test]
    fn a_private_album_can_stop_anywhere() {
        let go = |h: &Home| Job { album: Some((h.albums.join("Sea.md"), h.private_albums().join("Sea.md"))), ..all(true) };
        at_each_stop("make an album private", || {
            let h = home("stop-album");
            put(&h.albums.join("Hills.md"), &format!("# Hills\n\n- {CLIP}\n- {OTHER}\n"));
            put(&h.place(PHOTO, true), "another photo");
            let j = go(&h);
            (h, j)
        }, |h, now, stopped, at| {
            let (out, private) = (h.albums.join("Sea.md").is_file(), crate::albums::list_in(&h.private_albums()));
            assert_eq!(out, private.is_empty(), "{at}: one album, on one side");
            let hills = crate::albums::list_in(&h.albums).into_iter().find(|a| a.name == "Hills").unwrap().items;
            assert_eq!(hills.iter().any(|r| r == CLIP), !hidden(h, &now[CLIP]), "{at}");
            if out { return; }
            // Each thing is in it still: under its new name when it is hidden, and as it was when it is not.
            for t in [PHOTO, CLIP, SHOT] { let f = &now[t]; assert!(private[0].items.iter().any(|r| h.place(r, hidden(h, f)) == *f), "{at}: {t} is not in the album"); }
            if !stopped { assert_eq!(private[0].cover, "2024/2024-03/secret-a (2).jpg"); }
        });
        at_each_stop("show an album again", || { let h = home("stop-show"); let j = shift(&h, go(&h)).unwrap().back; (h, j) }, |h, now, stopped, at| {
            let any = [PHOTO, CLIP, SHOT].iter().any(|t| hidden(h, &now[*t]));
            assert!(!(any && h.albums.join("Sea.md").is_file()), "{at}: it shows while something in it is hidden");
            if !stopped { assert!(!any && h.albums.join("Sea.md").is_file() && crate::albums::list_in(&h.private_albums()).is_empty()); }
        });
    }

    #[test]
    fn an_add_is_all_or_nothing() {
        // The words go to a temp file beside it, which takes the name: a stop leaves the temp file, which no list reads.
        let h = home("add");
        let f = h.albums.join("Sea.md");
        put(&h.place("2024/2024-03/new.jpg", false), "new");
        fs::write(h.albums.join("Sea.md.1.0.tmp"), "# Sea\n\n- half").unwrap();
        assert_eq!(sea(&h).len(), 4);
        let held = fs::File::open(&f).unwrap();
        let _ = crate::albums::add_in(&h.albums, "Sea", &["2024/2024-03/new.jpg".into()]);
        drop(held);
        assert!([4, 5].contains(&sea(&h).len()));
        crate::albums::add_in(&h.albums, "Sea", &["2024/2024-03/new.jpg".into(), CLIP.into()]).unwrap();
        assert_eq!((sea(&h).len(), crate::albums::list_in(&h.albums).len()), (5, 1), "what is in it is not added twice");
        crate::albums::take_in(&h.albums, "Sea", &["2024/2024-03/new.jpg".into()]).unwrap(); // the Undo of an add
        assert_eq!(sea(&h).len(), 4);
        whole(&h, "add");
    }

    #[test]
    fn a_file_that_is_open_stays_where_it_was() {
        use std::os::windows::fs::OpenOptionsExt;
        let h = home("held");
        let held = fs::OpenOptions::new().read(true).share_mode(1).open(h.place(CLIP, false)).unwrap(); // as a recorder does
        let went = shift(&h, all(true)).unwrap();
        assert_eq!((went.gone, went.stayed.len(), went.named.is_ok()), (2, 1, true));
        assert_eq!(why(&went.stayed[0], 1), "Another program has it open.");
        let now = right(&h, "held");
        assert!(!hidden(&h, &now[CLIP]) && hidden(&h, &now[PHOTO]) && hidden(&h, &now[SHOT]));
        assert_eq!(sea(&h), [OTHER, CLIP], "it keeps its place in the album");
        drop(held);
        assert_eq!(shift(&h, job(true, &[CLIP])).unwrap().gone, 1);
        // The other way too: one that is open stays hidden, and so does the album it is in.
        put(&h.private_albums().join("Secret.md"), &format!("# Secret\n\n- {CLIP}\n- {SHOT}\n"));
        let held = fs::OpenOptions::new().read(true).share_mode(1).open(h.place(CLIP, true)).unwrap();
        let went = shift(&h, Job { album: Some((h.private_albums().join("Secret.md"), h.albums.join("Secret.md"))), ..job(false, &[CLIP, SHOT]) }).unwrap();
        assert_eq!((went.gone, went.stayed.len(), went.back.album.is_none()), (1, 1, true));
        assert!(h.private_albums().join("Secret.md").is_file() && !h.albums.join("Secret.md").exists());
        drop(held);
        // An album whose file is open: nothing moves at all, and its things may have previews again.
        let h = home("held-album");
        let held = fs::OpenOptions::new().read(true).share_mode(1).open(h.albums.join("Sea.md")).unwrap();
        assert!(shift(&h, Job { album: Some((h.albums.join("Sea.md"), h.private_albums().join("Sea.md"))), ..all(true) }).is_err());
        assert!([PHOTO, CLIP, SHOT].iter().all(|t| !hidden(&h, &right(&h, "held album")[*t])) && sea(&h).len() == 4);
        assert!(kept(&keys_of(&[h.place(CLIP, false)])[0], &h.thumbs.join("none.jpg")).is_ok());
        drop(held);
    }

    #[test]
    fn pictures_of_one_name_take_what_they_share() {
        let h = home("share");
        put(&h.place("2024/2024-03/secret-a.heic", false), "heic");
        shift(&h, job(true, &[PHOTO])).unwrap();
        assert!(h.place("2024/2024-03/secret-a.xmp", false).is_file(), "the other picture is still here and needs it");
        shift(&h, job(true, &["2024/2024-03/secret-a.heic"])).unwrap();
        assert!(h.place("2024/2024-03/secret-a.xmp", true).is_file());
        let h = home("share2");
        put(&h.place("2024/2024-03/secret-a.heic", false), "heic");
        shift(&h, job(true, &[PHOTO, "2024/2024-03/secret-a.heic"])).unwrap();
        assert!(h.place("2024/2024-03/secret-a.xmp", true).is_file() && !h.place("2024/2024-03/secret-a.xmp", false).exists());
    }

    /// Everything outside the private folder: the names of files and folders, and the words in them. That is the walls, the
    /// folders, the albums, the saved list, the previews, the log of the bin and whatever comes next.
    #[test]
    fn a_hidden_thing_leaves_its_name_nowhere() {
        let h = home("trace");
        let file = |r: &str| h.place(r, false);
        let clip = |r: &str, game: &str| { let md = fs::metadata(file(r)).unwrap(); let p = text(&file(r)); serde_json::json!({ "game": game, "name": stem(&file(r)), "path": p, "size": md.len(), "mtime": mtime(&md), "key": keys_of(&[file(r)])[0], "thumb": "", "cloud": false }) };
        put(&h.thumbs.with_file_name("photos-scan.json"), &serde_json::json!({ "root": text(&h.photos), "library": [clip(PHOTO, "2024-03"), clip(OTHER, "2024-03")], "review": [] }).to_string());
        assert!(tree(&h).iter().any(|(p, words)| p.contains("local/") && words.contains("secret-a")));
        shift(&h, all(true)).unwrap();
        for (path, words) in tree(&h).iter().filter(|(p, _)| !p.starts_with("Photos/_private/")) { assert!(!path.contains("secret") && !words.contains("secret"), "{path}: {words}"); }
        assert!(tree(&h).iter().any(|(p, words)| p.ends_with("photos-scan.json") && words.contains("open.jpg")), "the others stay in the list");
    }

    #[test]
    fn the_walls_and_their_counts_have_no_hidden_thing() {
        let h = home("walls");
        shift(&h, all(true)).unwrap();
        assert_eq!((scan_library(&h.photos).len(), scan_clips(&h.clips, false).len(), scan_clips(&h.shots, true).len()), (1, 0, 0));
    }

    #[test]
    fn a_preview_goes_also_when_it_is_being_made() {
        let h = home("previews");
        let of = keys_of(&[h.place(CLIP, false), h.place(OTHER, false)]);
        for n in [format!("{}.jpg", of[0]), format!("{}-full.jpg", of[0]), format!("{}.part.jpg", of[0]), format!("{}.jpg", of[1])] { put(&h.thumbs.join(n), "picture"); }
        let went = shift(&h, job(true, &[CLIP])).unwrap();
        assert_eq!(fs::read_dir(&h.thumbs).unwrap().count(), 1, "only the one of the other photo stays");
        // The page saves the one it was making a moment later.
        let late = h.thumbs.join(format!("{}.jpg", of[0]));
        put(&late, "picture");
        assert!(kept(&of[0], &late).is_err() && !late.exists());
        assert!(kept(&of[1], &h.thumbs.join(format!("{}.jpg", of[1]))).is_ok());
        shift(&h, went.back).unwrap();
        put(&late, "picture");
        assert!(kept(&of[0], &late).is_ok() && late.is_file(), "back again, it may have a preview");
    }

    /// v12 and older look in `Photos`, `Clips` and `Screenshots` in the same way, and open `_private` only by its years.
    #[test]
    fn an_older_version_shows_no_hidden_clip() {
        let h = home("older");
        shift(&h, Job { album: Some((h.albums.join("Sea.md"), h.private_albums().join("Sea.md"))), ..all(true) }).unwrap();
        let old = scan_library(&h.private());
        assert_eq!(old.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["secret-a"], "behind the PIN it shows the photo, as ever, and nothing of the new kinds");
        assert!(scan_library(&h.photos).iter().all(|c| c.name == "open") && scan_clips(&h.clips, false).is_empty() && scan_clips(&h.shots, true).is_empty() && crate::albums::list_in(&h.albums).is_empty());
        // And it reads an album with clips in it, and keeps their lines when it adds a photo.
        let md = format!("# Mix\n\n- {CLIP}\n- {OTHER}\n");
        assert_eq!(crate::albums::parse("Mix".into(), &md).items, [CLIP, OTHER]);
    }

    #[test]
    fn only_what_the_walls_show_can_be_hidden() {
        let h = home("names");
        for f in ["2024/loose.jpg", "_review/blurry/r.jpg", "2024/2024-03/words.txt", "_private/2024/2024-03/in.jpg"] { put(&h.photos.join(f), f); }
        let p = |f: &Path| text(f);
        assert_eq!(h.rel(&p(&h.place(CLIP, false)), false).as_deref(), Some(CLIP));
        assert_eq!(h.rel(&p(&h.place(SHOT, false)).replace('/', "\\"), false).as_deref(), Some(SHOT));
        assert_eq!(h.rel(&p(&h.photos.join("_private/2024/2024-03/in.jpg")), true).as_deref(), Some("2024/2024-03/in.jpg"));
        // Anything else would be hidden in a place that no list looks in.
        for bad in ["2024/loose.jpg", "_review/blurry/r.jpg", "2024/2024-03/words.txt", "_private/2024/2024-03/in.jpg", "2024/2024-03/none.jpg", "2024/../2024/2024-03/open.jpg"] { assert_eq!(h.rel(&p(&h.photos.join(bad)), false), None, "{bad}"); }
        assert!(h.rels(&[p(&h.place(CLIP, false)), "C:/x.jpg".into()], false).is_err());
        assert!(shift(&h, job(true, &[CLIP, "clips/Halo/none.mp4"])).is_err());
        assert!(h.place(CLIP, false).is_file(), "one that is not there stops them all before anything goes");
    }

    #[test]
    fn a_note_that_cannot_end_does_not_stop_hiding_for_good() {
        let h = home("stuck");
        // Half written: nothing had moved.
        put(&h.note(), "{\"hide\":tr");
        recover(&h);
        assert!(!h.note().exists());
        // A second program works right now.
        let held = open_note(&h.note(), true).unwrap();
        recover(&h);
        assert!(shift(&h, all(true)).is_err() && h.place(CLIP, false).is_file());
        drop(held);
        // An album that is no text any more: after ten minutes the note goes aside.
        let c = Change::made(h.albums.join("Sea.md"), "# Sea\n", "# Sea\n");
        fs::write(h.albums.join("Sea.md"), [0xFF, 0xFE, 0x00]).unwrap();
        fs::write(h.note(), serde_json::to_vec(&Note { hide: true, moves: vec![], album: None, out: vec![c], back: vec![] }).unwrap()).unwrap();
        assert!(shift(&h, job(true, &[SHOT])).is_err());
        fs::File::options().write(true).open(h.note()).unwrap().set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(700)).unwrap();
        assert_eq!(shift(&h, job(true, &[SHOT])).unwrap().gone, 1);
        assert!(h.private().join("not-ended.json").is_file());
    }
}
