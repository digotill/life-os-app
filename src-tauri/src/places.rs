//! The user's own places (homes, lecture halls, the gym), which event happens where, when to leave for it, and the pieces of the map in Life > Map.
//! The places stay on this laptop, in `%LOCALAPPDATA%\LifeOSDesktop\places.json`: not in OneDrive, and Jarvis does not read them.
//! What goes out: the words the user searches a place with (OpenStreetMap's search), the two ends of a way when he asks for its time (Transport for
//! London), and which part of the map is looked at (OpenFreeMap). None of them needs a key or an account.

use crate::ask::folded;
use crate::notes::{read as read_file, write_atomic};
use crate::updates::net;
use chrono::{DateTime, Duration, Local};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;

type R<T> = Result<T, String>;

/// `events`: the names of the events that happen here. `ways`: minutes to another place, typed or looked up. They count in both directions.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Place {
    pub name: String, pub lat: f64, pub lon: f64,
    #[serde(default)] pub home: bool,
    #[serde(default)] pub events: Vec<String>,
    #[serde(default)] pub ways: BTreeMap<String, u32>,
}

/// Minutes to spare before each event.
const SPARE: i64 = 10;
/// Farther than this the user is on a trip, and nobody has to leave for a lecture.
const TOO_FAR: f64 = 150.0;
/// So near a place they are at it.
const AT: f64 = 0.3;
/// The longest way that is typed, in minutes.
const LONGEST: u32 = 600;

// ---- The file ----

static HOLD: Mutex<()> = Mutex::new(());
fn path() -> PathBuf { crate::foryou::local().join("places.json") }
fn read() -> R<Vec<Place>> {
    if !path().exists() { return Ok(vec![]); }
    serde_json::from_str(&read_file(&path())?).map_err(|_| "Your places cannot be read. The file is places.json in AppData\\Local\\LifeOSDesktop.".into())
}
/// Changes the list and writes it. A file that cannot be read is never written over.
fn change(f: impl FnOnce(&mut Vec<Place>) -> R<()>) -> R<Vec<Place>> {
    let _one = HOLD.lock().unwrap_or_else(|e| e.into_inner());
    let mut all = read()?;
    f(&mut all)?;
    write_atomic(&path(), &serde_json::to_string_pretty(&all).map_err(|e| e.to_string())?)?;
    Ok(all)
}
fn same(a: &str, b: &str) -> bool { folded(a.trim()) == folded(b.trim()) }
fn find(all: &[Place], name: &str) -> Option<usize> { all.iter().position(|p| same(&p.name, name)) }

/// A new place (`was` empty), or one with another name, spot or home mark. Its events and ways stay.
fn put(all: &mut Vec<Place>, was: &str, mut new: Place) -> R<()> {
    new.name = new.name.split_whitespace().collect::<Vec<_>>().join(" ");
    if new.name.is_empty() { return Err("Give the place a name".into()); }
    if new.name.chars().count() > 60 { return Err("The name is too long".into()); }
    if !(-85.0..=85.0).contains(&new.lat) || !(-180.0..=180.0).contains(&new.lon) { return Err("That is not on the map".into()); }
    let old = if was.is_empty() { None } else { Some(find(all, was).ok_or("This place is gone. Open the page again.")?) };
    if find(all, &new.name).is_some_and(|i| Some(i) != old) { return Err(format!("There is a place called {} already", new.name)); }
    match old {
        None => all.push(new),
        Some(i) => {
            let before = std::mem::replace(&mut all[i].name, new.name.clone());
            // It stands somewhere else now, so its old minutes are not true any more.
            let moved = far((all[i].lat, all[i].lon), (new.lat, new.lon)) > AT;
            (all[i].lat, all[i].lon, all[i].home) = (new.lat, new.lon, new.home);
            if moved { all[i].ways.clear(); }
            for p in all.iter_mut() { if let Some(m) = p.ways.remove(&before) && !moved { p.ways.insert(new.name.clone(), m); } }
        }
    }
    Ok(())
}

