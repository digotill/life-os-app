//! The Windows calls behind the Activity page. No program is started, nothing is written down, and no call needs admin rights.

use super::rules::{self, Id, Place, Proc, Who};
use crate::apps::win::{Hive, Key};
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::ptr::{null, null_mut};
use std::time::Instant;
use windows_sys::Win32::Foundation::{CloseHandle, FILETIME, HANDLE, HWND, LPARAM, STATUS_INFO_LENGTH_MISMATCH, UNICODE_STRING};
use windows_sys::Win32::System::Performance::*;
use windows_sys::Win32::System::Threading::*;

fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }
fn text(b: &[u16]) -> String { String::from_utf16_lossy(b.split(|c| *c == 0).next().unwrap_or(&[])) }
fn time(t: FILETIME) -> i64 { ((t.dwHighDateTime as i64) << 32) | t.dwLowDateTime as i64 }

/// An open handle, closed at the end.
struct Open(HANDLE);
impl Drop for Open { fn drop(&mut self) { unsafe { CloseHandle(self.0) }; } }

fn open(pid: u32, rights: u32) -> Option<Open> {
    let h = unsafe { OpenProcess(rights, 0, pid) };
    (!h.is_null()).then_some(Open(h))
}

// ---- The processes ----

/// One process in Windows' own list, as `NtQuerySystemInformation` writes it. Its threads follow it.
#[repr(C)]
struct Listed {
    next: u32,
    threads: u32,
    private: i64,
    faults: u32,
    most_threads: u32,
    cycles: u64,
    start: i64,
    user: i64,
    kernel: i64,
    name: UNICODE_STRING,
    priority: i32,
    pid: usize,
    parent: usize,
    handles: u32,
    session: u32,
    key: usize,
    peak_virtual: usize,
    virt: usize,
    page_faults: u32,
    peak_set: usize,
    set: usize,
    pools: [usize; 4],
    pagefile: usize,
    peak_pagefile: usize,
    pages: usize,
    counts: [i64; 3],
    read: i64,
    written: i64,
    other: i64,
}

/// A process with what it used since it began: processor time in 100 ns, and bytes.
struct Raw { id: Id, parent: u32, session: u32, name: String, mem: u64, cpu: u64, io: u64 }

/// What a process read from the disk and wrote to it. `read` and `written` of `Listed` also count what programs hand to each other, such as
/// the parts of a web view. Windows 10 and 11 write this behind the threads of each process, and the name of the process follows it: a name that
/// comes sooner means that it is not there.
const THREAD: usize = 80; // what the list has on each thread
fn on_disk(at: usize, end: usize, threads: u32, name: usize) -> Option<u64> {
    let from = at + size_of::<Listed>() + threads as usize * THREAD;
    // five counts of the disk, and more behind them
    if name < from + 64 || from + 64 > end { return None; }
    // SAFETY: it lies in the buffer that Windows filled, as was looked at above.
    let [read, written] = unsafe { (from as *const [u64; 2]).read_unaligned() };
    read.checked_add(written)
}

fn list(buf: &mut Vec<u64>) -> Vec<Raw> {
    use windows_sys::Wdk::System::SystemInformation::{NtQuerySystemInformation, SystemProcessInformation};
    let mut out = Vec::new();
    for _ in 0..6 {
        if buf.is_empty() { buf.resize(64 << 10, 0); }
        let mut need = 0u32;
        let code = unsafe { NtQuerySystemInformation(SystemProcessInformation, buf.as_mut_ptr().cast(), (buf.len() * 8) as u32, &mut need) };
        if code == STATUS_INFO_LENGTH_MISMATCH { let n = (need as usize / 8 + (8 << 10)).max(buf.len() * 2); buf.resize(n, 0); continue; }
        if code < 0 { return out; }
        let (start, end) = (buf.as_ptr() as usize, buf.as_ptr() as usize + buf.len() * 8);
        let mut at = start;
        while at + size_of::<Listed>() <= end {
            // SAFETY: Windows wrote whole entries into this buffer, and this one ends inside it.
            let p = unsafe { (at as *const Listed).read_unaligned() };
            let (from, len) = (p.name.Buffer as usize, p.name.Length as usize);
            // SAFETY: the name lies in the same buffer, which is checked first.
            let name = if from >= start && from + len <= end { String::from_utf16_lossy(&(0..len / 2).map(|i| unsafe { p.name.Buffer.add(i).read_unaligned() }).collect::<Vec<_>>()) } else { String::new() };
            out.push(Raw {
                id: (p.pid as u32, p.start), parent: p.parent as u32, session: p.session, name,
                // what only this process holds, as Task Manager counts it
                mem: if p.private > 0 { p.private as u64 } else { p.set as u64 },
                cpu: (p.user + p.kernel).max(0) as u64, io: on_disk(at, end, p.threads, from).unwrap_or((p.read.max(0) + p.written.max(0)) as u64),
            });
            if p.next == 0 { break; }
            at += p.next as usize;
        }
        break;
    }
    out
}

