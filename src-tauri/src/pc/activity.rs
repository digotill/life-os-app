//! What the PC does now: the processor, memory, disk, network, graphics and battery, and the apps that use the most.
//! It measures only when the page asks, every two seconds, and forgets everything a few seconds after the last question. Nothing
//! is recorded and no program is started. `real.rs` has the Windows calls, `rules.rs` what they mean and what may be ended.
//!
//! Any program can be ended, but Windows itself, its security and the drivers. An own app with a window is asked to close first,
//! so it can ask to save. One without a window, or a tool with work that no window shows, ends after a question on the page (`activity_end`).
//! What runs for the whole computer needs a yes to Windows each time, and the page offers it only after "End more tasks". Only then it can be forced, with a yes on the page: exactly the processes that were in its row, checked
//! again by number, start and path in the same moment.
//! A phone may look. It may not close or force (link/table.rs).

pub(super) mod real;
mod rules;

use crate::apps::{find::row_of, icons, installed};
use rules::{Id, Kind, Row};
use serde::Serialize;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

type R<T> = Result<T, String>;

/// Nobody asked for so long: the page is gone.
const LEFT: Duration = Duration::from_secs(5);
/// After that a yes to force it is too old: the app is asked to close again first.
const ASKED: Duration = Duration::from_secs(600);

#[derive(Serialize)]
pub struct Now {
    #[serde(flatten)]
    whole: real::Whole,
    /// None: the list of apps is still being read, so nothing has its name yet.
    rows: Option<Vec<Row>>,
    sums: rules::Sums,
    /// What runs behind the apps, and what Windows is made of. Only when the page has them open.
    back: Vec<Row>,
    windows: Vec<Row>,
}

/// An app that was asked to close, and what was in its row then.
struct Asked { at: Instant, ids: Vec<Id> }

struct Watch {
    meter: real::Meter,
    last: Instant,
    place: rules::Place,
    /// The list of apps, and the app of each path as its place in that list: each path is looked up once.
    apps: Arc<Vec<installed::Entry>>,
    homes: HashMap<String, Option<usize>>,
    names: HashMap<String, String>,
    /// The picture of each row, by its key, once it is there.
    icons: HashMap<String, String>,
    /// Those that nobody read yet.
    unread: Vec<String>,
    rows: Vec<Row>,
    asked: HashMap<String, Asked>,
}

static WATCH: Mutex<Option<Watch>> = Mutex::new(None);
fn watch() -> std::sync::MutexGuard<'static, Option<Watch>> { WATCH.lock().unwrap_or_else(|e| e.into_inner()) }

/// The list of apps, once it is read. Reading it can take some seconds, and the numbers do not wait for it.
static APPS: Mutex<Option<Arc<Vec<installed::Entry>>>> = Mutex::new(None);

impl Watch {
    fn new() -> Watch {
        std::thread::spawn(|| {
            let all = installed::rows(Duration::from_secs(600)).into_iter().filter(|e| !e.gone).collect();
            *APPS.lock().unwrap_or_else(|e| e.into_inner()) = Some(Arc::new(all));
        });
        Watch::at(real::place(only()))
    }

    fn at(place: rules::Place) -> Watch {
        Watch { meter: real::Meter::new(), last: Instant::now(), place, apps: Arc::default(), homes: HashMap::new(), names: HashMap::new(), icons: HashMap::new(), unread: vec![], rows: vec![], asked: HashMap::new() }
    }

