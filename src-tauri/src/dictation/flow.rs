//! The microphone of the Brain dump (Plan > Brain dump): one press starts it, and it listens until the next one, for an hour if need be.
//! After each breath the words of that breath come to the page. No key, no pill, no clipboard.
//!
//! One talk is three files in `%LOCALAPPDATA%\LifeOSDesktop\talking\dump`. The window writes `<name>.sound` (bare 16 kHz, 16 bits, 2 MB a minute)
//! and `<name>.end`, which says why it ended. Whoever has the speech model reads along and writes `<name>.said`, one line for each part of
//! speech: that is the background process, or the window itself without one. The page takes the lines and says when they are in its file:
//! only then the three go (`dump_forget`). So a crash on either side loses nothing: the next reader goes on where the last line ends.

use super::*;
use crate::notes::{lock_here, take};
use serde::{Deserialize, Serialize};
use std::io::{Read, Seek, SeekFrom};
use std::sync::atomic::AtomicU32;
use tauri::Emitter;

/// Speech this long becomes words at its next pause. Shorter speech waits for a breath.
const SPEECH: usize = RATE as usize * 6;
const BREATH: usize = RATE as usize * 6 / 5;
/// After this much quiet the words begin on a new line.
const PAUSE: usize = RATE as usize * 4;
/// Sound that is kept for speech that is not over. The VAD ends a speech after 20 s.
const BACK: usize = RATE as usize * 30;
/// A microphone that nobody talks to goes off by itself.
const FORGOTTEN: Duration = Duration::from_secs(15 * 60);
/// The names of the talks at the stove begin so ("next", "timer": Meals, hands free). They are no brain dump and nobody keeps them.
const COOK: &str = "0-";
/// A roast can stand for an hour before the next word.
const ROAST: Duration = Duration::from_secs(3 * 60 * 60);

/// One line of `<name>.said`. `to`: the sound up to this sample is in the words so far. `over`: nothing comes after it.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Said { pub text: String, /** begins a new line */ pub fresh: bool, to: usize, #[serde(default)] over: bool }

fn dir() -> PathBuf { keep::dir().join("dump") }
fn file(dir: &Path, name: &str, kind: &str) -> PathBuf { dir.join(format!("{name}.{kind}")) }
fn is_name(n: &str) -> bool { !n.is_empty() && n.len() <= 40 && n.bytes().all(|b| b.is_ascii_digit() || b == b'-') }

/// The whole lines. One that a crash cut in half is none.
fn lines(dir: &Path, name: &str) -> Vec<Said> {
    let text = std::fs::read(file(dir, name, "said")).unwrap_or_default();
    text.split(|b| *b == b'\n').filter_map(|l| serde_json::from_slice(l).ok()).collect()
}
fn write_line(to: &mut std::fs::File, s: &Said) -> std::io::Result<()> {
    let mut l = serde_json::to_vec(s)?;
    l.push(b'\n');
    to.write_all(&l)
}

// ---- Sound into parts ----

struct Part { sound: Vec<f32>, voice: usize, fresh: bool, to: usize }

/// Cuts endless sound into parts at its pauses, and forgets what is cut.
#[derive(Default)]
struct Cutter {
    audio: Vec<f32>,
    /// The sample that `audio` begins with.
    base: usize,
    kept: usize,
    /// Where the last speech ended.
    spoke: usize,
    speech: Vec<f32>,
    voice: usize,
    fresh: bool,
}

impl Cutter {
    fn len(&self) -> usize { self.base + self.audio.len() }

    /// `spans`: the speech that ended by now, from sample to sample.
    fn hear(&mut self, sound: &[f32], spans: &[(usize, usize)]) -> Option<Part> {
        self.audio.extend_from_slice(sound);
        for &s in spans { self.add(s, false); }
        let due = self.speech.len() >= SPEECH || (!self.speech.is_empty() && self.len().saturating_sub(self.spoke) > BREATH);
        let part = due.then(|| self.part());
        let cut = self.kept.max(self.len().saturating_sub(BACK));
        self.audio.drain(..cut.saturating_sub(self.base));
        self.base = self.base.max(cut);
        part
    }

