//! The microphone of the Jarvis page. It works in the window, on its own: one press starts, one press stops, and the words go
//! back to the page that asked and nowhere else. No key, no pill, no clipboard. It works with dictation off (`ON`).
//! The speech model is the one of the background process: this window writes the sound to a file while he talks, the background reads
//! along (`hear`) and gives the words back in a file. Only without a background does the window load a model of its own, with the first
//! press, and it goes some minutes after the last one.

use super::*;
use std::sync::atomic::{AtomicBool, AtomicU32};
use std::sync::MutexGuard;
use std::thread::spawn;
use tauri::Emitter;

type Words = Result<String, String>;

/// The microphone listens no longer than this. What it heard waits for the second press, which the page does itself then (mic-logic.ts).
const LONGEST: Duration = Duration::from_secs(300);

/// The one talk there is: a way to tell it something, and its words at the end.
static TALK: Mutex<Option<(Sender<Msg>, JoinHandle<Words>)>> = Mutex::new(None);
static ENGINE: Mutex<Option<Engine>> = Mutex::new(None);
/// The microphone is open and only its loudness counts, while Jarvis speaks: `jarvis_mic_go` lets the words in.
static HELD: AtomicBool = AtomicBool::new(false);
/// What is kept of the sound before that, so the first word of an interruption is not cut.
const BEFORE: usize = RATE as usize * 3 / 5;
/// Counts the talks: the model goes when no new one came for REST.
static TALKS: AtomicU32 = AtomicU32::new(0);

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> { m.lock().unwrap_or_else(PoisonError::into_inner) }

/// Loads a model of this window when it is not there: about 6 s.
fn with_engine<T>(run: impl FnOnce(&mut Engine) -> T) -> Result<T, String> {
    let mut engine = lock(&ENGINE);
    if engine.is_none() { *engine = Some(load()?); }
    Ok(run(engine.as_mut().unwrap()))
}

// ---- One talk between the two processes: `<name>.sound` grows while he talks, `<name>.end` says how it ended, `<name>.words` is the answer ----

fn far_dir() -> PathBuf { keep::dir().join("jarvis") }
fn far_file(dir: &Path, name: &str, kind: &str) -> PathBuf { dir.join(format!("{name}.{kind}")) }
fn is_name(n: &str) -> bool { !n.is_empty() && n.len() <= 40 && n.bytes().all(|b| b.is_ascii_digit() || b == b'-') }
fn clear(dir: &Path, name: &str) { for kind in ["sound", "end", "words"] { let _ = std::fs::remove_file(far_file(dir, name, kind)); } }

/// The side of the window.
struct Far { dir: PathBuf, name: String, file: std::fs::File }

impl Far {
    /// None when no background takes it, or the disk is full.
    fn start() -> Option<Far> {
        static N: AtomicU32 = AtomicU32::new(0);
        let (dir, name) = (far_dir(), format!("{}-{}", std::process::id(), N.fetch_add(1, Relaxed)));
        std::fs::create_dir_all(&dir).ok()?;
        clear(&dir, &name);
        let file = std::fs::File::create(far_file(&dir, &name, "sound")).ok()?;
        let far = Far { dir, name, file };
        if crate::pill::post::post(&serde_json::json!({ "hear": far.name })) { return Some(far); }
        let (dir, name) = (far.dir.clone(), far.name.clone());
        drop(far);
        clear(&dir, &name);
        None
    }
    /// False when the disk takes no more.
    fn add(&mut self, sound: &[f32]) -> bool { self.file.write_all(&sound.iter().flat_map(|s| s.to_le_bytes()).collect::<Vec<_>>()).is_ok() }
    fn end(&self, how: &str) -> bool { std::fs::write(far_file(&self.dir, &self.name, "end"), how).is_ok() }
    /// The answer. None when the background went away meanwhile.
    fn words(&self) -> Option<Words> {
        if !self.end("words") { return None; }
        let t = Instant::now();
        while t.elapsed() < Duration::from_secs(120) {
            if let Some(w) = std::fs::read(far_file(&self.dir, &self.name, "words")).ok().and_then(|b| serde_json::from_slice(&b).ok()) { return Some(w); }
            if t.elapsed().as_secs() % 2 == 1 && crate::pill::post::background().is_none() { return None; }
            std::thread::sleep(Duration::from_millis(25));
        }
        None
    }
}
impl Drop for Far {
    /// The background holds the sound a moment longer after a talk that was thrown away: it clears up itself then.
    fn drop(&mut self) { let _ = self.end("nothing"); for kind in ["sound", "words"] { let _ = std::fs::remove_file(far_file(&self.dir, &self.name, kind)); } }
}

