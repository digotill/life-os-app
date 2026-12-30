//! Recipes from outside for Wellbeing > Meals > Discover, and adding one of them.
//!   TheMealDB   finds by name, by what is in the house and by kind, without a key. Only the words of the search go out.
//!   Claude      thinks of something from the kitchen list, with web search, when the owner has a key and presses the button.
//! Nothing is written until the owner adds a recipe. Then it is a file like any other in `meals\recipes`.
//! Pictures that were looked at lie in `%LOCALAPPDATA%\LifeOSDesktop\recipes\pictures`.

use crate::claude::{self, Kind};
use crate::home::set_key;
use crate::notes::{read, saving, write_atomic};
use crate::plan::file_stem;
use crate::online::{Found, Look};
use crate::updates::net::{self, cut, get, json, link, norm, plain, with, R};
use crate::wellbeing::{food_path, parse_groceries, put_new, read_recipes_in, recipe_text, recipes_dir, unlist, Ingredient};
use serde::{Deserialize, Serialize};
use serde_json::{json as js, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};
use std::fs;

const API: &str = "https://www.themealdb.com/api/json/v1/1";
const PICTURES: &str = "https://www.themealdb.com/images/";
/// The kinds that TheMealDB has a list of.
const KINDS: [&str; 13] = ["Beef", "Breakfast", "Chicken", "Dessert", "Goat", "Lamb", "Pasta", "Pork", "Seafood", "Side", "Starter", "Vegan", "Vegetarian"];

/// A whole recipe, as it is found and added.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Whole {
    pub name: String, pub tags: Vec<String>, /** minutes */ pub time: Option<u32>, pub serves: Option<u32>,
    pub ingredients: Vec<Ingredient>, pub method: Vec<String>, /** the page it comes from */ pub source: String,
    /// Only while it is looked at: its number and picture at TheMealDB, and where it comes from.
    pub id: String, pub pic: String, pub area: String,
}
/// One line of what was found, before it is opened. `uses`: which of the things in the search are in it.
#[derive(Serialize, Debug, Clone, PartialEq, Default)]
pub struct Hit { pub id: String, pub name: String, pub pic: String, pub uses: Vec<String> }

// ---- Written ----

/// The recipe as a file. The lines Serves and Source are not in the form; it keeps them, as every line of the owner's own.
fn text_of(w: &Whole) -> String {
    let things = w.ingredients.iter().map(|i| if i.aisle.is_empty() || i.aisle == "Other" { i.text.clone() } else { format!("{} [{}]", i.text, i.aisle) }).collect::<Vec<_>>().join("\n");
    let t = recipe_text(&w.name, &w.tags.join(","), w.time, &things, &w.method.join("\n"));
    let t = set_key(&t, &["Tags", "Time"], "Serves", &w.serves.filter(|n| (1..=99).contains(n)).map(|n| n.to_string()).unwrap_or_default(), |_| true);
    set_key(&t, &["Tags", "Time", "Serves"], "Source", &link(&w.source).unwrap_or_default(), |_| true)
}
fn add_in(dir: &Path, w: &Whole) -> R<String> { put_new(dir, &w.name, &text_of(w)) }

// ---- TheMealDB ----

/// One answer, kept while the app runs, so going back and forth asks nothing again.
fn mealdb(file: &str, path: &str, key: &str, value: &str) -> R<Value> {
    static SEEN: LazyLock<Mutex<HashMap<String, Value>>> = LazyLock::new(Default::default);
    let url = with(&format!("{API}/{path}"), &[(key, value)]);
    if let Some(v) = SEEN.lock().unwrap_or_else(|e| e.into_inner()).get(&url) { return Ok(v.clone()); }
    if net::fake().is_none() && !crate::code::online() { return Err("You are offline.".into()); }
    let v = get(file, &url, 3).and_then(|t| json(&t)).map_err(|_| "The recipe book does not answer. Try again in a minute.")?;
    let v = v["meals"].clone();
    let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
    if seen.len() > 200 { seen.clear(); }
    seen.insert(url, v.clone());
    Ok(v)
}

