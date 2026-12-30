//! The pill: a small native bar at the bottom centre of the screen, drawn by Rust, no web view.
//! Contract shared by dictation, volume and devices. `send` is safe from any thread and never blocks.

mod behind;
pub(crate) mod chime;
pub(crate) mod host;
mod layers;
pub mod levels;
mod liquid;
mod look;
pub mod note;
pub mod over;
pub mod post;
pub mod said;
mod splash;
mod spring;
pub(crate) mod thumb;
pub(crate) mod times;
mod window;

pub use window::probe;

pub use note::{Kind, Note, Open};

use std::sync::OnceLock;
use std::sync::mpsc::{self, Sender};
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub enum PillEvent {
    /// Dictation key is down; `level` is the mic level 0.0..=1.0 for the wave.
    Listening { level: f32 },
    /// Key released, speech is being turned into text.
    Working,
    /// Key released, and the speech model still loads: the first dictation after a start.
    Loading,
    /// Claude is cleaning up the text before the paste.
    Cleaning,
    /// Text was pasted. `text` is shown briefly.
    Done { text: String },
    /// A spoken Life OS command was done (capture.rs): shown a little longer, to read what it did.
    Filed { text: String },
    /// Claude understood a request: it waits for Enter, as long as capture.rs waits.
    Ask { text: String },
    /// Something failed, shown briefly in the pill.
    Error(String),
    Volume { percent: u8, muted: bool },
    /// The screen brightness changed (laptop keys or the quick settings slider).
    Brightness { percent: u8 },
    /// Something Life OS says; it waits its turn (note.rs).
    Note(Note),
    /// Takes back the note on this topic.
    Unsay(String),
    /// A click on the pill.
    Clicked,
    /// The blurred copy of what is behind the pill (behind.rs).
    Behind(behind::Soft),
    /// The small picture of a saved file (thumb.rs).
    Picture(thumb::Thumb),
    /// The settings changed: the colours and the blur are read again.
    Settings,
    Hide,
}

impl PillEvent {
    /// The volume or the brightness.
    pub(crate) fn level(&self) -> bool { matches!(self, PillEvent::Volume { .. } | PillEvent::Brightness { .. }) }
}

/// Of the levels that came together only the last one shows.
pub(crate) fn newest(mut all: Vec<PillEvent>) -> Vec<PillEvent> {
    let (last, mut at) = (all.iter().rposition(PillEvent::level), 0..);
    all.retain(|e| { let at = at.next(); !e.level() || at == last });
    all
}

/// What kind of content an event shows (a new event of the same kind updates in place) and how many seconds
/// it stays. None for `Hide`, and for the notes, which have a waiting line of their own.
pub(crate) fn timing(e: &PillEvent) -> Option<(u8, f32)> {
    Some(match e {
        PillEvent::Hide | PillEvent::Note(_) | PillEvent::Unsay(_) | PillEvent::Clicked | PillEvent::Settings | PillEvent::Behind(_) | PillEvent::Picture(_) => return None,
        PillEvent::Listening { .. } => (1, 30.0), // safety: a lost Hide still ends
        PillEvent::Working | PillEvent::Loading | PillEvent::Cleaning => (1, 60.0),
        PillEvent::Done { .. } => (2, 1.5),
        PillEvent::Filed { .. } => (2, 3.5),
        PillEvent::Ask { .. } => (2, crate::capture::WAIT_SECS as f32),
        PillEvent::Error(why) => (3, reading(why)),
        PillEvent::Volume { .. } => (4, 0.7),
        PillEvent::Brightness { .. } => (6, 0.7),
    })
}

/// Seconds to read a fault and what to do about it, 2.5 at least.
fn reading(text: &str) -> f32 { (1.0 + 0.3 * text.split_whitespace().count() as f32).clamp(2.5, 6.0) }

/// A dictation, or a question that waits for Enter. A change of the volume or the brightness shows over it for a moment.
/// Then it is back, as its keys still work.
#[derive(Default)]
pub(crate) struct Lasting(Option<(PillEvent, Instant)>, /** Since when he talks. */ Option<Instant>);

