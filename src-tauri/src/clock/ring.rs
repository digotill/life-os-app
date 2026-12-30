//! Rings the alarms and the timer of `clock.md`. It lives in the background process, so it goes on with every window closed.
//! What rang is remembered by one moment on the disk, `seen`: all that was due after it is still to be said. So a crash, an install
//! or a sleep loses nothing: what is a few minutes late rings, what is later stands in the bell as missed.
//! Windows gives no promise that a laptop that sleeps wakes for a program. It is asked to, and with "Stay awake" on, a plugged-in laptop does not
//! fall asleep by itself in the hours before an alarm. With its lid shut or on battery it may sleep on, and the page says so.

use super::{alarms, rings, Ring, FILE};
use crate::pill::{self, chime, Kind, Note, Open};
use chrono::Local;
use std::sync::{atomic::{AtomicUsize, Ordering::Relaxed}, Mutex};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Power::{SetThreadExecutionState, ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED};
use windows::Win32::System::Threading::{CancelWaitableTimer, CreateEventW, CreateWaitableTimerExW, SetEvent, SetWaitableTimer, WaitForMultipleObjects};
use windows::core::PCWSTR;

const MIN: i64 = 60_000;
/// This late it still rings.
const FRESH: i64 = 10 * MIN;
/// How long an early ring, a timer and the alarm itself ring when nobody stops them.
const SHORT: i64 = MIN;
const FULL: i64 = 5 * MIN;
/// So long before an alarm a plugged-in laptop stays awake.
const NIGHT: i64 = 10 * 60 * MIN;
/// The file is looked at this often: OneDrive or an editor changed it.
const LOOK_MS: u32 = 10_000;
/// The least volume of an alarm.
const LEAST: f32 = 0.45;
const TOPIC: &str = "clock";

/// What was pressed since the thread looked last, and the event that wakes it.
static PRESSED: Mutex<Vec<&'static str>> = Mutex::new(vec![]);
static BELL: AtomicUsize = AtomicUsize::new(0);

/// Known words only; from the window, from a click on the card, from Jarvis.
pub(crate) fn hear(what: &str) -> bool {
    let Some(w) = ["look", "stop", "up"].into_iter().find(|w| *w == what) else { return false };
    let bell = BELL.load(Relaxed);
    if bell == 0 { return false; }
    PRESSED.lock().unwrap_or_else(|e| e.into_inner()).push(w);
    unsafe { SetEvent(HANDLE(bell as _)) }.is_ok()
}
/// From any process of Life OS.
pub(crate) fn press(what: &str) { if !hear(what) { pill::post::post(&serde_json::json!({ "clock": what })); } }
/// The file changed.
pub(crate) fn look() { press("look"); }
/// Something is there to ring.
pub(crate) fn there() -> bool { BELL.load(Relaxed) != 0 || pill::post::background().is_some() }

fn seen_path() -> std::path::PathBuf { crate::settings::path().with_file_name("clock-seen.txt") }

/// What is due: the one to ring now, and the ones to call missed. Of several rings of one alarm only the newest counts.
fn due(text: &str, seen: i64, now: i64) -> (Option<Ring>, Vec<Ring>) {
    let mut all = rings(text, seen, now);
    let ring = all.pop_if(|r| now - r.at < FRESH);
    // An early ring that was slept over is not worth a word: the alarm itself is still to come, or is missed by its own.
    let missed = all.into_iter().filter(|r| r.more == 0 && now - r.at >= FRESH).collect();
    (ring, missed)
}

fn lasts(r: &Ring) -> i64 { if r.raw.is_empty() { SHORT } else if r.more > 0 { SHORT.min(i64::from(r.gap) * MIN) } else { FULL } }

/// The card. A press on it stops the ring.
fn card(r: &Ring, now: i64) -> Note {
    let title = if !r.raw.is_empty() { r.name.clone() } else if r.name == "Timer" { "Time is up".into() } else { format!("{}: time is up", r.name) };
    let line = if r.raw.is_empty() { r.time.clone() } else { hm(r.at) };
    let end = r.at.max(now) + lasts(r);
    Note { line: format!("{line} · press to stop"), open: Open::Clock("stop"), answer: true, until: Some(end as u64), secs: Some((end - now) as f32 / 1000.0), ..Note::new(Kind::Alarm, TOPIC, title) }
}
/// After an early ring was stopped: the rest still comes, unless he is up.
fn after(r: &Ring) -> Note {
    let rest = if r.more == 1 { format!("Again at {}", r.time) } else { format!("{} more until {}", r.more, r.time) };
    Note { line: "I'm up, stop them".into(), open: Open::Clock("up"), answer: true, secs: Some(10.0), ..Note::new(Kind::Alarm, TOPIC, rest) }
}
fn missed(r: &Ring) -> Note {
    let title = if !r.raw.is_empty() { format!("Missed: {}", r.name) } else if r.name == "Timer" { "A timer ended".into() } else { format!("{} ended", r.name) };
    Note { line: format!("at {}", hm(r.at)), open: Open::Page("/plan/clock".into()), ..Note::new(Kind::Alarm, format!("clock missed {}", r.at), title) }
}

