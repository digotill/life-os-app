// Two pages side by side. SvelteKit shows one address at a time, so the two halves are not alike inside:
//   - The first one is the page of the router, in the layout's own box (.stage), as when it is alone.
//   - The second one is a page that waits behind it anyway (keep.svelte.ts), shown in a box beside it. It is built from its own file
//     (routes.ts) and has an address and a way back of its own, in here.
// A page need not know which one it is: `page.url` gives the address of the half that asks, and a goto() or a link goes to the half under
// the hand.
// Which half is the active one says the class: only its box is `.stage` and `.main`, so what looks for the page finds that one.
// A half shows its page as it stands in a normal window, only smaller or larger (placeAt in split-logic.ts): the box has one width and a
// `scale`, so while the line moves no page is laid out. What that does to the mouse and to menus is put right in half-place.ts.
// While one page shows there is no second box, no rule and no listener on the pages: only this file, which waits.
import { onMount, tick } from "svelte";
import { navigating, page } from "$app/state";
import { beforeNavigate, goto, pushState, replaceState } from "$app/navigation";
import { match } from "$app/paths";
import type { BeforeNavigate } from "@sveltejs/kit";
import { drawn, swap, type Fx } from "$lib/motion";
import { nowAt } from "$lib/moved";
import { AREAS, PAGES, areaOf, subIndex } from "$lib/nav";
import { countVisit } from "$lib/overview/visits";
import { prefs } from "$lib/prefs.svelte";
import { isOff, visibleAreas } from "$lib/prefs-logic";
import { whole } from "./whole.svelte";
import { clearFind } from "./find";
import { halfCss } from "./half-css";
import { noHalves, placeHalf } from "./half-place";
import { asked, here } from "./here";
import type { Kept } from "./keep.svelte";
import { LEAVE } from "./moves";
import { notePage, readyPage } from "./ready";
import { ownOf, readyOwn } from "./routes";
import { Way, across, beside, cutOf, dropOf, fits, footOf, likeOf, limits, pastAt, placeAt, pulled, rowScale, shutAt, type Pair, type Place, type Shut, type Side, type Stand } from "./split-logic";
import { passes } from "./strips";

/** `state`: what is open in the page beside its address, such as a folder. */
export type Address = { url: URL; params: Record<string, string>; route: { id: string }; state: App.PageState };
type Spot = { id: string; at: Address };

const EASE = "cubic-bezier(0.22, 1, 0.36, 1)";
/** The moves of the line that nobody holds: to the end, and one step of a key. */
const GLIDE = 280, STEP = 120;
const read = (key: string) => { try { return localStorage.getItem(key); } catch { return null; } };
const keep = (key: string, v: string) => { try { localStorage.setItem(key, v); } catch { /* full: it is kept until the window closes */ } };
const hrefOf = (u: URL) => u.pathname + u.search + u.hash;
/** Behind the PIN: such a page asks for it in its half, and never comes back by itself. */
const LOCKED = PAGES.filter((p) => p.shut).map((p) => p.href);
const isShut = (at: URL) => at.searchParams.get("show") === "private" || LOCKED.some((h) => at.pathname === h || at.pathname.startsWith(h + "/"));
/** The address as it is today. Private photos are a part of Photos (routes/photos/private/+page.ts): the second half does not go past that. */
const realOf = (href: string) => (nowAt(href) === "/photos/private" ? "/photos?show=private" : nowAt(href));
/** What stands behind the PIN goes off the screen and locks, in this moment: before a half opens, closes or changes its page. */
const lockAll = (stays = true) => { for (const f of outs) f(stays); };

/** The router's own answers, whoever asks. */
const router: { url: () => URL; params: () => Record<string, string>; route: () => { id: string | null }; state: () => App.PageState } = { url: () => page.url, params: () => page.params as Record<string, string>, route: () => page.route, state: () => page.state };
/** The route the router is on. The layout asks this one, for the page it shows itself. */
export const routed = () => router.route().id ?? "";

/** The tabs of the page at a path, when its name has more than one. */
export function tabsFor(path: string) {
  const area = areaOf(path), tabs = visibleAreas(AREAS, [...prefs.hidden, ...prefs.away]).find((a) => a.id === area?.id)?.subs ?? area?.subs ?? [];
  return area && tabs.length > 1 ? { area, tabs } : undefined;
}