    fn look(&mut self, rest: bool) -> Now {
        let (whole, procs) = self.meter.look();
        self.last = Instant::now();
        let Some(apps) = APPS.lock().unwrap_or_else(|e| e.into_inner()).clone() else { return Now { whole, rows: None, sums: Default::default(), back: vec![], windows: vec![] } };
        // The list was read again: the places in it are others.
        if !Arc::ptr_eq(&apps, &self.apps) { (self.apps, self.homes) = (apps.clone(), HashMap::new()); }
        let (names, homes) = (RefCell::new(std::mem::take(&mut self.names)), RefCell::new(std::mem::take(&mut self.homes)));
        let find = |p: &str| {
            let i: Option<usize> = *homes.borrow_mut().entry(p.to_string()).or_insert_with(|| row_of(p, &apps).and_then(|a| apps.iter().position(|e| std::ptr::eq(e, a))));
            i.map(|i| &apps[i])
        };
        let called = |p: &str| names.borrow_mut().entry(p.to_string()).or_insert_with(|| real::called(p)).clone();
        let mut rows = rules::rows(&procs, &find, &self.place, &called);
        let windows = if rest { rules::parts(&procs, &find, &self.place, &called) } else { vec![] };
        (self.names, self.homes) = (names.into_inner(), homes.into_inner());
        // One that was asked and is gone is done.
        self.asked.retain(|_, a| a.at.elapsed() < ASKED && !rules::same(&a.ids, &procs).is_empty());
        rules::offer(&mut rows, |key| self.asked.get(key).map(|a| (a.at.elapsed().as_millis() as u64, a.ids.as_slice())));
        self.rows = rows.clone();
        let sums = rules::sums(&rows, whole.mem);
        let mut back = if rest { rules::back(&rows) } else { vec![] };
        let mut top = rules::top(rows);
        for r in top.iter_mut().chain(back.iter_mut()) {
            r.icon = self.icons.get(&r.key).cloned().or_else(|| {
                let w = icons::Wanted { app: r.app.clone(), from: r.from.clone() };
                let had = icons::ready(&w, &apps).inspect(|i| { self.icons.insert(r.key.clone(), i.clone()); });
                let id = format!("run:{}", r.key);
                if icons::want(id.clone(), w) && had.is_none() { self.unread.push(id); } // also known when it is there: the file can go
                had
            });
        }
        Now { whole, rows: Some(top), sums, back, windows }
    }
}

/// A test build may end only what the test made itself.
fn only() -> Option<String> {
    crate::apps::pretend().then(|| format!(r"{}\LifeOSDesktop\apps-test", std::env::var("LOCALAPPDATA").unwrap_or_default()))
}

/// Forgets it all when the page stops asking.
fn mind() {
    std::thread::spawn(|| loop {
        std::thread::sleep(Duration::from_secs(1));
        let mut w = watch();
        if w.as_ref().is_none_or(|w| w.last.elapsed() > LEFT) { *w = None; return; }
    });
}

/// One look. None while the window is small, hidden or behind others: nobody sees it, so nothing is measured. The first one takes a moment longer,
/// as a speed needs two looks.
#[tauri::command(async)]
pub fn activity_now(app: tauri::AppHandle, rest: Option<bool>) -> Option<Now> {
    use tauri::Manager;
    // A phone asks the background process, which has no window.
    if app.get_webview_window("main").is_some_and(|w| !crate::away::shows(&w)) { return None; }
    let mut w = watch();
    if w.is_none() {
        let _ = app.asset_protocol_scope().allow_directory(icons::dir(), true);
        *w = Some(Watch::new());
        mind();
        std::thread::sleep(Duration::from_millis(400));
    }
    let w = w.as_mut()?;
    let now = w.look(rest == Some(true));
    let unread = std::mem::take(&mut w.unread);
    if app.get_webview_window("main").is_none() { icons::soon(unread); } // the page of a window asks by itself
    Some(now)
}

static LIGHT: Mutex<Option<(Instant, real::Light)>> = Mutex::new(None);
fn light() -> std::sync::MutexGuard<'static, Option<(Instant, real::Light)>> { LIGHT.lock().unwrap_or_else(|e| e.into_inner()) }
/// The card asks every five seconds. After three it did not ask, it is gone.
const QUIET: Duration = Duration::from_secs(15);

/// The three numbers of the card This PC on Overview. None while nobody sees the window, as above.
#[tauri::command(async)]
pub fn activity_pulse(app: tauri::AppHandle) -> Option<real::Pulse> {
    use tauri::Manager;
    if app.get_webview_window("main").is_some_and(|w| !crate::away::shows(&w)) { return None; }
    Some(pulse())
}
fn pulse() -> real::Pulse {
    let mut l = light();
    if l.is_none() {
        *l = Some((Instant::now(), real::Light::new()));
        std::thread::spawn(|| loop {
            std::thread::sleep(Duration::from_secs(5));
            let mut l = light();
            if l.as_ref().is_none_or(|l| l.0.elapsed() > QUIET) { *l = None; return; }
        });
        std::thread::sleep(Duration::from_millis(400));
    }
    let (at, meter) = l.get_or_insert_with(|| (Instant::now(), real::Light::new()));
    *at = Instant::now();
    meter.look()
}

