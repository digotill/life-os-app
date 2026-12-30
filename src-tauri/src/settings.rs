//! The Settings page: read-only facts (paths, sign-in start, task runner, build, memory) and shortcuts to open files.
//! `settings.json` is edited by hand and read before each use.

use serde_json::{json, Map, Value};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

const NO_WINDOW: u32 = 0x0800_0000;

/// `%LOCALAPPDATA%\LifeOSDesktop\settings.json`, shared by both processes.
pub fn path() -> PathBuf {
    PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join(r"LifeOSDesktop\settings.json")
}

/// The settings; `{}` when there are none, so callers use their defaults. A file that is damaged or held does not turn
/// everything back to the start: then the last good copy holds.
pub fn read() -> Value { read_in(&path()).map(Value::Object).unwrap_or_else(|_| json!({})) }

pub(crate) fn read_in(p: &Path) -> Result<Map<String, Value>, String> {
    read_map(p).or_else(|e| if good(p).exists() { read_map(&good(p)) } else { Err(e) })
}

/// A page that is hidden does no work in the background. `page` is its address, such as "/pc/apps". The name
/// in the menu that it stands under ("pc") takes all its tabs along. It is read anew each time, so a page that is on again works at once.
pub(crate) fn page_on(page: &str) -> bool { on_in(&read()["hidden_pages"], page) }

fn on_in(hidden: &Value, page: &str) -> bool {
    let area = page.trim_start_matches('/').split('/').next();
    !hidden.as_array().is_some_and(|a| a.iter().filter_map(Value::as_str).any(|h| h == page || Some(h) == area || (h == "/media/games" && area == Some("games")) || (h == "/plan/travel" && area == Some("travel")))) // their addresses before they moved
}

/// A switch that is on until he turns it off. For what sends something out: a file that cannot be read may say "off", so then
/// nothing goes.
pub(crate) fn sends(key: &str) -> bool { sends_in(&path(), key) }

fn sends_in(p: &Path, key: &str) -> bool { read_map(p).is_ok_and(|m| m.get(key).is_none_or(|v| v == true)) }

/// The copy of the last settings that this app saved whole.
fn good(p: &Path) -> PathBuf { p.with_extension("last.json") }

fn read_map(p: &Path) -> Result<Map<String, Value>, String> {
    let text = crate::notes::read(p)?;
    if text.trim().is_empty() {
        return if p.exists() && good(p).exists() { read_map(&good(p)) } else { Ok(Map::new()) };
    }
    serde_json::from_str(&text).map_err(|e| format!("The settings file is damaged at line {}, so nothing was saved. Mend it: {}", e.line(), p.display()))
}

#[tauri::command(async)]
pub fn settings_get() -> Result<Value, String> { read_in(&path()).map(Value::Object) }

/// Sets one of the keys the Settings page owns and returns the whole file; other keys stay as they are. A list comes with what the page
/// had read (`was`): what the phone or another page put into it since stays.
#[tauri::command(async)]
pub fn settings_set(key: String, value: Value, was: Option<Value>) -> Result<Value, String> {
    let town = (key == "weather_town").then(|| crate::updates::places::town(&read()));
    let pages = key == "hidden_pages";
    let all = set_in(&path(), &key, value, was)?;
    if pages && !cfg!(test) && page_on("/media/watch") { crate::channels::work::wake(); } // its loop sleeps 10 minutes
    if let Some(old) = town.filter(|_| !cfg!(test)) { std::thread::spawn(move || crate::updates::places::town_changed(&old)); }
    Ok(all)
}

/// The same for the app itself.
pub(crate) fn put(key: &str, value: Value) -> Result<Value, String> { set_in(&path(), key, value, None) }

/// What `mine` changed since `was`, done to `now`. It is for lists of words and for names with a value each; anything else is `mine`.
pub(crate) fn onto(was: &Value, mine: Value, now: &Value) -> Value {
    if was == now { return mine; }
    let words = |v: &Value| v.as_array().filter(|a| a.iter().all(Value::is_string)).cloned();
    match (words(was), words(&mine), words(now)) {
        (Some(was), Some(mut mine), Some(now)) => {
            mine.retain(|x| now.contains(x) || !was.contains(x));
            for x in now { if !was.contains(&x) && !mine.contains(&x) { mine.push(x); } }
            Value::Array(mine)
        }
        _ => match (was, mine, now) {
            (Value::Object(was), Value::Object(mine), Value::Object(now)) => {
                let mut out = now.clone();
                out.retain(|k, _| mine.contains_key(k) || !was.contains_key(k));
                for (k, v) in mine { if was.get(&k) != Some(&v) { out.insert(k, v); } }
                Value::Object(out)
            }
            (_, mine, _) => mine,
        },
    }
}