/// The side of the background: a window starts to listen, and wants the words of `name`. False when that is no name of ours.
pub fn hear(name: &str) -> bool {
    if !ON || !is_name(name) { return false; }
    let name = name.to_string();
    spawn(move || {
        let dir = far_dir();
        // What a crash left behind.
        for e in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            if e.metadata().and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|a| a.as_secs() > 3600)) { let _ = std::fs::remove_file(e.path()); }
        }
        let words = read_along(&dir, &name, load);
        if let Some(w) = words {
            let (part, whole) = (far_file(&dir, &name, "part"), far_file(&dir, &name, "words"));
            let _ = std::fs::write(&part, serde_json::to_vec(&w).unwrap_or_default()).and_then(|()| std::fs::rename(&part, &whole));
            let t = Instant::now(); // the window takes them, then it says so
            while whole.exists() && t.elapsed() < Duration::from_secs(10) { std::thread::sleep(Duration::from_millis(50)); }
        }
        clear(&dir, &name);
    });
    true
}

/// Whole numbers of 4 bytes only: the last one may be half written.
fn tail(file: &mut impl std::io::Read, half: &mut Vec<u8>) -> Vec<f32> {
    let _ = file.read_to_end(half);
    let whole = half.len() / 4 * 4;
    half.drain(..whole).collect::<Vec<_>>().chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect()
}

/// None when the talk was thrown away, or when nobody ends it.
fn read_along(dir: &Path, name: &str, load: impl FnOnce() -> Result<Engine, String>) -> Option<Words> {
    let mut file = std::fs::File::open(far_file(dir, name, "sound")).ok()?;
    let mut engine = load().inspect_err(|e| log(&format!("Jarvis: {e}")));
    let (mut half, mut waiting, mut last) = (vec![], vec![], Instant::now());
    loop {
        let how = std::fs::read_to_string(far_file(dir, name, "end")).ok().filter(|h| !h.is_empty()); // before the sound: what stands there then is all of it
        waiting.extend(tail(&mut file, &mut half));
        if !waiting.is_empty() { last = Instant::now(); HEARD.store(now_secs(), Relaxed); }
        match (how.as_deref(), &mut engine) {
            (Some("words"), Err(e)) => return Some(Err(e.clone())),
            (Some("words"), Ok(e)) => {
                let t = Instant::now();
                urgent(true);
                catch_up(e, &mut waiting, false);
                let (segs, voice) = e.1.finish(&e.0, false);
                urgent(false);
                log(&format!("Jarvis: {voice:.1} s voice, words {} ms after the stop", t.elapsed().as_millis()));
                return Some(Ok(finish_text(&segs.join(" "), voice, false).unwrap_or_default()));
            }
            (Some(_), _) => return None,
            (None, Ok(e)) => catch_up(e, &mut waiting, false),
            (None, Err(_)) => waiting.clear(),
        }
        if last.elapsed() > LONGEST + LONGEST { return None; }
        std::thread::sleep(Duration::from_millis(60));
    }
}

/// Holds the sound back while `held`, all but its end. What comes out is what was said.
fn gate(before: &mut Vec<f32>, new: Vec<f32>, held: bool) -> Vec<f32> {
    if !held && before.is_empty() { return new; }
    before.extend(new);
    if !held { return std::mem::take(before); }
    before.drain(..before.len().saturating_sub(BEFORE));
    vec![]
}

