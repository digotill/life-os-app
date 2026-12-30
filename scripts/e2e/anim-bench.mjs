// First-run vs repeat animation smoothness. Usage: node anim-bench.mjs [port] [--json]
// Each case runs twice on a fresh start; reports the worst rAF gap, longest task and click-to-first-frame in the 1.3 s after the action.
import { connect } from "./cdp.mjs";
const port = Number(process.argv[2] ?? 9344);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
let { ev, call, close } = await connect(port);
await ev(`localStorage.removeItem("nav.tabs"); setTimeout(() => (location.href = "/calendar/day"), 50); 0`);
await sleep(Number(process.env.SETTLE ?? 4000));
({ ev, call, close } = await connect(port));
await ev(`(() => { window.__b = { ts: [], tasks: [] }; const loop = (t) => { __b.ts.push(t); requestAnimationFrame(loop); }; requestAnimationFrame(loop);
  new PerformanceObserver((l) => { for (const e of l.getEntries()) __b.tasks.push([e.startTime, e.duration]); }).observe({ type: "longtask" });
  window.__q = (s) => document.querySelector(s) ?? { click() { throw new Error("no " + s); } }; window.__txt = (re, sel = "button,a,[role=tab],[role=menuitem]") => [...document.querySelectorAll(sel)].find((e) => re.test(e.textContent.trim()) && e.offsetWidth); })()`);
const out = [];
async function run(name, js, pass) {
  const t0 = await ev(`(() => { const t = performance.now(); ${js}; return t; })()`);
  await sleep(1400);
  const r = await ev(`(() => { const t0 = ${t0}, ts = __b.ts.filter((t) => t >= t0 && t <= t0 + 1300); let gap = 0; for (let i = 1; i < ts.length; i++) gap = Math.max(gap, ts[i] - ts[i - 1]);
    if (ts.length) gap = Math.max(gap, ts[0] - t0); const task = Math.max(0, ...__b.tasks.filter(([s]) => s >= t0 && s <= t0 + 1300).map(([, d]) => d)); return { gap: Math.round(gap), task: Math.round(task), frames: ts.length }; })()`);
  out.push({ name, pass, ...r });
}
const cases = [
  ["theme toggle", `__q('button[aria-label^="Use "]').click()`],
  ["search open", `__q('button.search-btn').click()`, `document.dispatchEvent(new KeyboardEvent("keydown",{key:"Escape",bubbles:true})); window.dispatchEvent(new KeyboardEvent("keydown",{key:"Escape",bubbles:true}))`],
  ["calendar week", `__q('.subs [data-sub="/calendar/week"]').click()`],
  ["calendar month", `__q('.subs [data-sub="/calendar/month"]').click()`],
  ["calendar year", `__q('.subs [data-sub="/calendar/year"]').click()`],
  ["media", `__q('a[data-area="media"]').click()`],
  ["media read", `__q('a[data-sub="/media/read"]').click()`],
  ["games", `__q('a[data-area="games"]').click()`],
  ["photos", `__q('a[data-area="photos"]').click()`],
  ["photos clips", `__q('a[data-sub="/photos/clips"]').click()`],
  ["plan", `__q('a[data-area="plan"]').click()`],
  ["notes", `__q('a[data-sub="/notes"]').click()`],
  ["settings", `__q('a[data-area="settings"], a[href^="/settings"]').click()`],
];
for (const pass of [1, 2]) {
  for (const [name, js, undo] of cases) { try { await run(name, js, pass); } catch (e) { console.log(name, e.message.split("\n")[0]); continue; } if (undo) { await ev(undo); await sleep(500); } }
  await ev(`document.querySelector('a[data-area="calendar"]')?.click(); 0`); await sleep(800);
}
close();
const names = [...new Set(out.map((o) => o.name))];
console.log("case".padEnd(16), "gap1 task1 | gap2 task2   (ms, worst frame gap / longest task)");
for (const n of names) { const a = out.find((o) => o.name === n && o.pass === 1), b = out.find((o) => o.name === n && o.pass === 2); if (!a || !b) continue; console.log(n.padEnd(16), String(a.gap).padStart(4), String(a.task).padStart(5), "|", String(b.gap).padStart(4), String(b.task).padStart(5)); }
process.exit(0);
