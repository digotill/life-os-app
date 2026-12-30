// Times page changes in the hidden browser (scripts/dev/browser.sh) on a built app with a big library.
// Build and serve first: VITE_MOCK=1 npx vite build; node scripts/e2e/bench-serve.mjs 1511 build <pictures>
// Usage: node pages.mjs <port> [--runs 5] [--menu side] [--slow 4] [--only "plan > watch"] [--json out.json] [--why "watch > read"]
//        (--menu all: every name of the menu into each of its tabs, and out again, from Overview. A song plays, so Lyrics draws. --top 5: only the slowest.
//        --menu names: every name of the sidebar one after the other, there and back. --who: what each frame over 50 ms was made of. --why: what the browser spent that change on. --slow: the processor that many times slower. --menu side: the sidebar, any page to any page)
// first: press to the first drawn picture in which the old page fades and drifts. wait: press to the first one in which the new page moves. gap: the longest frame gap while the page moves.
// longest, over 16, over 50: every frame drawn from the press to 100 ms after the move, the wait too.
// late: pictures on screen not yet ready when the new page starts to show.
import fs from "node:fs";
const a = process.argv.slice(2), opt = (n, d) => { const i = a.indexOf("--" + n); return i < 0 ? d : a[i + 1]; };
const port = a[0], why = opt("why"), every = opt("menu") === "all", names = every || opt("menu") === "names", side = names || opt("menu") === "side", slow = +opt("slow", 1), only = opt("only", why), runs = why ? 1 : +opt("runs", 5), sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const ver = await (await fetch("http://127.0.0.1:9500/json/version")).json();
const ws = new WebSocket(ver.webSocketDebuggerUrl); await new Promise((r, j) => { ws.onopen = r; ws.onerror = j; });
let id = 0; const wait = new Map(), errs = []; let trace = [], traced;
ws.onmessage = (m) => {
  const d = JSON.parse(m.data);
  if (d.id) { wait.get(d.id)?.(d); wait.delete(d.id); return; }
  if (d.method === "Tracing.dataCollected") trace.push(...d.params.value);
  if (d.method === "Tracing.tracingComplete") traced?.();
  if (d.method === "Runtime.exceptionThrown") errs.push(d.params.exceptionDetails.exception?.description ?? d.params.exceptionDetails.text);
};
const call = (method, params = {}, sessionId) => new Promise((r) => { const n = ++id; wait.set(n, r); ws.send(JSON.stringify({ id: n, method, params, sessionId })); });

// Runs in the page before the app: times every page change, every frame and every long task.
const PROBE = `
window.__m = { ts: [], tasks: [], vt: [], slow: [] };
const loop = (t) => { __m.ts.push(t); requestAnimationFrame(loop); }; requestAnimationFrame(loop);
new PerformanceObserver((l) => { for (const e of l.getEntries()) __m.tasks.push([e.startTime, e.duration]); }).observe({ type: "longtask", buffered: true });
try { new PerformanceObserver((l) => __m.slow.push(...l.getEntries())).observe({ type: "long-animation-frame", buffered: true }); } catch { /* an old browser */ }
addEventListener("pointerdown", () => { __m.down = performance.now(); performance.mark("go"); }, true);
const late = () => {
  const main = document.querySelector(".main"); if (!main) return 0;
  const seen = (e) => { const r = e.getBoundingClientRect(); return r.width > 0 && r.bottom > 0 && r.top < innerHeight && r.right > 0 && r.left < innerWidth; };
  return [...main.querySelectorAll("img")].filter((i) => seen(i) && !(i.complete && i.naturalWidth)).length
    + [...main.querySelectorAll(".banner img.full:not(.in), .hero img.wide:not(.in)")].length;
};
// The page change marks <html>: data-vt while it runs, data-stands from the frame in which the new page moves (lib/motion.ts).
let r;
new MutationObserver(() => {
  const d = document.documentElement.dataset, now = performance.now();
  if (d.vt !== undefined && (!r || (r.ready && d.stands === undefined))) { __m.vt.push((r = { call: now })); performance.mark("leaves"); }
  if (r && d.stands !== undefined && !r.ready) { r.ready = now; r.late = late(); performance.mark("ready"); }
  if (r && d.vt === undefined) { r.fin = now; performance.mark("fin"); r = undefined; }
}).observe(document, { subtree: true, attributes: true, attributeFilter: ["data-vt", "data-stands"] });`;

