// The numbers and words of Plan > Clock. No Tauri or $lib imports, so `npm test` runs it. The background process rings (src-tauri/src/clock/).
export type Alarm = {
  /** the same for as long as the page is open: the line moves when one above it goes */ id?: number;
  line: number; raw: string; on: boolean; time: string; name: string; /** 0 is Monday, none: once */ days: number[]; date: string | null; before: number; gap: number;
  /** the day that is left out */ skip: string | null; /** ms: the alarm itself, and the next ring, which can be an early one */ due: number | null; next: number | null;
};
export type Timer = { name: string; secs: number; /** ms, null while it is paused */ ends: number | null; /** seconds left of a paused one */ left: number };
export type Clock = { alarms: Alarm[]; timer: Timer | null; last: number[]; /** the background process is there, so something rings */ rings: boolean };
export type Want = Pick<Alarm, "time" | "name" | "days" | "before" | "gap">;

export const BEFORE = 10, APART = 60; // the most early rings, and the most minutes between two (clock.rs)
export const FRESH: Want = { time: "07:00", name: "", days: [], before: 3, gap: 5 };
export const wantOf = ({ time, name, days, before, gap }: Want): Want => ({ time, name, days: [...days], before, gap: gap || 5 });
export const sameWant = (a: Want, b: Want) => JSON.stringify(wantOf(a)) === JSON.stringify(wantOf(b));

const two = (n: number) => String(n).padStart(2, "0");
/** 6 and 5 as "06:05". */
export const at = (h: number, m: number) => `${two(h)}:${two(m)}`;
export const parts = (secs: number): [number, number, number] => [Math.floor(secs / 3600), Math.floor(secs / 60) % 60, secs % 60];
/** "4:09", "1:04:09". */
export function clockOf(secs: number) {
  const [h, m, s] = parts(Math.max(0, secs));
  return h ? `${h}:${two(m)}:${two(s)}` : `${m}:${two(s)}`;
}
/** "10 min", "1 h 30 min", "45 s": a used timer on its button. */
export function short(secs: number) {
  const [h, m, s] = parts(secs);
  return [h && `${h} h`, m && `${m} min`, s && `${s} s`].filter(Boolean).join(" ") || "0 s";
}
/** All times one alarm rings, the alarm itself last. */
export function rings(time: string, before: number, gap: number): string[] {
  const [h, m] = time.split(":").map(Number), end = h * 60 + m;
  return Array.from({ length: before + 1 }, (_, i) => { const t = (((end - (before - i) * gap) % 1440) + 1440) % 1440; return at(Math.floor(t / 60), t % 60); });
}
/** "in 7 h 20 min". Under a minute counts as one. */
export function until(ms: number, now: number) {
  const min = Math.max(1, Math.round((ms - now) / 60_000)), d = Math.floor(min / 1440), h = Math.floor(min / 60) % 24, m = min % 60;
  return `in ${(d ? [`${d} ${d === 1 ? "day" : "days"}`, h && `${h} h`] : [h && `${h} h`, m && `${m} min`]).filter(Boolean).join(" ")}`;
}
export const DAYS = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const dayStart = (ms: number) => new Date(ms).setHours(0, 0, 0, 0);
/** "Today", "Tomorrow" or "Friday" for a moment that comes. */
export function dayWord(ms: number, now: number) {
  const n = Math.round((dayStart(ms) - dayStart(now)) / 86_400_000);
  return n <= 0 ? "Today" : n === 1 ? "Tomorrow" : DAYS[(new Date(ms).getDay() + 6) % 7];
}
/** When it comes back: "Every day", "Mon to Fri", "Mon, Wed". */
export function daysWord(days: number[]) {
  const d = [...days].sort((a, b) => a - b).join("");
  if (d === "0123456") return "Every day";
  if (d === "01234") return "Mon to Fri";
  if (d === "56") return "Weekends";
  return [...days].sort((a, b) => a - b).map((n) => DAYS[n].slice(0, 3)).join(", ");
}
/** The line of an alarm in the list. */
export const lineOf = (a: Alarm, now: number) => (a.days.length ? daysWord(a.days) : a.on && a.due ? dayWord(a.due, now) : "Once");
/** The earliest first: by the time they come, those that are off by the time they say. */
export const sorted = (all: Alarm[]) => [...all].sort((a, b) => a.time.localeCompare(b.time) || a.line - b.line);
let ids = 0;
/** Gives each alarm of a new read the id it had: by its words, or by its line when only the words are new. */
export function known(was: Alarm[], all: Alarm[]): Alarm[] {
  const old = [...was], take = (is: (o: Alarm) => boolean) => { const i = old.findIndex(is); return i < 0 ? undefined : old.splice(i, 1)[0].id; };
  const same = all.map((a) => take((o) => o.raw === a.raw && o.line === a.line)).map((id, i) => id ?? take((o) => o.raw === all[i].raw));
  return all.map((a, i) => ({ ...a, id: same[i] ?? take((o) => o.line === a.line) ?? ++ids }));
}
/** The one that rings next. */
export const nextOf = (all: Alarm[]) => all.filter((a) => a.next).sort((a, b) => a.next! - b.next!)[0];
/** When a time comes the next time, for one that is being written. */
export function dueOf(w: Want, now: number) {
  const [h, m] = w.time.split(":").map(Number);
  for (let i = 0; i < 9; i++) {
    const d = new Date(now); d.setDate(d.getDate() + i); d.setHours(h, m, 0, 0);
    if (d.getTime() > now && (!w.days.length || w.days.includes((d.getDay() + 6) % 7))) return d.getTime();
  }
  return now;
}
/** What was typed in one field of a clock: only its last two figures, never over `max`. */
export const typed = (s: string, max: number) => Math.min(max, +s.replace(/\D/g, "").slice(-2) || 0);
/** Seconds left of a timer. */
export const leftOf = (t: Timer | null, now: number) => (!t ? 0 : t.ends === null ? t.left : Math.max(0, Math.ceil((t.ends - now) / 1000)));

