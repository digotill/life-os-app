//! Looks at the photos in the program of the scan (scanner.rs), while he wants it (the file `on`). `now.json` tells the page how far it is. It follows run.rs of the faces.

use super::{add, count, each, look, lock, only, seen, words, LIST, SEEN};
use crate::faces::find::Pic;
use crate::faces::models as net;
use crate::faces::pic;
use crate::faces::run::{go, now, on, tell, wait, Fails, Now, Photos, Waits};
use crate::scan::{ended, held, hurry, rest, same_model, Pressed};
use crate::turns::{crew, hands, Pace, HANDS, WORDS};
use crate::library::Clip;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};
use std::fs;

type R<T> = Result<T, String>;

/// So long between two counts of what is often in the photos, and never more than a small part of the time.
const COUNT: (Duration, u32) = (Duration::from_secs(120), 15);

pub(super) fn models() -> PathBuf { super::dir().with_file_name("things-model") }

/// The numbers of the words in words.txt, kept beside the model. The file begins with words.txt itself: another list, and it is made anew.
pub(super) fn known(to: &Path) -> Vec<Vec<f32>> {
    let n = words().count();
    let b = fs::read(to.join("words.bin")).unwrap_or_default();
    let Some(b) = b.strip_prefix(LIST.as_bytes()).filter(|b| b.len() == n * look::LEN * 4) else { return vec![] };
    b.chunks_exact(look::LEN * 4).map(|w| w.chunks_exact(4).map(|x| f32::from_le_bytes([x[0], x[1], x[2], x[3]])).collect()).collect()
}

fn learn(to: &Path) -> R<Vec<Vec<f32>>> {
    let had = known(to);
    if !had.is_empty() { return Ok(had); }
    let r = look::Reader::load(to)?;
    let mut b = LIST.as_bytes().to_vec();
    for w in words() { for x in r.ways(w.ask)? { b.extend(x.to_le_bytes()); } }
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
    /// The first number says which of the hands asks.
    seer: &'a (dyn Fn(usize, &Pic) -> R<Vec<i8>> + Sync),
    known: &'a [Vec<f32>],
    go: &'a (dyn Fn() -> bool + Sync),
    hands: &'a (dyn Fn() -> usize + Sync),
    rest: &'a dyn Fn(Duration),
}

