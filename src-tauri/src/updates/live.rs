//! Asks the real services, one line for each. By hand, on a computer with internet:
//! `LIFEOS_UPDATES_LIVE=1 cargo test updates_live -- --ignored --nocapture --test-threads=1`
//! The titles, the services and the cities are made up here: nothing of the user's is read, but the version of the graphics driver.
//! `updates_live_edition` asks Claude once and leaves the edition in the temp folder.

use super::*;
use places::City;

fn on() -> bool { let on = fake().is_none(); if !on { println!("Set LIFEOS_UPDATES_LIVE=1 first."); } on }

/// Prints what came, and keeps the name of what did not.
fn tell<T>(bad: &mut Vec<String>, name: &str, r: R<T>, say: impl FnOnce(&T) -> String) {
    match r { Ok(v) => { let s = say(&v); println!("{} {name}: {s}", if s.is_empty() || s.starts_with("0 ") { "EMPTY" } else { "ok   " }); } Err(e) => { println!("FAIL  {name}: {e}"); bad.push(name.into()); } }
}
fn first(l: &[Raw]) -> String { format!("{} stories. {}", l.len(), l.first().map(|r| format!("{} | {} | {}", r.title, r.url, r.picture.clone().unwrap_or_default())).unwrap_or_default()) }

fn cities() -> Vec<City> {
    let c = |name: &str, lat, lon, zone: &str, country: &str, area: &str, state: &str| City { name: name.into(), lat, lon, zone: zone.into(), country: country.into(), area: area.into(), state: state.into() };
    vec![c("London", 51.5, -0.1, "Europe/London", "GB", "Greater London", "England"), c("São Paulo", -23.5, -46.6, "America/Sao_Paulo", "BR", "São Paulo", "São Paulo")]
}

#[test]
#[ignore = "asks the real services"]
fn updates_live_news() {
    if !on() { return; }
    let (now, mut bad) = (Local::now(), vec![]);
    tell(&mut bad, "Wikipedia", world::wikipedia(now, &countries::chosen(&serde_json::Value::Null)), |w| format!("{} Picture: {}", first(&w.stories), w.picture.as_ref().map(|p| format!("{} ({})", p.line, p.credit)).unwrap_or("none".into())));
    tell(&mut bad, "Agência Brasil", world::brazil(), |l| first(l));
    for c in countries::ALL.iter().filter(|c| c.room.is_some()) { tell(&mut bad, c.name, world::home(c, &|_| false), |l| format!("{} stories. {:?}", l.len(), l.iter().map(|x| x.0.line.as_str()).collect::<Vec<_>>())); }
    let a = ai::all(now);
    println!("AI: {} stories, no answer from {:?}", a.stories.len(), a.fails);
    for r in &a.stories { println!("      {} | {} | {:?}", r.source, r.title, a.extra.get(&r.id)); }
    bad.extend(a.fails);
    assert!(bad.is_empty(), "no answer: {bad:?}");
}

/// Every newsroom of every topic, and what is big there now.
#[test]
#[ignore = "asks the real services"]
fn updates_live_topics() {
    if !on() { return; }
    let now = Local::now();
    let all: Vec<&'static topics::Topic> = topics::TOPICS.iter().collect();
    let wiki = world::wikipedia(now, &countries::chosen(&serde_json::Value::Null)).ok().map(|w| w.sides);
    let mut found = topics::sort(&all, topics::fetch(&all, now), wiki.as_deref(), now);
    for t in all {
        let big = found.of.remove(t.id).unwrap_or_default();
        println!("{}: {} big headlines, one source each. On the page:", t.id, big.len());
        for b in topics::pick(big, &[], 6) { println!("      {:?} | {} | {} | {}", b.kind, b.raw.source, b.raw.title, b.raw.url); }
    }
    assert!(found.fails.is_empty(), "no answer: {:?}", found.fails);
}

#[test]
#[ignore = "asks the real services"]
fn updates_live_weather() {
    if !on() { return; }
    let (now, all, mut bad) = (Local::now(), cities(), vec![]);
    println!("Windows says {:?}, that is {:?}", places::windows_zone(), places::country(&[], &places::windows_zone()));
    tell(&mut bad, "Open-Meteo", fresh::live(&all).ok_or("no answer".into()), |w| w.iter().map(|c| format!("{} {}°, {} {:?}. ", c.name, c.now, c.rain, c.note)).collect());
    for c in &all { tell(&mut bad, if c.country == "GB" { "Met Office" } else { "INMET" }, warnings::of(c, now), |w| w.as_ref().map_or("no warning now".into(), |w| w.line.clone())); }
    tell(&mut bad, "Search for a city", places::set(&[], &["Leeds".into(), "Curitiba, Brazil".into()], places::search), |l| format!("{l:?}"));
    assert!(bad.is_empty(), "no answer: {bad:?}");
}

#[test]
#[ignore = "asks the real services"]
fn updates_live_lines() {
    if !on() { return; }
    let (now, mut bad) = (Local::now(), vec![]);
    println!("The driver here: {:?}", small::radeon());
    // an old driver and old tools, so there is something to say
    let mine = small::Mine { services: ["Adobe", "LinkedIn", "Discord"].map(String::from).to_vec(), radeon: Some(("20.1.1".into(), "AMD Radeon RX 9070 XT".into())), apps: vec![("Ollama".into(), "0.1.0".into()), ("ComfyUI".into(), "0.0.1".into())], country: "GB".into(), lat: 58.0 };
    let (lines, fails) = small::all(&mine, now);
    for (l, _) in &lines { println!("      {} | {} | {:?} | {} points", l.kind, l.line, l.url, l.points.as_ref().map_or(0, Vec::len)); }
    bad.extend(fails);
    tell(&mut bad, "Status pages", small::status(), |l| if l.is_empty() { "no problem now".into() } else { format!("{l:?}") });
    let d = tests::tmp("live-lists");
    let words = |l: &[&str]| l.iter().map(|s| s.to_string()).collect();
    let t = lists::Titles { games: words(&["Portal 2", "Cyberpunk 2077", "Hades II"]), have: vec![] };
    let (mut items, fails) = lists::all(&t, &d, "GB", now, &|_| false);
    lists::covers(&mut items, &d, now.date_naive());
    for (o, _) in &items { println!("      {o:?}"); }
    println!("      steam.json: {}", fs::read_to_string(d.join("steam.json")).unwrap_or_default());
    bad.extend(fails);
    assert!(bad.is_empty(), "no answer: {bad:?}");
}

/// One whole edition. A test has no key, so the headlines stand as their sources wrote them.
#[test]
#[ignore = "asks the real services"]
fn updates_live_edition() {
    if !on() { return; }
    let (d, now) = (tests::tmp("live"), Local::now());
    let day = edition_day(now.naive_local());
    let mut s = Saved::default();
    let parts = topics::wanted(&serde_json::Value::Null, &["brazil", "uk"]);
    begin(&mut s, &parts, now);
    let desk = Desk { dir: d.clone(), day, now, home: countries::chosen(&serde_json::Value::Null), saved: Mutex::new(s) };
    desk.make(&parts);
    let s = load(&d, day).unwrap();
    println!("{}\n{}", serde_json::to_string_pretty(&s).unwrap(), day_file(&d, day).display());
    println!("Made in {} seconds. Failed: {:?}", (Local::now() - now).num_seconds(), s.edition.failed);
    assert!(s.edition.one.is_some() && s.edition.waiting.is_empty() && s.edition.claude.as_deref() == Some(crate::claude::NO_KEY));
}
