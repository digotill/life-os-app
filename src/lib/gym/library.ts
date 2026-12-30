// The 680 exercises: search, which muscles they work, and which of them is meant by a name the user typed. The list itself is
// exercises.json, made by scripts/exercises/pack.mjs. No Tauri or $lib imports, so `npm test` runs it.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { isWarm, same } from "./live.ts";

/** `shares` is how much each muscle of `muscles` works, 0 to 1, the most first. `set` is the letter of its kind in the source. */
export type Move = { id: string; name: string; muscles: { name: string; share: number }[]; mistakes: { id: string; region: string; label: string }[]; set: string; words: string[] };
export type Raw = { muscles: string[]; all: [string, string, number[], [string, string, string][], string][] };

export const GROUPS = ["Chest", "Back", "Shoulders", "Biceps", "Triceps", "Core", "Glutes", "Quads", "Hamstrings", "Calves"] as const;
export type Group = (typeof GROUPS)[number];
const GROUP: Record<string, Group> = {
  Chest: "Chest", Lats: "Back", "Upper Back": "Back", Traps: "Back", "Lower Back": "Back", "Front Delts": "Shoulders", "Side Delts": "Shoulders", "Rear Delts": "Shoulders",
  Biceps: "Biceps", Triceps: "Triceps", Core: "Core", Obliques: "Core", Glutes: "Glutes", Abductors: "Glutes", Adductors: "Glutes", Quads: "Quads", Hamstrings: "Hamstrings", Calves: "Calves",
};
/** What is needed for it, by its name. */
export const GEAR = ["Barbell", "Dumbbell", "Machine", "Cable", "Kettlebell", "Band", "Body"] as const;
export type Gear = (typeof GEAR)[number];

const SAME: Record<string, string> = {
  db: "dumbbell", bb: "barbell", kb: "kettlebell", bodyweight: "body", bw: "body", tricep: "triceps", bicep: "biceps", ups: "up", pullup: "pull up", chinup: "chin up", pushup: "push up", pressup: "push up",
  situp: "sit up", stepup: "step up", ohp: "overhead press", rdl: "romanian dead lift", abs: "core", ab: "core", flye: "fly", bike: "cycling", rower: "rowing", pushdown: "push down", pulldown: "pull down", deadlift: "dead lift",
  hamstrings: "hamstring", military: "overhead", ez: "ez bar", one: "single", trx: "suspension",
};
const one = (w: string) => (w.length > 3 && w.endsWith("s") && !w.endsWith("ss") && w !== "triceps" && w !== "biceps" ? w.replace(/(ch|sh|x)es$|(fl)ies$|s$/, (_, a, b) => a ?? (b ? "fly" : "")) : w);
/** The words of a name as the search compares them: small letters, no hyphens, no plural, short forms written out. */
export const words = (t: string): string[] => t.toLowerCase().replace(/[^\p{L}\d/]+/gu, " ").trim().split(" ").filter(Boolean).flatMap((w) => { const s = one(w); return (SAME[w] ?? SAME[s] ?? s).split(" "); });

const gears = (m: Move): Gear[] => {
  const has = (...w: string[]) => w.some((x) => m.words.includes(x)), out: Gear[] = [];
  if (has("barbell", "ez", "landmine", "snatch", "clean", "jerk") && !has("dumbbell", "kettlebell")) out.push("Barbell");
  if (has("dumbbell")) out.push("Dumbbell");
  if (has("machine", "lever", "hammer") && has("machine", "lever", "strength") || has("selectorized")) out.push("Machine");
  if (has("cable")) out.push("Cable");
  if (has("kettlebell")) out.push("Kettlebell");
  if (has("band", "banded")) out.push("Band");
  if (!out.length && "abegmqn".includes(m.set) && !has("plate", "bar", "backpack", "ball")) out.push("Body");
  return out;
};
export const gearOf = gears;

export function open(raw: Raw): Move[] {
  return raw.all.map(([id, name, shares, wrong, set]) => {
    const muscles = [];
    for (let i = 0; i < shares.length; i += 2) muscles.push({ name: raw.muscles[shares[i]], share: shares[i + 1] });
    return { id, name, muscles: muscles.sort((a, b) => b.share - a.share), mistakes: wrong.map(([id, region, label]) => ({ id, region, label })), set, words: words(name) };
  });
}
/** The strengths in the order of the files: the body is painted with them. */
export const sharesOf = (raw: Raw, id: string) => raw.all.find((a) => a[0] === id)?.[2].filter((_, i) => i % 2) ?? [];

