//! The PC section. Capture: the background process holds the screenshot, clip and record keys, so they work with the
//! window closed. The window only reads `%LOCALAPPDATA%\LifeOSDesktop\capture.json` (what the background says) and saves the
//! `capture` setting, which the background watches.

pub(crate) mod activity;
pub(crate) mod bin;
pub(crate) mod files;
mod pick;
mod ring;
pub(crate) mod shot;
mod sound;
pub(crate) mod storage;
pub(crate) mod startup;
mod video;

use crate::pill::{self, Kind, Note, Open, PillEvent};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime};
use video::{Quality, Session};

/// The keys a feature can use: nothing else reaches Windows.
const KEYS: &[(&str, u32)] = &[
    ("F1", 0x70), ("F2", 0x71), ("F3", 0x72), ("F4", 0x73), ("F5", 0x74), ("F6", 0x75), ("F7", 0x76), ("F8", 0x77), ("F9", 0x78), ("F10", 0x79), ("F11", 0x7a),
    ("Print Screen", 0x2c), ("Pause", 0x13), ("Scroll Lock", 0x91), ("Insert", 0x2d),
];
const SHOT: usize = 0;
const CLIP: usize = 1;
const RECORD: usize = 2;
/// Shift and the screenshot key: a part of the screen.
const PART: usize = 3;

#[derive(Clone, PartialEq, Debug)]
struct Cfg {
    on: [bool; 3],
    keys: [String; 3],
    seconds: u32,
    /// The picture of a clip, and of a recording.
    clip: Quality,
    take: Quality,
    /// A screenshot of the whole screen is never higher than this, 0 for the screen's own. `jpg`: a smaller file, not quite as sharp.
    shot_height: u32,
    jpg: bool,
    /// The clip buffer runs only while a game does.
    games: bool,
}

/// The `capture` setting, each part falling back to its default: all switches off, F7, F8, F9, 30 s, 1080p, 30 fps,
/// and clips only while a game runs. The microphone is always in: an old `mic` in the file counts for nothing. It lies in this machine's own folder, so laptop and PC each have theirs.
fn cfg(v: Option<&Value>) -> Cfg {
    let flag = |k: &str| v.and_then(|v| v.get(k)).and_then(Value::as_bool).unwrap_or(false);
    let num = |k: &str, d: u32| v.and_then(|v| v.get(k)).and_then(Value::as_u64).map_or(d, |n| n as u32);
    let key = |k: &str, d: &str| v.and_then(|v| v.get(k)).and_then(Value::as_str).filter(|n| KEYS.iter().any(|(name, _)| name == n)).unwrap_or(d).to_string();
    Cfg {
        on: [flag("shot"), flag("clip"), flag("record")],
        keys: [key("shot_key", "F7"), key("clip_key", "F8"), key("record_key", "F9")],
        seconds: num("seconds", 30),
        clip: Quality { height: num("height", 1080), fps: num("fps", 30), rate: num("rate", 100) },
        // what was chosen when both had one picture still holds for a recording
        take: Quality { height: num("record_height", num("height", 1080)), fps: num("record_fps", num("fps", 30)), rate: num("record_rate", num("rate", 100)) },
        shot_height: num("shot_height", 0), jpg: v.and_then(|v| v.get("shot_kind")).and_then(Value::as_str) == Some("jpg"),
        games: v.and_then(|v| v.get("clip_when")).and_then(Value::as_str) != Some("always"),
    }
}

/// What `settings_set` accepts for `capture`: known names, listed values, and three different keys.
pub fn valid_settings(v: &Value) -> bool {
    let Some(o) = v.as_object() else { return false };
    let listed = |v: &Value, list: &[u64]| v.as_u64().is_some_and(|n| list.contains(&n));
    let each = o.iter().all(|(k, v)| match k.as_str() {
        "shot" | "clip" | "record" | "mic" => v.is_boolean(), // `mic`: from an older version
        "shot_key" | "clip_key" | "record_key" => v.as_str().is_some_and(|n| KEYS.iter().any(|(name, _)| *name == n)),
        "seconds" => listed(v, &[15, 30, 60, 120]),
        "height" | "record_height" => listed(v, &[0, 720, 1080, 1440]),
        "fps" | "record_fps" => listed(v, &[30, 60]),
        "rate" | "record_rate" => listed(v, &[50, 100, 200]),
        "shot_height" => listed(v, &[0, 1080, 1440]),
        "shot_kind" => matches!(v.as_str(), Some("png" | "jpg")),
        "clip_when" => matches!(v.as_str(), Some("game" | "always")),
        _ => false,
    });
    let k = cfg(Some(v)).keys;
    each && k[0] != k[1] && k[0] != k[2] && k[1] != k[2]
}

/// The settings on the disk. None when the file is there and cannot be read right now: then the old ones stay.
/// A value that no page would save, such as a clip of a day, counts as no setting at all.
fn read_cfg() -> Option<Cfg> {
    let p = crate::settings::path();
    if !p.exists() { return Some(cfg(None)); }
    from_text(&crate::notes::read(&p).ok()?)
}

fn from_text(t: &str) -> Option<Cfg> {
    if t.trim().is_empty() { return Some(cfg(None)); }
    let all: Value = serde_json::from_str(t).ok()?;
    Some(cfg(all.get("capture").filter(|v| valid_settings(v))))
}

