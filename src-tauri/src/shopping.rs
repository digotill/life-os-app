//! The shopping albums, `shopping.md`: one heading for each album, one line for each thing in it.
//!   `- [ ] Headphones · £80 · https://shop.example/x · photo Headphones.jpg · added 2026-12-15 · why: calls`
//! Bought ones are ticked with `got 2026-12-20`, let go ones with `let go 2026-12-20`. `kind: Dresses` is where a piece goes in
//! the closet. A line under a heading that names `closet.md` or `groceries.md` says what the album does, so a new name changes
//! nothing. Things above the first heading have no album yet. Every other line and field stays as it is.
//! Pictures wait in `shopping\`.

use crate::home::{check, clean, is_web, join, lines, parse_closet, segments, with_scheme, ymd, R};
use crate::library::onedrive;
use crate::notes::{item, read, root, saving, todo_line, write_atomic};
use crate::recycle::{moved_in, Went};
use crate::updates::net;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub mod advice;
pub mod place;

pub(crate) const FILE: &str = "shopping.md";
const CLOSET_MARK: &str = "Bought things also go to closet.md.";
const GROCERY_MARK: &str = "The list is in groceries.md.";
const START: &str = "# Shopping\n\nWhat I want to buy. One heading for each album, one line for each thing, as `- [ ] Headphones · £80 · why: calls`.\n\n\
## Clothes\n\nBought things also go to closet.md.\n\n## Accessories\n\n## Tech\n\n## Groceries\n\nThe list is in groceries.md.\n\n";
const CHANGED: &str = "The file changed. Reload and try again.";
/// A thing that began as a picture has this name until it gets one.
const PICTURE: &str = "Picture";

fn path() -> PathBuf { root().join(FILE) }
fn today() -> NaiveDate { chrono::Local::now().date_naive() }

// ---- Reading ----

/// One thing. `state`: "" is wanted, "got" bought, "let" let go, and `on` is that day.
#[derive(Serialize, Debug, Clone, PartialEq, Default)]
pub struct Thing {
    pub line: usize, pub raw: String, pub name: String, pub price: String, pub link: String, pub photo: String, pub added: String,
    pub state: String, pub on: String, pub why: String, pub kind: String,
    /// Fields that the app does not know, such as a size.
    pub more: Vec<String>,
    /// The shop did not say what it is, or it began as a picture.
    pub unnamed: bool,
    /// Days on the list. None when the line does not say when it came.
    pub days: Option<i64>,
}

#[derive(Serialize, Debug, Clone, PartialEq, Default)]
pub struct Album {
    pub name: String,
    /// "clothes": what is bought goes to the closet too. "groceries": its list is groceries.md.
    pub role: String,
    pub things: Vec<Thing>,
    /// Open lines of groceries.md, for the album that has them.
    pub open: usize,
}

#[derive(Serialize, Debug, Clone, PartialEq, Default)]
pub struct Shopping { pub loose: Vec<Thing>, pub albums: Vec<Album>, pub note: String }

/// `£80`, `R$ 120` or `80 CHF` as the app writes it. A number alone is in pounds. None when it is no price.
fn price_of(typed: &str) -> Option<String> {
    let t = typed.trim();
    let from = t.find(|c: char| c.is_ascii_digit())?;
    let to = t.rfind(|c: char| c.is_ascii_digit())? + 1;
    let (before, amount, after) = (t[..from].trim(), &t[from..to], t[to..].trim());
    if !amount.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | ',' | ' ')) { return None; }
    let cur = match (before, after) { ("", a) => a, (b, "") => b, _ => return None }.to_uppercase();
    let cur = match cur.as_str() { "US$" => "USD", "" => "GBP", "CN¥" | "RMB" => "CNY", "¥" | "JP¥" => "JPY", "₹" | "RS" | "RS." => "INR", c => c };
    // "100 GSM" and "MAX 2" are no prices.
    if !["£", "€", "$", "R$"].contains(&cur) && !["GBP", "EUR", "BRL", "USD", "CHF", "SEK", "NOK", "DKK", "PLN", "CZK", "JPY", "CAD", "AUD", "NZD", "CNY", "INR", "ARS", "CLP", "UYU"].contains(&cur) { return None; }
    Some(crate::shop::price(amount, cur)).filter(|p| !p.is_empty())
}

/// What is wrong with a price that `price_of` does not take. "kr" is three currencies, so it says which to write. As `badPrice` in shop-logic.ts.
fn bad_price(typed: &str) -> &'static str {
    if typed.to_lowercase().split(|c: char| !c.is_alphabetic()).any(|w| w == "kr") { "Write SEK, NOK or DKK, not kr" } else { "Type the price as a number, such as £45" }
}

/// The currency and the amount of a price as `price_of` writes it.
pub(crate) fn amount(price: &str) -> Option<(String, f64)> {
    let digit = |c: char| c.is_ascii_digit() || c == '.';
    Some((price.chars().filter(|c| !digit(*c)).collect::<String>().trim().to_string(), price.chars().filter(|c| digit(*c)).collect::<String>().parse().ok()?))
}

fn day_of(s: &str, mark: &str) -> Option<String> { s.strip_prefix(mark).map(str::trim).filter(|d| ymd(d).is_some() && d.len() == 10).map(String::from) }

