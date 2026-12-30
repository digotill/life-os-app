<!-- The large picture of a game, with the words on a pane of glass in its corner. It leads Discover, and the page of one game. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { fade } from "svelte/transition";
  import Pic from "./Pic.svelte";
  import Price from "./Price.svelte";
  import type { Game } from "./api";

  let { g, top, words, onback, onopen, beside }: { g: Game | undefined; /** the small line over the name */ top: string; /** under the name */ words?: Snippet; onback?: () => void; /** a press on the picture */ onopen?: () => void; /** at the lower right */ beside?: Snippet } = $props();
</script>

<section class="front rise" aria-label={g?.name ?? "Discover"} aria-busy={!g}>
  {#if g}
    {#key g.id}<div class="pic" in:fade={{ duration: 420 }} out:fade={{ duration: 420, delay: 200 }}><Pic {g} what={g.pics?.hero ? "hero" : "wide"} now /></div>{/key}
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions (the button beside the name does the same) -->
    {#if onopen}<div class="press" onclick={onopen}></div>{/if}
    <div class="who onpic">
      <p class="top"><span>{top}</span><Price {g} /></p>
      <h2 class:long={g.name.length > 14} class:longer={g.name.length > 30}>{g.name}</h2>
      {@render words?.()}
    </div>
    {@render beside?.()}
  {:else}<div class="pic skel"></div>{/if}
  {#if onback}<button class="btn back onpic" onclick={onback}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M10 3.5L5.5 8l4.5 4.5" /></svg>Back</button>{/if}
</section>

<style>
  .front { container-type: inline-size; position: relative; height: clamp(430px, 58vh, 660px); margin-bottom: 30px; border-radius: 26px; overflow: hidden; isolation: isolate; box-shadow: var(--shadow); overflow-anchor: none; }
  .pic, .press { position: absolute; inset: 0; }
  .pic { z-index: -1; }
  .pic :global(img) { object-position: 50% 30%; }
  .press { cursor: pointer; }
  .who { position: absolute; left: 20px; bottom: 20px; width: min(560px, 100% - 40px); padding: 18px 24px 22px; border-radius: 22px; color: var(--ink); text-shadow: none; box-shadow: var(--shadow), var(--glass-shine); }
  /* A white picture must not come through under pale words. */
  :global([data-scheme="dark"]) .front :is(.who, .back) { --pane: 78%; }
  .top { display: flex; flex-wrap: wrap; justify-content: space-between; gap: 2px 14px; margin: 0; font-size: 17px; font-weight: 700; color: var(--gold); }
  h2 { margin: 2px 0 6px; font-family: var(--serif); font-style: italic; font-weight: 400; font-size-adjust: none; font-size: 62px; line-height: 1.08; letter-spacing: -0.01em; text-wrap: balance; overflow-wrap: anywhere; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; padding-right: 0.08em; }
  h2.long { font-size: 46px; }
  h2.longer { font-size: 34px; }
  .back { position: absolute; top: 18px; left: 20px; min-height: 40px; color: var(--ink); }
  @container (max-width: 560px) { h2 { font-size: 46px; } h2.long { font-size: 34px; } h2.longer { font-size: 27px; } }
  @media (max-width: 720px) {
    .front { height: 480px; margin-bottom: 22px; border-radius: 22px; }
    .who { left: 10px; bottom: 10px; width: calc(100% - 20px); padding: 12px 16px 16px; border-radius: 16px; }
    .back { top: 10px; left: 10px; min-height: 44px; }
  }
</style>
