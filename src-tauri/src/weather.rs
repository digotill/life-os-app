//! The weather from open-meteo.com, in two forms.
//! `weather()` is the line on Overview: today where the user is, the first city of Updates. No town, no request. The answer is kept
//! for an hour in `weather.json` next to the settings. Every failure is silent: no weather line.
//! `cities()` is the weather of the page Updates: now, 24 hours, 7 days, a sentence on rain and one on sun, air, wind or frost.
//! Only a place rounded to about 10 km leaves. The town's name is asked once.

use crate::updates::places;
use chrono::{NaiveDate, NaiveDateTime, TimeDelta, Timelike};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::sync::LazyLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

static AGENT: LazyLock<ureq::Agent> = LazyLock::new(|| ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(4))).build().into());

fn get(url: &str, params: &[(&str, &str)]) -> Option<Value> {
    let url = url::Url::parse_with_params(url, params).ok()?;
    AGENT.get(url.as_str()).call().ok()?.body_mut().read_json().ok()
}

/// The town's place from the geocoding answer.
fn place(v: &Value) -> Option<(f64, f64)> {
    let r = v.get("results")?.get(0)?;
    Some((r.get("latitude")?.as_f64()?, r.get("longitude")?.as_f64()?))
}

/// The place of a town, from the last answer or from the search. Two decimals of a degree are a neighbourhood, one is a town.
fn place_of(town: &str, kept: Option<&Value>) -> Option<(f64, f64)> {
    let old = kept.filter(|c| c["town"] == town).and_then(|c| Some((c["place"][0].as_f64()?, c["place"][1].as_f64()?)));
    old.or_else(|| place(&get("https://geocoding-api.open-meteo.com/v1/search", &[("name", town), ("count", "1")])?).map(|(a, b)| (round(a), round(b))))
}
pub fn round(n: f64) -> f64 { (n * 10.0).round() / 10.0 }

/// Where he is: the first of his cities, with its place, else the town he typed that has no place yet.
fn whereabouts(settings: &Value, zone: &str) -> Option<(String, Option<(f64, f64)>)> {
    let town = places::town(settings);
    let cities = places::saved(settings);
    if town.is_empty() { return None; }
    if !cities.first().is_some_and(|c| c.name.eq_ignore_ascii_case(&town)) { return Some((town, None)); }
    let (cities, _) = places::ordered(cities, zone);
    cities.into_iter().next().map(|c| (c.name, Some((c.lat, c.lon))))
}

/// `{temp, max, min, code}` from the forecast answer.
fn today(v: &Value) -> Option<Value> {
    let first = |k: &str| v.get("daily")?.get(k)?.get(0)?.as_f64();
    let now = v.get("current")?;
    Some(json!({ "temp": now.get("temperature_2m")?.as_f64()?, "code": now.get("weather_code")?.as_u64()?, "max": first("temperature_2m_max")?, "min": first("temperature_2m_min")? }))
}

/// A kept answer for this town that is under an hour old.
fn fresh(cache: &Value, town: &str, now: u64) -> Option<Value> {
    let at = cache.get("at")?.as_u64()?;
    (cache.get("town")?.as_str()? == town && now >= at && now - at < 3600).then(|| cache.get("weather").cloned())?
}

#[tauri::command(async)]
pub fn weather() -> Option<Value> {
    let (town, known) = whereabouts(&crate::settings::read(), &places::windows_zone())?;
    let file = crate::settings::path().with_file_name("weather.json");
    let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
    // What stands on Updates is the same here, so the two never say different things.
    if let Some(w) = crate::updates::fresh::of(&town, now as i64).and_then(|c| short(&c)) { return Some(w); }
    let kept = std::fs::read_to_string(&file).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok());
    if let Some(w) = kept.as_ref().and_then(|c| fresh(c, &town, now)) {
        return Some(w);
    }
    let (lat, lon) = known.or_else(|| place_of(&town, kept.as_ref()))?;
    let mut w = today(&get("https://api.open-meteo.com/v1/forecast", &[
        ("latitude", &lat.to_string()), ("longitude", &lon.to_string()), ("current", "temperature_2m,weather_code"),
        ("daily", "temperature_2m_max,temperature_2m_min"), ("timezone", "auto"), ("forecast_days", "1"),
    ])?)?;
    w["town"] = json!(town);
    let _ = crate::notes::write_atomic(&file, &json!({ "town": town, "at": now, "place": [lat, lon], "weather": w }).to_string());
    Some(w)
}

