// PC > Activity: which apps show and in what order, the last minute of each number, and how numbers read.
// No Tauri or $lib imports, so `npm test` runs it.

export type By = "mem" | "cpu" | "disk" | "gpu";
export type Row = {
  key: string; /** its picture, when it was read before */ icon: string | null; name: string; kind: "app" | "life" | "other" | "windows"; part: "" | "service" | "admin"; tool: boolean;
  /** percent */ cpu: number; /** bytes */ mem: number; /** bytes in a second */ disk: number; /** percent */ gpu: number;
  count: number; /** it may be asked to close */ end: boolean; /** it may be ended at once, after a question */ kill?: boolean; /** the same, with an administrator */ admin?: boolean; /** it was asked to close so many ms ago */ asked: number | null; /** so many of its programs end when it is forced */ ends: number;
};
export type Battery = { percent: number; plugged: boolean; charging: boolean; watts: number | null; /** seconds */ left: number | null };
export type Now = {
  cpu: number; cpu_name: string; mem: number; mem_total: number; disk: number | null; disk_read: number; disk_write: number;
  net_down: number; net_up: number; gpu: number | null; gpu_name: string; battery: Battery | null; rows: Row[] | null;
  sums?: Record<"apps" | "windows" | "back", Sum>; /** what runs behind the apps, and what Windows is made of: only when asked for */ back?: Row[]; windows?: Row[];
};
export type Sum = Record<By, number> & { count: number };

/** What the apps can be sorted by, as columns. */
export const COLS: { v: By; label: string }[] = [{ v: "mem", label: "Memory" }, { v: "cpu", label: "Processor" }, { v: "gpu", label: "Graphics" }, { v: "disk", label: "Disk" }];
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

  /** One answer more. The first eight, or as many as asked for. */
  step(all: Row[], by: By, now: number, most = EIGHT): Row[] {
    const next = new Map(all.map((r) => [r.key, r]));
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
    return this.order.slice(0, most).map((k) => this.rows.get(k)!);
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

const LEAST = { mem: 1e9, cpu: 10, disk: 10e6, gpu: 10 };
/** How strong the tint behind a number is, 0 to 1: beside the largest one of its column, and a small number never stands out. */
export const tint = (rows: Row[], r: Row, by: By) => Math.round(Math.min(1, r[by] / Math.max(LEAST[by], ...rows.map((x) => x[by]))) * 20) / 20;

/** So many steps of two seconds are the last minute. */
export const LAST = 30;
/** The last minute, one number for each step. `null`: nothing was measured then. The newest is at the end. */
export type Line = (number | null)[];
/** One number more. `gap`: steps that were missed before it, such as while the window was small. */
export const add = (line: Line, v: number | null, gap = 0): Line => [...line, ...Array.from({ length: Math.min(LAST, Math.max(0, gap)) }, () => null), v].slice(-(LAST + 1));

const f = (n: number) => +n.toFixed(2);
/** The line as an SVG path, in a box `LAST` wide and 100 high, the newest on the right. `area` closes it to the floor. */
export function path(line: Line, most: number, area = false): string {
  let out = "", run: [number, number][] = [];
  const end = () => {
    if (run.length > 1) {
      let d = `M${f(run[0][0])} ${f(run[0][1])}`;
      for (let i = 1; i < run.length; i++) { const [a, b] = [run[i - 1], run[i]], m = f((a[0] + b[0]) / 2); d += `C${m} ${f(a[1])} ${m} ${f(b[1])} ${f(b[0])} ${f(b[1])}`; }
      out += area ? `${d}L${f(run[run.length - 1][0])} 100L${f(run[0][0])} 100Z` : d;
    }
    run = [];
  };
  const from = LAST - (line.length - 1);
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
/** The chip without its maker, so it fits: "Ryzen 7 7840U". */
export const chip = (name: string) => name.replace(/^(AMD|Intel|NVIDIA|Qualcomm) (Core |GeForce )?/, "");
/** What the battery does now, in a few words. */
export const charge = (b: Battery): string => (!b.plugged ? (b.left === null ? "On battery" : `${lasts(b.left)} left`) : b.charging ? (b.left === null ? "Charging" : `Full in ${lasts(b.left)}`) : b.percent >= 99 ? "Full" : "Plugged in");

const FULL = { cpu: 70, mem: 88, disk: 80, gpu: 80 };
/** What is busy now. One that was busy stays so until it has calmed down, so the word at the top does not flicker. */
export function busy(n: Now, was: By[]): By[] {
  const share = { cpu: n.cpu, mem: (n.mem / n.mem_total) * 100, disk: n.disk ?? 0, gpu: n.gpu ?? 0 };
  return (Object.keys(FULL) as By[]).filter((k) => share[k] >= FULL[k] - (was.includes(k) ? (k === "mem" ? 4 : 20) : 0));
}

/** What a row offers: nothing, "end", "wait" while the app may still close, or "force". "sure" ends at once, so it asks first: no window to ask, or work that no
    window shows, or Life OS itself. `more`: he pressed "End more tasks", so what needs an administrator has its button too. */
export const offers = (r: Row, more = false): "" | "end" | "sure" | "wait" | "force" => (r.kind === "life" ? "sure" : r.end ? (r.asked === null ? "end" : r.asked >= 5000 ? "force" : "wait") : r.kill || (more && r.admin) ? "sure" : "");
/** What the question says before a row ends at once. */
export const sure = (r: Row) => (r.kind === "life" ? "It saves first. The pill, its keys and its reminders stop too, until you open it again." : `What is not saved in it is lost.${r.admin ? " Windows asks for your yes." : ""}`);
/** The parts of the bar: who uses how much of what the apps are sorted by. The memory has a rest that is free, and the disk is seen beside itself. */
export function shares(n: Now, by: By): { id: "apps" | "windows" | "back" | "free"; label: string; value: string; far: number }[] {
  const s = n.sums;
  if (!s) return [];
  const say = (v: number) => (by === "mem" ? room(v) : by === "disk" ? speeds(v) : percent(v)), used = s.apps[by] + s.windows[by] + s.back[by];
  const whole = by === "mem" ? Math.max(n.mem_total, used) : by === "disk" ? Math.max(used, 1) : Math.max(100, used);
  const of = (id: "apps" | "windows" | "back", label: string) => ({ id, label, value: say(s[id][by]), far: s[id][by] / whole });
  return [of("apps", "Apps"), of("windows", "Windows"), of("back", "Background"), ...(by === "mem" ? [{ id: "free" as const, label: "Free", value: say(whole - used), far: (whole - used) / whole }] : [])];
}
/** What the question says before an app is forced. */
export const loses = (r: Row) => `${r.ends === 1 ? "1 program ends" : `${r.ends} programs end`}. What is not saved in it is lost.`;
