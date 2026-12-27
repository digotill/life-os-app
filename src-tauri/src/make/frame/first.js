// The first script in the locked frame, before anything of the tool runs. It gives the tool two calls, `lifeos.keep(text)` and
// `lifeos.kept()`, and the colours of the app. It is no wall: the tool shares this page and could change all of it. The wall is the
// sandbox, the rules in rules.json and the door in src/lib/make/door.ts, which checks each word that comes out of here.
(() => {
  document.currentScript.remove();
  const app = window.top, say = (m) => app.postMessage(m, "*");
  // No rule of a page stops WebRTC in every engine, and it sends to any address. So it is not there.
  for (const k of Object.getOwnPropertyNames(window)) if (/^(webkit|moz)?RTC/i.test(k)) delete window[k];

  // On Windows the app's own scripts ran here as well (bridge.js). They hold no key; what can be cleared away goes too.
  for (const k of ["__TAURI_INTERNALS__", "__TAURI_EVENT_PLUGIN_INTERNALS__", "__TAURI__", "ipc"]) {
    const t = window[k];
    if (t && typeof t === "object") for (const n of Reflect.ownKeys(t)) { try { delete t[n]; } catch { /* fixed in its place */ } }
    try { delete window[k]; } catch { /* the same */ }
  }

  const waits = new Map();
  let id = 0;
  const ask = (m) => new Promise((done) => { waits.set(++id, done); say({ ...m, id }); });
  Object.defineProperty(window, "lifeos", { configurable: true, value: Object.freeze({
    keep: (text) => { if (typeof text !== "string") throw new TypeError("lifeos.keep takes text. Use JSON.stringify."); return ask({ tool: "keep", text }); },
    kept: () => ask({ tool: "kept" }),
  }) });

  // Scroll bars as quiet as those of the app (app.css). The track has a colour: a see-through one shows white in a frame, also in the dark.
  const bars = document.createElement("style");
  bars.textContent = "::-webkit-scrollbar { width: 12px; height: 12px } ::-webkit-scrollbar-track, ::-webkit-scrollbar-corner { background: var(--bg) } ::-webkit-scrollbar-thumb { min-height: 40px; min-width: 40px; border: 4px solid transparent; border-radius: 12px; background: color-mix(in oklab, var(--ink) 38%, transparent) padding-box }";
  document.head.append(bars);

  const theme = (l) => {
    const r = document.documentElement;
    for (const [k, v] of Object.entries(l.colours ?? {})) r.style.setProperty("--" + k, v);
    r.style.colorScheme = l.dark ? "dark" : "light";
    r.dataset.scheme = r.style.colorScheme;
    r.style.setProperty("font-size-adjust", "ex-height 0.5"); // the hand of the app is small for its size
    for (const [family, weight, src] of l.fonts ?? []) new FontFace(family, `url(${src})`, { weight }).load().then((f) => document.fonts.add(f), () => {});
  };
  // The first sign of life says "I stand there", and the app shows the frame then. So it waits for two pictures in the colours of the app,
  // or a white page would flash. A window that draws none waits no longer than half a second.
  let painted = false;
  const drawn = (f) => { let t = setTimeout(go, 500); function go() { clearTimeout(t); if (t) { t = 0; painted = true; f(); } } requestAnimationFrame(() => requestAnimationFrame(() => setTimeout(go))); };
  addEventListener("message", (e) => {
    if (e.source !== app) return;
    // The words between the app and this script never reach the tool.
    e.stopImmediatePropagation();
    const m = e.data ?? {};
    if (m.tool === "ping") { const pong = () => say({ tool: "pong", n: m.n }); if (painted) pong(); else drawn(pong); }
    else if (m.tool === "theme") theme(m);
    else if (m.tool === "answer") { waits.get(m.id)?.(m.value); waits.delete(m.id); }
  }, true);

  // What goes wrong, for the look before "done". 20 at most, so a loop of faults fills nothing.
  let faults = 0;
  const wrong = (text, line) => { if (faults++ < 20) say({ tool: "wrong", text: String(text).slice(0, 300), line: Number(line) || 0 }); };
  addEventListener("error", (e) => { if (e.message && !/^ResizeObserver loop/.test(e.message)) wrong(e.message, e.lineno); }, true);
  addEventListener("unhandledrejection", (e) => wrong(e.reason?.message ?? e.reason));
  addEventListener("securitypolicyviolation", (e) => wrong(`Not allowed in a tool: ${e.effectiveDirective} ${e.blockedURI}`, e.lineNumber));

  // A link opens nothing: the frame may not leave its page, and would show an empty one.
  addEventListener("click", (e) => {
    const a = e.composedPath().find((n) => n.matches?.("a[href], area[href]"));
    if (a && !a.getAttribute("href").startsWith("#")) e.preventDefault();
  }, true);

  // A locked frame sends no form, and then it does not even say `submit`. A form that a tool reads itself still works: this says it.
  const submit = (form, by) => {
    if (!form.noValidate && !by?.formNoValidate && !form.reportValidity()) return;
    form.dispatchEvent(new SubmitEvent("submit", { bubbles: true, cancelable: true, submitter: by ?? null }));
  };
  HTMLFormElement.prototype.requestSubmit = function (by) { submit(this, by); };
  const sends = "button:not([type=button]):not([type=reset]), input[type=submit], input[type=image]";
  addEventListener("click", (e) => {
    const b = e.composedPath().find((n) => n.matches?.(sends));
    if (b?.form && !e.defaultPrevented) { e.preventDefault(); submit(b.form, b); }
  });
  addEventListener("keydown", (e) => {
    const f = e.target.form;
    // With a button in the form the browser presses that one by itself.
    if (e.key !== "Enter" || e.isComposing || e.defaultPrevented || !f || !e.target.matches("input") || [...f.elements].some((n) => n.matches(sends))) return;
    e.preventDefault();
    submit(f);
  });
  addEventListener("DOMContentLoaded", () => say({ tool: "ready" }));
})();
