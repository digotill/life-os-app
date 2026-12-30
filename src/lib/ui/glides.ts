// What a press opens, closes or moves on a page glides, on every page, with nothing to write there: a part that comes fades in,
// one that goes fades out in its place, and what stands under it glides to its new place. The layout starts it once.
// What a pressed line opens under itself unfolds, and folds when it goes, with the one move of fold.ts. So the line needs `aria-expanded`,
// or it is the <summary> of a <details>.
// A press that changes a whole view: the old one goes, then the new one comes, never both. What goes farther than FAR does not glide, it
// fades in at its new place.
// It leaves alone what moves by itself (a Svelte transition, animate:flip, an animation of its own), what a key that repeats or
// typing changes, and everything under `data-still`. A new view with an entrance of its own plays that one, once the old view has gone.
// `data-enters` on it says: I bring my own entrance and its waiting. Then only the old view goes, and nothing here touches the new one.
// Only transform and opacity, each from where the part is seen now, so a glide can be turned round halfway. Never `composite: "add"`: the
// graphics chip does not play that, and the glide stutters while the page is busy.
import { flushSync } from "svelte";
import { afterSwap } from "$lib/motion";
import { LEAVE } from "$lib/shell/moves";
import { pieces, veil } from "$lib/look/veil";
import { VIEW, anew, around, byPlace, byWords, covers, isCard, shift, views, type Box, type Part, type Step } from "./glide-logic";
import type { Go } from "./fold-logic";
import { fold, foldOf, folding, isFold, stood, takeOver } from "./fold";

const EASE = "cubic-bezier(0.23, 1, 0.32, 1)", MS = 240, AFTER = 1500; // ms after a press in which a change belongs to it
type Seen = Box & { scroll: number };

let seen = new Map<Element, Seen>(); // where each part in view stood
const own = new WeakSet<Element>(); // it has a transition of its own
const outs = new WeakSet<Element>(); // the one that takes it away
const runs = new WeakMap<Element, { a: Animation; from: Step; rest: string }>(); // glides on their way. `rest`: its own transform
let rests = new Map<Element, string>(); // the same, read for all at once before the first one moves

const still = (e: Element) => !!e.closest("[data-still]");
const changing = () => document.documentElement.dataset.vt !== undefined; // the whole page moves: nothing stands where it belongs
let half: Element | null = null; // with two pages: the one that was pressed
const scroller = () => (half?.isConnected ? (half as HTMLElement) : document.querySelector<HTMLElement>(".main"));
let scrolled = 0; // how far the page was scrolled last. A page that got shorter pulls its scroll along: that is a move to glide, not a scroll
/** How far its own glide still holds it away from its place. */
const left = (e: Element): Step => { const r = runs.get(e), by = r ? 1 - (r.a.effect?.getComputedTiming().progress ?? 1) : 0; return { x: r ? r.from.x * by : 0, y: r ? r.from.y * by : 0 }; };
let offs = new Map<Element, Step>(); // the same, with what it stands in, for one look at many parts
function off(e: Element): Step {
  const known = offs.get(e);
  if (known) return known;
  const on = e.parentElement && !e.matches(".page") ? off(e.parentElement) : { x: 0, y: 0 }, l = e.matches(".page") ? on : left(e), all = { x: on.x + l.x, y: on.y + l.y };
  offs.set(e, all);
  return all;
}
const boxOf = (e: Element): Box => { const r = e.getBoundingClientRect(), o = off(e); return { top: r.top - o.y, left: r.left - o.x, width: r.width, height: r.height }; };

/** The parts that something else moves now: another part of the app, or the page itself. `fades`: takes those that only fade. */
function moved(fades?: Set<Element>): Set<Element> {
  const out = new Set<Element>();
  for (const a of document.getAnimations()) {
    const f = a.effect;
    if (a.playState !== "running" || !(f instanceof KeyframeEffect) || !f.target || runs.get(f.target)?.a === a) continue;
    const keys = f.getKeyframes();
    if (keys.some((k) => k.transform ?? k.translate ?? k.scale ?? k.height)) out.add(f.target);
    else if (fades && keys.some((k) => k.opacity) && shows.get(f.target) !== a) fades.add(f.target);
  }
  return out;
}

