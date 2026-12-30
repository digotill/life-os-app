//! When the two long looks through his photos may work, and how fast: the words (things) and the faces. They wait on battery and in a game
//! or film, and they take turns. How fast is his choice (`Speed`),
//! but all the laptop has only while nobody touches it.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};

/// Nobody touched the laptop for so long: it is free.
const AWAY: Duration = Duration::from_secs(60);
/// The same at full speed.
const SOON: Duration = Duration::from_secs(10);
/// The other programs use more than this share of the whole processor: they go first, until they use less than the second one.
const BUSY: (f32, f32) = (0.5, 0.35);

/// The words are looked at now. They take a fifth of the time of the faces, so they go first.
pub(crate) static WORDS: AtomicBool = AtomicBool::new(false);

/// Why nothing may be done now, in one word that the page knows (people-logic.ts). `first`: it does not wait for the other one.
pub(crate) fn held(page: &str, first: bool) -> Option<&'static str> {
    if crate::apps::win::on_battery() || crate::apps::win::saver() { return Some("battery"); }
    if !crate::scanner::trial() && !crate::previews::free() { return Some("game"); }
    if !crate::settings::page_on(page) { return Some("off"); }
    // The words may be looked at in the program of the scan, beside this one.
    if !first && (WORDS.load(Ordering::Relaxed) || crate::scan::words()) { return Some("words"); }
    // While nobody is here the scan goes on beside them: its threads stand behind those of all other programs.
    (busy() && !away()).then_some("busy")
}

/// The quick part of it, for between two photos.
pub(crate) fn stop(first: bool) -> bool { !crate::scanner::trial() && !crate::foryou::quiet() || (!first && WORDS.load(Ordering::Relaxed)) }

fn away() -> bool { crate::apps::win::idle() >= AWAY }

/// How fast the scan goes. Only he sets it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Speed { /** one photo at a time, with rests */ Cool, /** all cores while nobody touches the laptop, else like Cool */ Away, /** all cores soon after the last touch, and no rests before that */ Full }
impl Speed {
    pub fn of(word: &str) -> Option<Self> { [Self::Cool, Self::Away, Self::Full].into_iter().find(|s| s.word() == word) }
    pub fn word(self) -> &'static str { match self { Self::Cool => "cool", Self::Away => "away", Self::Full => "full" } }
    /// As the file in the folder of the scan says. Without one it is Away.
    pub fn now() -> Self { std::fs::read_to_string(crate::scanner::dir().join("speed")).ok().and_then(|w| Self::of(w.trim())).unwrap_or(Self::Away) }
    /// Never while he touches the laptop, whatever he chose: then all he does would wait for the photos.
    fn fast(self, idle: Duration) -> bool { match self { Self::Cool => false, Self::Away => idle >= AWAY, Self::Full => idle >= SOON } }
}
/// The scan takes all it can get now.
pub(crate) fn fast() -> bool { Speed::now().fast(crate::apps::win::idle()) }

/// So many photos at one time: one, or one for each core when it goes fast. It is counted once each time that begins, as the work itself
/// takes memory.
pub(crate) fn hands() -> usize {
    static NOW: AtomicUsize = AtomicUsize::new(0);
    // Only the scan asks this, and it goes on until he pauses: the laptop stays awake for it. The screen still goes dark, and a shut lid sleeps.
    unsafe { windows_sys::Win32::System::Power::SetThreadExecutionState(windows_sys::Win32::System::Power::ES_SYSTEM_REQUIRED) };
    let fast = fast();
    FAST.store(fast, Ordering::Relaxed);
    if !fast { NOW.store(0, Ordering::Relaxed); return 1; }
    match NOW.load(Ordering::Relaxed) {
        0 => { let n = many(cores(), free_mb()); NOW.store(n, Ordering::Relaxed); n }
        n => n,
    }
}
pub(crate) const HANDS: usize = 24;

/// A hand needs up to 250 MB for the faces, and 3 GB stay free for the rest of the laptop. The first two are always there.
fn many(cores: usize, free_mb: u64) -> usize { cores.min(2 + (free_mb.saturating_sub(3000) / 250) as usize).clamp(1, HANDS) }

/// The cores, slow ones too, and not the two threads that some of them have: those share one calculator, so a second hand gains nothing there.
fn cores() -> usize {
    use windows_sys::Win32::System::SystemInformation::{GetLogicalProcessorInformation, RelationProcessorCore, SYSTEM_LOGICAL_PROCESSOR_INFORMATION as Info};
    let mut len = 0u32;
    unsafe { GetLogicalProcessorInformation(std::ptr::null_mut(), &mut len) };
    let mut all: Vec<Info> = vec![unsafe { std::mem::zeroed() }; len as usize / size_of::<Info>()];
    let ok = !all.is_empty() && unsafe { GetLogicalProcessorInformation(all.as_mut_ptr(), &mut len) } != 0;
    let n = if ok { all.iter().filter(|i| i.Relationship == RelationProcessorCore).count() } else { 0 };
    if n > 0 { n } else { thread::available_parallelism().map_or(2, |n| n.get() / 2).max(1) }
}

