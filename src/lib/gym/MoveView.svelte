<!-- One exercise on a body that turns: drag it round, stop it, slow it down, pick a muscle, or see a mistake beside the right way. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { swapDone } from "$lib/motion";
  import Segmented from "$lib/settings/Segmented.svelte";
  import type { ExercisePlayer } from "./body/player";
  import type { Move } from "./library";
  import { gymLib, needLib } from "./lib.svelte";
  import Still from "./Still.svelte";

  let { move }: { move: Move } = $props();

  let canvas = $state<HTMLCanvasElement>(), player = $state.raw<ExercisePlayer>();
  let there = $state(false), bad = $state(false), going = $state(true), slow = $state(false), muscle = $state(0), wrong = $state("");
  // three.js comes only when somebody looks.
  $effect(() => {
    const at = canvas;
    if (!at) return;
    let p: ExercisePlayer | undefined, gone = false;
    swapDone().then(() => import("./body/player")).then(({ ExercisePlayer }) => { if (!gone) player = p = new ExercisePlayer(at, { data: "/gym", onMuscle: pick }); }).catch(() => (bad = true));
    return () => { gone = true; p?.dispose(); };
  });
  $effect(() => {
    const p = player, { id } = move, body = gymLib.body;
    if (!p) return;
    untrack(() => { there = bad = false; muscle = 0; wrong = ""; });
    needLib().then(() => p.load(id, body, gymLib.shares(id))).then((ok) => { if (ok) there = true; }).catch(() => (bad = true));
  });
  // The body has the muscles in the order of its file, the list here the strongest first.
  const order = $derived.by(() => { const s = gymLib.shares(move.id); const left = move.muscles.map((m) => m.share); return s.map((n) => { const i = left.indexOf(n); left[i] = -1; return i; }); });
  function pick(n: number) { muscle = n && n !== muscle ? n : 0; player?.select(muscle); }
  function show(id: string) { wrong = wrong === id ? "" : id; player?.compare(wrong ? move.mistakes.find((m) => m.id === wrong)! : null); }
  function run() { going = !going; if (going) player?.play(); else player?.pause(); }
  $effect(() => { if (player) player.speed = slow ? 0.4 : 1; });
  const word = (n: number) => (n >= 0.8 ? "main" : n >= 0.45 ? "helps" : "a little");
</script>

<div class="view">
  <div class="stage">
    <div class="wait" class:gone={there}><Still id={move.id} /></div>
    <canvas bind:this={canvas} class:there aria-label="{move.name}, a moving body that turns"></canvas>
    {#if bad}<p class="soft" role="status">The moving body can't be shown here. The picture stays.</p>{/if}
    <div class="keys">
      <button class="btn sm" onclick={run} disabled={!there}>{going ? "Pause" : "Play"}</button>
      <button class="btn sm" aria-pressed={slow} onclick={() => (slow = !slow)} disabled={!there}>Slow</button>
      <Segmented label="Body" options={[{ v: "male", label: "Man" }, { v: "female", label: "Woman" }]} value={gymLib.body} onchange={(b) => (gymLib.body = b as "male" | "female")} />
    </div>
  </div>
  <div class="about">
    {#if move.muscles.length}
      <h3>Muscles</h3>
      <ul>{#each move.muscles as m, i (m.name)}{@const n = order.indexOf(i) + 1}<li><button class="m" aria-pressed={muscle === n} onclick={() => pick(n)}><b>{m.name}</b><i style:transform="scaleX({m.share})"></i><small>{word(m.share)}</small></button></li>{/each}</ul>
    {/if}
    {#if move.mistakes.length}
      <h3>Common mistakes</h3>
      <div class="wrongs">{#each move.mistakes as m (m.id)}<button class="chip" aria-pressed={wrong === m.id} disabled={!there} onclick={() => show(m.id)}>{m.label}</button>{/each}</div>
      <p class="soft">{wrong ? "Red is the mistake. Press it again for the right way." : "Press one to see it."}</p>
    {/if}
  </div>
</div>

<style>
  .view { display: grid; grid-template-columns: minmax(0, 1.25fr) minmax(0, 1fr); gap: 28px; align-items: start; }
  .stage { position: relative; }
  canvas, .wait { display: block; width: 100%; aspect-ratio: 1; max-height: 56vh; border-radius: 22px; }
  canvas { cursor: grab; opacity: 0; transition: opacity 220ms var(--ease-out); background: color-mix(in oklab, var(--accent) 6%, var(--card)); }
  canvas:active { cursor: grabbing; }
  canvas.there { opacity: 1; }
  .wait { position: absolute; inset: 0 0 auto; display: grid; place-items: center; pointer-events: none; background: color-mix(in oklab, var(--accent) 6%, var(--card)); }
  .wait :global(.still) { width: 60%; }
  .wait.gone { visibility: hidden; transition: visibility 0s 220ms; }
  .keys { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; margin-top: 12px; }
  .btn[aria-pressed="true"] { background: var(--accent); color: var(--accent-ink); }
  h3 { margin: 0 0 6px; font-size: 17px; font-weight: 700; }
  ul { margin: 0 0 22px; padding: 0; list-style: none; }
  .m { position: relative; display: flex; justify-content: space-between; align-items: center; width: 100%; min-height: 34px; padding: 4px 10px; border-radius: 10px; text-align: left; overflow: hidden; isolation: isolate; }
  .m i { position: absolute; z-index: -1; inset: 3px 0; border-radius: 8px; background: color-mix(in oklab, #ff5a4e 24%, transparent); transform-origin: left; }
  .m b { font-weight: 600; }
  .m small { font-size: 13px; color: var(--ink-soft); }
  .m[aria-pressed="true"] { box-shadow: inset 0 0 0 2px var(--accent); }
  .wrongs { display: flex; flex-wrap: wrap; gap: 7px; }
  .chip { min-height: 34px; padding: 5px 13px; border: 1px solid var(--card-line); border-radius: 17px; background: var(--glass); font-size: 14px; font-weight: 500; text-align: left; transition: transform 160ms var(--ease-out); }
  .chip:active { transform: scale(0.97); }
  .chip[aria-pressed="true"] { background: var(--accent); border-color: transparent; color: var(--accent-ink); }
  .soft { margin: 8px 0 0; font-size: 14px; color: var(--ink-soft); }
  @media (hover: hover) and (pointer: fine) { .m:hover, .chip:not([aria-pressed="true"]):hover { background: var(--hover); } }
  @media (max-width: 720px) { .view { grid-template-columns: minmax(0, 1fr); gap: 18px; } .m, .chip { min-height: 44px; } }
</style>
