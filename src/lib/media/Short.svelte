<!-- One of the two even columns of a media page: the first few of a list, on rows of one height, and "Show all" for the rest.
     The box is as tall with nothing in it as when it is full, so Watch, Read and Games keep the same places. -->
<script lang="ts" generics="T">
  import type { Snippet } from "svelte";
  import Cover from "./Cover.svelte";

  let { title, it, n = 0, tell, rows, id, say, max, empty, onall, onopen, before, acts, start, foot }: {
    title: string; /** the word in the other letter */ it: string; /** how many there are in all */ n?: number; tell: string; /** none while the list is read */ rows: T[] | undefined; id: (x: T) => string;
    /** what a row shows */ say: (x: T) => { title: string; note: string; kind: string; /** its kind, for a title that must not ask for a picture */ like?: string; steam?: string; label?: string; /** what stands beside it needs the room: on the phone only the note stays */ slim?: boolean }; max: number; empty: string; onall: () => void; onopen: (x: T) => void;
    before?: Snippet<[T]>; acts?: Snippet<[T]>; /** a button under the words of an empty list */ start?: Snippet; /** one more row under the list */ foot?: Snippet;
  } = $props();
</script>

<section class="col card" data-tell={tell} aria-label="{title} {it}">
  <header>
    <h2 class="media-h">{title} {it}{#if n}<span class="n">{n}</span>{/if}</h2>
    <button class="btn sm" aria-label="Show all of {title.toLowerCase()} {it}" onclick={onall}>Show all</button>
  </header>
  <ul style:--rows={max} aria-busy={!rows}>
    {#each rows ?? [] as x (id(x))}
      {@const s = say(x)}
      <li class:slim={s.slim}>
        {@render before?.(x)}
        <button class="who" aria-label={s.label ?? `Open ${s.title}`} onclick={() => onopen(x)}>
          <Cover title={s.title} kind={s.kind} like={s.like ?? s.kind} steam={s.steam} w={38} />
          <span class="text"><b>{s.title}</b><small>{s.note}</small></span>
        </button>
        {@render acts?.(x)}
      </li>
    {:else}
      {#if rows}<li class="none">{empty}{@render start?.()}</li>{:else}{#each { length: max } as _}<li data-skel aria-hidden="true"><i class="pic"></i><span class="text"><i></i><i class="less"></i></span></li>{/each}{/if}
    {/each}
  </ul>
  {@render foot?.()}
</section>

<style>
  .col { min-width: 0; height: 100%; padding: 18px 20px 20px; }
  header { display: flex; align-items: center; gap: 12px; min-height: 34px; margin-bottom: 8px; }
  h2 { flex: 1; min-width: 0; }
  .n { margin-left: 8px; font-size: 15px; font-weight: 400; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  ul { height: calc(var(--rows) * 72px); margin: 0; padding: 0; list-style: none; overflow: hidden; }
  li { display: flex; align-items: center; gap: 10px; height: 72px; border-bottom: 1px solid var(--card-line); }
  li.none { flex-direction: column; align-items: flex-start; height: auto; padding: 14px 0; border: 0; color: var(--ink-soft); }
  .who { flex: 1; min-width: 0; display: flex; align-items: center; gap: 14px; height: 100%; padding: 0; text-align: left; border-radius: 12px; }
  .who:focus-visible { outline-offset: -2px; }
  .text { flex: 1; min-width: 0; display: grid; gap: 1px; }
  b, small { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  b { font-size: 16px; font-weight: 600; }
  small { font-size: 13.5px; color: var(--ink-soft); }
  li > i, .text i { display: block; border-radius: 7px; background: var(--hover); }
  .pic { flex: none; width: 38px; height: 57px; }
  .text i { width: 46%; height: 15px; }
  .text .less { width: 30%; height: 12px; margin-top: 5px; }
  @media (max-width: 720px) { .col { padding: 14px 14px 16px; } .slim :is(b, :global(.cover)) { display: none; } .slim small { font-size: 15px; color: var(--ink); } }
</style>
