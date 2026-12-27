<!-- One photo of each other year from the days around today. A press opens it large. -->
<script lang="ts">
  import type { Clip } from "./library";
  import { photoTitle } from "./names";
  import Thumb from "./Thumb.svelte";

  let { list, pic, numberOf, watch, onopen }: { list: { year: number; c: Clip }[]; pic: (c: Clip) => string; /** its place on the wall */ numberOf: (c: Clip) => number; watch: (node: HTMLElement) => { destroy: () => void }; onopen: (n: number) => void } = $props();
</script>

<section class="mem" data-tell="Photos of this week, from the years before.">
  <h2>This week in other years</h2>
  <div class="row">
    {#each list as { c } (c.path)}
      <button data-key={c.key} data-n={numberOf(c)} use:watch onclick={() => onopen(numberOf(c))} aria-label="Open the photo of {c.game.slice(0, 4)}">
        <Thumb fill src={pic(c)} cloud={c.cloud} /><span class="txt">{#if photoTitle(c.name)}<b>{photoTitle(c.name)}</b>{/if}<i class="serif-i">{c.game.slice(0, 4)}</i></span>
      </button>
    {/each}
  </div>
</section>

<style>
  .mem { margin-bottom: 18px; }
  h2 { margin: 6px 2px 10px; font-size: 20px; font-weight: 700; letter-spacing: -0.01em; }
  /* A few years stand in one line; when they do not fit it slides. */
  .row { display: flex; gap: 8px; margin: -8px; padding: 8px; overflow-x: auto; scrollbar-width: none; }
  button { position: relative; flex: 1 0 200px; max-width: 420px; height: 200px; padding: 0; border-radius: 14px; overflow: hidden; box-shadow: var(--shadow); text-align: left; transition: transform 130ms var(--ease-out); }
  button:active { transform: scale(0.985); }
  .txt { position: absolute; left: 8px; bottom: 8px; max-width: calc(100% - 16px); display: flex; align-items: baseline; gap: 7px; padding: 2px 12px 3px; border-radius: 14px; background: var(--glass-solid, var(--card)); color: var(--ink); }
  b { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 14.5px; }
  i { font-size: 18px; color: var(--accent); }
  @media (max-width: 720px) { button { flex-basis: 150px; height: 150px; } }
</style>
