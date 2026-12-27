<!-- The one picture picker: what the open sources of covers/find.rs have for a title, and what the sources of free words have for the field, a poster or a wide picture. A click takes one: the picker closes and the cover shows it at once,
     the download goes on behind (covers.svelte.ts). Ctrl+V takes a pasted picture or link. -->
<script lang="ts">
  import { onBack } from "$lib/ui/back";
  import { phone } from "$lib/phone";
  import { fade, scale } from "svelte/transition";
  import { portal } from "./portal";
  import { dialog } from "./dialog";
  import Glide from "$lib/ui/Glide.svelte";
  import { clean, inOrder, lies, misfit, placeIn, query } from "./cover-logic";
  import { picker, coverSearch, coverWeb, WEB, coverThumb, coverSave, coverPaste, coverRemove, has, posterOf, wideOf, type Hit } from "./covers.svelte";
  import { breakUp } from "./signs";
  import { Sure } from "$lib/sure.svelte";

  type Shown = Hit & { id: number; thumb: string };
  const open = $derived(picker.open);
  let wide = $state(false);
  let words = $state("");
  let hits = $state<Shown[]>([]);
  let busy = $state(false);
  let problem = $state("");
  let note = $state(""); // why there are not more, with the way to Settings
  let input = $state<HTMLInputElement>();
  const sure = new Sure();
  const typed = $derived(!!open && words.trim() !== query(open.name, open.kind, wide)); // words of the user's own
  let asked = 0; // only the newest search may fill the grid

  // A new title opens with its shape and searches at once.
  let last = "";
  $effect(() => {
    const o = picker.open;
    if (!o) { last = ""; return; }
    const key = `${o.title}|${o.wide}`;
    if (key === last) return;
    last = key; wide = o.wide; problem = note = "";
    words = query(o.name, o.kind, wide);
    // The window comes in first, with its empty places: what the sources say would be laid out in the middle of that.
    const n = ++asked;
    busy = true; hits = [];
    setTimeout(() => { if (n === asked && picker.open) search(); }, 220);
    if (!phone.current) queueMicrotask(() => input?.focus()); // on a phone the keyboard would cover the pictures
  });

  // Each source fills in as it comes, in the order of `inOrder`, and none waits for another. The previews fill in from the top.
  let ids = 0;
  const gone = new Set<string>(); // the pictures of this search that did not come
  function search(e?: SubmitEvent) {
    e?.preventDefault();
    if (!open || !words.trim()) return;
    const n = ++asked, own = typed || !open.kind, kind = open.kind, title = kind === "place" ? placeIn(open.name) || open.name : clean(open.name);
    const parts: Hit[][] = [[], ...WEB.map(() => [])], line: (Shown & { again: boolean })[] = [];
    let left = parts.length, running = 0, why = "", some = false;
    busy = true; problem = note = ""; hits = []; gone.clear();
    // Eight at a time. One that fails leaves at once, so no empty tile stands there. It is asked once more, and then stands at the end.
    const thumb = async ({ again, ...h }: (typeof line)[number]) => {
      const thumb = await coverThumb(h.small).catch(() => "");
      if (n !== asked) return;
      if (!thumb) { drop(h.full); if (!again) line.push({ ...h, again: true }); }
      else if (again) { gone.delete(h.full); hits.push({ ...h, thumb }); }
      else hits[hits.findIndex((x) => x.full === h.full)].thumb = thumb;
    };
    const fill = () => {
      if (n !== asked) return;
      while (running < 8 && line.length) { running++; thumb(line.shift()!).finally(() => { running--; fill(); }); }
      if (left || running || hits.length) return;
      problem = some ? "The pictures did not come. Look at your internet, then press Search again." : why || "No picture found. Try fewer words. Or copy a picture or a link to one, and paste it here with Ctrl+V.";
    };
    const lay = (i: number, got: Hit[], failed = "") => {
      if (n !== asked) return;
      left--; parts[i] = got; why ||= failed; some ||= got.length > 0;
      const old = new Map(hits.map((h) => [h.full, h]));
      hits = inOrder(parts[0], parts.slice(1).flat(), wide, own).filter((h) => !gone.has(h.full)).map((h) => old.get(h.full) ?? { ...h, id: ++ids, thumb: "" });
      for (const h of hits) if (!old.has(h.full)) line.push({ ...h, again: false });
      busy = left > 0 && !hits.length;
      fill();
    };
    coverSearch(title, kind, wide).then((f) => lay(0, f.hits), (err) => lay(0, [], String(err)));
    WEB.forEach((w, i) => coverWeb(w, own || w === "brave" ? words : title, own ? "" : kind, wide).then((l) => lay(i + 1, l), (err) => { if (n === asked && w === "brave") note = String(err); lay(i + 1, [], w === "brave" ? "" : String(err)); }));
  }
  const drop = (full: string) => { gone.add(full); const i = hits.findIndex((h) => h.full === full); if (i >= 0) hits.splice(i, 1); };
  function setShape(w: boolean) {
    if (!open || w === wide) return;
    const own = typed;
    wide = w;
    if (!own) words = query(open.name, open.kind, wide);
    search();
  }
  function choose(h: Shown) {
    if (!open) return;
    coverSave(open.title, wide, h.full, h.small, h.thumb);
    close();
  }
  async function remove() {
    if (!open) return;
    breakUp([{ key: `cover ${open.title}`, el: document.querySelector<HTMLElement>(".panel img.now") }]);
    try { await coverRemove(open.title, wide); } catch (err) { problem = String(err); }
  }
  function close() { picker.open = null; asked++; } // its pictures stay in it while it fades; the next title empties it
  $effect(() => (picker.open ? onBack(close) : undefined));

  // Ctrl+V: a copied picture, or a link to one, is saved for this title. Plain words still paste into the search box.
  function paste(e: ClipboardEvent) {
    if (!open) return;
    const file = [...(e.clipboardData?.files ?? [])].find((f) => f.type.startsWith("image/"));
    const link = e.clipboardData?.getData("text/plain").trim() ?? "";
    if (!file && !/^https?:\/\/\S+$/i.test(link)) return;
    e.preventDefault();
    if (file) coverPaste(open.title, wide, file); else coverSave(open.title, wide, link);
    close();
  }
  function key(e: KeyboardEvent) { if (open && e.key === "Escape") { e.preventDefault(); e.stopPropagation(); close(); } }
  const now = $derived(open ? (wide ? wideOf(open.title) : has(open.title, false) ? posterOf(open.title) : "") : "");