/** What an exercise trains: 1 for the muscles it is for, a half for those that help. */
export function trains(m: Move): Map<Group, number> {
  const out = new Map<Group, number>();
  if (m.set === "q" || m.set === "r") return out; // stretching and running build no sets
  for (const { name, share } of m.muscles) { const g = GROUP[name], n = share >= 0.8 ? 1 : share >= 0.45 ? 0.5 : 0; if (g && n > (out.get(g) ?? 0)) out.set(g, n); }
  return out;
}

export type Kind = Group | "Cardio" | "Stretch";
export const KINDS: Kind[] = [...GROUPS, "Cardio", "Stretch"];
const isOf = (m: Move, k: Kind) => (k === "Cardio" ? m.set === "r" : k === "Stretch" ? m.set === "q" : trains(m).get(k) === 1);

/** Gear that a plain name leaves out: "Bench press" is the one with a barbell. The less it costs, the sooner it is meant. */
const COST: Record<string, number> = { barbell: 1, cable: 2, machine: 2.1, dumbbell: 2.2, rope: 0.5, lat: 0.5, body: 1.5, parallel: 1, bar: 1, up: 3 };
/** The usual ones, which stand first when nothing is typed: the plain names people use. */
const usual = (m: Move) => (USUAL ??= new Set(Object.values(ALIAS))).has(m.name);
let USUAL: Set<string> | undefined;
/** Ranks what fits the typed words. Each typed word has to begin a word of the name, or name its muscle. */
export function find(all: Move[], q: string, kind: Kind | "" = "", gear: Gear | "" = ""): Move[] {
  const typed = words(q);
  const fit = all.flatMap((m, i) => {
    if ((kind && !isOf(m, kind)) || (gear && !gears(m).includes(gear))) return [];
    if (!typed.length) return [{ m, n: i + (m.set === "p" ? 1000 : usual(m) ? -1000 : 0) }]; // the ones with straps go last
    let n = 0;
    const left = [...m.words];
    for (const w of typed) {
      let at = left.indexOf(w);
      if (at < 0) { at = left.findIndex((x) => x.startsWith(w)); n += 0.5; }
      if (at >= 0) { left.splice(at, 1); continue; }
      if (w.length > 3 && m.words.join("").includes(w)) { n += 2; continue; } // "pulldo", "benchpress"
      const by = m.muscles.some((x) => x.share >= 0.6 && (words(x.name).some((y) => y.startsWith(w)) || words(GROUP[x.name] ?? "").some((y) => y.startsWith(w))));
      if (!by) return [];
      n += 20;
    }
    for (const w of left) n += COST[w] ?? 3;
    return [{ m, n: n + i / 1e4 }];
  });
  return fit.sort((a, b) => a.n - b.n).map((x) => x.m);
}

