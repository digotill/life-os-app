<!-- The paper land under the questions of the first-time setup. It grows with the answers: the hills come up at the start, a house with the
     name over its door, a letterbox whose flag goes up when the folder is chosen, the sun or the moon for light and dark, a flower for each
     page, and a plane that brings the name of the country. All of it is cut from the colours of the chosen palette. -->
<script lang="ts">
  import "$lib/art/art.css";
  import type { Snippet } from "svelte";
  import { fly } from "svelte/transition";
  import { schemeIsDark } from "$lib/theme.svelte";

  let { up, name, house, box, flag, plane, away, flowers }: {
    /** the hills stand */ up: boolean; name: string; house: boolean; box: boolean; flag: boolean; /** the words on its banner */ plane: string; away: boolean; flowers: Snippet;
  } = $props();
  const sign = $derived(name.length > 12 ? name.slice(0, 11) + "…" : name);
</script>

<div class="land art" class:up class:away aria-hidden="true">
  <div class="wheel" class:night={schemeIsDark()}>
    <svg class="sun" viewBox="0 0 100 100"><path fill="var(--art-g)" d="M50 3l6 13 11-9 1 14 14-4-4 13 14 1-9 11 13 6-13 6 9 11-14 1 4 14-14-4-1 14-11-9-6 13-6-13-11 9-1-14-14 4 4-14-14-1 9-11-13-6 13-6-9-11 14-1-4-13 14 4 1-14 11 9z" /><path fill="var(--art-w)" opacity=".38" d="M50 26c14-1 25 9 25 23 1 15-10 26-25 26S25 64 25 50c0-13 11-24 25-24z" /></svg>
    <svg class="moon" viewBox="0 0 100 100"><path fill="var(--art-s)" transform="translate(3 4)" d="M64 8C44 8 26 25 26 49s18 43 41 43c8 0 14-2 20-5-19-3-33-19-33-39 0-17 9-31 23-38-4-1-8-2-13-2z" /><path fill="var(--art-g)" d="M64 8C44 8 26 25 26 49s18 43 41 43c8 0 14-2 20-5-19-3-33-19-33-39 0-17 9-31 23-38-4-1-8-2-13-2z" /></svg>
  </div>

  <svg class="lay" style="--n: 0" viewBox="0 0 1440 480" preserveAspectRatio="xMidYMax slice">
    <path fill="var(--art-s)" transform="translate(0 -5)" d="M-40 300C90 236 190 214 300 246s170 42 290-12 232-62 340-14 178 40 280-4 180-40 270-6v310H-40z" />
    <path fill="var(--hill-far)" d="M-40 300C90 236 190 214 300 246s170 42 290-12 232-62 340-14 178 40 280-4 180-40 270-6v310H-40z" />
    <path fill="none" stroke="var(--art-pen)" opacity=".5" stroke-width="2.4" stroke-linecap="round" d="M610 176q8-9 16 3q8-12 16-3M668 196q6-7 12 2q6-9 12-2" />
  </svg>
  <svg class="lay" style="--n: 1" viewBox="0 0 1440 480" preserveAspectRatio="xMidYMax slice">
    <path fill="var(--art-s)" transform="translate(0 -5)" d="M-40 330C80 300 170 296 290 322s230 36 360-2 240-46 360-4 170 34 260 6 140-20 210-8v170H-40z" />
    <path fill="var(--hill-mid)" d="M-40 330C80 300 170 296 290 322s230 36 360-2 240-46 360-4 170 34 260 6 140-20 210-8v170H-40z" />
    <!-- two round trees and a pointed one -->
    <g><path fill="var(--art-b2)" d="M1099 268h9v62h-9z" /><path fill="var(--art-s)" transform="translate(4 3)" d="M1104 200c26 0 42 20 40 43s-20 38-41 37-39-17-39-40 16-40 40-40z" /><path fill="var(--art-l)" d="M1104 200c26 0 42 20 40 43s-20 38-41 37-39-17-39-40 16-40 40-40z" />
      <path fill="var(--art-b2)" d="M1168 288h7v40h-7z" /><path fill="var(--art-s)" transform="translate(4 3)" d="M1171 244c17 0 28 13 27 28s-13 25-27 25-26-11-26-26 10-27 26-27z" /><path fill="var(--art-l2)" d="M1171 244c17 0 28 13 27 28s-13 25-27 25-26-11-26-26 10-27 26-27z" />
      <path fill="var(--art-b2)" d="M152 276h8v36h-8z" /><path fill="var(--art-s)" transform="translate(4 3)" d="M156 176l34 60-16-3 26 48c-30 8-58 8-88 0l26-48-15 3z" /><path fill="var(--art-l2)" d="M156 176l34 60-16-3 26 48c-30 8-58 8-88 0l26-48-15 3z" /></g>
    <!-- the house -->
    <g class="pop" class:in={house}>
      <path fill="var(--art-e)" d="M424 176h20v44h-20z" />
      <path fill="var(--art-s)" transform="translate(5 3)" d="M318 226l73-60 76 58-3 108H322z" />
      <path fill="var(--art-w)" d="M322 226l69-62 72 60v108H323z" />
      <path fill="var(--art-b)" d="M304 232l86-72 90 70-10 10-80-60-76 62z" />
      <path fill="var(--art-b2)" d="M376 274c0-19 34-19 34 0v58h-34z" /><circle cx="403" cy="304" r="2.6" fill="var(--art-g)" />
      <path fill="var(--art-g)" d="M338 274h24v24h-24zM424 274h24v24h-24z" /><path fill="none" stroke="var(--art-b)" stroke-width="2.4" d="M350 274v24M338 286h24M436 274v24M424 286h24" />
      <g class="sign" class:in={!!sign}><path fill="var(--art-s)" transform="translate(2 3)" d="M338 233l108-2 1 28-109 2z" /><path fill="var(--art-w2)" d="M338 233l108-2 1 28-109 2z" /><path fill="var(--art-e)" d="M338 233l108-2v3l-108 2z" />
        <text x="392" y="253" text-anchor="middle" textLength={sign.length > 9 ? 96 : undefined} lengthAdjust="spacingAndGlyphs">{sign}</text></g>
    </g>
    <!-- the letterbox: its flag goes up when the folder is chosen -->
    <g class="pop" class:in={box}>
      <path fill="var(--art-b2)" d="M546 286h9v52h-9z" />
      <path fill="var(--art-s)" transform="translate(4 3)" d="M520 290v-22c0-22 30-22 30 0v22zM534 252h44c16 0 18 10 18 18v20h-46z" />
      <path fill="var(--art-e)" d="M534 252h44c16 0 18 10 18 18v20h-60z" /><path fill="var(--art-b)" d="M520 290v-22c0-22 30-22 30 0v22z" /><path fill="var(--art-w)" d="M526 272h18v4h-18z" />
      <g class="flag" class:in={flag}><path fill="var(--art-g)" d="M577 240h4v30h-4zM581 240h18v13h-18z" /></g>
    </g>
  </svg>
  <svg class="lay" style="--n: 2" viewBox="0 0 1440 480" preserveAspectRatio="xMidYMax slice">
    <path fill="var(--art-s)" transform="translate(0 -5)" d="M-40 398c140-46 260-50 420-26s260 34 420 4 250-34 380-4 200 24 300 2v120H-40z" />
    <path fill="var(--hill-near)" d="M-40 398c140-46 260-50 420-26s260 34 420 4 250-34 380-4 200 24 300 2v120H-40z" />
    <path fill="none" stroke="var(--art-a)" stroke-width="3" stroke-linecap="round" opacity=".7" d="M70 420q4-14 2-22M80 420q3-10 9-15M716 420q3-14 1-22M726 420q4-9 10-13M1330 418q3-13 0-20M1340 418q4-9 9-13" />
  </svg>

  {#if plane}{#key plane}
    <div class="plane" in:fly|global={{ x: -900, duration: 1500, opacity: 1 }} out:fly|global={{ x: 1100, duration: 700, opacity: 1 }}>
      <span>{plane}</span><i></i>
      <svg viewBox="0 0 120 70"><path fill="var(--art-s)" transform="translate(2 4)" d="M8 32L4 10l14 2 14 16 58-2c18 0 26 8 26 13s-9 13-26 14l-62-1C14 51 9 44 8 32z" /><path fill="var(--art-e)" d="M8 32L4 10l14 2 14 16 58-2c18 0 26 8 26 13s-9 13-26 14l-62-1C14 51 9 44 8 32z" /><path fill="var(--art-w)" d="M88 28c9 0 14 3 18 7l-20 1c-3-2-2-7 2-8z" /><path fill="var(--art-b)" d="M46 38l36-1-22 28H48z" /><path fill="var(--art-w)" d="M40 31h6v5h-6zM52 31h6v5h-6zM64 31h6v5h-6z" /></svg>
    </div>
  {/key}{/if}
  <div class="bed">{@render flowers()}</div>
</div>

<style>
  :global([data-scheme="dark"]) .land { --hill-far: oklch(from var(--p) 0.46 max(c * 0.7, 0.04) h); --hill-mid: oklch(from var(--p) 0.35 max(c * 0.8, 0.045) h); --hill-near: oklch(from var(--p) 0.25 max(c * 0.7, 0.035) h); }
  .land { --hill-far: var(--art-a3); --hill-mid: var(--art-a); --hill-near: var(--art-b); --area: var(--accent); position: absolute; inset: auto 0 0; height: 47%; min-height: 300px; overflow: visible; perspective: 1400px; }
  /* Each hill folds up from its lower edge, as in a pop-up book, the last one first. All of it can turn round halfway. */
  .lay { position: absolute; inset: 0; width: 100%; height: 100%; overflow: visible; transform-origin: 50% 100%; transform: translateY(12%) rotateX(-88deg); opacity: 0;
    transition: transform 900ms cubic-bezier(0.22, 1.12, 0.36, 1) calc(var(--n) * 130ms), opacity 120ms linear calc(var(--n) * 130ms); }
  .up .lay { transform: none; opacity: 1; }
  /* The end: one walks into the land, the nearest hill goes first. */
  .away .lay { transform: translateY(calc(18% + var(--n) * 34%)) scale(calc(1.15 + var(--n) * 0.35)); transition: transform 1300ms cubic-bezier(0.5, 0, 0.3, 1); }
  .pop { transform-box: fill-box; transform-origin: 50% 100%; transform: translateY(8%) scaleY(0); transition: transform 620ms cubic-bezier(0.22, 1.25, 0.36, 1); }
  .pop.in { transform: none; }
  .sign { transform-box: fill-box; transform-origin: 50% 0; transform: rotate(-9deg) scale(0); transition: transform 420ms cubic-bezier(0.22, 1.4, 0.36, 1); }
  .sign.in { transform: rotate(-1deg); }
  .sign text { font: 700 19px var(--sans, inherit); fill: var(--art-i); }
  .flag { transform-box: fill-box; transform-origin: 0 100%; transform: rotate(92deg); transition: transform 520ms cubic-bezier(0.3, 1.6, 0.5, 1) 160ms; }
  .flag.in { transform: none; }
  /* Sun and moon sit on one wheel that turns behind the hills. */
  .wheel { position: absolute; left: 94%; top: 86%; width: 0; height: 0; transform: rotate(60deg); opacity: 0; transition: transform 1300ms cubic-bezier(0.45, 0, 0.15, 1), opacity 500ms; }
  .up .wheel { transform: none; opacity: 1; }
  .up .wheel.night { transform: rotate(180deg); }
  .away .wheel { opacity: 0; }
  .wheel svg { position: absolute; width: 92px; height: 92px; left: -46px; }
  .sun { top: calc(-64vh - 46px); }
  .moon { top: calc(64vh - 46px); transform: rotate(180deg); }
  .plane { position: absolute; left: 50%; top: 8%; display: flex; align-items: center; margin-left: -190px; width: 380px; justify-content: flex-end; }
  .plane svg { width: 104px; flex: none; overflow: visible; }
  .plane i { width: 26px; border-top: 2px solid var(--art-pen); opacity: 0.6; }
  .plane span { padding: 5px 20px 5px 26px; background: var(--art-w); color: var(--art-i); font-weight: 700; font-size: 19px; clip-path: polygon(0 0, 100% 0, 100% 100%, 0 100%, 12px 50%); white-space: nowrap; }
  .bed { position: absolute; inset: 0; transition: transform 900ms cubic-bezier(0.5, 0, 0.3, 1); }
  .away .bed { transform: translateY(70%); }
</style>
