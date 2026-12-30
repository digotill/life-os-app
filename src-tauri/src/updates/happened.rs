//! Where a story happened. A text often names several countries ("Russian attacks on Ukraine", "an Israeli strike near Beirut"), so each name gets
//! points by the words around it: who did it gets none, where it hit gets the most. Without a clear answer there is none.

use super::photos::{Set, SETS};

/// One word of a text: as it stands, small, and whether a comma comes after it.
struct Word { as_is: String, low: String, comma: bool }

struct Named { at: usize, len: usize, set: usize, /** a country or a town, not "Russian" */ noun: bool, /** the name of the country itself */ country: bool }

/// The points from which a place is where it happened, and not only one that is spoken of.
pub const SURE: i32 = 8;
/// Enough for sad news, when nothing else has as much.
pub const NAMED: i32 = 3;

const IN: &[&str] = &["in", "near", "across", "outside", "inside", "at", "off", "around", "within", "throughout", "through", "into", "engulfs", "batters", "rocks", "leaves", "em", "no", "na", "nos", "nas", "en", "à"];
/// Before a name: this is where it hit, which counts more than where people talk about it.
const HITS: &[&str] = &["hits", "hit", "strikes", "struck", "pounds", "hammers", "attacks", "attacked", "bombs", "bombed", "shells", "invades", "invaded"];
const BESIDE: &[&str] = &["the", "a", "an", "of", "city", "town", "village", "capital", "suburb", "outskirts", "region", "province", "state", "district", "island", "coast", "south", "north", "east", "west", "southern", "northern", "eastern", "western", "central", "occupied", "neighbouring", "neighboring", "just", "parts", "cities", "towns", "areas", "part", "around", "about", "rural", "downtown", "upstate"];
/// Before a name: where somebody or something is from, or who did it.
const FROM: &[&str] = &["from", "by", "with", "against", "over", "accuses", "blames", "urges", "about", "than", "like", "versus", "vs"];
/// After "Russian": then Russia did it. After "Russia": the same, when it is what a country does.
const FORCE: &[&str] = &["strike", "strikes", "airstrike", "airstrikes", "raid", "raids", "attack", "attacks", "assault", "missile", "missiles", "drone", "drones", "rocket", "rockets", "bomb", "bombs", "bombing", "bombings", "bombardment", "shelling", "invasion", "offensive", "forces", "troops", "army", "navy", "military", "soldiers", "warplane", "warplanes", "jet", "jets", "warship", "warships", "fire", "artillery", "militants", "militant", "militia", "gunmen", "blockade", "sanctions", "aid", "tariffs", "pressure", "chip", "embassy", "ambassador", "tourist", "tourists", "couple", "exiles", "immigrants", "refugees", "migrants", "rapper", "assets", "intervention", "revolutionary"];
const DOES: &[&str] = &["strikes", "attacks", "bombs", "hits", "pounds", "hammers", "kills", "fires", "launches", "shells", "invades", "destroys", "shoots", "targets", "struck", "killed", "hit", "attacked", "launched", "fired", "bombed", "destroyed", "seizes", "seized", "carries", "carried", "sends", "sent", "begins", "lawmakers", "allied", "backed", "led", "born", "based", "made", "flagged", "mediated", "brokered"];
const TELLS: &[&str] = &["says", "said", "warns", "calls", "urges", "tells", "announces", "vows", "renews", "denies", "defense", "defence", "foreign", "considers", "considering", "accuses", "blames", "threatens", "continues", "demands", "responds"];
/// After "Serbia": it happened there.
const EVENT: &[&str] = &["blast", "explosion", "landslide", "landslides", "flood", "floods", "earthquake", "quake", "stampede", "stadium", "crash", "fire", "fires", "storm", "wildfire", "wildfires", "shooting", "stabbing", "communal", "clinic", "school", "protests", "election", "elections"];
/// After "Yemeni": then it is there after all.
const THERE: &[&str] = &["city", "cities", "town", "towns", "village", "villages", "capital", "coast", "coastal", "border", "region", "province", "island", "airspace", "territory", "soil", "waters", "port", "refinery", "river", "mountains", "prison", "hospital", "school", "court", "parliament", "airport", "police"];

