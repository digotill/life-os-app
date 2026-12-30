//! Looks at the photos in the background program, one at a time with the least priority. It begins by itself, goes on where it stopped, and
//! waits while a game or a film runs. Nothing is downloaded, and it only ever reads.

use super::look::{apart, look, verdict, Is, Seen};
use super::sort::{far, groups, maybe, things};
use super::{add, lines, lock, only, save_groups, Pair, LOOKS, PAIRS};
use crate::faces::run::{now, tell, Now};
use crate::library::Clip;
use crate::turns::rest;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Read;
use std::path::Path;
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime};

type R<T> = Result<T, String>;

/// So many new photos before the groups are made anew, so the page has something to show long before the end.
const SOME: usize = 4_000;

pub(super) fn held(dir: &Path) -> bool { dir.join("held").is_file() }

/// What one look through the photos needs. A test has its own.
pub(super) struct Work<'a> { pub dir: &'a Path, pub thumbs: &'a Path, pub go: &'a dyn Fn() -> bool, pub rest: &'a dyn Fn(Duration) }

impl Work<'_> {
    /// Looks at every photo it has not seen and makes the groups. True when it came to the end.
    pub fn all(&self, library: &[Clip]) -> R<bool> {
        let all = things(library);
        self.forget_gone(library)?;
        let mut seen: HashMap<String, Seen> = lines::<Seen>(&self.dir.join(LOOKS)).into_iter().map(|s| (s.k.clone(), s)).collect();
        let photos = || all.iter().map(|x| x.0).filter(|c| !crate::photoadd::film(Path::new(&c.path)));
        // One that lay in the cloud says more once it is here.
        let due: Vec<&Clip> = photos().filter(|c| seen.get(&c.key).is_none_or(|s| s.cloud && !c.cloud)).collect();
        let sum = photos().count();
        let mut n = Now { step: "look".into(), done: sum - due.len(), all: sum, ..Now::default() };
        let (began, first) = (Instant::now(), n.done);
        let (mut new, mut told): (Vec<(String, Seen)>, _) = (vec![], None::<Instant>);
        let mut fresh = 0;
        for c in &due {
            if !(self.go)() { self.keep(&mut new, &mut seen)?; return self.wait(n); }
            let one = Instant::now();
            if let Some(s) = look(c, self.thumbs) { new.push((c.path.clone(), s)); fresh += 1; }
            n.done += 1;
            if told.is_none_or(|t| t.elapsed() > Duration::from_secs(3)) {
                self.keep(&mut new, &mut seen)?;
                n.left = (began.elapsed().as_secs_f32() / (n.done - first) as f32 * (n.all - n.done) as f32 / 60.0).ceil() as u32;
                tell(self.dir, &n);
                told = Some(Instant::now());
            }
            if fresh >= SOME { fresh = 0; self.keep(&mut new, &mut seen)?; if !self.sort(library, &seen)? { return self.wait(n); } }
            (self.rest)(one.elapsed());
        }
        self.keep(&mut new, &mut seen)?;
        tell(self.dir, &Now { step: "sort".into(), left: 0, ..n.clone() });
        if !self.sort(library, &seen)? { return self.wait(n); }
        tell(self.dir, &Now { step: "done".into(), left: 0, ..n });
        Ok(true)
    }
    fn wait(&self, n: Now) -> R<bool> { tell(self.dir, &Now { step: "wait".into(), ..n }); Ok(false) }

    /// Writes what was seen, but not of a photo that he hid or deleted meanwhile. hide.rs forgets it once more after the move.
    fn keep(&self, new: &mut Vec<(String, Seen)>, seen: &mut HashMap<String, Seen>) -> R<()> {
        if new.is_empty() { return Ok(()); }
        let _one = lock(self.dir)?;
        let l: Vec<Seen> = std::mem::take(new).into_iter().filter(|x| Path::new(&x.0).is_file()).map(|x| x.1).collect();
        add(&self.dir.join(LOOKS), &l)?;
        seen.extend(l.into_iter().map(|s| (s.k.clone(), s)));
        Ok(())
    }

    /// A closer look at each two that may be the same, then the groups. False when something else came up.
    fn sort(&self, library: &[Clip], seen: &HashMap<String, Seen>) -> R<bool> {
        let all: Vec<_> = things(library).into_iter().map(|(c, f)| (c, f, seen.get(&c.key))).collect();
        let Some(two) = maybe(&all.iter().map(|x| (x.0, x.2)).collect::<Vec<_>>(), self.go) else { return Ok(false) };
        let mut pairs: Vec<Pair> = lines(&self.dir.join(PAIRS));
        // One that was looked at before 19.8 was never asked for a filter. Its two small copies say it, no photo is read again.
        let clear = |p: &Pair| p.asked || matches!(p.is, Is::Same | Is::Part) || seen.get(&p.a).zip(seen.get(&p.b)).is_none_or(|(a, b)| a.two_shots(b));
        let had: HashSet<(String, String)> = pairs.iter().filter(|p| clear(p)).map(|p| (p.a.clone(), p.b.clone())).collect();
        let (mut new, mut kept) = (vec![], Instant::now());
        for (i, j) in two {
            let (a, b) = if all[i].0.key < all[j].0.key { (&all[i], &all[j]) } else { (&all[j], &all[i]) };
            if had.contains(&(a.0.key.clone(), b.0.key.clone())) { continue; }
            if !(self.go)() { self.pairs(&mut new, &mut pairs)?; return Ok(false); }
            let one = Instant::now();
            if let Some(is) = self.closer(a, b) { new.push(Pair { a: a.0.key.clone(), b: b.0.key.clone(), is, asked: true }); }
            if kept.elapsed() > Duration::from_secs(5) { self.pairs(&mut new, &mut pairs)?; kept = Instant::now(); }
            (self.rest)(one.elapsed());
        }
        self.pairs(&mut new, &mut pairs)?;
        let mut g = groups(&all, &pairs);
        let _one = lock(self.dir)?;
        // Hidden while this ran: gone from the list of looks by now.
        let there: HashSet<String> = lines::<Seen>(&self.dir.join(LOOKS)).into_iter().map(|s| s.k).collect();
        g.only(&|k| there.contains(k) || all.iter().any(|x| x.0.key == k && crate::photoadd::film(Path::new(&x.0.path)) && Path::new(&x.0.path).is_file()));
        save_groups(self.dir, &g)?;
        Ok(true)
    }
    fn pairs(&self, new: &mut Vec<Pair>, all: &mut Vec<Pair>) -> R<()> {
        let _one = lock(self.dir)?;
        add(&self.dir.join(PAIRS), new)?;
        all.append(new);
        Ok(())
    }

    /// None: one of them has no small copy yet.
    fn closer(&self, a: &(&Clip, Option<&Clip>, Option<&Seen>), b: &(&Clip, Option<&Clip>, Option<&Seen>)) -> Option<Is> {
        let bytes = a.0.size == b.0.size;
        // Films are only the same when each byte is, or nobody could say it without watching both.
        if crate::photoadd::film(Path::new(&a.0.path)) { return if a.0.cloud || b.0.cloud { None } else { Some(if twins(Path::new(&a.0.path), Path::new(&b.0.path), self.go)? { Is::Same } else { Is::Other }) }; }
        let small = |c: &Clip| self.thumbs.join(format!("{}.jpg", c.key));
        let (p, q) = (small(a.0), small(b.0));
        if !p.is_file() || !q.is_file() { return None; }
        let is = apart(&p, &q).map_or(Is::Other, |x| verdict(a.2.unwrap_or(&Seen::default()), b.2.unwrap_or(&Seen::default()), bytes, &x));
        Some(if is != Is::Colour && !bytes && far(a.2, b.2) { Is::Other } else { is })
    }

    /// Photos that are not in the library any more go. When most are gone, the folder is away: then nothing goes.
    fn forget_gone(&self, library: &[Clip]) -> R<()> {
        let keys: HashSet<&str> = library.iter().map(|c| c.key.as_str()).collect();
        let _one = lock(self.dir)?;
        let seen: Vec<Seen> = lines(&self.dir.join(LOOKS));
        let gone = seen.iter().filter(|s| !keys.contains(s.k.as_str())).count();
        if gone == 0 || gone * 2 > seen.len() { return Ok(()); }
        only(self.dir, &|k| keys.contains(k))
    }
}

