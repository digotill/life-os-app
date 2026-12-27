// Opens the folder of a game on the Clips page and folds it back, and looks at every frame: does its picture go home in one move?
// Ten ways at the same time, about 10 seconds. Usage: node fold.mjs <address of the page server> [debug port, 9500] [--say]
// The folder may move with the page, so `back` is told against where it is in that frame, and not told when the page itself moved.
// The picture is what one sees of it: the one that flies, and after it the one in the folder. `back` is the most px it went the wrong way
// in one frame, `leap` how much further than in the frame before it went in the one in which the other takes over, `late` how far the folder's picture still
// moved after that, and `ghosts` the frames in which a second one was on the screen. `--say` prints every frame.
const args = process.argv.slice(2), tell = args.includes("--say"), [base, port = "9500"] = args.filter((a) => a !== "--say");
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const ws = new WebSocket((await (await fetch(`http://127.0.0.1:${port}/json/version`)).json()).webSocketDebuggerUrl);
await new Promise((r, j) => { ws.onopen = r; ws.onerror = j; });
let id = 0; const wait = new Map();
ws.onmessage = (m) => { const d = JSON.parse(m.data); wait.get(d.id)?.(d); wait.delete(d.id); };
const call = (method, params = {}, sessionId) => new Promise((r) => { const n = ++id; wait.set(n, r); ws.send(JSON.stringify({ id: n, method, params, sessionId })); });

/** Runs in the page: where each picture of the game is in every frame, and how much of it one sees. */
const RECORD = (game) => `(() => {
  const log = (window.look = []), t0 = performance.now();
  const seen = (e) => { let o = 1; for (let n = e; n && n !== document.body; n = n.parentElement) o *= +getComputedStyle(n).opacity; return o; };
  const box = (e, what) => { const b = e.getBoundingClientRect(); return { what, x: b.left, y: b.top, w: b.width, h: b.height, o: seen(e) }; };
  const loop = () => {
    const all = [...document.querySelectorAll(".in .hp")].map((e) => box(e, e.closest("[data-gone]") ? "ghost" : "flies"));
    const home = document.querySelector('[data-folder="${game}"] .pic');
    if (home) all.push(box(home, "home"));
    log.push({ t: performance.now() - t0, all: all.filter((b) => b.o > 0.02), home: home && box(home, "home"), scroll: document.querySelector(".main").scrollTop });
    if (performance.now() - t0 < 1600) requestAnimationFrame(loop);
  };
  requestAnimationFrame(loop);
})()`;