pub(crate) fn free_mb() -> u64 {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..unsafe { std::mem::zeroed() } };
    if unsafe { GlobalMemoryStatusEx(&mut m) } == 0 { 0 } else { m.ullAvailPhys >> 20 }
}

/// Full speed. `hands` says it, and each thread of the scan asks for it before its next photo.
static FAST: AtomicBool = AtomicBool::new(false);

/// Sets this thread to the speed of now. In background mode Windows keeps a thread on the slow cores at a low clock. At full speed it still
/// stands behind the threads of all other programs.
pub(crate) fn gear() {
    use windows_sys::Win32::System::Threading::{GetCurrentThread, SetThreadInformation, SetThreadPriority, ThreadPowerThrottling, THREAD_MODE_BACKGROUND_BEGIN, THREAD_MODE_BACKGROUND_END, THREAD_POWER_THROTTLING_CURRENT_VERSION, THREAD_POWER_THROTTLING_EXECUTION_SPEED, THREAD_POWER_THROTTLING_STATE, THREAD_PRIORITY_BELOW_NORMAL, THREAD_PRIORITY_NORMAL};
    thread_local! { static NOW: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) }; }
    let fast = FAST.load(Ordering::Relaxed);
    if NOW.replace(Some(fast)) == Some(fast) { return; }
    // Nothing asked for: Windows decides again. Asked for and no speed taken away: always the full speed.
    let p = THREAD_POWER_THROTTLING_STATE { Version: THREAD_POWER_THROTTLING_CURRENT_VERSION, ControlMask: if fast { THREAD_POWER_THROTTLING_EXECUTION_SPEED } else { 0 }, StateMask: 0 };
    unsafe {
        let me = GetCurrentThread();
        SetThreadInformation(me, ThreadPowerThrottling, std::ptr::from_ref(&p).cast(), size_of_val(&p) as u32);
        if fast { SetThreadPriority(me, THREAD_MODE_BACKGROUND_END); SetThreadPriority(me, THREAD_PRIORITY_BELOW_NORMAL); }
        else { SetThreadPriority(me, THREAD_PRIORITY_NORMAL); SetThreadPriority(me, THREAD_MODE_BACKGROUND_BEGIN); }
    }
}

/// The rest after a photo that took `took`: none while he is away, as long as the work while he is here.
pub(crate) fn rest(took: Duration) { if !away() { thread::sleep(took); } }

// ---- What the other programs do ----

/// Whole time, time asleep and our own time of the processor since the start.
type Used = (u64, u64, u64);
struct Last { at: Instant, used: Used, busy: bool }

fn used() -> Option<Used> {
    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes, GetSystemTimes};
    let mut t: [FILETIME; 7] = unsafe { std::mem::zeroed() };
    let n = |t: &FILETIME| u64::from(t.dwHighDateTime) << 32 | u64::from(t.dwLowDateTime);
    let [asleep, kernel, user, born, dead, our_kernel, our_user] = &mut t;
    // The time asleep is a part of the kernel's.
    let ok = unsafe { GetSystemTimes(asleep, kernel, user) != 0 && GetProcessTimes(GetCurrentProcess(), born, dead, our_kernel, our_user) != 0 };
    ok.then(|| (n(kernel) + n(user), n(asleep), n(our_kernel) + n(our_user)))
}

/// The share that the others used between two looks.
fn others(a: Used, b: Used) -> f32 {
    let all = b.0.saturating_sub(a.0);
    if all == 0 { return 0.0; }
    all.saturating_sub(b.1.saturating_sub(a.1)).saturating_sub(b.2.saturating_sub(a.2)) as f32 / all as f32
}

fn busy() -> bool {
    static LAST: Mutex<Option<Last>> = Mutex::new(None);
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(l) = last.as_ref().filter(|l| l.at.elapsed() < Duration::from_secs(4)) { return l.busy; }
    let Some(now) = used() else { return false };
    let busy = last.as_ref().is_some_and(|l| others(l.used, now) > if l.busy { BUSY.1 } else { BUSY.0 });
    *last = Some(Last { at: Instant::now(), used: now, busy });
    busy
}

// ---- Many hands ----

/// Does `f` for each, with so many hands at once: it gets the number of its hand. Stops before the next one when `go` says so. What comes
/// back stands in the order of the list, without the ones it did not come to.
pub(crate) fn crew<T: Sync, O: Send>(of: &[T], hands: usize, go: &(dyn Fn() -> bool + Sync), f: impl Fn(usize, &T) -> O + Sync) -> Vec<O> {
    if hands < 2 || of.len() < 2 { return of.iter().take_while(|_| go()).map(|x| f(0, x)).collect(); }
    let (next, out) = (AtomicUsize::new(0), Mutex::new(vec![]));
    thread::scope(|s| for hand in 0..hands.min(of.len()) {
        let (next, out, f) = (&next, &out, &f);
        s.spawn(move || {
            gear();
            crate::review::with_com(|| while go() {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(x) = of.get(i) else { break };
                let o = f(hand, x);
                out.lock().unwrap_or_else(|e| e.into_inner()).push((i, o));
            });
        });
    });
    let mut out = out.into_inner().unwrap_or_else(|e| e.into_inner());
    out.sort_by_key(|x| x.0);
    out.into_iter().map(|x| x.1).collect()
}

