//! Three ideas for a date, when "Plan a date" is due in Self-care: near the town he is in, on evenings that are free, and right for the
//! weather. Claude looks them up (online.rs). Without a key they come from the list below, with a link that finds the place on a map.
//! What goes out: the town, the free hours that the page found, the weather and the ideas shown before. Never a name, or what is in the calendar.

use crate::claude::Kind;
use crate::home::ymd;
use crate::online::{Found, Look};
use crate::travel::{facts, step, text, weather_url};
use crate::updates::{net, places};
use chrono::{Days, Local, NaiveDate, NaiveTime};
use serde_json::{json, Value};

type R<T> = Result<T, String>;

const RULES: &str = "You find ideas for a date for two people, in or near the town they give.\n\
Give exactly three ideas, each on another one of the free evenings and inside its hours, and as different from each other as you can: something to do together, something nice to eat or drink, something most people there miss. At least one costs little or nothing.\n\
- Real places that are open on that very day at that hour. Look it up on the page of the place itself, also when they close for a holiday.\n\
- The weather facts come from the app, trust them over a web page. Outside only when it is dry then and not too cold or windy, else inside.\n\
- At most 45 minutes away with public transport.\n\
- Give a price only as the page says it.\n\
day is YYYY-MM-DD, start and end are HH:MM in local time. title is the idea in a few words, place is its name as a map knows it. why is one or two short sentences, with what makes it right for that evening. tip is one short sentence on what to book or what it costs, or empty. link is the page of the place.";

#[derive(serde::Deserialize, Clone)]
pub struct Free { day: String, start: String, end: String }

fn clock(s: &str) -> Option<NaiveTime> { NaiveTime::parse_from_str(s, "%H:%M").ok() }

/// The evenings that can be used, in order: a day of the next two weeks, and an end after the start.
fn good(free: Vec<Free>, today: NaiveDate) -> Vec<(NaiveDate, NaiveTime, NaiveTime)> {
    let mut out: Vec<_> = free.iter().filter_map(|f| Some((ymd(&f.day)?, clock(&f.start)?, clock(&f.end)?))).filter(|(d, a, b)| *d >= today && *d <= today + Days::new(14) && a < b).collect();
    out.sort();
    out.dedup_by_key(|f| f.0);
    out
}

fn about(town: &str, free: &[(NaiveDate, NaiveTime, NaiveTime)], seen: &[String], facts: &str) -> String {
    let evenings: String = free.iter().map(|(d, a, b)| format!("- {} from {} to {}\n", d.format("%A %Y-%m-%d"), a.format("%H:%M"), b.format("%H:%M"))).collect();
    let mut t = format!("Town: {town}\nFree evenings:\n{evenings}");
    if !seen.is_empty() { t += &format!("\nShown already, so give others:\n{}", seen.iter().map(|s| format!("- {s}\n")).collect::<String>()); }
    if facts.is_empty() { t += "\nThe app has no weather for this place. Look it up.\n"; } else { t += &format!("\nWeather facts:\n{facts}"); }
    t
}

/// Only what lies in a free evening can go into the calendar. An end that is missing or too late becomes the end of the evening.
fn inside(v: &Value, free: &[(NaiveDate, NaiveTime, NaiveTime)]) -> Option<Value> {
    let mut s = step(v, free.first()?.0, free.last()?.0)?;
    let (_, from, to) = free.iter().find(|f| f.0.to_string() == s.day)?;
    let start = clock(&s.start).filter(|t| t >= from && t < to)?;
    s.end = clock(&s.end).filter(|t| *t > start && t <= to).unwrap_or(*to).format("%H:%M").to_string();
    serde_json::to_value(s).ok()
}

