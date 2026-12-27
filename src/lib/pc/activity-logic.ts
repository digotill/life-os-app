// PC > Activity: which rows show and in what order, the last minute of each number, and how numbers read.
// No Tauri or $lib imports, so `npm test` runs it.

export type By = "mem" | "cpu" | "disk" | "gpu";
export type Row = {
  key: string; /** its picture, when it was read before */ icon: string | null; name: string; kind: "app" | "windows" | "life" | "other"; part: "" | "service" | "admin"; tool: boolean;
  /** percent */ cpu: number; /** bytes */ mem: number; /** bytes in a second */ disk: number; /** percent */ gpu: number;
  count: number; /** it may be ended */ end: boolean; /** it was asked to close so many ms ago */ asked: number | null; /** so many of its programs end when it is forced */ ends: number;
};
export type Battery = { percent: number; plugged: boolean; charging: boolean; watts: number | null; /** seconds */ left: number | null };
export type Now = {
  cpu: number; cpu_name: string; mem: number; mem_total: number; disk: number | null; disk_read: number; disk_write: number;
  net_down: number; net_up: number; gpu: number | null; gpu_name: string; battery: Battery | null; rows: Row[] | null;
};

export const SORTS: { v: By; label: string }[] = [{ v: "mem", label: "Memory" }, { v: "cpu", label: "Processor" }, { v: "disk", label: "Disk" }, { v: "gpu", label: "Graphics" }];
export const EIGHT = 8;
/** So long a row must be the larger one before it takes the other's place, and so long one that is gone or small keeps its own. */
export const HOLD = 3000;

/** The rows in a calm order. A row passes another only after it was the larger one for three seconds without a break. */
export class Order {
  private order: string[] = [];
  private rows = new Map<string, Row>();
  private gone = new Map<string, number>(); // since when it is not in the answer
  private since = new Map<string, number>(); // "a b": since when b, which stands lower, is larger than a
  private by: By | null = null;

  /** One answer more. The first eight, with Windows apart. */
  step(all: Row[], by: By, now: number): { rows: Row[]; windows: Row | null } {
    const next = new Map(all.filter((r) => r.kind !== "windows").map((r) => [r.key, r]));
    for (const [key, r] of next) {
      const old = this.rows.get(key);
      // Half of the old number stays: one busy second does not throw a bar about.
      this.rows.set(key, old && !this.gone.has(key) ? { ...r, cpu: (old.cpu + r.cpu) / 2, disk: (old.disk + r.disk) / 2, gpu: (old.gpu + r.gpu) / 2 } : r);
      this.gone.delete(key);
      if (!old) this.order.push(key);
    }
    for (const [key, r] of this.rows) {
      if (next.has(key)) continue;
      const from = this.gone.get(key) ?? now;
      this.gone.set(key, from);
      // One that was asked to close is gone because it did.
      if (r.asked !== null || now - from >= HOLD) this.drop(key);
    }
    // Another sort was chosen, or it is the first answer: at once.
    if (this.by !== by) { this.by = by; this.since.clear(); this.order.sort((a, b) => this.more(b, a)); }
    else this.pass(now);
    return { rows: this.order.slice(0, EIGHT).map((k) => this.rows.get(k)!), windows: all.find((r) => r.kind === "windows") ?? null };
  }

  private drop(key: string) {
    this.rows.delete(key); this.gone.delete(key);
    this.order = this.order.filter((k) => k !== key);
    for (const pair of this.since.keys()) if (pair.split("\n").includes(key)) this.since.delete(pair);
  }
  /** Over zero: `a` is the larger one. The same number: the one with more memory. */
  private more(a: string, b: string) { const x = this.rows.get(a)!, y = this.rows.get(b)!; return x[this.by!] - y[this.by!] || x.mem - y.mem; }
  private pass(now: number) {
    const o = this.order;
    for (let i = 0; i < o.length; i++) for (let j = i + 1; j < o.length; j++) {
      const pair = `${o[i]}\n${o[j]}`;
      if (this.more(o[j], o[i]) > 0) { if (!this.since.has(pair)) this.since.set(pair, now); } else this.since.delete(pair);
    }
    for (let i = 1; i < o.length; i++) for (let j = i; j > 0; j--) {
      const pair = `${o[j - 1]}\n${o[j]}`, from = this.since.get(pair);
      if (from === undefined || now - from < HOLD) break;
      this.since.delete(pair);
      [o[j - 1], o[j]] = [o[j], o[j - 1]];
    }
  }
}

/** How long each bar is, 0 to 1. The longest is the largest row, but a small number never fills the line. */
export function bars(rows: Row[], windows: Row | null, by: By): (r: Row) => number {
  const most = Math.max({ mem: 1e9, cpu: 10, disk: 10e6, gpu: 10 }[by], ...[...rows, ...(windows ? [windows] : [])].map((r) => r[by]));
  return (r) => Math.min(1, r[by] / most);
}

/** So many pictures in a second while something glides here. The lines and the bars take the same ones, so the bars ask for none of their own. */
export const BEAT = 30;
/** A soft end in `n` stairs, for a move of `n` pictures. */
export const stairs = (n: number) => `linear(${Array.from({ length: n }, (_, k) => `${+(1 - (1 - (k + 1) / n) ** 4).toFixed(5)} ${+((k / n) * 100).toFixed(3)}% ${+(((k + 1) / n) * 100).toFixed(3)}%`).join(", ")})`;
/** Where a bar stands, in percent. Steps of a fifth: less than a pixel on any screen is no reason to move it. */
export const slide = (share: number) => Math.round((share - 1) * 500) / 5;

