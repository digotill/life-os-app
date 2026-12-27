//! The text field live typing started in: the window, its focused child, and the element UI Automation says has the
//! focus, which tells browser tabs and web page fields apart. Read only: nothing here changes the app.

use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx};
use windows::Win32::UI::Accessibility::{
    CUIAutomation8, IUIAutomation2, IUIAutomationElement, IUIAutomationTextPattern, TextPatternRangeEndpoint_Start, TextUnit_Character, UIA_TextPatternId,
};
use windows::Win32::UI::WindowsAndMessaging::{GUITHREADINFO, GetForegroundWindow, GetGUIThreadInfo, GetWindowThreadProcessId};

/// An app that does not answer in this many ms is not waited for.
const TIMEOUT: u32 = 200;

pub struct Field {
    win: HWND,
    child: HWND,
    uia: Option<IUIAutomation2>,
    el: Option<IUIAutomationElement>,
}

/// The window's child with the keyboard focus.
fn child(win: HWND) -> HWND {
    let mut gi = GUITHREADINFO { cbSize: size_of::<GUITHREADINFO>() as u32, ..Default::default() };
    let _ = unsafe { GetGUIThreadInfo(GetWindowThreadProcessId(win, None), &mut gi) };
    gi.hwndFocus
}

impl Field {
    /// Made and used on one thread.
    pub fn here(win: windows_sys::Win32::Foundation::HWND) -> Field {
        let win = HWND(win);
        let uia: Option<IUIAutomation2> = unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER).ok()
        };
        if let Some(u) = &uia {
            unsafe {
                let _ = u.SetConnectionTimeout(TIMEOUT);
                let _ = u.SetTransactionTimeout(TIMEOUT);
            }
        }
        let mut f = Field { win, child: child(win), uia, el: None };
        f.settle(); // a browser builds its element tree on the first question, so ask before the first word is due
        f
    }

    fn focus(&self) -> Option<IUIAutomationElement> {
        unsafe { self.uia.as_ref()?.GetFocusedElement().ok() }
    }

    /// Takes the field that has the focus now as the one to type into. Only while nothing is typed yet.
    pub fn settle(&mut self) {
        self.child = child(self.win);
        self.el = self.focus();
    }

    /// Whether that same field has the focus. An app that gives no element is judged by its window alone.
    pub fn focused(&self) -> bool {
        if unsafe { GetForegroundWindow() } != self.win || child(self.win) != self.child {
            return false;
        }
        let (Some(u), Some(was), Some(now)) = (&self.uia, &self.el, self.focus()) else { return true };
        unsafe { u.CompareElements(was, &now) }.map_or(true, |same| same.as_bool())
    }

    /// Whether the text right before the caret is `typed`. None when the app does not say.
    pub fn ends_with(&self, typed: &[char]) -> Option<bool> {
        unsafe {
            let text: IUIAutomationTextPattern = self.el.as_ref()?.GetCurrentPatternAs(UIA_TextPatternId).ok()?;
            let caret = text.GetSelection().ok()?.GetElement(0).ok()?;
            // A selection would be deleted by the first Backspace.
            if !caret.GetText(1).ok()?.is_empty() {
                return Some(false);
            }
            // A line break can count as two characters.
            let breaks = typed.iter().filter(|c| **c == '\n').count();
            caret.MoveEndpointByUnit(TextPatternRangeEndpoint_Start, TextUnit_Character, -((typed.len() + breaks) as i32)).ok()?;
            Some(tail_matches(&caret.GetText(-1).ok()?.to_string(), typed))
        }
    }
}

/// Whether `before` ends with the typed text. White space does not count: apps change line breaks and add hard spaces.
fn tail_matches(before: &str, typed: &[char]) -> bool {
    let bare = |c: &char| !c.is_whitespace();
    let (before, typed): (String, String) = (before.chars().filter(bare).collect(), typed.iter().copied().filter(bare).collect());
    !typed.is_empty() && before.ends_with(&typed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_text_is_only_taken_out_when_it_is_right_before_the_caret() {
        let t: Vec<char> = "não sei\nok ".chars().collect();
        assert!(tail_matches("hello não sei\r\nok\u{a0}", &t));
        assert!(!tail_matches("não sei\r\nok then", &t), "something was typed after it");
        assert!(!tail_matches("nao sei ok", &t), "the app changed it");
        assert!(!tail_matches("", &t));
        assert!(!tail_matches("anything", &[' ']), "only spaces: nothing to be sure of");
    }

    /// Reads the field that has the focus now, changes nothing: `cargo test field_speed -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn field_speed() {
        let f = Field::here(unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow() });
        let mut ms: Vec<f32> = (0..100)
            .map(|_| {
                let t = std::time::Instant::now();
                f.focused();
                t.elapsed().as_secs_f32() * 1000.0
            })
            .collect();
        ms.sort_by(f32::total_cmp);
        println!("element {}, one check: median {:.2} ms, slowest {:.2} ms", f.el.is_some(), ms[50], ms[99]);
    }
}
