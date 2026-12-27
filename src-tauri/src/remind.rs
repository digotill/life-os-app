//! Reminders on the pill: an event or a to-do with a time, 10 minutes before and at its start, and at 9 birthdays and papers.
//! The background process looks once a minute and hands the pill notes with their time, so they come on the second.
//! The calendar is his own file, so it is read each time. Until it is copied out of Google (calendar/copy.rs), Google is asked
//! every 15 minutes, past the pages' saved copy. Signed out or offline it keeps what it had.

use crate::pill::{self, note::{AHEAD_MS, AHEAD_SECS, START_PASSES, START_SECS}, Kind, Note, Open};
use chrono::{DateTime, Duration, Local, NaiveDate, NaiveDateTime, NaiveTime, TimeZone};
use crate::plan::Item;
use std::{collections::HashMap, path::Path};

/// Google is asked this often; what starts within the hour is planned.
const ASK_MS: i64 = 15 * 60_000;
/// And again this soon after no answer: a computer that just woke up is not online yet.
const AGAIN_MS: i64 = 2 * 60_000;
const WITHIN_MS: i64 = 60 * 60_000;
/// What began this long ago is still said when Life OS starts, or when the to-do was just written.
const LATE_MS: i64 = 5 * 60_000;
const MORNING: (u32, u32) = (9, 0);
/// Three calls a day: a note that can wait comes at the next of these hours, as in bell-logic.ts. Events, timers and answers come at once.
const CALLS: [u32; 3] = [MORNING.0, 14, 20];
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

/// The clock time on this day here; None in the hour that summer time skips.
fn local(day: NaiveDate, at: NaiveTime) -> Option<DateTime<Local>> { Local.from_local_datetime(&NaiveDateTime::new(day, at)).earliest() }

/// The next call after now, in ms.
pub fn next_call(now: DateTime<Local>) -> Option<u64> {
    let day = now.date_naive();
    [Some(day), day.succ_opt()].into_iter().flatten()
        .flat_map(|d| CALLS.into_iter().filter_map(move |h| local(d, NaiveTime::from_hms_opt(h, 0, 0)?)))
        .find(|t| *t > now).map(|t| t.timestamp_millis() as u64)
}

/// Today's open to-dos and steps that end in a time.
fn todos(items: &[Item], day: NaiveDate) -> Vec<Timed> {
    let today = day.format("%Y-%m-%d").to_string();
    items.iter().filter(|i| !i.done && i.date.as_deref() == Some(&today)).filter_map(|i| {
        let (what, at) = time_at_end(&i.text)?;
        Some(Timed { kind: Kind::Todo, id: format!("todo {what}"), title: what.into(), start: local(day, at)? })
    }).collect()
}

/// The steps of goals and projects, which stand beside the to-dos on the page. A file that cannot be read now stops it.
fn steps(dir: &Path) -> Result<Vec<Item>, String> {
    let mut out = vec![];
    for g in crate::plan::read_goals_in(dir)? {
        if g.area == crate::plan::UNREAD { return Err(g.area); }
        out.extend(g.steps);
    }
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
struct Files { todo: Vec<Item>, steps: Vec<Item>, people: String, near: Vec<crate::near::Near> }

impl Files {
    fn look(&mut self, dir: &Path) {
        if let Ok(t) = crate::notes::read(&dir.join("todo.md")) { self.todo = crate::plan::parse_items(&t, true); }
        if let Ok(s) = steps(dir) { self.steps = s; }
        if let Ok(p) = crate::notes::read(&dir.join("people.md")) { self.people = p; }
        if let Ok(n) = crate::near::all_in(dir) { self.near = n; }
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
        n
    }).collect()
}

/// A reminder is still said this many days late, for a computer that was off. `said.json` keeps a week, so never twice.
const LATE_DAYS: i64 = 5;

/// Papers: a note at 9 on the day their reminder starts, and one on the day itself.
fn dates(near: &[crate::near::Near], now: DateTime<Local>) -> Vec<Note> {
    let day = now.date_naive();
    let Some(nine) = NaiveTime::from_hms_opt(MORNING.0, MORNING.1, 0).and_then(|t| local(day, t)) else { return vec![] };
    if chrono::Timelike::hour(&now) >= EVENING { return vec![]; }
    near.iter().filter_map(|n| {
        let (date, from) = (crate::home::ymd(&n.date)?, crate::home::ymd(&n.from)?);
        let late = (day - from).num_days();
        let when = if date == day { "today" } else if (0..=LATE_DAYS).contains(&late) && day < date { "soon" } else { return None };
        let on = date.format("%-d %B %Y");
        let mut note = Note::new(Kind::Todo, format!("{} {} {when} {}", n.kind, n.name, n.date), n.name.clone());
        (note.line, note.open) = (if when == "today" { "last day today".into() } else { format!("ends on {on}") }, Open::Page("/plan/documents".into()));
        note.at = (nine > now).then(|| nine.timestamp_millis() as u64);
        Some(note)
    }).collect()
}

