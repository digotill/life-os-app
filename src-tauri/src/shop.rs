//! A link of a shop on the shopping list: the page is read once, when it is added, and says its name, price and picture itself.
//! A shop that asks for a proof, or that wants no program at all, is left alone: the owner types the name then.
//! It is read as `updates/net.rs` reads all else: https only, with a time and size limit, and every text made plain.

use crate::home::R;
use crate::updates::net;
use serde_json::Value;
use std::path::Path;

#[derive(Debug, Default, PartialEq)]
pub(crate) struct Seen { pub name: String, pub price: String, pub picture: String }

/// The attributes of every `<name ...>` tag. A `>` between quotes ends no tag.
fn tags<'a>(html: &'a str, name: &str) -> Vec<Vec<(String, &'a str)>> {
    let mut out = vec![];
    let open = format!("<{name}");
    let small = html.to_ascii_lowercase(); // the same length, so the places fit
    let mut at = 0;
    while let Some(i) = small[at..].find(&open) {
        let mut rest = &html[at + i + open.len()..];
        let mut tag = vec![];
        loop {
            rest = rest.trim_start_matches(|c: char| c.is_whitespace() || c == '/');
            let Some(end) = rest.find(|c: char| c.is_whitespace() || matches!(c, '=' | '>')).filter(|&e| e > 0) else { break };
            let key = rest[..end].to_ascii_lowercase();
            rest = rest[end..].trim_start();
            let mut value = "";
            if let Some(r) = rest.strip_prefix('=') {
                let r = r.trim_start();
                let (body, stop): (&str, &[char]) = match r.chars().next() { Some('"') => (&r[1..], &['"']), Some('\'') => (&r[1..], &['\'']), _ => (r, &[' ', '\n', '\r', '\t', '>']) };
                let e = body.find(stop).unwrap_or(body.len());
                value = &body[..e];
                rest = if stop.len() == 1 { body.get(e + 1..).unwrap_or("") } else { &body[e..] };
            }
            tag.push((key, value));
        }
        out.push(tag);
        at = html.len() - rest.len();
    }
    out
}

fn attr<'a>(tag: &[(String, &'a str)], key: &str) -> Option<&'a str> { tag.iter().find(|(k, _)| k == key).map(|(_, v)| *v) }

/// Every object in the page's own JSON-LD that says it is a product, the outer ones first.
fn products(v: &Value, out: &mut Vec<Value>) {
    match v {
        Value::Array(a) => a.iter().for_each(|x| products(x, out)),
        Value::Object(o) => {
            let is = |t: &Value| t.as_str().is_some_and(|t| t.contains("Product"));
            if o.get("@type").is_some_and(|t| is(t) || t.as_array().is_some_and(|a| a.iter().any(is))) { out.push(v.clone()); }
            for k in ["@graph", "mainEntity", "hasVariant"] { if let Some(x) = o.get(k) { products(x, out); } }
        }
        _ => {}
    }
}

fn words(v: Option<&Value>) -> String {
    match v { Some(Value::String(s)) => s.trim().into(), Some(Value::Number(n)) => n.to_string(), _ => String::new() }
}
/// The first picture address in `"a.jpg"`, `["a.jpg"]` or `{ "url": "a.jpg" }`.
pub(crate) fn image(v: Option<&Value>) -> String {
    match v { Some(Value::Array(a)) => image(a.first()), Some(Value::Object(o)) => image(o.get("url").or(o.get("contentUrl"))), v => words(v) }
}
/// The price and its currency from an offer, a list of offers or an offer that holds others.
fn offer(v: Option<&Value>) -> (String, String) {
    match v {
        Some(Value::Array(a)) => a.iter().map(|x| offer(Some(x))).find(|p| !p.0.is_empty()).unwrap_or_default(),
        Some(Value::Object(o)) => {
            let p = [o.get("price"), o.get("lowPrice")].into_iter().map(words).find(|p| !p.is_empty()).unwrap_or_default();
            if !p.is_empty() { return (p, words(o.get("priceCurrency"))); }
            ["priceSpecification", "offers"].iter().map(|k| offer(o.get(*k))).find(|p| !p.0.is_empty()).unwrap_or_default()
        }
        _ => Default::default(),
    }
}