fn home() -> PathBuf { PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join("LifeOSDesktop") }
fn state_path() -> PathBuf { home().join("capture.json") }
/// Recordings and clips are made here, then moved: OneDrive never syncs a half-written video.
fn temp_dir() -> PathBuf { home().join("capture") }
fn temp(ext: &str) -> Result<PathBuf, String> {
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    std::fs::create_dir_all(temp_dir()).map_err(|e| format!("Cannot save: {e}"))?;
    Ok(temp_dir().join(format!("{}-{}-{}.{ext}", chrono::Local::now().format("%Y%m%d-%H%M%S"), std::process::id(), N.fetch_add(1, Relaxed))))
}
fn folder(clip: bool) -> PathBuf { crate::captures::new_files(if clip { "clips" } else { "shots" }).unwrap_or_default() }
/// All folders that a clip or a screenshot can be in.
fn folders() -> Vec<PathBuf> { ["clips", "shots"].iter().flat_map(|k| crate::captures::all(k).unwrap_or_default()).map(|f| f.dir).collect() }
fn now_ms() -> u64 { SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64) }

/// What the workers tell the page: the last saved file with the clipboard's number when it was copied, and the last thing that went wrong.
type Last = (PathBuf, &'static str, u64, Option<u64>);
static NEWS: Mutex<(Option<Last>, String)> = Mutex::new((None, String::new()));

fn saved(path: PathBuf, kind: &'static str, text: &str, copied: Option<u64>) {
    pill::note(Note { open: Open::File(path.clone()), answer: true, secs: Some(3.5), ..Note::new(Kind::Saved, "saved", text) });
    let mut n = NEWS.lock().unwrap_or_else(|e| e.into_inner());
    *n = (Some((path, kind, now_ms(), copied)), String::new());
}

fn failed(why: String) {
    pill::send(PillEvent::Error(why.clone()));
    NEWS.lock().unwrap_or_else(|e| e.into_inner()).1 = why;
}

/// A full disk is said before anything is written.
fn room(dir: &Path, bytes: u64) -> Result<(), String> {
    let at = dir.ancestors().find(|d| d.is_dir()).unwrap_or(dir);
    match files::free(at) { Some(n) if n < bytes => Err("The disk is full".into()), _ => Ok(()) }
}

/// The picture as a PNG or a JPEG under `root`.
fn picture_file(root: &Path, picture: &shot::Picture, jpg: bool, game: &str, when: chrono::NaiveDateTime) -> Result<PathBuf, String> {
    room(root, 200 << 20)?;
    let t = temp(if jpg { "jpg" } else { "png" })?;
    if let Err(e) = picture.save(&t) { let _ = std::fs::remove_file(&t); return Err(e); }
    files::keep(&t, root, game, files::Kind::Shot, when).map_err(|e| format!("{e}. The picture is kept in {}", t.display()))
}

/// The whole screen, or the part the person drags: on the clipboard first, so it can be pasted at once, then in its file.
fn screenshot(part: bool, game: &str) {
    // A second press would picture the dimmed screen of the drag, or the same moment again.
    static BUSY: AtomicBool = AtomicBool::new(false);
    if BUSY.swap(true, Relaxed) { return; }
    let when = chrono::Local::now().naive_local();
    let done = (|| {
        let whole = shot::grab()?;
        let Some(picture) = (if part { pick::choose(&whole)? } else { Some(whole) }) else { return Ok(None) };
        let copied = crate::photos::set_clipboard(&[(8, picture.dib())]).is_ok().then(clipboard_number); // 8 is CF_DIB, a picture
        let c = read_cfg().unwrap_or_else(|| cfg(None));
        let small = (!part).then(|| picture.within(c.shot_height)).flatten(); // a part stays as it was dragged
        picture_file(&folder(false), small.as_ref().unwrap_or(&picture), c.jpg, game, when).map(|p| Some((p, copied)))
    })();
    BUSY.store(false, Relaxed);
    match done {
        Ok(Some((p, copied))) => saved(p, "shot", if copied.is_some() { "Screenshot saved" } else { "Screenshot saved, not copied: the clipboard is busy" }, copied),
        Ok(None) => {}
        Err(e) => failed(e),
    }
}

/// MPEG-TS into an mp4 under `root`. When that fails the seconds from memory are kept as a file; a recording has its own.
fn video_file(root: &Path, from: Result<&[u8], &Path>, game: &str, when: chrono::NaiveDateTime) -> Result<PathBuf, String> {
    let size = match from { Ok(b) => b.len() as u64, Err(p) => p.metadata().map_or(0, |m| m.len()) };
    room(root, size + (200 << 20))?;
    let t = temp("mp4")?;
    if let Err(e) = video::remux(from, &t) {
        let Ok(bytes) = from else { return Err(e) };
        let raw = temp("ts")?;
        return Err(match std::fs::write(&raw, bytes) { Ok(()) => format!("{e} The raw clip is kept in {}", raw.display()), Err(_) => e });
    }
    files::keep(&t, root, game, if from.is_ok() { files::Kind::Clip } else { files::Kind::Recording }, when).map_err(|e| match from {
        Ok(_) => format!("{e}. The clip is kept in {}", t.display()),
        Err(_) => { let _ = std::fs::remove_file(&t); e }
    })
}

struct Take {
    since: SystemTime,
    path: PathBuf,
    game: String,
}

/// Turns a finished recording into its mp4, on a thread of its own. The raw file stays when that fails.
fn finish(path: PathBuf, game: String, since: SystemTime, note: &'static str) {
    std::thread::spawn(move || {
        let when = chrono::DateTime::<chrono::Local>::from(since).naive_local();
        match video_file(&folder(true), Err(&path), &game, when) {
            Ok(to) => { let _ = std::fs::remove_file(&path); saved(to, "video", note, None) }
            Err(e) => failed(format!("{e}. The raw recording is kept in {}", path.display())),
        }
    });
}

/// The name of a raw recording says which game it is of, for a recording that is only saved after the next start.
fn game_in(raw: &Path) -> String { raw.file_stem().and_then(|s| s.to_str()).and_then(|s| s.split_once('~')).map_or(files::DESKTOP, |s| s.1).into() }

/// Recordings left when Life OS was closed or the PC went off in the middle of one, and the half videos of an earlier run.
fn leftovers(dir: &Path) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let ours = format!("-{}-", std::process::id());
    let all: Vec<PathBuf> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| !p.to_string_lossy().contains(&ours)).collect();
    let of = |kind: &str| all.iter().filter(|p| p.extension().is_some_and(|x| x == kind)).cloned().collect::<Vec<_>>();
    (of("ts").into_iter().filter(|p| p.metadata().is_ok_and(|m| m.len() > 0)).collect(), of("part"))
}

