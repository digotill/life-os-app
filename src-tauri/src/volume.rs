//! Volume keys: a low-level keyboard hook takes VK_VOLUME_UP/DOWN/MUTE, swallows them so
//! Windows shows no flyout, and a worker thread changes the default output in 2% steps: all presses that wait, at once.
//! With the volume switch off (Settings, Pill), and while Start or Search lies over the pill, the keys go to Windows and
//! nothing here touches the level.
//! The pill answers these keys and nothing else. A change from elsewhere, such as a charger that wakes the sound device, a call or a dictation
//! of another program that turns the sound down for a while, is only remembered. One exception: when Windows' own bar comes with a small
//! step, a finger did it (a key that went past the hook, a wheel on a headset), and the pill says it (levels.rs).

use crate::pill::{self, PillEvent, levels};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU8, AtomicU64, Ordering::Relaxed};
use std::sync::mpsc::{self, Receiver, Sender};
use windows::Win32::Foundation::*;
use std::time::{Duration, Instant};
use windows::Win32::Media::Audio::Endpoints::{IAudioEndpointVolume, IAudioEndpointVolumeCallback, IAudioEndpointVolumeCallback_Impl};
use windows::Win32::Media::Audio::{AUDIO_VOLUME_NOTIFICATION_DATA, IMMDeviceEnumerator, MMDeviceEnumerator, eConsole, eRender};
use windows::Win32::System::Com::*;
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{GUID, implement};

enum Msg {
    Key(VIRTUAL_KEY),
    /// The level now, after a change that was not ours.
    Level(Level),
    /// The sound goes to another device.
    Device,
}

/// Percent, and whether it is muted.
type Level = (u8, bool);

/// Marks our own changes, so they are not heard.
const OURS: GUID = GUID::from_u128(0x5d1c9a52_7f0e_4b6b_9a1e_2f8a6c3e4d71);

#[implement(IAudioEndpointVolumeCallback)]
struct Ear(Sender<Msg>);

impl IAudioEndpointVolumeCallback_Impl for Ear_Impl {
    fn OnNotify(&self, data: *mut AUDIO_VOLUME_NOTIFICATION_DATA) -> windows::core::Result<()> {
        // Called on an audio-service thread: hand off and return at once.
        if let Some(d) = unsafe { data.as_ref() } && d.guidEventContext != OURS { let _ = self.0.send(Msg::Level(level(d.fMasterVolume, d.bMuted.as_bool()))); }
        Ok(())
    }
}

fn level(v: f32, muted: bool) -> Level { ((v * 100.0).round() as u8, muted) }

/// Another output is the default now (devices.rs hears it).
pub fn device_changed() { if let Some(tx) = KEYS.get() { let _ = tx.send(Msg::Device); } }

static KEYS: OnceLock<Sender<Msg>> = OnceLock::new();
/// The volume keys that were taken on their way down, one bit for each: they are taken on their way up too, and no others.
static TAKEN: AtomicU8 = AtomicU8::new(0);
/// Since when the worker works on something, 0 while it waits.
static SINCE: AtomicU64 = AtomicU64::new(0);
/// The sound of Windows can hang, as when its service starts again. After this long the keys go to Windows, so they are never dead.
const HANGS_MS: u64 = 1000;

fn hangs(since: u64, now: u64) -> bool { since > 0 && now.saturating_sub(since) > HANGS_MS }

pub fn start() {
    let (tx, rx) = mpsc::channel();
    if KEYS.set(tx.clone()).is_err() {
        return;
    }
    std::thread::Builder::new().name("volume".into()).spawn(move || worker(rx, tx)).expect("volume thread");
    std::thread::Builder::new()
        .name("volume-hook".into())
        .spawn(|| crate::hook::hold(hook_proc))
        .expect("volume hook thread");
}

/// Runs on every key press in the system: only a channel send, never a wait.
unsafe extern "system" fn hook_proc(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let k = unsafe { &*(lp.0 as *const KBDLLHOOKSTRUCT) };
        let vk = VIRTUAL_KEY(k.vkCode as u16);
        if matches!(vk, VK_VOLUME_UP | VK_VOLUME_DOWN | VK_VOLUME_MUTE) {
            let down = matches!(wp.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
            // If the worker is gone the key goes through to Windows as normal.
            let hands = || {
                if !levels::volume() || hangs(SINCE.load(Relaxed), pill::unix_ms()) { return false; }
                pill::times::key(Duration::from_millis(unsafe { GetTickCount() }.wrapping_sub(k.time).min(5000) as u64));
                KEYS.get().is_some_and(|tx| tx.send(Msg::Key(vk)).is_ok())
            };
            if takes(&TAKEN, vk, down, hands) { return LRESULT(1); }
        }
    }
    unsafe { CallNextHookEx(None, code, wp, lp) }
}

