//! Jarvis speaks. The page sends one sentence at a time (src/lib/mind/talk.svelte.ts) and hears back how loud it is and which one ended.
//! His own voice is a small model on this laptop (own.rs). It is downloaded with the first talk; until then the voice of Windows speaks.
//! Nothing is loaded before the first sentence, and the model goes again two minutes after the last.

mod own;

use crate::apps::PRETEND;
use crate::dictation::mic::level;
use own::Own;
use serde_json::{json, Value};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering::Relaxed};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::{sleep, spawn};
use std::time::{Duration, Instant};
use tauri::Emitter;

/// So long the model stays after the last sentence, and the loudspeaker stays open after the last sound.
const REST: Duration = Duration::from_secs(120);
const QUIET: Duration = Duration::from_secs(8);
/// The page hears the loudness this often.
const TICK: Duration = Duration::from_millis(33);
/// A Bluetooth headset swallows the start of a sound that comes after silence, in seconds.
const WAKES: f32 = 0.25;

/// What waits to be made into sound: the talk it belongs to, and the words.
static SAY: Mutex<Option<VecDeque<(u32, String)>>> = Mutex::new(None);
static MORE: Condvar = Condvar::new();
static OUT: Mutex<Out> = Mutex::new(Out { run: 0, rate: 0, sound: VecDeque::new(), ends: VecDeque::new(), played: 0, done: 0, loud: 0.0 });
/// The loudspeaker is open.
static OPEN: AtomicBool = AtomicBool::new(false);
/// Counts the calls to be quiet: a sentence that was being made meanwhile is thrown away.
static HUSHED: AtomicU32 = AtomicU32::new(0);

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> { m.lock().unwrap_or_else(PoisonError::into_inner) }

/// The sound on its way to the loudspeaker, in the rate of the loudspeaker (0: none is open).
struct Out {
    run: u32,
    rate: u32,
    sound: VecDeque<f32>,
    /// where each sentence ends, counted like `played`
    ends: VecDeque<usize>,
    played: usize,
    done: u32,
    loud: f32,
}

impl Out {
    fn add(&mut self, run: u32, sound: &[f32]) {
        if self.run != run { (self.run, self.done) = (run, 0); self.ends.clear(); }
        self.sound.extend(sound);
        self.ends.push_back(self.played + self.sound.len());
    }
    /// It ends within 15 ms, without a crack.
    fn hush(&mut self) {
        let n = (self.rate as usize * 15 / 1000).min(self.sound.len());
        self.sound.truncate(n);
        self.ends.clear();
        for (i, s) in self.sound.iter_mut().enumerate() { *s *= 1.0 - (i + 1) as f32 / n as f32; }
    }
    /// Fills one buffer of the loudspeaker, `channels` samples for each moment.
    fn fill(&mut self, to: &mut [f32], channels: usize) {
        let mut had = vec![];
        for frame in to.chunks_mut(channels.max(1)) {
            let s = self.sound.pop_front();
            if let Some(s) = s { self.played += 1; had.push(s); }
            frame.fill(s.unwrap_or(0.0));
        }
        while self.ends.front().is_some_and(|e| *e <= self.played) { self.ends.pop_front(); self.done += 1; }
        self.loud = self.loud.max(level(&had));
    }
}

/// The same sound in another rate. A curve through four samples: plenty for speech.
fn at_rate(x: &[f32], from: u32, to: u32) -> Vec<f32> {
    if from == to || x.is_empty() || from == 0 { return x.to_vec(); }
    let n = (x.len() as u64 * to as u64 / from as u64) as usize;
    let at = |i: isize| x[i.clamp(0, x.len() as isize - 1) as usize];
    (0..n).map(|i| {
        let p = i as f64 * from as f64 / to as f64;
        let (k, t) = (p as isize, p.fract() as f32);
        let (a, b, c, d) = (at(k - 1), at(k), at(k + 1), at(k + 2));
        b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)))
    }).collect()
}