    /// The talk is over: nothing after the last speech is left out.
    fn finish(&mut self, spans: &[(usize, usize)]) -> Option<Part> {
        for (i, &s) in spans.iter().enumerate() { self.add(s, i + 1 == spans.len()); }
        (!self.speech.is_empty()).then(|| self.part())
    }

    fn add(&mut self, span: (usize, usize), last: bool) {
        let len = self.len();
        let (start, end) = within(span, len);
        if self.speech.is_empty() { self.fresh = self.spoke > 0 && start.saturating_sub(self.spoke) > PAUSE; }
        let (from, to) = with_edges(start, if last { len } else { end }, self.kept, len);
        let from = from.max(self.base);
        if from < to { self.speech.extend_from_slice(&self.audio[from - self.base..to - self.base]); }
        self.voice += end - start;
        (self.kept, self.spoke) = (to, end);
    }

    fn part(&mut self) -> Part { Part { sound: std::mem::take(&mut self.speech), voice: std::mem::take(&mut self.voice), fresh: self.fresh, to: self.kept } }
}

/// What finds speech and makes words of it.
trait Ears {
    /// The speech that ended with this sound; at the end, with `None`, also the one that is open.
    fn spans(&mut self, sound: Option<&[f32]>) -> Vec<(usize, usize)>;
    fn words(&mut self, sound: Vec<f32>, voice: usize) -> Option<String>;
}
impl Ears for Engine {
    fn spans(&mut self, sound: Option<&[f32]>) -> Vec<(usize, usize)> {
        let vad = &mut self.1.vad;
        match sound { Some(s) => vad.accept(s), None => vad.flush() }
        std::iter::from_fn(|| vad.pop()).map(|(at, s)| (at, at + s.len())).collect()
    }
    fn words(&mut self, sound: Vec<f32>, voice: usize) -> Option<String> {
        HEARD.store(now_secs(), Relaxed); // the model stays in RAM
        wake();
        self.1.speech = sound;
        self.1.decode_part(&self.0);
        let raw = std::mem::take(&mut self.1.segs).join(" ");
        finish_text(&raw, voice as f32 / RATE as f32, false)
    }
}

// ---- The side with the model ----

fn reader(name: &str) -> *mut std::ffi::c_void { lock_here(&format!("LifeOSDesktop-dump-reads-{name}")) }
fn talker(name: &str) -> *mut std::ffi::c_void { lock_here(&format!("LifeOSDesktop-dump-talks-{name}")) }

/// Asked by a window (`post`): reads along with a talk of its own. False when that is no name of ours.
pub fn hear(name: &str) -> bool {
    if !is_name(name) { return false; }
    let name = name.to_string();
    std::thread::spawn(move || {
        let dir = dir();
        // The window holds this one while it listens. When it is free, the window is gone, and so is the rest of the talk.
        let alone = { let t = talker(&name) as usize; move || take(t as _, 0).is_some() };
        read_along(&dir, &name, alone, load);
    });
    true
}

