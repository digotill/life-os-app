<!-- Two pages side by side (split.svelte.ts): the line between them, the soft light on both halves while a name is dragged over the page,
     and the menu of a right click on a name. It stands in the layout, beside the page. -->
<script lang="ts">
  import { beforeNavigate } from "$app/navigation";
  import { page } from "$app/state";
  import { isTauri } from "@tauri-apps/api/core";
  import TabIcon from "$lib/icons/TabIcon.svelte";
  import PicMenu, { type Menu } from "$lib/media/PicMenu.svelte";
  import { countUp } from "$lib/count";
  import { phone } from "$lib/phone";
  import { onSaved } from "$lib/run";
  import { titleOf } from "$lib/nav";
  import { boxOf, covered, spotOf } from "./half-place";
  import { hiddenActs, hideAct } from "./hide";
  import { makeOne, menuActs } from "$lib/own/acts";
  import { across, keyed, limits, type Side } from "./split-logic";
  import { split } from "./split.svelte";
  import { undo } from "$lib/undo.svelte";
  import { whole } from "./whole.svelte";
  import "./split.css";

  let { side, corner }: { /** The menu is the sidebar */ side: boolean; /** The window's buttons stand over the page: so much of its width is theirs */ corner: number } = $props();
  const TABS = "a[data-area], a[data-sub], .peek a";
  const SIDES: Side[] = ["left", "right"];
  const desk = isTauri() && split.able; // a phone or a browser has one page

  beforeNavigate(split.takes);

  // The room for the pages, and whether two of them have it. A page behind the PIN and the phone keep the window for one.
  $effect(() => {
    const el = document.querySelector(".stage")?.parentElement, may = desk && !phone.current, bar = side, buttons = corner;
    whole.on; // without the menu there is more room
    if (!el) return;
    const read = () => split.measure(bar ? parseFloat(getComputedStyle(el).getPropertyValue("--side")) || 0 : 0, el.offsetWidth, el.offsetHeight, bar, may, buttons);
    const ro = new ResizeObserver(read);
    ro.observe(el);
    return () => ro.disconnect();
  });
  $effect(() => { page.url; if (split.at) split.look(); });
  $effect(() => (split.on ? onSaved(split.saved) : undefined));
  let told = undo.n;
  $effect(() => { if (told !== undo.n) { told = undo.n; split.saved(); } }); // what offers Undo changed something too, such as a wrong face or a game that is not for him
  $effect(() => { if (!split.on) return; const second = document.querySelector<HTMLElement>("[data-half='2'] > main"); return second ? countUp(second, () => split.at?.url.pathname ?? "") : undefined; });

  // ---- A press or the focus in a half makes it the active one, before anything else hears of it.
  const halfAt = (t: EventTarget | null) => (t as Element | null)?.closest?.<HTMLElement>("[data-half]")?.dataset.half;
  function touch(e: Event) {
    if (!split.on) return;
    const h = halfAt(e.target);
    if (h) split.act(h === "2");
  }

  // ---- A name is dragged over the page. A press is a click until it is held so long, or pulled so far: then letting go opens nothing,
  // except on a half.
  const HOLD = 350, PULL = 6;
  type Drag = { href: string; name: string; x: number; y: number; over?: Side };
  let drag = $state.raw<Drag>();
  let from: { a: HTMLAnchorElement; x: number; y: number } | undefined;
  let held: ReturnType<typeof setTimeout>;
  function down(e: PointerEvent) {
    touch(e);
    drop();
    split.took = false;
    if (e.button || e.pointerType === "touch" || e.ctrlKey || e.shiftKey || e.altKey || e.metaKey) return;
    const a = (e.target as Element | null)?.closest?.<HTMLAnchorElement>(TABS);
    if (!a || !split.can) return;
    from = { a, ...spotOf(e) };
    held = setTimeout(take, HOLD);
  }
  function take(x = from?.x ?? 0, y = from?.y ?? 0) {
    if (!from) return;
    clearTimeout(held);
    split.took = true;
    const url = new URL(from.a.href);
    drag = { href: url.pathname + url.search, name: from.a.textContent?.trim() || titleOf(url.pathname), x, y, over: overOf(x, y) };
  }
  const overOf = (x: number, y: number): Side | undefined => {
    const top = side ? 0 : 66, r = from && boxOf(from.a);
    if (r && x > r.left - 6 && x < r.right + 6 && y > r.top - 6 && y < r.bottom + 6) return; // still on the name: a tab lies over its half
    return x < split.left || y < top || x > split.left + split.room ? undefined : x < split.left + split.room * (split.on ? split.cut : 0.5) ? "left" : "right";
  };
  function move(e: PointerEvent) {
    if (!from) return;
    if (!e.buttons) return drop();
    const { x, y } = spotOf(e); // over a page too it is about the window
    if (drag) drag = { ...drag, x, y, over: overOf(x, y) };
    else if (Math.hypot(x - from.x, y - from.y) > PULL) take(x, y);
  }
  function drop(e?: PointerEvent) {
    const d = drag, { x, y } = e ? spotOf(e) : { x: 0, y: 0 }, at = e && d && overOf(x, y);
    clearTimeout(held);
    drag = from = undefined;
    if (at) void split.open(d.href, at);
  }
  /** Who stands in the other half when it is let go here. */
  const partner = $derived.by(() => {
    if (!drag?.over) return "";
    const was = split.stand(), other = was.right ? (was[across(drag.over)] ?? was.left) : was.left, path = other.at.url.pathname;
    return path === drag.href ? "" : titleOf(path).replace(" · Life OS", "");
  });

  // ---- A right click on a name: beside another page, or hidden. Beside the names: the hidden ones, to show again (hide.ts)
  let menu = $state.raw<Menu>();
  function context(e: MouseEvent) {
    const on = e.target as Element | null, a = on?.closest?.<HTMLAnchorElement>(TABS);
    if (phone.current || !on?.closest?.(".chrome") || (!a && on.closest("a, button, input, .float, .clock-at"))) return;
    e.preventDefault();
    const key = !e.clientX && !e.clientY, r = (a ?? on).getBoundingClientRect(), at = { x: key ? r.left + 12 : e.clientX, y: key ? r.top + 12 : e.clientY };
    const back = hiddenActs(), all = { ...at, label: "Hidden pages", head: ["Hidden pages"], acts: back };
    if (!a) return void (menu = { ...at, label: "The menu", acts: [{ label: "New section", run: () => makeOne() }, ...back] });
    const name = (a.textContent ?? "").trim(), hide = hideAct(a.dataset.area ?? a.pathname, name);
    const beside = !desk ? [] : split.can
      ? [{ label: "Open on the left", run: () => split.open(a.href, "left") }, { label: "Open on the right", run: () => split.open(a.href, "right") }]
      : [{ label: "The window is too small for two pages", run: () => {} }];
    const acts = [...beside, ...(hide ? [hide] : []), ...menuActs(a.dataset.area ?? a.pathname), ...(back.length ? [{ label: "Hidden pages", run: () => (menu = all) }] : [])]; // so the menu key gets there too
    if (acts.length) menu = { ...at, label: name, acts };
  }

  // ---- The line. Both pages follow it in every frame (split.drag), and a page goes when the line is let go far enough to its side.
  let pulls = $state(false);
  let grab = 0;
  const at = (e: PointerEvent) => e.clientX - grab - split.left;
  function hold(e: PointerEvent) {
    if (e.button) return;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    grab = e.clientX - split.line;
    pulls = true;
  }
  const run = (e: PointerEvent) => { if (pulls) split.drag(at(e)); };
  function letGo(e: PointerEvent) {
    if (pulls) split.drop(at(e));
    pulls = false;
  }
  function lineKeys(e: KeyboardEvent) {
    if (e.ctrlKey || e.altKey || e.metaKey) return;
    const to = keyed(e.key, split.cut, split.room);
    if (to !== undefined) split.move(to, /^Arrow/.test(e.key));
    else if (e.key === "Delete") void split.close(across(split.active));
    else return;
    e.preventDefault();
    e.stopPropagation();
  }

  // ---- Keys: Ctrl+\ one page or two, F6 the other half, Ctrl+Enter on a name opens it beside. Alt with an arrow goes back in this half alone.
  function keys(e: KeyboardEvent) {
    if (covered()) return;
    if (drag && e.key === "Escape") { drop(); e.preventDefault(); e.stopPropagation(); return; }
    const plain = !e.altKey && !e.metaKey && !e.shiftKey, a = (e.target as Element | null)?.closest?.<HTMLAnchorElement>(TABS);
    if (e.ctrlKey && plain && (e.key === "\\" || e.code === "Backslash" || e.code === "IntlBackslash")) { if (!e.repeat && (split.on || split.can)) void split.toggle(); }
    else if (e.ctrlKey && plain && e.key === "Enter" && a && split.can) { void split.open(a.href); }
    else if (!split.on) return;
    else if (e.key === "F6" && !e.ctrlKey && plain) { split.act(!split.second); document.querySelector<HTMLElement>(".main")?.focus({ preventScroll: true }); }
    else if (split.second && ((e.altKey && !e.ctrlKey && /^Arrow(Left|Right)$/.test(e.key)) || /^Browser(Back|Forward)$/.test(e.key))) split.step(/Left|Back/.test(e.key) ? -1 : 1);
    else {
      // With nothing focused these keys scroll the active half.
      if (split.second && document.activeElement === document.body && /^(PageUp|PageDown|Home|End| |ArrowUp|ArrowDown)$/.test(e.key) && !e.ctrlKey && !e.altKey) document.querySelector<HTMLElement>(".main")?.focus({ preventScroll: true });
      return;
    }
    e.preventDefault();
    e.stopPropagation();
  }
  /** The side buttons of the mouse are Back and Forward too. */
  function mouse(e: MouseEvent) {
    if (!split.on || !split.second || (e.button !== 3 && e.button !== 4)) return;
    e.preventDefault();
    if (e.type === "mouseup") split.step(e.button === 3 ? -1 : 1);
  }
