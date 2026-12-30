//! What the pet notices of his day: that a key went down (never which one), whether music plays and how loud, the battery, and how long he has
//! been sitting there. Nothing of it is kept, written down or sent.

use std::sync::atomic::AtomicBool;
use windows::Win32::Media::Audio::{Endpoints::IAudioMeterInformation, IMMDeviceEnumerator, MMDeviceEnumerator, eConsole, eRender};
use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx};
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};

/// Typing without looking at the keyboard at all: Windows tells when the last input was. When that is new and the mouse did nothing, it was a key.
#[derive(Default)]
pub struct Keys { last: u32, mouse: u32, /// Seen a moment ago. It counts when no word of the mouse comes after it.
    maybe: bool }
impl Keys {
    /// `mouse`: how many messages of the mouse there have been.
    pub fn step(&mut self, mouse: u32) -> bool {
        let mut i = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, ..Default::default() };
        if !unsafe { GetLastInputInfo(&mut i) }.as_bool() { return false; }
        self.heard(i.dwTime, mouse)
    }
    fn heard(&mut self, now: u32, mouse: u32) -> bool {
        let (new, still) = (now != self.last && self.last != 0, mouse == self.mouse);
        (self.last, self.mouse) = (now, mouse);
        std::mem::replace(&mut self.maybe, new && still) && still
    }
}

/// How loud the speakers or the headphones are now.
pub struct Ear { meter: Option<IAudioMeterInformation>, since: std::time::Instant }
impl Ear {
    pub fn new() -> Ear { unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); } Ear { meter: Ear::open(), since: std::time::Instant::now() } }
    fn open() -> Option<IAudioMeterInformation> {
        unsafe {
            let all: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
            all.GetDefaultAudioEndpoint(eRender, eConsole).ok()?.Activate(CLSCTX_ALL, None).ok()
        }
    }
    pub fn loud(&mut self) -> f32 {
        // Headphones came or went: every few seconds it looks which one is his.
        if self.since.elapsed().as_secs() >= 5 { *self = Ear { meter: Ear::open(), since: std::time::Instant::now() }; }
        self.meter.as_ref().and_then(|m| unsafe { m.GetPeakValue() }.ok()).unwrap_or(0.0)
    }
}

/// Music plays. The thread that looks around writes it.
pub static MUSIC: AtomicBool = AtomicBool::new(false);

/// On battery, and how full it is. A computer without one is always full.
pub fn battery() -> (bool, u8) {
    let mut s = SYSTEM_POWER_STATUS::default();
    if unsafe { GetSystemPowerStatus(&mut s) }.is_err() { return (false, 100); }
    (s.ACLineStatus == 0, if s.BatteryLifePercent > 100 { 100 } else { s.BatteryLifePercent })
}

/// How the day goes, a look at a time.
#[derive(Default)]
pub struct Day { plugged: Option<bool>, tired: bool, sits: f32 }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum News { Plugged, Hour }
impl Day {
    /// Under 20% it is tired, and until 25% it stays so: no going to and fro. On the cable never.
    pub fn power(&mut self, on_battery: bool, percent: u8) -> (bool, Option<News>) {
        let news = (!on_battery && self.plugged == Some(false)).then_some(News::Plugged);
        self.plugged = Some(!on_battery);
        self.tired = on_battery && (percent < 20 || self.tired && percent < 25);
        (self.tired, news)
    }
    /// An hour at the desk. Five minutes away is a break, and it counts from the start again.
    pub fn sits(&mut self, secs: f32, idle: f32) -> Option<News> {
        // A computer that slept was no work.
        if idle > 300.0 || secs > 60.0 { self.sits = 0.0; return None; }
        self.sits += secs;
        if self.sits < 3600.0 { return None; }
        self.sits = 0.0;
        Some(News::Hour)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_is_input_without_the_mouse() {
        let mut k = Keys::default();
        assert_eq!([(10, 0), (10, 0), (20, 0), (20, 0), (20, 0), (30, 0), (30, 1), (40, 2), (40, 2), (50, 2), (60, 2)].map(|(t, m)| k.heard(t, m)), [false, false, false, true, false, false, false, false, false, false, true]);
    }

    #[test]
    fn the_day_makes_it_tired_glad_and_stretch() {
        let mut d = Day::default();
        assert_eq!([(false, 50), (true, 50), (true, 19), (true, 22), (true, 26), (true, 12), (false, 12), (false, 13)].map(|(b, p)| d.power(b, p)),
            [(false, None), (false, None), (true, None), (true, None), (false, None), (true, None), (false, Some(News::Plugged)), (false, None)]);
        let hour = |d: &mut Day, idle: f32| (0..1800).filter(|_| d.sits(2.0, idle) == Some(News::Hour)).count();
        assert_eq!((hour(&mut d, 5.0), hour(&mut d, 400.0)), (1, 0));
        for _ in 0..1700 { d.sits(2.0, 1.0); }
        assert!(d.sits(2.0, 301.0).is_none() && (0..200).all(|_| d.sits(2.0, 1.0).is_none()), "a break starts it again");
    }
}
