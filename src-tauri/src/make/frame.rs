//! The locked frame of a tool: `http://tool.<key>.invalid`, a scheme of its own beside `stream:`. A tool is a page that nobody
//! has read, so this address is one that the app does not know as its own. Tauri calls only `<scheme>.localhost` local; from any
//! other address it takes no command, with a key or without. Names under `.invalid` exist nowhere, so nothing goes out to look
//! for it. And it is no safe address in the eyes of the engine, so camera, microphone, clipboard and place are not there at all.
//! Each frame has a name of its own there, because the engine puts pages of one name into one process: a tool that runs in
//! circles would stop the tool beside it, and the next one too.
//!
//! `/s/<key>` is a page without any script that holds one frame, `/t/<key>` is the tool in it. Two, because the window of the app
//! may show YouTube: a single frame could go there by itself. The page around it allows only this address.
//! The rules are in `frame/rules.json`, which the page server for the hidden browser and the page tests read too.

use std::collections::VecDeque;
use std::sync::{LazyLock, Mutex};
use serde_json::Value;
use tauri::http::{Method, Request, Response, StatusCode};
use tauri::{Runtime, UriSchemeContext, UriSchemeResponder};

static RULES: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("frame/rules.json")).expect("rules.json"));
/// The way to the commands of the app, for the page itself and for no frame in it (`invoke_system` in lib.rs).
pub const BRIDGE: &str = include_str!("frame/bridge.js");

struct Page { key: String, html: String, probe: bool }
/// The pages that a frame may ask for, in memory only. Each has a key that nobody can guess, so one tool never finds another.
static PAGES: Mutex<VecDeque<Page>> = Mutex::new(VecDeque::new());
const MOST: usize = 12;

/// The first version of the engine that knows `Connection-Allowlist`, the rule that also stops the hints of a page
/// (`<link rel=preconnect>`) and WebRTC. An older one would let a few bytes out, so there no tool opens.
const ENGINE: u32 = 152;
fn knows(version: &str) -> bool { version.split('.').next().and_then(|n| n.trim().parse::<u32>().ok()).is_some_and(|n| n >= ENGINE) }
pub fn ready() -> Result<(), String> {
    let v = tauri::webview_version().unwrap_or_default();
    if knows(&v) { return Ok(()); }
    Err(format!("A tool needs WebView2 {ENGINE} or newer to be locked in, and this is {}. Windows brings it up to date by itself. Restart the laptop and try again.", if v.is_empty() { "not known" } else { &v }))
}

/// Keeps a page for a frame, and gives the address of it. `probe`: with the script that looks at it.
pub fn put(html: String, probe: bool) -> String {
    let key = crate::link::store::hex(&crate::link::store::random::<16>().expect("Windows gave no random bytes"));
    let mut all = PAGES.lock().unwrap_or_else(|e| e.into_inner());
    all.push_back(Page { key: key.clone(), html, probe });
    if all.len() > MOST { all.pop_front(); }
    format!("{}/s/{key}", RULES["host"].as_str().unwrap_or_default().replace("KEY", &key))
}

