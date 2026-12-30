//! The work behind the page: it looks for new videos, and gets the pictures. The background process does it, also with the
//! window closed. When that one is not there, the window does it. A named lock keeps it to one of them at a time.

use super::book::{stopped, Book, By, Job, Now, State};
use super::clean;
use super::logic::{self, Kind, Mark, Source, Video};
use super::{all_sources, dir, list_file, list_of, pics, save_list, sources_file};
use crate::notes::{read, saving, take, write_atomic, Saving};
use crate::youtube::{self, Fault};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex, OnceLock};
use std::time::Duration;

type R<T> = Result<T, String>;

/// How long the loop sleeps, in milliseconds: when nothing is left to do, when something waits for the charger or the end
/// of a game, and between two downloads that nobody asked for.
const IDLE: u32 = 10 * 60_000;
const SOON: u32 = 2 * 60_000;
const PAUSE: u32 = 45_000;

fn clock() -> i64 { chrono::Utc::now().timestamp() }

// ---- This computer's own list ----

pub(super) fn book_file() -> PathBuf { dir().join("list.json") }

/// Fails for a file that is there but cannot be read, so nothing comes or goes on a list that is not known.
pub(crate) fn book() -> R<Book> {
    let t = read(&book_file())?;
    if t.trim().is_empty() { return Ok(Book::default()); }
    serde_json::from_str(&t).map_err(|e| format!("The list of downloaded videos cannot be read: {e}"))
}

/// Reads, changes and saves the list in one step, over both processes.
pub(crate) fn change<T>(f: impl FnOnce(&mut Book) -> T) -> R<T> {
    let _saving = saving();
    let was = book()?;
    let mut b = was.clone();
    let out = f(&mut b);
    if b != was { write_atomic(&book_file(), &serde_json::to_string_pretty(&b).map_err(|e| e.to_string())?)?; }
    Ok(out)
}

/// What goes on now, for the page. The worker writes it, the window reads it.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Doing {
    /// Why nothing comes now.
    pub note: String,
    /// The video that comes now, empty for none, and if it is a pasted link.
    pub id: String,
    pub link: bool,
    pub title: String,
    pub pct: f32,
    pub speed: String,
    pub eta: String,
}