/// Events with this name happen at `at`, and nowhere else. An empty `at`: at no place that is known.
fn put_event(all: &mut [Place], title: &str, at: &str) -> R<()> {
    let title = bare(title);
    if title.is_empty() { return Err("The event has no name".into()); }
    let to = if at.is_empty() { None } else { Some(find(all, at).ok_or("This place is gone. Open the page again.")?) };
    for p in all.iter_mut() { p.events.retain(|e| !same(e, &title)); }
    if let Some(i) = to { all[i].events.push(title); }
    Ok(())
}
/// "-Trip" and "*Name" are marks for the calendar, not part of the name.
fn bare(title: &str) -> String { title.trim().trim_start_matches(['-', '*']).trim().into() }

fn put_way(all: &mut [Place], from: &str, to: &str, mins: u32) -> R<()> {
    let (a, b) = find(all, from).zip(find(all, to)).filter(|(a, b)| a != b).ok_or("This place is gone. Open the page again.")?;
    if mins > LONGEST { return Err("That is more than 10 hours".into()); }
    let (an, bn) = (all[a].name.clone(), all[b].name.clone());
    all[b].ways.remove(&an);
    if mins == 0 { all[a].ways.remove(&bn); } else { all[a].ways.insert(bn, mins); }
    Ok(())
}

// ---- Which event is where, and when to leave ----

pub(crate) fn far(a: (f64, f64), b: (f64, f64)) -> f64 {
    let r = f64::to_radians;
    let (y, x) = (r(a.0 - b.0), r((a.1 - b.1 + 540.0).rem_euclid(360.0) - 180.0) * r((a.0 + b.0) / 2.0).cos());
    6371.0 * y.hypot(x)
}

/// The event's own words about its place win ("Room 2, Main campus"), with the longest name that stands in them. Else its name says it.
fn place_of(all: &[Place], title: &str, words: &str) -> Option<usize> {
    let words = format!(" {} ", folded(words).split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" "));
    let named = |p: &Place| { let n = folded(&p.name).split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" "); (!n.is_empty() && words.contains(&format!(" {n} "))).then_some(n.len()) };
    let title = bare(title);
    all.iter().enumerate().filter_map(|(i, p)| Some((named(p)?, i))).max().map(|(_, i)| i).or_else(|| all.iter().position(|p| p.events.iter().any(|e| same(e, &title))))
}

/// Minutes from a spot to another. `about`: a guess from how far it is, on foot when near, else with the bus or the train.
fn guess(km: f64) -> u32 {
    let m = if km <= 2.0 { km * 1.3 / 4.8 * 60.0 } else { 12.0 + km * 1.3 / 20.0 * 60.0 };
    ((m / 5.0).ceil() * 5.0).max(5.0) as u32
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Way { pub from: String, pub mins: u32, pub about: bool, pub leave: String }

/// Where the user is before it: the place of an event that ended at most two hours earlier, else where the laptop is, else the nearest home.
/// None: he is there already, or so far away that he is on a trip.
fn way(all: &[Place], to: usize, start: DateTime<Local>, before: Option<(usize, DateTime<Local>)>, here: Option<(f64, f64)>) -> Option<Way> {
    let spot = |i: usize| (all[i].lat, all[i].lon);
    let last = before.filter(|(_, end)| *end <= start && start - *end <= Duration::hours(2)).map(|b| b.0);
    let near = |p: (f64, f64)| (0..all.len()).map(|i| (far(p, spot(i)), i)).filter(|(d, _)| *d <= AT).min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, i)| i);
    let (from, at) = match (last, here) {
        (Some(i), _) => (Some(i), spot(i)),
        (None, Some(p)) => (near(p), p),
        (None, None) => { let i = (0..all.len()).filter(|i| all[*i].home).min_by(|a, b| far(spot(*a), spot(to)).total_cmp(&far(spot(*b), spot(to))))?; (Some(i), spot(i)) }
    };
    if from == Some(to) || far(at, spot(to)) > TOO_FAR { return None; }
    let own = from.and_then(|i| all[i].ways.get(&all[to].name).or_else(|| all[to].ways.get(&all[i].name))).copied();
    let mins = own.unwrap_or_else(|| guess(far(at, spot(to))));
    Some(Way { from: from.map(|i| all[i].name.clone()).unwrap_or_default(), mins, about: own.is_none(), leave: (start - Duration::minutes(i64::from(mins) + SPARE)).to_rfc3339() })
}