const WORDS: Record<string, number> = { h: 3600, m: 60, s: 1 };
/** "timer 10 minutes", "timer 1h 30m", "10 minute timer": the seconds. Null when it says no length. */
export function timerWords(q: string): number | null {
  const s = q.trim().toLowerCase(), m = /^(?:(?:set|start) (?:a |the )?)?(?:timer(?: for| of)? (.+)|(.+?)[ -]timer)$/.exec(s), t = m?.[1] ?? m?.[2];
  if (!t) return null;
  if (/^\d{1,3}$/.test(t)) return +t * 60 || null;
  let secs = 0;
  const rest = t.replace(/(\d{1,3})\s*-?(h(?:ours?|rs?)?|m(?:inutes?|ins?)?|s(?:econds?|ecs?)?)(?![a-z])/g, (_, n, w) => { secs += +n * WORDS[w[0]]; return ""; });
  return secs && secs < 360_000 && !rest.replace(/\band\b|[\s,]/g, "") ? secs : null;
}
/** "alarm 6:15", "wake me at 7", "set an alarm for 7pm gym": time and name. */
export function alarmWords(q: string): { time: string; name: string } | null {
  const m = /^(?:(?:set )?(?:an? )?alarm(?: for| at)?|wake me(?: up)?(?: at)?) (\d{1,2})(?:[:.](\d\d))? ?(am|pm)?(?:,? (?:for |called )?(.+))?$/i.exec(q.trim());
  if (!m) return null;
  let h = +m[1];
  const min = +(m[2] ?? 0), half = m[3]?.toLowerCase();
  if (half) { if (h < 1 || h > 12) return null; h = (h % 12) + (half === "pm" ? 12 : 0); }
  return h > 23 || min > 59 ? null : { time: at(h, min), name: m[4]?.trim() ?? (/^wake/i.test(q.trim()) ? "Wake up" : "") };
}
