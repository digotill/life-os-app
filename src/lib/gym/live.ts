// The gym's own rules, one lift at a time. No imports: node tests read this file.
type Ticked = { sets: { done: boolean }[] };
type Load = { kg: number; reps: number };

export const same = (a: string, b: string) => a.trim().toLowerCase() === b.trim().toLowerCase();
/** Epley's estimated one-rep max; the same formula gym.rs uses for records. */
export const e1rm = (s: Load) => s.kg * (1 + s.reps / 30);

/** A set in words: "80 kg × 5", or "bw × 12" without a weight. */
export const setText = (s: Load) => `${s.kg ? `${Math.round(s.kg * 100) / 100} kg` : "bw"} × ${s.reps}`;
/** All sets of a lift in a few words: "3 × 8, 70 kg", or "3 sets, up to 70 kg" when they differ. */
export function setsText(sets: Load[]) {
  if (!sets.length) return "";
  const top = Math.max(...sets.map((s) => s.kg)), on = top ? `${Math.round(top * 100) / 100} kg` : "";
  if (sets.every((s) => s.reps === sets[0].reps && s.kg === sets[0].kg)) return [`${sets.length} × ${sets[0].reps}`, on].filter(Boolean).join(", ");
  return `${sets.length} sets${on ? `, up to ${on}` : ""}`;
}
/** All sets of a lift in one workout, also when the lift stands there twice: heavy first, light at the end. */
export const setsOf = <S extends Load>(s: { exercises: { name: string; sets: S[] }[] }, name: string) => s.exercises.filter((e) => same(e.name, name)).flatMap((e) => e.sets);
/** How strong a lift was in each of its last `n` workouts, oldest first: the best one-rep max, or the most reps without a weight. */
export function climb(sessions: { exercises: { name: string; sets: Load[] }[] }[], name: string, n = 8) {
  const top = (sets: Load[]) => Math.max(...sets.map((s) => (s.kg ? e1rm(s) : s.reps)));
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

type Done = { kg: number; reps: number; done?: boolean };
type Workout<S> = { date: string; n?: number | null; routine: string; exercises: { name: string; sets: S[] }[] };
/** The number a workout is saved with, null for a new one. One that an older version left open does not say: when it holds all sets of a saved one of its day, it is that one. */
export function numberOf(d: Workout<Done>, sessions: Workout<Done>[]) {
  if ("n" in d) return d.n;
  const key = (s: string) => s.trim().toLowerCase();
  const sets = (w: Workout<Done>) => w.exercises.flatMap((e) => e.sets.filter((s) => s.done !== false).map((s) => `${key(e.name)} ${s.kg} ${s.reps}`));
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

/** The lifts of a workout that is opened: the routine's plan with the saved sets ticked in it, then what was saved
    beside the plan. A lift that stands twice takes the saved sets of one entry each, so none is lost. */
export function fillWorkout<P extends { name: string; sets: Load[] }>(plan: P[], saved: { name: string; sets: Load[] }[]) {
  const left = [...saved];
  const set = (s: Load, done: boolean) => ({ kg: s.kg, reps: s.reps, done });
  const out = plan.map((p) => {
    const i = left.findIndex((e) => same(e.name, p.name));
    const did = i < 0 ? [] : left.splice(i, 1)[0].sets;
    return { ...p, sets: [...did.map((s) => set(s, true)), ...p.sets.slice(did.length).map((s) => set(s, false))] };
  });
  return { plan: out, more: left.map((e) => ({ name: e.name, sets: e.sets.map((s) => set(s, true)) })) };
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
      for (const x of e.sets) if (!l.best || e1rm(x) > e1rm(l.best) || (e1rm(x) === e1rm(l.best) && x.reps > l.best.reps)) l.best = x;
      all.set(k, l);
    }
  });
  return [...all.values()].filter((l) => l.best).map(({ name, best, n }) => ({ name, best: best!, n })).sort((a, b) => b.n - a.n);
}

/** A routine line's target. A set stands as `40kg x 10` or `bw x 12`, or some at once as `3x8`, `3x8 70kg` and `80kg 5x5`; a `superset`
    part pairs the lift with the next. A comma in a weight is a decimal ("62,5kg x 8"), and a first number over 10 is a weight, not that
    many sets. A weight of its own ("3x8, 70kg") counts for every set without one. `say` is the line itself when a part of it is no set,
    such as "to failure" or the 12 of "3x8-12": the workout shows it, so nothing he wrote is lost. */
export function target(t: string) {
  const text = t.toLowerCase().replaceAll("×", "x").replace(/((?:^|,|@)\s*\d+),(\d{1,2}\s*kg)/g, "$1.$2");
  const parts = text.split(",").map((p) => p.trim()).filter(Boolean);
  const superset = parts.includes("superset");
  const sets: { kg: number | null; reps: number | null }[] = [];
  let spare: number | null = null, left = "";
  for (const p of parts) {
    if (p === "superset") continue;
    let kg: number | null = null;
    // The weight goes out first. What stays is "3x8", "x 10" or "3 x" with words around it.
    const rest = p.replace(/@?\s*(?:\b(bw|bodyweight)\b|(\d+(?:\.\d+)?)\s*kg\b)|@\s*(\d+(?:\.\d+)?)/, (_, bw, a, b) => ((kg = bw ? 0 : +(a ?? b)), " ")).replace(/\bx\s*x\b/, "x").replace(/\s*\bsets?\b\s*(?:of\b|x)?/, " x").trim();
    const m = /(?:(\d+(?:\.\d+)?)\s*)?x\s*(\d+)?|^(\d+)\s*reps?\b/.exec(rest);
    if (!m) { if (kg !== null) spare = kg; left += rest; continue; }
    let n = +(m[1] ?? 1);
    if (kg === null && n > 10) { kg = n; n = 1; } // "40 x 10"
    const reps = +(m[2] ?? m[3] ?? 0) || null;
    for (let i = 0; i < Math.min(10, Math.max(1, Math.floor(n))); i++) sets.push({ kg, reps });
    left += rest.replace(m[0], "").replace(/^\s*(?:x|reps?)\b/, "") + (reps ? "" : "?");
  }
  const say = left.trim() ? t.trim() : "";
  if (!sets.length) return { sets: Array.from({ length: 3 }, () => ({ kg: spare ?? 0, reps: 8 })), superset, say };
  let reps = sets.find((s) => s.reps)?.reps ?? 8; // "60kg x fail" takes the number of the set before it
  return { sets: sets.map((s) => ({ kg: s.kg ?? spare ?? 0, reps: (reps = s.reps ?? reps) })), superset, say };
}

/** The options of a date, with the year in place of the day of the week when it is so long ago that the day alone could mean this year. */
export const yearToo = (date: string, today: string, o: Intl.DateTimeFormatOptions): Intl.DateTimeFormatOptions =>
  (!o.year && Date.parse(today) - Date.parse(date) > 330 * 864e5 ? { ...o, weekday: undefined, year: "numeric" } : o);