/// Milliseconds for one photo, from the last photos more than from the first. With nobody there (`fast`) it goes many times quicker than
/// while he uses the laptop (`slow`), so each has its own. 0: not known yet.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub(crate) struct Pace { pub fast: f32, pub slow: f32 }
impl Pace {
    /// `n` photos took so long, with the rest after them.
    pub fn add(&mut self, hands: usize, n: usize, took: Duration) {
        if n == 0 { return; }
        let one = took.as_secs_f32() * 1000.0 / n as f32;
        let p = if hands > 1 { &mut self.fast } else { &mut self.slow };
        *p = if *p > 0.0 { *p + (one - *p) * (n as f32 / 200.0).min(0.5) } else { one };
    }
    pub fn minutes(&self, left: usize) -> u32 { minutes(if self.fast > 0.0 { self.fast } else { self.slow } * left as f32) }
}
pub(crate) fn minutes(ms: f32) -> u32 { (ms / 60_000.0).ceil() as u32 }

/// How long to wait after something went wrong the `n`th time, such as no internet: ten minutes, then longer, six hours at most.
pub(crate) fn again(n: u32) -> Duration { Duration::from_secs((600 << n.saturating_sub(1).min(6)).min(6 * 3600)) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn many_hands_keep_the_order_and_stop_when_told() {
        let all: Vec<usize> = (0..100).collect();
        let used = Mutex::new(std::collections::HashSet::new());
        let all_here = std::sync::Barrier::new(4); // the first four wait for each other, so each hand has one of them however busy the laptop is
        let double = |hand: usize, x: &usize| { used.lock().unwrap().insert(hand); if *x < 4 { all_here.wait(); } x * 2 };
        assert_eq!(crew(&all, 4, &|| true, double), all.iter().map(|x| x * 2).collect::<Vec<_>>());
        assert_eq!(*used.lock().unwrap(), (0..4).collect());
        for hands in [1, 4] {
            let done = AtomicUsize::new(0);
            let some = crew(&all, hands, &|| done.load(Ordering::SeqCst) < 10, |_, x| { done.fetch_add(1, Ordering::SeqCst); *x });
            assert!((10..14).contains(&some.len()), "{hands}: {}", some.len());
        }
    }

    #[test]
    fn as_many_hands_as_cores_and_memory() {
        assert_eq!([many(14, 20_000), many(14, 4_000), many(14, 500), many(64, 64_000), many(1, 0)], [14, 6, 2, HANDS, 1]);
        assert!((1..=thread::available_parallelism().unwrap().get()).contains(&cores()) && free_mb() > 0);
    }

    #[test]
    fn a_thread_changes_its_gear_and_back() {
        use windows_sys::Win32::System::Threading::{GetCurrentThread, GetThreadPriority};
        let is = || unsafe { GetThreadPriority(GetCurrentThread()) };
        thread::spawn(move || {
            FAST.store(true, Ordering::Relaxed);
            gear();
            assert_eq!(is(), -1);
            FAST.store(false, Ordering::Relaxed);
            gear();
            assert!(is() != -1);
        }).join().unwrap();
    }

    #[test]
    fn he_sets_the_speed() {
        for s in [Speed::Cool, Speed::Away, Speed::Full] { assert_eq!(Speed::of(s.word()), Some(s)); }
        assert_eq!(Speed::of("fast"), None);
        let at = |s: Speed| [0, 5, 10, 60].map(|t| s.fast(Duration::from_secs(t)));
        assert_eq!([Speed::Cool, Speed::Away, Speed::Full].map(at), [[false; 4], [false, false, false, true], [false, false, true, true]], "never at a touch");
    }

    #[test]
    fn the_others_are_counted_without_us_and_the_time_follows_the_last_photos() {
        // Of 1000 the processor slept 300 and we used 200: the others used half.
        assert!((others((5000, 100, 10), (6000, 400, 210)) - 0.5).abs() < 1e-6);
        assert_eq!(others((1, 1, 1), (1, 1, 1)), 0.0);
        assert!(used().is_some());
        let mut p = Pace::default();
        assert_eq!(p.minutes(9), 0);
        p.add(1, 10, Duration::from_secs(20));
        assert_eq!(p.minutes(60), 2);
        for _ in 0..100 { p.add(8, 16, Duration::from_secs(1)); }
        assert_eq!(p.minutes(900), 1, "he went away and it is fast now");
        let was = p.fast;
        p.add(1, 10, Duration::from_secs(90));
        assert_eq!((p.fast, p.minutes(900)), (was, 1), "he is back: the speed without him stays known");
        assert_eq!([again(1), again(2), again(40)].map(|d| d.as_secs()), [600, 1200, 21600]);
    }
}
