// Pulls the bar of the photo wall a long way, then scrolls in small steps, as a touchpad does, and looks at every frame: does a picture
// on the screen move by itself? 5,000 made-up photos of six shapes, and no shape is known before its picture is there. Five ways at the same time, about 15 seconds.
// Usage: node timebar.mjs <address of the page server> [debug port, 9500] [pictures, 5000]. The browser: one headless Chromium.
// A jump is a frame in which a tile goes against the fingers, goes another way than its neighbours, or changes its place in the row or
// its size. `rest` is what still moves when the fingers lie still. `empty` counts frames with no tile on the screen, `went` the px that the
// pictures moved in all, 1008 when the fingers move them and nothing else does.
// `relaid` says how often the wall got another length meanwhile: with 0 everywhere the run proves nothing.
const [base, port = "9500", many = "5000"] = process.argv.slice(2);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const ws = new WebSocket((await (await fetch(`http://127.0.0.1:${port}/json/version`)).json()).webSocketDebuggerUrl);
await new Promise((r, j) => { ws.onopen = r; ws.onerror = j; });
let id = 0; const wait = new Map();
ws.onmessage = (m) => { const d = JSON.parse(m.data); wait.get(d.id)?.(d); wait.delete(d.id); };
const call = (method, params = {}, sessionId) => new Promise((r) => { const n = ++id; wait.set(n, r); ws.send(JSON.stringify({ id: n, method, params, sessionId })); });

/** Runs in the page: notes where each tile on the screen is, in every frame. */
const RECORD = `(() => {
  const main = document.querySelector(".main"), log = (window.look = { way: 0, moved: 0, on: false, jumps: [], rest: 0, frames: 0, empty: 0, went: 0, relaid: 0 });
  let was = new Map(), long = main.scrollHeight;
  const seen = () => { const m = new Map(); for (const t of document.querySelectorAll(".jw")) { const b = t.getBoundingClientRect(); if (b.bottom > 0 && b.top < innerHeight) m.set(t.dataset.file, [b.top, b.left, b.width, b.height]); } return m; };
  const loop = () => {
    const now = seen();
    if (log.on) {
      log.frames++;
      if (main.scrollHeight !== long) log.relaid++;
      long = main.scrollHeight;
      if (!now.size) log.empty++;
      let up = Infinity, down = -Infinity, side = 0;
      for (const [k, a] of now) { const b = was.get(k); if (!b) continue; const d = a[0] - b[0]; up = Math.min(up, d); down = Math.max(down, d); side = Math.max(side, Math.abs(a[1] - b[1]), Math.abs(a[2] - b[2]), Math.abs(a[3] - b[3])); }
      if (up !== Infinity) log.went += Math.abs((up + down) / 2);
      const gone = was.size && now.size && up === Infinity;
      const against = up === Infinity ? 0 : log.way > 0 ? down : log.way < 0 ? -up : Math.max(Math.abs(up), Math.abs(down)), apart = up === Infinity ? 0 : down - up;
      const by = Math.max(against, apart, side);
      if (gone || by > 0.6) log.jumps.push(gone ? "all" : Math.round(by * 10) / 10);
      if (!log.way) log.rest = Math.max(log.rest, by);
    }
    was = now;
    requestAnimationFrame(loop);
  };
  requestAnimationFrame(loop);
})()`;

/** One way: where the bar is let go, whether the pointer then stays on it, and where the fingers go: 1 is down the page. */
async function look([to, on, way]) {
  const { browserContextId } = (await call("Target.createBrowserContext")).result; // a clean profile
  const { targetId } = (await call("Target.createTarget", { url: "about:blank", browserContextId, newWindow: true })).result;
  const { sessionId } = (await call("Target.attachToTarget", { targetId, flatten: true })).result;
  const c = (m, p) => call(m, p, sessionId);
  const ev = async (x) => { const r = await c("Runtime.evaluate", { expression: x, awaitPromise: true, returnByValue: true }); if (r.result?.exceptionDetails) throw new Error(r.result.exceptionDetails.exception?.description); return r.result?.result?.value; };
  const mouse = (type, x, y, more = {}) => c("Input.dispatchMouseEvent", { type, x, y, button: "none", ...more });
  try {
    await c("Runtime.enable"); await c("Page.enable");
    await c("Emulation.setDeviceMetricsOverride", { width: 1294, height: 800, deviceScaleFactor: 1.75, mobile: false });
    await c("Page.addScriptToEvaluateOnNewDocument", { source: `localStorage.setItem("start.seen", "1"); localStorage.setItem("mock.photos", "${many}"); localStorage.setItem("mock.shapes", "0")` });
    await c("Page.navigate", { url: `${base}/photos` });
    for (let n = 0; n < 200 && !(await ev(`document.querySelectorAll(".jw").length`).catch(() => 0)); n++) await sleep(100);
    await sleep(1500);
    await ev(RECORD);
    const bar = await ev(`(() => { const b = document.querySelector(".timebar").getBoundingClientRect(), t = document.querySelector(".timebar .thumb").getBoundingClientRect(); return { x: t.left + t.width / 2, y: t.top + t.height / 2, top: b.top, h: b.height }; })()`);
    await mouse("mouseMoved", bar.x, bar.y);
    await mouse("mousePressed", bar.x, bar.y, { button: "left", clickCount: 1, buttons: 1 });
    const end = Math.min(bar.top + bar.h - 2, bar.top + bar.h * to);
    for (let i = 1; i <= 20; i++) { await mouse("mouseMoved", bar.x, bar.y + ((end - bar.y) * i) / 20, { button: "left", buttons: 1 }); await sleep(16); }
    await mouse("mouseReleased", bar.x, end, { button: "left", clickCount: 1 });
    const at = on ? [bar.x, end] : [500, 420];
    if (!on) await mouse("mouseMoved", ...at);
    await sleep(60);
    await ev(`look.on = true`);
    // Eight short pushes with two fingers: 14 steps of 9 px, then the fingers lie still for a moment.
    for (let push = 0; push < 8; push++) {
      await ev(`look.way = ${way}`);
      for (let i = 0; i < 14; i++) { await mouse("mouseWheel", ...at, { deltaX: 0, deltaY: 9 * way }); await sleep(12); }
      await sleep(220);
      await ev(`look.way = 0`);
      await sleep(push % 2 ? 420 : 40);
    }
    const r = await ev(`look`), nums = r.jumps.filter((j) => j !== "all");
    return { to, pointer: on ? "on the bar" : "on the photos", way: way > 0 ? "down" : "up", frames: r.frames, jumps: r.jumps.length, largest: Math.max(0, ...nums), swapped: r.jumps.length - nums.length, rest: Math.round(r.rest * 10) / 10, empty: r.empty, went: Math.round(r.went), relaid: r.relaid };
  } finally { await call("Target.closeTarget", { targetId }); await call("Target.disposeBrowserContext", { browserContextId }); }
}
try {
  const rows = await Promise.all([[0.6, true, 1], [0.35, false, 1], [0.8, false, -1], [1, true, -1], [0.12, false, 1]].map(look));
  console.table(rows);
  const bad = rows.filter((r) => r.jumps || r.empty || !r.relaid);
  console.log(bad.length ? `RED: ${bad.length} of ${rows.length} ways jump, or were never laid out anew` : `GREEN: nothing on the screen moved by itself, ${rows.length} ways, ${many} photos`);
  process.exitCode = bad.length ? 1 : 0;
} catch (e) { console.log("ERROR " + e.message); process.exitCode = 1; }
finally { ws.close(); }
