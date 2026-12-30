// The gym's own rules, one lift at a time. No imports: node tests read this file.
type Ticked = { sets: { done: boolean }[] };
/** A warm-up counts for nothing, the other two like a plain set. gym.rs writes them as "warm-up", "failure" and "drop". */
export type Kind = "warm" | "fail" | "drop";
type Load = { kg: number; reps: number; /** held for so long, then reps is 0 */ secs?: number; kind?: Kind };
/** The words of a set that is not a plain one. */
export const KINDS: Record<Kind, string> = { warm: "Warm-up", fail: "To failure", drop: "Drop set" };
export const clock = (secs: number) => (secs >= 3600 ? `${Math.floor(secs / 3600)}:${String(Math.floor((secs % 3600) / 60)).padStart(2, "0")}` : `${Math.floor(secs / 60)}`) + `:${String(secs % 60).padStart(2, "0")}`;
export const isWarm = (s: { kind?: string }) => s.kind === "warm";
/** Without the warm-ups, unless there is nothing else. */
const hard = <S extends Load>(sets: S[]) => { const h = sets.filter((s) => !isWarm(s)); return h.length ? h : sets; };

export const same = (a: string, b: string) => a.trim().toLowerCase() === b.trim().toLowerCase();
/** Epley's estimated one-rep max; the same formula gym.rs uses for records. */
export const e1rm = (s: Load) => s.kg * (1 + s.reps / 30);

/** Which of two sets is the better one: over 0 when it is `a`. */
export const beats = (a: Load, b: Load) => e1rm(a) - e1rm(b) || (a.secs ?? 0) - (b.secs ?? 0) || a.reps - b.reps;

/** A set in words: "80 kg × 5", or "bw × 12" without a weight, and "0:45" or "10 kg × 0:45" for a time. */
export const setText = (s: Load) => { const on = s.kg ? `${Math.round(s.kg * 100) / 100} kg` : ""; return s.secs ? [on, clock(s.secs)].filter(Boolean).join(" × ") : `${on || "bw"} × ${s.reps}`; };
/** All sets of a lift in a few words: "3 × 8, 70 kg", or "3 sets, up to 70 kg" when they differ. */
export function setsText(all: Load[]) {
  const sets = hard(all);
  if (!sets.length) return "";
  const top = Math.max(...sets.map((s) => s.kg)), on = top ? `${Math.round(top * 100) / 100} kg` : "";
  if (sets.every((s) => s.reps === sets[0].reps && s.kg === sets[0].kg && s.secs === sets[0].secs)) return [`${sets.length} × ${sets[0].secs ? clock(sets[0].secs) : sets[0].reps}`, on].filter(Boolean).join(", ");
  return `${sets.length} sets${on ? `, up to ${on}` : ""}`;
}
/** All sets of a lift in one workout, also when the lift stands there twice: heavy first, light at the end. */
export const setsOf = <S extends Load>(s: { exercises: { name: string; sets: S[] }[] }, name: string) => s.exercises.filter((e) => same(e.name, name)).flatMap((e) => e.sets);
/** How strong a lift was in each of its last `n` workouts, oldest first: the best one-rep max, or the most reps without a weight. */
export function climb(sessions: { exercises: { name: string; sets: Load[] }[] }[], name: string, n = 8) {
  const top = (sets: Load[]) => Math.max(...hard(sets).map((s) => (s.kg ? e1rm(s) : s.secs ?? s.reps)));
  return sessions.flatMap((s) => { const sets = setsOf(s, name); return sets.length ? [top(sets)] : []; }).slice(-n);
}

/** The lift in view: the one picked, else the first with a set left to tick. */
export function liftAt(lifts: Ticked[], picked?: number) {
  const first = lifts.findIndex((l) => l.sets.some((s) => !s.done));
  const i = picked ?? (first < 0 ? lifts.length - 1 : first);
  return Math.max(0, Math.min(i, lifts.length - 1));
}

/** The sessions before workout `n` of `date`; one that is not saved yet comes after all others of its day. */
export function before<T extends { date: string; n?: number }>(sessions: T[], date: string, n?: number): T[] {
  return sessions.filter((s) => s.date < date || (s.date === date && (s.n ?? 0) < (n ?? Infinity)));
}

