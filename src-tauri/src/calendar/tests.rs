use super::*;
use super::book::{Block, Book};
use serde_json::json;

#[test]
fn dpapi_round_trip() {
    let sealed = dpapi(b"refresh", true).unwrap();
    assert_ne!(sealed, b"refresh");
    assert_eq!(dpapi(&sealed, false).unwrap(), b"refresh");
}

// ---- The copy, on a made-up answer of Google ----

/// 345 made-up events in six calendars in London and Rio, and the days that Google would show of them with their ends and
/// zones. Both were made by another program with another reader of the rules and the zones, so the comparison proves something.
fn made() -> serde_json::Value { serde_json::from_str(include_str!("made-up/google.json")).unwrap() }

const DEMO: &str = "demo@example.com";
const WORK: &str = "work@group.calendar.google.com";

struct Fake { all: serde_json::Value, days: std::collections::HashMap<String, Vec<serde_json::Value>>, asked: std::cell::RefCell<Vec<String>> }
impl Fake {
    fn new() -> Fake {
        let all = made();
        let days = all["days"].as_object().unwrap().iter().map(|(c, days)| {
            let of: std::collections::HashMap<&str, &serde_json::Value> = all["events"][c].as_array().unwrap().iter().map(|e| (e["id"].as_str().unwrap(), e)).collect();
            (c.clone(), days.as_array().unwrap().iter().map(|d| {
                let s = |i: usize| d[i].as_str().unwrap();
                let mut e = of[s(4)].clone();
                let time = |t: &str| if s(3).is_empty() { json!({ "date": t }) } else { json!({ "dateTime": t, "timeZone": s(3) }) };
                (e["start"], e["end"]) = (time(s(0)), time(s(2)));
                assert_eq!(book::title_of(e["summary"].as_str().unwrap_or_default()), s(1));
                if e.as_object_mut().unwrap().remove("recurrence").is_some() { e["recurringEventId"] = s(4).into(); e["id"] = format!("{}_{}", s(4), s(0)).into(); }
                e
            }).collect())
        }).collect();
        Fake { all, days, asked: Default::default() }
    }
    fn now(&self) -> i64 { self.all["now"].as_i64().unwrap() }
    fn answer(&self, path: &[&str], q: &[(&str, &str)]) -> R<serde_json::Value> {
        self.asked.borrow_mut().push(path.join("/"));
        let items = match path {
            ["users", "me", "calendarList"] => self.all["calendars"].clone(),
            ["calendars", c, "events"] if q.contains(&("singleEvents", "true")) => self.days[*c].clone().into(),
            ["calendars", c, "events"] => self.all["events"][*c].clone(),
            _ => panic!("{path:?}"),
        };
        Ok(json!({ "items": items, "timeZone": "Europe/London" }))
    }
    /// Google gives its answers in pages; 100 in one here.
    fn paged(&self, path: &[&str], q: &[(&str, &str)]) -> R<serde_json::Value> {
        google::pages(q, |q| {
            let mut all = self.answer(path, q)?;
            let at: usize = q.iter().find(|(k, _)| *k == "pageToken").map_or(0, |(_, v)| v.parse().unwrap());
            let items = all["items"].as_array().unwrap().clone();
            all["items"] = items.iter().skip(at).take(100).cloned().collect();
            if at + 100 < items.len() { all["nextPageToken"] = (at + 100).to_string().into(); }
            Ok(all)
        })
    }
    /// One event more in his main calendar, and the days that Google would show of it.
    fn add(&mut self, e: serde_json::Value, days: &[(&str, &str)]) {
        for (n, (a, z)) in days.iter().enumerate() {
            let mut d = e.clone();
            let zone = e["start"]["timeZone"].clone();
            let time = |t: &str| if t.len() == 10 { json!({ "date": t }) } else { json!({ "dateTime": t, "timeZone": zone }) };
            (d["start"], d["end"]) = (time(a), time(z));
            if d.as_object_mut().unwrap().remove("recurrence").is_some() { d["recurringEventId"] = e["id"].clone(); d["id"] = format!("{}_{n}", e["id"].as_str().unwrap()).into(); }
            self.days.get_mut(DEMO).unwrap().push(d);
        }
        self.all["events"][DEMO].as_array_mut().unwrap().push(e);
    }
}

fn folder(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("life-os-calendar-{name}-{}", own::new_id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// The folder of the copy, with what it did there.
struct Room { all: std::path::PathBuf, dir: std::path::PathBuf, backups: std::cell::Cell<usize>, binned: std::cell::RefCell<Vec<String>> }
impl Room {
    fn new(name: &str) -> Room { let all = folder(name); Room { dir: all.join("calendar"), all, backups: Default::default(), binned: Default::default() } }
    fn files(&self) -> Vec<String> { let mut v: Vec<String> = std::fs::read_dir(&self.dir).into_iter().flatten().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect(); v.sort(); v }
    fn run_with(&self, ask: copy::Ask, now: i64, backup: R<()>, hold: impl FnOnce() -> R<()>) -> R<copy::Tried> {
        copy::run(ask, &copy::To { dir: &self.dir, wrote: &self.all.join("wrote.json"), now }, || { self.backups.set(self.backups.get() + 1); backup }, hold, |p| {
            self.binned.borrow_mut().push(p.file_name().unwrap().to_string_lossy().into_owned());
            std::fs::remove_file(p).map_err(|e| e.to_string())
        })
    }
    fn run(&self, f: &Fake) -> R<copy::Tried> { self.run_with(&|p, q| f.answer(p, q), f.now(), Ok(()), || Ok(())) }
    /// It must stop with these words in the row of a calendar, before a backup and before a file.
    fn stops(&self, f: &Fake, words: &[&str]) {
        let t = self.run(f).unwrap();
        let off = t.rows.iter().flat_map(|r| &r.off).cloned().collect::<Vec<_>>().join("\n");
        assert!(!t.done && words.iter().all(|w| off.contains(w)), "{words:?} in {off}");
        assert_eq!((self.files().len(), self.backups.get()), (0, 0));
    }
}
impl Drop for Room { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.all); } }

#[test]
fn everything_in_google_is_copied_and_compared() {
    let mut f = Fake::new();
    // Guests, on an event that he said no to.
    let guests = json!([{ "email": "guest.one@example.org", "displayName": "Guest One", "responseStatus": "accepted" }, { "email": DEMO, "self": true, "responseStatus": "declined" }]);
    f.add(json!({ "id": "party", "summary": "Party", "start": { "dateTime": "2031-06-01T18:00:00+01:00", "timeZone": "Europe/London" }, "end": { "dateTime": "2031-06-01T20:00:00+01:00", "timeZone": "Europe/London" }, "attendees": guests, "organizer": { "email": "host@example.org", "displayName": "The Host" }, "creator": { "email": "host@example.org" } }), &[]);
    // Whole days that end where they start, as another program sent them.
    f.add(json!({ "id": "none", "summary": "No length", "start": { "date": "2027-05-05" }, "end": { "date": "2027-05-05" } }), &[("2027-05-05", "2027-05-05")]);
    let room = Room::new("copy");
    let t = room.run_with(&|p, q| f.paged(p, q), f.now(), Ok(()), || { assert!(room.files().is_empty() && room.backups.get() == 1, "the backup comes first, and Google waits before the first file"); Ok(()) }).unwrap();
    let rows = &t.rows;
    assert!(t.done && t.say.is_empty() && rows.iter().all(|r| r.google == r.here && r.days_google == r.days_here && r.off.is_empty()), "{t:#?}");
    assert_eq!((rows.len(), room.backups.get(), rows.iter().map(|r| r.here).sum::<usize>()), (6, 1, 347));
    assert!(rows.iter().map(|r| r.days_here).sum::<usize>() > 1700, "{rows:#?}");
    assert!(t.notes.len() == 1 && t.notes[0].starts_with("“Odd zone” on 1 March 2027 in Demo") && t.notes[0].contains("Mars/Base") && t.notes[0].contains("+05:30"), "{:?}", t.notes);
    assert_eq!(room.files(), ["Birthdays family.md", "Demo.md", "Holidays in the United Kingdom.md", "University.md", "Work (2).md", "Work.md", "_google.json", "copied.md"]);

    let all = own::books_in(&room.dir).unwrap();
    let of = |name: &str| &all.iter().find(|c| c.book.name() == name).unwrap_or_else(|| panic!("{name}")).book;
    assert_eq!(all[0].book.name(), "Demo", "the main one first");
    let (demo, uni) = (of("Demo").text(), of("University").text());
    assert!(demo.contains("- color: #7986cb") && demo.contains("- main: yes") && demo.contains("- color: #d50000"), "the colors came along");
    assert!(demo.contains("- place: Room 4, North Wing"), "a place is kept in the file");
    assert!(demo.contains("## -Exam season") && demo.contains("## 日本 🎂") && demo.contains("- zone: America/Sao_Paulo"));
    assert!(uni.contains("- skip: 2026-10-26 11:00") && uni.contains("- skip: 2026-11-09 11:00") && uni.contains(" 2026-11-16 11:00\n"), "days left out and a day that moved");
    assert!(!of("Holidays in the United Kingdom").shown() && of("Birthdays / family").shown());
    // Only what he could change at Google can be changed here.
    let locked: Vec<&str> = all.iter().filter(|c| !c.book.calendar().writable).map(|c| c.book.id()).collect();
    assert_eq!((locked.len(), locked.contains(&"old@group.calendar.google.com"), locked.contains(&WORK)), (2, true, false), "{locked:?}");
    // The words with a line break and a mark come back as they were.
    let note = of("Demo").events(f.now() - 1400 * 86_400, f.now() + 1400 * 86_400).into_iter().find(|e| !e.location.is_empty()).unwrap().note;
    assert_eq!(note, "Read <a href=\"https://example.com\">this</a>\nand bring \\ paper");
    // What Google sent stays, without the guests. His own answer is no secret of theirs.
    let sent = std::fs::read_to_string(room.dir.join("_google.json")).unwrap();
    for who in ["example.org", "Guest One", "The Host", "\"email\"", "displayName"] { assert!(!sent.contains(who), "{who}"); }
    assert!(sent.contains("\"Party\"") && sent.contains("declined") && demo.contains("- declined: yes"));
    let mark = std::fs::read_to_string(room.dir.join(own::MARK)).unwrap();
    assert!(mark.contains("- University: ") && mark.contains("## Not kept as in Google\n\n- “Odd zone”"), "{mark}");
}