/// Asks each window of an app to close. The app may ask to save, or stay. Without a window nothing was asked, so nothing can be forced.
#[tauri::command(async)]
pub fn activity_close(key: String) -> R<()> {
    let mut w = watch();
    let w = w.as_mut().ok_or(GONE)?;
    // The computer as it is now, not as it was when the page was drawn.
    w.look(false);
    let ids = may(w.rows.iter().find(|r| r.key == key))?;
    if real::ask(&ids) == 0 { return Err("It has no window to close.".into()); }
    w.asked.insert(key, Asked { at: Instant::now(), ids });
    Ok(())
}

const GONE: &str = "It is not running any more.";

fn may(row: Option<&Row>) -> R<Vec<Id>> {
    let r = row.ok_or(GONE)?;
    if !r.end || r.kind != Kind::App { return Err(format!("Life OS does not end {}.", r.name)); }
    Ok(r.ids.clone())
}

/// Ends an app that did not close. The user said yes on the page: what is not saved in it is lost.
#[tauri::command(async)]
pub fn activity_force(key: String) -> R<()> {
    let mut w = watch();
    let w = w.as_mut().ok_or(GONE)?;
    let ids = w.asked.get(&key).filter(|a| a.at.elapsed() < ASKED).map(|a| a.ids.clone()).ok_or("Ask it to close first.")?;
    w.look(false);
    let row = w.rows.iter().find(|r| r.key == key).cloned();
    let now = may(row.as_ref())?;
    let mut left: Vec<Id> = ids.into_iter().filter(|id| now.contains(id)).collect();
    // The oldest is the app itself, and it would start its helpers again.
    left.sort_by_key(|id| id.1);
    let apps = APPS.lock().unwrap_or_else(|e| e.into_inner()).clone().unwrap_or_default();
    let id = row.and_then(|r| r.app);
    let home = |p: &str| row_of(p, &apps).is_some_and(|a| Some(&a.id) == id.as_ref()) || p.to_lowercase().ends_with(r"\msedgewebview2.exe");
    let ended = left.iter().filter(|id| real::end(**id, home)).count();
    if ended == 0 && !left.is_empty() { return Err("Windows did not let Life OS end it.".into()); }
    w.asked.remove(&key);
    Ok(())
}

/// Ends an app or a program at once: one without a window to ask, or a tool. The user said yes on the page. For one of the whole computer Windows asks
/// for an administrator, each time and only then.
#[tauri::command(async)]
pub fn activity_end(key: String) -> R<()> {
    let row = {
        let mut w = watch();
        let w = w.as_mut().ok_or(GONE)?;
        w.look(false);
        w.rows.iter().find(|r| r.key == key).cloned().ok_or(GONE)?
    };
    let mut all: Vec<(Id, String)> = row.ids.iter().copied().zip(row.paths.iter().cloned()).collect();
    all.sort_by_key(|(id, _)| id.1); // the oldest first: it would start its helpers again
    if row.kill {
        let ended = all.iter().filter(|(id, path)| real::end(*id, |p| p.eq_ignore_ascii_case(path))).count();
        return if ended == 0 { Err(format!("Windows did not let Life OS end {}.", row.name)) } else { Ok(()) };
    }
    if !row.admin { return Err(format!("Life OS does not end {}.", row.name)); }
    let ids = all.iter().map(|(id, _)| format!("{}:{}", id.0, id.1)).collect::<Vec<_>>().join(",");
    match crate::tasks::elevated(&format!("--end-task {ids}"))? {
        0 => Ok(()),
        2 => Err(GONE.into()),
        _ => Err(format!("Windows keeps {}, also for an administrator.", row.name)),
    }
}

/// `--end-task 1234:133…,…`, as an administrator: ends these processes, each checked anew by the same rules. 0: done, 2: none of them runs any more, 3: Windows keeps them.
pub fn admin_main(ids: &str) -> i32 {
    real::may_debug();
    end_all(ids, &real::place(only()))
}
fn end_all(ids: &str, at: &rules::Place) -> i32 {
    let Some(ids) = ids.split(',').map(|x| x.split_once(':').and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)))).collect::<Option<Vec<Id>>>() else { return 1 };
    let (_, procs) = real::Meter::new().look();
    let here: Vec<_> = ids.iter().filter_map(|id| procs.iter().find(|p| p.id == *id)).collect();
    if here.is_empty() { return 2; }
    let ended = here.iter().filter(|p| rules::may_kill(p, None, at) && real::end(p.id, |q| q.eq_ignore_ascii_case(&p.path))).count();
    if ended == 0 { 3 } else { 0 }
}

