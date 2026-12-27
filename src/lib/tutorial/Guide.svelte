<!-- The tutorial: a panel at the bottom goes through every page and points at its cards, one after the other. It says fixed sentences
     only: the page's own from pages.ts, a card's from its data-tell. It never presses, writes or reads what a card holds.
     Right and Left go on and back, Escape closes the list and then the tutorial. The place is kept, also when the app closes. -->
<script lang="ts">
  import { onMount, tick } from "svelte";
  import { lift } from "$lib/ui/pop";
  import { afterNavigate, goto } from "$app/navigation";
  import { page } from "$app/state";
  import { toFirst } from "$lib/shell/first.svelte";
  import { onBack } from "$lib/ui/back";
  import { phone } from "$lib/phone";
  import { swapDone } from "$lib/motion";
  import { nowAt } from "$lib/moved";
  import { AREAS, PAGES } from "$lib/nav";
  import { prefs } from "$lib/prefs.svelte";
  import { isOff } from "$lib/prefs-logic";
  import { offNow } from "$lib/media/review.svelte";
  import { SAY } from "./pages";
  import { inOrder, nextPage, placeFrom } from "./logic";
  import { tutorial } from "./tutorial.svelte";

  const KEY = "tutorial";
  const pages = $derived(inOrder(PAGES).filter((p) => !p.shut && !p.part && !isOff(AREAS, offNow(), p.href)));
  const hrefs = $derived(pages.map((p) => p.href));
  // svelte-ignore state_referenced_locally
  const kept = placeFrom(localStorage.getItem(KEY), hrefs, nowAt);

  let seen = $state(kept.seen);
  let skipped = $state(kept.skipped);
  let href = $state("");
  let card = $state(""); // the sentence of the card it points at, "" on the page's own
  let real = $state(""); // one more line, where pressing the card changes something real
  let n = $state(0); // which card of the page, from 1
  let of = $state(0);
  let over = $state(false); // after the last page
  let listing = $state(false);
  let box = $state<HTMLElement>();
  const here = $derived(pages.find((p) => p.href === href) ?? PAGES.find((p) => p.href === href));

  function keep() { localStorage.setItem(KEY, JSON.stringify({ page: over ? "" : href, say: card, seen, skipped })); }

  // ---- The page and its cards ----

  let turn = 0; // the newest step wins over one that still waits
  let mine = 0; // page changes that it started itself
  let ready: Promise<unknown> = Promise.resolve();

  /** Resolves when the page stands and its data is in, after 2.5 s at most. */
  async function settled() {
    await tick();
    await swapDone();
    const till = performance.now() + 2500;
    while (performance.now() < till && document.querySelector(".main :is([data-skel], [aria-busy=true], .wait:has(.stat-value, .big))")) await new Promise((r) => setTimeout(r, 60));
  }

  /** The cards to point at now, in page order, by their sentence: a row of equal cards is one stop. A card that needs data
      it does not have yet leaves a hidden <i> with its sentence. The bars come first, on Overview. */
  function cards() {
    const all = document.querySelectorAll<HTMLElement>(href === "/" ? ".chrome [data-tell], .main [data-tell]" : ".main [data-tell]");
    const out = new Map<string, HTMLElement>();
    for (const el of all) {
      const say = el.dataset.tell!;
      if (say && !out.has(say) && (el.hidden || el.checkVisibility())) out.set(say, el);
    }
    return [...out];
  }

  /** The page's own sentence. Its cards come with Next. */
  function intro() {
    target = undefined; mark = undefined; tutorial.bars = false;
    card = real = ""; n = of = 0; over = listing = false;
    keep();
  }

  function point(all: [string, HTMLElement][], i: number) {
    const [say, el] = all[i];
    card = say; real = el.dataset.real ?? ""; n = i + 1; of = all.length;
    over = listing = false;
    const away = el.closest(".chrome.away"); // the bars of a phone: they come up first
    tutorial.bars = !!el.closest(".chrome");
    target = el;
    if (away) { mark = undefined; tick().then(() => Promise.allSettled(away.getAnimations().map((a) => a.finished))).then(measure); }
    else measure();
    reveal(el);
    keep();
  }

  /** Goes there. A Next that comes while the page still changes waits for this too. */
  async function arrive(to: string) {
    mine++;
    try { await (page.url.pathname === to ? toFirst() : goto(to)); } finally { mine--; }
    (document.activeElement as HTMLElement | null)?.blur(); // a page that takes the focus (Jarvis) would take the arrow keys too
    await settled();
  }

  const LAST = "\n"; // no card says this: the last one is meant
  async function open(to: string, say = "") {
    const me = ++turn;
    href = to;
    intro();
    await (ready = arrive(to));
    if (me !== turn || !say) return;
    const all = cards(), i = say === LAST ? all.length - 1 : all.findIndex(([s]) => s === say);
    if (i >= 0) point(all, i);
  }

  async function step(by: 1 | -1) {
    if (over) return by > 0 ? stop() : void open(hrefs.at(-1)!, LAST);
    const me = ++turn;
    await ready;
    if (me !== turn) return;
    const all = cards(), at = all.findIndex(([s]) => s === card);
    const i = (!card ? -1 : at < 0 ? n - 1 - (by > 0 ? 1 : 0) : at) + by; // a card that just went away: the one after it has its place now
    if (i >= 0 && i < all.length) point(all, i);
    else if (i >= 0) leave(true);
    else if (card) { intro(); document.querySelector(".main")?.scrollTo({ top: 0, behavior: "smooth" }); }
    else if (hrefs.indexOf(href) > 0) open(hrefs[hrefs.indexOf(href) - 1], LAST);
  }

  function leave(done: boolean) {
    if (done) { seen = [...new Set([...seen, href])]; skipped = skipped.filter((p) => p !== href); }
    else if (!seen.includes(href)) skipped = [...new Set([...skipped, href])];
    const to = nextPage(hrefs, href, [...seen, ...skipped]);
    if (to) return void open(to);
    turn++;
    intro();
    over = true;
    keep();
  }

  const stop = () => { tutorial.on = false; };

  onMount(() => {
    if (!nextPage(hrefs, "", [...seen, ...skipped])) seen = skipped = []; // it was through: from the top again
    open(kept.page || nextPage(hrefs, "", [...seen, ...skipped]), kept.page ? kept.say : "");
    return () => { turn++; tutorial.bars = false; };
  });

  // The user opens another page by hand: it goes on from there.
  afterNavigate((to) => {
    const path = to.to?.url.pathname;
    if (mine || !path || path === href || !SAY[path]) return;
    turn++;
    href = path;
    intro();
    ready = settled();
  });

  // ---- The marker: a frame in the page's own scroller, so it moves with the page. Only transforms move it. ----

  type Mark = { x: number; y: number; w: number; h: number; W: number; H: number; bars: boolean };
  let target = $state.raw<HTMLElement>();
  let mark = $state.raw<Mark>();
  const hostOf = (el: HTMLElement) => el.closest<HTMLElement>(".main") ?? document.querySelector<HTMLElement>(".shell")!;

  function measure() {
    if (target && !target.isConnected) target = cards().find(([s]) => s === card)?.[1]; // the page built its cards again
    const r = target?.getBoundingClientRect();
    if (!target || !r || r.width < 4 || r.height < 4) return void (mark = undefined);
    const host = hostOf(target), o = host.getBoundingClientRect(), bars = !host.matches(".main");
    const W = host.clientWidth, H = bars ? host.clientHeight : Math.max(host.clientHeight, host.firstElementChild!.clientHeight);
    const px = (v: number) => Math.round(v * devicePixelRatio) / devicePixelRatio; // whole pixels: no thin lines between its parts
    const x = Math.max(px(3), px(r.left - o.left - 6)), y = Math.max(px(3), px(r.top - o.top + host.scrollTop - 6));
    mark = { x, y, w: Math.min(W - px(3), px(r.right - o.left + 6)) - x, h: Math.min(H, px(r.bottom - o.top + host.scrollTop + 6)) - y, W, H, bars };
  }
  $effect(() => {
    if (!target) return;
    const ro = new ResizeObserver(measure), page = document.querySelector(".page")!;
    ro.observe(target);
    ro.observe(page);
    page.addEventListener("animationend", measure); // a card that still rose into its place
    return () => { ro.disconnect(); page.removeEventListener("animationend", measure); };
  });

  /** Scrolls only when the card is not whole between the bars and the guide. A card that is taller than that starts at the top. */
  function reveal(el: HTMLElement) {
    const main = el.closest(".main");
    if (!main || el.hidden) return;
    const o = main.getBoundingClientRect(), r = el.getBoundingClientRect();
    const top = o.top + parseFloat(getComputedStyle(main.firstElementChild!).paddingTop) - 8, bottom = (box?.getBoundingClientRect().top ?? o.bottom) - 14;
    if (!r.height || (r.top >= top && r.bottom <= bottom)) return;
    main.scrollBy({ top: r.top - top - Math.max(0, (bottom - top - r.height) / 2), behavior: "smooth" });
  }

  // ---- Keys ----

  function keys(e: KeyboardEvent) {
    if (e.ctrlKey || e.altKey || e.metaKey || e.shiftKey) return;
    const el = e.target as HTMLElement;
    if (el.isContentEditable || /^(INPUT|TEXTAREA|SELECT)$/.test(el.tagName) || document.querySelector(":is([role=dialog], [role=menu], [role=listbox]):not([inert] *)")) return; // those keys are theirs
    if (e.key === "Escape") { if (listing) listing = false; else stop(); }
    else if (listing) return;
    else if (e.key === "ArrowRight") step(1);
    else if (e.key === "ArrowLeft") step(-1);
    else return;
    e.preventDefault();
    e.stopImmediatePropagation();
  }
  $effect(() => (phone.current ? onBack(() => (listing ? (listing = false) : stop())) : undefined)); // Android's Back: the list first

  const groups = $derived.by(() => {
    const out: { area: string; pages: typeof pages }[] = [];
    for (const p of pages) if (p.area && out.at(-1)?.area === p.area) out.at(-1)!.pages.push(p); else out.push({ area: p.area, pages: [p] });
    return out;
  });
  const toHere = (node: HTMLElement) => { node.querySelector("[aria-current]")?.scrollIntoView({ block: "center" }); };
  const into = (node: HTMLElement, bars: boolean) => {
    document.querySelector(bars ? ".shell" : ".main")?.append(node);
    return { destroy: () => node.remove() };
  };
