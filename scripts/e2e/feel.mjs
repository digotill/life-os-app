// How the app feels: every page change in the real window (WebView2), timed from the press, with a library of the real size.
//   python scripts/e2e/big-data.py <data>                       once
//   python scripts/e2e/feel-launch.py <exe> <port> <data>       the app, on a desktop of its own: nothing shows
//   node scripts/e2e/feel.mjs <port> [what] [--runs 3] [--json f] [--only "journal > media"] [--why]
// what: "areas" every area to every other, "pages" every page from its neighbour, "first" every page once in a fresh window,
//       "cards" each card of each page: when its frame shows, when its data stands, and how far it jumped.
// Times are ms. start: press to the first new frame drawn. worst: the longest gap between drawn frames until the page stands.
// lost: frames missed in that time. over: gaps above 33 ms. done: press to the last change of the page.
import { AREAS as NAV, areaOf } from "../../src/lib/nav.ts";
import fs from "node:fs";
const a = process.argv.slice(2), opt = (n, d) => { const i = a.indexOf("--" + n); return i < 0 ? d : (a[i + 1]?.startsWith("--") ? "" : a[i + 1] ?? ""); };
const port = a[0], what = a[1]?.startsWith("--") || !a[1] ? "areas" : a[1], why = a.includes("--why"), only = opt("only"), runs = +opt("runs", why ? 1 : 3);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const page = (await (await fetch(`http://127.0.0.1:${port}/json`)).json()).find((t) => t.type === "page");
const ws = new WebSocket(page.webSocketDebuggerUrl); await new Promise((r, j) => { ws.onopen = r; ws.onerror = j; });
let id = 0, trace = [], traced; const wait = new Map(), errs = [];
ws.onmessage = (m) => {
  const d = JSON.parse(m.data);
  if (d.id) { wait.get(d.id)?.(d); wait.delete(d.id); return; }
  if (d.method === "Tracing.dataCollected") trace.push(...d.params.value);
  if (d.method === "Tracing.tracingComplete") traced?.();
  if (d.method === "Runtime.exceptionThrown") errs.push(d.params.exceptionDetails.exception?.description ?? d.params.exceptionDetails.text);
};
const call = (method, params = {}) => new Promise((r) => { const n = ++id; wait.set(n, r); ws.send(JSON.stringify({ id: n, method, params })); });
const ev = async (x) => { const r = await call("Runtime.evaluate", { expression: x, awaitPromise: true, returnByValue: true }); if (r.result?.exceptionDetails) throw new Error(r.result.exceptionDetails.exception?.description ?? "eval failed"); return r.result.result.value; };

// In the page before the app. A page change is over when nothing in .main changed for 250 ms and no move runs.
const PROBE = `
window.__m = {};
addEventListener("pointerdown", (e) => { __m = { down: performance.now(), change: 0, calls: [], cards: new Map(), watch: __m.want }; performance.mark("go"); }, true);
// The new page moves from here on (lib/motion.ts).
new MutationObserver(() => { if (document.documentElement.dataset.stands !== undefined) { __m.ready ??= performance.now(); performance.mark("ready"); } }).observe(document, { subtree: true, attributes: true, attributeFilter: ["data-stands"] });
const f = window.fetch;
window.fetch = function (u, ...r) {
  const cmd = /ipc\\.localhost\\/([^?]+)/.exec(String(u?.url ?? u))?.[1]; if (!cmd) return f.call(this, u, ...r);
  const c = [decodeURIComponent(cmd), performance.now(), 0]; __m.calls?.push(c);
  return f.call(this, u, ...r).finally(() => (c[2] = performance.now()));
};
document.addEventListener("DOMContentLoaded", () => {
  const seen = (list) => { for (const x of list) if ((x.target.nodeType === 1 ? x.target : x.target.parentElement)?.closest(".main")) { __m.change = performance.now(); return; } };
  new MutationObserver(seen).observe(document.body, { childList: true, subtree: true, characterData: true });
});
const CARD = ".main .card, .main section, .main .shelf, .main .stat, .main .banner";
const look = () => {
  if (__m.watch) for (const e of document.querySelectorAll(CARD)) {
    const r = e.getBoundingClientRect(); if (!r.width || r.top > innerHeight) continue;
    const now = performance.now(), words = e.textContent.replace(/\\s+/g, " ").length, pics = [...e.querySelectorAll("img")].filter((i) => i.complete && i.naturalWidth).length;
    const c = __m.cards.get(e);
    if (!c) __m.cards.set(e, { at: now, last: now, h0: r.height, h: r.height, top0: r.top, top: r.top, words, pics, pic: pics ? now : 0 });
    else { if (Math.abs(c.words - words) > 0) { c.last = now; c.words = words; } if (c.pics !== pics) { c.pics = pics; c.pic = now; } c.h = r.height; c.top = r.top; }
  }
  requestAnimationFrame(look);
};
requestAnimationFrame(look);
window.__over = () => !document.documentElement.dataset.vt && performance.now() - Math.max(__m.change, __m.down) > 250;`;

