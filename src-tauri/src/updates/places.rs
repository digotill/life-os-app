//! The cities the user added, and the one the user is in. Each name is searched once; after that only its rounded place leaves.
//! No location service: Windows' own time zone gives the country, and the saved cities the rest.

use super::net::{self, get, json, norm, plain, with, R};
use crate::weather::round;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub const MOST: usize = 12;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct City { pub name: String, pub lat: f64, pub lon: f64, pub zone: String, /** two letters, "GB" */ pub country: String, /** the county or state, for the official warnings */ pub area: String, pub state: String }

/// The check for the settings file.
pub fn valid(v: &Value) -> bool {
    serde_json::from_value::<Vec<City>>(v.clone()).is_ok_and(|l| l.len() <= MOST && l.iter().all(|c| !c.name.trim().is_empty() && [&c.name, &c.zone, &c.area, &c.state].iter().all(|s| s.chars().count() <= 80) && c.country.len() <= 2 && c.lat.abs() <= 90.0 && c.lon.abs() <= 180.0))
}

/// The saved cities in the user's order. One that is broken by hand is left out, the others stay.
pub fn saved(settings: &Value) -> Vec<City> {
    settings["updates_cities"].as_array().into_iter().flatten().filter(|c| valid(&Value::Array(vec![(*c).clone()]))).filter_map(|c| serde_json::from_value(c.clone()).ok()).take(MOST).collect()
}

/// "Bristol" or "Bristol, England" from the search's answer. The part after the comma picks among places of one name.
fn pick(answer: &Value, typed: &str) -> Option<City> {
    let (_, more) = typed.split_once(',').unwrap_or((typed, ""));
    let more = norm(more);
    answer["results"].as_array()?.iter().find_map(|r| {
        let word = |k: &str| plain(r[k].as_str().unwrap_or_default(), 60);
        let c = City { name: word("name"), lat: round(r["latitude"].as_f64()?), lon: round(r["longitude"].as_f64()?), zone: word("timezone"), country: word("country_code"), area: word("admin2"), state: word("admin1") };
        let fits = more.is_empty() || [&word("country"), &c.country, &c.area, &c.state].iter().any(|s| norm(s) == more) || (more == "uk" && c.country == "GB") || (more == "usa" && c.country == "US");
        (fits && valid(&serde_json::json!([c]))).then_some(c)
    })
}

pub fn search(typed: &str) -> R<City> {
    let name = typed.split(',').next().unwrap_or(typed).trim();
    let answer = json(&get("geocoding.json", &with("https://geocoding-api.open-meteo.com/v1/search", &[("name", name), ("count", "20"), ("language", "en"), ("format", "json")]), 1).map_err(|_| "The city search did not answer. Try again.")?)
        .map_err(|_| "The city search did not answer. Try again.")?;
    pick(&answer, typed).ok_or_else(|| format!("No city called {typed} was found."))
}

/// The new list: a known name keeps its place, a new one is searched. One that is not found changes nothing.
pub fn set(old: &[City], names: &[String], search: impl Fn(&str) -> R<City>) -> R<Vec<City>> {
    let mut out: Vec<City> = vec![];
    for typed in names.iter().map(|n| plain(n, 80)).filter(|n| !n.is_empty()) {
        if out.iter().any(|o| norm(&o.name) == norm(&typed)) { continue; }
        let mut c = match old.iter().find(|c| norm(&c.name) == norm(&typed)) { Some(c) => c.clone(), None => search(&typed)? };
        if out.iter().any(|o| (o.lat, o.lon) == (c.lat, c.lon)) { continue; }
        if out.iter().any(|o| norm(&o.name) == norm(&c.name)) { c.name = net::cut(&format!("{}, {}", c.name, if c.state.is_empty() { &c.country } else { &c.state }), 80); }
        if out.len() == MOST { return Err(format!("{MOST} cities at most.")); }
        out.push(c);
    }
    Ok(out)
}

fn keep(list: &[City]) -> R<()> { crate::settings::put("updates_cities", serde_json::to_value(list).map_err(|e| e.to_string())?).map(|_| ()) }

// ---- One town for the whole app: `weather_town` is the name of the first of `updates_cities` (Updates) ----

/// Saves the cities. The first one is the town, so Overview and the morning page know it too.
pub fn change(names: &[String]) -> R<Vec<City>> {
    let list = set(&saved(&crate::settings::read()), names, search)?;
    keep(&list)?;
    crate::settings::put("weather_town", Value::String(list.first().map(|c| c.name.clone()).unwrap_or_default()))?;
    Ok(list)
}

