//! The pill window: Direct2D drawn into a DirectComposition swap chain, owned by one thread.
//! Hidden means no timer, no drawing: the thread sleeps in MsgWaitForMultipleObjects.
//! On top: the taskbar is a topmost window too, and Explorer lifts it over the others when it is used, so a visible pill
//! goes back up on each frame (`raise`). Windows keeps Start, Search and the notification panel, and the taskbar while
//! one of them is open, in a higher band that only signed apps in Program Files may use: the pill stays under those, so a
//! level leaves when one of them opens, and Windows shows the next one (`hidden` in levels.rs). When the user put the helper of over.rs
//! there, the pill draws on a surface that the helper shows, over all of them, and the window here stays hidden.

use super::{PillEvent, behind::{self, Behind, Soft}, host::{self, Host, Way}, layers::Layers, liquid::{self, Liquid}, look::{self, Look}, note::{Do, Kind, Line, Note, Open, World}, said, splash::{Bead, H, Shell}, spring::{self, Spring}, thumb::{self, Thumb}, times::Watch};
use std::mem::ManuallyDrop;
use std::sync::mpsc::{Receiver, SyncSender};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_HARDWARE;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::DirectComposition::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::RemoteDesktop::{NOTIFY_FOR_THIS_SESSION, WTSRegisterSessionNotification};
use windows::Win32::System::Power::{POWERBROADCAST_SETTING, RegisterPowerSettingNotification};
use windows::Win32::System::SystemServices::GUID_DEVICE_POWER_POLICY_VIDEO_BRIGHTNESS;
use windows::Win32::System::Threading::{GetCurrentThreadId, INFINITE, WaitForSingleObject};
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Shell::{SHQueryUserNotificationState, QUNS_BUSY, QUNS_NOT_PRESENT, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::*;
use windows_numerics::{Matrix3x2, Vector2};

#[path = "probe.rs"]
pub mod probe;

// Sizes in DIPs (pixels at 100% scale). The window is fixed; the capsule is drawn inside it.
const WIN_W: f32 = 464.0; // even in pixels at 125, 150 and 175%, so the pill stands exactly in the middle
const WIN_H: f32 = 72.0;
const CY: f32 = 36.0; // capsule centre, from the window top
/// Gap between the window bottom and the taskbar top. A taskbar that hides itself is counted too: without it the pill stood where the taskbar comes.
const BOTTOM: f32 = 38.0;
const TASKBAR: f32 = 48.0;
/// A large card is the same glass, this much bigger, so far down the screen as the search opens in the window.
const LARGE: f32 = 1.8;
const DOWN: f32 = 0.16;
/// A press or a move of the mouse this short ago: the hands are busy.
const HANDS_MS: u32 = 1200;
pub(super) const CLASS: PCWSTR = w!("LifeOSDesktop.Pill");
const PAD: f32 = 16.0;
/// The picture of a screenshot or clip: its size, its corners, and the room at its left.
const ART: (f32, f32) = (44.0, 26.0);
const ART_ROUND: f32 = 8.0;
const ART_PAD: f32 = 8.0;
/// How far the shadow reaches around the capsule, how far down it falls, and how dark it is.
const REACH: f32 = 11.0;
const FALL: f32 = 2.0;
const SHADOW: f32 = 0.32;
const GAP: f32 = 8.0;
const MIN_W: f32 = 92.0;
const MAX_W: f32 = 420.0;
/// So much smaller it is when it comes, and at most so much too big for a moment.
const SMALLER: f32 = 0.4;
const BIGGER: f32 = 1.03;
/// The widest it can be in that moment, with its shadow, in the window. A short pill goes at most 9 past its width.
const ROOM: f32 = WIN_W / BIGGER - 2.0 * REACH;
/// Bars in the scrolling waveform; one new bar per WAVE_STEP, newest on the right.
const BARS: usize = 24;
const BAR: f32 = 3.0;
const BAR_GAP: f32 = 3.0;
const WAVE_W: f32 = BARS as f32 * (BAR + BAR_GAP) - BAR_GAP;
const WAVE_STEP: f32 = 0.033;

const CHECK: &str = "\u{E73E}";
const ERROR: &str = "\u{E783}";

/// The palette's colours: fill top and bottom, text, voice halo. The window saves the palette's own colours
/// under "pill" in settings.json (see +layout.svelte); these are the cream palette's, for before it has.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Colors { pub top: u32, pub bottom: u32, pub ink: u32, pub halo: u32 }
const CREAM: Colors = Colors { top: 0x4a1624, bottom: 0x2a0b14, ink: 0xfff6ee, halo: 0xc0405a };

/// `#rrggbb` to 0xrrggbb.
fn hex(s: &str) -> Option<u32> { s.strip_prefix('#').filter(|h| h.len() == 6).and_then(|h| u32::from_str_radix(h, 16).ok()) }

/// The colours saved by the window, each falling back to the cream palette's.
pub(crate) fn colors_from(v: Option<&serde_json::Value>) -> Colors {
    let get = |k: &str, d: u32| v.and_then(|v| v.get(k)).and_then(serde_json::Value::as_str).and_then(hex).unwrap_or(d);
    Colors { top: get("top", CREAM.top), bottom: get("bottom", CREAM.bottom), ink: get("ink", CREAM.ink), halo: get("halo", CREAM.halo) }
}

const fn rgb(c: u32, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F { r: ((c >> 16) & 255) as f32 / 255.0, g: ((c >> 8) & 255) as f32 / 255.0, b: (c & 255) as f32 / 255.0, a }
}

enum Item {
    /// Layout, width, height, opacity.
    Text(IDWriteTextLayout, f32, f32, f32),
    /// The liquid of a level: `VOLUME` or `LIGHT`.
    Bar(usize),
    Sun,
    Wave,
    /// The picture of a saved file. Until Windows has it, and when there is none, the tick stands in its frame.
    Art { id: u64, tick: IDWriteTextLayout, size: (f32, f32), picture: Option<ID2D1BitmapBrush1>, fade: Spring },
}

impl Item {
    fn width(&self) -> f32 {
        match self {
            Item::Text(_, w, ..) => *w,
            Item::Bar(_) => liquid::LONG,
            Item::Sun => SUN_W,
            Item::Wave => WAVE_W,
            Item::Art { .. } => ART.0,
        }
    }
}

/// The room before and after a row: a picture sits closer to the round end than words do.
fn pads(row: &[Item]) -> (f32, f32) { (if matches!(row.first(), Some(Item::Art { .. })) { ART_PAD } else { PAD }, PAD) }

/// The two levels, as places in `Pill::liquids`, and what kind of content they are.
const VOLUME: usize = 0;
const LIGHT: usize = 1;
fn level_of(kind: u8) -> Option<usize> { match kind { 4 => Some(VOLUME), 6 => Some(LIGHT), _ => None } }

/// Width of a row of items with gaps between them.
fn row_width(widths: impl Iterator<Item = f32>) -> f32 {
    let (sum, n) = widths.fold((0.0, 0), |(s, n), w| (s + w, n + 1));
    sum + GAP * (n.max(1) - 1) as f32
}

/// The content kind of a note (see `timing` for the others).
const NOTE: u8 = 7;

/// The most that one picture moves on: after a longer wait it goes on from where it was. Pictures that come late jump further, so the motion
/// never runs slower than time itself.
const STEP: Duration = Duration::from_millis(100);

/// How often a pill that stands still goes back on top.
const RAISE_MS: u32 = 100;

/// Above every other topmost window, without taking the focus.
fn raise(hwnd: HWND) {
    let _ = unsafe { SetWindowPos(hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_NOSENDCHANGING) };
}

/// The pill's top edge in pixels: above the taskbar, or at the top of the work area when the caret sits
/// where the pill would cover it (a chat box at the bottom of the screen).
fn place_y(work: (i32, i32), h: i32, gap: i32, caret: Option<(i32, i32)>) -> i32 {
    let bottom = work.1 - h - gap;
    match caret {
        Some((top, bot)) if bot > bottom - gap && top < work.1 => work.0 + gap,
        _ => bottom,
    }
}

/// The caret's top and bottom in screen pixels, when the app in front shows a system caret.
fn caret() -> Option<(i32, i32)> {
    unsafe {
        let tid = GetWindowThreadProcessId(GetForegroundWindow(), None);
        let mut gi = GUITHREADINFO { cbSize: size_of::<GUITHREADINFO>() as u32, ..Default::default() };
        GetGUIThreadInfo(tid, &mut gi).ok()?;
        let r = gi.rcCaret;
        if gi.hwndCaret.is_invalid() || r.bottom <= r.top {
            return None;
        }
        let mut p = [POINT { x: r.left, y: r.top }, POINT { x: r.left, y: r.bottom }];
        let _ = ClientToScreen(gi.hwndCaret, &mut p[0]);
        let _ = ClientToScreen(gi.hwndCaret, &mut p[1]);
        Some((p[0].y, p[1].y))
    }
}

/// The top of the taskbar, or where it comes up when it hides itself.
fn middle((left, right): (i32, i32), wide: i32) -> i32 { left + (right - left - wide) / 2 }
fn over_taskbar(work: i32, screen: i32, dpi: u32) -> i32 { work.min(screen - (TASKBAR * dpi as f32 / 96.0).round() as i32) }

fn pill_width(content: f32, (left, right): (f32, f32)) -> f32 {
    (left + content + right).clamp(MIN_W, MAX_W)
}

/// The room for the sun. Its rays are longest at 100%.
const SUN_W: f32 = 16.0;

/// Brightness from a power-setting change: Some(percent) for a new display brightness. `last` is the one before it.
/// Windows sends the current value once at registration, and now and then the same one twice: neither shows.
fn brightness(guid: &GUID, data: &[u8], last: &std::sync::atomic::AtomicU8) -> Option<u8> {
    if *guid != GUID_DEVICE_POWER_POLICY_VIDEO_BRIGHTNESS || data.len() < 4 { return None; }
    let v = u32::from_le_bytes([data[0], data[1], data[2], data[3]]).min(100) as u8;
    let was = last.swap(v, std::sync::atomic::Ordering::Relaxed);
    (was != super::levels::NONE && was != v).then_some(v)
}

fn volume_glyph(percent: u8, muted: bool) -> &'static str {
    match (muted, percent) {
        (true, _) => "\u{E74F}",
        (_, 0) => "\u{E992}",
        (_, 1..=33) => "\u{E993}",
        (_, 34..=66) => "\u{E994}",
        _ => "\u{E995}",
    }
}

/// Half the width of the part that takes a click, in pixels. 0: every click goes to the program below.
static CLICKS: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
/// Half the width that the window is cut to then, with the shadow.
static CUT: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);

/// Takes clicks on the capsule (`width` DIPs at `scale`), or lets them all through. `now` is how wide it is at this moment:
/// a wider pill is not cut while it gets smaller, but once it is there.
fn clickable(hwnd: HWND, on: bool, width: f32, now: f32, scale: f32) {
    let px = |v: f32| (v * scale).round() as i32;
    // The window is only as big as the pill and its shadow, so a click beside them reaches the program below.
    let (w, h) = (width.max(now) / 2.0 + REACH + 1.0, H / 2.0 + REACH + FALL);
    let (half, wide) = if on { (px(width / 2.0), px(w)) } else { (0, 0) };
    let was = [(&CLICKS, half), (&CUT, wide)].map(|(at, v)| at.swap(v, std::sync::atomic::Ordering::Relaxed) == v);
    if was == [true, true] { return; }
    let cut = [px(WIN_W / 2.0 - w), px(CY - h), px(WIN_W / 2.0 + w), px(CY + h), px(2.0 * h)];
    let [l, t, r, b, round] = cut;
    super::over::click(if on { [half, px(H / 2.0), l, t, r, b, round] } else { [0; 7] });
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let through = WS_EX_TRANSPARENT.0 as isize;
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, if on { style & !through } else { style | through });
        let region = on.then(|| CreateRoundRectRgn(l, t, r, b, round, round));
        SetWindowRgn(hwnd, region, false);
    }
}

/// A click this far from the middle of the window is on the capsule, not on its shadow. All in pixels.
fn on_capsule(x: i32, y: i32, half: i32, scale: f32) -> bool { half > 0 && x.abs() <= half && y.abs() as f32 <= H / 2.0 * scale }

/// How things are around the pill. Read only while a note shows, waits or is planned, twice a second at most.
struct Outside {
    at: Instant,
    /// A game, a film or a talk fills the screen.
    quiet: bool,
    locked: bool,
    hands: bool,
    says: serde_json::Value,
    /// Settings: the app's sounds are on, and the pill's too.
    sound: bool,
}