/// How well an address of the page's own list fits the link: None when it is another page, else how many of its parts, such as
/// `variant=12`, the link has too. What a newsletter hangs on the link does not count.
fn fits(link: &url::Url, own: Option<&Value>) -> Option<usize> {
    let u = link.join(&net::unescape(own?.as_str()?)).ok()?;
    let place = |u: &url::Url| (u.host_str().unwrap_or("").trim_start_matches("www.").to_lowercase(), u.path().trim_end_matches('/').to_string());
    let have: Vec<(String, String)> = link.query_pairs().into_owned().collect();
    let want: Vec<(String, String)> = u.query_pairs().into_owned().collect();
    (place(link) == place(&u) && want.iter().all(|w| have.contains(w))).then_some(want.len())
}

/// The offer of a list that has the link as its address, where a shop puts each size or colour there.
fn offer_of(link: &url::Url, v: Option<&Value>) -> (String, String) {
    let mine = v.and_then(Value::as_array).and_then(|a| a.iter().filter_map(|o| Some((fits(link, o.get("url"))?, o))).filter(|x| x.0 > 0).max_by_key(|x| x.0));
    mine.map(|(_, o)| offer(Some(o))).filter(|p| !p.0.is_empty()).unwrap_or_else(|| offer(v))
}

/// A page that asks for a proof, or that shuts the door, in place of the thing.
fn shut(name: &str) -> bool {
    const SAYS: &[&str] = &["not a robot", "a robot?", "robot check", "robot or human", "bot check", "captcha", "verify you", "verify that you", "verifying", "human verification", "security verification",
        "are you human", "just a moment", "attention required", "access denied", "access to this page", "acesso negado", "pardon our interruption", "security check", "checking your browser",
        "unusual traffic", "request blocked", "been blocked", "forbidden", "one more step", "enable javascript", "service unavailable", "temporarily unavailable", "page not found"];
    let n = name.trim().to_lowercase();
    ["verify", "verification", "robot", "blocked", "error", "404", "403"].contains(&n.as_str()) || SAYS.iter().any(|s| n.contains(s))
}

/// `45.00` and `GBP` as `£45`, the way the owner types a price.
pub(crate) fn price(amount: &str, cur: &str) -> String {
    let a = amount.trim();
    // "1,234.50" and "45,00": the last mark with one or two digits after it is the point.
    let cents = a.rfind(['.', ',']).filter(|&i| (1..=2).contains(&(a.len() - i - 1)));
    let digits = |s: &str| s.chars().filter(char::is_ascii_digit).collect::<String>();
    let n = match cents { Some(i) => format!("{}.{}", digits(&a[..i]), digits(&a[i + 1..])), None => digits(a) };
    let Some(n) = n.parse::<f64>().ok().filter(|n| *n > 0.0 && *n < 1e7) else { return String::new() };
    let n = if n.fract() == 0.0 { format!("{n:.0}") } else { format!("{n:.2}") };
    match cur.trim().to_uppercase().as_str() {
        "GBP" | "£" | "" => format!("£{n}"), "EUR" | "€" => format!("€{n}"), "BRL" | "R$" => format!("R${n}"), "USD" | "$" => format!("${n}"),
        c if c.len() == 3 && c.bytes().all(|b| b.is_ascii_uppercase()) => format!("{n} {c}"),
        _ => String::new(),
    }
}

