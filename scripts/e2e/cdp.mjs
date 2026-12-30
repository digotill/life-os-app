// Small Chrome DevTools Protocol client for the Life OS test window.
import fs from "node:fs";
import path from "node:path";

/** The data folder of a run: a copy of tests/sample and nothing else, because these scripts delete and write files in it. */
export function testData(dir) {
  if (dir && fs.existsSync(path.join(dir, "test-data.txt"))) return dir;
  console.error(`Not a copy of tests/sample: ${dir}. Nothing was run.`);
  process.exit(2);
}
/** `patience`: how long the window may take to open, in ms. */
export async function connect(port = +(process.env.E2E_PORT || 9344), patience = 0) {
  const look = async () => (await (await fetch(`http://127.0.0.1:${port}/json`)).json()).find((x) => x.type === "page").webSocketDebuggerUrl;
  let url; for (const end = Date.now() + patience; !url; ) try { url = await look(); } catch (e) { if (Date.now() >= end) throw e; await new Promise((r) => setTimeout(r, 250)); }
  const ws = new WebSocket(url);
  await new Promise((r, j) => { ws.onopen = r; ws.onerror = j; });
  let id = 0; const wait = new Map(); const errors = [];
  ws.onmessage = (m) => {
    const d = JSON.parse(m.data);
    if (d.id && wait.has(d.id)) { wait.get(d.id)(d); wait.delete(d.id); return; }
    if (d.method === "Runtime.bindingCalled" && d.params.name === "e2eMouse") { // T.hand in the page asks for a real mouse
      const { id, step } = JSON.parse(d.params.payload);
      return void call("Input.dispatchMouseEvent", step).then(() => call("Runtime.evaluate", { expression: `{ const h = window.e2eHand, r = h?.done[${id}]; if (r) { delete h.done[${id}]; r(); } }` }));
    }
    if (d.method === "Runtime.consoleAPICalled" && ["error", "warning", "assert"].includes(d.params.type))
    {
      const text = d.params.args.map((a) => a.value ?? a.description ?? "").join(" ");
      // The checks load a page anew while a command still runs. The app itself never does, so this one line is theirs.
      if (/Couldn't find callback id/.test(text)) return;
      // A pressed x that takes its own line away still has the focus: its "blur" asks what the line was called. Nothing hangs on the answer.
      if (/derived_inert/.test(text)) return;
      const at = (d.params.stackTrace?.callFrames ?? []).slice(1, 7).map((f) => `${f.functionName}@${f.url.split("/").pop()}:${f.lineNumber}:${f.columnNumber}`).join(" < ");
      errors.push(`console.${d.params.type}: ${text}${at && " | " + at}`);
    }
    if (d.method === "Runtime.exceptionThrown") errors.push("exception: " + (d.params.exceptionDetails.exception?.description ?? d.params.exceptionDetails.text));
    if (d.method === "Log.entryAdded" && d.params.entry.level === "error") errors.push("log: " + d.params.entry.text + " " + decodeURIComponent(d.params.entry.url ?? "").slice(-160));
  };
  const call = (method, params = {}) => new Promise((res) => { const n = ++id; wait.set(n, res); ws.send(JSON.stringify({ id: n, method, params })); });
  await call("Runtime.enable"); await call("Log.enable"); await call("Runtime.addBinding", { name: "e2eMouse" });
  const ev = async (expr) => {
    const r = await call("Runtime.evaluate", { expression: expr, awaitPromise: true, returnByValue: true });
    if (r.result?.exceptionDetails) throw new Error("eval: " + (r.result.exceptionDetails.exception?.description ?? r.result.exceptionDetails.exception?.value ?? r.result.exceptionDetails.text));
    return r.result?.result?.value;
  };
  return { ws, call, ev, errors, close: () => ws.close() };
}
// Injected into the page: find by visible text / label, click, fill, outline.
export const HELPERS = String.raw`
window.T = {
  // the copy of a part that fades out (ui/glides.ts) is not on the page any more
  vis: (e) => !!(e && !e.closest("[data-gone]") && (e.offsetWidth || e.offsetHeight || e.getClientRects().length)),
  label(e) { const field = /INPUT|TEXTAREA|SELECT/.test(e.tagName); return (e.getAttribute("aria-label") || (field ? "" : e.textContent.trim()) || e.placeholder || (field ? "" : e.value) || "").trim().replace(/\s+/g, " "); },
  // Try again until fn stops throwing: a busy computer draws a button late.
  async until(fn, ms = 4000) { for (const end = Date.now() + ms; ; await T.sleep(60)) { try { return await fn(); } catch (e) { if (Date.now() > end) throw e; } } },
  form(text, n) { return T.find("input,textarea,select", text, n).form; },
  async send(text, n) { await T.sleep(40); const b = await T.until(() => { const b = T.form(text, n).querySelector("button:not([type=button])"); if (b.disabled) throw new Error("cannot send " + text); return b; }); return T.click(b); },
  row(text) { return T.all("li,article,section,.card,.row,div").filter((e) => e.textContent.includes(text) && e.querySelector("button")).sort((a, b) => a.textContent.length - b.textContent.length)[0]; },
  async inRow(text, re) { return T.click(await T.until(() => { const r = T.row(text); if (!r) throw new Error("no row " + text); const b = [...r.querySelectorAll("button")].find((b) => re.test(T.label(b))); if (!b) throw new Error("no " + re + " in row " + text); return b; })); },
  async twice(re) { await T.btn(re); await T.sleep(200); const again = T.all("button").find((b) => re.test(T.label(b)) || /^Confirm/.test(T.label(b))); if (again) await T.click(again); },
  near(text, n = 0) { const e = T.find("input,textarea,select", text, n); return e; },
  all(sel) { return [...document.querySelectorAll(sel)].filter(T.vis); },
  /** The open window on top. The sheet with all pages of a phone stays built while it is shut, and is out of reach then. */
  modal() { return T.all("[aria-modal=true]").filter((e) => !e.closest("[inert]")).at(-1); },
  find(sel, text, n = 0, inside = document) {
    const hits = T.all(sel).filter((e) => inside.contains(e)).filter((e) => text instanceof RegExp ? text.test(T.label(e)) : T.label(e) === text || T.label(e).includes(text));
    const exact = hits.filter((e) => T.label(e) === text);
    const e = (exact.length ? exact : hits)[n];
    if (!e) throw new Error("not found: " + sel + " " + text);
    return e;
  },
/** A press as a hand makes it: with the real mouse, on what lies there. It fails when that is something else, with its name. Until v15
      this was element.click(), which also works on a button that lies under another part. */
  async click(sel, text, n) {
    await T.sleep(40);
    // The same name can stand on the page behind an open window: a hand presses the one in the window.
    const named = () => { const top = T.modal(); if (top) try { return T.find(sel, text, n, top); } catch {} return T.find(sel, text, n); };
    const get = () => { const e = typeof sel !== "string" ? sel : text === undefined ? T.all(sel)[0] : named(); if (!e) throw new Error("no " + sel); return e; };
    let e = await T.until(get, typeof sel === "string" && text !== undefined ? 4000 : 0);
    const real = typeof e2eMouse === "function", off = Date.now() + 1500;
    const reach = () => T.until(async () => { // what still comes or moves gets its time
      if (!e.isConnected) e = get();
      if (e.disabled && Date.now() < off) throw new Error(T.who(e) + " is off"); // a write before it still runs: a hand waits until it lights up
      if (T.over(e)) { // further down, or it shows once the mouse is there
        e.scrollIntoView({ block: "center", behavior: "instant" });
        const m = real && T.middle(e);
        if (m) { await T.move(m.x, m.y); await T.sleep(60); }
      }
      const over = T.over(e);
      if (over) throw new Error("the mouse does not hit " + T.who(e) + ": " + over);
      return T.middle(e);
    }, 2500).catch(async (why) => { // the line with Undo lies over the last row until it goes, a hand waits for that too
      const m = e.isConnected && T.middle(e);
      if (!m || !document.elementFromPoint(m.x, m.y)?.closest(".undo")) throw why;
      return T.until(() => { if (T.over(e)) throw why; return T.middle(e); }, 15000);
    });
    let at = await reach();
    for (let i = 0; real && i < 20; i++) { // a hand aims at what stands still, or the button goes from under the press
      await T.sleep(30);
      const now = T.middle(e);
      if (!now || Math.hypot(now.x - at.x, now.y - at.y) < 0.5) break;
      at = now;
    }
    if (real && T.over(e)) at = await reach(); // it moved under something meanwhile, such as the line with Undo
    const name = T.label(e);
    if (!real) e.click(); else { await T.move(at.x, at.y); await T.down(); await T.sleep(20); await T.up(); }
    return name;
  },
  // The real mouse, in the pixels of the window (connect in this file moves it).
  hand(type, more = {}) {
    const h = (window.e2eHand ??= { x: 0, y: 0, n: 0, done: {} });
    Object.assign(h, "x" in more ? { x: more.x, y: more.y } : {});
    return new Promise((r) => { h.done[++h.n] = r; e2eMouse(JSON.stringify({ id: h.n, step: { type, x: h.x, y: h.y, button: h.held ?? "none", buttons: h.held ? 1 : 0, ...more } })); });
  },
  async move(x, y, steps = 1, ms = 0) { const { x: x0, y: y0 } = window.e2eHand ?? { x: 0, y: 0 }; for (let i = 1; i <= steps; i++) { await T.hand("mouseMoved", { x: x0 + ((x - x0) * i) / steps, y: y0 + ((y - y0) * i) / steps }); if (ms) await T.sleep(ms); } },
  async down(clickCount = 1) { const p = T.hand("mousePressed", { button: "left", buttons: 1, clickCount }); window.e2eHand.held = "left"; await p; },
  async up(clickCount = 1) { window.e2eHand.held = undefined; await T.hand("mouseReleased", { button: "left", buttons: 0, clickCount }); },
  // A photo's tile and its tick box, by the file's name: on screen a photo shows its date.
  pic(file, sel = ".jt") { const e = document.querySelector('[data-file="' + file + '"] ' + sel); if (!e) throw new Error("no photo " + file); return e; },
  tick(file) { return T.pic(file, ".chk"); },
  // Never the window's own buttons: a "Close" that finds no card would end the app and every check after it.
  btn(text, n) { return T.click("button:not(.controls *),[role=button],a,[role=tab],[role=menuitem],[role=option],summary", text, n); },
  fill(sel, text, v, n) {
    const e = typeof sel === "string" ? (text == null ? T.all(sel)[n || 0] : T.find(sel, text, n)) : sel;
    if (!e) throw new Error("no field " + sel + " " + text);
    e.focus();
    if (e.isContentEditable) { e.textContent = v; e.dispatchEvent(new InputEvent("input", { bubbles: true })); return; }
    const proto = e.tagName === "TEXTAREA" ? HTMLTextAreaElement.prototype : e.tagName === "SELECT" ? HTMLSelectElement.prototype : HTMLInputElement.prototype;
    Object.getOwnPropertyDescriptor(proto, "value").set.call(e, v);
    e.dispatchEvent(new Event("input", { bubbles: true })); e.dispatchEvent(new Event("change", { bubbles: true }));
    return T.label(e);
  },
  input(text, v, n) { return T.fill("input,textarea,select,[contenteditable=true]", text, v, n); },
  // Choose an option of the app's own Select: open it, click the option by its value.
  async pick(text, v) { await T.click(T.find("button[aria-haspopup=listbox]", text)); await T.click(await T.until(() => { const o = T.all("[role=listbox] [role=option]").find((o) => o.dataset.value === v); if (!o) throw new Error("no choice " + v + " of " + text); return o; })); await T.sleep(60); },
  async submit(text, n) { await T.sleep(40); const e = T.find("input,textarea", text, n); e.form ? e.form.requestSubmit() : e.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true })); },
  enter(text, n) { const e = T.find("input,textarea", text, n); e.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true })); },
  // ---- What the mouse really hits. A page in a half answers in its own pixels (shell/half-place.ts), so these ask the browser itself.
  box(e) { return (Element.prototype.getBoundingClientRect.window ?? Element.prototype.getBoundingClientRect).call(e); },
  /** The middle of the part of it that shows, in the window. Undefined when none of it does. With "alone": whether its own shape leaves anything of it. */
  middle(e, alone = false) {
    let { left, top, right, bottom } = T.box(e);
    const cut = (p) => { // a clip-path of its own, such as a block of the map of a disk
      const m = /^inset\((.*)\)$/.exec(getComputedStyle(p).clipPath);
      if (!m) return;
      const b = T.box(p), z = b.width / (p.offsetWidth || b.width || 1), v = m[1].replace(/ round .*/, "").match(/calc\([^)]*\)|[^\s]+/g);
      const n = [v[0], v[1] ?? v[0], v[2] ?? v[0], v[3] ?? v[1] ?? v[0]].map((x, i) => [...x.matchAll(/([+-]?) ?(-?[\d.]+)(%|px)/g)].reduce((sum, [, sign, by, unit]) => sum + (sign === "-" ? -by : +by) * (unit === "%" ? (i % 2 ? b.width : b.height) / 100 : z), 0));
      top = Math.max(top, b.top + n[0]); right = Math.min(right, b.right - n[1]); bottom = Math.min(bottom, b.bottom - n[2]); left = Math.max(left, b.left + n[3]);
    };
    cut(e);
    if (alone) return right - left > 1 && bottom - top > 1;
    for (let p = e.parentElement; p && p !== document.documentElement; p = p.parentElement) {
      const o = getComputedStyle(p);
      if (o.overflowX !== "visible" || o.overflowY !== "visible") { const b = T.box(p); if (o.overflowX !== "visible") { left = Math.max(left, b.left); right = Math.min(right, b.right); } if (o.overflowY !== "visible") { top = Math.max(top, b.top); bottom = Math.min(bottom, b.bottom); } }
      cut(p);
      if (o.position === "fixed") break;
    }
    left = Math.max(left, 0); top = Math.max(top, 0); right = Math.min(right, document.documentElement.clientWidth); bottom = Math.min(bottom, document.documentElement.clientHeight);
    return right - left > 1 && bottom - top > 1 ? { x: (left + right) / 2, y: (top + bottom) / 2 } : undefined;
  },
  /** Whether a press on this part moves the window: the same rule as Tauri's own drag.js. */
  drags(e) {
    for (let p = e; p instanceof HTMLElement || p instanceof SVGElement; p = p.parentElement) {
      if (!(p instanceof HTMLElement)) continue;
      const at = p.getAttribute("data-tauri-drag-region"), role = p.getAttribute("role"), tab = p.getAttribute("tabindex"), edit = p.getAttribute("contenteditable");
      if (at === null) { if (/^(A|BUTTON|INPUT|SELECT|TEXTAREA|LABEL|SUMMARY)$/.test(p.tagName) || (edit !== null && edit !== "false") || (tab !== null && tab !== "-1") || /^(button|link|menuitem|tab|checkbox|radio|switch|option)$/.test(role ?? "")) return false; continue; }
      return at === "false" ? false : at === "deep" || p === e;
    }
    return false;
  },
  who(e) { return e ? e.tagName.toLowerCase() + [...e.classList].filter((c) => !c.startsWith("svelte-")).map((c) => "." + c).join("") + (T.label(e) ? ' "' + T.label(e).slice(0, 40) + '"' : "") : "nothing"; },
  /** The clear cover that lies over a page while it scrolls (src/lib/ui/travel.ts) is gone. */
  bare: async () => { for (let i = 0; i < 40 && document.querySelector('main > div[style*="z-index: 3"]:not([class])'); i++) await T.sleep(10); },
  /** What lies over the middle of a part: undefined when the mouse hits it there. */
  over(e) {
    const m = T.middle(e);
    if (!m) return "out of sight";
    const hit = document.elementFromPoint(m.x, m.y);
    if (!hit) return "outside the window";
    const label = hit.closest("label"), mine = e === hit || e.contains(hit) || (label && (label.contains(e) || label.control === e));
    if (!mine) return T.who(hit) + " < " + T.who(hit.parentElement);
    if (T.drags(hit)) return "the strip that moves the window";
  },
  /** A fold runs (ui/fold.ts). It moves by its own clock, so getAnimations does not know it. */
  folds: () => !!document.querySelector(".main[style*=overflow-anchor]"),
  /** Until nothing moves any more, 3 s at most. What goes on for ever, such as a spinner, does not count. */
  async still() { for (const end = Date.now() + 3000; Date.now() < end; await T.sleep(60)) if (!T.folds() && !document.getAnimations().some((a) => a.playState === "running" && isFinite(a.effect?.getComputedTiming().endTime ?? 0) && !(a.timeline instanceof (window.ScrollTimeline ?? Array)))) return; },
  PRESS: "button, a[href], input:not([type=hidden]), textarea, select, summary, [contenteditable=true], [role=button], [role=tab], [role=option], [role=menuitem], [role=checkbox], [role=switch], [role=slider], [role=separator][tabindex], [tabindex='0'], [draggable=true]",
  /** Every part that shows and can be pressed, but the mouse hits something else at its middle: what it is, and what lies there. One that is
      further down is brought into view first. */
  async hits() {
    const bad = [], seen = (e) => { if (!e.checkVisibility()) return false; /* in a fold that is shut */ for (let p = e; p; p = p.parentElement) { const s = getComputedStyle(p); if (s.visibility === "hidden" || +s.opacity < 0.05 || (p === e && s.pointerEvents === "none") || p.inert) return false; } return T.middle(e, true); };
    // A modal window covers the rest on purpose.
    const top = T.modal(), all = T.all(T.PRESS).filter((e) => (!top || top.contains(e)) && !e.closest("[aria-hidden=true]") && seen(e)), main = [...document.querySelectorAll("[data-half] > main, .stage > main")], was = main.map((m) => m.scrollTop);
    let n = 0;
    for (const e of all) {
      n++;
      let over = T.over(e);
      if (over) { e.scrollIntoView({ block: "center", inline: "center", behavior: "instant" }); await new Promise(requestAnimationFrame); await T.bare(); over = T.over(e); }
      if (over) bad.push({ what: T.who(e) + " < " + T.who(e.parentElement).replace(/ ".*/, ""), over });
    }
    main.forEach((m, i) => m.scrollTo(0, was[i]));
    return { n, bad };
  },
  problem() { return T.all(".problem,[role=alert]").map((e) => e.textContent.trim()).filter(Boolean).join(" | "); },
  text() { return (document.querySelector("main") || document.body).innerText; },
  outline() {
    const out = [];
    for (const e of T.all("button,a[href],input,textarea,select,[contenteditable=true],[role=checkbox],[role=button],[role=tab]")) {
      const t = e.tagName.toLowerCase() + (e.type && e.tagName === "INPUT" ? ":" + e.type : "") + (e.getAttribute("role") ? "[" + e.getAttribute("role") + "]" : "");
      out.push(t + " " + JSON.stringify(T.label(e).slice(0, 50)) + (e.className && typeof e.className === "string" ? " ." + e.className.split(" ")[0] : ""));
    }
    return out.join("\n");
  },
  // ---- Moves, picture by picture. A move is over before a check could look at it afterwards.
  /** What is seen of it, 0 to 1: its own opacity and that of all it stands in. */
  /** How much of a view is seen. Over a wallpaper each glass part of it fades by itself (look/veil.ts), and the view around them stays at 1. */
  seenAt(e) { const glass = ".card, .stat, .pane"; return document.documentElement.dataset.bg !== "pic" || e.matches(glass) || !e.querySelector(glass) || e.parentElement?.closest(".card, .stat, .pane, .float") ? T.solid(e) : Math.max(0, ...[...e.children].map((c) => T.seenAt(c))); },
  solid(e) { let o = 1; for (let p = e; p; p = p.parentElement) { const s = getComputedStyle(p); if (s.visibility === "hidden" || s.display === "none") return 0; o *= +s.opacity; } return o; },
  /** The longest time without a picture since this film began, in ms. */
  hole: 0,
  /** One film, begun when the page stands still. With a hole in it nobody sees how a thing moved: then it is taken again, twice at most. */
  async film(go) {
    for (let n = 1; ; n++) {
      await T.until(() => { if (T.folds()) throw new Error("a fold still runs"); const a = document.getAnimations().find((a) => a.playState === "running" && isFinite(a.effect?.getComputedTiming().endTime) && a.effect.target?.closest?.(".main .page")); if (a) throw new Error("the page does not come to rest: " + T.who(a.effect.target)); }, 3000).catch(() => {});
      T.hole = 0;
      try { return await go(); } catch (e) { if (n > 2 || T.hole < 60) throw new Error(e.message + (T.hole < 60 ? "" : " (a hole of " + T.hole + " ms in the film)")); await T.sleep(1200); }
    }
  },
  /** What look gives in each picture for this long, each with its time, once all that moves in that picture is worked out. */
  frames(look, ms) {
    const out = [], t0 = performance.now();
    return new Promise((done) => { const next = () => requestAnimationFrame(() => setTimeout(() => { const at = Math.round(performance.now() - t0); T.hole = Math.max(T.hole, at - (out.at(-1)?.at ?? at)); out.push({ at, ...look() }); if (at < ms) next(); else done(out); })); next(); });
  },
  /** Presses, and looks whether the old view and the new one at its place are both seen at over 15 %. Gives the pictures in which they are.
      The calendar's old view lies in a clear layer, with an empty card (turn.ts): what fades is in it.
      It fails when no view went at all: then it looked at nothing. */
  async both(press, ms = 1100) {
    const root = document.querySelector(".main .page"), was = new Set([root, ...root.querySelectorAll("*")]), said = (e) => { const t = e.textContent.trim(); return /[a-z].*[a-z]{4}/i.test(t) ? t.replace(/\d+/g, "#") : t; }, words = new Set([...was].map(said).filter(Boolean)); // the same words: it only moved, a number in it may be another one
    const on = (a, b) => { const w = Math.min(a.r, b.r) - Math.max(a.l, b.l), h = Math.min(a.b, b.b) - Math.max(a.t, b.t), size = (x) => (x.r - x.l) * (x.b - x.t); return w > 0 && h > 0 && w * h > Math.min(size(a), size(b)) / 3; };
    /** What stands side by side in one box is one view, when it is over 160 px high. */
    const views = (list) => {
      const by = new Map();
      for (const e of list) { const b = T.box(e), v = by.get(e.parentElement); if (b.width && b.height) by.set(e.parentElement, v ? { ...v, l: Math.min(v.l, b.left), t: Math.min(v.t, b.top), r: Math.max(v.r, b.right), b: Math.max(v.b, b.bottom), o: Math.max(v.o, T.seenAt(e)) } : { e, l: b.left, t: b.top, r: b.right, b: b.bottom, o: T.seenAt(e) }); }
      return [...by.values()].filter((v) => v.b - v.t > 160);
    };
    const seen = T.frames(() => {
      const old = views([...root.querySelectorAll("[data-gone]")].flatMap((e) => (e.matches("[data-still]") ? [...e.children].filter((x) => !x.matches(".turncard")) : e))), pale = old.every((v) => v.o <= 0.15), pairs = [];
      if (!pale) for (const n of views([...root.querySelectorAll("*")].filter((e) => !was.has(e) && was.has(e.parentElement) && !e.closest("[data-gone]") && !words.has(said(e))))) {
        const under = n.o > 0.15 && old.find((v) => v.o > 0.15 && on(v, n));
        if (under) pairs.push(T.who(under.e) + " " + under.o.toFixed(2) + " over " + T.who(n.e) + " " + n.o.toFixed(2));
      }
      return { old: old.length, pairs };
    }, ms);
    await press();
    const all = await seen;
    if (!all.some((f) => f.old)) throw new Error("no view went");
    return all.filter((f) => f.pairs.length).map((f) => f.at + " ms: " + f.pairs[0]);
  },
  sleep: (ms) => new Promise((r) => setTimeout(r, ms)),
  go(p) { const a = document.createElement("a"); a.href = p; document.body.append(a); a.click(); a.remove(); },
};`;