// [name, selector of the tab, address it must reach]. Each follows the one before.
const sub = (p) => [`a[data-sub="${p}"]`, p], name = (id) => [`a[data-area="${id}"]`, "/"]; // a name opens the tab it was left on, so any address is right
const NAMES = ["calendar", "plan", "wellbeing", "money", "learning", "media", "games", "photos", "life", "music", "pc", "overview"];
// There and back: on the way back the last few pages are still alive (lib/shell/keep.svelte.ts), the first ones are built again.
let HOPS = names ? [...NAMES.map((id) => [id, ...name(id)]), ...NAMES.toReversed().slice(1).map((id) => [`${id} back`, ...name(id)])] : side ? [
  ["plan > watch", ...name("media")], ["watch > read", ...sub("/media/read")], ["read > plan", ...name("plan")], ["plan > read", ...name("media")],
  ["read > watch", ...sub("/media/watch")], ["watch > photos", ...name("photos")], ["photos > clips", ...sub("/photos/clips")], ["clips > journal", ...name("life")],
  ["journal > clips", ...name("photos")], ["clips > photos", ...sub("/photos")], ["photos > journal", ...name("life")], ["journal > plan", ...name("plan")], ["plan > notes", ...sub("/notes")], ["notes > lists", ...sub("/notes/lists")],
] : [
  ["watch > read", ...sub("/media/read")], ["read > games", ...name("games")], ["games > clips", ...name("photos")], ["clips > photos", ...sub("/photos")],
  ["photos > clips", ...sub("/photos/clips")], ["clips > games", ...name("games")], ["games > read", ...name("media")], ["read > watch", ...sub("/media/watch")],
  ["to plan", ...name("plan")], ["plan > focus", ...sub("/plan/focus")], ["focus > plan", ...sub("/plan")], ["plan > focus (2nd)", ...sub("/plan/focus")],
  ["focus > plan (2nd)", ...sub("/plan")], ["to travel", ...sub("/travel")], ["travel > clips", ...name("photos")],
];

/** The long pieces of work between the press and the end of the move, by thread. */
function explain(events, go, ready, till) {
  const threads = new Map(events.filter((e) => e.name === "thread_name").map((e) => [`${e.pid}.${e.tid}`, e.args.name]));
  const hit = events.filter((e) => e.ph === "X" && e.dur > +opt("over", 6000) && e.ts + e.dur > go && e.ts < till && !/RunTask|ThreadController|SimpleWatcher|Receive|::Run\b|Blink\.|LocalFrameView|::update|::recalc|::layout|performLayout/.test(e.name));
  hit.sort((x, y) => x.ts - y.ts);
  console.log(`new page starts to move ${Math.round((ready - go) / 1000)} ms after the press`);
  console.log("frames drawn at, ms:", events.filter((e) => e.name === "DrawFrame" && e.ts > go && e.ts < till).map((e) => Math.round((e.ts - go) / 1000)).sort((x, y) => x - y).join(" "));
  for (const e of hit.slice(0, 600)) console.log(String(Math.round((e.ts - go) / 1000)).padStart(5), "+" + String(Math.round(e.dur / 1000)).padStart(4), (threads.get(`${e.pid}.${e.tid}`) ?? "?").padEnd(28).slice(0, 28), e.name, e.args?.elementCount ?? e.args?.data?.url?.split("/").pop() ?? "");
}