fn words(text: &str) -> Vec<Word> {
    let text = text.replace("U.S.", "US").replace("U.K.", "UK").replace("U.N.", "UN").replace("E.U.", "EU").replace("’s", "").replace("'s", "").replace("St.", "St");
    let mut out: Vec<Word> = vec![];
    let mut now = String::new();
    for c in text.chars().chain([' ']) {
        if c.is_alphanumeric() { now.push(c); continue; }
        if !now.is_empty() { out.push(Word { low: now.to_lowercase(), as_is: std::mem::take(&mut now), comma: false }); }
        if c == ',' && let Some(w) = out.last_mut() { w.comma = true; }
        // the end of a sentence: nothing before it belongs to what comes
        if [':', ';', '!', '?'].contains(&c) { out.push(Word { as_is: String::new(), low: String::new(), comma: false }); }
    }
    out
}

/// "us", "eu" and "un" are words of other languages too, and "turkey" and "polish" of this one: a name is written large.
fn starts(l: &[Word], name: &str) -> Option<usize> {
    let n = name.split(' ').count();
    let same = l.len() >= n && name.split(' ').zip(l).all(|(a, b)| a == b.low);
    let large = if ["us", "uk", "eu", "un", "uae", "usa", "eua", "drc", "idf"].contains(&name) { l[0].as_is.chars().all(char::is_uppercase) } else { l.first()?.as_is.starts_with(char::is_uppercase) };
    (same && large).then_some(n)
}

/// The names in a text, the longest one at each place: "New Mexico" is not Mexico, and "South China Sea" not China.
fn named(l: &[Word]) -> Vec<Named> {
    let (mut out, mut at) = (vec![], 0);
    while at < l.len() {
        let best = SETS.iter().enumerate().filter(|(_, s)| s.place).flat_map(|(set, s)| {
            let nouns = s.words.iter().enumerate().map(|(i, w)| (w, true, i == 0));
            nouns.chain(s.people.iter().map(|w| (w, false, false))).filter_map(move |(w, noun, country)| Some(Named { at, len: starts(&l[at..], w)?, set, noun, country }))
        }).max_by_key(|n| (n.len, n.noun));
        at += best.as_ref().map_or(1, |b| b.len);
        out.extend(best);
    }
    out
}

/// "US" and the like stand for the country and for what is of it.
fn both(w: &Word) -> bool { ["us", "uk", "eu", "un"].contains(&w.low.as_str()) }

/// `apart`: the name before this one is a country of its own ("in Ukraine, Russia said"), so the comma does not join them.
fn points(l: &[Word], n: &Named, apart: bool) -> i32 {
    let low = |i: usize| l.get(i).map_or("", |w| w.low.as_str());
    let end = n.at + n.len;
    let of = !n.noun || both(&l[n.at]);
    let next = !l[end - 1].comma;
    let after = |list: &[&str]| next && (list.contains(&low(end)) || (!low(end).is_empty() && of && list.contains(&low(end + 1))));
    // what stands before it, without "the southern city of"
    let mut i = n.at;
    while i > 0 && BESIDE.contains(&low(i - 1)) && !l[i - 1].comma { i -= 1; }
    let before = if i > 0 { low(i - 1) } else { "" };
    let hit = before == "on" && (i.saturating_sub(6)..i - 1).any(|k| FORCE.contains(&low(k)) || DOES.contains(&low(k)));
    let beyond = (i + 1..n.at).any(|k| low(k) == "of" && ["south", "north", "east", "west", "outskirts", "suburb", "part", "parts"].contains(&low(k - 1)));
    let hit = hit || HITS.contains(&before);
    let exile = i > 1 && ["exile", "exiled"].contains(&low(i - 2));
    let within = (IN.contains(&before) && !exile) || beyond || hit;
    if of && after(FORCE) && !after(THERE) { return 0; }
    if next && DOES.contains(&low(end)) { return if within && n.noun { SURE } else { 0 }; }
    let base = if n.noun && !of { NAMED + 1 } else { 1 };
    let more = if within && (n.noun || after(THERE)) { SURE + i32::from(hit) } else if of && after(THERE) { NAMED } else if n.noun && !apart && n.at > 0 && l[n.at - 1].comma && l[n.at - 1].as_is.starts_with(char::is_uppercase) && !after(TELLS) { if n.country { SURE + 2 } else { SURE - 1 } }
        else if n.noun && next && EVENT.contains(&low(end)) { NAMED }
        else if exile || FROM.contains(&before) { -2 } else if next && TELLS.contains(&low(end)) { -1 } else { 0 };
    (base + more).max(0)
}