fn hm(ms: i64) -> String { chrono::TimeZone::timestamp_millis_opt(&Local, ms).earliest().map_or(String::new(), |t| t.format("%H:%M").to_string()) }

/// The laptop is kept from falling asleep: something rings, the next ring of the same alarm is close, or it is plugged in and an alarm comes tonight.
fn awake(ringing: bool, next: Option<&Ring>, now: i64, kept: bool) -> bool {
    ringing || next.is_some_and(|r| r.at - now < if kept { NIGHT } else { 2 * MIN })
}

struct Now { ring: Ring, end: i64, began: Instant, loud: bool, volume: Option<((f32, bool), f32)> }

/// Called once by the background process.
pub fn start() {
    let _ = std::thread::Builder::new().name("clock".into()).spawn(run);
}

fn run() {
    let Ok(bell) = (unsafe { CreateEventW(None, false, false, None) }) else { return };
    // One that wakes the computer, where Windows and the laptop allow it.
    let timer = unsafe { CreateWaitableTimerExW(None, PCWSTR::null(), 0, 0x1F_0003) }.ok();
    BELL.store(bell.0 as usize, Relaxed);
    let path = || crate::notes::root().join(FILE);
    let clock = || Local::now().timestamp_millis();
    let on = |k: &str| crate::settings::read().get(k).and_then(serde_json::Value::as_bool).unwrap_or(true);
    let keep = |t: i64| { let _ = crate::notes::write_atomic(&seen_path(), &t.to_string()); };
    let mut seen = crate::notes::read(&seen_path()).ok().and_then(|t| t.trim().parse().ok()).unwrap_or_else(clock);
    let (mut text, mut stamp) = (String::new(), u64::MAX);
    let mut rings_now: Option<Now> = None;
    let mut early: Option<Ring> = None; // the one that was stopped last, for "I'm up"
    let mut state = None;
    let mut waits = 0i64;
    loop {
        let pressed = std::mem::take(&mut *PRESSED.lock().unwrap_or_else(|e| e.into_inner()));
        let page = crate::settings::page_on("/plan/clock");
        let new = crate::notes::mtime(&path());
        // A file that OneDrive holds for a moment keeps what it said last.
        let changed = (new != stamp || pressed.contains(&"look")) && crate::notes::read(&path()).map(|t| { text = t; stamp = new; }).is_ok();
        for p in &pressed {
            let r = rings_now.take_if(|_| *p != "look").map(|n| { quiet(&n); n.ring });
            match *p {
                "stop" => if let Some(r) = r {
                    pill::unsay(TOPIC.into());
                    if r.more > 0 { pill::note(after(&r)); early = Some(r); }
                },
                "up" => if let Some(r) = r.or(early.take()) {
                    pill::unsay(TOPIC.into());
                    let _saving = crate::notes::saving();
                    if let Err(e) = crate::home::edit(&path(), super::START, |t| super::up(t, &r.raw, r.day)) { pill::send(pill::PillEvent::Error(format!("The rest still rings: {e}"))); }
                    if let Ok(t) = crate::notes::read(&path()) { text = t; stamp = crate::notes::mtime(&path()); }
                },
                _ => {}
            }
        }
        let now = clock();
        if seen > now { seen = now; } // the clock of the computer was put back
        // Taken away or switched off while it rang.
        if changed && let Some(n) = rings_now.take_if(|n| !n.ring.raw.is_empty() && !alarms(&text).iter().any(|a| a.on && a.raw == n.ring.raw)) { quiet(&n); pill::unsay(TOPIC.into()); }
        let (ring, late) = if page { due(&text, seen, now) } else { (None, vec![]) };
        if changed || ring.is_some() || !late.is_empty() { keep(now); }
        seen = now;
        for r in &late { pill::note(missed(r)); }
        if let Some(r) = ring {
            let was = rings_now.take().and_then(|n| n.volume);
            // The volume first, or the first notes would be lost.
            let volume = was.or_else(|| (!r.raw.is_empty() && on("alarm_loud")).then(|| crate::volume::raise(LEAST)).flatten());
            chime::ring(false);
            pill::note(card(&r, now));
            early = None;
            rings_now = Some(Now { end: now + lasts(&r), began: Instant::now(), loud: false, volume, ring: r });
        }
        if let Some(n) = rings_now.take_if(|n| now >= n.end) { quiet(&n); }
        if let Some(n) = rings_now.as_mut().filter(|n| !n.loud && n.began.elapsed().as_secs_f32() >= chime::RISE) { n.loud = true; chime::ring(true); }
        let next = if page { rings(&text, now, now + 8 * 86_400_000).into_iter().next() } else { None };

        // Only when it is something else than before: it holds until it is said again.
        let kept = next.as_ref().is_some_and(|r| !r.raw.is_empty() && r.at - now < NIGHT) && !crate::apps::win::on_battery() && on("alarm_awake");
        let want = (awake(rings_now.is_some(), next.as_ref(), now, kept), rings_now.is_some());
        if state != Some(want) {
            state = Some(want);
            let mut s = ES_CONTINUOUS;
            if want.0 { s |= ES_SYSTEM_REQUIRED; }
            if want.1 { s |= ES_DISPLAY_REQUIRED; }
            unsafe { SetThreadExecutionState(s) };
        }
        let at = next.as_ref().map_or(0, |r| r.at);
        if let Some(t) = timer && at != waits {
            waits = at;
            // Windows counts from 1601, in 100 ns.
            let when = (at + 11_644_473_600_000) * 10_000;
            unsafe { if at > 0 { let _ = SetWaitableTimer(t, &when, 0, None, None, true); } else { let _ = CancelWaitableTimer(t); } }
        }
        let mut ms = LOOK_MS;
        if at > 0 { ms = ms.min((at - now).clamp(1, i64::from(LOOK_MS)) as u32); }
        if let Some(n) = &rings_now {
            ms = ms.min((n.end - now).clamp(1, i64::from(LOOK_MS)) as u32);
            if !n.loud { ms = ms.min(Duration::from_secs_f32(chime::RISE).saturating_sub(n.began.elapsed()).as_millis() as u32 + 1); }
        }
        let handles = [Some(bell), timer].into_iter().flatten().collect::<Vec<_>>();
        unsafe { WaitForMultipleObjects(&handles, false, ms) };
    }
}

