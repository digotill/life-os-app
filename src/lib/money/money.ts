// Money: Markdown files in money\, read and written by money.rs.
import { invoke } from "@tauri-apps/api/core";
import { ask } from "$lib/ahead";
import { binned, offerBack } from "$lib/undo.svelte";
import { catText, low, type Cat, type Plan, type Sheet, type Tx, type Year } from "./money-logic";
import type { Fact, Paper } from "./papers";
import type { Look } from "./waiting";

/** `day`: when the amount was typed; without it, it is that of the end of the month. `words`: what a payment to it says in the bank lines. */
export type Account = { name: string; months: { month: string; day?: string; amount: number; cur?: string }[]; words: string[]; /** its file says that it holds savings */ saver?: boolean };

/** The sheet, or in `note` why there is none, and what comes in in a year. */
export type More = { sheet: Sheet | null; note: string; /** the kinds for pay and for travel */ pay: string; travel: string; year: Year };

export const plan = () => ask<Plan>("money_plan");
export const planAdd = (section: "Income" | "Bills" | "Plan", line: string) => invoke<void>("money_plan_add", { section, line });
export const planEdit = (r: { line: number; raw: string }, text: string) => invoke<void>("money_plan_edit", { line: r.line, raw: r.raw, text });
export const planRemove = (r: { line: number; raw: string; name?: string }) => invoke<string>("money_plan_remove", { line: r.line, raw: r.raw }).then(binned(r.name ?? "Line"));
/** What a kind may cost in a month, with Undo. `was`: its line in the plan, without one it gets one. */
export async function setLimit(was: Cat | undefined, name: string, amount: number) {
  await (was ? planEdit(was, catText(name, amount)) : planAdd("Plan", catText(name, amount)));
  offerBack("Plan changed:", name, async () => {
    const now = (await invoke<Plan>("money_plan")).plan.find((c) => low(c.name) === low(name) && c.amount === amount);
    if (!now) throw "The plan changed since. Nothing was taken back.";
    await (was ? planEdit(now, catText(was.name, was.amount)) : invoke("money_plan_remove", { line: now.line, raw: now.raw }));
  });
}
export const all = () => ask<Tx[]>("money_all");
export const removeTx = (m: string, t: Tx) => invoke<string>("money_remove", { month: m, line: t.line, raw: t.raw }).then(binned(t.desc));
/** A payment in cash with other words, another sum or another day. */
export const editTx = (m: string, t: Tx, to: { date: string; amount: number; desc: string; cat: string }) => invoke<void>("money_edit", { month: m, line: t.line, raw: t.raw, to });
export const setCat = (m: string, t: Tx, cat: string, pattern: string) => invoke<void>("money_set_cat", { month: m, line: t.line, raw: t.raw, cat, pattern });
export const accounts = () => ask<Account[]>("money_accounts");
/** Lines of a statement. `seen`: how many each of their months had when the list was made; with another number now it says no. */
export const addLines = (lines: { date: string; amount: number; desc: string; cat: string; cash?: boolean }[], seen: Record<string, number>) => invoke<number>("money_import", { lines, seen });
/** `on`: a month, for its end, or a day. */
export const setBalance = (name: string, on: string, amount: number) => invoke<void>("money_balance_set", { name, month: on, amount });
export const dropBalance = (name: string, month: string) => invoke<string>("money_balance_drop", { name, month }).then(binned(`balance of ${name}`));
/** One more balance of savings, with what is in it on `day`. */
export const addAccount = (name: string, day: string, amount: number) => invoke<void>("money_account_add", { name, day, amount });
export const renameAccount = (name: string, to: string) => invoke<void>("money_account_rename", { name, to });
export const dropAccount = (name: string) => invoke<string>("money_account_drop", { name }).then(binned(name));
export const setWords = (name: string, words: string[]) => invoke<void>("money_account_words", { name, words });
/** Lines that look like a second copy: they count once, or each one is real. */
export const setTwice = (from: string, to: string, once: boolean) => invoke<void>("money_twice_set", { from, to, once });
export const more = () => ask<More>("money_more");
export const setBack = (name: string, what: "keep" | "stop" | "trial", date: string) => invoke<void>("money_back_set", { name, what, date });
/** The bank files he downloaded, nobody looked at yet, and what was found in earlier ones. */
export const waiting = () => invoke<{ files: { id: string; name: string }[]; looks: Record<string, Look>; first: boolean }>("money_waiting");
export const waitingRead = (id: string) => invoke<string>("money_waiting_read", { id });
export const waitingSaid = (looks: Record<string, Look>) => invoke<void>("money_waiting_said", { looks });

// The statements that Life OS keeps, and those in the Money folder (papers.rs). `data` is a file as base64.
export const papers = () => invoke<Paper[]>("money_papers");
export const keepPaper = (name: string, data: string) => invoke<string>("money_paper_keep", { name, data });
export const tellPapers = (facts: Record<string, Fact>) => invoke<void>("money_papers_told", { facts });
export const readPaper = (id: string) => invoke<string>("money_paper_read", { id });
export const paperPages = (id: string) => invoke<number>("money_paper_pages", { id });
export const paperPage = (id: string, page: number, width: number) => invoke<ArrayBuffer>("money_paper_page", { id, page, width });
export const dropPaper = (p: Paper) => invoke<string>("money_paper_drop", { id: p.id }).then(binned(p.name));
