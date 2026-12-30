// A typed to-do: "call mum friday 18:00" is "call mum" on Friday at 18:00. The words are read as the calendar reads them, also
// "15:00-15:45" and "15:00 for 45m".
// No Tauri or $lib imports, so `npm test` runs it.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { addDays, cutOut, quickParse, tidy, toHHMM, ymd, type Mark } from "./calendar-time.ts";

/** What a line says. `text` is for the file: the time is its last word, as remind.rs and the calendar look for it. `name` is the line without its time. */
export type Typed = { text: string; name: string; date: string; time: string; marks: Mark[] };

/** Reads the day and the time in `words`. A `date` picked by hand stays, then a day in the words is only a word. `off` as in quickParse.
    `on` is the day of the page, for a time without a day. */
export function typedDay(words: string, now: Date, off: string[] = [], date = "", on = ""): Typed {
  const plain = { text: words.trim(), name: words.trim(), date, time: "", marks: [] };
  const q = quickParse(words, now, off);
  const hours = q.s !== null && q.s < 1440 && (q.e ?? 0) < 1440; // a to-do ends on its day
  const marks = (q.marks as Mark[]).filter((m) => (m.kind === "day" ? !date : hours)).sort((x, y) => x.a - y.a);
  const name = tidy(marks.reduce(cutOut, words));
  if (!marks.length || !/[^\s\p{P}]/u.test(name)) return plain; // a line of only "friday" is about Friday
  const time = hours ? toHHMM(q.s!) + (q.e === null ? "" : `-${toHHMM(q.e)}`) : "";
  // A time without a day is the next one that comes. With words for a day that nobody can read there is no guess.
  const day = date || (marks.some((m) => m.kind === "day") ? ymd(q.date!) : q.odd ? on : on || ymd(addDays(now, q.s! > now.getHours() * 60 + now.getMinutes() ? 0 : 1)));
  return { text: time ? `${name} ${time}` : name, name, date: day, time, marks };
}
