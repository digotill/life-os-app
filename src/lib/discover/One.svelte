<!-- One game in a row: its picture, and why it is there. With the mouse on it, it moves for a few seconds, without sound. -->
<script lang="ts">
  import { onDestroy } from "svelte";
  import { onPhone } from "$lib/phone";
  import Tile from "$lib/media/Tile.svelte";
  import { inPlan } from "$lib/media/open.svelte";
  import Pic from "./Pic.svelte";
  import Price from "./Price.svelte";
  import type { Game } from "./api";
  import { under } from "./logic";

  let { g, row, today, tall = false, place = 0, off = false, onopen, onplan, onno }: { g: Game; row: string; today: string; tall?: boolean; /** its number among the most played */ place?: number; /** he does not want it */ off?: boolean; onopen: () => void; onplan: () => void; onno: () => void } = $props();
  const plans = $derived(inPlan(g.name, "game")), say = $derived(under(g, row, today));
  let moves = $state(false), seen = $state(false), wait: ReturnType<typeof setTimeout>;
  const still = () => { clearTimeout(wait); moves = seen = false; };
  function rest(e: PointerEvent) { if (e.pointerType === "mouse" && g.clip && !onPhone()) { clearTimeout(wait); wait = setTimeout(() => (moves = true), 450); } }
  onDestroy(() => clearTimeout(wait));
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="one" class:off class:tall data-grow="game-{g.id}" onpointerenter={rest} onpointerleave={still}>
  <Tile title={g.name} label="See {g.name}" still {tall} {onopen} done={plans && !off ? "For later" : ""}>
    {#snippet pic()}
      <Pic {g} what={tall && g.pics?.tall ? "tall" : "wide"} />
      {#if moves && !off}<!-- svelte-ignore a11y_media_has_caption --><video class:seen src={g.clip} muted autoplay loop playsinline onplaying={() => (seen = true)} onerror={still}></video>{/if}
    {/snippet}
    {#snippet acts()}
      {#if off}<button class="btn sm" aria-label="Undo: {g.name}" onclick={onno}>Undo</button>
      {:else}
        {#if !plans}<button class="btn sm" aria-label="Play later: {g.name}" onclick={onplan}>Later</button>{/if}
        <button class="btn sm" aria-label="Not for me: {g.name}" onclick={onno}>Not for me</button>
      {/if}
    {/snippet}
    {#snippet foot()}<span class="foot" class:line={!tall}>{#if off}<span>Not coming back</span>{:else}{#if place}<i class="serif-i">{place}</i>{/if}{#if say}<span>{say}</span>{/if}<Price {g} short />{/if}</span>{/snippet}
  </Tile>
</div>

<style>
  .one { min-width: 0; transition: opacity 180ms var(--ease-out); }
  .one.off { opacity: 0.5; }
  .one.off:is(:hover, :focus-within) { opacity: 0.85; }
  .one :global(.pic) { position: relative; aspect-ratio: 616 / 353; border-radius: 16px; }
  .one.tall :global(.pic) { aspect-ratio: 2 / 3; }
  .one :global(:is(.face, .open)) { border-radius: 16px; }
  .one :global(.name) { font-size: 17px; -webkit-line-clamp: 1; line-clamp: 1; }
  .one.tall :global(.name) { -webkit-line-clamp: 2; line-clamp: 2; }
  .one :global(.cap) { min-height: calc(17px * 1.4 + 26px); margin-top: 10px; }
  .foot { display: flex; flex-wrap: wrap; align-items: baseline; justify-content: space-between; gap: 0 12px; min-height: 24px; font-size: 15.5px; line-height: 24px; color: var(--ink-soft); }
  :global([data-scheme="light"]) .foot > span { font-weight: 700; } /* thin letters get lost in a light wallpaper */
  .foot.line { flex-wrap: nowrap; }
  .foot.line > span:first-of-type { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .foot i { font-size: 30px; line-height: 24px; color: var(--accent); }
  .foot i + span { flex: 1; }
  video { position: absolute; inset: 0; opacity: 0; transition: opacity 240ms var(--ease-out); }
  video.seen { opacity: 1; }
</style>