/// The place of one text and its points; none when two have the same.
fn one(text: &str) -> Option<(usize, i32)> {
    let l = words(text);
    let names = named(&l);
    let points: Vec<i32> = names.iter().enumerate().map(|(i, n)| points(&l, n, i > 0 && names[i - 1].country && names[i - 1].at + names[i - 1].len == n.at)).collect();
    let mut all: Vec<(Named, i32)> = names.into_iter().zip(points).collect();
    // "St Petersburg, Florida": the name after the comma says which one it is
    for i in 1..all.len() {
        let (a, b) = (&all[i - 1], &all[i]);
        if a.0.set != b.0.set && a.0.noun && !a.0.country && b.0.noun && a.0.at + a.0.len == b.0.at && l[b.0.at - 1].comma { all[i].1 = a.1.max(b.1); all[i - 1].1 = 0; }
    }
    let best = |set: usize| all.iter().filter(|a| a.0.set == set).map(|a| a.1).max().unwrap_or(0);
    let mut sets: Vec<(usize, i32)> = vec![];
    for (n, _) in &all { if !sets.iter().any(|s| s.0 == n.set) { sets.push((n.set, best(n.set))); } }
    sets.sort_by_key(|s| std::cmp::Reverse(s.1));
    let first = *sets.first().filter(|s| s.1 > 0)?;
    sets.get(1).is_none_or(|s| s.1 < first.1).then_some(first)
}

/// Where a story happened, by its texts, the line first: one that names a country goes before one that only says "Egyptian".
pub fn of(texts: &[&str]) -> Option<(&'static Set, i32)> {
    let found: Vec<(usize, i32)> = texts.iter().filter_map(|t| one(t)).collect();
    let at = |min: i32| found.iter().find(|f| f.1 >= min).copied();
    at(NAMED).or_else(|| at(1)).map(|(i, p)| (&SETS[i], p))
}

/// Whether one of these towns is named in the texts.
pub fn town(texts: &[&str], towns: &[&str]) -> bool {
    texts.iter().any(|t| { let l = words(t); (0..l.len()).any(|i| towns.iter().any(|w| starts(&l[i..], w).is_some())) })
}

/// War and crime, by the headline: they get a calm photo, as deaths do.
pub fn grave(line: &str, topic: &str) -> bool {
    const WORDS: &[&str] = &["war", "wars", "strike", "strikes", "airstrike", "airstrikes", "attack", "attacks", "attacked", "missile", "missiles", "bomb", "bombs", "bombing", "bombed", "shelling", "invasion", "troops", "militants", "gunmen", "hostage", "hostages", "blast", "blasts", "explosion", "explosions", "deadly", "fatal", "bombard", "bombards", "hammers", "pounds", "warplanes", "raid", "raids", "gunfire", "gunshots", "executions", "drowned", "riot", "riots", "crush", "stampede", "crash", "abuse", "abused", "rape", "raped", "assault", "assaulted",
        "stabbed", "shot", "gunman", "kidnap", "kidnapped", "kidnapping", "police", "arrest", "arrested", "arrests", "charged", "jailed", "sentenced", "court", "prison", "torture", "guilty", "robbers", "robbery", "fraud", "murdering", "toll", "clash", "clashes", "missing", "detained", "extradited", "terror", "terrorist", "landslide", "landslides", "earthquake", "avalanche",
        "guerra", "ataque", "ataques", "mísseis", "míssil", "bombardeio", "polícia", "preso", "presos", "presa", "prisão", "crime", "crimes", "estupro", "tiroteio", "explosão", "acidente", "tráfico", "violência", "operação", "desaparecidos", "policía", "detenido", "detenidos", "juicio", "cárcel", "guerre", "attaque", "procès", "prison", "arrêté", "krieg", "angriff", "anschlag", "polizei", "prozess", "verhaftet", "mord", "tote"];
    ["War", "Disasters", "Crime and courts"].contains(&topic) || super::world::deaths(line) || line.to_lowercase().split(|c: char| !c.is_alphanumeric()).any(|w| WORDS.contains(&w))
}