/// The made-up Google of a test window goes through the same copy.
#[test]
fn the_made_up_google_of_a_test_window_copies_too() {
    let room = Room::new("window");
    let t = room.run_with(&made_up::answer, chrono::Local::now().timestamp(), Ok(()), || Ok(())).unwrap();
    assert!(t.done && t.rows.len() == 3 && t.notes.is_empty(), "{t:#?}");
}

#[test]
fn a_difference_changes_nothing_and_is_named() {
    let room = Room::new("differs");
    // One day fewer at Google than here, and one more.
    let mut f = Fake::new();
    let day = f.days.get_mut(WORK).unwrap().remove(300);
    let title = day["summary"].as_str().unwrap().to_string();
    room.stops(&f, &[&title, "is here, but not at Google"]);
    f.days.get_mut(DEMO).unwrap().push(day);
    room.stops(&f, &[&title, "is at Google, but not here"]);
    // As many days, but one is not the same: each part of it is looked at.
    let time = |t: &str, zone: &str| json!({ "dateTime": t, "timeZone": zone });
    for (part, value, says) in [("end", time("2026-12-02T12:01:00Z", "Europe/London"), "the end"), ("start", time("2026-12-02T11:00:00Z", "America/Sao_Paulo"), "the time zone"), ("location", json!("Room 5"), "the place"), ("description", json!("Bring more"), "the note"), ("attendees", json!([{ "self": true, "responseStatus": "declined" }]), "your answer")] {
        let mut f = Fake::new();
        f.add(json!({ "id": "one", "summary": "The one", "start": time("2026-12-02T11:00:00Z", "Europe/London"), "end": time("2026-12-02T12:00:00Z", "Europe/London"), "location": "Room 4", "description": "Bring paper" }), &[("2026-12-02T11:00:00Z", "2026-12-02T12:00:00Z")]);
        f.days.get_mut(DEMO).unwrap().last_mut().unwrap()[part] = value;
        room.stops(&f, &["“The one” on 2 December 2026 is not the same here", says]);
    }
    let whole = |title: &str, end: &str| Event { id: "x".into(), calendar_id: String::new(), title: title.into(), start: "2010-01-01".into(), end: end.into(), all_day: true, location: String::new(), recurring_id: String::new(), declined: false, note: String::new(), zone: String::new() };
    assert_eq!(copy::differs(&whole("A", "2010-01-03"), &whole("B", "2010-01-02"), "UTC"), ["the title", "the end"]);
    assert_eq!(copy::differs(&whole("A", "2010-01-02"), &Event { all_day: false, start: "2010-01-01T00:00:00Z".into(), end: "2010-01-02T00:00:00Z".into(), ..whole("A", "") }, "UTC"), ["the start"], "a whole day is no day with a clock");
    // Too many to name.
    let mut f = Fake::new();
    f.days.get_mut(WORK).unwrap().truncate(300);
    let t = room.run(&f).unwrap();
    let off = &t.rows.iter().find(|r| !r.off.is_empty()).unwrap().off;
    assert!(off.len() == 6 && off[5].starts_with("And ") && !t.say.is_empty(), "{off:?}");
    // No answer, no backup, a change on its way: nothing is written.
    let f = Fake::new();
    assert_eq!(room.run_with(&|p, q| if f.asked.borrow().len() > 8 { Err("offline".into()) } else { f.answer(p, q) }, f.now(), Ok(()), || Ok(())).unwrap_err(), "offline");
    assert_eq!((room.files().len(), room.backups.get()), (0, 0));
    assert!(room.run_with(&|p, q| f.answer(p, q), f.now(), Err("The disk is full".into()), || panic!("no backup")).is_err());
    assert!(room.run_with(&|p, q| f.answer(p, q), f.now(), Ok(()), || Err("Busy".into())).is_err());
    assert_eq!((room.files().len(), room.backups.get()), (0, 2), "one backup for each press that comes so far");
    // And then it goes through, after all those tries.
    assert!(room.run(&f).unwrap().done && room.files().len() == 8);
}

/// An event that changes at Google while the copy runs would be there alone.
#[test]
fn a_change_at_google_meanwhile_stops_it() {
    type Edit = fn(&mut Fake);
    let edits: [(&str, Edit); 5] = [
        ("“Later” on 2 December 2026 in Demo", |f| f.add(json!({ "id": "later", "summary": "Later", "start": { "date": "2026-12-02" }, "end": { "date": "2026-12-03" } }), &[])),
        ("in Work", |f| { f.all["events"][WORK].as_array_mut().unwrap().pop(); }),
        ("in Demo", |f| f.all["events"][DEMO][7]["etag"] = "\"2\"".into()),
        ("The calendar University", |f| f.all["calendars"][1]["accessRole"] = "reader".into()),
        ("The calendar New", |f| { let mut c = f.all["calendars"][1].clone(); c["id"] = "new".into(); c["summary"] = "New".into(); f.all["events"]["new"] = json!([]); f.all["calendars"].as_array_mut().unwrap().push(c); }),
    ];
    for (who, edit) in edits {
        let (room, f) = (Room::new("meanwhile"), std::cell::RefCell::new(Fake::new()));
        let now = f.borrow().now();
        let e = room.run_with(&|p, q| f.borrow().answer(p, q), now, Ok(()), || { edit(&mut f.borrow_mut()); Ok(()) }).unwrap_err();
        assert!(e.contains(who) && e.contains("changed at Google while it was copied") && room.files().is_empty(), "{who}: {e}");
    }
}

/// A calendar that Google does not give any more is no empty one: in the reading, for its days, and in the last look.
#[test]
fn a_calendar_that_is_gone_stops_it_with_its_name() {
    for code in ["404: Not Found", "410: Gone"] {
        for at in 1..=3 {
            let (room, f, asked) = (Room::new("gone"), Fake::new(), std::cell::Cell::new(0));
            let got = room.run_with(&|p, q| {
                if p.contains(&"uni@group.calendar.google.com") { asked.set(asked.get() + 1); if asked.get() == at { return Err(format!("Google Calendar said {code}")); } }
                f.answer(p, q)
            }, f.now(), Ok(()), || Ok(()));
            match got {
                Ok(t) => { let r = t.rows.iter().find(|r| !r.off.is_empty()).unwrap(); assert!(at < 3 && !t.done && r.name == "University" && r.off[0].contains("does not give this calendar"), "{t:#?}"); }
                Err(e) => assert!(at == 3 && e.contains("The calendar University"), "{e}"),
            }
            assert_eq!((room.files().len(), room.backups.get()), (0, usize::from(at == 3)));
        }
    }
    // Any other no of Google says for which calendar, and that there is no answer stays as the page knows it.
    let (room, f) = (Room::new("forbidden"), Fake::new());
    let no = |e: &'static str| room.run_with(&|p, q| if p.contains(&WORK) { Err(e.into()) } else { f.answer(p, q) }, f.now(), Ok(()), || Ok(())).unwrap_err();
    assert_eq!((no("Google Calendar said 403: Forbidden"), no("not signed in")), ("Work: Google Calendar said 403: Forbidden".into(), "not signed in".into()));
}

