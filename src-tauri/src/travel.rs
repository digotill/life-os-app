//! Plans for a trip, or for the town he is in, that Claude makes with the web (online.rs): what he wants to do, each at the day and
//! hour that is best for it, or ideas of its own. Life OS brings the facts that Claude would guess: the hours of sun, wind and rain
//! from open-meteo.com, and when the sun rises and sets.
//! What goes out: the place, the dates, the words he typed, and the names and times of what is in the plan already. Never his notes of
//! the trip, his calendar or his files.

use crate::claude::Kind;
use crate::home::ymd;
use crate::life::Step;
use crate::online::{Found, Look};
use crate::updates::{net, places};
use chrono::{Days, Local, NaiveDate, NaiveDateTime, Timelike};
use serde_json::{json, Value};

type R<T> = Result<T, String>;

const RULES: &str = "You plan things to do for one person, in the place and between the dates they give.\n\
When they name things they want to do, give one thing for each of them, all of them, and say in the note when one cannot be done. When they ask for ideas, or name nothing, give ideas of your own that fit the place, the season and who they are with: some famous, some that most visitors miss, some that cost nothing.\n\
Every thing gets the best day and time for it, and why says what makes it the best. Think of all of this:\n\
- When it is quiet. Look up when the place is full and when it opens and closes on that very day, also on public holidays.\n\
- The sky. A view needs a clear sky and good light. A swim needs sun. Something they want windy goes to the hours with the strongest wind.\n\
- Sunrise and sunset. When something is best at sunset, be there half an hour before the time in the facts.\n\
- The way. Things near each other go on one day, with time to eat and to get from one to the next. Nothing at the time of something that is in the plan already.\n\
- Safety. Where something can be dangerous, say in tip what to look at first, such as the tide or going there after dark.\n\
The weather facts come from the app. Trust them over a web page. When they are typical for the season and no forecast, say \"usually\" and not \"will be\".\n\
day is YYYY-MM-DD and inside the dates, start and end are HH:MM in local time. title is the thing in a few words, place is its name as a map knows it. why is one or two short sentences. tip is one short sentence on what to book, bring or pay, or empty. Give the things in the order of their time. They wait for this: do not search for what you know well, and look up several things at once.";

const PEOPLE: usize = 4000;

/// The words of the question. `facts` is the weather, or empty.
fn about(place: &str, from: NaiveDate, to: NaiveDate, now: NaiveDateTime, wish: &str, ideas: bool, plan: &[Step], facts: &str) -> String {
    let wish = wish.trim();
    let mut t = format!("Place: {place}\nDates: {} to {}\nNow it is {}.\n", from.format("%A %Y-%m-%d"), to.format("%A %Y-%m-%d"), now.format("%A %Y-%m-%d %H:%M"));
    t += &match (ideas, wish.is_empty()) {
        (true, true) => "\nGive me ideas for what to do there.\n".to_string(),
        (true, false) => format!("\nGive me ideas for what to do there. What I say about it:\n{wish}\n"),
        (false, _) => format!("\nWhat I want to do:\n{wish}\n"),
    };
    let have: String = plan.iter().filter(|s| !s.title.is_empty() && !s.day.is_empty()).map(|s| format!("- {} {}{} {}\n", s.day, s.start, if s.end.is_empty() { String::new() } else { format!("-{}", s.end) }, s.title)).collect();
    if !have.is_empty() { t += &format!("\nIn the plan already, so do not give these again:\n{have}"); }
    let loose: String = plan.iter().filter(|s| !s.title.is_empty() && s.day.is_empty() && !s.done).map(|s| format!("- {}\n", s.title)).collect();
    if !loose.is_empty() { t += &format!("\nLoose ideas of mine, without a day yet. Give one again only to put it on a day, and then with exactly this name:\n{loose}"); }
    if facts.is_empty() { t += "\nThe app has no weather for this place. Look it up when it matters.\n"; } else { t += &format!("\nWeather facts:\n{facts}"); }
    t
}

