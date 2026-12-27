<!-- The wall of album covers: the chosen cover or the first picture on a small stack, the name and how many. After them the private
     things, which show nothing but a lock, and the card for a new album. `secret`: the private albums, over all that is hidden.
     Photos and Shopping have the same wall: Shopping draws its own pictures (`pic`), puts its albums in order (`onmove`: drag a
     tile, or Alt and an arrow) and has one tile more at the end (`last`). -->
<script lang="ts" generics="P extends { key: string; src?: string; cloud?: boolean }">
  import { tick, type Snippet } from "svelte";
  import { flip } from "svelte/animate";
  import Thumb from "./Thumb.svelte";
  import TabIcon from "$lib/icons/TabIcon.svelte";

  type Tile = { name: string; says: string; pics: P[]; cover?: P };
  let { albums, secret = false, watch = () => {}, pic, last, tell = "Your albums; press one to open it.", empty = "No albums yet. Name one here, or select some in Photos, Screenshots or Clips and press Add to album.", onopen, onnew, onmove, onprivate }: {
    albums: Tile[];
    secret?: boolean;
    watch?: (node: HTMLElement) => { destroy: () => void } | void; // covers on screen get their preview first
    pic?: Snippet<[P | undefined, Tile]>;
    last?: Tile & { open: () => void };
    tell?: string;
    empty?: string;
    onopen: (name: string) => void;
    onnew: (name: string) => Promise<unknown>;
    onmove?: (name: string, to: number) => void;
    onprivate?: () => void; // not on a phone: what is private stays on the laptop
  } = $props();

  let typed = $state("");
  async function add(e: SubmitEvent) {
    e.preventDefault();
    if (!typed.trim()) return;
    await onnew(typed.trim()).then(() => (typed = ""), () => {});
  }

  // ---- The order: a tile follows the mouse, and the others make room. Saved once, when it is let go. ----
  const hint = $props.id();
  let wall = $state<HTMLElement>();
  let live = $state.raw<string[] | null>(null);
  let drag = $state("");
  let off = $state.raw([0, 0]); // how far the lifted tile is from its slot
  const shown = $derived(live ? live.map((n) => albums.find((a) => a.name === n)!).filter(Boolean) : albums);
  const tiles = () => [...(wall?.querySelectorAll<HTMLElement>("li[data-tile]") ?? [])];
  let from = [0, 0], at = [0, 0], hold = [0, 0], swallow = false;
  function press(e: PointerEvent, name: string) {
    if (!onmove || e.button !== 0 || e.pointerType === "touch") return; // a finger scrolls: there the open album has its place as a list
    from = at = [e.clientX, e.clientY];
    drag = "";
    const move = (e: PointerEvent) => over(e, name), end = () => {
      for (const [t, f] of evs) window.removeEventListener(t, f as EventListener);
      if (drag) drop(name);
    }, esc = (e: KeyboardEvent) => { if (e.key === "Escape" && drag) { e.preventDefault(); live = null; end(); } };
    const evs = [["pointermove", move], ["pointerup", end], ["pointercancel", end], ["blur", end], ["keydown", esc]] as const;
    for (const [t, f] of evs) window.addEventListener(t, f as EventListener);
  }
  function follow() {
    const li = tiles().find((t) => t.dataset.tile === drag), r = wall?.getBoundingClientRect();
    if (li && r) off = [at[0] - r.left - hold[0] - li.offsetLeft, at[1] - r.top - hold[1] - li.offsetTop];
  }
  function over(e: PointerEvent, name: string) {
    at = [e.clientX, e.clientY];
    if (!drag) {
      if (Math.hypot(at[0] - from[0], at[1] - from[1]) < 8) return;
      const li = tiles().find((t) => t.dataset.tile === name), r = wall!.getBoundingClientRect();
      if (!li) return;
      hold = [from[0] - r.left - li.offsetLeft, from[1] - r.top - li.offsetTop];
      live = albums.map((a) => a.name);
      drag = name;
    }
    follow();
    // Layout places, not what is seen: the others are in the middle of their slide.
    const r = wall!.getBoundingClientRect(), all = tiles(), far = (t: HTMLElement) => Math.hypot(at[0] - r.left - t.offsetLeft - t.offsetWidth / 2, at[1] - r.top - t.offsetTop - t.offsetHeight / 2);
    const to = all.reduce((best, t, i) => (far(t) < far(all[best]) ? i : best), 0), i = live!.indexOf(name);
    if (to === i) return;
    const next = live!.filter((n) => n !== name);
    next.splice(to, 0, name);
    live = next;
    tick().then(follow);
  }
  function drop(name: string) {
    const to = live?.indexOf(name) ?? -1;
    swallow = true;
    setTimeout(() => (swallow = false)); // only the click that ends this drag
    drag = "";
    off = [0, 0];
    if (to >= 0) onmove?.(name, to);
    live = null;
  }
  function keys(e: KeyboardEvent, name: string, i: number) {
    const by = { ArrowLeft: -1, ArrowUp: -1, ArrowRight: 1, ArrowDown: 1 }[e.key];
    if (!onmove || !e.altKey || !by) return;
    e.preventDefault();
    const to = Math.max(0, Math.min(albums.length - 1, i + by)), el = e.currentTarget as HTMLElement;
    if (to !== i) { onmove(name, to); tick().then(() => el.focus()); }
  }
