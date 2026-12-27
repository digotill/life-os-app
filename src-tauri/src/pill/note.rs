//! What Life OS says on the pill: one note shows, the others wait their turn. No window code here, and the time comes
//! in from outside (Unix milliseconds), so every rule has a test. The user's open choices are the values just below.

use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::path::PathBuf;

/// How long before its start an event or a to-do is said, and how long that stays.
pub const AHEAD_MS: u64 = 10 * 60_000;
pub const AHEAD_SECS: f32 = 8.0;
/// At the start it is said again and stays until a click, this long at most.
pub const START_SECS: f32 = 120.0;
/// What starts now also shows in a game, a full-screen film and a focus session.
pub const START_PASSES: bool = true;

/// A note that names no time of its own, and the same one when another waits behind it.
const SECS: f32 = 5.0;
const SHORT_SECS: f32 = 2.5;
/// A note that was covered comes back for the time it had left, never less than this.
const BACK_MS: u64 = 2000;
/// A note that could not show for this long is only counted.
const LATE_MS: u64 = 5 * 60_000;
/// The topic of the running focus timer: while it is planned, news waits for its end.
pub const FOCUS: &str = "focus";
/// The line that counts the late ones.
pub const MISSED: &str = "missed";
/// Headphones that came or went: not worth telling later.
pub const PLUG: &str = "device ";

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind { Event, Todo, Birthday, Timer, Saved, Jarvis, Phone, Script, Device }

impl Kind {
    pub const ALL: [Kind; 9] = [Kind::Event, Kind::Todo, Kind::Birthday, Kind::Timer, Kind::Saved, Kind::Jarvis, Kind::Phone, Kind::Script, Kind::Device];

    /// Its name in settings.json and in what the window sends.
    pub fn name(self) -> &'static str {
        match self {
            Kind::Event => "event", Kind::Todo => "todo", Kind::Birthday => "birthday", Kind::Timer => "timer", Kind::Saved => "saved",
            Kind::Jarvis => "jarvis", Kind::Phone => "phone", Kind::Script => "script", Kind::Device => "device",
        }
    }

    pub fn from_name(s: &str) -> Option<Kind> { Kind::ALL.into_iter().find(|k| k.name() == s) }

    /// Its picture in Segoe Fluent Icons.
    pub fn icon(self) -> &'static str {
        match self {
            Kind::Event => "\u{E787}", Kind::Todo => "\u{E73A}", Kind::Birthday => "\u{EB51}", Kind::Timer => "\u{E916}", Kind::Saved => "\u{E73E}",
            Kind::Jarvis => "\u{E8BD}", Kind::Phone => "\u{E8EA}", Kind::Script => "\u{E756}", Kind::Device => "\u{E7F6}",
        }
    }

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
    /// How long it stays, when that is not the usual time.
    pub secs: Option<f32>,
    /// The answer to a key press: it shows at once, also in a game.
    pub answer: bool,
    /// Shows in a game too, but waits its turn.
    pub passes: bool,
    /// The window that planned it. The note goes when that window has closed.
    pub from: Option<u32>,
}

impl Note {
    pub fn new(kind: Kind, topic: impl Into<String>, title: impl Into<String>) -> Note {
        Note { kind, topic: topic.into(), icon: kind.icon(), title: title.into(), line: String::new(), open: Open::Nothing, at: None, secs: None, answer: false, passes: false, from: None }
    }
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
    pub quiet: bool,
    /// The kind's switch in Settings.
    pub on: &'a dyn Fn(Kind) -> bool,
    /// The window with this process number is still open.
    pub alive: &'a dyn Fn(u32) -> bool,
}

#[derive(Default)]
pub struct Line {
    showing: Option<Showing>,
    waiting: VecDeque<Waiting>,
    planned: Vec<Note>,
    missed: Vec<Note>,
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

    pub fn idle(&self) -> bool { self.showing.is_none() && self.waiting.is_empty() && self.planned.is_empty() }

    /// The notes that never showed, once each, for the bell's number.
    pub fn take_missed(&mut self) -> Vec<Note> { std::mem::take(&mut self.missed) }