/// An event with a place, a time or both missing. `at` is empty when no place is known for it.
#[derive(Serialize, Clone, Debug)]
pub struct Stop { pub id: String, pub title: String, pub start: String, pub end: String, pub all_day: bool, pub at: String, pub way: Option<Way> }

fn time(s: &str) -> Option<DateTime<Local>> { DateTime::parse_from_rfc3339(s).ok().map(|t| t.with_timezone(&Local)) }

fn stops(all: &[Place], mut events: Vec<crate::calendar::Spot>, now: DateTime<Local>, here: impl Fn() -> Option<(f64, f64)>) -> Vec<Stop> {
    events.sort_by_key(|e| time(&e.start).map(|t| t.timestamp()));
    let mut before: Option<(usize, DateTime<Local>)> = None;
    events.into_iter().filter(|e| !e.title.trim_start().starts_with(['-', '*'])).map(|e| {
        let at = place_of(all, &e.title, &e.place);
        let times = if e.all_day { None } else { time(&e.start).zip(time(&e.end)) };
        let way = at.zip(times).filter(|(_, (start, _))| *start > now).and_then(|(i, (start, _))| {
            // Where the laptop is says something about the next hours only.
            let p = if start - now <= Duration::hours(3) { here() } else { None };
            way(all, i, start, before, p)
        });
        if let Some((i, (_, end))) = at.zip(times) { before = Some((i, end)); }
        Stop { id: e.id, title: bare(&e.title), start: e.start, end: e.end, all_day: e.all_day, at: at.map(|i| all[i].name.clone()).unwrap_or_default(), way }
    }).collect()
}

/// Only by Windows, and only with the switch "Life OS may know where you are" on.
fn position() -> Option<(f64, f64)> { let h = crate::here::now(); (h.by == "position").then_some((h.lat, h.lon)) }

/// For the reminders: what starts in this time and has a way there. Nothing is read when there is no place.
pub(crate) fn leaving(from: DateTime<Local>, to: DateTime<Local>) -> Vec<Stop> {
    if !crate::settings::page_on("/map") || crate::settings::read()["say_leave"] == false { return vec![]; }
    let all = read().unwrap_or_default();
    if all.is_empty() { return vec![]; }
    // The event before says where he is.
    let events = crate::calendar::spots(&(from - Duration::hours(4)).to_rfc3339(), &to.to_rfc3339()).unwrap_or_default();
    stops(&all, events, from, position).into_iter().filter(|s| s.way.is_some()).collect()
}

// ---- Commands ----

#[tauri::command(async)]
pub fn places_list() -> R<Vec<Place>> { read() }
#[tauri::command(async)]
pub fn places_set(was: String, place: Place) -> R<Vec<Place>> { change(|all| put(all, &was, place)) }
#[tauri::command(async)]
pub fn places_remove(name: String) -> R<Vec<Place>> {
    change(|all| { let i = find(all, &name).ok_or("This place is gone already")?; all.remove(i); Ok(()) })
}
#[tauri::command(async)]
pub fn places_event(title: String, at: String) -> R<Vec<Place>> { change(|all| put_event(all, &title, &at)) }
#[tauri::command(async)]
pub fn places_way(from: String, to: String, mins: u32) -> R<Vec<Place>> { change(|all| put_way(all, &from, &to, mins)) }

