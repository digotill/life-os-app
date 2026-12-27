// Style/layout/paint cost of a page-side action. Usage: node trace-ev.mjs <port> "<setup js>" "<action js>"  (action traced for 1.3 s)
import { connect } from "./cdp.mjs";
const [port, setup, action] = [Number(process.argv[2]), process.argv[3], process.argv[4]];
const { ev, call, ws, close } = await connect(port);
if (setup) await ev(setup);
const events = []; const prev = ws.onmessage;
ws.onmessage = (m) => { const d = JSON.parse(m.data); if (d.method === "Tracing.dataCollected") events.push(...d.params.value); else prev(m); };
await call("Tracing.start", { categories: "devtools.timeline,disabled-by-default-devtools.timeline" + (process.env.INV ? ",disabled-by-default-devtools.timeline.invalidationTracking" : ""), transferMode: "ReportEvents" });
await ev(action); await new Promise((r) => setTimeout(r, 1300));
const done = new Promise((r) => { const p2 = ws.onmessage; ws.onmessage = (m) => { if (JSON.parse(m.data).method === "Tracing.tracingComplete") r(); else p2(m); }; });
await call("Tracing.end"); await done;
const sum = {}, n = {};
for (const e of events) if (e.ph === "X" && e.dur && ["UpdateLayoutTree", "Layout", "Paint", "PrePaint", "Layerize", "Commit", "FunctionCall", "RunTask"].includes(e.name)) { sum[e.name] = (sum[e.name] ?? 0) + e.dur / 1000; n[e.name] = (n[e.name] ?? 0) + 1; }
if (process.env.LIST) { const t0 = Math.min(...events.filter((e) => e.name === "UpdateLayoutTree").map((e) => e.ts)); console.log(events.filter((e) => e.ph === "X" && e.name === "UpdateLayoutTree").map((e) => `${((e.ts - t0) / 1000).toFixed(0)}:${(e.dur / 1000).toFixed(0)}ms n=${e.args?.elementCount ?? "?"}`).join("  ")); }
console.log(Object.entries(sum).map(([k, v]) => `${k} ${v.toFixed(0)}ms/${n[k]}`).join("  "));
if (process.env.INV) { const c = {}; for (const e of events) if (/Invalidat/.test(e.name)) { const k = e.name + " " + (e.args?.data?.reason ?? "") + " " + (e.args?.data?.changedAttribute ?? e.args?.data?.changedClass ?? e.args?.data?.changedId ?? e.args?.data?.invalidatedSelectorId ?? "") + " " + (e.args?.data?.extraData ?? "") + " " + (e.args?.data?.nodeName ?? ""); c[k] = (c[k] ?? 0) + 1; } console.log(Object.entries(c).sort((a, b) => b[1] - a[1]).slice(0, 15).map(([k, v]) => v + "x " + k).join("\n")); }
close(); process.exit(0);