/// Both notes of what starts within the hour, or began a moment ago.
fn notes(t: &Timed, now: DateTime<Local>) -> Vec<Note> {
    let (start, ms) = (t.start.timestamp_millis(), now.timestamp_millis());
    if start - ms > WITHIN_MS || ms - start > LATE_MS { return vec![]; }
    let page = if t.kind == Kind::Event { "/" } else { "/plan/todo" };
    let one = |when: &str| Note { open: Open::Page(page.into()), ..Note::new(t.kind, format!("{} {start} {when}", t.id), t.title.clone()) };
    let mut out = vec![];
    let early = start - AHEAD_MS as i64;
    // Under a minute before, the start itself says it.
    if start - ms > 60_000 {
        // The clock time: still true when the note has to wait a while.
        out.push(Note { line: format!("at {}", t.start.format("%H:%M")), at: (early > ms).then_some(early as u64), secs: Some(AHEAD_SECS), ..one("soon") });
    }
    out.push(Note { line: "now".into(), at: (start > ms).then_some(start as u64), secs: Some(START_SECS), passes: START_PASSES, ..one("start") });
    out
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
        let mut planned = Planned::new();
        let mut day = Local::now().date_naive();
        let mut files = Files::default();
        loop {
            let now = Local::now();
            let ms = now.timestamp_millis();
            // The clock, not a timer: a computer that wakes up asks at once.
            // A page that is switched off reminds of nothing, and its calendar is not asked.
            let on = crate::settings::page_on;
            if !on("/calendar") { (asked, coming) = (None, vec![]); }
            else if crate::calendar::near() || asked.is_none_or(|at| (ms - at).abs() >= ASK_MS) {
                match events(now) { Ok(new) => (asked, coming) = (Some(ms), new), Err(_) => asked = Some(ms - ASK_MS + AGAIN_MS) }
            }
            files.look(&crate::notes::root());
            if day != now.date_naive() { (day, planned) = (now.date_naive(), planned.into_iter().filter(|(_, at)| at.is_some_and(|at| at as i64 > ms)).collect()); }
            let own = if on("/plan") { [todos(&files.todo, day), todos(&files.steps, day)].concat() } else { vec![] };
            let mut want: Vec<Note> = coming.iter().chain(&own).flat_map(|t| notes(t, now)).collect();
            if on("/calendar") { want.extend(births(&files.people, now)); }
            if on("/plan/documents") { want.extend(dates(&files.near, now)); }
            let (new, back) = step(want, &mut planned, &pill::said::topics(), ms as u64);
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
    fn said(v: &[Note]) -> Vec<(&str, Option<u64>)> { v.iter().map(|n| (n.line.as_str(), n.at)).collect() }
    fn ms(t: DateTime<Local>) -> u64 { t.timestamp_millis() as u64 }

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
        for f in ["goals", "projects"] { std::fs::create_dir_all(d.join(f)).unwrap(); }
        let put = |f: &str, t: &[u8]| std::fs::write(d.join(f), t).unwrap();
        put("todo.md", b"- [ ] Call mum 15:00 (2026-05-12)\n");
        put("goals/Run.md", b"# Run\n\n## Steps\n\n- [ ] Buy shoes 16:00 (2026-05-12)\n");
        put("projects/Hall.md", b"# Hall\n\n## Steps\n\n- [ ] Paint 17:30 (2026-05-12)\n");
        put("people.md", b"- Sam \xc2\xb7 born 1990-05-12\n");
        let day = at(8, 0).date_naive();
        let mut f = Files::default();
        f.look(&d);
        let names = |f: &Files| [todos(&f.todo, day), todos(&f.steps, day)].concat().into_iter().map(|t| t.title).collect::<Vec<_>>();
        assert_eq!(names(&f), ["Call mum", "Buy shoes", "Paint"]);
        // todo.md is no text now, and people.md has a new line: the first keeps what it had, the second is read.
        put("todo.md", b"\xff\xfe\xff");
        put("people.md", b"- Sam \xc2\xb7 born 1990-05-12\n- Alex \xc2\xb7 born 1991-05-12\n");
        f.look(&d);
        assert_eq!((names(&f).len(), births(&f.people, at(8, 0)).len()), (3, 2));
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn what_can_wait_comes_at_the_next_call() {
        for (now, call) in [(at(7, 0), at(9, 0)), (at(9, 0), at(14, 0)), (at(13, 59), at(14, 0)), (at(15, 0), at(20, 0)), (at(22, 0), at(9, 0) + Duration::days(1))] {
            assert_eq!(next_call(now), Some(ms(call)), "{now}");
        }
    }

    #[test]
    fn an_event_is_said_ten_minutes_before_and_at_its_start() {
        assert_eq!(notes(&event(15, 0), at(13, 30)).len(), 0, "more than an hour away");
        let n = notes(&event(15, 0), at(14, 30));
        assert_eq!(said(&n), [("at 15:00", Some(ms(at(14, 50)))), ("now", Some(ms(at(15, 0))))]);
        assert_eq!((n[0].secs, n[0].passes, n[1].secs, n[1].passes), (Some(8.0), false, Some(120.0), true));
        assert_eq!(said(&notes(&event(15, 0), at(14, 56))), [("at 15:00", None), ("now", Some(ms(at(15, 0))))]);
        assert_eq!(said(&notes(&event(15, 0), at(14, 59))), [("now", Some(ms(at(15, 0))))]);
        assert_eq!(said(&notes(&event(15, 0), at(15, 3))), [("now", None)]);
        assert_eq!(notes(&event(15, 0), at(15, 6)).len(), 0);
    }

    #[test]
    fn nothing_is_said_twice_and_a_moved_event_is_taken_back() {
        let mut planned = Planned::new();
        let (new, back) = step(notes(&event(15, 0), at(14, 30)), &mut planned, &[], ms(at(14, 30)));
        assert_eq!((new.len(), back.len()), (2, 0));
        let (new, _) = step(notes(&event(15, 0), at(14, 31)), &mut planned, &[], ms(at(14, 31)));
        assert!(new.is_empty());
        // Moved to 15:20: both old notes go, two new ones come.
        let (new, back) = step(notes(&event(15, 20), at(14, 32)), &mut planned, &[], ms(at(14, 32)));
        assert_eq!((new.len(), back.len()), (2, 2));
        // Said already, then it moved away: nothing to take back.
        let (_, back) = step(vec![], &mut planned, &[], ms(at(15, 21)));
        assert!(back.is_empty());
        // After a restart the file remembers the first one.
        let first = notes(&event(15, 0), at(14, 55));
        let (new, _) = step(first.clone(), &mut Planned::new(), &[first[0].topic.clone()], ms(at(14, 55)));
        assert_eq!(said(&new), [("now", Some(ms(at(15, 0))))]);
    }

    #[test]
    fn papers_are_said_at_nine() {
        let near = |kind, name: &str, date: &str, from: &str| crate::near::Near { kind, name: name.into(), date: date.into(), from: from.into() };
        let said = |n: crate::near::Near, t| dates(&[n], t).into_iter().map(|n| (n.title, n.line, n.at)).next();
        let visa = || near("paper", "Visa, Japan", "2026-08-12", "2026-05-12");
        assert_eq!(said(visa(), at(8, 0)), Some(("Visa, Japan".into(), "ends on 12 August 2026".into(), Some(ms(at(9, 0))))));
        assert_eq!(said(visa(), at(11, 0)).unwrap().2, None);
        assert_eq!(said(visa(), at(21, 0)), None);
        // The computer was off for some days, then for too many, and a reminder that has not started.
        assert!(said(near("paper", "Visa", "2026-08-07", "2026-05-07"), at(10, 0)).is_some() && said(near("paper", "Visa", "2026-08-06", "2026-05-06"), at(10, 0)).is_none());
        assert_eq!(said(near("paper", "Visa", "2026-08-13", "2026-05-13"), at(10, 0)), None);
        assert_eq!(said(near("paper", "Visa", "2026-05-12", "2026-02-12"), at(10, 0)).unwrap().1, "last day today");
        assert_eq!(said(near("paper", "Visa", "2026-05-11", "2026-05-10"), at(10, 0)), None, "ended already");
        // Two dates of one paper are two topics, so the second is said too.
        let topic = |t: &str| dates(&[near("paper", "Visa", t, "2026-05-12")], at(10, 0))[0].topic.clone();
        assert_ne!(topic("2026-05-12"), topic("2026-08-12"));
    }

    #[test]
    fn a_birthday_is_said_at_nine_or_when_the_computer_starts_later() {
        let people = "- Sam · born 1990-05-12\n- Alex · born 05-13\n";
        let n = births(people, at(8, 0));
        assert_eq!(n.iter().map(|n| (n.title.as_str(), n.at)).collect::<Vec<_>>(), [("Sam's birthday", Some(ms(at(9, 0))))]);
        assert_eq!(births(people, at(11, 0))[0].at, None);
        assert!(births(people, at(21, 0)).is_empty());
        let d = |y, m, d| NaiveDate::from_ymd_opt(y, m, d).unwrap();
        assert!(birthday("2000-02-29", d(2027, 2, 28)) && !birthday("02-29", d(2028, 2, 28)) && birthday("02-29", d(2028, 2, 29)));
        assert!(!birthday("", d(2027, 1, 1)));
    }
}
