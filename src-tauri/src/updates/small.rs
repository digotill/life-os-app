//! "Good to know": lines that are there only when they change something for the user, four at most. Each source gives lists for everybody,
//! and what is the user's (the graphics card, the installed apps, the names of the bills) is compared here, so nobody learns it.

use super::net::{self, cut, get, json, link, norm, plain, R};
use super::{ai, Line};
use chrono::{DateTime, Datelike, Local, NaiveDate, NaiveDateTime, TimeDelta, Timelike, Utc};
use serde_json::Value;
use std::collections::BTreeMap;

/// A line, and the name it is remembered by, so one thing is said once. `None`: it may stand there every day.
pub type Good = (Line, Option<String>);

pub struct Mine { /** the driver of the AMD card and the card's name */ pub radeon: Option<(String, String)>, /** installed apps with their versions */ pub apps: Vec<(String, String)>, /** the names of apps and bills */ pub services: Vec<String>, /** two letters */ pub country: String, pub lat: f64 }

fn line(kind: &str, of: &str, text: String, url: Option<String>) -> Line { Line { id: net::id("g", of), kind: kind.into(), line: cut(&text, 220), url, points: None } }

/// What this computer knows for the lines. Read once a day.
#[cfg(not(test))]
pub fn mine(country: String, lat: f64) -> Mine {
    let apps: Vec<(String, String)> = crate::apps::installed::entries().into_iter().map(|e| (e.name, e.version)).collect();
    let money = crate::notes::read(&crate::notes::root().join("money").join("money.md")).unwrap_or_default();
    let services = apps.iter().map(|a| a.0.clone()).chain(bills(&money)).collect();
    Mine { radeon: radeon().filter(|_| tool().is_some()), apps, services, country, lat }
}

/// The names under "## Bills": "Streaming" of "- Streaming · £11.99 · day 12".
fn bills(money: &str) -> Vec<String> {
    money.lines().skip_while(|l| l.trim() != "## Bills").skip(1).take_while(|l| !l.starts_with("## ")).filter_map(|l| Some(l.trim().strip_prefix(['-', '*'])?.split('·').next()?.trim().to_string())).filter(|n| !n.is_empty()).collect()
}

/// The lines in the order they matter, and the sources that did not answer.
pub fn all(m: &Mine, now: DateTime<Local>) -> (Vec<Good>, Vec<String>) {
    let (mut out, mut fails) = (vec![], vec![]);
    std::thread::scope(|t| {
        let jobs = [
            ("Have I Been Pwned", t.spawn(|| leaks(&json(&get("breaches.json", "https://haveibeenpwned.com/api/v3/breaches", 12)?)?, &m.services, now.with_timezone(&Utc)))),
            ("AMD", t.spawn(|| match &m.radeon { Some((v, card)) => driver(v, card, now.date_naive()), None => Ok(vec![]) })),
            ("Frankfurter", t.spawn(|| money(now.date_naive()))),
            ("NOAA", t.spawn(|| if ["GB", "IE"].contains(&m.country.as_str()) { Ok(aurora(&json(&get("kp.json", "https://services.swpc.noaa.gov/products/noaa-planetary-k-index-forecast.json", 2)?)?, m.lat, now)) } else { Ok(vec![]) })),
            ("Launch Library", t.spawn(|| Ok(launches(&json(&get("launches.json", "https://ll.thespacedevs.com/2.3.0/launches/upcoming/?limit=30", 6)?)?, now)))),
            ("GitHub", t.spawn(|| tools(m, now))),
        ];
        for (name, j) in jobs {
            match j.join().unwrap_or(Err("stopped".into())) { Ok(l) => out.extend(l), Err(e) => fails.push(super::miss(name, &e)) }
        }
    });
    // the plain rate of the day stands last, a big change where the money is
    out.sort_by_key(|(l, once)| ["leak", "driver", "money", "aurora", "space", "tool"].iter().position(|k| *k == l.kind).unwrap_or(9) + if l.kind == "money" && once.is_none() { 9 } else { 0 });
    (out, fails)
}

