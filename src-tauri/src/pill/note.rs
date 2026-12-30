//! What Life OS says on the pill: one note shows, the others wait their turn. No window code here, and the time comes
//! in from outside (Unix milliseconds), so every rule has a test. The user's open choices are the values just below.

use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::path::PathBuf;

/// How long before its start an event or a to-do with a time is said, and how long that stays.
pub const AHEAD_MS: u64 = 15 * 60_000;
pub const AHEAD_SECS: f32 = 8.0;

/// A note that names no time of its own, and the same one when another waits behind it.
const SECS: f32 = 5.0;
const SHORT_SECS: f32 = 2.5;
/// A note that was covered comes back for the time it had left, never less than this.
const BACK_MS: u64 = 2000;
/// A note that could not show for this long only stands in the bell, when it says nothing itself (`until`).
const LATE_MS: u64 = 5 * 60_000;
/// The topic of the running focus timer: while it is planned, news waits for its end.
pub const FOCUS: &str = "focus";
/// The one card after a game or a film.
pub const PLAYED: &str = "played";
const PLAYED_SECS: f32 = 8.0;
/// A large card waits until the hands rest, so it never comes under a press. This long at most.
const HANDS_MS: u64 = 20_000;
/// Headphones that came or went: not worth telling later.
pub const PLUG: &str = "device ";

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind { Event, Todo, Birthday, Timer, Saved, Jarvis, Phone, Script, Device, Photos, Alarm }

impl Kind {
    pub const ALL: [Kind; 11] = [Kind::Event, Kind::Todo, Kind::Birthday, Kind::Timer, Kind::Saved, Kind::Jarvis, Kind::Phone, Kind::Script, Kind::Device, Kind::Photos, Kind::Alarm];

    /// Its name in settings.json and in what the window sends.
    pub fn name(self) -> &'static str {
        match self {
            Kind::Event => "event", Kind::Todo => "todo", Kind::Birthday => "birthday", Kind::Timer => "timer", Kind::Saved => "saved",
            Kind::Jarvis => "jarvis", Kind::Phone => "phone", Kind::Script => "script", Kind::Device => "device", Kind::Photos => "photos", Kind::Alarm => "alarm",
        }
    }

    pub fn from_name(s: &str) -> Option<Kind> { Kind::ALL.into_iter().find(|k| k.name() == s) }

    /// Its picture in Segoe Fluent Icons.
    pub fn icon(self) -> &'static str {
        match self {
            Kind::Event => "\u{E787}", Kind::Todo => "\u{E73A}", Kind::Birthday => "\u{EB51}", Kind::Timer => "\u{E916}", Kind::Saved => "\u{E73E}",
            Kind::Jarvis => "\u{E8BD}", Kind::Phone => "\u{E8EA}", Kind::Script => "\u{E756}", Kind::Device => "\u{E7F6}", Kind::Photos => "\u{E91B}", Kind::Alarm => "\u{E823}",
        }
    }

    /// News of the day. With Life OS in front its own window says it large, and the pill stays away.
    pub fn news(self) -> bool { matches!(self, Kind::Event | Kind::Todo | Kind::Birthday | Kind::Photos) }

    /// Never comes up by itself: it only stands in the bell, under Earlier.
    pub fn rests(self) -> bool { matches!(self, Kind::Phone | Kind::Script) }

    /// Which kinds come with the soft sound.
    pub fn sound(self) -> bool { matches!(self, Kind::Event | Kind::Todo | Kind::Timer) }
}

/// Keyboards get a keyboard, every other device the headphones.
pub fn device_icon(name: &str) -> &'static str {
    let n = name.to_lowercase();
    if n.contains("keyboard") || n.contains("keys") { "\u{E765}" } else { Kind::Device.icon() }
}