/// Google's own holidays and birthdays of contacts may be gone: the calendar is named and left out, and all others come. A change
/// in another calendar is still seen, and so is a calendar of its own that comes back meanwhile.
#[test]
fn a_calendar_of_googles_own_that_is_gone_is_left_out() {
    const BANK: &str = "en.uk#holiday@group.v.calendar.google.com";
    const BORN: &str = "addressbook#contacts@group.v.calendar.google.com";
    let mut f = Fake::new();
    // The first in the list, so that what stands after it is still looked at.
    f.all["calendars"].as_array_mut().unwrap().insert(0, json!({ "id": BORN, "summary": "Contacts", "accessRole": "reader" }));
    for code in ["404: Not Found", "410: Gone"] {
        let room = Room::new("left-out");
        let t = room.run_with(&|p, q| if p.contains(&BANK) || p.contains(&BORN) { Err(format!("Google Calendar said {code}")) } else { f.answer(p, q) }, f.now(), Ok(()), || Ok(())).unwrap();
        let named = |n: &str| t.notes.iter().any(|x| x.starts_with(n) && x.contains("left out"));
        assert!(t.done && t.rows.len() == 5 && named("Contacts") && named("Holidays in the United Kingdom"), "{t:#?}");
    }
    let looks = std::cell::Cell::new(0);
    let late = |back: bool| {
        looks.set(0);
        Room::new("left-late").run_with(&|p, q| {
            if p.len() == 3 && p[0] == "users" { looks.set(looks.get() + 1); }
            if p.contains(&BORN) { return if back && looks.get() == 2 { Ok(json!({ "items": [] })) } else { Err("Google Calendar said 404: Not Found".into()) }; }
            let mut a = f.answer(p, q)?;
            if !back && looks.get() == 2 && p.contains(&WORK) { a["items"].as_array_mut().unwrap().pop(); }
            Ok(a)
        }, f.now(), Ok(()), || Ok(())).unwrap_err()
    };
    assert!(late(false).contains("in Work") && late(true).contains("The calendar Contacts"));
}

/// A repeat that Life OS cannot keep as one: its days come one by one, and it is said. Without a day it stops.
#[test]
fn a_repeat_that_is_not_known_comes_day_by_day() {
    let rio = |t: &str| json!({ "dateTime": t, "timeZone": "America/Sao_Paulo" });
    let days = [("2026-12-01T10:00:00-03:00", "2026-12-01T11:00:00-03:00"), ("2027-12-01T10:00:00-03:00", "2027-12-01T11:00:00-03:00")];
    for (line, says) in [
        (json!(["RRULE:FREQ=YEARLY;BYWEEKNO=48"]), "the rule BYWEEKNO=48"),
        (json!(["RRULE:FREQ=YEARLY", "EXDATE;TZID=America/Sao_Paulo:20281201T1000"]), "cannot read its days EXDATE"),
        (json!(["RRULE:FREQ=YEARLY", "EXDATE;TZID=Mars/Base:20281201T100000"]), "cannot read its days EXDATE"),
        (json!(["RRULE:FREQ=YEARLY", "RDATE;VALUE=PERIOD:20281201T100000Z/PT1H"]), "cannot read its days RDATE"),
        (json!(["RRULE:FREQ=YEARLY", "EXRULE:FREQ=YEARLY;INTERVAL=2"]), "does not know EXRULE"),
        (json!(["RRULE:FREQ=YEARLY", "RRULE:FREQ=MONTHLY"]), "does not know RRULE:FREQ=MONTHLY"),
    ] {
        let (room, mut f) = (Room::new("odd"), Fake::new());
        f.add(json!({ "id": "odd", "summary": "Odd one", "start": rio(days[0].0), "end": rio(days[0].1), "recurrence": line, "description": "Bring it" }), &days);
        // A day of it that he took out, and one with another title, are in those days already.
        f.all["events"][DEMO].as_array_mut().unwrap().push(json!({ "id": "odd_x", "recurringEventId": "odd", "status": "cancelled", "originalStartTime": rio("2028-12-01T10:00:00-03:00") }));
        let t = room.run(&f).unwrap();
        let note = t.notes.iter().find(|n| n.contains("Odd one")).unwrap_or_else(|| panic!("{t:#?}"));
        assert!(t.done && note.starts_with("“Odd one” on 1 December 2026 in Demo: ") && note.contains(says) && note.contains("Its 2 days") && note.contains("only in Google"), "{note}");
        let b = &own::books_in(&room.dir).unwrap()[0].book;
        let ours: Vec<Event> = b.events(at("2026-01-01T00:00:00Z"), at("2030-01-01T00:00:00Z")).into_iter().filter(|e| e.title == "Odd one").collect();
        assert!(ours.len() == 2 && ours.iter().all(|e| e.recurring_id.is_empty() && e.note == "Bring it" && e.zone == "America/Sao_Paulo") && b.one(&ours[1].id).is_ok(), "{ours:?}");
    }
    let mut f = Fake::new();
    f.add(json!({ "id": "odd", "summary": "Long ago", "start": { "date": "2012-03-04" }, "end": { "date": "2012-03-05" }, "recurrence": ["RRULE:FREQ=YEARLY;COUNT=2;BYWEEKNO=9"] }), &[]);
    f.add(json!({ "id": "bad", "summary": "No time", "start": {}, "end": {} }), &[]);
    Room::new("no-day").stops(&f, &["“Long ago” on 4 March 2012: Life OS does not know the rule BYWEEKNO=9. It has no day", "“No time” on a day that cannot be read"]);
}

/// 22:00 to 06:00 over the night the clock changes: Google may say an hour more or less than the clock on the wall.
#[test]
fn a_day_of_a_repeat_keeps_the_times_google_gave_it() {
    let (room, mut f) = (Room::new("clock"), Fake::new());
    let t = |t: &str| json!({ "dateTime": t, "timeZone": "Europe/London" });
    f.add(json!({ "id": "guard", "summary": "Guard", "start": t("2026-10-23T22:00:00+01:00"), "end": t("2026-10-24T06:00:00+01:00"), "recurrence": ["RRULE:FREQ=DAILY;COUNT=3"] }),
        &[("2026-10-23T22:00:00+01:00", "2026-10-24T06:00:00+01:00"), ("2026-10-24T22:00:00+01:00", "2026-10-25T05:00:00Z"), ("2026-10-25T22:00:00Z", "2026-10-26T06:00:00Z")]);
    let got = room.run(&f).unwrap();
    assert!(got.done, "{got:#?}");
    let b = &own::books_in(&room.dir).unwrap()[0].book;
    let mut ends: Vec<String> = b.events(at("2026-10-20T00:00:00Z"), at("2026-10-30T00:00:00Z")).into_iter().filter(|e| e.title == "Guard").map(|e| e.end).collect();
    ends.sort();
    assert_eq!(ends, ["2026-10-24T06:00:00+01:00", "2026-10-25T05:00:00+00:00", "2026-10-26T06:00:00+00:00"]);
    // An end that differs on any other day is a fault, not a change of the clock.
    f.days.get_mut(DEMO).unwrap().last_mut().unwrap()["end"] = t("2026-10-26T05:00:00Z");
    Room::new("no-clock").stops(&f, &["“Guard” on 25 October 2026 is not the same here: the end."]);
}

/// His other computer may be copying too: what this one did not write stays, and nothing starts.
#[test]
fn files_of_another_computer_stop_the_copy() {
    let (room, f) = (Room::new("other"), Fake::new());
    assert!(room.run(&f).unwrap().done);
    // Cut off before the last step: its own files go to the bin, and it is made again.
    std::fs::remove_file(room.dir.join(own::MARK)).unwrap();
    assert!(room.run(&f).unwrap().done);
    assert_eq!((room.binned.take().len(), room.files().len()), (7, 8), "six calendars and what Google sent");
    // One of them has another word in it, so another computer or he was there.
    std::fs::remove_file(room.dir.join(own::MARK)).unwrap();
    let p = room.dir.join("University.md");
    std::fs::write(&p, std::fs::read_to_string(&p).unwrap() + "\n## By hand\n- when: 2026-12-09\n").unwrap();
    let before = f.asked.borrow().len();
    let e = room.run(&f).unwrap_err();
    assert!(e.contains("this computer did not write: University.md. ") && e.contains("Nothing was moved"), "{e}");
    assert_eq!((f.asked.borrow().len(), room.files().len(), room.binned.borrow().len()), (before, 7, 0));
    // They come while it runs, or the other computer is done first.
    for (name, says) in [("Demo.md", "did not write: Demo.md"), ("_google.json", "did not write: _google.json"), (own::MARK, "Your other computer brought the calendar in")] {
        let room = Room::new("late");
        let e = room.run_with(&|p, q| f.answer(p, q), f.now(), Ok(()), || { std::fs::create_dir_all(&room.dir).unwrap(); std::fs::write(room.dir.join(name), "# Demo\n").unwrap(); Ok(()) }).unwrap_err();
        assert!(e.contains(says) && room.files() == [name] && room.binned.borrow().is_empty(), "{e}");
    }
    // The last look is right before the mark, so files that came while it wrote stop it too.
    let text = include_str!("copy.rs");
    let end = &text[text.find("// Files of another computer that came meanwhile").unwrap()..];
    assert!(end.find("leftovers(").unwrap() < end.find("write_atomic(&to.dir.join(own::MARK)").unwrap());
}

