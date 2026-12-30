// What stood in each stop: reads the recordings of stops.mjs and names the work. It needs no app and changes nothing.
//   node scripts/e2e/stops-read.mjs <folder of the recordings> [--all]
// "lost" is the browser's own word: a picture was due, something had changed, and it did not come in time. Only that is a stop that can be seen.
// "nothing had changed" = the browser asked in time and there was nothing new to draw. A gap of that kind is no fault, however long it is.
// "waited for the page" = nothing was lost, but the page was at one piece of work for over 25 ms, so what it wanted to show came later. Right after the press it is felt.
// "page" = the page's own thread: how long it worked, and how much of that on the processor (much less = it waited, or another program was in the way).
// "alone" = the time of one kind of work without what it started. "from" = the line of code that made the page be laid out at once.
// The app has short names for its code, so the first words of the code stand behind each place: search the source for them.
// --all prints every stop over 25 ms, not only the three longest during the move and the three longest after it.
import fs from "node:fs";
import path from "node:path";
import { pathToFileURL } from "node:url";

const SKIP = /^(RunTask|ThreadControllerImpl::RunTask|ThreadPool_RunTask|SimpleWatcher::OnHandleReady|TaskGraphRunner::RunTask)$/;
/** Longest stops first, while the page moves and after it. */
export function stopsOf(events) {
  const marks = events.filter((e) => /user_timing/.test(e.cat ?? "")), go = marks.find((e) => e.name === "press");
  if (!go) return null;
  const after = (n) => marks.filter((e) => e.name === n && e.ts > go.ts).map((e) => e.ts), end = Math.max(...events.map((e) => (e.ts ?? 0) + (e.dur ?? 0)));
  const rests = after("rests").at(-1) ?? end, drawn = [go.ts, ...events.filter((e) => e.name === "DrawFrame" && e.ts > go.ts).map((e) => e.ts).sort((a, b) => a - b)];
  const all = drawn.slice(1).map((t, i) => ({ from: drawn[i], to: t, ms: (t - drawn[i]) / 1000 })).filter((s) => s.ms > 25).map((s) => ({ ...s, moves: s.from < rests }));
  // From the last picture to the end of the recording nothing was drawn at all: rest, not a stop.
  const due = dueOf(events, go);
  for (const s of all) { const d = due.filter((p) => p.at > s.from && p.at < s.to); s.lost = d.filter((p) => p.is === "lost").length; s.same = d.filter((p) => p.is === "same").length; s.known = d.length > 0; }
  return { go, comes: after("comes")[0], rests, due, first: drawn[1], all: all.sort((a, b) => b.lost - a.lost || b.ms - a.ms) };
}
/** What became of each picture that was due after the press: shown, lost, or the same as before. One can be told in two halves, the page's and the frame's. */
export function dueOf(events, go) {
  const all = new Map();
  for (const e of events) {
    if (e.name !== "PipelineReporter" || e.ph !== "b" || e.pid !== go.pid || e.ts <= go.ts) continue;
    const d = e.args?.frame_reporter ?? e.args?.chrome_frame_reporter; if (!d?.state) continue;
    const p = all.get(d.frame_sequence) ?? { at: e.ts, is: "same" };
    if (d.state.includes("PRESENTED")) p.is = "shown"; else if (d.state === "STATE_DROPPED" && p.is === "same" && d.affects_smoothness) p.is = "lost";
    all.set(d.frame_sequence, p);
  }
  return [...all.values()].sort((a, b) => a.at - b.at);
}
/** Time of each event without its children, cut to [from, to]. Events of one thread. */
export function alone(events, from, to) {
  const list = events.filter((e) => e.ph === "X" && e.ts < to && e.ts + (e.dur ?? 0) > from).sort((a, b) => a.ts - b.ts || b.dur - a.dur), stack = [], out = [];
  const cut = (e) => Math.max(0, Math.min(to, e.ts + e.dur) - Math.max(from, e.ts));
  for (const e of list) {
    while (stack.length && stack.at(-1).e.ts + stack.at(-1).e.dur <= e.ts) stack.pop();
    const n = { e, us: cut(e), up: stack.at(-1) };
    if (n.up) n.up.us -= n.us;
    stack.push(n); out.push(n);
  }
  return out;
}
const spot = (f) => [f.url, Math.max(0, (f.lineNumber ?? 0) - (f.zero ? 0 : 1)), Math.max(0, (f.columnNumber ?? 0) - (f.zero ? 0 : 1))]; // counted from 0
const words = (code, f) => { const [url, line, col] = spot(f), t = code?.[`${url}:${line}:${col}`]; return t ? ` «${t}»` : ""; };
function place(f, code) {
  if (!f?.url) return f?.functionName || "";
  const [url, line, col] = spot(f);
  return `${f.functionName || "?"} ${url.split("?")[0].split("/").at(-1)}:${line + 1}:${col + 1}${words(code, f)}`;
}
/** Every place in the code that a recording names, as [address, line, column] from 0. stops.mjs keeps the words that stand there. */
export function spots(events) {
  const all = new Map(), put = (f) => { if (f?.url?.startsWith("http")) { const p = spot(f); all.set(p.join(":"), p); } };
  for (const e of events) {
    for (const f of e.args?.beginData?.stackTrace ?? e.args?.data?.stackTrace ?? []) put(f);
    if (e.name === "FunctionCall") put(e.args?.data);
    if (e.name === "ProfileChunk") for (const n of e.args.data.cpuProfile?.nodes ?? []) put({ ...n.callFrame, zero: true });
  }
  return [...all.values()];
}
/** The code samples (--names records them): what ran, by its own time, with who called it. */
function samples(events, main) {
  const nodes = new Map(), out = [];
  const starts = new Map(events.filter((e) => e.name === "Profile" && e.pid === main.pid).map((e) => [e.id, e]));
  for (const [id, start] of starts) {
    if (start.tid !== main.tid) continue;
    let t = start.args.data.startTime;
    for (const e of events.filter((e) => e.name === "ProfileChunk" && e.id === id && e.pid === main.pid).sort((a, b) => a.ts - b.ts)) {
      const d = e.args.data, p = d.cpuProfile ?? {};
      for (const n of p.nodes ?? []) nodes.set(`${id}/${n.id}`, { ...n.callFrame, zero: true, up: n.parent && `${id}/${n.parent}` });
      (p.samples ?? []).forEach((s, i) => { t += (d.timeDeltas ?? p.timeDeltas ?? [])[i] ?? 0; out.push({ t, n: `${id}/${s}` }); });
    }
  }
  return { nodes, list: out.sort((a, b) => a.t - b.t) };
}
const add = (m, k, v) => k && m.set(k, (m.get(k) ?? 0) + v), top = (m, n, least) => [...m].filter(([, v]) => v >= least).sort((a, b) => b[1] - a[1]).slice(0, n), ms = (us) => (us / 1000).toFixed(us < 9500 ? 1 : 0);

