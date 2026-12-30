// Going through a brain dump, thing by thing: the fields of one step and where it goes. Without Svelte or Tauri, so `npm test` runs it.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { parseClock } from "../calendar-time.ts";

export type Question = { key: string; ask: string; choices: string[] };
/** What puts one thing in its place (src-tauri/src/dump/steps.rs): the tool of Jarvis, what is known, and what to ask. */
export type Step = { text: string; said: string; tool: string; args: Record<string, unknown>; ask: Question[]; need: string[]; card: string; out: boolean };
export type Field = { key: string; label: string; kind: "day" | "time" | "number" | "text"; asked: boolean; choices: string[] };

export const ASK = "ask_jarvis"; // looked up or planned in the chat, not by one press

const PLACES: Record<string, string> = {
  add_todo: "To-do", add_event: "Calendar", pause_event: "Calendar", change_event: "Calendar", add_note: "Notes", add_journal: "Journal", add_grocery: "Groceries", add_shopping: "Shopping", add_list_item: "Lists", add_list: "Lists",
  add_spend: "Money", add_income: "Money", set_balance: "Money", set_birthday: "People", add_person: "People", add_gift: "People", add_food: "Meals", add_usual: "Groceries", add_routine: "Self-care", add_cleaning: "Self-care",
  add_reset_step: "Sunday reset", write_reset: "Sunday reset", add_habit: "Habits", tick_habit: "Habits", add_project: "Projects", add_step: "Projects", set_treat: "Plan", log_focus: "Focus", add_trip: "Travel", add_to_trip: "Travel",
  add_media: "your list", set_media: "your list", add_course: "Learning", add_album: "Shopping",
};
const DAYS = ["date", "last", "until", "from", "to", "back", "due", "next", "new_date"], TIMES = ["time", "start", "end", "new_time"], NUMBERS = ["amount", "minutes", "every", "hours", "stars", "day"];
const NAMES: Record<string, string> = { date: "Day", last: "Last day", until: "Until", from: "From", to: "To", back: "On again", due: "Due", time: "Time", start: "From", end: "To", place: "Place", amount: "Amount", minutes: "Minutes", trip: "Trip", new_date: "New day", new_time: "New time", items: "What", things: "What", album: "Album", price: "Price" };

export const fieldsOf = (s: Step): Field[] => {
  const kind = (k: string): Field["kind"] => (DAYS.includes(k) && !(k === "to" && s.tool !== "add_trip") ? "day" : TIMES.includes(k) ? "time" : NUMBERS.includes(k) ? "number" : "text");
  const asked = s.ask.map((q) => ({ key: q.key, label: q.ask, kind: kind(q.key), asked: true, choices: q.choices.map((c) => asValue(kind(q.key), c) ?? "").filter(Boolean) }));
  const told = Object.keys(NAMES).filter((k) => k in s.args && !asked.some((a) => a.key === k)).map((k) => ({ key: k, label: NAMES[k], kind: kind(k), asked: false, choices: [] }));
  return [...asked, ...told];
};

/** A time in its one form, "7 pm" as "19:00". null for what is no time, "" for nothing. */
export function asValue(kind: Field["kind"], text: string): string | null {
  const t = text.trim();
  if (kind === "day") return !t || /^\d{4}-\d\d-\d\d$/.test(t) ? t : null;
  if (kind !== "time" || !t) return t;
  const m = parseClock(/^[1-7]$/.test(t) ? `${t}pm` : t); // a bare 1 to 7 is the afternoon, as for Jarvis
  return m == null ? null : `${String(Math.floor(m / 60) % 24).padStart(2, "0")}:${String(m % 60).padStart(2, "0")}`;
}

export const known = (s: Step, key: string) => { const v = s.args[key]; return Array.isArray(v) ? v.join(", ") : v == null ? "" : String(v); };

/** Where it goes with these answers. Without a thing it needs, such as the day of an event, it becomes a to-do. */
export const placeOf = (s: Step, given: Record<string, string> = {}) => (s.need.every((k) => (given[k] ?? known(s, k)).trim()) ? PLACES[s.tool] ?? "Life OS" : "To-do");
/** Nothing to ask: these can all go with one press. */
export const clear = (s: Step) => s.tool !== ASK && !s.ask.length;