/// An empty calendar cuts the link to Google on every computer, so it is only for one who never had events.
#[test]
fn an_empty_start_needs_a_clean_folder() {
    let root = folder("empty");
    let dir = root.join("calendar");
    assert!(own::empty_in(&root.join("not here"), false).unwrap_err().contains("not here yet") && own::empty_in(&root.join("OneDrive"), false).unwrap_err().contains("OneDrive"));
    assert!(own::empty_in(&root, false).is_ok() && own::empty_in(&root, true).unwrap_err().contains("Google Calendar was used"));
    std::fs::create_dir_all(&dir).unwrap();
    assert!(own::empty_in(&root, false).is_ok());
    for name in ["Demo.md", "_google.json", own::MARK] {
        std::fs::write(dir.join(name), "").unwrap();
        assert!(own::empty_in(&root, false).unwrap_err().contains("already"), "{name}");
        std::fs::remove_file(dir.join(name)).unwrap();
    }
    std::fs::remove_dir(&dir).unwrap();
    std::fs::write(&dir, "a file in place of the folder").unwrap();
    assert!(own::empty_in(&root, false).is_err(), "a folder that cannot be read is no empty one");
    std::fs::remove_dir_all(&root).unwrap();
}

/// The commands as the page calls them, in a process of its own with a folder of its own and a made-up Google.
#[test]
fn the_button_copies_once_and_the_files_take_over() {
    if std::env::var_os("LIFEOS_BUTTON_TEST").is_none() {
        let d = folder("button");
        std::fs::create_dir_all(d.join("01_Personal/Life OS")).unwrap();
        let out = std::process::Command::new(std::env::current_exe().unwrap()).args(["calendar::tests::the_button_copies_once_and_the_files_take_over", "--exact", "--nocapture"])
            .env("OneDrive", &d).env("USERPROFILE", &d).env("LOCALAPPDATA", d.join("local")).env("LIFEOS_CALENDAR_MOCK", "google").env("LIFEOS_BUTTON_TEST", "1").output().unwrap();
        assert!(out.status.success(), "{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        return std::fs::remove_dir_all(&d).unwrap();
    }
    let dir = own::dir();
    // The real folder has no test-data.txt: nothing made up goes in.
    let sign = crate::library::onedrive().join("test-data.txt");
    assert!(calendar_copy().unwrap_err().contains("never go into a real folder") && !dir.exists());
    std::fs::write(&sign, "").unwrap();
    let _ = std::fs::remove_file(google::dir().join("calendar-copy.json"));
    start_test();
    let h = calendar_home();
    assert!(!h.own && !h.empty && !h.tried.done && calendar_list().unwrap().len() == 3, "with `google` nothing copies before the button");
    assert!(calendar_start_empty().unwrap_err().contains("Google Calendar was used"));
    // Another computer is at it: the page hears why, also after the window was closed.
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("Demo.md"), "# Demo\n\n- id: demo\n").unwrap();
    let e = calendar_copy().unwrap_err();
    assert!(e.contains("did not write: Demo.md") && calendar_home().tried.say == e && !calendar_home().own);
    std::fs::remove_file(dir.join("Demo.md")).unwrap();
    calendar_copy().unwrap();
    let h = calendar_home();
    assert!(h.own && h.tried.done && h.tried.rows.len() == 3 && h.twice.is_empty() && !own::dir().join("cache.json").exists());
    assert_eq!(std::fs::read_dir(google::dir().join("backups")).unwrap().count(), 1, "one backup for the press that copied");
    let mark = std::fs::read_to_string(dir.join(own::MARK)).unwrap();
    calendar_copy().unwrap();
    calendar_start_empty().unwrap();
    assert_eq!(std::fs::read_to_string(dir.join(own::MARK)).unwrap(), mark);
    // Every change goes to the files now. OneDrive makes a second version of one, and the next change joins them.
    let made = calendar_create("gym".into(), "Swim".into(), "2027-02-01T10:00:00Z".into(), "2027-02-01T11:00:00Z".into(), false, String::new(), None).unwrap();
    let old = std::fs::read_to_string(dir.join("Gym.md")).unwrap();
    assert!(old.contains("## Swim\n") && old.contains("- changed: "));
    std::fs::write(dir.join("Gym-LAPTOP.md"), old.replace("## Swim\n", "## Swim at noon\n")).unwrap();
    let says = calendar_home().twice;
    assert!(says.len() == 2 && says[1].contains("Swim at noon"), "{says:?}");
    calendar_delete("gym".into(), made.id, None).unwrap();
    let left: Vec<String> = calendar_events(vec!["gym".into()], "2027-01-31T00:00:00Z".into(), "2027-02-03T00:00:00Z".into()).unwrap().into_iter().map(|e| e.title).collect();
    assert_eq!((left, calendar_home().twice.len(), dir.join("Gym-LAPTOP.md").exists()), (vec!["Swim at noon".to_string()], 0, false));
}

/// The copy has one way to Google, and it reads. No name of a request that writes is in its file.
#[test]
fn the_copy_only_reads() {
    let text = include_str!("copy.rs");
    for bad in ["POST", "PATCH", "DELETE", "PUT", "api(", "google::create", "google::update", "google::delete", "google::repeat_end"] { assert!(!text.contains(bad), "{bad}"); }
    let get = include_str!("google.rs");
    let get = &get[get.find("pub fn get(").unwrap()..get.find("fn calendars()").unwrap()];
    assert!(get.contains("api_in(wait, \"GET\"") && get.matches("api").count() == 1);
}

/// Every command looks first where the calendar lives, so nothing reaches Google after the copy. One that changes something at
/// Google holds the lock of the copy, and no copy starts without the button.
#[test]
fn after_the_copy_nothing_asks_google() {
    let all = include_str!("../calendar.rs").replace("\r\n", "\n");
    for part in all.split("\n#[tauri::command").skip(1) {
        let body = part.split("\n}\n").next().unwrap();
        if body.contains("google::") && !body.contains("calendar_cached_at") {
            let looks = [body.find("own::on()"), body.find("at_google()?")].into_iter().flatten().min();
            assert!(looks.is_some_and(|i| i < body.find("google::").unwrap()), "{body}");
        }
        for w in ["create", "update", "repeat_end", "delete", "delete_later", "undelete"] { if body.contains(&format!("google::{w}(")) { assert!(body.contains("at_google()?") && body.contains("Some(_held)"), "{body}"); } }
    }
    let gate = include_str!("copy.rs");
    let now = &gate[gate.find("pub fn now()").unwrap()..];
    assert!(now.find("if own::on() { return Ok(None); }").unwrap() < now.find("google::").unwrap());
    assert_eq!((all.matches("copy::now()").count(), all.matches("copy::press()").count(), all.contains("pub fn calendar_copy() -> R<()> { copy::press() }")), (1, 1, true), "a test window, and the button");
    let start = &all[all.find("pub fn start() {").unwrap()..];
    assert!(!start.split("\n}\n").next().unwrap().contains("copy::"));
}

// ---- The files ----

const FILE: &str = "# Work\n\n- id: work\n- color: #f6bf26\n- made by hand: yes\n\n## Shift\n- when: 2026-12-07 09:00 to 17:00\n- zone: Europe/London\n- repeat: FREQ=WEEKLY;BYDAY=MO,TH\n- mood: fine\n- id: s1\n\n## Lunch · with: Sam\n- when: 2026-12-08 13:00 to 14:00\n- zone: Europe/London\n- place: The old café\n- id: l1\n\n## -Easter holiday\n- when: 2027-03-20 to 2027-04-04\n- id: p1\n";

fn at(s: &str) -> i64 { secs(s).unwrap() }
fn seen(b: &book::Book, from: &str, to: &str) -> Vec<String> {
    let mut v: Vec<(i64, String)> = b.events(at(from), at(to)).into_iter().map(|e| (at(&e.start), format!("{} {}", e.start.get(..16).unwrap_or(&e.start), e.title))).collect();
    v.sort();
    v.into_iter().map(|x| x.1).collect()
}
fn at_nine(b: &book::Book) -> Vec<String> { seen(b, "2026-12-01T00:00:00Z", "2027-01-08T00:00:00Z").into_iter().filter(|s| s.contains("Shift")).map(|s| s[5..16].to_string()).collect() }
fn id(b: &book::Book, day: &str) -> String { b.events(at("2026-01-01T00:00:00Z"), at("2028-01-01T00:00:00Z")).into_iter().find(|e| e.start.starts_with(day)).unwrap_or_else(|| panic!("{day}")).id }