impl Outside {
    fn look() -> Outside {
        let state = unsafe { SHQueryUserNotificationState() }.unwrap_or_default();
        let settings = crate::settings::read();
        Outside {
            at: Instant::now(),
            quiet: [QUNS_BUSY, QUNS_RUNNING_D3D_FULL_SCREEN, QUNS_PRESENTATION_MODE].contains(&state) || crate::dictation::paste::fullscreen(),
            locked: state == QUNS_NOT_PRESENT,
            hands: hands(),
            says: settings.get("pill_says").cloned().unwrap_or_default(),
            sound: ["sounds", "pill_says"].iter().all(|k| settings.get(k).map(|v| v.get("sound").unwrap_or(v)).and_then(serde_json::Value::as_bool).unwrap_or(true)),
        }
    }
}

/// The mouse moved or a key went down a moment ago.
fn hands() -> bool {
    use windows::Win32::{System::SystemInformation::GetTickCount, UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO}};
    let mut l = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, ..Default::default() };
    unsafe { GetLastInputInfo(&mut l).as_bool() && GetTickCount().wrapping_sub(l.dwTime) < HANDS_MS }
}

/// The window in front is one of Life OS.
fn own_window() -> bool {
    let own = std::env::current_exe().map(|p| p.to_string_lossy().to_lowercase()).unwrap_or_default();
    !own.is_empty() && crate::pc::files::front_exe().to_lowercase() == own
}

/// The process still runs.
fn alive(pid: u32) -> bool {
    use windows::Win32::System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE};
    unsafe {
        let Ok(h) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) else { return false };
        let runs = WaitForSingleObject(h, 0) == WAIT_TIMEOUT;
        let _ = CloseHandle(h);
        runs
    }
}

pub(super) fn wake(tid: u32) {
    unsafe {
        let _ = PostThreadMessageW(tid, WM_APP, WPARAM(0), LPARAM(0));
    }
}

pub(super) fn run(rx: Receiver<PillEvent>, ready: SyncSender<Option<u32>>) {
    let mut pill = match unsafe { Pill::new() } {
        Ok(p) => p,
        Err(e) => {
            eprintln!("pill: {e}");
            let _ = ready.send(None);
            return;
        }
    };
    let mut msg = MSG::default();
    unsafe {
        // Decoding uses most cores: without this the wave stuttered while the user talked.
        super::quick();
        let _ = PeekMessageW(&mut msg, None, 0, 0, PM_NOREMOVE); // creates the queue
        let _ = ready.send(Some(GetCurrentThreadId()));
        // What it draws with is made now, or the first level after the start would wait for it.
        pill.prepare();
    }
    let mut line = Line::default();
    let mut outside: Option<Outside> = None;
    let mut stepped = Instant::now();
    let mut book: Vec<(Note, bool)> = vec![]; // what goes on the bell's list, and whether it showed
    loop {
        unsafe {
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                if msg.message == WM_QUIT {
                    return;
                }
                DispatchMessageW(&msg);
            }
        }
        let now = Instant::now();
        let all = super::newest(rx.try_iter().collect());
        let news = !all.is_empty();
        for e in all {
            let ms = super::unix_ms();
            match e {
                PillEvent::Note(n) => line.say(n, ms),
                PillEvent::Unsay(topic) => line.unsay(&topic, ms),
                PillEvent::Clicked => if let Some(open) = line.clicked(ms) { go(open) },
                PillEvent::Behind(soft) => pill.behind(soft),
                PillEvent::Picture(t) => pill.picture(t),
                PillEvent::Settings => pill.stale = true,
                e => pill.event(e, now),
            }
        }
        // The notes need no look at every frame of a move. When dictation or the volume ends, the next one takes over at
        // once: waiting for the next look let the pill go out and come in again.
        let free = pill.hide_at.is_some_and(|t| now >= t);
        // A level has the pill for a moment: the notes, and all that is asked of Windows for them, wait until it goes.
        let level = pill.visible && level_of(pill.kind).is_some() && !free;
        if !level && (news || free || now - stepped >= Duration::from_millis(RAISE_MS as u64)) && !line.idle() {
            stepped = now;
            if outside.as_ref().is_none_or(|o| now - o.at >= Duration::from_millis(500)) { outside = Some(Outside::look()); }
            let Some(o) = &outside else { continue };
            let on = |k: Kind| o.says.get(k.name()).and_then(serde_json::Value::as_bool).unwrap_or(true);
            match line.step(&World { now: super::unix_ms(), covered: pill.covered(now) || o.locked, quiet: o.quiet, hands: o.hands, on: &on, alive: &alive }) {
                Do::Nothing => {}
                Do::Hide => pill.hide_note(now),
                Do::Show { mut note, new } => {
                    // His own window is in front: it says this itself, in its middle (shell/Bell.svelte reads said.json).
                    note.here = new && note.kind.news() && !note.answer && !o.quiet && own_window();
                    if note.here { crate::pet::react("post"); } // no pill, so the cat by the mouse brings it
                    // Over a game a press goes through it, but what rings can be stopped anywhere.
                    if note.here { line.clicked(super::unix_ms()); } else { pill.note(&note, new, !o.quiet || note.kind == Kind::Alarm); }
                    if new {
                        if note.sounds() && o.sound { super::chime::play(); }
                        book.push((note, true));
                    }
                }
            }
            book.extend(line.take_missed());
        }
        crate::pet::perch::focus(line.focus(), super::unix_ms());
        let moving = pill.tick(now);
        if pill.stale && !pill.visible { unsafe { pill.prepare() }; }
        if pill.visible {
            raise(pill.hwnd);
            // Start opened over it: it leaves, as Windows shows the next level.
            if level_of(pill.kind).is_some() && super::levels::hidden() { pill.hide_at = Some(now); }
        }
        if moving {
            pill.gfx.iter().for_each(Gfx::wait);
            continue;
        }
        // On the disk when the pill stands still, so a slow disk never holds up a move.
        if !book.is_empty() { said::add(&std::mem::take(&mut book)); }
        let ms = pill.hide_at.map_or(INFINITE, |t| t.saturating_duration_since(Instant::now()).as_millis() as u32 + 1);
        let ms = line.sleep(super::unix_ms()).map_or(ms, |t| ms.min(t as u32 + 1));
        let ms = if pill.visible { ms.min(RAISE_MS) } else { ms };
        unsafe {
            MsgWaitForMultipleObjects(None, false, ms, QS_ALLINPUT);
        }
    }
}

/// What a click opens: a page of the app. A screenshot opens on the Screenshots page, a clip or recording on the Clips page.
fn go(open: Open) {
    let done = match open {
        Open::Nothing => return,
        Open::Clock(what) => return crate::clock::ring::press(what),
        Open::File(path) => {
            let page = if crate::library::is_image(&path) { "/photos/screenshots" } else { "/photos/clips" };
            crate::open_ui(&["--go", page, "--clip", &path.to_string_lossy()])
        }
        Open::Page(page) => crate::open_ui(&["--go", &page]),
    };
    if let Err(e) = done { super::send(PillEvent::Error(format!("Could not open it: {e}"))); }
}

/// What lies under the colour: the soft copy, and the one before it until the new one has faded in.
struct Under { old: Option<ID2D1BitmapBrush1>, new: ID2D1BitmapBrush1, fade: Spring }

/// Everything one frame is drawn with.
struct Canvas {
    d2: ID2D1Factory1,
    dc: ID2D1DeviceContext,
    look: Look,
    tint: ID2D1SolidColorBrush,
    ink: ID2D1SolidColorBrush,
    halo: ID2D1SolidColorBrush,
    shade: ID2D1SolidColorBrush,
    /// A little light on the top half of the glass, and its fine edge.
    sheen: ID2D1LinearGradientBrush,
    rim: ID2D1LinearGradientBrush,
    /// The shadow: along the straight part, and around the two ends.
    along: ID2D1LinearGradientBrush,
    round: ID2D1RadialGradientBrush,
    /// The liquid of the volume and of the brightness, and what the glass turns to when the pill closes.
    flow: [ID2D1LinearGradientBrush; 2],
    water: ID2D1SolidColorBrush,
    under: Option<Under>,
}

/// How dark the shadow is at `at`, from the middle line of the capsule (0) to where the shadow ends (1). The same as
/// `0 2px 10px` in CSS.
fn shadow(at: f32) -> f32 {
    let t = ((at * (H / 2.0 + REACH) - H / 2.0 + 10.0) / 20.0).clamp(0.0, 1.0);
    SHADOW * (1.0 - t * t * (3.0 - 2.0 * t))
}

impl Canvas {
    unsafe fn new(dxgi: &IDXGIDevice, look: Look) -> Result<Canvas> {
        unsafe {
            let d2: ID2D1Factory1 = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let dc = d2.CreateDevice(dxgi)?.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
            // Grayscale: ClearType needs an opaque background.
            dc.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            // Each gradient is one colour that fades, so the plain call of the first Direct2D is enough.
            let plain_dc: &ID2D1RenderTarget = &dc;
            let stops = |stops: &[D2D1_GRADIENT_STOP]| plain_dc.CreateGradientStopCollection(stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP);
            let fades = |c: u32, line: &[(f32, f32)]| -> Result<ID2D1LinearGradientBrush> {
                let line: Vec<_> = line.iter().map(|(position, a)| D2D1_GRADIENT_STOP { position: *position, color: rgb(c, *a) }).collect();
                dc.CreateLinearGradientBrush(&D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES::default(), None, &stops(&line)?)
            };
            let sheen = fades(0xffffff, &[(0.0, 0.07), (0.6, 0.0), (1.0, 0.0)])?;
            let rim = fades(0xffffff, &[(0.0, 0.28), (0.35, 0.16), (1.0, 0.16)])?;
            let flow = |c| fades(c, &[(0.0, look::DEEP), (1.0, 1.0)]);
            let dark = |at: &dyn Fn(f32) -> f32| (0..=32).map(|i| i as f32 / 32.0).map(|position| D2D1_GRADIENT_STOP { position, color: rgb(0, shadow(at(position))) }).collect::<Vec<_>>();
            let along = dc.CreateLinearGradientBrush(&D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES::default(), None, &stops(&dark(&|p| (2.0 * p - 1.0).abs()))?)?;
            let ring = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES { radiusX: H / 2.0 + REACH, radiusY: H / 2.0 + REACH, ..Default::default() };
            let round = dc.CreateRadialGradientBrush(&ring, None, &stops(&dark(&|p| p))?)?;
            let plain = |c| dc.CreateSolidColorBrush(&rgb(c, 1.0), None);
            Ok(Canvas { flow: [flow(look.ink)?, flow(look::WARM)?], water: plain(look.water)?, tint: plain(look.tint)?, ink: plain(look.ink)?, halo: plain(look.halo)?, shade: plain(0)?, sheen, rim, along, round, under: None, look, d2, dc })
        }
    }

    /// The bitmap that is drawn on.
    unsafe fn target(&self, bitmap: &ID2D1Bitmap1, dpi: f32) {
        unsafe {
            self.dc.SetTarget(bitmap);
            self.dc.SetDpi(dpi, dpi);
        }
    }

    /// A brush of a small picture that is there from corner to corner. It goes on past the edge with its last pixels.
    unsafe fn picture(&self, bgra: &[u8], w: u32, h: u32) -> Result<ID2D1BitmapBrush1> {
        unsafe {
            let props = D2D1_BITMAP_PROPERTIES1 { pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpiX: 96.0, dpiY: 96.0, ..Default::default() };
            let bitmap = self.dc.CreateBitmap(D2D_SIZE_U { width: w, height: h }, Some(bgra.as_ptr() as *const _), w * 4, &props)?;
            let how = D2D1_BITMAP_BRUSH_PROPERTIES1 { extendModeX: D2D1_EXTEND_MODE_CLAMP, extendModeY: D2D1_EXTEND_MODE_CLAMP, interpolationMode: D2D1_INTERPOLATION_MODE_LINEAR };
            self.dc.CreateBitmapBrush(&bitmap, Some(&how), None)
        }
    }

    /// A new copy of what is behind fades in over the last one.
    unsafe fn lay(&mut self, s: &Soft) -> Result<()> {
        let new = unsafe { self.picture(&s.bgra, s.w, s.h)? };
        let mut fade = Spring::new(0.0, spring::TEXT, 0.004);
        fade.target = 1.0;
        self.under = Some(Under { old: self.under.take().map(|u| u.new), new, fade });
        Ok(())
    }

