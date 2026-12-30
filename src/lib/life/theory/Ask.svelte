<!-- One question of the theory test: its words, its picture and four answers. `mix` says which option stands where; the first of the data is right. -->
<script lang="ts">
  import type { Q } from "./theory";
  let { q, mix, picked, shown = false, onpick, head = $bindable() }: { q: Q; mix: number[]; picked: number | null; /** the right answer shows, and nothing can be picked any more */ shown?: boolean; onpick: (option: number) => void; head?: HTMLElement } = $props();
  const signOf = (o: number) => (!shown ? "" : o === 0 ? "right" : o === picked ? "wrong" : "");
</script>

<div class="ask">
  <h3 bind:this={head} tabindex="-1">{q.q}</h3>
  {#if q.pic}<span class="plate"><img src="/theory/{q.pic}" alt="What the question is about" /></span>{/if}
  <div class="options" class:shown>
    {#each mix as o, i (o)}
      {@const sign = signOf(o)}
      <button class="option {sign}" class:on={picked === o} aria-pressed={picked === o} aria-disabled={shown} onclick={() => shown || onpick(o)}>
        <span class="key" aria-hidden="true">{#if sign}<svg viewBox="0 0 16 16"><path d={sign === "right" ? "M3 8.5l3.2 3.2L13 4.8" : "M4 4l8 8M12 4l-8 8"} /></svg>{:else}{i + 1}{/if}</span>
        <span class="words">{q.options[o]}</span>{#if sign}<span class="hidden">{sign === "right" ? "This is the right answer" : "This is not right"}</span>{/if}
      </button>
    {/each}
  </div>
</div>

<style>
  h3 { margin: 0 0 16px; font-size: 21px; font-weight: 700; line-height: 1.35; text-wrap: pretty; overflow-wrap: anywhere; }
  h3:focus-visible { outline: none; } /* it has the focus only so that the keys and a screen reader start here */
  .plate { display: grid; place-items: center; width: fit-content; max-width: 100%; min-width: 180px; margin: 0 0 18px; padding: 14px; border-radius: 16px; background: #fff; }
  img { display: block; width: auto; max-width: 100%; height: 190px; object-fit: contain; }
  .options { display: grid; gap: 8px; }
  .option { display: flex; align-items: center; gap: 14px; width: 100%; min-height: 52px; padding: 9px 16px 9px 11px; border: 1.5px solid var(--card-line); border-radius: 16px; text-align: left; font-size: 16.5px; line-height: 1.35; transition: transform 140ms var(--ease-out); }
  .option:active { transform: scale(0.99); }
  .key { flex: none; display: grid; place-items: center; width: 30px; height: 30px; border-radius: 50%; background: var(--hover); font-size: 14px; font-weight: 700; font-variant-numeric: tabular-nums; }
  .key svg { width: 16px; fill: none; stroke: currentColor; stroke-width: 2.4; stroke-linecap: round; stroke-linejoin: round; }
  .words { min-width: 0; overflow-wrap: anywhere; }
  .on { border-color: var(--accent); background: var(--accent-tint); }
  .on .key { background: var(--accent); color: var(--accent-ink); }
  .shown .option { cursor: default; transform: none; }
  .right { border-color: var(--good); background: color-mix(in srgb, var(--good) 14%, transparent); }
  .wrong { border-color: var(--bad); background: color-mix(in srgb, var(--bad) 12%, transparent); }
  .right .key { background: var(--good); color: var(--card); }
  .wrong .key { background: var(--bad); color: var(--card); }
  .hidden { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  @media (hover: hover) and (pointer: fine) { .options:not(.shown) .option:not(.on):hover { background: var(--hover); } }
  @media (max-width: 720px) { h3 { font-size: 19px; } img { height: 150px; } }
</style>
