//! The pet that follows the mouse: our own, drawn and moved by Life OS itself. No other program and no pictures on the disk.
//!
//! It lives in the background process, on a thread of its own (window.rs). `life.rs` moves it, `body.rs` is its shape and its coats, `draw.rs`
//! paints that with the processor alone, `follow.rs` goes after the mouse. The page and all other parts talk to it by one small message,
//! so a change is there with the next picture. While he dictates it plays on the pill
//! (perch.rs), and a second one pulls a string while the volume changes (second.rs, rope.rs). To let it react to something: `pet::react("love")` here, or `pet_do` from a page.
//! During a focus session it walks along the bottom of the screen, and senses.rs tells it of keys, music and the battery.
//! A new reaction is one line in `ASKS`, a new animal one line in `COATS`, a new collar one in `COLLARS`. picture.rs makes the pictures of its page, film.rs the films (ahead, with scripts/cat).

pub mod body;
pub mod draw;
#[cfg(test)]
mod film;
pub mod follow;
pub mod life;
pub mod perch;
pub mod picture;
pub mod pointer;
pub mod prints;
pub mod props;
pub mod rope;
pub mod second;
pub mod senses;
pub mod toys;
pub mod wear;
pub mod window;

use crate::apps::PRETEND;
use body::{COATS, COLLARS, Looks};
use life::{Act, DAY, HAND, Likes, MOVES, PACES};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::{Condvar, LazyLock, Mutex, atomic::Ordering::Relaxed};
use std::time::Duration;
use wear::{BUILDS, DYES, EYES, FURS, OWN, Own, PATTERNS, WEARS};
use window::{SOLID, Want};

/// What other parts can ask of it, by name.
pub const ASKS: &[(&str, Act)] = &[("love", Act::Purr), ("stretch", Act::Stretch), ("dizzy", Act::Dizzy), ("clap", Act::TapBoth), ("joy", Act::Joy), ("yawn", Act::Yawn), ("post", Act::Post)];
const SIZES: &[u32] = &[55, 132, 168, 330];
/// Until version 22 these were the sizes and the steps of see-through. A saved one keeps its name: Big stays Big, and is what Huge was.
const SIZES_22: [u32; 4] = [80, 100, 130, 165];
const SOLID_22: [u32; 4] = [100, 80, 60, 40];
/// A saved number, as the place in the list of today.
fn place(v: &Value, now: &[u32], before: &[u32]) -> Option<usize> { let n = v.as_u64()? as u32; now.iter().position(|x| *x == n).or_else(|| before.iter().position(|x| *x == n)) }

fn saved() -> Want {
    let s = crate::settings::read();
    let at = |key: &str, mut ids: &mut dyn Iterator<Item = &'static str>| Iterator::position(&mut ids, |id| s[key] == id).unwrap_or(0);
    Want {
        on: s["pet_on"] == true, daily: s["pet_daily"] == true, size: SIZES[place(&s["pet_size"], SIZES, &SIZES_22).unwrap_or(1)], arrow: s["pet_ball"] == false, stays: s["pet_games"] == false,
        solid: place(&s["pet_solid"], &SOLID, &SOLID_22).unwrap_or(0),
        looks: Looks { who: at("pet", &mut animals()), collar: at("pet_collar", &mut COLLARS.iter().map(|c| c.0)), wear: worn(&s["pet_wear"]), dye: DYES.iter().position(|d| s["pet_dye"] == d.0).unwrap_or(0) as u8, own: own(&s["pet_own"], Own::default()).unwrap_or_default() },
        likes: Likes { off: bits(&s["pet_off"], moves()), toys: bits(&s["pet_off"], playthings()), pace: PACES.iter().position(|p| s["pet_pace"] == p.0).unwrap_or(1) },
    }
}
/// All that can be picked: the drawn ones, and last the one he makes.
fn animals() -> impl Iterator<Item = &'static str> { COATS.iter().map(|c| c.id).chain([OWN]) }
/// The one of this day: another one each day, all of them in twelve days.
pub fn today() -> usize {
    use chrono::Datelike;
    of_day(chrono::Local::now().num_days_from_ce())
}
/// The same for its clothes.
pub fn worn_today() -> u8 {
    use chrono::Datelike;
    let now = chrono::Local::now();
    wear::of_day(now.num_days_from_ce(), now.month())
}
fn of_day(day: i32) -> usize { (day.rem_euclid(COATS.len() as i32) as usize * 7 + 3) % COATS.len() }

