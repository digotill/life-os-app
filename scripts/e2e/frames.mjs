// Smoothness probe: clicks through every tab and sub-tab twice and reports, per page and visit, the longest
// main-thread task and the worst frame gap while its swap plays.
// Usage: node frames.mjs [debug port, default 9344] [path to the test exe, for RAM] [--json]
import { execSync } from "node:child_process";
import { connect } from "./cdp.mjs";

const port = Number(process.argv[2] ?? 9344), exe = process.argv[3]?.startsWith("--") ? undefined : process.argv[3];
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
let { ev, close, errors } = await connect(port);
const reconnect = () => connect(port);

// The window remembers the tab each name was left on; start clean so first visits are real.
await ev(`localStorage.removeItem("nav.tabs"); setTimeout(() => (location.href = "/"), 50); 0`);
await sleep(3000);
({ ev } = await reconnect());
await ev(`(() => {
  window.__fr = { ts: [], tasks: [], nw: [] };
  // __fr.nw: when the new page starts to move, that is its first frame on screen.
  const loop = (t) => { __fr.ts.push(t); if (document.documentElement.dataset.vt) for (const a of document.getAnimations()) if (a.effect?.target?.matches?.(".stage") && document.documentElement.dataset.stands !== undefined && a.startTime != null && !__fr.nw.includes(a.startTime)) __fr.nw.push(a.startTime); requestAnimationFrame(loop); };
  requestAnimationFrame(loop);
  new PerformanceObserver((l) => { for (const e of l.getEntries()) __fr.tasks.push([e.startTime, e.duration]); }).observe({ type: "longtask" });
})()`);

const AREAS = await ev(`[...document.querySelectorAll("a[data-area]")].map((a) => a.dataset.area)`);
const rows = [];
const seen = new Set();
async function click(sel, label) {
  if (process.env.DEBUG) console.log("click", sel, await ev("location.pathname"));
  const t0 = await ev(`(() => { const a = document.querySelector(${JSON.stringify(sel)}); if (!a) return -1; const t = performance.now(); a.click(); return t; })()`);
  if (t0 < 0) return console.log("no link", sel);
  await sleep(1100);
  const r = await ev(`(() => {
    const t0 = ${t0}, end = t0 + 1000, ts = __fr.ts.filter((t) => t >= t0 && t <= end);
    let gap = 0, at = 0; for (let i = 1; i < ts.length; i++) if (ts[i] - ts[i - 1] > gap) { gap = ts[i] - ts[i - 1]; at = ts[i - 1] - t0; }
    // No frame at all after the click means one long block; count it from the click to the first frame.
    if (ts.length) gap = Math.max(gap, ts[0] - t0 > 100 ? ts[0] - t0 : 0);
    const task = Math.max(0, ...__fr.tasks.filter(([s]) => s >= t0 && s <= end).map(([, d]) => d));
    const nw = __fr.nw.filter((s) => s >= t0 && s <= end)[0];
    return { path: location.pathname, first: nw == null ? -1 : Math.round(nw - t0), gap: Math.round(gap), task: Math.round(task), frames: ts.length, at: Math.round(at) };
  })()`);
  const visit = seen.has(r.path) ? 2 : 1;
  seen.add(r.path);
  rows.push({ ...r, visit, want: label });
}
for (const pass of [1, 2]) {
  for (const a of AREAS) {
    await click(`a[data-area="${a}"]`, a);
    for (const s of await ev(`[...document.querySelectorAll(".subs a[data-sub]")].map((a) => a.dataset.sub)`)) if (await ev(`location.pathname`) !== s) await click(`a[data-sub="${s}"]`, s);
  }
  await click(`a[data-area="overview"]`, "/");
}
close();

console.log("page".padEnd(26), "visit", "first", "gap ms", "task ms", "frames", "gap at");
for (const r of rows) console.log(r.path.padEnd(26), String(r.visit).padStart(5), String(r.first).padStart(5), String(r.gap).padStart(6), String(r.task).padStart(7), String(r.frames).padStart(6), String(r.at).padStart(7), r.gap > 34 || r.task > 50 ? " <- slow" : "");
const first = rows.filter((r) => r.visit === 1);
const med = (a) => [...a].sort((x, y) => x - y)[Math.floor(a.length / 2)];
console.log(`click to first frame (ms): visit 1 median ${med(first.map((r) => r.first))} max ${Math.max(...first.map((r) => r.first))}; visit 2 median ${med(rows.filter((r) => r.visit === 2).map((r) => r.first))} max ${Math.max(...rows.filter((r) => r.visit === 2).map((r) => r.first))}`);
console.log(`first visits: worst gap ${Math.max(...first.map((r) => r.gap))} ms, longest task ${Math.max(...first.map((r) => r.task))} ms; all: gap ${Math.max(...rows.map((r) => r.gap))}, task ${Math.max(...rows.map((r) => r.task))}`);
if (errors.length) console.log("page errors:", errors.slice(0, 5));
if (exe) {
  const w = exe.replace(/\//g, "\\");
  const mb = execSync(`powershell -NoProfile -Command "$p = Get-Process life-os | ? { $_.Path -eq '${w}' }; $ids = @($p.Id); $all = Get-CimInstance Win32_Process; do { $n = $all | ? { $ids -contains $_.ParentProcessId -and $ids -notcontains $_.ProcessId } | % { $_.ProcessId }; $ids += $n } while ($n); [math]::Round(((Get-Process -Id $ids -ErrorAction SilentlyContinue | Measure-Object WorkingSet64 -Sum).Sum) / 1MB)"`).toString().trim();
  console.log(`RAM (app and its WebView2 processes): ${mb} MB`);
}
process.exit(0);
