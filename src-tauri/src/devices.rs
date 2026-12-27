//! Device connect and disconnect: audio endpoints through IMMNotificationClient. One headset has
//! several endpoints (stereo, hands-free), and connecting one often turns another off, so events are
//! folded per physical device (its container id): it is connected while any of its endpoints is
//! active. The pill hears about it once things settle, and only when that differs from what it last
//! said. Of a new default device only volume.rs hears.
//! A second thread reads the battery of every Bluetooth device each minute and tells the pill at 20%, 10% and 5%.

use crate::pill::{self, note::{device_icon, PLUG}, Kind, Note};
use std::collections::HashMap;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};
use windows::Win32::Devices::DeviceAndDriverInstallation::*;
use windows::Win32::Devices::FunctionDiscovery::{PKEY_Device_ContainerId, PKEY_Device_FriendlyName, PKEY_DeviceInterface_FriendlyName};
use windows::Win32::Devices::Properties::*;
use windows::Win32::Foundation::*;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::StructuredStorage::{PropVariantClear, PropVariantToStringAlloc};
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
use windows::core::*;

const BUILT_IN: &str = "{00000000-0000-0000-FFFF-FFFFFFFFFFFF}";

// Battery level Windows keeps on a Bluetooth device's node (a byte, 0-100).
const DEVPKEY_BLUETOOTH_BATTERY: DEVPROPKEY = DEVPROPKEY { fmtid: GUID::from_u128(0x104ea319_6ee2_4701_bd47_8ddbf425bbe5), pid: 2 };

const DEVPKEY_NAME: DEVPROPKEY = DEVPROPKEY { fmtid: GUID::from_u128(0xb725f130_47ef_101a_a5f1_02608c9eebac), pid: 10 };

#[implement(IMMNotificationClient)]
struct Client(Sender<(String, bool)>);

impl IMMNotificationClient_Impl for Client_Impl {
    fn OnDeviceStateChanged(&self, id: &PCWSTR, state: DEVICE_STATE) -> Result<()> {
        // Called on an audio-service thread: hand off and return at once.
        let _ = self.0.send((unsafe { id.to_string() }.unwrap_or_default(), state == DEVICE_STATE_ACTIVE));
        Ok(())
    }
    fn OnDeviceAdded(&self, _: &PCWSTR) -> Result<()> {
        Ok(())
    }
    fn OnDeviceRemoved(&self, _: &PCWSTR) -> Result<()> {
        Ok(())
    }
    fn OnDefaultDeviceChanged(&self, flow: EDataFlow, role: ERole, _: &PCWSTR) -> Result<()> {
        if flow == eRender && role == eConsole { crate::volume::device_changed(); }
        Ok(())
    }
    fn OnPropertyValueChanged(&self, _: &PCWSTR, _: &PROPERTYKEY) -> Result<()> {
        Ok(())
    }
}

/// Battery levels that raise an alert, highest first.
const LEVELS: [u8; 3] = [20, 10, 5];

/// One device's battery alerts: each level fires once on the way down, and is armed again once the battery
/// is back above it.
#[derive(Default)]
struct Alert(Vec<u8>);

impl Alert {
    /// The reading in percent; Some(level) when the pill should say so now.
    fn update(&mut self, percent: u8) -> Option<u8> {
        self.0.retain(|l| percent <= *l);
        let hit = LEVELS.into_iter().filter(|l| percent <= *l).min()?;
        if self.0.contains(&hit) {
            return None;
        }
        // Dropping past two levels at once (25 to 8) is one alert, not two.
        self.0.extend(LEVELS.into_iter().filter(|l| *l >= hit));
        Some(percent)
    }
}

/// How long a device's endpoints must be quiet before the pill says what changed.
const SETTLE: Duration = Duration::from_millis(1500);

/// Endpoint states folded into devices.
#[derive(Default)]
struct Fold {
    /// endpoint id -> (device key, active)
    ends: HashMap<String, (String, bool)>,
    /// device key -> what the pill last heard (or the state at start)
    said: HashMap<String, bool>,
}