/// What a click on the note opens.
#[derive(Clone, PartialEq, Debug, Default)]
pub enum Open {
    #[default]
    Nothing,
    /// A screenshot, clip or recording, on its page.
    File(PathBuf),
    /// A page of the app, or `bell`.
    Page(String),
    /// The ring of Plan > Clock: `stop` ends this one, `up` the rest of the alarm too (clock/ring.rs).
    Clock(&'static str),
}

#[derive(Clone, PartialEq, Debug)]
pub struct Note {
    pub kind: Kind,
    /// A new note takes the place of one with the same topic.
    pub topic: String,
    pub icon: &'static str,
    pub title: String,
    /// The softer words after the title.
    pub line: String,
    pub open: Open,
    /// When to say it; None is now.
    pub at: Option<u64>,
    /// It says nothing any more after this: an event has begun, the day is over. Until then it waits.
    pub until: Option<u64>,
    /// How long it stays, when that is not the usual time.
    pub secs: Option<f32>,
    /// The answer to a key press: it shows at once, also in a game.
    pub answer: bool,
    /// Shows in a game too, but waits its turn.
    pub passes: bool,
    /// The window of Life OS says it itself, large, and the pill did not.
    pub here: bool,
    /// The window that planned it. The note goes when that window has closed.
    pub from: Option<u32>,
}

impl Note {
    pub fn new(kind: Kind, topic: impl Into<String>, title: impl Into<String>) -> Note {
        Note { kind, topic: topic.into(), icon: kind.icon(), title: title.into(), line: String::new(), open: Open::Nothing, at: None, until: None, secs: None, answer: false, passes: false, here: false, from: None }
    }

    /// The gym is quiet: a rest that is over is only shown.
    pub fn sounds(&self) -> bool { self.kind.sound() && !self.topic.starts_with("gym-") }

    /// A large card in the middle of the screen. The pill keeps what answers a press: a saved picture, a device, Jarvis.
    pub fn large(&self) -> bool { self.kind.news() || matches!(self.kind, Kind::Timer | Kind::Alarm) || self.topic == PLAYED }
}

struct Waiting {
    note: Note,
    since: u64,
    /// Set when it was covered: the time it still has.
    left: Option<u64>,
}

struct Showing {
    note: Note,
    since: u64,
    until: u64,
}

/// What the pill has to do now.
#[derive(PartialEq, Debug)]
pub enum Do {
    Nothing,
    /// Show this one. `new` is false when it only comes back after something covered it.
    Show { note: Note, new: bool },
    Hide,
}

/// How things are outside: is the pill taken by dictation or the volume, may news come now, and so on.
pub struct World<'a> {
    pub now: u64,
    pub covered: bool,
    /// A game, a film or a talk fills the screen.
    pub quiet: bool,
    /// The mouse or a key was used a moment ago.
    pub hands: bool,
    /// The kind's switch in Settings.
    pub on: &'a dyn Fn(Kind) -> bool,
    /// The window with this process number is still open.
    pub alive: &'a dyn Fn(u32) -> bool,
}

/// Takes out those that `f` says.
fn pick(all: &mut VecDeque<Waiting>, f: impl Fn(&Waiting) -> bool) -> Vec<Waiting> {
    let (out, rest): (Vec<_>, Vec<_>) = std::mem::take(all).into_iter().partition(f);
    *all = rest.into();
    out
}

#[derive(Default)]
pub struct Line {
    showing: Option<Showing>,
    waiting: VecDeque<Waiting>,
    planned: Vec<Note>,
    /// For the bell, and whether that is all they want: the others were missed.
    missed: Vec<(Note, bool)>,
    /// What a game or a film held back.
    played: Vec<String>,
}

impl Line {
    pub fn say(&mut self, n: Note, now: u64) {
        self.planned.retain(|p| p.topic != n.topic);
        if n.at.is_some_and(|at| at > now) { self.planned.push(n); return; }
        if let Some(w) = self.waiting.iter_mut().find(|w| w.note.topic == n.topic) {
            *w = Waiting { note: n, since: now, left: None };
        } else if n.answer || self.showing.as_ref().is_some_and(|s| s.note.topic == n.topic) {
            self.waiting.push_front(Waiting { note: n, since: now, left: None });
        } else {
            self.waiting.push_back(Waiting { note: n, since: now, left: None });
        }
    }