fn full_name(h: &Open) -> Option<String> {
    let (mut path, mut len) = ([0u16; 1024], 1024u32);
    (unsafe { QueryFullProcessImageNameW(h.0, 0, path.as_mut_ptr(), &mut len) } != 0).then(|| String::from_utf16_lossy(&path[..len as usize]))
}

/// The path of a process that nobody may open, such as a service: Windows' own list knows it as `\Device\HarddiskVolume3\...`.
fn listed_name(pid: u32, disks: &[(String, String)]) -> Option<String> {
    use windows_sys::Wdk::System::SystemInformation::NtQuerySystemInformation;
    #[repr(C)]
    struct Ask { pid: usize, name: UNICODE_STRING }
    const PROCESS_ID_INFORMATION: i32 = 88;
    let mut buf = vec![0u16; 1024];
    let mut ask = Ask { pid: pid as usize, name: UNICODE_STRING { Length: 0, MaximumLength: 2048, Buffer: buf.as_mut_ptr() } };
    let code = unsafe { NtQuerySystemInformation(PROCESS_ID_INFORMATION, (&raw mut ask).cast(), size_of::<Ask>() as u32, null_mut()) };
    if code < 0 { return None; }
    let path = String::from_utf16_lossy(buf.get(..ask.name.Length as usize / 2)?);
    disks.iter().find_map(|(device, letter)| path.strip_prefix(device.as_str()).filter(|r| r.starts_with('\\')).map(|r| format!("{letter}{r}")))
}

/// What Windows calls each disk inside: `\Device\HarddiskVolume3` is `C:`.
fn disks() -> Vec<(String, String)> {
    use windows_sys::Win32::Storage::FileSystem::QueryDosDeviceW;
    crate::apps::win::drives().iter().filter_map(|d| {
        let letter = d.trim_end_matches('\\').to_string();
        let mut to = [0u16; 512];
        (unsafe { QueryDosDeviceW(wide(&letter).as_ptr(), to.as_mut_ptr(), 512) } > 0).then(|| (text(&to), letter))
    }).collect()
}

/// The user a process runs as, and whether it has admin rights.
fn owner(h: HANDLE) -> Option<(Vec<u8>, bool)> {
    use windows_sys::Win32::Security::*;
    let mut token = null_mut();
    if unsafe { OpenProcessToken(h, TOKEN_QUERY, &mut token) } == 0 { return None; }
    let token = Open(token);
    let mut buf = [0u64; 32]; // a user and the longest id Windows makes
    let (mut len, mut raised) = (0u32, TOKEN_ELEVATION { TokenIsElevated: 1 });
    unsafe {
        if GetTokenInformation(token.0, TokenUser, buf.as_mut_ptr().cast(), size_of_val(&buf) as u32, &mut len) == 0 { return None; }
        if GetTokenInformation(token.0, TokenElevation, (&raw mut raised).cast(), size_of::<TOKEN_ELEVATION>() as u32, &mut len) == 0 { return None; }
        let sid = (*buf.as_ptr().cast::<TOKEN_USER>()).User.Sid;
        if IsValidSid(sid) == 0 { return None; }
        Some((std::slice::from_raw_parts(sid.cast::<u8>(), GetLengthSid(sid) as usize).to_vec(), raised.TokenIsElevated != 0))
    }
}