/// The days that open-meteo can tell ahead.
const AHEAD: u64 = 15;
const HOURLY: &str = "temperature_2m,cloud_cover,precipitation,wind_speed_10m,wind_gusts_10m";

/// The address that tells the hours from one day to another, of the forecast or of days that are over.
pub(crate) fn weather_url(lat: f64, lon: f64, from: NaiveDate, to: NaiveDate, over: bool) -> String {
    net::with(if over { "https://archive-api.open-meteo.com/v1/archive" } else { "https://api.open-meteo.com/v1/forecast" }, &[
        ("latitude", &lat.to_string()), ("longitude", &lon.to_string()), ("hourly", HOURLY), ("daily", "sunrise,sunset"), ("timezone", "auto"),
        ("start_date", &from.to_string()), ("end_date", &to.to_string()),
    ])
}

/// The answer as short lines, one for each day, with every second hour from 6 to 22. None when it holds no hours.
fn table(v: &Value) -> Option<Vec<String>> {
    let at = |s: &str| NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M").ok();
    let num = |name: &str, i: usize| v["hourly"][name].get(i).and_then(Value::as_f64);
    let mut out: Vec<(NaiveDate, String)> = vec![];
    for (i, t) in v["hourly"]["time"].as_array()?.iter().enumerate() {
        let Some(t) = t.as_str().and_then(at) else { continue };
        if out.last().is_none_or(|(d, _)| *d != t.date()) {
            let sun = |name: &str| v["daily"]["time"].as_array().and_then(|d| d.iter().position(|d| d.as_str() == Some(&t.date().to_string()))).and_then(|i| v["daily"][name][i].as_str().and_then(at)).map_or("?".into(), |t| t.format("%H:%M").to_string());
            out.push((t.date(), format!("{}: sunrise {}, sunset {}.", t.date().format("%A %Y-%m-%d"), sun("sunrise"), sun("sunset"))));
        }
        if t.hour() < 6 || t.hour() > 22 || t.hour() % 2 == 1 { continue; }
        let (Some(temp), Some(wind)) = (num("temperature_2m", i), num("wind_speed_10m", i)) else { continue };
        let rain = num("precipitation", i).unwrap_or(0.0);
        out.last_mut()?.1 += &format!(" {:02}h {temp:.0}° cloud {:.0}% wind {wind:.0}, gusts {:.0}{};", t.hour(), num("cloud_cover", i).unwrap_or(0.0), num("wind_gusts_10m", i).unwrap_or(wind), if rain >= 0.1 { format!(", rain {rain:.1} mm") } else { String::new() });
    }
    (!out.is_empty()).then(|| out.into_iter().map(|(_, l)| l).collect())
}

/// The facts for these days: the forecast as far as it goes, and for later days how the same days were in the last two years.
pub(crate) fn facts(lat: f64, lon: f64, from: NaiveDate, to: NaiveDate, today: NaiveDate, get: &dyn Fn(&str) -> R<Value>) -> String {
    let (mut out, last) = (String::new(), today + Days::new(AHEAD));
    if from <= last {
        let end = to.min(last);
        if let Some(l) = get(&weather_url(lat, lon, from, end, false)).ok().and_then(|v| table(&v)) { out += &format!("The forecast, wind in km/h:\n{}\n", l.join("\n")); }
    }
    if to > last {
        let from = from.max(last + Days::new(1));
        for back in 1..=2 {
            let year = |d: NaiveDate| chrono::Datelike::with_year(&d, chrono::Datelike::year(&d) - back).unwrap_or(d - Days::new(365 * back as u64));
            // the archive is some days behind
            let (a, b) = (year(from), year(to.min(from + Days::new(9))));
            if b + Days::new(7) > today { continue; }
            if let Some(l) = get(&weather_url(lat, lon, a, b, true)).ok().and_then(|v| table(&v)) { out += &format!("No forecast reaches later days yet. How the same days were {}, as a sign of what is typical, wind in km/h. Sunrise and sunset are nearly the same each year:\n{}\n", if back == 1 { "one year before" } else { "two years before" }, l.join("\n")); }
        }
    }
    out
}

