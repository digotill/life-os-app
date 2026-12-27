// Small notes of this machine about the to-dos: which moved, which were ticked today, what was asked. No words of the user's live only here.
import { moved, noteTick, visit, type Moves, type Seen, type Ticked } from "./day-logic";
import { ymd } from "$lib/plan-logic";

type Kept = {
  seen: Seen; moves: Moves;
  ticked: Ticked | null; // the to-dos ticked today
  asked: Ticked | null; // the lines of yesterday that were answered today
  shelf: string; // the day of the last fresh start: late steps of a goal or project before it stay out of Overview
  shown: string; // the day on which the old to-dos were asked for all the same
};
const KEY = "overview.kept", EMPTY: Kept = { seen: { last: "", back: "" }, moves: {}, ticked: null, asked: null, shelf: "", shown: "" };

class Notes {
  now = $state.raw<Kept>(EMPTY);
  constructor() { try { this.now = { ...EMPTY, ...JSON.parse(localStorage.getItem(KEY) ?? "{}") }; } catch {} }
  set(x: Partial<Kept>) {
    this.now = { ...this.now, ...x };
    try { localStorage.setItem(KEY, JSON.stringify(this.now)); } catch {}
  }
  visit(today: string) { if (this.now.seen.last !== today) this.set({ seen: visit(this.now.seen, today) }); }
  answered(text: string) { this.set({ asked: noteTick(this.now.asked, ymd(new Date()), text, true) }); }
}
export const notes = new Notes();

export const noteDone = (text: string, done: boolean) => notes.set({ ticked: noteTick(notes.now.ticked, ymd(new Date()), text, done) });
export const noteMove = (was: { text: string; date: string | null }, text: string, date: string) => {
  const moves = moved(notes.now.moves, was, text, date);
  if (JSON.stringify(moves) !== JSON.stringify(notes.now.moves)) notes.set({ moves });
};