// ---- Without Claude ----
/// What it is, the words for the map, a line about it.
type Own = (&'static str, &'static str, &'static str);
const OUTSIDE: [Own; 5] = [
    ("Walk where the lights are", "viewpoint", "Go up somewhere high and look at the town by night."),
    ("Street food together", "street food market", "Share three small things and pick the best one."),
    ("Walk by the water", "riverside walk", "Take something warm to drink with you."),
    ("Mini golf", "outdoor mini golf", "The one who loses pays for dessert."),
    ("A park, then a café", "park with a cafe", "Go slowly, and leave the phones in the pocket."),
];
const INSIDE: [Own; 8] = [
    ("A museum that is open late", "museum open late", "Each picks one thing for the other to look at."),
    ("A film and dessert", "independent cinema", "One picks the film, the other the dessert."),
    ("Board games in a café", "board game cafe", "Most have hundreds, and somebody who explains them."),
    ("A kitchen you have never tried", "small restaurants", "Pick a country neither of you has eaten from."),
    ("Bowling", "bowling", "Nobody needs to be good at it."),
    ("Live music in a small place", "live jazz", "Go early for a good table."),
    ("Paint a cup or a plate", "pottery painting", "You take home what the other one made."),
    ("Climb a wall together", "indoor climbing", "The first time is with a teacher."),
];

/// The rain of these hours in millimetres. None when the forecast does not say.
fn rain(v: &Value, (day, from, to): (NaiveDate, NaiveTime, NaiveTime)) -> Option<f64> {
    use chrono::Timelike;
    let times = v["hourly"]["time"].as_array()?;
    let hours: Vec<f64> = (from.hour()..=to.hour()).filter_map(|h| { let t = format!("{day}T{h:02}:00"); times.iter().position(|x| x.as_str() == Some(&t)).and_then(|i| v["hourly"]["precipitation"][i].as_f64()) }).collect();
    (!hours.is_empty()).then(|| hours.iter().sum())
}

/// Three from the lists on three evenings, the dry ones first. `turn` moves the lists on, so that next time brings others.
fn own(town: &str, free: &[(NaiveDate, NaiveTime, NaiveTime)], seen: &[String], weather: &Value, turn: usize) -> Vec<Value> {
    let mut evenings: Vec<_> = free.iter().map(|f| (*f, rain(weather, *f))).collect();
    evenings.sort_by_key(|(_, r)| r.is_none_or(|r| r >= 0.3)); // stable: the sooner one first
    let (mut out, mut used): (Vec<Value>, Vec<&str>) = (vec![], vec![]);
    for (n, ((day, from, to), wet)) in evenings.into_iter().take(3).enumerate() {
        let dry = wet.is_some_and(|r| r < 0.3) && n < 2; // one of the three is always inside
        let list: &[Own] = if dry { &OUTSIDE } else { &INSIDE };
        let mut turned = (0..list.len()).map(|i| list[(i + turn) % list.len()]).filter(|o| !used.contains(&o.0));
        let Some(o) = turned.clone().find(|o| !seen.iter().any(|s| s == o.0)).or_else(|| turned.next()) else { continue };
        used.push(o.0);
        let start = from.max(NaiveTime::from_hms_opt(19, 0, 0).unwrap_or(from)).min(to - chrono::Duration::hours(2)).max(from);
        let sky = match wet { Some(_) if dry => "It stays dry that evening. ", Some(r) if r >= 0.3 => "It rains then, and this is inside. ", _ => "" };
        let link = net::with("https://www.google.com/maps/search/", &[("api", "1"), ("query", &format!("{} in {town}", o.1))]);
        out.push(json!({ "day": day.to_string(), "start": start.format("%H:%M").to_string(), "end": to.min(start + chrono::Duration::minutes(150)).max(start).format("%H:%M").to_string(),
            "title": o.0, "place": "", "why": format!("{sky}{}", o.2), "tip": "", "link": link }));
    }
    out.sort_by_key(|v| v["day"].as_str().unwrap_or("").to_string());
    out
}

#[tauri::command(async)]
pub fn date_ideas(id: String, free: Vec<Free>, seen: Vec<String>) -> R<Found> {
    let now = Local::now().date_naive();
    let free = good(free, now);
    let (Some(first), Some(last)) = (free.first(), free.last()) else { return Err("No evening is free in the next two weeks.".into()) };
    let seen: Vec<String> = seen.iter().rev().take(30).map(|s| s.chars().take(100).collect()).collect();
    let town = places::town(&crate::settings::read());
    if town.is_empty() { return Err("Life OS does not know your town yet. Pick it in Updates, beside the weather.".into()); }
    let city = places::search(&town).ok();
    let get = |u: &str| net::json(&net::get("travel-weather.json", u, 2)?);
    if crate::claude::door().is_err() {
        let weather = city.and_then(|c| get(&weather_url(c.lat, c.lon, first.0, last.0, false)).ok()).unwrap_or_default();
        let turn = seen.len() + chrono::Datelike::iso_week(&now).week() as usize;
        return Ok(Found { items: own(&town, &free, &seen, &weather, turn), note: "These come from Life OS itself, and the link finds a place near you. With Claude they are real places that are open then.".into() });
    }
    let facts = city.as_ref().map(|c| facts(c.lat, c.lon, first.0, last.0, now, &get)).unwrap_or_default();
    let got = Look {
        kind: Kind::Trips, rules: RULES, about: about(&town, &free, &seen, &facts), most: 3, searches: 4, pages: 4, near: city.map(|c| (c.name, c.country)), early: None,
        item: json!({ "title": text(), "day": text(), "start": text(), "end": text(), "place": text(), "why": text(), "tip": text(), "link": text() }),
    }.run(&id)?;
    Ok(Found { items: got.items.iter().filter_map(|v| inside(v, &free)).collect(), note: got.note })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn free() -> Vec<(NaiveDate, NaiveTime, NaiveTime)> {
        let f = |day: &str, start: &str, end: &str| Free { day: day.into(), start: start.into(), end: end.into() };
        good(vec![f("2026-12-31", "18:00", "23:00"), f("2026-12-29", "18:00", "21:00"), f("2026-12-29", "19:00", "21:00"), f("2027-03-01", "18:00", "23:00"), f("2026-12-30", "22:00", "20:00"), f("2027-01-02", "20:30", "23:00"), f("nothing", "18:00", "x")], ymd("2026-12-28").unwrap())
    }

    #[test]
    fn only_a_free_evening_can_be_used() {
        assert_eq!(free().iter().map(|f| f.0.to_string()).collect::<Vec<_>>(), ["2026-12-29", "2026-12-31", "2027-01-02"]);
        let idea = |day: &str, start: &str, end: &str| inside(&json!({ "title": "Jazz", "day": day, "start": start, "end": end }), &free()).map(|v| format!("{}-{}", v["start"].as_str().unwrap(), v["end"].as_str().unwrap()));
        assert_eq!(idea("2026-12-29", "19:00", "20:30").as_deref(), Some("19:00-20:30"));
        assert_eq!(idea("2026-12-29", "19:00", "23:30").as_deref(), Some("19:00-21:00"), "it ends when the next thing begins");
        assert_eq!((idea("2026-12-29", "16:00", "17:00"), idea("2026-12-30", "19:00", "20:00"), idea("2026-12-31", "", "")), (None, None, None));
    }

    #[test]
    fn without_claude_the_weather_picks_inside_or_outside() {
        let hours: Vec<String> = ["2026-12-29", "2026-12-31"].iter().flat_map(|d| (0..24).map(move |h| format!("{d}T{h:02}:00"))).collect();
        let wet: Vec<f64> = (0..48).map(|i| if i < 24 { 1.0 } else { 0.0 }).collect();
        let sky = json!({ "hourly": { "time": hours, "precipitation": wet } });
        let got = own("Porto", &free(), &[], &sky, 0);
        let names: Vec<&str> = got.iter().map(|v| v["title"].as_str().unwrap()).collect();
        assert_eq!(names, [INSIDE[0].0, OUTSIDE[0].0, INSIDE[1].0]);
        assert!(got[0]["why"].as_str().unwrap().contains("rains") && got[1]["why"].as_str().unwrap().contains("dry") && !got[2]["why"].as_str().unwrap().contains("rain"));
        assert!(got[0]["link"].as_str().unwrap().contains("Porto"));
        assert_eq!(got.iter().map(|v| format!("{}-{}", v["start"].as_str().unwrap(), v["end"].as_str().unwrap())).collect::<Vec<_>>(), ["19:00-21:00", "19:00-21:30", "20:30-23:00"]);
        let seen: Vec<String> = names.iter().map(|n| n.to_string()).collect();
        assert!(own("Porto", &free(), &seen, &sky, 0).iter().all(|v| !names.contains(&v["title"].as_str().unwrap())), "others the next time");
    }

    #[test]
    fn the_question_holds_free_hours_and_no_more() {
        let t = about("Porto", &free(), &["Jazz".into()], "");
        assert!(t.contains("Tuesday 2026-12-29 from 18:00 to 21:00") && t.contains("- Jazz") && t.contains("Town: Porto"));
    }
}
