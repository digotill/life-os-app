// How the page moves in a page change, frame by frame, in every menu mode, in the hidden browser.
// Usage: node scripts/e2e/moves.mjs <port> [--mode top,side,phone] [--only "/media/read > /media/watch"] [--ls '{"glass":true}'] [--dark] [--w 1294 --h 800]
//        (<port>: vite dev, or scripts/e2e/bench-serve.mjs with a VITE_MOCK=1 build)
// FAIL when the page that leaves is still there after 80 ms and one frame, when the new one gets paler on its way in, when it does not
// stand still at the end, or when anything of the change is left. A press halfway must go on from where the page is.
const a = process.argv.slice(2), opt = (n, d) => { const i = a.indexOf("--" + n); return i < 0 ? d : a[i + 1]; };
const port = a[0], sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const ws = new WebSocket((await (await fetch("http://127.0.0.1:9500/json/version")).json()).webSocketDebuggerUrl);
await new Promise((r, j) => { ws.onopen = r; ws.onerror = j; });
let id = 0; const wait = new Map(), errs = [];
ws.onmessage = (m) => {
  const d = JSON.parse(m.data);
  if (d.id) { wait.get(d.id)?.(d); wait.delete(d.id); }
  if (d.method === "Runtime.exceptionThrown") errs.push(d.params.exceptionDetails.exception?.description ?? d.params.exceptionDetails.text);
};
const call = (method, params = {}, sessionId) => new Promise((r) => { const n = ++id; wait.set(n, r); ws.send(JSON.stringify({ id: n, method, params, sessionId })); });
async function tab(context) {
  const { targetId } = (await call("Target.createTarget", { url: "about:blank", browserContextId: context })).result;
  const { sessionId } = (await call("Target.attachToTarget", { targetId, flatten: true })).result;
  const c = (m, p) => call(m, p, sessionId);
  const ev = async (x) => { const r = await c("Runtime.evaluate", { expression: x, awaitPromise: true, returnByValue: true }); if (r.result?.exceptionDetails) throw new Error(r.result.exceptionDetails.exception?.description ?? "eval failed"); return r.result?.result?.value; };
  return { c, ev, close: () => call("Target.closeTarget", { targetId }) };
}

// In the page before the app: what the page looks like in each frame, from the press until the change is over.
const PROBE = `
window.__f = [];
addEventListener("DOMContentLoaded", () => {
  const loop = () => { const e = document.querySelector(".stage"), d = document.documentElement.dataset; if (e && __on) { const c = getComputedStyle(e); __f.push({ t: performance.now(), o: +c.opacity, m: c.transform, k: c.clipPath, vt: d.vt, in: d.stands !== undefined, at: location.pathname }); } requestAnimationFrame(loop); };
  window.__on = false; requestAnimationFrame(loop);
});
window.__left = () => { const s = document.querySelector(".stage"), d = document.documentElement.dataset; return [d.vt, d.stands, d.grow, s.getAttribute("style"), s.getAnimations().length || "", [...s.parentElement.children].filter((e) => !e.matches(".growplate, .stage")).length || "", getComputedStyle(document.querySelector(".growplate")).display === "none" ? "" : "plate"].filter(Boolean).join(" "); };
window.__over = async () => { for (let i = 0; i < 200 && document.documentElement.dataset.vt !== undefined; i++) await new Promise((r) => setTimeout(r, 25)); await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))); };`;

// [from, to, how]. how: a press on the tab, or history back.
const HOPS = [
  ["/media/read", "/media/watch"], ["/media/watch", "/media/read"],
  ["/plan", "/plan/focus"], ["/plan/focus", "/plan"],
  ["/fitness", "/wellbeing/meals"], ["/wellbeing/meals", "/fitness"], ["/wellbeing/cleaning", "/money"], ["/money", "/wellbeing/cleaning"],
  ["/plan/travel", "/learning"], ["/learning", "/plan/travel"], ["/journal", "/notes"], ["/notes", "/journal"],
  ["/pc/apps", "/pc/activity"], ["/pc/activity", "/pc/apps"], ["/pc/activity", "/pc/storage"], ["/pc/storage", "/pc/activity"], ["/photos", "/photos/clips"], ["/photos/clips", "/photos"], ["/journal", "/media/watch"], ["/media/watch", "/journal"],
  ["/calendar/week", "/"], ["/", "/calendar/week"], ["/plan", "/settings"], ["/settings", "/settings/wallpapers"], ["/", "/updates"], ["/updates", "/plan"], ["/media/games", "/media/read", "back"],
];
const SIZES = { top: [1294, 800], side: [1294, 800], phone: [390, 844] };
const only = opt("only"); let bad = 0;
const say = (name, wrong, more = "") => { if (wrong.length) bad++; console.log(`${wrong.length ? "FAIL" : "ok  "} ${name}${more}${wrong.length ? " · " + wrong.join("; ") : ""}`); };