pub(crate) fn text() -> Value { json!({ "type": "string" }) }

/// A thing of the answer as a line of the plan. A day outside the dates or a time that is none goes, the thing stays.
pub(crate) fn step(v: &Value, from: NaiveDate, to: NaiveDate) -> Option<Step> {
    let s = |k: &str| v[k].as_str().unwrap_or("").to_string();
    let day = ymd(&s("day")).filter(|d| *d >= from && *d <= to).map(|d| d.to_string()).unwrap_or_default();
    let one = Step { day, start: s("start"), end: s("end"), title: s("title"), place: s("place"), why: s("why"), tip: s("tip"), link: s("link"), ..Step::default() }.tidy();
    (!one.title.is_empty()).then_some(one)
}

/// `file` is the trip, or empty for a plan at home. `place` is where; at home the town of the settings when it is empty.
#[tauri::command(async)]
pub fn travel_plan(id: String, file: String, place: String, from: String, to: String, wish: String, ideas: bool) -> R<Found> {
    if wish.chars().count() > PEOPLE { return Err("That is too long. Keep it under 4,000 letters.".into()); }
    if !ideas && wish.trim().is_empty() { return Err("Say first what you want to do.".into()); }
    let settings = crate::settings::read();
    let place = Some(crate::home::clean(&place)).filter(|p| !p.is_empty()).unwrap_or_else(|| places::town(&settings));
    if place.is_empty() { return Err("Say where first.".into()); }
    let now = Local::now().naive_local();
    let (from, to) = days(&from, &to, now.date())?;
    let plan = if file.is_empty() { vec![] } else { crate::life::read_trips_in(&crate::notes::root())?.into_iter().find(|t| t.file == file).ok_or("That trip is gone. Reload.")?.steps };
    let look = |facts: &str, near: Option<(String, String)>| Look {
        kind: Kind::Trips, rules: RULES, about: about(&place, from, to, now, &wish, ideas, &plan, facts), most: 12, searches: 8, pages: 6, near,
        early: Some(Box::new(move |v| step(v, from, to).and_then(|s| serde_json::to_value(s).ok()))),
        item: json!({ "title": text(), "day": text(), "start": text(), "end": text(), "place": text(), "why": text(), "tip": text(), "link": text() }),
    };
    crate::claude::door()?; // no key: say that before the weather is asked
    let city = places::search(&place).ok();
    let facts = city.as_ref().map(|c| facts(c.lat, c.lon, from, to, now.date(), &|u| net::json(&net::get("travel-weather.json", u, 2)?))).unwrap_or_default();
    let got = look(&facts, city.map(|c| (c.name, c.country))).run(&id)?;
    Ok(Found { items: got.items.iter().filter_map(|v| step(v, from, to)).filter_map(|s| serde_json::to_value(s).ok()).collect(), note: got.note })
}

/// The time zone of a place, so its hours stand right in the calendar at home. Empty when nobody knows the place.
#[tauri::command(async)]
pub fn travel_zone(place: String) -> String { places::search(&place).map(|c| c.zone).unwrap_or_default() }

