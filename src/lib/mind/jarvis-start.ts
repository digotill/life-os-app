// The questions under an empty chat with Jarvis: worked out here from the hour, the day and what the user asked before, with no call
// to Claude. Pure (no Tauri or $lib imports, so `npm test` runs it).
// Each one can be answered with the tools Jarvis has: the files, the calendar and the money. None of them adds or changes anything.

/** What is known of today. What could not be read is left out, and then nothing is offered that needs it. */
export type Facts = {
  now: Date;
  /** To-dos of today that are not done, and all that are open. */
  due?: number; open?: number;
  /** Events that still come today, and those of tomorrow. */
  events?: number; tomorrow?: number;
  /** Something to eat or to cook is written down. */
  food?: boolean;
  /** Things on the shopping list. */
  buy?: number;
  /** Habits of today with no tick yet. */
  habits?: number;
  /** Days until the next birthday. */
  birthday?: number;
  /** There is a money plan. */
  money?: boolean;
  /** Journal entries of this week. */
  journal?: number;
  /** One made from his own files that has a sure answer (ask.rs). */
  own?: string;
};
/** `calendar`: Jarvis may see it, or can ask for that here. `plan`: the same for "Plan my day". */
export type May = { calendar: boolean; plan: boolean };
/** The first question of a chat that got its answer, and when that was, in ms. */
export type Asked = { q: string; at: number };

export const PLAN = "Plan my day";
const MOST = 4, DAY = 864e5;
const CALENDAR = ["today", "tomorrow", "calendar", "free", "week", "hoje", "amanhã", "livre", "semana"]; // such a question needs it

/** Two ways to type one question are one question. */
export const same = (q: string) => q.toLowerCase().replace(/[^\p{L}\p{N}]+/gu, " ").trim();

const part = (h: number) => (h < 5 ? "night" : h < 12 ? "morning" : h < 17 ? "day" : "evening");
/** It only asks. "Add milk" would add it again at each press, and a day in a question is over when it is asked again. */
const asks = (q: string) => (q.trim().endsWith("?") || /^(what|when|who|whose|where|which|how|why|did|do|does|is|are|am|was|were|can|could|should|have|has|o que|que|quando|quem|onde|qual|quanto|quantos|como)\b/i.test(q.trim()))
  && q.trim().length <= 48 && !/\n|\d/.test(q.trim()) && !/^(can|could) you\b/i.test(q.trim());

/** What he asks again and again, each with how much it counts now: at least twice, on two days of the last eight weeks. */
function habits(asked: Asked[], now: Date): Map<string, { q: string; n: number }> {
  const all = new Map<string, Asked[]>(), t = now.getTime();
  for (const a of asked) if (asks(a.q) && a.at <= t && t - a.at < 56 * DAY) all.set(same(a.q), [...(all.get(same(a.q)) ?? []), a]);
  const out = new Map<string, { q: string; n: number }>();
  for (const [key, list] of all) {
    if (new Set(list.map((a) => new Date(a.at).toDateString())).size < 2) continue;
    const here = list.filter((a) => part(new Date(a.at).getHours()) === part(now.getHours())).length;
    // At this time of the day it counts most. One that belongs to another time stays low.
    out.set(key, { q: list.reduce((a, b) => (b.at > a.at ? b : a)).q.trim(), n: Math.min(48, 8 * list.length) + Math.min(40, 14 * here) });
  }
  return out;
}

/** The questions, the likeliest first, four at most. */
export function likely(f: Facts, may: May, asked: Asked[] = []): string[] {
  const h = f.now.getHours(), day = f.now.getDay(), date = f.now.getDate(), has = (n?: number) => (n ?? 0) > 0;
  const late = h >= 18, week = day === 0 || day === 6 || (day === 5 && h >= 15);
  const left = new Date(f.now.getFullYear(), f.now.getMonth() + 1, 0).getDate() - date; // days until the month ends
  // 0 says "not now". The numbers only put them in an order.
  const set: [string, number][] = [
    ["What is on today?", !may.calendar || h < 5 || h >= 20 || (f.events === 0 && !has(f.due)) ? 0 : (h < 12 ? 90 : 62) - (late ? 30 : 0) - (f.events === 0 ? 25 : 0)],
    [PLAN, may.plan && has(f.open) && h >= 5 && h < 17 ? (h < 12 ? 85 : 58) : 0],
    ["What should I eat tonight?", f.food && h >= 11 && h < 22 ? (h >= 16 && h < 21 ? 86 : 56) : 0],
    ["What is on tomorrow?", !may.calendar || h < 17 || f.tomorrow === 0 ? 0 : h >= 19 ? 80 : 50],
    ["What did I do this week?", !week || !has(f.journal) ? 0 : day === 0 ? 78 : 66],
    ["What did I do last week?", day === 1 ? 48 : day === 2 ? 30 : 12],
    ["Which habits are left today?", has(f.habits) && h >= 16 ? (h >= 20 ? 74 : 54) : 0],
    ["What is due today?", has(f.due) && h >= 5 && h < 20 ? 60 : 0],
    ["What is open on my to-do list?", has(f.open) ? 36 : 0],
    ["What do I need to buy?", has(f.buy) && h >= 8 && h < 20 ? (day === 6 ? 64 : 42) : 0],
    ["How much did I spend this month?", f.money ? (left < 3 ? 57 : date <= 2 ? 6 : 26) : 0],
    ["Whose birthday is next?", f.birthday === undefined ? 0 : f.birthday <= 7 ? 59 : f.birthday <= 21 ? 34 : 10],
    [f.own ?? "", f.own ? 24 : 0],
  ];
  const again = habits(asked, f.now), list = set.filter(([q, n]) => q && n).map(([q, n]) => {
    const mine = again.get(same(q));
    again.delete(same(q));
    return [q, n + (mine ? mine.n / 2 : 0)] as [string, number];
  });
  // One of ours that does not fit now is not offered because he asks it often.
  for (const [q] of set) again.delete(same(q));
  if (!may.calendar) for (const k of again.keys()) if (k.split(" ").some((w) => CALENDAR.includes(w))) again.delete(k);
  return [...list, ...[...again.values()].map(({ q, n }) => [q, n] as [string, number])].sort((a, b) => b[1] - a[1]).slice(0, MOST).map(([q]) => q);
}