</script>

<svelte:window onpaste={paste} onkeydowncapture={key} />

{#if open}
  <div class="scrim" use:portal transition:fade={{ duration: 140 }} role="presentation" onclick={(e) => e.target === e.currentTarget && close()}>
    <div class="panel float" use:dialog role="dialog" aria-modal="true" aria-label="Picture for {open.name}" in:scale={{ start: 0.97, duration: 180 }}>
      <header>
        {#if now}<img class="now" class:wide src={now} alt="" />{/if}
        <div class="who">
          <div class="eyebrow">Picture</div>
          <h2>{open.name}</h2>
        </div>
        <button class="x" aria-label="Close" onclick={close}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8" /></svg></button>
      </header>

      <div class="bar">
        {#if !lies(open.kind)}<div class="seg" role="radiogroup" aria-label="Shape">
          <Glide />
          <button role="radio" aria-checked={!wide} class:on={!wide} onclick={() => setShape(false)}><span class="sh tall" aria-hidden="true"></span>Poster</button>
          <button role="radio" aria-checked={wide} class:on={wide} onclick={() => setShape(true)}><span class="sh" aria-hidden="true"></span>Wide</button>
        </div>{/if}
        <form class="find" onsubmit={search}>
          <svg viewBox="0 0 16 16" aria-hidden="true"><circle cx="7" cy="7" r="4.5" /><path d="M10.5 10.5L14 14" /></svg>
          <input bind:this={input} bind:value={words} aria-label="Search pictures" placeholder="What to look for" />
          <button class="btn pri sm" disabled={busy || !words.trim()}>Search</button>
        </form>
      </div>

      {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
      {#if note}<p class="note">{note} <a href="/settings#s-watch" onclick={close}>Open Settings</a></p>{/if}

      <div class="scroll scrolls" aria-busy={busy}>
        <div class="grid" class:wide>
          {#if busy}
            {#each { length: 18 } as _}<span class="tile skel"></span>{/each}
          {:else}
            {#each hits as h, i (h.id)}
              <button class="tile" class:skel={!h.thumb} disabled={!h.thumb} aria-label="Use picture {i + 1}{h.site ? ` from ${h.site}` : ""}" onclick={() => choose(h)}>
                {#if h.thumb}<img src={h.thumb} class:whole={!!h.w && misfit(h.w, h.h, wide) > 0.3} class:paper={h.thumb.startsWith("data:image/png")} alt="" draggable="false" decoding="async" onerror={() => drop(h.full)} in:fade={{ duration: 160 }} /><span class="info"><span>{h.site || "web"}</span>{#if h.w}<span>{h.w}×{h.h}</span>{/if}</span>{/if}
              </button>
            {/each}
          {/if}
        </div>
      </div>

      <footer>
        <span>Paste a picture or a link with Ctrl+V to use your own. Right-click any cover to change it.</span>
        {#if has(open.title, wide)}
          <button class="btn sm" onclick={() => sure.hit("rm", remove)}>{sure.key === "rm" ? "Sure?" : lies(open.kind) ? "Remove picture" : wide ? "Remove wide picture" : "Remove poster"}</button>
        {/if}
      </footer>
    </div>
  </div>
{/if}

<style>
  .scrim { position: fixed; inset: 0; z-index: 60; display: grid; place-items: center; }
  .panel { width: min(980px, calc(100vw - 64px)); height: min(760px, calc(100vh - 64px)); display: flex; flex-direction: column; gap: 12px; padding: 18px 20px 14px; --edge: 20px; border-radius: 22px; }
  header { display: flex; align-items: center; gap: 14px; min-width: 0; }
  .now { flex: none; width: 42px; height: 60px; object-fit: cover; border-radius: 7px; box-shadow: 0 6px 14px -8px color-mix(in srgb, var(--shade) 50%, transparent); }
  .now.wide { width: 96px; height: 54px; }
  .who { min-width: 0; flex: 1; }
  h2 { margin: 2px 0 0; font-family: var(--serif); font-style: italic; font-weight: 400; font-size: 30px; line-height: 1.1; color: var(--accent); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .x { flex: none; display: grid; place-items: center; width: 34px; height: 34px; border-radius: 50%; color: var(--ink-soft); transition: background-color 120ms var(--ease-out); }
  .x:hover { background: var(--hover); color: var(--ink); }
  .x svg { width: 14px; height: 14px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  .bar { display: flex; flex-wrap: wrap; align-items: center; gap: 10px; }
  .seg { display: flex; gap: 4px; padding: 4px; border-radius: 22px; background: var(--hover); }
  .seg button { display: flex; align-items: center; gap: 7px; min-height: 24px; padding: 4px 14px; border-radius: 999px; font-size: 14px; font-weight: 600; color: var(--ink-soft); transition: color 150ms var(--ease-out); }
  .seg .on { color: var(--ink); }
  .sh { width: 16px; height: 9px; border-radius: 2px; border: 1.5px solid currentColor; }
  .sh.tall { width: 9px; height: 13px; }
  .find { flex: 1; min-width: 260px; display: flex; align-items: center; gap: 8px; padding: 4px 4px 4px 12px; border-radius: 22px; background: var(--hover); }
  .find svg { flex: none; width: 15px; height: 15px; fill: none; stroke: var(--ink-faint); stroke-width: 1.6; stroke-linecap: round; }
  .find input { flex: 1; min-width: 0; border: 0; background: none; box-shadow: none; padding: 4px 0; font-size: 14px; }
  .note { margin: 0; font-size: 13px; color: var(--ink-soft); }
  .note a { color: var(--ink); text-decoration: underline; text-underline-offset: 3px; }
  /* The grid lies free inside the scroller: a grid that is the scroller itself squeezes its rows into its own height. */
  .scroll { flex: 1; min-height: 0; overflow-y: auto; margin-left: -6px; padding: 4px 0 10px 6px; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(132px, 1fr)); gap: 16px 14px; }
  .grid.wide { grid-template-columns: repeat(auto-fill, minmax(212px, 1fr)); }
  .tile { position: relative; display: block; width: 100%; padding: 0; border-radius: 10px; overflow: hidden; background: var(--hover); transition: transform 160ms var(--ease-out), box-shadow 160ms var(--ease-out); }
  .tile::before { content: ""; display: block; padding-top: 150%; } /* the shape holds the row open, whatever height the grid is given */
  .wide .tile::before { padding-top: 56.25%; }
  .tile img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; pointer-events: none; }
  .tile .whole { object-fit: contain; } /* another shape: it is seen whole before it is taken */
  .tile .paper { background: #fff; } /* what is see-through is kept on white */
  .tile:not(:disabled):hover { transform: translateY(-3px); box-shadow: 0 0 0 2px var(--accent), 0 14px 26px -14px color-mix(in srgb, var(--shade) 60%, transparent); }
  .tile:not(:disabled):active { transform: scale(0.98); }
  .info { position: absolute; inset: auto 0 0 0; display: flex; justify-content: space-between; gap: 6px; padding: 16px 8px 6px; font-size: 11px; color: #fff; background: linear-gradient(transparent, rgb(0 0 0 / 0.7)); opacity: 0; transition: opacity 120ms var(--ease-out); font-variant-numeric: tabular-nums; }
  .info span:first-child { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .tile:hover .info, .tile:focus-visible .info { opacity: 1; }
  footer { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding-top: 4px; font-size: 13px; color: var(--ink-soft); border-top: 1px solid var(--line, var(--hover)); }
  footer span { padding-top: 8px; }
  footer .btn { margin-top: 8px; }
  /* Phone: the whole screen, the search on its own row, no words about keys and a right click. */
  @media (max-width: 720px) {
    .panel { width: 100vw; height: 100dvh; border-radius: 0; padding: calc(10px + env(safe-area-inset-top)) 14px calc(10px + env(safe-area-inset-bottom)); --edge: 14px; }
    h2 { font-size: 24px; }
    .x { width: 44px; height: 44px; margin-right: -10px; }
    .seg { flex: 1; }
    .seg button { flex: 1; justify-content: center; min-height: 44px; }
    .find { flex: 1 1 100%; min-width: 0; }
    .grid { grid-template-columns: repeat(auto-fill, minmax(104px, 1fr)); gap: 10px; }
    .grid.wide { grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); }
    .note a { display: inline-block; padding: 12px 0; margin: -12px 0; }
    footer { justify-content: center; }
    footer span, footer:not(:has(.btn)) { display: none; }
  }
</style>