fn quiet(n: &Now) {
    chime::hush();
    if let Some(v) = n.volume { crate::volume::lower(v); }
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: i64 = 1_778_565_600_000; // a whole minute in May 2026
    fn timer(ends: i64) -> String { format!("## Timer\n- 0:25:00 · Pasta · ends {}\n", chrono::DateTime::from_timestamp_millis(ends).unwrap().to_rfc3339()) }

    #[test]
    fn what_a_crash_or_a_short_sleep_held_up_rings_and_what_is_older_is_told() {
        assert_eq!(due(&timer(T), T - 1000, T).0.unwrap().at, T);
        assert_eq!(due(&timer(T), T, T + 1000), (None, vec![]), "never twice, also after a restart");
        let (ring, late) = due(&timer(T), T - MIN, T + 5 * MIN);
        assert!(ring.is_some() && late.is_empty());
        let (ring, late) = due(&timer(T), T - MIN, T + 60 * MIN);
        assert_eq!((ring, late.len()), (None, 1));
        assert_eq!(missed(&late[0]).title, "Pasta ended");
    }

    #[test]
    fn of_the_rings_it_slept_over_only_the_newest_rings() {
        let day = chrono::NaiveDate::from_ymd_opt(2026, 5, 13).unwrap();
        let at = |h, m| chrono::TimeZone::from_local_datetime(&Local, &day.and_hms_opt(h, m, 0).unwrap()).unwrap().timestamp_millis();
        let text = "## Alarms\n- [x] 06:15 · Wake up · on 2026-05-13 · 3 before, 5 min apart\n";
        let (ring, late) = due(text, at(5, 0), at(6, 12));
        let r = ring.unwrap();
        assert_eq!((r.at, r.more, late.len()), (at(6, 10), 1, 0));
        assert_eq!(after(&r).title, "Again at 06:15");
        assert_eq!((card(&r, at(6, 12)).title.as_str(), card(&r, at(6, 12)).line.as_str()), ("Wake up", "06:10 · press to stop"));
        let (ring, late) = due(text, at(5, 0), at(8, 0));
        assert!(ring.is_none() && late.len() == 1 && missed(&late[0]).title == "Missed: Wake up" && missed(&late[0]).line == "at 06:15");
        assert_eq!((lasts(&r), lasts(&late[0])), (SHORT, FULL));
    }

    #[test]
    fn a_plugged_in_laptop_stays_awake_the_night_before_and_no_longer() {
        let next = Ring { at: T + 8 * 60 * MIN, due: T, more: 0, gap: 5, name: "a".into(), time: super::super::long(60), raw: "x".into(), day: Default::default() };
        assert!(awake(false, Some(&next), T, true) && !awake(false, Some(&next), T, false));
        assert!(!awake(false, None, T, true) && awake(true, None, T, false));
        assert!(!awake(false, Some(&Ring { at: T + 30 * 60 * MIN, ..next }), T, true));
    }

    #[test]
    fn only_known_words_are_heard() { assert!(!hear("x") && !hear("stop"), "and nothing before it runs"); }
}