/// The fields after the name. What is not known, or stands there twice, stays in `more`.
fn fields<'a>(t: &mut Thing, seg: impl Iterator<Item = &'a str>) {
    for s in seg {
        let slot = if let Some(w) = s.strip_prefix("why: ") { (&mut t.why, w.trim().to_string()) }
            else if let Some(k) = s.strip_prefix("kind: ") { (&mut t.kind, k.trim().to_string()) }
            else if let Some(p) = s.strip_prefix("photo ") { (&mut t.photo, p.trim().to_string()) }
            else if is_web(s) { (&mut t.link, s.to_string()) }
            else if let Some(d) = day_of(s, "added ") { (&mut t.added, d) }
            else if let Some(d) = day_of(s, "got ").filter(|_| t.state.is_empty()) { t.state = "got".into(); (&mut t.on, d) }
            else if let Some(d) = day_of(s, "let go ").filter(|_| t.state.is_empty()) { t.state = "let".into(); (&mut t.on, d) }
            // A number alone can be a size: only one with its currency is a price.
            else if let Some(p) = price_of(s).filter(|_| !s.trim().bytes().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b',' | b' '))) { (&mut t.price, p) }
            else { t.more.push(s.into()); continue };
        if slot.0.is_empty() { *slot.0 = slot.1 } else { t.more.push(s.into()) }
    }
}

/// A line as a thing. None for every line that is no item with a name.
fn thing(line: usize, raw: &str) -> Option<Thing> {
    let t = todo_line(item(raw)?)?;
    let seg = segments(&t.text);
    let mut out = Thing { line, raw: raw.into(), name: seg.first()?.to_string(), ..Default::default() };
    fields(&mut out, seg.into_iter().skip(1));
    // The box is what a hand changes: an open one is wanted, whatever an old date says, and a ticked one is bought.
    if !t.done && !out.state.is_empty() {
        out.more.push(format!("{} {}", if out.state == "got" { "got" } else { "let go" }, std::mem::take(&mut out.on)));
        out.state.clear();
    } else if t.done && out.state.is_empty() { out.state = "got".into(); }
    out.unnamed = (!out.link.is_empty() && out.name == net::host(&out.link)) || (!out.photo.is_empty() && out.name == PICTURE);
    Some(out)
}

/// The line of a thing, its known fields in one order and the others after them.
fn text_of(t: &Thing) -> String {
    let with = |mark: &str, v: &str| if v.is_empty() { String::new() } else { format!("{mark}{v}") };
    let known = [t.name.clone(), t.price.clone(), t.link.clone(), with("photo ", &t.photo), with("added ", &t.added),
        with(if t.state == "let" { "let go " } else { "got " }, &t.on), with("why: ", &t.why), with("kind: ", &t.kind)];
    let all: Vec<&str> = known.iter().chain(&t.more).map(String::as_str).filter(|s| !s.is_empty()).collect();
    format!("- [{}] {}", if t.state.is_empty() { " " } else { "x" }, all.join(" · "))
}

