<!-- The large games on top. Every nine seconds the next one comes, twice round, and never while he is at it. A press on a small picture picks one. -->
<script lang="ts">
  import { whileShown } from "$lib/shell/keep.svelte";
  import { inPlan } from "$lib/media/open.svelte";
  import Front from "./Front.svelte";
  import Pic from "./Pic.svelte";
  import type { Game } from "./api";
  import { lead } from "./logic";

  let { games, today, still = false, onopen, onplan }: { games: Game[] | undefined; today: string; /** something lies over it */ still?: boolean; onopen: (g: Game) => void; onplan: (g: Game) => void } = $props();
  const STAY = 9000;
  let at = $state(0), turns = $state(0), inside = $state(false), away = $state(false), chose = $state(false), box = $state<HTMLElement>();
  const g = $derived(games?.[at] ?? games?.[0]), plans = $derived(!!g && inPlan(g.name, "game"));
  const goes = $derived(!!games && games.length > 1 && !inside && !away && !still && !chose && turns < games.length * 2);
  whileShown(() => {
    if (!goes) return;
    const t = setTimeout(() => { turns++; at = (at + 1) % games!.length; }, STAY);
    return () => clearTimeout(t);
  });
  // Out of sight nothing changes.
  $effect(() => {
    if (!box) return;
    const io = new IntersectionObserver(([e]) => (away = e.intersectionRatio < 0.4), { threshold: [0, 0.4] });
    io.observe(box);
    return () => io.disconnect();
  });
  const pick = (i: number) => { at = i; chose = true; };
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div bind:this={box} onpointerenter={(e) => e.pointerType === "mouse" && (inside = true)} onpointerleave={() => (inside = false)} onfocusin={(e) => (e.target as Element).matches(":focus-visible") && (inside = true)} onfocusout={() => (inside = false)}>
  <Front {g} top={g ? lead(g, today) : ""} onopen={() => g && onopen(g)}>
    {#snippet words()}
      {#if g}
        <p class="text">{g.text}</p>
        <div class="do">
          <button class="btn pri" onclick={() => onopen(g)}>See the game</button>
          <button class="btn" aria-pressed={plans} aria-label="{plans ? "In " : ""}Play later: {g.name}" onclick={() => onplan(g)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d={plans ? "M3.5 8.5l3 3 6-7" : "M8 3v10M3 8h10"} /></svg>Play later</button>
        </div>
      {/if}
    {/snippet}
    {#snippet beside()}
      {#if games && games.length > 1}
        <div class="small" role="group" aria-label="More games">
          {#each games as x, i (x.id)}<button aria-label="Show {x.name}" aria-pressed={x === g} onclick={() => pick(i)}><span class="shot"><Pic g={x} what="wide" now /></span></button>{/each}
        </div>
      {/if}
    {/snippet}
  </Front>
</div>

<style>
  .text { margin: 0; font-size: 18px; line-height: 1.4; min-height: 2lh; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; }
  .do { display: flex; flex-wrap: wrap; align-items: center; gap: 10px; margin-top: 16px; }
  .do .btn { min-height: 48px; padding-inline: 20px; font-size: 17px; }
  .small { position: absolute; right: 20px; bottom: 20px; display: flex; gap: 10px; }
  .small button { width: 104px; padding: 0; border-radius: 12px; transition: transform 200ms var(--ease-out); }
  .shot { position: relative; display: block; aspect-ratio: 616 / 353; border-radius: 12px; box-shadow: 0 6px 18px -6px rgb(0 0 0 / 0.7); }
  .shot::after { content: ""; position: absolute; inset: 0; border-radius: inherit; border: 2px solid transparent; }
  .small button[aria-pressed="true"] { transform: translateY(-6px); }
  .small button[aria-pressed="true"] .shot::after { border-color: #fff; }
  @media (hover: hover) and (pointer: fine) { .small button:hover { transform: translateY(-6px); } }
  @container (max-width: 1300px) { .small { gap: 8px; } .small button { width: 78px; } .shot { border-radius: 9px; } }
  /* No room beside the words: they stand over them, at the top. */
  @container (max-width: 1130px) { .small { top: 20px; bottom: auto; } }
  @container (max-width: 560px) { .small { left: 10px; right: 10px; top: 10px; gap: 6px; } .small button { flex: 1; width: auto; min-width: 0; min-height: 44px; } .small button[aria-pressed="true"] { transform: none; } }
  @media (max-width: 720px) { .do { gap: 8px; margin-top: 12px; } .do .btn { padding-inline: 16px; } .text { font-size: 16px; } }
</style>
