//! What this computer knows about its own videos, in `%LOCALAPPDATA%\LifeOSDesktop\youtube\list.json`: what waits, what is here
//! and why, and when each channel was looked at. It is never in OneDrive: every computer has its own. This file has the
//! choices: which videos come by themselves, which one is next, and what stops them. No Windows and no clock in here.

use super::logic::{Kind, Mark, Source, Video};
use crate::youtube::{self, Fault};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

/// Who asked for a video. A later one is stronger: a channel's video that is also in a playlist, or that the user asked for, is never removed by itself.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
#[serde(rename_all = "lowercase")]
pub enum By { Channel, Playlist, #[default] Hand }

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum State { Wait, Here, Failed, /** it was here, or the user does not want it: it never comes by itself again */ #[default] Gone }

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Own {
    /// The channel or playlist it came for.
    pub of: String,
    pub by: By,
    pub state: State,
    pub tries: u8,
    /// Not before this time.
    pub again: i64,
    /// Why it did not come.
    pub why: String,
    /// When this computer first saw the tick for watched, 0 without one.
    pub watched: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Seen {
    /// The newest video when this computer first looked. What is older is not new.
    pub since: String,
    pub checked: i64,
    /// Not before this time.
    pub again: i64,
    /// Failed checks in a row, and what the last one said.
    pub fails: u32,
    pub why: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Book {
    /// The switch "Download new videos here". None until the first channel comes.
    pub here: Option<bool>,
    pub sources: BTreeMap<String, Seen>,
    pub videos: BTreeMap<String, Own>,
    /// Nothing comes by itself until then, and why.
    pub rest: i64,
    pub rest_why: String,
    /// Pasted links that wait, by the ids of their videos. They go into `02_Files\Media\YouTube` under their titles.
    pub links: Vec<String>,
    pub failed: Vec<(String, String)>,
    pub done: Vec<(String, String)>,
    /// the user pressed "Check now".
    pub asked: bool,
    /// When the yt-dlp of the last round was made, 0 for none.
    pub tool: u64,
}

pub const HOUR: i64 = 3600;
/// After "confirm you're not a bot".
pub const REST: i64 = 6 * HOUR;

/// The next thing to download.
#[derive(Debug, Clone, PartialEq)]
pub enum Job { /** a pasted link */ Link(String), Own(String, By) }
impl Job {
    pub fn id(&self) -> &str { match self { Job::Link(i) | Job::Own(i, _) => i } }
    /// the user pressed a button for it, so nothing stops it.
    pub fn by_hand(&self) -> bool { !matches!(self, Job::Own(_, By::Channel | By::Playlist)) }
}

/// A channel is checked every 3 hours, a playlist once a day.
pub fn every(kind: Kind) -> i64 { match kind { Kind::Channel => 3 * HOUR, Kind::Playlist => 24 * HOUR } }

impl Seen {
    /// The time for the next check. A clock that was set back counts as time that passed.
    pub fn due(&self, kind: Kind, now: i64) -> bool {
        let passed = |at: i64, wait: i64| now >= at + wait || now < at - 60;
        if self.again > 0 { now >= self.again || self.again > now + 24 * HOUR } else { passed(self.checked, every(kind)) }
    }
    pub fn went_well(&mut self, now: i64) { *self = Seen { since: std::mem::take(&mut self.since), checked: now, ..Seen::default() }; }
    /// Tries again in 30 minutes. No internet is no fault: it says nothing. YouTube's feed also fails for a moment now
    /// and then, so only the third time in a row is told.
    pub fn went_wrong(&mut self, now: i64, why: &str, offline: bool) {
        self.again = now + HOUR / 2;
        if offline { return; }
        self.fails += 1;
        self.why = if self.fails >= 3 { why.into() } else { String::new() };
    }
}

impl Book {
    /// the user, a playlist or a channel wants this video. What is here stays, and only a stronger wish takes it over.
    pub fn want(&mut self, id: &str, of: &str, by: By) {
        let o = self.videos.entry(id.into()).or_insert_with(|| Own { of: of.into(), by, state: State::Wait, ..Own::default() });
        if by > o.by { o.by = by; o.of = of.into(); }
        if o.state != State::Here && (by == By::Hand || (by == By::Playlist && o.state == State::Failed)) { *o = Own { of: o.of.clone(), by: o.by, state: State::Wait, ..Own::default() }; }
    }

    /// Marks what comes by itself. Of a channel: the newest `first` when this computer first sees it, then each new one. Of a playlist: all.
    pub fn plan(&mut self, s: &Source, list: &[Video], done: &HashSet<String>) {
        if s.kind == Kind::Playlist {
            for v in list.iter().filter(|v| v.mark == Mark::None) { if self.videos.get(&v.id).is_none_or(|o| o.by == By::Channel) { self.want(&v.id, &s.id, By::Playlist); } }
            return;
        }
        let since = self.sources.entry(s.id.clone()).or_default();
        if since.since.is_empty() { since.since = list.first().map_or_else(|| "0".into(), |v| v.at.clone()); }
        let since = since.since.clone();
        let fit = |v: &&Video| matches!(v.mark, Mark::None | Mark::Kept);
        let new = list.iter().filter(fit).filter(|v| v.at > since);
        let first = list.iter().filter(fit).filter(|v| v.at <= since).take(s.first as usize);
        for v in new.chain(first).filter(|v| v.mark == Mark::None && !done.contains(&v.id)) {
            if !self.videos.contains_key(&v.id) { self.want(&v.id, &s.id, By::Channel); }
        }
    }

    /// The user wants all of a playlist, also what failed or was removed before.
    pub fn all(&mut self, id: &str, list: &[Video]) {
        for v in list.iter().filter(|v| v.mark == Mark::None) {
            if let Some(o) = self.videos.get_mut(&v.id) && matches!(o.state, State::Failed | State::Gone) { *o = Own { by: o.by.max(By::Playlist), of: id.into(), state: State::Wait, ..Own::default() }; }
            self.want(&v.id, id, By::Playlist);
        }
    }

    /// The file of a video is not in the folder any more. It never comes back by itself, and there may be room again.
    pub fn left(&mut self, id: &str) {
        if let Some(o) = self.videos.get_mut(id) { o.state = State::Gone; o.watched = 0; }
        if self.rest_why.starts_with(super::clean::NO_ROOM) { self.rest = 0; self.rest_why.clear(); }
    }

    /// There is another yt-dlp than before, so what an old one could not get comes after all. What the user pressed for says so and has its button.
    pub fn new_tool(&mut self, made: u64) {
        if made == 0 || made == self.tool { return; }
        self.tool = made;
        for o in self.videos.values_mut().filter(|o| o.state == State::Failed && o.by != By::Hand && [youtube::OLD, youtube::MISSING].contains(&o.why.as_str())) { *o = Own { of: std::mem::take(&mut o.of), by: o.by, state: State::Wait, ..Own::default() }; }
        if self.rest_why == youtube::OLD { self.rest = 0; self.rest_why.clear(); }
    }

    /// False while the clock is before the last check. A check goes over a safe line, and that needs a clock that is right.
    pub fn clock_ok(&self, now: i64) -> bool { self.sources.values().all(|s| now >= s.checked - 60) }

    /// Forgets what waits by itself, of one channel or playlist or of all. What comes by hand goes on.
    pub fn stop(&mut self, of: Option<&str>) { self.videos.retain(|_, o| o.state != State::Wait || o.by == By::Hand || of.is_some_and(|i| o.of != i)); }

    /// Links first, then what the user pressed Download for. With `auto` also the newest video of a channel with room, then a playlist in its order.
    pub fn next(&self, lists: &[(Source, Vec<Video>)], done: &HashSet<String>, now: i64, auto: bool) -> Option<Job> {
        if let Some(id) = self.links.first() { return Some(Job::Link(id.clone())); }
        // A time more than a day ahead comes from a clock that was set back.
        let ready = |o: &Own| o.state == State::Wait && (now >= o.again || o.again > now + 24 * HOUR);
        if let Some((id, _)) = self.videos.iter().find(|(_, o)| o.by == By::Hand && ready(o)) { return Some(Job::Own(id.clone(), By::Hand)); }
        if !auto { return None; }
        let of = |s: &Source, by: By| { let s = s.id.clone(); move |v: &&Video| self.videos.get(&v.id).is_some_and(|o| o.by == by && o.of == s && ready(o)) };
        let newest = lists.iter().filter(|(s, _)| s.kind == Kind::Channel && self.waiting(&s.id, done) < s.most as usize).filter_map(|(s, l)| l.iter().find(of(s, By::Channel))).max_by(|a, b| a.at.cmp(&b.at));
        if let Some(v) = newest { return Some(Job::Own(v.id.clone(), By::Channel)); }
        lists.iter().filter(|(s, _)| s.kind == Kind::Playlist).find_map(|(s, l)| l.iter().find(of(s, By::Playlist))).map(|v| Job::Own(v.id.clone(), By::Playlist))
    }

    /// True as long as this job is still wanted. "Cancel", "Stop" and the switch only change the list.
    pub fn wants(&self, job: &Job) -> bool {
        match job { Job::Link(id) => self.links.contains(id), Job::Own(id, _) => self.videos.get(id).is_some_and(|o| o.state == State::Wait) }
    }

    pub fn rest_after_bot(&mut self, now: i64) { self.rest = now + REST; self.rest_why = "YouTube asked this computer for a rest.".into(); }

    /// What happens after a download that did not work.
    pub fn failed_with(&mut self, job: &Job, what: Fault, why: &str, now: i64) {
        // YouTube says it to the whole computer, not about this one video.
        match what {
            Fault::Bot => self.rest_after_bot(now),
            Fault::Old | Fault::Full => { self.rest = now + HOUR; self.rest_why = why.into(); }
            _ => {}
        }
        let id = match job {
            Job::Link(id) => { self.links.retain(|l| l != id); self.failed.push((id.clone(), why.into())); return; }
            Job::Own(id, _) => id,
        };
        let Some(o) = self.videos.get_mut(id) else { return };
        let mut later = |wait: i64, most: u8| { o.again = now + wait; o.tries += u8::from(most > 0); if most > 0 && o.tries >= most { o.state = State::Failed; } };
        match what {
            Fault::Offline => later(HOUR / 2, 0),
            Fault::Bot | Fault::Full => later(0, 0),
            Fault::Live => later(3 * HOUR, 8),
            Fault::Old => later(HOUR, 3),
            Fault::Other => later(HOUR / 2, 3),
            Fault::Closed => o.state = State::Failed,
        }
        // The user waits for this one, so it says at once what is wrong.
        if job.by_hand() { o.state = State::Failed; }
        if o.state == State::Failed { o.why = why.into(); o.again = 0; }
    }

    /// The channel's own videos that are here and not watched yet.
    pub fn waiting(&self, id: &str, done: &HashSet<String>) -> usize {
        self.videos.iter().filter(|(v, o)| o.of == id && o.by == By::Channel && o.state == State::Here && !done.contains(*v)).count()
    }
}

// ---- What stops the work that nobody asked for ----

/// This computer, right now.
#[derive(Deserialize, Debug, Clone, Default)]
#[serde(default)]
pub struct Now { pub battery: bool, /** the name of a game that runs */ pub game: Option<String>, pub full: bool, pub metered: bool }

/// Why nothing happens by itself now. None when it may.
pub fn stopped(n: &Now) -> Option<String> {
    if n.battery { Some("Waits for the charger.".into()) }
    else if let Some(g) = &n.game { Some(format!("Waits until the game is closed: {g}.")) }
    else if n.full { Some("Waits while something fills the screen.".into()) }
    else if n.metered { Some("Waits for a connection without a data limit.".into()) }
    else { None }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::logic::{FIRST, MOST};

    pub fn v(id: &str, at: &str, mark: Mark) -> Video { Video { id: id.into(), title: id.into(), at: at.into(), secs: 60, mark } }
    pub fn chan(first: u32, most: u32) -> Source { Source { id: "UCaBcDeFgHiJkLmNoPqRsTuV".into(), kind: Kind::Channel, name: "Night".into(), first, most } }
    fn waits(b: &Book) -> Vec<&str> { b.videos.iter().filter(|(_, o)| o.state == State::Wait).map(|(i, _)| i.as_str()).collect() }

    #[test]
    fn the_newest_three_come_at_first_and_then_each_new_one() {
        let (mut b, s, none) = (Book::default(), chan(FIRST, MOST), HashSet::new());
        let mut list = vec![v("f", "2026-12-16 10:00", Mark::Short), v("e", "2026-12-15 10:00", Mark::None), v("d", "2026-12-14 10:00", Mark::None), v("c", "2026-12-13 10:00", Mark::Long), v("b", "2026-12-12 10:00", Mark::None), v("a", "2026-12-11 10:00", Mark::None)];
        b.plan(&s, &list, &none);
        assert_eq!(waits(&b), ["b", "d", "e"], "a Short and a video of more than 3 hours do not count");
        b.plan(&s, &list, &none);
        assert_eq!(waits(&b).len(), 3, "the same feed again brings nothing");
        list.insert(0, v("g", "2026-12-17 10:00", Mark::None));
        list.insert(0, v("h", "2026-12-18 10:00", Mark::Live));
        list.push(v("0", "2026-12-01 10:00", Mark::None)); // an old one that came back into the feed
        b.plan(&s, &list, &none);
        assert_eq!(waits(&b), ["b", "d", "e", "g"]);
        // Gone is gone, and one that was watched on the other computer does not come.
        b.videos.get_mut("g").unwrap().state = State::Gone;
        list.insert(0, v("i", "2026-12-19 10:00", Mark::None));
        b.plan(&s, &list, &HashSet::from(["i".to_string()]));
        assert_eq!(waits(&b), ["b", "d", "e"]);
        // The number of a channel is its own setting.
        b.plan(&chan(4, MOST), &list, &HashSet::from(["i".to_string()]));
        assert_eq!(waits(&b), ["a", "b", "d", "e"]);
        let mut none_first = Book::default();
        none_first.plan(&chan(0, MOST), &list, &none);
        assert!(waits(&none_first).is_empty());
        // A channel with no videos yet: its first one is new.
        let mut empty = Book::default();
        empty.plan(&s, &[], &none);
        empty.plan(&s, &[v("a", "2026-12-11 10:00", Mark::None)], &none);
        assert_eq!(waits(&empty), ["a"]);
    }

    fn list(id: &str, of: &str) -> Source { Source { id: of.into(), kind: if id == "p" { Kind::Playlist } else { Kind::Channel }, name: "N".into(), first: 3, most: 10 } }
    fn own(of: &str, by: By, state: State) -> Own { Own { of: of.into(), by, state, ..Own::default() } }

    #[test]
    fn links_come_first_then_the_newest_of_a_channel_then_the_playlist_in_its_order() {
        let mut b = Book::default();
        let lists = vec![(list("p", "PL1"), vec![v("p2", "", Mark::None), v("p1", "", Mark::None)]), (list("c", "UC1"), vec![v("c2", "2026-12-12 10:00", Mark::None), v("c1", "2026-12-11 10:00", Mark::None)]), (list("c", "UC2"), vec![v("d1", "2026-12-13 10:00", Mark::None)])];
        for (id, of, by) in [("p1", "PL1", By::Playlist), ("p2", "PL1", By::Playlist), ("c1", "UC1", By::Channel), ("c2", "UC1", By::Channel), ("d1", "UC2", By::Channel), ("c0", "UC1", By::Hand)] { b.want(id, of, by); }
        b.links = vec!["l1".into()];
        let none = HashSet::new();
        let mut order = vec![];
        while let Some(j) = b.next(&lists, &none, 100, true) {
            order.push(j.id().to_string());
            assert!(b.wants(&j));
            match &j { Job::Link(_) => b.links.clear(), Job::Own(i, _) => b.videos.get_mut(i).unwrap().state = State::Here }
            assert!(!b.wants(&j));
        }
        assert_eq!(order, ["l1", "c0", "d1", "c2", "c1", "p2", "p1"]);
        // On battery only what the user pressed.
        for o in b.videos.values_mut() { o.state = State::Wait; }
        assert_eq!(b.next(&lists, &none, 100, false), Some(Job::Own("c0".into(), By::Hand)));
        b.videos.remove("c0");
        assert_eq!(b.next(&lists, &none, 100, false), None);
        b.links.push("l1".into());
        assert_eq!(b.next(&lists, &none, 100, false), Some(Job::Link("l1".into())));
    }

    #[test]
    fn at_most_ten_wait_to_be_watched() {
        let mut b = Book::default();
        let l: Vec<Video> = (10..25).rev().map(|n| v(&format!("v{n}"), &format!("2026-12-{n} 10:00"), Mark::None)).collect();
        for x in &l { b.want(&x.id, "UC1", By::Channel); }
        let lists = vec![(Source { most: MOST, ..list("c", "UC1") }, l)];
        let mut done = HashSet::new();
        for _ in 0..10 { let j = b.next(&lists, &done, 0, true).unwrap(); b.videos.get_mut(j.id()).unwrap().state = State::Here; }
        assert_eq!((b.waiting("UC1", &done), b.next(&lists, &done, 0, true)), (10, None));
        done.insert("v24".into());
        assert_eq!(b.next(&lists, &done, 0, true), Some(Job::Own("v14".into(), By::Channel)), "one was watched, so one more comes");
        // One that the user asked for does not count, and always comes.
        done.clear();
        b.want("v10", "UC1", By::Hand);
        assert_eq!(b.next(&lists, &done, 0, true), Some(Job::Own("v10".into(), By::Hand)));
    }

    #[test]
    fn a_playlist_brings_all_its_videos_once() {
        let s = list("p", "PL1");
        let (mut b, none) = (Book::default(), HashSet::new());
        b.videos.insert("c".into(), own("UC1", By::Channel, State::Here));
        b.videos.insert("g".into(), own("PL1", By::Playlist, State::Failed));
        let l = [v("a", "", Mark::None), v("c", "", Mark::None), v("g", "", Mark::None), v("l", "", Mark::Live), v("x", "", Mark::Long)];
        b.plan(&s, &l, &none);
        b.plan(&s, &l, &none);
        assert_eq!(waits(&b), ["a"]);
        assert_eq!((b.videos["c"].by, b.videos["c"].state), (By::Playlist, State::Here), "it is in a playlist now, so it stays");
        assert_eq!(b.videos["g"].state, State::Failed);
    }

    #[test]
    fn stop_and_download_all() {
        let mut b = Book::default();
        for (id, of, by, state) in [("a", "PL1", By::Playlist, State::Wait), ("b", "PL1", By::Playlist, State::Here), ("c", "PL1", By::Hand, State::Wait), ("d", "UC1", By::Channel, State::Wait), ("e", "PL1", By::Playlist, State::Gone)] { b.videos.insert(id.into(), own(of, by, state)); }
        b.stop(Some("PL1"));
        assert_eq!(b.videos.keys().collect::<Vec<_>>(), ["b", "c", "d", "e"]);
        let l: Vec<Video> = ["a", "b", "c", "e"].map(|i| v(i, "", Mark::None)).into_iter().chain([v("x", "", Mark::Long)]).collect();
        b.all("PL1", &l);
        let is = |i: &str| (b.videos[i].by, b.videos[i].state);
        assert_eq!((is("a"), is("b"), is("e")), ((By::Playlist, State::Wait), (By::Playlist, State::Here), (By::Playlist, State::Wait)));
        assert_eq!(b.videos.get("x"), None, "one of more than 3 hours has its own button");
        b.stop(None);
        assert_eq!(b.videos.keys().collect::<Vec<_>>(), ["b", "c"], "what he pressed Download for goes on");
    }

    #[test]
    fn a_fault_waits_as_long_as_it_helps() {
        let t = 1_000_000;
        let run = |by: By, what: Fault, times: usize| {
            let mut b = Book::default();
            b.want("a", "UC1", by);
            for _ in 0..times { b.failed_with(&Job::Own("a".into(), by), what, "Why", t); }
            (b.videos["a"].state, b.videos["a"].again, b.rest)
        };
        assert_eq!(run(By::Channel, Fault::Offline, 9), (State::Wait, t + 1800, 0), "no internet is no try");
        assert_eq!(run(By::Channel, Fault::Bot, 1), (State::Wait, t, t + 6 * HOUR));
        assert_eq!(run(By::Channel, Fault::Live, 1), (State::Wait, t + 3 * HOUR, 0));
        assert_eq!(run(By::Channel, Fault::Live, 8).0, State::Failed);
        assert_eq!(run(By::Channel, Fault::Old, 1), (State::Wait, t + HOUR, t + HOUR));
        assert_eq!(run(By::Channel, Fault::Other, 2), (State::Wait, t + 1800, 0));
        assert_eq!(run(By::Channel, Fault::Other, 3), (State::Failed, 0, 0));
        assert_eq!(run(By::Playlist, Fault::Closed, 1).0, State::Failed);
        assert_eq!(run(By::Hand, Fault::Offline, 1).0, State::Failed, "Demo waits for it, so it says so");
        let mut b = Book { links: vec!["a".into(), "b".into()], ..Book::default() };
        b.failed_with(&Job::Link("a".into()), Fault::Bot, "Why", t);
        assert_eq!((b.links.len(), &b.failed[..], b.rest), (1, &[("a".to_string(), "Why".to_string())][..], t + REST));
    }

    #[test]
    fn a_new_yt_dlp_brings_what_the_old_one_could_not_get() {
        let failed = |by, why: &str| Own { why: why.into(), tries: 3, ..own("UC1", by, State::Failed) };
        let mut b = Book { rest: 9, rest_why: youtube::OLD.into(), tool: 1, ..Book::default() };
        for (id, o) in [("old", failed(By::Channel, youtube::OLD)), ("none", failed(By::Playlist, youtube::MISSING)), ("hand", failed(By::Hand, youtube::OLD)), ("private", failed(By::Channel, "This video is private."))] { b.videos.insert(id.into(), o); }
        let was = b.clone();
        for same in [0, 1] { b.new_tool(same); assert_eq!(b, was); }
        b.new_tool(2);
        assert_eq!(waits(&b), ["none", "old"]);
        assert_eq!((b.videos["old"].tries, b.videos["old"].of.as_str(), b.rest, b.tool), (0, "UC1", 0, 2));
    }

    #[test]
    fn nothing_is_counted_while_the_clock_is_before_the_last_check() {
        let mut b = Book::default();
        assert!(b.clock_ok(5));
        b.sources.entry("UC1".into()).or_default().went_well(1_766_400_000);
        assert_eq!([1_600_000_000, 1_766_399_990, 1_766_500_000].map(|t| b.clock_ok(t)), [false, true, true]);
    }

    #[test]
    fn a_stronger_wish_takes_a_video_over_and_a_weaker_one_does_not() {
        let mut b = Book::default();
        b.want("a", "UC1", By::Channel);
        b.videos.get_mut("a").unwrap().state = State::Here;
        b.want("a", "PL1", By::Playlist);
        assert_eq!((b.videos["a"].by, b.videos["a"].of.as_str(), b.videos["a"].state), (By::Playlist, "PL1", State::Here));
        b.want("a", "UC1", By::Channel);
        assert_eq!(b.videos["a"].by, By::Playlist);
        b.videos.get_mut("a").unwrap().state = State::Gone;
        b.want("a", "PL1", By::Playlist);
        assert_eq!(b.videos["a"].state, State::Gone, "what Demo removed does not come back by itself");
        b.want("a", "UC1", By::Hand);
        assert_eq!((b.videos["a"].by, b.videos["a"].state), (By::Hand, State::Wait));
    }

    #[test]
    fn a_channel_is_looked_at_every_three_hours_and_half_an_hour_after_a_fault() {
        let mut s = Seen::default();
        let t = 1_766_400_000;
        assert!(s.due(Kind::Channel, t), "never looked at");
        s.since = "2026-12-20 10:00".into();
        s.went_well(t);
        assert_eq!((s.due(Kind::Channel, t + 3 * HOUR - 1), s.due(Kind::Channel, t + 3 * HOUR), s.due(Kind::Playlist, t + 23 * HOUR), s.due(Kind::Playlist, t + 24 * HOUR)), (false, true, false, true));
        assert!(s.due(Kind::Channel, t - HOUR), "the clock was set back");
        for _ in 0..9 { s.went_wrong(t, "x", true); }
        assert_eq!((s.why.as_str(), s.due(Kind::Channel, t + 1799), s.due(Kind::Channel, t + 1800)), ("", false, true), "no internet says nothing");
        s.went_wrong(t, "Not there", false);
        s.went_wrong(t, "Not there", false);
        assert_eq!(s.why, "");
        s.went_wrong(t, "Not there", false);
        assert_eq!(s.why, "Not there");
        s.went_well(t);
        assert_eq!((s.why.as_str(), s.fails, s.since.as_str()), ("", 0, "2026-12-20 10:00"));
    }

    #[test]
    fn nothing_comes_by_itself_on_battery_in_a_game_or_on_a_metered_line() {
        let ok = Now::default();
        assert_eq!(stopped(&ok), None);
        assert!(stopped(&Now { battery: true, ..ok.clone() }).unwrap().contains("charger"));
        assert!(stopped(&Now { game: Some("Kart Night".into()), ..ok.clone() }).unwrap().contains("Kart Night"));
        assert!(stopped(&Now { full: true, ..ok.clone() }).unwrap().contains("screen"));
        assert!(stopped(&Now { metered: true, ..ok }).unwrap().contains("data limit"));
    }

    #[test]
    fn an_old_or_empty_list_still_opens() {
        let b: Book = serde_json::from_str(r#"{"videos":{"a":{"state":"here"}},"later":1}"#).unwrap();
        assert_eq!((b.videos["a"].state, b.videos["a"].by), (State::Here, By::Hand), "without a word who asked, it is Demo's and stays");
        assert_eq!(serde_json::from_str::<Book>("{}").unwrap(), Book::default());
    }
}