/// Turns the sound of a talk into lines until it is over. One reader at a time, and it goes on where the last one stopped.
fn read_along<E: Ears>(dir: &Path, name: &str, alone: impl Fn() -> bool, load: impl FnOnce() -> Result<E, String>) {
    let Some(_one) = take(reader(name), 0) else { return };
    let had = lines(dir, name);
    if had.last().is_some_and(|l| l.over) { return; }
    let from = had.last().map_or(0, |l| l.to);
    let Ok(mut sound) = std::fs::File::open(file(dir, name, "sound")) else { return };
    let mut ears = match load() {
        Ok(e) => { let _ = std::fs::remove_file(file(dir, name, "fault")); e }
        Err(e) => { log(&format!("brain dump: {e}")); let _ = std::fs::write(file(dir, name, "fault"), e); return; }
    };
    // Written anew: a line that a crash cut in half would spoil the next one.
    let Ok(mut said) = std::fs::File::create(file(dir, name, "said")) else { return };
    let put = |said: &mut std::fs::File, l: &Said| write_line(said, l).map_err(|e| log(&format!("brain dump: {e}"))).is_ok();
    if !had.iter().all(|l| put(&mut said, l)) || sound.seek(SeekFrom::Start(from as u64 * 2)).is_err() { return; }
    let (mut cut, mut half, mut to, mut looked) = (Cutter::default(), vec![], from, Instant::now());
    let write = |ears: &mut E, part: Option<Part>, said: &mut std::fs::File, to: &mut usize| {
        let Some(p) = part else { return true };
        *to = from + p.to;
        let Some(text) = ears.words(p.sound, p.voice) else { return true };
        put(said, &Said { text, fresh: p.fresh, to: *to, over: false })
    };
    loop {
        // Asked before the sound is read: what stands there then is all of it.
        let over = file(dir, name, "end").exists() || (looked.elapsed() > Duration::from_secs(2) && { looked = Instant::now(); alone() });
        let _ = sound.read_to_end(&mut half);
        let whole = half.len() / 2 * 2;
        let new: Vec<f32> = half.drain(..whole).collect::<Vec<_>>().chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.0).collect();
        for piece in new.chunks(RATE as usize / 10) {
            let spans = ears.spans(Some(piece));
            let part = cut.hear(piece, &spans);
            if !write(&mut ears, part, &mut said, &mut to) { return; } // the disk is full: the sound stays, and the next reader tries again
        }
        if over {
            let spans = ears.spans(None);
            let part = cut.finish(&spans);
            if write(&mut ears, part, &mut said, &mut to) { put(&mut said, &Said { over: true, to, ..Said::default() }); }
            return;
        }
        std::thread::sleep(Duration::from_millis(80));
    }
}

/// Sees to it that somebody reads along: the background process, else this one.
fn tend(dir: &Path, name: &str) {
    if lines(dir, name).last().is_some_and(|l| l.over) || !file(dir, name, "sound").exists() || crate::apps::PRETEND.load(Relaxed) { return; }
    // A model that did not load is tried again after a while, not at every look.
    if std::fs::metadata(file(dir, name, "fault")).and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|a| a.as_secs() < 20)) { return; }
    if take(reader(name), 0).is_none() { return; } // it is free again at once, for the one who comes
    if !crate::pill::post::post(&serde_json::json!({ "dump": name })) { hear(name); }
}

// ---- The side with the microphone ----

struct Talk { name: String, tx: Sender<Msg>, thread: JoinHandle<()> }
static TALK: Mutex<Option<Talk>> = Mutex::new(None);
fn talk() -> std::sync::MutexGuard<'static, Option<Talk>> { TALK.lock().unwrap_or_else(PoisonError::into_inner) }
/// The talk that listens now.
fn listens(name: &str) -> bool { talk().as_ref().is_some_and(|t| t.name == name && !t.thread.is_finished()) }