/// The number of the one who is signed in, as Windows keeps it. The page Bin finds the own bin by it.
pub fn me() -> Option<Vec<u8>> { owner(unsafe { GetCurrentProcess() }).map(|o| o.0) }

/// Where Life OS, Windows and the one who is signed in are.
pub fn place(only: Option<String>) -> Place {
    use windows_sys::Win32::System::RemoteDesktop::ProcessIdToSessionId;
    let var = |n: &str| std::env::var(n).unwrap_or_default();
    let mut session = 0;
    unsafe { ProcessIdToSessionId(std::process::id(), &mut session) };
    Place {
        windows: var("SystemRoot"), program_data: var("ProgramData"), session, only,
        life: std::env::current_exe().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default(),
        life_home: format!(r"{}\LifeOSDesktop", var("LOCALAPPDATA")),
    }
}

/// What a program calls itself, else its file name.
pub fn called(path: &str) -> String {
    use windows_sys::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW};
    let file = wide(path);
    let own = || -> Option<String> {
        let size = unsafe { GetFileVersionInfoSizeW(file.as_ptr(), null_mut()) };
        if size == 0 { return None; }
        let mut data = vec![0u8; size as usize];
        if unsafe { GetFileVersionInfoW(file.as_ptr(), 0, size, data.as_mut_ptr().cast()) } == 0 { return None; }
        let find = |what: &str| -> Option<&[u16]> {
            let (mut at, mut len) = (null_mut(), 0u32);
            // SAFETY: the answer points into `data`, and `len` counts its letters or bytes.
            (unsafe { VerQueryValueW(data.as_ptr().cast(), wide(what).as_ptr(), &mut at, &mut len) } != 0 && len > 0 && !at.is_null()).then(|| unsafe { std::slice::from_raw_parts(at.cast::<u16>(), len as usize) })
        };
        let tongue = find(r"\VarFileInfo\Translation").filter(|t| t.len() >= 2).map_or("040904b0".into(), |t| format!("{:04x}{:04x}", t[0], t[1]));
        let name = text(find(&format!(r"\StringFileInfo\{tongue}\FileDescription"))?);
        let name = name.trim();
        (!name.is_empty() && name.chars().count() <= 60).then(|| name.to_string())
    };
    own().unwrap_or_else(|| {
        let stem = path.rsplit('\\').next().unwrap_or(path).trim_end_matches(".exe").trim_end_matches(".EXE");
        stem.chars().take(60).collect()
    })
}

// ---- The whole PC ----