fn recover() {
    let (left, half) = leftovers(&temp_dir());
    // A half video plays nowhere, and the raw recording it came from is still there.
    for p in half { let _ = std::fs::remove_file(p); }
    for p in left {
        let since = p.metadata().and_then(|m| m.created()).unwrap_or_else(|_| SystemTime::now());
        let game = game_in(&p);
        finish(p, game, since, "An earlier recording was saved");
    }
}

#[derive(Default)]
struct Engine {
    cfg: Option<Cfg>,
    /// The key each of the four hot keys holds right now.
    held: [Option<u32>; 4],
    taken: Vec<String>,
    session: Option<Session>,
    take: Option<Take>,
    fails: u32,
    retry: Option<Instant>,
    checked: Option<Instant>,
    /// CPU time and when it was read, for the share the recorder takes.
    last_use: Option<(Duration, Instant)>,
    cpu: Option<f64>,
    mb: Option<u64>,
    /// The game that runs, for "only while a game runs". It stays the game while another window is in front.
    game: Option<files::Program>,
    /// The clip and record keys together with Shift and Ctrl, held while a game runs: hot key number, Shift or Ctrl, key.
    more: Vec<(i32, u32, u32)>,
    /// When the picture was lost in the middle of a recording. It goes on in a new file once the screen is there again.
    again: Option<Instant>,
}

/// So long after the picture was lost a recording still goes on by itself.
const AGAIN: Duration = Duration::from_secs(60);
/// A second press so soon after the start of a recording is the same press.
const TWICE: Duration = Duration::from_millis(1500);

/// The extra hot keys for these keys of clip and record. Running and ducking hold Shift or Ctrl, and Windows takes F8 with
/// Shift for another key than F8.
fn with_shift(clip: Option<u32>, record: Option<u32>) -> Vec<(i32, u32, u32)> {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{MOD_CONTROL, MOD_SHIFT};
    let of = |which: usize, vk: Option<u32>| vk.into_iter().flat_map(move |vk| [MOD_SHIFT, MOD_CONTROL, MOD_SHIFT | MOD_CONTROL].map(|m| (10 * m as i32 + which as i32 + 1, m, vk)));
    of(CLIP, clip).chain(of(RECORD, record)).collect()
}

static SAVING: AtomicBool = AtomicBool::new(false);

impl Engine {
    fn cfg(&self) -> Cfg { self.cfg.clone().unwrap_or_else(|| cfg(None)) }