/// Writes the sound until the stop. What it gives is why it ended.
fn listen(rx: Receiver<Msg>, tx: Sender<Msg>, mut mic: (mic::Mic, Option<Resampler>), mut sound: std::fs::File, said: PathBuf, forgotten: Duration, level: impl Fn(f32) + Send + Clone + 'static) -> &'static str {
    let (mut synced, mut spoke) = (Instant::now(), Instant::now());
    loop {
        match rx.recv_timeout(Duration::from_secs(5)) {
            Ok(Msg::Audio(id, samples)) if id == mic.0.id => {
                let new = match &mut mic.1 { Some(r) => r.run(&samples), None => samples };
                let bytes: Vec<u8> = new.iter().flat_map(|s| ((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()).collect();
                if let Err(e) = sound.write_all(&bytes) { log(&format!("brain dump: {e}")); return "disk"; }
                if synced.elapsed() < Duration::from_secs(10) { continue; }
                synced = Instant::now();
                let _ = sound.sync_data();
                if let Some(ago) = std::fs::metadata(&said).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()) { spoke = spoke.max(Instant::now().checked_sub(ago).unwrap_or(spoke)); }
                if spoke.elapsed() > forgotten { return "quiet"; }
            }
            // Unplugged, or another one is the default now: it goes on with that one.
            Ok(Msg::MicLost(id)) if id == mic.0.id => {
                let again = (0..4).find_map(|n| {
                    std::thread::sleep(Duration::from_millis(n * 500));
                    open_mic(&tx, level.clone()).and_then(|m| m.0.start(Instant::now()).map(|()| m)).map_err(|e| log(&e)).ok()
                });
                match again { Some(m) => mic = m, None => return "mic" }
            }
            Ok(Msg::Key(_)) | Err(RecvTimeoutError::Disconnected) => { drop(mic); let _ = sound.sync_data(); return "stop"; }
            _ => {}
        }
    }
}

/// A test start never opens the microphone: a made-up loudness and the same words each time.
fn pretend(rx: Receiver<Msg>, said: PathBuf, cook: bool, level: impl Fn(f32)) -> &'static str {
    let Ok(mut f) = std::fs::File::create(said) else { return "disk" };
    let all = if cook { ["Next.", "I like this song very much.", "Timer."] } else { ["The save button on the trip page does nothing.", "I need to buy new running shoes.", "What if the calendar had a week of the moon?"] };
    let mut all = all.into_iter();
    for n in 1u32.. {
        match rx.recv_timeout(Duration::from_millis(50)) {
            Err(RecvTimeoutError::Timeout) => {
                level((n as f32 / 4.0).sin().abs());
                if n % 12 == 0 && let Some(t) = all.next() { let _ = write_line(&mut f, &Said { text: t.into(), fresh: n > 24, ..Said::default() }); }
            }
            _ => break,
        }
    }
    let _ = write_line(&mut f, &Said { over: true, ..Said::default() });
    "stop"
}

/// Starts to listen, and gives the name of the talk. While it listens the page hears the loudness from 0 to 1 as `dump-mic`.
#[tauri::command(async)]
pub fn dump_mic_start(app: tauri::AppHandle) -> Result<String, String> { start(app, false) }

/// The same for a recipe that is being cooked. It is read with `dump_heard`, stopped with `dump_mic_stop`, and `dump_forget` throws it away.
#[tauri::command(async)]
pub fn cook_mic_start(app: tauri::AppHandle) -> Result<String, String> { start(app, true) }

fn start(app: tauri::AppHandle, cook: bool) -> Result<String, String> {
    let mut now = talk();
    if let Some(t) = now.as_ref().filter(|t| !t.thread.is_finished()) {
        if t.name.starts_with(COOK) == cook { return Ok(t.name.clone()); } // the page was loaded again
        return Err(if cook { "The brain dump is listening. Stop it first." } else { "Your recipe is listening. Close it first." }.into());
    }
    static N: AtomicU32 = AtomicU32::new(0);
    let (dir, name) = (dir(), format!("{}{}-{}-{}", if cook { COOK } else { "" }, now_secs(), std::process::id(), N.fetch_add(1, Relaxed)));
    if cook { for old in names(&dir).filter(|n| n.starts_with(COOK)) { forget(&dir, &old); } } // what a crash left
    let level = move |l: f32| { let _ = app.emit("dump-mic", l); };
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let sound = std::fs::File::create(file(&dir, &name, "sound")).map_err(|e| e.to_string())?;
    let clear = |e: String| { let _ = std::fs::remove_file(file(&dir, &name, "sound")); e };
    let (tx, rx) = channel();
    let (own, called, ended) = (tx.clone(), name.clone(), file(&dir, &name, "end"));
    let said = file(&dir, &name, "said");
    let thread = if crate::apps::PRETEND.load(Relaxed) {
        std::thread::spawn(move || { let _ = std::fs::write(ended, pretend(rx, said, cook, level)); })
    } else {
        if !model_dir().is_dir() { return Err(clear("The speech model is not on this PC. PC, Settings, shows its folder.".into())); }
        let mic = open_mic(&tx, level.clone()).and_then(|m| m.0.start(Instant::now()).map(|()| m)).map_err(clear)?;
        let dir = dir.clone();
        std::thread::spawn(move || {
            let _mine = take(talker(&called), 0); // first: a reader that finds it free takes the talk for ended
            tend(&dir, &called);
            let why = listen(rx, own, mic, sound, said, if cook { ROAST } else { FORGOTTEN }, level);
            log(&format!("brain dump ended: {why}"));
            let _ = std::fs::write(ended, why);
        })
    };
    *now = Some(Talk { name: name.clone(), tx, thread });
    Ok(name)
}

/// Stops listening. The last words come a moment later, with `dump_heard`.
#[tauri::command(async)]
pub fn dump_mic_stop() {
    let Some(t) = talk().take() else { return };
    let _ = t.tx.send(Msg::Key(Cmd::Stop));
    let _ = t.thread.join();
}

/// `on`: it listens. `over`: all its words are there. `why`: what ended it. `fault`: why no words come; the sound is safe meanwhile.
#[derive(Serialize, Debug, Default, PartialEq)]
pub struct Heard { lines: Vec<Said>, on: bool, over: bool, why: String, fault: String, gone: bool }

fn heard(dir: &Path, name: &str, from: usize, on: bool) -> Heard {
    let all = lines(dir, name);
    let over = all.last().is_some_and(|l| l.over);
    let why = std::fs::read_to_string(file(dir, name, "end")).unwrap_or_default();
    let fault = std::fs::read_to_string(file(dir, name, "fault")).unwrap_or_default();
    Heard { gone: !on && !file(dir, name, "sound").exists(), lines: all.into_iter().filter(|l| !l.over).skip(from).collect(), on, over, why, fault }
}

/// The words of a talk after the first `from` lines.
#[tauri::command(async)]
pub fn dump_heard(name: String, from: usize) -> Result<Heard, String> {
    if !is_name(&name) { return Err("There is no such talk".into()); }
    let dir = dir();
    tend(&dir, &name);
    Ok(heard(&dir, &name, from, listens(&name)))
}

fn names(dir: &Path) -> impl Iterator<Item = String> {
    std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "sound")).filter_map(|p| Some(p.file_stem()?.to_str()?.to_string())).filter(|n| is_name(n))
}
/// The sound goes last: while it is there the talk is still known.
fn forget(dir: &Path, name: &str) { for kind in ["end", "fault", "said", "sound"] { keep::remove(&file(dir, name, kind)); } }