#[derive(Clone, Debug, Default, Serialize)]
pub struct Whole {
    /// Percent.
    pub cpu: f64,
    pub cpu_name: String,
    pub mem: u64,
    pub mem_total: u64,
    /// How much of the time a disk was at work, in percent. None: Windows does not count it.
    pub disk: Option<f64>,
    pub disk_read: f64,
    pub disk_write: f64,
    /// Bytes in a second.
    pub net_down: f64,
    pub net_up: f64,
    pub gpu: Option<f64>,
    pub gpu_name: String,
    pub battery: Option<Battery>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Battery {
    pub percent: f64,
    /// The charger is in.
    pub plugged: bool,
    pub charging: bool,
    /// What goes in or out of it.
    pub watts: Option<f64>,
    /// Seconds until it is empty, or full.
    pub left: Option<u32>,
}

fn battery() -> Option<Battery> {
    use windows_sys::Win32::System::Power::{CallNtPowerInformation, GetSystemPowerStatus, SystemBatteryState, SYSTEM_BATTERY_STATE, SYSTEM_POWER_STATUS};
    let mut s: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
    if unsafe { GetSystemPowerStatus(&mut s) } == 0 || s.BatteryFlag & 128 != 0 || s.BatteryLifePercent > 100 { return None; }
    let mut b = SYSTEM_BATTERY_STATE::default();
    let known = unsafe { CallNtPowerInformation(SystemBatteryState, null(), 0, (&raw mut b).cast(), size_of::<SYSTEM_BATTERY_STATE>() as u32) } == 0 && b.BatteryPresent;
    let state = Charge { max: b.MaxCapacity, now: b.RemainingCapacity, rate: b.Rate as i32 };
    Some(charge(s.BatteryLifePercent, s.ACLineStatus == 1, known.then_some(state)))
}

/// In milliwatt hours, and milliwatts: under zero while the battery gives.
struct Charge { max: u32, now: u32, rate: i32 }

fn charge(percent: u8, plugged: bool, b: Option<Charge>) -> Battery {
    // A driver that does not know says the smallest number there is. Nothing in a laptop takes 300 watts.
    let b = b.filter(|b| b.max > 0 && b.rate != i32::MIN && b.rate.unsigned_abs() < 300_000);
    let percent = b.as_ref().map_or(percent as f64, |b| (b.now as f64 / b.max as f64 * 100.0).min(100.0));
    let rate = b.as_ref().map(|b| b.rate as f64).filter(|r| r.abs() >= 100.0);
    let charging = plugged && rate.is_some_and(|r| r > 0.0);
    let left = b.as_ref().zip(rate).and_then(|(b, r)| if r < 0.0 { Some(b.now as f64 / -r) } else if charging { Some(b.max.saturating_sub(b.now) as f64 / r) } else { None });
    Battery { percent, plugged, charging, watts: rate.map(|r| r.abs() / 1000.0), left: left.map(|h| h * 3600.0).filter(|s| *s < 48.0 * 3600.0).map(|s| s as u32) }
}

/// Bytes that came and went through each network card that is there and in use, by its number. The parts Windows builds on top of them
/// count the same bytes again.
fn network() -> HashMap<u64, (u64, u64)> {
    use windows_sys::Win32::NetworkManagement::IpHelper::{FreeMibTable, GetIfTable2, MIB_IF_TABLE2};
    let mut table: *mut MIB_IF_TABLE2 = null_mut();
    let mut cards = HashMap::new();
    unsafe {
        if GetIfTable2(&mut table) != 0 || table.is_null() { return cards; }
        for r in std::slice::from_raw_parts((*table).Table.as_ptr(), (*table).NumEntries as usize) {
            let (hardware, filter) = (r.InterfaceAndOperStatusFlags._bitfield & 1 != 0, r.InterfaceAndOperStatusFlags._bitfield & 2 != 0);
            if hardware && !filter && r.OperStatus == 1 { cards.insert(r.InterfaceLuid.Value, (r.InOctets, r.OutOctets)); }
        }
        FreeMibTable(table.cast());
    }
    cards
}

/// What went through the cards since the look before. One that was not in use then has only its whole total, which is no second's work.
fn passed(was: &HashMap<u64, (u64, u64)>, now: &HashMap<u64, (u64, u64)>) -> (u64, u64) {
    now.iter().filter_map(|(id, n)| was.get(id).map(|w| (n.0.saturating_sub(w.0), n.1.saturating_sub(w.1)))).fold((0, 0), |a, d| (a.0 + d.0, a.1 + d.1))
}

fn memory() -> (u64, u64) {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    if unsafe { GlobalMemoryStatusEx(&mut m) } == 0 { return (0, 0); }
    (m.ullTotalPhys - m.ullAvailPhys, m.ullTotalPhys)
}

/// Time all cores did nothing, and all time, in 100 ns.
fn times() -> (u64, u64) {
    let zero = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
    let (mut idle, mut kernel, mut user) = (zero, zero, zero);
    if unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) } == 0 { return (0, 0); }
    (time(idle) as u64, (time(kernel) + time(user)) as u64) // the kernel's time has the idle time in it
}

/// How much of the time between two looks the cores were at work, in percent.
fn busy(was: (u64, u64), now: (u64, u64)) -> f64 {
    let all = now.1.saturating_sub(was.1).max(1) as f64;
    (100.0 - now.0.saturating_sub(was.0) as f64 / all * 100.0).clamp(0.0, 100.0)
}

/// Windows' own counters for the disks and the graphics chip, by their English names. Dropping it ends them.
struct Counters { query: PDH_HQUERY, disk: [PDH_HCOUNTER; 3], gpu: PDH_HCOUNTER, heat: PDH_HCOUNTER }
// SAFETY: a query has no thread of its own, and only the holder of the lock uses it.
unsafe impl Send for Counters {}
impl Drop for Counters { fn drop(&mut self) { unsafe { PdhCloseQuery(self.query) }; } }

/// Percents over 100 stay as they are: an engine's parts are added first.
const NO_CAP: u32 = 0x8000;