/** One way: which game, how far the grid and the folder are scrolled, and what happens on the way back. */
async function look([name, { game = 0, grid = 0, down = 0, size, late, turn, all, w = 1294, h = 800 }]) {
  const { browserContextId } = (await call("Target.createBrowserContext")).result; // a clean profile
  const { targetId } = (await call("Target.createTarget", { url: "about:blank", browserContextId, newWindow: true })).result;
  const { sessionId } = (await call("Target.attachToTarget", { targetId, flatten: true })).result;
  const c = (m, p) => call(m, p, sessionId);
  const ev = async (x) => { const r = await c("Runtime.evaluate", { expression: x, awaitPromise: true, returnByValue: true }); if (r.result?.exceptionDetails) throw new Error(name + ": " + r.result.exceptionDetails.exception?.description); return r.result?.result?.value; };
  const mouse = (type, x, y, more = {}) => c("Input.dispatchMouseEvent", { type, x, y, button: "none", ...more });
  const press = async ({ x, y }) => { await mouse("mouseMoved", x, y); await mouse("mousePressed", x, y, { button: "left", clickCount: 1, buttons: 1 }); await mouse("mouseReleased", x, y, { button: "left", clickCount: 1 }); };
  const mid = (sel) => ev(`(() => { const b = document.querySelector(${JSON.stringify(sel)}).getBoundingClientRect(); return { x: b.left + b.width / 2, y: b.top + b.height / 2 }; })()`);
  const window_ = (width, height) => c("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1.75, mobile: false });
  try {
    await c("Runtime.enable"); await c("Page.enable");
    await window_(w, h);
    await c("Page.addScriptToEvaluateOnNewDocument", { source: `localStorage.setItem("start.seen", "1"); localStorage.setItem("mock.clips", "2")` });
    await c("Page.navigate", { url: `${base}/photos/clips` });
    for (let n = 0; n < 200 && !(await ev(`document.querySelectorAll(".gb[data-folder] .pic").length > 5`).catch(() => 0)); n++) await sleep(100);
    await sleep(1500);
    if (grid) { await ev(`document.querySelector(".main").scrollTop = ${grid}`); await sleep(300); }
    // The folder that is asked for, of those that are whole in the window.
    const sel = `[data-folder="${all ? "" : await ev(`[...document.querySelectorAll(".gb[data-folder]:not(.all)")].filter((e) => { const b = e.getBoundingClientRect(); return e.dataset.folder !== "Desktop" && b.top > 80 && b.bottom < innerHeight; }).at(${game}).dataset.folder`)}"]`;
    await press(await mid(sel));
    await sleep(1800);
    if (down) { await ev(`document.querySelector(".main").scrollTop = ${down}`); await sleep(300); }
    if (size) { await window_(...size); await sleep(700); }
    await ev(RECORD(sel.slice(14, -2)));
    if (down) { await c("Input.dispatchKeyEvent", { type: "keyDown", key: "Escape", code: "Escape", windowsVirtualKeyCode: 27 }); await c("Input.dispatchKeyEvent", { type: "keyUp", key: "Escape", code: "Escape", windowsVirtualKeyCode: 27 }); }
    else await press(await mid(".in:not(.over) .back"));
    if (late) { await sleep(90); await window_(...late); }
    if (turn) { await sleep(90); for (let i = 0; i < 6; i++) { await mouse("mouseWheel", 600, 500, { deltaX: 0, deltaY: turn }); await sleep(16); } }
    await sleep(1700);
    const log = await ev(`look`);
    return { name, log };
  } finally { await call("Target.closeTarget", { targetId }); await call("Target.disposeBrowserContext", { browserContextId }); }
}
/** What one sees of the picture in each frame, against where its folder is in that frame: 1 is the start, 0 is home. */
function judge({ name, log }) {
  const far = (a, b) => Math.hypot(a.x + a.w / 2 - b.x - b.w / 2, a.y + a.h / 2 - b.y - b.h / 2) + Math.abs(a.w - b.w);
  const main = log.map((f) => { const l = f.all.filter((b) => b.what !== "ghost"); return l.find((b) => b.what === "flies" && b.o > 0.5) ?? l.find((b) => b.what === "home"); });
  let back = 0, leap = 0, late = 0, none = 0, step = 0; // step: how far it went in the frame before
  const swap = main.findIndex((b) => b?.what === "home"), end = log.at(-1).home;
  main.forEach((b, i) => {
    const a = main[i - 1];
    if (!b) none++;
    if (!a || !b || a.what !== b.what && i !== swap) return;
    if (i === swap) leap = Math.max(0, far({ ...a, y: a.y + log[i - 1].scroll }, { ...b, y: b.y + log[i].scroll }) - step); else if ((i < swap || swap < 0) && Math.hypot(log[i].home.x - log[i - 1].home.x, log[i].home.y - log[i - 1].home.y) < 1) back = Math.max(back, far(b, log[i].home) - far(a, log[i - 1].home));
    step = far(a, b);
    if (swap >= 0 && i >= swap) late = Math.max(late, far({ ...b, y: b.y + log[i].scroll }, { ...end, y: end.y + log.at(-1).scroll }));
  });
  const r = (n) => Math.round(n * 10) / 10;
  if (tell) { console.log("\n" + name); log.forEach((f) => { if (f.t < 900) console.log(String(Math.round(f.t)).padStart(4), f.all.map((b) => `${b.what} ${r(b.x)},${r(b.y)} ${r(b.w)}x${r(b.h)} ${b.o.toFixed(2)}`).join("  |  "), `  home at ${r(f.home?.x)},${r(f.home?.y)}`); }); }
  return { name, frames: log.length, landed: swap < 0 ? "never" : Math.round(log[swap].t), back: r(back), leap: r(leap), late: r(late), none, ghosts: log.filter((f) => f.all.some((b) => b.what === "ghost")).length };
}
try {
  const ways = Object.entries({
    "as it was": {}, "grid scrolled": { grid: 500, game: 3 }, "folder scrolled a little": { down: 120 }, "folder scrolled far": { grid: 300, game: 2, down: 900 },
    "window got another size": { game: 2, size: [980, 700] }, "size changes on the way": { game: 3, late: [1000, 760] }, "scrolled on the way": { game: 1, turn: 40 }, "scrolled to the end on the way": { game: 1, turn: 900 }, "a small folder": { grid: 1500, game: -3 }, "all clips": { all: true },
  });
  const rows = (await Promise.all(ways.map(look))).map(judge);
  console.table(rows);
  const bad = rows.filter((r) => r.landed === "never" || r.back > 2 || r.leap > 5 || r.late > 1 || r.none || r.ghosts);
  console.log(bad.length ? `RED: the picture jumps in ${bad.length} of ${rows.length} ways` : `GREEN: one move home, ${rows.length} ways`);
  process.exitCode = bad.length ? 1 : 0;
} catch (e) { console.log("ERROR " + e.message); process.exitCode = 1; }
finally { ws.close(); }