async function open() {
  await call("Runtime.enable"); await call("Page.enable");
  await call("Page.addScriptToEvaluateOnNewDocument", { source: PROBE });
  const day = new Date(), ymd = `${day.getFullYear()}-${String(day.getMonth() + 1).padStart(2, "0")}-${String(day.getDate()).padStart(2, "0")}`;
  await ev(`for (const [k, v] of Object.entries({ "start.seen": "1", "morning.seen": "${ymd}" })) localStorage.setItem(k, v); 0`);
  await restart();
}
/** The app as after a start and a while of rest: the code of every page is loaded, the pictures of the usual ones too. */
async function restart(rest = 12000) {
  await ev(`setTimeout(() => (location.href = "/"), 50); 0`);
  await sleep(rest);
  const state = await ev(`(async () => { const b = [...document.querySelectorAll(".controls button")].find((b) => /Maximise/.test(b.ariaLabel)); if (b) { b.click(); await new Promise((r) => setTimeout(r, 900)); } return innerWidth + "x" + innerHeight + " at " + devicePixelRatio + (matchMedia("(prefers-reduced-motion: reduce)").matches ? ", REDUCED MOTION" : "") + (document.hidden ? ", HIDDEN" : ""); })()`);
  if (!restart.said) console.log("window", (restart.said = state));
}

const tab = (sel) => ev(`(() => { const e = [...document.querySelectorAll(${JSON.stringify(sel)})].find((e) => e.offsetWidth); if (!e) return null; const r = e.getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`);
async function press(sel, rest = 120) {
  const at = await tab(sel);
  if (!at) throw new Error("no tab " + sel);
  await call("Input.dispatchMouseEvent", { type: "mouseMoved", ...at }); await sleep(rest); // the pointer comes in and presses
  await call("Input.dispatchMouseEvent", { type: "mousePressed", button: "left", clickCount: 1, ...at });
  await call("Input.dispatchMouseEvent", { type: "mouseReleased", button: "left", clickCount: 1, ...at });
}
async function settled(most = 6000) { const end = Date.now() + most; await sleep(200); while (!(await ev("__over()")) && Date.now() < end) await sleep(60); }

async function hop(name, sel) {
  await call("Input.dispatchMouseEvent", { type: "mouseMoved", x: 700, y: 700 });
  trace = [];
  await call("Tracing.start", { categories: "blink.user_timing,disabled-by-default-devtools.timeline.frame" + (why ? ",devtools.timeline,disabled-by-default-devtools.timeline,blink,cc,gpu,viz,toplevel" : ""), transferMode: "ReportEvents" });
  if (why) { await call("Profiler.enable"); await call("Profiler.setSamplingInterval", { interval: 200 }); await call("Profiler.start"); }
  const before = await ev("location.pathname");
  await press(sel);
  await settled();
  const done = new Promise((r) => (traced = r)); await call("Tracing.end"); await done;
  const profile = why ? (await call("Profiler.stop")).result.profile : undefined;
  const m = await ev("({ path: location.pathname, down: __m.down, ready: __m.ready, change: __m.change, calls: __m.calls })");
  if (m.path === before) throw new Error(`${name}: still at ${before}`);
  const go = trace.find((e) => e.name === "go")?.ts, ready = trace.find((e) => e.name === "ready")?.ts ?? go;
  const till = go + Math.max(m.change - m.down, (ready - go) / 1000 + 350) * 1000 + 60000;
  const draws = trace.filter((e) => e.name === "DrawFrame" && e.ts > go && e.ts < till).map((e) => (e.ts - go) / 1000).sort((x, y) => x - y);
  const first = draws.find((t) => t * 1000 >= ready - go) ?? NaN, gaps = draws.filter((t) => t >= first).map((t, i, v) => (i ? t - v[i - 1] : 0));
  if (why) explain(go, ready, till, m, profile, draws);
  return { path: m.path, start: first, worst: Math.max(0, ...gaps), lost: gaps.reduce((s, g) => s + Math.max(0, Math.round(g / FRAME) - 1), 0), over: gaps.filter((g) => g > 33.4).length, done: m.change - m.down, calls: m.calls.length };
}
const FRAME = 1000 / 120;