    /// Holds each key only while its switch is on. `speak` says a taken key on the pill, once.
    fn keys(&mut self) {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, UnregisterHotKey, MOD_NOREPEAT, MOD_SHIFT};
        let c = self.cfg();
        let mut taken = vec![];
        let feature = |i: usize| if i == PART { SHOT } else { i };
        let want = |i: usize| c.on[feature(i)].then(|| KEYS.iter().find(|(n, _)| *n == c.keys[feature(i)]).map(|k| k.1)).flatten();
        // Every old key is let go first, so two features can swap keys.
        for i in 0..4 {
            if self.held[i] != want(i) && self.held[i].take().is_some() { unsafe { UnregisterHotKey(std::ptr::null_mut(), i as i32 + 1) }; }
        }
        for i in 0..4 {
            let Some(vk) = want(i) else { continue };
            if self.held[i].is_some() { continue; }
            if unsafe { RegisterHotKey(std::ptr::null_mut(), i as i32 + 1, MOD_NOREPEAT | if i == PART { MOD_SHIFT } else { 0 }, vk) } != 0 { self.held[i] = Some(vk); }
            else {
                let name = if i == PART { format!("Shift + {}", c.keys[SHOT]) } else { c.keys[i].clone() };
                if !self.taken.contains(&name) { failed(format!("{name} is used by another program")); }
                taken.push(name);
            }
        }
        // The other program let go of the key: "is used by another program" is no longer true.
        if !self.taken.is_empty() && taken.is_empty() { NEWS.lock().unwrap_or_else(|e| e.into_inner()).1.clear(); }
        self.taken = taken;
    }

    /// Holds clip and record with Shift and Ctrl too while a game runs. One that another program has is left to it.
    fn more_keys(&mut self) {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, UnregisterHotKey, MOD_NOREPEAT};
        let want = if self.game.is_some() { with_shift(self.held[CLIP], self.held[RECORD]) } else { vec![] };
        if want == self.more { return; }
        for (id, ..) in &self.more { unsafe { UnregisterHotKey(std::ptr::null_mut(), *id) }; }
        for (id, m, vk) in &want { unsafe { RegisterHotKey(std::ptr::null_mut(), *id, MOD_NOREPEAT | m, *vk) }; }
        self.more = want;
    }

    /// The game of what is in front. With a chat or the desktop in front of a game that runs, it is that game.
    fn game_now(&self) -> String {
        let front = files::game_of(&files::front_exe());
        if front != files::DESKTOP { return front; }
        self.game.as_ref().filter(|g| g.runs()).map_or(front, |g| files::game_of(&g.exe()))
    }

    fn press(&mut self, id: usize) {
        let which = id % 10; // with Shift or Ctrl it is the same key (`with_shift`)
        match which {
            SHOT | PART => {
                let game = files::game_of(&files::front_exe());
                std::thread::spawn(move || screenshot(which == PART, &game));
            }
            CLIP => self.clip(),
            RECORD => match &self.take {
                Some(t) if t.since.elapsed().is_ok_and(|d| d < TWICE) => {}
                Some(_) => self.stop("Recording saved"),
                // The first part is saved already, and the rest was about to go on.
                None if self.again.take().is_some() => pill::send(PillEvent::Filed { text: "Recording stopped".into() }),
                None => self.record(),
            },
            _ => {}
        }
    }

    fn clip(&mut self) {
        let seconds = self.cfg().seconds;
        let Some(s) = self.session.as_ref().filter(|s| s.has_picture()) else {
            return failed(if self.wanted() { "The clip buffer is not running yet" } else { "No game is running, so no clip was kept" }.into());
        };
        // A second press while a save runs would cut the same moment again.
        if SAVING.swap(true, Relaxed) { return; }
        let game = self.game_now();
        let bytes = s.clip(seconds);
        let when = chrono::Local::now().naive_local();
        std::thread::spawn(move || {
            match bytes.and_then(|b| video_file(&folder(true), Ok(&b), &game, when)) {
                Ok(p) => saved(p, "clip", "Clip saved", None),
                Err(e) => failed(e),
            }
            SAVING.store(false, Relaxed);
        });
    }

    fn record(&mut self) {
        let c = self.cfg();
        let game = self.game_now();
        let go = (|| {
            room(&home(), 2 << 30)?;
            // Clips have another picture: the recorder starts again with the one of a recording, and goes back after it.
            if self.session.as_mut().is_none_or(|s| !s.alive() || s.quality != c.take) {
                self.session = None;
                self.session = Some(Session::start(c.take, true, self.seconds())?);
            }
            let path = temp("ts")?;
            let path = path.with_file_name(format!("{}~{game}.ts", path.file_stem().unwrap_or_default().to_string_lossy()));
            self.session.as_ref().ok_or("The recorder did not start")?.record(&path)?;
            Ok::<_, String>(path)
        })();
        match go {
            Ok(path) => {
                self.take = Some(Take { since: SystemTime::now(), path, game });
                pill::send(PillEvent::Filed { text: "Recording".into() });
            }
            Err(e) => failed(e),
        }
    }

    fn stop(&mut self, note: &'static str) {
        let Some(t) = self.take.take() else { return };
        if let Some(s) = &self.session { s.record_stop(); }
        if !self.wanted() { self.session = None; }
        finish(t.path, t.game, t.since, note);
    }

    /// Seconds to keep in memory. A recording alone needs only the start of its first picture.
    fn seconds(&self) -> u32 { let c = self.cfg(); if c.on[CLIP] { c.seconds } else { 5 } }

    /// True while the last seconds have to be kept: the switch is on and, when he asked for it, a game runs.
    fn wanted(&self) -> bool { let c = self.cfg(); c.on[CLIP] && (!c.games || self.game.is_some()) }

    /// Keeps the recorder in step with the switches: starts it, restarts it when it dies or the screen changes.
    fn supervise(&mut self) {
        let c = self.cfg();
        let look = self.checked.is_none_or(|t| t.elapsed() > Duration::from_secs(5));
        if look {
            self.checked = Some(Instant::now());
            if self.game.as_ref().is_some_and(|g| !g.runs()) { self.game = None; }
            if self.game.is_none() && (c.on[CLIP] || c.on[RECORD]) { self.game = files::front_game(); }
        }
        self.more_keys();
        if self.take.is_some() && !c.on[RECORD] { self.stop("Recording saved"); }
        if self.take.is_some() {
            let problem = self.session.as_ref().and_then(Session::record_error)
                // Its mp4 is written next to it, so as much as it holds has to stay free.
                .or_else(|| files::free(&temp_dir()).filter(|n| *n < self.take.as_ref().and_then(|t| t.path.metadata().ok()).map_or(0, |m| m.len()) + (700 << 20)).map(|_| "the disk is full".into()));
            if let Some(e) = problem {
                self.stop("Recording saved up to where it stopped");
                failed(format!("Recording stopped: {e}"));
            }
        }
        if self.again.is_some_and(|t| !c.on[RECORD] || t.elapsed() > AGAIN) { self.again = None; }
        let wanted = self.wanted() || self.again.is_some();
        if !wanted && self.take.is_none() {
            self.session = None;
            (self.fails, self.retry, self.cpu, self.mb) = (0, None, None, None);
            return;
        }
        let (quality, seconds) = (if self.again.is_some() { c.take } else { c.clip }, self.seconds());
        let mut dead = None;
        if let Some(s) = self.session.as_mut() {
            let stuck = s.stuck();
            if stuck || !s.alive() || (!s.has_picture() && s.started.elapsed() > Duration::from_secs(15)) {
                dead = Some((if stuck { "The picture stopped".into() } else { s.last_error() }, s.started.elapsed(), s.has_picture()));
            } else if self.take.is_none() && (s.quality != quality || s.seconds != seconds || (look && s.stale())) {
                self.session = None;
            } else if look && let Some((used, mb)) = s.usage() {
                let now = Instant::now();
                if let Some((before, at)) = self.last_use {
                    let cores = std::thread::available_parallelism().map_or(1, |n| n.get()) as f64;
                    self.cpu = Some(((used.saturating_sub(before)).as_secs_f64() / (now - at).as_secs_f64() / cores * 1000.0).round() / 10.0);
                }
                self.last_use = Some((used, now));
                self.mb = Some(mb >> 20);
            }
            if self.session.as_ref().is_some_and(|s| s.has_picture() && s.started.elapsed() > Duration::from_secs(20)) {
                // It runs again, as after the lock screen: "keeps stopping" is no longer true.
                if self.fails >= 4 { NEWS.lock().unwrap_or_else(|e| e.into_inner()).1.clear(); }
                self.fails = 0;
            }
        }
        if let Some((why, ran, picture)) = dead {
            if picture && self.take.is_some() {
                self.stop("Recording saved up to where it stopped");
                self.again = Some(Instant::now());
            }
            self.session = None;
            if let Some(t) = self.take.take() {
                let _ = std::fs::remove_file(&t.path); // empty: ffmpeg gave nothing
                failed(format!("Nothing was recorded. {why}"));
            }
            self.failure(&why, ran < Duration::from_secs(20));
        }
        if self.session.is_none() && self.retry.is_none_or(|t| Instant::now() >= t) && wanted {
            self.last_use = None;
            match Session::start(quality, true, seconds) {
                Ok(s) => self.session = Some(s),
                Err(e) => self.failure(&e, true),
            }
        }
        if self.again.is_some() && self.session.as_ref().is_some_and(Session::has_picture) {
            self.again = None;
            self.record();
        }
    }

    /// Waits longer after each quick failure (2 s up to 30 s), and says it once when it keeps happening.
    fn failure(&mut self, why: &str, quick: bool) {
        self.fails = if quick { self.fails + 1 } else { 1 };
        self.retry = Some(Instant::now() + Duration::from_secs((1u64 << self.fails.min(5)).min(30)));
        if self.fails == 4 { failed(format!("The recorder keeps stopping. {why}")); }
    }

    fn state(&self) -> Value {
        let c = self.cfg();
        let buffer = match &self.session {
            _ if !c.on[CLIP] => "off",
            _ if !self.wanted() => "waiting",
            Some(s) if s.has_picture() => "on",
            _ if self.fails >= 4 => "failed",
            _ => "starting",
        };
        let since = self.take.as_ref().map(|t| t.since.duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64));
        let news = NEWS.lock().unwrap_or_else(|e| e.into_inner());
        let last = news.0.as_ref().filter(|n| n.0.is_file()).map(|(p, kind, at, copied)| json!({ "path": p, "kind": kind, "at": at, "copied": copied }));
        json!({ "taken": self.taken, "buffer": buffer, "recording": since, "problem": news.1, "last": last, "cpu": self.cpu, "mb": self.mb })
    }
}

