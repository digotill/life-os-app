// Pure date maths for the Journal and Sunday reset pages. No Tauri or $lib imports, so `npm test` runs it.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { between, plus, monday, parse } from "../plan-logic.ts";

/** A day as the list of past entries has it, like `past_in` in mind.rs: none for a day with nothing in it. */
export function pastOf(date: string, day: { text: string; grateful: string[] }) {
  if (!day.text.trim() && day.grateful.every((g) => !g.trim())) return [];
  const first = [...(day.text.split("\n").find((l) => l.trim()) ?? "").trim()].slice(0, 140).join("");
  return [{ date, first, words: day.text.split(/\s+/).filter(Boolean).length }];
}


// About today only: what is about the week stands on Sunday reset.
export const PROMPTS = [
  "What slow thing would you enjoy today?", // Sunday
  "What would you like to do first today?",
  "What are you looking forward to today?",
  "What small thing would you like to finish today?",
  "Who would you like to be kind to today?",
  "What went better than you hoped today?",
  "What would make today feel good?",
];
/** One quiet question for the weekday of `date`, and another one for each `turn`. */
export const prompt = (date: string, turn = 0) => PROMPTS[(parse(date).getDay() + turn) % PROMPTS.length];

/** A text in parts, every second one a word that was looked for. shortcut: a word found without its accent is not marked. */
export const marks = (text: string, q: string) => {
  const words = q.trim().split(/\s+/).filter(Boolean).map((w) => w.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"));
  return words.length ? text.split(new RegExp(`(${words.join("|")})`, "i")) : [text];
};

const PLACES: [RegExp, string, string][] = [
  [/calendar|appointment/i, "/calendar/week", "Calendar"],
  [/grocer/i, "/wellbeing/meals", "Groceries"],
  [/food|dinner|meal/i, "/wellbeing/meals", "Meals"],
  [/money|bills?\b|spending/i, "/money", "Money"],
  [/\b(tidy|clean)/i, "/wellbeing/self-care", "Self-care"],
  [/\bnotes?\b/i, "/notes", "Notes"],
  [/\binbox|to-?dos?\b/i, "/plan", "Plan"],
];
/** The page where a step of the reset is done, by the words in it. Most steps have none. */
export const placeOf = (step: string) => { const p = PLACES.find(([re]) => re.test(step)); return p && { href: p[1], name: p[2] }; };

/** The step that sets the big three of the next week: they are written right there. */
export const isBigThree = (step: string) => /\b(?:big|top) (?:three|3)\b/i.test(step);
/** The lines of the text about the next week, three at least. Older texts may have more, and all of them show. */
export const threeOf = (text: string) => { const l = text ? text.split("\n") : []; return [...l, "", "", ""].slice(0, Math.max(3, l.length)); };
/** That text with line `i` written anew. */
export const withLine = (text: string, i: number, words: string) => threeOf(text).with(i, words.replace(/\n/g, " ")).join("\n").replace(/\n+$/, "");

/** When the reset of the week that ends on `sunday` is: one quiet line, never late. */
export function resetWhen(sunday: string, today: string) {
  const n = between(today, sunday);
  if (n < 0) return "";
  return `About 20 minutes. ${n === 0 ? "It is today." : `The next one is ${n === 1 ? "tomorrow" : `in ${n} days`}, and you can start now.`}`;
}

/** The Sunday that ends the week holding `date`. */
export const sundayOf = (date: string) => plus(monday(date), 6);
/** The Sunday whose reset set the big three of the week holding `date`. */
export const setOn = (date: string) => plus(monday(date), -1);
