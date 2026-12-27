<!-- Watch, the YouTube part: what is new from his channels, then a tile for each channel and playlist. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { onPhone } from "$lib/phone";
  import Switch from "$lib/settings/Switch.svelte";
  import { chan, heldChannels } from "./chan.svelte";
  import { ago, checkedAt, fresh, playable, standing, tileNote, tilesOf, watchedOf, type New, type Source, type Vid } from "./channels-logic";
  import { bytes } from "./lib-logic";
  import { lengths, prog } from "./progress.svelte";
  import { url } from "./library";
  import Shelf from "./Shelf.svelte";
  import TubePic from "./TubePic.svelte";
  import Tile from "./Tile.svelte";

  let { onopen, onplay }: { onopen: (id: string) => void; onplay: (title: string, items: ReturnType<typeof playable>[], art: string) => void } = $props();
  onMount(() => {
    const again = () => { chan.load(); };
    addEventListener("focus", again);
    const stop = chan.watch();
    return () => { removeEventListener("focus", again); stop(); };
  });
  const wait = heldChannels();
  const view = $derived(chan.view);
  const tiles = $derived(view && tilesOf(view));
  const news = $derived(view && fresh(view, prog.map));
  const art = (v: Vid | undefined) => (v?.art ? url(v.art) : "");
  /** How far he is, as a share of the length. */
  const share = (v: Vid) => { const p = prog.map[v.rel], long = v.secs || lengths.get(v.rel) || 0; return p && !p.done && p.pos >= 5 && long ? p.pos / long : -1; };
  const face = (s: Source) => s.videos.find((v) => v.art) ?? s.videos[0];
</script>

{#snippet one(v: New)}
  {@const said = standing(v, prog.map, { ...chan.now, eta: "" })}
  <Tile title={v.title} label="{v.state === "here" ? "Play" : "Open"} {v.title}, {v.from}" note={[said || ago(v.at), v.from].filter(Boolean).join(" · ")} still={v.state !== "here"} onopen={() => (v.state === "here" ? onplay(v.title, [playable(v, v.from)], v.art) : onopen(v.of))}>
    {#snippet pic()}<TubePic src={art(v)} title={v.title} secs={v.secs} at={share(v)} />{/snippet}
    {#snippet acts()}
      {#if v.state === "gone" && !onPhone()}<button class="btn sm" aria-label="Download {v.title}" onclick={() => chan.get(v.id)}>Download</button>{/if}
      <button class="btn sm" aria-label="Mark {v.title} as watched" onclick={() => chan.mark(v)}>Mark watched</button>
    {/snippet}
  </Tile>
{/snippet}
{#snippet source(s: Source)}
  {@const n = watchedOf(s, prog.map)}
  {@const note = tileNote(s, prog.map, !!view?.here)}
  <Tile title={s.name} label="{s.name}, {s.kind === "others" ? "" : `${s.kind}, `}{note}" {note} bad={!!s.why} still done={s.kind === "playlist" && n > 0 && n === s.videos.length ? "Watched" : ""} onopen={() => onopen(s.id)}>
    {#snippet pic()}<TubePic src={art(face(s))} title={s.name} grow="tube:{s.id}" at={s.kind === "playlist" && n > 0 && n < s.videos.length ? n / s.videos.length : -1} />{/snippet}
  </Tile>
{/snippet}

{#if news?.length}<Shelf title="New from your channels" tell="New videos from your channels; press one to play it." items={news} id={(v) => v.id} tile={one} row wide d={160} />{/if}
<div class="tubes">
  <Shelf title="Channels and playlists" tell={tiles?.length ? "Your YouTube channels and playlists; press one for its videos." : "Your YouTube channels and playlists will stand here."} items={tiles} id={(s) => s.id} tile={source} row wide {wait} d={170} empty={onPhone() ? "No channels yet. Add them on the laptop." : "No channels yet. Press Add, then Channel or playlist."}>
  </Shelf>
  {#if chan.problem}<p class="problem" role="alert">{chan.problem}</p>{/if}
  {#if view && tiles?.length && !onPhone()}
    <div class="state">
      <span class="sw"><Switch on={view.here} label="Download new videos here" onchange={(on) => chan.here(on)} /><span>Download new videos here</span></span>
      <span class="facts">{checkedAt(view.checked)}{view.used ? ` · ${bytes(view.used)} of 50 GB` : ""}</span>
      <button class="btn sm" onclick={() => chan.check()}>Check now</button>
      {#if chan.now.note || view.note}<p role="status">{chan.now.note || view.note}</p>{/if}
    </div>
  {/if}
</div>

<style>
  .tubes { margin-bottom: 34px; }
  .tubes > :global(.shelf) { margin-bottom: 0; }
  .state { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 16px; margin-top: 12px; font-size: 13px; color: var(--ink-soft); }
  .sw { display: flex; align-items: center; gap: 10px; color: var(--ink); }
  .facts { font-variant-numeric: tabular-nums; }
  .state p { flex: 1 1 100%; margin: 0; }
  .problem { margin: 10px 0 0; color: var(--accent); font-size: 13px; }
</style>