impl Lasting {
    /// Something new shows for `secs`.
    pub fn hear(&mut self, e: &PillEvent, now: Instant, secs: f32) {
        match e {
            e if e.level() => return,
            PillEvent::Listening { .. } => _ = self.1.get_or_insert(now),
            _ => self.1 = None,
        }
        match e {
            PillEvent::Listening { .. } | PillEvent::Working | PillEvent::Loading | PillEvent::Cleaning | PillEvent::Ask { .. } => self.0 = Some((e.clone(), now + Duration::from_secs_f32(secs))),
            _ => self.end(),
        }
    }
    pub fn end(&mut self) { (self.0, self.1) = (None, None); }
    /// How long he talks already, as the pill says it.
    pub fn talked(&self, now: Instant) -> String { clock(self.1.map_or(0, |t| (now - t).as_secs())) }
    pub fn until(&self) -> Option<Instant> { self.0.as_ref().map(|l| l.1) }
    /// What is under the volume that goes now, and when that itself ends.
    pub fn back(&self, now: Instant) -> Option<(PillEvent, Instant)> { self.0.clone().filter(|l| l.1 > now) }
}

/// "0:07", "29:59", "1:02:03".
fn clock(secs: u64) -> String {
    let (h, m, s) = (secs / 3600, secs / 60 % 60, secs % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
}

/// Windows glides the screen to where the brightness keys sent it, and tells each step of the way. A press keeps the pill, a step does not.
#[derive(Default)]
pub(crate) struct Glide { press: Option<Instant>, step: Option<(Instant, u8, i8)> }

/// A step this long after the one before it is a new press, and so is one that goes the other way.
const PAUSE: Duration = Duration::from_millis(150);
/// The end of a long glide shows at least this long.
const ARRIVED: Duration = Duration::from_millis(200);

impl Glide {
    /// When a pill that `stays` after a press has to leave, now that the brightness is this.
    pub fn until(&mut self, percent: u8, now: Instant, stays: Duration) -> Instant {
        let way = self.step.map_or(0, |(_, was, _)| (percent as i8 - was as i8).signum());
        // The same level again is a key at 0 or 100% (levels.rs).
        let glides = way != 0 && self.step.is_some_and(|(at, _, last)| now - at < PAUSE && (last == way || last == 0));
        self.step = Some((now, percent, way));
        let press = *self.press.insert(self.press.filter(|_| glides).unwrap_or(now));
        (press + stays).max(now + ARRIVED)
    }
}

static PILL: OnceLock<(Sender<PillEvent>, u32)> = OnceLock::new();

/// Starts the pill thread. Called once by the background process.
pub fn start() {
    if PILL.get().is_some() {
        return;
    }
    let (tx, rx) = mpsc::channel();
    let (ready_tx, ready) = mpsc::sync_channel(1);
    std::thread::Builder::new()
        .name("pill".into())
        .spawn(move || window::run(rx, ready_tx))
        .expect("pill thread");
    // The thread sends its id once its message queue exists, so the wake-up post cannot get lost.
    if let Ok(Some(tid)) = ready.recv() {
        let _ = PILL.set((tx, tid));
    }
}

/// Queues an event for the pill.
pub fn send(e: PillEvent) {
    if let Some((tx, tid)) = PILL.get() {
        if tx.send(e).is_ok() {
            window::wake(*tid);
        }
    }
}

/// For the threads between a key and the picture. Life OS has no window most of the time, so Windows counts it as a program that nobody looks
/// at, and on battery runs it on the slow cores at their lowest speed. These few threads ask for full speed. They sleep until a key comes.
pub(crate) fn quick() {
    use windows::Win32::System::Threading::*;
    let full = THREAD_POWER_THROTTLING_STATE { Version: THREAD_POWER_THROTTLING_CURRENT_VERSION, ControlMask: THREAD_POWER_THROTTLING_EXECUTION_SPEED, StateMask: 0 };
    unsafe {
        let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);
        let _ = SetThreadInformation(GetCurrentThread(), ThreadPowerThrottling, &raw const full as _, size_of_val(&full) as u32);
    }
}

