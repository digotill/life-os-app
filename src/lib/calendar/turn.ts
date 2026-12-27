// How one view of the calendar becomes another one. A day of the month grows into the Day view, a month of the year into Month, a day of the
// week from its column, and on the way back Day shrinks into its box and Week into its row. What moves is one empty card, from box to
// box: both calendars stand still, the old one goes and the hours come once the card is nearly there, so no two texts lie over each other.
// A press halfway turns it round from where it is. Where no box fits, such as Details, the old view goes first and then the new one comes.
//
// The markup: the view is `[data-body]`, its card `[data-room]` (without one the whole view). What stands for a day has `data-day`, for a
// month `data-month`. Only for a mouse or a finger: a key changes at once. It is the only move of a change of the view: the page tells
// ui/glides.ts to leave this change alone. No $lib imports, so node can test the sums.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { addDays, weekRange, ymd } from "../calendar-time.ts";
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { at, type CalView } from "./view.ts";

export type Box = { left: number; top: number; width: number; height: number };

const MS = 280, LEAVE = 56, STAND = 110, COME = 160, RISE = 200; // STAND: the card is nine tenths of its way there
const DIM = 0.35, DIMS = 140; // how far, and how fast, the old view goes back while the next one is still being built
const OUT = "cubic-bezier(0.23, 1, 0.32, 1)";
const STEPS = 20; // frames of the card, worked out before it starts

/** The way of the card, cubic-bezier(0.32, 0.72, 0, 1): how far it is, 0 to 1, when `t` of its time is over. */
export function eased(t: number): number {
  if (t <= 0 || t >= 1) return Math.min(1, Math.max(0, t));
  const on = (a: number, b: number, s: number) => 3 * (1 - s) ** 2 * s * a + 3 * (1 - s) * s ** 2 * b + s ** 3;
  let lo = 0, hi = 1;
  for (let i = 0; i < 24; i++) { const s = (lo + hi) / 2; if (on(0.32, 0, s) < t) lo = s; else hi = s; }
  return on(0.72, 1, lo);
}
/** What is left of the old view `ms` after the press. */
export const dimmed = (ms: number) => 1 - (1 - DIM) * Math.min(1, Math.max(0, ms / DIMS));
/** Where the card is seen: the browser draws a straight line from each of the frames to the next. */
export function shown(t: number): number {
  const i = Math.min(STEPS - 1, Math.floor(t * STEPS)), a = eased(i / STEPS);
  return a + (eased((i + 1) / STEPS) - a) * (t * STEPS - i);
}
export const between = (a: Box, b: Box, n: number): Box => ({ left: a.left + (b.left - a.left) * n, top: a.top + (b.top - a.top) * n, width: a.width + (b.width - a.width) * n, height: a.height + (b.height - a.height) * n });
/** The smallest box round all of them. */
export function round(all: Box[]): Box | null {
  if (!all.length) return null;
  const left = Math.min(...all.map((b) => b.left)), top = Math.min(...all.map((b) => b.top));
  return { left, top, width: Math.max(...all.map((b) => b.left + b.width)) - left, height: Math.max(...all.map((b) => b.top + b.height)) - top };
}
/** What of `b` lies in `room`; null when that is less than half of it, and also less than 160 px: the card of a full day is taller than a phone. */
export function inside(b: Box, room: Box): Box | null {
  const left = Math.max(b.left, room.left), top = Math.max(b.top, room.top);
  const c = { left, top, width: Math.min(b.left + b.width, room.left + room.width) - left, height: Math.min(b.top + b.height, room.top + room.height) - top };
  return c.width > 0 && c.width * 2 >= b.width && c.height >= Math.min(b.height / 2, 160) ? c : null;
}
/** What the narrower view is in the wider one: a day, the days of its week, or a month. Null: it has no place there. */
export function placeOf(wide: CalView, narrow: CalView, day: Date): { month: string } | { days: string[] } | null {
  if (wide === "details" || at(wide) <= at(narrow)) return null;
  if (narrow === "month") return { month: ymd(day).slice(0, 7) };
  return { days: narrow === "day" ? [ymd(day)] : Array.from({ length: 7 }, (_, i) => ymd(addDays(weekRange(day)[0], i))) };
}
/** How a part laid out over `own` looks when it covers `b`, with round corners of `r` px. */
export function pose(b: Box, own: Box, r: number): { transform: string; clipPath: string } {
  const w = b.width / own.width, h = b.height / own.height;
  return { transform: `translate(${(b.left - own.left).toFixed(2)}px, ${(b.top - own.top).toFixed(2)}px) scale(${w.toFixed(5)}, ${h.toFixed(5)})`, clipPath: `inset(0px round ${(r / w).toFixed(2)}px / ${(r / h).toFixed(2)}px)` };
}