    /// Takes back a note that is planned, waits or shows.
    pub fn unsay(&mut self, topic: &str, now: u64) {
        self.planned.retain(|p| p.topic != topic);
        self.waiting.retain(|w| w.note.topic != topic);
        if let Some(s) = self.showing.as_mut().filter(|s| s.note.topic == topic) { s.until = now; }
    }

    /// The note on the pill was clicked: it has done its work. Gives what the click opens.
    pub fn clicked(&mut self, now: u64) -> Option<Open> {
        let s = self.showing.as_mut()?;
        s.until = now;
        Some(s.note.open.clone())
    }

    pub fn idle(&self) -> bool { self.showing.is_none() && self.waiting.is_empty() && self.planned.is_empty() && self.played.is_empty() }

    /// The notes that never showed, once each, for the bell. True: it only wanted to stand there, so it does not count.
    pub fn take_missed(&mut self) -> Vec<(Note, bool)> { std::mem::take(&mut self.missed) }

    pub fn step(&mut self, w: &World) -> Do {
        let now = w.now;
        self.planned.retain(|p| p.from.is_none_or(w.alive));
        while let Some(i) = self.planned.iter().position(|p| p.at.is_some_and(|at| at <= now)) {
            let n = self.planned.swap_remove(i);
            // The computer slept over it: it counts from when it should have been said.
            self.waiting.push_back(Waiting { since: n.at.unwrap_or(now), note: n, left: None });
        }
        let rests = |x: &Waiting| x.note.kind.rests() && x.note.topic != PLAYED;
        self.missed.extend(pick(&mut self.waiting, rests).into_iter().map(|x| (x.note, true)));
        // A focus session holds the news and he sits there: that time does not make it late.
        let focus = self.planned.iter().any(|p| p.topic == FOCUS);
        if focus { for x in self.waiting.iter_mut() { x.since = now; } }
        // The card after a game belongs to no switch.
        self.waiting.retain(|x| x.note.topic == PLAYED || (w.on)(x.note.kind));
        let missed = &mut self.missed;
        self.waiting.retain(|x| {
            let long = now.saturating_sub(x.since) > LATE_MS;
            // One that was covered has been seen: it does not come back hours later, and is not counted.
            let gone = x.note.topic != PLAYED && if x.left.is_some() { long } else { x.note.until.map_or(long, |t| now > t) };
            if gone && x.left.is_none() && !x.note.topic.starts_with(PLUG) { missed.push((x.note.clone(), false)); }
            !gone
        });
        if w.quiet {
            // Nothing piles up behind a game: it goes to the bell, and one card afterwards says what it was.
            let held = |x: &Waiting| !(x.note.answer || x.note.passes || x.note.topic == PLAYED || x.note.topic.starts_with(PLUG));
            for x in pick(&mut self.waiting, held) {
                if x.left.is_none() { self.played.push(x.note.title.clone()); missed.push((x.note, false)); }
            }
        } else if !self.played.is_empty() {
            let line = std::mem::take(&mut self.played).join(", ");
            self.say(Note { line, open: Open::Page("bell".into()), icon: "\u{EA8F}", secs: Some(PLAYED_SECS), ..Note::new(Kind::Script, PLAYED, "While you played") }, now);
        }

        if w.covered {
            // Dictation or the volume took the pill: this one waits in front for the time it has left.
            let Some(s) = self.showing.take() else { return Do::Nothing };
            if s.until > now { self.waiting.push_front(Waiting { left: Some(s.until - now), note: s.note, since: now }); }
            return Do::Hide;
        }
        let quiet = w.quiet || focus;
        let next = self.waiting.iter().position(|x| (!quiet || x.note.answer || x.note.passes) && !(w.hands && x.note.large() && now.saturating_sub(x.since) < HANDS_MS));
        if let Some(s) = self.showing.as_mut() {
            if let Some(i) = next {
                let n = &self.waiting[i].note;
                if n.topic == s.note.topic || n.answer {
                    let (left, same) = (s.until.saturating_sub(now), n.topic == s.note.topic);
                    let old = self.showing.take().map(|s| s.note);
                    let shown = self.show(i, now);
                    // Only another topic comes back afterwards.
                    if let Some(note) = old.filter(|_| !same && left > 0) { self.waiting.push_front(Waiting { note, since: now, left: Some(left) }); }
                    return shown;
                }
                if s.note.secs.is_none() { s.until = s.until.min(s.since + (SHORT_SECS * 1000.0) as u64); }
            }
            if s.until > now { return Do::Nothing; }
            self.showing = None;
            return match next { Some(i) => self.show(i, now), None => Do::Hide };
        }
        match next { Some(i) => self.show(i, now), None => Do::Nothing }
    }