pub fn handle<R: Runtime>(_: UriSchemeContext<'_, R>, req: Request<Vec<u8>>, res: UriSchemeResponder) { res.respond(reply(&req)); }

fn reply(req: &Request<Vec<u8>>) -> Response<Vec<u8>> {
    let rule = |k: &str| RULES[k].as_str().unwrap_or_default().to_string();
    let none = || Response::builder().status(StatusCode::NOT_FOUND).header("content-security-policy", rule("outer")).body(vec![]).unwrap();
    let Some((kind, key)) = req.uri().path().trim_start_matches('/').split_once('/') else { return none() };
    // A page stands on its own address alone. `tool.localhost` would be a page of the app to Tauri, it gets nothing.
    if req.method() != Method::GET || req.uri().host().and_then(|h| h.strip_suffix(".invalid")) != Some(key) { return none(); }
    let all = PAGES.lock().unwrap_or_else(|e| e.into_inner());
    let Some(p) = all.iter().find(|p| p.key == key) else { return none() };
    let (rules, more, body) = match kind {
        "s" => (rule("outer"), "outerHeads", include_str!("frame/outer.html").replace("KEY", key)),
        "t" => (format!("{}; sandbox allow-scripts", rule("tool")), "toolHeads", format!(
            "<!doctype html><meta charset=\"utf-8\"><meta http-equiv=\"Content-Security-Policy\" content=\"{}\">{}<script>{}</script>{}",
            rule("tool"), if p.probe { concat!("<script>", include_str!("frame/look.js"), "</script>") } else { "" }, include_str!("frame/first.js"), p.html)),
        _ => return none(),
    };
    let mut r = Response::builder().header("content-type", "text/html; charset=utf-8").header("content-security-policy", rules);
    for (k, v) in ["heads", more].iter().filter_map(|h| RULES[h].as_object()).flatten() { r = r.header(k.as_str(), v.as_str().unwrap_or_default()); }
    r.body(body.into_bytes()).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get(uri: &str) -> (StatusCode, String, String) {
        let r = reply(&Request::builder().uri(uri).body(vec![]).unwrap());
        (r.status(), r.headers()["content-security-policy"].to_str().unwrap().into(), String::from_utf8(r.body().clone()).unwrap())
    }

    #[test]
    fn only_a_known_key_on_the_foreign_address_gets_a_page() {
        let at = put("<title>x</title><p>hello".into(), false);
        let key = at[at.len() - 32..].to_string();
        assert_eq!(at, format!("http://tool.{key}.invalid/s/{key}"));
        assert_ne!(at.split('/').nth(2), put("".into(), false).split('/').nth(2), "two tools stand on two addresses");
        let (ok, rules, body) = get(&format!("tool://{key}.invalid/s/{key}"));
        assert!(ok == 200 && rules.starts_with("default-src 'none'") && rules.contains("frame-src 'self'") && !rules.contains("script-src") && rules.ends_with("sandbox allow-scripts"));
        assert!(body.contains("sandbox=\"allow-scripts\"") && body.contains(&format!("../t/{key}")) && !body.contains("hello") && !body.contains("<script"));
        let (ok, rules, body) = get(&format!("tool://{key}.invalid/t/{key}"));
        assert!(ok == 200 && body.ends_with("<title>x</title><p>hello") && !body.contains("nobody sees"));
        assert_eq!(rules, "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src data: blob:; font-src data:; media-src data: blob:; connect-src 'none'; form-action 'none'; base-uri 'none'; frame-src 'none'; sandbox allow-scripts");
        for bad in [format!("tool://localhost/t/{key}"), format!("tool://{key}.localhost/t/{key}"), format!("tool://invalid/t/{key}"), format!("tool://{}.invalid/t/{key}", "0".repeat(32)), format!("tool://{key}.invalid.x/t/{key}"), format!("tool://{key}.invalid/x/{key}"),
            format!("tool://{key}.invalid/t/{}", &key[1..]), format!("tool://{0}.invalid/t/{0}", &key[1..]), format!("tool://{key}.invalid/t/"), format!("tool://{key}.invalid/t/../../a"), format!("tool://{key}.invalid/"), "tool://.invalid/t/".into()] {
            assert_eq!(get(&bad).0, 404, "{bad}");
        }
        assert_eq!(reply(&Request::builder().method("POST").uri(format!("tool://{key}.invalid/t/{key}")).body(vec![]).unwrap()).status(), 404);
        assert!(get(&put("<p>".into(), true).replace("http://tool.", "tool://").replace("/s/", "/t/")).2.contains("nobody sees"), "the look comes along when it is asked for");
    }

    #[test]
    fn both_pages_say_that_nothing_may_go_out() {
        let at = put("<p>".into(), false).replace("http://tool.", "tool://");
        for (at, allow) in [(at.clone(), "(response-origin)"), (at.replace("/s/", "/t/"), "()")] {
            let r = reply(&Request::builder().uri(&at).body(vec![]).unwrap());
            assert_eq!(r.headers()["connection-allowlist"], allow);
            let off = r.headers()["permissions-policy"].to_str().unwrap();
            for k in ["camera", "microphone", "geolocation", "clipboard-read", "display-capture"] { assert!(off.contains(&format!("{k}=()")), "{k}"); }
            assert_eq!((&r.headers()["cache-control"], &r.headers()["referrer-policy"]), (&"no-store".parse().unwrap(), &"no-referrer".parse().unwrap()));
        }
        assert!(knows("152.0.1.2") && knows("159.0.3719.0") && !knows("151.9.9.9") && !knows("") && !knows("x"));
    }

    /// The window of the app lets one address more into a frame, Tauri takes that address for a foreign one, and no command is
    /// open to a foreign one.
    #[test]
    fn the_app_knows_the_frame_as_a_stranger() {
        let conf: Value = serde_json::from_str(include_str!("../../tauri.conf.json")).unwrap();
        let csp = conf["app"]["security"]["csp"].as_str().unwrap();
        assert!(csp.contains("frame-src http://*.invalid https://www.youtube-nocookie.com https://www.youtube.com"));
        assert_eq!(csp.matches("invalid").count(), 1);
        let all = std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/capabilities")).unwrap().flatten();
        for c in all { assert!(!std::fs::read_to_string(c.path()).unwrap().contains("remote"), "{:?} opens commands to another address", c.path()); }
        let lib = include_str!("../lib.rs");
        assert!(lib.contains(".register_asynchronous_uri_scheme_protocol(\"tool\", make::frame::handle)") && lib.contains(".invoke_system(make::frame::BRIDGE)"));
        assert_eq!(BRIDGE.matches("__INVOKE_KEY__").count(), 1);
        assert!(BRIDGE.find("window !== window.top").unwrap() < BRIDGE.find("__INVOKE_KEY__").unwrap(), "a frame is sent away before the key");
    }
}