/// Is this key ours? `hands` sends a key that goes down, and says whether it went. A key that goes up follows the way it went down: Start
/// may have opened in between, and Windows must not see half a press.
fn takes(taken: &AtomicU8, vk: VIRTUAL_KEY, down: bool, hands: impl FnOnce() -> bool) -> bool {
    let bit = 1 << (vk.0 - VK_VOLUME_MUTE.0);
    if !down { return taken.fetch_and(!bit, Relaxed) & bit != 0; }
    let ours = hands();
    if ours { taken.fetch_or(bit, Relaxed) } else { taken.fetch_and(!bit, Relaxed) };
    ours
}

/// Next volume on the 2% grid. Off-grid values (set elsewhere) snap to the next grid step.
fn step(current: f32, up: bool) -> f32 {
    let n = current.clamp(0.0, 1.0) * 50.0;
    let n = if up { (n + 0.01).floor() + 1.0 } else { (n - 0.01).ceil() - 1.0 };
    n.clamp(0.0, 50.0) / 50.0
}

/// Hears the changes of the default output, and gives the level it has now. The caller keeps the result, or it goes silent.
unsafe fn listen(en: &IMMDeviceEnumerator, ear: &IAudioEndpointVolumeCallback) -> windows::core::Result<(IAudioEndpointVolume, Level)> {
    unsafe {
        let vol: IAudioEndpointVolume = en.GetDefaultAudioEndpoint(eRender, eConsole)?.Activate(CLSCTX_ALL, None)?;
        vol.RegisterControlChangeNotify(ear)?;
        let now = level(vol.GetMasterVolumeLevelScalar()?, vol.GetMute()?.as_bool());
        Ok((vol, now))
    }
}

/// Where the sound goes: the output of Windows, or a made-up one in the tests.
trait Output {
    /// How loud it is (0 to 1), and whether it is muted.
    fn read(&mut self) -> windows::core::Result<(f32, bool)>;
    fn set(&mut self, volume: f32) -> windows::core::Result<()>;
    fn mute(&mut self, on: bool) -> windows::core::Result<()>;
    /// Another device is the default now, or a call failed: finds the default again. Gives its level.
    fn again(&mut self) -> Option<Level>;
    /// The sound goes to another device than the one held here, and nobody told.
    fn moved(&mut self) -> bool { false }
}

/// The default output of Windows. It is held as long as it is the default, as finding it again took longer than the time between two keys.
struct Speaker { en: IMMDeviceEnumerator, ear: IAudioEndpointVolumeCallback, vol: Option<IAudioEndpointVolume>, /** The name of its device. */ id: Option<String> }

impl Speaker {
    /// The output as it is now, for one change by the thread that asks.
    fn plain() -> Option<Speaker> {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let en: IMMDeviceEnumerator = unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }.ok()?;
        let vol = unsafe { en.GetDefaultAudioEndpoint(eRender, eConsole).ok()?.Activate(CLSCTX_ALL, None) }.ok()?;
        Some(Speaker { en, ear: Ear(mpsc::channel().0).into(), vol: Some(vol), id: None })
    }
    /// The name of the device that is the default now.
    fn now(&self) -> Option<String> {
        unsafe {
            let id = self.en.GetDefaultAudioEndpoint(eRender, eConsole).ok()?.GetId().ok()?;
            let name = id.to_string().ok();
            CoTaskMemFree(Some(id.0.cast()));
            name
        }
    }
    fn vol(&self) -> windows::core::Result<&IAudioEndpointVolume> { self.vol.as_ref().ok_or_else(|| windows::core::HRESULT::from_win32(ERROR_NOT_FOUND.0).into()) }
}