// ---- A service lost its data ----

/// Leaks of the last week of a service the user has. The list is for everybody; the search is done here.
fn leaks(v: &Value, services: &[String], now: DateTime<Utc>) -> R<Vec<Good>> {
    let have: Vec<String> = services.iter().map(|s| norm(s)).filter(|s| s.len() >= 4).collect();
    let all = v.as_array().ok_or("not the format it had before")?;
    Ok(all.iter().filter_map(|b| {
        let added: DateTime<Utc> = b["AddedDate"].as_str()?.parse().ok()?;
        if now.signed_duration_since(added) > TimeDelta::days(7) || ["IsSensitive", "IsFabricated", "IsSpamList", "IsMalware", "IsRetired"].iter().any(|k| b[k] == true) { return None; }
        let (name, title) = (b["Name"].as_str().filter(|n| n.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c)))?, plain(b["Title"].as_str()?, 60));
        let site = norm(b["Domain"].as_str().unwrap_or_default().split('.').next().unwrap_or_default());
        let mine = [norm(&title), site].iter().any(|n| n.len() >= 4 && have.iter().any(|h| h == n || (n.len() >= 5 && h.starts_with(n.as_str()))));
        if !mine { return None; }
        let what: Vec<String> = b["DataClasses"].as_array().into_iter().flatten().filter_map(Value::as_str).take(3).map(|w| plain(w, 30).to_lowercase()).collect();
        let many = b["PwnCount"].as_u64().map(|n| format!(" of {} accounts", thousands(n))).unwrap_or_default();
        // the list also gets leaks of years ago, once somebody finds the data
        let when = b["BreachDate"].as_str().and_then(|d| d.parse::<NaiveDate>().ok()).filter(|d| (added.date_naive() - *d).num_days() > 365).map(|d| format!(" in {}", d.year())).unwrap_or_default();
        let text = format!("{title} lost data{many}{when}{}. Change your password there.", if what.is_empty() { String::new() } else { format!(": {}", what.join(", ")) });
        Some((line("leak", name, text, link(&format!("https://haveibeenpwned.com/Breach/{name}"))), Some(format!("leak {name}"))))
    }).take(2).collect())
}

fn thousands(n: u64) -> String {
    let s = n.to_string();
    s.char_indices().flat_map(|(i, c)| (i > 0 && (s.len() - i).is_multiple_of(3)).then_some(',').into_iter().chain([c])).collect()
}

// ---- The graphics driver ----

fn parts(v: &str) -> Vec<u32> { v.split('.').map(|p| p.parse().unwrap_or(0)).collect() }

/// AMD Software, the maker's own program that updates the driver. Without it the line does not come: Life OS has nothing to open.
fn tool() -> Option<std::path::PathBuf> {
    let p = std::path::PathBuf::from(std::env::var_os("ProgramFiles")?).join(r"AMD\CNext\CNext\RadeonSoftware.exe");
    p.is_file().then_some(p)
}

/// The press on the line about the graphics driver.
#[tauri::command(async)]
pub fn updates_driver() -> R<()> {
    let p = tool().ok_or("AMD Software is not on this PC.")?;
    crate::apps::win::launch(&p.to_string_lossy(), "", &p.parent().unwrap_or(&p).to_string_lossy())
}

/// The Adrenalin version and the name of the AMD card of this computer.
pub fn radeon() -> Option<(String, String)> {
    (0..8).find_map(|i| {
        let ask = |v: &str| crate::settings::reg(&["query", &format!(r"HKLM\SYSTEM\CurrentControlSet\Control\Class\{{4d36e968-e325-11ce-bfc1-08002be10318}}\{i:04}"), "/v", v]).and_then(|o| crate::settings::reg_value(&o));
        Some((ask("RadeonSoftwareVersion")?, ask("DriverDesc").unwrap_or_default()))
    })
}