/** The words for one recording. */
export function read(events, { code, all } = {}) {
  const s = stopsOf(events);
  if (!s) return ["  no press in it"];
  const main = s.go, at = (t) => Math.round((t - s.go.ts) / 1000), out = [`  new page moves at ${s.comes ? at(s.comes) : "?"}, all stands at ${at(s.rests)}`];
  const names = new Map(events.filter((e) => e.ph === "M" && e.name === "thread_name").map((e) => [`${e.pid}/${e.tid}`, e.args.name]));
  const threads = Map.groupBy(events.filter((e) => e.ph === "X"), (e) => `${e.pid}/${e.tid}`), own = threads.get(`${main.pid}/${main.tid}`) ?? [];
  const prof = samples(events, main), moving = animations(events, main.pid);
  const lost = (from, to) => s.due.filter((p) => p.is === "lost" && p.at >= from && p.at < to).length;
  if (s.due.length) out.push(`  first picture after ${s.first ? at(s.first) : "?"}, pictures lost: ${lost(s.go.ts, s.comes ?? s.rests)} before the new page moves, ${lost(s.comes ?? s.rests, s.rests)} while it moves, ${lost(s.rests, Infinity)} after it`);
  const pick = all ? s.all.toSorted((a, b) => a.from - b.from) : [...s.all.filter((x) => x.moves).slice(0, 3), ...s.all.filter((x) => !x.moves).slice(0, 3)];
  if (!pick.length) out.push("  no stop over 25 ms");
  for (const x of pick) {
    const self = alone(own, x.from, x.to), roots = self.filter((n) => !n.up), whole = roots.reduce((a, n) => a + Math.min(x.to, n.e.ts + n.e.dur) - Math.max(x.from, n.e.ts), 0);
    const cpu = roots.reduce((a, n) => a + (n.e.tdur ?? n.e.dur) * ((Math.min(x.to, n.e.ts + n.e.dur) - Math.max(x.from, n.e.ts)) / (n.e.dur || 1)), 0);
    const kinds = new Map(), ran = new Map(), forced = new Map();
    for (const n of self) {
      if (!SKIP.test(n.e.name)) add(kinds, n.e.name, n.us);
      if (/^(UpdateLayoutTree|Layout)$/.test(n.e.name)) {
        const st = n.e.args?.beginData?.stackTrace ?? n.e.args?.data?.stackTrace; let up = n.up;
        while (up && !/^(FunctionCall|EvaluateScript|v8.callFunction)$/.test(up.e.name)) up = up.up;
        const who = st?.length ? st.slice(0, 3).map((f) => place(f, code)).join(" < ") : up ? place(up.e.args?.data, code) : "";
        if (who) add(forced, `${n.e.name === "Layout" ? "layout" : "style"} ${n.e.args?.elementCount ?? n.e.args?.beginData?.dirtyObjects ?? ""} from ${who}`, n.us);
      }
    }
    for (let i = 0; i < prof.list.length - 1; i++) {
      const p = prof.list[i]; if (p.t < x.from || p.t > x.to) continue;
      const n = prof.nodes.get(p.n); if (!n || /^\((idle|root|program)\)$/.test(n.functionName)) continue;
      let who = place(n, code); for (let u = n.up, k = 0; u && k < 2; u = prof.nodes.get(u)?.up) { const f = prof.nodes.get(u); if (f?.url) { who += ` < ${place(f, code)}`; k++; } }
      add(ran, who, prof.list[i + 1].t - p.t);
    }
    const others = [...threads].filter(([k]) => k !== `${main.pid}/${main.tid}`).map(([k, l]) => { const a = alone(l, x.from, x.to), m = new Map(); for (const n of a) if (!SKIP.test(n.e.name)) add(m, n.e.name, n.us);
      return [names.get(k) ?? k, a.filter((n) => !n.up).reduce((t, n) => t + n.us + inside(n, a), 0), top(m, 2, 1000)]; }).filter(([, t]) => t > 5000).sort((a, b) => b[1] - a[1]).slice(0, 4);
    const wait = Math.max(0, ...roots.map((n) => Math.min(x.to, n.e.ts + n.e.dur) - Math.max(x.from, n.e.ts))) > 25000;
    const run = moving.filter((a) => a.from >= s.go.ts && a.from < x.to && a.to > x.from);
    out.push(`  ${Math.round(x.ms)} ms at ${at(x.from)}, ${x.moves ? "while it moves" : "after it"}: ${!x.known ? "" : x.lost ? `${x.lost} lost, ` : wait ? "waited for the page, " : `no fault, nothing had changed (${x.same} times), `}page ${ms(whole)} (processor ${ms(cpu)})${run.length ? `, moves: ${[...new Set(run.map((a) => a.name))].slice(0, 5).join(", ")}` : ""}`);
    if (x.known && !x.lost && !wait && !all) continue;
    if (kinds.size && whole > 5000) out.push(`      alone: ${top(kinds, 8, 1000).map(([k, v]) => `${k} ${ms(v)}`).join(", ")}`);
    for (const [k, v] of top(forced, 6, 1000)) out.push(`      ${ms(v)} ${k}`);
    for (const [k, v] of top(ran, 8, 1000)) out.push(`      ${ms(v)} code ${k}`);
    for (const [k, t, l] of others) out.push(`      beside it ${k} ${ms(t)}: ${l.map(([n, v]) => `${n} ${ms(v)}`).join(", ")}`);
  }
  return out;
}
const inside = (n, all) => all.reduce((t, m) => { for (let u = m.up; u; u = u.up) if (u === n) return t + m.us; return t; }, 0);
/** Moves of the page, from their start to their end or the end of the recording. */
function animations(events, pid) {
  const run = new Map(), out = [], last = Math.max(...events.map((e) => e.ts ?? 0));
  for (const e of events.filter((e) => e.name === "Animation" && e.pid === pid).sort((a, b) => a.ts - b.ts)) {
    const id = e.id2?.local ?? e.id2?.global ?? e.id, d = e.args?.data ?? {};
    if (e.ph === "b") run.set(id, { name: d.displayName || d.name || d.type || "?", node: d.nodeName, from: undefined, to: last, begin: e.ts });
    const a = run.get(id); if (!a) continue;
    if (d.state === "running" && a.from === undefined) { a.from = e.ts; out.push(a); }
    if (e.ph === "e" || /^(finished|idle|paused)$/.test(d.state ?? "")) { a.to = e.ts; if (e.ph !== "e") a.from ??= undefined; if (d.state === "paused") run.set(id, { ...a, from: undefined, to: last }); }
  }
  return out.map((a) => ({ ...a, name: `${a.name}${a.node ? ` on ${a.node}` : ""}` }));
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const args = process.argv.slice(2), all = args.includes("--all"), folder = args.find((a) => !a.startsWith("--"));
  if (!folder) { console.log("node scripts/e2e/stops-read.mjs <folder> [--all]"); process.exit(1); }
  for (const f of fs.readdirSync(folder).filter((f) => f.endsWith(".json")).sort()) {
    const { traceEvents, code } = JSON.parse(fs.readFileSync(path.join(folder, f), "utf8"));
    console.log(`\n${f.slice(0, -5).replaceAll("-", " ")}\n${read(traceEvents, { code, all }).join("\n")}`);
  }
}