/// What the page says: its JSON-LD first, as that is made for this, then the tags it has for a shared link.
fn seen(html: &str, url: &str) -> Seen {
    let metas = tags(html, "meta");
    let meta = |keys: &[&str]| keys.iter().find_map(|k| metas.iter().find(|t| ["property", "name", "itemprop"].iter().any(|a| attr(t, a).is_some_and(|v| v.eq_ignore_ascii_case(k)))).and_then(|t| attr(t, "content")).filter(|v| !v.trim().is_empty())).unwrap_or("");
    let mut found = vec![];
    for part in html.split("<script").skip(1).filter(|p| p.split('>').next().is_some_and(|t| t.contains("ld+json"))) {
        if let Ok(v) = serde_json::from_str(net::between(part, ">", "</script")) { products(&v, &mut found); }
    }
    let address = url::Url::parse(url).ok();
    // The size or colour whose address is the link comes first, and what it does not say its group says.
    let own = |p: &Value| address.as_ref().and_then(|a| fits(a, p.get("url")).max(fits(a, p.get("@id"))).max(p.get("offers").and_then(|o| fits(a, o.get("url")))));
    if let Some((i, _)) = found.iter().enumerate().filter_map(|(i, p)| Some((i, own(p).filter(|n| *n > 0)?))).max_by_key(|x| (x.1, std::cmp::Reverse(x.0))) { let p = found.remove(i); found.insert(0, p); }
    let of = |f: &dyn Fn(&Value) -> String| found.iter().map(f).find(|s| !s.is_empty()).unwrap_or_default();
    let mut name = of(&|p| words(p.get("name")));
    if name.is_empty() { name = meta(&["og:title", "twitter:title"]).into(); }
    if name.is_empty() { name = net::between(html, "<title", "</title").split_once('>').map(|x| x.1.to_string()).unwrap_or_default(); }
    let mut name = net::plain(&name, 90);
    let site = net::plain(meta(&["og:site_name"]), 60);
    // "Linen dress | The Shop" is the dress
    if let Some((a, b)) = name.rsplit_once(" | ").or_else(|| name.rsplit_once(" - ").filter(|x| x.1.eq_ignore_ascii_case(&site))) && !a.trim().is_empty() && !b.is_empty() { name = a.trim().to_string(); }
    let (mut amount, mut cur) = found.iter().map(|p| match &address { Some(a) => offer_of(a, p.get("offers")), None => offer(p.get("offers")) }).find(|p| !p.0.is_empty()).unwrap_or_default();
    let sold = !found.is_empty();
    // A door that is shut has no thing behind it, and a page that says only the name of the shop neither.
    if !sold && (shut(&name) || name.eq_ignore_ascii_case(&site) || name.eq_ignore_ascii_case(&net::host(url))) { return Seen::default(); }
    if amount.is_empty() { (amount, cur) = (meta(&["product:price:amount", "og:price:amount", "price"]).into(), meta(&["product:price:currency", "og:price:currency", "priceCurrency"]).into()); }
    let mut picture = of(&|p| image(p.get("image")));
    if picture.is_empty() { picture = meta(&["og:image:secure_url", "og:image", "twitter:image"]).into(); }
    let picture = url::Url::parse(url).ok().filter(|_| !picture.is_empty()).and_then(|u| u.join(&net::unescape(&picture)).ok()).map(|u| u.to_string().replacen("http://", "https://", 1)).unwrap_or_default();
    Seen { name: name.replace('[', "(").replace(']', ")"), price: price(&amount, &cur), picture }
}

/// Amazon asks every program for a proof, so it is not asked at all.
fn closed(link: &str) -> bool { let h = net::host(link); h.split('.').any(|p| p == "amazon") || ["amzn.to", "amzn.eu", "amzn.com", "a.co"].contains(&h.as_str()) }

/// What the page of a link says. An error is for the owner's eyes: the thing stays on the list without it.
pub(crate) fn look(link: &str) -> R<Seen> {
    let url = net::link(link).ok_or("The app reads only pages that start with https://")?;
    if closed(&url) { return Err("Amazon does not let an app read its pages".into()); }
    let page = net::get("shop.html", &url, 6).map_err(|_| "The shop did not answer")?;
    let s = seen(&page, &url);
    if s.name.is_empty() { Err("The shop did not say what this is".into()) } else { Ok(s) }
}