/** Notes where the parts in view stand. What is out of view, or on its way by itself, is left out with all that is in it. */
function look() {
  seen = new Map();
  const page = scroller()?.querySelector(".page"), scroll = (scrolled = scroller()?.scrollTop ?? 0), going = moved();
  if (!page || still(page) || changing()) return;
  offs = new Map();
  let level: Element[] = [page]; // the big parts first, so a long list never keeps what stands under it from being seen
  for (let deep = 0; deep < 10 && level.length && seen.size < 700; deep++) {
    const next: Element[] = [];
    for (const box of level) for (const e of box.children) {
      if (seen.size > 700 || !(e instanceof HTMLElement) || e.hasAttribute("data-still") || e.hasAttribute("data-gone") || going.has(e)) continue;
      const b = boxOf(e);
      if (b.top > innerHeight + 300 || b.top + b.height < -300) continue;
      seen.set(e, { ...b, scroll });
      next.push(e);
    }
    level = next;
  }
}

function run(e: HTMLElement, from: Step, ms = from.x ? 260 : MS, delay = 0) {
  const was = runs.get(e), on = left(e), at = { x: from.x + on.x, y: from.y + on.y }; // it goes on from there
  const rest = was?.rest ?? rests.get(e) ?? getComputedStyle(e).transform, own = rest === "none" ? "" : ` ${rest}`;
  const a = e.animate({ transform: [`translate(${at.x}px, ${at.y}px)${own}`, `translate(0px, 0px)${own}`] }, { duration: ms, delay, easing: EASE, fill: "backwards" });
  const mine = { a, from: at, rest };
  runs.set(e, mine);
  was?.a.cancel();
  veil(e, true);
  a.onfinish = a.oncancel = () => { if (runs.get(e) === mine) { runs.delete(e); unveil(e); } };
}

const shows = new WeakMap<Element, Animation>(); // fading in
const unveil = (e: HTMLElement) => { if (!runs.has(e) && !shows.has(e) && !folding()) veil(e, false); };
/** It fades in, on from what is seen of it. Not "add": 1 and 0 make 1, and it would stand there at once. */
function show(e: HTMLElement, ms: number, delay = 0) { for (const p of pieces(e)) showOne(p, ms, delay); }
function showOne(e: HTMLElement, ms: number, delay: number) {
  const last = shows.get(e), from = last?.playState === "running" ? +getComputedStyle(e).opacity : 0;
  last?.cancel();
  const a = e.animate({ opacity: [from, 1] }, { duration: ms, delay, easing: EASE, fill: "backwards" });
  shows.set(e, a);
  veil(e, true);
  a.onfinish = a.oncancel = () => { if (shows.get(e) === a) { shows.delete(e); unveil(e); } };
}
/** A new view with an entrance of its own: it waits until the old one has gone. */
function hold(e: HTMLElement) {
  for (const a of e.getAnimations()) {
    const t = a.effect?.getTiming();
    if (t && a.playState === "running" && !(a instanceof CSSTransition)) a.effect!.updateTiming({ delay: (t.delay ?? 0) + LEAVE, fill: /forwards|both/.test(t.fill ?? "") ? "both" : "backwards" });
  }
}

/** The line of a group that was pressed last. */
let pressed: Element | null = null;
const headOf = () => (pressed?.isConnected ? pressed.getBoundingClientRect() : undefined);