/// Whether two files are the same to the byte. None: one cannot be read, or something else came up.
fn twins(a: &Path, b: &Path, go: &dyn Fn() -> bool) -> Option<bool> {
    let (mut a, mut b) = (fs::File::open(a).ok()?, fs::File::open(b).ok()?);
    let (mut x, mut y) = (vec![0u8; 1 << 20], vec![0u8; 1 << 20]);
    let full = |f: &mut fs::File, to: &mut [u8]| { let mut n = 0; while n < to.len() { match f.read(&mut to[n..]).ok()? { 0 => break, m => n += m } } Some(n) };
    loop {
        if !go() { return None; }
        let (n, m) = (full(&mut a, &mut x)?, full(&mut b, &mut y)?);
        if n != m || x[..n] != y[..m] { return Some(false); }
        if n == 0 { return Some(true); }
    }
}

fn changed(p: &Path) -> Option<SystemTime> { fs::metadata(p).and_then(|m| m.modified()).ok() }

pub fn start() {
    let _ = std::thread::Builder::new().name("doubles".into()).spawn(|| {
        let (dir, thumbs, trial) = (super::dir(), crate::library::thumbs_dir(), crate::review::trial());
        let (mut ended, mut looked): (Option<Option<SystemTime>>, _) = (None, Instant::now());
        crate::review::calm();
        for old in ["groups.json", "groups2.json", "groups3.json"] { let _ = fs::remove_file(dir.join(old)); } // of 19.0.0 to 19.2.0
        if !trial { sleep(Duration::from_secs(240)); } // the start has enough to do
        loop {
            sleep(Duration::from_secs(4));
            if held(&dir) { continue; }
            // All were looked at: nothing to do until the list of photos is another one, or for six hours.
            let list = crate::photos::cache_file();
            if ended.is_some_and(|e| e == changed(&list)) && looked.elapsed() < Duration::from_secs(6 * 3600) { continue; }
            let free = || trial || crate::turns::held("/photos", false).is_none(); // the same rest as for the words and the faces, and the words go first
            if !free() {
                let n = now(&dir);
                if ["look", "sort"].contains(&n.step.as_str()) { tell(&dir, &Now { step: "wait".into(), ..n }); }
                sleep(Duration::from_secs(10));
                continue;
            }
            let Some(library) = crate::photos::kept_library(ended.is_some()).filter(|l| !l.is_empty()) else { sleep(Duration::from_secs(30)); continue };
            if fs::create_dir_all(&dir).is_err() { sleep(Duration::from_secs(60)); continue; }
            let end = changed(&list);
            let asked = std::cell::Cell::new(Instant::now());
            let go = || {
                if held(&dir) || !trial && (crate::apps::win::saver() || !crate::foryou::quiet()) { return false; }
                if asked.get().elapsed() > Duration::from_secs(20) { asked.set(Instant::now()); return free(); }
                true
            };
            match crate::fault::safe(|| crate::review::with_com(|| Work { dir: &dir, thumbs: &thumbs, go: &go, rest: &|t| if !trial { rest(t) } }.all(&library))) {
                Ok(true) => { ended = Some(end); looked = Instant::now(); }
                Ok(false) => {}
                Err(problem) => { tell(&dir, &Now { problem, ..now(&dir) }); sleep(Duration::from_secs(600)); }
            }
        }
    });
}
