//! Glass (Settings): Windows 11's Mica backdrop shows behind the page, so the desktop colours come through, blurred.
//! The window is always see-through with Mica behind it, and the page alone hides or shows it (app.css): solid with Glass off,
//! thin with Glass on. So a switch is one fade of the page: no restart, and never a moment with nothing behind the page.

/// Keeps Mica behind the page, in its light or dark look. True when the page may be thin: Glass is on and Windows 11 has Mica.
/// Windows 10 has no Mica, and acrylic lags when the window is dragged, so there the page keeps its own background.
#[tauri::command]
pub fn window_glass(window: tauri::WebviewWindow, on: bool, dark: bool) -> bool {
    if on {
        // WebView2 keeps the colour of an earlier solid page behind the see-through one: with a light one, night looked grey.
        let _ = window.set_background_color(Some(tauri::window::Color(0, 0, 0, 0)));
    }
    window_vibrancy::apply_mica(&window, Some(dark)).is_ok() && on
}