function explain(go, ready, till, m, p, draws) {
  const ms = (t) => Math.round((t - go) / 1000), threads = new Map(trace.filter((e) => e.name === "thread_name").map((e) => [`${e.pid}.${e.tid}`, e.args.name]));
  console.log(`\nmoves at ${ms(ready)}, last change ${Math.round(m.change - m.down)}`);
  console.log("frames drawn at:", draws.map(Math.round).join(" "));
  console.log("commands:", m.calls.map(([c, s, e]) => `${c} ${Math.round(s - m.down)}-${e ? Math.round(e - m.down) : "?"}`).join(" | "));
  const hit = trace.filter((e) => e.ph === "X" && e.dur > +opt("over", 7000) && e.ts + e.dur > go && e.ts < till && !/RunTask|ThreadController|SimpleWatcher|Receive|::Run\b|Blink\.|LocalFrameView|::update|::recalc|::layout|performLayout|WaitForSwap|SequenceManager/.test(e.name)).sort((x, y) => x.ts - y.ts);
  for (const e of hit.slice(0, +opt("lines", 60))) console.log(String(ms(e.ts)).padStart(6), "+" + String(Math.round(e.dur / 1000)).padStart(4), (threads.get(`${e.pid}.${e.tid}`) ?? "?").slice(0, 26).padEnd(26), e.name, e.args?.elementCount ?? e.args?.beginData?.partialLayout ?? e.args?.data?.functionName ?? e.args?.data?.type ?? "");
  const self = new Map(), by = new Map(p.nodes.map((n) => [n.id, n]));
  p.samples.forEach((s, i) => { const f = by.get(s).callFrame, k = `${f.functionName || "(anonymous)"} ${f.url.split("/").pop()}:${f.lineNumber + 1}:${f.columnNumber + 1}`; self.set(k, (self.get(k) ?? 0) + (p.timeDeltas[i] ?? 0) / 1000); });
  console.log("own time:", [...self].filter(([k]) => !k.startsWith("(idle)")).sort((x, y) => y[1] - x[1]).slice(0, 16).map(([k, v]) => `${Math.round(v)} ${k}`).join(" | "));
}

const AREAS = Object.fromEntries(NAV.map((a) => [a.id, a.id === "overview" ? `a[data-area="overview"]` : `a[data-area="${a.id}"]`])), SUBS = Object.fromEntries(NAV.map((a) => [a.id, a.subs.map((s) => s.href)]));
const inArea = (path, area) => areaOf(path)?.id === area;
await open();
const res = new Map(); // name -> list of results
const note = (name, r) => { if (!res.has(name)) res.set(name, []); res.get(name).push(r); };
const wanted = (n) => !only || only.split(",").some((o) => n.includes(o.trim()));
const med = (v) => { const s = v.filter(Number.isFinite).sort((x, y) => x - y); return s.length ? s[Math.floor(s.length / 2)] : NaN; };

