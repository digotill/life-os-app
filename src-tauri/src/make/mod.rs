//! Make: Claude writes a small tool, a page of its own, and it runs in a locked frame on `/jarvis`.
//! One tool is made at a time, on a thread of its own, so it goes on while another page is open: `write.rs` asks, `files.rs`
//! saves each version as soon as it is whole, the page looks at it in a frame that nobody sees (`frame.rs`) and says here what
//! it found, and Claude repairs that, twice at most. What nobody looked at is never called looked at.

mod files;
pub mod frame;
pub mod open;
mod write;

use crate::claude::{self, Door, Fault, Kind};
use files::{Tool, Version};
use serde::Serialize;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};
use write::Want;

type R<T> = Result<T, String>;

/// Times that Claude repairs what the look found.
const REPAIRS: u32 = 2;
/// How long the page may take to look. Without a word from it the tool stands there as "not looked at".
const LOOK: Duration = Duration::from_secs(60);
/// Letters one wish may have.
const LONG: usize = 20_000;
/// Letters of the end of the page that are shown while it is written.
const TAIL: usize = 900;
const BUSY: &str = "A tool is being made right now. Stop it first, or wait until it is done.";

/// The tool that is being made, or the last one that was.
#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Job {
    id: u64,
    /// Its folder, "" for a new one until it is whole.
    tool: String,
    title: String,
    wish: String,
    /// `writing`, `looking`, `repairing` or `done`.
    step: &'static str,
    /// Letters written so far, the last of them, and how often the answer went on after its longest length.
    letters: usize,
    tail: String,
    more: usize,
    version: u32,
    said: String,
    /// The number of the look that is asked for, and what the last one found.
    look: u32,
    points: Vec<String>,
    bad: Vec<String>,
    problem: String,
    dollars: f64,
}

struct Look { points: Vec<String>, bad: Vec<String> }
struct Live { job: Job, stop: Arc<AtomicBool>, look: Option<Look> }
static LIVE: Mutex<Option<Live>> = Mutex::new(None);
fn live<T>(f: impl FnOnce(&mut Option<Live>) -> T) -> T { f(&mut LIVE.lock().unwrap_or_else(|e| e.into_inner())) }

fn stamp() -> (String, String) { let n = chrono::Local::now(); (n.format("%Y-%m-%d").to_string(), n.format("%H:%M").to_string()) }

/// The wishes that led to the version that shows, the oldest first.
fn way(t: &Tool) -> Vec<String> {
    let (mut all, mut at) = (vec![], t.now());
    while let Some(v) = at {
        all.push(v.wish.clone());
        at = t.versions.iter().find(|x| x.n == v.from && x.n < v.n);
    }
    all.reverse();
    all
}

/// Makes one version, from the wish to the last repair. `tell` hears each step, `see` asks the page to look and waits.
fn work(door: &Door, home: &Path, mut job: Job, stop: claude::Stop, tell: &mut dyn FnMut(&Job), see: &mut dyn FnMut(&Job) -> Option<Look>) -> Job {
    let r = make(door, home, &mut job, stop, tell, see);
    // A stop is no fault. What is whole is saved by then.
    job.problem = match r { Err(e) if e == Fault::Stopped.to_string() => "Stopped.".into(), Err(e) => e, Ok(()) => String::new() };
    (job.step, job.tail) = ("done", String::new());
    job
}

/// One answer of Claude for this job, and what it cost.
fn asks(door: &Door, home: &Path, job: &mut Job, step: &'static str, want: &Want, stop: claude::Stop, tell: &mut dyn FnMut(&Job)) -> R<String> {
    (job.step, job.letters, job.more, job.tail) = (step, 0, 0, String::new());
    tell(job);
    let (before, mut last) = (claude::spent(Kind::Make), Instant::now() - Duration::from_secs(1));
    let got = write::ask(door, want, stop, &mut |t, more| {
        if last.elapsed() < Duration::from_millis(120) && more == job.more { return; }
        last = Instant::now();
        (job.letters, job.more) = (t.chars().count(), more);
        job.tail = t.char_indices().rev().nth(TAIL - 1).map_or(t, |(i, _)| &t[i..]).into();
        if step == "writing" { job.title = write::title(t); }
        tell(job);
    });
    // The count of the month is all there is, and only this thread adds to this line. A new month starts it anew.
    let after = claude::spent(Kind::Make);
    let cost = if after < before { after } else { after - before };
    job.dollars += cost;
    if !job.tool.is_empty() { let _ = files::note_cost(home, &job.tool, cost); }
    write::page(&got.map_err(String::from)?)
}