impl Fold {
    /// The state at start: nothing is announced for it.
    fn seed(&mut self, end: &str, device: &str, active: bool) {
        self.ends.insert(end.into(), (device.into(), active));
        let on = self.on(device);
        self.said.insert(device.into(), on);
    }
    fn set(&mut self, end: &str, device: &str, active: bool) { self.ends.insert(end.into(), (device.into(), active)); }
    fn on(&self, device: &str) -> bool { self.ends.values().any(|(d, a)| d == device && *a) }
    /// Once a device is quiet: Some(connected) when that differs from what was last said.
    fn settle(&mut self, device: &str) -> Option<bool> {
        let on = self.on(device);
        (self.said.insert(device.into(), on) != Some(on)).then_some(on)
    }
}

pub fn start() {
    std::thread::Builder::new()
        .name("battery".into())
        .spawn(|| {
            let mut alerts: HashMap<String, Alert> = HashMap::new();
            loop {
                let now = unsafe { batteries() };
                alerts.retain(|k, _| now.iter().any(|(c, ..)| c == k)); // gone: it alerts again when it comes back low
                for (container, name, percent) in now {
                    if let Some(percent) = alerts.entry(container).or_default().update(percent) {
                        pill::note(Note { icon: device_icon(&name), line: format!("Battery {percent}%"), secs: Some(4.0), ..Note::new(Kind::Device, format!("battery {name}"), name) });
                    }
                }
                std::thread::sleep(std::time::Duration::from_secs(60));
            }
        })
        .expect("battery thread");
    std::thread::Builder::new()
        .name("devices".into())
        .spawn(|| again(|late| unsafe { watch(late) }, std::thread::sleep))
        .expect("devices thread");
}

/// Runs `once` until it ends without an error. At sign-in the sound of Windows can be up later than this app, and a watcher that gave up
/// left the volume keys on the old speaker until the next start. It rests longer each time, a minute at most.
fn again(mut once: impl FnMut(bool) -> Result<()>, mut rest: impl FnMut(Duration)) {
    let (mut late, mut secs) = (false, 5);
    while let Err(e) = once(late) {
        eprintln!("devices: {e}");
        rest(Duration::from_secs(secs));
        (late, secs) = (true, (secs * 2).min(60));
    }
}

/// `late`: nobody listened for a while, so another speaker may be the default by now.
unsafe fn watch(late: bool) -> Result<()> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let (tx, rx) = mpsc::channel();
        let client: IMMNotificationClient = Client(tx).into();
        en.RegisterEndpointNotificationCallback(&client)?;
        if late { crate::volume::device_changed(); }
        let mut fold = Fold::default();
        // What is plugged in now, so the first change is judged against it.
        if let Ok(all) = en.EnumAudioEndpoints(eAll, DEVICE_STATE(DEVICE_STATEMASK_ALL)) {
            for i in 0..all.GetCount().unwrap_or(0) {
                let Ok(d) = all.Item(i) else { continue };
                let (Ok(id), Ok(state)) = (d.GetId(), d.GetState()) else { continue };
                let id = id.to_string().unwrap_or_default();
                if let Some((key, _)) = d.OpenPropertyStore(STGM_READ).ok().map(|s| describe(&s, &id)) { fold.seed(&id, &key, state == DEVICE_STATE_ACTIVE); }
            }
        }
        let mut wait: HashMap<String, (Instant, String)> = HashMap::new(); // device key -> (quiet from, name)
        loop {
            let next = wait.values().map(|(t, _)| *t).min();
            let got = match next {
                Some(t) => rx.recv_timeout(t.saturating_duration_since(Instant::now())),
                None => rx.recv().map_err(|_| RecvTimeoutError::Disconnected),
            };
            match got {
                Ok((id, active)) => {
                    let Ok(store) = en.GetDevice(PCWSTR(HSTRING::from(&id).as_ptr())).and_then(|d| d.OpenPropertyStore(STGM_READ)) else { continue };
                    let (key, name) = describe(&store, &id);
                    fold.set(&id, &key, active);
                    let name = name.unwrap_or_else(|| "Audio device".into());
                    wait.insert(key, (Instant::now() + SETTLE, name));
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
            let now = Instant::now();
            let due: Vec<String> = wait.iter().filter(|(_, (t, _))| *t <= now).map(|(k, _)| k.clone()).collect();
            for key in due {
                let Some((_, name)) = wait.remove(&key) else { continue };
                if let Some(connected) = fold.settle(&key) {
                    pill::note(Note { icon: device_icon(&name), line: if connected { "Connected" } else { "Disconnected" }.into(), secs: Some(2.5), ..Note::new(Kind::Device, format!("{PLUG}{key}"), name) });
                }
            }
        }
        Ok(())
    }
}

