// The questions of the driving theory course and the answers to them (theory.md, learning/theory.rs), shared by the lesson and the page Driving test.
import { invoke } from "@tauri-apps/api/core";
import { ask } from "$lib/ahead";
import { saving } from "$lib/run";
import type { Case, Q, State, Test } from "./theory";

export const theory = $state({ problem: "" });
let state = $state.raw<State | null>(null), questions = $state.raw<Q[]>([]), cases = $state.raw<Case[]>([]);
export const data = {
  /** null until the file was read */ get state() { return state; },
  get answers() { return state?.answers ?? {}; },
  get again() { return state?.again ?? {}; },
  get questions() { return questions; },
  get cases() { return cases; },
};

let reading: Promise<unknown> | undefined;
/** The questions come with the app and are read once; the answers each time. */
export async function load() {
  reading ??= import("./questions.json").then((m) => { questions = m.default.questions; cases = m.default.cases; });
  try { await reading; await chain; if (!waiting.length) state = await ask<State>("theory_state"); theory.problem = ""; } catch (e) { theory.problem = `Your answers could not be read: ${e}`; }
}

type Answer = { id: string; right: boolean };
type Job = { answers: Answer[]; test: Test | null };
let waiting: Job[] = []; // a job stays here until it is in the file: one that failed goes again with the next
let chain: Promise<unknown> = Promise.resolve();
const with_ = (s: State, j: Job): State => ({ ...s, answers: { ...s.answers, ...Object.fromEntries(j.answers.map((a) => [a.id, `${s.answers[a.id] ?? ""}${a.right ? "+" : "-"}`])) } });

/** It counts at once, and is written behind it, one save after the other. */
export function save(answers: Answer[], test: Test | null = null) {
  const job = { answers, test };
  waiting.push(job);
  state = with_(state ?? { tests: [], answers: {}, again: {} }, job);
  chain = chain.then(async () => {
    while (waiting.length) {
      const now = await saving(invoke<State>("theory_save", waiting[0]));
      waiting.shift();
      state = waiting.reduce(with_, now);
    }
    theory.problem = "";
  }).catch((e) => { theory.problem = `Your last answers are not saved yet: ${e}. They go along with the next one.`; });
  return chain;
}