/// The loudspeaker that Windows uses now, until nothing came for a while. It tells the page what is heard.
fn play(app: tauri::AppHandle) {
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    static LOST: AtomicBool = AtomicBool::new(false);
    LOST.store(false, Relaxed);
    let stream = if PRETEND.load(Relaxed) { None } else {
        (|| {
            let dev = cpal::default_host().default_output_device()?;
            let c = dev.default_output_config().ok().filter(|c| c.sample_format() == cpal::SampleFormat::F32)?.config();
            let (ch, rate) = (c.channels as usize, c.sample_rate);
            let s = dev.build_output_stream(c, move |to: &mut [f32], _: &cpal::OutputCallbackInfo| lock(&OUT).fill(to, ch), |_| LOST.store(true, Relaxed), None).ok()?;
            lock(&OUT).rate = rate;
            s.play().ok()?;
            Some(s)
        })()
    };
    // Without a loudspeaker the words are only written, at the pace they would be said, so the page goes on.
    let silent = stream.is_none();
    if silent { lock(&OUT).rate = 16_000; }
    MORE.notify_all();
    let (mut last, mut told, mut before) = (Instant::now(), (0, 0, false), Instant::now());
    while !LOST.load(Relaxed) {
        sleep(TICK);
        let mut o = lock(&OUT);
        if silent {
            let n = (before.elapsed().as_secs_f32() * o.rate as f32) as usize;
            before = Instant::now();
            o.fill(&mut vec![0.0; n], 1);
        }
        let busy = !o.sound.is_empty();
        if busy { last = Instant::now(); }
        let now = (o.run, o.done, busy);
        let loud = std::mem::take(&mut o.loud);
        if !busy && last.elapsed() > QUIET { break; }
        drop(o);
        if busy || now != told { told = now; let _ = app.emit("voice", json!({ "run": now.0, "done": now.1, "level": loud })); }
    }
    let mut o = lock(&OUT);
    // A headset that went away: what it did not say counts as said, or the page would wait for ever.
    let left = o.ends.len() as u32;
    o.done += left;
    let now = (o.run, o.done);
    o.sound.clear();
    o.ends.clear();
    o.rate = 0;
    OPEN.store(false, Relaxed);
    drop(o);
    if left > 0 { let _ = app.emit("voice", json!({ "run": now.0, "done": now.1, "level": 0.0 })); }
}

/// The voice he chose: none, windows, woman or man.
fn chosen() -> String { crate::settings::read()["jarvis_voice"].as_str().unwrap_or("man").to_string() }

/// Portuguese by its own letters and small words, else English.
fn lang(t: &str) -> &'static str {
    let t = format!(" {} ", t.to_lowercase());
    if t.contains(['ã', 'õ', 'ç']) || [" você ", " não ", " é ", " uma ", " para o ", " está "].iter().any(|w| t.contains(w)) { "pt" } else { "en" }
}

/// A sentence as sound, and its rate. None: this voice can't say it, the page goes on.
fn make(own: &mut Option<Own>, text: &str) -> Option<(Vec<f32>, u32)> {
    if PRETEND.load(Relaxed) { return Some((vec![0.05; text.chars().count() * 640], 16_000)); }
    let (who, lang) = (chosen(), lang(text));
    if who != "windows" && own::there() {
        if own.is_none() { *own = Own::load(&own::dir()).map_err(|e| *lock(&TROUBLE) = format!("His own voice does not start here, so the voice of Windows speaks. {e}")).ok(); }
        if let Some(s) = own.as_ref().and_then(|o| o.say(text, if who == "woman" { 0 } else { 7 }, lang)) { return Some(s); }
    }
    windows_says(text, lang)
}

/// Makes the sentences one after the other, always ahead of what is heard.
fn work(app: tauri::AppHandle) {
    let mut own = None;
    loop {
        let (run, text) = {
            let mut q = lock(&SAY);
            loop {
                let Some(list) = q.as_mut() else { return };
                if let Some(next) = list.pop_front() { break next; }
                let (back, late) = MORE.wait_timeout(q, REST).unwrap_or_else(PoisonError::into_inner);
                q = back;
                if late.timed_out() && q.as_ref().is_none_or(VecDeque::is_empty) { *q = None; return; }
            }
        };
        let at = HUSHED.load(Relaxed);
        if !OPEN.swap(true, Relaxed) { let app = app.clone(); spawn(move || play(app)); }
        let (sound, from) = make(&mut own, &text).unwrap_or_default();
        // The loudspeaker opens meanwhile: some hundredths of a second, seconds with a sleepy headset.
        let start = Instant::now();
        while lock(&OUT).rate == 0 && start.elapsed() < Duration::from_secs(5) { sleep(Duration::from_millis(5)); }
        let mut o = lock(&OUT);
        if HUSHED.load(Relaxed) != at { continue; }
        let mut s = vec![0.0; if o.played == 0 || o.sound.is_empty() { (o.rate as f32 * WAKES) as usize } else { 0 }];
        s.extend(at_rate(&sound, from, o.rate));
        o.add(run, &s);
    }
}

