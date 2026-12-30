<!-- The app's own date input. A field stays where it was, with the page's look:
       <input data-date use:dateField={[value, (v) => (value = v), min]} />
     Type a date, or pick one in the calendar that opens under it. One <DatePop /> in the layout draws that calendar.
     Words that are no date stay, a line under the field says so, and the form around it does not save. What saves without a form asks `badDay`. -->
<script module lang="ts">
  import { addDays, addMonths } from "$lib/calendar-time";
  import { parse } from "$lib/plan-logic";
  import { shared } from "$lib/shell/keep.svelte";
  import { isoDay, prettyDay, readDay, wrongDay } from "./date";

  type Param = readonly [value: string | undefined, set: (v: string) => void, min?: string, text?: (v: string) => string];
  type Open = { el: HTMLInputElement; value: string; min: string; cursor: Date; moved: boolean; pick: (v: string) => void };
  let open = $state<Open | null>(null);
  let bad = $state<{ el: HTMLInputElement; says: string } | null>(null); // the field that was left with words that are no date

  /** The first field in `box` whose words are no date. It gets the focus, so nothing is saved without him. */
  export function badDay(box: Element | null | undefined): boolean {
    // The browser says no "change" when the words are again what they were at the last one. So each field tells what was typed.
    box?.querySelectorAll("[data-date]").forEach((el) => el.dispatchEvent(new Event("change")));
    const el = box?.querySelector<HTMLInputElement>("[data-date][aria-invalid]");
    if (el) open = null; // the calendar would lie over the line that says why
    el?.focus();
    return !!el;
  }
  let guarded = false;
  function guard() {
    if (guarded) return;
    guarded = true;
    // For every page: one that belonged to the first page with a date would sleep when that page does.
    shared(() => addEventListener("submit", (e) => { if (badDay(e.target as Element)) { e.preventDefault(); e.stopImmediatePropagation(); } }, true));
  }

  export function dateField(el: HTMLInputElement, param: Param) {
    let [value = "", set, min = "", text = prettyDay] = param;
    let typed = false; // by hand, and not told yet
    const good = () => { el.removeAttribute("aria-invalid"); if (bad?.el === el) bad = null; };
    const write = () => { typed = false; el.value = text(value); good(); };
    const pick = (v: string) => { value = v; write(); open = null; set(v); };
    const show = () => {
      if (!el.disabled) open = { el, value, min, cursor: value ? parse(value) : min ? parse(min) : new Date(), moved: false, pick };
    };
    function change() {
      if (!typed) return; // Escape, or told already
      const says = wrongDay(el.value, min), v = readDay(el.value) ?? "";
      if (says) { typed = false; el.setAttribute("aria-invalid", "true"); bad = { el, says }; return; } // the words stay, and nothing is told
      value = v;
      write();
      if (open?.el === el) open = { ...open, value: v, cursor: v ? parse(v) : open.cursor, moved: false };
      set(v);
    }
    function input() {
      typed = true;
      good();
      const v = readDay(el.value);
      if (open?.el === el) open = { ...open, cursor: v ? parse(v) : open.cursor, moved: false }; // Enter means the words now, not the day the arrows stood on
    }
    function key(e: KeyboardEvent) {
      const k = e.key, o = open?.el === el ? open : null;
      const step = k === "ArrowLeft" ? -1 : k === "ArrowRight" ? 1 : k === "ArrowUp" ? -7 : k === "ArrowDown" ? 7 : 0;
      if (!o) {
        if (k === "Escape" && (typed || el.ariaInvalid)) write(); // the words go before the card does: a field taken off the page says "change" too
        if (k !== "ArrowDown") return;
        show();
      } else if (step) open = { ...o, cursor: addDays(o.cursor, step), moved: true };
      else if (k === "Enter" && o.moved) { if (isoDay(o.cursor) >= o.min) pick(isoDay(o.cursor)); }
      else if (k === "Escape") open = null;
      else { if (k === "Enter" || k === "Tab") open = null; return; } // Enter goes on to the form
      e.preventDefault();
      e.stopPropagation();
    }
    const blur = () => { if (open?.el === el) open = null; };
    // A press beside it can close the card it stands in, and "change" would come after that. So what was typed is told first.
    const beside = (e: Event) => { const at = e.target as Element; if (typed && at !== el && !at.closest?.(".datepop")) change(); };
    addEventListener("pointerdown", beside, true);
    el.autocomplete = "off";
    // On a touch screen the date is picked, not typed: a keyboard would resize the window, and that closes the calendar.
    if (matchMedia("(pointer: coarse)").matches) el.inputMode = "none";
    el.placeholder ||= "Pick a date";
    guard();
    write();
    const on = [["click", show], ["change", change], ["input", input], ["keydown", key], ["blur", blur]] as const;
    for (const [n, f] of on) el.addEventListener(n, f as EventListener);
    return {
      update(next: Param) {
        const [v = "", s, m = ""] = next;
        set = s; min = m;
        if (v !== value) { value = v; write(); if (open?.el === el) open = { ...open, value: v }; }
        else if (el.ariaInvalid && !wrongDay(el.value, min)) { typed = true; queueMicrotask(change); } // another first day: now it fits
        else if (value && value < min) { el.setAttribute("aria-invalid", "true"); bad = { el, says: wrongDay(value, min) }; } // or no longer
      },
      destroy() { blur(); good(); removeEventListener("pointerdown", beside, true); for (const [n, f] of on) el.removeEventListener(n, f as EventListener); },
    };
  }