type Gone = { e: HTMLElement; was: Seen; parent: HTMLElement; /** a whole view, and the next one waits for it */ quick?: boolean };
/** They have left the page: each fades out where it stood. All are put back first, then all are measured, so the page is laid out once. */
function fadeAway(list: Gone[]) {
  for (const { e, parent } of list) {
    e.dataset.gone = "";
    e.inert = true;
    e.removeAttribute("id");
    parent.append(e);
  }
  const held = list.map(({ e }) => getComputedStyle(e).position === "absolute"); // it has a place and a size of its own
  list.forEach(({ e, was }, i) => {
    e.style.cssText += held[i] ? ";pointer-events:none" : `;position:absolute;left:0;top:0;width:${was.width}px;height:${was.height}px;margin:0;pointer-events:none;overflow:hidden`;
    for (const a of e.getAnimations({ subtree: true })) if ((a instanceof CSSAnimation || a instanceof CSSTransition) && isFinite(Number(a.effect?.getComputedTiming().endTime))) a.finish(); // back in the page, an entrance in CSS (also one of @starting-style) would play once more
  });
  const looks = list.map(({ e }) => { const { transform, opacity } = getComputedStyle(e), all = pieces(e); return { now: e.getBoundingClientRect(), own: transform === "none" ? "" : ` ${transform}`, opacity, all, pale: all.map((p) => +getComputedStyle(p).opacity) }; }); // `own`: what holds it where it is, such as a paper on the vision board
  list.forEach(({ e, was, quick }, i) => {
    const { now, own, opacity, all, pale } = looks[i], at = `translate(${was.left - now.left}px, ${was.top - scrolled + was.scroll - now.top}px)`;
    const o: KeyframeAnimationOptions = { duration: quick ? LEAVE : 130, easing: "ease-out", fill: "both" };
    all.forEach((p, n) => { veil(p, true); if (p !== e) p.animate({ opacity: [pale[n], 0] }, o); });
    const a = e.animate({ ...(all[0] === e && { opacity: [+opacity, 0] }), transform: [at + own, `${quick ? at : `${at} translateY(-4px)`}${own}`] }, o);
    a.onfinish = a.oncancel = () => e.remove();
  });
}

/** A stand-in for what the page only hid, so it can still go back into its line, or for what went far away. */
function standIn(e: HTMLElement): HTMLElement {
  const copy = e.cloneNode(true) as HTMLElement, fields = "input, textarea, select", real = e.querySelectorAll<HTMLInputElement>(fields);
  copy.hidden = false;
  copy.querySelectorAll<HTMLInputElement>(fields).forEach((f, i) => { f.value = real[i].value; });
  return copy;
}

/** What came into one box, or left it: many lines count as one. */
type Group = { at: Element | null; all: Part<HTMLElement>[]; box: Box };
function groups(parts: Part<HTMLElement>[], at: (e: HTMLElement) => Element | null): Group[] {
  const by = new Map<Element | null, Part<HTMLElement>[]>();
  for (const p of parts) if (p.box.height >= 8 && p.box.width >= 8) by.set(at(p.e), [...(by.get(at(p.e)) ?? []), p]);
  return [...by].map(([at, all]) => ({ at, all, box: around(all.map((p) => p.box)) }));
}
/** All it says, also what stands in its fields. */
const says = (e: Element) => (e.textContent ?? "") + [...e.querySelectorAll<HTMLInputElement>("input, textarea")].map((f) => ` ${f.value}`).join("");
const outermost = (l: Iterable<HTMLElement>) => { const all = [...l]; return all.filter((e) => !all.some((o) => o !== e && o.contains(e))); };

const opened = new WeakSet<Element>(); // a press unfolded it, so it folds when it goes, also by its own Cancel
type Ghost = { first: HTMLElement; at: Element };
const ghosts = new Set<Ghost>(); // left the page already, and still folding in their old place

/** One under the other, with nothing between them that stays. */
function row(list: HTMLElement[]) {
  for (let n = list[0].nextElementSibling, i = 1; i < list.length; n = n.nextElementSibling) { if (!n) return false; if (n === list[i]) i++; else if (!n.matches("[data-gone]")) return false; }
  return true;
}
const flows = (e: Element) => !e.matches(".float") && /static|relative/.test(getComputedStyle(e).position);
const byParent = (list: Iterable<HTMLElement>, at: (e: HTMLElement) => HTMLElement | null | undefined) => {
  const by = new Map<HTMLElement, HTMLElement[]>();
  for (const e of list) { const p = at(e); if (p) by.set(p, [...(by.get(p) ?? []), e]); }
  return by;
};
const inOrder = (a: Node, b: Node) => (a.compareDocumentPosition(b) & Node.DOCUMENT_POSITION_FOLLOWING ? -1 : 1);