/// The events of these days with their places, and when to leave.
#[tauri::command(async)]
pub fn places_days(from: String, to: String) -> R<Vec<Stop>> {
    let all = read()?;
    Ok(stops(&all, crate::calendar::spots(&from, &to)?, Local::now(), || if all.is_empty() { None } else { position() }))
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Found { pub name: String, pub line: String, pub lat: f64, pub lon: f64 }

/// Places by their name or address. OpenStreetMap asks for one question a second at most and none while one types, so it runs on Enter.
#[tauri::command(async)]
pub fn places_find(words: String) -> R<Vec<Found>> {
    static LAST: Mutex<Option<std::time::Instant>> = Mutex::new(None);
    let words = words.trim();
    if words.is_empty() || words.chars().count() > 200 { return Ok(vec![]); }
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(rest) = last.and_then(|t| std::time::Duration::from_millis(1100).checked_sub(t.elapsed())) { std::thread::sleep(rest); }
    let url = net::with("https://nominatim.openstreetmap.org/search", &[("q", words), ("format", "jsonv2"), ("limit", "6"), ("accept-language", "en")]);
    let got = net::get("places-find.json", &url, 1);
    *last = Some(std::time::Instant::now());
    found(&got.map_err(|_| "The search could not be reached. You can press the spot on the map instead.")?)
}
fn found(text: &str) -> R<Vec<Found>> {
    Ok(net::json(text)?.as_array().into_iter().flatten().filter_map(|v| {
        let num = |k: &str| v[k].as_str()?.parse::<f64>().ok().filter(|n| n.is_finite());
        let line = net::plain(v["display_name"].as_str()?, 160);
        let name = net::plain(v["name"].as_str().unwrap_or(""), 60);
        Some(Found { name: if name.is_empty() { line.split(',').take(2).collect::<Vec<_>>().join(",") } else { name }, line, lat: num("lat")?, lon: num("lon")? })
    }).collect())
}

/// Transport for London knows only its own city.
fn london(p: (f64, f64)) -> bool { (51.25..51.72).contains(&p.0) && (-0.56..0.32).contains(&p.1) }

/// The real minutes between two places in London, for a day this week at nine. Asked only when the user presses the button.
#[tauri::command(async)]
pub fn places_look(from: String, to: String) -> R<u32> {
    let all = read()?;
    let (a, b) = find(&all, &from).zip(find(&all, &to)).ok_or("This place is gone. Open the page again.")?;
    let (p, q) = ((all[a].lat, all[a].lon), (all[b].lat, all[b].lon));
    if !london(p) || !london(q) { return Err("Only ways inside London can be looked up. Type the minutes.".into()); }
    // The next weekday: on a Sunday the trains go another way.
    let mut day = Local::now().date_naive() + Duration::days(1);
    while chrono::Datelike::weekday(&day).num_days_from_monday() > 4 { day += Duration::days(1); }
    let url = net::with(&format!("https://api.tfl.gov.uk/Journey/JourneyResults/{:.5},{:.5}/to/{:.5},{:.5}", p.0, p.1, q.0, q.1), &[("timeIs", "arriving"), ("date", &day.format("%Y%m%d").to_string()), ("time", "0900")]);
    minutes(&net::get("places-way.json", &url, 4).map_err(|_| "Transport for London did not answer. Type the minutes, or try again.")?).ok_or("Transport for London found no way there. Type the minutes.".into())
}
fn minutes(text: &str) -> Option<u32> { net::json(text).ok()?["journeys"].as_array()?.iter().filter_map(|j| j["duration"].as_u64()).min().map(|m| m.clamp(1, LONGEST.into()) as u32) }

// ---- The pieces of the map ----

const DAYS: u64 = 30;
/// About 200 MB of pieces stay on the disk, for a map without internet.
const PIECES: usize = 2500;

fn piece(z: u8, x: u32, y: u32) -> R<Vec<u8>> {
    if z > 14 || x >> z != 0 || y >> z != 0 { return Err("Not on the map".into()); }
    let dir = crate::foryou::local().join("map");
    let file = dir.join(format!("{z}-{x}-{y}.pbf"));
    let old = std::fs::metadata(&file).ok().and_then(|m| m.modified().ok()?.elapsed().ok());
    if old.is_some_and(|t| t.as_secs() < DAYS * 86_400) && let Ok(b) = std::fs::read(&file) { return Ok(b); }
    match fetch(z, x, y) {
        Ok(b) => {
            let _ = std::fs::create_dir_all(&dir).and_then(|()| { let t = dir.join(format!("{z}-{x}-{y}.new")); std::fs::write(&t, &b)?; std::fs::rename(&t, &file) });
            Ok(b)
        }
        Err(e) => std::fs::read(&file).map_err(|_| e), // an old one is better than a hole
    }
}
/// The address of the pieces has a date in it, and changes each week.
fn fetch(z: u8, x: u32, y: u32) -> R<Vec<u8>> {
    static BASE: Mutex<Option<(std::time::Instant, String)>> = Mutex::new(None);
    let base = {
        let mut b = BASE.lock().unwrap_or_else(|e| e.into_inner());
        if b.as_ref().is_none_or(|(t, _)| t.elapsed().as_secs() > 86_400) {
            let v = net::json(&net::get("map.json", "https://tiles.openfreemap.org/planet", 1)?)?;
            let url = v["tiles"][0].as_str().filter(|u| u.starts_with("https://tiles.openfreemap.org/")).ok_or("The map has another form now")?;
            *b = Some((std::time::Instant::now(), url.into()));
        }
        b.as_ref().map(|b| b.1.clone()).unwrap_or_default()
    };
    net::raw(&format!("map-{z}-{x}-{y}.pbf"), &base.replace("{z}", &z.to_string()).replace("{x}", &x.to_string()).replace("{y}", &y.to_string()), 8)
}
/// The oldest pieces go, once in each start.
fn sweep() {
    let Ok(dir) = std::fs::read_dir(crate::foryou::local().join("map")) else { return };
    let mut all: Vec<_> = dir.flatten().filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path()))).collect();
    if all.len() <= PIECES { return; }
    all.sort();
    for (_, p) in &all[..all.len() - PIECES] { let _ = std::fs::remove_file(p); }
}

