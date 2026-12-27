// What the mouse hits. Every button, link, field and handle of every page must be what lies at its own middle, and not under the strip
// that moves the window: a press by script works also when something lies over it, a hand does not (T.hits in cdp.mjs).
//   npx vite dev --port 1501, a browser with --remote-debugging-port=9500 --headless, then:
//   node scripts/e2e/hits.mjs 1501 [--menu side|top] [--size normal|small] [--only /money] [--edge 9500] [--halves one,left,right]
// Each page alone, then as the left and as the right one of two. It lists the page, the part and what lies over it.
//   node scripts/e2e/hits.mjs 1501 --windows [--name Film] [--at left,right,half,one,least] [--shots <folder>]
// Opens every window of windows.mjs instead: in the narrowest half at the left and at the right, in half of a middle window, and in the
// smallest window. No button of an open window may lie outside of its half or the window. `--list` prints one line for each.
import fs from "node:fs";
import { HELPERS } from "./cdp.mjs";
import { WINDOWS } from "./windows.mjs";
import { routesOf } from "../../src/lib/search-text.ts";
const a = process.argv.slice(2), opt = (n, d) => { const i = a.indexOf("--" + n); return i < 0 ? d : a[i + 1]; };
const port = a[0];
if (!/^\d+$/.test(port ?? "")) { console.log("Give the vite port first"); process.exit(2); }
const MENUS = opt("menu", "side,top").split(","), SIZES = { normal: [1646, 1029], small: [1130, 680] }, HALVES = opt("halves", "one,left,right").split(","); // small: the least of place.rs
const base = decodeURIComponent(new URL("../../src/routes", import.meta.url).pathname.replace(/^\/(?=\w:)/, ""));
const walk = (d) => fs.readdirSync(d, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? walk(d + "/" + e.name) : e.name === "+page.svelte" ? [d] : []));
const routes = opt("only") ? opt("only").split(",").map((r) => "/" + r.replace(/^.*Git\//, "").replace(/^\//, "")) : walk(base).map((d) => d.slice(base.length)).flatMap((r) => routesOf(`/src/routes${r}/+page.svelte`));

const v = await (await fetch(`http://127.0.0.1:${opt("edge", 9500)}/json/version`)).json();
const ws = new WebSocket(v.webSocketDebuggerUrl); await new Promise((r, j) => { ws.onopen = r; ws.onerror = j; });
let id = 0; const wait = new Map();
const hands = new Map(); // T.hand in a page asks for the real mouse
ws.onmessage = (m) => {
  const d = JSON.parse(m.data);
  if (d.method === "Runtime.bindingCalled" && d.params.name === "e2eMouse") { const c = hands.get(d.sessionId), { id: n, step } = JSON.parse(d.params.payload); void c?.("Input.dispatchMouseEvent", step).then(() => c("Runtime.evaluate", { expression: `{ const h = window.e2eHand, r = h?.done[${n}]; if (r) { delete h.done[${n}]; r(); } }` })); }
  wait.get(d.id)?.(d); wait.delete(d.id);
};
const call = (method, params = {}, sessionId) => new Promise((r) => { const n = ++id; wait.set(n, r); ws.send(JSON.stringify({ id: n, method, params, sessionId })); });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const bad = new Map(); // one fault on many screens is one line
let seen = 0, screens = 0;
async function tab(width, height, seed) {
  const { browserContextId } = (await call("Target.createBrowserContext")).result;
  const { targetId } = (await call("Target.createTarget", { url: "about:blank", browserContextId })).result;
  const { sessionId } = (await call("Target.attachToTarget", { targetId, flatten: true })).result;
  const c = (m, p) => call(m, p, sessionId);
  const ev = async (x) => { const r = (await c("Runtime.evaluate", { expression: x, awaitPromise: true, returnByValue: true })).result; if (r?.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description ?? "eval failed"); return r?.result?.value; };
  await c("Page.enable"); await c("Runtime.enable"); await c("Runtime.addBinding", { name: "e2eMouse" });
  hands.set(sessionId, c);
  await c("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false }); await c("Emulation.setFocusEmulationEnabled", { enabled: true });
  await c("Page.addScriptToEvaluateOnNewDocument", { source: Object.entries({ scheme: "light", "start.seen": "1", ...seed }).map(([k, x]) => `localStorage.setItem(${JSON.stringify(k)},${JSON.stringify(x)})`).join(";") });
  const show = async (wait, first, second) => {
    await c("Page.navigate", { url: `http://127.0.0.1:${port}${first}` });
    for (let i = 0; i < 60 && !(await ev(`!!document.querySelector(".main .page")?.innerText.trim()`).catch(() => false)); i++) await sleep(150);
    await sleep(wait); // the mock answers
    await ev(HELPERS); await ev("T.still()");
    if (!second) return true; // Ctrl and Enter on a name puts its page on the right
    const paired = await ev(`(async () => { const a = document.createElement("a"); a.href = ${JSON.stringify(second)}; a.dataset.sub = "e2e"; a.textContent = "."; document.querySelector(".chrome").append(a); a.focus();
      a.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", ctrlKey: true, bubbles: true, cancelable: true })); await T.sleep(60); a.remove(); await T.until(() => { if (document.querySelectorAll(".duo").length !== 2) throw 0; }, 3000).catch(() => {}); return document.querySelectorAll(".duo").length === 2; })()`);
    if (paired) { await sleep(wait); await ev("T.still()"); }
    return paired;
  };
  return { c, ev, show, end: () => { hands.delete(sessionId); return call("Target.disposeBrowserContext", { browserContextId }); } };
}
async function run(menu, size, list) {
  const { ev, show, end } = await tab(...SIZES[size], { prefs: JSON.stringify({ menu, morning: false }) });
  for (const { route, half } of list) {
    try {
      const other = route.startsWith("/money") ? "/notes" : "/money", [first, second] = half === "right" ? [other, route] : [route, other];
      if (!(await show(600, ...(half === "one" ? [route] : [first, second])))) { add(`${route} ${half} ${menu} ${size}`, "two pages", "they did not open"); continue; }
      let r = await ev("T.hits()");
      if (!r.n || r.bad.length) { await sleep(900); await ev("T.still()"); r = await ev("T.hits()"); } // a card that just came: only what stays is a fault
      seen += r.n; screens++;
      if (!r.n) add(`${route} ${half} ${menu} ${size}`, "the page", "nothing to press on it");
      for (const b of r.bad) add(`${route} ${half} ${menu} ${size}`, b.what, b.over);
    } catch (e) { add(`${route} ${half} ${menu} ${size}`, "the check", String(e.message).slice(0, 200)); }
  }
  await end();
}

// ---- The windows
const AT = { left: [1130, 680, 0.35], right: [1130, 680, 0.65], half: [1333, 833, 0.5], one: [1130, 680], least: [1130, 680] }; // least: a large view, open while its window is made 700 x 500
/** In the page: the hand, in the page of the window only. */
const PAGE = (side) => `window.P = { here: ${side === "one" ? "document.body" : `[...document.querySelectorAll(".duo")].sort((a, b) => T.box(a).left - T.box(b).left)[${side === "left" ? 0 : 1}]`},
  all: (sel) => T.all(sel).filter((e) => P.here.contains(e)), one: (sel) => { const e = P.all(sel).at(-1); if (!e) throw new Error("no " + sel); return e; },
  find(sel, text, n = 0) { const top = P.all("[aria-modal=true]").filter((e) => !e.closest("[inert]")).at(-1); for (const at of [top, P.here]) if (at) { const hits = P.all(sel).filter((e) => at.contains(e) && !e.closest(".chrome") && (text instanceof RegExp ? text.test(T.label(e)) : T.label(e) === text)); if (hits[n]) return hits[n]; } throw new Error("not found: " + sel + " " + text); },
  // Between the first picture of an entrance and its move lies one frame in which nothing runs, and the window is still as small as its button.
  still: async () => { for (let i = 0; i < 2; i++) { await T.still(); await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))); } await T.still(); },
  btn: async (text, n) => { const get = () => P.find("button,[role=button],a,[role=tab],[role=menuitem],[role=option],summary", text, n); await T.until(get, 5000); await P.still(); /* a press on what still comes is lost */ return T.click(await T.until(get, 5000)); },
  right: async (e) => { e.scrollIntoView({ block: "center", behavior: "instant" }); await T.sleep(60); const m = T.middle(e); await T.move(m.x, m.y); await T.hand("mousePressed", { button: "right", buttons: 2, clickCount: 1 }); await T.hand("mouseReleased", { button: "right", buttons: 0, clickCount: 1 }); },
  fill: (text, v) => { const e = P.find("input,textarea", text); e.focus(); return T.fill(e, null, v); } }`;
/** What is wrong with an open window: a button that is cut or cannot be hit, a part wider than its place, and for a large view what still shows beside it. */
const LOOK = (sel, { whole, frame, flows, loose }) => `(async () => {
  const get = () => { const e = (${frame || loose} ? T.all(${JSON.stringify(sel)}) : P.all(${JSON.stringify(sel)})).at(-1); if (!e) throw new Error("it did not open"); return e; };
  await T.until(get, 4000); await P.still(); const w = get(), bad = [], win = { left: 0, top: 0, right: document.documentElement.clientWidth, bottom: document.documentElement.clientHeight };
  const room = ${whole || frame} || P.here === document.body ? win : T.box(P.here), out = (b) => b.left < room.left - 1 || b.right > room.right + 1 || b.top < room.top - 1 || b.bottom > room.bottom + 1, at = (b) => [b.left, b.top, b.right, b.bottom].map(Math.round).join(" ");
  if (${whole}) { const b = T.box(w); if (b.left > 0.5 || b.top > 0.5 || b.right < win.right - 0.5 || b.bottom < win.bottom - 0.5) bad.push(["the window", "it does not cover all: " + at(b)]);
    for (const [x, y] of [[2, 2], [win.right - 3, 2], [2, win.bottom - 3], [win.right - 3, win.bottom - 3], [win.right / 2, 2], [win.right / 2, win.bottom - 3]]) { const e = document.elementFromPoint(x, y); if (!w.contains(e)) bad.push(["the window", "at " + Math.round(x) + " " + Math.round(y) + " lies " + T.who(e)]); } }
  else if (${flows} ? T.box(w).left < room.left - 1 || T.box(w).right > room.right + 1 : out(T.box(w))) bad.push(["the window", "it stands out: " + at(T.box(w)) + " in " + at(room)]);
  const ground = (e) => { const a = T.box(e), b = T.box(w); return e.tabIndex < 0 && a.width >= b.width - 1 && a.height >= b.height - 1; }; // what lies behind all of it and closes it
  // The page under an open window gives no answer to the mouse (inert), also where a part of it is drawn over the window. So it answers for a moment.
  const mute = [...document.querySelectorAll("[inert]")], b = T.box(w), through = new Set(), round = parseFloat(getComputedStyle(w).borderTopLeftRadius) || 0; for (const e of mute) e.inert = false;
  for (let i = 1; i < 40; i++) for (let j = 1; j < 26; j++) { const x = b.left + ((b.right - b.left) * i) / 40, y = b.top + ((b.bottom - b.top) * j) / 26, dx = round - Math.min(x - b.left, b.right - x), dy = round - Math.min(y - b.top, b.bottom - y); if (dx > 0 && dy > 0 && Math.hypot(dx, dy) > round - 1) continue; /* beside its round corner */ const e = document.elementFromPoint(x, y); if (e && !w.contains(e) && e.closest("main, .chrome")) through.add(T.who(e)); }
  for (const e of mute) e.inert = true; if (through.size) bad.push(["the window", "the page shows through: " + [...through].slice(0, 3).join(", ")]);
  let n = 0;
  for (const e of [w, ...w.querySelectorAll("*")]) if (/auto|scroll/.test(getComputedStyle(e).overflowX) && e.scrollWidth > e.clientWidth + 1 && !e.closest("[data-sideways]")) bad.push([T.who(e), "scrolls sideways, " + e.scrollWidth + " in " + e.clientWidth]);
  for (const e of [w, ...w.querySelectorAll("*")].filter((e) => e.matches(T.PRESS) && T.vis(e) && e.checkVisibility() && !e.closest("[aria-hidden=true]") && getComputedStyle(e).pointerEvents !== "none" && !(e.offsetWidth < 3 && e.offsetHeight < 3) && !ground(e))) {
    n++; let b = T.box(e), over = T.over(e);
    if (over || out(b)) { e.scrollIntoView({ block: "center", inline: "center", behavior: "instant" }); await new Promise(requestAnimationFrame); await T.bare(); b = T.box(e); over = T.over(e); }
    if (b.left < room.left - 1 || b.right > room.right + 1 || (b.bottom - b.top < 200 && out(b))) bad.push([T.who(e), "outside: " + at(b) + " in " + at(room)]); else if (over) bad.push([T.who(e), over]);
  }
  return { n, bad, is: at(T.box(w)), room: at(room) };
})()`;
const lines = [];
async function openAll(list) {
  for (const one of list) {
    const { at, again, w: [name, , page, open, sel, { whole = false, frame = false, flows = false, loose = false, ls = {}, prefs = {}, other = "/journal/reset" } = {}] } = one;
    const [width, height, cut] = AT[at], side = cut === undefined ? "one" : at === "left" ? "left" : "right";
    const t = await tab(width, height, { prefs: JSON.stringify({ menu: "side", morning: false, ...prefs }), ...(cut ? { "split.cut": String(cut) } : {}), ...ls }), where = `${name}, ${at}`;
    try {
      const rest = page === other ? "/plan/focus" : other;
      if (!(await t.show(400, ...(side === "one" ? [page] : side === "left" ? [page, rest] : [rest, page])))) throw new Error("two pages did not open");
      await t.ev(PAGE(side)); await t.ev(`(async () => { ${open} })()`);
      if (at === "least") { await t.ev(`T.until(() => P.one(${JSON.stringify(sel)}))`); await t.c("Emulation.setDeviceMetricsOverride", { width: 700, height: 500, deviceScaleFactor: 1, mobile: false }); await sleep(300); }
      let r = await t.ev(LOOK(sel, { whole, frame, flows, loose }));
      if (r.bad.length) { await sleep(700); r = await t.ev(LOOK(sel, { whole, frame, flows, loose })); }
      seen += r.n; screens++;
      lines.push(`${r.bad.length ? "CUT " : "fits"} ${where}: ${r.n} buttons, ${r.is} in ${r.room}`);
      for (const [what, over] of r.bad) add(where, `${name}: ${what}`, over);
    } catch (e) { if (!again) { await t.end(); list.push({ ...one, again: true }); continue; } // it did not open: once more, in a new window. One that is cut is never asked twice
      add(where, `${name}: the check`, String(e.message).slice(0, 220)); lines.push(`???? ${where}: ${String(e.message).slice(0, 160)}`); }
    if (opt("shots")) { const p = await t.c("Page.captureScreenshot", { format: "png" }); fs.writeFileSync(`${opt("shots")}/${where.replace(/[^\w]+/g, "-")}.png`, Buffer.from(p.result.data, "base64")); }
    await t.end();
  }
}
function add(where, what, over) { const k = `${what}\n      under ${over}`; bad.set(k, [...(bad.get(k) ?? []), where]); }
if (a.includes("--windows")) {
  const names = opt("name")?.split(","), todo = Object.keys(AT).filter((k) => (opt("at") ?? "left,right,half,one,least").split(",").includes(k)).flatMap((at) => WINDOWS.filter(([n, , , , , o]) => (!names || names.includes(n)) && (at !== "least" || o?.whole) && !(o?.wide && /left|right/.test(at))).map((w) => ({ at, w })));
  await Promise.all(Array.from({ length: 8 }, async () => { for (let w; (w = todo.shift()); ) await openAll([w]); }));
  if (a.includes("--list")) console.log(lines.sort((x, y) => x.slice(5).localeCompare(y.slice(5))).join("\n"));
} else {
  const jobs = MENUS.flatMap((menu) => opt("size", "normal,small").split(",").flatMap((size) => HALVES.map((half) => [menu, size, routes.map((route) => ({ route, half }))])));
  const parts = jobs.flatMap(([m, s, l]) => (l.length > 12 ? [0, 1, 2].map((i) => [m, s, l.filter((_, n) => n % 3 === i)]) : [[m, s, l]]));
  await Promise.all(Array.from({ length: 4 }, async () => { for (let p; (p = parts.shift()); ) await run(...p); }));
}
console.log(`${bad.size} faults, ${seen} parts on ${screens} screens`);
for (const [what, where] of bad) console.log(`  ${what}\n      on ${where.slice(0, 4).join(", ")}${where.length > 4 ? ` and ${where.length - 4} more` : ""}`);
ws.close();
process.exitCode = bad.size ? 1 : 0;
