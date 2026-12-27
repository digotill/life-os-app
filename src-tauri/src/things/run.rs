//! Looks at the photos in the background program, one at a time with the least priority. It begins when he presses the button (the file
//! `on`), and later looks at new photos by itself. `now.json` tells the page how far it is. It follows run.rs of the faces.

use super::{add, count, each, look, lock, only, seen, words};
use crate::faces::find::Pic;
use crate::faces::models as net;
use crate::faces::pic;
use crate::faces::run::{changed, now, on, rest, tell, Now};
use crate::library::Clip;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime};
use std::fs;

type R<T> = Result<T, String>;

/// So long between two counts of what is often in the photos.
const COUNT: Duration = Duration::from_secs(120);

pub(super) fn models() -> PathBuf { super::dir().with_file_name("things-model") }

/// The numbers of the words in words.txt, kept beside the model. The file begins with the words themselves: another list, and it is made anew.
pub(super) fn known(to: &Path) -> Vec<Vec<f32>> {
    let (head, n) = (words().collect::<Vec<_>>().join("\n"), words().count());
    let b = fs::read(to.join("words.bin")).unwrap_or_default();
    let Some(b) = b.strip_prefix(head.as_bytes()).filter(|b| b.len() == n * look::LEN * 4) else { return vec![] };
    b.chunks_exact(look::LEN * 4).map(|w| w.chunks_exact(4).map(|x| f32::from_le_bytes([x[0], x[1], x[2], x[3]])).collect()).collect()
}

fn learn(to: &Path) -> R<Vec<Vec<f32>>> {
    let had = known(to);
    if !had.is_empty() { return Ok(had); }
    let r = look::Reader::load(to)?;
    let mut b = words().collect::<Vec<_>>().join("\n").into_bytes();
    for w in words() { for x in r.word(w)? { b.extend(x.to_le_bytes()); } }
    crate::notes::write_whole(&to.join("words.bin"), |f| std::io::Write::write_all(f, &b).map_err(|e| e.to_string()))?;
    Ok(known(to))
}

/// The small copy says enough, and it is there for videos and for what only the cloud has too. Without one the photo itself is opened.
fn open(c: &Clip, thumbs: &Path, half: &Path) -> Option<Pic> {
    pic::file(&thumbs.join(format!("{}.jpg", c.key))).or_else(|| if c.cloud || crate::photoadd::film(Path::new(&c.path)) { None } else { pic::open(c, thumbs, half) })
}

/// What one look through the photos needs. A test has its own.
struct Work<'a> {
    dir: &'a Path,
    thumbs: &'a Path,
    seer: &'a dyn Fn(&Pic) -> R<Vec<i8>>,
    known: &'a [Vec<f32>],
    go: &'a dyn Fn() -> bool,
    rest: &'a dyn Fn(Duration),
}