/** Names that people use and the library writes in another way. */
const ALIAS: Record<string, string> = {
  "lateral raise": "Dumbbell Lateral Raise", "side raise": "Dumbbell Lateral Raise", "front raise": "Dumbbell Front Raise", squat: "Barbell Squat", "back squat": "Barbell Squat", "dead lift": "Barbell Deadlift", "pull up": "Pull Ups", "push up": "Push Up", "leg press": "Machine Leg Press", "lat pull down": "Lat Pulldown", "hip thrust": "Barbell Hip Thrust", "romanian dead lift": "Barbell Romanian Deadlift", "hammer curl": "Dumbbell Hammer Curl",
  row: "Barbell Bent Over Row", "barbell row": "Barbell Bent Over Row", "bent over row": "Barbell Bent Over Row", "dumbbell row": "Dumbbell Single Arm Row", "cable row": "Machine Seated Cable Row", "seated row": "Machine Seated Cable Row", "seated cable row": "Machine Seated Cable Row", "t bar row": "Landmine T Bar Rows",
  dip: "Parallel Bar Dips", plank: "Front Plank on Elbows", "side plank": "Elbow Side Plank", lunge: "Forward Lunge", "bulgarian split squat": "Bulgarian Split Squat", "overhead press": "Barbell Overhead Press", press: "Barbell Overhead Press",
  "shoulder press": "Dumbbell Seated Overhead Press", "triceps push down": "Cable Bar Pushdown", "push down": "Cable Bar Pushdown", "triceps rope push down": "Cable Rope Pushdown", "triceps extension": "Cable Rope Overhead Tricep Extension", "overhead triceps extension": "Cable Rope Overhead Tricep Extension", "skull crusher": "Barbell Skullcrusher",
  curl: "Dumbbell Standing Single Arm Curl", "biceps curl": "Dumbbell Standing Single Arm Curl", "dumbbell curl": "Dumbbell Standing Single Arm Curl", "dumbbell biceps curl": "Dumbbell Standing Single Arm Curl", "barbell biceps curl": "Barbell Curl", "preacher curl": "EZ Bar Preacher Curl", "cable curl": "Cable Bar Curl",
  "leg curl": "Lying Leg Curl", "hamstring curl": "Lying Leg Curl", "calf raise": "Standing Calf Raise (Machine)", "standing calf raise": "Standing Calf Raise (Machine)", "leg raise": "Lying Straight Leg Raise", "chest press": "Machine Chest Press", "chest fly": "Dumbbell Chest Fly", "pec deck": "Machine Pec Fly", "pec fly": "Machine Pec Fly", "cable fly": "Cable Pec Fly", "cable crossover": "Cable Pec Fly",
  "incline press": "Barbell Incline Bench Press", "incline dumbbell press": "Dumbbell Incline Bench Press", "dumbbell press": "Dumbbell Bench Press", "close grip bench press": "Barbell Close Grip Bench Press", bench: "Barbell Bench Press", "reverse fly": "Dumbbell Rear Delt Fly", "rear delt fly": "Dumbbell Rear Delt Fly",
  "single leg romanian dead lift": "Single-Leg Dumbbell Romanian Deadlift", run: "Treadmill Run", running: "Treadmill Run", treadmill: "Treadmill Run", cycling: "Steady State Ride", rowing: "Steady-State Rowing Machine", "rowing machine": "Steady-State Rowing Machine", stair: "Stair Climber", "stair master": "Stair Climber", skipping: "Jump Rope", swimming: "Freestyle Swim", "farmer walk": "Dumbbell Farmer Carry", "farmer carry": "Dumbbell Farmer Carry", "good morning": "Good Mornings", "russian twist": "Bodyweight Russian Twist", "back extension": "Back Extension", "leg extension": "Machine Leg Extension",
  "cable lateral raise": "Cable Low Single Arm Lateral Raise", "machine shoulder press": "Selectorized Overhead Press Machine", "shoulder press machine": "Selectorized Overhead Press Machine", "seated dumbbell shoulder press": "Dumbbell Seated Overhead Press", "dumbbell shoulder press": "Dumbbell Seated Overhead Press",
  "machine chest fly": "Machine Pec Fly", "chest fly machine": "Machine Pec Fly", "machine reverse fly": "Reverse Pec Deck", "reverse fly machine": "Reverse Pec Deck", "machine rear delt fly": "Reverse Pec Deck", "supine bench press": "Barbell Bench Press", "flat bench press": "Barbell Bench Press",
  "iso lateral shoulder press": "Machine Plate Loaded Front Military Press", "iso lateral incline chest press": "Incline Machine Chest Press", "iso lateral decline chest press": "Decline Machine Chest Press", "iso lateral high row": "Hammer Strength High Row", "iso lateral row": "Hammer Strength Iso-Lateral Row",
  "single arm triceps push down": "Cable Single Arm Rope Pushdown", "single arm cable push down": "Cable Single Arm Rope Pushdown", "single arm seated cable row": "Cable Seated Single Arm Row", "single arm cable row": "Cable Seated Single Arm Row", "seated dip machine": "Machine Dips", "dip machine": "Machine Dips",
  "sled leg press": "Machine Leg Press", "sled press calf raise": "Calf Press", "leg press calf raise": "Calf Press", "standing leg curl": "Hamstring Curl", "hip abduction": "Machine Hip Abduction", "hip adduction": "Machine Hip Adduction", "hack squat": "Machine Hack Squat", "cable biceps curl": "Cable Bar Curl",
  "suspension triceps extension": "Suspension Standing Triceps Extension", "single arm dumbbell preacher curl": "Dumbbell Single Arm Incline Bench Preacher Curl",
};
/** Close, but another grip or another bench. Only shown as a question, never taken for the same. */
const NEAR: Record<string, string> = {
  "single arm cable biceps curl": "Bayesian Curl", "single arm cable reverse fly": "Cable Crossover Rear Delt Fly", "cable reverse fly": "Cable Crossover Rear Delt Fly", "reverse ez bar curl": "Reverse Grip Barbell Curl", "hack squat calf raise": "Standing Calf Raise (Machine)", "cable shrug": "Cable 30 Degree Shrug",
  "captain's chair leg raise": "Captain's Chair Knee Raise", "iso lateral bench press": "Lever Lying Chest Press Plate Loaded", "cable reverse wrist curl": "Dumbbell Wrist Extension", "reverse wrist curl": "Dumbbell Wrist Extension",
};
/** The exercise of the library that the user's own name means, or undefined: then it has no picture, better than a wrong one. */
export function meant(all: Move[], name: string): Move | undefined {
  const mine = words(name), key = mine.join(" ");
  if (!key) return;
  const exact = all.find((m) => same(m.name, name) || m.words.join(" ") === key);
  if (exact) return exact;
  if (key in ALIAS) return all.find((m) => m.name === ALIAS[key]);
  const best = all.flatMap((m) => {
    const left = [...m.words];
    for (const w of mine) { const at = left.indexOf(w); if (at < 0) return []; left.splice(at, 1); }
    const n = left.reduce((a, w) => a + (COST[w] ?? 9), 0);
    return n < 3 ? [{ m, n }] : [];
  }).sort((a, b) => a.n - b.n);
  return best[0]?.m;
}
/** One of the user's own names and what it could be called. `on`: sure enough to take. */
export type Pair = { name: string; n: number; to: string; move?: Move; on: boolean };
/** the user's exercises beside those of the library, without the ones that have its name already. No two get the same one: their sets
    could not be told apart again. The name that is written the same goes first, then the one done most. */