/// `life-os.exe --pill-time`: how fast the pill is on this PC. It shows a made-up level after rests of different length, and prints a line for
/// each showing. No key is pressed and no sound changes.
pub fn time() {
    times::ALL.store(true, std::sync::atomic::Ordering::Relaxed);
    start();
    for rest in [1u64, 1, 5, 15, 30, 60] {
        std::thread::sleep(Duration::from_secs(rest));
        println!("after {rest} s:");
        for percent in [40, 42, 44, 46, 48] {
            times::key(Duration::ZERO);
            send(PillEvent::Volume { percent, muted: false });
            std::thread::sleep(Duration::from_millis(60));
        }
        std::thread::sleep(Duration::from_millis(2500));
    }
}

/// Takes back a note that is planned, waits or shows.
pub fn unsay(topic: String) { send(PillEvent::Unsay(topic)); }

/// Life OS has something to say. It shows now, or when the pill and the screen are free, or at its time.
pub fn note(n: Note) { send(PillEvent::Note(n)); }

pub(crate) fn unix_ms() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64) }

/// `life-os.exe --pill-demo`: shows every state once, then exits. For checking by eye.
pub fn demo() {
    start();
    let wait = |ms| std::thread::sleep(Duration::from_millis(ms));
    wait(300);
    let t0 = Instant::now();
    while t0.elapsed() < Duration::from_millis(2500) {
        let t = t0.elapsed().as_secs_f32();
        // Speech-like: syllables with short pauses.
        let level = if (t * 0.8).fract() > 0.75 { 0.05 } else { (0.45 + 0.4 * (t * 31.0).sin() * (t * 1.7).cos()).abs() };
        send(PillEvent::Listening { level });
        wait(16);
    }
    send(PillEvent::Working);
    wait(1500);
    send(PillEvent::Cleaning);
    wait(2000);
    send(PillEvent::Done { text: "Booked the dentist for Tuesday at 10".into() });
    wait(2500);
    let volume = |percent, muted| send(PillEvent::Volume { percent, muted });
    // Three presses, then it closes to a drop.
    for percent in [44, 46, 48] { volume(percent, false); wait(150); }
    wait(2000);
    // A held key up to the wall and two presses more, then down, and mute twice.
    for percent in (50..=100).step_by(2) { volume(percent, false); wait(33); }
    for _ in 0..2 { wait(250); volume(100, false); }
    wait(400);
    for percent in (30..=98).rev().step_by(2) { volume(percent, false); wait(33); }
    for muted in [true, false] { wait(600); volume(30, muted); }
    wait(2000);
    // Up and down as fast as it goes, and a press while it closes.
    for i in 0..60u8 { volume(if i / 8 % 2 == 0 { 30 + 2 * (i % 8) } else { 46 - 2 * (i % 8) }, false); wait(16); }
    wait(1000);
    volume(50, false);
    wait(2000);
    // As Windows glides the screen.
    for percent in (60..=90).chain((30..90).rev()) { send(PillEvent::Brightness { percent }); wait(16); }
    wait(2000);
    for (kind, title, line) in [
        (Kind::Event, "Dentist", "at 15:00"), (Kind::Todo, "3 habits left today", "Read, Walk, Water"), (Kind::Birthday, "Sam's birthday", "today"), (Kind::Timer, "Focus done", "25 minutes"),
        (Kind::Jarvis, "Jarvis has an answer", "How do I plan a trip to three cities in one week?"), (Kind::Photos, "All your photos are scanned", ""), (Kind::Device, "Headphones", "Connected"),
    ] {
        note(Note { line: line.into(), open: Open::Page("/today".into()), ..Note::new(kind, format!("demo {}", kind.name()), title) });
    }
    // A made-up picture, to see the small preview.
    let shot = std::env::temp_dir().join("life-os-pill-demo.png");
    let bgr = (0..1000 * 1600u32).flat_map(|i| { let (x, y) = (i % 1600, i / 1600); if (x / 200 + y / 200) % 2 == 0 { [(x / 8) as u8, 120, 220] } else { [90, (y / 4) as u8, 60] } }).collect();
    let _ = crate::pc::shot::Picture { bgr, w: 1600, h: 1000, left: 0, top: 0 }.save(&shot);
    note(Note { open: Open::File(shot.clone()), ..Note::new(Kind::Saved, "demo saved", "Screenshot saved") });
    wait(8 * 2500 + 4000);
    let _ = std::fs::remove_file(shot);
    send(PillEvent::Error("Microphone not found".into()));
    wait(3500);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(e: PillEvent) -> Option<(u8, f32)> {
        timing(&e)
    }

    #[test]
    fn dictation_states_share_one_pill_and_end_with_done_or_error() {
        let listen = t(PillEvent::Listening { level: 0.5 }).unwrap();
        // Listening, working and cleaning update the same pill in place; none hides it before the safety time.
        assert_eq!(listen.0, 1);
        assert_eq!(t(PillEvent::Working).unwrap().0, 1);
        assert_eq!(t(PillEvent::Cleaning).unwrap().0, 1);
        assert!(listen.1 >= 30.0 && t(PillEvent::Working).unwrap().1 >= 60.0);
        // The ends are different kinds, so they fade in fresh, and they leave on their own.
        assert_eq!(t(PillEvent::Done { text: "hi".into() }), Some((2, 1.5)));
        assert_eq!(t(PillEvent::Error("Microphone lost".into())), Some((3, 2.5)));
    }

    #[test]
    fn brightness_updates_in_place_like_volume_but_is_its_own_kind() {
        let b = t(PillEvent::Brightness { percent: 40 }).unwrap();
        assert_eq!(b, t(PillEvent::Brightness { percent: 41 }).unwrap());
        assert_ne!(b.0, t(PillEvent::Volume { percent: 40, muted: false }).unwrap().0);
        assert!(b.1 < 2.0);
    }

    #[test]
    fn a_question_and_a_dictation_come_back_after_the_volume() {
        let (t, ms) = (Instant::now(), Duration::from_millis);
        let mut l = Lasting::default();
        let ask = PillEvent::Ask { text: "Add milk?".into() };
        let volume = PillEvent::Volume { percent: 40, muted: false };
        l.hear(&ask, t, 8.0);
        l.hear(&volume, t + ms(1000), 0.7);
        assert!(matches!(l.back(t + ms(1700)), Some((PillEvent::Ask { .. }, end)) if end == t + ms(8000)), "with the time it had left");
        assert!(l.back(t + ms(8000)).is_none(), "nobody waits for Enter any more");
        l.hear(&PillEvent::Working, t, 60.0);
        l.hear(&volume, t, 0.7);
        assert!(matches!(l.back(t + ms(700)), Some((PillEvent::Working, _))));
        l.hear(&PillEvent::Done { text: "hi".into() }, t, 1.5);
        assert!(l.back(t).is_none());
    }

    #[test]
    fn the_time_of_a_dictation_goes_on_under_the_volume_and_starts_again_with_the_next() {
        assert_eq!([7, 60, 1799, 3723].map(clock), ["0:07", "1:00", "29:59", "1:02:03"]);
        let (t, at) = (Instant::now(), Duration::from_secs);
        let mut l = Lasting::default();
        let talk = PillEvent::Listening { level: 0.5 };
        l.hear(&talk, t, 30.0);
        l.hear(&PillEvent::Volume { percent: 40, muted: false }, t + at(5), 0.7);
        l.hear(&talk, t + at(1800), 30.0);
        assert_eq!(l.talked(t + at(1800)), "30:00");
        l.hear(&PillEvent::Working, t + at(1801), 60.0);
        l.hear(&talk, t + at(1900), 30.0);
        assert_eq!(l.talked(t + at(1903)), "0:03");
        l.end();
        l.hear(&talk, t + at(2000), 30.0);
        assert_eq!(l.talked(t + at(2000)), "0:00", "after one he cancelled too");
    }

    #[test]
    fn a_press_of_the_brightness_keeps_the_pill_and_a_step_does_not() {
        let (t, ms) = (Instant::now(), Duration::from_millis);
        let mut g = Glide::default();
        let mut at = |percent, when: u64| (g.until(percent, t + ms(when), ms(700)) - t).as_millis();
        assert_eq!([at(50, 0), at(51, 30), at(52, 60), at(60, 200)], [700; 4], "one press, however many steps");
        assert_eq!(at(80, 340), 700);
        assert_eq!([at(90, 480), at(95, 620), at(100, 760)], [700, 820, 960], "the end of a long way still shows");
        assert_eq!(at(100, 800), 1500, "a key at the wall is a press");
        assert_eq!(at(99, 830), 1500, "the first step the other way belongs to that key");
        assert_eq!([at(98, 860), at(99, 890)], [1500, 1590], "it turns: a press");
        assert_eq!(at(100, 1100), 1800, "after a pause too");
    }

    #[test]
    fn a_long_fault_stays_long_enough_to_read() {
        assert_eq!(reading("Microphone not found"), 2.5);
        assert!((4.0..5.0).contains(&reading("Another program holds F8. Choose another key on PC, Capture")));
        assert_eq!(reading(&"word ".repeat(80)), 6.0);
    }

    #[test]
    fn hide_has_no_content() {
        assert_eq!(t(PillEvent::Hide), None);
        assert_eq!(t(PillEvent::Note(Note::new(Kind::Event, "a", "a"))), None);
    }

    #[test]
    fn volume_updates_in_place_and_leaves_fast() {
        let a = t(PillEvent::Volume { percent: 44, muted: false }).unwrap();
        assert_eq!(a, t(PillEvent::Volume { percent: 0, muted: true }).unwrap());
        assert_eq!(a.1, 0.7);
    }

    /// `docs/pill.html` wrote these numbers: what the user sees there is what the pill does.
    #[test]
    fn the_page_and_the_pill_move_the_same() {
        let want: serde_json::Value = serde_json::from_str(include_str!("../../../tests/pill-water.json")).unwrap();
        let num = |v: &serde_json::Value| v.as_f64().unwrap() as f32;
        let same = |name: &str, want: &serde_json::Value, got: Vec<f32>| {
            let want: Vec<f32> = want.as_array().unwrap().iter().map(num).collect();
            assert_eq!(want.len(), got.len(), "{name}");
            for (i, (w, g)) in want.iter().zip(&got).enumerate() { assert!((w - g).abs() < 0.03, "{name}, number {i}: {g}, the page has {w}"); }
        };
        for (i, p) in want["liquid"].as_array().unwrap().iter().enumerate() {
            let play: Vec<_> = p["play"].as_array().unwrap().iter().map(|s| (num(&s[0]), s[1].as_bool().unwrap(), num(&s[2]) as u32)).collect();
            same(&format!("liquid {i}"), &p["gives"], liquid::numbers(&play));
        }
        for (i, p) in want["splash"].as_array().unwrap().iter().enumerate() {
            let [toward, out, back] = [0, 1, 2].map(|k| num(&p["play"][k]));
            let mut s = splash::Shell::default();
            s.leave(197.0, toward);
            for _ in 0..out as u32 { s.step(1.0 / 120.0, 197.0); }
            if back > 0.0 { s.open(197.0); }
            for _ in 0..back as u32 { s.step(1.0 / 120.0, 197.0); }
            let at = s.shape(197.0);
            same(&format!("splash {i}"), &p["gives"], [at.l, at.r, at.h, at.words, at.body].into_iter().chain(s.rings().flat_map(|r| [r.x, r.wide, r.shows, r.thick]).chain(s.beads().flat_map(|b| [b.x, b.y, b.long, b.size, b.turn, b.shows]))).collect());
        }
    }

    #[test]
    fn of_many_levels_only_the_last_one_shows_and_nothing_else_is_lost() {
        let volume = |percent| PillEvent::Volume { percent, muted: false };
        let say = |all: Vec<PillEvent>| newest(all).iter().map(|e| match e { PillEvent::Volume { percent, .. } | PillEvent::Brightness { percent } => percent.to_string(), e => format!("{e:?}") }).collect::<Vec<_>>().join(" ");
        assert_eq!(say((0..60).map(volume).collect()), "59");
        assert_eq!(say(vec![volume(40), PillEvent::Working, PillEvent::Brightness { percent: 7 }, PillEvent::Hide]), "Working 7 Hide");
        assert_eq!(say(vec![PillEvent::Working, volume(3)]), "Working 3");
        assert_eq!(say(vec![PillEvent::Working, PillEvent::Hide]), "Working Hide");
        assert_eq!(say(vec![]), "");
    }
}
