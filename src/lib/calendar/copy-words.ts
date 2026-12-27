// The words of the card that brings the calendar out of Google (Gate.svelte). No Tauri imports, so node can test them.
/** `here`: the events that are right here. `off`: what is not the same, each with its title and day. */
export type Row = { name: string; google: number; here: number; days_google: number; days_here: number; off: string[] };
/** How the last press went. `empty`: he never had a calendar, so he may start with an empty one. */
export type Tried = { empty: boolean; at: number; done: boolean; say: string; rows: Row[]; notes: string[]; busy: "" | "sign" | "copy" | "empty"; problem: string };

/** What the card says under its title. `why`: the reason the calendar gives for having no list, "" when it has one. */
export function copyWords(why: string, tried: Pick<Tried, "empty" | "busy">, phone: boolean): string {
  if (phone) return "Your events are still in Google Calendar. Open Life OS on the laptop and press the button there.";
  if (tried.busy === "copy") return "Reading every event and comparing it. This can take a few minutes.";
  if (tried.busy === "sign") return "Finish it in your browser.";
  if (why === "not signed in") return "Sign in with Google first, so your events can be read.";
  if (why === "not set up") return tried.empty ? "There is no calendar here and no way to Google. If you use Life OS on another computer, wait until OneDrive is done." : "This computer has no way to Google. Press the button on the computer where you signed in.";
  return "Life OS copies every event and compares it with Google, which is only read. After that Life OS keeps the calendar itself: a change here does not show in Google, and a change there does not show here. Guests, reminders and video links stay in Google.";
}

const names = (l: { name: string }[]) => l.map((c) => c.name).join(", ").replace(/, ([^,]*)$/, " and $1");
/** The calendars of other people, named before the button is pressed: nothing of theirs comes any more. */
export function sharedWords(cals: { name: string; writable: boolean; shared?: boolean }[]): string[] {
  const read = cals.filter((c) => c.shared && !c.writable), both = cals.filter((c) => c.shared && c.writable);
  return [
    read.length === 1 ? `${names(read)}: this one will no longer get changes from its owner. You can only read it.` : read.length ? `${names(read)}: these will no longer get changes from their owners. You can only read them.` : "",
    both.length === 1 ? `${names(both)}: this one will no longer get changes from its owner and the others, and they will not see yours.` : both.length ? `${names(both)}: these will no longer get changes from their owners and the others, and they will not see yours.` : "",
  ].filter(Boolean);
}

const SAYS: Record<string, string> = { offline: "You are offline. Connect and press again.", "not signed in": "Sign in with Google again first.", "not set up": "This computer has no way to Google." };
/** What went wrong at the last press, a line for each fault. */
export function trouble(tried: Pick<Tried, "busy" | "done" | "say" | "problem" | "rows">): string[] {
  const said = tried.problem || tried.say;
  if (tried.busy || tried.done || !said) return [];
  return [`Nothing was copied. ${SAYS[said] ?? said.replace(/([^.])$/, "$1.")}`, ...tried.rows.flatMap((r) => r.off.map((o) => `${r.name}: ${o}`))];
}

const some = (n: number, what: string) => `${n} ${what}${n === 1 ? "" : "s"}`;
export const countWords = (r: Row) => `${some(r.here, "event")}, on ${some(r.days_here, "day")}`;