/// A sound device on Bluetooth, by its endpoint id. One that cannot be read counts as one: it is then left alone.
pub(crate) fn bluetooth(id: &str) -> bool {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let key = PROPERTYKEY { fmtid: DEVPKEY_Device_EnumeratorName.fmtid, pid: DEVPKEY_Device_EnumeratorName.pid };
        let bus = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
            .and_then(|en: IMMDeviceEnumerator| en.GetDevice(PCWSTR(HSTRING::from(id).as_ptr())))
            .and_then(|d| d.OpenPropertyStore(STGM_READ)).ok().and_then(|s| prop(&s, &key));
        bus.is_none_or(|b| b.to_ascii_uppercase().starts_with("BTH"))
    }
}

/// The device an endpoint belongs to (its container id) and the name to show.
/// Built-in audio shares one null container for every jack: there each endpoint is its own device.
unsafe fn describe(store: &IPropertyStore, id: &str) -> (String, Option<String>) {
    unsafe {
        let container = prop(store, &PKEY_Device_ContainerId).filter(|c| c != BUILT_IN);
        let name = match container {
            Some(_) => prop(store, &PKEY_DeviceInterface_FriendlyName),
            None => prop(store, &PKEY_Device_FriendlyName),
        };
        (container.unwrap_or_else(|| id.to_string()), name)
    }
}

unsafe fn prop(store: &IPropertyStore, key: &PROPERTYKEY) -> Option<String> {
    unsafe {
        let mut v = store.GetValue(key).ok()?;
        let s = PropVariantToStringAlloc(&v).ok();
        let _ = PropVariantClear(&mut v);
        let s = s?;
        let out = s.to_string().ok();
        CoTaskMemFree(Some(s.0 as _));
        out.filter(|s| !s.is_empty())
    }
}

