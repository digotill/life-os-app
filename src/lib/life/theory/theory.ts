// The driving theory course: which questions come, what counts as known, and the mock test with the rules of the real one. No imports, so node tests run it.
export type Q = { id: string; lesson: string; q: string; pic?: string; /** the first one is right; the page mixes them */ options: string[]; why: string; src: string; url: string };
export type Case = { id: string; title: string; story: string; questions: Q[] };
export type Answers = Record<string, string>;
export type Test = { kind: "mock" | "hazard"; points: number; of: number; seconds: number | null };
/** Questions that were wrong once, and the day each comes back (learning/theory.rs counts it). */
export type Again = Record<string, { due: string; days: number; ease: number }>;
export type State = { tests: (Test & { at: string })[]; answers: Answers; again: Again };

/** The rules of the real test (gov.uk/theory-test, seen on 2026-12-27). The hazard part here has other clips, so only its share counts. */
export const REAL = { questions: 50, pass: 43, minutes: 57, hazardPass: 44 / 75 };
export const passed = (t: Test) => (t.kind === "mock" ? t.points >= Math.ceil((REAL.pass / REAL.questions) * t.of) : t.points / t.of >= REAL.hazardPass);

export const topicOf = (lesson: string) => lesson.replace(/\d+$/, "");
/** The 14 topics that DVSA names. Its signs are two of ours, and what is about the test itself is in none. */
export const OFFICIAL: string[][] = [["alertness"], ["attitude"], ["vehicle"], ["margins"], ["awareness"], ["vulnerable"], ["vehicles"], ["handling"], ["motorway"], ["rules"], ["signs", "signals"], ["documents"], ["incidents"], ["loading"]];

export const known = (a: Answers, id: string) => a[id]?.at(-1) === "+";
export const missed = (a: Answers, id: string) => a[id]?.at(-1) === "-";
export const knownOf = (qs: Q[], a: Answers) => qs.reduce((n, q) => n + (known(a, q.id) ? 1 : 0), 0);

/** What My mistakes asks now: those whose day has come, else those that were wrong the last time. */
export function mistakes(qs: Q[], a: Answers, again: Again, today: string): { qs: Q[]; says: string } {
  const due = qs.filter((q) => again[q.id]?.due <= today);
  if (due.length) return { qs: due, says: `${due.length} to see again today` };
  const wrong = qs.filter((q) => missed(a, q.id));
  if (wrong.length) return { qs: wrong, says: `${wrong.length} to get right` };
  const next = qs.flatMap((q) => again[q.id]?.due ?? []).sort()[0];
  return { qs: [], says: next ? `The next one comes on ${when(next)}` : "None now" };
}

type Rand = () => number;
export function shuffle<T>(list: readonly T[], rand: Rand = Math.random): T[] {
  const v = [...list];
  for (let i = v.length - 1; i > 0; i--) { const j = Math.floor(rand() * (i + 1)); [v[i], v[j]] = [v[j], v[i]]; }
  return v;
}
/** The places of the options on the screen: `mix[0]` is the option that stands first. */
export const mix = (q: Q, rand: Rand = Math.random) => shuffle(q.options.map((_, i) => i), rand);

/** One round of practice: wrong ones first, then new ones, then those that are known. */
export function round(qs: Q[], a: Answers, most = 20, rand: Rand = Math.random): Q[] {
  const rank = (q: Q) => (missed(a, q.id) ? 0 : known(a, q.id) ? 2 : 1);
  return shuffle(shuffle(qs, rand).sort((x, y) => rank(x) - rank(y)).slice(0, most), rand);
}

/** A mock test that is under way. It is kept, so leaving the page loses nothing. */
export type Sitting = { ids: string[]; story: string; mixes: number[][]; picks: (number | null)[]; flags: boolean[]; at: number; /** seconds */ left: number };

/** 47 questions, as many from each official topic as from the others, give or take one, then one case with three. */
export function newTest(qs: Q[], cases: Case[], rand: Rand = Math.random): Sitting {
  const c = cases[Math.floor(rand() * cases.length)], n = REAL.questions - c.questions.length;
  const more = new Set(shuffle(OFFICIAL.map((_, i) => i), rand).slice(0, n % OFFICIAL.length));
  const picked = OFFICIAL.flatMap((topics, i) => shuffle(qs.filter((q) => topics.includes(topicOf(q.lesson))), rand).slice(0, Math.floor(n / OFFICIAL.length) + (more.has(i) ? 1 : 0)));
  const all = [...shuffle(picked, rand), ...c.questions];
  return { ids: all.map((q) => q.id), story: c.id, mixes: all.map((q) => mix(q, rand)), picks: all.map(() => null), flags: all.map(() => false), at: 0, left: REAL.minutes * 60 };
}
export const answersOf = (s: Sitting) => s.picks.filter((p) => p !== null).length;
/** The sitting that was kept, or null when it cannot go on: nothing was answered, a question went, or it is no sitting at all. */
export function goesOn(kept: string | null, qs: Q[], cases: Case[]): Sitting | null {
  try {
    const s = JSON.parse(kept ?? "null") as Sitting | null, story = cases.find((c) => c.id === s?.story);
    const have = new Map([...qs, ...(story?.questions ?? [])].map((q) => [q.id, q]));
    return s && story && s.left > 0 && answersOf(s) > 0 && s.ids.length === s.picks.length && s.ids.every((id, i) => have.get(id)?.options.length === s.mixes[i]?.length) ? s : null;
  } catch { return null; }
}
export const pointsOf = (s: Sitting) => s.picks.filter((p) => p === 0).length;

export const clock = (seconds: number) => `${Math.floor(seconds / 60)}:${String(Math.floor(seconds % 60)).padStart(2, "0")}`;
/** "2026-12-23 20:40" as "23 Dec, 20:40", and a day alone as "23 Dec". */
export function when(at: string) {
  const m = /^\d{4}-(\d\d)-(\d\d)(?: (\d\d:\d\d))?/.exec(at);
  return m ? `${+m[2]} ${["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"][+m[1] - 1]}${m[3] ? `, ${m[3]}` : ""}` : at;
}

/** What is left of a test after so many milliseconds. A gap of over 90 seconds is a laptop that slept, and does not end the test. */
export const ticked = (left: number, ms: number) => Math.max(0, left - (ms > 90_000 ? 1 : ms / 1000));
