//! What comes up by itself, large in the middle, and nothing else does: an event or a to-do with a time
//! 15 minutes before it, birthdays at 9, the Sunday reset at 10 and 18, self-care that is due at 17, habits still open at 21, and that all
//! photos are scanned (scanner.rs). The evening page asks at the time chosen on it. All the rest waits in the bell. What is done meanwhile is not said.
//! The background process looks once a minute and hands the pill (pill/note.rs) notes with their time, so they come on the second.
//! The calendar is his own file, so it is read each time. Until it is copied out of Google (calendar/copy.rs), Google is asked
//! every 15 minutes, past the pages' saved copy. Signed out or offline it keeps what it had.

use crate::pill::{self, note::{AHEAD_MS, AHEAD_SECS}, Kind, Note, Open};
use chrono::{DateTime, Duration, Local, NaiveDate, NaiveDateTime, NaiveTime, TimeZone};
use crate::plan::Item;
use std::{collections::HashMap, path::Path};

/// Google is asked this often; what starts within the hour is planned.
const ASK_MS: i64 = 15 * 60_000;
/// And again this soon after no answer: a computer that just woke up is not online yet.
const AGAIN_MS: i64 = 2 * 60_000;
const WITHIN_MS: i64 = 60 * 60_000;
/// A way of up to four hours is told in time.
const FAR_MS: i64 = 6 * 60 * 60_000;
/// So far back the calendar is read.
const LATE_MS: i64 = 5 * 60_000;
const MORNING: (u32, u32) = (9, 0);
/// A birthday is said until the evening, for a computer that starts late.
const EVENING: u32 = 21;

/// Something with a start, from the calendar or from todo.md.
#[derive(Clone, Debug, PartialEq)]
struct Timed { kind: Kind, id: String, title: String, start: DateTime<Local> }

fn clock(s: &str) -> Option<NaiveTime> {
    let (h, m) = s.split_once(':')?;
    if !(1..=2).contains(&h.len()) || m.len() != 2 || !(h.to_string() + m).chars().all(|c| c.is_ascii_digit()) { return None; }
    NaiveTime::from_hms_opt(h.parse().ok()?, m.parse().ok()?, 0)
}

/// "Call mum 15:00" is "Call mum" at 15:00, and so are "Call mum 15:00-15:45", a to-do pulled into the calendar, and
/// "Call mum 15:00 - 15:45", typed by hand. Only a clock time as the last word counts. As `clock` in plan-logic.ts.
pub(crate) fn time_at_end(text: &str) -> Option<(&str, NaiveTime)> {
    let last = |t: &'_ str| -> Option<(usize, NaiveTime)> {
        let t = t.trim_end();
        let (what, w) = t.rsplit_once(char::is_whitespace)?;
        (!what.trim().is_empty()).then_some((what.len(), clock(w)?))
    };
    let whole = text.trim_end();
    let from = whole.rsplit_once(['-', '–']).filter(|(_, end)| clock(end.trim()).is_some()).and_then(|(start, _)| last(start));
    let (len, at) = from.or_else(|| last(whole))?;
    Some((whole[..len].trim(), at))
}

/// The clock time on this day here. One in the hour that summer time skips is an hour later, as in the calendar.
fn local(day: NaiveDate, at: NaiveTime) -> Option<DateTime<Local>> {
    let t = NaiveDateTime::new(day, at);
    [t, t + Duration::hours(1)].iter().find_map(|t| Local.from_local_datetime(t).earliest())
}

/// Today's open to-dos and steps that end in a time.
fn todos(items: &[Item], day: NaiveDate) -> Vec<Timed> {
    let today = day.format("%Y-%m-%d").to_string();
    items.iter().filter(|i| !i.done && i.date.as_deref() == Some(&today)).filter_map(|i| {
        let (what, at) = time_at_end(&i.text)?;
        Some(Timed { kind: Kind::Todo, id: format!("todo {what}"), title: what.into(), start: local(day, at)? })
    }).collect()
}

/// The tasks of projects, which stand beside the to-dos on the page. A file that cannot be read now stops it.
fn steps(dir: &Path) -> Result<Vec<Item>, String> {
    let mut out = vec![];
    for folder in ["projects", "work"] {
        for p in crate::projects::read_in(dir, folder, false)? {
            if p.fields.get("details").is_some_and(|d| d == crate::plan::UNREAD) { return Err(crate::plan::UNREAD.into()); }
            out.extend(p.items);
        }
    }
    Ok(out)
}