/** What a pressed line opened or shut, on any page: it folds with the shared move (fold.ts). What it takes is out of the two lists. */
function unfold(came: Set<HTMLElement>, left: Map<HTMLElement, HTMLElement>, records: MutationRecord[], copies: Map<HTMLElement, HTMLElement>, skip: (e: Element) => boolean) {
  // A card went to another column, such as Every day for the whole day: that is no fold. It glides there, and the rest fades (settle).
  const cards = outermost(left.keys()).filter((e) => seen.has(e) && isCard(seen.get(e)!)), text = (e: HTMLElement) => ({ e, box: seen.get(e)!, tag: e.tagName, text: says(e) });
  if (cards.length && byWords(cards.map(text), outermost(came).map(text)).some(([a, b]) => left.get(a) !== b.parentElement)) return;
  const head = pressed?.isConnected ? pressed : null;
  /** Rows that come late, in a fold that opened with this press: they are no fold of their own. */
  const late = (at: Element | null) => { for (let n = at; n; n = n.parentElement) if (isFold(n)) return !n.contains(head); return false; };
  for (const [at, list] of byParent(outermost(left.keys()).filter((e) => !late(left.get(e)!)), (e) => left.get(e))) {
    if (!at.isConnected || !(head || list.some((e) => opened.has(e))) || list.some((e) => skip(e) && !opened.has(e))) continue;
    if ([...came].some((n) => n.parentElement === at && !n.contains(head))) continue; // something else took its place
    // Back in its place, from the last one that left to the first: each one stood before the next.
    const back = new Set(list), stood: HTMLElement[] = [];
    let from: Go | undefined;
    for (const e of list) { const real = copies.get(e); if (real) { from ??= takeOver(real); real.before(e); back.delete(e); stood.push(e); } }
    for (const r of [...records].reverse()) for (const n of [...r.removedNodes].reverse()) if (r.target === at && back.delete(n as HTMLElement)) {
      const next = r.nextSibling?.parentNode === at ? r.nextSibling : r.previousSibling?.parentNode === at ? r.previousSibling.nextSibling : null;
      at.insertBefore(n, next);
      stood.unshift(n as HTMLElement);
    }
    stood.sort(inOrder);
    if (!stood.length || !stood.every(flows) || !row(stood)) { for (const e of stood) e.remove(); continue; }
    for (const e of stood) { e.dataset.gone = ""; e.removeAttribute("id"); left.delete(e); for (const a of e.getAnimations({ subtree: true })) if (a instanceof CSSAnimation && isFinite(Number(a.effect?.getComputedTiming().endTime))) a.finish(); }
    const g: Ghost = { first: stood[0], at };
    ghosts.add(g);
    fold(stood, false, () => { ghosts.delete(g); for (const e of stood) e.remove(); }, { from });
  }
  if (!head) return;
  for (const [at, list] of byParent(outermost(came).filter((e) => !e.contains(head) && !head.contains(e) && !late(e.parentElement)), (e) => e.parentElement)) {
    list.sort(inOrder);
    if (list.some((e) => skip(e) || !flows(e) || e.hasAttribute("data-enters")) || !row(list) || [...left].some(([, p]) => p === at)) continue;
    const old = [...ghosts].find((g) => g.at === at), from = old && takeOver(old.first);
    for (const e of list) { came.delete(e); opened.add(e); }
    fold(list, true, undefined, { from });
  }
}

/** What came into the page and what left it. */
function changes(records: MutationRecord[]) {
  const came = new Set<HTMLElement>(), left = new Map<HTMLElement, HTMLElement>();
  const copies = new Map<HTMLElement, HTMLElement>(); // for a part that is only hidden: what shows while it goes
  const plain = (n: Node): n is HTMLElement => n instanceof HTMLElement && !n.hasAttribute("data-gone");
  for (const r of records) {
    const at = r.target as HTMLElement;
    if (!at.isConnected || !at.closest(".main .page") || still(at)) continue;
    for (const n of r.addedNodes) if (plain(n) && n.isConnected && !seen.has(n) && !foldOf(n)) came.add(n);
    for (const n of r.removedNodes) if (plain(n) && !n.isConnected && (foldOf(n) || (seen.has(n) && !outs.has(n) && !(isFold(n) && !opened.has(n))))) left.set(n, at);
  }
  for (const [e, was] of seen) {
    if (!e.isConnected || !(e instanceof HTMLElement) || !!was.height === !!e.offsetHeight) continue;
    if (!was.height) { if (!isFold(e) || opened.has(e)) came.add(e); continue; } // it was hidden
    if (!e.hidden || !headOf() || !e.parentElement) continue;
    const copy = standIn(e);
    seen.set(copy, was);
    seen.delete(e);
    left.set(copy, e.parentElement);
    copies.set(copy, e);
  }
  return { came, left, copies };
}