fn engine() {
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    let mut e = Engine::default();
    let mut seen: Option<Option<SystemTime>> = None;
    let mut told = String::new();
    let mut retried = Instant::now();
    let mut recovered = false;
    loop {
        unsafe {
            MsgWaitForMultipleObjects(0, std::ptr::null(), 0, 500, QS_ALLINPUT);
            let mut msg: MSG = std::mem::zeroed();
            while PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                if msg.message == WM_HOTKEY { e.press((msg.wParam as usize).wrapping_sub(1)); }
            }
        }
        let time = std::fs::metadata(crate::settings::path()).and_then(|m| m.modified()).ok();
        if seen != Some(time) {
            let new = read_cfg();
            // Read again in half a second when the file was busy or half edited.
            if new.is_some() { seen = Some(time); crate::pill::levels::look(); }
            if let Some(new) = new && e.cfg.as_ref() != Some(&new) {
                (e.cfg, e.fails, e.retry) = (Some(new), 0, None);
                NEWS.lock().unwrap_or_else(|x| x.into_inner()).1.clear();
                e.keys();
            }
        } else if !e.taken.is_empty() && retried.elapsed() > Duration::from_secs(10) {
            // The other program may have closed since.
            retried = Instant::now();
            e.keys();
        }
        // Only someone who turned capture on has leftovers to look for.
        if !recovered && e.cfg().on[RECORD] {
            recovered = true;
            recover();
        }
        e.supervise();
        let text = e.state().to_string();
        if text != told && crate::notes::write_atomic(&state_path(), &text).is_ok() { told = text; }
    }
}

/// Older versions kept what was copied in a folder of their own. That shelf is gone, so what it kept goes too.
fn empty_shelf(local: &Path) {
    let dir = local.join(r"LifeOSDesktop\clipboard");
    if dir.is_dir() { let _ = std::fs::remove_dir_all(dir); }
}

/// Called once by the background process.
pub fn start() {
    if let Some(local) = std::env::var_os("LOCALAPPDATA") { empty_shelf(Path::new(&local)); }
    let _ = std::thread::Builder::new().name("capture".into()).spawn(engine);
}

// ---- What the window asks ----

#[tauri::command(async)]
pub fn capture_state() -> Value {
    let c = read_cfg().unwrap_or_else(|| cfg(None));
    let state = crate::notes::read(&state_path()).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok());
    let running = crate::settings::lock_exists(crate::BACKGROUND_LOCK);
    json!({
        "settings": { "shot": c.on[SHOT], "clip": c.on[CLIP], "record": c.on[RECORD], "shot_key": c.keys[SHOT], "clip_key": c.keys[CLIP], "record_key": c.keys[RECORD], "seconds": c.seconds, "height": c.clip.height, "fps": c.clip.fps, "rate": c.clip.rate, "record_height": c.take.height, "record_fps": c.take.fps, "record_rate": c.take.rate, "shot_height": c.shot_height, "shot_kind": if c.jpg { "jpg" } else { "png" }, "clip_when": if c.games { "game" } else { "always" } },
        "keys": KEYS.iter().map(|k| k.0).collect::<Vec<_>>(),
        "running": running,
        "ffmpeg": crate::convert::tool("ffmpeg").is_some(),
        "state": state.filter(|_| running),
        "folders": { "shots": crate::captures::told("shots"), "clips": crate::captures::told("clips") },
        "cost": video::cost(c.clip, c.seconds),
        "weight": [video::weight(c.clip, c.seconds), video::weight(c.take, 60)],
    })
}