fn doing_file() -> PathBuf { dir().join("now.json") }
fn said() -> Doing { read(&doing_file()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default() }
fn say(d: &Doing) { if said() != *d { let _ = write_atomic(&doing_file(), &serde_json::to_string(d).unwrap_or_default()); } }
pub(crate) fn doing() -> Doing {
    let d = said();
    // A worker that ended in the middle left its last word. While nobody has the turn, nothing comes.
    if !d.id.is_empty() && turn(0).is_some() { return Doing { note: d.note, ..Doing::default() }; }
    d
}

/// The ids that have the tick for watched.
pub(super) fn ticked() -> R<HashSet<String>> {
    Ok(crate::library::progress_list()?.into_iter().filter(|p| p.done).filter_map(|p| p.rel.strip_prefix("Channels/").map(String::from)).collect())
}

// ---- One worker over both processes ----

/// The name of a lock or a signal. It has the folder in it, so a test start never wakes the real app.
fn named(what: &str) -> String { format!("Local\\LifeOSDesktop-youtube-{what}-{}", dir().to_string_lossy().replace('\\', "/").to_lowercase()) }

/// Only its holder downloads, checks and cleans.
fn turn(ms: u32) -> Option<Saving> {
    static LOCK: OnceLock<usize> = OnceLock::new();
    take(*LOCK.get_or_init(|| crate::notes::lock_named(&named("turn")) as usize) as _, ms)
}

type Signal = windows_sys::Win32::Foundation::HANDLE;
fn signal(make: bool) -> Option<Signal> {
    use windows_sys::Win32::System::Threading::{CreateEventW, OpenEventW, EVENT_MODIFY_STATE};
    let n: Vec<u16> = named("ask").encode_utf16().chain([0]).collect();
    let h = unsafe { if make { CreateEventW(std::ptr::null(), 0, 0, n.as_ptr()) } else { OpenEventW(EVENT_MODIFY_STATE, 0, n.as_ptr()) } };
    (!h.is_null()).then_some(h)
}

/// A test does its rounds one by one, and lets the loop go only at its end.
#[cfg(test)]
static LOOP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Starts the loop of this process, once.
pub fn start() {
    #[cfg(test)]
    if !LOOP.load(std::sync::atomic::Ordering::Relaxed) { return; }
    use windows_sys::Win32::System::Threading::WaitForSingleObject;
    static STARTED: Mutex<bool> = Mutex::new(false);
    let mut started = STARTED.lock().unwrap_or_else(|e| e.into_inner());
    // A test build with no stand-in for YouTube does nothing: its folder here may be the real one.
    if *started || (youtube::fake().is_none() && crate::apps::PRETEND.load(std::sync::atomic::Ordering::Relaxed)) { return; }
    let Some(h) = signal(true) else { return };
    let h = h as usize;
    *started = std::thread::Builder::new().name("youtube".into()).spawn(move || {
        let mut wait = 30_000; // the start of the computer comes first
        loop {
            unsafe { WaitForSingleObject(h as _, wait) };
            wait = round();
        }
    }).is_ok();
}

/// Tells the worker there is something to do. With no background process, this window becomes the worker.
pub(crate) fn wake() {
    if let Some(h) = signal(false).or_else(|| { start(); signal(false) }) { unsafe { windows_sys::Win32::System::Threading::SetEvent(h); windows_sys::Win32::Foundation::CloseHandle(h); } }
}

// ---- This computer, now ----

/// Programs in a game library that are no games.
const NO_GAME: &[&str] = &["wallpaper_engine", "Steamworks Shared", "SteamVR", "Steam Controller Configs", "Soundpad", "Lossless Scaling", "Blender", "OBS Studio", "Borderless Gaming", "Aseprite"];
fn game(exe: &str) -> Option<String> {
    Some(crate::pc::files::game_of(exe)).filter(|g| g != crate::pc::files::DESKTOP && !NO_GAME.iter().any(|n| n.eq_ignore_ascii_case(g)))
}

/// True on a connection that Windows marks as metered.
fn metered() -> bool {
    use windows::Networking::Connectivity::{NetworkCostType, NetworkInformation};
    let cost = NetworkInformation::GetInternetConnectionProfile().and_then(|p| p.GetConnectionCost());
    cost.is_ok_and(|c| c.NetworkCostType().is_ok_and(|t| t == NetworkCostType::Fixed || t == NetworkCostType::Variable) || c.Roaming().unwrap_or(false))
}

/// A film or a game over the whole screen. The lock screen is a window too, and nobody watches that one.
fn fills_the_screen() -> bool { crate::dictation::paste::fullscreen() && !crate::dictation::paste::foreground().0.eq_ignore_ascii_case("LockApp") }

pub(super) fn now_here() -> Now {
    // A test start says it in a file.
    if let Some(d) = youtube::fake() { return fs::read_to_string(d.join("now.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default(); }
    Now { battery: crate::apps::win::on_battery(), game: crate::apps::win::processes().iter().find_map(|p| game(p)).or_else(crate::apps::installed::game_running), full: fills_the_screen(), metered: metered() }
}

/// The bytes that the videos take, and the free bytes of their disk.
pub(super) fn space() -> (u64, u64) {
    if let Some(t) = youtube::fake().and_then(|d| fs::read_to_string(d.join("space.json")).ok()) { return serde_json::from_str(&t).unwrap_or_default(); }
    let there = dir().ancestors().find(|p| p.is_dir()).map(PathBuf::from).unwrap_or_default(); // its own folder comes with the first video
    (clean::used(&dir()), crate::pc::files::free(&there).unwrap_or(u64::MAX))
}

// ---- The web ----

/// Why the web gave nothing: no connection, or an answer that is no good.
enum Web { Offline, Bad(String), /** YouTube wants a rest */ Rest(String) }

/// The bytes at an address that `logic` made. `name` is the file that answers in a test start.
fn web(url: &str, name: &str, max: u64) -> Result<Vec<u8>, Web> {
    static AGENT: LazyLock<ureq::Agent> = LazyLock::new(|| ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(30))).https_only(true).max_idle_connections_per_host(1).build().into());
    if let Some(d) = youtube::fake() { return fs::read(d.join(name)).map_err(|_| Web::Offline); }
    let mut res = AGENT.get(url).header("User-Agent", "LifeOSDesktop/1.0 (personal desktop app)").call().map_err(|e| match e {
        ureq::Error::StatusCode(n) => Web::Bad(format!("YouTube answered with fault {n}.")),
        _ => Web::Offline,
    })?;
    res.body_mut().with_config().limit(max).read_to_vec().map_err(|e| if matches!(e, ureq::Error::BodyExceedsLimit(_)) { Web::Bad("YouTube's answer was too big.".into()) } else { Web::Offline })
}

// ---- The check ----

/// Looks for new videos of one channel or playlist and writes them into its list.
fn look(s: &Source) -> Result<(), Web> {
    let bad = |_| Web::Bad("That is not a channel or a playlist.".into());
    match s.kind {
        Kind::Channel => {
            let xml = web(&logic::feed_url(&s.id).ok_or(()).map_err(bad)?, &format!("{}.xml", s.id), 2 << 20)?;
            let new = logic::feed(&String::from_utf8_lossy(&xml)).map_err(Web::Bad)?;
            let _saving = saving();
            let had = list_of(&s.id).map_err(Web::Bad)?;
            save_list(&s.id, &s.name, &logic::join(&had, &new)).map_err(Web::Bad)
        }
        Kind::Playlist => {
            let said = youtube::ask(&["-J", "--flat-playlist"], &logic::list_url(&s.id).ok_or(()).map_err(bad)?, true, Duration::from_secs(180));
            let said = said.map_err(|e| match youtube::fault(&e) { Fault::Offline => Web::Offline, Fault::Bot => Web::Rest(youtube::explain(&e)), _ => Web::Bad(youtube::explain(&e)) })?;
            let new = logic::answer(&said, Kind::Playlist).map_err(Web::Bad)?;
            let _saving = saving();
            let had = list_of(&s.id).map_err(Web::Bad)?;
            save_list(&s.id, &s.name, &logic::reorder(&had, new.videos)).map_err(Web::Bad)
        }
    }
}

/// Checks these. Gives false without internet.
fn check(due: &[&Source]) -> bool {
    for (i, s) in due.iter().enumerate() {
        if i > 0 && youtube::fake().is_none() { std::thread::sleep(Duration::from_secs(1)); }
        let r = look(s);
        let offline = matches!(r, Err(Web::Offline));
        // Without internet the others fail too, so they are not asked.
        let of: &[&Source] = if offline { &due[i..] } else { &due[i..=i] };
        let _ = change(|b| for s in of {
            let seen = b.sources.entry(s.id.clone()).or_default();
            match &r { Ok(()) => seen.went_well(clock()), Err(Web::Offline) => seen.went_wrong(clock(), "", true), Err(Web::Bad(e) | Web::Rest(e)) => seen.went_wrong(clock(), e, false) }
            if matches!(r, Err(Web::Rest(_))) { b.rest_after_bot(clock()); }
        });
        if offline { return false; }
        if matches!(r, Err(Web::Rest(_))) { break; }
    }
    true
}

/// Gets the small pictures that are not here yet: the newest 30 of a channel, all of a playlist. At most 60 in one round.
fn pictures(lists: &Lists) {
    static NONE: Mutex<Option<HashSet<String>>> = Mutex::new(None); // YouTube has no picture for these
    let mut none = NONE.lock().unwrap_or_else(|e| e.into_inner());
    let none = none.get_or_insert_default();
    let want: Vec<String> = lists.iter().flat_map(|(s, l)| l.iter().take(if s.kind == Kind::Channel { 30 } else { 500 }))
        .map(|v| v.id.clone()).filter(|id| !none.contains(id) && !pics().join(format!("{id}.jpg")).exists()).take(60).collect();
    if want.is_empty() || fs::create_dir_all(pics()).is_err() { return; }
    for id in want {
        let Some(url) = logic::picture_url(&id) else { continue };
        match web(&url, &format!("{id}.jpg"), 4 << 20) {
            Ok(b) if b.starts_with(&[0xff, 0xd8, 0xff]) => {
                let (tmp, file) = (pics().join(format!("{id}.tmp")), pics().join(format!("{id}.jpg")));
                let _ = fs::write(&tmp, b).and_then(|_| fs::rename(&tmp, &file));
            }
            Err(Web::Offline) if youtube::fake().is_none() => return,
            _ => { none.insert(id); }
        }
    }
}

// ---- The download ----

type Lists = Vec<(Source, Vec<Video>)>;
fn lists(sources: Vec<Source>) -> Lists { sources.into_iter().map(|s| { let l = list_of(&s.id).unwrap_or_default(); (s, l) }).collect() }

/// Writes the length and the kind of a video into each list that has it, for the other computers too.
fn learned(lists: &Lists, id: &str, f: &logic::Facts) {
    for (s, _) in lists.iter().filter(|(_, l)| l.iter().any(|v| v.id == id)) {
        let _saving = saving();
        if let Ok(mut now) = list_of(&s.id) { logic::learn(&mut now, s.kind, id, f); let _ = save_list(&s.id, &s.name, &now); }
    }
}

/// The file of a video that is on this computer.
pub(super) fn file_of(id: &str) -> Option<PathBuf> { logic::video_ok(id).then(|| dir().join(format!("{id}.mp4"))) }

/// A file that somebody took away or renamed is not here any more, so it can come again and holds no place.
pub(super) fn look_for_files(b: &mut Book) {
    let away: Vec<String> = b.videos.iter().filter(|(id, o)| o.state == State::Here && file_of(id).is_some_and(|f| matches!(f.try_exists(), Ok(false)))).map(|(id, _)| id.clone()).collect();
    for id in away { b.left(&id); }
}

/// Gets one video. An error is what yt-dlp said, or `STOPPED`.
fn get(job: &Job, lists: &Lists, note: &str) -> R<()> {
    let (id, calm) = (job.id(), !job.by_hand());
    let title = lists.iter().flat_map(|(_, l)| l).find(|v| v.id == id).map(|v| v.title.clone()).unwrap_or_default();
    let link = matches!(job, Job::Link(_));
    let mut d = Doing { note: note.into(), id: id.into(), link, title: title.clone(), ..Doing::default() };
    say(&d);
    if let Job::Own(_, by) = job {
        // The same video twice: it is here already.
        if file_of(id).is_some_and(|f| f.is_file()) { return Ok(()); }
        // For one that did not start yet, yt-dlp gives a fault and no facts.
        let said = youtube::facts(id, calm).inspect_err(|e| if youtube::fault(e) == Fault::Live { learned(lists, id, &logic::Facts { live: "is_upcoming".into(), ..logic::Facts::default() }); })?;
        let f = logic::facts(&said).ok_or("yt-dlp gave no facts about that video.")?;
        learned(lists, id, &f);
        let mark = logic::judge(&f.live, f.secs);
        if mark == Mark::Live { return Err("This is live now.".into()); }
        // Longer than it looked, or the recording of a stream: the page has a button for it, and it does not come by itself.
        if *by != By::Hand && logic::mark_in(if *by == By::Channel { Kind::Channel } else { Kind::Playlist }, &f.live, f.secs) != Mark::None {
            return change(|b| { b.videos.remove(id); });
        }
        let (used, free) = space();
        clean::fits(used, free, if f.size > 0 { f.size } else { logic::about(f.secs.into()) })?;
    }
    let out = if link { crate::library::media_dir().join("YouTube") } else { dir() };
    let seen = Mutex::new((0, std::time::Instant::now())); // 0: the first look always reads the list, for a "Stop" in the seconds before
    let go_on = || {
        let mut s = seen.lock().unwrap_or_else(|e| e.into_inner());
        let changed = crate::notes::mtime(&book_file());
        // It is not wanted any more, or the user pressed Download for another one: that goes first, and this one goes on after it.
        if changed != s.0 { s.0 = changed; if book().is_ok_and(|b| !b.wants(job) || (calm && b.next(&[], &HashSet::new(), clock(), false).is_some())) { return false; } }
        if calm && s.1.elapsed() > Duration::from_secs(5) { s.1 = std::time::Instant::now(); return stopped(&now_here()).is_none(); }
        true
    };
    let mut last = std::time::Instant::now();
    let file = youtube::fetch(&youtube::Get { id, out: &out, own: !link, calm }, |s| {
        if last.elapsed() < Duration::from_millis(500) { return; }
        last = std::time::Instant::now();
        (d.pct, d.speed, d.eta) = (s.pct, s.speed.clone(), s.eta.clone());
        if link { d.title = s.title.clone(); }
        say(&d);
    }, go_on)?;
    match job {
        Job::Link(id) => {
            crate::sponsor::came(&file, id);
            change(|b| { b.links.retain(|l| l != id); b.done.push((id.clone(), crate::library::text(&file))); })
        }
        Job::Own(id, _) if file_of(id).is_some_and(|f| f.is_file()) => Ok(()),
        Job::Own(..) => Err("yt-dlp finished but the file was not found".into()),
    }
}

/// Does one job and writes down how it ended. An error when that cannot be written: the same job would come again at once, for ever.
fn work(job: &Job, lists: &Lists, note: &str) -> R<()> {
    let r = get(job, lists, note);
    let kept = change(|b| match (&r, job) {
        (Ok(()), Job::Own(id, _)) => if let Some(o) = b.videos.get_mut(id).filter(|o| o.state == State::Wait) { (o.state, o.why, o.tries, o.again) = (State::Here, String::new(), 0, 0); },
        (Ok(()), Job::Link(_)) => {}
        (Err(e), _) if e == youtube::STOPPED => {}
        (Err(e), _) => b.failed_with(job, youtube::fault(e), &youtube::explain(e), clock()),
    });
    if let Ok(b) = book() { youtube::tidy(|id| b.links.iter().any(|l| l == id) || b.videos.get(id).is_some_and(|o| o.state == State::Wait)); }
    kept
}

/// To the Windows bin. A test start has a folder that plays it.
pub(super) fn bin(file: &std::path::Path) -> R<()> {
    let Some(d) = youtube::fake().map(|d| d.join("bin")) else { return crate::recycle::to_windows_bin(file) };
    fs::create_dir_all(&d).and_then(|_| fs::rename(file, d.join(file.file_name().unwrap_or_default()))).map_err(|e| e.to_string())
}

/// Sends the videos to the bin that the user watched 3 days ago. On a list it cannot read it does nothing, and also while a video plays.
fn tidy_up() -> R<()> {
    // Without the list of channels nobody knows what must stay.
    if crate::foryou::playing() || !sources_file().is_file() || !book()?.clock_ok(clock()) { return Ok(()); }
    let lists = all_sources()?.into_iter().map(|s| {
        // The other computer's list of a playlist may be on its way here. Without it nobody knows what must stay.
        if s.kind == Kind::Playlist && !list_file(&s.id)?.is_file() { return Err("The list of a playlist is not here yet.".to_string()); }
        list_of(&s.id).map(|l| (s, l))
    }).collect::<R<Lists>>()?;
    let done = ticked()?;
    change(|b| clean::stamp(b, &done, clock()))?;
    for id in clean::clean(&dir(), &book()?, &clean::stay(&lists), clock(), bin) { change(|b| b.left(&id))?; }
    Ok(())
}

/// One round: the checks that are due, the pictures, all that the user asked for, and one video that comes by itself.
/// Gives the milliseconds until the next one.
fn round() -> u32 {
    if !crate::settings::page_on("/media/watch") { return IDLE; } // switched off in Settings; `wake` comes when it is on again
    let Some(_turn) = turn(2000) else { return SOON };
    // Links that the user pasted go before the checks.
    let made = youtube::ytdlp().map_or(0, |f| crate::notes::mtime(&f));
    let asked = match change(|b| { look_for_files(b); b.new_tool(made); b.links.is_empty() && std::mem::take(&mut b.asked) }) {
        Ok(a) => a,
        // Nothing comes and nothing goes on a list that is not known.
        Err(e) => { say(&Doing { note: e, ..Doing::default() }); return IDLE; }
    };
    let _ = tidy_up();
    let (Ok(b), Ok(sources)) = (book(), all_sources()) else { return SOON };
    let pc = now_here();
    // The feed of a channel is one small file. It is read on battery and in a game too, so a new video shows in time, and waits.
    let may = |s: &Source| stopped(&pc).is_none() || (s.kind == Kind::Channel && !pc.metered);
    let here = b.here == Some(true);
    let mut note = String::new();
    let seen = |b: &Book, s: &Source| b.sources.get(&s.id).cloned().unwrap_or_default();
    let due = |b: &Book, s: &Source| here && seen(b, s).due(s.kind, clock());
    // After "Check now" all of them, but none twice in a minute.
    let look: Vec<&Source> = sources.iter().filter(|s| if asked { (clock() - seen(&b, s).checked).abs() >= 60 } else { clock() >= b.rest && may(s) && due(&b, s) }).collect();
    if b.links.is_empty() && !check(&look) && asked { note = "No internet connection. It tries again in 30 minutes.".into(); }
    let mut by_itself = false;
    loop {
        let (Ok(sources), Ok(done)) = (all_sources(), ticked()) else { return SOON };
        let lists = lists(sources);
        // What the lists say now, also what another computer found.
        if here { let _ = change(|b| for (s, l) in &lists { if b.sources.get(&s.id).is_some_and(|x| x.checked > 0) { b.plan(s, l, &done); } }); }
        let Ok(b) = book() else { return SOON };
        let (now, stop) = (clock(), stopped(&now_here()));
        let rests = now < b.rest;
        let job = b.next(&lists, &done, now, stop.is_none() && !rests && !by_itself);
        if let Some(job) = job {
            by_itself |= !job.by_hand();
            if let Err(e) = work(&job, &lists, &note) { say(&Doing { note: e, ..Doing::default() }); return SOON; }
            if youtube::fake().is_some() { by_itself = false; }
            continue;
        }
        if b.links.is_empty() && (asked || stop.is_none()) { pictures(&lists); }
        // Something waits: say for what.
        let waits = lists.iter().any(|(s, _)| due(&b, s)) || b.asked || b.next(&lists, &done, now, true).is_some();
        if waits && note.is_empty() {
            if let Some(s) = &stop { note = s.clone(); }
            else if rests { note = format!("{} It looks again at {}.", b.rest_why, chrono::DateTime::from_timestamp(b.rest, 0).unwrap_or_default().with_timezone(&chrono::Local).format("%H:%M")); }
        }
        say(&Doing { note, ..Doing::default() });
        return if b.asked { 0 } else if !waits { IDLE } else if stop.is_some() { SOON } else if rests { IDLE } else { PAUSE };
    }
}

/// "Check now": every channel and playlist, at once, on any computer.
#[tauri::command(async)]
pub fn channels_check() -> R<()> {
    change(|b| b.asked = true)?;
    wake();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::channels::{channels_add, channels_all, channels_drop, channels_get, channels_keep, channels_here, channels_look, channels_remove, channels_stop, sources_file};
    use crate::youtube::{yt_cancel, yt_start, yt_status};

    #[test]
    fn a_program_in_a_game_library_is_not_always_a_game() {
        assert_eq!(game(r"D:\SteamLibrary\steamapps\common\Valheim\valheim.exe").as_deref(), Some("Valheim"));
        for no in [r"D:\SteamLibrary\steamapps\common\wallpaper_engine\wallpaper64.exe", r"C:\Program Files (x86)\Steam\steamapps\common\Steamworks Shared\x.exe", r"C:\Windows\explorer.exe", ""] { assert_eq!(game(no), None, "{no}"); }
    }

    #[test]
    fn a_test_start_has_its_own_lock_and_signal() {
        let n = named("turn");
        assert!(n.starts_with(r"Local\LifeOSDesktop-youtube-turn-") && !n[6..].contains('\\'), "{n}");
    }

    const UC: &str = "UCaBcDeFgHiJkLmNoPqRsTuV";
    const PL: &str = "PLaBcDeFgHiJkLmNoPqRsTuVwXyZ01234";

    /// The whole worker on made-up feeds. `scripts/dev/youtube-dry-run.sh` runs it: it needs its own process and folder.
    #[test]
    #[ignore]
    fn a_dry_run_of_the_worker() {
        let own = std::env::var("LIFEOS_DRY_RUN").ok().filter(|d| d.ends_with("youtube-dry-run")).expect("run it with scripts/dev/youtube-dry-run.sh");
        // Before anything else in this process reads them.
        unsafe { for (k, v) in [("OneDrive", "OneDrive"), ("LOCALAPPDATA", "local")] { std::env::set_var(k, PathBuf::from(&own).join(v)); } std::env::set_var("LIFEOS_CALENDAR_MOCK", "events"); }
        let fake = youtube::fake().unwrap();
        let put = |name: &str, text: &str| fs::write(fake.join(name), text).unwrap();
        let calls = || fs::read_to_string(fake.join("calls.txt")).unwrap_or_default().lines().map(String::from).collect::<Vec<_>>();
        let here = || { let mut v: Vec<String> = fs::read_dir(dir()).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| n.ends_with(".mp4")).collect(); v.sort(); v };
        let state = |id: &str| book().unwrap().videos.get(id).map(|o| (o.by, o.state));
        let feed = |ids: &[(&str, &str, bool)]| {
            let e: String = ids.iter().map(|(id, day, short)| format!("<entry><yt:videoId>{id}</yt:videoId><title>Night · {id}</title><link rel=\"alternate\" href=\"https://www.youtube.com/{}{id}\"/><published>2026-12-{day}T10:00:00+00:00</published></entry>\n", if *short { "shorts/" } else { "watch?v=" })).collect();
            put(&format!("{UC}.xml"), &format!("<?xml version=\"1.0\"?>\n<feed>\n{e}</feed>\n"));
        };
        // Only the due time moves in this test.
        let later = || change(|b| for s in b.sources.values_mut() { s.checked -= 30 * 3600; s.again = 0; }).unwrap();

        // A disk with room, whatever this one has.
        let room = "[0,265000000000]";
        put("space.json", room);

        // The user adds a channel by its name. Its newest three come, a Short and a live stream do not.
        put("night.json", &format!(r#"{{"id":"@night","channel_id":"{UC}","channel":"Night Sky Lab","title":"Night Sky Lab - Videos","entries":[]}}"#));
        feed(&[("live0000000", "20", false), ("short000000", "19", true), ("video000005", "18", false), ("video000004", "17", false), ("long0000003", "16", false), ("video000002", "15", false), ("video000001", "14", false)]);
        put("live0000000.error", "ERROR: [youtube] live0000000: This live event will begin in 3 hours.");
        put("long0000003.facts", r#"{"duration": 14400, "live_status": "not_live", "filesize": 5000}"#);
        let l = channels_look("https://www.youtube.com/@night".into()).unwrap();
        assert_eq!((l.id.as_str(), l.name.as_str(), l.had), (UC, "Night Sky Lab", false));
        channels_add(UC.into()).unwrap();
        assert_eq!(read(&sources_file()).unwrap().lines().last().unwrap(), format!("- Night Sky Lab · channel · {UC} · first 3 · most 10"));
        round();
        assert_eq!(here(), ["video000002.mp4", "video000004.mp4", "video000005.mp4"], "the live one waits, the long one has a button");
        assert_eq!((state("live0000000"), state("long0000003"), state("short000000")), (Some((By::Channel, State::Wait)), None, None));
        let list = list_of(UC).unwrap();
        assert_eq!(list.iter().map(|v| (v.id.as_str(), v.mark)).collect::<Vec<_>>()[..5], [("live0000000", Mark::Live), ("short000000", Mark::Short), ("video000005", Mark::None), ("video000004", Mark::None), ("long0000003", Mark::Long)]);
        assert_eq!((list[2].title.as_str(), list[2].secs), ("Night - video000005", 600));
        // Nobody's account, no settings file, the lowest share of the line, and the link after `--`.
        for c in calls() { assert!(c.starts_with("--ignore-config\t--no-cookies\t--no-cookies-from-browser\t") && c.contains("\t--\thttps://www.youtube.com/") && !c.contains("\t-N\t"), "{c}"); }

        // The same feed brings nothing. A new video shows on battery and in a game too, and comes later. A metered line has no check.
        let n = calls().len();
        assert_eq!(round(), IDLE);
        later();
        round();
        assert_eq!(calls().len(), n);
        feed(&[("video000006", "21", false), ("video000005", "18", false)]);
        for (now, says, shows) in [(r#"{"metered":true}"#, "data limit", 7), (r#"{"battery":true}"#, "charger", 8), (r#"{"game":"Kart Night"}"#, "Kart Night", 8), (r#"{"full":true}"#, "screen", 8)] {
            put("now.json", now);
            later();
            assert_eq!(round(), SOON);
            assert!(doing().note.contains(says), "{now}: {}", doing().note);
            assert_eq!((list_of(UC).unwrap().len(), calls().len()), (shows, n), "{now}");
        }
        // "Check now" looks also on battery. The video itself waits.
        put("now.json", r#"{"battery":true}"#);
        later();
        change(|b| b.asked = true).unwrap();
        round();
        assert_eq!((list_of(UC).unwrap().len(), state("video000006")), (8, Some((By::Channel, State::Wait))));
        // Download by hand works at any time.
        channels_get("long0000003".into()).unwrap();
        round();
        assert_eq!((state("long0000003"), state("video000006")), (Some((By::Hand, State::Here)), Some((By::Channel, State::Wait))));
        put("now.json", "{}");
        round();
        assert_eq!(state("video000006"), Some((By::Channel, State::Here)));
        assert_eq!(calls().iter().filter(|c| c.contains("video000005")).count(), 2, "the same video is never downloaded twice");

        // A download that runs stops when a game starts, keeps its pieces, and goes on later.
        feed(&[("video000007", "22", false)]);
        put("slow", "400");
        later();
        let pieces = dir().parent().unwrap().join(r"yt-tmp\video000007");
        std::thread::scope(|s| {
            let r = s.spawn(round);
            while !pieces.exists() { std::thread::sleep(Duration::from_millis(50)); }
            assert_eq!((doing().id.as_str(), doing().link), ("video000007", false));
            put("now.json", r#"{"game":"Kart Night"}"#);
            assert_eq!(r.join().unwrap(), SOON);
        });
        assert!(pieces.join("part").exists() && state("video000007") == Some((By::Channel, State::Wait)) && doing().id.is_empty());
        put("slow", "0");
        put("now.json", "{}");
        round();
        assert!(!pieces.exists() && here().contains(&"video000007.mp4".to_string()));

        // YouTube wants a rest: 6 hours with nothing by itself.
        feed(&[("video000008", "23", false), ("video000009", "23", false)]);
        put("video000008.error", "ERROR: [youtube] video000008: Sign in to confirm you\u{2019}re not a bot.");
        later();
        round();
        let b = book().unwrap();
        assert!((b.rest - clock() - 6 * 3600).abs() < 60 && doing().note.contains("rest"), "{}", doing().note);
        assert_eq!(state("video000009"), Some((By::Channel, State::Wait)));
        let n = calls().len();
        later();
        round();
        assert_eq!(calls().len(), n);
        change(|b| b.rest = 0).unwrap();
        fs::remove_file(fake.join("video000008.error")).unwrap();
        round();
        assert_eq!((state("video000008"), state("video000009")), (Some((By::Channel, State::Here)), Some((By::Channel, State::Here))));

        // Without internet nothing is told, and it tries again in half an hour.
        let xml = fs::read_to_string(fake.join(format!("{UC}.xml"))).unwrap();
        fs::remove_file(fake.join(format!("{UC}.xml"))).unwrap();
        later();
        round();
        let s = book().unwrap().sources[UC].clone();
        assert!((s.again - clock() - 1800).abs() < 60 && s.why.is_empty() && doing().note.is_empty(), "{s:?}");
        // A feed that is cut off changes nothing.
        let list = list_of(UC).unwrap();
        put(&format!("{UC}.xml"), &xml[..xml.len() - 12]);
        later();
        round();
        assert_eq!((list_of(UC).unwrap(), book().unwrap().sources[UC].fails), (list, 1));

        // A playlist: first how many and how big, then all of them. A private one is left out.
        put(&format!("{PL}.json"), &format!(r#"{{"id":"{PL}","title":"Study mix","entries":[{{"id":"video000005","title":"Five","duration":600}},{{"id":"mix00000001","title":"One","duration":600}},{{"id":"mix00000002","title":"[Private video]"}},{{"id":"mix00000003","title":"Three","duration":600}}]}}"#));
        let l = channels_look(format!("https://www.youtube.com/playlist?list={PL}")).unwrap();
        assert_eq!((l.count, l.size, l.name.as_str()), (3, logic::about(1800), "Study mix"));
        channels_add(PL.into()).unwrap();
        channels_here(false).unwrap(); // the switch is off, but he pressed "Download all" here
        assert_eq!(state("mix00000001"), None);
        channels_all(PL.into()).unwrap();
        round();
        assert_eq!((state("mix00000001"), state("mix00000003"), state("video000005")), (Some((By::Playlist, State::Here)), Some((By::Playlist, State::Here)), Some((By::Playlist, State::Here))));

        // A pasted link goes into the library by its title, also with the switch off. "Cancel" stops it.
        yt_start("https://youtu.be/paste000001?t=4".into()).unwrap();
        round();
        let st = yt_status().unwrap();
        assert!(!st.busy && st.done[0].1.ends_with("02_Files/Media/YouTube/Made up paste000001.mp4"), "{st:?}");
        put("slow", "400");
        yt_start("https://youtu.be/paste000002".into()).unwrap();
        std::thread::scope(|s| {
            let r = s.spawn(round);
            while doing().title.is_empty() || !doing().link { std::thread::sleep(Duration::from_millis(50)); }
            let st = yt_status().unwrap();
            assert!(st.busy && st.current.ends_with("paste000002") && st.queued.is_empty(), "{st:?}");
            yt_cancel().unwrap();
            r.join().unwrap();
        });
        put("slow", "0");
        assert!(!yt_status().unwrap().busy && !dir().parent().unwrap().join(r"yt-tmp\paste000002").exists());
        put("paste000003.error", "ERROR: [youtube] paste000003: Private video. Sign in if you've been granted access to this video.");
        yt_start("https://youtu.be/paste000003".into()).unwrap();
        round();
        assert_eq!(yt_status().unwrap().failed, [("https://www.youtube.com/watch?v=paste000003".to_string(), "This video is private.".to_string())]);
        crate::youtube::yt_forget("https://www.youtube.com/watch?v=paste000003".into()).unwrap();
        assert!(yt_status().unwrap().failed.is_empty());

        // No room: nothing more comes, and nothing that he did not watch goes.
        put("space.json", "[49000000000,265000000000]");
        put("video000010.facts", r#"{"duration": 600, "filesize": 2000000000}"#);
        feed(&[("video000010", "24", false)]);
        channels_here(true).unwrap();
        later();
        let had = here();
        round();
        assert!(doing().note.starts_with(clean::NO_ROOM) && here() == had && state("video000010") == Some((By::Channel, State::Wait)), "{}", doing().note);
        put("space.json", "[0,50500000000]");
        channels_get("video000010".into()).unwrap();
        round();
        assert!(book().unwrap().videos["video000010"].why.contains("keeps 50 GB free") && here() == had);
        put("space.json", room);

        // The user watches four. After 3 days only the one goes that came by itself for a channel and is in no playlist.
        channels_keep("video000004".into()).unwrap();
        let kept = crate::library::media_dir().join(r"YouTube\Night - video000004.mp4");
        assert!(kept.is_file() && !here().contains(&"video000004.mp4".to_string()));
        for id in ["video000006", "video000005", "long0000003", "video000007"] { crate::library::progress_set(format!("Channels/{id}"), 590, true).unwrap(); }
        crate::library::progress_set("Channels/video000007".into(), 590, false).unwrap(); // the tick is off again
        round();
        change(|b| for o in b.videos.values_mut().filter(|o| o.watched > 0) { o.watched -= clean::STAY; }).unwrap();
        fs::write(dir().join("Holiday.mp4"), "mine").unwrap();
        let had = here();
        // While the list of a playlist cannot be read, nothing goes.
        let mix = list_file(PL).unwrap();
        fs::rename(&mix, mix.with_extension("away")).unwrap();
        round();
        assert_eq!(here(), had);
        fs::rename(mix.with_extension("away"), &mix).unwrap();
        round();
        assert_eq!(had.iter().filter(|f| !here().contains(f)).collect::<Vec<_>>(), ["video000006.mp4"]);
        assert!(kept.is_file() && list_of(UC).unwrap().iter().any(|v| v.id == "video000006") && state("video000006") == Some((By::Channel, State::Gone)));
        round();
        assert!(!here().contains(&"video000006.mp4".to_string()), "it does not come back by itself");
        channels_drop("video000005".into()).unwrap();
        assert!(!here().contains(&"video000005.mp4".to_string()) && channels_drop("video000005".into()).is_err());
        channels_here(false).unwrap();

        // The worker of another process has the turn: this one does nothing.
        channels_stop(PL.into()).unwrap();
        yt_start("https://youtu.be/paste000004".into()).unwrap();
        std::thread::scope(|s| { let _turn = turn(0).unwrap(); let n = calls().len(); assert_eq!(s.spawn(round).join().unwrap(), SOON); assert_eq!(calls().len(), n); });
        yt_cancel().unwrap();

        // A file that the user took away in Explorer: it holds no place, does not come back by itself, and Download works.
        fs::remove_file(dir().join("video000007.mp4")).unwrap();
        round();
        assert_eq!(state("video000007"), Some((By::Channel, State::Gone)));
        // The kept one is gone from the library too: it has its Download button again.
        fs::remove_file(dir().join("video000008.mp4")).unwrap();
        fs::remove_file(&kept).unwrap();
        for id in ["video000008", "video000004"] { channels_get(id.into()).unwrap(); }
        round();
        assert_eq!(["video000008", "video000004"].map(state), [Some((By::Hand, State::Here)); 2]);
        let kept = list_of(UC).unwrap().into_iter().find(|v| v.id == "video000004").unwrap();
        assert!(kept.mark == Mark::Kept && crate::channels::shown(kept, &book().unwrap(), &HashSet::new()).state == State::Here);

        // Stops following: the videos stay, and the line waits in the bin.
        assert!(channels_remove(UC.into()).unwrap().ends_with(".lines.json"));
        assert!(!read(&sources_file()).unwrap().contains(UC) && here().contains(&"video000009.mp4".to_string()));

        // The real loop: a word from the page wakes it.
        LOOP.store(true, std::sync::atomic::Ordering::Relaxed);
        channels_here(true).unwrap();
        yt_start("https://youtu.be/paste000005".into()).unwrap();
        let since = std::time::Instant::now();
        while yt_status().unwrap().busy { assert!(since.elapsed() < Duration::from_secs(20)); std::thread::sleep(Duration::from_millis(100)); }
        assert_eq!(yt_status().unwrap().done.len(), 1);
    }
}