fn hits(v: &Value) -> Vec<Hit> {
    let s = |m: &Value, k: &str| m[k].as_str().unwrap_or("").to_string();
    v.as_array().into_iter().flatten().filter(|m| digits(&s(m, "idMeal"))).map(|m| Hit { id: s(m, "idMeal"), name: plain(&s(m, "strMeal"), 90), pic: s(m, "strMealThumb"), uses: vec![] }).filter(|h| !h.name.is_empty()).collect()
}
fn digits(s: &str) -> bool { !s.is_empty() && s.len() < 10 && s.bytes().all(|b| b.is_ascii_digit()) }

/// "I have chicken, rice and an old lemon" is chicken, rice, old lemon. "chicken soup" stays one thing.
fn things(q: &str) -> Vec<String> {
    const SMALL: &str = " i i'm im i've have got some a an the of my to make for feel feeling like want need what can could with in on it is are this that me please left only bit little lot just fancy something anything stuff things tonight today dinner lunch recipe recipes meal meals ";
    let mut out: Vec<String> = vec![];
    for part in q.to_lowercase().replace([';', '\n', '&', '+'], ",").replace(" and ", ",").replace(" with ", ",").replace(" or ", ",").split(',') {
        let t = part.split_whitespace().map(|w| w.trim_matches(|c: char| !c.is_alphanumeric())).filter(|w| !w.is_empty() && !SMALL.contains(&format!(" {w} "))).collect::<Vec<_>>().join(" ");
        if t.chars().count() > 1 && !out.contains(&t) { out.push(cut(&t, 40)); }
    }
    out.truncate(6);
    out
}
/// The book knows "egg" and "eggs" as two things, and "tomato" and "tomatoes".
fn both(t: &str) -> [String; 2] {
    let other = if let Some(o) = t.strip_suffix("oes") { format!("{o}o") } else if t.ends_with("ss") { t.into() } else if let Some(o) = t.strip_suffix('s') { o.into() } else if t.ends_with('o') { format!("{t}es") } else { format!("{t}s") };
    [t.into(), other]
}

/// The ones that hold most of what was asked first, and among those the ones whose name says it.
fn rank(found: Vec<(Option<String>, Vec<Hit>)>, things: &[String]) -> Vec<Hit> {
    let mut all: Vec<(Hit, usize)> = vec![];
    for (thing, list) in found {
        for h in list {
            let i = all.iter().position(|a| a.0.id == h.id).unwrap_or_else(|| { all.push((h, 0)); all.len() - 1 });
            match &thing { Some(t) => if !all[i].0.uses.contains(t) { all[i].0.uses.push(t.clone()) }, None => all[i].1 = 1 }
        }
    }
    let named = |h: &Hit| { let n = norm(&h.name); things.iter().filter(|t| n.contains(&norm(t))).count() };
    all.sort_by_key(|(h, by_name)| std::cmp::Reverse((h.uses.len().max(named(h)), named(h) + by_name)));
    all.into_iter().map(|a| a.0).take(60).collect()
}

fn find(q: &str) -> R<Vec<Hit>> {
    let things = things(q);
    if things.is_empty() { return Ok(vec![]); }
    let whole = things.join(" ");
    // the whole words as a name, each thing as an ingredient, and each as a name
    let mut asks: Vec<(Option<String>, &str, String)> = vec![(None, "s", whole.clone())];
    for t in &things {
        for b in both(t) { if !asks.iter().any(|a| a.1 == "i" && a.2 == b) { asks.push((Some(t.clone()), "i", b)); } }
        if *t != whole { asks.push((None, "s", t.clone())); }
    }
    let got: Vec<R<(Option<String>, Vec<Hit>)>> = std::thread::scope(|s| {
        let all: Vec<_> = asks.iter().map(|(t, k, v)| s.spawn(move || {
            let (file, path) = if *k == "i" { ("mealdb-filter.json", "filter.php") } else { ("mealdb-search.json", "search.php") };
            mealdb(file, path, k, &if *k == "i" { v.replace(' ', "_") } else { v.clone() }).map(|j| (t.clone(), hits(&j)))
        })).collect();
        all.into_iter().map(|h| h.join().unwrap_or_else(|_| Err("The search stopped.".into()))).collect()
    });
    // One that fails is left out; when all fail, that is the answer.
    if let Some(Err(e)) = got.iter().find(|g| g.is_err()) && got.iter().all(|g| g.is_err()) { return Err(e.clone()); }
    Ok(rank(got.into_iter().flatten().collect(), &things))
}