</script>

<script lang="ts">
  import { portal } from "$lib/media/portal";
  import { fmtDate } from "$lib/fmt";
  import { onBack } from "./back";
  import { boxOf, sidesOf, windowSize } from "$lib/shell/half-place";
  import { pop } from "./pop";
  import { keyboardMoves } from "./touch";

  const isOpen = $derived(!!open);
  $effect(() => (isOpen ? onBack(() => (open = null)) : undefined));

  const first = $derived(open && new Date(open.cursor.getFullYear(), open.cursor.getMonth(), 1));
  const days = $derived(first ? Array.from({ length: 42 }, (_, i) => addDays(first, i - ((first.getDay() + 6) % 7))) : []);
  const today = $derived(open ? isoDay(new Date()) : "");
  const turn = (months: number) => (open = { ...open!, cursor: addMonths(open!.cursor, months), moved: true });

  let fit = () => {}; // place the open calendar again
  const moved = () => (keyboardMoves() ? fit() : (open = null));
  let fitNote = () => {};
  /** The line that says what is wrong: under its field, and gone while that field is out of sight. It takes no room and no press. */
  function under(node: HTMLElement, _bad: unknown) {
    const set = () => {
      if (!bad) return;
      const r = boxOf(bad.el), side = sidesOf(bad.el), seen = bad.el.checkVisibility() && r.height && document.elementsFromPoint(r.left + r.width / 2, r.top + r.height / 2).includes(bad.el);
      node.style.left = `${Math.max(side.left + 8, Math.min(r.left, side.right - node.offsetWidth - 8))}px`;
      node.style.top = `${r.bottom + 4 + node.offsetHeight > windowSize().h - 8 ? r.top - 4 - node.offsetHeight : r.bottom + 4}px`;
      node.style.visibility = seen ? "" : "hidden";
    };
    set();
    fitNote = set;
    return { update: set };
  }
  // Under the field, or above it when there is no room. With no room on either side it stays in the window, over the field.
  function place(node: HTMLElement, _el: HTMLElement) {
    const set = () => {
      if (!open) return;
      const r = boxOf(open.el), side = sidesOf(open.el), h = node.offsetHeight;
      const up = r.bottom + 6 + h > windowSize().h - 8 && r.top - 6 - h > 8;
      node.style.left = `${Math.max(side.left + 8, Math.min(r.left, side.right - node.offsetWidth - 8))}px`;
      node.style.top = `${up ? r.top - 6 - h : Math.max(8, Math.min(r.bottom + 6, windowSize().h - 8 - h))}px`;
      node.style.transformOrigin = `24px ${up ? "100%" : "0"}`;
    };
    set();
    fit = set;
    return { update: set };
  }
</script>