impl Counters {
    fn new() -> Option<Counters> { Counters::of(true) }
    /// `disks`: what the disks do. Without it: how warm the laptop is.
    fn of(disks: bool) -> Option<Counters> {
        let mut query = null_mut();
        if unsafe { PdhOpenQueryW(null(), 0, &mut query) } != 0 { return None; }
        let add = |path: &str| { let mut c = null_mut(); if unsafe { PdhAddEnglishCounterW(query, wide(path).as_ptr(), 0, &mut c) } == 0 { c } else { null_mut() } };
        let disk = if disks { [add(r"\PhysicalDisk(*)\% Idle Time"), add(r"\PhysicalDisk(_Total)\Disk Read Bytes/sec"), add(r"\PhysicalDisk(_Total)\Disk Write Bytes/sec")] } else { [null_mut(); 3] };
        let heat = if disks { null_mut() } else { add(r"\Thermal Zone Information(*)\High Precision Temperature") };
        let c = Counters { query, disk, gpu: add(r"\GPU Engine(*)\Utilization Percentage"), heat };
        unsafe { PdhCollectQueryData(query) }; // speeds need two looks
        Some(c)
    }

    /// Every one of a counter, with its name.
    fn many(&self, c: PDH_HCOUNTER) -> Vec<(String, f64)> {
        if c.is_null() { return vec![]; }
        let (mut size, mut n) = (0u32, 0u32);
        if unsafe { PdhGetFormattedCounterArrayW(c, PDH_FMT_DOUBLE | NO_CAP, &mut size, &mut n, null_mut()) } != PDH_MORE_DATA || size == 0 { return vec![]; }
        let mut buf = vec![0u64; size as usize / 8 + 1];
        if unsafe { PdhGetFormattedCounterArrayW(c, PDH_FMT_DOUBLE | NO_CAP, &mut size, &mut n, buf.as_mut_ptr().cast()) } != 0 { return vec![]; }
        // SAFETY: Windows wrote `n` items and their names into `buf`. A status of 0 or 1 means that the number is good.
        unsafe { std::slice::from_raw_parts(buf.as_ptr().cast::<PDH_FMT_COUNTERVALUE_ITEM_W>(), n as usize) }.iter()
            .filter(|i| i.FmtValue.CStatus <= 1).map(|i| unsafe { (windows::core::PCWSTR(i.szName).to_string().unwrap_or_default(), i.FmtValue.Anonymous.doubleValue) }).collect()
    }

    fn one(&self, c: PDH_HCOUNTER) -> Option<f64> {
        if c.is_null() { return None; }
        let mut v = PDH_FMT_COUNTERVALUE::default();
        if unsafe { PdhGetFormattedCounterValue(c, PDH_FMT_DOUBLE, null_mut(), &mut v) } != 0 || v.CStatus > 1 { return None; }
        // SAFETY: with this format the answer is a double.
        Some(unsafe { v.Anonymous.doubleValue }).filter(|v| v.is_finite())
    }
}

// ---- One look after the other ----

/// What it knows from the look before. A new one needs two looks before it can name a speed.
pub struct Meter {
    at: Instant,
    times: (u64, u64),
    net: HashMap<u64, (u64, u64)>,
    used: HashMap<Id, (u64, u64)>,
    /// The path and the user of each process: asked once.
    known: HashMap<Id, (String, Who)>,
    counters: Option<Counters>,
    disks: Vec<(String, String)>,
    me: Option<Vec<u8>>,
    chips: (String, String),
    buf: Vec<u64>,
}