export function pairs(own: { name: string; n: number }[], all: Move[]): Pair[] {
  const byName = new Map(all.map((m) => [m.name.toLowerCase(), m])), taken = new Set(own.map((o) => o.name.trim().toLowerCase()));
  const key = (n: string) => words(n).join(" "), exact = (o: { name: string }, m?: Move) => +(m?.words.join(" ") === key(o.name));
  const near = new Map(Object.entries(NEAR).map(([k, n]) => [key(k), byName.get(n.toLowerCase())]));
  return own.filter((o) => !byName.has(o.name.trim().toLowerCase()))
    .map((o) => ({ ...o, move: meant(all, o.name) })).sort((a, b) => exact(b, b.move) - exact(a, a.move) || b.n - a.n)
    .map(({ name, n, move }): Pair => {
      const m = move ?? near.get(key(name));
      if (!m || taken.has(m.name.toLowerCase())) return { name, n, to: "", on: false };
      if (move) taken.add(m.name.toLowerCase());
      return { name, n, to: m.name, move: m, on: !!move };
    }).sort((a, b) => +b.on - +a.on || +!!b.to - +!!a.to || b.n - a.n);
}
/** Kept by name: a page asks for the same twenty again and again. */
export function matcher(all: Move[]) {
  const kept = new Map<string, Move | undefined>();
  return (name: string) => { if (!kept.has(name)) kept.set(name, meant(all, name)); return kept.get(name); };
}

/** Held or done for a time and not counted: planks, hangs, runs. */
export const isTimed = (m: Move) => m.set === "r" || (m.set === "q" && !/swing|switch|rock|circle|roll|curl|extension$/i.test(m.name)) || /\b(plank|hold|hang|wall sit|carry|l-sit|bear crawl|body saw|jump rope|jumping jack|isometric|balance)\b/i.test(m.name) && !/pull-up|lateral raise/i.test(m.name);

type Lifted = { exercises: { name: string; sets: { kind?: string }[] }[] };
/** The sets of each group in these workouts, and which groups got none. `other` are names that the library does not know. */
export function weekOf(sessions: Lifted[], of: (name: string) => Move | undefined) {
  const sets = new Map<Group, number>(GROUPS.map((g) => [g, 0])), other = new Set<string>();
  for (const s of sessions) for (const e of s.exercises) {
    const m = of(e.name), n = e.sets.filter((x) => !isWarm(x)).length;
    if (!m) { other.add(e.name); continue; }
    for (const [g, part] of trains(m)) sets.set(g, sets.get(g)! + part * n);
  }
  return { sets: [...sets].map(([group, n]) => ({ group, n })), none: GROUPS.filter((g) => !sets.get(g)), other: [...other] };
}
