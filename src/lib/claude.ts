/** Three lines of claude/mod.rs, the first two are the ones that a key helps against. tests/claude.test.mjs holds them against the Rust side. */
export const NO_KEY = "Claude needs a key of your own first.";
export const BAD_KEY = "Claude does not know this key.";
export const SPENT = "The Claude credits are used up. Everything else in Life OS goes on.";

/** Whether this problem goes away with a key, so a button to its field stands beside it (ui/KeyLink.svelte). */
export const needsKey = (problem: string) => problem.includes(NO_KEY) || problem.includes(BAD_KEY);

/** No fault of the app and nothing broken: such a line stands there without the colour of a problem. */
export const calm = (problem: string) => needsKey(problem) || problem.includes(SPENT);

/** The use of one feature this month, as claude/used.rs counted it. */
export type Used = { name: string; asks: number; tokens: number; dollars: number };

export const money = (d: number) => (d > 0 && d < 0.01 ? "under $0.01" : `about $${d.toFixed(2)}`);
export const total = (month: Used[]) => month.reduce((n, l) => n + l.dollars, 0);