/// A long text as steps: a line each, without "Step 3" and numbers, and a paragraph cut into a few sentences.
pub(crate) fn steps(text: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for l in text.replace("\r\n", "\n").replace('\r', "\n").lines() {
        let l = plain(l, 4000);
        let mut l = l.trim_start_matches(|c: char| !c.is_alphanumeric());
        if l.get(..4).is_some_and(|s| s.eq_ignore_ascii_case("step")) { l = l[4..].trim_start().trim_start_matches(|c: char| c.is_ascii_digit() || ":.-) ".contains(c)); }
        let l = unlist(l.trim());
        if !l.chars().any(char::is_alphabetic) { continue; }
        if l.chars().count() <= 240 { out.push(l); continue; }
        let mut now = String::new();
        let mut rest = l.as_str();
        while !rest.is_empty() {
            let end = rest.match_indices(". ").map(|(i, _)| i + 1).find(|i| rest[*i..].trim_start().starts_with(char::is_uppercase)).unwrap_or(rest.len());
            if !now.is_empty() && now.chars().count() + end > 200 { out.push(std::mem::take(&mut now)); }
            if !now.is_empty() { now.push(' '); }
            now += rest[..end].trim();
            rest = rest[end..].trim_start();
        }
        out.push(now);
    }
    out.truncate(60);
    out
}

fn meal(m: &Value) -> Option<Whole> {
    let s = |k: &str| m[k].as_str().unwrap_or("").trim().to_string();
    let id = Some(s("idMeal")).filter(|i| digits(i))?;
    let name = Some(plain(&s("strMeal"), 90)).filter(|n| !n.is_empty())?;
    let ingredients = (1..=20).map(|n| (plain(&s(&format!("strMeasure{n}")), 40), plain(&s(&format!("strIngredient{n}")), 80))).filter(|x| !x.1.is_empty())
        .map(|(a, b)| Ingredient { text: format!("{a} {b}").trim().to_string(), aisle: "Other".into() }).collect();
    let tags = [plain(&s("strCategory"), 30)].into_iter().filter(|t| !t.is_empty() && t != "Miscellaneous").map(|t| t.to_lowercase()).collect();
    Some(Whole { name, tags, ingredients, method: steps(&s("strInstructions")), source: link(&s("strSource")).unwrap_or_else(|| format!("https://www.themealdb.com/meal/{id}")), pic: s("strMealThumb"), area: plain(&s("strArea"), 30), id, ..Whole::default() })
}

// ---- Claude ----

const RULES: &str = "You suggest things to cook to one person, inside their private recipe app. They say what they have or what they feel like. \
Look for real recipes that fit, the best first. Use what they have; every other ingredient must be cheap and easy to buy, and there should be few. \
Write each recipe in full in your own words, for one or two people unless they say more: ingredients one by one with metric amounts, then short steps with one act in each. Say each time in the step itself, as \"8 minutes\" or \"30 seconds\", because the app makes a timer from it. \
why is one short sentence. minutes is the whole time. tags are one or two small words.";

fn look(about: String) -> Look {
    let (text, texts, number) = (js!({ "type": "string" }), js!({ "type": "array", "items": { "type": "string" } }), js!({ "type": "integer" }));
    Look { kind: Kind::Recipes, rules: RULES, about, item: js!({ "name": text, "why": text, "minutes": number, "serves": number, "tags": texts, "ingredients": texts, "steps": texts, "link": text }), most: 4, searches: 4, pages: 4, near: None, early: None }
}