    pub fn step(&mut self, w: &World) -> Do {
        let now = w.now;
        self.planned.retain(|p| p.from.is_none_or(w.alive));
        while let Some(i) = self.planned.iter().position(|p| p.at.is_some_and(|at| at <= now)) {
            let n = self.planned.swap_remove(i);
            // The computer slept over it: it counts from when it should have been said.
            self.waiting.push_back(Waiting { since: n.at.unwrap_or(now), note: n, left: None });
        }
        // A focus session holds the news and he sits there: that time does not make it late. "In 10 minutes" would be wrong after it.
        let focus = self.planned.iter().any(|p| p.topic == FOCUS);
        if focus { for x in self.waiting.iter_mut().filter(|x| !x.note.topic.ends_with(" soon")) { x.since = now; } }
        // The line that counts the late ones belongs to no switch.
        self.waiting.retain(|x| x.note.topic == MISSED || (w.on)(x.note.kind));
        let mut late = 0;
        self.waiting.retain(|x| {
            let gone = now.saturating_sub(x.since) > LATE_MS && x.note.topic != MISSED;
            // One that was covered has been seen: it is not counted.
            if gone && x.left.is_none() && !x.note.topic.starts_with(PLUG) { late += 1; self.missed.push(x.note.clone()); }
            !gone
        });
        if late > 0 { self.count(late, now); }

        if w.covered {
            // Dictation or the volume took the pill: this one waits in front for the time it has left.
            let Some(s) = self.showing.take() else { return Do::Nothing };
            if s.until > now { self.waiting.push_front(Waiting { left: Some(s.until - now), note: s.note, since: now }); }
            return Do::Hide;
        }
        let quiet = w.quiet || focus;
        let next = self.waiting.iter().position(|x| !quiet || x.note.answer || x.note.passes);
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

    /// One line for everything that came too late.
    fn count(&mut self, late: usize, now: u64) {
        let before = self.waiting.iter().position(|w| w.note.topic == MISSED).and_then(|i| self.waiting.remove(i));
        let n = late + before.and_then(|w| w.note.title.split(' ').next()?.parse().ok()).unwrap_or(0);
        let title = if n == 1 { "1 thing while you were away".into() } else { format!("{n} things while you were away") };
        // It has a time left, so it comes without the sound and off the bell's list.
        self.waiting.push_back(Waiting { note: Note { open: Open::Page("bell".into()), icon: "\u{EA8F}", ..Note::new(Kind::Script, MISSED, title) }, since: now, left: Some((SECS * 1000.0) as u64) });
    }

    /// How long the pill can sleep, in milliseconds. None: until something is said.
    pub fn sleep(&self, now: u64) -> Option<u64> {
        let show = self.showing.as_ref().map(|s| s.until.saturating_sub(now));
        // Something waits for the game or the film to end.
        let wait = (!self.waiting.is_empty()).then_some(2000);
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
        l.step(&World { now, covered, quiet, on: &|k| k != Kind::Phone, alive: &|pid| pid == 1 })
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
        l.say(Note { secs: Some(START_SECS), ..note("starts now") }, T + 20_000);
        assert_eq!(shown(at(&mut l, T + 20_000)), "starts now");
        assert_eq!(with(&mut l, T + 30_000, true, false), Do::Hide);
        assert_eq!(at(&mut l, T + 30_001 + LATE_MS), Do::Nothing);
        assert!(l.idle() && l.take_missed().is_empty());
    }

    #[test]
    fn news_waits_for_a_game_and_what_starts_now_does_not() {
        let mut l = Line::default();
        l.say(note("a"), T);
        assert_eq!(with(&mut l, T, false, true), Do::Nothing);
        assert!(l.sleep(T).is_some(), "it looks again by itself");
        l.say(Note { passes: true, ..note("now") }, T);
        assert_eq!(shown(with(&mut l, T, false, true)), "now");
        assert_eq!(shown(with(&mut l, T + 5000, false, true)), "hide");
        assert_eq!(shown(at(&mut l, T + 60_000)), "a");
    }

    #[test]
    fn late_ones_become_one_line_and_are_kept_for_the_bell() {
        let mut l = Line::default();
        for t in ["a", "b"] { l.say(note(t), T); }
        with(&mut l, T + LATE_MS + 1, false, true);
        l.say(note("c"), T + LATE_MS);
        with(&mut l, T + 2 * LATE_MS + 2, false, true);
        assert_eq!(l.take_missed().len(), 3);
        assert_eq!(shown(at(&mut l, T + 3 * LATE_MS)), "3 things while you were away");
        assert!(l.take_missed().is_empty());
        // Scripts are off and the screen is locked when it is counted: the line still comes.
        let mut l = Line::default();
        let step = |l: &mut Line, now, covered| l.step(&World { now, covered, quiet: false, on: &|k| k != Kind::Script, alive: &|_| true });
        l.say(note("a"), T);
        assert_eq!(step(&mut l, T + LATE_MS + 1, true), Do::Nothing);
        assert_eq!(step(&mut l, T + LATE_MS + 2, true), Do::Nothing);
        assert_eq!(shown(step(&mut l, T + LATE_MS + 3, false)), "1 thing while you were away");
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
        // The laptop slept over the start: it is counted, not said late.
        l.say(plan("asleep", 1), T);
        assert_eq!(shown(at(&mut l, T + 60_000 + LATE_MS + 1)), "1 thing while you were away");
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
        l.say(note("event x 1 soon"), T);
        for m in 0..25 { assert_eq!(at(&mut l, T + m * 60_000), Do::Nothing); }
        assert_eq!(shown(at(&mut l, end)), "birthday");
        assert_eq!(l.take_missed().iter().map(|n| n.topic.as_str()).collect::<Vec<_>>(), ["event x 1 soon"], "its time went by");
    }

    #[test]
    fn headphones_that_came_during_a_game_are_not_told_later() {
        let mut l = Line::default();
        l.say(Note::new(Kind::Device, format!("{PLUG}x"), "x"), T);
        assert_eq!(with(&mut l, T + LATE_MS + 1, false, true), Do::Nothing);
        assert!(l.idle() && l.take_missed().is_empty());
        assert_ne!(device_icon("MX Keys Keyboard"), device_icon("WH-1000XM4"));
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
        l.say(Note { secs: Some(START_SECS), ..note("start") }, T);
        l.say(note("b"), T);
        at(&mut l, T);
        assert_eq!(at(&mut l, T + 100_000), Do::Nothing);
        assert_eq!(l.clicked(T + 100_000), Some(Open::Nothing));
        assert_eq!(shown(at(&mut l, T + 100_000)), "b");
    }
}