/// Life OS itself: the background asks its window to save and close, then ends with the pill and all. As "Quit" near the clock.
#[tauri::command(async)]
pub fn activity_quit() -> R<()> {
    if crate::pill::post::post(&serde_json::json!({ "quit": true })) { Ok(()) } else { Err("Life OS did not hear it. Use Quit near the clock.".into()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_card_gets_its_three_numbers() {
        for _ in 0..2 {
            let p = pulse();
            assert!((0.0..=100.0).contains(&p.cpu) && p.mem > 0.0 && p.mem < 100.0 && p.gpu.is_none_or(|g| (0.0..=100.0).contains(&g)), "{} {} {:?}", p.cpu, p.mem, p.gpu);
        }
        assert!(light().is_some());
        *light() = None;
    }

    /// The whole way on a program this test made: a copy of the test itself, in a folder of its own, as an app of the list.
    #[test]
    fn an_app_is_asked_then_forced() {
        use std::os::windows::process::CommandExt;
        let d = std::env::temp_dir().join(format!("lifeos-activity-{}", std::process::id())).join("Waiting App");
        std::fs::create_dir_all(&d).unwrap();
        let exe = d.join("waiting.exe");
        std::fs::copy(std::env::current_exe().unwrap(), &exe).unwrap();
        let start = || std::process::Command::new(&exe).args(["--ignored", "--exact", "pc::activity::real::tests::wait_to_be_ended"]).creation_flags(0x0800_0000).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn().unwrap();
        let mut c = start();
        let mut e = installed::Entry::default();
        (e.id, e.name, e.dir) = ("u:Waiting".into(), "Waiting App".into(), d.to_string_lossy().into_owned());
        *APPS.lock().unwrap() = Some(Arc::new(vec![e]));
        let place = rules::Place { only: Some(d.to_string_lossy().into_owned()), ..real::place(None) };
        *watch() = Some(Watch::at(place));
        let row = || { let mut w = watch(); let w = w.as_mut().unwrap(); w.look(false); w.rows.iter().find(|r| r.app.as_deref() == Some("u:Waiting")).cloned() };
        let r = row().expect("its row");
        assert_eq!((r.count, r.name.as_str(), r.asked, r.end, r.kill), (1, "Waiting App", None, false, true)); // it has no window: nobody can ask it
        assert_eq!(activity_close("windows".into()).unwrap_err(), "Life OS does not end Windows.");
        assert_eq!(activity_close("u:Nothing".into()).unwrap_err(), GONE);
        assert_eq!(activity_close(r.key.clone()).unwrap_err(), "Life OS does not end Waiting App.");
        assert_eq!(activity_force(r.key.clone()).unwrap_err(), "Ask it to close first."); // the question that failed is not kept
        // As if it had a window, was asked, and closed only that.
        watch().as_mut().unwrap().asked.insert(r.key.clone(), Asked { at: Instant::now(), ids: r.ids.clone() });
        let mut late = start(); // it was not in the row when the user said yes
        let now = row().unwrap();
        assert_eq!((now.asked.is_some(), now.end, now.count, now.ends), (true, true, 2, 1));
        activity_force(r.key.clone()).unwrap();
        assert_eq!(c.wait().unwrap().code(), Some(1));
        assert!(late.try_wait().unwrap().is_none());
        assert_eq!(activity_force(r.key).unwrap_err(), "Ask it to close first."); // one yes ends it once
        assert_eq!(activity_end("windows".into()).unwrap_err(), "Life OS does not end Windows.");
        activity_end("u:Waiting".into()).unwrap(); // at once, after the question on the page
        assert_eq!(late.wait().unwrap().code(), Some(1));
        // The way with an administrator, without the prompt: only what the same rules let through, by number and start.
        let mut third = start();
        let r = row().unwrap();
        let id = r.ids[0];
        assert_eq!(end_all(&format!("{}:{}", id.0, id.1 + 1), &watch().as_ref().unwrap().place.clone()), 2);
        assert_eq!(end_all("4:0,x", &watch().as_ref().unwrap().place.clone()), 1);
        assert_eq!(end_all(&format!("{}:{}", id.0, id.1), &watch().as_ref().unwrap().place.clone()), 0);
        assert_eq!(third.wait().unwrap().code(), Some(1));
        *watch() = None;
        *APPS.lock().unwrap() = None;
        let _ = std::fs::remove_dir_all(d.parent().unwrap());
    }
}
