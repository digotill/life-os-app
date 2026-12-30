//! Which country and town the laptop is in, for Travel and for Jarvis.
//! With the switch "Life OS may know where you are" (`position`, off at first) Windows gives the position. Without it only the country is
//! known, from the time zone of the clock. The town and the country are found in a list inside the app (here/towns.txt), so the position goes nowhere.
//! `%LOCALAPPDATA%\LifeOSDesktop\here.json` has the last country that the user knows about: another one is news once.

use crate::notes::{read, write_atomic};
use serde::Serialize;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

type R<T> = Result<T, String>;

pub(crate) const KEY: &str = "position";

/// `code` is empty when nothing is known. `by`: "position" or "clock". `was`: the country before, until the user has seen that it changed.
/// `off`: Windows does not give the position to this app. `late`: it may, but none came.
#[derive(Serialize, Debug, Clone, Default, PartialEq)]
pub struct Here { pub code: String, pub country: String, pub town: String, pub lat: f64, pub lon: f64, pub by: &'static str, pub was: String, pub off: bool, pub late: bool }

struct Town { name: &'static str, code: &'static str, lat: f64, lon: f64 }
struct Book { towns: Vec<Town>, lands: Vec<(&'static str, &'static str)>, zones: Vec<(&'static str, &'static str)> }

fn book() -> Book {
    let mut b = Book { towns: vec![], lands: vec![], zones: vec![] };
    for l in include_str!("here/towns.txt").lines() {
        match l.split('|').collect::<Vec<_>>()[..] {
            ["C", code, name] => b.lands.push((code, name)),
            ["Z", zone, code] => b.zones.push((zone, code)),
            [name, code, lat, lon] => b.towns.push(Town { name, code, lat: lat.parse().unwrap_or(0.0), lon: lon.parse().unwrap_or(0.0) }),
            _ => {}
        }
    }
    b
}

/// Kilometres, near enough for "which town is next to me".
fn far(a: (f64, f64), b: (f64, f64)) -> f64 {
    let (r, dl) = (f64::to_radians, (a.1 - b.1).abs());
    let (y, x) = (r(a.0 - b.0), r(dl.min(360.0 - dl)) * r((a.0 + b.0) / 2.0).cos());
    6371.0 * y.hypot(x)
}

impl Book {
    fn land(&self, code: &str) -> String { self.lands.iter().find(|l| l.0 == code).map(|l| l.1.into()).unwrap_or_default() }
    /// The nearest town says the country. At sea, far from all of them, there is none.
    /// shortcut: a few kilometres from a border it can be the neighbour's town; the shapes of the countries would say it.
    fn at(&self, lat: f64, lon: f64) -> Here {
        let near = self.towns.iter().map(|t| (far((lat, lon), (t.lat, t.lon)), t)).min_by(|a, b| a.0.total_cmp(&b.0)).filter(|(d, _)| *d < 600.0);
        let Some((d, t)) = near else { return Here { lat, lon, by: "position", ..Here::default() } };
        Here { code: t.code.into(), country: self.land(t.code), town: if d < 40.0 { t.name.into() } else { String::new() }, lat, lon, by: "position", ..Here::default() }
    }
    fn by_clock(&self, zone: &str) -> Here {
        let code = self.zones.iter().find(|z| z.0 == zone).map(|z| z.1).unwrap_or_default();
        Here { code: code.into(), country: self.land(code), by: "clock", ..Here::default() }
    }
    /// The country of a town by its name: the first of the list with that name, when all of that name are in one country.
    fn of(&self, town: &str) -> String {
        let want = crate::ask::folded(town.split(',').next().unwrap_or("").trim());
        let mut all: Vec<&str> = self.towns.iter().filter(|t| crate::ask::folded(t.name) == want).map(|t| t.code).chain(self.lands.iter().filter(|l| crate::ask::folded(l.1.trim_start_matches("the ")) == want).map(|l| l.0)).collect();
        all.dedup();
        if want.is_empty() || all.len() != 1 { String::new() } else { all[0].into() }
    }
}

enum Where { At(f64, f64), Off, Late }

/// Asks Windows. The first time Windows may show its own question.
fn position() -> Where {
    if let Some(d) = crate::updates::net::fake() {
        let t = std::fs::read_to_string(d.join("here.txt")).unwrap_or_default();
        return match t.trim().split_once(',') { Some((a, b)) => Where::At(a.trim().parse().unwrap_or(0.0), b.trim().parse().unwrap_or(0.0)), None if t.trim() == "off" => Where::Off, None => Where::Late };
    }
    if cfg!(test) { return Where::Late; }
    use windows::Devices::Geolocation::{GeolocationAccessStatus, Geolocator};
    let ask = || -> windows::core::Result<Where> {
        if Geolocator::RequestAccessAsync()?.join()? != GeolocationAccessStatus::Allowed { return Ok(Where::Off); }
        let p = Geolocator::new()?.GetGeopositionAsyncWithAgeAndTimeout(Duration::from_secs(600).into(), Duration::from_secs(12).into())?.join()?.Coordinate()?.Point()?.Position()?;
        Ok(Where::At(p.Latitude, p.Longitude))
    };
    ask().unwrap_or(Where::Late)
}

fn known_path() -> PathBuf { crate::foryou::local().join("here.json") }
fn known() -> String { read(&known_path()).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).and_then(|v| v["code"].as_str().map(String::from)).unwrap_or_default() }