/// What the files said last. A file that OneDrive holds for a moment is no empty list: what stood in it stays, so nothing is
/// taken back, and the other files still count.
#[derive(Default)]
struct Files { todo: Vec<Item>, steps: Vec<Item>, people: String }

impl Files {
    fn look(&mut self, dir: &Path) {
        if let Ok(t) = crate::notes::read(&dir.join("todo.md")) { self.todo = crate::plan::parse_items(&t, true); }
        if let Ok(s) = steps(dir) { self.steps = s; }
        if let Ok(p) = crate::notes::read(&dir.join("people.md")) { self.people = p; }
    }
}

/// The born date falls on this day; 29 February on the 28th in other years.
fn birthday(born: &str, day: NaiveDate) -> bool {
    let md = born.get(born.len().saturating_sub(5)..).unwrap_or_default();
    md == day.format("%m-%d").to_string() || (md == "02-29" && !day.leap_year() && day.format("%m-%d").to_string() == "02-28")
}

/// The people whose birthday it is, as one note at 9 for each.
fn births(people: &str, now: DateTime<Local>) -> Vec<Note> {
    let day = now.date_naive();
    let Some(nine) = NaiveTime::from_hms_opt(MORNING.0, MORNING.1, 0).and_then(|t| local(day, t)) else { return vec![] };
    if chrono::Timelike::hour(&now) >= EVENING { return vec![]; }
    crate::life::parse_people(people).into_iter().filter(|p| birthday(&p.born, day)).map(|p| {
        let mut n = Note::new(Kind::Birthday, format!("birthday {} {day}", p.name), format!("{}'s birthday", p.name));
        (n.line, n.open) = ("today".into(), Open::Page(format!("/calendar/day?day={day}")));
        n.at = (nine > now).then(|| nine.timestamp_millis() as u64);
        n.until = local(day, NaiveTime::from_hms_opt(EVENING, 0, 0).unwrap_or_default()).map(|t| t.timestamp_millis() as u64);
        n
    }).collect()
}

/// What the day still holds, each at its hour. `until`: later than that it is not said any more. One that is done before is taken back by `step`.
fn day_notes(s: &crate::overview::Summary, now: DateTime<Local>) -> Vec<Note> {
    let (day, hour) = (now.date_naive(), chrono::Timelike::hour(&now));
    let one = |id: &str, from: u32, until: u32, title: String, line: String, page: &str| -> Option<Note> {
        if hour >= until { return None; }
        let [at, end] = [from, until].map(|h| NaiveTime::from_hms_opt(h, 0, 0).and_then(|t| local(day, t)));
        let at = at?;
        Some(Note { line, until: end.map(|t| t.timestamp_millis() as u64), open: Open::Page(page.into()), at: (at > now).then(|| at.timestamp_millis() as u64), ..Note::new(Kind::Todo, format!("{id} {day}"), title) })
    };
    let n = |n: usize, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
    let (care, reset, habits) = (s.cleaning_due, s.reset_left.unwrap_or(0), s.habits_left.len());
    let first = s.habits_left.iter().take(3).cloned().collect::<Vec<_>>().join(", ");
    [
        (reset > 0).then(|| one("reset", 10, 17, "Sunday reset".into(), n(reset, "step", "steps"), "/journal/reset")),
        (reset > 0).then(|| one("reset-evening", 18, 22, "Sunday reset".into(), format!("{} left", n(reset, "step", "steps")), "/journal/reset")),
        (care > 0).then(|| one("care", 17, 22, "Self-care".into(), format!("{care} due"), "/wellbeing/self-care")),
        (habits > 0).then(|| one("habits", 21, 23, n(habits, "habit left today", "habits left today"), first, "/overview/habits")),
    ].into_iter().flatten().flatten().collect()
}

/// The evening page, at the time chosen on it: 22:30 until another is. Not on a night it was done already.
fn evening(at: &str, done: Option<i64>, now: DateTime<Local>) -> Option<Note> {
    let (day, ms) = (now.date_naive(), now.timestamp_millis());
    let at = local(day, clock(at)?)?.timestamp_millis();
    if ms >= at + 90 * 60_000 || done.is_some_and(|d| (at - 12 * 60 * 60_000..=ms).contains(&d)) { return None; }
    Some(Note { line: "Say it or type it, then let go".into(), until: Some((at + 90 * 60_000) as u64), open: Open::Page("/plan/dump?evening=1".into()), at: (at > ms).then_some(at as u64),
        ..Note::new(Kind::Todo, format!("evening {day}"), "What is still in your head?") })
}