pub(crate) fn set_in(p: &std::path::Path, key: &str, value: Value, was: Option<Value>) -> Result<Value, String> {
    let _saving = crate::notes::saving(); // the other processes save the same file
    let p = p.to_path_buf();
    let map = read_map(&p)?;
    let value = match (was, map.get(key)) { (Some(was), Some(now)) => onto(&was, value, now), _ => value };
    let map = merge(map, key, value)?;
    let text = serde_json::to_string_pretty(&map).map_err(|e| e.to_string())?;
    let text = text + "\n";
    crate::notes::write_atomic(&p, &text)?;
    let _ = crate::notes::write_atomic(&good(&p), &text);
    Ok(Value::Object(map))
}

const WALLS: &[&str] = &["plain", "grain", "tint", "own", "black-cliff", "broken-slab", "ember-cracks", "scratched-panel", "red-and-gold", "carbon-weave"];
const FONTS: &[&str] = &["gaegu", "comic", "shantell", "bubbles", "gummy", "inter"];
const SCENES: &[&str] = &["waves", "hole", "lava", "aurora", "jelly", "storm", "hills"];

/// The type check for each key the page may write: lists of strings, and one short name.
fn merge(mut map: Map<String, Value>, key: &str, value: Value) -> Result<Map<String, Value>, String> {
    let ok = match key {
        "hidden_pages" | "pages_away" | "today_order" | "today_hidden" | "calendars_hidden" | "calendar_kinds_hidden" | "services" | "map_no_place" => value.as_array().is_some_and(|a| a.iter().all(Value::is_string)),
        // the cards of a page, in their order: "|" starts the next column, "-" stands before one that is off (lib/ui/cards-logic.ts)
        "cards" => value.as_object().is_some_and(|o| o.values().all(|v| v.as_array().is_some_and(|a| a.iter().all(Value::is_string)))),
        // the places at which a series was taken off "Continue watching" (lib/media/lib-logic.ts): it is back once its place is another one
        "media_off" => value.as_array().is_some_and(|a| a.len() <= 300 && a.iter().all(|v| v.as_str().is_some_and(|s| s.len() < 1100))),
        // the colour the user picked for a calendar: id to `#rrggbb`; before the one in its file. `kind:travel` and the like are the kinds of its view Details
        "calendar_colors" => value.as_object().is_some_and(|o| o.values().all(is_hex)),
        // what of the second brain Jarvis does not see, and one more folder of it (brain.rs)
        "brain_shut" => value.as_array().is_some_and(|a| a.iter().all(|v| v.as_str().is_some_and(|s| !s.is_empty() && s.len() < 400))),
        "brain_folders" => value.as_array().is_some_and(|a| a.len() <= 10 && a.iter().all(|v| v.as_str().is_some_and(|s| s.len() < 400 && std::path::Path::new(s).is_absolute()))),
        "user_name" => value.as_str().is_some_and(|s| s.chars().count() <= 60),
        // the folder that stands in the place of OneDrive (homedir.rs), whole path, on this PC
        "home_dir" => value.as_str().is_some_and(|s| s.len() < 400 && std::path::Path::new(s).is_absolute()),
        // the folder backups go to, from the Windows folder picker
        "backup_dir" => value.as_str().is_some_and(|s| s.len() < 400 && std::path::Path::new(s).is_absolute()),
        "glass" | "alarm_loud" | "alarm_awake" | "phone_photos" | "word_glow" | "sounds" | "music_lately" | "calendar_scroll" | "autocorrect" | "dictation_claude" | "dictation_live" | "dictation_commands" | "jarvis_claude" | "position" | "say_leave" | "jarvis_calendar" | "jarvis_picture" | "jarvis_memory" | "jarvis_now" | "jarvis_plan" | "shopping_claude" | "foryou_claude" | "updates_auto" | "playtime" => value.is_boolean(),
        "pet_on" | "pet" | "pet_size" | "pet_collar" | "pet_pace" | "pet_ball" | "pet_off" | "pet_daily" | "pet_solid" | "pet_wear" | "pet_dye" | "pet_games" | "pet_own" => crate::pet::valid(key, &value),
        "capture" => crate::pc::valid_settings(&value),
        // other folders for screenshots and clips; new files go to the first one
        "media_folders" => crate::captures::valid(&value),
        // which kinds the pill says, each on when it is not named, and whether it may make its soft sound
        "pill_says" => value.as_object().is_some_and(|o| o.iter().all(|(k, v)| v.is_boolean() && (k == "sound" || crate::pill::levels::NAMES.contains(&k.as_str()) || crate::pill::Kind::from_name(k).is_some()))),
        // the folders with the owner's own songs, on this PC
        "music_folders" => crate::music::valid_folders(&value),
        // what blurs the screen behind the pill
        "pill_blur" => value.as_str().is_some_and(|b| crate::pill::host::NAMES.contains(&b)),
        "updates_cities" => crate::updates::places::valid(&value),
        // the parts of Updates that are on, in their order
        "updates_topics" => crate::updates::topics::valid(&value),
        // what the user likes, in their own words: the news puts it first
        "news_likes" => crate::updates::taste::valid(&value),
        // the one to three countries whose home news Updates shows, in their order
        "news_countries" => crate::updates::countries::valid(&value),
        // the feeds he added himself, for the row under the stories of Updates
        "rss_feeds" => crate::updates::rows::valid(&value),
        "weather_town" => value.as_str().is_some_and(|s| s.chars().count() <= 80),
        // the event the countdown ticket counts to; null stops it
        "countdown" => value.is_null() || value.as_object().is_some_and(|o| o.len() == 4 && ["id", "title", "date", "place"].iter().all(|k| o.get(*k).and_then(Value::as_str).is_some_and(|s| s.len() <= 1100))),
        // the folders that Claude and OpenCode may be opened in, from the Windows folder picker
        "make_folders" => crate::make::open::valid(&value),
        // the wallpaper, by its name in lib/look/wall-logic.ts; plain, grain and tint are the flat ones
        "background" => value.as_str().is_some_and(|b| WALLS.contains(&b)),
        // the font of the whole app, by its id in lib/look/font-logic.ts
        "font" => value.as_str().is_some_and(|f| FONTS.contains(&f)),
        "glass_kind" => value.as_str().is_some_and(|g| ["frosted", "liquid"].contains(&g)),
        "glass_clear" => value.as_i64().is_some_and(|n| (0..=100).contains(&n)),
        // the dark edges, a number for each look
        "wall_edges" => value.as_object().is_some_and(|o| o.iter().all(|(k, n)| ["dark", "light"].contains(&k.as_str()) && n.as_i64().is_some_and(|n| (0..=100).contains(&n)))),
        // what the sliders made of each wallpaper
        "wall_tune" => value.as_object().is_some_and(|o| o.iter().all(|(k, t)| WALLS.contains(&k.as_str()) && t.as_object().is_some_and(|t| t.iter().all(|(k, v)| {
            let (min, max) = match k.as_str() { "bright" | "contrast" => (-20, 20), "shine" => (0, 150), _ => return false };
            v.as_i64().is_some_and(|n| (min..=max).contains(&n))
        })))),
        // where the copy of the owner's own picture lies on this PC (wall.rs)
        // when the evening page asks, "22:30" or "" for never, and when it was done last, in ms
        "evening_at" => value.as_str().is_some_and(|t| t.is_empty() || chrono::NaiveTime::parse_from_str(t, "%H:%M").is_ok()),
        "evening_done" => value.as_u64().is_some(),
        "wall_own" => value.as_str().is_some_and(|n| n.len() < 400),
        "anim_speed" => value.as_str().is_some_and(|s| ["calm", "normal", "quick"].contains(&s)),
        // the animals after some minutes without use
        "idle" => value.is_boolean(),
        "idle_minutes" => value.as_u64().is_some_and(|m| [1, 5, 10, 30].contains(&m)),
        // after how many minutes the next slow scene comes, and the ones that were taken out
        "idle_every" => value.as_u64().is_some_and(|m| [5, 10, 15].contains(&m)),
        "idle_out" => value.as_array().is_some_and(|l| l.len() < SCENES.len() && l.iter().all(|k| k.as_str().is_some_and(|k| SCENES.contains(&k)))),
        // the kinds of animals that do not come
        "idle_off" => value.as_array().is_some_and(|l| l.len() <= 60 && l.iter().all(|k| k.as_str().is_some_and(|k| k.len() <= 24))),
        "menu" => value.as_str().is_some_and(|m| ["top", "side"].contains(&m)),
        // the country the streaming services are asked for
        "services_country" => value.as_str().is_some_and(|c| c == "auto" || crate::updates::countries::of(c).is_some()),
        "jarvis_model" => value.as_str().is_some_and(|m| ["fable", "opus", "sonnet", "haiku"].contains(&m)),
        "jarvis_voice" => value.as_str().is_some_and(|v| ["none", "windows", "woman", "man"].contains(&v)),
        "text_size" => value.as_f64().is_some_and(|z| [0.9, 1.0, 1.1, 1.25].contains(&z)),
        // the pill's colours, saved by the window from the palette: four `#rrggbb` strings
        "pill" => value.as_object().is_some_and(|o| o.len() == 4 && ["top", "bottom", "ink", "halo"].iter().all(|k| o.get(*k).is_some_and(is_hex))),
        // of older versions: nothing reads them, and they are no error
        "daylight" | "daylight_sun" | "delight" | "updates_claude" | "jarvis_quick" => value.is_boolean(),
        "tab_icons" | "tab_icons_phone" => value.is_string(),
        "shopping_wait" => value.is_array(),
        _ => return Err(format!("Life OS could not save that: it knows no setting \"{key}\".")),
    };
    if !ok {
        return Err(format!("Life OS could not save that: \"{key}\" cannot be this."));
    }
    map.insert(key.into(), value);
    Ok(map)
}