/** The functions that took the most main-thread time of their own, idle left out. */
function scripts(p) {
  const self = new Map(), by = new Map(p.nodes.map((n) => [n.id, n]));
  p.samples.forEach((sample, i) => {
    const f = by.get(sample).callFrame, k = `${f.functionName || "(anonymous)"} ${f.url.split("/").pop()}:${f.lineNumber + 1}:${f.columnNumber + 1}`;
    self.set(k, (self.get(k) ?? 0) + (p.timeDeltas[i] ?? 0) / 1000);
  });
  // Who waits for the browser to lay the page out, or to paint: the app function above each native call that took long.
  const above = new Map(p.nodes.flatMap((n) => (n.children ?? []).map((c) => [c, n.id]))), whom = new Map();
  p.samples.forEach((sample, i) => {
    let n = by.get(sample); if (n.callFrame.url || n.callFrame.functionName.startsWith("(")) return;
    const native = n.callFrame.functionName, up = [];
    while (n && up.length < 3) { n = by.get(above.get(n.id)); if (n?.callFrame.url) up.push(`${n.callFrame.functionName || "?"}:${n.callFrame.url.split("/").pop()}:${n.callFrame.lineNumber + 1}`); }
    const k = `${native} < ${up.join(" < ")}`; whom.set(k, (whom.get(k) ?? 0) + (p.timeDeltas[i] ?? 0) / 1000);
  });
  console.log("native calls, ms:\n  " + [...whom].sort((x, y) => y[1] - x[1]).slice(0, 12).map(([k, v]) => `${Math.round(v)} ${k}`).join("\n  "));
  console.log("own time, ms:", [...self].filter(([k]) => !k.startsWith("(idle)")).sort((x, y) => y[1] - x[1]).slice(0, 14).map(([k, v]) => `${Math.round(v)} ${k}`).join(" | "));
}

