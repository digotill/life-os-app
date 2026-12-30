//! One scan for his photos: what is in them (things) and who (faces). The two work one after the other in a program of their
//! own (scanner.rs) and know nothing of each other. This puts them together for the one line in the bell: how many photos were not scanned yet, one press, one Pause.
//!
//! In the folder of each of the two:
//!   on     he said yes. It holds the name of the model he said yes to: a newer model looks at all photos anew, so it asks again.
//!   quick  he pressed the button. It tries again at once after a problem, and with a few photos (`now` in it) also on battery and beside other programs.

use crate::faces::run::{now, on, Now};
use crate::faces::{self, models};
use crate::library::Clip;
use crate::notes::write_atomic;
use crate::things;
use crate::turns::Speed;
use serde::Serialize;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;
use std::fs;

type R<T> = Result<T, String>;

/// So many photos take a few minutes: a press scans them now, whatever else goes on.
const FEW: usize = 500;

/// What the line in the bell says. `step`: off (nothing goes on before he presses), get, look or wait.
#[derive(Serialize, Debug, Default, PartialEq)]
pub struct State {
    /** photos that were not scanned */ todo: usize, all: usize,
    /** never scanned any */ fresh: bool,
    step: &'static str,
    /** things or faces: which of the two this is about */ of: &'static str,
    /** of these, for the one of `of`; per cent while it gets the model */ done: usize, sum: usize,
    /** he said yes to both */ of_two: bool,
    /** both together, 0 to 1 */ far: f32,
    /** minutes that are left for both, 0 when nobody knows */ left: u32, /** `left` is with nobody at the laptop */ away: bool,
    why: String, problem: String,
    /** what is downloaded first, in MB */ mb: u64,
    /** cool, away or full: turns.rs */ speed: &'static str,
    /** new photos are scanned by themselves */ auto: bool,
}