impl Work<'_> {
    /// Looks at every photo it has not seen. True when it came to the end.
    fn all(&self, library: &[Clip]) -> R<bool> {
        self.forget_gone(library)?;
        let b = seen(self.dir);
        let had: HashSet<&str> = each(&b).map(|x| x.0).collect();
        let due: Vec<&Clip> = library.iter().filter(|c| !had.contains(c.key.as_str())).collect();
        let was = now(self.dir); // also how fast it went the last time
        let mut n = Now { step: "look".into(), done: library.len() - due.len(), all: library.len(), skip: was.skip, fast: was.fast, slow: was.slow, ..Now::default() };
        let (mut pace, mut new, mut told, mut i, mut shut) = (Pace { fast: n.fast, slow: n.slow }, vec![], None::<Instant>, 0, 0);
        let (mut counted, mut took) = (Instant::now(), Duration::ZERO);
        let half: Vec<_> = (0..HANDS).map(|h| self.dir.join(format!("look-{h}.jpg"))).collect();
        if !due.is_empty() { tell(self.dir, &n); } // the first photos take a while
        while i < due.len() {
            let began = Instant::now();
            let hands = (self.hands)();
            let some = &due[i..(i + if hands > 1 { hands * 8 } else { 1 }).min(due.len())];
            // Back at the laptop: the other hands stop at once.
            let done = crew(some, hands, &|| (self.go)() && (hands == 1 || (self.hands)() >= hands), |hand, c| -> R<Option<_>> {
                let Some(p) = open(c, self.thumbs, &half[hand]) else { return Ok(None) };
                Ok(Some((c.key.clone(), c.path.clone(), (self.seer)(hand, &p)?)))
            });
            let came = done.len();
            i += came;
            n.done += came;
            for one in done { match one? { Some(x) => new.push(x), None => shut += 1 } }
            let stopped = came < some.len() && !(self.go)();
            if stopped || i == due.len() || told.is_none_or(|t| t.elapsed() > Duration::from_secs(3)) {
                self.keep(&mut new)?;
                (n.left, n.fast, n.slow) = (pace.minutes(n.all - n.done), pace.fast, pace.slow);
                tell(self.dir, &n);
                told = Some(Instant::now());
            }
            if stopped { tell(self.dir, &Now { step: "wait".into(), ..n }); return Ok(false); }
            if counted.elapsed() > COUNT.0.max(took * COUNT.1) && self.uncounted() {
                self.keep(&mut new)?;
                let t = Instant::now();
                count(self.dir, self.known)?;
                (took, counted) = (t.elapsed(), Instant::now());
            }
            if hands == 1 { (self.rest)(began.elapsed()); }
            pace.add(hands, came, began.elapsed());
        }
        if self.uncounted() { count(self.dir, self.known)?; }
        tell(self.dir, &Now { step: "done".into(), left: 0, skip: shut, ..n });
        Ok(true)
    }

    /// Photos came since the words were counted.
    fn uncounted(&self) -> bool {
        let at = |f: &str| fs::metadata(self.dir.join(f)).and_then(|m| m.modified()).ok();
        at("often.json").is_none_or(|o| at(SEEN).is_some_and(|s| s >= o))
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

/// What the model before saw is of no use any more, and neither is its file. The photos are looked at anew.
fn old(dir: &Path, model: &Path) {
    let Ok(_one) = lock(dir) else { return };
    if fs::remove_file(dir.join("seen.bin")).is_ok() { let _ = fs::remove_file(dir.join("often.json")); }
    for f in look::OLD { let _ = fs::remove_file(model.join(f)); }
}

/// At the start of Life OS, when no scan runs.
pub(crate) fn tidy() {
    let dir = super::dir();
    old(&dir, &models());
    same_model(&dir, SEEN, dir.join(SEEN).is_file());
}

pub(crate) fn start() -> Option<std::thread::JoinHandle<()>> {
    std::thread::Builder::new().name("things".into()).spawn(|| {
        let (dir, thumbs) = (super::dir(), crate::library::thumbs_dir());
        let (mut seer, mut photos, mut fails, mut held_up) = (None, Photos::default(), Fails::default(), Waits::default());
        let mut pressed = Pressed::default();
        crate::review::calm();
        loop {
            sleep(Duration::from_secs(1));
            if !on(&dir) { (seer, photos, fails) = Default::default(); continue; }
            if pressed.again(&dir) { (photos, fails) = Default::default(); }
            if fails.wait() { seer = None; continue; }
            if !photos.news() { seer = None; continue; }
            let why = held(&dir, "/photos", true);
            if held_up.long(why.is_some(), Instant::now()) { seer = None; photos.rest(); }
            if let Some(why) = why { wait(&dir, why, photos.began()); sleep(Duration::from_secs(6)); continue; }
            WORDS.store(true, Ordering::Relaxed); // the faces wait for it
            let end = crate::scanner::work(0, || crate::fault::safe(|| look_through(&dir, &thumbs, &mut seer, &mut photos)));
            WORDS.store(false, Ordering::Relaxed);
            match end {
                Ok(true) => { photos.done(); fails = Fails::default(); ended(&dir); crate::scanner::saw(photos.whole()); }
                Ok(false) => {}
                Err(problem) => { fails.one(); tell(&dir, &Now { problem, ..now(&dir) }); }
            }
        }
    }).ok()
}

fn look_through(dir: &Path, thumbs: &Path, seer: &mut Option<look::Seer>, photos: &mut Photos) -> R<bool> {
    let to = models();
    if !net::there(&to, look::ALL) {
        let n = std::cell::Cell::new(usize::MAX);
        net::get(&to, look::ALL, &|| on(dir), &|p| if n.replace(p) != p { tell(dir, &Now { step: "get".into(), done: p, all: 100, ..Now::default() }) }).or_else(|e| if e.is_empty() { Ok(()) } else { Err(e) })?;
        if !net::there(&to, look::ALL) { return Ok(false); }
    }
    // Another list of words: what was counted with the old one goes, and all is counted anew.
    if known(&to).is_empty() { let _ = fs::remove_file(dir.join("often.json")); }
    let known = learn(&to)?;
    if seer.is_none() { *seer = Some(look::Seer::load(&to, crate::turns::gear)?); }
    let Some(s) = seer else { return Ok(false) };
    let library = photos.all()?;
    crate::review::with_com(|| Work { dir, thumbs, seer: &|hand, p| s.photo(hand, p), known: &known, go: &go(dir, "/photos", true), hands: &hands, rest: &|t| if !hurry(dir) { rest(t) } }.all(library))
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::{find, of, seek, tests, top};
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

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
        let (n, stop) = (AtomicUsize::new(0), AtomicUsize::new(3));
        let seer = |_: usize, p: &Pic| { assert_eq!((p.w, p.h), (64, 64)); n.fetch_add(1, SeqCst); Ok(look::small(&tests::way(0))) };
        let known: Vec<_> = (0..words().count()).map(tests::way).collect();
        let look = |list: &[Clip]| crate::review::with_com(|| Work { dir: &d, thumbs: &t, seer: &seer, known: &known, go: &|| n.load(SeqCst) < stop.load(SeqCst), hands: &|| 1, rest: &|_| () }.all(list)).unwrap();
        assert!(!look(&all) && now(&d).step == "wait" && each(&seen(&d)).count() == 3);
        stop.store(99, SeqCst);
        assert!(look(&all) && now(&d).step == "done" && now(&d).skip == 1);
        assert_eq!(super::super::keys(&d).len(), 7);
        assert_eq!((n.load(SeqCst), each(&seen(&d)).count(), top(&d)[0].n), (7, 7, 7), "none is looked at twice, and the film without a copy comes later");
        assert!(look(&all[1..]) && each(&seen(&d)).count() == 6);
        look(&[]);
        assert_eq!(each(&seen(&d)).count(), 6, "an empty list means the folder is away");
        fs::remove_dir_all(d.parent().unwrap()).unwrap();
    }

    #[test]
    fn what_the_model_before_saw_goes_and_the_new_stays() {
        let d = tests::tmp("old");
        for f in ["seen.bin", "often.json", "on", "see.onnx", "see-2.onnx"] { fs::write(d.join(f), "x").unwrap(); }
        old(&d, &d);
        let there = |f: &str| d.join(f).exists();
        assert!(!there("seen.bin") && !there("often.json") && !there("see.onnx") && there("on") && there("see-2.onnx"));
        fs::write(d.join("often.json"), "x").unwrap();
        old(&d, &d);
        assert!(there("often.json"), "only once");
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
        let hands = std::env::var("LIFEOS_HANDS").ok().and_then(|h| h.parse().ok()).unwrap_or(1);
        let began = Instant::now();
        assert!(crate::review::with_com(|| Work { dir: &d, thumbs: &d, seer: &|h, p| s.photo(h, p), known: &known, go: &|| true, hands: &|| hands, rest: &|_| () }.all(&all)).unwrap());
        println!("{} photos, {} ms each", all.len(), began.elapsed().as_millis() as usize / all.len().max(1));
        let t = Instant::now();
        let r = look::Reader::load(m).unwrap();
        println!("the words took {} ms to load", t.elapsed().as_millis());
        for w in ask.split(',') { let t = Instant::now(); let hit = seek(&seen(&d), &r.word(w).unwrap(), None); println!("FIND {w}\t{} sure\t{}\t{} ms", hit.sure, hit.keys.iter().map(|k| names[k].as_str()).collect::<Vec<_>>().join(" "), t.elapsed().as_millis()); }
        println!("TOP {:?}", top(&d));
        for c in all.iter().take(12) { println!("OF {} {:?}", names[&c.key], of(&d, &c.key, &known)); }
        fs::remove_dir_all(d.parent().unwrap()).unwrap();
    }

    /// The user's own photos for the page of scripts/dev/look, on the laptop only: `LIFEOS_LOOK_TO` is its folder, `LIFEOS_LOOK_N` how many photos are
    /// looked at, spread over the whole library (3000). It reads the library and changes nothing outside that folder. Only numbers are printed.
    /// `cargo test things_look -- --ignored --nocapture`. It goes on where it stopped.
    #[test]
    #[ignore]
    fn things_look() {
        let Ok(to) = std::env::var("LIFEOS_LOOK_TO") else { return };
        let (to, env) = (Path::new(&to), |k: &str, n: usize| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(n));
        let (d, m, pics) = (to.join("things-seen"), to.join("things-model"), to.join("things"));
        for f in [&d, &m, &pics] { fs::create_dir_all(f).unwrap(); }
        net::fetch(&m, look::ALL, &|| true, &|_| ()).unwrap();
        let s = look::Seer::load(&m, || ()).unwrap();
        let known = learn(&m).unwrap();
        let library = crate::photos::kept_library(true).expect("the photos could not be read");
        let n = env("LIFEOS_LOOK_N", 3000).min(library.len());
        assert!(n > 0, "no photos were found");
        let some: Vec<Clip> = (0..n).map(|i| library[i * library.len() / n].clone()).collect();
        let (began, hands, thumbs) = (Instant::now(), env("LIFEOS_HANDS", 4), crate::library::thumbs_dir());
        let _ = fs::remove_file(d.join("often.json"));
        assert!(crate::review::with_com(|| Work { dir: &d, thumbs: &thumbs, seer: &|h, p| s.photo(h, p), known: &known, go: &|| true, hands: &|| hands, rest: &|_| () }.all(&some)).unwrap());
        let b = seen(&d);
        println!("{} of {} photos in {} s with {hands} hands", each(&b).count(), library.len(), began.elapsed().as_secs());
        // The twelve largest groups, twenty photos of each from the surest to the last, so the page shows the edge too.
        let mut groups: Vec<_> = super::super::often(&d).into_iter().zip(words()).zip(&known).filter(|((o, _), _)| o.n > 0).collect();
        println!("groups: {}", groups.iter().map(|((o, _), _)| format!("{} {}", o.name, o.n)).collect::<Vec<_>>().join(", "));
        groups.sort_by(|a, b| b.0.0.n.cmp(&a.0.0.n));
        let mut out = vec![];
        for ((o, w), known) in groups.into_iter().take(12) {
            let hit = find(&b, known, w.from);
            let k = hit.len().min(20);
            let photos: Vec<_> = (0..k).filter_map(|i| {
                let (at, name) = (i * hit.len() / k, format!("{}-{i}.jpg", o.name.replace(' ', "-").to_lowercase()));
                fs::copy(thumbs.join(format!("{}.jpg", hit[at])), pics.join(&name)).or_else(|_| fs::copy(&some.iter().find(|c| c.key == hit[at]).unwrap().path, pics.join(&name))).ok()?;
                Some(serde_json::json!({ "id": format!("{i}"), "file": format!("things/{name}") }))
            }).collect();
            out.push(serde_json::json!({ "id": o.name.replace(' ', "-").to_lowercase(), "title": o.name, "photos": photos }));
        }
        fs::write(to.join("things.json"), serde_json::json!({ "kind": "things", "groups": out }).to_string()).unwrap();
    }
}