/// The five lists of the one he makes, and the name of each in the settings.
fn lists() -> [(&'static str, Vec<&'static str>); 5] {
    let of = |all: &[(&'static str, &'static str, u32)]| all.iter().map(|x| x.0).collect::<Vec<_>>();
    [("build", BUILDS.iter().map(|b| b.0).collect()), ("pattern", PATTERNS.iter().map(|p| p.0).collect()), ("main", of(&FURS)), ("more", of(&FURS)), ("eye", of(&EYES))]
}
/// The one he makes, from names. What is not said stays as it was. None: a name that does not exist.
fn own(v: &Value, was: Own) -> Option<Own> {
    let mut to = [was.build, was.pattern, was.main, was.more, was.eye];
    let Some(o) = v.as_object() else { return Some(was) };
    for (key, v) in o { let i = lists().iter().position(|l| l.0 == key)?; to[i] = lists()[i].1.iter().position(|n| v == n)? as u8; }
    Some(Own { build: to[0], pattern: to[1], main: to[2], more: to[3], eye: to[4] })
}
fn named(o: Own) -> Value { Value::Object(lists().iter().zip([o.build, o.pattern, o.main, o.more, o.eye]).map(|((key, all), i)| (key.to_string(), json!(all[i as usize]))).collect()) }

/// What it wears. Version 20 could save more than one: then it is the first of them.
fn worn(v: &Value) -> u8 { WEARS.iter().position(|w| *v == w.0 || v.as_array().is_some_and(|a| a.iter().any(|n| *n == w.0))).unwrap_or(0) as u8 }