impl Output for Speaker {
    fn read(&mut self) -> windows::core::Result<(f32, bool)> { let vol = self.vol()?; unsafe { Ok((vol.GetMasterVolumeLevelScalar()?, vol.GetMute()?.as_bool())) } }
    fn set(&mut self, volume: f32) -> windows::core::Result<()> { unsafe { self.vol()?.SetMasterVolumeLevelScalar(volume, &OURS) } }
    fn mute(&mut self, on: bool) -> windows::core::Result<()> { unsafe { self.vol()?.SetMute(on, &OURS) } }
    fn again(&mut self) -> Option<Level> {
        if let Some(vol) = self.vol.take() { let _ = unsafe { vol.UnregisterControlChangeNotify(&self.ear) }; }
        // No output at all: the next device is heard.
        let (vol, now) = unsafe { listen(&self.en, &self.ear) }.ok()?;
        self.vol = Some(vol);
        self.id = self.now();
        Some(now)
    }
    fn moved(&mut self) -> bool { self.now().is_some_and(|id| Some(id) != self.id) }
}

/// An alarm that nobody can hear is none: a muted or very low output goes up to `least` while it rings. Gives what it was and what it is
/// now; None when it was loud enough. The pill stays out of it, as this is no key.
pub(crate) fn raise(least: f32) -> Option<((f32, bool), f32)> {
    let mut s = Speaker::plain()?;
    let was = s.read().ok()?;
    let to = was.0.max(least);
    if !was.1 && was.0 >= least { return None; }
    s.set(to).ok()?;
    s.mute(false).ok()?;
    Some((was, to))
}
/// Puts it back, unless a key or another program changed it meanwhile.
pub(crate) fn lower((was, set): ((f32, bool), f32)) {
    let Some(mut s) = Speaker::plain() else { return };
    if s.read().is_ok_and(|(v, muted)| !muted && (v - set).abs() < 0.015) { let _ = s.set(was.0).and_then(|()| s.mute(was.1)); }
}

/// All the presses that waited, one after the other, as one new level.
fn add_up(keys: &[VIRTUAL_KEY], (volume, muted): (f32, bool)) -> (f32, bool) {
    keys.iter().fold((volume, muted), |(v, muted), k| match *k {
        VK_VOLUME_MUTE => (v, !muted),
        // Like Windows: volume up unmutes.
        VK_VOLUME_UP => (step(v, true), false),
        _ => (step(v, false), muted),
    })
}

/// Sets the level once for all these presses.
fn press(out: &mut dyn Output, keys: &[VIRTUAL_KEY]) -> windows::core::Result<Level> {
    let was = out.read()?;
    let new = add_up(keys, was);
    if new.0 != was.0 { out.set(new.0)?; }
    if new.1 != was.1 { out.mute(new.1)?; }
    Ok(level(new.0, new.1))
}

/// Keys closer together than this are one turn.
const LOOK: Duration = Duration::from_secs(3);

/// Everything that waits is done in one go, so a held key never leaves a line that is still worked off when the finger is gone.
fn work(rx: Receiver<Msg>, out: &mut dyn Output, show: &mut dyn FnMut(PillEvent)) {
    // The level as it is now, as far as we know.
    let mut known = out.again();
    levels::SOUND.store(known.map_or(levels::NONE, |k| k.0), Relaxed);
    let mut looked: Option<Instant> = None;
    while let Ok(first) = rx.recv() {
        SINCE.store(pill::unix_ms(), Relaxed);
        let (mut keys, mut told, mut device) = (vec![], None, false);
        for msg in std::iter::once(first).chain(rx.try_iter()) {
            match msg { Msg::Key(vk) => keys.push(vk), Msg::Level(new) => told = Some(new), Msg::Device => device = true }
        }
        if device { known = out.again(); }
        if !keys.is_empty() {
            let mut tell = |(percent, muted): Level| show(PillEvent::Volume { percent, muted });
            // The pill first: a sound device that slept takes its time to answer.
            let soon = known.map(|(percent, muted)| { let (v, muted) = add_up(&keys, (percent as f32 / 100.0, muted)); level(v, muted) });
            if let Some(soon) = soon { tell(soon); }
            match press(out, &keys).or_else(|_| { out.again(); press(out, &keys) }) {
                Ok(new) => { known = Some(new); if soon != known { tell(new); } }
                Err(e) => { known = None; show(PillEvent::Error(format!("Volume: {}", e.message()))) }
            }
            // Once for each time he turns it, after the answer: was that the speaker that plays? After its service started again Windows no
            // longer tells of a new one, and the keys turned a speaker that nobody hears.
            if looked.replace(Instant::now()).is_none_or(|t| t.elapsed() > LOOK) && out.moved() {
                out.again();
                known = press(out, &keys).ok();
                if let Some(now) = known { show(PillEvent::Volume { percent: now.0, muted: now.1 }); }
            }
            // The bar of Windows may still be there from a key while Start was open.
            levels::shown(true);
        } else if let Some(told) = told.filter(|_| !device) {
            // What was told may be older than our last press, so the level now counts.
            let now = out.read().map_or(told, |(v, muted)| level(v, muted));
            levels::outside(known.replace(now), now);
        }
        levels::SOUND.store(known.map_or(levels::NONE, |k| k.0), Relaxed);
        SINCE.store(0, Relaxed);
    }
}

