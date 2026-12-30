//! "Find it for me": options for something the user wants, looked up in the shops online and put in order, the best first (online.rs).
//! What goes out: the words typed there, the name of the album and the country. Never what is on the list, what is spent or a picture.
//! Nothing is bought or put in a basket: an option goes on the list, and its shop opens in the browser.

use super::price_of;
use crate::claude::Kind;
use crate::online::{Found, Look};
use crate::updates::places;
use serde_json::{json, Value};

type R<T> = Result<T, String>;

const RULES: &str = "You find things to buy for one person, in shops that sell to their country.\n\
Give real things that are for sale now, each with the page where it can be bought. Every option needs that page in link: the page of the thing itself, or the page of the shop's search for exactly that model when the shop has no page that can be opened.\n\
Follow every wish to the letter. When they name a shop, give only things from that shop. When they want it used, give only used or refurbished ones. When they give a most they want to pay, nothing goes over it. When nothing fits all of it, say so in note and give the nearest.\n\
Put them in order, the best for this person first. Think of what the thing is for, how good it is in tests, how old it is, the price against other shops, the guarantee, and what may be wrong with a used one.\n\
name is the maker and the model, short. price is only the amount with its currency, such as £85, and only when a page said it, else empty. shop is the name of the shop. state is \"new\", \"used\" or \"refurbished\", with the grade when there is one. why is one or two short sentences: what makes it stand where it stands. but is one short sentence on its weak side, or empty.\n\
note says in one sentence how sure the prices are, or what they should decide first.";

const LONG: usize = 1500;

fn about(wish: &str, album: &str, country: &str) -> String {
    let mut t = format!("I am looking for: {}\n", wish.trim());
    if !album.is_empty() { t += &format!("It is for my list called {album}.\n"); }
    if !country.is_empty() { t += &format!("I am in {country}.\n"); }
    t + &format!("Today is {}.\n", super::today())
}

/// An option as the page shows it. None without a name or a page to buy it on.
fn option(v: &Value) -> Option<Value> {
    let s = |k: &str| crate::home::clean(v[k].as_str().unwrap_or(""));
    let (name, link) = (s("name"), v["link"].as_str().unwrap_or("").to_string());
    if name.is_empty() || link.is_empty() { return None; }
    Some(json!({ "name": name, "price": price_of(&s("price")).unwrap_or_default(), "shop": s("shop"), "state": s("state"), "why": s("why"), "but": s("but"), "link": link }))
}

#[tauri::command(async)]
pub fn shopping_find(id: String, album: String, wish: String) -> R<Found> {
    if wish.trim().is_empty() { return Err("Say first what you are looking for.".into()); }
    if wish.chars().count() > LONG { return Err("That is too long. Keep it under 1,500 letters.".into()); }
    let cities = places::saved(&crate::settings::read());
    let (country, near) = (places::country(&cities, &places::windows_zone()), cities.first().map(|c| (c.name.clone(), c.country.clone())));
    let text = json!({ "type": "string" });
    let got = Look {
        kind: Kind::Buy, rules: RULES, about: about(&wish, &crate::home::clean(&album), &country), most: 8, searches: 8, pages: 8, near, early: None,
        item: json!({ "name": text, "price": text, "shop": text, "state": text, "why": text, "but": text, "link": text }),
    }.run(&id)?;
    let items: Vec<Value> = got.items.iter().filter_map(option).collect();
    let note = if items.is_empty() && got.note.is_empty() { "Nothing was found that fits. Say it in other words.".into() } else { got.note };
    Ok(Found { items, note })
}

// ---- What protein costs, for the groceries ----
const PROTEIN: &str = "You find where one kind of food with a lot of protein is cheapest today, for one person, in supermarkets and shops that sell to their country.\n\
Give a pack only when you saw its price today on a page of a shop: on the page of that pack, or in what the search shows of it. Many supermarkets shut their pages to programs. Then leave that shop out, and never fill in a price from memory, from an old article or from a guess.\n\
Compare what 100 grams of protein cost, not the price of the pack. The cheapest first. Leave out samples, bars and drinks unless they ask for them, and packs of more than 5 kg.\n\
name is the maker and the thing, short. price is what one pack costs now, with its currency, such as £13.99. When it is only for members or only today, say so in but. grams is what is in the pack. protein is the grams of protein in 100 g, as the page or the label says it. shop is the name of the shop. but is one short sentence on its weak side, such as the price of the delivery, or empty. link is the page where the price stood.\n\
note says in one sentence which big supermarkets you could not look at.";