fn make(door: &Door, home: &Path, job: &mut Job, stop: claude::Stop, tell: &mut dyn FnMut(&Job), see: &mut dyn FnMut(&Job) -> Option<Look>) -> R<()> {
    let old = if job.tool.is_empty() { None } else { Some((files::one(home, &job.tool)?, files::html(home, &job.tool)?)) };
    let wish = job.wish.clone();
    let mut html = match &old {
        None => asks(door, home, job, "writing", &Want::New(&wish), stop, tell)?,
        Some((t, html)) => asks(door, home, job, "writing", &Want::Change { html, before: &way(t), wish: &wish }, stop, tell)?,
    };
    (job.title, job.said) = (write::title(&html), write::said(&html));
    let (day, time) = stamp();
    let new = Version::new(&day, &job.wish, &job.said);
    let first = job.tool.is_empty();
    (job.tool, job.version) = files::save(home, old.is_some().then_some(job.tool.as_str()), &job.title, &html, new, &format!("{day} {time}"))?;
    if first { files::note_cost(home, &job.tool, job.dollars)?; }

    for round in 0..=REPAIRS {
        (job.step, job.tail, job.look) = ("looking", String::new(), job.look + 1);
        tell(job);
        if stop() { return Err(Fault::Stopped.into()); }
        let Some(l) = see(job) else { return if stop() { Err(Fault::Stopped.into()) } else { Err("It is made, but the look at it did not end. Try it yourself.".into()) } };
        (job.points, job.bad) = (l.points, l.bad);
        files::note(home, &job.tool, job.version, &job.points, &job.bad)?;
        if job.bad.is_empty() || round == REPAIRS { break; }
        let bad = job.bad.clone();
        html = asks(door, home, job, "repairing", &Want::Repair { html: &html, bad: &bad }, stop, tell)?;
        files::mend(home, &job.tool, job.version, &html)?;
        // What was seen in the page before is no word about this one.
        (job.points, job.bad) = (vec![], vec![]);
        files::note(home, &job.tool, job.version, &[], &[])?;
    }
    Ok(())
}

/// No name, no step and no delete under the hands of the thread that writes it.
fn still(name: &str) -> R<()> { live(|l| if l.as_ref().is_some_and(|l| l.job.step != "done" && l.job.tool == name) { Err(BUSY.into()) } else { Ok(()) }) }

#[tauri::command(async)]
pub fn make_list() -> Vec<Tool> { files::list(&files::home()) }

/// The tool that is being made, for a page that was opened again.
#[tauri::command(async)]
pub fn make_job() -> Option<Job> { live(|l| l.as_ref().map(|l| l.job.clone())) }

/// The window that shows the tools and looks at them. The background process has none, and builds nothing.
static APP: OnceLock<AppHandle> = OnceLock::new();
pub fn watch(app: &AppHandle) { let _ = APP.set(app.clone()); }
/// Jarvis builds a new tool (`jarvis.rs`): the number of the job, for its card. The tool gets these words alone, nothing of the chat.
pub(crate) fn build(wish: &str) -> R<u64> {
    let app = APP.get().ok_or("Tools are built on the laptop only, with Life OS open.")?;
    make_send(app.clone(), None, wish.into()).map(|j| j.id)
}