fn moves() -> impl Iterator<Item = &'static str> { MOVES.iter().map(|m| m.0) }
fn playthings() -> impl Iterator<Item = &'static str> { toys::NAMES.iter().map(|t| t.0) }
/// Which of these names stand in the list, a bit for each.
fn bits(off: &Value, names: impl Iterator<Item = &'static str>) -> u32 { names.enumerate().filter(|(_, n)| off.as_array().is_some_and(|a| a.iter().any(|v| v == n))).map(|(i, _)| 1 << i).sum() }
/// The names of what is switched off, moves and toys in one list: that is `pet_off` in the settings.
fn off(l: Likes) -> Vec<&'static str> { moves().enumerate().filter(|(i, _)| l.off >> i & 1 == 1).chain(playthings().enumerate().filter(|(i, _)| l.toys >> i & 1 == 1)).map(|(_, n)| n).collect() }
fn told(w: Want) -> Value {
    let list = |all: &mut dyn Iterator<Item = (&'static str, &'static str)>| all.map(|(id, name)| json!({ "value": id, "label": name })).collect::<Vec<_>>();
    let colours = |all: &[(&str, &str, u32)]| all.iter().map(|c| json!({ "value": c.0, "label": c.1, "colour": format!("#{:06x}", c.2) })).collect::<Vec<_>>();
    let l = w.looks;
    json!({
        "on": w.on, "who": animals().nth(l.who), "size": w.size, "collar": COLLARS[l.collar].0, "pace": PACES[w.likes.pace].0, "ball": !w.arrow, "games": !w.stays, "off": off(w.likes),
        "daily": w.daily, "today": COATS[today()].id, "solid": SOLID[w.solid], "wear": WEARS[l.wear as usize].0, "dye": DYES[l.dye as usize].0, "own": named(l.own),
        "sizes": SIZES, "all": list(&mut COATS.iter().map(|c| (c.id, c.name)).chain([(OWN, "My own")])), "paces": list(&mut PACES.iter().map(|p| (p.0, p.1))), "toys": list(&mut toys::NAMES.iter().copied()),
        "wears": WEARS.iter().map(|c| json!({ "value": c.0, "label": c.1, "dyes": c.2 })).collect::<Vec<_>>(), "solids": SOLID,
        "dyes": DYES.iter().enumerate().map(|(i, c)| json!({ "value": c.0, "label": c.1, "colour": (i > 0).then(|| format!("#{:06x}", c.2)) })).collect::<Vec<_>>(),
        "builds": list(&mut BUILDS.iter().map(|b| (b.0, b.1))), "patterns": list(&mut PATTERNS.iter().map(|p| (p.0, p.1))), "furs": colours(&FURS), "eyes": colours(&EYES),
        "collars": COLLARS.iter().map(|c| json!({ "value": c.0, "label": c.1, "colour": c.2.flatten().map(|n| format!("#{n:06x}")) })).collect::<Vec<_>>(),
        "moves": MOVES.iter().enumerate().map(|(i, m)| json!({ "value": m.0, "label": m.1, "when": m.2, "part": if i < DAY { "pill" } else if i < HAND { "day" } else { "mouse" } })).collect::<Vec<_>>(),
    })
}
/// The value of a setting, checked: settings.rs asks.
pub(crate) fn valid(key: &str, v: &Value) -> bool {
    match key { "pet" => animals().any(|id| *v == id), "pet_size" => v.as_u64().is_some_and(|n| SIZES.contains(&(n as u32))), "pet_solid" => SOLID.iter().any(|n| *v == *n),
        "pet_wear" => WEARS.iter().any(|w| *v == w.0), "pet_dye" => DYES.iter().any(|d| *v == d.0), "pet_own" => v.is_object() && own(v, Own::default()).is_some(),
        "pet_collar" => COLLARS.iter().any(|c| *v == c.0), "pet_pace" => PACES.iter().any(|p| *v == p.0),
        "pet_off" => v.as_array().is_some_and(|a| a.iter().all(|n| moves().chain(playthings()).any(|m| *n == m))), _ => v.is_boolean() }
}

/// A test window never touches his pointer: this one stands in for the pet.
static MADE_UP: LazyLock<Mutex<Want>> = LazyLock::new(Mutex::default);

#[tauri::command(async)]
pub fn pet_state() -> Value { told(if PRETEND.load(Relaxed) { *MADE_UP.lock().unwrap_or_else(|e| e.into_inner()) } else { saved() }) }

#[derive(Deserialize, Default)]
pub struct Change { on: Option<bool>, who: Option<String>, size: Option<u32>, collar: Option<String>, pace: Option<String>, /// Its own round pointer, or the one of Windows.
    ball: Option<bool>, off: Option<Vec<String>>, daily: Option<bool>, solid: Option<u32>, wear: Option<String>, dye: Option<String>, /// It goes away while a game or a film is in front.
    games: Option<bool>, /// Only the parts that change.
    own: Option<Value> }
impl Change {
    fn to(&self, mut w: Want) -> Result<Want, String> {
        if let Some(id) = &self.who { w.looks.who = animals().position(|a| a == id).ok_or("There is no such animal.")?; }
        if let Some(n) = self.size { w.size = Some(n).filter(|n| SIZES.contains(n)).ok_or("There is no such size.")?; }
        if let Some(id) = &self.collar { w.looks.collar = COLLARS.iter().position(|c| c.0 == id).ok_or("There is no such collar.")?; }
        if let Some(id) = &self.pace { w.likes.pace = PACES.iter().position(|p| p.0 == id).ok_or("There is no such pace.")?; }
        if let Some(b) = self.ball { w.arrow = !b; }
        if let Some(l) = &self.off {
            let l = json!(l);
            if !valid("pet_off", &l) { return Err("There is no such move.".into()); }
            (w.likes.off, w.likes.toys) = (bits(&l, moves()), bits(&l, playthings()));
        }
        if let Some(n) = self.solid { w.solid = SOLID.iter().position(|s| *s == n).ok_or("There is no such step.")?; }
        if let Some(id) = &self.wear { w.looks.wear = WEARS.iter().position(|x| x.0 == id).ok_or("There are no such clothes.")? as u8; }
        if let Some(id) = &self.dye { w.looks.dye = DYES.iter().position(|x| x.0 == id).ok_or("There is no such colour.")? as u8; }
        if let Some(b) = self.games { w.stays = !b; }
        if let Some(o) = &self.own { w.looks.own = own(o, w.looks.own).ok_or("There is no such colour.")?; }
        w.daily = self.daily.unwrap_or(w.daily);
        w.on = self.on.unwrap_or(w.on);
        Ok(w)
    }
}

/// It is told first and saved after, so he sees it at once.
#[tauri::command(async)]
pub fn pet_set(change: Change) -> Result<Value, String> {
    if PRETEND.load(Relaxed) {
        let mut m = MADE_UP.lock().unwrap_or_else(|e| e.into_inner());
        *m = change.to(*m)?;
        return Ok(told(*m));
    }
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let w = change.to(saved())?;
    if !window::want(w) && w.on { return Err("The background part of Life OS does not run. Start Life OS again.".into()); }
    // What it says about itself is what is saved.
    let now = told(w);
    for (key, name, is) in [("pet_on", "on", change.on.is_some()), ("pet", "who", change.who.is_some()), ("pet_size", "size", change.size.is_some()), ("pet_collar", "collar", change.collar.is_some()), ("pet_pace", "pace", change.pace.is_some()), ("pet_ball", "ball", change.ball.is_some()),
        ("pet_off", "off", change.off.is_some()), ("pet_daily", "daily", change.daily.is_some()), ("pet_solid", "solid", change.solid.is_some()), ("pet_wear", "wear", change.wear.is_some()), ("pet_dye", "dye", change.dye.is_some()), ("pet_games", "games", change.games.is_some()), ("pet_own", "own", change.own.is_some())] {
        if is { crate::settings::put(key, now[name].clone())?; }
    }
    Ok(now)
}

fn address(png: &[u8]) -> String { use base64::Engine; format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png)) }

