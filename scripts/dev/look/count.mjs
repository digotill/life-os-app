// What the user marked, as numbers: no name, no path, no picture. Only the groups of things say their name, as those names are the app's own.
//   node scripts/dev/look/count.mjs <folder>
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { read } from "./serve.mjs";

export function count(sets, marks) {
  const says = [], part = (n, of) => `${n} of ${of}${of ? ` (${Math.round((n / of) * 1000) / 10}%)` : ""}`;
  for (const s of sets) {
    const m = marks[s.kind] ?? {}, seen = s.groups.filter((g) => m[g.id]?.seen);
    const wrong = (g) => new Set((m[g.id]?.wrong ?? []).filter((w) => g.photos.some((p) => p.id === w))).size;
    const all = seen.reduce((n, g) => n + g.photos.length, 0), bad = seen.reduce((n, g) => n + wrong(g), 0);
    says.push(`${s.kind}: ${seen.length} of ${s.groups.length} groups seen, wrong ${part(bad, all)}, groups with a wrong one ${part(seen.filter(wrong).length, seen.length)}`);
    seen.forEach((g, i) => wrong(g) && says.push(`  ${s.kind === "things" ? g.title : `group ${i + 1}`}: wrong ${part(wrong(g), g.photos.length)}`));
    // Would another limit have helped? How near the wrong ones were to the middle of their group, and what a limit there would cost.
    const near = seen.flatMap((g) => g.photos.filter((p) => p.near !== undefined).map((p) => ({ near: p.near, wrong: m[g.id].wrong.includes(p.id) }))), bad1 = near.filter((p) => p.wrong), good = near.filter((p) => !p.wrong);
    if (bad1.length) for (const at of [0.35, 0.4, 0.45, 0.5, 0.55]) says.push(`  a limit of ${at.toFixed(2)} leaves out ${part(bad1.filter((p) => p.near < at).length, bad1.length)} wrong and ${part(good.filter((p) => p.near < at).length, good.length)} right`);
    const told = (s.pairs ?? []).filter((p) => m.pairs?.[p.id]);
    if (s.pairs?.length) says.push(`  the same person in two groups: ${part(told.filter((p) => m.pairs[p.id] === "same").length, told.length)} pairs, ${s.pairs.length - told.length} not answered`);
    for (const [v, t] of [["same", "the same person"], ["other", "two people"]]) { const l = told.filter((p) => m.pairs[p.id] === v && p.near !== undefined).map((p) => p.near.toFixed(2)); if (l.length) says.push(`  nearness of pairs that are ${t}: ${l.join(", ")}`); }
  }
  return says;
}

if (process.argv[1] && fs.realpathSync(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const dir = process.argv[2], f = path.join(dir, "marks.json");
  console.log(fs.existsSync(f) ? count(read(dir), JSON.parse(fs.readFileSync(f, "utf8"))).join("\n") : "Nothing is marked yet.");
}
