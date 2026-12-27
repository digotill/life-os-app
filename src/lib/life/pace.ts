// The study pace: the lessons left, shared over the days until the exam. It says only what today needs. No imports, so node tests run it.
import type { Course } from "./learning-logic";

export type Exam = { text: string; date: string };

/** Its words alone. "+" and "#" belong to a name: C, C++ and C# are three courses. */
const bare = (s: string) => ` ${s.toLowerCase().replace(/[^\p{L}\p{N}+#]+/gu, " ").trim()} `;
const has = (text: string, words: string) => !!words && bare(text).includes(bare(words));

/** The next exam that names this course, by its id (abc107) or by its name without the code ("ABC107 · Algorithms"). */
export function examOf(c: Pick<Course, "id" | "name">, exams: Exam[], today: string): Exam | undefined {
  const name = (c.name.split("·").at(-1) ?? "").trim();
  return exams.filter((e) => e.date >= today && (has(e.text, c.id) || has(e.text, name))).sort((a, b) => a.date.localeCompare(b.date))[0];
}

/** How many more lessons today needs. `morning` is what was left when the day began, so a lesson read today counts for today,
    and a day without one only shares what is left again. The day of the exam itself is not counted. */
export const need = (left: number, morning: number, days: number) =>
  days < 1 ? 0 : Math.min(left, Math.max(0, Math.ceil(Math.max(left, morning) / days) - (Math.max(left, morning) - left)));

export function paceLine(left: number, morning: number, days: number): string {
  if (days < 1) return "The exam is today.";
  if (!left) return "Every lesson is read.";
  const n = need(left, morning, days);
  return n ? `${n} ${n === 1 ? "lesson" : "lessons"} today.` : "Nothing left for today.";
}
