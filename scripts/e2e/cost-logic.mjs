// What cost.mjs read from Windows, added up for one program and all that it started.
const one = (n) => Math.round(n * 10) / 10, MB = 1048576;

/** `r`: ms between the two looks, the processes at each, and the counters of the graphics chip with their owner in the name ("pid_12_..."). */
export function costOf(r, exe) {
  const same = (x) => (x ?? "").toLowerCase() === exe.toLowerCase(), mine = new Set(r.to.filter((p) => same(p.exe)).map((p) => p.id));
  if (!mine.size && r.to.length) return { error: "it does not run" };
  for (let n = 0; n !== mine.size;) { n = mine.size; for (const p of r.to) if (mine.has(p.parent)) mine.add(p.id); }
  const was = new Map(r.from.map((p) => [p.id, p.ms])), names = new Map(r.to.map((p) => [p.id, p.name])), others = {};
  const parts = r.to.filter((p) => mine.has(p.id)).map((p) => ({ name: p.name, kind: p.kind ?? "", cpu: one((100 * (p.ms - (was.get(p.id) ?? p.ms))) / r.ms), MB: Math.round(p.bytes / MB), ramMB: Math.round((p.ram ?? 0) / MB) }));
  const sum = (l, of) => l.reduce((s, x) => s + of(x), 0), idOf = (c) => +/^pid_(\d+)_/.exec(c.of)?.[1];
  for (const c of r.gpu) if (!mine.has(idOf(c))) { const k = names.get(idOf(c)) ?? "?"; others[k] = one((others[k] ?? 0) + c.n); }
  // The scan is a program of its own, a copy of Life OS in another folder.
  const scan = r.to.find((p) => p.name === "life-os-scan.exe");
  return {
    ...(scan && { scanMB: Math.round(scan.bytes / MB) }),
    cpu: one(sum(parts, (p) => p.cpu)), gpu: one(sum(r.gpu.filter((c) => mine.has(idOf(c))), (c) => c.n)),
    MB: sum(parts, (p) => p.MB), ramMB: sum(parts, (p) => p.ramMB), chipMB: Math.round(sum(r.chip.filter((c) => mine.has(idOf(c))), (c) => c.n) / MB),
    others: Object.fromEntries(Object.entries(others).sort((a, b) => b[1] - a[1]).slice(0, 4)), parts,
  };
}

/** MB that a part may ask for. One is for the drawing and one for the scan. */
export const LIMITS = { drawing: 800, page: 500, scan: 500 };
/** One line for each part above its limit. */
export function tooMuch(c) {
  const most = (kind) => Math.max(0, ...(c.parts ?? []).filter((p) => p.kind === kind).map((p) => p.MB));
  const has = { drawing: most("gpu-process"), page: most("renderer"), scan: c.scanMB ?? 0 };
  return Object.keys(LIMITS).filter((k) => has[k] > LIMITS[k]).map((k) => `${k} ${has[k]} MB, ${LIMITS[k]} at most`);
}