/// The town: its own name in the settings, else the first city. Empty when it was taken out on purpose, or never set.
pub fn town(settings: &Value) -> String {
    match settings["weather_town"].as_str() { Some(t) => t.trim().to_string(), None => saved(settings).first().map(|c| c.name.clone()).unwrap_or_default() }
}

/// The names of the cities with the town first, or None when it stands there already.
fn led(list: &[City], town: &str) -> Option<Vec<String>> {
    let same = |c: &&City| norm(&c.name) == norm(town);
    if town.is_empty() || list.first().is_some_and(|c| same(&c)) { return None; }
    Some(std::iter::once(town.to_string()).chain(list.iter().filter(|c| !same(c)).map(|c| c.name.clone())).collect())
}

/// The cities, with the town at the front. A town that has no place yet is searched for: at once after it is typed, else at the next look.
pub fn all() -> Vec<City> {
    let s = crate::settings::read();
    let list = saved(&s);
    match led(&list, &town(&s)) { Some(names) => change(&names).unwrap_or(list), None => list }
}

/// The town changed in the settings, not on Updates. The list follows; a town that was taken out leaves it.
pub fn town_changed(old: &str) {
    if town(&crate::settings::read()).is_empty() {
        let list = saved(&crate::settings::read());
        let left: Vec<City> = list.iter().filter(|c| norm(&c.name) != norm(old)).cloned().collect();
        if left.len() != list.len() { let _ = keep(&left); }
    } else { all(); }
    super::fresh::renew();
}

// ---- Here ----

/// Windows' names for time zones, and the zones of the same clock. The first two letters are the country.
const ZONES: &[(&str, &str, &[&str])] = &[
    ("GMT Standard Time", "GB", &["Europe/London", "Europe/Belfast", "Europe/Jersey", "Europe/Guernsey", "Europe/Isle_of_Man", "Europe/Dublin", "Europe/Lisbon", "Atlantic/Madeira", "Atlantic/Canary"]),
    ("E. South America Standard Time", "BR", &["America/Sao_Paulo"]),
    ("Bahia Standard Time", "BR", &["America/Bahia"]),
    ("SA Eastern Standard Time", "BR", &["America/Fortaleza", "America/Recife", "America/Maceio", "America/Belem", "America/Santarem"]),
    ("Tocantins Standard Time", "BR", &["America/Araguaina"]),
    ("Central Brazilian Standard Time", "BR", &["America/Cuiaba", "America/Campo_Grande"]),
    ("SA Western Standard Time", "BR", &["America/Manaus", "America/Porto_Velho", "America/Boa_Vista"]),
    ("SA Pacific Standard Time", "", &["America/Rio_Branco", "America/Eirunepe", "America/Bogota", "America/Lima"]),
    ("Romance Standard Time", "", &["Europe/Paris", "Europe/Madrid", "Europe/Brussels", "Europe/Copenhagen"]),
    ("W. Europe Standard Time", "", &["Europe/Berlin", "Europe/Rome", "Europe/Amsterdam", "Europe/Vienna", "Europe/Zurich", "Europe/Stockholm", "Europe/Oslo", "Europe/Malta"]),
    ("Central Europe Standard Time", "", &["Europe/Budapest", "Europe/Prague", "Europe/Belgrade", "Europe/Bratislava", "Europe/Ljubljana"]),
    ("Central European Standard Time", "", &["Europe/Warsaw", "Europe/Zagreb", "Europe/Sarajevo", "Europe/Skopje"]),
    ("GTB Standard Time", "", &["Europe/Athens", "Europe/Bucharest"]),
    ("FLE Standard Time", "", &["Europe/Helsinki", "Europe/Kyiv", "Europe/Kiev", "Europe/Riga", "Europe/Vilnius", "Europe/Tallinn", "Europe/Sofia"]),
    ("Turkey Standard Time", "TR", &["Europe/Istanbul"]),
    ("Greenwich Standard Time", "IS", &["Atlantic/Reykjavik"]),
    ("Morocco Standard Time", "MA", &["Africa/Casablanca"]),
    ("Eastern Standard Time", "US", &["America/New_York", "America/Detroit", "America/Toronto", "America/Montreal"]),
    ("Atlantic Standard Time", "CA", &["America/Halifax", "America/Moncton"]),
    ("Newfoundland Standard Time", "CA", &["America/St_Johns"]),
    ("Canada Central Standard Time", "CA", &["America/Regina"]),
    ("US Mountain Standard Time", "US", &["America/Phoenix"]),
    ("Alaskan Standard Time", "US", &["America/Anchorage"]),
    ("Hawaiian Standard Time", "US", &["Pacific/Honolulu"]),
    ("India Standard Time", "IN", &["Asia/Kolkata", "Asia/Calcutta"]),
    ("Central Standard Time", "US", &["America/Chicago", "America/Winnipeg"]),
    ("Mountain Standard Time", "US", &["America/Denver", "America/Edmonton"]),
    ("Pacific Standard Time", "US", &["America/Los_Angeles", "America/Vancouver"]),
    ("Argentina Standard Time", "AR", &["America/Argentina/Buenos_Aires", "America/Buenos_Aires", "America/Argentina/Cordoba"]),
    ("Montevideo Standard Time", "UY", &["America/Montevideo"]),
    ("Pacific SA Standard Time", "CL", &["America/Santiago"]),
    ("Paraguay Standard Time", "PY", &["America/Asuncion"]),
    ("Arabian Standard Time", "AE", &["Asia/Dubai"]),
    ("Tokyo Standard Time", "JP", &["Asia/Tokyo"]),
    ("Korea Standard Time", "KR", &["Asia/Seoul"]),
    ("China Standard Time", "CN", &["Asia/Shanghai", "Asia/Hong_Kong"]),
    ("Singapore Standard Time", "SG", &["Asia/Singapore", "Asia/Kuala_Lumpur"]),
    ("AUS Eastern Standard Time", "AU", &["Australia/Sydney", "Australia/Melbourne"]),
    ("Cen. Australia Standard Time", "AU", &["Australia/Adelaide"]),
    ("AUS Central Standard Time", "AU", &["Australia/Darwin"]),
    ("W. Australia Standard Time", "AU", &["Australia/Perth"]),
    ("Tasmania Standard Time", "AU", &["Australia/Hobart"]),
    ("E. Australia Standard Time", "AU", &["Australia/Brisbane"]),
    ("New Zealand Standard Time", "NZ", &["Pacific/Auckland"]),
];

