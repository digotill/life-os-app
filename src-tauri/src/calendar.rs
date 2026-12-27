//! The calendar. It lives in Life OS's own files (calendar/own.rs, format in calendar/book.rs). It comes out of Google once, when
//! he presses the button (calendar/copy.rs); until that copy is made and compared, calendar/google.rs answers as it always did.
//! An event keeps the clock time and the zone it was made in (calendar/zones.rs), and repeats by its rule (calendar/rule.rs).

use serde::{Deserialize, Serialize};

mod book;
mod copy;
mod google;
mod made_up;
mod own;
mod rule;
mod zones;

type R<T> = Result<T, String>;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Calendar {
    id: String,
    name: String,
    color: String,
    primary: bool,
    writable: bool,
    /// Another person owns it at Google. After the copy nothing of theirs comes any more, so the page names it before.
    #[serde(default)]
    shared: bool,
}

/// Start and end are RFC 3339 for timed events, `YYYY-MM-DD` (end exclusive) for all-day ones.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Event {
    pub(crate) id: String,
    calendar_id: String,
    title: String,
    start: String,
    end: String,
    all_day: bool,
    /// Not shown any more. It stays with the event.
    location: String,
    /// The same for every day of one repeating event, empty otherwise.
    recurring_id: String,
    /// He answered No to the invitation.
    #[serde(default)]
    declined: bool,
    /// It can hold HTML from Google; the pages show it as text.
    #[serde(default)]
    note: String,
    /// The zone its clock time is said in, as "Europe/London". Empty for a whole day.
    #[serde(default)]
    zone: String,
}

/// What the event card can say beside the title and the times. Every part may be missing.
#[derive(Deserialize, Default, Clone, Debug)]
pub struct More {
    /// The note as it should be. None: it did not change.
    note: Option<String>,
    /// The note as the page had it. What came into the file since stays under his words.
    note_was: Option<String>,
    /// "day", "week", "month" or "year": the event starts to repeat.
    repeat: Option<String>,
    /// The last day of the repeat, `YYYY-MM-DD`. None or empty: no end.
    until: Option<String>,
    /// The time zone of the window, as "Europe/London", for a new event.
    zone: Option<String>,
}

/// Seconds since 1970 of an RFC 3339 time or an all-day date (local midnight).
fn secs(t: &str) -> Option<i64> {
    chrono::DateTime::parse_from_rfc3339(t).map(|d| d.timestamp()).ok().or_else(|| {
        let d = chrono::NaiveDate::parse_from_str(t, "%Y-%m-%d").ok()?;
        Some(d.and_time(chrono::NaiveTime::MIN).and_local_timezone(chrono::Local).earliest()?.timestamp())
    })
}

/// Every change to Google holds this until it is done, so none falls between the last look of the copy and its end. None: the
/// calendar is in Life OS now, also when it moved while this waited.
fn at_google() -> R<Option<crate::notes::Saving>> {
    if own::on() { return Ok(None); }
    let held = copy::hold(60_000).ok_or("Your calendar moves into Life OS right now. Try again in a minute.")?;
    Ok((!own::on()).then_some(held))
}

// ---- Commands ----

#[tauri::command(async)]
pub fn calendar_list() -> R<Vec<Calendar>> { if own::on() { own::list() } else { google::list() } }

/// When the calendar on screen was last read from Google: 0 when it is live, else seconds since 1970 of the saved copy (offline).
#[tauri::command]
pub fn calendar_cached_at() -> u64 { google::cached_at() }

/// The saved copy, with no network, so a view can paint before Google answers. Nothing is slow about his own files.
#[tauri::command(async)]
pub fn calendar_saved(from: String, to: String) -> Option<(Vec<Calendar>, Vec<Event>)> { if own::on() { None } else { google::saved(&from, &to) } }

#[tauri::command(async)]
pub fn calendar_events(calendars: Vec<String>, from: String, to: String) -> R<Vec<Event>> {
    if own::on() { own::events(&calendars, &from, &to) } else { google::events(&calendars, &from, &to) }
}

#[tauri::command(async)]
#[allow(clippy::too_many_arguments)]
pub fn calendar_create(calendar_id: String, title: String, start: String, end: String, all_day: bool, location: String, more: Option<More>) -> R<Event> {
    match at_google()? { None => own::create(&calendar_id, &title, &start, &end, all_day, &location, more.as_ref()), Some(_held) => google::create(calendar_id, title, start, end, all_day, location, more) }
}