/// A pack with what 100 g of its protein cost. None when a number is missing or cannot be true: a price that nobody saw is not shown.
fn pack(v: &Value) -> Option<(f64, Value)> {
    let s = |k: &str| crate::home::clean(v[k].as_str().unwrap_or(""));
    let (name, link, price) = (s("name"), crate::updates::net::link(v["link"].as_str()?)?, price_of(&s("price"))?);
    let (grams, protein) = (v["grams"].as_f64()?, v["protein"].as_f64()?);
    let at = price.find(|c: char| c.is_ascii_digit())?;
    let amount: f64 = price[at..].replace(',', "").parse().ok()?;
    if name.is_empty() || amount <= 0.0 || !(50.0..=5000.0).contains(&grams) || !(3.0..=95.0).contains(&protein) { return None; }
    let costs = amount / (grams * protein / 100.0) * 100.0;
    Some((costs, json!({ "name": name, "price": price, "grams": grams.round(), "protein": protein.round(), "costs": format!("{}{costs:.2}", &price[..at]), "shop": s("shop"), "but": s("but"), "link": link })))
}

/// The packs with the cheapest protein. Only the words for the food and the country go out.
#[tauri::command(async)]
pub fn protein_find(id: String, what: String) -> R<Found> {
    let what: String = crate::home::clean(&what).chars().take(80).collect();
    if what.is_empty() { return Err("Say first what you are looking for.".into()); }
    let cities = places::saved(&crate::settings::read());
    let (country, near) = (places::country(&cities, &places::windows_zone()), cities.first().map(|c| (c.name.clone(), c.country.clone())));
    let (text, number) = (json!({ "type": "string" }), json!({ "type": "number" }));
    let got = Look {
        kind: Kind::Buy, rules: PROTEIN, about: about(&what, "", &country), most: 5, searches: 6, pages: 6, near, early: None,
        item: json!({ "name": text, "price": text, "grams": number, "protein": number, "shop": text, "but": text, "link": text }),
    }.run(&id)?;
    let mut all: Vec<_> = got.items.iter().filter_map(pack).collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let note = if all.is_empty() { "No shop showed a price that can be trusted today.".into() } else { got.note };
    Ok(Found { items: all.into_iter().map(|a| a.1).collect(), note })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protein_has_a_price_that_was_seen_and_numbers_that_can_be_true() {
        let of = |price: &str, grams: f64, protein: f64, link: &str| pack(&json!({ "name": "Whey", "price": price, "grams": grams, "protein": protein, "shop": "Shop", "but": "", "link": link })).map(|p| p.1["costs"].as_str().unwrap().to_string());
        assert_eq!(of("£16.00", 1000.0, 80.0, "https://a.example/whey").as_deref(), Some("£2.00"));
        assert_eq!([of("", 1000.0, 80.0, "https://a.example/whey"), of("about £16", 1000.0, 80.0, "https://a.example/whey"), of("£16", 0.0, 80.0, "https://a.example/whey"), of("£16", 1000.0, 120.0, "https://a.example/whey"), of("£16", 1000.0, 80.0, "javascript:1")], [None, None, None, None, None]);
    }

    #[test]
    fn an_option_has_a_name_a_page_and_a_price_that_is_one() {
        let of = |price: &str, link: &str| option(&json!({ "name": "Dell  P2422H", "price": price, "shop": "CeX", "state": "used", "why": "Sharp.", "but": "", "link": link }));
        assert_eq!(of("£85", "https://uk.webuy.com/x").unwrap()["price"], "£85");
        assert_eq!(of("about 85 or so", "https://uk.webuy.com/x").unwrap()["price"], "", "no price is better than a wrong one");
        assert_eq!(of("£85", ""), None);
        assert_eq!(option(&json!({ "name": " ", "link": "https://a.test" })), None);
    }

    #[test]
    fn the_question_holds_the_words_the_album_and_the_country() {
        let t = about(" a warm desk lamp ", "Desk", "GB");
        assert!(t.starts_with("I am looking for: a warm desk lamp\nIt is for my list called Desk.\nI am in GB.\nToday is 20"), "{t}");
        assert!(!about("x", "", "").contains("list"));
    }
}