/// Makes a tool, or a new version of `tool`.
#[tauri::command(async)]
pub fn make_send(app: AppHandle, tool: Option<String>, wish: String) -> R<Job> {
    static IDS: AtomicU64 = AtomicU64::new(1);
    let wish = wish.trim().to_string();
    if wish.is_empty() { return Err("Say what it should be.".into()); }
    if wish.chars().count() > LONG { return Err(format!("That is too long: {LONG} letters at most.")); }
    let door = claude::door().map_err(String::from)?;
    frame::ready()?;
    let home = files::home();
    if let Some(t) = &tool { files::one(&home, t)?; }
    let stop = Arc::new(AtomicBool::new(false));
    let job = Job { id: IDS.fetch_add(1, Relaxed), tool: tool.unwrap_or_default(), wish, step: "writing", ..Job::default() };
    live(|l| {
        if l.as_ref().is_some_and(|l| l.job.step != "done") { return Err(BUSY.to_string()); }
        *l = Some(Live { job: job.clone(), stop: stop.clone(), look: None });
        Ok(())
    })?;
    let (first, id) = (job.clone(), job.id);
    std::thread::spawn(move || {
        let tell = |j: &Job| { live(|l| if let Some(l) = l.as_mut().filter(|l| l.job.id == id) { l.job = j.clone(); l.look = None; }); let _ = app.emit("make", j); };
        let mut see = |_: &Job| {
            let end = Instant::now() + LOOK;
            while Instant::now() < end && !stop.load(Relaxed) {
                if let Some(got) = live(|l| l.as_mut().and_then(|l| l.look.take())) { return Some(got); }
                std::thread::sleep(Duration::from_millis(50));
            }
            None
        };
        let done = work(&door, &home, first, &|| stop.load(Relaxed), &mut { tell }, &mut see);
        tell(&done);
    });
    Ok(job)
}

#[tauri::command(async)]
pub fn make_stop() { live(|l| if let Some(l) = l { l.stop.store(true, Relaxed) }) }

/// What the page saw in its locked frame. Only for the look that was asked for last.
#[tauri::command(async)]
pub fn make_looked(id: u64, look: u32, points: Vec<String>, bad: Vec<String>) {
    let short = |v: Vec<String>, n: usize| v.into_iter().take(n).map(|t| t.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(600).collect()).collect();
    live(|l| if let Some(l) = l.as_mut().filter(|l| l.job.id == id && l.job.look == look && l.job.step == "looking") { l.look = Some(Look { points: short(points, 4), bad: short(bad, 8) }); });
}

/// The address of a tool in its frame. `probe`: for the look, which does not count as a use.
#[tauri::command(async)]
pub fn make_show(name: String, probe: bool) -> R<String> {
    frame::ready()?;
    let home = files::home();
    let html = files::html(&home, &name)?;
    if !probe { let (day, time) = stamp(); let _ = files::opened(&home, &name, &format!("{day} {time}")); } // a tool opens also while OneDrive holds its notes
    Ok(frame::put(html, probe))
}

#[tauri::command(async)]
pub fn make_kept(name: String) -> R<files::Kept> { files::kept(&files::home(), &name) }
#[tauri::command(async)]
pub fn make_keep(name: String, text: String, since: u64) -> R<u64> { files::keep(&files::home(), &name, &text, since) }

#[tauri::command(async)]
pub fn make_step(name: String, to: u32) -> R<Tool> { still(&name)?; files::step(&files::home(), &name, to, &stamp().0) }
#[tauri::command(async)]
pub fn make_rename(name: String, to: String) -> R<String> { still(&name)?; files::rename(&files::home(), &name, &to) }
#[tauri::command(async)]
pub fn make_copy(name: String) -> R<String> { still(&name)?; let (day, time) = stamp(); files::copy(&files::home(), &name, &format!("{day} {time}")) }

/// Takes a tool away, with all it has. It waits in the bin; the key is for Undo.
#[tauri::command(async)]
pub fn make_remove(name: String) -> R<String> {
    still(&name)?;
    let (day, time) = stamp();
    crate::recycle::folder_in(&crate::library::onedrive(), &files::dir(&files::home(), &name)?, &day, &time, "deleted in Life OS make")
}