/// One of the two, as it stands now.
#[derive(Default, Debug)]
struct Part { of: &'static str, on: bool, now: Now, /** not scanned yet */ todo: usize, /** photos it looks at in all */ sum: usize, /** scanned whole once, and he lets it look at new ones by itself */ auto: bool, any: bool, mb: u64 }

/// So much longer the faces of a photo take than its things: measured with the same photos and one hand. Only until the faces have a speed of their own.
const FACES: f32 = 1.6;
fn weight(p: &Part) -> f32 { if p.of == "faces" { FACES } else { 1.0 } }

/// How far both are together. The faces count for more, as they take longer, and never by the speed of the moment: a bar must not go back.
fn far(parts: &[Part]) -> f32 {
    let sum = |n: fn(&Part) -> usize| parts.iter().filter(|p| p.on).map(|p| n(p) as f32 * weight(p)).sum::<f32>();
    let all = sum(|p| p.sum);
    if all > 0.0 { sum(|p| p.sum.saturating_sub(p.todo)) / all } else { 0.0 }
}

/// Minutes that are left for both, from how fast the last photos went at the speed he chose, and whether that is with nobody at the laptop.
fn left(parts: &[Part], speed: Speed) -> (u32, bool) {
    let on = || parts.iter().filter(|p| p.on);
    let with = |ms: fn(&Now) -> f32| -> Option<u32> {
        // The one that has not begun goes as fast as the other lets expect.
        let guess = on().find(|p| ms(&p.now) > 0.0).map(|p| ms(&p.now) / weight(p))?;
        Some(crate::turns::minutes(on().map(|p| p.todo as f32 * if ms(&p.now) > 0.0 { ms(&p.now) } else { guess * weight(p) }).sum()))
    };
    let (fast, slow) = (with(|n| n.fast), with(|n| n.slow));
    match speed {
        Speed::Cool => (slow.unwrap_or(0), false),
        Speed::Away | Speed::Full => fast.map(|m| (m, true)).or(slow.map(|m| (m, false))).unwrap_or_default(),
    }
}

/// The one that works, then one that needs a press, then one that waits.
fn state(parts: &[Part], all: usize, speed: Speed, alive: bool) -> State {
    let open = || parts.iter().filter(|p| p.todo > 0);
    let works = |p: &&Part| alive && p.on && p.now.problem.is_empty() && matches!(p.now.step.as_str(), "get" | "look");
    let Some(p) = open().find(works).or_else(|| open().find(|p| !p.on && !p.auto)).or_else(|| open().next()) else { return State { all, speed: speed.word(), auto: auto(), ..State::default() } };
    let (left, away) = left(parts, speed);
    let step = if !p.on && !p.auto { "off" } else if works(&p) { if p.now.step == "get" { "get" } else { "look" } } else { "wait" };
    State {
        todo: open().map(|p| p.todo).max().unwrap_or(0), all, fresh: !parts.iter().any(|p| p.any), step, of: p.of,
        done: if p.now.step == "get" { p.now.done } else { p.sum.saturating_sub(p.todo) }, sum: p.sum, of_two: parts.iter().filter(|p| p.on).count() > 1,
        far: far(parts), left, away,
        // "done" and yet photos to do: they came a moment ago, and it did not see them yet.
        why: if step == "wait" && p.now.step == "wait" { p.now.why.clone() } else { String::new() },
        problem: if p.on { p.now.problem.clone() } else { String::new() },
        speed: speed.word(), auto: auto(),
        mb: parts.iter().filter(|p| p.todo > 0).map(|p| p.mb).sum(),
    }
}

/// When a file was written last, and how long it is.
type Stamp = Option<(SystemTime, u64)>;
fn stamp(f: &Path) -> Stamp { fs::metadata(f).ok().and_then(|m| Some((m.modified().ok()?, m.len()))) }

/// The keys of his photos, and which of them are films. Read again only when the list of Photos was saved anew.
type Keys = Arc<Vec<(String, bool)>>;
fn library() -> Option<(Stamp, Keys)> {
    static LAST: Mutex<Option<(Stamp, Keys)>> = Mutex::new(None);
    let at = stamp(&crate::photos::cache_file());
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(l) = last.as_ref().filter(|l| l.0 == at && at.is_some()) { return Some(l.clone()); }
    let l = crate::photos::kept_library(false)?;
    let keys = Arc::new(l.into_iter().map(|c: Clip| { let film = crate::photoadd::film(Path::new(&c.path)); (c.key, film) }).collect::<Vec<_>>());
    *last = Some((at, keys.clone()));
    Some((at, keys))
}

/// How many of `keys` it has not seen, and whether it saw any. The files hold up to 90 MB, so it counts anew only when one of them changed.
fn unseen(at: usize, stamps: (Stamp, Stamp), keys: &[&str], seen: impl FnOnce() -> HashSet<String>) -> (usize, bool) {
    type Last = Option<((Stamp, Stamp), (usize, bool))>;
    static LAST: Mutex<[Last; 2]> = Mutex::new([None, None]);
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(l) = last[at].filter(|l| l.0 == stamps) { return l.1; }
    let seen = seen();
    let n = (keys.iter().filter(|k| !seen.contains(**k)).count(), !seen.is_empty());
    last[at] = Some((stamps, n));
    n
}

/// Not scanned yet, without those that no pass could open. While it looks, it says so itself.
fn todo(on: bool, n: &Now, count: impl FnOnce() -> (usize, bool)) -> (usize, bool) {
    let (todo, any) = if on && n.step == "look" { (n.all.saturating_sub(n.done), n.done > 0) } else { count() };
    (todo.saturating_sub(n.skip), any)
}

pub(crate) fn people() -> bool { crate::settings::page_on("/people") }

fn parts() -> Option<(Vec<Part>, usize)> {
    let (at, all) = library()?;
    let part = |i: usize, of, dir: PathBuf, file: &str, mb, films: bool, model: &str, seen: &dyn Fn(&Path) -> HashSet<String>| {
        let (on, now) = (on(&dir), now(&dir));
        let (todo, any) = todo(on, &now, || {
            let keys: Vec<&str> = all.iter().filter(|k| films || !k.1).map(|k| k.0.as_str()).collect();
            unseen(i, (at, stamp(&dir.join(file))), &keys, || seen(&dir))
        });
        Part { of, on, now, todo, sum: all.iter().filter(|k| films || !k.1).count(), auto: auto() && whole(&dir, model), any, mb }
    };
    let mut l = vec![part(0, "things", things::dir(), things::SEEN, things::size(), true, things::SEEN, &things::keys)];
    // With People switched off nobody looks for faces.
    if people() { l.push(part(1, "faces", faces::dir(), "seen.jsonl", models::missing(&models::dir(), models::BOTH), false, models::name(), &faces::keys)); }
    Some((l, all.len()))
}

#[tauri::command(async)]
pub fn scan_state() -> State {
    // A test build has no scan of its own (lib.rs), and its files say what a check wrote there.
    let alive = crate::scanner::running() || crate::apps::PRETEND.load(std::sync::atomic::Ordering::Relaxed);
    let speed = Speed::now();
    parts().map(|(p, all)| state(&p, all, speed, alive)).unwrap_or(State { speed: speed.word(), auto: auto(), ..State::default() })
}

#[tauri::command(async)]
pub fn scan_speed(to: String) -> R<()> {
    let s = Speed::of(&to).ok_or("Life OS does not know this speed.")?;
    fs::create_dir_all(crate::scanner::dir()).map_err(|e| e.to_string())?;
    write_atomic(&crate::scanner::dir().join("speed"), s.word())
}

/// He pressed the button: both begin, or go on, or try again at once.
#[tauri::command(async)]
pub fn scan_start() -> R<()> {
    let few = scan_state().todo <= FEW;
    let begin = |dir: PathBuf, model: &str| -> R<()> {
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        write_atomic(&dir.join("quick"), if few { "now" } else { "" })?;
        write_atomic(&dir.join("on"), model)
    };
    begin(things::dir(), things::SEEN)?;
    if people() { begin(faces::dir(), models::name())?; }
    Ok(())
}

/// Pause. It stands: also new photos don't begin by themselves before he goes on.
#[tauri::command(async)]
pub fn scan_stop() -> R<()> {
    for d in [things::dir(), faces::dir()] { stop(&d)?; let _ = fs::remove_file(d.join("whole")); }
    Ok(())
}

/// Whether new photos are scanned by themselves. He can switch it off.
fn auto() -> bool { fs::read(crate::scanner::dir().join("auto")).map_or(true, |b| b != b"off") }
#[tauri::command(async)]
pub fn scan_auto(on: bool) -> R<()> {
    fs::create_dir_all(crate::scanner::dir()).map_err(|e| e.to_string())?;
    write_atomic(&crate::scanner::dir().join("auto"), if on { "on" } else { "off" })
}

/// All photos were scanned once with this model, and he did not pause since. So what is not scanned now is new.
fn whole(dir: &Path, model: &str) -> bool { fs::read_to_string(dir.join("whole")).is_ok_and(|m| m == model) }

/// The scan came to its end: what comes from now on is new. `saw`: the photos it knew.
pub(crate) fn finish(saw: &str) {
    for (d, model) in [(things::dir(), things::SEEN), (faces::dir(), models::name())] {
        if on(&d) { let _ = write_atomic(&d.join("whole"), model); let _ = stop(&d); }
    }
    let _ = write_atomic(&crate::scanner::dir().join("saw.txt"), saw);
}

/// In the background program: the long scan of all photos has ended, and he has not heard of it. The few that come later say nothing.
pub(crate) fn done_news() -> bool {
    first(whole(&things::dir(), things::SEEN) && (!people() || whole(&faces::dir(), models::name())), &crate::scanner::dir().join("told-all"))
}

/// True once for each time that `all` came true.
fn first(all: bool, told: &Path) -> bool {
    if !all { let _ = fs::remove_file(told); }
    all && !told.is_file() && write_atomic(told, "yes").is_ok()
}

/// Photos came or went since the last scan ended: it begins by itself, if he lets it.
pub(crate) fn come(stands: &str) {
    if !auto() || fs::read_to_string(crate::scanner::dir().join("saw.txt")).is_ok_and(|s| s == stands) { return; }
    for (d, model) in [(things::dir(), things::SEEN), (faces::dir(), models::name())] {
        if whole(&d, model) && !on(&d) && (model == things::SEEN || people()) { let _ = write_atomic(&d.join("on"), model); }
    }
}

fn stop(dir: &Path) -> R<()> {
    for f in ["quick", "on"] { if let Err(e) = fs::remove_file(dir.join(f)) { if e.kind() != std::io::ErrorKind::NotFound { return Err(e.to_string()); } } }
    Ok(())
}

// ---- For the two that look ----

/// The program of the scan looks at the words now. Asked by the others that wait for them.
pub(crate) fn words() -> bool { on(&things::dir()) && now(&things::dir()).step == "look" && crate::scanner::running() }

/// The scan does not stay up. The bell says why, with "Try again".
pub(crate) fn fell(problem: &str) {
    let dir = if on(&things::dir()) && now(&things::dir()).step != "done" { things::dir() } else { faces::dir() };
    crate::faces::run::tell(&dir, &Now { problem: problem.into(), ..now(&dir) });
}

/// The rest after a photo that took `took`: as long as the work when it goes gently.
pub(crate) fn rest(took: std::time::Duration) { if !crate::turns::fast() && Speed::now() != Speed::Full { std::thread::sleep(took); } }

/// At the start: his yes was for another model, so it ends here. A yes from before 19.5 names none: it counts when this model has begun.
pub(crate) fn same_model(dir: &Path, model: &str, begun: bool) {
    let f = dir.join("on");
    let Ok(said) = fs::read_to_string(&f) else { return };
    if said == model { return; }
    if said.is_empty() && begun { let _ = write_atomic(&f, model); } else { let _ = stop(dir); }
}

/// He pressed the button since the last time this was asked.
#[derive(Default)]
pub(crate) struct Pressed(Stamp);
impl Pressed {
    pub fn again(&mut self, dir: &Path) -> bool {
        let at = stamp(&dir.join("quick"));
        let yes = at.is_some() && at != self.0;
        self.0 = at;
        yes
    }
}

/// Few photos, and he wants them now.
pub(crate) fn hurry(dir: &Path) -> bool { fs::read(dir.join("quick")).is_ok_and(|b| b == b"now") }
/// All are scanned: the next ones wait for a quiet moment again.
pub(crate) fn ended(dir: &Path) { let _ = fs::remove_file(dir.join("quick")); }

/// Why it may not go on, as turns.rs says it. The charger and the other programs don't count when he wants it now, nor
/// the other programs at full speed with nobody here. A game and a film do.
pub(crate) fn held(dir: &Path, page: &str, first: bool) -> Option<&'static str> {
    crate::turns::held(page, first).filter(|w| !matches!(*w, "battery" | "busy") || !hurry(dir)).filter(|w| *w != "busy" || !crate::turns::fast())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part(of: &'static str, on: bool, step: &str, todo: usize) -> Part { Part { of, on, now: Now { step: step.into(), done: 3, all: 9, ..Now::default() }, todo, sum: 9, auto: false, any: true, mb: 0 } }

    #[test]
    fn the_end_of_the_long_scan_is_told_once() {
        let f = std::env::temp_dir().join(format!("life-os-told-{}", std::process::id()));
        assert_eq!([false, true, true, false, true].map(|all| first(all, &f)), [false, true, false, false, true], "again after a pause");
        let _ = fs::remove_file(f);
    }

    #[test]
    fn one_line_for_both() {
        let say = |a, b| { let s = state(&[a, b], 9, Speed::Away, true); (s.step, s.of, s.todo) };
        assert_eq!(say(part("things", true, "done", 0), part("faces", true, "done", 0)), ("", "", 0), "all are scanned");
        assert_eq!(say(part("things", false, "", 9), part("faces", false, "", 8)), ("off", "things", 9));
        assert_eq!(say(part("things", true, "look", 2), part("faces", true, "wait", 8)), ("look", "things", 8));
        assert_eq!(say(part("things", true, "done", 0), part("faces", true, "look", 5)), ("look", "faces", 5));
        assert_eq!(say(part("things", true, "done", 0), part("faces", false, "", 5)), ("off", "faces", 5), "a new model for one of them");
        assert_eq!(say(part("things", true, "done", 5), part("faces", true, "done", 5)), ("wait", "things", 5), "five new ones came");
        let new = |of, todo| Part { auto: true, ..part(of, false, "done", todo) };
        assert_eq!(say(new("things", 5), new("faces", 5)), ("wait", "things", 5), "new ones begin by themselves");
        assert_eq!(say(new("things", 5), part("faces", false, "", 9)), ("off", "faces", 9), "a new model for the faces waits for his press");
        let bad = Part { now: Now { step: "get".into(), problem: "No internet.".into(), ..Now::default() }, ..part("things", true, "", 9) };
        let s = state(&[bad], 9, Speed::Full, true);
        assert_eq!((s.step, s.problem.as_str(), s.speed), ("wait", "No internet.", "full"));
        assert_eq!(state(&[part("things", true, "look", 2)], 9, Speed::Away, false).step, "wait", "its program is not up yet");
    }

    #[test]
    fn one_bar_and_one_time_for_both() {
        let p = |of, todo, fast, slow| Part { now: Now { step: "look".into(), fast, slow, ..Now::default() }, sum: 1000, ..part(of, true, "", todo) };
        // Half of the things are done: 500 of 1,000 + 1,600. The faces have no speed yet: 1.6 times that of the things.
        let l = [p("things", 500, 600.0, 9000.0), p("faces", 1000, 0.0, 0.0)];
        assert!((far(&l) - 500.0 / 2600.0).abs() < 0.001);
        assert_eq!(left(&l, Speed::Away), (21, true), "300 s and 960 s");
        assert_eq!(left(&[p("things", 0, 600.0, 0.0), p("faces", 600, 2000.0, 0.0)], Speed::Away), (20, true), "a speed of their own");
        assert_eq!(left(&[p("things", 60, 0.0, 4000.0)], Speed::Away), (4, false), "he sat at the laptop all the time");
        assert_eq!(left(&[p("things", 60, 0.0, 0.0)], Speed::Away), (0, false));
        let both = [p("things", 60, 1000.0, 4000.0)];
        assert_eq!([Speed::Cool, Speed::Full].map(|s| left(&both, s)), [(4, false), (1, true)], "at the speed he chose");
        let off = Part { on: false, ..p("faces", 1000, 0.0, 0.0) };
        assert!((far(&[p("things", 500, 0.0, 0.0), off]) - 0.5).abs() < 0.001, "People is not asked for");
    }

    #[test]
    fn those_that_no_pass_could_open_are_not_counted() {
        let n = |step: &str| Now { step: step.into(), done: 90, all: 100, skip: 4, ..Now::default() };
        assert_eq!(todo(true, &n("look"), || unreachable!()), (6, true));
        assert_eq!(todo(true, &n("done"), || (4, true)), (0, true));
        assert_eq!(todo(true, &n("wait"), || (9, true)), (5, true), "five came since");
    }

    #[test]
    fn a_yes_is_for_one_model_and_a_press_counts_once() {
        let d = std::env::temp_dir().join(format!("life-os-scan-{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        let on = |said: &str, begun| { fs::write(d.join("on"), said).unwrap(); same_model(&d, "b", begun); fs::read_to_string(d.join("on")).ok() };
        assert_eq!([on("b", false), on("", true)], [Some("b".into()), Some("b".into())]);
        assert_eq!([on("a", true), on("", false)], [None, None], "another model asks again");
        let mut p = Pressed::default();
        assert!(!p.again(&d) && !hurry(&d));
        fs::write(d.join("quick"), "now").unwrap();
        assert!(p.again(&d) && !p.again(&d) && hurry(&d));
        ended(&d);
        assert!(!p.again(&d) && !hurry(&d));
        fs::remove_dir_all(&d).unwrap();
    }
}