/// One picture of an animal with its clothes. `look`: named as in `pet_set`. `side`: how wide, in pixels. The films of its page are made ahead (film.rs).
#[tauri::command(async)]
pub fn pet_still(look: Change, side: usize) -> Result<String, String> {
    let side = side.clamp(60, 520);
    Ok(address(&picture::png(&[&picture::still(&look.to(Want::default())?.dressed().coat(), side)], side, side, 1)))
}

/// All of them in one picture, 4 in a row, drawn by the same code that moves them.
#[tauri::command(async)]
pub fn pet_faces() -> String {
    static MADE: LazyLock<String> = LazyLock::new(|| { let (px, w, h) = window::faces(168); address(&picture::png(&[&px], w, h, 1)) });
    MADE.clone()
}

/// Another part of the app is glad about something.
#[tauri::command]
pub fn pet_do(act: String) { react(&act); }
pub fn react(act: &str) { if !PRETEND.load(Relaxed) && let Some(a) = ASKS.iter().find(|a| a.0 == act) { window::ask(a.1); } }

// ---- It makes room ----

const SCENE: &str = "Local\\LifeOSDesktop.Scene\0"; // there while a slow scene plays in the window

/// The window says when a slow scene plays. The mark goes with its process, also after a crash.
#[tauri::command]
pub fn pet_scene(on: bool) {
    static HELD: Mutex<Option<usize>> = Mutex::new(None);
    let mut held = HELD.lock().unwrap_or_else(|e| e.into_inner());
    if on && held.is_none() { *held = crate::foryou::event(SCENE, true).map(|h| h as usize); }
    if !on && let Some(h) = held.take() { unsafe { windows_sys::Win32::Foundation::CloseHandle(h as _); } }
}

/// A game is in front, or a film or a talk fills the screen. Not Life OS itself in full screen, unless it plays a video. The lists are read again only when another window comes to the front.
fn game(last: &mut (String, bool, bool)) -> bool {
    use crate::apps::{find, installed, mine, read as computer};
    let (exe, full) = (crate::pc::files::front_exe(), crate::dictation::paste::fullscreen());
    if last.0 != exe || last.1 != full {
        let is = !exe.is_empty() && find::playing(&exe, &installed::rows(Duration::from_secs(6 * 3600)), &mine::read(), &computer::game_bar(), full).is_some();
        *last = (exe, full, is);
    }
    last.2 || full && (!ours(&last.0) || crate::foryou::playing())
}

/// Life OS itself, also a test copy in another folder.
fn ours(exe: &str) -> bool { std::env::current_exe().is_ok_and(|me| me.file_name().is_some_and(|n| n.eq_ignore_ascii_case(exe.rsplit(['\\', '/']).next().unwrap_or_default()))) }

/// It goes only when two looks in a row say so, half a second apart, and is back with the first that does not. True in the second place: look again soon.
fn room(now: bool, before: bool, away: bool) -> (bool, bool) { (now && (before || away), now && !before && !away) }

static NEWS: (Mutex<bool>, Condvar) = (Mutex::new(false), Condvar::new());
/// Another window came to the front: the look is due now.
pub(crate) fn look_now() { *NEWS.0.lock().unwrap_or_else(|e| e.into_inner()) = true; NEWS.1.notify_all(); }
fn wait(ms: u64) {
    let g = NEWS.0.lock().unwrap_or_else(|e| e.into_inner());
    if let Ok((mut g, _)) = NEWS.1.wait_timeout_while(g, Duration::from_millis(ms), |new| !*new) { *g = false; }
}