/// Every present device that has a Bluetooth battery level: its container id, name and percent.
unsafe fn batteries() -> Vec<(String, String, u8)> {
    unsafe {
        let mut out = Vec::new();
        let Ok(set) = SetupDiGetClassDevsW(None, PCWSTR::null(), None, DIGCF_ALLCLASSES | DIGCF_PRESENT) else { return out };
        let mut info = SP_DEVINFO_DATA { cbSize: size_of::<SP_DEVINFO_DATA>() as u32, ..Default::default() };
        let mut i = 0;
        while SetupDiEnumDeviceInfo(set, i, &mut info).is_ok() {
            i += 1;
            let mut ty = DEVPROPTYPE::default();
            let mut b = [0u8; 1];
            if SetupDiGetDevicePropertyW(set, &info, &DEVPKEY_BLUETOOTH_BATTERY, &mut ty, Some(&mut b), None, 0).is_err() {
                continue;
            }
            let mut buf = [0u8; 16];
            let container = SetupDiGetDevicePropertyW(set, &info, &DEVPKEY_Device_ContainerId, &mut ty, Some(&mut buf), None, 0)
                .map(|_| format!("{:?}", std::ptr::read_unaligned(buf.as_ptr() as *const GUID)))
                .unwrap_or_else(|_| format!("node {i}"));
            let mut name = [0u8; 512];
            let name = SetupDiGetDevicePropertyW(set, &info, &DEVPKEY_NAME, &mut ty, Some(&mut name), None, 0)
                .ok()
                .map(|_| String::from_utf16_lossy(&name.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|c| *c != 0).collect::<Vec<_>>()))
                .filter(|n| !n.is_empty())
                .unwrap_or_else(|| "Bluetooth device".into());
            out.push((container, name, b[0].min(100)));
        }
        let _ = SetupDiDestroyDeviceInfoList(set);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_watcher_that_fails_at_sign_in_tries_again() {
        let (mut calls, mut rests) = (vec![], vec![]);
        again(|late| { calls.push(late); if calls.len() < 7 { Err(windows::core::Error::from(windows::Win32::Foundation::E_FAIL)) } else { Ok(()) } }, |d| rests.push(d.as_secs()));
        assert_eq!(calls, [false, true, true, true, true, true, true], "each new try knows that it is late");
        assert_eq!(rests, [5, 10, 20, 40, 60, 60]);
    }

    #[test]
    fn a_headset_connecting_is_connected_even_when_one_endpoint_turns_off() {
        let mut f = Fold::default();
        f.seed("stereo", "headset", false);
        f.seed("handsfree", "headset", false);
        // Connecting: stereo turns on, hands-free flips on then off as Windows picks a profile.
        f.set("stereo", "headset", true);
        f.set("handsfree", "headset", true);
        f.set("handsfree", "headset", false);
        assert_eq!(f.settle("headset"), Some(true));
        assert_eq!(f.settle("headset"), None, "said once");
        // A profile switch while connected says nothing.
        f.set("stereo", "headset", false);
        f.set("handsfree", "headset", true);
        assert_eq!(f.settle("headset"), None);
        // Off for real: every endpoint inactive.
        f.set("handsfree", "headset", false);
        assert_eq!(f.settle("headset"), Some(false));
    }

    /// What Windows logged on 2026-12-21 at 08:59:21 when a WH-1000XM5 connected: the stereo side turns on and the
    /// microphone turns off right after it. Believing the last event said "Disconnected".
    #[test]
    fn a_real_connect_that_ends_with_the_microphone_off_is_connected() {
        let mut f = Fold::default();
        for end in ["stereo", "handsfree", "mic"] { f.seed(end, "headset", false); }
        let events = [("handsfree", 8), ("mic", 8), ("handsfree", 8), ("handsfree", 1), ("stereo", 8), ("stereo", 1), ("mic", 2), ("mic", 2)];
        for (end, state) in events { f.set(end, "headset", DEVICE_STATE(state) == DEVICE_STATE_ACTIVE); }
        assert_eq!(f.settle("headset"), Some(true));
        // And the real disconnect at 09:32:07.
        for (end, state) in [("stereo", 8), ("mic", 2), ("handsfree", 8)] { f.set(end, "headset", DEVICE_STATE(state) == DEVICE_STATE_ACTIVE); }
        assert_eq!(f.settle("headset"), Some(false));
    }

    #[test]
    fn the_state_at_start_is_not_announced() {
        let mut f = Fold::default();
        f.seed("speakers", "jack", true);
        assert_eq!(f.settle("jack"), None);
        f.set("new", "usb", true); // a device never seen: it counts
        assert_eq!(f.settle("usb"), Some(true));
    }

    #[test]
    fn each_level_alerts_once_and_arms_again_above_it() {
        let mut a = Alert::default();
        assert_eq!(a.update(80), None);
        assert_eq!(a.update(21), None);
        assert_eq!(a.update(20), Some(20));
        assert_eq!(a.update(19), None); // same band: no repeat
        assert_eq!(a.update(20), None);
        assert_eq!(a.update(10), Some(10));
        assert_eq!(a.update(10), None); // "headphones 10%" does not repeat
        assert_eq!(a.update(9), None);
        assert_eq!(a.update(5), Some(5));
        assert_eq!(a.update(1), None);
        // Charged above 20%: all armed again.
        assert_eq!(a.update(60), None);
        assert_eq!(a.update(15), Some(15));
        assert_eq!(a.update(8), Some(8));
    }

    #[test]
    fn a_big_drop_is_one_alert_and_charging_a_bit_re_arms_only_what_it_passed() {
        let mut a = Alert::default();
        assert_eq!(a.update(25), None);
        assert_eq!(a.update(8), Some(8)); // past 20 and 10 at once
        assert_eq!(a.update(9), None);
        assert_eq!(a.update(12), None); // above 10: 10 is armed again, 20 is not
        assert_eq!(a.update(9), Some(9));
        assert_eq!(a.update(15), None);
        assert_eq!(a.update(18), None);
        assert_eq!(a.update(5), Some(5));
    }

    #[test]
    fn a_device_first_seen_low_alerts_once() {
        let mut a = Alert::default();
        assert_eq!(a.update(10), Some(10));
        assert_eq!(a.update(10), None);
    }

    /// Prints every audio endpoint with its container, then every battery found. Run by hand:
    /// cargo test list_endpoints -- --ignored --nocapture
    #[test]
    #[ignore]
    fn list_endpoints() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).unwrap();
            let all = en.EnumAudioEndpoints(eAll, DEVICE_STATE_ACTIVE).unwrap();
            for i in 0..all.GetCount().unwrap() {
                let store = all.Item(i).unwrap().OpenPropertyStore(STGM_READ).unwrap();
                let name = prop(&store, &PKEY_DeviceInterface_FriendlyName);
                let c = prop(&store, &PKEY_Device_ContainerId);
                println!("{name:?} container={c:?}");
            }
            println!("batteries: {:?}", batteries());
        }
    }
}
