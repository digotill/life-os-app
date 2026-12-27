//! The blur of Windows behind the pill: a visual with the "host backdrop" brush, cut to the shape of the pill, and over it
//! the picture that Direct2D draws. Needs Windows 11. After the updates of December 2026 Windows draws its blur solid on
//! the user's laptop, so `Auto` uses this way only after `--pill-blur-test` saw it work on this very build (probe.rs).

use std::cell::RefCell;
use windows::System::DispatcherQueueController;
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows::UI::Composition::{CompositionStretch, Compositor, RectangleClip, SpriteVisual};
use windows::UI::ViewManagement::UISettings;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Dwm::{DWMWA_USE_HOSTBACKDROPBRUSH, DwmSetWindowAttribute};
use windows::Win32::Graphics::Dxgi::IDXGISwapChain1;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::System::WinRT::Composition::{ICompositorDesktopInterop, ICompositorInterop};
use windows::Win32::System::WinRT::{CreateDispatcherQueueController, DQTAT_COM_NONE, DQTYPE_THREAD_CURRENT, DispatcherQueueOptions};
use windows::core::{BOOL, Interface, Result};
use windows_numerics::Vector2;

use super::window::Colors;

/// Where the blur comes from.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Way {
    Windows,
    /// A soft copy that Life OS makes itself (behind.rs).
    Own,
    Off,
}

/// The names in settings.json, `auto` first.
pub const NAMES: [&str; 4] = ["auto", "windows", "own", "off"];

/// The way for the saved choice. `works`: the test saw the blur of Windows on this build. `effects`: transparency is on in
/// Windows. `hidden`: the pill is left out of screen copies, else a copy would show the pill itself.
pub fn way(choice: &str, works: bool, effects: bool, hidden: bool) -> Way {
    match choice {
        "off" => Way::Off,
        "windows" if effects => Way::Windows,
        "windows" | "own" => own(hidden),
        _ if works && effects => Way::Windows,
        _ => own(hidden),
    }
}

/// The way when that of Windows fails.
pub fn own(hidden: bool) -> Way { if hidden { Way::Own } else { Way::Off } }

/// Transparency is on in the Windows settings, and the battery saver has not turned it off.
pub fn effects() -> bool { UISettings::new().and_then(|s| s.AdvancedEffectsEnabled()).unwrap_or(false) }

thread_local! {
    /// The visuals of Windows need a queue on the thread that makes them. One for the life of the pill's thread.
    static QUEUE: RefCell<Option<DispatcherQueueController>> = const { RefCell::new(None) };
}

fn queue() -> Result<()> {
    QUEUE.with(|q| {
        if q.borrow().is_some() { return Ok(()); }
        let made = unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            CreateDispatcherQueueController(DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_NONE })?
        };
        *q.borrow_mut() = Some(made);
        Ok(())
    })
}

fn let_through(hwnd: HWND, on: bool) -> Result<()> {
    let on = BOOL::from(on);
    unsafe { DwmSetWindowAttribute(hwnd, DWMWA_USE_HOSTBACKDROPBRUSH, &on as *const BOOL as *const _, size_of::<BOOL>() as u32) }
}

pub struct Host {
    hwnd: HWND,
    glass: SpriteVisual,
    clip: RectangleClip,
    target: DesktopWindowTarget,
    compositor: Compositor,
}

impl Host {
    /// `swap` is what the pill draws, `px` its size.
    pub fn new(hwnd: HWND, swap: &IDXGISwapChain1, px: (i32, i32)) -> Result<Host> {
        queue()?;
        let size = Vector2 { X: px.0 as f32, Y: px.1 as f32 };
        let compositor = Compositor::new()?;
        let target = unsafe { compositor.cast::<ICompositorDesktopInterop>()?.CreateDesktopWindowTarget(hwnd, true)? };
        let glass = compositor.CreateSpriteVisual()?;
        let clip = compositor.CreateRectangleClip()?;
        // From here on `drop` tidies up when a later step fails.
        let host = Host { hwnd, glass, clip, target, compositor };
        let_through(hwnd, true)?;
        host.glass.SetSize(size)?;
        host.glass.SetBrush(&host.compositor.CreateHostBackdropBrush()?)?;
        host.glass.SetClip(&host.clip)?;
        host.glass.SetOpacity(0.0)?;
        let surface = unsafe { host.compositor.cast::<ICompositorInterop>()?.CreateCompositionSurfaceForSwapChain(swap)? };
        let drawn = host.compositor.CreateSurfaceBrushWithSurface(&surface)?;
        drawn.SetStretch(CompositionStretch::None)?;
        let front = host.compositor.CreateSpriteVisual()?;
        front.SetSize(size)?;
        front.SetBrush(&drawn)?;
        let root = host.compositor.CreateContainerVisual()?;
        root.SetSize(size)?;
        root.Children()?.InsertAtTop(&host.glass)?;
        root.Children()?.InsertAtTop(&front)?;
        host.target.SetRoot(&root)?;
        Ok(host)
    }

    /// The pill in window pixels (left, top, right, bottom), and how much of it shows.
    pub fn place(&self, [l, t, r, b]: [f32; 4], shows: f32) -> Result<()> {
        let round = Vector2 { X: (b - t) / 2.0, Y: (b - t) / 2.0 };
        let c = &self.clip;
        c.SetLeft(l)?;
        c.SetTop(t)?;
        c.SetRight(r)?;
        c.SetBottom(b)?;
        c.SetTopLeftRadius(round)?;
        c.SetTopRightRadius(round)?;
        c.SetBottomLeftRadius(round)?;
        c.SetBottomRightRadius(round)?;
        self.glass.SetOpacity(shows)
    }
}

impl Drop for Host {
    /// The window gets its next picture from another target, so this one has to go now and not some time later.
    fn drop(&mut self) {
        let _ = self.target.Close();
        let _ = self.compositor.Close();
        let _ = let_through(self.hwnd, false);
    }
}

/// Everything a showing of the pill reads from settings.json.
pub fn from_settings(s: &serde_json::Value, hidden: bool) -> (Colors, Way) {
    let choice = s.get("pill_blur").and_then(serde_json::Value::as_str).unwrap_or(NAMES[0]);
    let works = choice == NAMES[0] && super::probe::works();
    (super::window::colors_from(s.get("pill")), way(choice, works, (works || choice == "windows") && effects(), hidden))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_takes_windows_only_after_a_good_test_and_else_makes_its_own() {
        let all = |f: &dyn Fn(bool, bool, bool) -> Way| (0..8).map(|i| (i, f(i & 1 > 0, i & 2 > 0, i & 4 > 0))).collect::<Vec<_>>();
        for (i, w) in all(&|works, effects, hidden| way("auto", works, effects, hidden)) {
            assert_eq!(w, if i & 3 == 3 { Way::Windows } else if i & 4 > 0 { Way::Own } else { Way::Off });
        }
        // An unknown word in the file is `auto`.
        assert_eq!(all(&|a, b, c| way("auto", a, b, c)), all(&|a, b, c| way("nonsense", a, b, c)));
        assert!(all(&|a, b, c| way("off", a, b, c)).iter().all(|(_, w)| *w == Way::Off));
        // the user's own choice needs no test, but a copy never shows the pill in itself.
        assert_eq!(way("windows", false, true, true), Way::Windows);
        assert_eq!(way("windows", true, false, true), Way::Own);
        assert_eq!((way("own", true, true, true), way("own", true, true, false)), (Way::Own, Way::Off));
    }
}