{#snippet arrow(label: string, months: number, d: string)}
  <button type="button" class="nav" tabindex="-1" aria-label={label} onclick={() => turn(months)}><svg viewBox="0 0 16 16" aria-hidden="true"><path {d} /></svg></button>
{/snippet}

<svelte:window onresize={() => { moved(); fitNote(); }} onscrollcapture={() => { moved(); fitNote(); }} />

{#if bad && open?.el !== bad.el}<p use:portal use:under={bad} class="nodate float" role="alert" transition:pop>{bad.says}</p>{/if}

{#if open && first}
  <!-- The press must not take the focus from the field. -->
  <div use:portal use:place={open.el} class="selmenu float datepop" transition:pop role="dialog" tabindex="-1" aria-label="Pick a date" onpointerdown={(e) => e.preventDefault()}>
    <div class="head">
      {@render arrow("Year before", -12, "M8 3.5L3.5 8 8 12.5M12.5 3.5L8 8l4.5 4.5")}
      {@render arrow("Month before", -1, "M10 3.5L5.5 8l4.5 4.5")}
      <b>{fmtDate(first, { month: "long", year: "numeric" })}</b>
      {@render arrow("Month after", 1, "M6 3.5L10.5 8 6 12.5")}
      {@render arrow("Year after", 12, "M8 3.5L12.5 8 8 12.5M3.5 3.5L8 8l-4.5 4.5")}
    </div>
    <div class="days">
      {#each ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"] as d (d)}<span>{d}</span>{/each}
      {#each days as d (d.getTime())}
        {@const v = isoDay(d)}
        <button type="button" tabindex="-1" data-value={v} class:out={d.getMonth() !== first.getMonth()} class:now={v === today} class:on={v === open.value}
          class:at={open.moved && v === isoDay(open.cursor)} disabled={v < open.min} aria-pressed={v === open.value}
          aria-label={fmtDate(d, { weekday: "long", day: "numeric", month: "long", year: "numeric" })} onclick={() => open!.pick(v)}>{d.getDate()}</button>
      {/each}
    </div>
    <div class="foot">
      <button type="button" tabindex="-1" disabled={today < open.min} onclick={() => open!.pick(today)}>Today</button>
      {#if !open.el.required}<button type="button" tabindex="-1" onclick={() => open!.pick("")}>Clear</button>{/if}
    </div>
  </div>
{/if}

<style>
  .nodate { position: fixed; z-index: 90; margin: 0; padding: 5px 12px; border-radius: 12px; font-size: 13px; color: var(--bad); pointer-events: none; }
  :global(input[data-date][aria-invalid]) { color: var(--bad); }
  .datepop { padding: 10px; width: 264px; }
  .head { display: flex; align-items: center; gap: 2px; }
  .head b { flex: 1; text-align: center; font-size: 13.5px; white-space: nowrap; }
  .nav { width: 26px; height: 26px; display: grid; place-items: center; border-radius: 50%; color: var(--ink-soft); }
  .nav svg { width: 14px; height: 14px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .days { display: grid; grid-template-columns: repeat(7, 1fr); gap: 2px; margin: 8px 0; text-align: center; font-variant-numeric: tabular-nums; }
  .days span { font-size: 12px; color: var(--ink-faint); }
  .days button { height: 30px; border-radius: 999px; font-size: 13.5px; font-weight: 600; }
  .days .out { color: var(--ink-faint); font-weight: 400; }
  .days .now { box-shadow: inset 0 0 0 1.5px var(--accent); }
  .days .at { background: var(--hover); }
  .days .on { background: var(--accent); color: var(--accent-ink); }
  .foot { display: flex; justify-content: space-between; }
  .foot button { padding: 4px 12px; border-radius: 999px; font-size: 13px; font-weight: 700; color: var(--accent); }
  button:disabled { opacity: 0.35; cursor: default; }
  @media (max-width: 720px) {
    .datepop { width: min(320px, calc(100vw - 16px)); }
    .nav { width: 44px; height: 44px; }
    .days { margin: 0; }
    .days button { height: 44px; }
    .foot button { min-height: 44px; padding: 4px 16px; font-size: 14px; }
  }
  @media (hover: hover) and (pointer: fine) { .nav:hover, .foot button:not(:disabled):hover, .days button:not(.on, :disabled):hover { background: var(--hover); } }
</style>
