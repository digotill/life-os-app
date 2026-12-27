<!-- The last 60 seconds of a number, as a line that glides. A new number is drawn one step outside on the right, and the whole
     drawing moves to the left by that step while the second passes. So it never jumps, and only `transform` moves.
     On battery nothing glides: the drawing stands one step further each second. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { BEAT, LAST, at, path, type Line } from "./activity-logic";

  let { line, second, most = 100, tick, calm = false, label, onpoint }: {
    line: Line; /** a softer line in the same scale, such as what goes up */ second?: Line; /** the top of the scale */ most?: number; /** counts the numbers that came */ tick: number;
    /** on battery: one step a second, and no glide */ calm?: boolean; label: string; /** the second under the mouse, null when it is gone */ onpoint?: (ago: number | null) => void;
  } = $props();

  let strip = $state<HTMLElement>(), marks = $state<SVGGElement>();
  let way: Animation | undefined;
  $effect(() => {
    tick;
    const el = strip;
    if (!el) return;
    untrack(() => {
      if (calm) { way?.cancel(); way = undefined; return; } // where the drawing stands without a glide: `.strip` below
      // Where the last second had come to: a number that is early or late goes on from there.
      const done = way ? Math.min(1, way.effect?.getComputedTiming().progress ?? 1) : 1;
      const from = Number(el.dataset.from ?? 0) * (1 - done) - done;
      const start = tick > 1 ? from + 1 : 0;
      el.dataset.from = String(start);
      way?.cancel();
      const step = 100 / (LAST + 1);
      // A second moves it by three or four pixels. Thirty steps are smooth to the eye and leave the screen free in between.
      way = el.animate({ transform: [`translateX(${start * step}%)`, `translateX(${-step}%)`] }, { duration: 1000, easing: `steps(${BEAT})`, fill: "both" });
    });
  });

  // Another scale: the drawing stands at once in the new one, and grows into it from the height it had.
  let was = untrack(() => most);
  $effect.pre(() => {
    const now = most;
    if (now !== was && marks && !calm) marks.animate({ transform: [`scaleY(${now / was})`, "none"] }, { duration: 420, easing: "cubic-bezier(0.22, 1, 0.36, 1)" });
    was = now;
  });

  let x = $state<number | null>(null); // the mouse, 0 to 1
  const spot = $derived(x === null ? null : at(line, x));
  $effect(() => onpoint?.(spot && spot.value !== null ? spot.ago : null));
  function move(e: PointerEvent) {
    if (e.pointerType !== "mouse") return;
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    x = (e.clientX - r.left) / r.width;
  }
</script>

<div class="flow" role="img" aria-label={label} onpointermove={move} onpointerleave={() => (x = null)}>
  <div class="window">
    <div class="strip" bind:this={strip}><svg viewBox="0 0 {LAST + 1} 100" preserveAspectRatio="none" aria-hidden="true">
      <g class="marks" bind:this={marks}>
        <path class="area" d={path(line, most, true)} />
        {#if second}<path class="two" d={path(second, most)} />{/if}
        <path class="one" d={path(line, most)} />
      </g>
    </svg></div>
  </div>
  {#if spot && spot.value !== null}<i class="hair" style:left="{(1 - spot.ago / LAST) * 100}%"><b style:bottom="{Math.min(1, spot.value / most) * 100}%"></b></i>{/if}
</div>

<style>
  .flow { position: relative; height: var(--flow-h, 64px); }
  /* The left end fades out: a number that leaves is not cut off. No round corners here, the card has them: a round clip under
     a mask takes the glide away from the graphics chip, and the whole page is then worked out again for each step. */
  .window { position: absolute; inset: -2px 0 0; overflow: hidden; mask-image: linear-gradient(90deg, transparent, #000 14%); }
  /* A box glides and not the <svg>: with Windows at 175% the graphics chip takes no <svg>. */
  .strip { position: absolute; left: 0; bottom: 0; width: calc(100% * 61 / 60); height: calc(100% - 4px); will-change: transform; transform: translateX(calc(-100% / 61)); }
  svg { display: block; width: 100%; height: 100%; overflow: visible; }
  .marks { transform-origin: 0 100%; }
  path { fill: none; vector-effect: non-scaling-stroke; stroke-linecap: round; stroke-linejoin: round; }
  .one { stroke: var(--accent); stroke-width: 2; }
  .two { stroke: var(--gold); stroke-width: 1.5; }
  .area { fill: var(--accent); opacity: 0.11; }
  .hair { position: absolute; top: 0; bottom: 0; width: 1px; background: color-mix(in srgb, var(--ink) 32%, transparent); pointer-events: none; }
  .hair b { position: absolute; left: -4px; width: 9px; height: 9px; margin-bottom: -4.5px; border-radius: 50%; background: var(--accent); box-shadow: 0 0 0 2px var(--card); }
</style>