/// The note of what starts within the hour. In a game and a film it shows too, and it is no use once the thing has begun.
fn notes(t: &Timed, now: DateTime<Local>) -> Option<Note> {
    let (start, ms) = (t.start.timestamp_millis(), now.timestamp_millis());
    if start - ms > WITHIN_MS || start <= ms { return None; }
    let page = if t.kind == Kind::Event { "/" } else { "/plan/todo" };
    let early = start - AHEAD_MS as i64;
    // The clock time: still true when the note has to wait a while.
    Some(Note { line: format!("at {}", t.start.format("%H:%M")), at: (early > ms).then_some(early as u64), until: Some(start as u64), secs: Some(AHEAD_SECS), passes: true, open: Open::Page(page.into()),
        ..Note::new(t.kind, format!("{} {start} soon", t.id), t.title.clone()) })
}

/// The note at the minute he has to leave (places.rs). It stands in the place of the one 15 minutes before, so there is one and not two.
/// The way can get longer while he is on the move: what was said once for this event is not said again.
fn leave(s: &crate::places::Stop, now: DateTime<Local>, said: &[String]) -> Option<Note> {
    let way = s.way.as_ref()?;
    let [start, go] = [&s.start, &way.leave].map(|t| DateTime::parse_from_rfc3339(t).ok().map(|t| t.with_timezone(&Local)));
    let (start, go, ms) = (start?, go?.timestamp_millis(), now.timestamp_millis());
    let topic = format!("event {} {} leave", s.id, start.timestamp_millis());
    if go - ms > WITHIN_MS || start <= now || said.iter().any(|t| t.starts_with(&topic)) { return None; }
    let line = format!("{} at {}, {}{} min to {}", s.title, start.format("%H:%M"), if way.about { "about " } else { "" }, way.mins, s.at);
    Some(Note { line, at: (go > ms).then_some(go as u64), until: Some(start.timestamp_millis() as u64), secs: Some(AHEAD_SECS), passes: true, open: Open::Page("/map".into()), ..Note::new(Kind::Event, format!("{topic} {go}"), "Time to leave") })
}

/// What was handed to the pill: the topic, and its time when that was still to come.
type Planned = HashMap<String, Option<u64>>;

/// The new notes to say, and the topics to take back: an event that moved or a to-do that is done.
fn step(want: Vec<Note>, planned: &mut Planned, said: &[String], now: u64) -> (Vec<Note>, Vec<String>) {
    let back: Vec<String> = planned.iter().filter(|(t, at)| at.is_some_and(|at| at > now) && !want.iter().any(|n| n.topic == **t)).map(|(t, _)| t.clone()).collect();
    for t in &back { planned.remove(t); }
    let new: Vec<Note> = want.into_iter().filter(|n| !planned.contains_key(&n.topic) && !said.contains(&n.topic)).collect();
    planned.extend(new.iter().map(|n| (n.topic.clone(), n.at)));
    (new, back)
}

fn events(now: DateTime<Local>) -> Result<Vec<Timed>, String> {
    let (from, to) = (now - Duration::milliseconds(LATE_MS), now + Duration::milliseconds(WITHIN_MS + ASK_MS));
    Ok(crate::calendar::timed(&from.to_rfc3339(), &to.to_rfc3339())?.into_iter().filter_map(|(id, title, start)| {
        // "-Trip" and "*Name" are marks for the calendar's colours, not part of the name.
        let title = title.trim().trim_start_matches(['-', '*']).trim().to_string();
        let title = if title.is_empty() { "An event".into() } else { title };
        Some(Timed { kind: Kind::Event, id: format!("event {id}"), title, start: DateTime::parse_from_rfc3339(&start).ok()?.with_timezone(&Local) })
    }).collect())
}