impl Meter {
    pub fn new() -> Meter {
        let of = |path: &str, name: &str| Key::open(Hive::Machine64, path).map(|k| rules::chip(&k.text(name))).unwrap_or_default();
        let mut m = Meter {
            at: Instant::now(), times: times(), net: network(), used: HashMap::new(), known: HashMap::new(), counters: Counters::new(), disks: disks(),
            me: me(), buf: Vec::new(),
            chips: (of(r"HARDWARE\DESCRIPTION\System\CentralProcessor\0", "ProcessorNameString"), of(r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}\0000", "DriverDesc")),
        };
        m.used = list(&mut m.buf).into_iter().map(|p| (p.id, (p.cpu, p.io))).collect();
        m
    }

    fn who(&mut self, p: &Raw) -> (String, Who) {
        if let Some(k) = self.known.get(&p.id) { return k.clone(); }
        let h = open(p.id.0, PROCESS_QUERY_LIMITED_INFORMATION);
        let path = h.as_ref().and_then(full_name).or_else(|| listed_name(p.id.0, &self.disks)).unwrap_or_default();
        let who = match h.as_ref().and_then(|h| owner(h.0)) {
            None => Who::Unknown,
            Some((sid, _)) if self.me.as_ref() != Some(&sid) => Who::Other,
            Some((_, true)) if !cfg!(test) => Who::Admin, // Wine runs every test as an administrator
            Some(_) => Who::Mine,
        };
        self.known.insert(p.id, (path.clone(), who));
        (path, who)
    }

    pub fn look(&mut self) -> (Whole, Vec<Proc>) {
        if let Some(c) = &self.counters { unsafe { PdhCollectQueryData(c.query) }; }
        let (raw, now, seconds) = (list(&mut self.buf), times(), self.at.elapsed().as_secs_f64().max(0.001));
        let net = network();
        let (down, up) = passed(&self.net, &net);
        self.at = Instant::now();
        let all = now.1.saturating_sub(self.times.1).max(1) as f64;
        let (gpu, each) = self.counters.as_ref().map(|c| rules::graphics(&c.many(c.gpu))).unwrap_or_default();
        let mut whole = Whole {
            cpu: busy(self.times, now), cpu_name: self.chips.0.clone(), gpu_name: self.chips.1.clone(), battery: battery(),
            net_down: down as f64 / seconds, net_up: up as f64 / seconds, ..Default::default()
        };
        (whole.mem, whole.mem_total) = memory();
        if let Some(c) = &self.counters {
            whole.gpu = (!c.gpu.is_null()).then_some(gpu);
            // The busiest disk: the sum of two would hide one that is full of work.
            whole.disk = c.many(c.disk[0]).iter().filter(|(n, _)| n != "_Total").map(|(_, idle)| (100.0 - idle).clamp(0.0, 100.0)).reduce(f64::max);
            (whole.disk_read, whole.disk_write) = (c.one(c.disk[1]).unwrap_or(0.0), c.one(c.disk[2]).unwrap_or(0.0));
        }
        let seen: HashSet<u32> = windows().into_iter().map(|(_, pid)| pid).collect();
        let procs: Vec<Proc> = raw.iter().map(|p| {
            let (path, who) = self.who(p);
            let was = self.used.get(&p.id).copied();
            let since = |now: u64, was: Option<u64>| was.map_or(0, |w| now.saturating_sub(w)) as f64;
            Proc {
                id: p.id, parent: p.parent, session: p.session, name: p.name.clone(), path, who, mem: p.mem,
                cpu: (since(p.cpu, was.map(|w| w.0)) / all * 100.0).min(100.0), disk: (since(p.io, was.map(|w| w.1)) / seconds) as u64, gpu: each.get(&p.id.0).copied().unwrap_or(0.0),
                window: seen.contains(&p.id.0),
            }
        }).filter(|p| p.id.0 != 0).collect();
        self.used = raw.iter().map(|p| (p.id, (p.cpu, p.io))).collect();
        self.known.retain(|id, _| self.used.contains_key(id));
        (self.times, self.net) = (now, net);
        (whole, procs)
    }
}

// ---- The card on Overview ----

/// Three numbers and nothing about any program, so a look costs next to nothing.
#[derive(Serialize)]
pub struct Pulse { /** percent */ pub cpu: f64, pub mem: f64, /** None: Windows does not count it. */ pub gpu: Option<f64>, /** Degrees; None: the laptop says none. */ pub warm: Option<f64> }

/// Outlives the meter, so the number does not go each time the page is left.
static HEAT: std::sync::Mutex<rules::Heat> = std::sync::Mutex::new(rules::Heat { first: None, moved: false });

pub struct Light { times: (u64, u64), counters: Option<Counters> }
impl Light {
    pub fn new() -> Light { Light { times: times(), counters: Counters::of(false) } }
    pub fn look(&mut self) -> Pulse {
        let (was, (used, total)) = (std::mem::replace(&mut self.times, times()), memory());
        if let Some(c) = &self.counters { unsafe { PdhCollectQueryData(c.query) }; }
        let read = |of: fn(&Counters) -> PDH_HCOUNTER| self.counters.as_ref().filter(|c| !of(c).is_null()).map(|c| c.many(of(c)));
        let warm = read(|c| c.heat).and_then(|all| rules::warmest(&all)).filter(|t| HEAT.lock().unwrap_or_else(|e| e.into_inner()).moves(*t));
        Pulse { cpu: busy(was, self.times), mem: used as f64 / total.max(1) as f64 * 100.0, gpu: read(|c| c.gpu).map(|all| rules::graphics(&all).0), warm }
    }
}

// ---- Closing ----

unsafe extern "system" fn each(h: HWND, to: LPARAM) -> i32 {
    // SAFETY: `windows` passes its own list and waits.
    unsafe { (*(to as *mut Vec<HWND>)).push(h) };
    1
}

/// The windows that a person can see, and the process of each. A Store app draws inside a window of Windows: that one is its own then.
fn windows() -> Vec<(HWND, u32)> {
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    let mut all: Vec<HWND> = Vec::new();
    unsafe { EnumWindows(Some(each), (&raw mut all) as LPARAM) };
    let of = |h: HWND| { let mut pid = 0; unsafe { GetWindowThreadProcessId(h, &mut pid) }; pid };
    all.into_iter().filter_map(|h| unsafe {
        if IsWindowVisible(h) == 0 || !GetWindow(h, GW_OWNER).is_null() || GetWindowLongPtrW(h, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW != 0 { return None; }
        let mut class = [0u16; 64];
        GetClassNameW(h, class.as_mut_ptr(), 64);
        let inside = if text(&class) == "ApplicationFrameWindow" { FindWindowExW(h, null_mut(), wide("Windows.UI.Core.CoreWindow").as_ptr(), null()) } else { null_mut() };
        Some((h, of(if inside.is_null() { h } else { inside })))
    }).collect()
}

/// Asks each window to close, as its cross does, and says how many were asked. The app can ask to save first.
pub fn ask(ids: &[Id]) -> usize {
    use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CLOSE};
    windows().into_iter().filter(|(h, pid)| ids.iter().any(|i| i.0 == *pid) && unsafe { PostMessageW(*h, WM_CLOSE, 0, 0) } != 0).count()
}

/// As an administrator: may open the processes of the system too, as the Task Manager does.
pub fn may_debug() {
    use windows_sys::Win32::Security::*;
    let mut token = null_mut();
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY, &mut token) } == 0 { return; }
    let token = Open(token);
    let mut p = TOKEN_PRIVILEGES { PrivilegeCount: 1, Privileges: [LUID_AND_ATTRIBUTES { Luid: Default::default(), Attributes: SE_PRIVILEGE_ENABLED }] };
    unsafe {
        if LookupPrivilegeValueW(null(), wide("SeDebugPrivilege").as_ptr(), &mut p.Privileges[0].Luid) != 0 { AdjustTokenPrivileges(token.0, 0, &p, 0, null_mut(), null_mut()); }
    }
}

