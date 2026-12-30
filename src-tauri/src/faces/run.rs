//! Looks through his photos in the background program, one at a time with the least priority, and sorts the faces it finds.
//! It begins when he presses the button (the file `on`), and later looks at new photos by itself. `now.json` tells the page how far it is.

use super::{book, find, models, pic};
use crate::library::Clip;
use crate::notes::write_atomic;
use crate::scan::{ended, held, hurry, same_model, rest, Pressed};
use crate::turns::{again, crew, hands, Pace, HANDS};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::Path;
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime};
use std::fs;

type R<T> = Result<T, String>;

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Now { /** get, look, wait or done */ pub step: String, /** why it waits: a word of turns.rs */ pub why: String, pub done: usize, pub all: usize, /** minutes that are left, about */ pub left: u32, /** ms for one photo with nobody there, and while he uses the laptop: 0 is not known */ pub fast: f32, pub slow: f32, /** photos that the last whole pass could not open, such as those only the cloud has */ pub skip: usize, pub problem: String }

pub(crate) fn now(dir: &Path) -> Now { fs::read(dir.join("now.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }
/// Not when the folder is gone: he deleted it all while a photo was looked at.
pub(crate) fn tell(dir: &Path, n: &Now) { if !dir.is_dir() { return; } let _ = write_atomic(&dir.join("now.json"), &serde_json::to_string(n).unwrap_or_default()); }

/// He wants it, and this program may go on.
pub(crate) fn on(dir: &Path) -> bool { !crate::scanner::LEAVE.load(std::sync::atomic::Ordering::Relaxed) && dir.join("on").is_file() }

/// So long between two looks at the groups while photos come, and never more than a small part of the time: with 50,000 photos one takes a while.
const SORT: (Duration, u32) = (Duration::from_secs(90), 15);

/// What one look through the photos needs. A test has its own.
pub struct Work<'a> {
    pub dir: &'a Path,
    pub thumbs: &'a Path,
    /// The first number says which of the hands asks.
    pub finder: &'a (dyn Fn(usize, &find::Pic) -> R<Vec<find::Face>> + Sync),
    /** False: something else came up, or he pressed Pause. */
    pub go: &'a (dyn Fn() -> bool + Sync),
    pub hands: &'a (dyn Fn() -> usize + Sync),
    pub rest: &'a dyn Fn(Duration),
}

impl Work<'_> {
    /// Looks at every photo it has not seen. True when it came to the end.
    pub fn all(&self, library: &[Clip]) -> R<bool> {
        let mut photos: Vec<&Clip> = library.iter().filter(|c| !crate::photoadd::film(Path::new(&c.path))).collect();
        // Those he spoke of come first, so the names stand again within minutes.
        let first: HashSet<String> = book::before(self.dir).into_iter().map(|b| b.k).collect();
        photos.sort_by_key(|c| !first.contains(&c.key));
        self.forget_gone(&photos)?;
        let had: HashSet<String> = book::seen(self.dir).into_keys().collect();
        let due: Vec<&&Clip> = photos.iter().filter(|c| !had.contains(&c.key)).collect();
        let was = now(self.dir); // also how fast it went the last time
        let mut n = Now { step: "look".into(), done: photos.len() - due.len(), all: photos.len(), skip: was.skip, fast: was.fast, slow: was.slow, ..Now::default() };
        let (mut pace, mut new, mut told, mut i, mut shut) = (Pace { fast: n.fast, slow: n.slow }, vec![], None::<Instant>, 0, 0);
        let (mut sorted, mut took) = (Instant::now(), Duration::ZERO);
        let half: Vec<_> = (0..HANDS).map(|h| self.dir.join(format!("look-{h}.jpg"))).collect();
        if !due.is_empty() { tell(self.dir, &n); } // the first photos take a while
        while i < due.len() {
            let began = Instant::now();
            let hands = (self.hands)();
            let some = &due[i..(i + if hands > 1 { hands * 8 } else { 1 }).min(due.len())];
            // Back at the laptop: the other hands stop at once.
            let done = crew(some, hands, &|| (self.go)() && (hands == 1 || (self.hands)() >= hands), |hand, c| -> R<Option<_>> {
                // One that cannot be opened now, because only the cloud has it, comes again another day.
                let Some(p) = pic::open(c, self.thumbs, &half[hand]) else { return Ok(None) };
                Ok(Some((c.key.clone(), c.path.clone(), (self.finder)(hand, &p)?.iter().map(|f| book::Kept::from(f).taken(month(&c.game))).collect::<Vec<_>>())))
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
            if stopped { n.step = "wait".into(); tell(self.dir, &n); return Ok(false); }
            if sorted.elapsed() > SORT.0.max(took * SORT.1) && book::stale(self.dir) {
                self.keep(&mut new)?;
                let t = Instant::now();
                sort(self.dir)?;
                (took, sorted) = (t.elapsed(), Instant::now());
            }
            if hands == 1 { (self.rest)(began.elapsed()); }
            pace.add(hands, came, began.elapsed());
        }
        if book::stale(self.dir) { sort(self.dir)?; }
        n.step = "done".into();
        (n.left, n.skip) = (0, shut);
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

/// The month of `2024-07`, counted from year 0.
fn month(of: &str) -> u32 { of.split_once('-').and_then(|(y, m)| Some(y.parse::<u32>().ok()? * 12 + m.get(..2)?.parse::<u32>().ok()?)).unwrap_or(0) }

/// Sorts the faces anew. When he says something meanwhile, the next look sorts them once more.
pub fn sort(dir: &Path) -> R<()> {
    let (mark, said, was) = (book::mark(dir), book::said(dir)?, book::groups(dir));
    let g = book::sort(&book::seen(dir), &said, &was);
    book::keep_groups(dir, &g, &mark).map(|_| ())
}

/// At the start of Life OS, when no scan runs.
pub(crate) fn tidy() { let dir = super::dir(); same_model(&dir, models::name(), super::begun(&dir)); }

/// In the background program: he said something, and nothing more for a while, so the others may find a name now. While the faces are
/// looked at, the scan does this itself.
pub fn start() {
    let _ = std::thread::Builder::new().name("faces".into()).spawn(|| {
        crate::review::calm();
        let dir = super::dir();
        loop {
            sleep(Duration::from_secs(4));
            if book::stale_for(&dir) > Some(Duration::from_secs(8)) && !(on(&dir) && now(&dir).step == "look" && crate::scanner::running()) && crate::previews::free() && crate::fault::safe(|| sort(&dir)).is_err() { sleep(Duration::from_secs(60)); }
        }
    });
}

/// In the program of the scan (scanner.rs).
pub(crate) fn scan() -> Option<std::thread::JoinHandle<()>> {
    std::thread::Builder::new().name("faces".into()).spawn(|| {
        let (dir, thumbs) = (super::dir(), crate::library::thumbs_dir());
        let (mut finder, mut photos, mut fails, mut held_up) = (None, Photos::default(), Fails::default(), Waits::default());
        let mut pressed = Pressed::default();
        crate::review::calm();
        loop {
            sleep(Duration::from_secs(1));
            if !dir.is_dir() { (finder, photos, fails) = Default::default(); continue; }
            if !on(&dir) { (finder, photos, fails) = Default::default(); continue; }
            if pressed.again(&dir) { (photos, fails) = Default::default(); }
            if fails.wait() { finder = None; continue; }
            if !photos.news() { finder = None; continue; }
            let why = held(&dir, "/people", false);
            if held_up.long(why.is_some(), Instant::now()) { finder = None; photos.rest(); }
            if let Some(why) = why { wait(&dir, why, photos.began()); sleep(Duration::from_secs(6)); continue; }
            match crate::scanner::work(1, || crate::fault::safe(|| look(&dir, &thumbs, &mut finder, &mut photos))) {
                Ok(true) => { photos.done(); fails = Fails::default(); ended(&dir); }
                Ok(false) => {}
                Err(problem) => { fails.one(); if dir.is_dir() { tell(&dir, &Now { problem, ..now(&dir) }); } }
            }
        }
    }).ok()
}

/// The page says why nothing moves. `news`: false right after the start, when all may have been looked at long ago. Then it stays quiet.
pub(crate) fn wait(dir: &Path, why: &str, news: bool) { let n = now(dir); if !news && n.step == "done" { return; } if n.why != why || n.step != "wait" { if n.step != "get" { tell(dir, &Now { step: "wait".into(), why: why.into(), problem: String::new(), ..n }); } } }

/// It may not go on: a game, the battery, another program that needs the processor. After two minutes of that the model leaves memory
/// too, some hundred MB that a game can use. It is read again in a few seconds.
#[derive(Default)]
pub(crate) struct Waits(Option<Instant>);
impl Waits {
    pub fn long(&mut self, held: bool, now: Instant) -> bool {
        if !held { self.0 = None; return false; }
        now.duration_since(*self.0.get_or_insert(now)) >= Duration::from_secs(120)
    }
}

/// Something went wrong, such as no internet for the download. It tries again by itself, later each time.
#[derive(Default)]
pub(crate) struct Fails(u32, Option<Instant>);
impl Fails {
    pub fn one(&mut self) { self.0 += 1; self.1 = Some(Instant::now()); }
    pub fn wait(&self) -> bool { self.1.is_some_and(|t| t.elapsed() < again(self.0)) }
}

/// The list of his photos, read again only when one came or went: a look at the folders of the months says so, whoever put it there.
#[derive(Default)]
pub(crate) struct Photos { list: Option<Vec<Clip>>, read: Option<Stamp>, looked: Option<Stamp>, at: Option<Instant>, now: Option<Stamp>, ended: Option<Instant> }
type Stamp = (usize, Option<SystemTime>);
/// The same in letters, to keep it in a file.
pub(crate) fn stands(s: &Stamp) -> String { format!("{} {}", s.0, s.1.and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos())) }
impl Photos {
    /// Photos may be there that were not looked at. After the end it looks at the folders once a minute, and at all of it every six hours:
    /// one that only the cloud had may be here by now.
    pub fn news(&mut self) -> bool {
        if self.at.is_none_or(|t| t.elapsed() > Duration::from_secs(60)) { (self.now, self.at) = (Some(crate::photos::stamp()), Some(Instant::now())); }
        self.looked.is_none() || self.looked != self.now || self.ended.is_some_and(|t| t.elapsed() > Duration::from_secs(6 * 3600))
    }
    /// It came to the end since the start, so what is new now is truly new.
    pub fn began(&self) -> bool { self.looked.is_some() }
    pub fn all(&mut self) -> R<&[Clip]> {
        // He may have edited or renamed one a second ago: with the list from before, it would look gone, and what he said of it too.
        (self.now, self.at) = (Some(crate::photos::stamp()), Some(Instant::now()));
        if self.list.is_none() || self.read != self.now { self.list = crate::photos::kept_library(true); self.read = self.now; }
        self.list.as_deref().ok_or("Your photos could not be read. Life OS tries again later.".into())
    }
    /// The list leaves memory, and nothing of it is taken as looked at.
    pub fn rest(&mut self) { self.list = None; }
    /// The photos of the last whole look, as they stood in the folder.
    pub fn whole(&self) -> String { self.looked.map(|s| stands(&s)).unwrap_or_default() }
    /// All in the list were looked at.
    pub fn done(&mut self) { self.looked = self.read; self.list = None; self.ended = Some(Instant::now()); }
}

fn look(dir: &Path, thumbs: &Path, finder: &mut Option<find::Finder>, photos: &mut Photos) -> R<bool> {
    let to = models::dir();
    if !models::there(&to, models::BOTH) {
        let n = std::cell::Cell::new(usize::MAX);
        models::get(&to, models::BOTH, &|| on(dir), &|p| if n.replace(p) != p { tell(dir, &Now { step: "get".into(), done: p, all: 100, ..Now::default() }) }).or_else(|e| if e.is_empty() { Ok(()) } else { Err(e) })?;
        if !models::there(&to, models::BOTH) { return Ok(false); }
    }
    if finder.is_none() { *finder = Some(find::Finder::load(&to, crate::turns::gear)?); }
    let Some(f) = finder else { return Ok(false) };
    // Its numbers can't be held against those of another finder. The small pictures of the faces go too: another face has their name now.
    if book::seen_by(dir, models::name())? { super::no_pictures(thumbs); }
    for old in models::OLD { let _ = fs::remove_file(to.join(old)); }
    let library = photos.all()?;
    crate::review::with_com(|| Work { dir, thumbs, finder: &|hand, p| f.faces(hand, p), go: &go(dir, "/people", false), hands: &hands, rest: &|t| if !hurry(dir) { rest(t) } }.all(library))
}

/// Whether the look goes on with the next photo: the quick questions each time, the others every few seconds.
pub(crate) fn go(dir: &Path, page: &'static str, first: bool) -> impl Fn() -> bool + Sync {
    let last = std::sync::Mutex::new(Instant::now());
    move || {
        if !on(dir) || crate::turns::stop(first) { return false; }
        let mut last = last.lock().unwrap_or_else(|e| e.into_inner());
        if last.elapsed() < Duration::from_secs(6) { return true; }
        *last = Instant::now();
        held(dir, page, first).is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering::SeqCst};

    fn clip(p: &Path, n: u32) -> Clip { Clip { named: String::new(), game: "2026-01".into(), name: format!("{n}"), path: crate::library::text(p), size: 1, mtime: 1, key: format!("{n:016x}"), thumb: String::new(), cloud: false, small: false } }

    #[test]
    fn the_model_leaves_memory_after_two_minutes_of_waiting_and_not_before() {
        let (mut w, at) = (Waits::default(), Instant::now());
        let after = |s| at + Duration::from_secs(s);
        assert!(!w.long(true, at) && !w.long(true, after(119)) && w.long(true, after(120)));
        assert!(!w.long(false, after(121)) && !w.long(true, after(122)) && !w.long(true, after(230)), "it went on between");
    }

    #[test]
    fn it_goes_on_where_it_stopped_and_forgets_what_is_gone() {
        let d = book::tests::tmp("run");
        let jpg = crate::review::with_com(|| crate::pc::bin::jpeg(&vec![120; 64 * 64 * 3], 64, 64).unwrap());
        let all: Vec<Clip> = (0..9).map(|n| { let p = d.join(format!("p{n}.jpg")); fs::write(&p, &jpg).unwrap(); clip(&p, n) }).collect();
        let (n, stop) = (AtomicU32::new(0), AtomicU32::new(4));
        let finder = |_: usize, p: &find::Pic| {
            assert_eq!((p.w, p.h), (64, 64));
            let k = n.fetch_add(1, SeqCst);
            Ok(vec![find::Face { at: [0.1, 0.1, 0.3, 0.3], good: 0.7, who: book::tests::kept(k % 3, k).who() }])
        };
        let look = |list: &[Clip]| crate::review::with_com(|| Work { dir: &d, thumbs: &d, finder: &finder, go: &|| n.load(SeqCst) < stop.load(SeqCst), hands: &|| 1, rest: &|_| () }.all(list)).unwrap();
        assert!(!look(&all) && now(&d).step == "wait" && book::seen(&d).len() == 4);
        stop.store(99, SeqCst);
        assert!(look(&all));
        assert_eq!((n.load(SeqCst), book::seen(&d).len(), now(&d).step.as_str(), now(&d).done), (9, 9, "done", 9), "none is looked at twice");
        assert!(super::super::keys(&d).is_empty(), "nobody knows which model that was");
        fs::write(d.join("model"), models::name()).unwrap();
        assert_eq!(super::super::keys(&d), all.iter().map(|c| c.key.clone()).collect());
        assert_eq!(book::groups(&d).of.values().collect::<HashSet<_>>().len(), 3);
        // Two photos went to the bin. An empty list means the folder is away.
        assert!(look(&all[2..]) && book::seen(&d).len() == 7);
        look(&[]);
        assert_eq!(book::seen(&d).len(), 7);
        // After a restart on battery: all was looked at, so nothing is said.
        wait(&d, "battery", false);
        assert_eq!(now(&d).step, "done");
        wait(&d, "battery", true);
        assert_eq!((now(&d).step.as_str(), now(&d).why.as_str()), ("wait", "battery"));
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
        let hands = std::env::var("LIFEOS_HANDS").ok().and_then(|h| h.parse().ok()).unwrap_or(1);
        let began = Instant::now();
        assert!(crate::review::with_com(|| Work { dir: &d, thumbs: &d, finder: &|h, p| f.faces(h, p), go: &|| true, hands: &|| hands, rest: &|_| () }.all(&all)).unwrap());
        let g = book::groups(&d);
        let mut sizes = std::collections::HashMap::<u32, usize>::new();
        for x in g.of.values() { *sizes.entry(*x).or_default() += 1; }
        let mut sizes: Vec<usize> = sizes.into_values().collect();
        sizes.sort_by(|a, b| b.cmp(a));
        println!("{} photos, {} ms each, {} faces, groups {sizes:?}", all.len(), began.elapsed().as_millis() as usize / all.len().max(1), book::seen(&d).values().map(Vec::len).sum::<usize>());
        fs::remove_dir_all(&d).unwrap();
    }
}