export const LAST = 60;
/** The last minute, one number for each second. `null`: nothing was measured then. The newest is at the end. */
export type Line = (number | null)[];
/** One number more. `gap`: whole seconds that were missed before it, such as while the window was small. */
export function add(line: Line, v: number | null, gap = 0): Line {
  const next = [...line, ...Array.from({ length: Math.min(LAST + 1, Math.max(0, gap)) }, () => null), v];
  return next.slice(-(LAST + 2)); // one is still outside on the right, and one leaves on the left
}

const f = (n: number) => +n.toFixed(2);
/** The line as an SVG path, in a box `LAST + 1` wide and 100 high. Each piece needs only its own two ends, so what is drawn never
    changes its shape when a new number comes. `area` closes it to the floor. */
export function path(line: Line, most: number, area = false): string {
  let out = "", run: [number, number][] = [];
  const end = () => {
    if (run.length === 1) run.push([run[0][0] + 0.01, run[0][1]]);
    if (run.length) {
      const [first, last] = [run[0], run[run.length - 1]];
      let d = `M${f(first[0])} ${f(first[1])}`;
      for (let i = 1; i < run.length; i++) { const [a, b] = [run[i - 1], run[i]], m = f((a[0] + b[0]) / 2); d += `C${m} ${f(a[1])} ${m} ${f(b[1])} ${f(b[0])} ${f(b[1])}`; }
      out += area ? `${d}L${f(last[0])} 100L${f(first[0])} 100Z` : d;
    }
    run = [];
  };
  const from = LAST + 1 - (line.length - 1);
  line.forEach((v, i) => { if (v === null) end(); else run.push([from + i, 100 - Math.min(1, Math.max(0, v / most)) * 100]); });
  end();
  return out;
}

/** A round number a little over the largest one, so the scale of the network stands still most of the time. */
export function scale(...lines: Line[]): number {
  const most = Math.max(100e3, ...lines.flat().map((v) => v ?? 0));
  const ten = 10 ** Math.floor(Math.log10(most));
  return [1, 2, 5, 10].map((n) => n * ten).find((n) => n >= most * 1.05) ?? 20 * ten;
}

/** What a number at a place of the drawn line was: `x` from 0 on the left to 1 on the right. */
export function at(line: Line, x: number): { ago: number; value: number | null } {
  const ago = Math.round((1 - Math.min(1, Math.max(0, x))) * LAST);
  return { ago, value: line[line.length - 1 - ago] ?? null };
}

// ---- Words ----

export const percent = (n: number) => `${n > 0 && n < 1 ? "<1" : Math.round(n)}%`;
const cut = (n: number) => (n >= 100 || n >= 10 && n % 1 < 0.05 ? String(Math.round(n)) : n.toFixed(1));
/** Room in memory or on a disk, as Windows counts it. */
export function room(n: number): string {
  const [k, unit] = n >= 1024 ** 4 ? [1024 ** 4, "TB"] : n >= 1024 ** 3 ? [1024 ** 3, "GB"] : n >= 1024 ** 2 ? [1024 ** 2, "MB"] : [1024, "KB"];
  const v = n / k;
  return unit === "GB" || unit === "TB" ? `${cut(v)} ${unit}` : `${n > 0 ? Math.max(1, Math.round(v)) : 0} ${unit}`;
}
/** Bytes in a second, in two parts: the number is large and the unit small. */
export function speed(n: number): [string, string] {
  if (n >= 999_500) return [cut(n / 1e6), "MB/s"];
  return [String(n < 1000 ? 0 : Math.round(n / 1e3)), "KB/s"];
}
export const speeds = (n: number) => speed(n).join(" ");
export const value = (r: Row, by: By) => (by === "mem" ? room(r.mem) : by === "disk" ? speeds(r.disk) : percent(r[by]));

/** "2 h 10 min", "8 min". */
export function lasts(s: number): string {
  const m = Math.max(1, Math.round(s / 60));
  return m < 60 ? `${m} min` : m % 60 ? `${Math.floor(m / 60)} h ${m % 60} min` : `${m / 60} h`;
}
/** What the battery does now, in one line. */
export function charge(b: Battery): string {
  const watts = b.watts === null ? "" : `${b.watts < 10 ? b.watts.toFixed(1) : Math.round(b.watts)} W`;
  if (!b.plugged) return [watts, b.left === null ? "On battery" : `${lasts(b.left)} left`].filter(Boolean).join(", ");
  if (b.charging) return [watts, b.left === null ? "Charging" : `full in ${lasts(b.left)}`].filter(Boolean).join(", ");
  return b.percent >= 99 ? "Full" : "Plugged in";
}

/** One sentence for the top of the page. */
export function sentence(n: Now): string {
  const busy = [n.cpu >= 70 && "the processor", n.mem / n.mem_total >= 0.88 && "the memory", (n.disk ?? 0) >= 80 && "the disk", (n.gpu ?? 0) >= 80 && "the graphics chip"].filter(Boolean) as string[];
  if (!busy.length) return "Nothing is busy. These apps use the most.";
  const list = busy.length === 1 ? busy[0] : `${busy.slice(0, -1).join(", ")} and ${busy[busy.length - 1]}`;
  return `${list[0].toUpperCase()}${list.slice(1)} ${busy.length === 1 ? "is" : "are"} busy. These apps use the most.`;
}

/** What a row offers: nothing, "end", "wait" while the app may still close, or "force". */
export const offers = (r: Row): "" | "end" | "wait" | "force" => (!r.end ? "" : r.asked === null ? "end" : r.asked >= 5000 ? "force" : "wait");
/** What the question says before an app is forced. */
export const loses = (r: Row) => `${r.ends === 1 ? "1 program ends" : `${r.ends} programs end`}. What is not saved in it is lost.`;
