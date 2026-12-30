<!-- The photos of one person, by month, on the same wall as Photos. "Not Mum" on a photo takes it away with one press, the round mark
     picks several, and a press opens one large. Nothing here changes a file: what else can be done with a photo is on the page Photos. -->
<script lang="ts">
  import { flushSync, untrack } from "svelte";
  import { fmtDate } from "$lib/fmt";
  import { photoPreview, url, type Clip } from "$lib/media/library";
  import { photoName, photoTitle, whenSays } from "$lib/media/names";
  import { makePreviews } from "$lib/media/previews";
  import { holdSelect } from "$lib/media/holdselect";
  import { stretch } from "$lib/media/lib-logic";
  import { redraws } from "$lib/media/signs";
  import { ratios } from "$lib/media/ratios.svelte";
  import { ahead } from "$lib/media/ahead";
  import { fly, home, onScreen } from "$lib/media/fly";
  import { dialog, stands } from "$lib/media/dialog";
  import { swipeView } from "$lib/media/swipeview";
  import { portal } from "$lib/media/portal";
  import BigPic from "$lib/media/BigPic.svelte";
  import Justified from "$lib/media/Justified.svelte";
  import Thumb from "$lib/media/Thumb.svelte";
  import { onBack } from "$lib/ui/back";
  import { lift } from "$lib/ui/pop";
  import { phone } from "$lib/phone";
  import { closes } from "$lib/shell/first.svelte";
  import { undo } from "$lib/undo.svelte";

  let { photos, not, onnot }: { photos: Clip[]; /** what the button says, "Not Mum" */ not: string; onnot: (keys: string[]) => Promise<unknown> } = $props();

  const isHeic = (c: Clip) => /\.hei[cf]$/i.test(c.path);
  const month = (m: string) => fmtDate(new Date(+m.slice(0, 4), +m.slice(5, 7) - 1), { month: "long" });
  const rat = ratios("lifeos.photos.ratio");
  const made = $state<Record<string, string>>({});
  const picOf = (c: Clip) => made[c.key] ?? c.thumb;

  const groups = $derived.by(() => {
    const out: { key: string; items: Clip[]; head: number }[] = [];
    for (const c of photos) { if (out.at(-1)?.key !== c.game) out.push({ key: c.game, items: [], head: 52 }); out.at(-1)!.items.push(c); }
    return out;
  });

  // The previews of the tiles on the screen come first.
  const visible = new Map<string, HTMLElement>();
  const seen = new IntersectionObserver((es) => { for (const e of es) { const el = e.target as HTMLElement, k = el.dataset.key!; if (e.isIntersecting) visible.set(k, el); else visible.delete(k); } }, { scrollMargin: "300px" });
  function watch(node: HTMLElement) { seen.observe(node); return { destroy: () => { seen.unobserve(node); visible.delete(node.dataset.key!); } }; }
  $effect(() => () => seen.disconnect());
  $effect(() => makePreviews(photos, visible, (key, f, w, h) => { made[key] = f; rat.set(key, w / h); }));

  // ---- Picking ----
  let picked = $state<Record<string, boolean>>({}); // by key
  let anchor = "";
  const count = $derived(photos.reduce((n, c) => n + (picked[c.key] ? 1 : 0), 0));
  let stood = 0;
  const says = $derived(count ? (stood = count) : stood); // the bar goes away with the words it had
  const clear = () => { picked = {}; anchor = ""; };
  function toggle(n: number, shift: boolean) {
    const from = shift ? photos.findIndex((c) => c.key === anchor) : -1;
    if (from >= 0) for (let i = Math.min(from, n); i <= Math.max(from, n); i++) picked[photos[i].key] = true;
    else picked[photos[n].key] = !picked[photos[n].key];
    anchor = photos[n].key;
  }
  function begin(n: number) {
    const keys = photos.map((c) => c.key), base = keys.filter((k) => picked[k]), on = !picked[keys[n]];
    anchor = keys[n];
    return (m: number) => { picked = Object.fromEntries(stretch(base, keys, n, m, on).map((k) => [k, true])); };
  }
  async function notThem(keys: string[]) {
    if (open >= 0 && keys.length) open = photos.length > 1 ? Math.min(open, photos.length - 2) : -1;
    clear();
    await onnot(keys);
  }

  // ---- One large ----
  let open = $state(-1);
  let last = 0;
  let wall = $state<HTMLElement>(), grid = $state<{ show: (n: number) => void }>();
  $effect(() => { if (open >= 0) last = open; });
  $effect.pre(() => { void photos; untrack(() => { if (open < 0) redraws(wall, [], () => null, true); }); }); // one goes or comes back: the others glide over
  const tileOf = (n: number) => wall?.querySelector<HTMLElement>(`.jw[data-n="${n}"] .jt`);
  function shut() {
    if (open < 0) return;
    if (!onScreen(tileOf(open))) grid?.show(open);
    flushSync();
    home(tileOf(open));
    open = -1;
  }
  const now = $derived(photos[open]);
  const known = (c: Clip) => ({ small: picOf(c) && url(picOf(c)), ratio: rat.get(c.key), wide: rat.wide(c.key), light: c.size < 1_500_000, onsize: (w: number) => rat.setWide(c.key, w) });
  const near = $derived([1, 2, -1].map((d) => photos[open + d]).filter((c) => c && !c.cloud && !isHeic(c)).map((c) => url(c.path)));
  // Windows shows no HEIC in a page: a full size JPEG is made once (photos.rs).
  let full = $state.raw({ key: "", src: "" });
  let problem = $state("");
  $effect(() => {
    const c = now;
    problem = "";
    if (!c || !isHeic(c) || untrack(() => full.key) === c.key) return;
    photoPreview(c.path, c.key, true).then((p) => { if (now?.key === c.key) full = { key: c.key, src: p.path }; }, (e) => { if (now?.key === c.key) problem = String(e); });
  });
  $effect(() => (open >= 0 ? onBack(shut) : undefined));
  $effect(() => (count ? onBack(clear) : undefined));
  closes(() => count, clear);

  function key(e: KeyboardEvent) {
    if (e.defaultPrevented || e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement) return;
    if (open < 0) { if (e.key !== "Escape" || !count) return; clear(); }
    else if (e.key === "Escape") shut();
    else if (e.key === "ArrowRight" || e.key === "ArrowLeft") open = Math.min(Math.max(open + (e.key === "ArrowRight" ? 1 : -1), 0), photos.length - 1);
    else if (e.key === "Home" || e.key === "End") open = e.key === "Home" ? 0 : photos.length - 1;
    else return;
    e.preventDefault();
  }