/// Which city the user is in: the first one in Windows' time zone, else the first one in its country. None when no city fits.
pub fn here(cities: &[City], windows: &str) -> Option<usize> {
    let (_, country, zones) = ZONES.iter().find(|z| z.0 == windows)?;
    // Dublin and Lisbon share a name with London; London's country wins when both are saved
    cities.iter().position(|c| zones.contains(&c.zone.as_str()) && (country.is_empty() || c.country == *country))
        .or_else(|| cities.iter().position(|c| zones.contains(&c.zone.as_str())))
        .or_else(|| cities.iter().position(|c| !country.is_empty() && c.country == *country))
}

/// The country the user is in, "GB": of that city, or of the time zone when no city is saved.
pub fn country(cities: &[City], windows: &str) -> String {
    here(cities, windows).map(|i| cities[i].country.clone()).or_else(|| ZONES.iter().find(|z| z.0 == windows).map(|z| z.1.to_string())).unwrap_or_default()
}

/// Windows' name for the time zone now, "GMT Standard Time". Asked once a minute at most.
pub fn windows_zone() -> String {
    static LAST: Mutex<Option<(Instant, String)>> = Mutex::new(None);
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((at, z)) = last.as_ref() && at.elapsed() < Duration::from_secs(60) { return z.clone(); }
    let out = crate::settings::reg(&["query", r"HKLM\SYSTEM\CurrentControlSet\Control\TimeZoneInformation", "/v", "TimeZoneKeyName"]);
    let z = out.and_then(|o| crate::settings::reg_value(&o)).unwrap_or_default();
    *last = Some((Instant::now(), z.clone()));
    z
}

