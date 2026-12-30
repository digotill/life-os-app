// Where a move stops, and why: a film of what the browser does for one press. For the app with a debug port (launch.sh), or the page server.
//   node scripts/e2e/stops.mjs <port> <folder for the recordings> [rounds, 3] [--why]
// --names also names the work in each stop (stops-read.mjs): the code that ran and what made the page be laid out. A little slower than without, so take the times from a run without it.
// --why also records which code made each part be styled again. That makes everything slower: never compare its times with others.
// It opens a title in Watch and closes it, goes from Overview to Media, and from Lyrics to Photos. It only looks: nothing is saved or changed.
// For each press: "stops" = pictures more than 25 ms apart, [ms, at which ms after the press], first while the page moves, then after it.
// A gap after it is mostly no fault: nothing had changed, so nothing was drawn. The last lines count the pictures that were really lost. "work" = what took longer than 15 ms.
// "MAIN" is the page's own code and layout, "GPU" the graphics card. The recordings open in edge://tracing. They can hold names of files: keep them on this PC.
import fs from "node:fs";
import path from "node:path";
import { connect } from "./cdp.mjs";
import { read, spots, stopsOf } from "./stops-read.mjs";

const [port, out, rounds = "3"] = process.argv.slice(2).filter((a) => !a.startsWith("--")), why = process.argv.includes("--why"), names = process.argv.includes("--names");
if (!port || !out) { console.log("node scripts/e2e/stops.mjs <port> <folder> [rounds] [--names] [--why]"); process.exit(1); }
fs.mkdirSync(out, { recursive: true });
const c = await connect(+port, 5000), sleep = (ms) => new Promise((r) => setTimeout(r, ms));
let events = [], ended;
const sum = new Map();
const hear = c.ws.onmessage;
c.ws.onmessage = (m) => { const d = JSON.parse(m.data); if (d.method === "Tracing.dataCollected") for (const e of d.params.value) events.push(e); else if (d.method === "Tracing.tracingComplete") ended(); else hear(m); };
await c.ev(`(() => { if (window.stopsEye) return; window.stopsEye = new MutationObserver(() => { const d = document.documentElement.dataset; performance.mark(d.vt === undefined ? "rests" : d.stands === undefined ? "leaves" : "comes"); }); stopsEye.observe(document.documentElement, { attributes: true, attributeFilter: ["data-vt", "data-stands"] }); })()`);