impl Work<'_> {
    /// Looks at every photo it has not seen. True when it came to the end.
    fn all(&self, library: &[Clip]) -> R<bool> {
        self.forget_gone(library)?;
        let b = seen(self.dir);
        let had: HashSet<&str> = each(&b).map(|x| x.0).collect();
        let due: Vec<&Clip> = library.iter().filter(|c| !had.contains(c.key.as_str())).collect();
        let mut n = Now { step: "look".into(), done: library.len() - due.len(), all: library.len(), ..Now::default() };
        let (began, first) = (Instant::now(), n.done);
        let (mut new, mut fresh, mut counted, mut told) = (vec![], false, Instant::now(), None::<Instant>);
        for c in &due {
            if !(self.go)() {
                self.keep(&mut new)?;
                if fresh { count(self.dir, self.known)?; }
                tell(self.dir, &Now { step: "wait".into(), ..n });
                return Ok(false);
            }
            let one = Instant::now();
            if let Some(p) = open(c, self.thumbs, &self.dir.join("look.jpg")) {
                new.push((c.key.clone(), c.path.clone(), (self.seer)(&p)?));
                fresh = true;
            }
            n.done += 1;
            if told.is_none_or(|t| t.elapsed() > Duration::from_secs(3)) {
                self.keep(&mut new)?;
                n.left = (began.elapsed().as_secs_f32() / (n.done - first) as f32 * (n.all - n.done) as f32 / 60.0).ceil() as u32;
                tell(self.dir, &n);
                told = Some(Instant::now());
            }
            if fresh && counted.elapsed() > COUNT { self.keep(&mut new)?; count(self.dir, self.known)?; (fresh, counted) = (false, Instant::now()); }
            (self.rest)(one.elapsed());
        }
        self.keep(&mut new)?;
        if fresh || !self.dir.join("often.json").is_file() { count(self.dir, self.known)?; }
        tell(self.dir, &Now { step: "done".into(), left: 0, ..n });
        Ok(true)
    }

    /// Writes what was seen, but not of a photo that he hid or deleted meanwhile. hide.rs forgets it once more after the move.
    fn keep(&self, new: &mut Vec<(String, String, Vec<i8>)>) -> R<()> {
        if new.is_empty() { return Ok(()); }
        let _one = lock(self.dir)?;
        let there: Vec<_> = std::mem::take(new).into_iter().filter(|(_, p, _)| Path::new(p).is_file()).map(|(k, _, v)| (k, v)).collect();
        add(self.dir, &there)
    }

    /// Photos that are not in the library any more go. When most are gone, the folder is away: then nothing goes.
    fn forget_gone(&self, library: &[Clip]) -> R<()> {
        let keys: HashSet<&str> = library.iter().map(|c| c.key.as_str()).collect();
        let _one = lock(self.dir)?;
        let b = seen(self.dir);
        let (all, gone) = (each(&b).count(), each(&b).filter(|x| !keys.contains(x.0)).count());
        if gone == 0 || gone * 2 > all { return Ok(()); }
        only(self.dir, &|k| keys.contains(k).then(|| k.into()))
    }
}

pub fn start() {
    let _ = std::thread::Builder::new().name("things".into()).spawn(|| {
        let (dir, thumbs) = (super::dir(), crate::library::thumbs_dir());
        let mut seer = None;
        let (mut ended, mut looked): (Option<Option<SystemTime>>, _) = (None, Instant::now());
        crate::review::calm();
        loop {
            sleep(Duration::from_secs(4));
            if !on(&dir) { seer = None; continue; }
            // All were looked at: nothing to do until the list of photos is another one, or for six hours.
            let list = crate::photos::cache_file();
            if ended.is_some_and(|e| e == changed(&list)) && looked.elapsed() < Duration::from_secs(6 * 3600) { seer = None; continue; }
            if !crate::settings::page_on("/photos") || !crate::previews::free() {
                let n = now(&dir);
                if n.step == "look" || n.step.is_empty() { tell(&dir, &Now { step: "wait".into(), ..n }); }
                sleep(Duration::from_secs(10));
                continue;
            }
            let end = changed(&list);
            match look_through(&dir, &thumbs, &mut seer, ended.is_some()) {
                Ok(true) => { ended = Some(end); looked = Instant::now(); }
                Ok(false) => {}
                Err(problem) => {
                    // He presses Go on when it can be tried again.
                    let _ = fs::remove_file(dir.join("on"));
                    tell(&dir, &Now { problem, ..now(&dir) });
                }
            }
        }
    });
}