/// When the last file was saved, so an open Clips page can read the folder again.
#[tauri::command(async)]
pub fn capture_last() -> u64 {
    crate::notes::read(&state_path()).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).and_then(|v| v["last"]["at"].as_u64()).unwrap_or(0)
}

/// `path` as it really is, when it is a file inside `root`.
fn inside(root: &Path, path: &Path) -> Option<PathBuf> {
    let (r, p) = (root.canonicalize().ok()?, path.canonicalize().ok()?);
    (p.starts_with(&r) && p.is_file()).then(|| path.to_path_buf())
}

/// The file that a press on the pill, or "Open" on this page, wants to see on the Clips or Screenshots page. It is taken once.
static TO_OPEN: Mutex<Option<String>> = Mutex::new(None);

/// `path` as the Clips page writes it, when it is a file in one of its folders.
fn clip_in(roots: &[PathBuf], path: &Path) -> Option<String> { roots.iter().find_map(|r| inside(r, path)).map(|p| crate::library::text(&p)) }

/// The path after `--clip` in the arguments of a start.
fn clip_arg(args: impl IntoIterator<Item = String>) -> Option<PathBuf> { args.into_iter().skip_while(|a| a != "--clip").nth(1).map(Into::into) }

/// Keeps the file after `--clip`, from this program's own arguments or from a second start of it. True when there is one:
/// then an open window is told with `clip-open`.
pub fn keep_clip(args: impl IntoIterator<Item = String>) -> bool {
    let Some(p) = clip_arg(args).and_then(|p| clip_in(&folders(), &p)) else { return false };
    *TO_OPEN.lock().unwrap_or_else(|e| e.into_inner()) = Some(p);
    true
}

/// The clip, recording or screenshot to open on its page, one time.
#[tauri::command]
pub fn clip_to_open() -> Option<String> { TO_OPEN.lock().unwrap_or_else(|e| e.into_inner()).take() }

/// Files were hidden: what was said of the last saved one goes, on the pill and in capture.json. True when that one is a
/// screenshot and the clipboard still holds the picture that was copied as it was made.
pub(crate) fn forget(hidden: &[PathBuf]) -> bool {
    let Some(copied) = forget_in(&state_path(), hidden) else { return false };
    crate::pill::post::pill_unsay("saved".into());
    copied.is_some_and(|n| n == clipboard_number())
}
/// The number of the clipboard when that file was copied. None when the last saved file is another one.
fn forget_in(state: &Path, hidden: &[PathBuf]) -> Option<Option<u64>> {
    let mut v: Value = serde_json::from_str(&crate::notes::read(state).ok()?).ok()?;
    if !hidden.contains(&PathBuf::from(v["last"]["path"].as_str()?)) { return None; }
    let copied = v["last"]["copied"].as_u64();
    v["last"] = Value::Null;
    let _ = crate::notes::write_atomic(state, &v.to_string()); // the background writes it again, without a file that is not there
    Some(copied)
}

/// Windows counts every change of the clipboard.
fn clipboard_number() -> u64 { unsafe { windows_sys::Win32::System::DataExchange::GetClipboardSequenceNumber() }.into() }

/// The last saved file, when it is still in one of the folders.
fn last_file() -> Result<String, String> {
    let v: Value = serde_json::from_str(&crate::notes::read(&state_path())?).map_err(|e| e.to_string())?;
    let p = v["last"]["path"].as_str().ok_or("Nothing was saved yet")?;
    clip_in(&folders(), Path::new(p)).ok_or_else(|| "That file is not there any more".into())
}

