//! "New for you": big games only. What is out today, a big sale with its per cent off, and a free game that many people know. Three at most.
//! Steam gives its best sellers and its sale to everybody. It gets the names of the planned games once, as For you does, and then only
//! their numbers. Epic gives its free games, and Steam says how many people know each. New episodes stand in Media, under For you.

use super::net::{self, cut, get, json, link, norm, plain, with, R};
use super::Out;
use crate::foryou::{steam_rows, Game as Row};
use crate::notes::write_atomic;
use chrono::{DateTime, Datelike, Local, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

/// One for the page, and the name it is remembered by, so it is shown once.
pub type Item = (Out, String);

#[derive(Default)]
pub struct Titles { /** the planned games */ pub games: Vec<String>, /** games he has */ pub have: Vec<String> }

impl Titles {
    #[cfg(not(test))]
    pub fn read() -> Titles {
        let games = crate::notes::read(&crate::notes::root().join("media").join("games.md")).unwrap_or_default();
        Titles { games: planned(&games), have: crate::games::installed().into_iter().map(|g| g.name).collect() }
    }
}
fn planned(games: &str) -> Vec<String> { crate::media::parse("games", games).unwrap_or_default().into_iter().filter(|e| e.section == "Backlog").map(|e| e.title).collect() }

/// Everything found, the most useful first, and the sources that did not answer. `known` says whether a name was shown before.
pub fn all(t: &Titles, dir: &Path, country: &str, now: DateTime<Local>, known: &(dyn Fn(&str) -> bool + Sync)) -> (Vec<Item>, Vec<String>) {
    let day = now.date_naive();
    let (mut by, mut fails): ([Vec<Item>; 4], Vec<String>) = Default::default();
    std::thread::scope(|s| {
        let jobs = [ // his planned games first
            ("Steam", s.spawn(|| if t.games.is_empty() { Ok(vec![]) } else { steam(&t.games, dir, country, day, known) })),
            ("Steam", s.spawn(|| shop(country, &t.have, day))),
            ("Epic Games", s.spawn(|| { let l = free(&json(&get("epic.json", &with("https://store-site-backend-static.ak.epicgames.com/freeGamesPromotions", &[("locale", "en-US"), ("country", if country == "BR" { "BR" } else { "GB" }), ("allowCountries", if country == "BR" { "BR" } else { "GB" })]), 4)?)?, &t.have, now)?; famous(l) })),
        ];
        for (name, h) in jobs {
            match h.join().unwrap_or(Err("stopped".into())) {
                Ok(l) => for i in l { let k = KINDS.iter().position(|k| *k == i.0.kind).unwrap_or(3); by[k].push(i); },
                Err(e) => { let n = super::miss(name, &e); if !fails.contains(&n) { fails.push(n); } }
            }
        }
    });
    // a free game is told on its first and on its last day
    by[3].retain(|i| !known(&i.1) || i.0.until.as_deref() == Some(day.to_string().as_str()));
    for l in 0..3 { by[l].retain(|i| !known(&i.1)); }
    let mut had = std::collections::BTreeSet::new(); // a planned game can also stand among the best sellers
    for l in &mut by { l.retain(|i| had.insert(norm(&i.0.title))); }
    (mix(by), fails)
}

const KINDS: [&str; 4] = ["out", "sale", "cheaper", "free"];

/// What is out comes first; then one of each other kind, so a sale does not fill the page.
fn mix([out, sale, cheaper, free]: [Vec<Item>; 4]) -> Vec<Item> {
    let mut rest = [sale.into_iter(), cheaper.into_iter(), free.into_iter()];
    let mut all: Vec<Item> = out.into_iter().take(3).collect();
    while all.len() < 3 {
        let n = all.len();
        for r in &mut rest { if all.len() < 3 && let Some(i) = r.next() { all.push(i); } }
        if all.len() == n { break; }
    }
    all
}

fn item(kind: &str, of: &str, title: &str, line: String, url: Option<String>, cover: Option<String>) -> Item {
    (Out { id: net::id("o", of), kind: kind.into(), title: cut(title, 100), line: cut(&line, 160), url, cover, ..Out::default() }, of.to_string())
}

// ---- Big games ----

/// So many people wrote a review of a game that everybody knows. A new one has fewer, but it already sells best.
const FAMOUS: u64 = 50_000;
const NEW: u64 = 1_000;
/// A sale is big from here on.
const HALF: u32 = 50;

/// Steam's best sellers: which big game is new, whether the whole shop has a sale, and which big game is cheap.
fn shop(country: &str, have: &[String], day: NaiveDate) -> R<Vec<Item>> {
    let cc = if country == "BR" { "br" } else { "gb" };
    let ask = |file: &str, more: &[(&str, &str)]| {
        let mut words = vec![("filter", "topsellers"), ("category1", "998"), ("cc", cc), ("l", "english"), ("start", "0"), ("count", "50"), ("infinite", "1")];
        words.extend(more);
        get(file, &with("https://store.steampowered.com/search/results/", &words), 6).and_then(|t| steam_rows(&t))
    };
    let top = ask("steam-top.json", &[])?;
    pause();
    let sale = ask("steam-sale.json", &[("specials", "1")])?;
    pause();
    let name = get("steam-front.json", &with("https://store.steampowered.com/api/featuredcategories", &[("cc", cc), ("l", "english")]), 4).and_then(|t| json(&t)).ok().and_then(|v| sale_name(&v));
    Ok(big(&top, &sale, name, have, day))
}
fn pause() { if net::fake().is_none() { std::thread::sleep(Duration::from_millis(2000)); } }

/// "Steam Winter Sale", from what the front page of the shop shows big.
fn sale_name(v: &Value) -> Option<String> {
    v.as_object()?.values().filter(|c| c["id"] == "cat_spotlight").flat_map(|c| c["items"].as_array().into_iter().flatten()).find_map(|i| {
        let n = plain(i["name"].as_str()?, 60);
        let small = n.to_lowercase();
        (small.contains("sale") && ["winter", "summer", "autumn", "spring"].iter().any(|w| small.contains(w))).then(|| if small.contains("steam") { n } else { format!("Steam {n}") })
    })
}

fn big(top: &[Row], sale: &[Row], name: Option<String>, have: &[String], day: NaiveDate) -> Vec<Item> {
    let have: Vec<String> = have.iter().map(|h| norm(h)).collect();
    let wanted = |g: &&Row| !g.adult && !have.contains(&norm(&g.name));
    let mut out: Vec<Item> = top.iter().take(25).filter(wanted).filter(|g| g.reviews >= NEW && g.date.is_some_and(|d| (0..=2).contains(&(day - d).num_days())))
        .map(|g| item("out", &format!("steam {}", g.id), &g.name, if g.date == Some(day) { "A big new game, out today.".into() } else { format!("A big new game, out since {}.", g.date.unwrap_or(day).format("%A")) }, store(&g.id), None)).collect();
    let mut cheap: Vec<&Row> = sale.iter().chain(top).filter(wanted).filter(|g| g.off >= HALF && g.reviews >= FAMOUS && !g.price.is_empty()).collect();
    cheap.sort_by_key(|g| (std::cmp::Reverse(g.reviews), &g.id));
    cheap.dedup_by_key(|g| g.id.clone());
    // the four big sales of the year: most of what sells best is cheaper then
    let whole = top.len() >= 20 && top.iter().filter(|g| g.off > 0).count() * 2 > top.len();
    if whole || name.is_some() {
        let most = sale.iter().chain(top).map(|g| g.off).max().unwrap_or(0);
        let some: Vec<String> = cheap.iter().take(3).map(|g| format!("{} {}%", cut(&g.name, 40), g.off)).collect();
        let name = name.unwrap_or("Big sale on Steam".into());
        let line = match some.len() { 0 => format!("Up to {most}% off."), _ => format!("Up to {most}% off. {}.", some.join(", ")) };
        let mut i = item("sale", &format!("sale {} {}", norm(&name), day.year()), &name, line, link("https://store.steampowered.com/specials/"), None);
        i.0.off = Some(most).filter(|m| *m > 0);
        out.push(i);
    }
    out.extend(cheap.into_iter().take(3).map(|g| cheaper(&g.id, &g.name, g.off, &g.price, &g.was)));
    out
}

/// "£14.99, was £59.99", with the per cent beside it. The name it is remembered by has the price, so the same sale is told once.
fn cheaper(id: &str, game: &str, off: u32, now: &str, was: &str) -> Item {
    let mut i = item("cheaper", &format!("sale {id} {now}"), game, if was.is_empty() { format!("{now} on Steam.") } else { format!("{now} on Steam, was {was}.") }, store(id), None);
    i.0.off = Some(off);
    i
}

// ---- Steam ----

/// `steam.json`: a planned game's number, so its name is asked once. An empty number: Steam has no game of that name.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
struct Game { id: String, /** the day Steam was last asked about it, counted from the year 1 */ asked: i32, /** not out when Steam was last asked, or out and not told yet */ soon: bool, /** Steam said whether it is out */ seen: bool }

const ASKS: usize = 10;

fn steam(games: &[String], dir: &Path, country: &str, day: NaiveDate, known: &(dyn Fn(&str) -> bool + Sync)) -> R<Vec<Item>> {
    let file = dir.join("steam.json");
    let mut book: BTreeMap<String, Game> = std::fs::read_to_string(&file).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let rest = || if net::fake().is_none() { std::thread::sleep(Duration::from_millis(500)) };
    let old = |g: &Game| g.asked + 30 <= day.num_days_from_ce();
    let unknown: Vec<&String> = games.iter().filter(|g| book.get(&norm(g)).is_none_or(|b| b.id.is_empty() && old(b))).take(ASKS).collect();
    let mut answered = unknown.is_empty();
    for g in unknown {
        rest();
        let id = if net::fake().is_some() { net::id("", g).bytes().map(u32::from).sum::<u32>().to_string() } else { match crate::covers::cover_steam(g.clone()) { Ok(id) => id.unwrap_or_default(), Err(_) => break } };
        answered = true;
        book.insert(norm(g), Game { id, asked: day.num_days_from_ce(), ..Game::default() });
    }
    let have: Vec<(&String, String)> = games.iter().filter_map(|g| Some((g, book.get(&norm(g)).filter(|b| !b.id.is_empty())?.id.clone()))).collect();
    if have.is_empty() { return if answered { let _ = keep(&file, &book); Ok(vec![]) } else { Err("no answer".into()) }; }
    let cc = if country == "BR" { "br" } else { "gb" };
    let mut out: Vec<Item> = vec![];
    // the games that were not out, and one by one those never looked at
    let mut look: Vec<&(&String, String)> = have.iter().filter(|(g, _)| book.get(&norm(g)).is_some_and(|b| b.soon || !b.seen)).collect();
    look.sort_by_key(|(g, _)| { let b = &book[&norm(g)]; (!b.soon, b.asked) }); // they take turns
    for (g, id) in look.into_iter().take(ASKS) {
        rest();
        let Ok(v) = get("steam-date.json", &with("https://store.steampowered.com/api/appdetails", &[("appids", id), ("filters", "release_date"), ("cc", cc), ("l", "english")]), 1).and_then(|s| json(&s)) else { break };
        if v[id.as_str()]["success"].is_null() { break } // "too many questions": no answer, so the day the game comes out is not missed
        let Some(b) = book.get_mut(&norm(g)) else { continue };
        b.asked = day.num_days_from_ce();
        let d = &v[id.as_str()]["data"]["release_date"];
        b.seen = true;
        if !d.is_object() { continue; } // Steam says nothing about it now: one that was not out is asked again
        let (date, key) = (d["date"].as_str().and_then(steam_day), format!("steam {id}"));
        // It is told until a page of another day had it: a full page can leave it out, and the PC can be off on the day.
        let tell = (date == Some(day) || (b.soon && d["coming_soon"] == false)) && !known(&key);
        if tell { out.push(item("out", &key, g, match date.filter(|d| *d < day) { Some(d) => format!("The game came out on {}.", d.format("%-d %B")), None => "The game is out today.".into() }, store(id), None)); }
        b.soon = tell || (d["coming_soon"] == true && date != Some(day));
    }
    let ids: Vec<&str> = have.iter().map(|h| h.1.as_str()).collect();
    let mut sales: Vec<(u32, Item)> = vec![];
    let mut fail = None;
    for some in ids.chunks(50) {
        match get("steam-prices.json", &with("https://store.steampowered.com/api/appdetails", &[("appids", &some.join(",")), ("filters", "price_overview"), ("cc", cc)]), 2).and_then(|s| json(&s)) {
            Ok(v) => sales.extend(have.iter().filter(|h| some.contains(&h.1.as_str())).filter_map(|(g, id)| sale(&v[id.as_str()], g, id))),
            Err(e) => fail = Some(e),
        }
    }
    let _ = keep(&file, &book);
    sales.sort_by_key(|s| std::cmp::Reverse(s.0));
    out.extend(sales.into_iter().map(|s| s.1));
    if let (true, Some(e)) = (out.is_empty(), fail) { return Err(e); }
    Ok(out)
}
fn keep(file: &Path, book: &BTreeMap<String, Game>) -> R<()> { write_atomic(file, &serde_json::to_string(book).map_err(|e| e.to_string())?) }
fn store(id: &str) -> Option<String> { link(&format!("https://store.steampowered.com/app/{id}/")) }
fn steam_day(s: &str) -> Option<NaiveDate> { ["%d %b, %Y", "%b %d, %Y", "%d %b %Y"].iter().find_map(|f| NaiveDate::parse_from_str(s.trim(), f).ok()) }

/// A planned game that is a third cheaper or more.
fn sale(v: &Value, game: &str, id: &str) -> Option<(u32, Item)> {
    let p = &v["data"]["price_overview"];
    let off = p["discount_percent"].as_u64().filter(|o| (33..=100).contains(o))? as u32;
    let (now, was) = (plain(p["final_formatted"].as_str()?, 20), plain(p["initial_formatted"].as_str()?, 20));
    if now.is_empty() || was.is_empty() { return None; }
    Some((off, cheaper(id, game, off, &now, &was)))
}

// ---- A free game ----

/// Epic's free games of this week. It is no official service and can stop without a word.
fn free(v: &Value, have: &[String], now: DateTime<Local>) -> R<Vec<Item>> {
    let all = v["data"]["Catalog"]["searchStore"]["elements"].as_array().ok_or("not the format it had before")?;
    let have: Vec<String> = have.iter().map(|h| norm(h)).collect();
    Ok(all.iter().filter_map(|g| {
        let title = plain(g["title"].as_str()?, 100);
        let time = |v: &Value| v.as_str().and_then(|t| t.parse::<DateTime<Utc>>().ok()).filter(net::sane);
        let end = g["promotions"]["promotionalOffers"].as_array()?.iter().flat_map(|o| o["promotionalOffers"].as_array().into_iter().flatten()).find_map(|o| {
            let (a, b) = (time(&o["startDate"])?, time(&o["endDate"])?);
            (o["discountSetting"]["discountPercentage"].as_u64() == Some(0) && a <= now && now < b).then_some(b)
        })?.with_timezone(&Local);
        if title.is_empty() || title == "Mystery Game" || have.contains(&norm(&title)) { return None; }
        let slug = g["catalogNs"]["mappings"][0]["pageSlug"].as_str().or(g["offerMappings"][0]["pageSlug"].as_str()).or(g["productSlug"].as_str()).map(|s| s.trim_end_matches("/home")).filter(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || "-_/".contains(c)));
        let pic = |t: &str| g["keyImages"].as_array().into_iter().flatten().find(|i| i["type"] == t).and_then(|i| link(&i["url"].as_str()?.trim().replace(' ', "%20")));
        let url = slug.and_then(|s| link(&format!("https://store.epicgames.com/en-US/p/{s}"))).or_else(|| link("https://store.epicgames.com/en-US/free-games"));
        let mut i = item("free", &format!("free {}", norm(&title)), &title, format!("Free on Epic Games until {} at {}.", end.format("%A"), end.format("%H:%M")), url, pic("OfferImageTall").or_else(|| pic("Thumbnail")));
        i.0.until = Some(end.date_naive().to_string());
        Some(i)
    }).collect())
}