function settle(records: MutationRecord[]) {
  const fades = new Set<Element>(), going = moved(fades), before = folding();
  const busy = (e: Element) => own.has(e) || going.has(e);
  const { came, left, copies } = changes(records);
  unfold(came, left, records, copies, busy);
  if (before) return; // all that moves now is on its way with a fold
  // A part goes along with the one it stands in, and moves by itself only what is left.
  const total = new Map<Element, Step | "far">();
  /** It stays in the window while the page scrolls, such as the names on the left in Settings: the scroll did not move it. */
  const stays = (e: Element, was: Seen) => was.scroll !== scrolled && /sticky|fixed/.test(getComputedStyle(e).position);
  const carried = (e: Element) => { for (let n = e.parentElement; n && !n.matches(".page"); n = n.parentElement) if (total.has(n)) return total.get(n)!; return { x: 0, y: 0 }; };
  const far: HTMLElement[] = [], stand: Box[] = [], from: Box[] = []; // what is at its new place at once, and where a glide starts
  const rested = (was: Seen): Box => ({ ...was, top: was.top + was.scroll - scrolled }); // where it stood, as the page is scrolled now
  const place = (e: HTMLElement, was: Seen, now: Box, other = false) => {
    const by = carried(e);
    if (by === "far") return; // it fades in with what it stands in
    const d = busy(e) ? by : (shift(rested(was), now, innerHeight, other) ?? by);
    total.set(e, d);
    if (stays(e, was)) return;
    if (d === "far") far.push(e);
    else if (Math.hypot(d.x - by.x, d.y - by.y) >= 1) { run(e, { x: d.x - by.x, y: d.y - by.y }); from.push(rested(was)); }
    else if (Math.abs(was.left - now.left - d.x) > 2) stand.push(now);
  };
  // All are measured first, then all move.
  const now = new Map<Element, Box>();
  rests = new Map();
  offs = new Map();
  for (const e of [...seen.keys(), ...came]) if (e.isConnected) { now.set(e, boxOf(e)); if (!runs.has(e)) rests.set(e, getComputedStyle(e).transform); }
  const part = (e: HTMLElement, box: Box): Part<HTMLElement> => ({ e, box, tag: e.tagName, text: says(e) });
  const parts = () => [outermost(left.keys()).map((e) => part(e, rested(seen.get(e)!))), outermost(came).map((e) => part(e, now.get(e)!))] as const;
  // A line that was written anew is the same line: it stands, or it moves from where it was.
  const pairs: [HTMLElement, HTMLElement, boolean][] = []; // true: in another box now
  const take = ([a, b]: [HTMLElement, HTMLElement]) => { pairs.push([a, b, left.get(a) !== b.parentElement]); came.delete(b); left.delete(a); };
  byWords(...parts()).forEach(take);
  // A view that gave way to another one goes first and quickly, and the other one waits for it.
  const next = new Set<HTMLElement>(), last = new Map<HTMLElement, HTMLElement>();
  {
    const [gone, here] = parts(), news = gone.length ? groups(here.filter((p) => !p.e.matches(".float") && !/absolute|fixed/.test(getComputedStyle(p.e).position)), (e) => e.parentElement) : [];
    for (const g of groups(gone, (e) => left.get(e)!)) for (const n of news) {
      if (!views(g.box, n.box) || (anew(g.all, n.all) && !n.all.some((p) => busy(p.e)))) continue;
      for (const p of g.all) if (left.has(p.e)) { last.set(p.e, left.get(p.e)!); left.delete(p.e); }
      for (const p of n.all) next.add(p.e);
    }
  }
  for (const e of [...left.keys()]) if (own.has(e) && seen.get(e)!.height <= VIEW) left.delete(e); // a line with a move of its own. A view that only had a way in still has to go softly
  {
    const [gone, here] = parts();
    byPlace(gone, here.filter((p) => !next.has(p.e))).forEach(take);
  }
  for (const [e, was] of seen) { const box = now.get(e); if (box && e instanceof HTMLElement && !came.has(e) && !copies.has(e)) place(e, was, box); }
  for (const [a, b, other] of pairs) place(b, seen.get(a)!, now.get(b)!, other);
  // The outer one of what came fades in, the outer one of what left fades out.
  const outer = outermost(came).filter((e) => !busy(e) && !fades.has(e) && !next.has(e) && !e.hasAttribute("data-enters"));
  // What went far fades out where it was too, unless its own lines changed: then the copy would show the new ones.
  const shades = folding() ? [] : far.filter((e) => seen.has(e) && !e.querySelector("iframe, video, canvas") && !records.some((r) => e.contains(r.target))).slice(0, 8);
  const old = [...last.keys(), ...left.keys(), ...shades].map((e) => rested(seen.get(e)!)).filter((b) => b.height > VIEW);
  const waits = (e: Element) => (old.some((b) => covers(b, now.get(e)!, 0)) ? LEAVE : 0); // a view still goes there
  const olds = shades.map((e) => [standIn(e), seen.get(e)!, e.parentElement!] as const);
  for (const e of far) {
    for (const a of e.getAnimations({ subtree: true })) if (outs.has((a.effect as KeyframeEffect).target!)) a.finish(); // a line on its way out does not come along
    show(e, 120, waits(e) || (left.size ? 100 : 0));
  }
  for (const e of outermost(came)) {
    if (e.hasAttribute("data-enters") || !(next.has(e) || waits(e))) continue;
    if (busy(e) || fades.has(e)) hold(e);
    else if (next.has(e)) { show(e, 200, LEAVE); run(e, { x: 0, y: 8 }, 200, LEAVE); }
  }
  const beside = new Map<Element | null, HTMLElement[]>(); // the ones that came side by side
  for (const e of outer) {
    const b = now.get(e)!;
    if (b.height && b.top < innerHeight && b.top + b.height > 0) beside.set(e.parentElement, [...(beside.get(e.parentElement) ?? []), e]);
  }
  for (const [, list] of beside) {
    for (const e of list) {
      const box = now.get(e)!, late = e.querySelector("h2, h3, summary, [aria-expanded]") && from.some((b) => covers(b, box)); // the head of a new group waits until the lines have left its place
      if (!waits(e)) stand.push(box);
      show(e, late ? 160 : 200, late ? 100 : waits(e));
      if (!late) run(e, { x: 0, y: -6 }, 200, waits(e));
    }
  }
  // Now that all glides run: a part that glides is what its old lines are placed in.
  const go: Gone[] = [...[...last].map(([e, parent]) => ({ e, was: seen.get(e)!, parent, quick: true })), ...olds.map(([e, was, parent]) => ({ e, was, parent, quick: true }))];
  for (const [e, at] of left) {
    const was = seen.get(e)!;
    if (was.height < 8 || was.width < 8 || !at.isConnected || [...left.keys()].some((o) => o !== e && o.contains(e))) continue;
    const over = stand.some((b) => covers(b, rested(was)));
    if (far.some((f) => f.contains(at)) || (over && was.height <= VIEW)) continue; // it, or what it stood in, is elsewhere already: it goes at once
    go.push({ e, was, parent: at, quick: over || (was.height > VIEW && !headOf()) }); // a whole view goes softly also from under a card that stands there now
  }
  fadeAway(go);
}