const rect = (e: Element): Box => { const r = e.getBoundingClientRect(); return { left: r.left, top: r.top, width: r.width, height: r.height }; };
const seen = (e: Element) => +getComputedStyle(e).opacity;
const bodyOf = (page: HTMLElement) => page.querySelector<HTMLElement>(":scope > [data-body]");
const roomOf = (body: HTMLElement) => body.querySelector<HTMLElement>("[data-room]") ?? body;
const put = (e: HTMLElement, b: Box) => Object.assign(e.style, { left: `${b.left}px`, top: `${b.top}px`, width: `${b.width}px`, height: `${b.height}px` });
/** The box as it stands in the page, which can be scrolled. */
const local = (b: Box, page: Box): Box => ({ ...b, left: b.left - page.left, top: b.top - page.top });

/** The part of the window that shows the page. */
function windowOf(page: HTMLElement): Box {
  const main = page.closest(".main");
  return main ? rect(main) : { left: 0, top: 0, width: innerWidth, height: innerHeight };
}
/** The card of a view, as far as it shows: the hours of a phone go on under the window. */
function roomIn(page: HTMLElement, body: HTMLElement): Box {
  const r = rect(roomOf(body)), w = windowOf(page), foot = w.top + w.height + 24;
  return { ...r, height: Math.max(40, Math.min(r.top + r.height, foot) - r.top) };
}
/** Where the narrower view stands in the wider one. */
function boxIn(page: HTMLElement, body: HTMLElement, wide: CalView, narrow: CalView, day: Date): Box | null {
  const is = placeOf(wide, narrow, day);
  if (!is) return null;
  const month = body.querySelector<HTMLElement>(`[data-month="${ymd(day).slice(0, 7)}"]`);
  const all = "month" in is ? (month ? [month] : []) : is.days.flatMap((d) => [...(month ?? body).querySelectorAll<HTMLElement>(`[data-day="${d}"]`)]);
  let box = round(all.map(rect));
  if (!box) return null;
  const room = rect(roomOf(body));
  if (all[0].closest(".tg")) box = { ...box, top: room.top, height: room.height }; // a day of the week is its whole column
  return inside(box, round([room, box])!) && inside(box, windowOf(page)) && box;
}

type Picture = { el: HTMLElement; view: CalView; box: Box; scrolled: [HTMLElement, number][] };
/** A copy of a view that nobody can press, to stand where the view stood. */
function pictureOf(body: HTMLElement, view: CalView): Picture {
  const el = body.cloneNode(true) as HTMLElement, fields = "input, textarea", real = body.querySelectorAll<HTMLInputElement>(fields);
  el.querySelectorAll<HTMLInputElement>(fields).forEach((f, i) => { f.value = real[i].value; });
  el.querySelectorAll(".pop-at, .popwrap, .pick, [data-gone]").forEach((x) => x.remove());
  el.querySelectorAll("[id]").forEach((x) => x.removeAttribute("id"));
  delete el.dataset.body;
  delete el.dataset.turn;
  el.inert = true;
  const scrollers = ".weeks, .side", mine = [...el.querySelectorAll<HTMLElement>(scrollers)], its = [...body.querySelectorAll<HTMLElement>(scrollers)];
  return { el, view, box: rect(body), scrolled: mine.map((e, i): [HTMLElement, number] => [e, its[i]?.scrollTop ?? 0]).filter(([, top]) => top) };
}