    unsafe fn capsule(&self, r: &D2D_RECT_F, grow: f32, brush: &ID2D1Brush) {
        unsafe { self.dc.FillRoundedRectangle(&rounded(r, grow), brush) }
    }

    unsafe fn ring(&self, r: &D2D_RECT_F, grow: f32, wide: f32, brush: &ID2D1Brush) {
        unsafe { self.dc.DrawRoundedRectangle(&rounded(r, grow), brush, wide, None) }
    }

    /// The area inside these points, which are counted from `(x, y)`.
    unsafe fn fill(&self, points: &[[f32; 2]], x: f32, y: f32, brush: &ID2D1Brush) -> Result<()> {
        let at: Vec<Vector2> = points.iter().map(|p| Vector2 { X: x + p[0], Y: y + p[1] }).collect();
        let Some(first) = at.first() else { return Ok(()) };
        unsafe {
            let area = self.d2.CreatePathGeometry()?;
            let pen = area.Open()?;
            pen.BeginFigure(*first, D2D1_FIGURE_BEGIN_FILLED);
            pen.AddLines(&at[1..]);
            pen.EndFigure(D2D1_FIGURE_END_CLOSED);
            pen.Close()?;
            self.dc.FillGeometry(&area, brush, None);
        }
        Ok(())
    }

    /// One droplet of the splash, with a little light on it.
    unsafe fn bead(&self, b: Bead, whole: &Matrix3x2) {
        let mid = Vector2 { X: WIN_W / 2.0 + b.x, Y: CY + b.y };
        unsafe {
            self.water.SetOpacity(b.shows);
            self.dc.SetTransform(&(Matrix3x2::rotation_around(b.turn.to_degrees(), mid) * *whole));
            self.dc.FillEllipse(&D2D1_ELLIPSE { point: mid, radiusX: b.long, radiusY: b.size }, &self.water);
            self.ink.SetOpacity(b.shows * 0.3);
            self.dc.SetTransform(whole);
            self.dc.FillEllipse(&D2D1_ELLIPSE { point: Vector2 { X: mid.X - 0.3 * b.size, Y: mid.Y - 0.35 * b.size }, radiusX: b.size * 0.3, radiusY: b.size * 0.3 }, &self.ink);
        }
    }

    /// The soft shadow around the capsule `r`: two half rings and a band between them. Their edges are not smoothed, so no
    /// line shows where they meet.
    unsafe fn cast(&self, r: &D2D_RECT_F, shows: f32) {
        let half = (r.bottom - r.top) / 2.0;
        let (cy, reach) = ((r.top + r.bottom) / 2.0 + FALL, half + REACH);
        let (a, b) = (r.left + half, (r.right - half).max(r.left + half));
        let part = |left, right| D2D_RECT_F { left, top: cy - reach, right, bottom: cy + reach };
        unsafe {
            self.dc.SetAntialiasMode(D2D1_ANTIALIAS_MODE_ALIASED);
            self.along.SetStartPoint(Vector2 { X: 0.0, Y: cy - reach });
            self.along.SetEndPoint(Vector2 { X: 0.0, Y: cy + reach });
            self.along.SetOpacity(shows);
            self.dc.FillRectangle(&part(a, b), &self.along);
            self.round.SetOpacity(shows);
            self.round.SetRadiusX(reach);
            self.round.SetRadiusY(reach);
            for (x, rect) in [(a, part(a - reach, a)), (b, part(b, b + reach))] {
                self.round.SetCenter(Vector2 { X: x, Y: cy });
                self.dc.FillRectangle(&rect, &self.round);
            }
            self.dc.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
        }
    }
}

/// The capsule `r`, or one that is bigger by `grow` on each side.
fn rounded(r: &D2D_RECT_F, grow: f32) -> D2D1_ROUNDED_RECT {
    let round = (r.bottom - r.top) / 2.0 + grow;
    D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: r.left - grow, top: r.top - grow, right: r.right + grow, bottom: r.bottom + grow }, radiusX: round, radiusY: round }
}

struct Gfx {
    dxgi: IDXGIDevice,
    canvas: Canvas,
    swap: IDXGISwapChain1,
    /// Signalled when the pill's own monitor is ready for the next frame.
    frame: HANDLE,
    colors: Colors,
    px: (i32, i32),
    /// The blur of Windows was asked for. `host` is None when it did not work.
    asked: bool,
    host: Option<Host>,
    /// What the helper above Start shows, and its number. None: the pill shows in its own window.
    over: Option<(HANDLE, i32)>,
    _plain: Option<(IDCompositionVisual, IDCompositionTarget, IDCompositionDevice)>,
}

/// A surface that the helper above Start can show.
struct Surface(HANDLE);
impl Surface {
    /// 3: for reading and writing.
    unsafe fn new() -> Result<Surface> { Ok(Surface(unsafe { DCompositionCreateSurfaceHandle(3, None)? })) }
    fn number(self) -> (HANDLE, i32) {
        static MADE: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(1);
        let h = self.0;
        std::mem::forget(self);
        (h, MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
    }
}
impl Drop for Surface { fn drop(&mut self) { let _ = unsafe { CloseHandle(self.0) }; } }

unsafe fn device() -> Result<IDXGIDevice> {
    let mut d3d = None;
    unsafe { D3D11CreateDevice(None, D3D_DRIVER_TYPE_HARDWARE, HMODULE::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT, None, D3D11_SDK_VERSION, Some(&mut d3d), None, None)? };
    d3d.ok_or(Error::from(E_FAIL))?.cast()
}

fn bitmap_props(options: D2D1_BITMAP_OPTIONS, dpi: f32) -> D2D1_BITMAP_PROPERTIES1 {
    D2D1_BITMAP_PROPERTIES1 {
        pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
        dpiX: dpi,
        dpiY: dpi,
        bitmapOptions: options,
        colorContext: ManuallyDrop::new(None),
    }
}

impl Gfx {
    unsafe fn new(hwnd: HWND, px: (i32, i32), dpi: f32, colors: Colors, asked: bool, over: bool) -> Result<Gfx> {
        unsafe {
            let dxgi = device()?;
            let factory: IDXGIFactory2 = CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(0))?;
            let desc = DXGI_SWAP_CHAIN_DESC1 {
                Width: px.0 as u32,
                Height: px.1 as u32,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                BufferCount: 2,
                SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
                AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
                Flags: DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT.0 as u32,
                ..Default::default()
            };
            let surface = if over { Some(Surface::new()?) } else { None };
            let swap = match &surface {
                // The same, but on a surface with a handle, which another program can show too.
                Some(s) => factory.cast::<IDXGIFactoryMedia>()?.CreateSwapChainForCompositionSurfaceHandle(&dxgi, Some(s.0), &desc, None)?,
                None => factory.CreateSwapChainForComposition(&dxgi, &desc, None)?,
            };
            let swap2: IDXGISwapChain2 = swap.cast()?;
            swap2.SetMaximumFrameLatency(1)?;
            let frame = swap2.GetFrameLatencyWaitableObject();
            let canvas = Gfx::canvas(&dxgi, &swap, colors, dpi)?;
            let host = asked.then(|| Host::new(hwnd, &swap, px)).and_then(|h| h.inspect_err(|e| eprintln!("pill blur: {e}")).ok());
            let plain = if host.is_none() && !over {
                let dcomp: IDCompositionDevice = DCompositionCreateDevice(&dxgi)?;
                let target = dcomp.CreateTargetForHwnd(hwnd, true)?;
                let visual = dcomp.CreateVisual()?;
                visual.SetContent(&swap)?;
                target.SetRoot(&visual)?;
                dcomp.Commit()?;
                Some((visual, target, dcomp))
            } else { None };
            let g = Gfx { dxgi, canvas, swap, frame, colors, px, asked, host, over: surface.map(Surface::number), _plain: plain };
            g.wait(); // takes the frame a new swap chain starts with, so one frame waits at most
            Ok(g)
        }
    }

    /// Brushes in these colours, that draw on the swap chain.
    unsafe fn canvas(dxgi: &IDXGIDevice, swap: &IDXGISwapChain1, colors: Colors, dpi: f32) -> Result<Canvas> {
        unsafe {
            let canvas = Canvas::new(dxgi, look::look(colors))?;
            let surface: IDXGISurface = swap.GetBuffer(0)?;
            canvas.target(&canvas.dc.CreateBitmapFromDxgiSurface(&surface, Some(&bitmap_props(D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW, dpi)))?, dpi);
            Ok(canvas)
        }
    }

    /// Until the monitor takes the next frame: 120 a second on a 120 Hz screen. A hidden window may never say so.
    fn wait(&self) {
        unsafe { WaitForSingleObject(self.frame, 50) };
    }
}

impl Drop for Gfx {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.frame) };
        if let Some((surface, _)) = self.over { let _ = unsafe { CloseHandle(surface) }; }
    }
}

struct Pill {
    hwnd: HWND,
    dw: IDWriteFactory,
    text: IDWriteTextFormat,
    icons: IDWriteTextFormat,
    /// Kept while hidden (about 30 MB): made again it took 200 ms, so the pill showed late.
    gfx: Option<Gfx>,
    dpi: f32,
    visible: bool,
    /// What shows, or comes next, is a large card.
    large: bool,
    idle: bool,
    hide_at: Option<Instant>,
    lasting: super::Lasting,
    /// How long he talks, as it shows.
    talked: String,
    /// What kind of content shows, so a new event of the same kind updates in place.
    kind: u8,
    shimmer: bool,
    layers: Layers<Vec<Item>>,
    /// Where the window stands.
    at: RECT,
    /// Windows leaves the pill out of screen copies.
    hidden: bool,
    way: Way,
    /// What settings.json says. Read while nothing shows, so a slow disk never holds up a key. `stale`: to be read again.
    says: (Colors, Way),
    stale: bool,
    watch: Watch,
    /// The thread that copies what is behind, and which showing it works for.
    behind: Option<Behind>,
    showing: u64,
    /// The lightest part behind, once a copy told it.
    lightest: Option<f32>,
    /// How strong the colour over the glass is.
    strength: Spring,
    /// Counts the pictures of saved files.
    pictures: u64,
    level: f32,
    lvl: f32,
    /// Recent mic levels, oldest first, and when the last one was pushed.
    hist: std::collections::VecDeque<f32>,
    pushed: Instant,
    w: Spring,
    p: Spring,
    /// The size of a note's icon, which pops in once.
    pop: Spring,
    /// The volume and the brightness as water, the sun beside the brightness (0 to 1), and how the pill closes after them.
    liquids: [Liquid; 2],
    glide: super::Glide,
    sun: Spring,
    shell: Shell,
    t0: Instant,
    last: Instant,
}

/// How solid the softest words are, None when there are none. The number of a sound that is off is dim on purpose, and does not count.
fn softest(items: &[Item]) -> Option<f32> {
    items.iter().filter_map(|i| if let Item::Text(.., a) = i { Some(*a) } else { None }).filter(|a| *a > 0.5).reduce(f32::min)
}