/// Opens a capture folder, shows the last saved file in its folder, or keeps it for the page that shows it, which
/// this page goes to next. Names only: the page can open nothing else.
#[tauri::command(async)]
pub fn capture_open(what: String) -> Result<(), String> {
    let p = match what.as_str() {
        "shots" => folder(false),
        "clips" => folder(true),
        "show" => {
            use std::os::windows::process::CommandExt;
            // Explorer reads the quotes itself, so they go in as they are. A file name cannot hold one.
            return std::process::Command::new("explorer").raw_arg(format!("/select,\"{}\"", last_file()?.replace('/', "\\"))).spawn().map(|_| ()).map_err(|e| e.to_string());
        }
        "last" => {
            *TO_OPEN.lock().unwrap_or_else(|e| e.into_inner()) = Some(last_file()?);
            return Ok(());
        }
        _ => return Err(format!("Unknown place: {what}")),
    };
    std::fs::create_dir_all(&p).map_err(|e| e.to_string())?;
    std::process::Command::new("explorer").arg(p).spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_the_old_shelf_kept_goes_and_nothing_beside_it() {
        let local = std::env::temp_dir().join(format!("life-os-old-shelf-{}", std::process::id()));
        let (kept, beside) = (local.join(r"LifeOSDesktop\clipboard\pictures"), local.join(r"LifeOSDesktop\private.key"));
        std::fs::create_dir_all(&kept).unwrap();
        std::fs::write(kept.join("1.bin"), "x").unwrap();
        std::fs::write(&beside, "x").unwrap();
        super::empty_shelf(&local);
        super::empty_shelf(&local); // the next start finds nothing to do
        assert!(!local.join(r"LifeOSDesktop\clipboard").exists() && beside.exists());
        let _ = std::fs::remove_dir_all(&local);
    }

    #[test]
    fn a_hidden_file_is_no_longer_the_last_one() {
        use crate::hide::tests::{home, job, SHOT};
        let h = home("capture");
        let (file, state) = (h.place(SHOT, false), h.thumbs.join("capture.json"));
        let roots = [h.clips.clone(), h.shots.clone()];
        crate::notes::write_atomic(&state, &json!({ "buffer": "on", "last": { "path": file, "kind": "shot", "at": 5, "copied": 77 } }).to_string()).unwrap();
        NEWS.lock().unwrap().0 = Some((file.clone(), "shot", 5, Some(77)));
        assert!(Engine::default().state()["last"]["path"].is_string() && clip_in(&roots, &file).is_some());
        crate::hide::shift(&h, job(true, &[SHOT])).unwrap();
        // The pill, the page in Settings and "Show in folder" ask these three.
        assert!(Engine::default().state()["last"].is_null() && clip_in(&roots, &file).is_none() && clip_in(&roots, &h.place(SHOT, true)).is_none());
        assert_eq!(forget_in(&state, &[h.place(crate::hide::tests::CLIP, false)]), None, "another file was hidden");
        assert_eq!(forget_in(&state, &[file]), Some(Some(77)));
        let left = crate::notes::read(&state).unwrap();
        assert!(!left.contains("secret") && left.contains("buffer"), "{left}");
        NEWS.lock().unwrap().0 = None;
    }

    #[test]
    fn capture_settings_are_checked_and_off_until_turned_on() {
        let c = cfg(None);
        assert_eq!((c.on, c.seconds, c.clip, c.take, c.shot_height, c.jpg), ([false; 3], 30, Quality { height: 1080, fps: 30, rate: 100 }, Quality { height: 1080, fps: 30, rate: 100 }, 0, false));
        assert_eq!(c.keys, ["F7", "F8", "F9"].map(String::from));
        assert!(valid_settings(&json!({ "clip": true, "clip_key": "Pause", "seconds": 120, "height": 0, "fps": 60 })));
        // A recording has a picture of its own, and until then the one that both had.
        let own = json!({ "height": 720, "rate": 50, "record_height": 1440, "record_fps": 60, "record_rate": 200, "shot_height": 1080, "shot_kind": "jpg" });
        assert!(valid_settings(&own));
        let c = cfg(Some(&own));
        assert_eq!((c.clip, c.take, c.shot_height, c.jpg), (Quality { height: 720, fps: 30, rate: 50 }, Quality { height: 1440, fps: 60, rate: 200 }, 1080, true));
        assert_eq!(cfg(Some(&json!({ "height": 0, "fps": 60 }))).take, Quality { height: 0, fps: 60, rate: 100 });
        for bad in [json!({ "clip_key": "A" }), json!({ "seconds": 31 }), json!({ "height": 999 }), json!({ "rate": 1000 }), json!({ "shot_kind": "exe" }), json!({ "other": true }), json!({ "shot": "yes" }), json!({ "shot_key": "F8" }), json!({ "clip_when": "never" }), json!(true)] {
            assert!(!valid_settings(&bad), "{bad}");
        }
    }

    #[test]
    fn a_broken_file_keeps_the_old_settings_and_a_wild_value_counts_as_none() {
        assert_eq!(from_text(""), Some(cfg(None)));
        assert_eq!(from_text(r#"{ "capture": { "clip": tr"#), None);
        let good = from_text(r#"{ "capture": { "clip": true, "clip_when": "always" } }"#).unwrap();
        assert!(good.on[CLIP] && !good.games && cfg(None).games);
        assert_eq!(from_text(r#"{ "capture": { "clip": true, "clip_when": "always", "mic": false } }"#), Some(good), "an old file with the microphone off still counts");
        assert_eq!(from_text(r#"{ "capture": { "clip": true, "seconds": 100000 } }"#), Some(cfg(None)));
    }

    #[test]
    fn a_recording_from_before_is_kept_and_a_half_video_goes() {
        let d = std::env::temp_dir().join(format!("lifeos-left-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let own = format!("20260101-100000-{}-0", std::process::id());
        for (name, text) in [("20260101-100000-1-0.ts", "x"), ("20260101-100000-1-1.ts", ""), ("20260101-100000-1-2.part", "x"), ("20260101-100000-1-3.mp4", "x")] { std::fs::write(d.join(name), text).unwrap(); }
        for kind in ["ts", "part"] { std::fs::write(d.join(format!("{own}.{kind}")), "x").unwrap(); }
        let got = leftovers(&d);
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(got, (vec![d.join("20260101-100000-1-0.ts")], vec![d.join("20260101-100000-1-2.part")]), "not what this very run still writes, and not a whole video");
    }

    #[test]
    fn running_and_ducking_do_not_stop_a_key_and_a_saved_part_keeps_its_game() {
        assert!(with_shift(None, None).is_empty());
        let both = with_shift(Some(0x77), Some(0x78));
        for (id, _, vk) in &both { assert_eq!((id % 10 - 1) as usize, if *vk == 0x77 { CLIP } else { RECORD }); }
        let mut ids: Vec<i32> = both.iter().map(|k| k.0).chain(1..=4).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 6 + 4, "no number twice");
        assert_eq!(game_in(Path::new(r"C:\x\20261224-101010-7-3~Tom's ~ Game.ts")), "Tom's ~ Game");
        assert_eq!(game_in(Path::new(r"C:\x\20261224-101010-7-3.ts")), files::DESKTOP);
        // Without clips only the start of the first picture is kept in memory.
        let e = |v: Value| Engine { cfg: Some(cfg(Some(&v))), ..Default::default() }.seconds();
        assert_eq!((e(json!({ "record": true, "seconds": 120 })), e(json!({ "clip": true, "seconds": 120 }))), (5, 120));
    }

    #[test]
    fn only_a_file_inside_the_folder_opens() {
        let d = std::env::temp_dir().join(format!("lifeos-pc-open-{}", std::process::id()));
        std::fs::create_dir_all(d.join("Clips")).unwrap();
        std::fs::write(d.join("Clips/a.mp4"), "a").unwrap();
        std::fs::write(d.join("b.txt"), "b").unwrap();
        assert!(inside(&d.join("Clips"), &d.join("Clips/a.mp4")).is_some());
        assert!(inside(&d.join("Clips"), &d.join("Clips/../b.txt")).is_none());
        assert!(inside(&d.join("Clips"), &d.join("Clips")).is_none());
        // What the pill hands over: a file of either folder, written as the Clips page writes it, and nothing else.
        let roots = [d.join("Clips"), d.join("Shots")];
        std::fs::create_dir_all(&roots[1]).unwrap();
        std::fs::write(roots[1].join("s ã.png"), "s").unwrap();
        assert_eq!(clip_in(&roots, &roots[1].join("s ã.png")), Some(crate::library::text(&roots[1].join("s ã.png"))));
        assert!(!clip_in(&roots, &d.join("Clips/a.mp4")).unwrap().contains('\\'));
        for bad in [d.join("b.txt"), d.join("Clips/../b.txt"), d.join("Clips/gone.mp4"), PathBuf::new()] { assert_eq!(clip_in(&roots, &bad), None); }
        let args = |a: &[&str]| clip_arg(a.iter().map(|s| s.to_string()));
        assert_eq!(args(&["life-os.exe", "--ui", "--go", "/photos/clips", "--clip", "C:/a b.mp4"]), Some("C:/a b.mp4".into()));
        assert_eq!((args(&["life-os.exe", "--ui"]), args(&["life-os.exe", "--clip"])), (None, None));
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// The real screen and sound, into a temp folder that is deleted again:
    /// `cargo test capture_on_this_machine -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn capture_on_this_machine() {
        let root = std::env::temp_dir().join(format!("lifeos-pc-live-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let probe = |p: &Path| {
            let o = std::process::Command::new(crate::convert::tool("ffprobe").unwrap()).args(["-v", "error", "-show_entries", "stream=codec_name,width,height,avg_frame_rate:format=duration,size", "-of", "compact"]).arg(p).output().unwrap();
            println!("{}", String::from_utf8_lossy(&o.stdout));
            // The mean brightness of the first frame: 16 is black in this range.
            let o = std::process::Command::new(crate::convert::tool("ffmpeg").unwrap()).args(["-hide_banner", "-i"]).arg(p).args(["-frames:v", "1", "-vf", "format=yuv420p,signalstats,metadata=print", "-f", "null", "-"]).output().unwrap();
            for l in String::from_utf8_lossy(&o.stderr).lines().filter(|l| l.contains("signalstats.YAVG") || l.contains("signalstats.YMAX")) { println!("{}", l.rsplit(' ').next().unwrap()); }
        };
        let t = Instant::now();
        let picture = shot::grab().unwrap();
        println!("screen taken in {} ms", t.elapsed().as_millis());
        let shot = picture_file(&root, &picture, false, files::DESKTOP, chrono::Local::now().naive_local()).unwrap();
        println!("screenshot saved in {} ms, {} KB", t.elapsed().as_millis(), shot.metadata().unwrap().len() / 1024);
        probe(&shot);

        let mut s = Session::start(Quality { height: 1080, fps: 30, rate: 100 }, false, 30).unwrap();
        println!("encoder {:?}", video::encoder().unwrap());
        std::thread::sleep(Duration::from_secs(5));
        assert!(s.alive() && s.has_picture(), "ffmpeg: {}", s.last_error());
        let (used, at) = (s.usage().unwrap(), Instant::now());
        std::thread::sleep(Duration::from_secs(20));
        let now = s.usage().unwrap();
        let cores = std::thread::available_parallelism().unwrap().get() as f64;
        println!("idle: cpu {:.2}% of the processor, {} MB, buffer {} MB, pid {}", (now.0 - used.0).as_secs_f64() / at.elapsed().as_secs_f64() / cores * 100.0, now.1 >> 20, (30 + 10) * (8160 * 125) * 5 / 4 >> 20, std::process::id());
        let bytes = s.clip(10).unwrap();
        let t = Instant::now();
        let clip = video_file(&root, Ok(&bytes), files::DESKTOP, chrono::Local::now().naive_local()).unwrap();
        println!("clip of 10 s saved in {} ms, {} KB", t.elapsed().as_millis(), clip.metadata().unwrap().len() / 1024);
        probe(&clip);
        let ts = root.join("r.ts");
        s.record(&ts).unwrap();
        std::thread::sleep(Duration::from_secs(6));
        assert_eq!(s.record_error(), None);
        assert_eq!(s.record_stop(), Some(ts.clone()));
        let rec = video_file(&root, Err(&ts), "Some Game", chrono::Local::now().naive_local()).unwrap();
        println!("recording of 6 s");
        probe(&rec);
        drop(s);
        std::fs::remove_dir_all(&root).unwrap();
    }
}