type Card = { from: Box; to: Box; run: Animation };

export class Turn {
  #layer: HTMLElement | undefined; // what moves
  #picture: Picture | undefined; // the view that goes
  #card: Card | undefined;
  #runs: Animation[] = [];
  #held: { from: Box | null; room: Box; old: Picture; shows: number; led?: number; back?: { view: CalView; shows: number }; body: HTMLElement } | undefined;

  /** Where the card is now, in the window. */
  #now(page: Box): Box | undefined {
    const c = this.#card;
    if (!c) return;
    const b = between(c.from, c.to, shown(c.run.effect?.getComputedTiming().progress ?? 1));
    return { ...b, left: b.left + page.left, top: b.top + page.top };
  }

  #dim: { run: Animation; at: number; off: ReturnType<typeof setTimeout> } | undefined;

  /** At the press, a picture of the window before the change: building the next view takes 0.1 s and more, and nothing would move in that
   *  time. This fade goes on by itself while it is built, and `go` takes over where it is. */
  lead(page: HTMLElement) {
    const body = bodyOf(page);
    if (!body || this.#layer || this.#dim) return;
    const run = body.animate({ opacity: [1, DIM] }, { duration: DIMS, fill: "forwards" });
    this.#dim = { run, at: performance.now(), off: setTimeout(() => this.#undim(), 900) }; // the change did not come
  }
  #undim() {
    clearTimeout(this.#dim?.off);
    this.#dim?.run.cancel();
    this.#dim = undefined;
  }

  /** Before the change to the view `to` on `day`: how all of it stands now. A picture of the view stays in its place until the new one is there. */
  hold(page: HTMLElement, view: CalView, to: CalView, day: Date) {
    const body = bodyOf(page), here = rect(page);
    if (!body) return this.stop();
    const again = this.#held?.body === body ? this.#held : undefined; // a second press before the first change came
    const from = this.#now(here) ?? (at(to) < at(view) ? boxIn(page, body, view, to, day) : roomIn(page, body));
    const led = this.#dim?.at;
    this.#undim();
    const shows = again?.shows ?? seen(body), back = again?.back ?? (this.#picture && { view: this.#picture.view, shows: seen(this.#picture.el) });
    const old = again?.old ?? pictureOf(body, view), wears = page.className;
    this.stop();
    this.#held = { from, room: here, old, shows, led, back, body };
    const layer = this.#layer = document.createElement("div");
    layer.className = wears; // the look of a view hangs on the classes of the page, and those change with the view
    layer.dataset.gone = layer.dataset.still = "";
    layer.ariaHidden = "true";
    layer.style.cssText = `position:absolute;inset:0;height:auto;min-height:0;margin:0;overflow:visible;pointer-events:none;display:block`;
    layer.append(old.el);
    this.#lay(here);
    old.el.style.opacity = String(shows);
    body.before(layer);
    for (const [e, top] of old.scrolled) e.scrollTop = top;
    body.style.opacity = "0"; // the picture stands for it, so a day of another month never shows that month first
  }
  /** The picture stands where the view stood in the window, also when the page is scrolled otherwise by now. */
  #lay(page: Box) {
    const { el, box } = this.#held!.old;
    el.style.position = "absolute";
    el.style.margin = "0";
    put(el, local(box, page));
  }

  /** After the change: the new view is there. `day` is the day it stands on. */
  go(page: HTMLElement, view: CalView, day: Date) {
    const held = this.#held, layer = this.#layer, body = bodyOf(page);
    this.#held = undefined;
    if (!held || !layer) return;
    held.body.style.opacity = "";
    if (!body) return this.stop();
    const { old, back } = held, near = at(view) < at(old.view);
    let to = held.from && (near ? roomIn(page, body) : boxIn(page, body, view, old.view, day));
    if (held.from && !to && !near) { // the year is long: its month comes into view first
      const is = body.querySelector(`[data-month="${ymd(day).slice(0, 7)}"]`);
      is?.scrollIntoView({ block: "center", behavior: "instant" });
      to = is && boxIn(page, body, view, old.view, day);
    }
    if (near) body.before(layer); else body.after(layer); // from below: the wider view, the card, the narrower view
    const here = rect(page), was = back?.view === view ? back.shows : 0;
    this.#held = held; this.#lay(here); this.#held = undefined;
    this.#picture = old;
    const card = held.from && to ? { from: local(held.from, here), to: local(to, here) } : null;
    this.#runs.push(old.el.animate({ opacity: [held.led === undefined ? held.shows : dimmed(performance.now() - held.led), 0] }, { duration: card && near ? STAND : LEAVE, easing: "ease-out", fill: "both" }));
    old.el.style.opacity = "0";
    if (card) this.#send(layer, card.from, card.to, near);
    // What is already half there, when he turned it round, comes on from there.
    const some = was > 0.05, wait = some ? 0 : card && near ? STAND : LEAVE;
    this.#runs.push(card
      ? body.animate({ opacity: [was, 1] }, { delay: wait, duration: COME, easing: "ease-out", fill: "backwards" })
      : body.animate([{ opacity: was, transform: `translateY(${8 * (1 - was)}px)` }, { opacity: 1, transform: "none" }], { delay: wait, duration: RISE, easing: OUT, fill: "backwards" }));
    const mine = this.#runs;
    Promise.all(mine.map((a) => a.finished)).then(() => { if (this.#runs === mine) this.stop(); }, () => {});
  }
  /** The empty card: a face with an edge of 1 px round it, and its shadow. Nothing of it is stretched, its corners stay round. */
  #send(layer: HTMLElement, from: Box, to: Box, near: boolean) {
    const box = document.createElement("div"), run = { duration: MS, fill: "both" as const };
    box.className = "turncard";
    const wide = (b: Box, by: number): Box => ({ left: b.left - by, top: b.top - by, width: b.width + 2 * by, height: b.height + 2 * by });
    const small = (b: Box) => Math.min(20, b.width / 2, b.height / 2, 8 + Math.min(b.width, b.height) / 12), all: Animation[] = [];
    for (const [name, by] of [["shade", 0], ["edge", 1], ["face", 0]] as const) {
      const e = document.createElement("i"), own = wide(to.width * to.height > from.width * from.height ? to : from, by);
      e.className = name;
      put(e, own);
      box.append(e);
      const frames = Array.from({ length: STEPS + 1 }, (_, i) => { const b = between(from, to, eased(i / STEPS)); return pose(wide(b, by), own, small(b) + by); });
      all.push(e.animate(name === "shade" ? frames.map(({ transform }) => ({ transform })) : frames, run));
    }
    // At the end the new view has a card or a box of its own there.
    if (near) layer.append(box); else layer.prepend(box);
    all.push(box.animate({ opacity: [1, 1, 0], offset: [0, 0.7, 1] }, run));
    this.#card = { from, to, run: all[0] };
    this.#runs.push(...all);
  }

  /** Stands still at once. */
  stop() {
    this.#undim();
    if (this.#held) this.#held.body.style.opacity = "";
    this.#held = this.#card = this.#picture = undefined;
    const runs = this.#runs;
    this.#runs = [];
    for (const a of runs) a.cancel();
    this.#layer?.remove();
    this.#layer = undefined;
  }
}

// The next day, week, month or year slides in from the side it comes from, as the week strip of Today does.
// Only for a mouse or a finger: a key press can repeat, so it moves things at once.
export function turnIn(els: Iterable<HTMLElement>, dir: number) {
  for (const el of els) {
    const last = el.getAnimations().find((a) => a.id === "turn");
    const seen = last ? getComputedStyle(el).opacity : "0"; // a second press goes on from what is seen, it does not blink
    last?.cancel();
    el.animate([{ transform: `translateX(${Math.sign(dir) * 16}px)`, opacity: seen }, { transform: "none", opacity: 1 }], { id: "turn", duration: 220, easing: "cubic-bezier(0.23, 1, 0.32, 1)" });
  }
}