/// The cities with the one the user is in first, and whether there is one.
pub fn ordered(mut cities: Vec<City>, windows: &str) -> (Vec<City>, bool) {
    let Some(i) = here(&cities, windows) else { return (cities, false) };
    let c = cities.remove(i);
    cities.insert(0, c);
    (cities, true)
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use serde_json::json as j;

    pub fn city(name: &str, zone: &str, country: &str) -> City { City { name: name.into(), zone: zone.into(), country: country.into(), lat: name.len() as f64, ..City::default() } }

    #[test]
    fn a_city_is_picked_from_the_search() {
        let a: Value = serde_json::from_str(include_str!("samples/geocoding.json")).unwrap();
        let c = pick(&a, "bristol").unwrap();
        assert_eq!((c.name.as_str(), c.lat, c.lon, c.zone.as_str(), c.country.as_str(), c.area.as_str()), ("Bristol", 51.5, -2.6, "Europe/London", "GB", "City of Bristol"));
        assert_eq!(pick(&a, "Bristol, Tennessee").unwrap().zone, "America/New_York");
        assert_eq!(pick(&a, "Bristol, UK").unwrap().country, "GB");
        assert_eq!(pick(&a, "Bristol, France"), None);
        for bad in [j!({}), j!({ "results": [] }), j!({ "results": 5 }), j!({ "results": [{ "name": "X" }] }), j!({ "results": [{ "name": "", "latitude": 1, "longitude": 1 }] })] { assert_eq!(pick(&bad, "x"), None); }
    }

    #[test]
    fn the_list_changes_whole_or_not_at_all() {
        let old = [city("London", "Europe/London", "GB"), city("São Paulo", "America/Sao_Paulo", "BR")];
        let names = |n: &[&str]| n.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let find = |n: &str| if n == "Bath" { Ok(City { lon: 9.0, ..city("Bath", "Europe/London", "GB") }) } else { Err(format!("No city called {n} was found.")) };
        let new = set(&old, &names(&["sao paulo", "Bath", "bath", " "]), find).unwrap();
        assert_eq!(new.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["São Paulo", "Bath"]);
        assert!(set(&old, &names(&["London", "Atlantis"]), find).unwrap_err().contains("Atlantis"));
        assert!(set(&old, &[], find).unwrap().is_empty());
        let many: Vec<String> = (0..20).map(|i| format!("C{i}")).collect();
        assert!(set(&[], &many, |n| Ok(City { lon: n[1..].parse().unwrap(), ..city(n, "", "GB") })).is_err());
        // two places of one name stay apart
        let two = set(&[], &names(&["Bristol, England", "Bristol, Tennessee"]), |n| Ok(City { name: "Bristol".into(), state: n[9..].into(), lon: n.len() as f64, country: "GB".into(), ..City::default() })).unwrap();
        assert_eq!(two[1].name, "Bristol, Tennessee");
    }

    #[test]
    fn the_town_and_the_first_city_are_one() {
        let c = |n: &str| city(n, "Europe/London", "GB");
        let list = [c("London"), c("São Paulo"), c("Bath")];
        assert_eq!((led(&list, "london"), led(&list, ""), led(&[], "")), (None, None, None));
        assert_eq!(led(&list, "Sao Paulo").unwrap(), ["Sao Paulo", "London", "Bath"]);
        assert_eq!(led(&list, "Leeds").unwrap(), ["Leeds", "London", "São Paulo", "Bath"]);
        assert_eq!(led(&[], "Leeds").unwrap(), ["Leeds"]);
        let cities = serde_json::to_value(&list).unwrap();
        assert_eq!(town(&j!({ "updates_cities": cities })), "London", "a list from before the town was set");
        assert_eq!(town(&j!({ "updates_cities": cities, "weather_town": " Leeds " })), "Leeds");
        assert_eq!((town(&j!({ "updates_cities": cities, "weather_town": "" })), town(&j!({}))), (String::new(), String::new()));
    }

    #[test]
    fn the_time_zone_says_which_city_is_here() {
        let c = [city("London", "Europe/London", "GB"), city("Lisbon", "Europe/Lisbon", "PT"), city("Manaus", "America/Manaus", "BR"), city("São Paulo", "America/Sao_Paulo", "BR"), city("Paris", "Europe/Paris", "FR")];
        for (zone, i) in [("GMT Standard Time", Some(0)), ("E. South America Standard Time", Some(3)), ("Bahia Standard Time", Some(2)), ("Romance Standard Time", Some(4)), ("Tokyo Standard Time", None), ("", None)] { assert_eq!(here(&c, zone), i, "{zone}"); }
        assert_eq!(here(&c[1..], "GMT Standard Time"), Some(0), "Lisbon when no British city is saved");
        let (o, yes) = ordered(c.to_vec(), "E. South America Standard Time");
        assert!(yes && o[0].name == "São Paulo" && o.len() == 5 && o[1].name == "London");
        assert_eq!((country(&c, "GMT Standard Time"), country(&[], "Bahia Standard Time"), country(&c, "Mars Time")), ("GB".into(), "BR".into(), String::new()));
    }

    #[test]
    fn the_settings_take_only_a_list_of_cities() {
        let ok = serde_json::to_value(vec![city("London", "Europe/London", "GB")]).unwrap();
        assert!(valid(&ok) && valid(&j!([])));
        for bad in [j!("London"), j!(["London"]), j!([{ "name": "" }]), j!([{ "name": "x", "lat": 95 }]), j!([{ "name": "x".repeat(99) }]), j!([{ "name": "x", "country": "GBR" }])] { assert!(!valid(&bad), "{bad}"); }
        assert!(!valid(&Value::Array(vec![ok[0].clone(); 13])));
        assert_eq!(saved(&j!({ "updates_cities": [ok[0], 5, { "name": "x", "lat": "a" }] })).len(), 1);
    }
}