const START = names ? "/" : side ? "/plan" : "/media/watch";
async function run() {
  const { browserContextId } = (await call("Target.createBrowserContext")).result;
  const { targetId } = (await call("Target.createTarget", { url: "about:blank", browserContextId })).result;
  const { sessionId } = (await call("Target.attachToTarget", { targetId, flatten: true })).result;
  const c = (m, p) => call(m, p, sessionId);
  const ev = async (x) => { const r = await c("Runtime.evaluate", { expression: x, awaitPromise: true, returnByValue: true }); if (r.result?.exceptionDetails) throw new Error(r.result.exceptionDetails.exception?.description ?? "eval failed"); return r.result?.result?.value; };
  try {
    await c("Runtime.enable"); await c("Page.enable");
    await c("Emulation.setDeviceMetricsOverride", { width: 1294, height: 860, deviceScaleFactor: 1.75, mobile: false });
    const last = JSON.stringify(side ? {} : { photos: "/photos/clips", plan: "/plan" });
    const ls = { "start.seen": "1", "mock.big": opt("photos", "1"), prefs: JSON.stringify({ glass: true, background: opt("bg", "tint"), glassKind: opt("kind", "frosted"), ...(side ? { menu: "side" } : {}) }), "nav.tabs": last };
    await c("Page.addScriptToEvaluateOnNewDocument", { source: `if (!sessionStorage.getItem("seeded")) { sessionStorage.setItem("seeded", "1"); ${Object.entries(ls).map(([k, v]) => `localStorage.setItem(${JSON.stringify(k)},${JSON.stringify(v)})`).join(";")} }\n${PROBE}` });
    await c("Page.navigate", { url: `http://127.0.0.1:${port}${START}` });
    // As in an app used before: every page has been open once, then the app starts again.
    await sleep(names ? 500 : 4000);
    for (const [name, sel] of names ? [] : HOPS) { await ev(`document.querySelector(${JSON.stringify(sel)})?.click(); 0`); await sleep(name.includes("photos") ? 1500 : 900); }
    await ev(`localStorage.setItem("nav.tabs", ${JSON.stringify(last)}); 0`);
    await c("Page.navigate", { url: `http://127.0.0.1:${port}${START}` });
    if (every) { // the tabs as the page has them: the press that builds one, away from it, and into it by its name
      await sleep(4000); HOPS = [];
      for (const id of await ev(`[...document.querySelectorAll("a[data-area]")].map((a) => a.dataset.area)`)) {
        if (id === "overview") continue;
        await ev(`document.querySelector('a[data-area="${id}"]').click(); 0`); await sleep(1500);
        const subs = await ev(`[...document.querySelectorAll("a[data-sub]")].map((a) => a.dataset.sub)`), away = name("overview");
        if (!subs.length) HOPS.push([id, ...name(id)], [`${id} > out`, ...away]);
        for (const p of subs) HOPS.push([null, ...name(id)], [`to ${p}`, ...sub(p)], [`${p} > out`, ...away], [`in to ${p}`, ...name(id)], [null, ...away]);
      }
      await c("Page.navigate", { url: `http://127.0.0.1:${port}${START}` });
    }
    await sleep(11000); // the warm up and the code of every page are done, as in an app that has been open a while
    if (slow > 1) await c("Emulation.setCPUThrottlingRate", { rate: slow });
    const outs = [];
    for (let i = 0; i < runs; i++) {
    const out = {}; outs.push(out);
    for (const [name, sel, to] of HOPS) {
      if (!name || (every && !(await ev(`!!document.querySelector(${JSON.stringify(sel)})`)))) { await ev(`document.querySelector(${JSON.stringify(sel)})?.click(); 0`); await sleep(1300); continue; }
      if (only && !only.split(",").some((o) => o.trim() === name)) { // stand where the next one starts
        if (names) { if (HOPS.findIndex(([n]) => only.split(",").includes(n)) > HOPS.findIndex(([n]) => n === name)) { await ev(`document.querySelector(${JSON.stringify(sel)})?.click(); 0`); await sleep(400 + 200 * slow); } }
        else if (side && HOPS.some(([n]) => only.includes(n) && n.startsWith(name.split(" > ")[1] + " >"))) { await ev(`document.querySelector(${JSON.stringify(sel)})?.click(); 0`); await sleep(400 + 400 * slow); }
        else if (!side) { await ev(`document.querySelector(${JSON.stringify(sel)})?.click(); 0`); await sleep(900); }
        continue;
      }
      const at = await ev(`(() => { const e = document.querySelector(${JSON.stringify(sel)}); if (!e) return null; e.scrollIntoView({ block: "nearest" }); const r = e.getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`);
      if (!at) throw new Error("no tab " + sel);
      await c("Input.dispatchMouseEvent", { type: "mouseMoved", ...at });
      await sleep(250); // a hand rests on a tab about this long before it presses
      trace = [];
      await c("Tracing.start", { categories: "blink.user_timing,disabled-by-default-devtools.timeline.frame" + (name === why ? ",devtools.timeline,disabled-by-default-devtools.timeline,blink,cc,gpu,toplevel" : ""), transferMode: "ReportEvents" });
      await ev(`__m.vt.length = 0; __m.down = 0; 0`);
      if (name === why) { await c("Profiler.enable"); await c("Profiler.start"); }
      await c("Input.dispatchMouseEvent", { type: "mousePressed", button: "left", clickCount: 1, ...at });
      await c("Input.dispatchMouseEvent", { type: "mouseReleased", button: "left", clickCount: 1, ...at });
      await sleep(900 + 200 * slow);
      for (let i = 0; i < 40 && !(await ev("!!__m.vt.at(-1)?.fin")); i++) await sleep(150); // a slow change is looked at to its end
      const done = new Promise((r) => (traced = r));
      await c("Tracing.end"); await done;
      if (name === why) scripts((await c("Profiler.stop")).result.profile);
      const m = await ev(`(() => {
        const v = __m.vt[__m.vt.length - 1], t0 = __m.down;
        if (!v || !v.ready) return { path: location.pathname };
        const end = (v.fin ?? v.ready + 700) + 200, ts = __m.ts.filter((t) => t >= v.ready && t <= end);
        let gap = 0; for (let i = 1; i < ts.length; i++) gap = Math.max(gap, ts[i] - ts[i - 1]);
        const task = Math.max(0, ...__m.tasks.filter(([s]) => s >= v.ready - 1 && s <= end).map(([, d]) => d));
        const who = __m.slow.filter((f) => f.startTime + f.duration > t0 && f.startTime < end).map((f) => ({ at: f.startTime - t0, ms: f.duration, move: f.startTime + f.duration > v.ready && f.startTime < (v.fin ?? end), layout: f.styleAndLayoutStart ? f.startTime + f.duration - f.styleAndLayoutStart : 0,
          by: f.scripts.map((s) => ({ ms: s.duration, forced: s.forcedStyleAndLayoutDuration, by: s.invoker.slice(0, 60) + " " + s.sourceFunctionName + " " + s.sourceURL.split("/").pop().split("?")[0] })) }));
        return { who, path: location.pathname, wait: v.ready - t0, move: v.fin - v.ready, gap, task, late: v.late };
      })()`);
      if (every && m.wait === undefined) continue; // its tab was open already
      if (!m.path.startsWith(to)) throw new Error(`${name}: at ${m.path}, not ${to}`);
      // Frames the browser really drew while the page moved.
      const mark = (n) => trace.find((e) => e.name === n)?.ts;
      const from = mark("ready"), till = mark("fin") ?? (from ?? 0) + 700000;
      const draws = [from, ...trace.filter((e) => e.name === "DrawFrame" && e.ts > from && e.ts < till).map((e) => e.ts).sort((x, y) => x - y)];
      let draw = 0; if (from) for (let i = 1; i < draws.length; i++) draw = Math.max(draw, (draws[i] - draws[i - 1]) / 1000);
      if (name === why) explain(trace, mark("go"), from, till);
      const go = mark("go"), end = till + 100000, all = [go, ...trace.filter((e) => e.name === "DrawFrame" && e.ts > go && e.ts <= end).map((e) => e.ts).sort((x, y) => x - y)].map((t, i, v) => (i ? (t - v[i - 1]) / 1000 : 0));
      out[name] = { ...m, draw, first: (Math.min(...trace.filter((e) => e.name === "DrawFrame" && e.ts > mark("leaves")).map((e) => e.ts)) - go) / 1000, longest: Math.max(...all), o16: all.filter((g) => g > 17.5).length, o50: all.filter((g) => g > 50).length };
      if (every) console.log(`run ${i + 1}, ${name}: longest ${Math.round(out[name].longest)}, task ${Math.round(m.task)}`); // a run that is stopped has said what it saw
    }
    }
    return outs;
  } finally {
    await call("Target.closeTarget", { targetId }); await call("Target.disposeBrowserContext", { browserContextId });
  }
}

