// Opens each page with enormous made-up data and fails over the limits: time blocked, elements, memory, errors, a page wider than its window.
// Usage: node scripts/e2e/limits.mjs <port of the page server> [--only /plan,/notes] [--share 0.1] [--odd] [--net fail|never|rubbish] [--phone] [--visits 4] [--hands 40] [--twice] [--full] [--shots folder]
// First `npx vite dev --port <port>` and one hidden browser (CDP_PORT, else 9500). About 15 s a page. The data comes from src/lib/dev/huge.ts.
// --share: a part of the data, for a small machine. --odd: strange names. --net: the internet fails. --phone: 390 x 844.
// --hands 40: 40 quick things of a hand on each page, by chance but the same each time: double presses, Escape at once, a drag out of the window,
// a window that changes its size, a key held down. Then nothing may lie over the page. Needs small data: --share 0 is set by itself.
// --twice: each line of a file that a hand can write stands there twice. --full: the 5 MB the page may keep are full.
// "blocked" is the longest time in which a press waits, without the time the made-up answers cost. It is of the page server, so the real app is quicker.
import fs from "node:fs";
import { AREAS, PAGES } from "../../src/lib/nav.ts";
const [port, ...rest] = process.argv.slice(2);
const opt = (k, no) => { const i = rest.indexOf(`--${k}`); return i < 0 ? no : rest[i + 1] ?? ""; }, on = (k) => rest.includes(`--${k}`);
if (!port) { console.error("Usage: node limits.mjs <port> [--only route]"); process.exit(2); }
/** What a page may cost at most. */
const LIMIT = { blocked: 1000, nodes: 8000, heap: 700, leak: 40 };
const acts = +opt("hands", "0"), share = +opt("share", acts ? "0" : "1"), many = (n) => String(Math.round(n * share)), visits = +opt("visits", "0"), shots = opt("shots", "");
const [w, h] = on("phone") ? [390, 844] : (opt("size", "1294x800")).split("x").map(Number);
const DATA = !share ? {} : { "mock.huge": String(share), "mock.photos": many(200_000), "mock.songs": many(20_000), "mock.bin": "many", "mock.apps": "many", "mock.chats": many(500), "mock.doubles": many(2000), "mock.tubes": "many", "mock.years": "pics" };
const all = [...new Set([...AREAS.flatMap((a) => a.subs.map((s) => s.href)), ...PAGES.map((p) => p.href.split("#")[0])])];
const only = opt("only", "").split(",").filter(Boolean), routes = only.length ? only : all;

/** What opens on a page and is long too: the names of the buttons on the way there. A "key:" is a key, "css:" a place in the page. */
const INSIDE = {
  "/": [["the bell", "Waiting for you"], ["Search", "key:k"]],
  "/plan": [["done tasks", "\\d+ done"]],
  "/notes": [["a note of 2 MB", "Open The very long note"]], "/notes/lists": [["a list of 5,000 lines", "Open Films to see"]],
  "/shopping": [["an album of 1,700 things", "Open album Clothes"]],
  "/people": [["a person", "Sam \\d+ "]],
  "/travel": [["the year ahead", "The year ahead"], ["all trips", "All \\d+ trips"]],
  "/wellbeing/meals": [["what is at home", "At home", "Change"], ["the usual shop", "Change the usual shop"], ["recipes", "Recipes"], ["choose a dinner", "Choose a dinner"]],
  "/wellbeing/self-care": [["all rooms", "All rooms"], ["ideas for a break", "A break\\?"]],
  "/fitness": [["past workouts", "Past workouts"], ["lifts", "^Lifts"]],
  "/journal": [["all days", "All days"]],
  "/learning": [["a course", "Client"]],
  "/pc/bin": [["one thing", "css:.main [data-key], .main li button"]],
};

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const ws = new WebSocket((await (await fetch(`http://127.0.0.1:${process.env.CDP_PORT ?? 9500}/json/version`)).json()).webSocketDebuggerUrl);
await new Promise((r, j) => { ws.onopen = r; ws.onerror = j; });
let id = 0; const wait = new Map(); let heard = () => {};
ws.onmessage = (m) => { const d = JSON.parse(m.data); if (d.id) { wait.get(d.id)?.(d); wait.delete(d.id); } else heard(d); };
const raw = (method, params, sessionId) => new Promise((r) => { wait.set(++id, r); ws.send(JSON.stringify({ id, method, params, sessionId })); });