/// The background process: the pet as it was, and a look if it has to make room, when another window comes to the front and every two seconds.
pub fn start() {
    std::thread::spawn(|| {
        // A fault in here must never leave him with a pointer that is not his, and it comes back by itself.
        for _ in 0..5 {
            if std::panic::catch_unwind(|| window::run(saved(), None)).is_ok() { break; }
            window::give_back();
            std::thread::sleep(Duration::from_secs(3));
        }
    });
    std::thread::spawn(|| {
        let (mut last, mut was) = ((String::new(), false, false), 9);
        let (mut before, mut away, mut soon) = (false, false, false);
        let (mut day, mut looked) = (senses::Day::default(), std::time::Instant::now());
        loop {
            if soon { std::thread::sleep(Duration::from_millis(500)); } else { wait(2000); }
            let w = saved();
            let since = std::mem::replace(&mut looked, std::time::Instant::now()).elapsed();
            if !w.on { (was, before, away, soon) = (9, false, false, false); senses::MUSIC.store(false, Relaxed); continue; }
            // Nobody asks who plays while it is away, or while it does not dance.
            senses::MUSIC.store(!away && w.likes.does(Act::Dance) && crate::music::now::song(), Relaxed);
            if day.sits(since.as_secs_f32(), crate::apps::win::idle().as_secs_f32()).is_some() { window::ask(Act::Yawn); }
            let (cable, full) = senses::battery();
            let (tired, news) = day.power(cable, full);
            if news.is_some() { window::ask(Act::Joy); }
            // The scene stays open under another window: then he is not looking at it.
            let game = game(&mut last);
            let scene = !game && ours(&last.0) && crate::foryou::there(SCENE);
            let hides = game && !w.stays || scene;
            (away, soon) = room(hides, before, away);
            before = hides;
            let now = u32::from(away) | u32::from(cable) << 1 | u32::from(tired) << 2 | u32::from(away && scene) << 3;
            if now != was && window::rest(now) { was = now; }
        }
    });
}

/// `--pet-time`, and `small`, `big` or `huge` behind it: draws each animal for two seconds on the screen, and prints what it cost. The pointer stays as it is.
pub fn time() {
    let Some(size) = sized(std::env::args().nth(2).as_deref()) else { println!("small, normal, big or huge"); return };
    println!("size {size}");
    for (who, c) in COATS.iter().enumerate() {
        let Some(t) = window::run(Want { on: true, size, looks: Looks { who, ..Looks::default() }, ..Want::default() }, Some(120)) else { println!("no window"); return };
        let n = t.pictures as f64;
        println!("{:<10} {:.2} ms to draw, {:.2} ms to show, slowest {:.2} ms", c.name, t.draw * 1000.0 / n, t.show * 1000.0 / n, t.worst * 1000.0);
    }
}

