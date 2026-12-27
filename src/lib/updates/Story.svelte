<!-- One line of the news. A press opens four more lines in its place, a second press closes them. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { url } from "$lib/media/library";
  import { up, press, lessOf } from "./updates.svelte";
  import { newIn } from "./logic";
  import { goOn, slideUp } from "./move";
  import Unfold from "$lib/ui/Unfold.svelte";
  import More from "./More.svelte";
  import type { Story } from "./types";

  let { s, over = "", side }: { s: Story; over?: string; side?: Snippet } = $props();
  let broken = $state(false); // a picture that is gone leaves no hole
  let row = $state<HTMLElement>();
  const open = $derived(!!up.open[s.id]);

  async function less() {
    const list = row!.parentElement!, at = [...list.children].indexOf(row!);
    const on = goOn(row!.firstElementChild!, () => (list.isConnected ? list.children[Math.min(at, list.children.length - 1)]?.firstElementChild : null));
    await slideUp(row!, () => { delete up.open[s.id]; lessOf(s.topic); });
    on();
  }
</script>

<li bind:this={row}>
  <button class="line" aria-expanded={open} aria-controls="more-{s.id}" onclick={() => press(s.id)}>
    <span class="text">
      {#if over}<span class="over">{over}</span>{/if}
      <span class="say">{s.line}</span>
      <span class="from">
        {#if s.isNew}<span class="new"><i></i>{newIn(s.isNew).mark}</span>{/if}
        <span>{s.source}&nbsp;<svg class="chev" viewBox="0 0 16 16" aria-hidden="true"><path d="M4 6l4 4 4-4" /></svg></span>
      </span>
    </span>
    {#if side}<span class="side">{@render side()}</span>{/if}
    {#if s.picture && !broken}<img src={url(s.picture)} alt="" draggable="false" loading="lazy" decoding="async" onerror={() => (broken = true)} />{/if}
  </button>
  <Unfold show {open} id="more-{s.id}"><More {s} onless={less} /></Unfold>
</li>

<style>
  li { position: relative; list-style: none; }
  li:not(:first-child) { border-top: 1px solid var(--card-line); }
  .line { display: flex; align-items: center; gap: 24px; width: 100%; padding: 16px 0; text-align: left; border-radius: 14px; }
  .text { flex: 1; min-width: 0; display: grid; gap: 4px; }
  .say { font-size: 20px; font-weight: 700; line-height: 1.32; letter-spacing: -0.01em; overflow-wrap: anywhere; text-wrap: pretty; max-width: 46ch; }
  .over { font-size: 13px; font-weight: 700; color: var(--updates); }
  .from { display: flex; flex-wrap: wrap; align-items: center; gap: 2px 8px; font-size: 13.5px; color: var(--ink-soft); overflow-wrap: anywhere; }
  .new { display: inline-flex; align-items: center; gap: 6px; font-weight: 700; color: var(--updates); }
  .new i { width: 7px; height: 7px; border-radius: 50%; background: var(--updates); }
  .chev { display: inline-block; vertical-align: -3px; margin-left: 3px; width: 14px; height: 14px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; transition: transform 240ms var(--ease-out); }
  [aria-expanded="true"] .chev { transform: rotate(180deg); }
  .side { flex: none; width: 230px; }
  img { flex: none; width: 138px; height: 92px; object-fit: cover; border-radius: 14px; transition: transform 200ms var(--ease-out); }
  .line:active img { transform: scale(0.97); }
  @media (hover: hover) and (pointer: fine) { .line:hover .say { color: var(--updates); } }
  @media (max-width: 720px) {
    .line { gap: 14px; padding: 13px 0; }
    .say { font-size: 17px; }
    img { width: 84px; height: 84px; align-self: flex-start; }
    .line:has(.side) { flex-wrap: wrap; row-gap: 8px; }
    .line:has(.side) .text, .side { flex: 1 0 100%; }
  }
  @media (prefers-reduced-motion: reduce) { .chev, img { transition: none; } }
</style>