// ---- Commands ----

/// Recipes for some words: a name, or what is in the house.
#[tauri::command(async)]
pub fn recipes_find(q: String) -> R<Vec<Hit>> { find(&cut(&q, 200)) }

/// All of one kind, such as Pasta.
#[tauri::command(async)]
pub fn recipes_kind(kind: String) -> R<Vec<Hit>> {
    if !KINDS.contains(&kind.as_str()) { return Err("There is no such kind".into()); }
    Ok(hits(&mealdb("mealdb-filter.json", "filter.php", "c", &kind)?))
}

#[tauri::command(async)]
pub fn recipes_show(id: String) -> R<Whole> {
    if !digits(&id) { return Err("Bad recipe".into()); }
    mealdb("mealdb-lookup.json", "lookup.php", "i", &id)?.as_array().and_then(|l| meal(l.first()?)).ok_or("That recipe is gone.".into())
}

fn pictures() -> PathBuf { crate::foryou::local().join("recipes").join("pictures") }
/// The small picture of a recipe: the file, fetched the first time. None when it cannot come.
#[tauri::command(async)]
pub fn recipes_picture(app: tauri::AppHandle, id: String, pic: String) -> Option<String> {
    let book = digits(&id) && pic.starts_with(PICTURES);
    if !book && id != net::id("link", &pic) { return None; } // else the one of a link (recipe_link.rs)
    fs::create_dir_all(pictures()).ok()?;
    crate::library::allow(&app, &pictures());
    net::picture(&pictures(), &id, &if book { format!("{pic}/large") } else { pic })
}

/// Something to cook from what is said and what is in the kitchen. It needs the owner's key and takes a minute or two (online.rs).
#[tauri::command(async)]
pub fn recipes_ask(id: String, q: String) -> R<Found> {
    if let Some(d) = net::fake() { return fs::read_to_string(d.join("recipes-claude.json")).ok().and_then(|t| json(&t).ok()).map(|v| Found { items: v["items"].as_array().cloned().unwrap_or_default(), note: String::new() }).ok_or(claude::NO_KEY.into()); }
    let have = parse_groceries(&read(&food_path())?).into_iter().filter(|f| !f.done).map(|f| f.text).collect::<Vec<_>>();
    let mine = read_recipes_in(&recipes_dir())?.into_iter().map(|r| r.name).take(80).collect::<Vec<_>>();
    let list = |l: Vec<String>| if l.is_empty() { "nothing written down".into() } else { l.join(", ") };
    look(format!("They say: {}\n\nWritten down in their kitchen: {}\n\nThey have these recipes already, so give others: {}", cut(q.trim(), 500), list(have), list(mine))).run(&id)
}

#[tauri::command(async)]
pub fn recipes_add(recipe: Whole) -> R<String> { let _saving = saving(); add_in(&recipes_dir(), &recipe) }