/// AMD gives no list. A page with the number of a new version answers, a wrong number is not found.
fn driver(have: &str, card: &str, today: NaiveDate) -> R<Vec<Good>> {
    let months = [today, today.with_day(1).unwrap_or(today) - TimeDelta::days(1)];
    for (y, m, n) in months.iter().flat_map(|d| (1..=4).rev().map(|n| (d.year() % 100, d.month(), n))) {
        let v = format!("{y}.{m}.{n}");
        if parts(&v) <= parts(have) { return Ok(vec![]); }
        let url = format!("https://www.amd.com/en/resources/support-articles/release-notes/RN-RAD-WIN-{y}-{m}-{n}.html");
        match get(&format!("amd-{y}-{m}-{n}.html"), &url, 4) {
            Ok(page) if page.contains(&v) => return Ok(vec![(line("driver", &v, format!("The graphics driver Adrenalin {v} is out. You have {have}.{} AMD Software updates it.", fixed(&page, card)), None), Some(format!("driver {v}")))]),
            Ok(_) => {}
            Err(e) if e.contains("404") => {}
            Err(e) => return Err(e),
        }
    }
    Ok(vec![])
}

/// A fix that names the user's card: " It fixes: …".
fn fixed(page: &str, card: &str) -> String {
    let Some(model) = card.split_whitespace().find(|w| w.len() == 4 && w.bytes().all(|b| b.is_ascii_digit())) else { return String::new() };
    let part = page.split_once("Fixed Issues").map_or("", |(_, r)| r).split("Known Issues").next().unwrap_or_default();
    part.split("<li").skip(1).map(|l| plain(&format!("<li{}", l.split("</li").next().unwrap_or_default()), 110)).find(|l| l.contains(model)).map(|l| format!(" It fixes this: {}", if l.ends_with(['.', '…']) { l } else { l + "." })).unwrap_or_default()
}

// ---- The pound and the real ----

fn money(today: NaiveDate) -> R<Vec<Good>> {
    let v = json(&get("frankfurter.json", &format!("https://api.frankfurter.dev/v1/{}..?base=GBP&symbols=BRL", today - TimeDelta::days(30)), 1)?)?;
    pound(&v)
}

/// The plain rate, and before it a change of 3% or more in a week.
fn pound(v: &Value) -> R<Vec<Good>> {
    let days: BTreeMap<NaiveDate, f64> = v["rates"].as_object().ok_or("not the format it had before")?.iter().filter_map(|(d, r)| Some((d.parse().ok().filter(net::sane)?, r["BRL"].as_f64().filter(|n| *n > 0.0)?))).collect();
    let (Some((last, now)), true) = (days.iter().next_back(), days.len() >= 2) else { return Err("no rates".into()) };
    let week = days.range(..=*last - TimeDelta::days(7)).next_back().map(|d| (now / d.1 - 1.0) * 100.0);
    let big = week.filter(|w| w.abs() >= 3.0);
    let l = |text: String| Line { points: Some(days.values().map(|n| (n * 100.0).round() / 100.0).collect()), ..line("money", "GBP BRL", text, Some("https://frankfurter.dev/".into())) };
    // a big change is said once in its week, and then the plain rate is back
    let told = big.map(|w| (l(format!("£1 is R${now:.2}, {:.0}% {} than a week ago.", w.abs(), if w > 0.0 { "more" } else { "less" })), Some(format!("money {} {}", last.iso_week().week(), if w > 0.0 { "up" } else { "down" }))));
    Ok(told.into_iter().chain([(l(format!("£1 is R${now:.2}.")), None)]).collect())
}

// ---- Northern lights ----