class Split {
  /** Each half can have its own `page` (twoPages). */
  able = false;
  /** The address of the second page, also while it waits for room. Undefined: there is none. */
  at = $state.raw<Address>();
  /** This one is built out of sight, for a half that opens when it is there. */
  soon = $state.raw<Address>();
  /** Both show. */
  on = $state(false);
  /** The second one is active: what is pressed in the menu opens in it. */
  second = $state(false);
  /** The second one stands on the right. */
  right = $state(true);
  /** Where the line stands, in parts of the room. It is the line under the hand too: both pages follow it in every frame. */
  cut = $state(0.5);
  /** A hand moves the line, or it glides by itself. The pages are only scaled until it stands: then they get their new height. */
  held = $state(false);
  /** This page goes when the line is let go here. */
  going = $state<Side>();
  /** Where the two halves stand now. */
  places = $state.raw<Pair>();
  /** The room for the pages: where it starts, beside the sidebar, and how wide it is. */
  left = $state(0);
  room = $state(0);
  high = 0;
  roomy = $derived(fits(this.room));
  /** The line in the window. */
  line = $derived(this.left + Math.round(this.room * this.cut));
  /** The window's own buttons stand over the right page: so much of its width is theirs. */
  corner = $state(0);
  /** A name of the menu was held or pulled: the click at the end of it opens nothing. */
  took = false;
  /** One page closed just now: the row of tabs of the other one stands already. */
  closed = false;
  /** The router only follows: no move, no scroll. */
  quiet = false;
  /** How far each page was scrolled when it was left. */
  scrolls = new Map<string, number>();
  #side = false; // the menu is the sidebar
  #may = true; // nothing else needs the whole window
  #want = parseFloat(read("split.cut") ?? ""); // the chosen place: a small window may hold less of it
  #x: number | undefined; // the hand is there, and the next frame has not seen it yet
  #glides: { end: (there: boolean) => void } | undefined;
  #shuts: Shut | undefined; // a page closes: where the line and both pages stood then
  #more = new WeakMap<HTMLElement, number>(); // so much further down a page shows while the line moves, in its own px
  #last: Address | undefined; // the page before, or the one that was closed
  #shut: Side = "right"; // the side that was closed last: the key for two pages fills it again
  #way = new Way<{ href: string; state: App.PageState }>();
  #n = 0;
  #turned = -1e9; #both = false; #tells: ReturnType<typeof setTimeout> | undefined; // see `saved`
  #line: Promise<unknown> = Promise.resolve(); #turns: Promise<unknown> = Promise.resolve();
  #one = $state.raw<Kept>(); #two = $state.raw<Kept>();
  #a: HTMLElement | undefined; #b: HTMLElement | undefined;
  #wait: HTMLElement | undefined; // the box `soon` is built in