/// Only a free game that many people know: Steam sells most of them too, and says how many wrote a review there.
fn famous(l: Vec<Item>) -> R<Vec<Item>> {
    let mut out = vec![];
    for i in l {
        let rows = get("steam-find.json", &with("https://store.steampowered.com/search/results/", &[("term", i.0.title.as_str()), ("category1", "998"), ("cc", "gb"), ("l", "english"), ("start", "0"), ("count", "25"), ("infinite", "1")]), 6)?;
        // an empty list: Steam does not have it, so nobody can say how known it is
        if steam_rows(&rows).unwrap_or_default().iter().any(|g| norm(&g.name) == norm(&i.0.title) && g.reviews >= FAMOUS && !g.adult) { out.push(i); }
        pause();
    }
    Ok(out)
}

/// The covers of the chosen ones: a game's own from Steam by its number, the others from where the title came.
pub fn covers(items: &mut [Item], dir: &Path, day: NaiveDate) {
    let id = |o: &Out| o.url.as_deref().and_then(|u| u.strip_prefix("https://store.steampowered.com/app/")).map(|r| r.trim_end_matches('/').to_string());
    let ids: Vec<String> = items.iter().filter_map(|i| id(&i.0)).collect();
    let found = if ids.is_empty() || net::fake().is_some() { Default::default() } else { crate::covers::steam_items(&ids.iter().map(String::as_str).collect::<Vec<_>>()).map(|t| crate::covers::steam_assets(&t)).unwrap_or_default() };
    for (o, _) in items {
        let url = o.cover.take().or_else(|| found.get(&id(o)?).map(|f| f.0.clone()));
        o.cover = url.and_then(|u| net::picture(&dir.join("pictures"), &format!("{day}-{}", o.id), &u));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(s: &str) -> DateTime<Local> { s.parse::<DateTime<Utc>>().unwrap().with_timezone(&Local) }
    fn day() -> NaiveDate { NaiveDate::from_ymd_opt(2026, 12, 22).unwrap() }
    fn sample(f: &str) -> Value { json(&get(f, "", 1).unwrap()).unwrap() }
    fn names(l: &[&str]) -> Vec<String> { l.iter().map(|s| s.to_string()).collect() }

    #[test]
    fn a_sale_and_a_release_come_from_steam() {
        let t = super::super::tests::tmp("steam");
        let v = sample("steam-prices.json");
        assert_eq!(sale(&v["620"], "Portal Sample", "620").unwrap().1.0.line, "£14.99 on Steam, was £24.99.");
        for (id, why) in [("1", "a small one"), ("2", "a free game has no price"), ("3", "not found"), ("4", "no such entry")] { assert!(sale(&v[id], "x", id).is_none(), "{why}"); }
        assert_eq!((steam_day("22 Dec, 2026"), steam_day("Dec 22, 2026"), steam_day("Coming soon"), steam_day("Q1 2027")), (Some(day()), Some(day()), None, None));
        assert!(steam(&names(&["Later Game"]), &t, "GB", day(), &|_| false).unwrap().is_empty());
        let book: BTreeMap<String, Game> = serde_json::from_str(&std::fs::read_to_string(t.join("steam.json")).unwrap()).unwrap();
        assert_eq!((book.len(), book[&norm("Later Game")].asked), (1, day().num_days_from_ce()), "its name is asked once");
        let _ = std::fs::remove_dir_all(&t);
    }

    #[test]
    fn a_release_is_told_until_a_page_had_it() {
        let t = super::super::tests::tmp("release");
        let run = |id: &str, known: bool| {
            keep(&t.join("steam.json"), &BTreeMap::from([(norm("Out Game"), Game { id: id.into(), asked: day().num_days_from_ce(), soon: true, seen: true })])).unwrap();
            let told: Vec<String> = steam(&names(&["Out Game"]), &t, "GB", day(), &|_| known).unwrap().into_iter().filter(|i| i.0.kind == "out").map(|i| i.0.line).collect();
            (told, serde_json::from_str::<BTreeMap<String, Game>>(&std::fs::read_to_string(t.join("steam.json")).unwrap()).unwrap()[&norm("Out Game")].soon)
        };
        assert_eq!(run("620", false), (vec!["The game came out on 18 April.".to_string()], true), "it has its true day, and stays until a page had it");
        assert_eq!(run("620", true), (vec![], false), "told on another day");
        assert_eq!(run("999", false), (vec![], true), "Steam did not know it for a moment");
        let _ = std::fs::remove_dir_all(&t);
    }

    #[test]
    fn a_free_game_has_its_last_day() {
        let v = sample("epic.json");
        let l = free(&v, &[], at("2026-12-22T08:00:00Z")).unwrap();
        assert_eq!(l.iter().map(|i| i.0.title.as_str()).collect::<Vec<_>>(), ["Sample Quest"], "not next week's, not one that is only cheaper");
        assert_eq!((l[0].0.until.clone(), l[0].0.url.as_deref()), (Some(at("2026-12-24T16:00:00Z").date_naive().to_string()), Some("https://store.epicgames.com/en-US/p/sample-quest-1a2b")));
        assert!(l[0].0.cover.as_deref().unwrap().contains("tall%20x"));
        assert!(free(&v, &names(&["Sample Quest"]), at("2026-12-22T08:00:00Z")).unwrap().is_empty(), "he has it");
        assert!(free(&v, &[], at("2027-01-22T08:00:00Z")).unwrap().is_empty() && free(&serde_json::json!({}), &[], at("2026-12-22T08:00:00Z")).is_err());
    }

    #[test]
    fn only_big_games_and_big_sales_count() {
        let l = shop("GB", &[], day()).unwrap();
        let said: Vec<_> = l.iter().map(|i| (i.0.kind.as_str(), i.0.title.as_str(), i.0.line.as_str(), i.0.off)).collect();
        assert_eq!(said, [("out", "Big Sample Two", "A big new game, out today.", None), ("cheaper", "Sample Legends", "£12.49 on Steam, was £49.99.", Some(75)), ("cheaper", "Exemplo Racer", "£15.99 on Steam, was £39.99.", Some(60))], "no small game, no small sale, nothing for adults, nothing twice");
        assert!(shop("GB", &names(&["sample legends", "Big Sample Two"]), day()).unwrap().iter().all(|i| i.0.title == "Exemplo Racer"), "he has them");
        assert_eq!(shop("GB", &[], day() + chrono::Days::new(2)).unwrap()[0].0.line, "A big new game, out since Tuesday.");
        assert!(shop("GB", &[], day() + chrono::Days::new(3)).unwrap().iter().all(|i| i.0.kind == "cheaper"));
    }

    #[test]
    fn a_sale_of_the_whole_shop_is_one_card() {
        let front = |n: &str| serde_json::json!({ "0": { "id": "cat_spotlight", "items": [{ "name": n }] }, "status": 1 });
        assert_eq!((sale_name(&front("Winter Sale")), sale_name(&front("Steam Summer Sale")), sale_name(&front("Sample Publisher Sale")), sale_name(&serde_json::json!([]))), (Some("Steam Winter Sale".into()), Some("Steam Summer Sale".into()), None, None));
        let top = steam_rows(&get("steam-top.json", "", 1).unwrap()).unwrap();
        let named = big(&top, &[], Some("Steam Winter Sale".into()), &[], day());
        let i = named.iter().find(|i| i.0.kind == "sale").unwrap();
        assert_eq!((i.0.title.as_str(), i.0.line.as_str(), i.0.off), ("Steam Winter Sale", "Up to 75% off. Sample Legends 75%.", Some(75)));
        let many: Vec<Row> = std::iter::repeat_n(top[2].clone(), 24).collect(); // no name for it, but nearly all best sellers are cheaper
        assert_eq!(big(&many, &[], None, &[], day()).iter().map(|i| (i.0.kind.as_str(), i.0.title.as_str())).collect::<Vec<_>>(), [("sale", "Big sale on Steam"), ("cheaper", "Sample Legends")]);
    }

    #[test]
    fn a_free_game_that_nobody_knows_is_not_told() {
        let of = |t: &str| famous(vec![item("free", t, t, "l".into(), None, None)]).unwrap().len();
        assert_eq!((of("Sample Quest"), of("Sample Quest 2"), of("Never Heard Of It")), (1, 0, 0));
    }

    #[test]
    fn one_kind_does_not_fill_the_page() {
        let n = |k: &str, c: usize| (0..c).map(|i| item(k, &format!("{k}{i}"), "t", "l".into(), None, None)).collect::<Vec<_>>();
        let kinds = |a: usize, b: usize, c: usize, d: usize| mix([n("out", a), n("sale", b), n("cheaper", c), n("free", d)]).into_iter().map(|i| i.0.kind).collect::<Vec<_>>();
        assert_eq!(kinds(1, 1, 5, 1), ["out", "sale", "cheaper"]);
        assert_eq!(kinds(0, 0, 5, 1), ["cheaper", "free", "cheaper"]);
        assert_eq!((kinds(5, 1, 1, 1).len(), kinds(0, 0, 0, 0).len()), (3, 0));
        assert_eq!(planned("## Playing\n- Now · PC\n\n## Backlog\n- Later Game · PC\n"), ["Later Game"]);
    }
}
