// What the kept statements say about the accounts: which one the lines of Money are of, and what is in the others.
// papers.rs keeps the files. No Tauri or $lib imports, so node can test it.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { already, type Statement } from "./statement.ts";
// @ts-expect-error the same
import { type Point } from "./books.ts";
// @ts-expect-error the same
import { p2, type Tx } from "./money-logic.ts";

/** `end`: the last balance on it. `mine`: most of its payments stand in Money. */
export type Fact = { account: string; from: string; to: string; end: number | null; lines: number; saver: boolean; mine: boolean; bad: boolean };
export type Paper = { id: string; name: string; /** in the folder of Life OS */ kept: boolean; fact?: Fact };
export const BAD: Fact = { account: "", from: "", to: "", end: null, lines: 0, saver: false, mine: false, bad: true };

export function factOf(got: Statement, have: Tx[]): Fact {
  const there = already(got.lines, have).filter((x) => x && x.how !== "perhaps").length;
  return { account: got.account, from: got.from, to: got.to, end: got.end, lines: got.lines.length, saver: got.saver, mine: !got.saver && there * 2 >= got.lines.length, bad: false };
}

const facts = (papers: Paper[]) => papers.flatMap((p) => (p.fact && !p.fact.bad ? [p.fact] : []));
/** The accounts whose lines are the ones of Money: most often one, the one of each day. */
export const mains = (papers: Paper[]) => [...new Set(facts(papers).filter((f) => f.mine && f.account).map((f) => f.account))];

/** Each other account of his, with the last balance on its statements up to this day. Its lines are not in Money, its balance counts.
    `known`: Money knows the balance of the account of each day itself. Else that one stands here too, as its statement has it. */
export function others(papers: Paper[], day: string, known = true): { name: string; amount: number; on: string; saver: boolean }[] {
  const main = known ? mains(papers) : [], by = Map.groupBy(facts(papers).filter((f) => f.account && f.end !== null && f.to <= day && !main.includes(f.account)), (f) => f.account);
  return [...by].map(([name, l]) => { const f = l.reduce((a, b) => (b.to > a.to ? b : a)); return { name, amount: f.end!, on: f.to, saver: f.saver }; }).sort((a, b) => b.amount - a.amount);
}

/** The balances of the account of each day, as the statements print them, beside those he typed. With the lines of two accounts in Money
    a paper knows only its own half, so then none of them counts. */
export function printed(papers: Paper[], typed: Point[]): Point[] {
  const main = mains(papers), days = new Set(typed.map((p) => p.date));
  if (main.length !== 1) return typed;
  const own = facts(papers).filter((f) => f.account === main[0] && f.end !== null && !days.has(f.to)).map((f) => ({ date: f.to, amount: p2(f.end!), inside: true }));
  return [...typed, ...new Map(own.map((p) => [p.date, p])).values()].sort((a, b) => (a.date < b.date ? -1 : 1));
}