/// The star of a recipe: a line `Favourite: yes` at the top of its file.
#[tauri::command(async)]
pub fn wb_recipe_star(file: String, on: bool) -> R<()> { let _saving = saving(); star_in(&recipes_dir(), &file, on) }
fn star_in(dir: &Path, file: &str, on: bool) -> R<()> {
    let p = dir.join(format!("{file}.md"));
    if file.is_empty() || file_stem(file) != file || !p.is_file() { return Err("That recipe is gone. Reload.".into()); }
    write_atomic(&p, &set_key(&read(&p)?, &["Tags", "Time", "Serves", "Source"], "Favourite", if on { "yes" } else { "" }, |_| true))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wellbeing::parse_recipe;

    fn soup() -> Whole {
        Whole { name: "Tomato soup / quick".into(), tags: vec!["soup".into()], time: Some(25), serves: Some(2), source: "https://a.example/soup".into(),
            ingredients: vec![Ingredient { text: "4 tomatoes".into(), aisle: "Produce".into() }, Ingredient { text: "1 onion".into(), aisle: "Other".into() }], method: vec!["Chop.".into(), "Cook for 8 minutes.".into()], ..Whole::default() }
    }

    #[test]
    fn a_whole_recipe_is_written_and_a_star_and_an_edit_keep_its_lines() {
        let d = std::env::temp_dir().join(format!("life-os-whole-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let file = add_in(&d, &soup()).unwrap();
        let p = d.join(format!("{file}.md"));
        let of = || parse_recipe(&file, &read(&p).unwrap());
        let r = of();
        assert_eq!((r.name.as_str(), r.time, r.serves, r.source.as_str(), r.star, r.ingredients.clone(), r.method.clone()), ("Tomato soup / quick", Some(25), Some(2), "https://a.example/soup", false, soup().ingredients, soup().method));
        assert!(add_in(&d, &soup()).is_err(), "two of one name");
        let was = read(&p).unwrap();
        star_in(&d, &file, true).unwrap();
        crate::wellbeing::save_recipe_in(&d, &file, "Tomato soup / quick", "soup", Some(30), "4 tomatoes", "Chop.").unwrap();
        let r = of();
        assert!(r.star && r.time == Some(30) && r.serves == Some(2) && r.source == "https://a.example/soup", "{}", read(&p).unwrap());
        fs::write(&p, &was).unwrap();
        star_in(&d, &file, true).unwrap();
        star_in(&d, &file, false).unwrap();
        assert_eq!(read(&p).unwrap(), was, "the star goes without a trace");
        assert!(star_in(&d, "../x", true).is_err() && star_in(&d, "Gone", true).is_err());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn words_become_things_and_the_one_with_most_of_them_is_first() {
        assert_eq!(things("I have some chicken, rice and an old lemon"), ["chicken", "rice", "old lemon"]);
        assert_eq!(things("Chicken soup"), ["chicken soup"]);
        assert!(things("what can I make with this").is_empty());
        assert_eq!([both("eggs"), both("tomato"), both("tomatoes")].map(|b| b[1].clone()), ["egg", "tomatoes", "tomato"]);
        let h = |id: &str, name: &str| Hit { id: id.into(), name: name.into(), ..Hit::default() };
        let got = rank(vec![(Some("rice".into()), vec![h("1", "Pudding"), h("2", "Pot")]), (Some("chicken".into()), vec![h("3", "Pie"), h("2", "Pot"), h("4", "Chicken pie")])], &["rice".into(), "chicken".into()]);
        assert_eq!(got.iter().map(|h| h.id.as_str()).collect::<Vec<_>>(), ["2", "4", "1", "3"]);
        assert_eq!(got[0].uses, ["rice", "chicken"]);
        let l = find("beans, rice").unwrap();
        assert_eq!((l[0].name.as_str(), l[0].uses.len()), ("Bean pot", 2));
    }

    #[test]
    fn a_text_becomes_steps() {
        assert_eq!(steps("step 1\r\nHeat the oil.\r\n\r\nSTEP 2: Add 2 eggs.\r\n3. Stir\r\n▢ 30 g flour in"), ["Heat the oil.", "Add 2 eggs.", "Stir", "30 g flour in"]);
        let long = "Mix the flour with the water until it is smooth and has no lumps at all. ".repeat(8);
        let s = steps(&long);
        assert!(s.len() == 4 && s.iter().all(|l| l.ends_with('.') && l.chars().count() < 220), "{s:?}");
        let m = recipes_show("90001".into()).unwrap();
        assert_eq!((m.name.as_str(), m.ingredients[0].text.as_str(), m.ingredients.len(), m.method.len(), m.source.as_str()), ("Bean pot", "200g Beans", 3, 3, "https://www.themealdb.com/meal/90001"));
        assert!(recipes_show("../1".into()).is_err() && recipes_kind("Cars".into()).is_err());
    }
}