</script>

<svelte:window onkeydown={key} />

{#snippet tile(c: Clip, n: number, x: number, w: number, h: number)}
  <div class="jw" class:on={picked[c.key]} class:selecting={count > 0} data-n={n} style:left="{x}px" style:width="{w}px" style:height="{h}px">
    <button class="jt" data-key={c.key} use:watch onpointerdown={(e) => { if (e.pointerType === "mouse" && !e.button && !isHeic(c) && !c.cloud) ahead([url(c.path)]); }} onclick={() => (open = n)} aria-label="Open {photoName(c)}">
      <Thumb fill whole src={picOf(c)} cloud={c.cloud} ratio={(r) => rat.set(c.key, r)} />
    </button>
    <button class="chk" aria-label="Select {photoName(c)}" aria-pressed={!!picked[c.key]} onclick={(e) => toggle(n, e.shiftKey)}>
      <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3.5 8.5l3 3 6-7" /></svg>
    </button>
    {#if !count}<button class="no" onclick={() => notThem([c.key])}>{not}</button>{/if}
  </div>
{/snippet}
{#snippet label(g: { key: string; items: Clip[] })}<h3>{month(g.key)} {g.key.slice(0, 4)} <span>{g.items.length}</span></h3>{/snippet}

<div bind:this={wall} class:picking={count > 0} use:holdSelect={{ armed: () => count > 0, begin, end: () => {}, from: ".chk" }}>
  <Justified bind:this={grid} {groups} ratios={rat} def={4 / 3} target={phone.current ? 110 : 190} gap={phone.current ? 4 : 8} id={(c) => c.path} rkey={(c) => c.key} {tile} {label} />
</div>

{#if count}
  <div class="selbar float" class:up={!!undo.key} data-foot transition:lift>
    <span class="count" role="status">{says} selected</span>
    <button class="btn pri sm" onclick={() => notThem(photos.filter((c) => picked[c.key]).map((c) => c.key))}>{not}</button>
    <button class="btn sm" onclick={clear}>Clear</button>
  </div>
{/if}

{#if now}
  {@const c = now}
  <div class="view" use:portal use:stands={false} use:dialog={() => tileOf(last)} use:swipeView={{ key: c.path, can: (d) => !!photos[open + d], go: (d) => (open += d), close: shut, zoom: true, flies: true }} use:fly={{ key: c.path, tile: () => tileOf(open), close: shut }} role="dialog" aria-modal="true" aria-label={photoName(c)} data-scheme="dark">
    <button class="shut" aria-label="Close" tabindex="-1" onclick={shut}></button>
    <div class="frame" data-swipe>
      {#key c.path}<BigPic src={isHeic(c) ? (full.key === c.key ? url(full.src) : "") : url(c.path)} {...known(c)} alt={photoName(c)} {near} />{/key}
      {#if problem}<span class="note" role="alert">{problem}</span>{/if}
    </div>
    {#each [[-1, "The one before", "M10 3.5L5.5 8 10 12.5"], [1, "The next one", "M6 3.5L10.5 8 6 12.5"]] as const as [d, text, line]}
      {#if photos[open + d]}<button class="step" class:next={d > 0} aria-label={text} tabindex="-1" onclick={() => (open += d)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d={line} /></svg></button>{/if}
    {/each}
    <div class="cap">
      <span>{photoName(c)}{#if photoTitle(c.name)}<span class="day">, {whenSays(c.mtime)}</span>{/if}</span>
      <span class="acts"><button class="btn sm" onclick={() => notThem([c.key])}>{not}</button><button class="btn sm" onclick={shut}>Close</button></span>
    </div>
  </div>
{/if}

<style>
  h3 { display: flex; align-items: baseline; gap: 7px; margin: 10px 0 9px; font-size: 20px; letter-spacing: -0.01em; }
  h3 span { font-size: 13px; font-weight: 400; letter-spacing: 0; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .picking { padding-bottom: 90px; }
  .jw { --tile: 14px; position: absolute; top: 0; border-radius: var(--tile); user-select: none; -webkit-touch-callout: none; transition: transform 120ms var(--ease-out); }
  :global(.jg:not([data-calm])) .jw:not(.selecting):hover { transform: scale(1.015); z-index: 1; }
  .jt { position: relative; display: block; width: 100%; height: 100%; padding: 0; border-radius: var(--tile); overflow: hidden; transition: transform 140ms var(--ease-out); }
  .jw.on { background: var(--hover); }
  .jw.on .jt { transform: scale(0.9); }
  .jt:focus-visible { outline-offset: -2px; }
  .chk { position: absolute; z-index: 1; top: 8px; left: 8px; display: grid; place-items: center; width: 28px; height: 28px; padding: 0; border-radius: 50%; border: 2px solid #fff; background: rgb(18 8 10 / 0.35); opacity: 0; transition: opacity 120ms var(--ease-out), background-color 120ms var(--ease-out); }
  .chk svg { width: 15px; height: 15px; fill: none; stroke: #fff; stroke-width: 2.2; stroke-linecap: round; stroke-linejoin: round; opacity: 0; }
  :global(.jg:not([data-calm])) .jw:hover .chk, .jw.selecting .chk, .chk:focus-visible { opacity: 1; }
  .jw.on .chk { background: var(--accent); border-color: var(--accent); }
  .jw.on .chk svg { opacity: 1; stroke: var(--accent-ink); }
  .no { position: absolute; z-index: 1; right: 8px; bottom: 8px; max-width: calc(100% - 16px); min-height: 30px; padding: 2px 12px; border-radius: 999px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 13.5px; font-weight: 700; color: #fff; background: rgb(18 8 10 / 0.72); opacity: 0; transition: opacity 120ms var(--ease-out), transform 120ms var(--ease-out); }
  :global(.jg:not([data-calm])) .jw:hover .no, .no:focus-visible { opacity: 1; }
  .no:active { transform: scale(0.96); }
  .selbar { position: fixed; z-index: 7; left: 50%; bottom: 24px; translate: -50% 0; display: flex; align-items: center; gap: 8px; width: max-content; max-width: calc(100vw - 32px); padding: 8px 10px 8px 20px; border-radius: 26px; font-size: 14.5px; transition: bottom 200ms var(--ease-out); }
  .selbar.up { bottom: 80px; } /* over the line that offers Undo */
  .selbar .btn { min-height: 36px; padding: 4px 14px; font-size: 14px; }
  .count { min-width: 84px; font-weight: 600; font-variant-numeric: tabular-nums; }
  /* Dark in both looks, as in Photos. */
  .view { position: fixed; inset: 0; z-index: 50; display: grid; place-items: center; padding: 64px 84px 24px; color: var(--ink); background: rgb(12 6 8 / 0.94); }
  .frame { position: relative; z-index: 1; display: grid; max-width: 100%; max-height: 100%; min-height: 0; --bp-w: calc(100vw - 168px); --bp-h: calc(100vh - 88px); }
  .frame :global(.bp) { border-radius: 14px; }
  .note { place-self: center; grid-area: 1 / 1; z-index: 1; padding: 2px 10px; border-radius: 999px; font-size: 13px; background: color-mix(in srgb, var(--bg) 80%, transparent); }
  .shut { position: absolute; inset: 0; cursor: default; }
  .step { position: absolute; z-index: 2; top: 50%; left: 18px; margin-top: -24px; display: grid; place-items: center; width: 48px; height: 48px; padding: 0; border-radius: 50%; color: #fff; background: rgb(255 255 255 / 0.12); transition: background-color 130ms var(--ease-out), transform 130ms var(--ease-out); }
  .step.next { left: auto; right: 18px; }
  .step:hover { background: rgb(255 255 255 / 0.22); }
  .step:active { transform: scale(0.94); }
  .step svg { width: 18px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .cap { position: absolute; z-index: 2; top: 12px; left: 16px; right: 16px; display: flex; align-items: center; justify-content: space-between; gap: 12px; font-size: 14px; font-variant-numeric: tabular-nums; }
  .cap .btn { min-height: 36px; padding: 4px 14px; font-size: 14px; }
  .acts { display: flex; flex: none; gap: 8px; }
  .day { white-space: nowrap; }
  @media (hover: none) { .chk { opacity: 0.85; } .chk::after { content: ""; position: absolute; inset: -8px; } }
  @media (max-width: 720px) {
    .view { padding: 0; background: rgb(12 6 8); }
    .step { display: none; } /* a finger swipes */
    .frame { --bp-w: 100vw; --bp-h: calc(100dvh - 170px); }
    .jw { --tile: 8px; }
    .no { display: none; } /* the round mark does it there */
    .cap { top: calc(10px + env(safe-area-inset-top)); }
    .selbar { bottom: var(--bottom, 44px); }
    .selbar .btn, .cap .btn { min-height: 44px; }
  }
</style>