fn listen(rx: Receiver<Msg>, tx: Sender<Msg>, mic: (mic::Mic, Option<Resampler>), mut far: Option<Far>, level: impl Fn(f32) + Send + Clone + 'static) -> Words {
    let (mut mic, mut replaced, began) = (Some(mic), false, Instant::now());
    let (mut waiting, mut fed, mut before) = (Vec::new(), false, vec![]);
    loop {
        match rx.recv() {
            Ok(Msg::Audio(id, samples)) => {
                let Some((_, rs)) = mic.as_mut().filter(|(m, _)| m.id == id) else { continue };
                let new = match rs { Some(r) => r.run(&samples), None => samples };
                let new = gate(&mut before, new, HELD.load(Relaxed));
                waiting.extend(&new); // kept here too, for when the background goes away
                if began.elapsed() > LONGEST { mic = None; }
                if let Some(f) = &mut far { if f.add(&new) { continue; } far = None; }
                if let Ok(mut engine) = ENGINE.try_lock() && let Some(e) = &mut *engine {
                    catch_up(e, &mut waiting, false);
                    fed = true;
                }
            }
            Ok(Msg::MicLost(id)) if mic.as_ref().is_some_and(|(m, _)| m.id == id) => {
                // Once, with the new default one. After that what was heard waits for the second press.
                mic = None;
                if !std::mem::replace(&mut replaced, true) {
                    mic = open_mic(&tx, level.clone()).and_then(|m| m.0.start(Instant::now()).map(|()| m)).map_err(|e| log(&e)).ok();
                }
            }
            Ok(Msg::MicLost(_)) => {}
            Ok(Msg::Key(Cmd::Stop)) => {
                let heard = mic.take().and_then(|(m, _)| m.heard_after());
                let t = Instant::now();
                if let Some(words) = far.take().and_then(|f| f.words()) { return words; }
                urgent(true);
                let made = with_engine(|e| { catch_up(e, &mut waiting, false); e.1.finish(&e.0, false) });
                urgent(false);
                let (segs, voice) = made?;
                log(&format!("Jarvis: {voice:.1} s voice, first sound {} after the press, words {} ms after the stop", heard.map_or("none".into(), |d| format!("{} ms", d.as_millis())), t.elapsed().as_millis()));
                return Ok(finish_text(&segs.join(" "), voice, false).unwrap_or_default());
            }
            // Thrown away. It waits for no model: with nothing fed there is nothing to clean.
            _ => {
                drop(mic);
                if fed { with_engine(|e| e.1.reset())?; }
                return Ok(String::new());
            }
        }
    }
}

/// A test start never opens the microphone: somebody speaks for a second and a half, then the room is quiet, and the words are the same each
/// time. While it is held nobody speaks.
fn pretend(rx: Receiver<Msg>, level: impl Fn(f32)) -> Words {
    let mut n = 0u32;
    loop {
        match rx.recv_timeout(Duration::from_millis(50)) {
            Err(RecvTimeoutError::Timeout) => {
                n = if HELD.load(Relaxed) { 0 } else { n + 1 };
                level(if (1..30).contains(&n) { 0.6 + 0.3 * (n as f32).sin() } else { 0.05 });
            }
            Ok(Msg::Key(Cmd::Stop)) => return Ok("what is on my list today".into()),
            _ => break,
        }
    }
    Ok(String::new())
}

fn end((tx, talk): (Sender<Msg>, JoinHandle<Words>), how: Cmd) -> Words {
    let _ = tx.send(Msg::Key(how));
    let words = talk.join().unwrap_or_else(|_| Err("The microphone stopped. Try again.".into()));
    let mine = TALKS.load(Relaxed);
    spawn(move || {
        std::thread::sleep(REST);
        if TALKS.load(Relaxed) == mine { *lock(&ENGINE) = None; *lock(&MODEL) = None; }
    });
    words
}

/// The microphone that Windows uses is on Bluetooth.
fn on_bluetooth() -> bool {
    use cpal::traits::{DeviceTrait, HostTrait};
    cpal::default_host().default_input_device().and_then(|d| d.id().ok()).is_some_and(|id| crate::devices::bluetooth(id.id()))
}

/// Lets the words in from now on, of a microphone that was opened with `held`.
#[tauri::command]
pub fn jarvis_mic_go() { HELD.store(false, Relaxed); }