/// Only for the coming night, and only when it is strong enough for the place: it reaches Scotland often and London hardly ever.
fn aurora(v: &Value, lat: f64, now: DateTime<Local>) -> Vec<Good> {
    // from April to September it is light until late, and nothing shows
    let (dusk, dawn) = if (4..=9).contains(&now.month()) { (22, 4) } else { (16, 7) };
    let (from, to) = (now.date_naive().and_hms_opt(dusk, 0, 0), (now.date_naive() + TimeDelta::days(1)).and_hms_opt(dawn, 0, 0));
    let need = if lat >= 55.0 { 5.0 } else if lat >= 53.0 { 6.0 } else { 7.0 };
    // rows of [time, kp, …] or objects with the same names; the time is UTC and the first of three hours
    let num = |v: &Value| v.as_f64().or(v.as_str().and_then(|s| s.parse().ok()));
    let best = v.as_array().into_iter().flatten().filter_map(|r| {
        let (t, kp) = (r["time_tag"].as_str().or(r[0].as_str())?, num(&r["kp"]).or(num(&r[1]))?);
        Some((NaiveDateTime::parse_from_str(&t.replace('T', " "), "%Y-%m-%d %H:%M:%S").ok().filter(net::sane)?.and_utc().with_timezone(&Local).naive_local(), kp))
    }).filter(|(t, _)| Some(*t + TimeDelta::hours(3)) > from && Some(*t) < to).max_by(|a, b| a.1.total_cmp(&b.1));
    best.filter(|(_, kp)| *kp >= need).map(|(t, _)| {
        let around = if t.hour() < 18 && t.date() == now.date_naive() { "in the early evening".to_string() } else { format!("around {}", t.format("%H:%M")) };
        (line("aurora", &now.date_naive().to_string(), format!("Northern lights may show tonight, best {around}. Look north, away from lights."), Some("https://www.swpc.noaa.gov/products/3-day-forecast".into())), None)
    }).into_iter().collect()
}

// ---- Space ----

const BIG: [&str; 9] = ["Falcon Heavy", "Starship", "SLS", "Space Launch System", "New Glenn", "Ariane 6", "Long March 5", "Long March 10", "Vulcan"];
const FAR: [&str; 6] = ["Human Exploration", "Planetary Science", "Astrophysics", "Lunar Exploration", "Robotic Exploration", "Heliophysics"];

/// One big start in the next day and a half: people on board, a trip to another world, or one of the biggest rockets.
fn launches(v: &Value, now: DateTime<Local>) -> Vec<Good> {
    v["results"].as_array().into_iter().flatten().filter_map(|l| {
        let net_time: DateTime<Utc> = l["net"].as_str()?.parse().ok()?;
        let ahead = net_time.signed_duration_since(now);
        if ahead < TimeDelta::zero() || ahead > TimeDelta::hours(36) || matches!(l["status"]["abbrev"].as_str(), Some("TBD" | "Failure" | "Hold")) { return None; }
        let rocket = plain(l["rocket"]["configuration"]["full_name"].as_str().or(l["rocket"]["configuration"]["name"].as_str()).or(l["name"].as_str()?.split(" | ").next())?, 40);
        let name = plain(l["mission"]["name"].as_str().or(l["name"].as_str()?.split(" | ").nth(1))?, 60);
        let kind = l["mission"]["type"].as_str().unwrap_or_default();
        if !FAR.contains(&kind) && !BIG.iter().any(|b| rocket.contains(b)) || name.to_lowercase().contains("starlink") { return None; }
        let t = net_time.with_timezone(&Local);
        let day = match (t.date_naive() - now.date_naive()).num_days() { 0 => "Today", 1 => "Tomorrow", _ => return None };
        let what = if kind == "Human Exploration" { ", with people on board" } else { "" };
        let film = l["vid_urls"].as_array().or(l["vidURLs"].as_array()).into_iter().flatten().find_map(|u| link(u["url"].as_str()?));
        let id = l["id"].as_str().unwrap_or(&name).to_string();
        Some((line("space", &id, format!("{day} at {}: the rocket {rocket} starts{what}. Mission: {name}.", t.format("%H:%M")), film), Some(format!("space {id}"))))
    }).take(1).collect()
}