type Done = { kg: number; reps: number; secs?: number; done?: boolean };
type Workout<S> = { date: string; n?: number | null; routine: string; exercises: { name: string; sets: S[] }[] };
/** The number a workout is saved with, null for a new one. One that an older version left open does not say: when it holds all sets of a saved one of its day, it is that one. */
export function numberOf(d: Workout<Done>, sessions: Workout<Done>[]) {
  if ("n" in d) return d.n;
  const key = (s: string) => s.trim().toLowerCase();
  const sets = (w: Workout<Done>) => w.exercises.flatMap((e) => e.sets.filter((s) => s.done !== false).map((s) => `${key(e.name)} ${s.kg} ${s.secs ?? s.reps}`));
  const has = (all: string[], some: string[]) => some.every((s) => { const i = all.indexOf(s); if (i >= 0) all.splice(i, 1); return i >= 0; });
  return sessions.find((s) => s.date === d.date && key(s.routine) === key(d.routine) && has(sets(d), sets(s)))?.n;
}

/** Takes off the last set that is not ticked. A ticked set is never lost this way. */
export function dropSet(sets: { done: boolean }[]) {
  const i = sets.findLastIndex((s) => !s.done);
  if (i >= 0) sets.splice(i, 1);
}

/** A typed weight: "62,5" and "62.5 kg" are 62.5. Nothing, a word, a minus or over 999 kg keeps the old one. */
export function typedKg(text: string, old: number) {
  const t = text.trim().toLowerCase().replace(/\s*kg$/, "").replace(",", ".");
  const n = /^(\d+\.?\d*|\.\d+)$/.test(t) ? Number(t) : NaN;
  return n <= 999 ? Math.round(n * 100) / 100 : old;
}
/** Typed reps: a whole number from 1 to 100, else the old one. */
export function typedReps(text: string, old: number) {
  const t = text.trim(), n = /^\d+$/.test(t) ? Number(t) : NaN;
  return n >= 1 && n <= 100 ? n : old;
}

/** A typed time: "45", "1:30" or "2 min", ten hours at most, else the old one. */
export function typedSecs(text: string, old: number) {
  const m = /^(?:(\d+):([0-5]\d)|(\d+)\s*(m|min)|(\d+)\s*(?:s|sec)?)$/.exec(text.trim().toLowerCase());
  const n = m ? (m[1] ? +m[1] * 60 + +m[2] : m[3] ? +m[3] * 60 : +m[5]) : 0;
  return n >= 1 && n <= 36_000 ? n : old;
}

type Turn = { sets: { done: boolean; kind?: Kind }[]; superset?: boolean };
/** The first and the last exercise that are done in turns with this one: itself alone without a superset. */
export function turnsOf(all: { superset?: boolean }[], i: number): [number, number] {
  let a = i, b = i;
  while (a > 0 && all[a - 1].superset) a--;
  while (b < all.length - 1 && all[b].superset) b++;
  return [a, b];
}
/** What follows a set that was ticked: the exercise to go to, and whether there is a rest first. In a superset the next one comes at once
    and the rest after the last of a round; before a drop set there is none. */
export function afterSet(all: Turn[], i: number, set: number): { next: number; rest: boolean } {
  const left = (k: number) => all[k].sets.some((s) => !s.done), [a, b] = turnsOf(all, i);
  if (all[i].sets.slice(set + 1).find((s) => !s.done)?.kind === "drop") return { next: i, rest: false };
  for (let k = i + 1; k <= b; k++) if (left(k)) return { next: k, rest: false };
  for (let k = a; k <= i; k++) if (left(k)) return { next: k, rest: true };
  return { next: Math.min(b + 1, all.length - 1), rest: true };
}

/** The next weight, when every hard set of last time had all the reps of the plan at one weight, else 0: 2.5 kg more, and 1 kg for what is light. */
export function moreKg(last: Load[], plan: { reps: number }[]) {
  const did = last.filter((s) => s.kind !== "warm" && s.kind !== "drop"), kg = did[0]?.kg ?? 0;
  if (!kg || did.length < Math.max(2, plan.length) || did.some((s, i) => s.secs || s.kg !== kg || s.reps < (plan[i] ?? plan.at(-1))?.reps)) return 0;
  return Math.round((kg + (kg < 15 ? 1 : 2.5)) * 100) / 100;
}

