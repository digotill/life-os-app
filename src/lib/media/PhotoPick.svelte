<!-- Pick one of the Life OS photos: newest first under month headings, search by month or year, only the rows on screen are built.
     Private photos are not in the scan, so they never show. `onfile` adds the second way in, a file from the computer. -->
<script lang="ts">
  import { onBack } from "$lib/ui/back";
  import { phone } from "$lib/phone";
  import { fade, scale } from "svelte/transition";
  import { photoName } from "./names";
  import { photos, photosCached, photoPreview, albumsList, type Album, type Clip } from "./library";
  import { albumPhotos } from "./album-logic";
  import Select from "$lib/ui/Select.svelte";
  import { pickGroups, monthName } from "./pick-logic";
  import { ratios } from "./ratios.svelte";
  import Justified from "./Justified.svelte";
  import Thumb from "./Thumb.svelte";
  import { portal } from "./portal";

  let { onpick, onclose, onfile }: { onpick: (c: Clip) => void; onclose: () => void; onfile?: () => void } = $props();

  let list = $state.raw<Clip[]>([]);
  $effect(() => onBack(onclose));
  let loaded = $state(false);
  let problem = $state("");
  let query = $state("");
  let root = "";
  let albums = $state.raw<Album[]>([]);
  let album = $state(""); // "" for all photos
  const from = $derived(album ? albumPhotos(list, root, albums.find((a) => a.name === album)?.items ?? []) : list);
  const groups = $derived(pickGroups(from, query).map((g) => ({ ...g, head: 40 })));
  const rat = ratios("lifeos.photos.ratio");

  async function load() {
    try {
      albums = await albumsList().catch(() => []); // without them the picker still has every photo
      const p = (await photosCached().catch(() => null)) ?? (await photos());
      root = p.root;
      list = p.library;
    } catch (e) { problem = String(e); }
    loaded = true;
  }
  load();

  // Previews: only for tiles that are built, four at a time, the newest request first.
  const made = $state<Record<string, string>>({});
  const want = new Set<Clip>();
  let busy = 0;
  function next() {
    const c = [...want].pop();
    if (!c || busy >= 4) return;
    want.delete(c);
    busy++;
    photoPreview(c.path, c.key, false).then((p) => (made[c.key] = p.path), () => {}).finally(() => { busy--; next(); });
    next();
  }
  function preview(_: HTMLElement, c: Clip) {
    if (!c.thumb && !c.cloud && !made[c.key]) { want.add(c); next(); }
    return { destroy: () => void want.delete(c) };
  }

  // after the portal has moved the dialog: a focus set before the move is lost. On a phone the keyboard would cover the photos.
  const first = (el: HTMLElement) => queueMicrotask(() => (phone.current ? el.closest<HTMLElement>(".panel")! : el).focus());
  const back = document.activeElement as HTMLElement | null;
  $effect(() => () => { want.clear(); back?.focus(); });
  function onkey(e: KeyboardEvent) {
    if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); onclose(); }
  }
</script>

<div class="scrim" use:portal transition:fade={{ duration: 140 }} role="presentation" onkeydown={onkey} onclick={(e) => e.target === e.currentTarget && onclose()}>
  <div class="panel float" role="dialog" aria-modal="true" aria-label="Pick a photo" tabindex="-1" in:scale={{ start: 0.97, duration: 180 }}>
    <header>
      <h2>Pick a photo</h2>
      {#if albums.length}<Select class="sm" bind:value={album} label="Albums" options={[{ value: "", label: "All photos" }, ...albums.map((a) => ({ value: a.name, label: a.name }))]} />{/if}
      <input class="field" bind:value={query} placeholder="Search: March 2024" aria-label="Search by month or year" use:first />
      {#if onfile}<button class="btn" onclick={onfile}>From a file</button>{/if}
      <button class="btn" onclick={onclose}>Close</button>
    </header>
    <div class="body scrolls">
      {#if problem}<p class="note" role="alert">{problem}</p>
      {:else if !loaded}<p class="note">Looking for your photos.</p>
      {:else if !groups.length}<p class="note">{query ? "No photos from then." : album ? "No photos in this album." : "No photos yet."}</p>{/if}
      <Justified {groups} ratios={rat} def={1} target={130} even={1} id={(c: Clip) => c.path} rkey={(c: Clip) => c.key}>
        {#snippet label(g)}<h3>{monthName(g.key)}</h3>{/snippet}
        {#snippet tile(c: Clip, _n: number, x: number, w: number, h: number)}
          <button class="ph" style:left="{x}px" style:width="{w}px" style:height="{h}px" use:preview={c} aria-label={photoName(c)} onclick={() => onpick(c)}>
            <Thumb src={made[c.key] || c.thumb} cloud={c.cloud} fill />
          </button>
        {/snippet}
      </Justified>
    </div>
  </div>
</div>

<style>
  .scrim { position: fixed; inset: 0; z-index: 60; display: grid; place-items: center; }
  .panel { width: min(980px, calc(100vw - 64px)); height: min(760px, calc(100vh - 64px)); display: grid; grid-template: auto minmax(0, 1fr) / minmax(0, 1fr); gap: 12px; padding: 18px 20px 14px; --edge: 20px; border-radius: 22px; outline: none; }
  header { display: flex; align-items: center; gap: 10px; }
  h2 { margin: 0; font-size: 17px; font-weight: 600; }
  input { flex: 1; }
  .body { overflow-y: auto; margin-left: -4px; padding: 2px 0 2px 4px; }
  h3 { margin: 0 0 8px; font-size: 14.5px; font-weight: 700; }
  .note { margin: 8px 0; color: var(--ink-faint); }
  .ph { position: absolute; top: 0; padding: 0; overflow: hidden; border-radius: 10px; transition: transform 140ms var(--ease-out); }
  .ph:active { transform: scale(0.97); }
  /* Phone: the whole screen, the title and the buttons on the first row, what to look for under them. */
  @media (max-width: 720px) {
    .panel { width: 100vw; height: 100dvh; border-radius: 0; padding: calc(10px + env(safe-area-inset-top)) 14px calc(10px + env(safe-area-inset-bottom)); --edge: 14px; }
    header { flex-wrap: wrap; }
    h2 { flex: 1 1 100px; font-size: 15px; white-space: nowrap; }
    h2, .btn { order: -1; }
    .btn { padding: 0 12px; }
    input { flex: 1 1 160px; min-height: 44px; }
    .body { margin-left: 0; padding: 2px 0; }
  }
</style>