/// The size with this name. No name: Normal.
fn sized(name: Option<&str>) -> Option<u32> { ["small", "normal", "big", "huge"].iter().position(|n| *n == name.unwrap_or("normal")).map(|n| SIZES[n]) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_animals_and_sizes_that_exist() {
        let w = Want::default();
        assert_eq!(Change { on: Some(true), who: Some("fox".into()), size: Some(168), ..Change::default() }.to(w).unwrap(), Want { on: true, looks: Looks { who: 7, ..w.looks }, size: 168, ..w });
        // What version 22 saved keeps its name.
        assert_eq!([json!(80), json!(130), json!(330), json!(99), Value::Null].map(|v| place(&v, SIZES, &SIZES_22)), [Some(0), Some(2), Some(3), None, None]);
        assert_eq!([None, Some("small"), Some("huge"), Some("tiny")].map(sized), [Some(132), Some(55), Some(330), None]);
        assert_eq!([json!(60), json!(80), json!(40)].map(|v| place(&v, &SOLID, &SOLID_22)), [Some(2), Some(1), Some(3)]);
        assert!(Change { who: Some("nobody".into()), ..Change::default() }.to(w).is_err() && Change { size: Some(5000), ..Change::default() }.to(w).is_err());
        assert!(valid("pet", &json!("coal")) && !valid("pet", &json!("")) && !valid("pet_size", &json!(99)) && valid("pet_on", &json!(true)));
        assert!(valid("pet_off", &json!(["roll", "yarn"])) && !valid("pet_off", &json!(["meow"])) && valid("pet_collar", &json!("none")) && !valid("pet_pace", &json!("wild")));
        let c = Change { collar: Some("red".into()), pace: Some("calm".into()), ball: Some(false), off: Some(vec!["yarn".into(), "sleep".into()]), ..Change::default() }.to(w).unwrap();
        let t = told(c);
        assert_eq!((&t["collar"], &t["pace"], &t["ball"], &t["off"]), (&json!("red"), &json!("calm"), &json!(false), &json!(["sleep", "yarn"])));
        assert!(!c.likes.does(Act::Sleep) && c.likes.does(Act::Play) && Change { off: Some(vec!["meow".into()]), ..Change::default() }.to(w).is_err());
    }

    #[test]
    fn he_dresses_it_and_makes_his_own() {
        let w = Want::default();
        let c = Change { who: Some("own".into()), wear: Some("cape".into()), solid: Some(78), dye: Some("blue".into()), games: Some(false), daily: Some(true), own: Some(json!({ "build": "bunny", "main": "mint" })), ..Change::default() }.to(w).unwrap();
        let t = told(c);
        assert_eq!((&t["who"], &t["wear"], &t["solid"], &t["daily"]), (&json!("own"), &json!("cape"), &json!(78), &json!(true)));
        assert!(c.stays && t["games"] == false && t["dye"] == "blue" && c.looks.coat().dye == 5);
        assert_eq!(t["own"], json!({ "build": "bunny", "pattern": "socks", "main": "mint", "more": "white", "eye": "violet" }), "the rest stays");
        // What it says of itself is what the settings take.
        for (key, name) in [("pet", "who"), ("pet_wear", "wear"), ("pet_solid", "solid"), ("pet_daily", "daily"), ("pet_own", "own"), ("pet_off", "off"), ("pet_dye", "dye"), ("pet_games", "games")] { assert!(valid(key, &t[name]), "{key}"); }
        assert!(!valid("pet_own", &json!({ "main": "plaid" })) && !valid("pet_own", &json!({ "legs": "mint" })) && !valid("pet_wear", &json!("armour")) && !valid("pet_dye", &json!("plaid")) && !valid("pet_solid", &json!(5)));
        assert_eq!([json!(["santa", "bow"]), json!([]), json!("cape"), Value::Null].map(|v| worn(&v)), [1, 0, 3, 0], "what version 20 saved");
        assert!(Change { own: Some(json!({ "eye": "plaid" })), ..Change::default() }.to(w).is_err());
        assert!((0..12).map(of_day).collect::<std::collections::HashSet<_>>().len() == 12 && of_day(5) != of_day(6));
        let worn = |month: u32| (0..42).map(|d| wear::of_day(d, month)).collect::<std::collections::HashSet<_>>();
        assert!(worn(6).len() == 14 && !worn(6).contains(&2) && worn(12).contains(&2) && worn(6).iter().all(|w| (1..wear::DAILY).contains(w)), "each piece has its day, the Santa hat only in December");
    }

    #[test]
    fn alt_tab_never_sends_it_away() {
        let me = std::env::current_exe().unwrap();
        assert!(ours(&me.to_string_lossy()) && ours(&format!(r"C:\test\{}", me.file_name().unwrap().to_string_lossy())) && !ours("") && !ours(r"C:\Windows\explorer.exe"));
        // One look at a full screen is not enough, two are. One without brings it back.
        assert_eq!((room(true, false, false), room(true, true, false), room(true, true, true), room(false, true, true)), ((false, true), (true, false), (true, false), (false, false)));
    }

    #[test]
    fn the_sheet_shows_all_of_them_and_each_is_another() {
        let side = 60;
        let (px, w, h) = window::faces(side);
        assert_eq!((w, h), (240, 180));
        let one = |n: usize| -> Vec<u8> { (0..side).flat_map(|y| px[((n / 4 * side + y) * w + n % 4 * side) * 4..][..side * 4].to_vec()).collect() };
        for n in 0..12 { let solid = one(n).chunks(4).filter(|p| p[3] == 255).count(); assert!(solid > 600, "{} is empty: {solid}", COATS[n].name); assert!((0..n).all(|m| one(m) != one(n))); }
        assert!(picture::png(&[&px], w, h, 1).starts_with(b"\x89PNG"));
    }
}