/// Changes only what is given. `all_day` says how to read `start` and `end`. `move_to` moves the event to another calendar.
/// `later`: a day of a repeat takes all days after it along.
#[tauri::command(async)]
#[allow(clippy::too_many_arguments)]
pub fn calendar_update(calendar_id: String, id: String, title: Option<String>, start: Option<String>, end: Option<String>, all_day: Option<bool>, location: Option<String>, move_to: Option<String>, more: Option<More>, later: Option<bool>) -> R<Event> {
    if let Some(_held) = at_google()? { return google::update(calendar_id, id, title, start, end, all_day, location, move_to, more); }
    own::update(&calendar_id, &id, own::Wish { title, start, end, all_day: all_day.unwrap_or(false), place: location, move_to, later: later.unwrap_or(false), more })
}

/// The rule of a repeating event, as "FREQ=WEEKLY". `id` is its `recurring_id`.
#[tauri::command(async)]
pub fn calendar_repeat(calendar_id: String, id: String) -> R<String> { if own::on() { own::rule(&calendar_id, &id) } else { google::repeat(calendar_id, id) } }

/// Gives a repeating event another last day, or none. Its rule stays the same otherwise, and so do the days that were left out by hand.
#[tauri::command(async)]
pub fn calendar_repeat_end(calendar_id: String, id: String, until: String) -> R<()> { match at_google()? { None => own::end(&calendar_id, &id, &until), Some(_held) => google::repeat_end(calendar_id, id, until) } }

/// Returns the key of the bin for Undo, "" for one day of a repeat: `calendar_undelete` brings that one back.
#[tauri::command(async)]
pub fn calendar_delete(calendar_id: String, id: String, later: Option<bool>) -> R<String> {
    match at_google()? { None => own::delete(&calendar_id, &id, later.unwrap_or(false)), Some(_held) => google::delete(calendar_id, id).map(|()| String::new()) }
}

/// Only while the events are at Google: takes an event out of every list while its Undo bar stands.
#[tauri::command(async)]
pub fn calendar_delete_later(calendar_id: String, id: String) -> R<()> { match at_google()? { None => Err(MOVED.into()), Some(_held) => google::delete_later(calendar_id, id) } }

#[tauri::command(async)]
pub fn calendar_undelete(calendar_id: String, id: String) -> R<()> { match at_google()? { None => own::undelete(&calendar_id, &id), Some(_held) => google::undelete(calendar_id, id) } }

/// The times a repeating event rests, as first and last day.
#[tauri::command(async)]
pub fn calendar_pauses(calendar_id: String, id: String) -> R<Vec<(String, String)>> { if own::on() { own::pauses(&calendar_id, &id) } else { Ok(vec![]) } }
#[tauri::command(async)]
pub fn calendar_pause(calendar_id: String, id: String, from: String, to: String) -> R<()> { if own::on() { own::pause(&calendar_id, &id, &from, &to) } else { Err(NOT_YET.into()) } }
#[tauri::command(async)]
pub fn calendar_pause_off(calendar_id: String, id: String, from: String, to: String) -> R<()> { if own::on() { own::pause_off(&calendar_id, &id, &from, &to) } else { Err(NOT_YET.into()) } }

/// The days of a repeat, from today on, that were taken out one by one: the day, and the id that `calendar_undelete` brings back.
/// Google does not say which those are.
#[tauri::command(async)]
pub fn calendar_left_out(calendar_id: String, id: String) -> R<Vec<(String, String)>> { if own::on() { own::left_out(&calendar_id, &id) } else { Ok(vec![]) } }

#[tauri::command(async)]
pub fn calendar_add(name: String, color: String) -> R<Calendar> { if own::on() { own::add(&name, &color) } else { Err(NOT_YET.into()) } }
#[tauri::command(async)]
pub fn calendar_rename(id: String, name: String) -> R<()> { if own::on() { own::rename(&id, &name) } else { Err(NOT_YET.into()) } }

const MOVED: &str = "The calendar moved into Life OS. Open the page again.";
const NOT_YET: &str = "Your events are not in Life OS yet";