/// One heading and the lines under it, `at` to `end`.
#[derive(Debug, Clone, PartialEq)]
struct Part { name: String, role: &'static str, at: usize, end: usize }

fn same(a: &str, b: &str) -> bool { crate::ask::folded(a.trim()) == crate::ask::folded(b.trim()) }

fn parts(v: &[String]) -> Vec<Part> {
    let heads: Vec<usize> = (0..v.len()).filter(|&i| v[i].strip_prefix("## ").is_some_and(|h| !h.trim().is_empty())).collect();
    let mut out: Vec<Part> = heads.iter().enumerate().map(|(n, &at)| Part { name: v[at][3..].trim().into(), role: "", at, end: heads.get(n + 1).copied().unwrap_or(v.len()) }).collect();
    for (role, file, name) in [("clothes", "closet.md", "Clothes"), ("groceries", "groceries.md", "Groceries")] {
        let marked = |p: &Part| p.role.is_empty() && v[p.at + 1..p.end].iter().take_while(|l| item(l).is_none()).any(|l| l.contains(file));
        // The first with the mark, else the one that still has the name.
        let which = out.iter().position(marked).or_else(|| out.iter().position(|p| p.role.is_empty() && same(&p.name, name)));
        if let Some(i) = which { out[i].role = role; }
    }
    out
}

fn part(v: &[String], name: &str) -> R<Part> { parts(v).into_iter().find(|p| same(&p.name, name)).ok_or_else(|| "That album is not there any more. Reload.".into()) }
/// The lines above the first heading, under the title.
fn top(v: &[String]) -> (usize, usize) {
    let end = parts(v).first().map_or(v.len(), |p| p.at);
    (v[..end].iter().position(|l| l.starts_with("# ")).map_or(0, |i| i + 1), end)
}

fn count(t: &mut Thing, today: NaiveDate) {
    t.days = ymd(&t.added).filter(|_| t.state.is_empty()).map(|from| (today - from).num_days().max(0));
}

fn parse(text: &str, today: NaiveDate) -> Shopping {
    let v = lines(if text.trim().is_empty() { START } else { text });
    let all = |from: usize, to: usize| (from..to).filter_map(|i| thing(i, &v[i])).map(|mut t| { count(&mut t, today); t }).collect::<Vec<_>>();
    let mut out = Shopping::default();
    let (from, to) = top(&v);
    out.loose = all(from, to);
    for p in parts(&v) {
        let things = all(p.at + 1, p.end);
        // The groceries have a file of their own: a thing written here by hand waits for its album with the others.
        if p.role == "groceries" { out.loose.extend(things); out.albums.push(Album { name: p.name, role: p.role.into(), ..Default::default() }); }
        else if let Some(a) = out.albums.iter_mut().find(|a| same(&a.name, &p.name)) { a.things.extend(things); }
        else { out.albums.push(Album { name: p.name, role: p.role.into(), things, open: 0 }); }
    }
    out
}

/// The list as it is now, with the groceries counted. A Groceries album that was taken away is there again when something is on its list.
pub(crate) fn load(dir: &Path) -> R<Shopping> { load_on(dir, today()) }
fn load_on(dir: &Path, today: NaiveDate) -> R<Shopping> {
    let mut s = parse(&read(&dir.join(FILE))?, today);
    let open = crate::wellbeing::parse_groceries(&read(&dir.join("groceries.md"))?).iter().filter(|g| !g.done).count();
    match s.albums.iter_mut().find(|a| a.role == "groceries") {
        Some(a) => a.open = open,
        None if open > 0 => s.albums.push(Album { name: free_name(&s.albums, "Groceries"), role: "groceries".into(), open, ..Default::default() }),
        None => {}
    }
    Ok(s)
}
fn free_name(albums: &[Album], name: &str) -> String {
    (1..).map(|n| if n == 1 { name.to_string() } else { format!("{name} {n}") }).find(|n| !albums.iter().any(|a| same(&a.name, n))).unwrap_or_default()
}

// ---- Changing things ----

/// Where the line is now. It may have moved, but then it must be the only one that reads so.
fn at(v: &[String], line: usize, raw: &str) -> R<usize> {
    if check(v, line, raw).is_ok() { return Ok(line); }
    let mut all = (0..v.len()).filter(|&i| v[i] == raw);
    match (all.next(), all.next()) { (Some(i), None) => Ok(i), _ => Err(CHANGED.into()) }
}

enum Spot { First, Last, Above(usize, String) }

/// Puts a line among the open things of an album, "" for the ones with no album yet. Returns where it stands.
fn put(v: &mut Vec<String>, album: &str, new: &str, spot: &Spot) -> R<usize> {
    let (from, to) = if album.is_empty() { top(v) } else {
        let p = part(v, album)?;
        if p.role == "groceries" { return Err(format!("{} has a list of its own", p.name)); }
        (p.at + 1, p.end)
    };
    let things: Vec<(usize, bool)> = (from..to).filter_map(|i| Some((i, thing(i, &v[i])?.state.is_empty()))).collect();
    let first = things.first().map(|t| t.0);
    let place = match spot {
        Spot::First => first,
        Spot::Above(line, raw) => Some(at(v, *line, raw).ok().filter(|i| things.iter().any(|t| t.0 == *i)).ok_or(CHANGED)?),
        Spot::Last => things.iter().rev().find(|t| t.1).map(|t| t.0 + 1).or(first),
    };
    if let Some(i) = place { v.insert(i, new.into()); return Ok(i); }
    let mut i = to;
    while i > from && v[i - 1].trim().is_empty() { i -= 1; }
    let tail = v.get(i).is_some_and(|l| !l.trim().is_empty());
    v.splice(i..i, [String::new(), new.to_string()].into_iter().chain(tail.then(String::new)));
    Ok(i + 1)
}

/// What the owner can type for a thing. `name` may be empty when there is a link or a picture.
#[derive(Deserialize, Debug, Clone, Default)]
#[serde(default)]
pub struct Typed { pub name: String, pub price: String, pub link: String, pub photo: String, pub why: String, pub kind: String }

fn typed(t: &Typed, old: Thing) -> R<Thing> {
    let link = with_scheme(&t.link);
    if !link.is_empty() && !is_web(&link) { return Err("A link must start with http:// or https://".into()); }
    if !link.is_empty() && net::host(&link).is_empty() { return Err("That is only the start of a link".into()); }
    let price = if t.price.trim().is_empty() { String::new() } else { price_of(&t.price).ok_or_else(|| bad_price(&t.price))? };
    let mut name = clean(&t.name);
    if name.is_empty() { name = net::host(&link); }
    let photo = clean(&t.photo);
    if name.is_empty() && !photo.is_empty() { name = PICTURE.into(); }
    if name.is_empty() { return Err("Give it a name".into()); }
    Ok(Thing { name, price, link, photo, why: clean(&t.why), kind: clean(&t.kind), ..old })
}

/// The address without what does not change the page, to see that a link is on the list already.
fn key(link: &str) -> String {
    let l = link.split('#').next().unwrap_or("").trim_end_matches('/');
    l.split_once("://").map_or(l, |x| x.1).trim_start_matches("www.").to_lowercase()
}

/// A new thing and where it stands. `again`: it was on the list already, and this is where.
#[derive(Serialize, Debug, Clone, PartialEq, Default)]
pub struct Put { pub line: usize, pub raw: String, pub name: String, pub album: String, pub again: bool }

fn add(text: &str, album: &str, new: &Typed, today: NaiveDate) -> R<(String, Put)> {
    let t = typed(new, Thing { added: today.format("%Y-%m-%d").to_string(), ..Default::default() })?;
    let now = parse(text, today);
    let all = now.loose.iter().map(|x| ("", x)).chain(now.albums.iter().flat_map(|a| a.things.iter().map(move |x| (a.name.as_str(), x))));
    let is = |x: &Thing| x.state.is_empty() && if t.link.is_empty() { t.photo.is_empty() && same(&x.name, &t.name) } else { !x.link.is_empty() && key(&x.link) == key(&t.link) };
    if let Some((a, x)) = all.into_iter().find(|(_, x)| is(x)) {
        return Ok((text.into(), Put { line: x.line, raw: x.raw.clone(), name: x.name.clone(), album: a.into(), again: true }));
    }
    let (mut v, raw) = (lines(text), text_of(&t));
    let line = put(&mut v, album, &raw, &Spot::First)?;
    Ok((join(&v), Put { line, raw, name: t.name, album: album.into(), again: false }))
}

/// New fields for a line. The same words again change nothing, so a line typed by hand keeps its order.
fn set(text: &str, line: usize, raw: &str, f: impl FnOnce(Thing) -> R<Thing>) -> R<(String, String)> {
    let mut v = lines(text);
    let i = at(&v, line, raw)?;
    let old = thing(i, raw).ok_or(CHANGED)?;
    let was = text_of(&old);
    let new = text_of(&f(old)?);
    if new == was { return Ok((text.into(), raw.into())); }
    v[i] = format!("{}{new}", &raw[..raw.len() - raw.trim_start().len()]);
    let now = v[i].clone();
    Ok((join(&v), now))
}

/// The same line, bought or let go on a day.
fn end(text: &str, line: usize, raw: &str, state: &str, today: NaiveDate) -> R<(String, String)> {
    set(text, line, raw, |t| if t.state.is_empty() { Ok(Thing { state: state.into(), on: today.format("%Y-%m-%d").to_string(), ..t }) } else { Err(CHANGED.into()) })
}

/// Undo: the line that reads `now` is `was` again, to the letter.
fn back(text: &str, line: usize, now: &str, was: &str) -> R<String> {
    let name = |raw: &str| thing(0, raw).map(|t| t.name);
    if was.contains(['\n', '\r']) || name(was).is_none() || name(was) != name(now) { return Err("Not the same line".into()); }
    let mut v = lines(text);
    let i = at(&v, line, now).map_err(|_| "The file changed. Nothing was taken back.")?;
    v[i] = was.into();
    Ok(join(&v))
}

fn move_to(text: &str, line: usize, raw: &str, to: &str, above: Option<(usize, String)>) -> R<String> {
    let mut v = lines(text);
    let i = at(&v, line, raw)?;
    thing(i, raw).ok_or(CHANGED)?;
    v.remove(i);
    let spot = match above { Some((l, r)) => Spot::Above(if l > i { l - 1 } else { l }, r), None => Spot::Last };
    put(&mut v, to, raw, &spot)?;
    Ok(join(&v))
}

// ---- Albums ----

fn album_name(v: &[String], name: &str, but: Option<&str>) -> R<String> {
    let name = clean(name);
    if name.is_empty() { return Err("Give the album a name".into()); }
    if name.chars().count() > 60 { return Err("That name is too long for an album".into()); }
    if parts(v).iter().any(|p| same(&p.name, &name) && !but.is_some_and(|b| same(b, &p.name))) { return Err(format!("There is an album {name} already")); }
    Ok(name)
}

/// The Groceries that `load` shows by itself have no heading yet: they get one before they change.
fn known(text: &str, name: &str) -> String {
    let mut v = lines(text);
    if part(&v, name).is_ok() || parts(&v).iter().any(|p| p.role == "groceries") || !clean(name).starts_with("Groceries") { return text.into(); }
    heading(&mut v, &clean(name), Some(GROCERY_MARK));
    join(&v)
}

fn heading(v: &mut Vec<String>, name: &str, mark: Option<&str>) {
    while v.last().is_some_and(|l| l.trim().is_empty()) { v.pop(); }
    v.extend([String::new(), format!("## {name}"), String::new()]);
    if let Some(m) = mark { v.extend([m.to_string(), String::new()]); }
}

fn album_add(text: &str, name: &str) -> R<(String, String)> {
    let mut v = lines(text);
    let name = album_name(&v, name, None)?;
    heading(&mut v, &name, None);
    Ok((join(&v), name))
}

fn album_rename(text: &str, name: &str, to: &str) -> R<(String, String)> {
    let mut v = lines(&known(text, name));
    let to = album_name(&v, to, Some(name))?;
    let p = part(&v, name)?;
    let (file, mark) = if p.role == "clothes" { ("closet.md", CLOSET_MARK) } else { ("groceries.md", GROCERY_MARK) };
    // Without its mark the album would lose what it does together with its name.
    if !p.role.is_empty() && !v[p.at + 1..p.end].iter().take_while(|l| item(l).is_none()).any(|l| l.contains(file)) {
        v.splice(p.at + 1..p.at + 1, [String::new(), mark.to_string()]);
    }
    for p in parts(&v) { if same(&p.name, name) { v[p.at] = format!("## {to}"); } }
    Ok((join(&v), to))
}

/// Takes the album with all its lines to stand before `above`, or to the end.
fn album_move(text: &str, name: &str, above: Option<&str>) -> R<String> {
    let mut v = lines(&known(text, name));
    if above.is_some_and(|a| same(a, name)) { return Ok(text.into()); }
    let mine: Vec<Part> = parts(&v).into_iter().filter(|p| same(&p.name, name)).collect();
    if mine.is_empty() { part(&v, name)?; }
    let mut block = vec![];
    for p in mine.iter().rev() {
        let mut b: Vec<String> = v.drain(p.at..p.end).collect();
        while b.last().is_some_and(|l| l.trim().is_empty()) { b.pop(); }
        b.push(String::new());
        block.splice(0..0, b);
    }
    let to = match above { Some(a) => part(&v, a)?.at, None => v.len() };
    if to > 0 && !v[to - 1].trim().is_empty() { block.insert(0, String::new()); }
    v.splice(to..to, block);
    while v.last().is_some_and(|l| l.trim().is_empty()) { v.pop(); }
    Ok(join(&v))
}

/// The lines of the album's things, for the album they go to.
fn album_things(v: &[String], name: &str) -> Vec<String> {
    parts(v).iter().filter(|p| same(&p.name, name)).flat_map(|p| (p.at + 1..p.end).filter(|&i| thing(i, &v[i]).is_some())).map(|i| v[i].clone()).collect()
}
fn album_cut(text: &str, name: &str) -> String {
    let mut v = lines(text);
    for p in parts(&v).iter().rev() { if same(&p.name, name) { v.drain(p.at..p.end); } }
    join(&v)
}

/// What a taken away album needs to come back: its place in the bin, that of the groceries, and what went to another album.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Away { pub key: String, pub groceries: String, pub to: String, pub moved: Vec<String>, pub name: String }

/// The lines that went to another album come out of it again. One that is not there any more was changed or taken away since,
/// so the album that came back does not get it a second time.
pub(crate) fn undo_moved(text: &str, a: &Away) -> String {
    let mut v = lines(text);
    for raw in &a.moved {
        let spot = |v: &[String], name: &str| parts(v).iter().filter(|p| same(&p.name, name)).flat_map(|p| p.at + 1..p.end).find(|&i| v[i] == *raw);
        if let Some(i) = spot(&v, &a.to).or_else(|| spot(&v, &a.name)) { v.remove(i); }
    }
    join(&v)
}

// ---- Files ----

/// The text of the file, or the one it starts with.
fn text(dir: &Path) -> R<String> { let t = read(&dir.join(FILE))?; Ok(if t.trim().is_empty() { START.into() } else { t }) }

fn change<T>(dir: &Path, f: impl FnOnce(&str) -> R<(String, T)>) -> R<T> {
    let old = read(&dir.join(FILE))?;
    let (new, out) = f(if old.trim().is_empty() { START } else { &old })?;
    if new != old { write_atomic(&dir.join(FILE), &new)?; }
    Ok(out)
}

/// A picture of `closet\` under a name of `folder`, both ways. The same picture is not kept twice, so doing it again gives the
/// same name. A picture that is not there keeps its name: it may still be on its way through OneDrive.
fn bring(dir: &Path, from: &str, to: &str, file: &str) -> R<String> {
    if file.is_empty() || file.contains(['/', '\\', ':']) || file.starts_with('.') { return Ok(file.into()); }
    let Ok(bytes) = fs::read(dir.join(from).join(file)) else { return Ok(file.into()) };
    let folder = dir.join(to);
    fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let (stem, ext) = file.rsplit_once('.').unwrap_or((file, ""));
    for n in 1..1000 {
        let name = if n == 1 { file.to_string() } else { format!("{stem} {n}.{ext}") };
        let p = folder.join(&name);
        if !p.exists() { fs::write(&p, &bytes).map_err(|e| format!("Could not copy the picture: {e}"))?; return Ok(name); }
        if fs::read(&p).is_ok_and(|b| b == bytes) { return Ok(name); }
    }
    Err("No free name for the picture".into())
}

// ---- The wishes of the closet ----

/// The copy of closet.md from before its wishes went. The name keeps it out of every list and search.
fn keep_copy(dir: &Path, was: &str) -> R<()> {
    for n in 1..1000 {
        let p = dir.join(if n == 1 { "_closet (old wishes).txt".to_string() } else { format!("_closet (old wishes {n}).txt") });
        match fs::read_to_string(&p) {
            Ok(t) if t == was => return Ok(()),
            Ok(_) => continue,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return write_atomic(&p, was),
            Err(e) => return Err(format!("Could not keep a copy of the closet: {e}")),
        }
    }
    Err("No free name for a copy of the closet".into())
}

/// A line of the old wish list as a thing. The day it came is not known, so it has none.
fn wish(raw: &str) -> Option<Thing> {
    let body = todo_line(item(raw)?)?.text;
    let (first, rest) = body.split_once(" · ").unwrap_or((&body, ""));
    let (name, kind) = crate::home::name_cat(first);
    let mut t = Thing { name: clean(&name), kind: clean(&kind), ..Default::default() };
    if t.name.is_empty() { return None; }
    // The app wrote a price as it was typed, also a number alone.
    let seg: Vec<String> = segments(rest).into_iter().map(|s| if s.bytes().all(|b| b.is_ascii_digit() || b == b'.') { price_of(s).unwrap_or_else(|| s.into()) } else { s.into() }).collect();
    fields(&mut t, seg.iter().map(String::as_str));
    // A wish is open: "got 2026-12-01" is a word of the owner there.
    if !t.state.is_empty() { t.more.push(format!("{} {}", if t.state == "got" { "got" } else { "let go" }, std::mem::take(&mut t.on))); t.state.clear(); }
    Some(t)
}

/// Every wish of closet.md goes to the album that is for clothes. A copy of the file is made first, then the wishes are written
/// into the new file, and only then they leave the old one. When it stops between the two, the next start finds them in both
/// files and takes them out of the old one. An older app on another computer may write a wish later: it goes the same way.
fn move_wishes(dir: &Path) -> R<usize> { move_with(dir, &|p, t| write_atomic(p, t)) }

fn move_with(dir: &Path, write: &dyn Fn(&Path, &str) -> R<()>) -> R<usize> {
    let old = read(&dir.join("closet.md"))?;
    let wishes: Vec<(usize, String, Thing)> = parse_closet(&old).wishlist.into_iter().filter_map(|p| Some((p.line, p.raw.clone(), wish(&p.raw)?))).collect();
    if wishes.is_empty() { return Ok(0); }
    let was = text(dir)?;
    keep_copy(dir, &old)?;
    let mut v = lines(&was);
    let mut have: Vec<String> = v.clone();
    let album = parts(&v).into_iter().find(|p| p.role == "clothes").map(|p| p.name).unwrap_or_default();
    for (_, _, t) in &wishes {
        let new = text_of(&Thing { photo: bring(dir, "closet", "shopping", &t.photo)?, ..t.clone() });
        if let Some(i) = have.iter().position(|l| *l == new) { have.remove(i); continue; } // it came over before the stop
        put(&mut v, &album, &new, &Spot::Last)?;
    }
    let new = join(&v);
    if new != join(&lines(&was)) { write(&dir.join(FILE), &new)?; }
    let gone: Vec<usize> = wishes.iter().map(|w| w.0).collect();
    let left: Vec<String> = lines(&old).into_iter().enumerate().filter(|(i, _)| !gone.contains(i)).map(|x| x.1).collect();
    write(&dir.join("closet.md"), &join(&left))?;
    Ok(wishes.len())
}

/// Once at each start: an older app on another computer may have added a wish.
pub fn start() { std::thread::spawn(|| { let _saving = saving(); let _ = move_wishes(&root()); }); }

// ---- Commands ----

#[tauri::command(async)]
pub fn shopping() -> R<Shopping> {
    let _saving = saving();
    let moved = move_wishes(&root());
    let mut s = load(&root())?;
    if let Err(e) = moved { s.note = format!("The wishes of the closet are still in closet.md. They come over at the next start. {e}"); }
    Ok(s)
}

/// Puts a thing on the list at once. The page of its link is read after that, with `shopping_read_link`.
#[tauri::command(async)]
pub fn shopping_add(album: String, thing: Typed) -> R<Put> { let _saving = saving(); change(&root(), |t| add(t, &album, &thing, today())) }

#[tauri::command(async)]
pub fn shopping_set(line: usize, raw: String, thing: Typed) -> R<String> { let _saving = saving(); change(&root(), |t| set(t, line, &raw, |old| typed(&thing, old))) }

#[tauri::command(async)]
pub fn shopping_move(line: usize, raw: String, to: String, above: Option<(usize, String)>) -> R<()> {
    let _saving = saving();
    change(&root(), |t| Ok((move_to(t, line, &raw, &to, above)?, ())))
}

/// `groceries`: the thing went on that list, as these lines, and is no wish any more. Put back, it leaves the list again.
#[tauri::command(async)]
pub fn shopping_remove(line: usize, raw: String, groceries: Option<Vec<crate::wellbeing::NewGrocery>>) -> R<String> {
    let _saving = saving();
    moved_in(&onedrive(), &path(), "deleted in Life OS shopping", groceries.map(Went::Groceries), || change(&root(), |t| {
        let mut v = lines(t);
        let i = at(&v, line, &raw)?;
        v.remove(i);
        Ok((join(&v), ()))
    }))
}

/// Reads the page of a thing's link and fills in what is still empty. The network is asked before the save lock is taken.
#[tauri::command(async)]
pub fn shopping_read_link(line: usize, raw: String) -> R<String> { read_link(&root(), line, &raw) }

fn read_link(dir: &Path, line: usize, raw: &str) -> R<String> {
    let t = thing(line, raw).filter(|t| !t.link.is_empty()).ok_or("That has no link")?;
    let s = crate::shop::look(&t.link)?;
    let photo = if t.photo.is_empty() && !s.picture.is_empty() { crate::shop::keep_picture(&dir.join("shopping"), if t.unnamed { &s.name } else { &t.name }, &s.picture) } else { String::new() };
    let _saving = saving();
    let or = |old: &str, new: &str| if old.is_empty() { new.to_string() } else { old.to_string() };
    // The owner may have typed the price while the shop was asked: then it is the line that has this link.
    let now = |x: &str| { let v = lines(x); let mut all = (0..v.len()).filter(|&i| thing(i, &v[i]).is_some_and(|n| n.link == t.link)); if at(&v, line, raw).is_ok() { return (line, raw.to_string()); } match (all.next(), all.next()) { (Some(i), None) => (i, v[i].clone()), _ => (line, raw.to_string()) } };
    let done = change(dir, |x| { let (line, raw) = now(x); set(x, line, &raw, |old| Ok(Thing {
        name: if old.unnamed && !s.name.is_empty() { clean(&s.name) } else { old.name.clone() }, price: or(&old.price, &s.price), photo: or(&old.photo, &photo), ..old
    })) });
    if !photo.is_empty() && !done.as_ref().is_ok_and(|raw| thing(0, raw).is_some_and(|t| t.photo == photo)) { let _ = fs::remove_file(dir.join("shopping").join(&photo)); } // the line went, or has a picture by now
    done
}

/// What "Got it" made: how the line reads now, and the piece in the closet with its picture.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Got { pub now: String, pub piece: String, pub photo: String }

fn got(dir: &Path, line: usize, raw: &str, kind: &str, today: NaiveDate) -> R<Got> {
    let old = text(dir)?;
    let v = lines(&old);
    let i = at(&v, line, raw)?;
    let (new, now) = end(&old, i, raw, "got", today)?;
    let mut out = Got { now, ..Default::default() };
    let closet = dir.join("closet.md");
    let clothes = parts(&v).iter().any(|p| p.role == "clothes" && (p.at..p.end).contains(&i));
    // The closet first: when the list cannot be saved after it, the piece goes out again and nothing is half done.
    let was = if clothes { read(&closet)? } else { String::new() };
    if clothes {
        let t = thing(i, raw).ok_or(CHANGED)?;
        let had = dir.join("closet").join(&t.photo).exists();
        let photo = bring(dir, "shopping", "closet", &t.photo)?;
        out.piece = format!("- {}", crate::home::piece_line(&t.name, kind, "", "", &photo)?);
        if !photo.is_empty() && !(had && photo == t.photo) { out.photo = photo; }
        write_atomic(&closet, &crate::home::add_to_section(if was.trim().is_empty() { crate::home::CLOSET_START } else { &was }, "Items", &out.piece))?;
    }
    write_atomic(&dir.join(FILE), &new).inspect_err(|_| if clothes { let _ = write_atomic(&closet, &was); })?;
    Ok(out)
}

fn ungot(dir: &Path, line: usize, was: &str, g: &Got) -> R<()> {
    change(dir, |t| Ok((back(t, line, &g.now, was)?, ())))?;
    if g.piece.is_empty() { return Ok(()); }
    let closet = read(&dir.join("closet.md"))?;
    // A piece that was changed since is the owner's now, and stays.
    let Some(p) = parse_closet(&closet).items.into_iter().rfind(|p| p.raw == g.piece) else { return Ok(()) };
    let left = crate::home::remove_at(&closet, p.line, &p.raw)?;
    write_atomic(&dir.join("closet.md"), &left)?;
    let same = |a: &Path, b: &Path| fs::read(a).ok().is_some_and(|x| fs::read(b).is_ok_and(|y| x == y));
    if !g.photo.is_empty() && !g.photo.contains(['/', '\\', ':']) && !left.contains(&g.photo) && thing(0, was).is_some_and(|t| same(&dir.join("shopping").join(&t.photo), &dir.join("closet").join(&g.photo))) {
        let _ = fs::remove_file(dir.join("closet").join(&g.photo)); // the copy that "Got it" made
    }
    Ok(())
}

#[tauri::command(async)]
pub fn shopping_got(line: usize, raw: String, kind: String) -> R<Got> { let _saving = saving(); got(&root(), line, &raw, &kind, today()) }

/// Takes a "Got it" back: `was` is the line before it.
#[tauri::command(async)]
pub fn shopping_ungot(line: usize, was: String, got: Got) -> R<()> { let _saving = saving(); ungot(&root(), line, &was, &got) }

#[tauri::command(async)]
pub fn shopping_let_go(line: usize, raw: String) -> R<String> { let _saving = saving(); change(&root(), |t| end(t, line, &raw, "let", today())) }

/// Undo of a change of one line: `now` is `was` again.
#[tauri::command(async)]
pub fn shopping_back(line: usize, now: String, was: String) -> R<()> { let _saving = saving(); change(&root(), |t| Ok((back(t, line, &now, &was)?, ()))) }

#[tauri::command(async)]
pub fn shopping_album_add(name: String) -> R<String> { let _saving = saving(); change(&root(), |t| album_add(t, &name)) }

#[tauri::command(async)]
pub fn shopping_album_rename(name: String, to: String) -> R<String> { let _saving = saving(); change(&root(), |t| album_rename(t, &name, &to)) }

#[tauri::command(async)]
pub fn shopping_album_move(name: String, above: Option<String>) -> R<()> { let _saving = saving(); change(&root(), |t| Ok((album_move(t, &name, above.as_deref())?, ()))) }

/// Takes an album away. Its things go to the album `to`, or into the bin with it when that is empty.
#[tauri::command(async)]
pub fn shopping_album_remove(name: String, to: String) -> R<Away> { let _saving = saving(); album_remove(&onedrive(), &root(), &name, &to, today()) }

fn album_remove(od: &Path, dir: &Path, name: &str, to: &str, today: NaiveDate) -> R<Away> {
    if same(name, to) { return Err("Choose another album for its things".into()); }
    change(dir, |t| Ok((known(t, name), ())))?;
    let v = lines(&text(dir)?);
    let p = part(&v, name)?;
    let mut out = Away { name: p.name.clone(), to: if to.is_empty() { String::new() } else { part(&v, to)?.name }, ..Default::default() };
    let food = dir.join("groceries.md");
    let list = if p.role == "groceries" { crate::wellbeing::parse_groceries(&read(&food)?) } else { vec![] };
    let mut own = 0; // so many of `moved` are the album's own things, the groceries come after them
    if !to.is_empty() {
        out.moved = album_things(&v, name);
        own = out.moved.len();
        let day = today.format("%Y-%m-%d").to_string();
        out.moved.extend(list.iter().filter(|g| !g.done).map(|g| text_of(&Thing { name: clean(&g.text), added: day.clone(), ..Default::default() })));
        // They are in the other album before they leave this one.
        change(dir, |t| {
            let mut v = lines(t);
            for raw in &out.moved { put(&mut v, &out.to, raw, &Spot::Last)?; }
            Ok((join(&v), ()))
        })?;
    }
    // Each of the two entries in the bin takes only its own things out of the other album again.
    let went = |moved: &[String]| (!moved.is_empty()).then(|| Went::Album(Away { moved: moved.into(), ..out.clone() }));
    let (things, bought) = (went(&out.moved[..own]), went(&out.moved[own..]));
    if !list.is_empty() { out.groceries = moved_in(od, &food, "deleted in Life OS shopping", bought, || crate::wellbeing::clear_all(&food))?; }
    out.key = moved_in(od, &dir.join(FILE), "deleted in Life OS shopping", things, || change(dir, |t| Ok((album_cut(t, name), ()))))?;
    Ok(out)
}

#[tauri::command(async)]
pub fn shopping_album_back(away: Away) -> R<()> {
    let _saving = saving();
    crate::recycle::bin_restore(away.key)?; // it takes the things out of the other album too
    if !away.groceries.is_empty() { crate::recycle::bin_restore(away.groceries)?; }
    Ok(())
}

// ---- What was only said: by voice, in a line from the phone, or to Jarvis ----

/// The album whose line this is, for a hit in Search.
pub(crate) fn album_of<'a>(text: &'a str, line: &str) -> Option<&'a str> {
    let mut album = None;
    for l in text.lines() {
        if l == line && thing(0, l).is_some() { return album; }
        if let Some(h) = l.strip_prefix("## ").map(str::trim).filter(|h| !h.is_empty()) { album = Some(h); if l == line { return album; } }
    }
    None
}

