//! Looks through his photos in the background program, one at a time with the least priority, and sorts the faces it finds.
//! It begins when he presses the button (the file `on`), and later looks at new photos by itself. `now.json` tells the page how far it is.

use super::{book, find, models, pic};
use crate::library::Clip;
use crate::notes::write_atomic;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::Path;
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime};
use std::fs;

type R<T> = Result<T, String>;

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Now { /** get, look, wait or done */ pub step: String, pub done: usize, pub all: usize, /** minutes that are left, about */ pub left: u32, pub problem: String }

pub(crate) fn now(dir: &Path) -> Now { fs::read(dir.join("now.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }
pub(crate) fn tell(dir: &Path, n: &Now) { let _ = write_atomic(&dir.join("now.json"), &serde_json::to_string(n).unwrap_or_default()); }

pub(crate) fn on(dir: &Path) -> bool { dir.join("on").is_file() }

/// So many photos between two looks at the groups, and so long at most.
const SORT: (usize, Duration) = (400, Duration::from_secs(90));

/// What one look through the photos needs. A test has its own.
pub struct Work<'a> {
    pub dir: &'a Path,
    pub thumbs: &'a Path,
    pub finder: &'a dyn Fn(&find::Pic) -> R<Vec<find::Face>>,
    /** False: something else came up, or he pressed Pause. */
    pub go: &'a dyn Fn() -> bool,
    pub rest: &'a dyn Fn(Duration),
}

impl Work<'_> {
    /// Looks at every photo it has not seen. True when it came to the end.
    pub fn all(&self, library: &[Clip]) -> R<bool> {
        let photos: Vec<&Clip> = library.iter().filter(|c| !crate::photoadd::film(Path::new(&c.path))).collect();
        self.forget_gone(&photos)?;
        let had: HashSet<String> = book::seen(self.dir).into_keys().collect();
        let due: Vec<&&Clip> = photos.iter().filter(|c| !had.contains(&c.key)).collect();
        let mut n = Now { step: "look".into(), done: photos.len() - due.len(), all: photos.len(), ..Now::default() };
        let (began, first) = (Instant::now(), n.done);
        let (mut new, mut fresh, mut sorted, mut told) = (vec![], 0, Instant::now(), None::<Instant>);
        for (c, last) in due.iter().enumerate().map(|(i, c)| (c, i + 1 == due.len())) {
            if !(self.go)() { self.keep(&mut new)?; if fresh > 0 { sort(self.dir)?; } n.step = "wait".into(); tell(self.dir, &n); return Ok(false); }
            let one = Instant::now();
            // One that cannot be opened now, because only the cloud has it, comes again another day.
            if let Some(p) = pic::open(c, self.thumbs, &self.dir.join("look.jpg")) {
                new.push(((**c).key.clone(), c.path.clone(), (self.finder)(&p)?.iter().map(book::Kept::from).collect()));
                fresh += 1;
            }
            n.done += 1;
            if told.is_none_or(|t| t.elapsed() > Duration::from_secs(3)) || last {
                self.keep(&mut new)?;
                let each = began.elapsed().as_secs_f32() / (n.done - first) as f32;
                n.left = (each * (n.all - n.done) as f32 / 60.0).ceil() as u32;
                tell(self.dir, &n);
                told = Some(Instant::now());
            }
            if fresh >= SORT.0 || (fresh > 0 && sorted.elapsed() > SORT.1) { sort(self.dir)?; (fresh, sorted) = (0, Instant::now()); }
            (self.rest)(one.elapsed());
        }
        self.keep(&mut new)?;
        if fresh > 0 || !self.dir.join("groups.json").is_file() { sort(self.dir)?; }
        n.step = "done".into();
        n.left = 0;
        tell(self.dir, &n);
        Ok(true)
    }

    /// Writes what was seen, but not of a photo that he hid or deleted meanwhile. hide.rs forgets it once more after the move, so with
    /// the lock around this no face of a hidden photo stays.
    fn keep(&self, new: &mut Vec<(String, String, Vec<book::Kept>)>) -> R<()> {
        if new.is_empty() { return Ok(()); }
        let _one = book::lock(self.dir)?;
        if !self.dir.is_dir() { new.clear(); return Ok(()); } // he deleted it all
        let there: Vec<_> = std::mem::take(new).into_iter().filter(|(_, p, _)| Path::new(p).is_file()).map(|(k, _, f)| (k, f)).collect();
        book::add(self.dir, &there)
    }

    /// Photos that are not in the library any more go from the files. When most are gone, the folder is away: then nothing goes.
    fn forget_gone(&self, photos: &[&Clip]) -> R<()> {
        let keys: HashSet<&str> = photos.iter().map(|c| c.key.as_str()).collect();
        let _one = book::lock(self.dir)?;
        let seen = book::seen(self.dir);
        let gone = seen.keys().filter(|k| !keys.contains(k.as_str())).count();
        if gone == 0 || gone * 2 > seen.len() { return Ok(()); }
        book::only(self.dir, &|k| keys.contains(k))
    }
}

/// Sorts the faces anew. When he says something meanwhile, the next look sorts them once more.
pub fn sort(dir: &Path) -> R<()> {
    let (said, was) = (book::said(dir)?, book::groups(dir));
    let g = book::sort(&book::seen(dir), &said, &was);
    book::keep_groups(dir, &g).map(|_| ())
}

pub(crate) fn changed(p: &Path) -> Option<SystemTime> { fs::metadata(p).and_then(|m| m.modified()).ok() }

pub fn start() {
    let _ = std::thread::Builder::new().name("faces".into()).spawn(|| {
        let (dir, thumbs) = (super::dir(), crate::library::thumbs_dir());
        let mut finder = None;
        let (mut ended, mut looked): (Option<Option<SystemTime>>, _) = (None, Instant::now());
        crate::review::calm();
        loop {
            sleep(Duration::from_secs(4));
            if !dir.is_dir() { (finder, ended) = (None, None); continue; }
            // He said something: the others may find a name now.
            if book::said(&dir).is_ok_and(|s| s.rev != book::groups(&dir).rev) { let _ = sort(&dir); }
            if !on(&dir) { finder = None; continue; }
            // All were looked at: nothing to do until the list of photos is another one, or for six hours.
            let list = crate::photos::cache_file();
            if ended.is_some_and(|e| e == changed(&list)) && looked.elapsed() < Duration::from_secs(6 * 3600) { finder = None; continue; }
            if !crate::settings::page_on("/people") || !crate::previews::free() { wait(&dir); sleep(Duration::from_secs(10)); continue; }
            let end = changed(&list);
            match look(&dir, &thumbs, &mut finder, ended.is_some()) {
                Ok(true) => { ended = Some(end); looked = Instant::now(); }
                Ok(false) => {}
                Err(problem) => {
                    // He presses Go on when it can be tried again.
                    let _ = fs::remove_file(dir.join("on"));
                    if dir.is_dir() { tell(&dir, &Now { problem, ..now(&dir) }); }
                }
            }
        }
    });
}

/// The page says why nothing moves.
fn wait(dir: &Path) { let n = now(dir); if n.step == "look" || n.step.is_empty() { tell(dir, &Now { step: "wait".into(), ..n }); } }

/// The pause after a photo: short when nobody sits here, longer while he works, the longest on battery.
pub(crate) fn rest(took: Duration) {
    sleep(match (crate::apps::win::on_battery(), crate::apps::win::idle() > Duration::from_secs(60)) {
        (true, _) => crate::previews::pause(took, false),
        (false, true) => took / 5,
        (false, false) => took,
    });
}

fn look(dir: &Path, thumbs: &Path, finder: &mut Option<find::Finder>, again: bool) -> R<bool> {
    let to = models::dir();
    if !models::there(&to, models::BOTH) {
        let n = std::cell::Cell::new(usize::MAX);
        models::get(&to, models::BOTH, &|| on(dir), &|p| if n.replace(p) != p { tell(dir, &Now { step: "get".into(), done: p, all: 100, ..Now::default() }) }).or_else(|e| if e.is_empty() { Ok(()) } else { Err(e) })?;
        if !models::there(&to, models::BOTH) { return Ok(false); }
    }
    if finder.is_none() { *finder = Some(find::Finder::load(&to, crate::review::calm)?); }
    let Some(f) = finder else { return Ok(false) };
    let Some(library) = crate::photos::kept_library(again) else { return Err("Your photos could not be read.".into()) };
    let looked = std::cell::Cell::new(Instant::now());
    let go = || {
        if !on(dir) || crate::apps::win::saver() || !crate::foryou::quiet() { return false; }
        if looked.get().elapsed() > Duration::from_secs(20) { looked.set(Instant::now()); return crate::previews::free() && crate::settings::page_on("/people"); }
        true
    };
    crate::review::with_com(|| Work { dir, thumbs, finder: &|p| f.faces(p), go: &go, rest: &rest }.all(&library))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn clip(p: &Path, n: u32) -> Clip { Clip { named: String::new(), game: "2026-01".into(), name: format!("{n}"), path: crate::library::text(p), size: 1, mtime: 1, key: format!("{n:016x}"), thumb: String::new(), cloud: false, small: false } }

    #[test]
    fn it_goes_on_where_it_stopped_and_forgets_what_is_gone() {
        let d = book::tests::tmp("run");
        let jpg = crate::review::with_com(|| crate::pc::bin::jpeg(&vec![120; 64 * 64 * 3], 64, 64).unwrap());
        let all: Vec<Clip> = (0..9).map(|n| { let p = d.join(format!("p{n}.jpg")); fs::write(&p, &jpg).unwrap(); clip(&p, n) }).collect();
        let (n, stop) = (Cell::new(0u32), Cell::new(4));
        let finder = |p: &find::Pic| {
            assert_eq!((p.w, p.h), (64, 64));
            let k = n.replace(n.get() + 1);
            Ok(vec![find::Face { at: [0.1, 0.1, 0.3, 0.3], good: 0.7, who: book::tests::kept(k % 3, k).who() }])
        };
        let look = |list: &[Clip]| crate::review::with_com(|| Work { dir: &d, thumbs: &d, finder: &finder, go: &|| n.get() < stop.get(), rest: &|_| () }.all(list)).unwrap();
        assert!(!look(&all) && now(&d).step == "wait" && book::seen(&d).len() == 4);
        stop.set(99);
        assert!(look(&all));
        assert_eq!((n.get(), book::seen(&d).len(), now(&d).step.as_str(), now(&d).done), (9, 9, "done", 9), "none is looked at twice");
        assert_eq!(book::groups(&d).of.values().collect::<HashSet<_>>().len(), 3);
        // Two photos went to the bin. An empty list means the folder is away.
        assert!(look(&all[2..]) && book::seen(&d).len() == 7);
        look(&[]);
        assert_eq!(book::seen(&d).len(), 7);
        fs::remove_dir_all(&d).unwrap();
    }

    /// The whole way with the real models on a folder of pictures: `LIFEOS_FACES_PICS` and `LIFEOS_FACES_MODELS`, `cargo test faces_live -- --ignored`.
    #[test]
    #[ignore]
    fn faces_live() {
        let (Ok(pics), Ok(m)) = (std::env::var("LIFEOS_FACES_PICS"), std::env::var("LIFEOS_FACES_MODELS")) else { return };
        let d = book::tests::tmp("live");
        let f = find::Finder::load(Path::new(&m), || ()).unwrap();
        let all: Vec<Clip> = fs::read_dir(pics).unwrap().flatten().enumerate().map(|(n, e)| clip(&e.path(), n as u32)).collect();
        let began = Instant::now();
        assert!(crate::review::with_com(|| Work { dir: &d, thumbs: &d, finder: &|p| f.faces(p), go: &|| true, rest: &|_| () }.all(&all)).unwrap());
        let g = book::groups(&d);
        let mut sizes = std::collections::HashMap::<u32, usize>::new();
        for x in g.of.values() { *sizes.entry(*x).or_default() += 1; }
        let mut sizes: Vec<usize> = sizes.into_values().collect();
        sizes.sort_by(|a, b| b.cmp(a));
        println!("{} photos, {} ms each, {} faces, groups {sizes:?}", all.len(), began.elapsed().as_millis() as usize / all.len().max(1), book::seen(&d).values().map(Vec::len).sum::<usize>());
        fs::remove_dir_all(&d).unwrap();
    }
}