/// Where the laptop is now, without the news.
pub(crate) fn now() -> Here {
    static LAST: Mutex<Option<(Instant, Here)>> = Mutex::new(None);
    let book = book();
    let clock = || book.by_clock(&crate::calendar::zone_here());
    if !crate::jarvis_more::may(KEY) { return clock(); }
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((at, h)) = last.as_ref().filter(|_| crate::updates::net::fake().is_none()) && at.elapsed() < Duration::from_secs(300) { return h.clone(); }
    match position() {
        Where::At(lat, lon) => { let h = book.at(lat, lon); *last = Some((Instant::now(), h.clone())); h }
        Where::Off => Here { off: true, ..clock() },
        Where::Late => Here { late: true, ..clock() },
    }
}

/// The country that is news: the one before, when it is another one. The first country of all is none.
fn news(before: &str, h: &Here) -> Option<String> { (!before.is_empty() && !h.code.is_empty() && before != h.code).then(|| before.into()) }

#[tauri::command(async)]
pub fn here_now() -> R<Here> {
    let mut h = now();
    let before = known();
    if before.is_empty() && !h.code.is_empty() { here_seen(h.code.clone())?; }
    if let Some(b) = news(&before, &h) { h.was = book().land(&b); }
    Ok(h)
}

/// The user has seen that they are in this country now.
#[tauri::command(async)]
pub fn here_seen(code: String) -> R<()> {
    if code.len() != 2 || !code.bytes().all(|b| b.is_ascii_uppercase()) { return Err("Bad country".into()); }
    write_atomic(&known_path(), &json!({ "code": code }).to_string())
}

/// The country a town is in, by its two letters. Empty when it is not known or could be more than one.
#[tauri::command(async)]
pub fn here_of(town: String) -> String { book().of(&town) }

/// The page of Windows with the switch for the location.
#[tauri::command(async)]
pub fn here_windows() -> R<()> { crate::apps::win::launch("ms-settings:privacy-location", "", "") }

/// For Jarvis: the town and the country, never the position itself.
pub(crate) fn told() -> String {
    static ZONE: LazyLock<String> = LazyLock::new(crate::calendar::zone_here);
    let h = now();
    if h.code.is_empty() { return format!("Not known. The clock of the laptop is set to {}.", *ZONE); }
    let place = if h.town.is_empty() { h.country.clone() } else { format!("{}, {}", h.town, h.country) };
    let how = match (h.by, h.off) { ("position", _) => "by the position of the laptop, the nearest town with 25,000 people or more", (_, true) => "only a guess from the time zone, as Windows has location off for apps. They can turn it on from Travel or from Settings, General", _ => "only a guess from the time zone" };
    format!("In {place}: {how}. The time zone is {}.", *ZONE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_position_becomes_a_town_and_a_country() {
        let b = book();
        for (lat, lon, town, country) in [(51.52, -0.12, "London", "the United Kingdom"), (-33.87, 151.21, "Sydney", "Australia"), (38.72, -9.14, "Lisbon", "Portugal")] {
            let h = b.at(lat, lon);
            assert_eq!((h.town.as_str(), h.country.as_str()), (town, country));
        }
        assert!(b.at(-40.0, -130.0).code.is_empty(), "nowhere on the open sea");
        assert!((far((0.0, 179.9), (0.0, -179.9)) - 22.0).abs() < 1.0, "the date line is no wall");
    }

    #[test]
    fn the_clock_says_the_country_and_nothing_more() {
        let b = book();
        assert_eq!((b.by_clock("Australia/Sydney").country.as_str(), b.by_clock("Europe/London").code.as_str()), ("Australia", "GB"));
        assert!(b.by_clock("+03:00").code.is_empty() && b.by_clock("Europe/London").town.is_empty());
    }

    #[test]
    fn a_town_says_its_country_only_when_it_is_sure() {
        let b = book();
        assert_eq!([b.of("Tokyo, Japan"), b.of("lisbon"), b.of("Portugal"), b.of("London"), b.of("")], ["JP", "PT", "PT", "", ""]);
    }

    #[test]
    fn another_country_is_news_and_the_first_one_is_not() {
        let au = Here { code: "AU".into(), ..Here::default() };
        assert_eq!([news("", &au), news("AU", &au), news("GB", &au), news("GB", &Here::default())], [None, None, Some("GB".into()), None]);
        assert!(here_seen("br".into()).is_err() && here_seen("../x".into()).is_err());
    }
}
