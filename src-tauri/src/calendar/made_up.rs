//! For tests only: LIFEOS_CALENDAR_MOCK makes this answer in place of Google, with made-up calendars round today. The copy
//! then runs on it, so a test window works on real files. It can only be read.

use super::{google::OFFLINE, secs, R};
use chrono::{Duration, Local, NaiveTime};
use serde_json::{json, Value};

pub fn on() -> bool { std::env::var_os("LIFEOS_CALENDAR_MOCK").is_some() }

/// (id, calendar, title, day from today, start, end, how many days it repeats). An hour of 24 or more is on the next day.
type Made = (u32, &'static str, &'static str, i64, (u32, u32), (u32, u32), u32);
const TIMED: &[Made] = &[
    (1, "demo", "Deep work: Life OS", 0, (9, 0), (10, 30), 0), (2, "uni", "Algorithms lecture", 0, (11, 0), (12, 0), 0), (3, "demo", "Coffee with Sam", 0, (11, 30), (12, 15), 0),
    (4, "demo", "Lunch", 0, (13, 0), (13, 45), 0), (5, "uni", "Problem sheet 7", 0, (15, 0), (16, 30), 0), (6, "gym", "Push day", 0, (18, 0), (19, 15), 0), (7, "demo", "Call Mum", 0, (20, 30), (20, 45), 0),
    (8, "uni", "Seminar", 1, (10, 0), (11, 0), 0), (9, "gym", "Legs", 1, (17, 30), (18, 30), 0), (11, "uni", "Lab report due", -2, (9, 0), (10, 0), 0), (12, "demo", "Dentist", 3, (8, 30), (9, 15), 0),
    (13, "gym", "Pull day", 3, (18, 0), (19, 0), 0), (14, "demo", "Film night", 5, (20, 0), (23, 0), 0), (15, "uni", "Exam prep", 8, (10, 0), (12, 30), 0), (16, "demo", "Late call", 9, (23, 0), (24, 30), 0),
    (17, "gym", "Legs", 15, (17, 30), (18, 30), 0),
    (30, "gym", "Morning run", 1, (7, 0), (7, 45), 5),
    // A night shift every day: each lasts two calendar days, so together they touch for a week. Never a Year period.
    (40, "uni", "Night shift", 1, (22, 0), (32, 0), 6),
];
/// (id, title, first day, the day after the last one)
const WHOLE: &[(u32, &str, i64, i64)] = &[(10, "Bin day", 0, 1), (18, "Trip to Porto", 2, 5), (19, "Christmas holiday", 2, 16), (20, "-Exam season", 24, 34), (21, "*Mum", 20, 21)];

pub fn answer(path: &[&str], query: &[(&str, &str)]) -> R<Value> {
    let q = |k: &str| query.iter().find(|(n, _)| *n == k).map(|(_, v)| *v);
    match path {
        ["users", "me", "calendarList"] => {
            let c = |id: &str, name: &str, color: &str, primary: bool| json!({ "id": id, "summary": name, "backgroundColor": color, "primary": primary, "accessRole": "owner" });
            Ok(json!({ "items": [c("demo", "Demo", "#7986cb", true), c("uni", "Uni", "#33b679", false), c("gym", "Gym", "#f6bf26", false)] }))
        }
        ["calendars", cal, "events"] => {
            if q("updatedMin").is_some() { return Ok(json!({ "items": [] })); }
            let days = q("singleEvents") == Some("true");
            let zone = super::zones::here();
            let today = Local::now().date_naive();
            let at = |day: i64, (h, m): (u32, u32)| (today + Duration::days(day + i64::from(h / 24))).and_time(NaiveTime::from_hms_opt(h % 24, m, 0).unwrap_or_default());
            let time = |t: chrono::NaiveDateTime| json!({ "dateTime": super::zones::rfc(&zone, super::zones::moment(&zone, t)), "timeZone": zone });
            let mut items = vec![];
            for &(n, of, title, day, a, z, repeat) in TIMED.iter().filter(|e| e.1 == *cal) {
                for i in 0..if days { repeat.max(1) } else { 1 } {
                    let (a, z) = (at(day + i64::from(i), a), at(day + i64::from(i), z));
                    let mut e = json!({ "id": format!("mock-{n}"), "status": "confirmed", "summary": title, "start": time(a), "end": time(z) });
                    if repeat > 0 && days { e["recurringEventId"] = json!(format!("mock-{n}")); e["id"] = json!(format!("mock-{n}_{i}")); }
                    if repeat > 0 && !days { e["recurrence"] = json!([format!("RRULE:FREQ=DAILY;COUNT={repeat}")]); }
                    let _ = of;
                    items.push(e);
                }
            }
            let date = |day: i64| json!({ "date": (today + Duration::days(day)).format("%Y-%m-%d").to_string() });
            if *cal == "demo" { items.extend(WHOLE.iter().map(|(n, title, a, z)| json!({ "id": format!("mock-{n}"), "summary": title, "start": date(*a), "end": date(*z) }))); }
            let edge = |v: &Value| v["dateTime"].as_str().or(v["date"].as_str()).and_then(secs).unwrap_or_default();
            if let Some(to) = q("timeMax").and_then(secs) { items.retain(|e| edge(&e["start"]) < to); }
            if let Some(from) = q("timeMin").and_then(secs) { items.retain(|e| edge(&e["end"]) > from); }
            Ok(json!({ "items": items, "timeZone": zone }))
        }
        _ => Err(OFFLINE.into()),
    }
}