#[test]
fn a_file_reads_and_comes_back_the_same() {
    let b = book::Book::parse(FILE);
    assert_eq!(b.text(), FILE);
    assert_eq!((b.id(), b.name().as_str(), b.calendar().color.as_str(), b.blocks.len()), ("work", "Work", "#f6bf26", 3));
    let lunch = b.one("l1").unwrap();
    assert_eq!((lunch.title.as_str(), lunch.start.as_str(), lunch.location.as_str(), lunch.zone.as_str()), ("Lunch · with: Sam", "2026-12-08T13:00:00+00:00", "The old café", "Europe/London"));
    let easter = b.one("p1").unwrap();
    assert_eq!((easter.start.as_str(), easter.end.as_str(), easter.all_day), ("2027-03-20", "2027-04-05", true));
    assert_eq!(seen(&b, "2026-12-07T00:00:00Z", "2026-12-14T00:00:00Z"), ["2026-12-07T09:00 Shift", "2026-12-08T13:00 Lunch · with: Sam", "2026-12-10T09:00 Shift"]);
    for (w, back) in [("2026-10-05 11:00 to 12:00", None), ("2026-10-05 22:00 to 2026-10-06 06:00", None), ("2026-10-05", None), ("2026-10-05 to 2026-10-09", None), ("2026-10-05 11:00:30 to 12:00", None), ("2026-10-05 22:00 to 06:00", Some("2026-10-05 22:00 to 2026-10-06 06:00")), ("2026-10-05 to 2026-10-05", Some("2026-10-05"))] {
        assert_eq!(book::when_text(book::parse_when(w).unwrap()), back.unwrap_or(w));
    }
    for bad in ["", "soon", "2026-10-05 to 2026-10-01", "2026-13-05", "2026-10-05 25:00"] { assert!(book::parse_when(bad).is_none(), "{bad}"); }
}

#[test]
fn a_changed_title_or_time_keeps_the_place_and_what_is_not_known() {
    let mut b = book::Book::parse(FILE);
    let w = book::parse_when("2026-12-09 18:00 to 19:00");
    b.change("l1", &book::Change { title: Some("Dinner\nwith ## Sam".into()), when: w, note: Some("Bring\nthe \\n book".into()), ..Default::default() }).unwrap();
    let e = b.one("l1").unwrap();
    assert_eq!((e.title.as_str(), e.start.as_str(), e.location.as_str(), e.note.as_str()), ("Dinner with ## Sam", "2026-12-09T18:00:00+00:00", "The old café", "Bring\nthe \\n book"));
    assert!(b.text().contains("- mood: fine\n") && b.text().contains("- made by hand: yes\n"));
    assert_eq!(book::Book::parse(&b.text()), b);
    // A line added by hand, with no id, is found again.
    let b = book::Book::parse("# X\n\n- id: x\n\n## By hand\n- when: 2026-12-09 18:00\n");
    let e = &b.events(at("2026-12-01T00:00:00Z"), at("2026-12-31T00:00:00Z"))[0];
    assert_eq!(b.one(&e.id).unwrap().title, "By hand");
}

#[test]
fn one_day_of_a_repeat_changes_or_goes_alone() {
    let mut b = book::Book::parse(FILE);
    let (tenth, day) = (id(&b, "2026-12-10"), "2026-12-10");
    assert_eq!(tenth, "s1_20261210T090000Z", "the name Google gave it, so what counts down to it still does");
    b.change(&tenth, &book::Change { title: Some("Shift, short".into()), when: book::parse_when("2026-12-10 09:00 to 12:00"), ..Default::default() }).unwrap();
    let e = b.one(&tenth).unwrap();
    assert_eq!((e.title.as_str(), e.end.as_str(), e.recurring_id.as_str()), ("Shift, short", "2026-12-10T12:00:00+00:00", "s1"));
    assert_eq!(at_nine(&b), ["12-07T09:00", "12-10T09:00", "12-14T09:00", "12-17T09:00", "12-21T09:00", "12-24T09:00", "12-28T09:00", "12-31T09:00", "01-04T09:00", "01-07T09:00"]);
    // Again: it is its own event now, and stays one.
    b.change(&tenth, &book::Change { title: Some("Shift, long".into()), ..Default::default() }).unwrap();
    assert_eq!(b.text().matches("- of: ").count(), 1);
    b.skip(&tenth).unwrap();
    assert!(!at_nine(&b).iter().any(|d| d.starts_with("12-10")));
    b.unskip(&tenth).unwrap();
    assert!(seen(&b, "2026-12-10T00:00:00Z", "2026-12-11T00:00:00Z")[0].ends_with("Shift, long"), "{day} is back as he had it");
    let plain = id(&b, "2026-12-14");
    b.skip(&plain).unwrap();
    assert!(b.text().contains("- skip: 2026-12-14 09:00\n") && b.unskip(&plain).is_ok() && b.unskip(&plain).is_err());
    assert!(b.skip("l1").is_err() && b.find("s1_20261211T090000Z").is_err() && b.find("nobody").is_err());
}

#[test]
fn a_repeat_changes_from_a_day_on_and_the_days_before_stay() {
    let mut b = book::Book::parse(FILE);
    let day = id(&b, "2026-12-24");
    b.skip(&id(&b, "2026-12-28")).unwrap();
    b.change(&id(&b, "2026-12-31"), &book::Change { title: Some("Shift, New Year".into()), ..Default::default() }).unwrap();
    b.skip(&id(&b, "2026-12-10")).unwrap();
    // An hour later, and an hour shorter.
    let new = b.change_on(&day, "s2", &book::Change { when: book::parse_when("2026-12-24 10:00 to 17:00"), ..Default::default() }).unwrap();
    assert_eq!(new, "s2");
    assert_eq!(at_nine(&b), ["12-07T09:00", "12-14T09:00", "12-17T09:00", "12-21T09:00", "12-24T10:00", "12-31T09:00", "01-04T10:00", "01-07T10:00"], "a day changed by hand keeps its own time");
    assert_eq!(b.one(&id(&b, "2027-01-04")).unwrap().end, "2027-01-04T17:00:00+00:00");
    assert_eq!(book::Book::parse(&b.text()), b);
    // Two days earlier, from its first day: the weekdays turn with it, and no second part is made.
    let mut b = book::Book::parse(FILE);
    let n = b.blocks.len();
    b.change_on(&id(&b, "2026-12-07"), "s3", &book::Change { when: book::parse_when("2026-12-05 09:00 to 17:00"), title: Some("Shift at the bar".into()), ..Default::default() }).unwrap();
    assert_eq!((b.blocks.len(), &at_nine(&b)[..3]), (n, &["12-05T09:00".to_string(), "12-08T09:00".into(), "12-12T09:00".into()][..]));
    // A count is shared between both parts, and a last day moves along.
    let mut b = book::Book::parse("# X\n\n- id: x\n\n## Run\n- when: 2026-12-01 07:00 to 08:00\n- zone: Europe/London\n- repeat: FREQ=DAILY;COUNT=10\n- id: r\n");
    b.change_on("r_20261205T070000Z", "r2", &book::Change { title: Some("Swim".into()), ..Default::default() }).unwrap();
    let all = seen(&b, "2026-11-01T00:00:00Z", "2027-02-01T00:00:00Z");
    assert_eq!((all.len(), all.iter().filter(|s| s.ends_with("Swim")).count(), all[9].as_str()), (10, 6, "2026-12-10T07:00 Swim"));
    let mut b = book::Book::parse("# X\n\n- id: x\n\n## Run\n- when: 2026-12-01 07:00 to 08:00\n- zone: Europe/London\n- repeat: FREQ=DAILY;UNTIL=20261210T070000Z\n- id: r\n");
    b.change_on("r_20261201T070000Z", "r2", &book::Change { when: book::parse_when("2026-12-01 19:00 to 20:00"), ..Default::default() }).unwrap();
    assert_eq!(seen(&b, "2026-11-01T00:00:00Z", "2027-02-01T00:00:00Z").len(), 10);
    // A rule of its own can change its time, not its day.
    let mut b = book::Book::parse("# X\n\n- id: x\n\n## Rent\n- when: 2026-12-31 07:00 to 08:00\n- zone: Europe/London\n- repeat: FREQ=MONTHLY;BYMONTHDAY=-1\n- id: r\n");
    assert!(b.change_on("r_20261231T070000Z", "r2", &book::Change { when: book::parse_when("2026-12-30 07:00 to 08:00"), ..Default::default() }).is_err());
    b.change_on("r_20261231T070000Z", "r2", &book::Change { when: book::parse_when("2026-12-31 09:00 to 10:00"), ..Default::default() }).unwrap();
}