pub(crate) fn file() -> PathBuf { path() }
/// A link is a thing without a name yet: the page asks its shop when it is opened.
pub(crate) fn is_link(t: &str) -> bool { !t.contains(char::is_whitespace) && (is_web(t) || t.to_lowercase().starts_with("www.")) }

/// What goes to the groceries, and what goes to which album, as (name, album). "" waits on the page for one.
#[derive(Debug, PartialEq, Default)]
pub(crate) struct Sorted { pub food: Vec<String>, pub things: Vec<(String, String)> }

/// "milk, headphones" by the words, and "a lamp to Tech" by the album it names.
pub(crate) fn sort(items: Vec<String>) -> R<Sorted> { Ok(sort_in(&load(&root())?.albums, items)) }
fn sort_in(albums: &[Album], mut items: Vec<String>) -> Sorted {
    let mut named = None;
    if let Some(last) = items.last_mut() {
        let low = last.to_ascii_lowercase();
        if let Some(i) = low.rfind(" to ") {
            let to = &low[i + 4..];
            let to = ["the ", "my "].iter().find_map(|w| to.strip_prefix(w)).unwrap_or(to);
            let to = [" album", " list"].iter().find_map(|w| to.strip_suffix(w)).unwrap_or(to);
            named = albums.iter().find(|a| same(&a.name, to)).cloned();
            if named.is_some() { last.truncate(i); }
        }
    }
    let mut out = Sorted::default();
    for name in items.into_iter().map(|i| clean(&i)).filter(|i| !i.is_empty()) {
        let to = match &named {
            Some(a) if a.role == "groceries" => place::Place::Groceries,
            Some(a) => place::Place::Album(a.name.clone()),
            None if is_link(&name) => place::Place::Album(String::new()),
            None => place::place(&name, albums),
        };
        match to { place::Place::Groceries => out.food.push(name), place::Place::Album(a) => out.things.push((name, a)) }
    }
    out
}