/// The days to plan: from today on, two weeks at most. No dates: the week from today.
fn days(from: &str, to: &str, today: NaiveDate) -> R<(NaiveDate, NaiveDate)> {
    let from = ymd(from).unwrap_or(today).max(today);
    let to = ymd(to).unwrap_or(from + Days::new(6));
    if to < from { return Err("These days are over.".into()); }
    Ok((from, to.min(from + Days::new(20))))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn d(s: &str) -> NaiveDate { ymd(s).unwrap() }

    fn answer(day: &str) -> Value {
        let hours: Vec<String> = (0..24).map(|h| format!("{day}T{h:02}:00")).collect();
        let all = |n: f64| vec![n; 24];
        json!({ "hourly": { "time": hours, "temperature_2m": all(21.6), "cloud_cover": all(10.0), "precipitation": all(0.0), "wind_speed_10m": (0..24).map(f64::from).collect::<Vec<_>>(), "wind_gusts_10m": all(41.0) },
            "daily": { "time": [day], "sunrise": [format!("{day}T06:30")], "sunset": [format!("{day}T20:40")] } })
    }

    #[test]
    fn the_hours_become_short_lines() {
        let l = table(&answer("2027-05-10")).unwrap();
        assert_eq!(l.len(), 1);
        assert!(l[0].starts_with("Monday 2027-05-10: sunrise 06:30, sunset 20:40. 06h 22° cloud 10% wind 6, gusts 41; 08h"), "{}", l[0]);
        assert!(l[0].ends_with("22h 22° cloud 10% wind 22, gusts 41;") && !l[0].contains("07h"));
        for bad in [json!({}), json!({ "hourly": { "time": [] } }), json!({ "error": true })] { assert_eq!(table(&bad), None); }
    }

    #[test]
    fn a_near_trip_gets_the_forecast_and_a_far_one_the_years_before() {
        let asked = std::cell::RefCell::new(vec![]);
        let get = |u: &str| { asked.borrow_mut().push(u.to_string()); Ok(answer("2027-05-10")) };
        let t = facts(38.7, -9.1, d("2027-05-08"), d("2027-05-20"), d("2027-04-27"), &get);
        assert!(t.contains("The forecast") && t.contains("one year before") && t.contains("two years before"));
        let a = asked.borrow();
        assert_eq!(a.len(), 3);
        assert!(a[0].contains("/v1/forecast") && a[0].contains("start_date=2027-05-08&end_date=2027-05-12"), "{}", a[0]);
        assert!(a[1].contains("archive-api") && a[1].contains("start_date=2026-05-13&end_date=2026-05-20"), "{}", a[1]);
        assert_eq!(facts(1.0, 1.0, d("2027-04-27"), d("2027-04-28"), d("2027-04-27"), &|_| Err("no".into())), "");
    }

    #[test]
    fn only_what_he_typed_and_the_plan_goes_out() {
        let plan = [Step { day: "2027-05-09".into(), start: "18:00".into(), title: "Dinner".into(), why: "a private reason".into(), ..Step::default() }, Step { title: "Swim".into(), ..Step::default() }];
        let t = about("Lisbon", d("2027-05-08"), d("2027-05-12"), d("2027-04-27").and_hms_opt(9, 5, 0).unwrap(), "see the peacocks", false, &plan, "");
        assert!(t.contains("Saturday 2027-05-08 to Wednesday 2027-05-12") && t.contains("Tuesday 2027-04-27 09:05") && t.contains("see the peacocks") && t.contains("- 2027-05-09 18:00 Dinner\n") && t.contains("Loose ideas") && t.contains("- Swim\n") && !t.contains("private reason"));
        assert!(about("Lisbon", d("2027-05-08"), d("2027-05-08"), d("2027-04-27").and_hms_opt(9, 5, 0).unwrap(), " ", true, &[], "x").contains("Give me ideas"));
    }

    #[test]
    fn a_wrong_day_or_time_goes_and_the_thing_stays() {
        let of = |day: &str, start: &str| step(&json!({ "title": "The  Castle · early", "day": day, "start": start, "end": "25:00", "place": "Alfama", "why": "Quiet.", "tip": "", "link": "" }), d("2027-05-08"), d("2027-05-12")).unwrap();
        let s = of("2027-05-09", "8:00");
        assert_eq!((s.day.as_str(), s.start.as_str(), s.end.as_str(), s.title.as_str()), ("2027-05-09", "08:00", "", "The Castle - early"));
        assert_eq!(of("2027-02-09", "soon").day, "");
        assert_eq!(step(&json!({ "title": " " }), d("2027-05-08"), d("2027-05-12")), None);
    }

    #[test]
    fn days_that_are_over_are_not_planned() {
        let t = d("2027-04-27");
        assert_eq!(days("2026-12-20", "2027-05-02", t).unwrap(), (t, d("2027-05-02")));
        assert_eq!(days("", "", t).unwrap(), (t, d("2027-05-03")));
        assert!(days("2026-12-01", "2026-12-05", t).is_err());
    }
}