/// Monday, Tuesday and Wednesday move a day on. Each day has a name of its own, and Delete takes the day it is asked for.
#[test]
fn a_moved_repeat_gives_no_two_days_one_name() {
    let mut b = book::Book::parse("# X\n\n- id: x\n\n## Shift\n- when: 2026-12-07 09:00 to 17:00\n- zone: Europe/London\n- repeat: FREQ=WEEKLY;BYDAY=MO,TU,WE\n- id: r\n");
    b.change("r_20261208T090000Z", &book::Change { title: Some("Shift, short".into()), ..Default::default() }).unwrap();
    b.change("r_20261216T090000Z", &book::Change { title: Some("Shift, long".into()), ..Default::default() }).unwrap();
    b.skip("r_20261215T090000Z").unwrap();
    let all = |b: &book::Book| b.events(at("2026-12-01T00:00:00Z"), at("2026-12-25T00:00:00Z"));
    let days = |b: &book::Book| { let mut v: Vec<String> = all(b).iter().map(|e| format!("{} {}", &e.start[8..10], e.title)).collect(); v.sort(); v.join(", ") };
    assert_eq!(days(&b), "07 Shift, 08 Shift, short, 09 Shift, 14 Shift, 16 Shift, long, 21 Shift, 22 Shift, 23 Shift");
    let before: Vec<String> = all(&b).into_iter().map(|e| e.id).collect();
    let id = b.change_on("r_20261207T090000Z", "n", &book::Change { when: book::parse_when("2026-12-08 09:00 to 17:00"), ..Default::default() }).unwrap();
    // The two days that he changed by hand keep the hours they had, and stand in place of the days that moved.
    assert_eq!((id.as_str(), days(&b).as_str()), ("n", "08 Shift, 08 Shift, short, 10 Shift, 15 Shift, 16 Shift, long, 22 Shift, 23 Shift, 24 Shift"));
    let now = all(&b);
    let names: std::collections::HashSet<&str> = now.iter().map(|e| e.id.as_str()).collect();
    assert!(names.len() == now.len() && !before.iter().any(|x| names.contains(x.as_str())), "{names:?}");
    assert!(before.iter().all(|x| b.find(x).is_err()), "a page that shows the old days gets a no, not another day");
    for e in &now {
        let mut c = b.clone();
        c.skip(&e.id).unwrap();
        let left = all(&c);
        assert!(left.len() == now.len() - 1 && !left.iter().any(|x| x.id == e.id), "{e:?}");
    }
    // A repeat that Google cut in two: the first part grows over the second one, and still each day has its own name.
    let mut b = book::Book::parse("# X\n\n- id: x\n\n## Yoga\n- when: 2026-12-07 18:00 to 19:00\n- zone: Europe/London\n- repeat: FREQ=WEEKLY;UNTIL=20261213T235959Z\n- id: y\n\n## Yoga, later\n- when: 2026-12-14 18:00 to 19:00\n- zone: Europe/London\n- repeat: FREQ=WEEKLY\n- id: y_R20261214T180000\n");
    assert_eq!(b.find("y_20261221T180000Z").unwrap(), b.find("y_R20261214T180000_20261221T180000Z").unwrap(), "the name Google gave it");
    b.end("y", "").unwrap();
    let now = all(&b);
    assert_eq!((now.len(), now.iter().map(|e| &e.id).collect::<std::collections::HashSet<_>>().len()), (5, 5));
    for e in now { assert_eq!(b.one(&e.id).unwrap().title, e.title); }
}

const RUN: &str = "# X\n\n- id: x\n\n## Run\n- when: 2026-12-01 07:00 to 08:00\n- zone: Europe/London\n- repeat: FREQ=DAILY;UNTIL=20261210T235959Z\n- id: r\n";

/// Another clock time leaves the last day, a cut says the day before, and a zone far away does not change it.
#[test]
fn the_last_day_of_a_repeat_is_a_day_not_a_moment() {
    let last = |b: &book::Book| b.blocks.iter().map(|x| x.rule().rsplit('=').next().unwrap().to_string()).collect::<Vec<_>>().join(" ");
    let mut b = book::Book::parse(RUN);
    b.change_on("r_20261201T070000Z", "r2", &book::Change { when: book::parse_when("2026-12-01 23:30 to 23:45"), ..Default::default() }).unwrap();
    assert_eq!((last(&b).as_str(), seen(&b, "2026-11-01T00:00:00Z", "2027-02-01T00:00:00Z").len()), ("20261210", 10));
    b.change_on("r2_20261201T233000Z", "r3", &book::Change { when: book::parse_when("2026-12-02 06:00 to 06:30"), ..Default::default() }).unwrap();
    assert_eq!((last(&b).as_str(), seen(&b, "2026-11-01T00:00:00Z", "2027-02-01T00:00:00Z").len()), ("20261211", 10));
    let mut b = book::Book::parse(RUN);
    b.change_on("r_20261205T070000Z", "r2", &book::Change { title: Some("Swim".into()), ..Default::default() }).unwrap();
    assert_eq!((last(&b).as_str(), seen(&b, "2026-11-01T00:00:00Z", "2027-02-01T00:00:00Z").len()), ("20261204 20261210", 10));
    // As it was cut before: one second before the first day that went.
    assert_eq!(last(&book::Book::parse(&RUN.replace("20261210T235959Z", "20261205T065959Z"))), "20261204");
    let b = book::Book::parse(&RUN.replace("Europe/London", "America/Sao_Paulo").replace("20261210T235959Z", "20261211T025959Z"));
    assert_eq!((last(&b).as_str(), seen(&b, "2026-11-01T00:00:00Z", "2027-02-01T00:00:00Z").len()), ("20261210", 10));
}

/// One day was moved by hand and has a note. A new name for it and all after it keeps both.
#[test]
fn a_day_changed_by_hand_keeps_its_time_and_note_when_all_after_it_change() {
    let mut b = book::Book::parse(RUN);
    b.change("r_20261205T070000Z", &book::Change { when: book::parse_when("2026-12-05 10:00 to 11:00"), note: Some("Bring shoes".into()), ..Default::default() }).unwrap();
    let own = b.events(at("2026-12-05T00:00:00Z"), at("2026-12-06T00:00:00Z"))[0].id.clone();
    let day = |b: &book::Book, d: &str| { let e = b.events(at(&format!("{d}T00:00:00Z")), at(&format!("{d}T23:00:00Z"))); assert_eq!(e.len(), 1, "{d}"); (e[0].start[11..16].to_string(), e[0].title.clone(), e[0].note.clone()) };
    let mut c = b.clone();
    c.change_on(&own, "r2", &book::Change { title: Some("Swim".into()), ..Default::default() }).unwrap();
    assert_eq!(day(&c, "2026-12-05"), ("10:00".into(), "Swim".into(), "Bring shoes".into()));
    assert_eq!(day(&c, "2026-12-06"), ("07:00".into(), "Swim".into(), String::new()));
    assert_eq!(day(&c, "2026-12-04"), ("07:00".into(), "Run".into(), String::new()));
    // Another time for all of them is its time too, and the note stays.
    c.change_on(&own.replace("r_", "r2_"), "r3", &book::Change { when: book::parse_when("2026-12-05 12:00 to 13:00"), ..Default::default() }).unwrap();
    assert_eq!((day(&c, "2026-12-05"), day(&c, "2026-12-06").0), (("12:00".into(), "Swim".into(), "Bring shoes".into()), "12:00".into()));
    // Without a note it is as all the others then, and needs no lines of its own.
    let mut d = book::Book::parse(RUN);
    d.change("r_20261205T070000Z", &book::Change { when: book::parse_when("2026-12-05 10:00 to 11:00"), ..Default::default() }).unwrap();
    d.change_on(&own, "r2", &book::Change { when: book::parse_when("2026-12-05 12:00 to 13:00"), ..Default::default() }).unwrap();
    assert_eq!((d.blocks.len(), day(&d, "2026-12-05").0), (2, "12:00".into()));
    // To another calendar they go together.
    let out = b.take(&own, true, "n").unwrap();
    assert_eq!((out.len(), out.iter().filter(|b| b.note() == "Bring shoes").count()), (2, 1));
}

#[test]
fn a_repeat_cannot_end_before_it_begins() {
    let mut b = book::Book::parse(RUN);
    assert!(b.end("r", "2026-11-30").is_err() && b.end("r", "2026-12-01").is_ok());
    assert!(book::not_before("", book::parse_when("2026-12-01").unwrap()).is_ok());
}