/// The album that Jarvis named, or the one the name fits. "" waits on the page for one.
pub(crate) fn album_for(albums: &[Album], name: &str, album: &str) -> R<String> {
    if album.is_empty() { return Ok(match place::place(name, albums) { place::Place::Album(a) => a, place::Place::Groceries => String::new() }); }
    let a = albums.iter().find(|a| same(&a.name, album)).ok_or_else(|| format!("No album called {album}. There are: {}.", albums.iter().map(|a| a.name.as_str()).collect::<Vec<_>>().join(", ")))?;
    if a.role == "groceries" { Err("Food goes to the groceries: use add_grocery.".into()) } else { Ok(a.name.clone()) }
}

/// Puts what was named into an album. False when it was on the list already.
pub(crate) fn add_named(name: &str, album: &str) -> R<bool> {
    let _saving = saving();
    let t = if is_link(name) { Typed { link: name.into(), ..Default::default() } } else { Typed { name: name.into(), ..Default::default() } };
    change(&root(), |text| add(text, album, &t, today())).map(|p| !p.again)
}

/// Saves a picture in `shopping\` and returns its name.
#[tauri::command(async)]
pub fn shopping_photo_add(name: String, data: String) -> R<String> { let _saving = saving(); crate::vision::store_photo(&root(), "shopping", &name, &data) }

/// A picture of a thing. One that came over from the closet may still be there only.
#[tauri::command(async)]
pub fn shopping_photo(file: String) -> R<String> {
    crate::vision::photo_data_in(&root(), "shopping", &file).or_else(|e| crate::vision::photo_data_in(&root(), "closet", &file).map_err(|_| e))
}

#[cfg(test)]
mod tests;