/** Opens or shuts a native fold with the shared move. A press on its line comes here too, also halfway: it turns round. */
export function foldTo(d: HTMLDetailsElement, open: boolean): Promise<void> {
  if (open === d.open) return Promise.resolve();
  if (!open) d.dataset.folding = ""; // shut at once for the keyboard and a screen reader, and still seen (app.css)
  d.open = open;
  flushSync(); // rows that are built when it opens
  const inside = [...d.children].filter((c): c is HTMLElement => c instanceof HTMLElement && c.localName !== "summary" && c.dataset.edge === undefined);
  return new Promise((r) => fold(inside, open, () => { delete d.dataset.folding; for (const c of inside) c.inert = false; r(); }));
}

let press = -AFTER, held = false;
let early = () => {};
/** For a page with moves of its own after a change (Plan): what a press opened or shut folds from now on, so it can look where the rest stands. */
export const foldNow = () => early();
/** What goes now goes at once, and leaves no fading copy: for what nobody may see a moment longer, such as a private photo.
 *  The pictures on the strip of the calendar stay: they go when it stands (calendar/strip.ts). */
export function atOnce() {
  press = -AFTER;
  seen = new Map();
  for (const e of document.querySelectorAll(".main [data-gone]:not([data-strip] > *)")) e.remove();
}
/** For the layout: watches the page from here on. */
export function glides(): () => void {
  const off = new AbortController(), on = { capture: true, passive: true, signal: off.signal };
  let wait: MutationRecord[] = [], frame = 0, waits = false;
  const due = () => performance.now() - press < AFTER;
  const noted = (e: Event) => { press = performance.now(); half = (e.target as Element | null)?.closest?.(".main") ?? null; pressed = (e.target as Element | null)?.closest?.("[aria-expanded], summary") ?? null; look(); };
  addEventListener("pointerdown", (e) => { held = true; noted(e); }, on);
  for (const t of ["pointerup", "pointercancel"]) addEventListener(t, () => { held = false; press = performance.now(); }, on);
  addEventListener("click", (e) => { if (!e.detail) noted(e); }, on); // a click from a key, or from code
  addEventListener("scroll", (e) => { const m = scroller(); if (m && e.target === m) scrolled = m.scrollTop; }, on);
  // Typing and keys that repeat change things at once.
  addEventListener("keydown", (e) => { if (!e.repeat && /^(Enter|Escape| |Delete)$/.test(e.key) && !(e.key === " " && (e.target as Element)?.matches?.("input, textarea"))) noted(e); else press = -AFTER; }, on);
  addEventListener("input", (e) => { if ((e.target as Element)?.matches?.("input:not([type=checkbox], [type=radio], [type=range]), textarea")) press = -AFTER; }, on);
  for (const t of ["introstart", "outrostart"]) addEventListener(t, (e) => { own.add(e.target as Element); if (t === "outrostart") outs.add(e.target as Element); else outs.delete(e.target as Element); veil(e.target as HTMLElement, true); }, on); // Svelte says so
  // A line that Svelte takes out of its list (`animate:` with `out:`) leaves its room at once and the page only later: what stands under the list glides now.
  addEventListener("outrostart", (e) => { if (due() && (e.target as Element).closest(".main .page")) frame ||= requestAnimationFrame(run); }, on);
  addEventListener("click", (e) => {
    const s = (e.target as Element | null)?.closest?.("summary"), d = s?.parentElement;
    if (e.defaultPrevented || !(d instanceof HTMLDetailsElement) || !d.closest(".main .page") || (e.target as Element).closest("a, button, input, select, textarea") || still(d)) return;
    e.preventDefault();
    foldTo(d, !d.open);
  }, { signal: off.signal });
  const run = () => {
    frame = 0;
    const list = wait;
    wait = [];
    if (changing()) { seen = new Map(); if (!waits) { waits = true; void afterSwap().then(() => { waits = false; if (due() && !frame) look(); }); } return; } // in a quiet moment: it measured the page in the last picture of the move, once for each change
    if (due() && !held && document.documentElement.dataset.opening === undefined) settle(list);
    note();
    if (folding()) stood().then(note);
  };
  const note = () => { if (due()) look(); else seen = new Map(); }; // nothing is held between presses
  /** A part that fades out comes back into the page and leaves it again. That is no change of the page, and to measure it all for that held up the move. */
  const fading = (r: MutationRecord) => r.type === "childList" && [...r.addedNodes, ...r.removedNodes].every((n) => n instanceof HTMLElement && n.hasAttribute("data-gone") && !isFold(n));
  const take = (list: MutationRecord[]) => wait.push(...list.filter((r) => (r.target as Element).closest?.(".page") && !fading(r)));
  early = () => {
    if (!due() || held || changing()) return;
    take(watch.takeRecords());
    const { came, left, copies } = changes(wait);
    unfold(came, left, wait, copies, (e) => own.has(e));
    if (wait.length) frame ||= requestAnimationFrame(run);
  };
  const watch = new MutationObserver((list) => {
    if (!due()) { wait = []; return; }
    take(list);
    if (wait.length) frame ||= requestAnimationFrame(run); // before the change is painted, after Svelte started its own moves
  });
  watch.observe(document.querySelector(".shell") ?? document.body, { childList: true, subtree: true, attributes: true, attributeFilter: ["class", "hidden", "open", "aria-expanded"] });
  for (const t of ["introend", "outroend"]) addEventListener(t, (e) => { unveil(e.target as HTMLElement); if (due() && !frame) look(); }, on);
  return () => { early = () => {}; off.abort(); watch.disconnect(); cancelAnimationFrame(frame); };
}