#[tauri::command(async)]
pub fn map_piece(z: u8, x: u32, y: u32) -> R<tauri::ipc::Response> {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| { std::thread::spawn(sweep); });
    piece(z, x, y).map(tauri::ipc::Response::new)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calendar::Spot;
    use chrono::TimeZone;

    // Made-up spots: the corners of a grid, never anybody's home.
    fn at(name: &str, lat: f64, lon: f64, home: bool) -> Place { Place { name: name.into(), lat, lon, home, ..Place::default() } }
    fn three() -> Vec<Place> { vec![at("Home", 51.50, -0.10, true), at("Main campus", 51.52, -0.10, false), at("Campus", 51.60, -0.10, false)] }
    fn h(h: u32, m: u32) -> DateTime<Local> { Local.with_ymd_and_hms(2026, 5, 12, h, m, 0).unwrap() }
    fn ev(title: &str, a: DateTime<Local>, b: DateTime<Local>, place: &str) -> Spot { Spot { id: title.into(), title: title.into(), start: a.to_rfc3339(), end: b.to_rfc3339(), all_day: false, place: place.into() } }

    #[test]
    fn an_event_finds_its_place_by_its_own_words_or_by_its_name() {
        let mut all = three();
        put_event(&mut all, "-Maths", "campus").unwrap();
        let of = |t: &str, w: &str| place_of(&all, t, w).map(|i| all[i].name.as_str());
        assert_eq!([of("maths", ""), of("Maths", "Room 2, Main Campus"), of("Maths", "https://meet"), of("Art", "")], [Some("Campus"), Some("Main campus"), Some("Campus"), None]);
        assert_eq!(of("Art", "Homerton"), None, "a word inside another word is no place");
        put_event(&mut all, "Maths", "Home").unwrap();
        assert!(all[2].events.is_empty() && all[0].events == ["Maths"], "an event has one place");
        put_event(&mut all, "maths", "").unwrap();
        assert!(all[0].events.is_empty() && put_event(&mut all, "Maths", "Nowhere").is_err());
    }

    #[test]
    fn a_place_keeps_its_ways_with_a_new_name_and_loses_them_when_it_moves() {
        let mut all = three();
        put_way(&mut all, "Home", "Main campus", 25).unwrap();
        put(&mut all, "main campus", at(" Main  hall ", 51.52, -0.10, false)).unwrap();
        assert_eq!(all[0].ways.get("Main hall"), Some(&25));
        put_way(&mut all, "Main hall", "Home", 30).unwrap();
        assert!(all[0].ways.is_empty() && all[1].ways.get("Home") == Some(&30), "one number for both directions");
        put(&mut all, "Main hall", at("Main hall", 51.56, -0.10, false)).unwrap();
        assert!(all[1].ways.is_empty());
        assert!(put(&mut all, "", at("home", 1.0, 1.0, false)).is_err() && put(&mut all, "", at(" ", 1.0, 1.0, false)).is_err() && put(&mut all, "", at("X", 91.0, 1.0, false)).is_err());
        assert!(put_way(&mut all, "Home", "Home", 5).is_err());
    }

    #[test]
    fn it_says_when_to_leave_from_where_he_is() {
        let mut all = three();
        put_way(&mut all, "Home", "Main campus", 25).unwrap();
        let events = vec![ev("Later", h(14, 0), h(15, 0), "Campus"), ev("Maths", h(10, 0), h(11, 0), "Main campus"), ev("Art", h(11, 30), h(12, 0), "Main campus"), ev("Call", h(12, 0), h(12, 30), ""), ev("*Sam", h(9, 0), h(10, 0), "")];
        let s = stops(&all, events.clone(), h(8, 0), || None);
        let of = |n: &str| s.iter().find(|s| s.title == n).unwrap().way.clone();
        assert_eq!(of("Maths"), Some(Way { from: "Home".into(), mins: 25, about: false, leave: h(9, 25).to_rfc3339() }));
        assert_eq!((of("Art"), of("Call")), (None, None), "he is there already, and a call is nowhere");
        assert_eq!(of("Later").map(|w| (w.from, w.about)), Some(("Main campus".into(), true)), "the event before was there");
        assert_eq!(s.len(), 4, "a birthday is not here");
        // The laptop says he is at the campus, then that he is in another country.
        let first = |here: (f64, f64)| stops(&all, events.clone(), h(8, 0), || Some(here)).into_iter().find(|s| s.title == "Maths").unwrap().way;
        assert_eq!(first((51.6001, -0.10)).map(|w| w.from), Some("Campus".into()));
        assert_eq!(first((-33.9, 151.2)), None);
        assert!(stops(&all, events, h(10, 5), || None).iter().find(|s| s.title == "Maths").unwrap().way.is_none(), "it has begun");
    }

    #[test]
    fn a_guess_grows_with_the_way() {
        assert_eq!([guess(0.1), guess(1.0), guess(2.0), guess(2.1), guess(10.0)], [5, 20, 35, 25, 55]);
        assert!((far((0.0, 179.9), (0.0, -179.9)) - 22.0).abs() < 1.0);
    }

    #[test]
    fn answers_from_outside_are_read_and_pieces_off_the_map_are_not_asked() {
        let f = found(r#"[{"lat":"51.5","lon":"-0.1","name":"","display_name":"1, A Street, London"},{"lat":"x","lon":"1","display_name":"Bad"},{"lat":"1","lon":"2","name":"<b>Hall</b>","display_name":"Hall, Town"}]"#).unwrap();
        assert_eq!(f.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(), ["1, A Street", "Hall"]);
        assert_eq!((minutes(r#"{"journeys":[{"duration":31},{"duration":27}]}"#), minutes("{}")), (Some(27), None));
        assert!(piece(15, 0, 0).is_err() && piece(2, 4, 0).is_err() && piece(0, 0, 1).is_err());
        assert!(london((51.5, -0.1)) && !london((-33.9, 151.2)));
    }
}