fn is_hex(v: &Value) -> bool {
    v.as_str().is_some_and(|c| c.len() == 7 && c.starts_with('#') && c[1..].chars().all(|h| h.is_ascii_hexdigit()))
}

#[tauri::command(async)]
pub fn settings_info() -> Value {
    let model = crate::dictation::model_dir();
    let built = std::env::current_exe().ok().and_then(|e| std::fs::metadata(e).ok()?.modified().ok())
        .map(|t| chrono::DateTime::<chrono::Local>::from(t).format("%-d %b %Y, %H:%M").to_string());
    json!({
        "settings": read(),
        "model": model,
        "model_found": model.is_dir(),
        "dictation": crate::dictation::ON,
        "background": background_running(),
        "tasks": crate::tasks::status(),
        "version": env!("CARGO_PKG_VERSION"),
        "built": built,
        "debug": cfg!(debug_assertions),
        "memory": memory(),
    })
}

/// Opens a known folder in Explorer, or a known file in its default app.
/// Names, not paths, so the page can open nothing else.
#[tauri::command]
pub fn settings_open(what: String) -> Result<(), String> {
    let p = match what.as_str() {
        "model" => crate::dictation::model_dir(),
        "tasks-log" => crate::tasks::log_path(),
        "photos" => crate::photos::photos_dir(),
        _ => return Err(format!("Life OS knows no folder \"{what}\".")),
    };
    if !p.exists() {
        return Err(format!("It is not there yet: {}", p.display()));
    }
    Command::new("explorer").arg(&p).spawn().map(|_| ()).map_err(|e| e.to_string())
}

