<!-- The days of one habit, seven most of the time. A bar joins ticked days that stand beside each other, so a run shows, and a gap too.
     `only` names the days to press; the others are small marks. `beads`: large beads on a thread, as on the Habits page.
     A missed day that a spare one pays for (`spare`) has a small dot in it. -->
<script lang="ts">
  import { fmtDate } from "$lib/fmt";
  import { parse, ticked, type Ticks } from "$lib/plan-logic";

  let { habit, days, today, ticks, color, row = 0, only, beads = false, spare, onpress }: {
    habit: string; days: string[]; today: string; ticks: Ticks; color: string; row?: number; only?: string[]; beads?: boolean; spare?: Set<string>; onpress: (day: string, done: boolean) => void;
  } = $props();
  const on = $derived(days.map((d) => ticked(ticks, d, habit)));
  let box: HTMLElement;

  function press(i: number) {
    const done = !on[i];
    onpress(days[i], done);
    if (!done) return;
    let from = i;
    while (from && on[from - 1]) from--;
    // The days of the run hop one after the other: only after a tick, never when the page opens.
    for (let k = from; from < i && k <= i; k++) box.children[k * 2].animate({ transform: ["none", "translateY(-7px)", "none"] }, { duration: 340, delay: 150 + (k - from) * 38, easing: "cubic-bezier(.3, 1.3, .5, 1)" });
  }
</script>

<div class="days" class:only={!!only} class:beads style:--c={color} style:--n={days.length} bind:this={box}>
  {#each days as d, i (i)}
    {#if only && !only.includes(d)}<span class="dot" class:on={on[i]} class:late={d > today} class:paid={spare?.has(d)}></span>
    {:else}
      <button class="dot" class:on={on[i]} class:today={d === today} class:paid={spare?.has(d)} disabled={d > today} data-cell="{row},{i}" role="checkbox" aria-checked={on[i]}
        aria-label="{habit}, {fmtDate(parse(d), { weekday: 'long', day: 'numeric', month: 'long' })}{spare?.has(d) ? ', a spare day' : ''}" onclick={() => press(i)}>
        <i></i><svg viewBox="0 0 16 16" aria-hidden="true"><path d={beads ? "M3.2 6.6a5.2 5.2 0 0 1 3.5-3.4" : "M4 8.5l2.6 2.5L12 5.5"} /></svg>
      </button>
    {/if}
    <span class="bar" class:on={on[i] && on[i + 1]} style:left="{(i + 0.5) * (100 / days.length)}%"></span>
  {/each}
</div>

<style>
  .days { position: relative; display: grid; grid-template-columns: repeat(var(--n), minmax(0, 1fr)); align-items: center; justify-items: center; isolation: isolate; }
  .bar {
    position: absolute; z-index: -1; top: calc(50% - 5px); height: 10px; width: calc(100% / var(--n));
    background: color-mix(in oklab, var(--c) 45%, var(--glass-solid)); transform: scaleX(0); transform-origin: left;
    transition: transform 160ms var(--ease-out) 60ms;
  }
  .bar.on { transform: none; transition: transform 320ms var(--ease-out); }
  .dot { position: relative; width: var(--dot, 30px); height: var(--dot, 30px); border-radius: 50%; display: grid; place-items: center; background: color-mix(in oklab, var(--ink) 8%, var(--glass-solid)); }
  button { transition: transform 160ms var(--ease-out); }
  button:active:not(:disabled) { transform: scale(0.9); }
  button:disabled { opacity: 0.35; cursor: default; }
  button.today { box-shadow: inset 0 0 0 2px color-mix(in oklab, var(--c) 75%, var(--ink)); }
  i, svg { position: absolute; inset: 0; border-radius: 50%; opacity: 0; transform: scale(0.5); transition: transform 140ms var(--ease-out), opacity 140ms var(--ease-out); }
  i { background: var(--c); }
  svg { margin: auto; width: 56%; height: 56%; fill: none; stroke: var(--card); stroke-width: 2.2; stroke-linecap: round; stroke-linejoin: round; }
  .on > i, .on > svg { opacity: 1; transform: none; transition: transform 260ms var(--spring) 80ms, opacity 120ms var(--ease-out) 80ms; }
  button.paid:not(.on)::before { content: ""; width: 9px; height: 9px; border-radius: 50%; background: var(--c); }
  span.paid:not(.on) { background: color-mix(in oklab, var(--c) 45%, var(--glass-solid)); }
  span.dot { width: 9px; height: 9px; }
  span.dot.on { background: var(--c); }
  span.dot.late { opacity: 0.5; }
  /* Beads: the thread runs from bead to bead, and a day without one is a thin ring on it. */
  .beads .bar { --gap: calc(100% / var(--n) - var(--dot) + 2px); top: calc(50% - 0.75px); height: 1.5px; width: var(--gap); margin-left: calc(var(--dot) / 2 - 1px); background: var(--thread); transform: none; transition: none; }
  .beads .bar:last-child { display: none; }
  .beads .dot:not(.on, .today) { box-shadow: inset 0 0 0 1.5px var(--thread); }
  .beads .dot { background: none; }
  .beads svg { width: 100%; height: 100%; stroke: #fff; stroke-width: 1.5; }
  .beads .on > svg { opacity: 0.4; }
  .only .bar { top: calc(50% - 3px); height: 6px; }
  @media (hover: hover) and (pointer: fine) { button:not(.on, :disabled):hover { background: color-mix(in srgb, var(--c) 30%, var(--glass-solid)); } }
  @media (max-width: 720px) { button::after { content: ""; position: absolute; inset: var(--reach, -6px -3px); } }
</style>