/// The picture in the folder `dir` under a free name, "" when the shop gives none that is a picture.
pub(crate) fn keep_picture(dir: &Path, name: &str, url: &str) -> String {
    let stem = crate::pictures::photo_name(&format!("{name}.jpg")).map(|n| n.trim_end_matches(".jpg").to_string()).unwrap_or_else(|_| "thing".into());
    let taken = |n: &str| ["jpg", "png", "webp", "gif"].iter().any(|x| dir.join(format!("{n}.{x}")).exists());
    let free = (1..).map(|n| if n == 1 { stem.clone() } else { format!("{stem} {n}") }).find(|n| !taken(n)).unwrap_or_default();
    net::picture(dir, &free, url).and_then(|p| Path::new(&p).file_name().map(|f| f.to_string_lossy().into_owned())).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shop_page_says_what_it_sells() {
        let ld = r#"<title>x</title><script type="application/ld+json">{"@graph":[{"@type":"WebPage","name":"no"},{"@type":["Product"],"name":"Linen dress &amp; belt","image":["/img/a.jpg?w=1&amp;h=2"],"offers":{"@type":"AggregateOffer","offers":[{"price":"45.00","priceCurrency":"GBP"}]}}]}</script>"#;
        assert_eq!(seen(ld, "https://shop.example/dress"), Seen { name: "Linen dress & belt".into(), price: "£45".into(), picture: "https://shop.example/img/a.jpg?w=1&h=2".into() });
        let og = "<META property='og:title' content='Coat [navy] > warm | The Shop'/><meta content=\"http://cdn.example/c.png\" property=\"og:image\"><meta property=product:price:amount content=1.299,90><meta property=\"product:price:currency\" content=\"BRL\">";
        assert_eq!(seen(og, "https://shop.example/c"), Seen { name: "Coat (navy) > warm".into(), price: "R$1299.90".into(), picture: "https://cdn.example/c.png".into() });
        assert_eq!(seen("<title>\n Bag - Nice </title><meta name", "https://shop.example/"), Seen { name: "Bag - Nice".into(), ..Default::default() });
        assert_eq!(seen("<html>ação <meta", "https://shop.example/"), Seen::default());
        assert_eq!((price("1,234.5", "USD"), price("0", "GBP"), price("99", "CHF"), price("free", "GBP"), price("12", "a<b")), ("$1234.50".into(), String::new(), "99 CHF".into(), String::new(), String::new()));
    }

    #[test]
    fn the_variant_of_the_link_is_the_one_that_counts() {
        let group = r#"<script type="application/ld+json">{"@type":"ProductGroup","name":"Coat","image":"/g.jpg","hasVariant":[
            {"@type":"Product","name":"Coat, red","url":"/coat?variant=1","image":"/red.jpg","offers":{"price":"90","priceCurrency":"GBP"}},
            {"@type":"Product","name":"Coat, blue","offers":{"url":"https://www.shop.example/coat?variant=2&amp;size=m","price":"70","priceCurrency":"GBP"}},
            {"@type":"Product","url":"/coat?variant=3","offers":{"price":"50","priceCurrency":"GBP"}}]}</script>"#;
        let at = |q: &str| { let s = seen(group, &format!("https://shop.example/coat{q}")); (s.name, s.price, s.picture.rsplit('/').next().unwrap().to_string()) };
        assert_eq!(at("?variant=1&utm_source=mail"), ("Coat, red".into(), "£90".into(), "red.jpg".into()));
        assert_eq!(at("?size=m&variant=2"), ("Coat, blue".into(), "£70".into(), "g.jpg".into()));
        assert_eq!(at("?variant=3"), ("Coat".into(), "£50".into(), "g.jpg".into()));
        assert_eq!(at(""), ("Coat".into(), "£90".into(), "g.jpg".into())); // no variant is meant: the group, as before
        let offers = r#"<script type="application/ld+json">{"@type":"Product","name":"Lamp","offers":[{"url":"/lamp?v=1","price":"10","priceCurrency":"GBP"},{"url":"/lamp?v=2","price":"20","priceCurrency":"GBP"}]}</script>"#;
        assert_eq!((seen(offers, "https://shop.example/lamp?v=2").price, seen(offers, "https://shop.example/lamp").price), ("£20".into(), "£10".into()));
    }

    #[test]
    fn a_page_that_asks_for_a_proof_is_no_name() {
        for t in ["Just a moment...", "Verify", "Verify you are human", "Robot Check", "Are you a robot?", "Access Denied", "The Shop", "shop.example", "403 Forbidden"] {
            assert_eq!(seen(&format!("<title>{t}</title><meta property=og:site_name content='The Shop'><meta property=og:image content=/x.jpg>"), "https://www.shop.example/a"), Seen::default(), "{t}");
        }
        assert_eq!(seen("<title>Robot vacuum cleaner</title>", "https://shop.example/a").name, "Robot vacuum cleaner");
        for no in ["https://www.amazon.co.uk/dp/B0", "https://amazon.com.br/x", "https://amzn.to/x", "https://a.co/d/x"] { assert!(look(no).unwrap_err().starts_with("Amazon"), "{no}"); }
        assert!(look("https://amazonia.example/x").is_ok());
    }

    #[test]
    fn a_picture_gets_a_free_name_and_only_the_web_is_read() {
        let d = std::env::temp_dir().join(format!("life-os-shop-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let s = look("https://shop.example/linen-dress").unwrap();
        assert_eq!((s.name.as_str(), s.price.as_str()), ("Linen dress", "£45"));
        assert_eq!(keep_picture(&d, &s.name, &s.picture), "Linen dress.jpg");
        assert_eq!(keep_picture(&d, &s.name, &s.picture), "Linen dress 2.jpg");
        for bad in ["http://shop.example/a", "https://127.0.0.1/a", "https://localhost/a", "file:///c:/x", ""] { assert!(look(bad).is_err(), "{bad}"); }
        let _ = std::fs::remove_dir_all(&d);
    }
}

/// For fuzz.rs: the page of a shop.
#[cfg(test)]
pub(crate) fn shake(g: &mut crate::fuzz::Gen, t: &str) {
    let w = g.word();
    g.run("shop page", || drop(seen(t, "https://shop.example/a")));
    g.run("shop price", || drop(price(&w, "GBP")));
}
