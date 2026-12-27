// The questions of the first-time setup. No Tauri or $lib imports, so node can test it.

export const STEPS = ["hello", "name", "files", "look", "pages", "country", "done"] as const;
export type Step = (typeof STEPS)[number];

/** The first start on a computer, or one that was closed in the middle of the questions. A paired phone never asks. */
export const mayAsk = (o: { first: boolean; half: boolean; desk: boolean }) => o.desk && (o.first || o.half);
const CHOSEN = ["user_name", "hidden_pages", "cards", "today_order", "background", "glass", "text_size", "menu", "weather_town", "calendar_colors", "calendars_hidden", "backup_dir", "services", "jarvis_claude", "dictation_claude", "foryou_claude", "morning_page"];
/** Settings of somebody who used the app before: then nothing is asked. What the app writes by itself, such as the pill's colours, says nothing. */
export const knows = (file: Record<string, unknown>) => CHOSEN.some((k) => k in file);

/** The step after or before one, never past the ends. */
export const beside = (s: Step, by: 1 | -1): Step => STEPS[Math.max(0, Math.min(STEPS.length - 1, STEPS.indexOf(s) + by))];
/** Which question it is, from 1, and 0 when it is none. */
export const numberOf = (s: Step) => (s === "hello" || s === "done" ? 0 : STEPS.indexOf(s));
export const QUESTIONS = STEPS.length - 2;

export type Home = { path: string; chosen: boolean; onedrive: string | null; documents: string; used: boolean };
export type Place = { path: string; label: string; help: string };
const same = (a: string, b: string) => a.replace(/[\\/]+$/, "").toLowerCase() === b.replace(/[\\/]+$/, "").toLowerCase();
/** The folders to choose from: OneDrive when the computer has it, Documents, and one that is neither, picked now or before. */
export function placesOf(h: Home, picked: string): Place[] {
  const all: Place[] = [];
  if (h.onedrive) all.push({ path: h.onedrive, label: "OneDrive", help: "On all your computers, with a copy online." });
  if (!all.some((p) => same(p.path, h.documents))) all.push({ path: h.documents, label: "Documents", help: "On this computer." });
  const own = picked || h.path;
  if (!all.some((p) => same(p.path, own))) all.push({ path: own, label: own.split(/[\\/]/).filter(Boolean).at(-1) ?? own, help: "A folder of your own." });
  return all;
}
export const samePath = same;
