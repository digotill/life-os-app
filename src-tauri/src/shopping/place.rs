//! Where a thing goes that was only named: "buy milk" to the groceries, "buy headphones" to the album for tech.
//! The words are those of the page, `src/lib/shopping/words.json`, and `src/lib/shopping/place.ts` reads them the same way.

use super::{same, Album};
use crate::ask::folded;
use serde::Deserialize;
use std::{collections::HashMap, sync::LazyLock};

#[derive(Deserialize)]
struct Words { clothes: Vec<String>, accessories: Vec<String>, tech: Vec<String>, other: Vec<String>, always: Vec<String>, skip: Vec<String>, until: Vec<String>, groceries: Vec<String>, alike: Vec<Vec<String>>, albums: HashMap<String, Vec<String>> }

static WORDS: LazyLock<Words> = LazyLock::new(|| serde_json::from_str(include_str!("../../../src/lib/shopping/words.json")).expect("words.json"));

/// `Album("")`: it is no food, but no album fits, so the page asks for one.
#[derive(Debug, PartialEq, Clone)]
pub enum Place { Groceries, Album(String) }

/// One word without accents, capitals and its plural.
pub(super) fn one(w: &str) -> String {
    let w = folded(w);
    let cut = |end: &str| w.strip_suffix(end).filter(|s| s.chars().count() > 1);
    if let Some(s) = cut("ies") { return format!("{s}y"); }
    if let Some(s) = ["sses", "shes", "ches", "xes"].iter().find_map(|e| cut(e).map(|_| &w[..w.len() - 2])) { return s.into(); }
    if ["ss", "us", "is"].iter().any(|e| w.ends_with(e)) { return w; }
    cut("s").map_or(w.clone(), String::from)
}
pub(super) fn words_of(t: &str) -> Vec<String> { t.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(one).collect() }
fn has(list: &[String], w: &str) -> bool { list.iter().any(|x| one(x) == w) }

/// The word that says what it is: the last one before "for", "with" and the like. "Pair of jeans" is jeans.
fn head(all: &[String]) -> &[String] {
    let all = match all.iter().position(|w| w == "of") { Some(i) if i + 1 < all.len() => &all[i + 1..], _ => all };
    let end = all.iter().enumerate().position(|(i, w)| i > 0 && WORDS.until.contains(w)).unwrap_or(all.len());
    let real = |w: &String| !has(&WORDS.skip, w) && !w.chars().all(|c| c.is_ascii_digit());
    let last = all[..end].iter().rposition(real).map_or(end, |i| i + 1);
    &all[..last]
}

/// Two names for one kind of thing: "white sneakers" and "running shoes", "red scarf" and "scarf".
pub(super) fn alike(a: &str, b: &str) -> bool {
    let kind = |t: &str| head(&words_of(t)).last().cloned();
    let (Some(a), Some(b)) = (kind(a), kind(b)) else { return false };
    a == b || WORDS.alike.iter().any(|g| has(g, &a) && has(g, &b))
}

pub fn place(name: &str, albums: &[Album]) -> Place {
    let all = words_of(name);
    let words = head(&all);
    let Some(last) = words.last() else { return Place::Groceries };
    let end = words.join(" ");
    if WORDS.groceries.iter().any(|g| end.ends_with(&words_of(g).join(" "))) { return Place::Groceries; }
    let own = |a: &&Album| a.role.is_empty();
    // An album that is called what the thing is: "Books" for a book.
    if let Some(a) = albums.iter().filter(own).find(|a| words_of(&a.name).contains(last)) { return Place::Album(a.name.clone()); }
    let lists = [("clothes", &WORDS.clothes), ("accessories", &WORDS.accessories), ("tech", &WORDS.tech), ("", &WORDS.other)];
    let of = |w: &str| lists.iter().find(|l| has(l.1, w)).map(|l| l.0);
    let Some(kind) = of(last).or_else(|| words.iter().filter(|w| has(&WORDS.always, w)).find_map(|w| of(w))) else { return Place::Groceries };
    let called = |a: &&Album| WORDS.albums.get(kind).is_some_and(|n| n.iter().any(|n| same(n, &a.name)));
    let found = albums.iter().find(|a| kind == "clothes" && a.role == "clothes").or_else(|| albums.iter().filter(own).find(called));
    Place::Album(found.map_or(String::new(), |a| a.name.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_names_for_one_kind_of_thing() {
        for (a, b) in [("White sneakers", "Running shoes"), ("Red scarf", "scarves"), ("Headphones for calls", "Earbuds"), ("Linen dress (navy)", "Black dress")] { assert!(alike(a, b), "{a}, {b}"); }
        for (a, b) in [("Blue shirt", "Blue jeans"), ("", "Coat"), ("Phone", "Headphones")] { assert!(!alike(a, b), "{a}, {b}"); }
    }

    #[test]
    fn a_name_finds_its_album() {
        let album = |name: &str, role: &str| Album { name: name.into(), role: role.into(), ..Default::default() };
        let all = [album("Things to wear", "clothes"), album("Accessories", ""), album("Gadgets", ""), album("Books", ""), album("Food", "groceries")];
        let cases: Vec<(String, String)> = serde_json::from_str(include_str!("../../../tests/fixtures/shopping-places.json")).unwrap();
        for (name, to) in cases { assert_eq!(place(&name, &all), if to == "groceries" { Place::Groceries } else { Place::Album(to) }, "{name}"); }
        assert_eq!(place("headphones", &[]), Place::Album(String::new()));
    }
}