</script>

{#snippet tile(a: Tile, open: () => void, says: string)}
  {@const c = a.cover}
  <button class="one art-host" onclick={() => swallow || open()} aria-label={says} aria-describedby={onmove && a !== last ? hint : undefined} onpointerdown={(e) => a !== last && press(e, a.name)} onkeydown={(e) => a !== last && keys(e, a.name, albums.indexOf(a))}>
    <span class="stack" data-album={a.name}>
      {#each [...a.pics.filter((p) => p !== c).slice(0, 2), c] as p, n (p?.key ?? n)}
        <span class="pic" data-key={p?.key ?? ""} use:watch>{#if pic}{@render pic(p, a)}{:else}<Thumb fill src={p?.src ?? ""} cloud={p?.cloud} />{/if}</span>
      {/each}
    </span>
    <span class="nm">{a.name}</span>
    <span class="n">{a.says}</span>
  </button>
{/snippet}

{#if onmove}<span id={hint} hidden>Hold Alt and press an arrow to move it</span>{/if}
<ul class="wall" class:secret bind:this={wall} data-tell={secret ? undefined : tell}>
  {#each shown as a (a.name)}
    <li data-tile={a.name} class:drag={drag === a.name} style:transform={drag === a.name ? `translate(${off[0]}px, ${off[1]}px)` : null} animate:flip={{ duration: drag === a.name ? 0 : 240 }}>{@render tile(a, () => onopen(a.name), `Open album ${a.name}`)}</li>
  {/each}
  {#if last}<li>{@render tile(last, last.open, `Open ${last.name}`)}</li>{/if}
  {#if onprivate}
    <li>
      <button class="one" onclick={onprivate} aria-label="Open what is private">
        <span class="stack"><span class="pic lock"><TabIcon of="/photos/private" on /></span></span>
        <span class="nm">Private</span>
        <span class="n">Your PIN opens it</span>
      </button>
    </li>
  {/if}
  <li>
    <form onsubmit={add}>
      <span class="stack new">
        <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 5v14M5 12h14" /></svg>
        <input class="field" bind:value={typed} placeholder="Album name" aria-label="Album name" maxlength="150" />
        <button class="btn sm" disabled={!typed.trim()}>New album</button>
      </span>
    </form>
  </li>
</ul>
{#if !albums.length && !secret}<p class="empty pane bare words">{empty}</p>{/if}

<style>
  .wall { position: relative; display: grid; grid-template-columns: repeat(auto-fill, minmax(210px, 1fr)); gap: 30px 26px; margin: 0; padding: 10px 0 0; list-style: none; }
  .secret { grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); margin-bottom: 26px; } /* smaller: all that is hidden comes after them */
  .secret .new { padding: 0 10px; }
  .one { display: grid; width: 100%; padding: 0; border-radius: 20px; text-align: left; transition: transform 140ms var(--ease-out); }
  .one:active { transform: scale(0.98); }
  .one:focus-visible { outline-offset: 6px; }
  .drag { z-index: 2; pointer-events: none; }
  .drag .stack { transform: scale(1.03); }
  /* The cover lies on two more photos of its album. */
  .stack { position: relative; display: block; aspect-ratio: 5 / 4; margin-bottom: 14px; }
  .pic { position: absolute; inset: 0; border-radius: 20px; overflow: hidden; border: 3px solid var(--card); background: var(--card); box-shadow: var(--shadow); transition: transform 260ms var(--ease-out); }
  .pic:nth-last-child(2) { transform: rotate(5deg) scale(0.97); }
  .pic:nth-last-child(3) { transform: rotate(-7deg) scale(0.95); }
  .one:hover .pic:nth-last-child(2) { transform: translateX(6px) rotate(9deg) scale(0.97); }
  .one:hover .pic:nth-last-child(3) { transform: translateX(-6px) rotate(-11deg) scale(0.95); }
  .lock { display: grid; place-items: center; color: var(--fill-ink); background: linear-gradient(150deg, var(--fill), var(--fill-2)); --ic: 36px; --ic-m: 0; }
  .new { display: grid; place-content: center; justify-items: center; gap: 10px; margin: 0; border: 2px dashed var(--ink-faint); border-radius: 20px; color: var(--ink-soft); }
  .new svg { width: 28px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  .new input { width: min(170px, 100%); text-align: center; }
  .nm { padding-bottom: 2px; margin-bottom: -2px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 18px; font-weight: 700; line-height: 1.25; }
  .n { font-size: 14px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .empty { margin: 18px 0; color: var(--ink-soft); }
  @media (max-width: 720px) { .wall { grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 26px 18px; } .nm { font-size: 16px; } .new { padding: 0 8px; } .new input { padding: 3px 6px; } }
</style>