// ---- Tools ----

/// New versions of the AI tools on this computer. Trial versions are no news.
fn tools(m: &Mine, now: DateTime<Local>) -> R<Vec<Good>> {
    let have = |name: &str| m.apps.iter().find(|a| norm(&a.0) == norm(name) || a.0.starts_with(&format!("{name} "))).map(|a| a.1.clone());
    let (mut out, mut failed) = (vec![], false);
    for (name, repo, there) in [("Ollama", "ollama/ollama", have("Ollama")), ("ComfyUI", "comfyanonymous/ComfyUI", have("ComfyUI").map(|_| String::new()))] {
        let Some(old) = there else { continue };
        let Ok(all) = ai::releases(repo) else { failed = true; continue };
        let Some((v, e)) = all.into_iter().find_map(|e| Some((ai::version(&e.title)?, e))) else { continue };
        if e.at.is_none_or(|d| now.signed_duration_since(d) > TimeDelta::days(4)) || (!old.is_empty() && parts(&v) <= parts(&old)) { continue; }
        let news = e.body.split("<li").nth(1).map(|l| plain(&format!("<li{}", l.split("</li").next().unwrap_or_default()), 110)).filter(|l| l.chars().count() > 8).map(|l| format!(" New: {}", if l.ends_with(['.', '…']) { l } else { l + "." })).unwrap_or_default();
        let yours = if old.is_empty() { String::new() } else { format!(" You have {old}.") };
        out.push((line("tool", &format!("{name} {v}"), format!("{name} {v} is out.{yours}{news}"), Some(e.link.clone())), Some(format!("tool {name} {v}"))));
    }
    if failed && out.is_empty() { Err("no releases".into()) } else { Ok(out) }
}

// ---- It is not you ----

/// "Claude has a problem right now", for `weather.json`: it is news for an hour, not for a day.
pub fn status() -> R<Vec<Line>> {
    let all = [("Claude", "claude", "https://status.claude.com"), ("GitHub", "github", "https://www.githubstatus.com")];
    let said: Vec<R<Option<Line>>> = std::thread::scope(|t| all.map(|(name, file, site)| t.spawn(move || Ok(trouble(name, site, &json(&get(&format!("status-{file}.json"), &format!("{site}/api/v2/summary.json"), 2)?)?)))).map(|h| h.join().unwrap_or(Err("stopped".into()))).into_iter().collect());
    if said.iter().all(Result::is_err) { return Err("no answer".into()); }
    Ok(said.into_iter().filter_map(Result::ok).flatten().collect())
}