</script>

<svelte:window onpointerdowncapture={down} onfocusincapture={touch} onpointermove={move} onpointerup={drop} onpointercancel={() => drop()} onblur={() => drop()} oncontextmenu={context} onkeydowncapture={keys} onmousedowncapture={mouse} onmouseupcapture={mouse} />

{#if split.on}
  <div class="seam" class:held={pulls} style:translate="{split.line}px 0">
    <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
    <div class="line" class:side class:middle={split.cut === 0.5} class:ends={!!split.going} role="separator" tabindex="0" data-tauri-drag-region="false" aria-orientation="vertical" aria-label="The line between the two pages" aria-valuemin={Math.round(limits(split.room)[0] * 100)} aria-valuemax={Math.round(limits(split.room)[1] * 100)} aria-valuenow={Math.round(split.cut * 100)}
      onpointerdown={hold} onpointermove={run} onpointerup={letGo} onpointercancel={letGo} ondblclick={() => split.move(0.5)} onkeydown={lineKeys}><i></i></div>
  </div>
  {#if pulls && split.going}
    <div class="goes float" style:translate="calc({split.going === 'left' ? Math.max(split.left + 96, (split.left + split.line) / 2) : Math.min(split.left + split.room - 96, (split.line + split.left + split.room) / 2)}px - 50%) 0" role="status">Let go to close</div>
  {/if}
{/if}

{#if drag}
  <div class="zones" class:side style:left="{split.left}px">
    {#each SIDES as s (s)}
      <div class="zone" class:over={drag.over === s} style:flex="{s === 'left' ? (split.on ? split.cut : 0.5) : 1 - (split.on ? split.cut : 0.5)} 1 0"><span>{drag.over === s ? drag.name : drag.over ? partner : ""}</span></div>
    {/each}
  </div>
  <div class="chip float" style:transform="translate({drag.x + 14}px, {drag.y + 12}px)" aria-hidden="true"><TabIcon of={drag.href} />{drag.name}</div>
{/if}
{#key menu}{#if menu}<PicMenu {...menu} onclose={() => (menu = undefined)} />{/if}{/key}

<style>
  /* Over the strip that moves the window (.winbar), or its top could not be taken. Under the menus and what takes the whole window. */
  .seam { position: absolute; z-index: 10; left: 0; top: 0; bottom: 0; width: 0; will-change: translate; } /* or each step of it has the browser sort all layers of the page again */
  .line { position: absolute; inset: 64px -13px 0; cursor: ew-resize; touch-action: none; outline-offset: -4px; }
  .line.side { top: 0; }
  .line::before { content: ""; position: absolute; top: 12px; bottom: 12px; left: 50%; width: 1px; background: var(--card-line); opacity: 0; transition: opacity 150ms var(--ease-out); }
  .line i { position: absolute; top: 50%; left: 50%; width: 5px; height: 46px; margin: -23px 0 0 -2.5px; border-radius: 999px; background: color-mix(in oklab, var(--ink-soft) 45%, transparent); transition: transform 180ms var(--ease-out), background-color 150ms var(--ease-out); }
  .held .line::before { opacity: 1; }
  .held .line i { transform: scale(1.2, 1.3); background: var(--accent); }
  .held .line.middle i { transform: scale(1.5, 1); }
  .held .line.ends i { background: var(--bad); }
  @media (hover: hover) and (pointer: fine) { .line:hover i { background: var(--accent); } .line:hover::before { opacity: 1; } }
  /* Over what is left of the half that goes. It never leaves the window. */
  .goes { position: absolute; z-index: 11; left: 0; top: 36%; will-change: translate; padding: 10px 18px; border-radius: 999px; font-weight: 700; color: var(--bad); white-space: nowrap; pointer-events: none; animation: come 140ms var(--ease-out); }

  .zones { position: absolute; z-index: 9; top: 0; right: 0; bottom: 0; display: flex; gap: 10px; padding: 74px 10px 10px; background: color-mix(in oklab, var(--bg) 82%, transparent); animation: come 160ms var(--ease-out); }
  .zones.side { padding-top: 10px; }
  .zone { min-width: 0; display: grid; place-items: center; border-radius: 22px; border: 1.5px dashed color-mix(in oklab, var(--accent) 30%, transparent); color: var(--ink-soft); font-size: 22px; font-weight: 700; }
  .zone.over { border-color: var(--accent); background: color-mix(in oklab, var(--accent) 14%, transparent); color: var(--accent); }
  .zone span { padding: 0 16px; text-align: center; }
  @keyframes come { from { opacity: 0; } }
  .chip { position: fixed; z-index: 61; left: 0; top: 0; display: flex; align-items: center; gap: 8px; padding: 7px 14px; border-radius: 999px; font-weight: 700; white-space: nowrap; pointer-events: none; }
</style>