/// The talks whose words may not be on a page yet, the oldest first: the one that listens, and what a crash or a close cut off.
#[tauri::command(async)]
pub fn dump_left() -> Vec<String> {
    let mut all: Vec<String> = names(&dir()).filter(|n| !n.starts_with(COOK)).collect();
    all.sort();
    all
}

/// The words of this talk are in their file.
#[tauri::command(async)]
pub fn dump_forget(name: String) -> Result<(), String> {
    if !is_name(&name) || listens(&name) { return Err("It still listens".into()); }
    forget(&dir(), &name);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const S: usize = RATE as usize;

    /// Loud is speech, and it ends after 0.4 s of quiet, as with the real one. The words say how long the sound was.
    #[derive(Default)]
    struct Fake { at: usize, open: Option<usize>, loud: usize }
    impl Ears for Fake {
        fn spans(&mut self, sound: Option<&[f32]>) -> Vec<(usize, usize)> {
            let mut out = vec![];
            for s in sound.unwrap_or_default() {
                self.at += 1;
                if s.abs() > 0.1 { self.open.get_or_insert(self.at - 1); self.loud = self.at; }
                else if self.at - self.loud > S * 2 / 5 && let Some(a) = self.open.take() { out.push((a, self.loud)); }
            }
            if sound.is_none() && let Some(a) = self.open.take() { out.push((a, self.loud)); }
            out
        }
        fn words(&mut self, sound: Vec<f32>, _: usize) -> Option<String> { Some(format!("{}", sound.iter().filter(|s| s.abs() > 0.1).count() / S)) }
    }

    fn made(parts: &[(usize, bool)]) -> Vec<u8> { parts.iter().flat_map(|&(secs, loud)| std::iter::repeat_n(if loud { 16_000i16 } else { 0 }, secs * S)).flat_map(|s| s.to_le_bytes()).collect() }
    fn folder(name: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("life-os-dump-{name}-{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); d }
    fn said(d: &Path, n: &str) -> Vec<(String, bool)> { lines(d, n).into_iter().filter(|l| !l.over).map(|l| (l.text, l.fresh)).collect() }

    #[test]
    fn each_breath_becomes_a_line_and_a_long_pause_a_new_one() {
        let d = folder("breath");
        std::fs::write(file(&d, "1-1", "sound"), made(&[(2, true), (2, false), (3, true), (6, false), (1, true), (1, false), (15, true)])).unwrap();
        std::fs::write(file(&d, "1-1", "end"), "stop").unwrap();
        read_along(&d, "1-1", || false, || Ok(Fake::default()));
        let line = |t: &str, fresh| (t.to_string(), fresh);
        assert_eq!(said(&d, "1-1"), [line("2", false), line("3", false), line("1", true), line("15", false)], "all 21 s of speech, also the one that the stop cut");
        assert!(heard(&d, "1-1", 2, false).over);
        assert_eq!(heard(&d, "1-1", 2, false).lines.len(), 2);
        read_along(&d, "1-1", || false, || -> Result<Fake, String> { panic!("it is over") });
    }

    #[test]
    fn a_reader_goes_on_where_a_crash_stopped_the_last_one() {
        let d = folder("crash");
        let sound = [(3, true), (2, false), (4, true), (2, false), (5, true), (2, false)];
        std::fs::write(file(&d, "1-2", "sound"), made(&sound)).unwrap();
        read_along(&d, "1-2", || false, || -> Result<Fake, String> { Err("no model".into()) });
        assert_eq!((heard(&d, "1-2", 0, false).fault.as_str(), heard(&d, "1-2", 0, false).gone), ("no model", false), "the sound waits");
        // The first line was written, the second one only by half.
        let first = Said { text: "3".into(), fresh: false, to: 4 * S, over: false };
        std::fs::write(file(&d, "1-2", "said"), format!("{}\n{{\"text\":\"4", serde_json::to_string(&first).unwrap())).unwrap();
        std::fs::write(file(&d, "1-2", "end"), "").unwrap();
        read_along(&d, "1-2", || false, || Ok(Fake::default()));
        assert_eq!(said(&d, "1-2").into_iter().map(|l| l.0).collect::<Vec<_>>(), ["3", "4", "5"]);
        assert!(heard(&d, "1-2", 3, false).fault.is_empty() && heard(&d, "9-9", 0, false).gone);
    }

    #[test]
    fn a_talk_whose_window_is_gone_ends_by_itself() {
        let d = folder("gone");
        std::fs::write(file(&d, "1-3", "sound"), made(&[(2, true)])).unwrap();
        read_along(&d, "1-3", || true, || Ok(Fake::default()));
        assert!(heard(&d, "1-3", 0, false).over && said(&d, "1-3").len() == 1);
    }

    /// An hour of talk holds no more than the last half minute in memory.
    #[test]
    fn a_long_talk_does_not_grow() {
        let mut c = Cutter::default();
        let (loud, quiet) = (vec![0.5; S * 5], vec![0.0; S]);
        let mut words = 0;
        for n in 0..600 {
            assert!(c.hear(&loud, &[]).is_none_or(|p| { words += p.voice; true }));
            words += c.hear(&quiet, &[(n * 6 * S, (n * 6 + 5) * S)]).map_or(0, |p| p.voice);
            assert!(c.audio.len() <= BACK && c.speech.len() <= SPEECH * 2);
        }
        assert_eq!(words + c.finish(&[]).map_or(0, |p| p.voice), 600 * 5 * S);
        for _ in 0..60 { c.hear(&quiet, &[]); }
        assert!(c.audio.len() <= BACK, "nor does quiet");
        assert!(!is_name("../x") && !is_name("") && is_name("1800000000-812-0"));
    }

    /// With the real model: `LIFEOS_WAV=<file> cargo test flow::tests::a_file -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn a_file_becomes_lines() {
        let (samples, rate) = read_wav(Path::new(&std::env::var("LIFEOS_WAV").unwrap())).unwrap();
        let samples = if rate == RATE as u32 { samples } else { Resampler::new(rate).unwrap().run(&samples) };
        let d = folder("wav");
        std::fs::write(file(&d, "1-4", "sound"), samples.iter().flat_map(|s| ((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()).collect::<Vec<_>>()).unwrap();
        std::fs::write(file(&d, "1-4", "end"), "stop").unwrap();
        read_along(&d, "1-4", || false, load);
        for l in lines(&d, "1-4") { println!("{:>7.1} s {} {}", l.to as f32 / RATE as f32, if l.fresh { "|" } else { " " }, l.text); }
    }
}