/// Ends one process, when its number still belongs to the same one: `fits` sees its path through the same handle that ends it.
pub fn end(id: Id, fits: impl FnOnce(&str) -> bool) -> bool {
    let Some(h) = open(id.0, PROCESS_TERMINATE | PROCESS_QUERY_LIMITED_INFORMATION) else { return false };
    let zero = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
    let (mut start, mut a, mut b, mut c) = (zero, zero, zero, zero);
    if unsafe { GetProcessTimes(h.0, &mut start, &mut a, &mut b, &mut c) } == 0 || time(start) != id.1 { return false; }
    let mut code = 0;
    if unsafe { GetExitCodeProcess(h.0, &mut code) } == 0 || code != 259 { return false; } // 259: it still runs
    full_name(&h).is_some_and(|p| fits(&p)) && unsafe { TerminateProcess(h.0, 1) } != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_went_to_the_disk_counts() {
        let threads = size_of::<Listed>() + 2 * THREAD;
        let mut buf = vec![0u64; threads / 8 + 40];
        (buf[threads / 8], buf[threads / 8 + 1]) = (700, 11);
        let at = buf.as_ptr() as usize;
        let end = at + buf.len() * 8;
        assert_eq!(on_disk(at, end, 2, at + threads + 200), Some(711));
        assert_eq!(on_disk(at, end, 2, at + threads), None, "an older Windows writes the name there");
        assert_eq!(on_disk(at, at + threads + 32, 2, at + threads + 200), None);
        assert_eq!(on_disk(at, end, 2, 0), None, "a process with no name");
    }

    #[test]
    fn a_look_finds_this_test() {
        let mut m = Meter::new();
        let mut n = 0u64;
        let began = Instant::now();
        while began.elapsed().as_millis() < 300 { n = n.wrapping_mul(31).wrapping_add(7); }
        assert!(n != 1);
        let (whole, procs) = m.look();
        assert!(whole.mem > 0 && whole.mem < whole.mem_total && (0.0..=100.0).contains(&whole.cpu), "{whole:?}");
        let me = procs.iter().find(|p| p.id.0 == std::process::id()).expect("this test runs");
        assert_eq!(me.path.to_lowercase(), std::env::current_exe().unwrap().to_string_lossy().to_lowercase());
        assert!(me.id.1 > 0 && me.mem > 1 << 20 && me.cpu > 0.0, "{me:?}");
        assert!(!called(&me.path).is_empty());
    }

    #[test]
    fn a_network_card_that_comes_back_adds_nothing_at_first() {
        let (wire, air) = ((1, (5_000, 700)), (2, (9_000_000, 80_000)));
        assert_eq!(passed(&HashMap::from([wire]), &HashMap::from([(1, (5_300, 750)), air])), (300, 50));
        assert_eq!(passed(&HashMap::from([wire, air]), &HashMap::from([(1, (5_100, 700)), (2, (9_000_900, 80_010))])), (1_000, 10));
        assert_eq!(passed(&HashMap::from([wire, air]), &HashMap::from([(1, (100, 20))])), (0, 0)); // one left, and one began to count again
    }

    #[test]
    fn a_battery_says_its_watts_and_its_time() {
        let b = |now, rate| Some(Charge { max: 50_000, now, rate });
        assert_eq!(charge(60, false, b(30_000, -10_000)), Battery { percent: 60.0, plugged: false, charging: false, watts: Some(10.0), left: Some(3 * 3600) });
        assert_eq!(charge(60, true, b(30_000, 20_000)), Battery { percent: 60.0, plugged: true, charging: true, watts: Some(20.0), left: Some(3600) });
        assert_eq!(charge(100, true, b(50_000, 0)), Battery { percent: 100.0, plugged: true, charging: false, watts: None, left: None });
        // Not enough known: the percent of Windows, and nothing made up.
        for bad in [None, b(30_000, i32::MIN), Some(Charge { max: 0, now: 0, rate: -9000 })] { assert_eq!(charge(42, false, bad), Battery { percent: 42.0, plugged: false, charging: false, watts: None, left: None }); }
    }

    #[test]
    fn a_process_ends_only_by_its_number_and_its_start() {
        use std::os::windows::process::CommandExt;
        // This test's own program again, waiting: nothing else is ever ended here.
        let mut c = std::process::Command::new(std::env::current_exe().unwrap()).args(["--ignored", "--exact", "pc::activity::real::tests::wait_to_be_ended"]).creation_flags(0x0800_0000).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn().unwrap();
        let id = list(&mut vec![]).into_iter().find(|p| p.id.0 == c.id()).expect("it runs").id;
        let me = std::env::current_exe().unwrap().to_string_lossy().to_lowercase();
        assert!(!end((id.0, id.1 + 1), |_| true) && !end(id, |_| false) && c.try_wait().unwrap().is_none());
        assert!(end(id, |p| p.to_lowercase() == me));
        assert_eq!(c.wait().unwrap().code(), Some(1));
        assert!(!end(id, |_| true));
    }

    /// Not a test: what the one above starts and ends.
    #[test]
    #[ignore]
    fn wait_to_be_ended() { std::thread::sleep(std::time::Duration::from_secs(20)); }
}