    fn show(&mut self, i: usize, now: u64) -> Do {
        let Some(x) = self.waiting.remove(i) else { return Do::Nothing };
        let full = (x.note.secs.unwrap_or(SECS) * 1000.0) as u64;
        let ms = x.left.map_or(full, |l| l.max(BACK_MS));
        self.showing = Some(Showing { note: x.note.clone(), since: now, until: now + ms });
        Do::Show { note: x.note, new: x.left.is_none() }
    }

    /// When the running focus session ends.
    pub fn focus(&self) -> Option<u64> { self.planned.iter().find(|p| p.topic == FOCUS).and_then(|p| p.at) }

    /// How long the pill can sleep, in milliseconds. None: until something is said.
    pub fn sleep(&self, now: u64) -> Option<u64> {
        let show = self.showing.as_ref().map(|s| s.until.saturating_sub(now));
        // Something waits for the game or the film to end, or for the hands to rest.
        let wait = (!self.waiting.is_empty() || !self.played.is_empty()).then_some(1000);
        // At most half a minute, as a sleeping computer does not count the time.
        let plan = self.planned.iter().filter_map(|p| p.at).min().map(|at| at.saturating_sub(now).min(30_000));
        [show, wait, plan].into_iter().flatten().min()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: u64 = 1_000_000_000;

    fn note(topic: &str) -> Note { Note::new(Kind::Event, topic, topic) }
    fn at(l: &mut Line, now: u64) -> Do { with(l, now, false, false) }
    fn with(l: &mut Line, now: u64, covered: bool, quiet: bool) -> Do {
        l.step(&World { now, covered, quiet, hands: false, on: &|k| k != Kind::Phone, alive: &|pid| pid == 1 })
    }
    fn shown(d: Do) -> String { match d { Do::Show { note, .. } => note.title, Do::Hide => "hide".into(), Do::Nothing => String::new() } }

    #[test]
    fn one_shows_the_others_wait_and_it_is_shorter_when_others_wait() {
        let mut l = Line::default();
        l.say(note("a"), T);
        assert_eq!(shown(at(&mut l, T)), "a");
        assert_eq!(shown(at(&mut l, T + 4900)), "");
        assert_eq!(shown(at(&mut l, T + 5000)), "hide");
        l.say(note("a"), T);
        l.say(note("b"), T);
        l.say(note("c"), T);
        assert_eq!(shown(at(&mut l, T)), "a");
        assert_eq!(shown(at(&mut l, T + 2400)), "");
        assert_eq!(shown(at(&mut l, T + 2500)), "b");
        assert_eq!(shown(at(&mut l, T + 5000)), "c");
        assert_eq!(shown(at(&mut l, T + 9900)), "");
        assert_eq!(shown(at(&mut l, T + 10_000)), "hide");
        assert_eq!(l.sleep(T), None);
    }

    #[test]
    fn the_same_topic_replaces_the_one_that_shows_or_waits() {
        let mut l = Line::default();
        l.say(note("a"), T);
        at(&mut l, T);
        l.say(Note { title: "a2".into(), ..note("a") }, T + 1000);
        assert_eq!(shown(at(&mut l, T + 1000)), "a2");
        l.say(note("b"), T + 1000);
        l.say(Note { title: "b2".into(), ..note("b") }, T + 1100);
        assert_eq!(shown(at(&mut l, T + 3500)), "b2");
        assert_eq!(shown(at(&mut l, T + 8500)), "hide", "neither a nor the first b comes back");
    }

    #[test]
    fn a_covered_note_comes_back_for_its_time_and_an_answer_goes_in_front() {
        let mut l = Line::default();
        l.say(note("a"), T);
        at(&mut l, T);
        assert_eq!(with(&mut l, T + 1000, true, false), Do::Hide);
        assert_eq!(with(&mut l, T + 1100, true, false), Do::Nothing);
        assert_eq!(at(&mut l, T + 2000), Do::Show { note: note("a"), new: false });
        assert_eq!(shown(at(&mut l, T + 5900)), "", "4 of its 5 seconds were left");
        // Less than 2 seconds left: it gets 2.
        with(&mut l, T + 5900, true, false);
        at(&mut l, T + 6000);
        assert_eq!(shown(at(&mut l, T + 7900)), "");
        l.say(Note { answer: true, ..note("saved") }, T + 7900);
        assert_eq!(shown(at(&mut l, T + 7900)), "saved");
        assert_eq!(shown(at(&mut l, T + 12_900)), "a");
        // Locked for hours: what was said before does not come back.
        l.say(Note { secs: Some(120.0), ..note("starts now") }, T + 20_000);
        assert_eq!(shown(at(&mut l, T + 20_000)), "starts now");
        assert_eq!(with(&mut l, T + 30_000, true, false), Do::Hide);
        assert_eq!(at(&mut l, T + 30_001 + LATE_MS), Do::Nothing);
        assert!(l.idle() && l.take_missed().is_empty());
    }

    #[test]
    fn a_game_lets_only_the_next_event_through_and_one_card_tells_the_rest() {
        let mut l = Line::default();
        l.say(note("a"), T);
        assert_eq!(with(&mut l, T, false, true), Do::Nothing);
        assert!(l.sleep(T).is_some() && !l.idle(), "it looks again by itself");
        l.say(Note { passes: true, ..note("now") }, T);
        assert_eq!(shown(with(&mut l, T, false, true)), "now");
        assert_eq!(shown(with(&mut l, T + 5000, false, true)), "hide");
        l.say(note("b"), T + 9 * LATE_MS);
        assert_eq!(with(&mut l, T + 9 * LATE_MS, false, true), Do::Nothing);
        let Do::Show { note, .. } = at(&mut l, T + 10 * LATE_MS) else { panic!() };
        assert_eq!((note.title.as_str(), note.line.as_str(), note.large()), ("While you played", "a, b", true));
        assert_eq!(l.take_missed().len(), 2);
        assert_eq!(shown(at(&mut l, T + 11 * LATE_MS)), "hide");
        assert!(l.idle());
    }

    #[test]
    fn what_comes_from_the_phone_or_the_backup_only_stands_in_the_bell() {
        let mut l = Line::default();
        for k in [Kind::Phone, Kind::Script] { l.say(Note::new(k, k.name(), "x"), T); }
        assert_eq!(at(&mut l, T), Do::Nothing);
        assert!(l.take_missed().iter().all(|m| m.1) && l.idle());
    }

    #[test]
    fn a_large_card_waits_until_the_hands_rest() {
        let mut l = Line::default();
        let step = |l: &mut Line, now| l.step(&World { now, covered: false, quiet: false, hands: true, on: &|_| true, alive: &|_| true });
        l.say(note("a"), T);
        assert_eq!(step(&mut l, T + HANDS_MS - 1), Do::Nothing);
        assert_eq!(shown(step(&mut l, T + HANDS_MS)), "a");
        let mut l = Line::default();
        l.say(Note::new(Kind::Saved, "saved", "saved"), T);
        assert_eq!(shown(step(&mut l, T)), "saved", "the answer to a press comes at once");
    }

    #[test]
    fn a_note_waits_as_long_as_it_is_true() {
        let mut l = Line::default();
        l.say(Note { until: Some(T + 9 * LATE_MS), ..note("birthday") }, T);
        l.say(note("a"), T);
        assert_eq!(with(&mut l, T + 8 * LATE_MS, true, false), Do::Nothing, "the screen is locked");
        assert_eq!(l.take_missed().len(), 1);
        assert_eq!(shown(at(&mut l, T + 9 * LATE_MS)), "birthday");
    }

    #[test]
    fn a_planned_note_shows_at_its_time_or_is_taken_back() {
        let mut l = Line::default();
        let plan = |topic: &str, pid| Note { at: Some(T + 60_000), from: Some(pid), ..note(topic) };
        l.say(plan("rest", 1), T);
        assert_eq!((at(&mut l, T), l.sleep(T)), (Do::Nothing, Some(30_000)));
        // 15 seconds more: the same topic again.
        l.say(Note { at: Some(T + 75_000), ..plan("rest", 1) }, T);
        assert_eq!(at(&mut l, T + 60_000), Do::Nothing);
        assert_eq!(shown(at(&mut l, T + 75_000)), "rest");
        l.unsay("rest", T + 75_100);
        assert_eq!(shown(at(&mut l, T + 75_100)), "hide");
        l.say(plan("focus", 1), T);
        l.unsay("focus", T);
        l.say(plan("closed window", 2), T);
        assert_eq!(at(&mut l, T + 61_000), Do::Nothing);
        // The laptop slept over the start: it stands in the bell.
        l.say(plan("asleep", 1), T);
        assert_eq!(at(&mut l, T + 60_000 + LATE_MS + 1), Do::Nothing);
        assert_eq!(l.take_missed().len(), 1);
    }

    #[test]
    fn a_focus_session_holds_news_until_it_ends() {
        let mut l = Line::default();
        l.say(Note { at: Some(T + 60_000), from: Some(1), ..note(FOCUS) }, T);
        l.say(note("a"), T);
        assert_eq!(at(&mut l, T), Do::Nothing);
        l.say(Note { passes: true, ..note("starts now") }, T);
        assert_eq!(shown(at(&mut l, T)), "starts now");
        assert_eq!(shown(at(&mut l, T + 10_000)), "hide");
        assert_eq!(shown(at(&mut l, T + 60_000)), "a");
        assert_eq!(shown(at(&mut l, T + 62_500)), FOCUS);
    }

    #[test]
    fn news_of_a_long_focus_session_is_said_at_its_end() {
        let (mut l, end) = (Line::default(), T + 25 * 60_000);
        l.say(Note { at: Some(end), from: Some(1), ..note(FOCUS) }, T);
        l.say(note("birthday"), T);
        l.say(Note { until: Some(T + 15 * 60_000), ..note("event x 1 soon") }, T);
        for m in 0..25 { assert_eq!(at(&mut l, T + m * 60_000), Do::Nothing); }
        assert_eq!(shown(at(&mut l, end)), "birthday");
        assert_eq!(l.take_missed().iter().map(|n| n.0.topic.as_str()).collect::<Vec<_>>(), ["event x 1 soon"], "its time went by");
    }

    #[test]
    fn headphones_that_came_during_a_game_are_not_told_later() {
        let mut l = Line::default();
        l.say(Note::new(Kind::Device, format!("{PLUG}x"), "x"), T);
        assert_eq!(with(&mut l, T + LATE_MS + 1, false, true), Do::Nothing);
        assert!(l.idle() && l.take_missed().is_empty());
        assert_ne!(device_icon("MX Keys Keyboard"), device_icon("WH-1000XM5"));
    }

    #[test]
    fn a_kind_that_is_off_is_not_said() {
        let mut l = Line::default();
        l.say(Note::new(Kind::Phone, "p", "p"), T);
        assert_eq!(at(&mut l, T), Do::Nothing);
        assert!(Kind::ALL.iter().all(|k| Kind::from_name(k.name()) == Some(*k)));
        assert_eq!(Kind::from_name("file"), None);
    }

    #[test]
    fn a_note_with_its_own_time_is_not_cut_short_but_a_click_ends_it() {
        let mut l = Line::default();
        l.say(Note { secs: Some(120.0), ..note("start") }, T);
        l.say(note("b"), T);
        at(&mut l, T);
        assert_eq!(at(&mut l, T + 100_000), Do::Nothing);
        assert_eq!(l.clicked(T + 100_000), Some(Open::Nothing));
        assert_eq!(shown(at(&mut l, T + 100_000)), "b");
    }
}
