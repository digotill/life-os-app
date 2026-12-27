//! The microphone of the Jarvis page. It works in the window, on its own: one press starts, one press stops, and the words go
//! back to the page that asked and nowhere else. No key, no pill, no clipboard. It works with dictation off (`ON`).
//! The speech model comes with the first press, while he talks already, and goes some minutes after the last one.

use super::*;
use std::sync::atomic::AtomicU32;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread::{spawn, JoinHandle};
use tauri::Emitter;

type Words = Result<String, String>;

/// The microphone listens no longer than this. What it heard waits for the second press, which the page does itself then (mic-logic.ts).
const LONGEST: Duration = Duration::from_secs(300);

/// The one talk there is: a way to tell it something, and its words at the end.
static TALK: Mutex<Option<(Sender<Msg>, JoinHandle<Words>)>> = Mutex::new(None);
static ENGINE: Mutex<Option<(Recognizer, Pipeline)>> = Mutex::new(None);
/// Counts the talks: the model goes when no new one came for REST.
static TALKS: AtomicU32 = AtomicU32::new(0);

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> { m.lock().unwrap_or_else(PoisonError::into_inner) }

/// Loads the model when it is not there: about 6 s.
fn with_engine<T>(run: impl FnOnce(&Recognizer, &mut Pipeline) -> T) -> Result<T, String> {
    let (mut engine, t) = (lock(&ENGINE), Instant::now());
    if engine.is_none() {
        *engine = Some(load()?);
        log(&format!("Jarvis: model loaded in {:.1} s", t.elapsed().as_secs_f32()));
    }
    let (rec, pipe) = engine.as_mut().unwrap();
    Ok(run(rec, pipe))
}

/// What waited for the model goes in as the microphone gave it, in small pieces.
fn feed(rec: &Recognizer, pipe: &mut Pipeline, waiting: &mut Vec<f32>) {
    for piece in std::mem::take(waiting).chunks(RATE as usize / 10) { pipe.record(rec, piece, part_len()); }
}

fn listen(rx: Receiver<Msg>, tx: Sender<Msg>, mic: (mic::Mic, Option<Resampler>), level: impl Fn(f32) + Send + Clone + 'static) -> Words {
    let (mut mic, mut replaced, began) = (Some(mic), false, Instant::now());
    let (mut waiting, mut fed) = (Vec::new(), false);
    loop {
        match rx.recv() {
            Ok(Msg::Audio(id, samples)) => {
                let Some((_, rs)) = mic.as_mut().filter(|(m, _)| m.id == id) else { continue };
                match rs {
                    Some(r) => waiting.extend(r.run(&samples)),
                    None => waiting.extend(samples),
                }
                if began.elapsed() > LONGEST { mic = None; }
                if let Ok(mut engine) = ENGINE.try_lock() && let Some((rec, pipe)) = &mut *engine {
                    feed(rec, pipe, &mut waiting);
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
                urgent(true);
                let made = with_engine(|rec, pipe| { feed(rec, pipe, &mut waiting); pipe.finish(rec, false) });
                urgent(false);
                let (segs, voice) = made?;
                log(&format!("Jarvis: {voice:.1} s voice, first sound {} after the press, words {} ms after the stop", heard.map_or("none".into(), |d| format!("{} ms", d.as_millis())), t.elapsed().as_millis()));
                return Ok(finish_text(&segs.join(" "), voice, false).unwrap_or_default());
            }
            // Thrown away. It waits for no model: with nothing fed there is nothing to clean.
            _ => {
                drop(mic);
                if fed { with_engine(|_, pipe| pipe.reset())?; }
                return Ok(String::new());
            }
        }
    }
}

/// A test start never opens the microphone: a made-up loudness, and the same words each time.
fn pretend(rx: Receiver<Msg>, level: impl Fn(f32)) -> Words {
    for n in 0u32.. {
        match rx.recv_timeout(Duration::from_millis(50)) {
            Err(RecvTimeoutError::Timeout) => level((n as f32 / 4.0).sin().abs()),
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
        if TALKS.load(Relaxed) == mine { *lock(&ENGINE) = None; }
    });
    words
}

/// While it listens, the page hears the loudness from 0 to 1 as `jarvis-mic`.
#[tauri::command(async)]
pub fn jarvis_mic_start(app: tauri::AppHandle) -> Result<(), String> {
    let mut talk = lock(&TALK);
    // A page that was loaded again knows nothing of the older one.
    if let Some(old) = talk.take() { let _ = end(old, Cmd::Cancel); }
    let level = move |l: f32| { let _ = app.emit("jarvis-mic", l); };
    let (tx, rx) = channel();
    TALKS.fetch_add(1, Relaxed);
    let made = if crate::apps::PRETEND.load(Relaxed) { spawn(move || pretend(rx, level)) } else {
        if !model_dir().is_dir() { return Err("The speech model is not on this PC. Settings, Typing and dictation, shows its folder.".into()); }
        let mic = open_mic(&tx, level.clone())?;
        mic.0.start(Instant::now())?;
        // When it fails, the stop tries again and says why.
        spawn(|| with_engine(|_, _| ()));
        let own = tx.clone();
        spawn(move || listen(rx, own, mic, level))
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

    /// With the real model, and no microphone: `LIFEOS_WAV=<file> cargo test ear::tests::a_file -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn a_file_becomes_words() {
        let (samples, rate) = read_wav(Path::new(&std::env::var("LIFEOS_WAV").unwrap())).unwrap();
        let mut waiting = if rate == RATE as u32 { samples } else { Resampler::new(rate).unwrap().run(&samples) };
        for _ in 0..2 {
            let (mut again, t) = (waiting.clone(), Instant::now());
            let (segs, voice) = with_engine(|rec, pipe| { feed(rec, pipe, &mut again); pipe.finish(rec, false) }).unwrap();
            println!("{voice:.1} s voice, {} ms: {:?}", t.elapsed().as_millis(), finish_text(&segs.join(" "), voice, false));
        }
        waiting.clear();
        *lock(&ENGINE) = None;
    }
}