/// Where the events are: `own` once they are in Life OS. `empty`: he never had a calendar, so he may start with an empty one.
/// `twice`: what OneDrive kept twice. The rest is how the last copy on this computer went.
#[derive(Serialize)]
pub struct Home { own: bool, empty: bool, twice: Vec<String>, #[serde(flatten)] tried: copy::Tried }
#[tauri::command(async)]
pub fn calendar_home() -> Home {
    let own = own::on();
    // A file that cannot be read says so where the events are read.
    let twice = if own { own::books().map(|all| own::twice(&all)).unwrap_or_default() } else { vec![] };
    Home { own, empty: !own && own::may_be_empty().is_ok(), twice, tried: copy::tried() }
}

/// Brings the calendar out of Google. Only this button does it, never the app by itself.
#[tauri::command(async)]
pub fn calendar_copy() -> R<()> { copy::press() }

/// He starts with an empty calendar. Only for one who never had events here or at Google.
#[tauri::command(async)]
pub fn calendar_start_empty() -> R<()> { own::start_empty() }

#[tauri::command(async)]
pub fn calendar_sign_in() -> R<()> {
    if own::on() { Ok(()) } else { google::sign_in() }
}

// ---- For the other parts of Life OS ----

/// For the reminders: id, title and start of the events with a time.
pub(crate) fn timed(from: &str, to: &str) -> R<Vec<(String, String, String)>> {
    Ok(going(from, to)?.into_iter().filter(|e| !e.all_day).map(|e| (e.id, e.title, e.start)).collect())
}
/// True once the events are in his own files: those can be read as often as one likes.
pub(crate) fn near() -> bool { own::on() }

/// What Claude may know of an event (jarvis_more.rs). Its place, note, guests and calendar have no field here, so they stay.
#[derive(Clone, Debug)]
pub(crate) struct Slot { pub title: String, pub start: String, pub end: String, pub all_day: bool }

pub(crate) fn slots(from: &str, to: &str) -> R<Vec<Slot>> {
    Ok(going(from, to)?.into_iter().map(|e| Slot { title: e.title, start: e.start, end: e.end, all_day: e.all_day }).collect())
}

/// The events that he did not decline, from the calendars that are on.
fn going(from: &str, to: &str) -> R<Vec<Event>> {
    let off = crate::settings::read()["calendars_hidden"].as_array().cloned().unwrap_or_default();
    let all = if own::on() { own::list()? } else { google::list_now()? };
    let on: Vec<String> = all.into_iter().filter(|c| c.primary || !off.iter().any(|o| o == &c.id)).map(|c| c.id).collect();
    let events = if own::on() { own::events(&on, from, to)? } else { google::events_now(&on, from, to)? };
    Ok(events.into_iter().filter(|e| !e.declined).collect())
}

/// A pause said in words, for Jarvis: (calendar, id, name) of each repeat that rests now.
pub(crate) fn pause_named(words: &str, from: &str, to: &str) -> R<Vec<(String, String, String)>> { if own::on() { own::pause_named(words, from, to) } else { Err(NOT_YET.into()) } }

/// A test window has the calendar in its files, from a made-up Google, before its first page. With `google` in
/// LIFEOS_CALENDAR_MOCK it waits for the button, as the real one does.
pub fn start_test() { if made_up::on() && std::env::var("LIFEOS_CALENDAR_MOCK").as_deref() != Ok("google") && let Err(e) = copy::now() { crate::dictation::log(&format!("the made-up calendar did not copy: {e}")); } }

/// Called once by the background process: until the calendar is in Life OS it deletes at Google what a closed window left behind.
/// It never makes the copy.
pub fn start() {
    let _ = std::thread::Builder::new().name("calendar".into()).spawn(|| {
        while !own::on() {
            if let Ok(Some(_held)) = at_google() { google::late(); }
            std::thread::sleep(std::time::Duration::from_secs(60));
        }
        google::forget_copy(); // his other computer may have saved one more
    });
}

/// Windows DPAPI: only this Windows user on this machine can open the result.
pub(crate) fn dpapi(data: &[u8], seal: bool) -> R<Vec<u8>> {
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB};
    let input = CRYPT_INTEGER_BLOB { cbData: data.len() as u32, pbData: data.as_ptr() as *mut u8 };
    let mut out = CRYPT_INTEGER_BLOB { cbData: 0, pbData: null_mut() };
    let ok = unsafe {
        if seal {
            CryptProtectData(&input, null(), null(), null(), null(), CRYPTPROTECT_UI_FORBIDDEN, &mut out)
        } else {
            CryptUnprotectData(&input, null_mut(), null(), null(), null(), CRYPTPROTECT_UI_FORBIDDEN, &mut out)
        }
    };
    if ok == 0 {
        return Err("Windows could not protect this".into());
    }
    let v = unsafe { std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec() };
    unsafe { LocalFree(out.pbData as _) };
    Ok(v)
}


#[cfg(test)]
mod tests;