fn trouble(name: &str, site: &str, v: &Value) -> Option<Line> {
    if !matches!(v["status"]["indicator"].as_str()?, "minor" | "major" | "critical") { return None; }
    let open = v["incidents"].as_array().into_iter().flatten().find(|i| !matches!(i["status"].as_str(), Some("resolved" | "postmortem")) && i["impact"] != "none")?;
    let what = plain(open["name"].as_str().unwrap_or_default(), 120);
    let text = if what.is_empty() { format!("{name} has a problem right now.") } else { format!("{name} has a problem right now: {}.", what.trim_end_matches('.')) };
    Some(line("status", &format!("{name} {}", open["id"].as_str().unwrap_or_default()), text, Some(format!("{site}/"))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json as j;

    fn at(s: &str) -> DateTime<Local> { NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M").unwrap().and_local_timezone(Local).unwrap() }
    fn day(s: &str) -> NaiveDate { s.parse().unwrap() }
    fn mine() -> Mine { Mine::made_up() }
    impl Mine { pub fn made_up() -> Mine { Mine { radeon: Some(("26.11.1".into(), "AMD Radeon RX 9070 XT".into())), apps: vec![("Ollama version 0.30.1".into(), "0.30.1".into()), ("ComfyUI".into(), "0.6.2".into())], services: vec!["Samplify".into(), "Rent".into(), "Discord".into()], country: "GB".into(), lat: 51.5 } } }
    fn sample(f: &str) -> Value { json(&get(f, "", 1).unwrap()).unwrap() }

    #[test]
    fn a_leak_counts_only_for_a_service_he_has() {
        let v = sample("breaches.json");
        let now = "2026-12-22T09:00:00Z".parse().unwrap();
        let l = leaks(&v, &mine().services, now).unwrap();
        assert_eq!(l.iter().map(|l| l.0.line.as_str()).collect::<Vec<_>>(), ["Samplify lost data of 4,120,000 accounts: email addresses, passwords, names. Change your password there."]);
        assert_eq!(l[0].0.url.as_deref(), Some("https://haveibeenpwned.com/Breach/Samplify"));
        assert!(leaks(&v, &["Rent".into(), "Sam".into(), "PrivateDates".into()], now).unwrap().is_empty(), "short names, others, and what nobody should see on a page");
        assert!(leaks(&v, &mine().services, now + TimeDelta::days(20)).unwrap().is_empty());
        let mut old = v[0].clone();
        old["BreachDate"] = j!("2021-03-01");
        assert!(leaks(&j!([old]), &mine().services, now).unwrap()[0].0.line.starts_with("Samplify lost data of 4,120,000 accounts in 2021: email addresses"));
        assert!(leaks(&j!({}), &[], now).is_err());
        assert_eq!((thousands(999), thousands(1000), thousands(1234567)), ("999".into(), "1,000".into(), "1,234,567".into()));
        assert_eq!(bills("## Income\n- Pay · £1\n## Bills\n- Streaming · £11.99 · day 12\n* Phone\n\n## Plan\n- Food · £9"), ["Streaming", "Phone"]);
    }

    #[test]
    fn a_new_driver_is_found_by_its_page() {
        let l = driver("26.11.1", "AMD Radeon RX 9070 XT", day("2026-12-22")).unwrap();
        assert_eq!(l[0].0.line, "The graphics driver Adrenalin 26.12.1 is out. You have 26.11.1. It fixes this: Sample Game may stop on Radeon RX 9070 series cards. AMD Software updates it.");
        assert_eq!(l[0].0.url, None, "the press opens AMD's own program");
        assert!(driver("26.12.1", "", day("2026-12-22")).unwrap().is_empty(), "he has it");
        assert!(driver("27.1.1", "", day("2026-12-22")).unwrap().is_empty());
        assert_eq!(driver("26.10.1", "AMD Radeon(TM) Graphics", day("2027-01-05")).unwrap()[0].0.line, "The graphics driver Adrenalin 26.12.1 is out. You have 26.10.1. AMD Software updates it.", "the month before counts too");
        assert!(driver("25.1.1", "", day("2026-06-05")).unwrap().is_empty());
        assert!(parts("26.9.2") < parts("26.12.1") && parts("26.12.1") < parts("26.12.1.1"));
    }

    #[test]
    fn the_pound_is_told_and_a_big_change_first() {
        let l = money(day("2026-12-22")).unwrap();
        assert_eq!((l[0].0.line.as_str(), l[0].1.is_some()), ("£1 is R$7.26.", false));
        assert!(l[0].0.points.as_ref().unwrap().len() >= 20);
        let l = pound(&j!({ "rates": { "2026-12-14": { "BRL": 7.0 }, "2026-12-21": { "BRL": 7.35 }, "2026-12-22": { "BRL": 7.35 } } })).unwrap();
        assert_eq!(l.iter().map(|l| (l.0.line.as_str(), l.1.as_deref())).collect::<Vec<_>>(), [("£1 is R$7.35, 5% more than a week ago.", Some("money 52 up")), ("£1 is R$7.35.", None)], "the plain one is there for the days after");
        assert_eq!(l[0].0.id, l[1].0.id, "so only one of the two stands on a page");
    }

    #[test]
    fn northern_lights_only_on_a_strong_night() {
        let v = j!([["time_tag", "kp", "observed", "noaa_scale"], ["2026-12-22 03:00:00", "8.00", "observed", null], ["2026-12-22 21:00:00", "6.33", "predicted", "G2"], ["2026-12-23 21:00:00", "9.00", "predicted", null]]);
        assert!(aurora(&v, 51.5, at("2026-12-22 08:00")).is_empty());
        assert!(aurora(&v, 57.1, at("2026-12-22 08:00"))[0].0.line.starts_with("Northern lights may show tonight, best around "));
        assert_eq!(aurora(&j!([{ "time_tag": "2026-12-22T21:00:00", "kp": 7.67 }]), 51.5, at("2026-12-22 08:00")).len(), 1);
        let june = |t: &str| aurora(&j!([{ "time_tag": t, "kp": 9.0 }]), 57.1, at("2026-06-22 08:00")).len();
        assert_eq!((june("2026-06-22T15:00:00"), june("2026-06-23T02:00:00")), (0, 1), "nothing shows in daylight");
        for bad in [j!({}), j!([]), j!([5, null, ["x", "y"], {}])] { assert!(aurora(&bad, 60.0, at("2026-12-22 08:00")).is_empty()); }
    }

    #[test]
    fn only_a_big_start_is_told() {
        let v = sample("launches.json");
        let now: DateTime<Local> = "2026-12-22T07:00:00Z".parse::<DateTime<Utc>>().unwrap().with_timezone(&Local);
        let l = launches(&v, now);
        assert_eq!(l.len(), 1);
        assert!(l[0].0.line.contains("the rocket Ariane 6 starts. Mission: Sample Telescope.") && l[0].0.url.as_deref() == Some("https://www.youtube.com/watch?v=aqz-KE-bpKQ"), "{}", l[0].0.line);
        assert!(launches(&v, now + TimeDelta::days(9)).is_empty() && launches(&j!({ "results": [{}, 5] }), now).is_empty() && launches(&j!([]), now).is_empty());
    }

    #[test]
    fn a_tool_is_news_when_it_is_here_and_older() {
        let l = tools(&mine(), at("2026-12-22 08:00")).unwrap();
        assert_eq!(l.iter().map(|l| l.0.line.as_str()).collect::<Vec<_>>(), ["ComfyUI 0.49.3 is out. New: Pictures are made faster on AMD cards."], "Ollama's is weeks old");
        assert!(tools(&Mine { apps: vec![], ..mine() }, at("2026-12-22 08:00")).unwrap().is_empty());
        assert_eq!(tools(&mine(), at("2026-12-03 08:00")).unwrap()[0].0.line, "Ollama 0.31.0 is out. You have 0.30.1.");
    }

    #[test]
    fn a_problem_shows_only_while_it_is_there() {
        assert_eq!(status().unwrap().iter().map(|l| l.line.as_str()).collect::<Vec<_>>(), ["Claude has a problem right now: Errors on sample requests."]);
        for ok in [j!({ "status": { "indicator": "none" }, "incidents": [] }), j!({ "status": { "indicator": "major" }, "incidents": [{ "name": "x", "status": "resolved", "impact": "major" }] }), j!({}), j!(5)] { assert_eq!(trouble("Claude", "https://a.example", &ok), None); }
    }

    #[test]
    fn the_lines_stand_in_the_order_they_matter() {
        let (l, fails) = all(&mine(), at("2026-12-22 08:00"));
        assert!(fails.is_empty(), "{fails:?}");
        assert_eq!(l.iter().map(|l| l.0.kind.as_str()).collect::<Vec<_>>(), ["leak", "driver", "space", "tool", "money"]);
    }
}