#[test]
fn a_repeat_ends_on_a_day_and_goes_from_a_day_on() {
    let mut b = book::Book::parse(FILE);
    b.end("s1", "2026-12-17").unwrap();
    assert!(b.text().contains("- repeat: FREQ=WEEKLY;BYDAY=MO,TH;UNTIL=20261217T235959Z\n"));
    assert_eq!(at_nine(&b).last().unwrap(), "12-17T09:00");
    b.end("s1", "").unwrap();
    assert!(b.text().contains("- repeat: FREQ=WEEKLY;BYDAY=MO,TH\n") && b.end("l1", "2026-12-17").is_err() && b.end("s1", "soon").is_err());
    b.change(&id(&b, "2026-12-28"), &book::Change { title: Some("Shift, sale".into()), ..Default::default() }).unwrap();
    b.remove(&id(&b, "2026-12-21")).unwrap();
    assert_eq!(at_nine(&b).last().unwrap(), "12-17T09:00", "the changed day after it goes too");
    b.remove(&id(&b, "2026-12-07")).unwrap();
    assert!(at_nine(&b).is_empty() && !b.text().contains("## Shift"));
    b.remove("l1").unwrap();
    assert_eq!(b.blocks.len(), 1);
}

#[test]
fn an_event_goes_to_another_calendar() {
    let mut b = book::Book::parse(FILE);
    let one = b.take(&id(&b, "2026-12-10"), false, "n1").unwrap();
    let mut to = book::Book::new("uni", "Uni", "#33b679", false);
    for x in one { to.push(x); }
    assert!(!at_nine(&b).iter().any(|d| d.starts_with("12-10")));
    assert_eq!((to.one("n1").unwrap().start.as_str(), to.one("n1").unwrap().recurring_id.as_str()), ("2026-12-10T09:00:00+00:00", ""));
    for x in b.take(&id(&b, "2026-12-21"), true, "n2").unwrap() { to.push(x); }
    assert_eq!((at_nine(&b), at_nine(&to).len()), (vec!["12-07T09:00".into(), "12-14T09:00".into(), "12-17T09:00".into()], 7));
    assert_eq!(book::Book::parse(&to.text()), to);
}

#[test]
fn a_pause_is_one_line_and_its_days_do_not_show() {
    let mut b = book::Book::parse(FILE);
    let line = book::pause_text("2026-12-19", "2027-01-03").unwrap();
    let i = b.main(&id(&b, "2026-12-24")).unwrap();
    let before = b.text();
    b.blocks[i].add("pause", &line);
    let now = b.text();
    let added: Vec<&str> = now.lines().filter(|l| !before.lines().any(|x| x == *l)).collect();
    assert_eq!(added, ["- pause: 2026-12-19 to 2027-01-03"]);
    assert_eq!(at_nine(&b), ["12-07T09:00", "12-10T09:00", "12-14T09:00", "12-17T09:00", "01-04T09:00", "01-07T09:00"]);
    assert_eq!(b.blocks[i].pauses().len(), 1);
    assert!(b.blocks[i].take_out("pause", &line) && b.text() == before, "Undo puts every letter back");
    // One day, two pauses, and a day that he moved into the pause.
    b.blocks[i].add("pause", &book::pause_text("2026-12-10", "2026-12-10").unwrap());
    b.blocks[i].add("pause", &line);
    b.change(&id(&b, "2027-01-04"), &book::Change { when: book::parse_when("2027-01-03 09:00 to 17:00"), ..Default::default() }).unwrap();
    assert_eq!(at_nine(&b), ["12-07T09:00", "12-14T09:00", "12-17T09:00", "01-07T09:00"]);
    assert!(book::pause_text("2027-01-04", "2026-12-19").is_err() && book::pause_text("soon", "2026-12-19").is_err());
}

/// "I want to also be able to remove 1 event without removing its other weekly parts": one day, a stretch, from a day on, or all.
#[test]
fn a_repeat_loses_one_day_a_stretch_the_rest_or_all() {
    let whole = book::Book::parse(FILE);
    let from = |d: &str| chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").unwrap();
    // One day, by its own id: it is listed until it is over, and its id brings it back.
    let (mut b, had) = (whole.clone(), whole.left_out("s1", from("2026-12-01")).unwrap());
    let one = id(&b, "2026-12-14");
    b.skip(&one).unwrap();
    let now = b.left_out(&id(&b, "2026-12-24"), from("2026-12-01")).unwrap();
    assert_eq!((now.len(), now.contains(&(from("2026-12-14"), one.clone()))), (had.len() + 1, true), "{now:?}");
    assert!(!b.left_out("s1", from("2026-12-15")).unwrap().iter().any(|x| x.1 == one), "over");
    for (_, id) in b.left_out("s1", from("2000-01-01")).unwrap() { b.unskip(&id).unwrap(); }
    assert!(b.left_out("s1", from("2000-01-01")).unwrap().is_empty() && at_nine(&b).contains(&"12-14T09:00".to_string()));
    // All of it, by the id of the repeat: its changed days go with it, the rest of the file stays.
    let mut b = whole.clone();
    b.change(&id(&b, "2026-12-28"), &book::Change { title: Some("Shift, sale".into()), ..Default::default() }).unwrap();
    let out = b.remove("s1").unwrap();
    assert!(out.len() == 2 && !b.text().contains("## Shift") && b.text().contains("- id: l1\n"));
    assert!(b.left_out("s1", from("2026-12-01")).is_err() && b.left_out("l1", from("2026-12-01")).is_err());
}

/// "Until the 4th of January I don't have any work, we're on break."
#[test]
fn a_pause_by_words_finds_the_event_or_the_whole_calendar() {
    let work = || book::Book::parse(FILE);
    let uni = || book::Book::parse("# Uni\n\n- id: uni\n\n## Work group\n- when: 2026-12-08 13:00 to 14:00\n- zone: Europe/London\n- repeat: FREQ=WEEKLY\n- id: g\n\n## Álgebra lecture\n- when: 2026-10-08 13:00 to 14:00\n- zone: Europe/London\n- repeat: FREQ=WEEKLY;COUNT=3\n- id: a\n");
    let pause = |words: &str| { let mut b = [work(), uni()]; own::pause_in(b.iter_mut(), words, "2026-12-24", "2027-01-03").map(|got| (got.into_iter().map(|g| g.1).collect::<Vec<_>>(), b)) };
    let (got, b) = pause("work").unwrap();
    assert_eq!(got, ["s1", "g"], "all of the calendar Work, and what is called so");
    assert_eq!(at_nine(&b[0]), ["12-07T09:00", "12-10T09:00", "12-14T09:00", "12-17T09:00", "12-21T09:00", "01-04T09:00", "01-07T09:00"]);
    assert_eq!(b[0].text().matches("- pause: 2026-12-24 to 2027-01-03\n").count(), 1, "one line, and none on the lunch that does not repeat");
    assert_eq!(pause("the shift").map(|g| g.0).unwrap_or_default(), Vec::<String>::new());
    assert_eq!(pause("SHIFT").unwrap().0, ["s1"]);
    assert!(pause("algebra").is_err(), "it ended in October, so there is nothing to pause");
    assert!(pause("lunch").is_err() && pause("  ").is_err());
}

#[test]
fn a_repeat_keeps_its_own_clock_when_the_laptop_is_elsewhere() {
    // Nine in the morning in São Paulo is noon in London in winter, and one in summer.
    let b = book::Book::parse("# X\n\n- id: x\n\n## Call\n- when: 2026-03-02 09:00 to 10:00\n- zone: America/Sao_Paulo\n- repeat: FREQ=WEEKLY\n- id: c\n");
    let all = b.events(at("2026-03-01T00:00:00Z"), at("2026-04-30T00:00:00Z"));
    assert!(all.iter().all(|e| e.start.ends_with("T09:00:00-03:00") && e.zone == "America/Sao_Paulo"), "{all:?}");
    // London's own nine stays nine over the change of the clock.
    let b = book::Book::parse("# X\n\n- id: x\n\n## Shift\n- when: 2026-03-23 09:00 to 10:00\n- zone: Europe/London\n- repeat: FREQ=WEEKLY;COUNT=2\n- id: c\n");
    assert_eq!(b.events(at("2026-03-01T00:00:00Z"), at("2026-04-30T00:00:00Z")).iter().map(|e| e.start.as_str()).collect::<Vec<_>>(), ["2026-03-23T09:00:00+00:00", "2026-03-30T09:00:00+01:00"]);
}

