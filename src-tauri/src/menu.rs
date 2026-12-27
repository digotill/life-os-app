//! The right-click menu is the page's own (lib/typing/WordMenu.svelte). The browser shows none, in no frame either.
use webview2_com::{ContextMenuRequestedEventHandler, Microsoft::Web::WebView2::Win32::ICoreWebView2_11};
use windows::core::Interface;

pub fn off(w: &tauri::WebviewWindow) {
    let _ = w.with_webview(|p| unsafe {
        let Ok(v) = p.controller().CoreWebView2().and_then(|v| v.cast::<ICoreWebView2_11>()) else { return };
        let none = ContextMenuRequestedEventHandler::create(Box::new(|_, args| args.map_or(Ok(()), |a| a.SetHandled(true))));
        let _ = v.add_ContextMenuRequested(&none, &mut Default::default());
    });
}
