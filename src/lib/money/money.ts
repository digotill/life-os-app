// Money: Markdown files in money\, read and written by money.rs.
import { invoke } from "@tauri-apps/api/core";
import { ask } from "$lib/ahead";
import { binned } from "$lib/undo.svelte";
import type { Plan, Sheet, Tx } from "./money-logic";

/** `day`: when the amount was typed; without it, it is that of the end of the month. `words`: what a payment to it says in the bank lines. */
export type Account = { name: string; months: { month: string; day?: string; amount: number; cur?: string }[]; words: string[] };

/** The sheet, or in `note` why there is none, and what only the user knows. */
export type More = { sheet: Sheet | null; note: string; answers: { q: string; a: string }[]; /** the kinds for pay and for travel */ pay: string; travel: string };

export const plan = () => ask<Plan>("money_plan");
export const planAdd = (section: "Income" | "Bills" | "Plan", line: string) => invoke<void>("money_plan_add", { section, line });
export const planEdit = (r: { line: number; raw: string }, text: string) => invoke<void>("money_plan_edit", { line: r.line, raw: r.raw, text });
export const planRemove = (r: { line: number; raw: string; name?: string }) => invoke<string>("money_plan_remove", { line: r.line, raw: r.raw }).then(binned(r.name ?? "Line"));
export const setSavings = (amount: number) => invoke<void>("money_savings", { amount });
export const all = () => ask<Tx[]>("money_all");
export const removeTx = (m: string, t: Tx) => invoke<string>("money_remove", { month: m, line: t.line, raw: t.raw }).then(binned(t.desc));
export const setCat = (m: string, t: Tx, cat: string, pattern: string) => invoke<void>("money_set_cat", { month: m, line: t.line, raw: t.raw, cat, pattern });
export const accounts = () => ask<Account[]>("money_accounts");
/** Lines of a statement. `seen`: how many each of their months had when the list was made; with another number now it says no. */
export const addLines = (lines: { date: string; amount: number; desc: string; cat: string }[], seen: Record<string, number>) => invoke<number>("money_import", { lines, seen });
/** `on`: a month, for its end, or a day. */
export const setBalance = (name: string, on: string, amount: number) => invoke<void>("money_balance_set", { name, month: on, amount });
export const dropBalance = (name: string, month: string) => invoke<string>("money_balance_drop", { name, month }).then(binned(`balance of ${name}`));
export const setWords = (name: string, words: string[]) => invoke<void>("money_account_words", { name, words });
/** Lines that look like a second copy: they count once, or each one is real. */
export const setTwice = (from: string, to: string, once: boolean) => invoke<void>("money_twice_set", { from, to, once });
export const more = () => ask<More>("money_more");
export const answer = (q: string, a: string) => invoke<void>("money_answer", { q, a });
export const setBack = (name: string, what: "keep" | "stop" | "trial", date: string) => invoke<void>("money_back_set", { name, what, date });
