// How long a lesson and a course take: first a guess from their length, then learned from the lessons the user finished. No imports, so node tests run it.
type Head = { key: string; words?: number; tasks: number; code?: number };
type Course = { id: string; lessons: Head[] };
type Progress = { read: string[]; /** minutes with each lesson open and in use */ time?: Record<string, number> };

/** Minutes from the length alone: 200 words a minute, a question 1.5, an exercise in code 10. */
export const byLength = (l: Head) => Math.max(1, (l.words ?? 0) / 200 + l.tasks * 1.5 + (l.code ?? 0) * 10);

/** Opened and marked at once is no reading, and one left open for hours does not count for hours. */
const counted = (l: Head, min: number) => (min < byLength(l) * 0.15 ? 0 : Math.min(min, byLength(l) * 3));

/** How much longer than its length says each course takes. Every lesson counts, those of the same course more. A few lessons move it a little, many decide it. */
export function learned(courses: Course[], p: Progress): { from: number; of: (id: string) => number } {
  const read = new Set(p.read), own = new Map<string, { real: number; said: number }>();
  let from = 0, real = 0, said = 0;
  for (const c of courses) {
    const s = { real: 0, said: 0 };
    for (const l of c.lessons) {
      const min = read.has(l.key) ? counted(l, p.time?.[l.key] ?? 0) : 0;
      if (min) { from++; s.real += min; s.said += byLength(l); }
    }
    own.set(c.id, s); real += s.real; said += s.said;
  }
  const all = (real + 30) / (said + 30);
  return { from, of: (id) => { const s = own.get(id); return s ? (s.real + all * 30) / (s.said + 30) : all; } };
}

/** Under three finished lessons it is a guess, and the page says so. */
export const ENOUGH = 3;

/** What is left of a lesson that is not read: what it takes, less the minutes it already had. */
export const leftOf = (l: Head, by: number, p: Progress) => Math.max(1, byLength(l) * by - (p.time?.[l.key] ?? 0));
export function leftIn(c: Course, by: number, p: Progress): number {
  const read = new Set(p.read);
  return c.lessons.reduce((n, l) => n + (read.has(l.key) ? 0 : leftOf(l, by, p)), 0);
}

/** "4 min", "25 min", "3 h 20 min", "14 h". `about` rounds as roughly as the number is known. */
export function long(min: number, about = true): string {
  const to = !about || min < 10 ? 1 : min < 180 ? 5 : min < 600 ? 10 : 60, m = Math.max(1, Math.round(min / to) * to), h = Math.floor(m / 60);
  return [h && `${h} h`, m % 60 && `${m % 60} min`].filter(Boolean).join(" ");
}