const RUN: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
// Task Manager's switch for the Run entries.
const APPROVED: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";

pub(crate) fn reg(args: &[&str]) -> Option<String> {
    let o = Command::new("reg").args(args).creation_flags(NO_WINDOW).output().ok()?;
    o.status.success().then(|| String::from_utf8_lossy(&o.stdout).into_owned())
}

/// The line of the Run entry `name`, and whether Task Manager turned it off.
fn startup_in(run: &str, approved: &str, name: &str) -> (Option<String>, bool) {
    let query = |key: &str| reg_value(&reg(&["query", key, "/v", name])?);
    // An odd first byte of the approved value means Disabled.
    let off = query(approved).and_then(|hex| u8::from_str_radix(hex.get(..2)?, 16).ok()).is_some_and(|b| b & 1 == 1);
    (query(run), off)
}

/// Writes the per-user Run entry `name` when it is missing or its program is gone, and takes away Task Manager's Disabled mark (no admin).
/// An entry that starts another copy of Life OS stays: a build that is only tried does not take its place.
fn keep_startup_in(run: &str, approved: &str, name: &str, exe: &Path) -> Result<(), String> {
    let (line, off) = startup_in(run, approved, name);
    if !line.is_some_and(|l| l.split('"').nth(1).is_some_and(|p| Path::new(p).is_file())) {
        let cmd = format!("\"{}\" --background", exe.display());
        reg(&["add", run, "/v", name, "/t", "REG_SZ", "/d", &cmd, "/f"]).ok_or("Windows would not save the startup entry")?;
    }
    if off { reg(&["delete", approved, "/v", name, "/f"]).ok_or("Windows would not turn the startup entry on")?; }
    Ok(())
}

/// Life OS always starts with Windows, quietly by the clock. Looked at each time the background process of the
/// installed app starts. One that another app started sees a copy of the registry, and leaves it.
pub fn start_with_windows() {
    if crate::pc::startup::in_a_package() { return; }
    std::thread::spawn(|| {
        let done = std::env::current_exe().map_err(|e| e.to_string()).and_then(|exe| keep_startup_in(RUN, APPROVED, "LifeOSDesktop", &exe));
        if let Err(e) = done { eprintln!("Start with Windows: {e}"); }
    });
}

/// The data of the one value in `reg query /v` output: `    LifeOSDesktop    REG_SZ    "C:\x.exe" --background`.
pub(crate) fn reg_value(out: &str) -> Option<String> {
    out.lines().find_map(|l| {
        let (_, rest) = l.split_once("    REG_")?;
        Some(rest.split_once("    ").map_or("", |(_, v)| v).trim().to_string())
    })
}

fn background_running() -> bool {
    lock_exists(crate::BACKGROUND_LOCK)
}

