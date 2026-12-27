<!-- One piece of the board: a print of a photo, words on torn paper, or the word of the year in cut letters. It hangs on a pin or a strip of tape.
     The mouse drags it. The pin is a button, and the arrow keys move the piece from there. All lengths are units of the board (--u). -->
<script module lang="ts">
  export type Piece = { key: string; what: string; text: string; photo: string | null; lead?: string[]; w: number; h: number; pic?: number; size?: number };
</script>

<script lang="ts">
  import CutWord from "$lib/art/CutWord.svelte";
  import PhotoTile from "./PhotoTile.svelte";
  import { pick, seed, torn, turnOf } from "./pinboard";

  let { p, x, y, z, unit, still = false, sure, onask, onkeep, onremove, onmove, onnudge }: {
    p: Piece; x: number; y: number; z: number; /** one unit in px */ unit: () => number; /** no drag, as on a phone */ still?: boolean;
    sure: boolean; onask: () => void; onkeep: () => void; onremove: () => void; onmove: (x: number, y: number) => void; onnudge: (dx: number, dy: number) => void;
  } = $props();
  const name = $derived(p.lead ? "the word of the year" : p.text || "the photo");
  const turn = $derived(p.lead ? 0 : turnOf(p.what));
  const taped = $derived(!p.lead && pick(p.what, "hold", 3) === 0);
  const tone = $derived(pick(p.what, "paper", 4)), color = $derived(pick(p.what, "pin", 4));

  let held = $state(false), up = $state(false), dx = $state(0), dy = $state(0); // held: the mouse is down. up: it has moved
  let from = { x: 0, y: 0 };
  function down(e: PointerEvent) {
    if (still || e.button || e.pointerType === "touch" || (e.target as Element).closest("button:not(.hold)")) return;
    held = true;
    from = { x: e.clientX, y: e.clientY };
    (e.currentTarget as Element).setPointerCapture(e.pointerId);
  }
  // A half of the window is drawn smaller: the mouse and the piece keep the same steps.
  const scale = (el: Element) => (el.getBoundingClientRect().width / (el as HTMLElement).offsetWidth) || 1;
  let box: HTMLElement;
  function move(e: PointerEvent) {
    if (!held) return;
    const mx = e.clientX - from.x, my = e.clientY - from.y;
    if (!up && Math.hypot(mx, my) < 4) return;
    up = true;
    const k = scale(box.parentElement!);
    dx = mx / k;
    dy = my / k;
  }
  const back = () => { held = up = false; dx = dy = 0; };
  function drop() {
    if (!held) return;
    const to = { x: x + dx / unit(), y: y + dy / unit() }, went = up;
    held = up = false;
    if (went) onmove(to.x, to.y);
    dx = dy = 0;
  }
  function key(e: KeyboardEvent) {
    const d = { ArrowRight: [1, 0], ArrowLeft: [-1, 0], ArrowDown: [0, 1], ArrowUp: [0, -1] }[e.key];
    if (!d || still) return;
    e.preventDefault();
    const far = e.shiftKey ? 60 : 12;
    onnudge(d[0] * far, d[1] * far);
  }
  // Escape puts a piece back that is in the hand, before the page hears it.
  $effect(() => {
    if (!held) return;
    const esc = (e: KeyboardEvent) => { if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); back(); } };
    window.addEventListener("keydown", esc, true);
    return () => window.removeEventListener("keydown", esc, true);
  });
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="piece" class:held class:up class:still class:lead={p.lead} bind:this={box} data-piece={p.what} style:z-index={up ? 900 : sure ? 899 : z + 1}
  style:width="calc({p.w} * var(--u))" style:height="calc({p.h} * var(--u))" style:transform="translate(calc({x} * var(--u) + {dx}px), calc({y} * var(--u) + {dy}px))"
  onpointerdown={down} onpointermove={move} onpointerup={drop} onpointercancel={back} onlostpointercapture={back}>
  <div class="turn" style:rotate="{turn}deg">
    <div class="sheet">
      {#if p.lead}
        <span class="year"><CutWord text={p.text} rows={p.lead} from={seed(p.text) % 5} /></span>
        <span class="small">word of the year</span>
      {:else if p.photo}
        <div class="print" class:said={p.text}>
          <div class="room" style:height="calc({p.pic} * var(--u))"><PhotoTile file={p.photo} caption={p.text} /></div>
          {#if p.text}<span class="cap">{p.text}</span>{/if}
        </div>
      {:else}
        <svg class="paper t{tone}" viewBox="0 0 {p.w} {p.h}" preserveAspectRatio="none" aria-hidden="true">
          <path class="shade" d={torn(p.w, p.h, p.what, 4)} /><path class="rim" d={torn(p.w, p.h, p.what, 4)} /><path class="face" d={torn(p.w, p.h, p.what, 11)} />
        </svg>
        <p style:font-size="calc({p.size} * var(--u))"><span class:ruled={tone === 0}>{p.text}</span></p>
      {/if}
    </div>
    {#if !p.lead}
      <button class="hold {taped ? 'tape' : `pin c${color}`}" style:left="{taped ? 50 : 38 + pick(p.what, 'at', 24)}%" style:--lean="{turnOf(`tape ${p.what}`, 7)}deg" tabindex={still ? -1 : 0} aria-label="Move {name} with the arrow keys" onkeydown={key}>
        {#if taped}<i></i>{:else}<svg viewBox="0 0 30 30" aria-hidden="true"><path class="under" d="M17 17l8 9" /><circle class="under" cx="18" cy="18.5" r="9.5" /><circle class="head" cx="14" cy="13" r="10" /><path class="shine" d="M8.5 11.5q1-4 5-5" /></svg>{/if}
      </button>
    {/if}
  </div>
  {#if !p.lead}
    {#if sure}
      <div class="ask" role="group" aria-label="Remove this piece?"><button class="btn sm" onclick={onremove}>Remove</button><button class="btn sm" onclick={onkeep}>Keep</button></div>
    {:else}
      <button class="x" aria-label="Remove {name}" onclick={onask}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 5l6 6M11 5l-6 6" /></svg></button>
    {/if}
  {/if}
</div>

<style>
  .piece { position: absolute; left: 0; top: 0; cursor: grab; user-select: none; transition: transform 300ms var(--ease-out); }
  .held { cursor: grabbing; transition: none; }
  .still { cursor: default; }
  .piece:hover { z-index: 898 !important; } /* what lies under a neighbour shows while the mouse is on it */
  .turn, .sheet { width: 100%; height: 100%; }
  .sheet { position: relative; transition: transform 200ms var(--ease-out); }
  .piece > .turn { transition: transform 200ms var(--ease-out); }
  .up > .turn { transform: scale(1.045) rotate(1deg); }
  .print { height: 100%; box-sizing: border-box; padding: calc(11 * var(--u)) calc(11 * var(--u)) 0; background: var(--art-w); border-radius: calc(3 * var(--u)); box-shadow: 1.5px 2.5px 0 var(--art-s), 0 8px 18px -8px var(--art-s); }
  .cap { display: block; margin-top: calc(3 * var(--u)); font-size: max(12.5px, calc(19 * var(--u))); line-height: 1.4; text-align: center; color: var(--art-i); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .paper { position: absolute; inset: 0; width: 100%; height: 100%; overflow: visible; }
  .shade { fill: var(--art-s); transform: translate(2px, 3.5px); }
  .rim { fill: color-mix(in oklab, var(--art-w) 55%, var(--art-w2)); }
  .face { fill: var(--art-w); }
  .t1 .face { fill: color-mix(in oklab, var(--art-g) 48%, var(--art-w)); }
  .t2 .face { fill: oklch(from var(--ring-4) 0.87 0.034 h); }
  .t3 .face { fill: color-mix(in oklab, var(--art-e) 30%, var(--art-w)); }
  /* The lines of a notebook, under each line of the words and one more above and below. */
  .ruled { padding: 1.18em 0; margin: -1.18em 0; background: repeating-linear-gradient(transparent 0 calc(1.18em - 1.5px), color-mix(in oklab, var(--ring-4) 38%, transparent) 0 1.18em) 0 -0.2em; }
  p { position: absolute; inset: calc(20 * var(--u)) calc(26 * var(--u)) calc(12 * var(--u)); display: grid; align-content: center; margin: 0; line-height: 1.18; text-align: center; text-wrap: balance; overflow-wrap: anywhere; overflow: clip; overflow-clip-margin: 3px; color: var(--art-i); }
  .year { display: block; height: calc(100% - 40 * var(--u)); }
  .small { display: block; margin-top: calc(2 * var(--u)); padding-left: calc(24 * var(--u)); font-size: max(12.5px, calc(17 * var(--u))); line-height: calc(24 * var(--u)); color: var(--on-board); }

  .hold { position: absolute; z-index: 1; cursor: inherit; }
  .pin { --pin: max(22px, calc(30 * var(--u))); top: calc(-0.37 * var(--pin)); width: var(--pin); height: var(--pin); margin-left: calc(-0.5 * var(--pin)); border-radius: 50%; }
  .pin svg { display: block; width: 100%; height: 100%; overflow: visible; }
  .pin .under { fill: var(--art-s); }
  path.under { fill: none; stroke: var(--art-s); stroke-width: 3; stroke-linecap: round; }
  .head { fill: var(--art-e); }
  .c1 .head { fill: var(--ring-4); }
  .c2 .head { fill: var(--art-l); }
  .c3 .head { fill: var(--art-b); }
  .shine { fill: none; stroke: var(--art-w); stroke-width: 2.6; stroke-linecap: round; opacity: 0.6; }
  .tape { top: calc(-14 * var(--u)); width: calc(84 * var(--u)); height: calc(27 * var(--u)); margin-left: calc(-42 * var(--u)); rotate: var(--lean); }
  .tape i { display: block; height: 100%; background: color-mix(in oklab, var(--art-g) 62%, transparent); clip-path: polygon(0 0, 100% 0, 97% 20%, 100% 40%, 97% 60%, 100% 80%, 97% 100%, 3% 100%, 0 80%, 3% 60%, 0 40%, 3% 20%); }

  .x, .ask { position: absolute; z-index: 2; }
  .x { top: 7px; right: 7px; width: 28px; height: 28px; border-radius: 50%; display: grid; place-items: center; background: var(--card); color: var(--ink-soft); box-shadow: var(--shadow); opacity: 0; transition: opacity 150ms var(--ease-out); }
  .x svg { width: 12px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  .piece:hover > .x, .x:focus-visible { opacity: 1; }
  .held > .x { opacity: 0; }
  .ask { top: 8px; left: 50%; display: flex; gap: 6px; transform: translateX(-50%); }
  @media (max-width: 720px), (hover: none) { .x { opacity: 1; } .x::after { content: ""; position: absolute; inset: -8px; } } /* 44 px for a finger */
  @media (max-width: 720px) { .x { top: -5px; right: -5px; width: 24px; height: 24px; } .x::after { inset: -10px; } } /* beside the words, not on them */
</style>