  get #am() { return this.#a!.querySelector("main")!; }
  get #bm() { return this.#b!.querySelector("main")!; }
  first(): Address { return { url: router.url(), params: router.params(), route: { id: routed() }, state: router.state() }; }
  /** So much of the frame above the pages keeps its size: the top bar, the line of the window's buttons, which end at 50, or nothing in full screen. */
  get bar() { return whole.on ? 8 : this.#side ? 46 : 64; }
  /** The page of one side. */
  of(side: Side): Address { return this.at && (side === "right") === this.right ? this.at : this.first(); }
  get active(): Side { return this.second === this.right ? "right" : "left"; }
  kept(side: Side) { return (side === "right") === this.right ? this.#two : this.#one; }
  stand(): Stand<Spot> {
    const spot = (at: Address) => ({ id: at.route.id, at });
    return this.on ? { left: spot(this.of("left")), right: spot(this.of("right")) } : { left: spot(this.first()) };
  }
  /** One after the other: a change never starts in the middle of another one. */
  #do<T>(run: () => Promise<T>): Promise<T> {
    const mine = this.#line.then(run);
    this.#line = mine.catch(() => {});
    return mine;
  }

  // ---- The two boxes

  /** The layout says which pages it shows, before they are built. */
  shown(one: Kept | undefined, two: Kept | undefined, soon?: Kept) {
    if (soon && soon !== one && soon !== two && this.#wait) {
      const m = this.#wait.querySelector("main")!;
      soon.at = this.soon; soon.into = m; soon.half = likeOf(this.room); soon.quiet = true;
      soon.show(m);
    }
    this.#one = one;
    if (one && one !== two) {
      one.at = undefined;
      one.into = this.on ? this.#am : undefined;
      if (one.on && one.el?.isConnected && one.into && !one.into.contains(one.el)) { // it was the second page until now
        one.moveTo(one.into);
        one.into.scrollTop = this.scrolls.get(this.first().url.pathname) ?? 0;
      }
    }
    if (this.on && one && one === two && !this.quiet) void this.#same();
    this.#two = this.on ? two : undefined;
    if (this.#two && this.#two !== one) { this.#two.at = this.at; this.#two.into = this.#bm; this.#two.show(this.#bm); }
    if (this.on) { halfCss(); this.#lay(); } else if (one) { one.half = 0; one.quiet = false; }
  }
  /** A box for the second page, beside the first one. */
  #box(a: HTMLElement): HTMLElement {
    const b = a.cloneNode(false) as HTMLElement, m = a.querySelector("main")!.cloneNode(false) as HTMLElement;
    b.append(m);
    m.style.cssText = ""; // the strip of the page it was copied from is not its own (strips.ts)
    m.setAttribute("aria-label", "The page beside it");
    m.classList.remove("passed"); passes(m);
    b.addEventListener("scroll", (e) => { if (e.target !== m) this.#two?.scrolled(e.target as Element); }, { capture: true, passive: true });
    b.dataset.half = "2";
    b.classList.add("duo");
    return b;
  }
  /** Builds a page out of sight, as large as its half will be. What shows stays as it is until then. */
  async #build(at: Address, side: Side) {
    const a = document.querySelector<HTMLElement>(this.on ? ".duo[data-half='1']" : ".stage")!, box = this.#box(a), bar = this.bar;
    const p = placeAt(side, cutOf(this.#want, this.room), this.room, this.high, bar);
    box.classList.remove("stage"); box.querySelector("main")!.classList.remove("main");
    box.style.cssText = "";
    box.inert = true;
    this.#wait = box;
    this.#style(box, { ...this.#stand(p, p.h, !!tabsFor(at.url.pathname)), opacity: "0" });
    halfCss();
    placeHalf(box, { x: this.left + p.x, y: p.y, z: p.z, w: p.w, h: p.h });
    a.after(box);
    this.soon = at;
    await tick();
    await drawn();
  }
  /** The box it was built in is the second one from now on. Without one the page is built in its half. */
  #takeBox() {
    const box = this.#wait;
    this.#wait = undefined;
    this.soon = undefined;
    if (box) box.inert = false;
    return box;
  }
  #enter() {
    if (this.on) return;
    const a = (this.#a = document.querySelector<HTMLElement>(".stage")!), b = (this.#b = this.#takeBox() ?? this.#box(a));
    a.dataset.half = "1";
    a.classList.add("duo");
    if (!b.isConnected) a.after(b);
    if (this.#one) this.#one.into = this.#am;
    halfCss();
    this.on = true;
    this.#lay();
  }
  /** One box again, as if there had never been two. */
  #tidy() {
    const a = this.#a, m = a?.querySelector("main");
    this.#b?.remove();
    this.#b = undefined;
    if (!a || !m) return;
    this.#show(a, 0);
    a.classList.remove("duo");
    a.classList.add("stage"); m.classList.add("main");
    delete a.dataset.half;
    for (const p of ["left", "translate", "width", "height", "scale", "clip-path", "opacity", "will-change", "--top", "--foot", "--half-x", "--half-y", "--half-z"]) a.style.removeProperty(p);
    this.#styles = new WeakMap();
    this.places = this.going = this.#shuts = undefined; this.held = false;
    noHalves();
    if (this.#one) { this.#one.half = 0; this.#one.quiet = false; this.#one.into = undefined; }
  }
  #styles = new WeakMap<HTMLElement, Record<string, string>>();
  /** Writes only what is new: in most frames of a move that is the place and the scale. */
  #style(box: HTMLElement, all: Record<string, string>) {
    const was = this.#styles.get(box);
    for (const k in all) if (was?.[k] !== all[k]) box.style.setProperty(k, all[k]);
    this.#styles.set(box, { ...was, ...all });
  }
  /** The box of a page at `p`, `high` px high. `row`: it has tabs over it. */
  #stand(p: Place, high: number, row: boolean) {
    const x = this.left + p.x, drop = dropOf(this.bar);
    return {
      // Scaled around its middle, as the moves of a page are (motion.ts), so its own box stands around that middle too.
      left: "0", translate: `${x - (p.w * (1 - p.z)) / 2}px ${p.y - (high * (1 - p.z)) / 2}px`, width: `${p.w}px`, height: `${high}px`, scale: String(p.z),
      "--top": `${(whole.on ? 28 : this.#side ? 66 : row ? 126 : 88) + drop}px`,
      ...(this.held ? {} : { "--half-x": `${x}px`, "--half-y": `${p.y}px`, "--half-z": String(p.z) }),
    };
  }
  /** The page goes on for `more` px under its box, as padding: nothing in it is laid out for that. */
  #show(box: HTMLElement, more: number) {
    if ((this.#more.get(box) ?? 0) === more) return;
    this.#more.set(box, more);
    const m = box.querySelector("main")!;
    m.style.bottom = more ? `${-more}px` : "";
    m.style.paddingBottom = more ? `${more}px` : "";
  }
  /** Where the halves stand, how large they show their pages, and which one is active. Nothing is measured in here. While the line moves a
      page is only scaled. Its height is laid out when the line stands: until then the page shows as far down as the smallest scale needs. */
  #lay() {
    if (!this.on || !this.#a || !this.#b) return;
    const places = {} as Pair, bar = this.bar, [from, to] = limits(this.room), shuts = this.#shuts ?? pastAt(this.cut, this.room, this.high, bar);
    for (const [box, one] of [[this.#a, true], [this.#b, false]] as const) {
      const side: Side = one !== this.right ? "right" : "left", act = one !== this.second, kept = one ? this.#one : this.#two, at = one ? this.first() : this.at!;
      const shut = shuts && shutAt(side, shuts.goes, this.cut, shuts, this.room, this.high, bar), stays = shut && side !== shuts.goes;
      const p = shut ?? placeAt(side, this.cut, this.room, this.high, bar);
      places[side] = stays ? { ...p, w: shut.seen } : p;
      const last = parseFloat(this.#styles.get(box)?.height ?? "") || p.h;
      // The one that stays when the other closes is laid out for the whole room at once, also in its height.
      const high = !this.held ? p.h : stays ? this.high + dropOf(bar) : last;
      const most = !this.held ? high : stays ? Math.max(high, shuts.places[side].h) : placeAt(side, side === "left" ? from : to, this.room, this.high, bar).h;
      this.#style(box, {
        ...this.#stand(p, high, !!tabsFor(at.url.pathname)),
        "clip-path": stays ? `inset(-40px ${p.w - shut.seen}px ${high - most}px -40px)` : p.under ? (side === "left" ? `inset(-40px ${p.under}px ${high - most}px -40px)` : `inset(-40px -40px ${high - most}px ${p.under}px)`) : "",
        opacity: this.going === side ? "0.3" : "",
        "will-change": this.held ? "translate, scale" : "",
      });
      this.#show(box, Math.max(0, Math.ceil(most - high)));
      placeHalf(box, { x: this.left + p.x, y: p.y, z: p.z, w: p.w, h: high });
      box.classList.toggle("stage", act);
      box.querySelector("main")!.classList.toggle("main", act);
      if (kept) { kept.half = stays ? 0 : p.w; kept.quiet = !act; }
    }
    this.places = places;
    // The foot of its strips, for the mask of a scrolled page: like the height, only when the line stands.
    const z = rowScale(places, !this.#side);
    for (const [box, side, at] of [[this.#a, this.right ? "left" : "right", this.first()], [this.#b, this.right ? "right" : "left", this.at!]] as const)
      if (!this.held || !this.#styles.get(box)?.["--foot"]) this.#style(box, { "--foot": `${whole.on ? -14 : tabsFor(at.url.pathname) ? footOf(places[side], z, !this.#side) : (this.#side ? 50 : 66) + dropOf(bar)}px` });
  }

  // ---- The line moves, and both pages with it

  /** The hand is `x` px into the room. However often it says so, the pages move once a frame. */
  drag(x: number) {
    this.#glides?.end(false);
    if (!this.on) return;
    const asks = this.#x === undefined;
    this.#x = x;
    this.held = true;
    if (asks) requestAnimationFrame(() => this.#pull());
  }
  #pull() {
    if (this.#x === undefined || !this.on) return;
    const { cut, close } = pulled(this.#x, this.room);
    this.#x = undefined; this.cut = cut; this.going = close;
    this.#lay();
  }
  /** The hand lets go at `x`: past the last place of the line its page goes, else the line stays, or comes back to where it may stand. */
  drop(x: number) {
    if (!this.held || !this.on) return;
    this.#x = undefined;
    const { cut, rest, close } = pulled(x, this.room);
    this.cut = cut; this.going = close;
    this.#lay();
    if (close) void this.close(close); else this.move(rest);
  }
  /** The line glides to `to`, from wherever it is. False: a hand or another move took it before it was there. */
  #slide(to: number, ms = GLIDE): Promise<boolean> {
    this.#glides?.end(false);
    return new Promise((done) => {
      const from = this.cut, me = { end: (there: boolean) => {
        if (this.#glides !== me) return;
        this.#glides = undefined;
        clearTimeout(late);
        if (there) { this.held = false; this.cut = to; this.#lay(); }
        done(there);
      } };
      const late = setTimeout(() => me.end(true), document.hidden || from === to ? 0 : ms * 3); // a hidden window draws no frames
      let t0: number | undefined;
      const step = () => {
        if (this.#glides !== me) return;
        const now = performance.now(), t = (now - (t0 ??= now)) / ms; // from the first picture on
        if (t >= 1 || !this.on) return me.end(true);
        this.cut = from + (to - from) * (1 - (1 - t) ** 4);
        this.#lay();
        requestAnimationFrame(step);
      };
      this.#glides = me;
      this.held = true;
      requestAnimationFrame(step);
    });
  }
  /** The window or the menu changed, or something needs the whole window. */
  measure(left: number, width: number, high: number, side: boolean, may: boolean, corner: number) {
    this.corner = corner; this.left = left; this.room = width - left; this.high = high; this.#side = side; this.#may = may;
    if (!this.held) this.cut = cutOf(this.#want, this.room);
    this.#lay();
    this.look();
  }
  /** Two pages show while there is room for them. Else the active one shows alone and the other one waits. */
  look() {
    const may = this.roomy && this.#may;
    if (this.on !== (may && !!this.at)) void this.#do(async () => {
      const now = this.roomy && this.#may;
      if (this.on && !now) await this.#rest();
      else if (!this.on && this.at?.route.id === routed()) this.at = undefined; // the page that waited was opened under another address
      else if (!this.on && this.at && now) { this.#enter(); await this.#stands(); }
    });
  }
  /** The router came to the page that stands beside it. A page shows only once, so it takes the whole room. */
  #same() {
    return this.#do(async () => {
      const one = this.#one;
      if (!this.on || !one || this.at?.route.id !== routed()) return;
      one.at = undefined;
      if (one.el && !this.#am.contains(one.el)) one.moveTo(this.#am);
      this.at = undefined; this.on = false; this.second = false;
      await tick();
      this.#tidy();
    });
  }
  async #rest() {
    lockAll();
    if (this.second) {
      const one = this.first();
      this.scrolls.set(one.url.pathname, this.#am.scrollTop);
      if (!(await this.#takeOver())) return;
      this.at = one; this.right = !this.right; this.second = false;
    } else if (this.at) this.scrolls.set(this.at.url.pathname, this.#bm.scrollTop);
    this.on = false;
    await tick();
    this.#tidy();
  }
  /** The second page is built, and stands where it was left. */
  async #stands() {
    await tick();
    if (this.on && this.at) this.#bm.scrollTo(0, this.scrolls.get(this.at.url.pathname) ?? 0);
  }
  /** The router goes to the second page, and shows it as it is, in the first box. */
  async #takeOver() {
    const two = this.#two, to = this.at, top = this.#bm.scrollTop;
    if (!two || !to) return false;
    await this.#follow(to);
    if (routed() !== to.route.id) return false; // something else was faster
    two.at = undefined;
    two.moveTo(this.#am);
    this.#one = two;
    this.#am.scrollTop = top;
    return true;
  }
  async #follow({ url, state = {} }: { url: URL; state?: App.PageState }) {
    this.quiet = true;
    try { await goto(hrefOf(url), { noScroll: true, keepFocus: true }); } finally { this.quiet = false; }
    if (Object.keys(state).length && router.url().pathname === url.pathname) pushState("", state); // a step of its own, so Back closes the folder first
  }

  // ---- Moves: only transform and opacity, over what stands already

  /** A box glides in from `x` px beside its place. */
  #comes(b: HTMLElement, x: number, from: number, duration: number) {
    const [at, down = "0px"] = (b.style.translate || "0px 0px").split(" ");
    b.animate({ translate: [`${parseFloat(at) + x}px ${down}`, `${at} ${down}`] }, { duration, easing: EASE });
    if (from < 1) b.animate({ opacity: [from, 1] }, { duration, easing: EASE });
  }
  /** A second page comes beside the one that is open: that one never goes away. In the first picture its letters have the size and the place
      they had, it glides to its half from there, and only the new page and the tabs fade in. */
  async #joins(update: () => Promise<unknown>) {
    const root = document.documentElement;
    const tabs = document.querySelector(".chrome > .subs")?.animate({ opacity: [1, 0] }, { duration: LEAVE, fill: "both" });
    root.dataset.vt = "fade"; // no part of a page glides by itself meanwhile (ui/glides.ts)
    try {
      await Promise.race([tabs?.finished, new Promise((r) => setTimeout(r, 3 * LEAVE))]); // the row of tabs is gone before the two new ones stand
      await update();
      const a = this.#a, b = this.#b;
      if (!a || !b?.isConnected) return;
      const from = `${this.left + (this.room - a.offsetWidth) / 2}px ${-dropOf(this.bar)}px`, run = a.animate({ translate: [from, a.style.translate], scale: ["1", a.style.scale] }, { duration: GLIDE, easing: EASE });
      this.#comes(b, this.right ? 56 : -56, 0, GLIDE);
      for (const r of document.querySelectorAll(".chrome > .halftabs")) r.animate({ opacity: [0, 1] }, { duration: 160, easing: EASE });
      await Promise.race([run.finished.catch(() => {}), new Promise((r) => setTimeout(r, 3 * GLIDE))]); // a hidden window ends no move
    } finally { tabs?.cancel(); delete root.dataset.vt; }
  }
  /** Both halves fade, `update` changes them, and each one glides in from where it was. */
  #change(update: () => Promise<unknown>) {
    if (!this.on) return this.#joins(update);
    const stage = document.querySelector<HTMLElement>(".stage")!, boxes = () => [this.#a, this.#b].filter((b) => b?.isConnected) as HTMLElement[];
    const middle = (b: HTMLElement) => (parseFloat(b.style.translate) || b.offsetLeft) + b.offsetWidth / 2, was = new Map(boxes().map((b) => [b, middle(b)] as const));
    if (!was.size) was.set(stage, middle(stage));
    const rows = () => document.querySelectorAll(".chrome > .subs, .chrome > .halftabs"); // the tabs over them go and come too
    const out = [...was.keys(), ...rows()].map((b) => b.animate({ opacity: [1, 0] }, { duration: LEAVE, fill: "both" }));
    return new Promise<void>((done, no) => swap(async () => {
      try {
        await Promise.race([Promise.all(out.map((a) => a.finished)), new Promise((r) => setTimeout(r, 3 * LEAVE))]); // a hidden window ends no move
        await update();
        const now = boxes(), mid = this.left + this.room / 2;
        for (const b of now.length ? now : [stage]) {
          if (!b.isConnected) continue;
          const at = middle(b), way = (was.get(b) ?? at + Math.sign(at - mid) * 300) - at, x = Math.sign(way) * Math.min(56, Math.abs(way) * 0.2);
          this.#comes(b, x, b === stage ? 1 : 0, 260);
        }
        for (const r of rows()) r.animate({ opacity: [0, 1] }, { duration: 160, easing: EASE });
        done();
      } catch (e) { no(e); } finally { for (const a of out) a.cancel(); }
    }, "fade", { fold: false }));
  }

  // ---- What the menu, the keys and the line ask for

  /** The page of an address. */
  async #find(href: string, state: App.PageState = {}): Promise<Address | undefined> {
    const url = new URL(realOf(href), location.origin), hit = await match(url);
    return hit?.id ? { url, params: hit.params, route: { id: hit.id }, state } : undefined;
  }
  /** A page can stand beside another one. */
  get can() { return this.roomy && this.#may; }
  /** Puts a page on a side, beside the one that is open. */
  open(href: string, side: Side = across(this.active)) {
    return this.#do(async () => {
      while (navigating.to) await navigating.complete?.catch(() => {});
      const was = this.stand();
      const to = this.can ? await this.#find(href) : undefined;
      if (!to) return;
      const last = this.#last ?? await this.#find(this.#some(to.url.pathname));
      const other = beside(was, { id: to.route.id }, side, last && { id: last.route.id, at: last })?.at;
      if (!other || other.route.id === to.route.id) return;
      await Promise.all([readyOwn(to.route.id), readyOwn(other.route.id), readyPage(to.url.pathname)]);
      if (!ownOf(to.route.id) || !ownOf(other.route.id)) return; // its code can't be read now
      lockAll();
      const here = routed(), first = here === to.route.id, two = first ? other : to;
      // The old pages stand until the new one is there, then all of it changes in one go.
      if (!this.on || this.at?.route.id !== two.route.id) {
        await this.#build(two, first ? across(side) : side);
        if (routed() !== here || !this.can) { this.#takeBox()?.remove(); return; } // another name was pressed meanwhile
      }
      await this.#change(async () => {
        if (this.on && this.at) this.scrolls.set(this.at.url.pathname, this.#bm.scrollTop);
        if (!first && routed() !== other.route.id) await this.#follow(other);
        else if (first && hrefOf(router.url()) !== hrefOf(to.url)) await this.#follow(to); // another tab of the page that is open
        this.#way = new Way();
        this.at = first ? other : to;
        this.second = !first;
        this.right = first ? side === "left" : side === "right";
        const old = this.on && this.#wait ? this.#b : undefined;
        if (old) this.#b = this.#takeBox();
        this.#enter();
        this.#lay();
        await tick();
        old?.remove(); // not before: the page in it may be the one that goes on in the other half
        await this.#stands();
        if (!first) { countVisit(to.url.pathname); this.#place(); }
      });
      halfCss(); // the rules of a page whose code came with it
      if (!isShut(other.url)) keep("split.last", hrefOf(other.url));
    });
  }
  /** Something to put beside a page when no other one was open yet. */
  #some(not: string) {
    const was = nowAt(read("split.last") ?? ""), ok = (h: string) => !!h && !isShut(new URL(h, location.origin)) && areaOf(h)?.id !== areaOf(not)?.id && !isOff(AREAS, prefs.hidden, h.replace(/[?#].*/, ""));
    return [was, "/", "/calendar/week"].find(ok) ?? "/settings";
  }
  /** Closes the page of a side: the line glides over it, and the other one takes the whole room. */
  close(side: Side) {
    return this.#do(async () => {
      if (!this.on || !this.at) return;
      const second = (side === "right") === this.right;
      const goes = second ? this.at : this.first();
      lockAll();
      this.scrolls.set(goes.url.pathname, (second ? this.#bm : this.#am).scrollTop);
      this.going = side;
      this.#shuts = { goes: side, cut: this.cut, places: this.places! };
      if (!(await this.#slide(side === "left" ? 0 : 1)) || !this.on) { this.#shuts = undefined; return; } // the hand took the line again
      if (!second && !(await this.#takeOver())) { this.going = this.#shuts = undefined; void this.#slide(cutOf(this.#want, this.room)); return; }
      const stays = this.#am.scrollTop;
      if (!isShut(goes.url)) { this.#last = goes; keep("split.last", hrefOf(goes.url)); }
      this.at = undefined; this.on = false; this.second = false;
      this.closed = true;
      this.#shut = side;
      await tick();
      this.closed = false;
      this.#tidy();
      this.cut = cutOf(this.#want, this.room);
      document.querySelector(".stage > .main")?.scrollTo(0, stays);
    });
  }
  /** One key for both: the page before comes beside this one, or the half that is not active goes. */
  toggle() {
    // Each press turns round what the one before it did, so it waits for that.
    return (this.#turns = this.#turns.then(() => this.#line).then(() => (this.on ? this.close(across(this.active)) : this.open(hrefOf(router.url()), across(this.#shut)))).catch(() => {}));
  }
  /** A press or the focus in a half makes it the active one. */
  act(second: boolean) {
    if (!this.on || this.second === second) return;
    this.second = second;
    this.#turned = performance.now();
    this.#lay();
  }
  /** Something was saved in one half. The other one may show the same file, such as Plan beside Overview, so it reads again when the hand rests.
      Only after a press or a key: a page that saves something while it reads would go on for ever. */
  saved = () => {
    if (!this.on || !navigator.userActivation?.isActive) return;
    const both = performance.now() - this.#turned < 700; // the press that made the other half active also ended a field in the first one
    this.#both ||= both;
    clearTimeout(this.#tells);
    this.#tells = setTimeout(() => {
      if (this.on) for (const p of this.#both ? [this.#one, this.#two] : [this.second ? this.#one : this.#two]) p?.looks();
      this.#both = false;
    }, 500);
  };
  /** The line goes there by itself: a key, a double click, or a hand that let it go. `step`: a short way, as for an arrow key. */
  move(cut: number, step = false) {
    this.#want = cut;
    this.going = undefined;
    keep("split.cut", String(cut));
    if (this.on) void this.#slide(cut, step ? STEP : GLIDE);
  }
  /** The halves change places: each one glides over from the other side. */
  #trade() {
    const all = [this.#a!, this.#b!], middle = (b: HTMLElement) => parseFloat(b.style.translate) + b.offsetWidth / 2, was = all.map(middle);
    this.right = !this.right; this.second = !this.second;
    this.#lay();
    all.forEach((b, i) => this.#comes(b, was[i] - middle(b), 0.35, GLIDE));
  }

  // ---- The second page's own router

  /** Every link and every goto() comes past here before the router starts (TwoPages.svelte). */
  takes = (n: BeforeNavigate) => {
    const to = n.to?.url, id = n.to?.route.id;
    if (this.quiet || n.willUnload || !to) return;
    const one = this.first();
    if (!this.on) {
      // The page that waits is opened: the one that is left waits in its place.
      if (this.at && id === this.at.route.id) this.at = one;
      if (id !== one.route.id && !isShut(one.url)) this.#last = one;
      return;
    }
    const at = this.at!, same = (a: Address) => hrefOf(a.url) === hrefOf(to);
    /** A page takes the mark out of its own address, such as `?new` (new.svelte.ts). */
    const drops = (a: Address) => id === a.route.id && to.pathname === a.url.pathname && !to.search && !to.hash && !!(a.url.search || a.url.hash);
    if (realOf(hrefOf(to)) !== hrefOf(to)) { n.cancel(); void goto(realOf(hrefOf(to))); return; } // an old address
    if (n.type === "popstate" && this.second) { n.cancel(); this.step(n.delta && n.delta > 0 ? 1 : -1); return; }
    if (drops(at)) { n.cancel(); this.at = { ...at, url: to }; return; }
    if (this.second) {
      if (drops(one)) return;
      n.cancel();
      if (id !== one.route.id) return void this.#go(to, "on");
      this.#trade();
      if (!same(one)) void goto(hrefOf(to)); // the first half is active now
    } else if (id === at.route.id) {
      n.cancel();
      this.#trade();
      if (!same(at)) void this.#go(to, "on");
    }
  };
  /** Back or Forward in the second page. */
  step(by: -1 | 1) {
    const at = this.at;
    if (!at) return;
    // What was open already when the page came to this half has no step of its own.
    if (by < 0 && Object.keys(at.state).length && this.#way.back.at(-1)?.href.replace(/[?#].*/, "") !== at.url.pathname) return this.view({});
    const to = this.#way.go(by, this.#spot(at));
    if (to) void this.#go(new URL(to.href, location.origin), "step", to.state);
  }
  #spot(at: Address) { return { href: hrefOf(at.url), state: at.state }; }
  /** Something opens in the second page beside its address: a step of its own with `add`. */
  view(state: App.PageState, add = false) {
    if (!this.at || !this.#two) return;
    if (add) this.#way.on(this.#spot(this.at));
    this.#two.at = this.at = { ...this.at, state };
  }
  async #go(to: URL, how: "on" | "step", state?: App.PageState) {
    const turn = ++this.#n, next = await this.#find(hrefOf(to), state), was = this.at;
    if (!next || !was || !this.on || turn !== this.#n) return;
    if (how === "step" && hrefOf(next.url) !== hrefOf(was.url)) lockAll(next.route.id === was.route.id);
    if (next.route.id === routed()) return this.#trade(); // Back, to the page that stands on the other side by now
    const from = was.url.pathname, path = next.url.pathname;
    if (how === "on" && from !== path) this.#way.on(this.#spot(was));
    if (next.route.id === was.route.id) { // the page moves its own views
      if (from !== path) this.scrolls.set(from, this.#bm.scrollTop);
      this.at = next;
      if (from !== path) { countVisit(path); await this.#stands(); }
      return this.#place();
    }
    await Promise.all([readyOwn(next.route.id), Promise.race([readyPage(path), new Promise((r) => setTimeout(r, 80))])]);
    if (!this.on || turn !== this.#n) return;
    if (!ownOf(next.route.id)) return;
    halfCss();
    this.scrolls.set(from, this.#bm.scrollTop);
    notePage(from, this.#bm);
    const a = areaOf(from), b = areaOf(path), inArea = !!b && a === b && subIndex(b, path) !== subIndex(b, from), fx: Fx = inArea ? b.fx : "fade";
    swap(async () => {
      if (turn !== this.#n || !this.on) return;
      this.at = next;
      await this.#stands();
      this.#place();
    }, fx, { back: inArea && subIndex(b, path) < subIndex(b, from) });
    clearFind();
    countVisit(path);
  }
  /** A place in the address, such as a part of Settings: the page hears of it as from the browser. */
  #place() {
    if (this.at?.url.hash) dispatchEvent(new Event("hashchange")); // before the page moves in, as with one page
  }
}
export const split = new Split();

/** What is open in a page beside its address, such as a folder. The router keeps it in the history of the window, the second half in its own
    way back. Call it while a component is made: it is about the half that page stands in, whoever is active. */
export function steps() {
  const mine = here(), second = () => (split.on && mine?.on ? mine.at : undefined);
  return {
    get state() { return second()?.state ?? router.state(); },
    push(state: App.PageState) { if (second()) split.view(state, true); else pushState("", state); },
    replace(state: App.PageState) { if (second()) split.view(state); else replaceState("", state); },
    back() { if (second()) split.step(-1); else history.back(); },
  };
}

const outs = new Set<(stays: boolean) => void>();
/** `beforeNavigate` for what may not wait, such as a lock: the second half goes back, and either half closes, without the router, and that
    comes here too. A change of one half locks what is open in the other one. `stays`: the page still shows after it. Call it while a
    component is made. */
export function beforeOut(run: (stays: boolean) => void) {
  const mine = here(), tell = (stays: boolean) => run(stays || (split.on && !!mine?.on));
  beforeNavigate(({ from, to }) => tell(to?.route.id === from?.route.id));
  onMount(() => { outs.add(tell); return () => void outs.delete(tell); });
}

/** Once, before the first page is built: each half gets its own answers to `page`. Where `page` is made in another way than
    this SvelteKit makes it, nothing is touched and the window has one page. */
export function twoPages() {
  const PARTS = ["url", "params", "route", "state"] as const, own = PARTS.map((k) => Object.getOwnPropertyDescriptor(page, k));
  if (!own.every((d) => d?.get && d.configurable)) return;
  split.able = true;
  for (const [i, k] of PARTS.entries()) {
    const get = own[i]!.get!;
    (router as Record<string, () => unknown>)[k] = get;
    Object.defineProperty(page, k, {
      configurable: true, enumerable: true,
      get() {
        const p = asked();
        if (p) return p.at ? p.at[k] : get();
        return split.on && split.second && split.at ? split.at[k] : get(); // the menu, or a press: the active half
      },
    });
  }
}
