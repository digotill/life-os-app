//! What does not wait for the next edition: the weather of the saved cities, an official warning, and
//! a problem of Claude or GitHub. It is asked when the page opens and the saved answer is an hour old, all places in one request.
//! The page shows the saved one at once, and the new one when it is there.

use super::net::{get, json};
use super::places::{self, City};
use super::{dir, warnings, Edition, Line, Warning, GOOD};
use crate::notes::write_atomic;
use crate::weather::{each, questions, read, CityWeather};
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering::Relaxed};

/// `weather.json`. Each part has its own time, because one source can fail alone.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
struct Fresh {
    at: i64,
    /// By name and place, so another town of the same name never shows the old one's weather.
    cities: BTreeMap<String, CityWeather>,
    warned_at: i64,
    warned_for: String,
    warning: Option<Warning>,
    status_at: i64,
    status: Vec<Line>,
}

const HOUR: i64 = 3600;
/// A try that failed is not made again at every look at the page.
const REST: i64 = 300;
/// A warning or a problem is not shown from an answer this old: it may be over.
const TOO_OLD: i64 = 3 * HOUR;

fn file(dir: &Path) -> PathBuf { dir.join("weather.json") }
fn load(dir: &Path) -> Fresh { fs::read_to_string(file(dir)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default() }
fn key(c: &City) -> String { format!("{} {} {}", c.name, c.lat, c.lon) }

pub(super) fn mine() -> (Vec<City>, bool) { places::ordered(places::saved(&crate::settings::read()), &places::windows_zone()) }

/// The saved weather in the order of the cities, with the one the user is in marked.
fn show(f: &Fresh, cities: &[City], here: bool) -> Vec<CityWeather> {
    cities.iter().enumerate().filter_map(|(i, c)| Some(CityWeather { name: c.name.clone(), here: here && i == 0, ..f.cities.get(&key(c))?.clone() })).collect()
}

fn due(f: &Fresh, cities: &[City], now: i64) -> bool {
    let old = |at: i64| !(at..at + HOUR).contains(&now); // also when the clock went back
    old(f.status_at) || (!cities.is_empty() && (old(f.at) || old(f.warned_at) || key(&cities[0]) != f.warned_for || cities.iter().any(|c| !f.cities.contains_key(&key(c)))))
}

/// Lays the warning and "Claude has a problem now" on today's page.
pub fn lay(e: Edition) -> Edition { put(e, &load(&dir()), &mine().0, Local::now().timestamp()) }

fn put(mut e: Edition, f: &Fresh, cities: &[City], now: i64) -> Edition {
    let young = |at: i64| (at..at + TOO_OLD).contains(&now);
    e.warning = f.warning.clone().filter(|_| young(f.warned_at) && cities.first().is_some_and(|c| key(c) == f.warned_for));
    if young(f.status_at) { e.good.splice(0..0, f.status.iter().cloned()); }
    e.good.truncate(GOOD);
    e
}

static BUSY: AtomicBool = AtomicBool::new(false);
static FAILED: AtomicI64 = AtomicI64::new(0);

/// Asks again in the background when the saved answers are old.
pub fn look() {
    let now = Local::now().timestamp();
    if now - FAILED.load(Relaxed) < REST || !due(&load(&dir()), &mine().0, now) { return; }
    std::thread::spawn(renew);
}

/// Asks every service for what is old, all at the same time, and saves what came.
pub fn renew() {
    if BUSY.swap(true, Relaxed) { return; }
    places::all();
    let (d, now, (cities, _)) = (dir(), Local::now(), mine());
    let mut f = load(&d);
    if due(&f, &cities, now.timestamp()) {
        let (weather, warning, status) = std::thread::scope(|t| {
            let weather = t.spawn(|| ask(&cities, now.format("%Y-%m-%dT%H:%M:%S%:z").to_string()));
            let warning = t.spawn(|| cities.first().map(|c| (key(c), warnings::of(c, now))));
            let status = super::small::status().ok();
            (weather.join().ok().flatten(), warning.join().ok().flatten(), status)
        });
        let ok = (weather.is_some() || cities.is_empty()) && !matches!(warning, Some((_, Err(_)))) && status.is_some();
        FAILED.store(if ok { 0 } else { now.timestamp() }, Relaxed);
        if let Some(w) = weather { f.cities = w; f.at = now.timestamp(); }
        if let Some((k, Ok(w))) = warning { f.warning = w; f.warned_for = k; f.warned_at = now.timestamp(); }
        if let Some(s) = status { f.status = s; f.status_at = now.timestamp(); }
        let _ = serde_json::to_string(&f).map(|t| write_atomic(&file(&d), &t));
    }
    BUSY.store(false, Relaxed);
}

#[cfg(test)]
pub fn live(cities: &[City]) -> Option<Vec<CityWeather>> { ask(cities, String::new()).map(|m| cities.iter().filter_map(|c| Some(CityWeather { name: c.name.clone(), ..m.get(&key(c))?.clone() })).collect()) }

/// The weather of all cities, or None when the service did not answer for every one of them. Without the air it still counts.
fn ask(cities: &[City], at: String) -> Option<BTreeMap<String, CityWeather>> {
    if cities.is_empty() { return None; }
    let [forecast, air] = std::thread::scope(|t| questions(&cities.iter().map(|c| (c.lat, c.lon)).collect::<Vec<_>>()).map(|(f, url)| t.spawn(move || get(f, &url, 2).and_then(|s| json(&s)).map(each))).map(|h| h.join().ok().and_then(Result::ok)));
    let forecast = forecast?;
    let out: BTreeMap<_, _> = cities.iter().enumerate().filter_map(|(i, c)| {
        let air = air.as_ref().and_then(|a| a.get(i)?["current"]["european_aqi"].as_f64());
        Some((key(c), CityWeather { at: at.clone(), ..read(forecast.get(i)?, air, c.country == "GB")? }))
    }).collect();
    (out.len() == cities.len()).then_some(out)
}

#[tauri::command(async)]
pub fn updates_weather(app: tauri::AppHandle) -> Vec<CityWeather> {
    super::listen(&app);
    look();
    let (cities, here) = mine();
    show(&load(&dir()), &cities, here)
}

/// The names of the saved cities. The first is where the user is, when a city fits the time zone of Windows.
#[tauri::command(async)]
pub fn updates_cities() -> Vec<String> { places::ordered(places::all(), &places::windows_zone()).0.into_iter().map(|c| c.name).collect() }

/// Saves the cities in this order. "Bristol, England" says which Bristol. The weather of a new one comes with the next event.
/// `was`: the names that the page had. One that came in since stays.
#[tauri::command(async)]
pub fn updates_set_cities(names: Vec<String>, was: Option<Vec<String>>) -> Result<Vec<String>, String> {
    let names = match was { Some(was) => serde_json::from_value(crate::settings::onto(&was.into(), names.into(), &updates_cities().into())).map_err(|e| e.to_string())?, None => names };
    places::change(&names)?;
    FAILED.store(0, Relaxed);
    look();
    Ok(updates_cities())
}

#[cfg(test)]
mod tests {
    use super::super::places::tests::city;
    use super::*;

    #[test]
    fn old_weather_is_asked_again_and_new_weather_is_not() {
        let (a, b) = (city("London", "Europe/London", "GB"), city("São Paulo", "America/Sao_Paulo", "BR"));
        let w = |t: f64| CityWeather { now: t, ..CityWeather::default() };
        let f = Fresh { at: 1000, warned_at: 1000, status_at: 1000, warned_for: key(&a), cities: [(key(&a), w(5.0)), (key(&b), w(28.0))].into(), ..Fresh::default() };
        let both = [a.clone(), b.clone()];
        assert!(!due(&f, &both, 1000) && !due(&f, &both, 4599) && due(&f, &both, 4600) && due(&f, &both, 900));
        assert!(due(&f, &[b.clone(), a.clone()], 1001), "another city is here now, its warning was not asked");
        assert!(due(&f, &[a.clone(), b.clone(), city("Bath", "Europe/London", "GB")], 1001), "a new city");
        assert!(!due(&f, &[], 1001) && due(&Fresh::default(), &[], 9999));
        let s = show(&f, &[b.clone(), city("Bath", "", "GB"), a.clone()], true);
        assert_eq!(s.iter().map(|c| (c.name.as_str(), c.here, c.now)).collect::<Vec<_>>(), [("São Paulo", true, 28.0), ("London", false, 5.0)], "a city without weather yet waits");
        assert!(!show(&f, &both, false)[0].here);
    }

    #[test]
    fn a_warning_shows_only_for_this_city_and_only_while_it_is_new() {
        let (a, b) = (city("London", "", "GB"), city("Leeds", "", "GB"));
        let line = |id: &str| Line { id: id.into(), kind: "tool".into(), line: "x".into(), ..Line::default() };
        let f = Fresh { warned_at: 1000, warned_for: key(&a), status_at: 1000, warning: Some(Warning { line: "Red warning.".into(), url: "https://a.example/".into(), from: "Met Office".into() }), status: vec![line("s")], ..Fresh::default() };
        let page = || Edition { good: ["1", "2", "3", "4"].map(line).to_vec(), ..Edition::default() };
        let e = put(page(), &f, std::slice::from_ref(&a), 1500);
        assert!(e.warning.is_some() && e.good.iter().map(|l| l.id.as_str()).eq(["s", "1", "2", "3"]), "the problem stands first, and four lines are the most");
        assert!(put(page(), &f, &[b], 1500).warning.is_none());
        let late = put(page(), &f, &[a], 1000 + TOO_OLD);
        assert!(late.warning.is_none() && late.good[0].id == "1");
    }

    #[test]
    fn a_broken_file_is_an_empty_one() {
        let t = super::super::tests::tmp("fresh");
        assert_eq!(load(&t), Fresh::default());
        for bad in ["", "[1", "{\"at\":\"x\"}"] { fs::write(file(&t), bad).unwrap(); assert_eq!(load(&t), Fresh::default(), "{bad}"); }
        fs::write(file(&t), r#"{"at":5,"later":1}"#).unwrap();
        assert_eq!(load(&t).at, 5);
        let _ = fs::remove_dir_all(&t);
    }
}