if (what === "areas") {
  // One walk that takes every ordered pair of areas once: each step is one of the pairs still missing from where it stands.
  const keys = Object.keys(AREAS), walk = [];
  const left = new Map(keys.map((k) => [k, keys.filter((x) => x !== k)]));
  let at = "overview";
  while ([...left.values()].some((v) => v.length)) {
    const from = left.get(at), to = from.length ? from.reduce((b, x) => (left.get(x).length > left.get(b).length ? x : b)) : keys.find((k) => left.get(k).length && k !== at);
    if (from.length) from.splice(from.indexOf(to), 1);
    walk.push([at, to]); at = to;
  }
  for (const k of keys) if (k !== "overview") { await press(AREAS[k]); await settled(); } // every page has been open once
  await press(AREAS.overview); await settled();
  if (only) for (const o of only.split(",")) { const [f, t] = o.split(">").map((x) => x.trim()); for (let i = 0; i < runs; i++) { await press(AREAS[f]); await settled(); await sleep(300); note(`${f} > ${t}`, await hop(`${f} > ${t}`, AREAS[t])); } }
  else for (let i = 0; i < runs; i++) for (const [f, t] of walk) note(`${f} > ${t}`, await hop(`${f} > ${t}`, AREAS[t]));
} else if (what === "pages") {
  for (const [area, subs] of Object.entries(SUBS)) {
    const names = subs.map((s) => `${area}: ${s.split("/").pop()}`);
    if (!names.some(wanted)) continue;
    await press(AREAS[area]); await settled();
    for (const s of [...subs, subs[0]]) { await ev(`location.pathname`) !== s && (await press(`a[data-sub="${s}"]`), await settled()); }
    for (let i = 0; i < runs; i++) for (let k = 1; k <= subs.length; k++) { const s = subs[k % subs.length]; const n = `${area}: ${s.split("/").pop()}`; if (subs.length > 1) note(n, await hop(n, `a[data-sub="${s}"]`)); }
  }
} else if (what === "first") {
  for (let i = 0; i < runs; i++) {
    if (i) await restart();
    for (const [area, subs] of Object.entries(SUBS)) for (const s of subs) {
      const name = `${area}: ${s.split("/").pop()}`; if (!wanted(name)) continue;
      const here = await ev("location.pathname");
      if (here === s) continue;
      if (!inArea(here, area)) { await ev(`localStorage.setItem("nav.tabs", "{}")`); note(name, await hop(name, AREAS[area])); if ((await ev("location.pathname")) === s) continue; }
      note(name, await hop(name, `a[data-sub="${s}"]`));
    }
  }
} else if (what === "cards") {
  await ev("__m.want = true");
  const rows = [];
  for (const round of ["first", "later"]) for (const [area, subs] of Object.entries(SUBS)) for (const s of subs) {
    const name = s === "/" ? "overview" : `${area}: ${s.split("/").pop()}`; if (!wanted(name)) continue;
    await ev(`__m.want = false`); if ((await ev("location.pathname")) === s) { await press(s === "/" ? AREAS.plan : AREAS.overview); await settled(); }
    if (s !== "/" && !inArea(await ev("location.pathname"), area)) { await press(AREAS[area]); await settled(); if ((await ev("location.pathname")) === s) { await press(AREAS.overview); await settled(); await ev("__m.want = true"); await press(AREAS[area]); } else { await ev("__m.want = true"); await press(`a[data-sub="${s}"]`); } }
    else { await ev("__m.want = true"); await press(s === "/" ? AREAS.overview : `a[data-sub="${s}"]`); }
    await settled(); await sleep(400);
    const cards = await ev(`[...__m.cards].filter(([e]) => e.isConnected || true).map(([e, c]) => ({ name: (e.getAttribute("aria-label") || e.querySelector("h1,h2,h3,.eyebrow,.lab,b")?.textContent || e.className).trim().replace(/\\s+/g, " ").slice(0, 34), gone: !e.isConnected, frame: c.at - __m.down, data: c.last - __m.down, pics: c.pic ? c.pic - __m.down : 0, grew: c.h - c.h0, moved: c.top - c.top0 }))`);
    for (const c of cards) rows.push({ page: name, round, ...c });
  }
  console.log("page | visit | card | frame | data | pictures | grew px | moved px");
  for (const r of rows) console.log([r.page, r.round, r.name + (r.gone ? " (taken away)" : ""), ...[r.frame, r.data, r.pics, r.grew, r.moved].map(Math.round)].join(" | "));
  if (opt("json")) fs.writeFileSync(opt("json"), JSON.stringify(rows, null, 1));
}
if (res.size) {
  console.log(`median / worst of ${runs}`);
  console.log("page change".padEnd(30), "start".padStart(10), "worst".padStart(10), "lost".padStart(8), "over 33".padStart(8), "done".padStart(10));
  const both = (v) => `${Math.round(med(v))}/${Math.round(Math.max(...v))}`;
  for (const [n, v] of res) console.log(n.padEnd(30), ...["start", "worst", "lost", "over", "done"].map((k) => both(v.map((r) => r[k])).padStart(k === "lost" || k === "over" ? 8 : 10)));
  const all = [...res.values()].flat();
  console.log(`all: start ${Math.round(med(all.map((r) => r.start)))}, worst ${Math.round(med(all.map((r) => r.worst)))}, start over 50 ms ${all.filter((r) => r.start > 50).length} of ${all.length}, a frame over 33 ms ${all.filter((r) => r.over).length} of ${all.length}`);
  if (opt("json")) fs.writeFileSync(opt("json"), JSON.stringify([...res], null, 1));
}
ws.close();
if (errs.length) console.log("PAGE ERRORS:", errs.slice(0, 5).join("\n").slice(0, 1500));