/** The lifts of a workout that is opened: the routine's plan with the saved sets ticked in it, then what was saved
    beside the plan. A lift that stands twice takes the saved sets of one entry each, so none is lost. */
export function fillWorkout<P extends { name: string; sets: Load[] }>(plan: P[], saved: { name: string; sets: Load[]; superset?: boolean }[]) {
  const left = [...saved];
  const set = (s: Load, done: boolean) => ({ kg: s.kg, reps: s.reps, ...(s.secs ? { secs: s.secs } : {}), ...(s.kind ? { kind: s.kind } : {}), done });
  const out = plan.map((p) => {
    const i = left.findIndex((e) => same(e.name, p.name));
    const was = i < 0 ? null : left.splice(i, 1)[0], did = was?.sets ?? [];
    return { ...p, ...(was?.superset ? { superset: true } : {}), sets: [...did.map((s) => set(s, true)), ...p.sets.slice(did.length).map((s) => set(s, false))] };
  });
  return { plan: out, more: left.map((e) => ({ name: e.name, superset: !!e.superset, sets: e.sets.map((s) => set(s, true)) })) };
}

/** A kept workout with nothing ticked was only opened: on a later day it is a workout of that day. */
export function keptDate(d: { date: string; n?: number | null; exercises: Ticked[] }, today: string) {
  return d.n == null && !d.exercises.some((e) => e.sets.some((s) => s.done)) ? today : d.date;
}

/** Every lift with its best set and how many sessions had it, the most done first. One walk over the history. */
export function liftsOf<S extends Load>(sessions: { exercises: { name: string; sets: S[] }[] }[]) {
  const all = new Map<string, { name: string; best: S | null; n: number; last: number }>();
  sessions.forEach((s, i) => {
    for (const e of s.exercises) {
      const k = e.name.trim().toLowerCase(), l = all.get(k) ?? { name: e.name, best: null, n: 0, last: -1 };
      l.name = e.name;
      if (l.last !== i) { l.n++; l.last = i; } // twice in one workout is one session
      for (const x of hard(e.sets)) if (!l.best || beats(x, l.best) > 0) l.best = x;
      all.set(k, l);
    }
  });
  return [...all.values()].filter((l) => l.best).map(({ name, best, n }) => ({ name, best: best!, n })).sort((a, b) => b.n - a.n);
}

/** A routine line's target. A set stands as `40kg x 10`, `bw x 12` or `45s`, or some at once as `3x8`, `3x45s`, `3x8 70kg` and `80kg 5x5`,
    and the words warm-up, failure and drop say its kind. A `superset` part pairs the lift with the next, `rest 2:00` is the rest after each
    set. A comma in a weight is a decimal ("62,5kg x 8"), and a first number over 10 is a weight, not that many sets. A weight of its own
    ("3x8, 70kg") counts for every set without one. `say` is the line itself when a part of it is no set, such as the 12 of "3x8-12": the
    workout shows it, so nothing he wrote is lost. */