fn look_through(dir: &Path, thumbs: &Path, seer: &mut Option<look::Seer>, again: bool) -> R<bool> {
    let to = models();
    if !net::there(&to, look::ALL) {
        let n = std::cell::Cell::new(usize::MAX);
        net::get(&to, look::ALL, &|| on(dir), &|p| if n.replace(p) != p { tell(dir, &Now { step: "get".into(), done: p, all: 100, ..Now::default() }) }).or_else(|e| if e.is_empty() { Ok(()) } else { Err(e) })?;
        if !net::there(&to, look::ALL) { return Ok(false); }
    }
    let known = learn(&to)?;
    if seer.is_none() { *seer = Some(look::Seer::load(&to, crate::review::calm)?); }
    let Some(s) = seer else { return Ok(false) };
    let Some(library) = crate::photos::kept_library(again) else { return Err("Your photos could not be read.".into()) };
    let looked = std::cell::Cell::new(Instant::now());
    let go = || {
        if !on(dir) || crate::apps::win::saver() || !crate::foryou::quiet() { return false; }
        if looked.get().elapsed() > Duration::from_secs(20) { looked.set(Instant::now()); return crate::previews::free() && crate::settings::page_on("/photos"); }
        true
    };
    crate::review::with_com(|| Work { dir, thumbs, seer: &|p| s.photo(p), known: &known, go: &go, rest: &rest }.all(&library))
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::{find, of, tests, top};
    use std::cell::Cell;

    fn clip(p: &Path, key: String) -> Clip { Clip { named: String::new(), game: "2026-01".into(), name: String::new(), path: crate::library::text(p), size: 1, mtime: 1, key, thumb: String::new(), cloud: false, small: false } }

    #[test]
    fn it_goes_on_where_it_stopped_and_a_video_is_known_by_its_copy() {
        let d = tests::tmp("run");
        let t = d.with_file_name("thumbs");
        fs::create_dir_all(&t).unwrap();
        let jpg = crate::review::with_com(|| crate::pc::bin::jpeg(&vec![120; 64 * 64 * 3], 64, 64).unwrap());
        let mut all: Vec<Clip> = (0..6).map(|n| { let p = d.with_file_name(format!("p{n}.jpg")); fs::write(&p, &jpg).unwrap(); clip(&p, tests::key(n)) }).collect();
        for n in [6, 7] { let p = d.with_file_name(format!("p{n}.mp4")); fs::write(&p, "film").unwrap(); all.push(clip(&p, tests::key(n))); }
        fs::write(t.join(format!("{}.jpg", tests::key(6))), &jpg).unwrap(); // the other film has no copy yet
        let (n, stop) = (Cell::new(0), Cell::new(3));
        let seer = |p: &Pic| { assert_eq!((p.w, p.h), (64, 64)); n.set(n.get() + 1); Ok(look::small(&tests::way(0))) };
        let known: Vec<_> = (0..words().count()).map(tests::way).collect();
        let look = |list: &[Clip]| crate::review::with_com(|| Work { dir: &d, thumbs: &t, seer: &seer, known: &known, go: &|| n.get() < stop.get(), rest: &|_| () }.all(list)).unwrap();
        assert!(!look(&all) && now(&d).step == "wait" && each(&seen(&d)).count() == 3);
        stop.set(99);
        assert!(look(&all) && now(&d).step == "done");
        assert_eq!((n.get(), each(&seen(&d)).count(), top(&d)[0].n), (7, 7, 7), "none is looked at twice, and the film without a copy comes later");
        assert!(look(&all[1..]) && each(&seen(&d)).count() == 6);
        look(&[]);
        assert_eq!(each(&seen(&d)).count(), 6, "an empty list means the folder is away");
        fs::remove_dir_all(d.parent().unwrap()).unwrap();
    }

    /// The whole way with the real model on a folder of pictures: `LIFEOS_THINGS_PICS`, `LIFEOS_THINGS_MODELS`, and what to look for in
    /// `LIFEOS_THINGS_WORDS`, with commas. `cargo test things_live -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn things_live() {
        let (Ok(pics), Ok(m), Ok(ask)) = (std::env::var("LIFEOS_THINGS_PICS"), std::env::var("LIFEOS_THINGS_MODELS"), std::env::var("LIFEOS_THINGS_WORDS")) else { return };
        let (d, m) = (tests::tmp("live"), Path::new(&m));
        let s = look::Seer::load(m, || ()).unwrap();
        let known = learn(m).unwrap();
        let mut names = std::collections::HashMap::new();
        let all: Vec<Clip> = fs::read_dir(pics).unwrap().flatten().enumerate().map(|(n, e)| { names.insert(tests::key(n), e.file_name().to_string_lossy().into_owned()); clip(&e.path(), tests::key(n)) }).collect();
        let began = Instant::now();
        assert!(crate::review::with_com(|| Work { dir: &d, thumbs: &d, seer: &|p| s.photo(p), known: &known, go: &|| true, rest: &|_| () }.all(&all)).unwrap());
        println!("{} photos, {} ms each", all.len(), began.elapsed().as_millis() as usize / all.len().max(1));
        let r = look::Reader::load(m).unwrap();
        for w in ask.split(',') { let t = Instant::now(); let hit = find(&seen(&d), &r.word(w).unwrap()); println!("FIND {w}\t{}\t{} ms", hit.iter().map(|k| names[k].as_str()).collect::<Vec<_>>().join(" "), t.elapsed().as_millis()); }
        println!("TOP {:?}", top(&d));
        for c in all.iter().take(12) { println!("OF {} {:?}", names[&c.key], of(&d, &c.key, &known)); }
        fs::remove_dir_all(d.parent().unwrap()).unwrap();
    }
}
