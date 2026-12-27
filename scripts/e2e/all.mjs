// The counting of all.sh. Usage: node all.mjs sum|pick|again <folder of the run>
// sum: joins the parts, prints the result, keeps it in result.json. pick: what --again runs. again: tells what fails alone from what fails only beside others.
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { around, COUNT, key } from "./parts.mjs";

const NOT_RUN = "did not run";
const keyOf = (r) => key({ page: r.page, name: r.action });
const short = (why) => why.replace(/\s+/g, " ").slice(0, 300); // the whole reason is in the log and in result.json
const clock = (ms) => `${Math.floor(ms / 60_000)} min ${String(Math.round(ms / 1000) % 60).padStart(2, "0")} s`;

/** What one window wrote: a line per check, and one at the end. */
export function read(text) {
  const lines = text.split("\n").filter(Boolean).flatMap((l) => { try { return [JSON.parse(l)]; } catch { return []; } }); // a last line cut in half
  const end = lines.find((l) => l.done);
  return { rows: lines.filter((l) => !l.done), done: !!end, ms: end?.ms ?? lines.reduce((n, l) => n + l.ms, 0) };
}

/** One row per check of `all`, and what is wrong with the run itself: a check that ran in no part, in two, or that nobody knows. */
export function join(all, runs) {
  const faults = [], ran = new Map(), known = new Set(all.map(key));
  for (const r of runs) {
    if (!r.done) faults.push(`Part ${r.part} stopped before its end.`);
    for (const x of r.rows) (ran.get(keyOf(x)) ?? ran.set(keyOf(x), []).get(keyOf(x))).push({ ...x, part: r.part });
  }
  for (const [k, v] of ran) {
    if (!known.has(k)) faults.push(`Not in the list: ${k}`);
    if (v.length > 1) faults.push(`Ran ${v.length} times, in part ${v.map((x) => x.part).join(" and ")}: ${k}`);
  }
  const rows = all.map((s) => { const v = ran.get(key(s)) ?? []; return v.find((x) => !x.pass) ?? v[0] ?? { page: s.page, action: s.name, pass: false, why: NOT_RUN, ms: 0, part: s.part }; });
  for (const part of new Set(rows.filter((r) => r.why === NOT_RUN).map((r) => r.part))) {
    const v = rows.filter((r) => r.part === part && r.why === NOT_RUN);
    faults.push(`Part ${part} left out ${v.length} ${v.length === 1 ? "check" : "checks"}, first: ${keyOf(v[0])}`);
  }
  return { rows, faults };
}

/** The checks to run again: every page with a failed check, and what those need. */
export const pick = (all, last) => around(all, last.filter((r) => !r.pass).map(keyOf)).map(key);

/** Each check that failed in the last run, and each that fails now. */
export function compare(last, now) {
  const was = new Map(last.map((r) => [keyOf(r), r])), is = new Map(now.map((r) => [keyOf(r), r]));
  const lines = [];
  for (const r of last) if (!r.pass) {
    const n = is.get(keyOf(r));
    lines.push({ key: keyOf(r), part: r.part, how: !n?.pass ? "FAIL" : r.why === NOT_RUN ? "now passed" : r.part ? "only with others" : "passes this time", why: n && !n.pass ? n.why : r.why });
  }
  for (const r of now) if (!r.pass && was.get(keyOf(r))?.pass) lines.push({ key: keyOf(r), part: was.get(keyOf(r)).part, how: "FAIL", why: `${r.why} (passed in the last run)` });
  return lines;
}

function main(what, dir) {
  const at = (n) => path.join(dir, n), json = (p) => JSON.parse(fs.readFileSync(p, "utf8"));
  const RESULT = process.env.E2E_RESULT ?? path.join(path.dirname(fileURLToPath(import.meta.url)), "result.json");
  const all = json(at("all.json"));
  const part = (n) => ({ part: n, ...read(fs.existsSync(at(`part-${n}.jsonl`)) ? fs.readFileSync(at(`part-${n}.jsonl`), "utf8") : "") });
  if (what === "sum") {
    const runs = Array.from({ length: COUNT }, (_, i) => part(i + 1)), { rows, faults } = join(all, runs), bad = rows.filter((r) => !r.pass && r.why !== NOT_RUN);
    for (const r of bad) console.log(`FAIL part ${r.part} | ${keyOf(r)} | ${short(r.why)}`);
    for (const r of runs) console.log(`Part ${r.part}: ${r.rows.filter((x) => x.pass).length}/${all.filter((s) => s.part === r.part).length} passed, ${clock(r.ms)}`);
    for (const f of faults) console.log("ERROR " + f);
    console.log(`\n${rows.filter((r) => r.pass).length}/${rows.length} passed, ${bad.length} failed`);
    fs.writeFileSync(RESULT, JSON.stringify(rows, null, 1));
    const pages = {}; for (const r of rows) { const p = (pages[`part ${r.part} ${r.page}`] ??= [0, 0]); p[0] += r.ms; p[1]++; } // to even out the parts
    fs.writeFileSync(at("times.txt"), Object.entries(pages).sort((a, b) => b[1][0] - a[1][0]).map(([p, [ms, n]]) => `${String(Math.round(ms / 1000)).padStart(4)} s ${String(n).padStart(3)} checks  ${p}\n`).join(""));
    return faults.length ? 2 : bad.length ? 1 : 0;
  }
  if (!fs.existsSync(RESULT)) { console.log("There is no last run."); return 2; }
  const last = json(RESULT);
  if (what === "pick") {
    const keys = pick(all, last);
    if (!keys.length) { console.log("Nothing failed in the last run."); return 0; }
    console.log(`${last.filter((r) => !r.pass).length} failed. Running ${keys.length} checks of their pages in one window. Log: ${at("part-1.log")}`);
    fs.writeFileSync(at("pick.json"), JSON.stringify(keys));
    return 0;
  }
  // again
  const want = new Set(json(at("pick.json"))), run = part(1), { rows, faults } = join(all.filter((s) => want.has(key(s))), [run]), lines = compare(last, rows);
  for (const l of lines) console.log(`${l.how}${l.part ? ` | part ${l.part}` : ""} | ${l.key} | ${short(l.why)}`);
  for (const f of faults) console.log("ERROR " + f);
  const n = (how) => lines.filter((l) => l.how === how).length, others = n("only with others") + n("passes this time");
  console.log(`\n${rows.filter((r) => r.pass).length}/${rows.length} passed alone, ${clock(run.ms)}. ${n("FAIL")} fail alone too, ${others} passed only now`);
  return faults.length ? 2 : n("FAIL") ? 1 : others ? 3 : 0;
}
if (process.argv[1] && fs.realpathSync(process.argv[1]) === fs.realpathSync(fileURLToPath(import.meta.url))) process.exit(main(process.argv[2], process.argv[3]));