#[derive(Serialize)]
pub struct Apps { claude: bool, opencode: bool, folders: Vec<String> }
/// Which of the two apps are on this laptop, and the folders that were chosen for them.
#[tauri::command(async)]
pub fn make_apps() -> Apps { Apps { claude: open::App::Claude.there(), opencode: open::App::OpenCode.there(), folders: open::folders() } }

/// The Windows folder picker. The page saves the choice as a setting, and settings.rs checks it once more.
#[tauri::command(async)]
pub fn make_folder_pick(window: tauri::WebviewWindow) -> R<Option<String>> {
    let got = crate::picker::pick(&window, crate::picker::Pick { folders: true, many: false, title: "Which folder may Claude and OpenCode work in?", types: &[] })?;
    let Some(f) = got.into_iter().next().map(|p| p.to_string_lossy().into_owned()) else { return Ok(None) };
    open::fits(&f, &crate::notes::root())?;
    Ok(Some(f))
}

#[tauri::command(async)]
pub fn make_open(app: String, folder: String, words: String, tool: Option<String>) -> R<()> { open::open(open::App::of(&app)?, &folder, &words, tool.as_deref()) }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::claude::tests::{text, Act, Fake};
    use std::cell::{Cell, RefCell};

    fn tmp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("life-os-making-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }
    fn say(title: &str, body: &str) -> Act { Act::Say(vec![text(&format!("<!doctype html><title>{title}</title><meta name=\"description\" content=\"About {body}.\"><p>{body}</p></html>"))], "end_turn") }
    fn job(tool: &str, wish: &str) -> Job { Job { id: 1, tool: tool.into(), wish: wish.into(), step: "writing", ..Job::default() } }
    fn ok() -> Option<Look> { Some(Look { points: vec!["It opens without an error.".into()], bad: vec![] }) }
    fn bad(t: &str) -> Option<Look> { Some(Look { points: vec![], bad: vec![t.into()] }) }

    #[test]
    fn a_tool_is_saved_when_it_is_whole_then_looked_at_and_repaired() {
        let (h, f) = (tmp("whole"), Fake::new(vec![say("Tea timer", "one"), say("Tea timer", "two")]));
        let steps = RefCell::new(vec![]);
        let looks = Cell::new(0);
        let done = work(&f.door, &h, job("", "a tea timer"), &|| false, &mut |j| { let mut s = steps.borrow_mut(); if s.last() != Some(&j.step) { s.push(j.step); } }, &mut |j| {
            looks.set(looks.get() + 1);
            assert_eq!((j.step, j.tool.as_str(), j.version, j.look), ("looking", "Tea timer", 1, looks.get()));
            assert!(files::html(&h, "Tea timer").unwrap().contains(if looks.get() == 1 { "<p>one" } else { "<p>two" }), "the page looks at what is saved");
            if looks.get() == 1 { bad("on opening: x is not defined") } else { ok() }
        });
        assert_eq!(*steps.borrow(), ["writing", "looking", "repairing", "looking"]);
        assert_eq!((done.step, done.problem.as_str(), done.points.len(), done.bad.len(), done.said.as_str()), ("done", "", 1, 0, "About one."));
        let t = files::one(&h, "Tea timer").unwrap();
        assert_eq!((t.versions.len(), t.version, t.now().unwrap().points[0].as_str(), t.now().unwrap().wish.as_str()), (1, 1, "It opens without an error.", "a tea timer"), "a repair is the same version");
        assert!(t.dollars > 0.0 && done.dollars > 0.0);
        let sent = f.asked()[1]["messages"][0]["content"].to_string();
        assert!(sent.contains("on opening: x is not defined") && sent.contains("<p>one") && !sent.contains("a tea timer"));
    }

    #[test]
    fn after_two_repairs_it_says_what_is_still_wrong() {
        let (h, f) = (tmp("twice"), Fake::new((0..5).map(|_| say("A", "x")).collect()));
        let done = work(&f.door, &h, job("", "a"), &|| false, &mut |_| {}, &mut |_| bad("too wide"));
        assert_eq!((f.asked().len(), done.look, done.bad.as_slice(), done.problem.as_str()), (3, 3, &["too wide".to_string()][..], ""));
        assert_eq!(files::one(&h, "A").unwrap().now().unwrap().bad, ["too wide"]);
    }

    #[test]
    fn nobody_looked_is_never_called_looked_at() {
        let (h, f) = (tmp("nobody"), Fake::new(vec![say("A", "x")]));
        let done = work(&f.door, &h, job("", "a"), &|| false, &mut |_| {}, &mut |_| None);
        assert!(done.points.is_empty() && done.problem.contains("did not end") && files::one(&h, "A").unwrap().now().unwrap().points.is_empty());
        assert!(files::html(&h, "A").is_ok(), "the tool is there all the same");
        // A repair that fails leaves the page from before, and no point about a page that is gone.
        let f = Fake::new(vec![say("B", "x"), Act::Say(vec![text("I cannot do that.")], "end_turn")]);
        let done = work(&f.door, &h, job("", "b"), &|| false, &mut |_| {}, &mut |_| bad("broken"));
        assert_eq!((done.bad.as_slice(), done.problem.as_str()), (&["broken".to_string()][..], "Claude made no tool. It said: I cannot do that."));
        assert!(files::html(&h, "B").unwrap().contains("<p>x"));
    }

    #[test]
    fn a_change_starts_from_the_version_that_shows() {
        let h = tmp("change");
        let made = |acts, j: Job| { let f = Fake::new(acts); let d = work(&f.door, &h, j, &|| false, &mut |_| {}, &mut |_| ok()); (d, f.asked()) };
        made(vec![say("A", "one")], job("", "first wish"));
        made(vec![say("Another title", "two")], job("A", "second wish"));
        files::keep(&h, "A", "my private words", 0).unwrap();
        files::step(&h, "A", 1, "2026-12-25").unwrap();
        let (d, asked) = made(vec![say("A", "three")], job("A", "third wish"));
        assert_eq!((d.tool.as_str(), d.version, files::list(&h).len()), ("A", 3, 1));
        let sent = asked[0].to_string();
        assert!(sent.contains("<p>one") && sent.contains("first wish") && sent.contains("third wish") && !sent.contains("second wish") && !sent.contains("<p>two"));
        assert!(!sent.contains("private words") && !sent.to_lowercase().contains("demo") && !sent.contains("2026-12"));
        assert_eq!(files::one(&h, "A").unwrap().now().unwrap().from, 1);
    }

    #[test]
    fn stop_ends_it_at_any_moment_and_keeps_what_is_whole() {
        let (h, f) = (tmp("stop"), Fake::new(vec![Act::Hang(vec![text("<!doctype html><title>A</title>")])]));
        let on = Cell::new(false);
        let done = work(&f.door, &h, job("", "a"), &|| on.get(), &mut |j| if j.letters > 0 { on.set(true) }, &mut |_| unreachable!());
        assert_eq!((done.problem.as_str(), done.tool.as_str(), files::list(&h).len()), ("Stopped.", "", 0));
        let (on, f) = (Cell::new(false), Fake::new(vec![say("A", "x")]));
        let done = work(&f.door, &h, job("", "a"), &|| on.get(), &mut |_| {}, &mut |_| { on.set(true); None });
        assert_eq!((done.problem.as_str(), done.tool.as_str(), files::html(&h, "A").is_ok()), ("Stopped.", "A", true));
        // A fault keeps the tool as it was, and says the calm line.
        let f = Fake::new(vec![Act::No(400, "", serde_json::json!({ "type": "error", "error": { "type": "invalid_request_error", "message": "Your credit balance is too low" } }))]);
        let done = work(&f.door, &h, job("A", "b"), &|| false, &mut |_| {}, &mut |_| unreachable!());
        assert!(done.problem.contains("credits are used up") && files::one(&h, "A").unwrap().versions.len() == 1, "{}", done.problem);
    }
}
