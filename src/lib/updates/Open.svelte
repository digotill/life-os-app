<!-- A story that was opened: what happened in a few lines, where it comes from, and the way to the next one. -->
<script lang="ts">
  import { goto } from "$app/navigation";
  import { fileName } from "$lib/mind/jarvis-logic";
  import { credit, fit, newIn, spare, type Pick } from "./logic";
  import { up, keep, openLink } from "./updates.svelte";
  import Bars from "./Bars.svelte";
  import Look from "./Look.svelte";
  import { url } from "$lib/media/library";

  let { p, name, place, next, onstep, onclose, onless }: { p: Pick; /** the topic */ name: string; /** "2 of 7" */ place: string; /** what the button Next says; "" is the end */ next: string; onstep: (by: number) => void; onclose: () => void; onless?: () => void } = $props();
  const s = $derived(p.s), lines = $derived(up.more[s.id]), note = $derived(up.kept[s.id]);
  let lost = $state(""); // a picture whose file is gone
  const card = $derived("kind" in s ? fit(s)?.text : "");
</script>

{#snippet pic()}<img src={s.picture && lost !== s.picture ? url(s.picture) : spare(s.id)} alt="" draggable="false" onerror={() => (lost = s.picture ?? "")} />{/snippet}
<Look label={s.line} at={s.id} {pic} {foot} {onclose} {onstep}>
<p class="by">{name}{#if p.by !== name}<span>{p.by}</span>{/if}{#if place}<span>{place}</span>{/if}</p>
<h2>{s.line}</h2>
{#if s.isNew}{@const n = newIn(s.isNew)}<p><b>{n.mark}:</b> {n.text}</p>{/if}
{#if !lines}<Bars lines={4} h={120} />{:else}{#each lines.slice(0, 4) as l, i (i)}<p>{l}</p>{:else}<p>The source has the whole story.</p>{/each}{/if}
{#if card}<p>{card}.</p>{/if}
{#if s.photo && lost !== s.picture}<button class="credit" onclick={() => openLink(s.photo!.url)}>{credit(s.photo)}</button>{/if}
</Look>
{#snippet foot()}
  {#if s.url}<button class="btn" onclick={() => openLink(s.url)}>Read it at {s.source || "the source"}</button>{/if}
  <button class="btn note" aria-disabled={note === "" || undefined} onclick={() => (note ? goto(`/notes?note=${encodeURIComponent(fileName(note))}`) : keep(s.id))}>{note ? "Open the note" : "Keep in Notes"}</button>
  {#if s.topic && onless}<button class="btn" onclick={onless}>Less of this</button>{/if}
  <button class="btn pri next" onclick={() => onstep(1)}>{next || "That is all"}</button>
{/snippet}

<style>
  .by { margin: 0 44px 2px 0; font-size: 15px; font-weight: 700; color: var(--accent); }
  .by span { margin-left: 12px; font-weight: 500; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  p { margin: 0 0 8px; max-width: 72ch; font-size: 17px; line-height: 1.45; overflow-wrap: anywhere; }
  img { display: block; width: 100%; height: 100%; object-fit: cover; object-position: 50% 30%; }
  .btn { max-width: 100%; min-height: 44px; white-space: normal; overflow-wrap: anywhere; }
  .credit { display: block; margin: 14px 0 0; padding: 0; font-size: 13.5px; line-height: 1.4; text-align: left; color: var(--ink-soft); overflow-wrap: anywhere; }
  .note { min-width: 134px; justify-content: center; } /* its other words take no other room */
  .next { margin-left: auto; min-width: 120px; }
  @media (hover: hover) and (pointer: fine) { .credit:hover { color: var(--ink); text-decoration: underline; } }
  @media (max-width: 720px) { .credit { min-height: 44px; margin-top: 4px; } }
</style>