// ---- The page Updates ----

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Hour { /** the city's own time, "2026-12-22T09:00" */ pub at: String, pub t: f64, /** the chance of rain, 0 to 100 */ pub rain: f64 }
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Day { pub date: String, pub min: f64, pub max: f64, pub icon: String, /** the highest chance of rain in percent */ #[serde(skip_serializing_if = "Option::is_none")] pub rain: Option<f64> }

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct CityWeather {
    pub name: String, pub zone: String, pub here: bool, pub now: f64, pub feels: f64, pub icon: String, /** a sentence: "Dry until about 16:00, then rain." */ pub rain: String,
    pub hours: Vec<Hour>, pub days: Vec<Day>,
    #[serde(skip_serializing_if = "Option::is_none")] pub note: Option<String>,
    pub sunrise: String, pub sunset: String, pub at: String,
}

/// The two questions for all places at once: the forecast, and the air on its own server. Each is (file, address).
pub fn questions(places: &[(f64, f64)]) -> [(&'static str, String); 2] {
    let join = |f: fn(&(f64, f64)) -> f64| places.iter().map(|p| round(f(p)).to_string()).collect::<Vec<_>>().join(",");
    let (lat, lon) = (join(|p| p.0), join(|p| p.1));
    let ask = |base: &str, more: &[(&str, &str)]| url::Url::parse_with_params(base, [("latitude", lat.as_str()), ("longitude", lon.as_str()), ("timezone", "auto")].iter().chain(more)).map(String::from).unwrap_or_default();
    [("weather.json", ask("https://api.open-meteo.com/v1/forecast", &[
        ("current", "temperature_2m,apparent_temperature,is_day,weather_code"),
        ("hourly", "temperature_2m,apparent_temperature,precipitation_probability,precipitation,weather_code,is_day,uv_index,wind_gusts_10m"),
        ("daily", "weather_code,temperature_2m_max,temperature_2m_min,precipitation_probability_max,sunrise,sunset"), ("forecast_days", "7"), ("forecast_hours", "24"),
    ])), ("air.json", ask("https://air-quality-api.open-meteo.com/v1/air-quality", &[("current", "european_aqi")]))]
}

/// One place gives an object, several give a list.
pub fn each(v: Value) -> Vec<Value> { match v { Value::Array(a) => a, v => vec![v] } }

/// The word for a weather code; the page has a drawing for each.
fn icon(code: u64, night: bool) -> String {
    let n = match code { 0 => "clear", 1 | 2 => "some-cloud", 3 => "cloudy", 4..=48 => "fog", 49..=57 => "drizzle", 58..=67 | 80..=82 => "rain", 68..=79 | 83..=86 => "snow", _ => "thunder" };
    if night && code <= 2 { format!("{n}-night") } else { n.into() }
}

fn time(s: &str) -> Option<NaiveDateTime> { NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M").ok().filter(crate::updates::sane) }

/// `{temp, max, min, code}` for Overview, from the weather of Updates.
fn short(c: &CityWeather) -> Option<Value> {
    let code = match c.icon.trim_end_matches("-night") { "clear" => 0, "some-cloud" => 2, "cloudy" => 3, "fog" => 45, "drizzle" => 51, "rain" => 61, "snow" => 71, "thunder" => 95, _ => return None };
    let d = c.days.first()?;
    Some(json!({ "temp": c.now, "code": code, "max": d.max, "min": d.min, "town": c.name }))
}

/// One hour as the sentences need it.
#[derive(Clone, Copy)]
struct Step { at: NaiveDateTime, t: f64, feels: f64, rain: f64, code: u64, uv: f64, gust: f64 }

/// The page marks an hour as rain from this chance on, and the sentence says the same.
const WET: f64 = 50.0;
const AHEAD: usize = 12;

/// The weather of one place, or None when the answer has no weather in it. `air` is the European index, `uk` says miles.
pub fn read(v: &Value, air: Option<f64>, uk: bool) -> Option<CityWeather> {
    let now = &v["current"];
    let list = |part: &str, name: &str, i: usize| v[part][name].get(i).cloned().unwrap_or_default();
    let from = time(now["time"].as_str()?).map(|t| t - TimeDelta::minutes(t.minute().into()))?;
    let steps: Vec<Step> = v["hourly"]["time"].as_array()?.iter().enumerate().filter_map(|(i, at)| {
        let n = |name: &str| list("hourly", name, i).as_f64();
        let mm = n("precipitation").unwrap_or(0.0);
        Some(Step {
            at: time(at.as_str()?)?, t: n("temperature_2m")?, feels: n("apparent_temperature").unwrap_or(0.0),
            rain: n("precipitation_probability").unwrap_or(if mm >= 0.2 { 100.0 } else { 0.0 }).clamp(0.0, 100.0),
            code: n("weather_code").unwrap_or(3.0) as u64, uv: n("uv_index").unwrap_or(0.0), gust: n("wind_gusts_10m").unwrap_or(0.0),
        })
    }).filter(|s| s.at >= from).take(24).collect();
    if steps.is_empty() { return None; }
    let days = v["daily"]["time"].as_array()?.iter().enumerate().filter_map(|(i, d)| {
        let date: NaiveDate = d.as_str()?.parse().ok()?;
        Some(Day { date: date.to_string(), min: list("daily", "temperature_2m_min", i).as_f64()?, max: list("daily", "temperature_2m_max", i).as_f64()?, icon: icon(list("daily", "weather_code", i).as_u64().unwrap_or(3), false), rain: list("daily", "precipitation_probability_max", i).as_f64() })
    }).take(7).collect();
    let sun = |name: &str| list("daily", name, 0).as_str().and_then(time).map(|t| t.format("%Y-%m-%dT%H:%M").to_string()).unwrap_or_default();
    let ahead = &steps[..steps.len().min(AHEAD)];
    Some(CityWeather {
        now: now["temperature_2m"].as_f64()?, feels: now["apparent_temperature"].as_f64().or(now["temperature_2m"].as_f64())?,
        icon: icon(now["weather_code"].as_u64().unwrap_or(3), now["is_day"] == 0),
        zone: v["timezone"].as_str().unwrap_or_default().chars().take(60).collect(),
        rain: said(now["weather_code"].as_u64().unwrap_or(3), ahead), note: note(ahead, air, uk), days, sunrise: sun("sunrise"), sunset: sun("sunset"),
        hours: steps.iter().map(|s| Hour { at: s.at.format("%Y-%m-%dT%H:%M").to_string(), t: s.t, rain: s.rain }).collect(),
        ..CityWeather::default()
    })
}

/// The sentence, with what falls right now first: the hours alone called a drizzle dry.
fn said(code: u64, h: &[Step]) -> String {
    let (falls, line) = (icon(code, false), rain(h));
    if !line.starts_with("Dry") || !matches!(falls.as_str(), "drizzle" | "rain" | "snow" | "thunder") { return line; }
    let (first, rest) = falls.split_at(1);
    format!("{}{rest} now, then d{}", first.to_uppercase(), &line[1..])
}

/// When it rains in the hours ahead. One dry hour between two wet ones is no dry time.
fn rain(h: &[Step]) -> String {
    let wet = |i: usize| h[i].rain >= WET;
    let dry_from = |from: usize| (from..h.len()).find(|&i| !wet(i) && (i + 1 == h.len() || !wet(i + 1)));
    let clock = |i: usize| h[i].at.format("%H:%M");
    let Some(first) = (0..h.len()).find(|&i| wet(i)) else { return format!("Dry for the next {} hours.", h.len()) };
    let snow = (0..h.len()).filter(|&i| wet(i)).all(|i| icon(h[i].code, false) == "snow");
    let (big, small) = if snow { ("Snow", "snow") } else { ("Rain", "rain") };
    let end = dry_from(first);
    let again = end.and_then(|e| (e..h.len()).find(|&i| wet(i))).map(|i| format!(", and again from about {}", clock(i)));
    if first > 0 {
        return match end { Some(e) => format!("Dry until about {}, then {small} until about {}{}.", clock(first), clock(e), again.unwrap_or_default()), None => format!("Dry until about {}, then {small}.", clock(first)) };
    }
    let Some(e) = end else { return format!("{big} for the next {} hours{}.", h.len(), if (0..h.len()).all(wet) { "" } else { ", with short breaks" }) };
    format!("{big} until about {}{}.", clock(e), again.as_deref().unwrap_or(", then dry"))
}

/// Frost, wind, heat, sun and air: only what matters today, two lines at most.
fn note(h: &[Step], air: Option<f64>, uk: bool) -> Option<String> {
    let most = |f: fn(&Step) -> f64| h.iter().max_by(|a, b| f(a).total_cmp(&f(b))).map(|s| (f(s), s.at.format("%H:%M")));
    let mut out: Vec<String> = vec![];
    if let Some(s) = h.iter().find(|s| matches!(s.code, 56 | 57 | 66 | 67)) { out.push(format!("Freezing rain around {}: the ground can be ice.", s.at.format("%H:%M"))); }
    else if let Some((cold, at)) = most(|s| -s.t).filter(|(c, _)| *c >= 0.0) { out.push(format!("Frost is possible: down to {}° around {at}.", if cold < 0.5 { "0".into() } else { format!("-{cold:.0}") })); }
    if let Some((g, at)) = most(|s| s.gust).filter(|(g, _)| *g >= 60.0) { out.push(format!("Strong wind: up to {} around {at}.", if uk { format!("{:.0} mph", g * 0.6214) } else { format!("{g:.0} km/h") })); }
    if let Some((f, at)) = most(|s| s.feels).filter(|(f, _)| *f >= 35.0) { out.push(format!("Very hot: it feels like {f:.0}° around {at}.")); }
    // 8 is "very high" everywhere; in the UK 6 already burns skin that saw no sun for months
    if let Some((u, at)) = most(|s| s.uv).filter(|(u, _)| *u >= if uk { 6.0 } else { 8.0 }) { out.push(format!("Strong sun: UV {u:.0} around {at}.")); }
    if air.is_some_and(|a| a >= 80.0) { out.push("The air is very poor now.".into()); }
    out.truncate(2);
    (!out.is_empty()).then(|| out.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_is_for_the_place_he_is_in() {
        let city = |n: &str, zone: &str, lat: f64| json!({ "name": n, "lat": lat, "lon": 1.0, "zone": zone, "country": "" });
        let two = json!([city("London", "Europe/London", 51.5), city("Tokyo", "Asia/Tokyo", 35.7)]);
        let at = |s: Value, zone: &str| whereabouts(&s, zone);
        assert_eq!(at(json!({ "updates_cities": two }), "GMT Standard Time"), Some(("London".into(), Some((51.5, 1.0)))));
        assert_eq!(at(json!({ "updates_cities": two, "weather_town": "london" }), "Tokyo Standard Time"), Some(("Tokyo".into(), Some((35.7, 1.0)))), "away from home");
        assert_eq!(at(json!({ "updates_cities": two, "weather_town": "Leeds" }), "GMT Standard Time"), Some(("Leeds".into(), None)), "its place is not known yet");
        assert_eq!((at(json!({ "updates_cities": two, "weather_town": "" }), ""), at(json!({}), "")), (None, None));
    }

    #[test]
    fn reads_the_answers_and_keeps_them_an_hour() {
        assert_eq!(place(&json!({ "results": [{ "latitude": 1.5, "longitude": -2.0 }] })), Some((1.5, -2.0)));
        assert_eq!(place(&json!({})), None);
        let w = today(&json!({ "current": { "temperature_2m": 7.4, "weather_code": 3 }, "daily": { "temperature_2m_max": [9.0], "temperature_2m_min": [2.0] } })).unwrap();
        assert_eq!(w["code"], 3);
        let cache = json!({ "town": "Leeds", "at": 1000, "weather": w });
        assert!(fresh(&cache, "Leeds", 4599).is_some());
        assert!(fresh(&cache, "Leeds", 4600).is_none());
        assert!(fresh(&cache, "York", 1001).is_none());
    }

    #[test]
    fn the_place_of_a_town_is_asked_once() {
        let kept = json!({ "town": "Leeds", "place": [53.8, -1.5] });
        assert_eq!(place_of("Leeds", Some(&kept)), Some((53.8, -1.5)));
        assert_eq!((round(51.45523), round(-23.5475)), (51.5, -23.5));
    }

    /// Hours from 09:00 with these chances of rain.
    fn steps(chance: &[u32]) -> Vec<Step> {
        let t = time("2026-12-22T09:00").unwrap();
        chance.iter().enumerate().map(|(i, r)| Step { at: t + TimeDelta::hours(i as i64), t: 8.0, feels: 6.0, rain: f64::from(*r), code: 61, uv: 1.0, gust: 20.0 }).collect()
    }

    #[test]
    fn the_rain_is_told_in_one_sentence() {
        for (chance, says) in [
            (&[0, 10, 49, 0][..], "Dry for the next 4 hours."),
            (&[0, 0, 60, 80, 70], "Dry until about 11:00, then rain."),
            (&[0, 0, 60, 80, 0, 0, 0], "Dry until about 11:00, then rain until about 13:00."),
            (&[0, 60, 0, 0, 80, 0, 0], "Dry until about 10:00, then rain until about 11:00, and again from about 13:00."),
            (&[90, 60, 0, 0, 0], "Rain until about 11:00, then dry."),
            (&[90, 0, 0, 0, 70, 0, 0], "Rain until about 10:00, and again from about 13:00."),
            (&[90, 90, 60], "Rain for the next 3 hours."),
            (&[90, 0, 60, 0, 60], "Rain for the next 5 hours, with short breaks."),
        ] { assert_eq!(rain(&steps(chance)), says, "{chance:?}"); }
        let mut s = steps(&[0, 60, 60]);
        for x in &mut s { x.code = 73; }
        assert_eq!(rain(&s), "Dry until about 10:00, then snow.");
        assert_eq!(said(51, &steps(&[20, 0])), "Drizzle now, then dry for the next 2 hours.");
        assert_eq!(said(61, &steps(&[0, 60, 60])), "Rain now, then dry until about 10:00, then rain.");
        assert_eq!((said(61, &steps(&[90, 0, 0])), said(3, &steps(&[0, 0]))), ("Rain until about 10:00, then dry.".into(), "Dry for the next 2 hours.".into()));
    }

    #[test]
    fn overview_says_what_updates_says() {
        let c = CityWeather { name: "Leeds".into(), now: 7.4, icon: "drizzle".into(), days: vec![Day { min: 2.0, max: 9.0, ..Day::default() }], ..CityWeather::default() };
        assert_eq!(short(&c), Some(json!({ "temp": 7.4, "code": 51, "max": 9.0, "min": 2.0, "town": "Leeds" })));
        for code in [0, 2, 3, 45, 51, 61, 71, 95] { assert_eq!(short(&CityWeather { icon: icon(code, true), ..c.clone() }).unwrap()["code"], code); }
        assert_eq!(short(&CityWeather { days: vec![], ..c }), None);
    }

    #[test]
    fn sun_air_wind_and_frost_only_when_they_matter() {
        let mut h = steps(&[0; 6]);
        assert_eq!(note(&h, Some(40.0), true), None);
        assert_eq!(note(&h, Some(95.0), true).as_deref(), Some("The air is very poor now."));
        h[2].gust = 72.0;
        assert_eq!(note(&h, None, true).as_deref(), Some("Strong wind: up to 45 mph around 11:00."));
        h[3].uv = 9.2;
        assert_eq!(note(&h, Some(95.0), false).as_deref(), Some("Strong wind: up to 72 km/h around 11:00. Strong sun: UV 9 around 12:00."), "two at most");
        h[4].t = -2.4;
        assert!(note(&h, None, true).unwrap().starts_with("Frost is possible: down to -2° around 13:00."));
        h[4].t = 0.0;
        assert!(note(&h, None, true).unwrap().starts_with("Frost is possible: down to 0°"));
        h[5].code = 66;
        assert!(note(&h, None, true).unwrap().starts_with("Freezing rain around 14:00"));
    }

    #[test]
    fn one_answer_holds_every_city() {
        let v = each(serde_json::from_str(include_str!("updates/samples/weather.json")).unwrap());
        let c: Vec<_> = v.iter().map(|v| read(v, None, true).unwrap()).collect();
        assert_eq!(c.len(), 2);
        assert_eq!((c[0].zone.as_str(), c[0].now, c[0].icon.as_str(), c[0].hours.len(), c[0].days.len()), ("Europe/London", 7.4, "rain", 24, 7));
        assert_eq!((c[0].hours[0].at.as_str(), c[0].sunrise.as_str()), ("2026-12-22T09:00", "2026-12-22T08:12"));
        assert_eq!((c[1].zone.as_str(), c[1].icon.as_str(), c[1].days[1].icon.as_str()), ("America/Sao_Paulo", "clear-night", "thunder"));
        let [(_, ask), (_, air)] = questions(&[(51.4552, -2.5966), (-23.5475, -46.6361)]);
        assert!(ask.contains("latitude=51.5%2C-23.5&longitude=-2.6%2C-46.6") && ask.starts_with("https://api.open-meteo.com/") && air.contains("european_aqi"), "{ask}");
    }

    #[test]
    fn a_broken_answer_is_no_weather() {
        for bad in [json!(null), json!([]), json!({}), json!({ "error": true, "reason": "busy" }), json!({ "current": { "time": "2026-12-22T09:15", "temperature_2m": 5 }, "hourly": { "time": [] }, "daily": { "time": [] } }),
            json!({ "current": { "time": "soon" }, "hourly": { "time": ["x"] }, "daily": {} })] { assert_eq!(read(&bad, None, false), None, "{bad}"); }
        // some values missing: the rest still stands
        let some = json!({ "current": { "time": "2026-12-22T09:45", "temperature_2m": 5 }, "daily": { "time": ["2026-12-22", "2026-12-23"], "temperature_2m_max": [9, null], "temperature_2m_min": [1, null] },
            "hourly": { "time": ["2026-12-22T08:00", "2026-12-22T09:00", "2026-12-22T10:00"], "temperature_2m": [5, 5, null], "precipitation": [0, 0.4, 0] } });
        let w = read(&some, None, false).unwrap();
        assert_eq!((w.hours.len(), w.hours[0].rain, w.days.len(), w.feels, w.sunrise.as_str()), (1, 100.0, 1, 5.0, ""));
    }
}
