// Main-thread cost by kind during one click (layout, style, paint, script). Usage: node trace.mjs <port> <selector>... (last one is traced)
import { connect } from "./cdp.mjs";
const port = Number(process.argv[2]), sels = process.argv.slice(3), sel = sels.pop();
const { ev, call, ws, close } = await connect(port);
const click = (q) => ev(`document.querySelector(${JSON.stringify(q)}).click(); 0`);
for (const q of sels) { await click(q); await new Promise((r) => setTimeout(r, 1500)); }
const events = [];
const prev = ws.onmessage;
ws.onmessage = (m) => { const d = JSON.parse(m.data); if (d.method === "Tracing.dataCollected") events.push(...d.params.value); else prev(m); };
await call("Tracing.start", { categories: "devtools.timeline,disabled-by-default-devtools.timeline", transferMode: "ReportEvents" });
await click(sel);
await new Promise((r) => setTimeout(r, 1200));
const done = new Promise((r) => { const p2 = ws.onmessage; ws.onmessage = (m) => { if (JSON.parse(m.data).method === "Tracing.tracingComplete") r(); else p2(m); }; });
await call("Tracing.end"); await done;
const sum = {}; const big = [];
for (const e of events) if (e.ph === "X" && e.dur) {
  if (["UpdateLayoutTree", "Layout", "Paint", "PrePaint", "Layerize", "Commit", "FunctionCall", "EvaluateScript", "RunMicrotasks", "FireAnimationFrame", "HitTest", "UpdateLayer", "ParseHTML"].includes(e.name)) { sum[e.name] = (sum[e.name] ?? 0) + e.dur / 1000; if (e.dur > 8000) big.push([e.name, (e.dur / 1000).toFixed(1), Math.round(e.ts / 1000) % 100000]); }
}
console.log(Object.entries(sum).map(([k, v]) => `${k} ${v.toFixed(0)}`).join("  "));
console.log("slow events (>8ms):", big.map((b) => b.join(" ")).join(" | "));
close();