for (const mode of opt("mode", "top,side,phone").split(",")) {
  const phone = mode === "phone", [w, h] = [+opt("w", SIZES[mode][0]), +opt("h", SIZES[mode][1])];
  const { browserContextId } = (await call("Target.createBrowserContext")).result, p = await tab(browserContextId);
  await p.c("Runtime.enable"); await p.c("Page.enable");
  await p.c("Emulation.setDeviceMetricsOverride", { width: w, height: h, deviceScaleFactor: 1, mobile: phone });
  if (phone) {
    await p.c("Emulation.setTouchEmulationEnabled", { enabled: true, maxTouchPoints: 5 });
    await p.c("Emulation.setUserAgentOverride", { userAgent: "Mozilla/5.0 (Linux; Android 10; K) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Mobile Safari/537.36" });
  }
  const d = new Date(), ymd = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
  const seed = { "start.seen": "1", "morning.seen": ymd, scheme: a.includes("--dark") ? "dark" : "light", prefs: JSON.stringify({ menu: mode === "side" ? "side" : "top", ...JSON.parse(opt("ls", "{}")) }) };
  await p.c("Page.addScriptToEvaluateOnNewDocument", { source: `if (!sessionStorage.getItem("seeded")) { sessionStorage.setItem("seeded", "1"); ${Object.entries(seed).map(([k, v]) => `localStorage.setItem(${JSON.stringify(k)},${JSON.stringify(v)})`).join(";")} }\n${PROBE}` });
  await p.c("Page.navigate", { url: `http://127.0.0.1:${port}/` });
  await sleep(6000);
  const go = (to) => p.ev(`(() => { const a = document.createElement("a"); a.href = ${JSON.stringify(to)}; document.body.append(a); a.click(); a.remove(); })()`);
  const over = () => p.ev("__over()");
  /** The tab that shows for a page, or the area's. */
  const spot = (to) => p.ev(`(() => { const to = ${JSON.stringify(to)}, area = to.split("/")[1]; const q = to === "/" ? ['a[data-area="overview"]'] : ['a[data-sub="' + to + '"], .tools a[href="' + to + '"]', 'a[data-area="' + area + '"]']; const e = q.flatMap((q) => [...document.querySelectorAll(q)]).find((e) => e.offsetWidth && e.getBoundingClientRect().left >= 0 && e.getBoundingClientRect().right <= innerWidth); if (!e) return null; e.scrollIntoView({ block: "nearest" }); const r = e.getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`);
  console.log(`\n${mode}, ${w} x ${h}`);

  for (const [from, to, how] of HOPS) {
    const name = `${from} > ${to}${how ? " " + how : ""}`;
    if (only && !only.split(",").some((o) => o.trim() === name)) continue;
    if (how === "back") { await go(to); await sleep(700); await over(); }
    if ((await p.ev("location.pathname")) !== from) { await go(from); await sleep(700); await over(); }
    await p.c("Input.dispatchMouseEvent", { type: "mouseMoved", x: w / 2, y: h - 5 });
    await sleep(500);
    await p.ev("__f.length = 0; __on = true; 0");
    const at = how || phone ? null : await spot(to);
    if (how === "back") await p.ev("history.back()");
    else if (at) for (const type of ["mousePressed", "mouseReleased"]) await p.c("Input.dispatchMouseEvent", { type, button: "left", clickCount: 1, ...at });
    else await go(to);
    await sleep(300); await over();
    const f = await p.ev("__on = false; __f"), left = await p.ev("__left()"), here = await p.ev("location.pathname"), wrong = [];
    if (here !== to) { console.log(`skip ${name}: its tab goes to ${here}`); continue; }
    const out = f.filter((x) => x.vt && !x.in), come = f.filter((x) => x.vt && x.in), fx = come.at(-1)?.vt;
    if (!come.length) { say(name, ["no page change ran"]); continue; }
    const seen = out.filter((x) => x.o > (fx === "still" ? 0.45 : 0.05)).at(-1), first = out[0];
    if (seen && seen.t - first.t > 80 + 40) wrong.push(`the old page is there after ${Math.round(seen.t - first.t)} ms`);
    for (let i = 1; i < come.length; i++) if (come[i].o < come[i - 1].o - 0.001) { wrong.push("the new page gets paler on its way in"); break; }
    if (f.at(-1).o !== 1 || f.at(-1).m !== "none" || f.at(-1).k !== "none") wrong.push(`it does not stand: ${JSON.stringify(f.at(-1))}`);
    if (left) wrong.push(`left behind: ${left}`);
    say(name, wrong, ` · ${fx} · the new page moves ${Math.round(come[0].t - first.t)} ms after the old one began to leave, all over at ${Math.round(come.at(-1).t - first.t)} ms`);
  }
  // A press in the middle of a change: the page on its way in leaves from the place and the look it has.
  if (!only || only.includes("middle")) {
    await go("/media/read"); await sleep(1500); await over();
    await p.ev("__f.length = 0; __on = true; 0");
    await go("/plan"); await p.ev(`(async () => { while (!(document.documentElement.dataset.stands !== undefined && +getComputedStyle(document.querySelector(".stage")).opacity > 0.3)) await new Promise(requestAnimationFrame); })()`);
    await go("/media/games"); await sleep(300); await over();
    const f = await p.ev("__on = false; __f"), left = await p.ev("__left()"), here = await p.ev("location.pathname"), i = f.findIndex((x, i) => i && f[i - 1].in && !x.in), wrong = [];
    if (i < 0) wrong.push("the second press did not change the page");
    else if (f[i].o > f[i - 1].o + 0.15 || f[i].m === "none") wrong.push(`it jumped from ${JSON.stringify(f[i - 1])} to ${JSON.stringify(f[i])}`);
    if (here !== "/media/games" || left) wrong.push(`at ${here}, left behind: ${left}`);
    say(`press in the middle, ${mode}`, wrong, i > 0 ? `: it left at opacity ${f[i - 1].o.toFixed(2)}` : "");
  }
  await p.close(); await call("Target.disposeBrowserContext", { browserContextId });
}
ws.close();
if (errs.length) { console.log("PAGE ERRORS:\n" + errs.slice(0, 5).join("\n").slice(0, 1500)); bad++; }
console.log(bad ? `\n${bad} wrong` : "\nall right");
process.exitCode = bad ? 1 : 0;