</script>

<svelte:window onkeydowncapture={keys} />

{#if mark}
  {#key mark.bars}
    <div class="mark" class:bars={mark.bars} aria-hidden="true" use:into={mark.bars} style:width="{mark.W}px" style:height="{mark.H}px"
      style:--x={mark.x} style:--y={mark.y} style:--w={mark.w} style:--h={mark.h} style:--W={mark.W} style:--H={mark.H}>
      <i class="dim t"></i><i class="dim r"></i><i class="dim b"></i><i class="dim l"></i>
      <i class="edge t"></i><i class="edge r"></i><i class="edge b"></i><i class="edge l"></i>
      <i class="corner tl"></i><i class="corner tr"></i><i class="corner br"></i><i class="corner bl"></i>
    </div>
  {/key}
{/if}

{#if listing}
  <section class="guide float all" aria-label="Tutorial" transition:lift>
    <div class="row">
      <h2>All pages</h2>
      <span class="n">{hrefs.filter((h) => seen.includes(h)).length} of {pages.length} done</span>
      <button class="btn sm" onclick={() => (listing = false)}>Close list</button>
    </div>
    <div class="scroll scrolls" use:toHere><div class="cols">
      {#each groups as g (g.pages[0].href)}
        <div class="group">
          {#if g.area}<h3>{g.area}</h3>{/if}
          <ul>
            {#each g.pages as p (p.href)}
              <li><button class="pick" aria-current={p.href === href && !over ? "step" : undefined} aria-label={seen.includes(p.href) ? `${p.label}, done` : undefined} onclick={() => open(p.href)}>
                <span class="tick" class:on={seen.includes(p.href)} aria-hidden="true"><svg viewBox="0 0 16 16"><path d="M4 8.4l2.6 2.6L12 5.4" /></svg></span>{p.label}
              </button></li>
            {/each}
          </ul>
        </div>
      {/each}
    </div></div>
  </section>
{:else}
  <section class="guide float" class:up={tutorial.bars} aria-label="Tutorial" bind:this={box} bind:offsetHeight={() => tutorial.h, (h) => { if (h) tutorial.h = h; }} transition:lift>
    <div class="body">
      {#if !over}<div class="where"><b>{here?.area ? `${here.area} · ${here.label}` : here?.label}</b>{#if n}<span class="n">{n} of {of}</span>{/if}</div>{/if}
      <div class="say" aria-live="polite">
        <p>{over ? "That was every page. The list opens any of them again." : card || SAY[href]}</p>
        {#if real}<p class="real">{real}</p>{/if}
      </div>
      <div class="row">
        <button class="alone" onclick={() => (listing = true)}>All pages</button>
        {#if !over}
          <button class="alone" onclick={() => leave(false)}>Skip this page</button>
          <button class="alone stop" onclick={stop}>Stop</button>
        {/if}
        <span class="go">
          <button class="btn sm" disabled={!over && !card && hrefs.indexOf(href) < 1} onclick={() => step(-1)}>Back</button>
          <button class="btn sm pri" onclick={() => step(1)}>{over ? "Close" : "Next"}</button>
        </span>
      </div>
    </div>
  </section>
{/if}

<style>
  .guide { position: fixed; z-index: 55; bottom: 22px; left: calc(50% + var(--rail) / 2); translate: -50% 0; width: min(600px, calc(100vw - var(--rail) - 32px)); border-radius: 24px; }
  .guide:not(.all) { padding: 12px 20px; }
  /* The list that goes out is inert. */
  .body { min-width: 0; display: grid; gap: 6px; }
  .where { display: flex; justify-content: space-between; gap: 12px; font-size: 12.5px; color: var(--ink-soft); }
  .where b { font-weight: 600; }
  /* The room for the longest text, so the buttons never move under the pointer. */
  .say { min-height: 64px; display: grid; align-content: center; gap: 2px; font-size: 16.5px; font-weight: 600; line-height: 1.3; text-wrap: balance; }
  .say p { margin: 0; }
  .say .real { font-size: 13.5px; font-weight: 400; color: var(--ink-soft); }
  .row { display: flex; align-items: center; gap: 14px; }
  .go { display: flex; gap: 8px; margin-left: auto; }
  .go .btn { min-width: 72px; justify-content: center; }
  .alone { padding: 4px 0; white-space: nowrap; font-size: 13px; color: var(--ink-soft); text-decoration: underline; text-underline-offset: 3px; text-decoration-color: var(--card-line); }
  .n { flex: none; font-size: 12.5px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }

  .all { display: grid; gap: 10px; padding: 16px 20px; }
  .all h2 { margin: 0 auto 0 0; font-size: 18px; }
  .all h3 { margin: 0 0 2px 8px; font-size: 12.5px; font-weight: 600; color: var(--eyebrow); }
  .scroll { max-height: min(66vh, 580px); overflow-y: auto; --edge: 20px; margin-left: -8px; padding-left: 8px; }
  .cols { columns: 3; column-gap: 12px; }
  .group { break-inside: avoid; margin-bottom: 12px; }
  .all ul { margin: 0; padding: 0; list-style: none; }
  .pick { display: flex; align-items: center; gap: 10px; width: 100%; min-height: 32px; padding: 3px 8px; border-radius: 10px; font-size: 14.5px; text-align: left; color: var(--ink); }
  .pick[aria-current] { background: var(--soft); font-weight: 600; }
  .tick { flex: none; display: grid; place-items: center; width: 20px; height: 20px; border-radius: 50%; border: 1.5px solid color-mix(in oklab, var(--ink) 45%, transparent); }
  .tick svg { width: 14px; fill: none; stroke: var(--accent-ink); stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; opacity: 0; }
  .tick.on { background: var(--accent); border-color: var(--accent); }
  .tick.on svg { opacity: 1; }
  @media (hover: hover) and (pointer: fine) { .alone:hover { color: var(--ink); } .pick:hover { background: var(--hover); } }

  /* Twelve small parts, so the frame takes any size by transform alone and its corners stay round. */
  .mark { --r: 22; --line: 3; --dim: rgb(0 0 0 / 0.2); position: absolute; z-index: 6; top: 0; left: 0; overflow: clip; pointer-events: none; animation: shown 240ms var(--ease-out); }
  :global([data-scheme="dark"]) .mark { --dim: rgb(0 0 0 / 0.42); }
  .mark.bars { z-index: 12; }
  @keyframes shown { from { opacity: 0; } }
  .mark i { position: absolute; top: 0; left: 0; width: 1px; height: 1px; transform-origin: 0 0; transition: transform 460ms var(--ease); }
  .dim { background: var(--dim); }
  .dim.t { transform: scale(var(--W), var(--y)); }
  .dim.b { transform: translate(0, calc((var(--y) + var(--h)) * 1px)) scale(var(--W), calc(var(--H) - var(--y) - var(--h))); }
  .dim.l { transform: translate(0, calc(var(--y) * 1px)) scale(var(--x), var(--h)); }
  .dim.r { transform: translate(calc((var(--x) + var(--w)) * 1px), calc(var(--y) * 1px)) scale(calc(var(--W) - var(--x) - var(--w)), var(--h)); }
  .edge { background: var(--accent); }
  .edge.t { transform: translate(calc((var(--x) + var(--r)) * 1px), calc(var(--y) * 1px)) scale(max(0, var(--w) - 2 * var(--r)), var(--line)); }
  .edge.b { transform: translate(calc((var(--x) + var(--r)) * 1px), calc((var(--y) + var(--h) - var(--line)) * 1px)) scale(max(0, var(--w) - 2 * var(--r)), var(--line)); }
  .edge.l { transform: translate(calc(var(--x) * 1px), calc((var(--y) + var(--r)) * 1px)) scale(var(--line), max(0, var(--h) - 2 * var(--r))); }
  .edge.r { transform: translate(calc((var(--x) + var(--w) - var(--line)) * 1px), calc((var(--y) + var(--r)) * 1px)) scale(var(--line), max(0, var(--h) - 2 * var(--r))); }
  .mark .corner { width: calc(var(--r) * 1px); height: calc(var(--r) * 1px); overflow: clip; }
  .corner::before { content: ""; position: absolute; width: 200%; height: 200%; border: calc(var(--line) * 1px) solid var(--accent); border-radius: 50%; box-shadow: 0 0 0 calc(var(--r) * 1px) var(--dim); }
  .corner:is(.tr, .br)::before { right: 0; }
  .corner:is(.bl, .br)::before { bottom: 0; }
  .corner.tl { transform: translate(calc(var(--x) * 1px), calc(var(--y) * 1px)); }
  .corner.tr { transform: translate(calc((var(--x) + var(--w) - var(--r)) * 1px), calc(var(--y) * 1px)); }
  .corner.bl { transform: translate(calc(var(--x) * 1px), calc((var(--y) + var(--h) - var(--r)) * 1px)); }
  .corner.br { transform: translate(calc((var(--x) + var(--w) - var(--r)) * 1px), calc((var(--y) + var(--h) - var(--r)) * 1px)); }

  /* Phone: it stands where the bars were, and above them while it points at them. With the keyboard open it steps aside. */
  @media (max-width: 720px) {
    .guide { bottom: var(--floor); left: 8px; right: 8px; translate: none; width: auto; }
    .guide.up { bottom: calc(var(--floor) + 124px); }
    .guide:not(.all) { padding: 12px 14px 8px; }
    .say { min-height: 66px; font-size: 17px; }
    .row { gap: 4px 14px; }
    .alone { min-height: 44px; }
    .where { padding-right: 54px; }
    .stop { position: absolute; top: 0; right: 0; min-width: 62px; }
    .go .btn { min-width: 64px; min-height: 44px; }
    .all { padding: 14px 14px 10px; }
    .all .scroll { --edge: 14px; }
    .all .btn { min-height: 44px; }
    .scroll { max-height: 62dvh; }
    .cols { columns: 2; }
    .pick { min-height: 44px; }
    :global(.chrome.typing) ~ .guide { display: none; }
  }
  @media (max-width: 400px) { .row { gap: 12px; } .go { gap: 6px; } .go .btn { min-width: 56px; padding-inline: 12px; } .alone { font-size: 12px; } }
</style>