const all = await run();
ws.close();
const nums = (name, k) => all.map((r) => Math.round(r[name]?.[k] ?? -1)).sort((x, y) => x - y);
const med = (v) => v[Math.floor(v.length / 2)], both = (v) => `${med(v)}/${v.at(-1)}`.padStart(9);
console.log(`median/worst of ${runs} runs, ms`);
console.log("page change".padEnd(22), "    first     wait      gap    drawn     task     move late  longest  over 16  over 50");
if (opt("top")) HOPS = HOPS.filter(([n]) => all[0][n]).sort((x, y) => med(nums(y[0], "longest")) - med(nums(x[0], "longest"))).slice(0, +opt("top"));
for (const [name] of HOPS) if (all[0][name]) console.log(name.padEnd(22), both(nums(name, "first")), both(nums(name, "wait")), both(nums(name, "gap")).slice(1), both(nums(name, "draw")).slice(1), both(nums(name, "task")).slice(1), both(nums(name, "move")).slice(1), String(med(nums(name, "late"))).padStart(4), ...["longest", "o16", "o50"].map((k) => both(nums(name, k)).slice(1)));
const say = (f) => `  ${Math.round(f.at)}+${Math.round(f.ms)}${f.move ? " while it moves" : ""}, layout ${Math.round(f.layout)}: ${f.by.sort((x, y) => y.ms - x.ms).slice(0, 4).map((x) => `${Math.round(x.ms)} (${Math.round(x.forced)}) ${x.by}`).join("; ")}`;
if (a.includes("--who")) for (const [name] of HOPS) if (all[0][name]?.who.length) console.log([name, ...all[0][name].who.map(say)].join("\n"));
if (opt("json")) fs.writeFileSync(opt("json"), JSON.stringify(all, null, 1));
if (errs.length) console.log("PAGE ERRORS:", errs.slice(0, 5).join("\n").slice(0, 1500));
