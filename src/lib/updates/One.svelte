<!-- The one thing of today: the only filled card of the page, one sentence in big letters. A press opens four more lines inside it. -->
<script lang="ts">
  import { url } from "$lib/media/library";
  import { up, press, lessOf } from "./updates.svelte";
  import { newIn, opens, sizeOf } from "./logic";
  import { goOn, slideUp } from "./move";
  import Bars from "./Bars.svelte";
  import Unfold from "$lib/ui/Unfold.svelte";
  import More from "./More.svelte";
  import type { Story } from "./types";

  let { s, old = false }: { s?: Story; old?: boolean } = $props(); // no story: it is still being made
  let broken = $state(false);
  let card = $state<HTMLElement>();
  const open = $derived(!!s && !!up.open[s.id]);
  const over = $derived(old ? "The one thing of that day" : "The one thing today");

  async function less() {
    if (!s) return;
    const { id, topic } = s, part = card!.closest<HTMLElement>("[data-part]") ?? card!;
    const on = goOn(card!.querySelector(".press")!, () => (part.isConnected ? part.querySelector("button.press") : null));
    await slideUp(part, () => { delete up.open[id]; lessOf(topic); });
    on();
  }
</script>

{#snippet face(s: Story)}
  <span class="text">
    <span class="over">{over}</span>
    <span class="say {sizeOf(s.line)}">{s.line}</span>
    <span class="from">{#if s.isNew}<b>{newIn(s.isNew).mark}</b>{/if}<span>{s.source}{#if opens(s)}&nbsp;<svg class="chev" viewBox="0 0 16 16" aria-hidden="true"><path d="M4 6l4 4 4-4" /></svg>{/if}</span></span>
  </span>
  {#if s.picture && !broken}<img src={url(s.picture)} alt="" draggable="false" decoding="async" onerror={() => (broken = true)} />{/if}
{/snippet}

<section class="one pane selfglass dyed" class:pic={s?.picture && !broken} data-box bind:this={card} aria-label={over} aria-busy={!s}>
  {#if s && opens(s)}
    <button class="press" aria-expanded={open} aria-controls="more-{s.id}" onclick={() => press(s.id)}>{@render face(s)}</button>
    <div class="in"><Unfold show {open} id="more-{s.id}"><More {s} onless={less} /></Unfold></div>
  {:else if s}<div class="press">{@render face(s)}</div>
  {:else}
    <div class="press"><span class="text"><span class="over">{over}</span><Bars id="up.one" lines={2} h={104} /></span></div>
  {/if}
</section>

<style>
  .one { --dye: var(--updates-fill); --focus: var(--updates-ink); --more-ink: var(--updates-ink); --more-mark: var(--updates-ink); border-radius: 26px; background: var(--updates-fill); color: var(--updates-ink); overflow: hidden; }
  .press { display: flex; align-items: center; gap: 36px; width: 100%; padding: 30px 34px 28px; text-align: left; border-radius: 26px; outline-offset: -6px !important; }
  .text { flex: 1; min-width: 0; display: grid; gap: 12px; align-content: center; }
  .over { font-size: 14px; font-weight: 700; color: color-mix(in oklab, var(--updates-ink) 84%, var(--updates-fill)); }
  .say { font-family: var(--serif); font-size-adjust: none; font-size: 48px; line-height: 1.08; letter-spacing: -0.012em; overflow-wrap: anywhere; text-wrap: balance; }
  .say.l { font-size: 38px; line-height: 1.12; }
  .say.m { font-size: 28px; line-height: 1.2; text-wrap: pretty; }
  .from { display: flex; flex-wrap: wrap; align-items: center; gap: 2px 10px; font-size: 14px; color: color-mix(in oklab, var(--updates-ink) 84%, var(--updates-fill)); overflow-wrap: anywhere; }
  .from b { color: var(--updates-ink); }
  .chev { display: inline-block; vertical-align: -3px; margin-left: 3px; width: 15px; height: 15px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; transition: transform 240ms var(--ease-out); }
  [aria-expanded="true"] .chev { transform: rotate(180deg); }
  img { flex: none; width: 30%; max-width: 340px; aspect-ratio: 4 / 3; object-fit: cover; border-radius: 18px; }
  .in { padding: 0 34px; }
  .in :global(.btn) { background: color-mix(in oklab, var(--updates-ink) 14%, var(--updates-fill)); border-color: transparent; color: var(--updates-ink); box-shadow: none; }
  @media (hover: hover) and (pointer: fine) { .in :global(.btn:hover) { background: color-mix(in oklab, var(--updates-ink) 24%, var(--updates-fill)); } }
  @container updates (max-width: 860px) { .say { font-size: 38px; } .say.l { font-size: 32px; } .say.m { font-size: 25px; } }
  @media (max-width: 720px) {
    .one, .press { border-radius: 22px; }
    .press { flex-direction: column-reverse; align-items: stretch; gap: 16px; padding: 18px 18px 16px; }
    .text { gap: 8px; }
    .say { font-size: 31px; }
    .say.l { font-size: 26px; }
    .say.m { font-size: 21px; }
    img { width: 100%; max-width: none; aspect-ratio: 2 / 1; border-radius: 14px; }
    .in { padding: 0 18px; }
  }
  @media (prefers-reduced-motion: reduce) { .chev { transition: none; } }
</style>
