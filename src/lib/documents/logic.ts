// Pure words and order of Documents. No Tauri or $lib imports, so `npm test` runs it.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { inWords } from "../near-logic.ts";
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { between } from "../plan-logic.ts";

/** One paper, from documents/mod.rs. `from` is the day the bell starts to say that something ends. `copy`: OneDrive made it a second time. */
export type Doc = { id: string; name: string; kind: string; ends: string; from: string; what: "jpg" | "png" | "webp" | "pdf"; size: number; added: string; small: string; copy: boolean };
/** What the bell knows: days, and nothing about which paper. */
export type Due = { from: string; ends: string };

/** The first has its reminder 9 months before, the others 2 (documents/mod.rs, SLOW). */
export const KINDS = ["Passport or ID", "Bank card", "Medical", "Insurance", "Contract", "Study or work", "Other"];

export const near = (d: Due, today: string) => !!d.ends && d.from <= today;

/** What ends first stands first once its reminder has started; the rest by name, as they come. */
export const inOrder = (all: Doc[], today: string) => [
  ...all.filter((d) => near(d, today)).sort((a, b) => a.ends.localeCompare(b.ends)),
  ...all.filter((d) => !near(d, today)),
];

/** "Ends in 3 weeks", "Ended 4 days ago", "" with no last day. The last day itself still counts. */
export const endsSays = (ends: string, today: string) => (ends ? `${ends < today ? "Ended" : "Ends"} ${inWords(ends, today)}` : "");

/** The one line of the bell for all of them, seen by whoever looks at the screen: the same words for every paper, with no name, no
    kind, no number and no time. A long time before the end would say that it is a passport.
    The key goes into the storage of the window when you hide the line, so it has no day in it, and nothing of an early start. */
export function bellLine(due: Due[], today: string): { key: string; title: string; sub: string } | null {
  const all = due.filter((d) => near(d, today)).map((d) => between(today, d.ends)).sort((a, b) => a - b);
  if (!all.length) return null;
  return { key: `document ${all.length} ${all[0] < 0 ? "past" : all[0] <= 14 ? "close" : "soon"}`, title: "A paper runs out soon", sub: "" };
}