/// It goes before others, as the hook does: decoding speech uses most cores, and a key has to be answered at once.
fn worker(rx: Receiver<Msg>, tx: Sender<Msg>) {
    let en: IMMDeviceEnumerator = match unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        pill::quick();
        CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
    } {
        Ok(e) => e,
        Err(e) => return eprintln!("volume: {e}"),
    };
    work(rx, &mut Speaker { en, ear: Ear(tx).into(), vol: None, id: None }, &mut pill::send);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A charger, a call or a dictation of another program turns the sound down and up again.
    #[test]
    fn a_change_from_elsewhere_shows_nothing_and_the_next_key_goes_on_from_it() {
        let mut out = Fake::new(0.60);
        assert_eq!(wait_in_line(&mut out, vec![Msg::Level((20, false)), Msg::Level((60, true)), Msg::Level((60, false))]), []);
        // It went to 60 behind our back and nobody told: the pill says what we knew, and then what is true.
        let (tx, rx) = mpsc::channel();
        let mut heard = vec![];
        struct Moved(Fake);
        impl Output for Moved {
            fn read(&mut self) -> windows::core::Result<(f32, bool)> { self.0.read() }
            fn set(&mut self, v: f32) -> windows::core::Result<()> { self.0.set(v) }
            fn mute(&mut self, on: bool) -> windows::core::Result<()> { self.0.mute(on) }
            fn again(&mut self) -> Option<Level> { Some((40, false)) }
        }
        tx.send(Msg::Key(VK_VOLUME_UP)).unwrap();
        std::mem::drop(tx);
        work(rx, &mut Moved(out), &mut |e| if let PillEvent::Volume { percent, .. } = e { heard.push(percent) });
        assert_eq!(heard, [42, 62]);
    }

    /// On the real output: 1% down for a moment, once as ours and once as someone else, then the exact old level again.
    #[test]
    #[ignore]
    fn windows_tells_of_a_change() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).unwrap();
            let (tx, rx) = mpsc::channel();
            let ear: IAudioEndpointVolumeCallback = Ear(tx).into();
            let (vol, now) = listen(&en, &ear).unwrap();
            let old = vol.GetMasterVolumeLevelScalar().unwrap();
            assert!(old > 0.02, "too low to go down");
            let heard = |by: *const GUID| {
                let set = vol.SetMasterVolumeLevelScalar(old - 0.01, by);
                let told = rx.recv_timeout(Duration::from_millis(300));
                let back = vol.SetMasterVolumeLevelScalar(old, by); // before any check can stop the test
                std::thread::sleep(Duration::from_millis(100));
                (set.and(back).is_ok(), told.ok(), rx.try_iter().count())
            };
            let (ours, theirs) = (heard(&OURS), heard(std::ptr::null()));
            vol.UnregisterControlChangeNotify(&ear).unwrap();
            assert_eq!(vol.GetMasterVolumeLevelScalar().unwrap(), old, "the old level is back");
            assert!(ours.0 && ours.1.is_none() && ours.2 == 0, "our own change is not told");
            assert!(theirs.0 && matches!(theirs.1, Some(Msg::Level((p, _))) if p + 1 == now.0) && theirs.2 > 0, "both steps of someone else are told");
        }
    }

    /// A made-up output. Each call takes as long as `slow`, as a Bluetooth headset does.
    struct Fake { volume: f32, muted: bool, slow: Duration, sets: usize, found: usize, broken: bool }

    impl Fake {
        fn new(volume: f32) -> Fake { Fake { volume, muted: false, slow: Duration::ZERO, sets: 0, found: 0, broken: false } }
        fn call(&self) -> windows::core::Result<()> { std::thread::sleep(self.slow); if self.broken { Err(E_FAIL.into()) } else { Ok(()) } }
    }
    impl Output for Fake {
        fn read(&mut self) -> windows::core::Result<(f32, bool)> { self.call()?; Ok((self.volume, self.muted)) }
        fn set(&mut self, volume: f32) -> windows::core::Result<()> { self.call()?; self.volume = volume; self.sets += 1; Ok(()) }
        fn mute(&mut self, on: bool) -> windows::core::Result<()> { self.call()?; self.muted = on; Ok(()) }
        fn again(&mut self) -> Option<Level> { self.broken = false; self.found += 1; Some(level(self.volume, self.muted)) }
    }

    /// What the pill hears when all these messages wait already.
    fn wait_in_line(out: &mut Fake, all: Vec<Msg>) -> Vec<Level> {
        let (tx, rx) = mpsc::channel();
        for m in all { tx.send(m).unwrap(); }
        std::mem::drop(tx);
        let mut heard = vec![];
        work(rx, out, &mut |e| if let PillEvent::Volume { percent, muted } = e { heard.push((percent, muted)) });
        heard
    }
    fn keys(all: &[(VIRTUAL_KEY, usize)]) -> Vec<Msg> { all.iter().flat_map(|(k, n)| vec![*k; *n]).map(Msg::Key).collect() }

    #[test]
    fn presses_that_wait_become_one_step_and_each_one_counts() {
        let mut out = Fake::new(0.40);
        assert_eq!(wait_in_line(&mut out, keys(&[(VK_VOLUME_UP, 10)])), [(60, false)], "10 presses are 20%, set and told once");
        assert_eq!((out.sets, out.found), (1, 1), "and the output is found once");
        assert_eq!(wait_in_line(&mut Fake::new(0.40), keys(&[(VK_VOLUME_UP, 7), (VK_VOLUME_DOWN, 7)])), [(40, false)], "up and down cancel, and the pill still answers");
        // Mute keeps its place in the line: up after it turns the sound on again.
        assert_eq!(wait_in_line(&mut Fake::new(0.40), keys(&[(VK_VOLUME_MUTE, 1), (VK_VOLUME_UP, 1)])), [(42, false)]);
        assert_eq!(wait_in_line(&mut Fake::new(0.40), keys(&[(VK_VOLUME_UP, 1), (VK_VOLUME_MUTE, 1), (VK_VOLUME_DOWN, 1)])), [(40, true)]);
        assert_eq!(wait_in_line(&mut Fake::new(0.40), keys(&[(VK_VOLUME_MUTE, 2)])), [(40, false)]);
        // The same as one by one, also at the end of the scale.
        assert_eq!(wait_in_line(&mut Fake::new(0.98), keys(&[(VK_VOLUME_UP, 5), (VK_VOLUME_DOWN, 1)])), [(98, false)]);
    }

    #[test]
    fn a_new_device_or_a_failed_call_finds_the_output_again() {
        let mut out = Fake::new(0.40);
        out.broken = true;
        let (tx, rx) = mpsc::channel();
        tx.send(Msg::Key(VK_VOLUME_UP)).unwrap();
        // It breaks after the start: `again` at the start would mend it.
        struct Late(Fake, bool);
        impl Output for Late {
            fn read(&mut self) -> windows::core::Result<(f32, bool)> { if !self.1 { self.1 = true; self.0.broken = true; } self.0.read() }
            fn set(&mut self, v: f32) -> windows::core::Result<()> { self.0.set(v) }
            fn mute(&mut self, on: bool) -> windows::core::Result<()> { self.0.mute(on) }
            fn again(&mut self) -> Option<Level> { self.0.again() }
        }
        std::mem::drop(tx);
        let (mut late, mut said) = (Late(out, false), vec![]);
        work(rx, &mut late, &mut |e| said.push(format!("{e:?}")));
        assert_eq!((said, late.0.found, late.0.sets), (vec!["Volume { percent: 42, muted: false }".to_string()], 2, 1));
        // A new default device is no news by itself, and what the old one told does not count.
        let mut out = Fake::new(0.40);
        assert_eq!(wait_in_line(&mut out, vec![Msg::Level((10, false)), Msg::Device]), []);
        assert_eq!(out.found, 2);
    }

    #[test]
    fn a_new_speaker_that_nobody_told_of_gets_the_key_too() {
        struct Two { old: Fake, new: Fake, on: bool }
        impl Two { fn at(&mut self) -> &mut Fake { if self.on { &mut self.new } else { &mut self.old } } }
        impl Output for Two {
            fn read(&mut self) -> windows::core::Result<(f32, bool)> { self.at().read() }
            fn set(&mut self, v: f32) -> windows::core::Result<()> { self.at().set(v) }
            fn mute(&mut self, on: bool) -> windows::core::Result<()> { self.at().mute(on) }
            fn again(&mut self) -> Option<Level> { self.on = self.old.found > 0; self.at().again() }
            fn moved(&mut self) -> bool { !self.on }
        }
        let (tx, rx) = mpsc::channel();
        tx.send(Msg::Key(VK_VOLUME_UP)).unwrap();
        std::mem::drop(tx);
        let (mut out, mut heard) = (Two { old: Fake::new(0.40), new: Fake::new(0.10), on: false }, vec![]);
        work(rx, &mut out, &mut |e| if let PillEvent::Volume { percent, .. } = e { heard.push(percent) });
        assert_eq!((heard, pct(out.new.volume)), (vec![42, 12], 12));
    }

    #[test]
    fn a_sound_service_that_hangs_leaves_the_keys_to_windows() {
        assert!(!hangs(0, 9000) && !hangs(9000, 9500) && hangs(9000, 10_500) && !hangs(9000, 8000));
    }

    #[test]
    fn a_late_word_of_an_old_level_does_not_turn_the_pill_back() {
        let mut out = Fake::new(0.40);
        let mut all = keys(&[(VK_VOLUME_UP, 5)]);
        all.push(Msg::Level((42, false)));
        assert_eq!(wait_in_line(&mut out, all), [(50, false)]);
        assert_eq!(wait_in_line(&mut out, vec![Msg::Level((42, false))]), [], "the output says 50 still");
    }

    /// 60 presses in a second, half of them in its last 150 ms, then nothing. A step takes this output 10 ms, so one by one it
    /// would end 150 ms late.
    #[test]
    fn the_last_level_is_set_and_told_within_50_ms_of_the_last_key() {
        let (tx, rx) = mpsc::channel();
        let hand = std::thread::spawn(move || {
            let start = Instant::now();
            for i in 0..60u32 {
                let at = if i < 30 { 28 * i } else { 850 + 5 * (i - 30) };
                std::thread::sleep((start + Duration::from_millis(at as u64)).saturating_duration_since(Instant::now()));
                tx.send(Msg::Key(if i % 4 == 3 { VK_VOLUME_DOWN } else { VK_VOLUME_UP })).unwrap();
            }
            Instant::now()
        });
        let mut out = Fake { slow: Duration::from_millis(5), ..Fake::new(0.10) };
        let mut told = vec![];
        work(rx, &mut out, &mut |e| if let PillEvent::Volume { percent, .. } = e { told.push((Instant::now(), percent)) });
        let (last, (at, percent)) = (hand.join().unwrap(), *told.last().unwrap());
        assert_eq!((percent, pct(out.volume)), (70, 70), "45 up and 15 down from 10%");
        let late = at.saturating_duration_since(last);
        println!("60 keys, {} steps, the last one told {late:?} after the last key", told.len());
        assert!(late < Duration::from_millis(50), "{late:?} after the last key");
    }

    fn pct(v: f32) -> u32 {
        (v * 100.0).round() as u32
    }

    #[test]
    fn a_key_goes_up_the_way_it_went_down() {
        let taken = AtomicU8::new(0);
        let (up, down) = (VK_VOLUME_UP, VK_VOLUME_DOWN);
        assert!(takes(&taken, up, true, || true) && takes(&taken, up, false, || unreachable!()), "ours, down and up");
        // Start opens while the key is down: the way up is still ours. The next press is Windows' own, both ways.
        assert!(!takes(&taken, up, true, || false) && !takes(&taken, up, false, || unreachable!()));
        // Two keys at the same time do not mix.
        assert!(takes(&taken, down, true, || true) && !takes(&taken, up, true, || false));
        assert!(!takes(&taken, up, false, || unreachable!()) && takes(&taken, down, false, || unreachable!()));
    }

    #[test]
    fn steps_two_percent() {
        assert_eq!(pct(step(0.48, true)), 50);
        assert_eq!(pct(step(0.48, false)), 46);
    }

    #[test]
    fn off_grid_snaps_to_next_step() {
        assert_eq!(pct(step(0.47, true)), 48);
        assert_eq!(pct(step(0.47, false)), 46);
        assert_eq!(pct(step(0.4799999, true)), 50); // float noise counts as on the grid
    }

    #[test]
    fn stays_in_range() {
        assert_eq!(pct(step(1.0, true)), 100);
        assert_eq!(pct(step(0.0, false)), 0);
        assert_eq!(pct(step(0.01, false)), 0);
    }
}