/// Two computers saved the same calendar at once: every event of both shows, and what differs is said.
#[test]
fn two_versions_of_a_calendar_are_joined_event_by_event() {
    let dir = folder("joined");
    let block = |id: &str, title: &str, day: u32, more: &str| format!("## {title}\n- when: 2027-03-{day:02} 10:00 to 11:00\n- zone: Europe/London\n- id: {id}\n{more}\n");
    let head = "# Demo\n\n- id: demo\n- color: #7986cb\n- main: yes\n\n";
    let both = block("a", "Same", 1, "");
    std::fs::write(dir.join("Demo.md"), [head, &both, &block("b", "Only here", 2, ""), &block("c", "Old words", 3, "- changed: 2026-12-24T10:00:00Z\n"), &block("d", "Dentist", 4, ""), &block("e", "New here", 5, "- changed: 2026-12-24T12:00:00Z\n")].concat()).unwrap();
    std::fs::write(dir.join("Demo-LAPTOP.md"), [head, &both, &block("f", "Only there", 6, ""), &block("c", "New words", 3, "- changed: 2026-12-24T11:00:00Z\n"), &block("d", "Dentist", 14, ""), &block("e", "Old there", 5, "")].concat()).unwrap();
    let days = |c: &own::Cal| { let mut v: Vec<String> = c.book.events(at("2027-01-01T00:00:00Z"), at("2027-12-01T00:00:00Z")).iter().map(|e| format!("{} {}", &e.start[8..10], e.title)).collect(); v.sort(); v.join(", ") };
    const ALL: &str = "01 Same, 02 Only here, 03 New words, 04 Dentist, 05 New here, 06 Only there, 14 Dentist";
    let mut all = own::books_in(&dir).unwrap();
    assert_eq!((all.len(), days(&all[0]).as_str()), (1, ALL));
    let says = own::twice(&all);
    assert!(says.len() == 2 && says[0].contains("2 versions") && says[1].starts_with("“Dentist” on 14 March 2027 in Demo is not the same in both versions"), "{says:?}");
    let ids: std::collections::HashSet<String> = all[0].book.events(at("2027-01-01T00:00:00Z"), at("2027-12-01T00:00:00Z")).into_iter().map(|e| e.id).collect();
    assert_eq!(ids.len(), 7, "both dentists have a name of their own, or the page would hide one");
    // The second file cannot go: all stays, and it is joined again the next time without a third dentist.
    assert!(own::settle(&mut all[0], |_| Err("The disk is full".into())).is_err());
    let mut all = own::books_in(&dir).unwrap();
    assert_eq!((all[0].copies.len(), days(&all[0]).as_str()), (1, ALL));
    // The first change makes one file. A deleted event stays away then.
    own::settle(&mut all[0], |p| std::fs::rename(p, p.with_extension("bin")).map_err(|e| e.to_string())).unwrap();
    let mut all = own::books_in(&dir).unwrap();
    assert_eq!((all[0].copies.len(), days(&all[0]).as_str(), own::twice(&all).len()), (0, ALL, 1), "it still says that the dentist stands twice");
    let was = all[0].book.clone();
    all[0].book.remove("d-2").unwrap();
    all[0].book.change("b", &book::Change { title: Some("Only here, later".into()), ..Default::default() }).unwrap();
    all[0].book.stamp(&was, "2026-12-24T13:00:00Z");
    assert!(own::twice(&all).is_empty());
    let text = all[0].book.text();
    assert!(text.matches("- changed: 2026-12-24T13:00:00Z").count() == 1 && text.contains("- id: b\n- changed: 2026-12-24T13:00:00Z\n"), "only what changed says when: {text}");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A calendar that he could only read at Google stays so, also for Jarvis and for a new event.
#[test]
fn a_calendar_to_read_takes_no_change() {
    let mut b = book::Book::parse(FILE);
    assert!(b.calendar().writable);
    b.set_head("read only", "yes");
    let b = book::Book::parse(&b.text());
    assert!(!b.calendar().writable && b.text().contains("- read only: yes\n"));
    // Every way to change a file goes through `open`, which looks at it first. A new name is his own.
    let text = include_str!("own.rs").replace("\r\n", "\n");
    let opened = &text[text.find("fn open(").unwrap()..];
    assert!(opened.find("writable").unwrap() < opened.find("settle(").unwrap());
    for f in ["pub fn create(", "pub fn update(", "pub fn delete(", "pub fn undelete(", "pub fn end(", "pub fn pause(", "pub fn pause_off(", "pub fn pause_named("] {
        let body = text[text.find(f).unwrap()..].split("\n}\n").next().unwrap();
        assert!(body.contains("open(") || body.contains("save("), "{f}");
    }
}

/// 25 October 2026 in London: from half past midnight in summer time to half past one in winter time are two hours.
#[test]
fn an_event_over_the_clock_change_keeps_its_length() {
    let (a, z) = ("2026-10-25T00:30:00+01:00", "2026-10-25T01:30:00Z");
    let (w, zone) = own::when(a, z, false, "Europe/London", false).unwrap();
    let mut b = book::Book::new("x", "X", "#33b679", true);
    b.push(book::Block::new("n", "Night train", w, &zone));
    let e = book::Book::parse(&b.text()).one("n").unwrap();
    assert_eq!((at(&e.start), at(&e.end)), (at(a), at(z)), "{e:?}");
    // A repeat keeps the zone, or its days in summer would be an hour off.
    assert_eq!(own::when(a, z, false, "Europe/London", true).unwrap().1, "Europe/London");
    assert!(own::when(z, a, false, "Europe/London", false).is_err() && own::when("2026-12-02", "2026-12-02", true, "", false).is_err());
}

/// 29 March 2026 in London has no 01:30. That day of a repeat is an hour later, as long as the others, and can be changed.
#[test]
fn a_day_in_the_hour_that_spring_skips_is_whole() {
    let mut b = book::Book::parse("# X\n\n- id: x\n\n## Early\n- when: 2026-03-22 01:30 to 02:00\n- zone: Europe/London\n- repeat: FREQ=WEEKLY;COUNT=3\n- id: r\n");
    let days = b.events(at("2026-03-01T00:00:00Z"), at("2026-05-01T00:00:00Z"));
    assert_eq!((days.len(), days[1].start.as_str(), days[1].end.as_str()), (3, "2026-03-29T02:30:00+01:00", "2026-03-29T03:00:00+01:00"));
    assert_eq!(b.one(&days[1].id).unwrap().start, days[1].start);
    b.skip(&days[1].id).unwrap();
    assert_eq!(seen(&b, "2026-03-01T00:00:00Z", "2026-05-01T00:00:00Z"), ["2026-03-22T01:30 Early", "2026-04-05T01:30 Early"]);
}

/// Real files: a change is one save, a delete comes back from the bin with every letter.
#[test]
fn saves_go_to_the_files() {
    let dir = folder("files");
    std::fs::write(dir.join("Work.md"), FILE).unwrap();
    std::fs::write(dir.join("Work-LAPTOP.md"), FILE).unwrap();
    std::fs::write(dir.join("_google.json"), "{}").unwrap();
    std::fs::write(dir.join(own::MARK), "# The calendar\n\n- id: no calendar\n").unwrap();
    let all = own::books_in(&dir).unwrap();
    assert_eq!((all.len(), all[0].book.text().as_str()), (1, FILE), "a copy that OneDrive made is no second calendar, and the same event is one");
    assert!(all[0].path.ends_with("Work.md") && all[0].copies == [dir.join("Work-LAPTOP.md")] && all[0].book.twins().is_empty());
    assert_eq!(own::path_for(&dir, "Work").file_name().unwrap(), "Work (2).md");
    assert_eq!(own::path_for(&dir, "copied").file_name().unwrap(), "Calendar.md");
    assert_eq!(own::path_for(&dir, "a/b: c?").file_name().unwrap(), "ab c.md");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_note_keeps_the_line_that_came_in_meanwhile() {
    use super::own::both;
    assert_eq!(both("Bring the card", "Bring the card\nAsk for Sam", "Bring the card"), "Bring the card\nAsk for Sam");
    assert_eq!(both("Bring the card", "Bring the blue card", "Bring the card\nGate 4, from the phone"), "Bring the blue card\nGate 4, from the phone");
    assert_eq!(both("Bring the card", "", "Bring the card"), "", "taken out here");
    assert_eq!(both("", "Mine", "Mine"), "Mine", "the same words on both");
}

#[test]
fn an_event_that_is_only_said_gets_its_tag() {
    let mut all: Vec<Book> = [("alex@example.com", true), ("Uni", false), ("Work", false), ("Gym", false)].iter().map(|(n, main)| Book::new(&n.to_lowercase(), n, "#33b679", *main)).collect();
    let day = book::parse_when("2027-02-01 10:00 to 11:00").unwrap();
    all[3].push(Block::new("a", "Push day", day, "Europe/London"));
    let tag = |t: &str| own::tag_for(t, &all);
    for (said, want) in [("Maths lecture", Some("uni")), ("Late shift", Some("work")), ("push day", Some("gym")), ("Uni open day", Some("uni")), ("Dentist", None), ("Unicorn film", None), ("", None)] { assert_eq!(tag(said).as_deref(), want, "{said}"); }
    assert_eq!(all[0].calendar().name, "Personal", "an address is no tag");
    assert_eq!(all[1].calendar().name, "Uni");
}