/// While it listens, the page hears the loudness from 0 to 1 as `jarvis-mic`. `held`: Jarvis speaks, so only the loudness counts until
/// `jarvis_mic_go`. A headset on Bluetooth is not opened for that: its sound would drop to that of a phone call.
#[tauri::command(async)]
pub fn jarvis_mic_start(app: tauri::AppHandle, held: Option<bool>) -> Result<(), String> {
    let held = held.unwrap_or(false);
    if held && !crate::apps::PRETEND.load(Relaxed) && on_bluetooth() { return Err("bluetooth".into()); }
    let mut talk = lock(&TALK);
    // A page that was loaded again knows nothing of the older one.
    if let Some(old) = talk.take() { let _ = end(old, Cmd::Cancel); }
    HELD.store(held, Relaxed);
    let level = move |l: f32| { let _ = app.emit("jarvis-mic", l); };
    let (tx, rx) = channel();
    TALKS.fetch_add(1, Relaxed);
    let made = if crate::apps::PRETEND.load(Relaxed) { spawn(move || pretend(rx, level)) } else {
        if !model_dir().is_dir() { return Err("The speech model is not on this PC. PC, Settings, shows its folder.".into()); }
        let mic = open_mic(&tx, level.clone())?;
        mic.0.start(Instant::now())?;
        let far = Far::start();
        // When it fails, the stop tries again and says why.
        if far.is_none() { spawn(|| with_engine(|_| ())); }
        let own = tx.clone();
        spawn(move || listen(rx, own, mic, far, level))
    };
    *talk = Some((tx, made));
    Ok(())
}

/// The words. With `keep` false they are thrown away.
#[tauri::command(async)]
pub fn jarvis_mic_stop(keep: bool) -> Words {
    let mut talk = lock(&TALK);
    talk.take().map_or(Ok(String::new()), |t| end(t, if keep { Cmd::Stop } else { Cmd::Cancel }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stop_gives_the_words_and_escape_gives_none() {
        for (how, words) in [(Cmd::Stop, "what is on my list today"), (Cmd::Cancel, "")] {
            let ((tx, rx), (loud, heard)) = (channel(), channel());
            let talk = spawn(move || pretend(rx, move |l| loud.send(l).unwrap()));
            assert!((0.0..=1.0).contains(&heard.recv().unwrap()), "the page sees that it listens");
            assert_eq!(end((tx, talk), how).unwrap(), words);
        }
    }

    #[test]
    fn what_jarvis_said_himself_is_no_word_of_the_question() {
        let mut before = vec![];
        for n in 0..30 { assert!(gate(&mut before, vec![n as f32; 1600], true).is_empty()); }
        assert_eq!(before.len(), BEFORE);
        let first = gate(&mut before, vec![99.0; 1600], false);
        assert_eq!((first.len(), first[0], *first.last().unwrap()), (BEFORE + 1600, 24.0, 99.0));
        assert_eq!(gate(&mut before, vec![1.0; 10], false).len(), 10);
    }

    /// Half a number waits for its other half, and only a talk that ended with "words" gives an answer.
    #[test]
    fn the_sound_goes_over_whole_and_a_talk_ends_as_it_was_told() {
        let mut half = vec![];
        let all: Vec<u8> = [0.5f32, -0.25].iter().flat_map(|s| s.to_le_bytes()).collect();
        assert_eq!(tail(&mut &all[..6], &mut half), [0.5]);
        assert_eq!(tail(&mut &all[6..], &mut half), [-0.25]);
        assert!(half.is_empty() && is_name("812-0") && !is_name("../x") && !is_name(""));
        let dir = std::env::temp_dir().join(format!("life-os-far-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for (how, answer) in [("words", Some(Err("no model".to_string()))), ("nothing", None)] {
            std::fs::write(far_file(&dir, "1-2", "sound"), &all).unwrap();
            std::fs::write(far_file(&dir, "1-2", "end"), how).unwrap();
            assert_eq!(read_along(&dir, "1-2", || Err("no model".into())), answer);
        }
        clear(&dir, "1-2");
        assert!(std::fs::read_dir(&dir).unwrap().next().is_none(), "nothing he said stays");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// With the real model, and no microphone: `LIFEOS_WAV=<file> cargo test ear::tests::a_file -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn a_file_becomes_words() {
        let (samples, rate) = read_wav(Path::new(&std::env::var("LIFEOS_WAV").unwrap())).unwrap();
        let mut waiting = if rate == RATE as u32 { samples } else { Resampler::new(rate).unwrap().run(&samples) };
        for _ in 0..2 {
            let (mut again, t) = (waiting.clone(), Instant::now());
            let (segs, voice) = with_engine(|e| { catch_up(e, &mut again, false); e.1.finish(&e.0, false) }).unwrap();
            println!("{voice:.1} s voice, {} ms: {:?}", t.elapsed().as_millis(), finish_text(&segs.join(" "), voice, false));
        }
        waiting.clear();
        *lock(&ENGINE) = None;
    }
}