/** One page in a browser of its own, so that a page that hangs takes no other with it. */
async function look(route, inside) {
  const { browserContextId } = (await raw("Target.createBrowserContext", {})).result;
  const { targetId } = (await raw("Target.createTarget", { url: "about:blank", browserContextId })).result;
  const { sessionId } = (await raw("Target.attachToTarget", { targetId, flatten: true })).result;
  const errors = [], bad = [], c = (m, p = {}) => raw(m, p, sessionId);
  const within = (p, ms, what) => Promise.race([p, sleep(ms).then(() => { throw new Error(`${what} takes over ${ms / 1000} s: the page hangs`); })]);
  const ev = async (expression, ms = 60_000) => { const r = (await within(c("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true }), ms, expression.slice(0, 40))).result; if (r?.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description ?? "eval"); return r?.result?.value; };
  let crashed = false;
  heard = (d) => {
    if (d.sessionId !== sessionId) return;
    if (d.method === "Inspector.targetCrashed") { crashed = true; errors.push("the page crashed"); }
    if (d.method === "Runtime.exceptionThrown") errors.push(d.params.exceptionDetails.exception?.description ?? d.params.exceptionDetails.text);
    if (d.method === "Runtime.consoleAPICalled" && d.params.type === "error") errors.push(d.params.args.map((x) => x.value ?? x.description ?? "").join(" "));
  };
  const row = { route: inside ? `  ${route}: ${inside[0]}` : route };
  try {
    for (const m of ["Page.enable", "Runtime.enable", "Inspector.enable"]) await c(m);
    await c("Emulation.setDeviceMetricsOverride", { width: w, height: h, deviceScaleFactor: 1, mobile: on("phone") });
    if (on("phone")) await c("Emulation.setTouchEmulationEnabled", { enabled: true });
    await c("Emulation.setFocusEmulationEnabled", { enabled: true });
    const seed = { scheme: "light", "start.seen": "1", "lifeos.setup": "done", prefs: JSON.stringify({ menu: "side", morning: false, background: "tint", ...(on("dark") && { theme: "dark" }) }), ...DATA, ...(on("odd") && { "mock.odd": "1" }), ...(on("twice") && { "mock.twice": "1" }), ...(opt("net", "") && { "mock.net": opt("net", "") }), ...JSON.parse(opt("ls", "{}")) };
    await c("Page.addScriptToEvaluateOnNewDocument", { source: `if (!sessionStorage.limits) { sessionStorage.limits = 1; for (const [k, v] of Object.entries(${JSON.stringify(seed)})) localStorage.setItem(k, v); }
      window.long = []; new PerformanceObserver((l) => { for (const e of l.getEntries()) long.push([e.startTime, e.startTime + e.duration]); }).observe({ type: "longtask", buffered: true });
      window.blocked = (from) => { let most = 0; for (const [a, b] of long) if (b > from) most = Math.max(most, b - a - (window.mockSpent ?? []).reduce((s, [x, y]) => s + Math.max(0, Math.min(b, y) - Math.max(a, x)), 0)); return Math.round(most); };` });
    const go = (r) => ev(`(async () => { const a = document.createElement("a"); a.href = ${JSON.stringify(r)}; a.textContent = "."; document.querySelector(".chrome").append(a); const was = location.pathname; a.click(); for (let i = 0; i < 100 && location.pathname === was; i++) await new Promise((r) => setTimeout(r, 30)); a.remove(); await new Promise((r) => setTimeout(r, 350)); })()`);
    // Usable: the page has words, no element comes or goes for 0.9 s (a page that always moves: after 6 s), and the page answers in time for half a second.
    // Without a graphics card a moving picture (Lyrics, Screensaver) costs 60 to 120 ms a frame for ever: after 12 s only that is left, and it counts as there.
    const ready = async (from) => { const began = Date.now(); let had = 0, still = began; for (const end = began + 60_000; ; await sleep(100)) { const n = await ev(`document.querySelectorAll("*").length`).catch(() => -1); if (n !== had) [had, still] = [n, Date.now()]; if ((Date.now() - still > 900 || Date.now() - began > 6000) && await ev(`!!document.querySelector(".main .page")?.innerText.trim() && ![...document.querySelectorAll(".main .page .skeleton, .main .page [aria-busy=true]")].some((e) => { const b = e.getBoundingClientRect(); return b.height && b.top < innerHeight && b.bottom > 0; }) && (performance.now() - (long.at(-1)?.[1] ?? 0) > 500 || (${Date.now() - began > 12_000} && long.slice(-20).every(([a, b]) => b - a < 250)))`).catch((e) => { if (/hangs/.test(e.message)) throw e; })) return Math.round(await ev(`Math.max(long.at(-1)?.[1] ?? 0, ${from}) - ${from}`)); if (Date.now() > end || crashed) throw new Error("the page is never ready"); } };
    const start = route === "/settings" ? "/settings/start" : "/settings";
    const load = async () => { await c("Page.navigate", { url: `http://127.0.0.1:${port}${start}` }); for (let i = 0; i < 300 && !(await ev(`!!document.querySelector(".main .page")?.innerText.trim()`).catch(() => false)); i++) await sleep(150); await sleep(1500); };
    // The first visit makes the page server build the page, so it does not count. The app keeps the pages it was on, so a new start comes before the one that does.
    await load();
    if (on("full")) await ev(`(() => { for (let s = "x".repeat(1 << 20), i = 0; s; i++) { try { localStorage.setItem("full" + i, s); } catch { /* full */ } if (localStorage.getItem("full" + i) === null) s = s.slice(0, s.length >> 1); } })()`);
    await go(route); await ready(0); await load();
    let t = await ev("performance.now()"); await go(route); row.ready = await ready(t); row.opened = await ev(`blocked(${t})`);
    /** A press of the real mouse on the first button with this name. */
    const press = async (name) => {
      if (name.startsWith("key:")) { for (const type of ["keyDown", "keyUp"]) await c("Input.dispatchKeyEvent", { type, key: name[4], code: `Key${name[4].toUpperCase()}`, windowsVirtualKeyCode: name.toUpperCase().charCodeAt(4), modifiers: 2 }); return; }
      const at = await ev(`(async () => { const q = ${JSON.stringify(name)}; const e = (q.startsWith("css:") ? [...document.querySelectorAll(q.slice(4))] : [...document.querySelectorAll("button, a, summary, [role=tab]")].filter((e) => new RegExp(q).test((e.getAttribute("aria-label") || e.innerText).trim().replace(/\\s+/g, " ")))).find((e) => e.checkVisibility() && !e.closest("[inert]")); if (!e) return; e.scrollIntoView({ block: "center", behavior: "instant" }); await new Promise((r) => setTimeout(r, 400)); const b = e.getBoundingClientRect(); return { x: b.x + Math.min(b.width / 2, 60), y: b.y + b.height / 2 }; })()`);
      if (!at) throw new Error(`no button "${name}"`);
      for (const type of ["mouseMoved", "mousePressed", "mouseReleased"]) await c("Input.dispatchMouseEvent", { type, ...at, button: type === "mouseMoved" ? "none" : "left", clickCount: 1 });
    };
    if (inside) for (const name of inside.slice(1)) { t = await ev("performance.now()"); await press(name); await sleep(350); row.ready = await ready(t); row.opened = await ev(`blocked(${t})`); }
    const nodes = () => ev(`document.querySelectorAll("*").length`);
    row.nodes = await nodes();
    if (shots) fs.writeFileSync(`${shots}/${route.replace(/\W+/g, "-").slice(1) || "overview"}${inside ? "-" + inside[0].replace(/\W+/g, "-") : ""}.png`, Buffer.from((await c("Page.captureScreenshot", { format: "png" })).result.data, "base64"));
    // To the end and back, with everything that scrolls and is big enough to be the page or a list in it.
    t = await ev("performance.now()");
    row.tall = await ev(`(async () => { let most = 0; const boxes = [document.scrollingElement, ...document.querySelectorAll("main, main *, [role=dialog], [role=dialog] *")].filter((e) => e.checkVisibility() && e.scrollHeight > e.clientHeight + 80 && (e === document.scrollingElement || /auto|scroll/.test(getComputedStyle(e).overflowY))).slice(0, 6);
      for (const e of boxes) { most = Math.max(most, e.scrollHeight); for (let i = 1; i <= 12; i++) { e.scrollTo({ top: e.scrollHeight * i / 12, behavior: "instant" }); await new Promise((r) => setTimeout(r, 80)); window.mostNodes = Math.max(window.mostNodes ?? 0, document.querySelectorAll("*").length); } }
      return most; })()`);
    row.scrolled = await ev(`blocked(${t})`); row.nodes = Math.max(row.nodes, await ev("window.mostNodes ?? 0"));
    if (shots) fs.writeFileSync(`${shots}/${route.replace(/\W+/g, "-").slice(1) || "overview"}${inside ? "-" + inside[0].replace(/\W+/g, "-") : ""}-end.png`, Buffer.from((await c("Page.captureScreenshot", { format: "png" })).result.data, "base64"));
    await ev(`for (const e of document.querySelectorAll(".main, .main *")) if (e.scrollTop) e.scrollTo({ top: 0, behavior: "instant" })`);
    // Words in its search field, a letter at a time.
    t = await ev("performance.now()");
    if (await ev(`(() => { const f = [...document.querySelectorAll(".main input")].find((e) => e.checkVisibility() && /search|find|filter|look for/i.test((e.placeholder ?? "") + (e.getAttribute("aria-label") ?? "") + e.type)); f?.focus(); return !!f; })()`)) {
      for (const k of "the 12") { await c("Input.insertText", { text: k }); await sleep(120); }
      await sleep(900); row.typed = await ev(`blocked(${t})`); row.nodes = Math.max(row.nodes, await nodes());
    }
    const seen = await ev(`({ words: document.querySelector(".main .page")?.innerText.trim().length ?? 0, wide: Math.max(document.scrollingElement.scrollWidth - innerWidth, (document.querySelector(".main .page")?.getBoundingClientRect().right ?? 0) - innerWidth), html: !!window.ranHtml || !!document.querySelector('img[src="x"]') })`);
    if (await ev("location.pathname") !== route && !(await ev("location.pathname")).startsWith(route.slice(0, 6))) bad.push("the page did not open");
    if (!seen.words) bad.push("the page is empty"); if (seen.wide > 2) bad.push(`${Math.round(seen.wide)} px wider than the window`); if (seen.html) bad.push("a name ran as HTML");
    const heap = async () => { await c("HeapProfiler.collectGarbage"); return Math.round((await c("Runtime.getHeapUsage")).result.usedSize / 1048576); };
    row.heap = await heap();
    if (visits) { const go2 = async () => { await go(start); await sleep(700); await go(route); await sleep(1200); }; await go2(); await go2(); const from = await heap(); for (let i = 0; i < visits; i++) await go2(); row.leak = (await heap()) - from; if (row.leak > LIMIT.leak) bad.push(`${row.leak} MB more after ${visits} visits`); }
    if (acts && !inside) { const over = await hands(c, ev, route); if (over) bad.push(over); }
    for (const k of ["opened", "scrolled", "typed"]) if (row[k] > LIMIT.blocked) bad.push(`blocked ${row[k]} ms (${k})`);
    if (row.nodes > LIMIT.nodes) bad.push(`${row.nodes} elements`); if (row.heap > LIMIT.heap) bad.push(`${row.heap} MB`);
  } catch (e) { bad.push(e.message.split("\n")[0]); }
  if (errors.length) bad.push(`${errors.length} errors: ${[...new Set(errors.map((e) => e.slice(0, 220)))].slice(0, 2).join(" | ")}`);
  await raw("Target.disposeBrowserContext", { browserContextId });
  return { ...row, bad };
}
/** Quick things of a hand, and what lies over the page after six times Escape. Pages it leads to count too. */
async function hands(c, ev, route) {
  let seed = 7; const rnd = () => (seed = (seed * 16807) % 2147483647) / 2147483647, pick = (l) => l[Math.floor(rnd() * l.length)], done = [];
  const mouse = (type, x, y, buttons = 0, clickCount = 1) => c("Input.dispatchMouseEvent", { type, x, y, button: type === "mouseMoved" && !buttons ? "none" : "left", buttons, clickCount });
  const key = async (k, code, held = 1) => { const name = k === " " ? "Space" : k; for (let i = 0; i < held; i++) await c("Input.dispatchKeyEvent", { type: "keyDown", key: k, code: name, windowsVirtualKeyCode: code, autoRepeat: i > 0, ...(k === "Enter" ? { text: "\r" } : k === " " ? { text: " " } : {}) }); await c("Input.dispatchKeyEvent", { type: "keyUp", key: k, code: name, windowsVirtualKeyCode: code }); };
  const press = async (s, n = 1) => { await mouse("mouseMoved", s.x, s.y); await mouse("mousePressed", s.x, s.y, 1, n); await mouse("mouseReleased", s.x, s.y, 0, n); };
  for (let i = 0; i < acts; i++) {
    const s = await ev(`(() => { const l = [...document.querySelectorAll("button, a, input, [role=button], [role=tab], [role=option], [role=menuitem], [data-key]")].filter((e) => { const b = e.getBoundingClientRect(); return b.width && b.top > 0 && b.bottom < innerHeight && b.left >= 0 && b.right <= innerWidth && e.checkVisibility() && !e.closest(".chrome"); }), e = l[Math.floor(${rnd()} * l.length)]; if (!e) return null; const b = e.getBoundingClientRect(); return { x: b.left + b.width / 2, y: b.top + b.height / 2, name: (e.getAttribute("aria-label") || e.innerText || "").replace(/\\s+/g, " ").slice(0, 28) }; })()`, 10_000).catch((e) => { throw new Error(`${e.message}, after ${done.slice(-4).join(", ")}`); });
    if (!s) { await key("Escape", 27); await sleep(250); continue; }
    const what = pick(["twice", "twice", "Escape", "drag", "size", "held", "press", "press"]); done.push(`${what} ${s.name}`);
    if (what === "twice") { await press(s, 1); await press(s, 2); }
    else if (what === "drag") { await mouse("mouseMoved", s.x, s.y); await mouse("mousePressed", s.x, s.y, 1); for (const k of [0.2, 0.5, 0.8, 1.1]) await mouse("mouseMoved", s.x + (w - s.x) * k, s.y + 40 * k, 1); await mouse("mouseMoved", -40, -40, 1); if (rnd() < 0.5) await key("Escape", 27); await mouse("mouseReleased", -40, -40); }
    else if (what === "held") { const [k, code] = pick([["ArrowDown", 40], ["ArrowRight", 39], ["Enter", 13], [" ", 32], ["Tab", 9]]); await key(k, code, 25); }
    else { await press(s); if (what === "Escape") { await sleep(rnd() * 200); await key("Escape", 27); } if (what === "size") for (const n of [900, 390, 1646, w]) { await sleep(60); await c("Emulation.setDeviceMetricsOverride", { width: n, height: h, deviceScaleFactor: 1, mobile: false }); } }
    await sleep(40 + rnd() * 260);
    if (i % 6 === 5) await ev(`if (location.pathname !== ${JSON.stringify(route)}) { const a = document.createElement("a"); a.href = ${JSON.stringify(route)}; document.querySelector(".chrome").append(a); a.click(); a.remove(); }`);
  }
  for (let i = 0; i < 6; i++) { await key("Escape", 27); await sleep(350); }
  await sleep(900);
  const over = await ev(`(() => { const page = [...document.querySelectorAll(".main .page")].find((e) => e.checkVisibility()); if (!page?.innerText.trim()) return ["the page is empty"]; const b = page.getBoundingClientRect(), out = [];
    for (const [x, y] of [[0.5, 0.5], [0.3, 0.3], [0.7, 0.6]]) { const e = document.elementFromPoint(b.left + b.width * x, innerHeight * y); if (!e?.closest("main")) out.push(e?.tagName + "." + e?.className); } return [...new Set(out)]; })()`);
  return over.length ? `over the page after ${done.slice(-5).join(", ")}: ${over.join(", ").slice(0, 120)}` : "";
}
let red = 0;
const jobs = routes.flatMap((r) => [[r], ...(on("odd") || acts || opt("net", "") ? [] : (INSIDE[r] ?? []).map((i) => [r, i]))]);
for (const [r, inside] of jobs) {
  const { bad, ...row } = await look(r, inside);
  if (bad.length) red++;
  console.log(bad.length ? "FAIL" : "ok  ", Object.entries(row).map(([k, v]) => (k === "route" ? String(v).padEnd(44) : `${k} ${v}`)).join("  "), bad.length ? `<- ${bad.join("; ")}` : "");
}
console.log(red ? `${red} of ${jobs.length} places are over a limit` : `all ${jobs.length} places are inside the limits`);
ws.close(); process.exit(red ? 1 : 0);