/// True while any process holds the named lock (`name` ends in \0).
pub(crate) fn lock_exists(name: &str) -> bool {
    use windows_sys::Win32::{Foundation::CloseHandle, System::Threading::OpenMutexW};
    let name: Vec<u16> = name.encode_utf16().collect();
    unsafe {
        let h = OpenMutexW(0x0010_0000, 0, name.as_ptr()); // SYNCHRONIZE
        !h.is_null() && CloseHandle(h) != 0
    }
}

/// Private bytes of this process and its web view processes, close to what Task Manager shows.
pub(crate) fn memory() -> u64 {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS};
    use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX};
    use windows_sys::Win32::System::Threading::{GetCurrentProcessId, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE {
            return 0;
        }
        let mut all = Vec::new();
        let mut e: PROCESSENTRY32W = std::mem::zeroed();
        e.dwSize = size_of::<PROCESSENTRY32W>() as u32;
        let mut more = Process32FirstW(snap, &mut e) != 0;
        while more {
            // Only the web view: a process that outlived a parent with our reused ID is not ours.
            let name = String::from_utf16_lossy(&e.szExeFile[..e.szExeFile.iter().position(|&c| c == 0).unwrap_or(0)]);
            if name.eq_ignore_ascii_case("msedgewebview2.exe") {
                all.push((e.th32ProcessID, e.th32ParentProcessID));
            }
            more = Process32NextW(snap, &mut e) != 0;
        }
        CloseHandle(snap);
        let mut mine = vec![GetCurrentProcessId()];
        let mut i = 0;
        while i < mine.len() {
            let parent = mine[i];
            // `contains`: a reused parent ID must not loop.
            let kids: Vec<u32> = all.iter().filter(|&&(c, p)| p == parent && !mine.contains(&c)).map(|&(c, _)| c).collect();
            mine.extend(kids);
            i += 1;
        }
        mine.iter().map(|&pid| {
            let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if h.is_null() {
                return 0;
            }
            let mut c: PROCESS_MEMORY_COUNTERS_EX = std::mem::zeroed();
            c.cb = size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
            let ok = K32GetProcessMemoryInfo(h, (&raw mut c).cast::<PROCESS_MEMORY_COUNTERS>(), c.cb) != 0;
            CloseHandle(h);
            if ok { c.PrivateUsage as u64 } else { 0 }
        }).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn set_in(p: &Path, key: &str, value: Value) -> Result<Value, String> { super::set_in(p, key, value, None) }

    #[test]
    fn a_page_that_is_switched_off_does_no_work() {
        let off = json!(["pc", "games", "/notes/lists"]);
        for p in ["/pc/apps", "/pc/storage", "/games", "/notes/lists"] { assert!(!on_in(&off, p), "{p}"); }
        for p in ["/media/watch", "/updates", "/calendar", "/plan"] { assert!(on_in(&off, p), "{p}"); }
        assert!(on_in(&json!(["/plan"]), "/plan/focus"), "To-do is one tab of Plan");
        assert!(!on_in(&json!(["/media/games"]), "/games") && on_in(&json!(["media"]), "/games"), "hidden under its old address, and not with Media");
        assert!(!on_in(&json!(["/plan/travel"]), "/travel") && on_in(&json!(["/plan/travel"]), "/plan"), "hidden in 18.2, and the file still says so");
        assert!(on_in(&Value::Null, "/pc/apps"));
    }

    #[test]
    fn nothing_goes_out_when_the_switch_cannot_be_read() {
        let p = std::env::temp_dir().join(format!("lifeos-sends-{}.json", std::process::id()));
        let on = |text: &str| { std::fs::write(&p, text).unwrap(); sends_in(&p, "foryou_claude") };
        assert!(on("{}") && on("") && on(r#"{ "foryou_claude": true }"#));
        assert!(!on(r#"{ "foryou_claude": false }"#));
        assert!(!on(r#"{ "foryou_claude": false, "#), "a broken file may have said no");
        std::fs::remove_file(&p).unwrap();
        assert!(sends_in(&p, "foryou_claude"), "no file yet: nothing was turned off");
    }

    #[test]
    fn quick_saves_from_many_threads_all_land() {
        let dir = std::env::temp_dir().join(format!("lifeos-set-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("settings.json");
        let keys = ["hidden_pages", "pages_away", "today_order", "today_hidden", "calendars_hidden", "map_no_place"];
        std::thread::scope(|s| {
            for k in keys {
                let p = &p;
                s.spawn(move || {
                    for i in 0..15 {
                        set_in(p, k, json!([format!("{k}{i}")])).unwrap();
                    }
                });
            }
        });
        let m = read_map(&p).unwrap();
        for k in keys {
            assert_eq!(m[k], json!([format!("{k}14")]), "{k} lost");
        }
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 2, "temp files left over"); // the settings and their good copy
        // A damaged file: nothing is saved over it, and the last good copy is what the app sees.
        std::fs::write(&p, "{ \"glass\": tr").unwrap();
        assert!(set_in(&p, "glass", json!(true)).unwrap_err().contains("line 1"));
        assert_eq!(read_in(&p).unwrap(), m);
        // An empty one, as a crash leaves it: the last good copy holds, also for what is sent out and for the next save.
        std::fs::copy(good(&p), &p).unwrap();
        set_in(&p, "foryou_claude", json!(false)).unwrap();
        std::fs::write(&p, "").unwrap();
        assert!(!sends_in(&p, "foryou_claude"), "it was off");
        assert_eq!(set_in(&p, "glass", json!(true)).unwrap()["today_order"], m["today_order"], "the others are lost");
        std::fs::write(&p, "{ \"glass\": tr").unwrap();
        std::fs::remove_file(good(&p)).unwrap();
        assert!(read_in(&p).is_err());
        std::fs::remove_file(&p).unwrap();
        assert!(read_in(&p).unwrap().is_empty(), "none yet");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_services_he_has_are_a_list_of_names_and_a_country() {
        let ok = |k: &str, v: Value| merge(Map::new(), k, v).is_ok();
        assert!(ok("media_off", json!(["Series/A/1.mp4 · 9"])) && ok("media_off", json!([])) && !ok("media_off", json!([1])) && !ok("media_off", json!("x")));
        assert!(ok("services", json!(["netflix", "mubi"])) && ok("services", json!([])) && !ok("services", json!([1])) && !ok("services", json!("netflix")));
        assert!(ok("news_countries", json!(["us"])) && !ok("news_countries", json!([])));
        assert!(ok("services_country", json!("br")) && ok("services_country", json!("auto")) && ok("services_country", json!("fr")) && !ok("services_country", json!("xx")) && !ok("services_country", json!(null)));
    }

    #[test]
    fn set_keeps_other_keys_and_checks_types() {
        let base = read_map_str(r#"{"dictation_model":"x"}"#);
        let m = merge(base.clone(), "hidden_pages", json!(["/notes/lists"])).unwrap();
        assert_eq!(m["dictation_model"], "x");
        assert_eq!(m["hidden_pages"], json!(["/notes/lists"]));
        assert!(merge(base.clone(), "hidden_pages", json!([1])).is_err());
        assert_eq!(merge(base.clone(), "cards", json!({ "overview": ["now", "|", "-habits"] })).unwrap()["cards"]["overview"][2], "-habits");
        assert!(merge(base.clone(), "cards", json!({ "overview": "now" })).is_err());
        assert!(merge(base.clone(), "user_name", json!("a".repeat(61))).is_err());
        assert!(merge(base.clone(), "glass", json!(true)).unwrap()["glass"] == json!(true));
        assert!(merge(base.clone(), "glass", json!("yes")).is_err());
        assert!(merge(base.clone(), "text_size", json!(1.1)).is_ok() && merge(base.clone(), "text_size", json!(3)).is_err());
        assert!(merge(base.clone(), "delight", json!(false)).is_ok() && merge(base.clone(), "sounds", json!(1)).is_err());
        assert!(merge(base.clone(), "daylight_sun", json!(true)).is_ok() && merge(base.clone(), "daylight_sun", json!("yes")).is_err());
        assert!(merge(base.clone(), "daylight", json!(false)).is_ok() && merge(base.clone(), "sounds", json!("on")).is_err());
        assert!(merge(base.clone(), "dictation_claude", json!(true)).is_ok() && merge(base.clone(), "dictation_claude", json!("on")).is_err());
        assert!(merge(base.clone(), "foryou_claude", json!(false)).is_ok() && merge(base.clone(), "foryou_claude", json!("no")).is_err());
        assert!(merge(base.clone(), "updates_claude", json!(false)).is_ok() && merge(base.clone(), "updates_claude", json!("no")).is_err());
        assert!(merge(base.clone(), "updates_topics", json!(["anime", "news"])).is_ok() && merge(base.clone(), "updates_topics", json!(["anime", "gossip"])).is_err());
        assert!(merge(base.clone(), "news_likes", json!("music, 3D")).is_ok() && merge(base.clone(), "news_likes", json!(["gym"])).is_err());
        assert!(merge(base.clone(), "rss_feeds", json!(["https://a.example/feed"])).is_ok() && merge(base.clone(), "rss_feeds", json!(["http://a.example/feed"])).is_err());
        assert!(merge(base.clone(), "updates_cities", json!([{ "name": "Leeds", "lat": 53.8, "lon": -1.5 }])).is_ok() && merge(base.clone(), "updates_cities", json!(["Leeds"])).is_err());
        for key in ["position", "say_leave", "jarvis_calendar", "jarvis_picture", "jarvis_memory", "jarvis_now", "jarvis_plan"] { assert!(merge(base.clone(), key, json!(true)).is_ok() && merge(base.clone(), key, json!("yes")).is_err(), "{key}"); }
        assert!(merge(base.clone(), "dictation_live", json!(true)).is_ok() && merge(base.clone(), "dictation_live", json!(1)).is_err());
        assert!(["tint", "plain", "own", "black-cliff"].iter().all(|b| merge(base.clone(), "background", json!(b)).is_ok()) && merge(base.clone(), "background", json!("lava")).is_err());
        let ok = |k: &str, v: Value| merge(Map::new(), k, v).is_ok();
        assert!(ok("word_glow", json!(false)) && !ok("word_glow", json!("off")));
        assert!(ok("font", json!("comic")) && !ok("font", json!("arial")));
        assert!(ok("glass_kind", json!("liquid")) && !ok("glass_kind", json!("clear")) && ok("glass_clear", json!(50)) && !ok("glass_clear", json!(101)) && ok("wall_edges", json!({ "dark": 30, "light": 0 })) && !ok("wall_edges", json!({ "dark": 101 })) && !ok("wall_edges", json!({ "blue": 1 })) && !ok("wall_edges", json!(40)));
        assert!(ok("wall_tune", json!({ "black-cliff": { "bright": -20, "contrast": 20 }, "ember-cracks": { "shine": 150 } })) && ok("wall_tune", json!({})));
        assert!(!ok("wall_tune", json!({ "black-cliff": { "bright": 21 } })) && !ok("wall_tune", json!({ "cat": {} })) && !ok("wall_tune", json!({ "own": { "zoom": 1 } })));
        assert!(ok("idle_every", json!(15)) && !ok("idle_every", json!(20)) && ok("idle_out", json!(["hole"])) && !ok("idle_out", json!(["cat"])) && !ok("idle_out", json!(SCENES)));
        assert!(merge(base.clone(), "anim_speed", json!("calm")).is_ok() && merge(base.clone(), "anim_speed", json!(1.4)).is_err());
        assert!(merge(base.clone(), "menu", json!("side")).is_ok() && merge(base.clone(), "menu", json!("left")).is_err());
        assert!(merge(base.clone(), "idle", json!(false)).is_ok() && merge(base.clone(), "idle", json!("off")).is_err());
        assert!(merge(base.clone(), "idle_minutes", json!(10)).is_ok() && merge(base.clone(), "idle_minutes", json!(2)).is_err());
        assert!(["", "22:30", "00:30"].iter().all(|t| merge(base.clone(), "evening_at", json!(t)).is_ok()) && merge(base.clone(), "evening_at", json!("late")).is_err());
        assert!(merge(base.clone(), "idle_off", json!(["koi"])).is_ok() && merge(base.clone(), "idle_off", json!("koi")).is_err());
        assert!(["tab_icons", "tab_icons_phone"].iter().all(|k| merge(base.clone(), k, json!("main")).is_ok() && merge(base.clone(), k, json!(true)).is_err()));
        assert!(crate::pill::host::NAMES.iter().all(|b| merge(base.clone(), "pill_blur", json!(b)).is_ok()) && merge(base.clone(), "pill_blur", json!("glass")).is_err());
        let pill = json!({ "top": "#4a1624", "bottom": "#2a0b14", "ink": "#fff6ee", "halo": "#C0405A" });
        assert!(merge(base.clone(), "pill", pill).is_ok());
        assert!(merge(base.clone(), "pill", json!({ "top": "red", "bottom": "#000000", "ink": "#000000", "halo": "#000000" })).is_err());
        assert!(merge(base.clone(), "pill", json!({ "top": "#000000" })).is_err());
        assert!(merge(base.clone(), "calendar_colors", json!({ "a@b.com": "#C0405A" })).is_ok());
        assert!(merge(base.clone(), "calendar_colors", json!({ "a": "red" })).is_err() && merge(base.clone(), "calendar_colors", json!(["#000000"])).is_err());
        assert!(merge(base, "dictation_model", json!("y")).is_err());
    }

    fn read_map_str(t: &str) -> Map<String, Value> {
        serde_json::from_str(t).unwrap()
    }

    #[test]
    fn a_list_keeps_what_came_in_since_the_page_read_it() {
        let go = |was: Value, mine: Value, now: Value| onto(&was, mine, &now);
        assert_eq!(go(json!(["a", "b"]), json!(["b", "a", "c"]), json!(["a", "b"])), json!(["b", "a", "c"]), "nothing came in: as he left it");
        assert_eq!(go(json!(["a", "b"]), json!(["a", "b", "c"]), json!(["a", "b", "phone"])), json!(["a", "b", "c", "phone"]));
        assert_eq!(go(json!(["a", "b"]), json!(["b"]), json!(["a", "b", "phone"])), json!(["b", "phone"]));
        assert_eq!(go(json!(["a", "b"]), json!(["b", "a"]), json!(["b"])), json!(["b"]), "gone there");
        assert_eq!(go(json!({ "x": "#111111", "y": "#222222" }), json!({ "x": "#333333", "y": "#222222" }), json!({ "x": "#111111", "y": "#444444", "z": "#555555" })), json!({ "x": "#333333", "y": "#444444", "z": "#555555" }));
        assert_eq!(go(json!({ "x": 1 }), json!({}), json!({ "x": 1, "y": 2 })), json!({ "y": 2 }));
        assert_eq!(go(json!([1, 3, 7]), json!([2, 3, 7]), json!([1, 3, 9])), json!([2, 3, 7]), "three numbers are one setting");
        let p = std::env::temp_dir().join(format!("life-os-set-was-{}", std::process::id())).join("settings.json");
        set_in(&p, "hidden_pages", json!(["/media", "/travel"])).unwrap();
        let all = super::set_in(&p, "hidden_pages", json!(["/gym"]), Some(json!([]))).unwrap(); // a page that had read an older file
        assert_eq!(all["hidden_pages"], json!(["/gym", "/media", "/travel"]));
        let _ = std::fs::remove_dir_all(p.parent().unwrap());
    }

    #[test]
    fn reads_reg_output() {
        let run = "\r\nHKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Run\r\n    LifeOSDesktop    REG_SZ    \"C:\\Program Files\\life-os.exe\" --background\r\n\r\n";
        assert_eq!(reg_value(run).as_deref(), Some("\"C:\\Program Files\\life-os.exe\" --background"));
        assert_eq!(reg_value("    LifeOSDesktop    REG_BINARY    030000000000000000000000").as_deref(), Some("030000000000000000000000"));
        assert_eq!(reg_value("ERROR: The system was unable to find the specified registry key or value."), None);
    }

    #[test]
    fn life_os_always_starts_with_windows_and_leaves_another_copy_its_place() {
        let (run, approved) = (r"HKCU\Software\LifeOSTest\settings\Run", r"HKCU\Software\LifeOSTest\settings\Approved");
        let (first, second) = (std::env::temp_dir().join(format!("lifeos-start-{}.exe", std::process::id())), Path::new(r"C:\y\life-os.exe"));
        std::fs::write(&first, "x").unwrap();
        let line = |p: &Path| Some(format!("\"{}\" --background", p.display()));
        let seen = || startup_in(run, approved, "LifeOSDesktop");
        keep_startup_in(run, approved, "LifeOSDesktop", &first).unwrap();
        assert_eq!(seen(), (line(&first), false));
        // Task Manager's mark: first byte 03 is Disabled. It goes, and a second copy does not take the entry.
        reg(&["add", approved, "/v", "LifeOSDesktop", "/t", "REG_BINARY", "/d", "030000000000000000000000", "/f"]).unwrap();
        assert!(seen().1);
        keep_startup_in(run, approved, "LifeOSDesktop", second).unwrap();
        assert_eq!(seen(), (line(&first), false));
        std::fs::remove_file(&first).unwrap();
        keep_startup_in(run, approved, "LifeOSDesktop", second).unwrap();
        assert_eq!(seen(), (line(second), false), "its program is gone");
        reg(&["delete", r"HKCU\Software\LifeOSTest\settings", "/f"]);
    }
}

/// For fuzz.rs: what this module does with the text of a file.
#[cfg(test)]
pub(crate) fn shake(g: &mut crate::fuzz::Gen, t: &str) {
    let w = g.word();
    let v = serde_json::from_str::<Value>(t).unwrap_or_else(|_| json!([w, 1, null, { "a": w }]));
    for k in ["hidden_pages", "cards", "calendar_colors", "user_name", "home_dir", "capture", "media_folders", "pill_says", "music_folders", "updates_cities", "updates_topics", "news_countries", "rss_feeds", "countdown", "make_folders", "wall_edges", "wall_tune", "idle_minutes", "pill", "services_country", "pet"] {
        for v in [v.clone(), json!(w), json!([w]), json!({ "a": w, "top": "#é12345" }), json!("#é1234"), json!(u64::MAX), json!(-1)] { g.run("merge", || drop(merge(Map::new(), k, v))); }
    }
    g.run("onto", || drop(onto(&json!([w]), v.clone(), &json!(["b"]))));
    g.run("reg_value", || drop(reg_value(t)));
    g.run("on_in", || on_in(&v, &w));
}
