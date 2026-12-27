// Measures a wall of pictures with a big made-up library: the first picture, scrolling, and the memory. About 40 seconds.
// Usage: node wall.mjs <address of bench-serve> <debug port> <page> [pictures]. The browser: one headless Chromium with --remote-debugging-port.
// `grey` is how many of the tiles on the screen had no picture yet, looked at in every tenth frame.
import fs from "node:fs";
import { connect } from "./cdp.mjs";
const [base, port, route, many = "30000"] = process.argv.slice(2);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const { call, ev, close } = await connect(+port, 5000);
await call("Page.enable");
await call("Emulation.setDeviceMetricsOverride", { width: 1294, height: 800, deviceScaleFactor: 1.5, mobile: false });
await call("Page.navigate", { url: `${base}/favicon.png` });
await sleep(300);
await ev(`localStorage.clear(); localStorage.setItem("mock.big", "${many}"); localStorage.setItem("lifeos.setup", "done")`);
// The clock of the first picture starts with the page itself.
await call("Page.addScriptToEvaluateOnNewDocument", { source: `(() => {
  const look = () => {
    const now = [...document.querySelectorAll(".jt img")].filter((i) => { const b = i.getBoundingClientRect(); return b.bottom > 0 && b.top < innerHeight; });
    const ok = now.filter((i) => i.complete && i.naturalWidth);
    if (ok.length && !window.first) window.first = Math.round(performance.now());
    if (now.length > 5 && ok.length === now.length) { window.whole = Math.round(performance.now()); return; }
    requestAnimationFrame(look);
  };
  requestAnimationFrame(look);
})()` });
const starts = [];
for (let i = 0; i < 3; i++) {
  await call("Page.navigate", { url: base + route });
  for (let n = 0; n < 100 && !(await ev("window.whole").catch(() => 0)); n++) await sleep(100);
  starts.push(await ev("({ first: window.first, whole: window.whole })"));
}
const rest = async () => { await call("HeapProfiler.collectGarbage"); await sleep(1500); return memory(); };
/** Megabytes: the page's own objects, and what its process and the one that draws hold in all (Linux only). */
async function memory() {
  const heap = await call("Runtime.getHeapUsage"), mb = (n) => Math.round(n / 1048576);
  const whole = !fs.existsSync("/proc/self/smaps_rollup") ? {} : Object.fromEntries(["renderer", "gpu-process"].map((t) => [t, mb(fs.readdirSync("/proc").filter((p) => /^\d+$/.test(p)).reduce((n, p) => {
    try { return fs.readFileSync(`/proc/${p}/cmdline`, "utf8").includes(`--type=${t}`) ? n + 1024 * +/^Pss:\s+(\d+)/m.exec(fs.readFileSync(`/proc/${p}/smaps_rollup`, "utf8"))[1] : n; } catch { return n; }
  }, 0))]));
  return { heap: mb(heap.result.usedSize), nodes: await ev("document.querySelectorAll('*').length"), ...whole };
}
const before = await rest();
const scroll = (px, ms) => ev(`new Promise((done) => {
  let sc = document.querySelector(".jg"); while (sc && !/auto|scroll/.test(getComputedStyle(sc).overflowY)) sc = sc.parentElement;
  sc ??= document.scrollingElement;
  const ts = []; let n = 0, grey = 0, tiles = 0;
  const loop = (t) => {
    ts.push(t); sc.scrollTop += ${px} * (ts.length > 1 ? Math.min(50, t - ts.at(-2)) / 16.7 : 1);
    if (++n % 10 === 0) for (const j of document.querySelectorAll(".jt")) { const b = j.getBoundingClientRect(); if (b.bottom < 0 || b.top > innerHeight) continue; tiles++; const i = j.querySelector("img"); if (!i?.complete || !i.naturalWidth) grey++; }
    if (t - ts[0] < ${ms}) return requestAnimationFrame(loop);
    const g = ts.slice(1).map((x, i) => x - ts[i]).sort((a, b) => a - b), q = (p) => Math.round(g[Math.floor(g.length * p)] * 10) / 10;
    done({ frames: ts.length, middle: q(0.5), p95: q(0.95), p99: q(0.99), longest: Math.round(g.at(-1)), over50: g.filter((x) => x > 50).length, grey: Math.round(1000 * grey / tiles) / 10 + "%" });
  };
  requestAnimationFrame(loop);
})`);
const slow = await scroll(12, 6000), fast = await scroll(90, 6000);
const peak = await memory(), after = await rest();
console.log(JSON.stringify({ starts, before, slow, fast, peak, after }, null, 1).replace(/\n\s{2,}/g, " "));
close();