/// The voice that is in Windows. It sounds like a machine, and it is there at once.
fn windows_says(text: &str, lang: &str) -> Option<(Vec<f32>, u32)> {
    use windows::{core::HSTRING, Media::SpeechSynthesis::SpeechSynthesizer, Storage::Streams::DataReader};
    let s = SpeechSynthesizer::new().ok()?;
    if let Some(v) = SpeechSynthesizer::AllVoices().ok()?.into_iter().find(|v| v.Language().is_ok_and(|l| l.to_string().starts_with(lang))) {
        // The one that he set in Windows stays when it speaks the same language.
        if !SpeechSynthesizer::DefaultVoice().and_then(|d| d.Language()).is_ok_and(|l| l.to_string().starts_with(lang)) { let _ = s.SetVoice(&v); }
    }
    let stream = s.SynthesizeTextToStreamAsync(&HSTRING::from(text)).ok()?.join().ok()?;
    let r = DataReader::CreateDataReader(&stream.GetInputStreamAt(0).ok()?).ok()?;
    r.LoadAsync(stream.Size().ok()? as u32).ok()?.join().ok()?;
    let mut b = vec![0u8; r.UnconsumedBufferLength().ok()? as usize];
    r.ReadBytes(&mut b).ok()?;
    wav(&b)
}

/// A WAV file with one channel of 16 bits, as Windows makes it.
fn wav(b: &[u8]) -> Option<(Vec<f32>, u32)> {
    let word = |i: usize| b.get(i..i + 4).map(|x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]));
    let (mut i, mut rate) = (12, 0);
    while let (Some(name), Some(n)) = (b.get(i..i + 4), word(i + 4)) {
        let from = i + 8;
        if name == b"fmt " { rate = word(from + 4)?; }
        if name == b"data" {
            let end = from.saturating_add(n as usize).min(b.len());
            return (rate > 0).then(|| (b[from..end].chunks_exact(2).map(|x| i16::from_le_bytes([x[0], x[1]]) as f32 / 32768.0).collect(), rate));
        }
        i = from + n as usize + (n as usize & 1);
    }
    None
}

// ---- The download ----

static GETS: AtomicBool = AtomicBool::new(false);
static FAR: AtomicUsize = AtomicUsize::new(0);
static TROUBLE: Mutex<String> = Mutex::new(String::new());

/// `ready`: his own voice is here. `percent`: so much of it, while it comes.
#[tauri::command(async)]
pub fn voice_state() -> Value {
    let gets = GETS.load(Relaxed);
    json!({ "ready": own::there(), "percent": gets.then(|| FAR.load(Relaxed)), "problem": lock(&TROUBLE).clone() })
}

/// Gets his own voice, once. The page hears `voice-got` when it ends, well or not.
#[tauri::command(async)]
pub fn voice_get(app: tauri::AppHandle) {
    if own::there() || GETS.swap(true, Relaxed) { return; }
    FAR.store(0, Relaxed);
    lock(&TROUBLE).clear();
    spawn(move || {
        let r = crate::faces::models::get(&own::dir(), own::FILES, &|| true, &|n| FAR.store(n, Relaxed));
        if r.is_err() { *lock(&TROUBLE) = "The voice could not be downloaded. The voice of Windows speaks, and it tries again with the next talk.".into(); }
        GETS.store(false, Relaxed);
        let _ = app.emit("voice-got", ());
    });
}

