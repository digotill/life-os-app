//! Launch timings for speed work, only when the env var `LIFEOS_TRACE` names a file.
//! Each line is `label<TAB>Unix ms`; the `js` line holds the page's own timings as JSON.
//! Unset, which is always the case for the user, every call returns at once.

use std::io::Write;

pub fn on() -> bool {
    std::env::var_os("LIFEOS_TRACE").is_some()
}

pub fn mark(label: &str) {
    if on() {
        let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64() * 1000.0);
        write(&format!("{label}\t{ms:.1}"));
    }
}

pub fn write(line: &str) {
    let Some(path) = std::env::var_os("LIFEOS_TRACE") else { return };
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{line}");
    }
}

/// Runs before the page's own scripts: collects navigation, paint, font and long-task timings
/// and sends them as the `perf` event once the page has settled.
pub const PAGE_SCRIPT: &str = r#"(() => {
  const long = [];
  try { new PerformanceObserver((l) => long.push(...l.getEntries().map((e) => [e.startTime, e.duration]))).observe({ type: "longtask", buffered: true }); } catch {}
  let fonts = 0;
  document.fonts.ready.then(() => (fonts = performance.now()));
  const ipc = [];
  const f = window.fetch;
  window.fetch = function (url, ...a) {
    const row = [String(url).replace("http://ipc.localhost/", ""), performance.now(), 0];
    ipc.push(row);
    return f.call(this, url, ...a).finally(() => (row[2] = performance.now()));
  };
  addEventListener("load", () => setTimeout(() => {
    const n = performance.getEntriesByType("navigation")[0];
    const out = {
      origin: performance.timeOrigin,
      nav: n && { response: n.responseEnd, interactive: n.domInteractive, dcl: n.domContentLoadedEventEnd, load: n.loadEventEnd },
      paint: Object.fromEntries(performance.getEntriesByType("paint").map((e) => [e.name, e.startTime])),
      res: performance.getEntriesByType("resource").map((e) => [e.name.replace(location.origin, ""), e.startTime, e.responseEnd]),
      longtasks: long,
      fonts,
      ipc,
    };
    window.__TAURI_INTERNALS__.invoke("plugin:event|emit", { event: "perf", payload: JSON.stringify(out) });
  }, 2000));
})();"#;