const CATS = ["blink.user_timing", "devtools.timeline", "disabled-by-default-devtools.timeline", "disabled-by-default-devtools.timeline.frame", ...(why ? ["disabled-by-default-devtools.timeline.invalidationTracking", "disabled-by-default-v8.cpu_profiler"] : []), ...(names ? ["disabled-by-default-devtools.timeline.stack", "disabled-by-default-v8.cpu_profiler"] : []), "blink.animations", "cc", "viz", "gpu", "toplevel"].join();
const MAIN = /^(UpdateLayoutTree|Layout|PrePaint|Paint|Layerize|Commit|FunctionCall|EvaluateScript|TimerFire|FireAnimationFrame|EventDispatch|MajorGC|MinorGC|Decode Image|RunMicrotasks|ParseHTML)$/, GPU = /^(DirectRenderer::DrawFrame|Display::DrawAndSwap|RasterTask|ImageDecodeTask|GPUTask|Graphics\.Pipeline)$/;
/** The first words of the code at each place, read from the app itself. */
const words = (places) => c.ev(`(async () => { const text = new Map(), out = {}; for (const [url, line, col] of ${JSON.stringify(places)}) { if (!text.has(url)) text.set(url, await fetch(url).then((r) => r.text(), () => "").then((t) => t.split("\\n"))); out[url + ":" + line + ":" + col] = (text.get(url)[line] ?? "").slice(col, col + 90); } return out; })()`);
async function film(name, press) {
  for (let i = 0; i < 40 && await c.ev(`document.documentElement.dataset.vt !== undefined`); i++) await sleep(250); // a slow PC may still be at the last move
  events = [];
  await c.call("Tracing.start", { categories: CATS, transferMode: "ReportEvents" });
  await c.ev(`performance.mark("press"); ${press}; 0`);
  await sleep(1800);
  const done = new Promise((r) => (ended = r));
  await c.call("Tracing.end"); await done;
  const code = names ? await words(spots(events)) : undefined;
  fs.writeFileSync(path.join(out, `${name.replaceAll(" ", "-")}.json`), JSON.stringify({ traceEvents: events, code }));
  const mark = (n) => events.filter((e) => e.name === n && /user_timing/.test(e.cat)).map((e) => e.ts), go = mark("press")[0], at = (t) => Math.round((t - go) / 1000);
  const comes = mark("comes").find((t) => t > go), rests = mark("rests").findLast((t) => t > go) ?? go + 1.8e6;
  const drawn = [go, ...events.filter((e) => e.name === "DrawFrame" && e.ts > go).map((e) => e.ts).sort((x, y) => x - y)];
  const stops = drawn.slice(1).map((t, i) => [Math.round((t - drawn[i]) / 1000), at(drawn[i])]).filter(([ms]) => ms > 25);
  const work = events.filter((e) => e.ph === "X" && e.dur > 15000 && e.ts > go && (MAIN.test(e.name) || GPU.test(e.name))).sort((x, y) => x.ts - y.ts);
  console.log(`\n${name}: the new page moves after ${comes ? at(comes) : "?"} ms, all stands after ${at(rests)} ms`);
  console.log(`  stops while it moves: ${JSON.stringify(stops.filter(([, t]) => t < at(rests)))}   after it: ${JSON.stringify(stops.filter(([, t]) => t >= at(rests)))}`);
  console.log(`  work: ${work.map((e) => `${at(e.ts)}+${Math.round(e.dur / 1000)} ${GPU.test(e.name) ? "GPU" : "MAIN"} ${e.name}${e.args?.data?.functionName ? " " + e.args.data.functionName : ""}${e.args?.elementCount ? ` (${e.args.elementCount} parts)` : ""}`).join(" | ") || "none"}`);
  const { due, first } = stopsOf(events), lost = (from, to) => due.filter((p) => p.is === "lost" && p.at >= from && p.at < to).length, y = comes ?? rests;
  sum.set(name.slice(2), [...(sum.get(name.slice(2)) ?? []), due.length ? [first ? at(first) : "?", comes ? at(comes) : "?", at(rests), lost(go, y), lost(y, rests), lost(rests, Infinity)].join("/") : "not told"]);
  if (names) console.log(read(events, { code }).join("\n"));
}
const area = (id) => `document.querySelector('a[data-area="${id}"]').click()`, sub = (p) => `document.querySelector('a[data-sub="${p}"]').click()`;
const go = async (js, ms = 2500) => { await c.ev(`${js}; 0`); await sleep(ms); };
try {
  for (let n = 1; n <= +rounds; n++) {
    await go(area("overview"));
    await film(`${n} overview to media`, area("media"));
    await go(sub("/media/watch"));
    // A title of the shelves: the page does not say which one.
    const tile = `[...document.querySelectorAll(".main .shelf .open")].filter((b) => b.querySelector("[data-grow^='cover:']") || b.closest("[data-grow^='cover:']"))[${n}]`;
    await go(`${tile}?.scrollIntoView({ block: "center" })`, 1200);
    if (await c.ev(`!!${tile}`)) {
      await film(`${n} title opens`, `${tile}.click()`);
      await sleep(1500);
      await film(`${n} title closes`, `document.activeElement.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true }))`);
    } else console.log("no title of his own in Watch");
    await go(area("music")); await go(sub("/media/lyrics"), 4000);
    await film(`${n} lyrics to photos`, area("photos"));
    await sleep(1500);
  }
  console.log("\nEach round: first picture / new page moves / all stands (ms) / pictures lost before it moves / while it moves / after it");
  for (const [k, v] of sum) console.log(`  ${k}: ${v.join(", ")}`);
} finally { await c.ev(`stopsEye.disconnect(); delete window.stopsEye; 0`); c.close(); }