/// Says a sentence after those before it. `run` is the number of the answer it belongs to.
#[tauri::command(async)]
pub fn voice_say(app: tauri::AppHandle, text: String, run: u32) {
    let text: String = text.trim().chars().take(600).collect();
    let mut q = lock(&SAY);
    let starts = q.is_none();
    q.get_or_insert_default().push_back((run, text));
    drop(q);
    MORE.notify_all();
    if starts { spawn(move || work(app)); }
}

/// Quiet, at once.
#[tauri::command]
pub fn voice_hush() {
    if let Some(q) = lock(&SAY).as_mut() { q.clear(); }
    let mut o = lock(&OUT);
    HUSHED.fetch_add(1, Relaxed);
    o.hush();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn out() -> Out { Out { run: 0, rate: 1000, sound: VecDeque::new(), ends: VecDeque::new(), played: 0, done: 0, loud: 0.0 } }

    #[test]
    fn each_sentence_is_counted_when_its_last_sound_was_heard() {
        let mut o = out();
        o.add(1, &[0.5; 100]);
        o.add(1, &[0.5; 50]);
        let mut b = [0.0; 198];
        o.fill(&mut b, 2);
        assert_eq!((o.done, b[0], b[197]), (0, 0.5, 0.5));
        o.fill(&mut b[..2], 2);
        assert_eq!(o.done, 1);
        o.fill(&mut b, 2);
        assert_eq!((o.done, b[99], b[100], o.sound.len()), (2, 0.5, 0.0, 0));
        assert!(o.loud > 0.9);
        o.add(2, &[0.1; 10]);
        assert_eq!((o.run, o.done), (2, 0));
        o.fill(&mut b, 1);
        assert_eq!(o.done, 1);
    }

    #[test]
    fn a_hush_ends_softly_and_counts_nothing() {
        let mut o = out();
        o.add(1, &[1.0; 500]);
        o.hush();
        let mut b = [9.0; 20];
        o.fill(&mut b, 1);
        assert!(b[0] < 1.0 && b[0] > b[7] && b[7] > b[13] && b[14] == 0.0 && b[19] == 0.0, "{b:?}");
        assert_eq!(o.done, 0);
        o.hush(); // with nothing to say
        assert!(o.sound.is_empty());
    }

    #[test]
    fn another_rate_keeps_the_tone_and_the_length() {
        let tone = |rate: u32| -> Vec<f32> { (0..rate / 10).map(|i| (i as f32 * 440.0 * std::f32::consts::TAU / rate as f32).sin()).collect() };
        for to in [48_000, 44_100, 96_000] {
            let (got, want) = (at_rate(&tone(44_100), 44_100, to), tone(to));
            assert!(got.len().abs_diff(want.len()) <= 1);
            // the last samples have no neighbour to lean on
            let far = got.iter().zip(&want).take(want.len() - 8).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
            assert!(far < 0.01, "{to}: {far}");
        }
        assert!(at_rate(&[], 44_100, 48_000).is_empty());
    }

    #[test]
    fn the_file_of_windows_is_read_and_a_broken_one_is_not() {
        let mut b = b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0".to_vec();
        b.extend(16_000u32.to_le_bytes());
        b.extend([0; 8]);
        b.extend(b"data\x04\0\0\0");
        b.extend((-16384i16).to_le_bytes());
        b.extend(16384i16.to_le_bytes());
        assert_eq!(wav(&b), Some((vec![-0.5, 0.5], 16_000)));
        assert_eq!(wav(&b[..30]), None);
        assert_eq!(wav(b""), None);
    }

    #[test]
    fn portuguese_is_known_by_its_letters() {
        assert_eq!((lang("Isto não é difícil."), lang("Give way to them."), lang("A atenção.")), ("pt", "en", "pt"));
    }

    /// The real voice, after `voice_get`: `cargo test voice_live -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn voice_live() {
        let t = Instant::now();
        let o = Own::load(&own::dir()).unwrap();
        println!("loaded after {:?}", t.elapsed());
        for who in [7, 0] {
            let t = Instant::now();
            let (s, rate) = o.say("The typical stopping distance at seventy miles an hour is ninety six metres.", who, "en").unwrap();
            println!("voice {who}: {:.1} s of sound in {:?}, loudness {:.2}", s.len() as f32 / rate as f32, t.elapsed(), level(&s));
            assert!(level(&s) > 0.3 && s.len() > rate as usize * 2);
        }
    }
}
