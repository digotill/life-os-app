// CPU profile of one click: top functions by self time. Usage: node profile.mjs <port> <selector>... Links are clicked in order; only the last click is profiled.
import { connect } from "./cdp.mjs";
const port = Number(process.argv[2]), sels = process.argv.slice(3), sel = sels.pop();
const { ev, call, close } = await connect(port);
const click = (q) => ev(`document.querySelector(${JSON.stringify(q)}).click(); 0`);
for (const q of sels) { await click(q); await new Promise((r) => setTimeout(r, 1500)); }
await call("Profiler.enable"); await call("Profiler.setSamplingInterval", { interval: 100 });
await call("Profiler.start");
await click(sel);
await new Promise((r) => setTimeout(r, 1200));
const { result: { profile } } = await call("Profiler.stop");
const self = new Map(), byId = new Map(profile.nodes.map((n) => [n.id, n]));
profile.samples.forEach((id, i) => { const n = byId.get(id), k = `${n.callFrame.functionName || "(anon)"} ${n.callFrame.url.split("/").pop()}:${n.callFrame.lineNumber}`; self.set(k, (self.get(k) ?? 0) + profile.timeDeltas[i] / 1000); });
for (const [k, v] of [...self].sort((a, b) => b[1] - a[1]).slice(0, 18)) console.log(v.toFixed(1).padStart(7), "ms", k);
close();
