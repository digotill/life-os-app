// Which of the bank files that the user downloaded have payments for Money. money/waiting.rs finds the files.
// No Tauri or $lib imports, so node can test it.
import type { Tx } from "./money-logic";
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { already, isInterestLine, type Statement } from "./statement.ts";

export type Look = { account: string; state: "in" | "out" };
export type Read = { id: string; got: Statement };

/** How many payments Money lacks, and whether it has most of them. As the window that adds them ticks them. */
function judge(got: Statement, have: Tx[]) {
  const there = already(got.lines, have);
  const wanted = got.lines.filter((l, i) => (!there[i] || there[i].how === "perhaps") && (!got.saver || isInterestLine(l)));
  return { wanted: wanted.length, most: there.filter((x) => x && x.how !== "perhaps").length * 2 >= got.lines.length };
}

/** `offer`: the files to show, with how many payments are new in each. `said`: what is settled without a question.
    A bank has accounts that he keeps out of Money: none of their lines are in it. A file of one of those is no news. On the `first` look
    that is told by the files alone, later also by what was said of earlier ones. */
export function decide(files: Read[], have: Tx[], looks: Record<string, Look>, first: boolean) {
  const offer: { id: string; many: number; got: Statement }[] = [], said: Record<string, Look> = {}, seen = new Set<string>();
  const all = files.map((f) => ({ ...f, ...judge(f.got, have) }));
  const known = new Set([...Object.values(looks).filter((l) => l.state === "in").map((l) => l.account), ...all.filter((f) => f.most).map((f) => f.got.account)]);
  const left = new Set(Object.values(looks).filter((l) => l.state === "out").map((l) => l.account));
  for (const f of all) {
    const account = f.got.account, same = JSON.stringify(f.got.lines);
    const mine = f.most || (account && known.has(account)) || (!(first && have.length) && !(account && left.has(account)));
    if (!f.wanted || !mine || seen.has(same)) said[f.id] = { account, state: f.most || (account && known.has(account)) || seen.has(same) ? "in" : "out" };
    else { offer.push({ id: f.id, many: f.wanted, got: f.got }); seen.add(same); }
  }
  return { offer, said };
}