export function target(t: string) {
  const text = t.toLowerCase().replaceAll("×", "x").replace(/((?:^|,|@)\s*\d+),(\d{1,2}\s*kg)/g, "$1.$2");
  const parts = text.split(",").map((p) => p.trim()).filter(Boolean);
  const superset = parts.includes("superset");
  const sets: { kg: number | null; reps: number | null; secs?: number; kind?: Kind }[] = [];
  let spare: number | null = null, left = "", rest = 0, all: Kind | undefined;
  for (const p of parts) {
    if (p === "superset") continue;
    const pause = /^rest\s+(.+)$/.exec(p);
    if (pause) { rest = typedSecs(pause[1], 0); if (!rest) left += p; continue; }
    let kg: number | null = null, kind: Kind | undefined;
    const bare = p.replace(/\s*\b(?:(warm[- ]?up)s?|(?:to )?(fail)(?:ure)?|(drop)(?:[- ]?sets?)?)\b/, (_, w, f, d) => { kind = w ? "warm" : f ? "fail" : d ? "drop" : undefined; return ""; });
    // The weight goes out first. What stays is "3x8", "x 10" or "3 x" with words around it.
    let one = bare.replace(/@?\s*(?:\b(bw|bodyweight)\b|(\d+(?:\.\d+)?)\s*kg\b)|@\s*(\d+(?:\.\d+)?)/, (_, bw, a, b) => ((kg = bw ? 0 : +(a ?? b)), " ")).replace(/\bx\s*x\b/, "x").replace(/\s*\bsets?\b\s*(?:of\b|x)?/, " x").trim();
    let secs = 0;
    one = one.replace(/(?:^|x)\s*(\d+:[0-5]\d|\d+\s*(?:s|secs?|min|m))\b/, (_, at) => ((secs = typedSecs(at.replace("secs", "sec"), 0)), "x")).trim();
    const m = /(?:(\d+(?:\.\d+)?)\s*)?x\s*(\d+)?|^(\d+)\s*reps?\b/.exec(one);
    if (!m) { if (kg !== null) spare = kg; if (kind && !one) all = kind; left += one; continue; }
    let n = +(m[1] ?? 1);
    if (kg === null && n > 10) { kg = n; n = 1; } // "40 x 10"
    const reps = secs ? 0 : +(m[2] ?? m[3] ?? 0) || null;
    for (let i = 0; i < Math.min(10, Math.max(1, Math.floor(n))); i++) sets.push({ kg, reps, ...(secs ? { secs } : {}), ...(kind ? { kind } : {}) });
    left += one.replace(m[0], "").replace(/^\s*(?:x|reps?)\b/, "") + (reps !== null || kind === "fail" ? "" : "?");
  }
  const say = left.trim() ? t.trim() : "", more = { superset, rest, say };
  const kinds = (s: { kind?: Kind }) => (s.kind ?? all ? { kind: s.kind ?? all } : {});
  if (!sets.length) return { sets: Array.from({ length: 3 }, () => ({ kg: spare ?? 0, reps: 8, ...kinds({}) })) as Load[], ...more };
  let reps = sets.find((s) => s.reps)?.reps ?? 8; // "60kg x fail" takes the number of the set before it
  return { sets: sets.map((s): Load => (s.secs ? { kg: s.kg ?? spare ?? 0, reps: 0, secs: s.secs, ...kinds(s) } : { kg: s.kg ?? spare ?? 0, reps: (reps = s.reps ?? reps), ...kinds(s) })), ...more };
}
const WORD: Record<Kind, string> = { warm: " warm-up", fail: " failure", drop: " drop" };
/** The line of a routine for these sets: "3x8 60kg, rest 2:00, superset" when all are the same, else each on its own. */
export function targetText(p: { sets: Load[]; rest?: number; superset?: boolean }) {
  const [a] = p.sets, on = (s: Load) => (s.secs ? `${s.secs}s` : `${s.reps}`), kg = (s: Load) => Math.round(s.kg * 100) / 100;
  const alike = p.sets.length <= 10 && p.sets.every((s) => !s.kind && s.kg === a.kg && s.reps === a.reps && s.secs === a.secs);
  const each = alike ? [`${p.sets.length}x${on(a)}${a.kg ? ` ${kg(a)}kg` : ""}`] : p.sets.map((s) => (s.secs ? `${kg(s) ? `${kg(s)}kg x ` : ""}${on(s)}` : `${kg(s) ? `${kg(s)}kg` : "bw"} x ${on(s)}`) + (s.kind ? WORD[s.kind] : ""));
  return [...(p.sets.length ? each : []), p.rest ? `rest ${clock(p.rest)}` : "", p.superset ? "superset" : ""].filter(Boolean).join(", ");
}

/** The options of a date, with the year in place of the day of the week when it is so long ago that the day alone could mean this year. */
export const yearToo = (date: string, today: string, o: Intl.DateTimeFormatOptions): Intl.DateTimeFormatOptions =>
  (!o.year && Date.parse(today) - Date.parse(date) > 330 * 864e5 ? { ...o, weekday: undefined, year: "numeric" } : o);