/// Called once by the background process.
pub fn start() {
    let _ = std::thread::Builder::new().name("remind".into()).spawn(|| {
        let mut asked: Option<i64> = None;
        let mut coming: Vec<Timed> = vec![];
        let mut ways: Vec<crate::places::Stop> = vec![];
        let mut planned = Planned::new();
        let mut day = Local::now().date_naive();
        let mut files = Files::default();
        let mut holds: Option<(i64, crate::overview::Summary)> = None;
        loop {
            let now = Local::now();
            let ms = now.timestamp_millis();
            // The clock, not a timer: a computer that wakes up asks at once.
            // A page that is switched off reminds of nothing, and its calendar is not asked.
            let on = crate::settings::page_on;
            if !on("/calendar") { (asked, coming, ways) = (None, vec![], vec![]); }
            else if crate::calendar::near() || asked.is_none_or(|at| (ms - at).abs() >= ASK_MS) {
                match events(now) { Ok(new) => (asked, coming) = (Some(ms), new), Err(_) => asked = Some(ms - ASK_MS + AGAIN_MS) }
                ways = crate::places::leaving(now, now + Duration::milliseconds(FAR_MS));
            }
            files.look(&crate::notes::root());
            if day != now.date_naive() { (day, planned) = (now.date_naive(), planned.into_iter().filter(|(_, at)| at.is_some_and(|at| at as i64 > ms)).collect()); }
            let own = if on("/plan") { [todos(&files.todo, day), todos(&files.steps, day)].concat() } else { vec![] };
            let said = pill::said::topics();
            let mut want: Vec<Note> = coming.iter().filter(|t| !ways.iter().any(|w| t.id == format!("event {}", w.id))).chain(&own).flat_map(|t| notes(t, now)).collect();
            want.extend(ways.iter().filter_map(|w| leave(w, now, &said)));
            if on("/calendar") { want.extend(births(&files.people, now)); }
            if holds.as_ref().is_none_or(|(at, _)| (ms - at).abs() >= 5 * 60_000) { holds = crate::overview::overview_summary(day.to_string()).ok().map(|s| (ms, s)); }
            if let Some((_, s)) = &holds { want.extend(day_notes(s, now)); }
            if on("/plan") {
                let s = crate::settings::read();
                want.extend(evening(s["evening_at"].as_str().unwrap_or("22:30"), s["evening_done"].as_i64(), now));
            }
            let (new, back) = step(want, &mut planned, &said, ms as u64);
            for topic in back { pill::unsay(topic); }
            for n in new { pill::note(n); }
            std::thread::sleep(std::time::Duration::from_secs(60));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(h: u32, m: u32) -> DateTime<Local> { Local.with_ymd_and_hms(2026, 5, 12, h, m, 0).unwrap() }
    fn event(h: u32, m: u32) -> Timed { Timed { kind: Kind::Event, id: "event x".into(), title: "Dentist".into(), start: at(h, m) } }
    fn ms(t: DateTime<Local>) -> u64 { t.timestamp_millis() as u64 }

    #[test]
    fn the_evening_page_asks_once_at_its_time() {
        let n = evening("22:30", None, at(20, 0)).unwrap();
        assert_eq!((n.at, n.until), (Some(ms(at(22, 30))), Some(ms(at(22, 30)) + 90 * 60_000)));
        assert_eq!(evening("22:30", None, at(22, 45)).unwrap().at, None); // the laptop came on late: now
        let done = |h, m| Some(at(h, m).timestamp_millis());
        assert!(evening("22:30", done(21, 0), at(21, 5)).is_none() && evening("22:30", done(22, 40), at(22, 45)).is_none());
        assert!(evening("22:30", Some(at(22, 40).timestamp_millis() - 24 * 60 * 60_000), at(22, 0)).is_some()); // yesterday's
        assert!(evening("", None, at(22, 30)).is_none() && evening("00:30", None, at(2, 30)).is_none());
    }

    #[test]
    fn a_time_counts_only_as_the_last_word() {
        assert_eq!(time_at_end("Call mum 15:00"), Some(("Call mum", NaiveTime::from_hms_opt(15, 0, 0).unwrap())));
        assert_eq!(time_at_end("Gym 9:05 ").map(|t| t.0), Some("Gym"));
        assert_eq!(time_at_end("Call mum 15:00-15:45"), time_at_end("Call mum 15:00"), "with a length it is said at its start");
        for typed in ["Call mum 15:00 - 15:45", "Call mum 15:00 – 15:45", "Call mum 15:00–15:45"] { assert_eq!(time_at_end(typed), time_at_end("Call mum 15:00"), "{typed}"); }
        assert_eq!(time_at_end("Trip - 9:05").map(|t| t.0), Some("Trip -"), "a dash in the name is no length");
        for none in ["Bus 15:00 to Leeds", "Won 5:3-2", "Bus 15:00-", "15:00", "Score 25:10", "Run 5:3", "Read 1:2:30", "Mix 3:100", "Call mum", ""] { assert_eq!(time_at_end(none), None, "{none}"); }
        let day = at(8, 0).date_naive();
        let t = todos(&crate::plan::parse_items("- [ ] Call mum 15:00 (2026-05-12)\n- [x] Done 16:00 (2026-05-12)\n- [ ] Other day 15:00 (2026-05-13)\n- [ ] No day 15:00\n- [ ] No time (2026-05-12)\n", true), day);
        assert_eq!(t.iter().map(|t| (t.title.as_str(), t.start)).collect::<Vec<_>>(), [("Call mum", at(15, 0))]);
    }

    #[test]
    fn steps_count_too_and_a_file_that_cannot_be_read_takes_nothing_back() {
        let d = std::env::temp_dir().join(format!("life-os-remind-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("projects")).unwrap();
        let put = |f: &str, t: &[u8]| std::fs::write(d.join(f), t).unwrap();
        put("todo.md", b"- [ ] Call mum 15:00 (2026-05-12)\n");
        put("projects/Run.md", b"# Run\n\n## Steps\n\n- [ ] Buy shoes 16:00 (2026-05-12)\n");
        put("projects/Hall.md", b"# Hall\n\n## Steps\n\n- [ ] Paint 17:30 (2026-05-12)\n");
        put("people.md", b"- Sam \xc2\xb7 born 1990-05-12\n");
        let day = at(8, 0).date_naive();
        let mut f = Files::default();
        f.look(&d);
        let names = |f: &Files| [todos(&f.todo, day), todos(&f.steps, day)].concat().into_iter().map(|t| t.title).collect::<Vec<_>>();
        assert_eq!(names(&f), ["Call mum", "Paint", "Buy shoes"]);
        // todo.md is no text now, and people.md has a new line: the first keeps what it had, the second is read.
        put("todo.md", b"\xff\xfe\xff");
        put("people.md", b"- Sam \xc2\xb7 born 1990-05-12\n- Alex \xc2\xb7 born 1991-05-12\n");
        f.look(&d);
        assert_eq!((names(&f).len(), births(&f.people, at(8, 0)).len()), (3, 2));
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn what_the_day_still_holds_comes_at_its_hour_and_not_when_it_is_done() {
        let mut s = crate::overview::Summary { due: 3, cleaning_due: 2, reset_left: Some(5), habits_left: ["Walk", "Read", "Water", "Bed"].map(String::from).into(), journal: 4, ..Default::default() };
        let of = |s: &crate::overview::Summary, t| day_notes(s, t).into_iter().map(|n| (n.title, n.line, n.at)).collect::<Vec<_>>();
        let t = |a: &str, b: &str, at| (a.to_string(), b.to_string(), at);
        assert_eq!(of(&s, at(8, 0)), [t("Sunday reset", "5 steps", Some(ms(at(10, 0)))), t("Sunday reset", "5 steps left", Some(ms(at(18, 0)))), t("Self-care", "2 due", Some(ms(at(17, 0)))), t("4 habits left today", "Walk, Read, Water", Some(ms(at(21, 0))))], "to-dos and the journal only stand in the bell");
        assert_eq!(of(&s, at(18, 30)).iter().map(|n| n.2.is_none()).collect::<Vec<_>>(), [true, true, false], "a computer that starts late says it at once");
        (s.cleaning_due, s.reset_left) = (0, Some(0));
        s.habits_left.clear();
        assert!(of(&s, at(8, 0)).is_empty() && day_notes(&s, at(23, 30)).is_empty());
    }

    #[test]
    fn an_event_is_said_once_fifteen_minutes_before_also_in_a_game() {
        let of = |h, m| notes(&event(15, 0), at(h, m)).map(|n| (n.line, n.at, n.until, n.passes));
        assert_eq!(of(13, 30), None, "more than an hour away");
        assert_eq!(of(14, 30), Some(("at 15:00".into(), Some(ms(at(14, 45))), Some(ms(at(15, 0))), true)));
        assert_eq!(of(14, 56).unwrap().1, None, "written a moment ago");
        assert_eq!(of(15, 0), None, "it has begun");
    }

    #[test]
    fn a_way_is_said_when_he_has_to_leave_and_only_once() {
        let s = crate::places::Stop { id: "x".into(), title: "Maths".into(), start: at(15, 0).to_rfc3339(), end: at(16, 0).to_rfc3339(), all_day: false, at: "Hall".into(), way: Some(crate::places::Way { from: "Home".into(), mins: 35, about: true, leave: at(14, 15).to_rfc3339() }) };
        assert!(leave(&s, at(13, 0), &[]).is_none() && leave(&s, at(15, 0), &[]).is_none());
        let n = leave(&s, at(13, 30), &[]).unwrap();
        assert_eq!((n.title.as_str(), n.line.as_str(), n.at), ("Time to leave", "Maths at 15:00, about 35 min to Hall", Some(ms(at(14, 15)))));
        let mut later = s.clone();
        later.way.as_mut().unwrap().leave = at(14, 5).to_rfc3339();
        assert!(leave(&later, at(14, 20), &[n.topic]).is_none(), "another way now, but it was said");
        assert_eq!(leave(&later, at(14, 20), &[]).unwrap().at, None, "a computer that starts late says it at once");
    }

    #[test]
    fn nothing_is_said_twice_and_a_moved_event_is_taken_back() {
        let of = |h, m, now| notes(&event(h, m), now).into_iter().collect::<Vec<_>>();
        let mut planned = Planned::new();
        let (new, back) = step(of(15, 0, at(14, 30)), &mut planned, &[], ms(at(14, 30)));
        assert_eq!((new.len(), back.len()), (1, 0));
        assert!(step(of(15, 0, at(14, 31)), &mut planned, &[], ms(at(14, 31))).0.is_empty());
        // Moved to 15:20: the old note goes, a new one comes.
        let (new, back) = step(of(15, 20, at(14, 32)), &mut planned, &[], ms(at(14, 32)));
        assert_eq!((new.len(), back.len()), (1, 1));
        // Said already, then it moved away: nothing to take back.
        assert!(step(vec![], &mut planned, &[], ms(at(15, 21))).1.is_empty());
        // After a restart the file remembers it.
        let first = of(15, 0, at(14, 55));
        assert!(step(first.clone(), &mut Planned::new(), &[first[0].topic.clone()], ms(at(14, 55))).0.is_empty());
    }

    #[test]
    fn a_birthday_is_said_at_nine_or_when_the_computer_starts_later() {
        let people = "- Sam · born 1990-05-12\n- Alex · born 05-13\n";
        let n = births(people, at(8, 0));
        assert_eq!(n.iter().map(|n| (n.title.as_str(), n.at)).collect::<Vec<_>>(), [("Sam's birthday", Some(ms(at(9, 0))))]);
        assert_eq!(births(people, at(11, 0))[0].at, None);
        assert!(births(people, at(21, 0)).is_empty());
        let d = |y, m, d| NaiveDate::from_ymd_opt(y, m, d).unwrap();
        // The nights of the clock change in London: every time of a to-do still has its moment.
        for day in [d(2027, 3, 28), d(2026, 10, 25)] { for n in 0..48 { assert!(local(day, NaiveTime::from_hms_opt(n / 2, n % 2 * 30, 0).unwrap()).is_some(), "{day} {n}"); } }
        assert!(birthday("2000-02-29", d(2027, 2, 28)) && !birthday("02-29", d(2028, 2, 28)) && birthday("02-29", d(2028, 2, 29)));
        assert!(!birthday("", d(2027, 1, 1)));
    }
}

/// For fuzz.rs: what this module does with the text of a file.
#[cfg(test)]
pub(crate) fn shake(g: &mut crate::fuzz::Gen, t: &str) {
    let (w, d) = (g.word(), g.day());
    g.run("time_at_end", || { time_at_end(&w); clock(&w); time_at_end(t.lines().next().unwrap_or("")); });
    for at in ["2027-03-28 00:59", "2026-10-25 01:30", "2028-02-29 23:59"] {
        let Some(now) = NaiveDateTime::parse_from_str(at, "%Y-%m-%d %H:%M").ok().and_then(|t| Local.from_local_datetime(&t).earliest()) else { continue };
        g.run("births", || drop(births(t, now)));
        g.run("todos", || drop(todos(&crate::plan::parse_items(t, true), now.date_naive())));
        g.run("birthday", || birthday(&d, now.date_naive()));
    }
}