impl Pill {
    unsafe fn new() -> Result<Pill> {
        unsafe {
            SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            let inst = GetModuleHandleW(None)?;
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(wndproc), hInstance: inst.into(), lpszClassName: CLASS, ..Default::default() });
            // Layered + transparent makes every click fall through to the window below.
            let hwnd = CreateWindowExW(
                WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT | WS_EX_LAYERED,
                CLASS,
                w!("Life OS pill"),
                WS_POPUP,
                0, 0, 1, 1,
                None, None, Some(inst.into()), None,
            )?;
            SetLayeredWindowAttributes(hwnd, COLORREF(0), 255, LWA_ALPHA)?;
            // Not in screenshots and clips; before Windows 10 2004 it stays in them.
            let _ = SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE);
            let mut seen = 0;
            let hidden = GetWindowDisplayAffinity(hwnd, &mut seen).is_ok() && seen == WDA_EXCLUDEFROMCAPTURE.0;
            // Brightness changes come to this window as WM_POWERBROADCAST (see wndproc).
            let _ = RegisterPowerSettingNotification(HANDLE(hwnd.0), &GUID_DEVICE_POWER_POLICY_VIDEO_BRIGHTNESS, DEVICE_NOTIFY_WINDOW_HANDLE);
            let _ = WTSRegisterSessionNotification(hwnd, NOTIFY_FOR_THIS_SESSION);
            Pill::of(hwnd, hidden)
        }
    }

    /// A pill for this window, with nothing in it yet.
    unsafe fn of(hwnd: HWND, hidden: bool) -> Result<Pill> {
        unsafe {
            let dw: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let format = |family: PCWSTR, size| -> Result<IDWriteTextFormat> {
                let f = dw.CreateTextFormat(family, None, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, size, w!("en-us"))?;
                f.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
                let sign = dw.CreateEllipsisTrimmingSign(&f)?;
                f.SetTrimming(&DWRITE_TRIMMING { granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER, ..Default::default() }, &sign)?;
                Ok(f)
            };
            let text = format(w!("Segoe UI Variable Text"), 14.0)?;
            let icons = format(w!("Segoe Fluent Icons"), 16.0)?;
            let now = Instant::now();
            Ok(Pill {
                hwnd, dw, text, icons, gfx: None, dpi: 96.0, visible: false, large: false, idle: true, hide_at: None, lasting: Default::default(), talked: String::new(),
                kind: 0, shimmer: false, layers: Layers::default(), at: RECT::default(), hidden, way: Way::Off, says: (CREAM, Way::Off), stale: false, watch: Watch::default(), behind: None, showing: 0, lightest: None, pictures: 0,
                strength: Spring::new(0.5, spring::TEXT, 0.004), level: 0.0, lvl: 0.0,
                hist: std::collections::VecDeque::from(vec![0.0; BARS]), pushed: now,
                w: Spring::new(H, spring::past(0.0, 0.0), 0.05),
                p: Spring::new(0.0, spring::COME, 0.002),
                pop: Spring::new(1.0, spring::POP, 0.005),
                liquids: [Liquid::new(), Liquid::new()],
                glide: Default::default(),
                sun: Spring::new(0.5, spring::TURN, 0.004),
                shell: Shell::default(),
                t0: now, last: now,
            })
        }
    }

    fn label(&self, s: &str, icon: bool, max: f32, alpha: f32) -> Option<Item> {
        unsafe {
            let wide: Vec<u16> = s.encode_utf16().collect();
            let l = self.dw.CreateTextLayout(&wide, if icon { &self.icons } else { &self.text }, max, H).ok()?;
            let mut m = DWRITE_TEXT_METRICS::default();
            l.GetMetrics(&mut m).ok()?;
            Some(Item::Text(l, m.width.min(max), m.height, alpha))
        }
    }

    /// "48%". As wide as the widest number of its length: with the room of "100%" there was an empty place at its right, and all stood 5 pixels too far left.
    fn number(&self, percent: u8, alpha: f32) -> Option<Item> {
        let wide = self.label(&format!("{percent}%").replace(|c: char| c.is_ascii_digit(), "0"), false, 60.0, 1.0)?.width();
        let Item::Text(l, _, h, a) = self.label(&format!("{percent}%"), false, 60.0, alpha)? else { return None };
        Some(Item::Text(l, wide, h, a))
    }

    /// How long he talks. As wide as the widest time of its length, so the pill does not move with each second.
    fn time(&self) -> Option<Item> {
        if self.talked.is_empty() { return None; }
        let wide = self.label(&self.talked.replace(|c: char| c.is_ascii_digit(), "0"), false, 80.0, 1.0)?.width();
        let Item::Text(l, _, h, a) = self.label(&self.talked, false, 80.0, 0.85)? else { return None };
        Some(Item::Text(l, wide, h, a))
    }

    /// The level is there at once. Only the water moves after it.
    fn flow(&mut self, which: usize, percent: u8, muted: bool) {
        if let Some(way) = self.liquids[which].go(percent as f32 / 100.0, muted) { self.shell.bump(way); }
    }

    fn event(&mut self, e: PillEvent, now: Instant) {
        let text_max = MAX_W - 2.0 * PAD - 16.0 - GAP;
        let Some((kind, secs)) = super::timing(&e) else {
            // The end of a dictation; a note that shows is not its to hide.
            self.lasting.end();
            if self.kind != NOTE { self.hide_at = self.visible.then_some(now); }
            return;
        };
        // The voice goes on under the volume: 60 levels a second would wipe that away.
        let under = matches!(e, PillEvent::Listening { .. }) && self.lasting.until().is_some() && matches!(self.kind, 4 | 6) && self.hide_at.is_some_and(|t| t > now);
        self.lasting.hear(&e, now, secs);
        if under { if let PillEvent::Listening { level } = e { self.level = level.clamp(0.0, 1.0); } return; }
        self.fit(false);
        let stays = Duration::from_secs_f32(secs);
        let until = if let PillEvent::Brightness { percent } = e { self.glide.until(percent, now, stays) } else { now + stays };
        let items: Vec<Item> = match e {
            PillEvent::Hide | PillEvent::Note(_) | PillEvent::Unsay(_) | PillEvent::Clicked | PillEvent::Settings | PillEvent::Behind(_) | PillEvent::Picture(_) => return,
            PillEvent::Listening { level } => {
                self.level = level.clamp(0.0, 1.0);
                self.shimmer = false;
                self.talked = self.lasting.talked(now);
                [Some(Item::Wave), self.time()].into_iter().flatten().collect()
            }
            // The time stands still while the words are made.
            PillEvent::Working => {
                self.level = 0.0;
                self.shimmer = true;
                [Some(Item::Wave), self.time()].into_iter().flatten().collect()
            }
            PillEvent::Loading | PillEvent::Cleaning => {
                self.level = 0.0;
                self.shimmer = true;
                [Some(Item::Wave), self.label(if matches!(e, PillEvent::Loading) { "One moment" } else { "Cleaning up" }, false, 120.0, 0.85)].into_iter().flatten().collect()
            }
            // The keys come last and are never cut off.
            PillEvent::Ask { text } => {
                let (ask, keys) = text.rsplit_once(" · ").unwrap_or((&text, ""));
                let keys = if keys.is_empty() { None } else { self.label(keys, false, 140.0, 0.8) };
                let room = MAX_W - 2.0 * PAD - keys.as_ref().map_or(0.0, |k| k.width() + GAP);
                [self.label(ask, false, room, 1.0), keys].into_iter().flatten().collect()
            }
            PillEvent::Done { text } | PillEvent::Filed { text } => [self.label(CHECK, true, 24.0, 1.0), self.label(&text, false, text_max, 1.0)].into_iter().flatten().collect(),
            PillEvent::Error(msg) => [self.label(ERROR, true, 24.0, 1.0), self.label(&msg, false, text_max, 1.0)].into_iter().flatten().collect(),
            PillEvent::Volume { percent, muted } => {
                let percent = percent.min(100);
                self.flow(VOLUME, percent, muted);
                crate::pet::perch::level(percent, muted);
                [self.label(volume_glyph(percent, muted), true, 24.0, 1.0), Some(Item::Bar(VOLUME)), self.number(percent, if muted { 0.5 } else { 1.0 })].into_iter().flatten().collect()
            }
            PillEvent::Brightness { percent } => {
                let percent = percent.min(100);
                self.flow(LIGHT, percent, false);
                crate::pet::perch::light(percent);
                self.sun.target = percent as f32 / 100.0;
                [Some(Item::Sun), Some(Item::Bar(LIGHT)), self.number(percent, 1.0)].into_iter().flatten().collect()
            }
        };
        self.put(kind, items, false, false);
        self.hide_at = Some(until);
    }

    /// Dictation, the volume or an answer has the pill: a note waits.
    fn covered(&self, now: Instant) -> bool { self.kind != NOTE && self.hide_at.max(self.lasting.until()).is_some_and(|t| t > now) }

    /// The other size needs its own window: what shows goes at once.
    fn fit(&mut self, large: bool) {
        if self.visible && self.large != large { self.gone(); }
        self.large = large;
    }

    fn note(&mut self, n: &Note, new: bool, press: bool) {
        self.fit(n.large());
        self.level = 0.0;
        self.shimmer = false;
        // A saved file shows its own picture, all others their icon.
        let art = match &n.open { Open::File(path) => self.art(n.icon, path), _ => None };
        let room = if art.is_some() { MAX_W - ART_PAD - PAD - ART.0 - GAP } else { MAX_W - 2.0 * PAD - 16.0 - GAP };
        let title = self.label(&n.title, false, if n.line.is_empty() { room } else { room * 0.62 }, 1.0);
        let left = room - GAP - title.as_ref().map_or(0.0, Item::width);
        let line = if n.line.is_empty() { None } else { self.label(&n.line, false, left, 0.8) };
        let items = [art.or_else(|| self.label(n.icon, true, 24.0, 1.0)), title, line].into_iter().flatten().collect();
        if new { self.pop.jump(0.4); self.pop.target = 1.0; }
        // Another note is another thing, also when one shows already.
        self.put(NOTE, items, press && n.open != Open::Nothing, true);
        self.hide_at = None; // the waiting line says when it goes
    }

    /// The frame for the picture of a saved file, with the tick in it, and the call for the picture.
    fn art(&mut self, tick: &str, path: &std::path::Path) -> Option<Item> {
        let Some(Item::Text(tick, w, h, _)) = self.label(tick, true, 24.0, 1.0) else { return None };
        self.pictures += 1;
        let scale = self.scale_here();
        thumb::fetch(self.pictures, path.into(), (ART.0 * scale).round() as u32, (ART.1 * scale).round() as u32);
        Some(Item::Art { id: self.pictures, tick, size: (w, h), picture: None, fade: Spring::new(0.0, spring::TEXT, 0.004) })
    }

    /// Windows has the picture of a saved file. It fades in over the tick.
    fn picture(&mut self, t: Thumb) {
        let Some(g) = &self.gfx else { return };
        for it in self.layers.iter_mut().flat_map(|l| &mut l.what) {
            if let Item::Art { id, picture, fade, .. } = it && *id == t.id {
                *picture = unsafe { g.canvas.picture(&t.bgra, t.w, t.h) }.ok();
                fade.target = if picture.is_some() { 1.0 } else { 0.0 };
            }
        }
    }

    /// A soft copy of what is behind has come.
    fn behind(&mut self, s: Soft) {
        if !self.visible || s.id != self.showing || self.way != Way::Own { return; }
        let Some(g) = &mut self.gfx else { return };
        if let Err(e) = unsafe { g.canvas.lay(&s) } { return eprintln!("pill blur: {e}"); }
        self.lightest = Some(s.lightest);
        self.strength.target = self.firm();
    }

    /// How strong the colour has to be now. Nobody can measure the blur of Windows, so there it is ready for a white page.
    fn firm(&self) -> f32 { self.gfx.as_ref().map_or(self.strength.x, |g| look::firm(g.canvas.look, self.lightest.unwrap_or(255.0), self.layers.iter().last().and_then(|l| softest(&l.what)))) }

    fn hide_note(&mut self, now: Instant) {
        if self.kind == NOTE { self.hide_at = Some(now); }
    }

    /// Shows these items: in the place of the same kind of content, else fading over what shows now. A pill that is on its
    /// way out turns round from where it is, with the speed it has.
    fn put(&mut self, kind: u8, items: Vec<Item>, click: bool, fresh: bool) {
        let wide = pill_width(row_width(items.iter().map(Item::width)), pads(&items));
        match self.layers.top().filter(|old| !fresh && self.visible && kind == self.kind && old.len() == items.len()) {
            Some(old) => *old = items,
            None => self.layers.fresh(items),
        }
        self.kind = kind;
        let new = !self.visible;
        if new {
            let heard = Instant::now();
            unsafe { self.show() };
            self.watch.placed(heard);
        }
        // Only a new width gets a new spring: the voice says the same one many times a second.
        if new || self.w.target != wide { self.w.go(wide, spring::past(wide - self.w.x, (ROOM - wide).min(9.0))); }
        self.strength.target = self.firm();
        if let Some(b) = &mut self.behind { b.every(if kind == 1 { behind::TALK } else { behind::STAND }); }
        clickable(self.hwnd, click, self.w.target, self.w.x, self.dpi / 96.0);
        self.p.go(1.0, spring::COME);
        self.shell.open(self.w.x);
    }

    /// The monitor of the program in front: its work area, and how many pixels one DIP has there.
    fn screen() -> (RECT, u32) {
        unsafe {
            let mon = MonitorFromWindow(GetForegroundWindow(), MONITOR_DEFAULTTOPRIMARY);
            let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
            let _ = GetMonitorInfoW(mon, &mut mi);
            let (mut dx, mut dy) = (96, 96);
            let _ = GetDpiForMonitor(mon, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
            // From side to side it is the whole screen: a bar at one side must not push the pill out of the middle.
            (RECT { left: mi.rcMonitor.left, right: mi.rcMonitor.right, top: mi.rcWork.top, bottom: over_taskbar(mi.rcWork.bottom, mi.rcMonitor.bottom, dx) }, dx)
        }
    }

    /// The scale of what shows, or of what will show.
    fn scale_here(&self) -> f32 { if self.visible { self.dpi / 96.0 } else { Pill::screen().1 as f32 / 96.0 } }

    /// The window in pixels.
    fn px(dpi: u32) -> (i32, i32) { let s = dpi as f32 / 96.0; ((WIN_W * s).ceil() as i32, (WIN_H * s).ceil() as i32) }

    /// Reads the settings, and makes what it draws with before anyone waits for it.
    unsafe fn prepare(&mut self) {
        self.stale = false;
        let over = super::over::pill_hidden();
        self.says = host::from_settings(&crate::settings::read(), over.unwrap_or(self.hidden));
        // The blur of Windows hangs on the window here, so above Start Life OS makes its own.
        if let (Some(hidden), Way::Windows) = (over, self.says.1) { self.says.1 = host::own(hidden); }
        self.large = false;
        let (was, dpi) = (self.dpi, Pill::screen().1);
        // After a large card it is made anew too.
        let fresh = self.gfx.is_none() || was != dpi as f32;
        unsafe { self.ready(dpi, self.says.0, self.says.1 == Way::Windows) };
        if fresh { self.rehearse(); }
    }

    /// Draws a level once where nobody sees it. The first picture of a new graphics device took 20 to 105 ms, the next ones 2.
    fn rehearse(&mut self) {
        let Some(g) = &self.gfx else { return };
        let row = [self.label(volume_glyph(50, false), true, 24.0, 1.0), Some(Item::Bar(VOLUME)), self.number(50, 1.0)].into_iter().flatten().collect();
        self.layers.fresh(row);
        self.layers.step(1.0);
        self.w.jump(197.0);
        self.p.jump(1.0);
        // Once whole, and once as it splashes.
        for closing in [0.0, 0.45] {
            if closing > 0.0 { self.shell.leave(197.0, 1.0); self.shell.step(closing, 197.0); }
            let _ = unsafe { self.paint(&g.canvas, Instant::now()) };
        }
        self.shell = Shell::default();
        self.layers.clear();
        self.p.jump(0.0);
    }

    /// Makes what it draws with, or keeps it. A new device takes about 200 ms, new colours only need new brushes.
    unsafe fn ready(&mut self, dpi: u32, colors: Colors, asked: bool) {
        let (px, dpi) = (Pill::px(dpi), dpi as f32);
        let over = super::over::reaches() && !asked;
        if self.dpi == dpi && let Some(g) = self.gfx.as_mut().filter(|g| g.px == px && g.asked == asked && g.over.is_some() == over) {
            if g.colors == colors { return; }
            if let Ok(canvas) = unsafe { Gfx::canvas(&g.dxgi, &g.swap, colors, dpi) } { (g.canvas, g.colors) = (canvas, colors); return; }
        }
        self.gfx = None; // the old target must go before a new one is made for the same window
        self.dpi = dpi;
        let new = |over| unsafe { Gfx::new(self.hwnd, px, dpi, colors, asked, over) }.inspect_err(|e| eprintln!("pill: {e}")).ok();
        // Better under Start than nowhere.
        self.gfx = new(over).or_else(|| if over { new(false) } else { None });
    }

    /// Places the window at the bottom centre of the foreground window's monitor, above the taskbar, or a large card in the
    /// upper middle, and starts the appear spring.
    unsafe fn show(&mut self) {
        unsafe {
            let (r, dpi) = Pill::screen();
            let dpi = if self.large { (dpi as f32 * LARGE).round() as u32 } else { dpi };
            let (s, px) = (dpi as f32 / 96.0, Pill::px(dpi));
            let y = if self.large { r.top + ((r.bottom - r.top) as f32 * DOWN) as i32 } else { place_y((r.top, r.bottom), px.1, (BOTTOM * s).round() as i32, caret()) };
            let x = middle((r.left, r.right), px.0);
            let (colors, way) = self.says;
            (self.showing, self.way, self.lightest, self.behind) = (self.showing + 1, way, None, None);
            let every = if self.kind == 1 { behind::TALK } else { behind::STAND };
            let copy = |showing| Behind::start(showing, RECT { left: x, top: y, right: x + px.0, bottom: y + px.1 }, s, every);
            if way == Way::Own { self.behind = copy(self.showing); }
            let asked = way == Way::Windows;
            self.ready(dpi, colors, asked);
            self.at = RECT { left: x, top: y, right: x + px.0, bottom: y + px.1 };
            self.stand();
            // Windows could not do it: Life OS makes the blur.
            if asked && self.gfx.as_ref().is_some_and(|g| g.host.is_none()) {
                self.way = host::own(self.hidden);
                if self.way == Way::Own { self.behind = copy(self.showing); }
            }
            self.visible = true;
            self.strength.jump(self.firm());
            self.w.jump(H);
            self.p.jump(0.0);
            self.lvl = 0.0;
            self.hist.iter_mut().for_each(|h| *h = 0.0);
            self.pushed = Instant::now();
        }
    }

    /// The window comes to its place: the one of the helper above Start, or the one here.
    fn stand(&self) {
        let r = self.at;
        if let Some((surface, made)) = self.gfx.as_ref().and_then(|g| g.over) && super::over::pill(r, surface, made) { return; }
        let _ = unsafe { SetWindowPos(self.hwnd, Some(HWND_TOPMOST), r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOACTIVATE | SWP_SHOWWINDOW) };
    }

    /// Tells the cats where it stands and what it shows. Some numbers, nothing that waits.
    fn tells(&self) {
        use crate::pet::perch::{Pill as Stands, Shows, stands};
        let shows = match self.kind {
            _ if self.shell.leaving() || self.p.target == 0.0 => Shows::Nothing,
            1 if self.shimmer => Shows::Waits,
            1 => Shows::Talks,
            2 => Shows::Done,
            4 => Shows::Volume,
            6 => Shows::Light,
            NOTE => Shows::Note,
            _ => Shows::Other,
        };
        let s = self.dpi / 96.0;
        let y = self.at.top as f32 + CY * s;
        stands(Stands { shows, voice: self.lvl, mid: (self.at.left + self.at.right) / 2, top: (y - H / 2.0 * s) as i32, bottom: (y + H / 2.0 * s) as i32, half: (self.w.x.max(H) / 2.0 * s) as i32 });
    }

    /// Off the screen, and nothing is left that would keep a note waiting.
    fn gone(&mut self) {
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
        super::over::pill_gone();
        crate::pet::perch::gone();
        clickable(self.hwnd, false, 0.0, 0.0, 1.0);
        // Nothing of the screen stays in memory.
        (self.behind, self.lightest) = (None, None);
        if let Some(g) = &mut self.gfx { g.canvas.under = None; }
        self.layers.clear();
        for l in &mut self.liquids { l.calm(); }
        self.sun.jump(self.sun.target);
        self.shell = Shell::default();
        (self.visible, self.kind, self.idle, self.hide_at) = (false, 0, true, None);
        // Transparency and the battery saver are in no file, so they are looked at after each showing.
        self.stale = true;
        self.watch.gone();
    }

    /// All that moves, one picture further. True while something still moves, None when the pill has left.
    fn advance(&mut self, now: Instant) -> Option<bool> {
        let since = now - std::mem::replace(&mut self.last, now);
        let dt = if self.idle { 1.0 / 120.0 } else { since.min(STEP).as_secs_f32() };
        // Pictures that come late, as on a busy PC, take nothing from the time it stands: else it had to go before it had come.
        if !self.idle && let Some(t) = &mut self.hide_at { *t += since.saturating_sub(STEP); }
        if self.hide_at.is_some_and(|t| now >= t) {
            self.hide_at = None;
            let level = level_of(self.kind);
            match (self.lasting.back(now).filter(|_| level.is_some()), level) {
                (Some((e, until)), _) => { self.event(e, now); self.hide_at = Some(until); }
                // A large card only fades: a splash in the middle of the screen would be too much.
                _ if self.large => self.p.go(0.0, spring::LEAVE),
                // All others fold into themselves like water, a level to the side it went.
                (_, which) => if !self.shell.leaving() { self.shell.leave(self.w.x, which.map_or(0.0, |w| self.liquids[w].toward)) },
            }
        }
        for s in [&mut self.w, &mut self.p, &mut self.pop, &mut self.strength, &mut self.sun] {
            s.step(dt);
        }
        self.layers.step(dt);
        for l in &mut self.liquids { l.step(dt); }
        self.shell.step(dt, self.w.x);
        let mut glides = !(self.sun.settled() && self.shell.still() && self.liquids.iter().all(Liquid::still));
        for it in self.layers.iter_mut().flat_map(|l| &mut l.what) {
            if let Item::Art { fade, .. } = it { fade.step(dt); glides |= !fade.settled(); }
        }
        if let Some(u) = self.gfx.as_mut().and_then(|g| g.canvas.under.as_mut()) {
            u.fade.step(dt);
            if u.fade.settled() { u.old = None; } else { glides = true; }
        }
        if self.w.settled() && CLICKS.load(std::sync::atomic::Ordering::Relaxed) > 0 { clickable(self.hwnd, true, self.w.target, self.w.target, self.dpi / 96.0); }
        let rate = if self.level > self.lvl { 30.0 } else { 10.0 };
        self.lvl += (self.level - self.lvl) * (1.0 - (-rate * dt).exp());
        // Time based, so the wave scrolls at the same speed whatever the frame rate.
        while (now - self.pushed).as_secs_f32() >= WAVE_STEP {
            self.pushed += Duration::from_secs_f32(WAVE_STEP);
            self.hist.pop_front();
            self.hist.push_back(self.lvl);
        }

        if self.shell.gone() || self.p.target == 0.0 && self.p.settled() { return None; }
        let moving = self.kind == 1 || !(self.w.settled() && self.p.settled() && self.layers.settled() && self.pop.settled() && self.strength.settled()) || glides;
        self.idle = !moving;
        Some(moving)
    }

    /// Draws one frame. Returns true while something still moves.
    fn tick(&mut self, now: Instant) -> bool {
        if !self.visible {
            return false;
        }
        let Some(moving) = self.advance(now) else { self.gone(); return false };
        let mut drawn = unsafe { self.draw(now) };
        // The graphics device was lost, as after a driver update: a new one draws the same pill.
        if drawn.is_err() && let Some((px, colors, asked)) = self.gfx.take().map(|g| (g.px, g.colors, g.asked)) {
            self.gfx = unsafe { Gfx::new(self.hwnd, px, self.dpi, colors, asked, super::over::reaches() && !asked) }.ok();
            self.stand();
            // The pictures were made for the old device. The next pill has them again.
            (self.behind, self.lightest) = (None, None);
            for it in self.layers.iter_mut().flat_map(|l| &mut l.what) { if let Item::Art { picture, .. } = it { *picture = None; } }
            self.strength.target = self.firm();
            drawn = unsafe { self.draw(now) };
        }
        if let Err(e) = drawn {
            eprintln!("pill draw: {e}");
            self.gfx = None;
            self.gone();
            return false;
        }
        self.tells();
        self.watch.picture(Instant::now(), moving);
        moving
    }

    unsafe fn draw(&self, now: Instant) -> Result<()> {
        let Some(g) = &self.gfx else { return Err(E_FAIL.into()) };
        unsafe { self.paint(&g.canvas, now)? };
        if let Some(h) = &g.host {
            let (px, s, at) = (self.dpi / 96.0, self.size(), self.shell.shape(self.w.x.max(H)));
            let h2 = at.h / 2.0 * s;
            h.place([WIN_W / 2.0 + at.l * s, CY - h2, WIN_W / 2.0 + at.r * s, CY + h2].map(|v| v * px), self.p.x.clamp(0.0, 1.0) * at.body)?;
        }
        unsafe { g.swap.Present(1, DXGI_PRESENT(0)).ok() }
    }

    /// The pill grows out of a drop while it comes.
    fn size(&self) -> f32 { 1.0 - SMALLER * (1.0 - self.p.x) }

    unsafe fn paint(&self, g: &Canvas, now: Instant) -> Result<()> {
        let dc = &g.dc;
        let t = (now - self.t0).as_secs_f32();
        unsafe {
            dc.BeginDraw();
            dc.Clear(Some(&D2D1_COLOR_F::default()));
            let shape = self.shell.shape(self.w.x.max(H));
            let a = self.p.x.clamp(0.0, 1.0) * shape.body;
            let whole = Matrix3x2::scale_around(self.size(), self.size(), Vector2 { X: WIN_W / 2.0, Y: CY });
            dc.SetTransform(&whole);
            let r = D2D_RECT_F { left: WIN_W / 2.0 + shape.l, top: CY - shape.h / 2.0, right: WIN_W / 2.0 + shape.r, bottom: CY + shape.h / 2.0 };
            for b in [&g.sheen, &g.rim] {
                b.SetStartPoint(Vector2 { X: 0.0, Y: r.top });
                b.SetEndPoint(Vector2 { X: 0.0, Y: r.bottom });
            }
            g.cast(&r, a * shape.tall());
            // A soft halo that grows with the voice: rings, each wider and fainter.
            let glow = if self.kind == 1 && !self.shimmer { self.lvl } else { 0.0 };
            if glow > 0.01 {
                for i in 1..=10 {
                    g.halo.SetOpacity(a * glow * 0.05);
                    g.capsule(&r, i as f32 * (0.5 + glow), &g.halo);
                }
            }
            // A thin dark line outside keeps the shape on a white page.
            g.shade.SetOpacity(a * 0.25);
            g.ring(&r, 0.25, 0.5, &g.shade);
            // The glass is cut out of all that, so nothing darkens what is seen through it.
            dc.SetPrimitiveBlend(D2D1_PRIMITIVE_BLEND_COPY);
            g.shade.SetOpacity(0.0);
            g.capsule(&r, 0.0, &g.shade);
            dc.SetPrimitiveBlend(D2D1_PRIMITIVE_BLEND_SOURCE_OVER);
            if let Some(u) = &g.under {
                // The copy lies still on the screen while the pill grows over it.
                let cell = behind::cell(self.dpi / 96.0) as f32 * 96.0 / self.dpi;
                let at = Matrix3x2::scale(cell, cell) * Matrix3x2::scale_around(1.0 / self.size(), 1.0 / self.size(), Vector2 { X: WIN_W / 2.0, Y: CY });
                for (brush, shows) in u.old.iter().map(|b| (b, 1.0)).chain([(&u.new, u.fade.x.clamp(0.0, 1.0))]) {
                    brush.SetTransform(&at);
                    brush.SetOpacity(a * shows);
                    g.capsule(&r, 0.0, brush);
                }
            }
            g.tint.SetOpacity(a * self.strength.x.clamp(0.0, 1.0));
            g.capsule(&r, 0.0, &g.tint);
            g.sheen.SetOpacity(a);
            g.capsule(&r, 0.0, &g.sheen);
            g.rim.SetOpacity(a);
            g.ring(&r, -0.5, 1.0, &g.rim);
            if glow > 0.01 {
                g.ink.SetOpacity(a * glow * 0.10);
                g.capsule(&r, 0.0, &g.ink);
            }

            // It turns to water as it closes, so the drop shows on white and on black.
            if shape.tall() < 1.0 {
                g.water.SetOpacity(a * (1.0 - shape.tall()));
                g.capsule(&r, 0.0, &g.water);
            }

            dc.PushAxisAlignedClip(&r, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
            for (at, layer) in self.layers.iter().enumerate() {
                let now_on = at + 1 == self.layers.iter().len();
                let ca = a * shape.words * layer.fade.x.clamp(0.0, 1.0);
                let (left, right) = pads(&layer.what);
                let mut x = (WIN_W + left - right - row_width(layer.what.iter().map(Item::width))) / 2.0;
                // Bars and text get a soft shadow, to stand out a little.
                let bar = |x0: f32, x1: f32, h: f32, alpha: f32| {
                    g.shade.SetOpacity(ca * alpha * 0.2);
                    g.ink.SetOpacity(ca * alpha);
                    for (down, brush) in [(1.0, &g.shade), (0.0, &g.ink)] {
                        let rect = D2D_RECT_F { left: x0, top: CY - h / 2.0 + down, right: x1, bottom: CY + h / 2.0 + down };
                        dc.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect, radiusX: 2.0, radiusY: 2.0 }, brush);
                    }
                };
                let words = |l: &IDWriteTextLayout, x: f32, h: f32, alpha: f32| {
                    for (down, brush, alpha) in [(1.0, &g.shade, alpha * 0.25), (0.0, &g.ink, alpha)] {
                        brush.SetOpacity(alpha);
                        dc.DrawTextLayout(Vector2 { X: x, Y: CY - h / 2.0 + down }, l, brush, D2D1_DRAW_TEXT_OPTIONS_NONE);
                    }
                };
                for (i, it) in layer.what.iter().enumerate() {
                    // The icon is the first thing in the row.
                    let pops = now_on && self.kind == NOTE && i == 0 && !self.pop.settled();
                    if pops { dc.SetTransform(&(Matrix3x2::scale_around(self.pop.x, self.pop.x, Vector2 { X: x + it.width() / 2.0, Y: CY }) * whole)); }
                    match it {
                        Item::Text(l, _, h, alpha) => words(l, x, *h, ca * alpha),
                        Item::Art { tick, size, picture, fade, .. } => {
                            let rect = D2D_RECT_F { left: x, top: CY - ART.1 / 2.0, right: x + ART.0, bottom: CY + ART.1 / 2.0 };
                            let frame = D2D1_ROUNDED_RECT { rect, radiusX: ART_ROUND, radiusY: ART_ROUND };
                            let there = if picture.is_some() { fade.x.clamp(0.0, 1.0) } else { 0.0 };
                            g.ink.SetOpacity(ca * 0.12 * (1.0 - there));
                            dc.FillRoundedRectangle(&frame, &g.ink);
                            words(tick, x + (ART.0 - size.0) / 2.0, size.1, ca * (1.0 - there));
                            if let Some(p) = picture {
                                let px = p.GetBitmap().map(|b| b.GetSize()).unwrap_or(D2D_SIZE_F { width: ART.0, height: ART.1 });
                                p.SetTransform(&(Matrix3x2::scale(ART.0 / px.width, ART.1 / px.height) * Matrix3x2::translation(x, rect.top)));
                                p.SetOpacity(ca * there);
                                dc.FillRoundedRectangle(&frame, p);
                            }
                            let line = D2D_RECT_F { left: x + 0.5, top: rect.top + 0.5, right: rect.right - 0.5, bottom: rect.bottom - 0.5 };
                            g.ink.SetOpacity(ca * 0.18);
                            dc.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect: line, radiusX: ART_ROUND - 0.5, radiusY: ART_ROUND - 0.5 }, &g.ink, 1.0, None);
                        }
                        Item::Bar(which) => {
                            let (l, brush) = (&self.liquids[*which], &g.flow[*which]);
                            let rect = D2D_RECT_F { left: x, top: CY - liquid::THICK / 2.0, right: x + liquid::LONG, bottom: CY + liquid::THICK / 2.0 };
                            g.ink.SetOpacity(ca * 0.22);
                            dc.FillRoundedRectangle(&rounded(&rect, 0.0), &g.ink);
                            let (edge, shows) = (l.outline(), ca * l.solid());
                            g.shade.SetOpacity(shows * 0.2);
                            g.fill(&edge, x, CY + 1.0, &g.shade)?;
                            brush.SetStartPoint(Vector2 { X: x, Y: 0.0 });
                            brush.SetEndPoint(Vector2 { X: x + l.front().max(1.0), Y: 0.0 });
                            brush.SetOpacity(shows);
                            g.fill(&edge, x, CY, brush)?;
                            brush.SetOpacity(shows * 0.55);
                            g.fill(&l.trace(), x, CY, brush)?;
                        }
                        // The rays grow with the light, and all of it turns the way the light goes.
                        Item::Sun => {
                            let (mid, up) = (Vector2 { X: x + SUN_W / 2.0, Y: CY }, self.sun.x);
                            let (core, long) = (2.9 + 0.5 * up, 0.6 + 2.8 * up.clamp(0.0, 1.0));
                            g.ink.SetOpacity(ca);
                            dc.FillEllipse(&D2D1_ELLIPSE { point: mid, radiusX: core, radiusY: core }, &g.ink);
                            let ray = D2D_RECT_F { left: mid.X - 0.7, top: CY - 4.8 - long, right: mid.X + 0.7, bottom: CY - 4.8 };
                            for i in 0..8 {
                                dc.SetTransform(&(Matrix3x2::rotation_around(90.0 * up + 45.0 * i as f32, mid) * whole));
                                dc.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: ray, radiusX: 0.7, radiusY: 0.7 }, &g.ink);
                            }
                            dc.SetTransform(&whole);
                        }
                        Item::Wave => {
                            // Scrolls left between pushes; the bars fade in at the left edge.
                            let shift = ((now - self.pushed).as_secs_f32() / WAVE_STEP).min(1.0) * (BAR + BAR_GAP);
                            for (i, h) in self.hist.iter().enumerate() {
                                let bx = x + i as f32 * (BAR + BAR_GAP) - shift;
                                if bx < x - BAR {
                                    continue;
                                }
                                let h = if self.shimmer { 0.12 + 0.12 * (t * 6.0 - i as f32 * 0.45).sin() } else { *h };
                                let edge = ((i as f32 + 1.0) / 5.0).min(1.0);
                                bar(bx.max(x), bx + BAR, 3.0 + 22.0 * h.clamp(0.0, 1.0).powf(0.8), 0.35 + 0.65 * edge);
                            }
                        }
                    }
                    if pops { dc.SetTransform(&whole); }
                    x += it.width() + GAP;
                }
            }
            dc.PopAxisAlignedClip();
            for r in self.shell.rings() {
                g.water.SetOpacity(r.shows);
                dc.DrawEllipse(&D2D1_ELLIPSE { point: Vector2 { X: WIN_W / 2.0 + r.x, Y: CY + 3.0 }, radiusX: r.wide, radiusY: r.wide * 0.26 }, &g.water, r.thick, None);
            }
            for b in self.shell.beads() { g.bead(b, &whole); }
            dc.SetTransform(&whole);
            dc.EndDraw(None, None)
        }
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_NCHITTEST => {
            let mut r = RECT::default();
            let _ = unsafe { GetWindowRect(hwnd, &mut r) };
            let (x, y) = ((lp.0 & 0xffff) as i16 as i32, (lp.0 >> 16 & 0xffff) as i16 as i32);
            let on = on_capsule(x - (r.left + r.right) / 2, y - (r.top + r.bottom) / 2, CLICKS.load(std::sync::atomic::Ordering::Relaxed), (r.right - r.left) as f32 / WIN_W);
            LRESULT(if on { HTCLIENT as isize } else { HTTRANSPARENT as isize })
        }
        WM_SETCURSOR => unsafe {
            SetCursor(LoadCursorW(None, IDC_HAND).ok());
            LRESULT(1)
        },
        WM_LBUTTONUP => {
            super::send(PillEvent::Clicked);
            LRESULT(0)
        }
        // A note from the window process (post.rs).
        WM_COPYDATA => {
            let data = unsafe { &*(lp.0 as *const windows::Win32::System::DataExchange::COPYDATASTRUCT) };
            let bytes = if data.lpData.is_null() { &[][..] } else { unsafe { std::slice::from_raw_parts(data.lpData as *const u8, data.cbData as usize) } };
            LRESULT(super::post::receive(data.dwData, bytes) as isize)
        }
        WM_WTSSESSION_CHANGE => {
            if matches!(wp.0 as u32, WTS_SESSION_LOCK | WTS_SESSION_UNLOCK) { super::levels::LOCKED.store(wp.0 as u32 == WTS_SESSION_LOCK, std::sync::atomic::Ordering::Relaxed); }
            LRESULT(0)
        }
        WM_POWERBROADCAST if wp.0 as u32 == PBT_APMPOWERSTATUSCHANGE => {
            super::levels::power();
            LRESULT(1)
        }
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        WM_POWERBROADCAST if wp.0 as u32 == PBT_POWERSETTINGCHANGE => {
            let s = unsafe { &*(lp.0 as *const POWERBROADCAST_SETTING) };
            let data = unsafe { std::slice::from_raw_parts(s.Data.as_ptr(), s.DataLength as usize) };
            if let Some(percent) = brightness(&s.PowerSetting, data, &super::levels::LIGHT) && !super::levels::power() && super::levels::brightness() { super::levels::shown(false); super::send(PillEvent::Brightness { percent }); }
            LRESULT(1)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_adds_gaps_between_items() {
        assert_eq!(row_width([].into_iter()), 0.0);
        assert_eq!(row_width([10.0].into_iter()), 10.0);
        assert_eq!(row_width([10.0, 20.0, 30.0].into_iter()), 60.0 + 2.0 * GAP);
    }

    #[test]
    fn it_stands_in_the_middle_to_the_pixel() {
        for (screen, dpi) in [((0, 2880), 168), ((0, 1920), 96), ((0, 1920), 120), ((-2560, 0), 144), ((0, 3840), 192)] {
            let mid = middle(screen, Pill::px(dpi).0) as f32 + WIN_W / 2.0 * dpi as f32 / 96.0;
            assert_eq!(mid, (screen.0 + screen.1) as f32 / 2.0, "{screen:?} at {dpi}");
        }
        // The same room on both sides of what stands in it, for each length of the number.
        let p = Play::new();
        for percent in [7, 40, 100] {
            let row: Vec<Item> = [p.pill.label(volume_glyph(percent, false), true, 24.0, 1.0), Some(Item::Bar(VOLUME)), p.pill.number(percent, 1.0)].into_iter().flatten().collect();
            let (content, (left, right)) = (row_width(row.iter().map(Item::width)), pads(&row));
            assert!(left == right && pill_width(content, (left, right)) == content + left + right);
            let own = p.pill.label(&format!("{percent}%"), false, 60.0, 1.0).unwrap().width();
            assert!((row[2].width() - own).abs() < 3.0, "no empty place beside {percent}%: {} for {own}", row[2].width());
        }
    }

    #[test]
    fn pill_width_is_clamped() {
        assert_eq!(pill_width(0.0, (PAD, PAD)), MIN_W);
        assert_eq!(pill_width(100.0, (PAD, PAD)), 100.0 + 2.0 * PAD);
        assert_eq!(pill_width(100.0, (ART_PAD, PAD)), 100.0 + ART_PAD + PAD);
        assert_eq!(pill_width(1000.0, (PAD, PAD)), MAX_W);
        assert!(MAX_W < ROOM, "the shadow and the overshoot must fit in the window");
        assert!((H / 2.0 + REACH + FALL) * BIGGER < WIN_H - CY);
    }

    #[test]
    fn the_pill_moves_up_when_it_would_cover_the_caret() {
        // Work area 0..1000, pill 72 high, 24 above the taskbar: it sits at 904..976.
        assert_eq!(place_y((0, 1000), 72, 24, None), 904);
        assert_eq!(place_y((0, 1000), 72, 24, Some((300, 320))), 904);
        assert_eq!(place_y((0, 1000), 72, 24, Some((930, 950))), 24);
        assert_eq!(place_y((0, 1000), 72, 24, Some((870, 890))), 24);
        // A caret on another monitor, below this work area, changes nothing.
        assert_eq!(place_y((0, 1000), 72, 24, Some((1500, 1520))), 904);
        // The taskbar of 48 at 175% is 84: in the way when it stands there, and when it hides itself.
        assert_eq!((over_taskbar(1716, 1800, 168), over_taskbar(1800, 1800, 168)), (1716, 1716));
    }

    /// One test at a time makes a pill: DirectWrite in Wine falls over when two threads start it at once. The app has one pill.
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    fn alone() -> std::sync::MutexGuard<'static, ()> { ONE.lock().unwrap_or_else(|e| e.into_inner()) }

    /// The way from a page to the pill, with a pill window of this very test that is never shown.
    #[test]
    fn a_note_from_the_window_reaches_the_pill_of_the_same_program() {
        let _one = alone();
        let note = serde_json::json!({ "kind": "timer", "topic": "focus", "title": "Focus done" });
        let (ready, go) = std::sync::mpsc::channel();
        let (stop, end) = std::sync::mpsc::channel::<()>();
        let pump = std::thread::spawn(move || unsafe {
            let pill = Pill::new().unwrap();
            let mut seen = 0;
            assert_ne!(GetWindowDisplayAffinity(pill.hwnd, &mut seen).map(|_| seen), Ok(0), "it stays out of screenshots");
            ready.send(()).unwrap();
            let mut msg = MSG::default();
            while end.try_recv().is_err() {
                while PeekMessageW(&mut msg, Some(pill.hwnd), 0, 0, PM_REMOVE).as_bool() { DispatchMessageW(&msg); }
                std::thread::sleep(Duration::from_millis(2));
            }
            let _ = DestroyWindow(pill.hwnd);
        });
        go.recv().unwrap();
        let took = super::super::post::pill_say(note.clone());
        let back = super::super::post::pill_unsay("focus".into());
        let _ = stop.send(());
        pump.join().unwrap();
        assert_eq!((took, back), (Ok(true), true));
        assert!(super::super::post::pill_say(serde_json::json!({ "kind": "timer" })).is_err());
    }

    /// Shows a made-up volume three times: `cargo test first_picture -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn first_picture() {
        let _one = alone();
        let ms = |t: Instant| t.elapsed().as_secs_f32() * 1000.0;
        unsafe {
            let mut pill = Pill::new().unwrap();
            let t = Instant::now();
            pill.prepare();
            println!("made ahead of the first key: {:.1} ms", ms(t));
            for n in 1..=3 {
                let t = Instant::now();
                pill.event(PillEvent::Volume { percent: 40, muted: false }, t);
                let placed = ms(t);
                pill.tick(Instant::now());
                let drawn = ms(t);
                let _ = windows::Win32::Graphics::Dwm::DwmFlush();
                println!("{n}: placed {placed:.1} ms, drawn {drawn:.1} ms, on the screen {:.1} ms", ms(t));
                while pill.visible { pill.tick(Instant::now()); pill.gfx.iter().for_each(Gfx::wait); }
            }
            let _ = DestroyWindow(pill.hwnd);
        }
    }

    /// The pill with no window and no drawing, on a clock of its own: 120 pictures a second.
    struct Play { pill: Pill, now: Instant, _one: std::sync::MutexGuard<'static, ()> }
    impl Play {
        fn new() -> Play { let one = alone(); let mut pill = unsafe { Pill::of(HWND::default(), false) }.unwrap(); pill.visible = true; Play { pill, now: Instant::now(), _one: one } }
        fn say(&mut self, e: PillEvent) { self.pill.event(e, self.now); }
        fn volume(&mut self, percent: u8) { self.say(PillEvent::Volume { percent, muted: false }); }
        /// Runs for `ms`, or until the pill is gone. True when the last picture still moved.
        fn run(&mut self, ms: u64) -> bool {
            let (end, mut moving) = (self.now + Duration::from_millis(ms), false);
            while self.now < end && self.pill.visible {
                self.now += Duration::from_micros(8333);
                match self.pill.advance(self.now) { Some(m) => moving = m, None => self.pill.gone() }
            }
            moving
        }
        fn shape(&self) -> crate::pill::splash::Shape { self.pill.shell.shape(self.pill.w.x) }
        fn is_full(&self) -> bool { let (s, f) = (self.shape(), crate::pill::splash::Shape::full(self.pill.w.x)); (s.l - f.l).abs() < 1.0 && (s.h - f.h).abs() < 0.5 && s.words > 0.98 && s.body > 0.98 }
    }

    #[test]
    fn a_level_stays_700_ms_after_the_last_change_and_then_closes_like_water() {
        let mut p = Play::new();
        for percent in (20..=60).step_by(2) {
            p.volume(percent);
            assert!(p.pill.liquids[VOLUME].is(percent as f32 / 100.0) && (p.pill.liquids[VOLUME].front() - liquid::LONG * percent as f32 / 100.0).abs() < 0.01, "there before the next picture");
            p.run(33);
        }
        p.run(650);
        assert!(p.is_full() && !p.pill.shell.leaving(), "it stands for 0.7 s");
        p.run(100);
        assert!(p.pill.shell.leaving() && p.pill.p.x == 1.0);
        p.run(900);
        assert!(!p.pill.visible && p.pill.shell.still() && p.pill.liquids.iter().all(Liquid::still), "gone, and nothing runs on");
    }

    #[test]
    fn a_key_at_any_moment_of_the_way_out_brings_it_back() {
        for out in [710, 800, 900, 1000, 1080, 1150, 1300, 1390, 1460] {
            let mut p = Play::new();
            p.volume(40);
            p.run(out);
            assert!(p.pill.shell.leaving(), "{out}");
            let before = p.shape();
            p.volume(42);
            assert_eq!(p.shape(), before, "no jump");
            p.run(100);
            assert!(p.is_full(), "{out}: {:?}", p.shape());
            p.run(450);
            assert!(p.is_full(), "it has its whole time again");
            p.run(1250);
            assert!(!p.pill.visible);
        }
    }

    #[test]
    fn a_dictation_gets_the_pill_back_with_no_droplet_and_other_messages_fade() {
        let mut p = Play::new();
        p.say(PillEvent::Listening { level: 0.5 });
        assert_eq!((p.pill.talked.as_str(), p.pill.layers.top().unwrap().len()), ("0:00", 2));
        p.run(200);
        p.volume(40);
        for _ in 0..100 {
            p.run(16);
            assert!(!p.pill.shell.leaving() && p.pill.shell.beads().count() == 0 && p.pill.visible);
            p.say(PillEvent::Listening { level: 0.5 });
        }
        assert_eq!((p.pill.kind, p.pill.talked.as_str()), (1, "0:01"), "the time went on under the volume");
        let wide = p.pill.w.target;
        p.say(PillEvent::Working);
        assert_eq!((p.pill.talked.as_str(), p.pill.w.target), ("0:01", wide), "it stands still while the words are made");
        p.say(PillEvent::Done { text: "hi".into() });
        p.run(1600);
        assert!(p.pill.visible && p.pill.shell.leaving() && (p.shape().l + p.shape().r).abs() < 0.01, "words fold to their middle");
        p.run(900);
        assert!(!p.pill.visible);
        // A message in the middle of a close takes the pill over.
        drop(p);
        let mut p = Play::new();
        p.volume(40);
        p.run(1000);
        p.say(PillEvent::Error("Microphone not found".into()));
        p.run(100);
        assert!(p.is_full() && p.pill.kind == 3);
    }

    #[test]
    fn it_comes_a_little_too_big_once_and_settles() {
        for text in ["hi", "a very long line that fills the whole pill from its one end to the other end"] {
            let mut p = Play::new();
            // The last time it got narrower to the same width, which goes no further.
            p.say(PillEvent::Error(format!("{text}, and more")));
            p.say(PillEvent::Error(text.into()));
            p.run(9000);
            assert!(!p.pill.visible);
            p.say(PillEvent::Error(text.into()));
            let (wide, mut all) = (p.pill.w.target, vec![]);
            for _ in 0..60 { p.run(8); all.push((p.pill.w.x, p.pill.size())); }
            let most = all.iter().fold((0f32, 0f32), |m, a| (m.0.max(a.0), m.1.max(a.1)));
            assert!(most.0 > wide + 0.5 && most.1 > 1.015, "{most:?} for {wide}");
            for (w, s) in all { assert!((w + 2.0 * REACH) * s < WIN_W && s <= BIGGER, "{w} {s}"); }
            assert!(p.pill.w.x == wide && p.pill.size() == 1.0);
        }
    }

    #[test]
    fn a_pill_that_stands_still_needs_no_picture() {
        let mut p = Play::new();
        p.say(PillEvent::Brightness { percent: 40 });
        for percent in 41..=70 { p.say(PillEvent::Brightness { percent }); p.run(16); }
        p.pill.hide_at = None;
        assert!(p.run(100) && !p.run(1500));
        p.pill.hide_at = None;
        assert!(!p.run(200) && p.pill.visible, "it stands");
    }

    /// The first picture came 1.2 s after the key, as when all of the program was out of memory. It went with no close then.
    #[test]
    fn a_pill_that_came_late_still_stands_and_closes_like_water() {
        let mut p = Play::new();
        p.volume(40);
        p.run(9);
        p.now += Duration::from_millis(1200);
        p.run(500);
        assert!(p.is_full() && !p.pill.shell.leaving(), "it stands for its time, counted from there");
        p.run(200);
        assert!(p.pill.shell.leaving());
        // The same in the middle of the close: it goes on from where it was.
        p.now += Duration::from_millis(1200);
        p.run(100);
        assert!(p.pill.visible && p.pill.shell.leaving());
        p.run(800);
        assert!(!p.pill.visible);
    }

    #[test]
    fn a_long_glide_of_the_brightness_leaves_soon_after_its_end() {
        let mut p = Play::new();
        for percent in 41..=90 { p.say(PillEvent::Brightness { percent }); p.run(25); assert!(!p.pill.shell.leaving(), "at {percent}"); }
        p.run(150);
        assert!(p.is_full() && !p.pill.shell.leaving());
        p.run(100);
        assert!(p.pill.shell.leaving());
    }

    /// Two windows that are never shown: hidden windows have a place in the order too.
    #[test]
    fn raise_goes_above_other_topmost_windows() {
        unsafe {
            let new = || CreateWindowExW(WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, w!("Static"), w!(""), WS_POPUP, 0, 0, 1, 1, None, None, None, None).unwrap();
            let (a, b) = (new(), new());
            let above = |x: HWND, y: HWND| {
                let mut w = x;
                while let Ok(next) = GetWindow(w, GW_HWNDNEXT) {
                    if next == y {
                        return true;
                    }
                    w = next;
                }
                false
            };
            for (x, y) in [(a, b), (b, a), (a, b)] {
                raise(x);
                assert!(above(x, y) && !above(y, x));
            }
            let _ = (DestroyWindow(a), DestroyWindow(b));
        }
    }

    #[test]
    fn a_reminder_stands_large_and_a_volume_key_brings_the_small_pill_back() {
        let _one = alone();
        let mut pill = unsafe { Pill::new() }.unwrap();
        let (r, dpi) = Pill::screen();
        let (small, now) = (Pill::px(dpi), Instant::now());
        let size = |p: &Pill| (p.at.right - p.at.left, p.at.bottom - p.at.top);
        pill.note(&Note { open: Open::Page("bell".into()), ..Note::new(Kind::Event, "a", "Dentist") }, true, true);
        assert!(pill.visible && size(&pill).0 > small.0 * 17 / 10 && size(&pill).1 > small.1 * 17 / 10);
        assert!(pill.at.top > r.top && pill.at.bottom < (r.top + r.bottom) / 2, "above the middle: {:?} in {r:?}", pill.at);
        assert!(CLICKS.load(std::sync::atomic::Ordering::Relaxed) > 0);
        pill.event(PillEvent::Volume { percent: 40, muted: false }, now);
        assert!(pill.visible && size(&pill) == small && pill.at.top > (r.top + r.bottom) / 2);
        assert!(!pill.liquids[VOLUME].outline().is_empty());
        // Over a game a press goes through the card.
        pill.note(&Note { open: Open::Page("bell".into()), ..Note::new(Kind::Event, "a", "Dentist") }, false, false);
        assert!(size(&pill).0 > small.0 && CLICKS.load(std::sync::atomic::Ordering::Relaxed) == 0);
        pill.note(&Note::new(Kind::Saved, "saved", "Screenshot saved"), true, true);
        assert_eq!(size(&pill), small);
        pill.gone();
    }

    /// Draws the pill into a picture without a window on the screen: over a white page, a dark one and stripes, each
    /// see-through and with Life OS's own blur. Then a held key, and a level that closes to a drop. `PILL_PICTURE=<file.ppm> cargo test pill_picture -- --ignored`.
    #[test]
    #[ignore]
    fn pill_picture() {
        let _one = alone();
        unsafe {
            let mut pill = Pill::new().unwrap();
            let (px, dpi) = ((920usize, 144usize), 192.0);
            pill.dpi = dpi;
            let mut out = Vec::new();
            // The last number: how long the level has been closing.
            let stands = [(1u8, 0, false), (1, 1, true), (2, 0, true), (2, 1, true), (NOTE, 0, false), (NOTE, 0, true), (NOTE, 2, true), (4, 2, true), (4, 1, true), (6, 0, true), (6, 1, false)].map(|(k, b, blur)| (k, b, blur, 0.0));
            let closes = [0.08, 0.16, 0.24, 0.32, 0.36, 0.40, 0.46, 0.56, 0.70].into_iter().flat_map(|t| [(4, 0, true, t), (4, 1, t < 0.3, t)]);
            for (kind, back, blur, closing) in stands.into_iter().chain(closes) {
                let behind = |x: usize, y: usize| -> [u8; 3] {
                    match back { 0 => if y / 10 % 4 == 1 && (x * 7 / 13 + y / 40 * 5) % 9 < 5 { [40; 3] } else { [255; 3] }, 1 => if y / 10 % 4 == 1 && (x / 11) % 3 < 2 { [150, 170, 190] } else { [16, 18, 22] }, _ => [[255, 210, 62], [238, 66, 102], [84, 13, 110], [59, 206, 172]][(x + y / 2) / 80 % 4] }
                };
                let dxgi = device().unwrap();
                let d3d: ID3D11Device = dxgi.cast().unwrap();
                let texture = |usage, bind: i32, cpu: i32| {
                    let desc = D3D11_TEXTURE2D_DESC { Width: px.0 as u32, Height: px.1 as u32, MipLevels: 1, ArraySize: 1, Format: DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: usage, BindFlags: bind as u32, CPUAccessFlags: cpu as u32, MiscFlags: 0 };
                    let mut t = None;
                    d3d.CreateTexture2D(&desc, None, Some(&mut t)).unwrap();
                    t.unwrap()
                };
                let (on, to) = (texture(D3D11_USAGE_DEFAULT, D3D11_BIND_RENDER_TARGET.0, 0), texture(D3D11_USAGE_STAGING, 0, D3D11_CPU_ACCESS_READ.0));
                let mut g = Canvas::new(&dxgi, look::look(colors_from(None))).unwrap();
                g.target(&g.dc.CreateBitmapFromDxgiSurface(&on.cast::<IDXGISurface>().unwrap(), Some(&bitmap_props(D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW, dpi))).unwrap(), dpi);
                pill.lightest = None;
                if blur {
                    let bgr: Vec<u8> = (0..px.1).flat_map(|y| (0..px.0).map(move |x| (x, y))).flat_map(|(x, y)| { let [r, g, b] = behind(x, y); [b, g, r] }).collect();
                    let soft = behind::soft(0, &bgr, px.0 as u32, px.1 as u32, 2.0);
                    g.lay(&soft).unwrap();
                    g.under.as_mut().unwrap().fade.jump(1.0);
                    pill.lightest = Some(soft.lightest);
                }
                (pill.kind, pill.lvl) = (kind, 0.5);
                pill.hist = (0..BARS).map(|i| (0.5 + 0.45 * (i as f32 * 1.3).sin()).abs()).collect();
                let art = |it: Item, shows: bool| {
                    let Item::Text(tick, w, h, _) = it else { panic!() };
                    let picture = shows.then(|| g.picture(&(0..88 * 52u32).flat_map(|i| [230, (i % 88 * 2) as u8, 90, 255]).collect::<Vec<u8>>(), 88, 52).unwrap());
                    let mut fade = Spring::new(0.0, spring::TEXT, 0.004);
                    fade.jump(1.0);
                    Item::Art { id: 1, tick, size: (w, h), picture, fade }
                };
                let items = match kind {
                    1 => vec![Item::Wave],
                    2 => [pill.label(CHECK, true, 24.0, 1.0), pill.label("booked the dentist for tuesday", false, 360.0, 1.0)].into_iter().flatten().collect(),
                    4 | 6 => {
                        let which = level_of(kind).unwrap();
                        for percent in (20..=48).step_by(2) { pill.flow(which, percent, false); for _ in 0..4 { pill.liquids[which].step(1.0 / 120.0); } }
                        pill.sun.jump(0.48);
                        [if kind == 4 { pill.label(volume_glyph(48, false), true, 24.0, 1.0) } else { Some(Item::Sun) }, Some(Item::Bar(which)), pill.number(48, 1.0)].into_iter().flatten().collect()
                    }
                    _ => vec![art(pill.label(CHECK, true, 24.0, 1.0).unwrap(), blur), pill.label("Screenshot saved", false, 200.0, 1.0).unwrap()],
                };
                pill.w.jump(pill_width(row_width(items.iter().map(Item::width)), pads(&items)));
                pill.p.jump(1.0);
                pill.shell = Shell::default();
                if closing > 0.0 { pill.shell.leave(pill.w.x, 1.0); pill.shell.step(closing, pill.w.x); }
                pill.layers.clear();
                pill.layers.fresh(items);
                pill.layers.step(1.0);
                pill.strength.jump(look::firm(g.look, pill.lightest.unwrap_or(255.0), pill.layers.iter().last().and_then(|l| softest(&l.what))));
                let now = Instant::now();
                pill.pushed = now;
                pill.paint(&g, now).unwrap();
                let context = d3d.GetImmediateContext().unwrap();
                context.CopyResource(&to, &on);
                let mut map = D3D11_MAPPED_SUBRESOURCE::default();
                context.Map(&to, 0, D3D11_MAP_READ, 0, Some(&mut map)).unwrap();
                let at = |x: usize, y: usize| std::slice::from_raw_parts((map.pData as *const u8).add(y * map.RowPitch as usize + x * 4), 4);
                assert_eq!(at(2, 2)[3], 0, "no box: the corner is clear");
                let mid = at(px.0 / 2, px.1 / 2 - 30)[3];
                assert!(closing > 0.0 || (mid == 255) == blur, "kind {kind}: only the copy fills the glass, its alpha is {mid}");
                for y in 0..px.1 {
                    for x in 0..px.0 {
                        let (p, b) = (at(x, y), behind(x, y));
                        for c in 0..3 { out.push((p[2 - c] as u32 + b[c] as u32 * (255 - p[3] as u32) / 255).min(255) as u8); }
                    }
                }
                context.Unmap(&to, 0);
            }
            if let Ok(f) = std::env::var("PILL_PICTURE") {
                std::fs::write(f, [format!("P6\n{} {}\n255\n", px.0, out.len() / 3 / px.0).into_bytes(), out].concat()).unwrap();
            }
        }
    }

    #[test]
    fn colours_come_from_settings_with_cream_for_gaps() {
        let v = serde_json::json!({ "top": "#102030", "bottom": "#000000", "ink": "nope", "halo": "#abcdef" });
        assert_eq!(colors_from(Some(&v)), Colors { top: 0x102030, bottom: 0, ink: CREAM.ink, halo: 0xabcdef });
        assert_eq!(colors_from(None), CREAM);
    }

    #[test]
    fn the_shadow_ends_inside_the_window_and_takes_no_clicks() {
        assert!(shadow(0.0) == SHADOW && shadow(1.0) == 0.0);
        assert!((0..16).all(|i| shadow(i as f32 / 16.0) >= shadow((i + 1) as f32 / 16.0)));
        // At the edge of the capsule half of it is left, as with a blur in CSS.
        assert!((shadow(H / 2.0 / (H / 2.0 + REACH)) - SHADOW / 2.0).abs() < 0.001);
        // A pill of 200 pixels at 200%: its edge counts, its shadow does not, and nothing counts with no click to take.
        assert!(on_capsule(100, 36, 100, 2.0) && on_capsule(-100, -36, 100, 2.0));
        assert!(!on_capsule(101, 0, 100, 2.0) && !on_capsule(0, 37, 100, 2.0) && !on_capsule(0, 0, 0, 2.0));
    }

    #[test]
    fn brightness_skips_the_first_value_the_same_one_and_other_settings() {
        let first = std::sync::atomic::AtomicU8::new(crate::pill::levels::NONE);
        let b = GUID_DEVICE_POWER_POLICY_VIDEO_BRIGHTNESS;
        assert_eq!(brightness(&b, &70u32.to_le_bytes(), &first), None, "the value at registration");
        assert_eq!(brightness(&b, &55u32.to_le_bytes(), &first), Some(55));
        assert_eq!(brightness(&b, &55u32.to_le_bytes(), &first), None, "told twice");
        assert_eq!(brightness(&b, &250u32.to_le_bytes(), &first), Some(100));
        assert_eq!(brightness(&GUID::zeroed(), &55u32.to_le_bytes(), &first), None);
        assert_eq!(brightness(&b, &[1], &first), None);
    }

    #[test]
    fn volume_glyph_steps() {
        assert_eq!(volume_glyph(50, true), "\u{E74F}");
        assert_eq!(volume_glyph(0, false), "\u{E992}");
        assert_eq!(volume_glyph(33, false), "\u{E993}");
        assert_eq!(volume_glyph(34, false), "\u{E994}");
        assert_eq!(volume_glyph(100, false), "\u{E995}");
    }
}
