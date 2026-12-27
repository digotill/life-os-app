<!-- The scroll bar of a long wall of pictures. While it is pulled, turned with the wheel or moved by keys, the month and the year of the
     pictures on the screen stand beside it, when the page gives them (`says`). On a phone it shows while the page moves, and goes again. While it is held the wall keeps its
     length (`data-pulled`, read by Justified). -->
<script lang="ts">
  import { here, leaves } from "$lib/shell/keep.svelte";
  import { barAt, scrollFor } from "./lib-logic";
  import { read } from "./read";

  let { wall, says }: { /** the pictures: the page that scrolls is around them */ wall?: HTMLElement; says?: string } = $props();
  let pane = $state<HTMLElement>(), track = $state<HTMLElement>();
  let top = $state(0), page = $state(0), screen = $state(0), long = $state(0); // px
  let used = $state(false), moving = $state(false);
  const mine = here();
  let calm: ReturnType<typeof setTimeout>, still: ReturnType<typeof setTimeout>;
  const bar = $derived(barAt(top, page, screen, long));

  function measure() { if (!pane || !track) return; top = pane.scrollTop; page = pane.scrollHeight; screen = pane.clientHeight; long = track.clientHeight; }
  const soon = () => read(measure);
  $effect(() => {
    if (!wall || !track) return;
    void mine?.moved; // the page went to the other half: its box is another one
    let p = wall.parentElement;
    while (p && !/(auto|scroll)/.test(getComputedStyle(p).overflowY)) p = p.parentElement;
    const at = (pane = p ?? document.documentElement);
    const scrolled = () => { top = at.scrollTop; moving = true; clearTimeout(still); still = setTimeout(() => (moving = false), 1200); };
    // The wall grows when its pictures arrive. Only then the sizes are read: in a scroll the wall is being built, and to ask for them laid all of it out once more.
    const ro = new ResizeObserver(soon);
    ro.observe(wall); ro.observe(at); ro.observe(track);
    at.addEventListener("scroll", scrolled, { passive: true });
    measure();
    return () => { ro.disconnect(); at.removeEventListener("scroll", scrolled); read(measure)(); clearTimeout(still); clearTimeout(calm); used = moving = false; delete at.dataset.pulled; };
  });

  /** The words stay a moment after the last pull. */
  function use(ms = 700) { used = true; clearTimeout(calm); if (ms) calm = setTimeout(() => (used = false), ms); }
  let held: { id: number; from: number } | undefined; // from: where in the bar it is held
  function down(e: PointerEvent) {
    if (e.button || !bar || !track) return;
    e.preventDefault();
    const y = e.clientY - track.getBoundingClientRect().top;
    held = { id: e.pointerId, from: y >= bar.y && y <= bar.y + bar.h ? y - bar.y : bar.h / 2 };
    track.setPointerCapture(e.pointerId);
    if (pane) pane.dataset.pulled = "";
    use(0);
    move(e);
  }
  function move(e: PointerEvent) {
    if (held?.id !== e.pointerId || !bar || !track || !pane) return;
    pane.scrollTop = scrollFor(e.clientY - track.getBoundingClientRect().top - held.from, bar.h, page, screen, long); // the bar follows in the same frame, by the scroll it makes
  }
  function free() { held = undefined; delete pane?.dataset.pulled; use(); }
  function up(e: PointerEvent) { if (held?.id === e.pointerId) { free(); if (e.pointerType !== "touch") aside(); } }
  leaves(() => { if (held) free(); }); // the page goes from under the hand, and other pages scroll in the same box
  // The bar is not in the box that scrolls, so the browser scrolls nothing for a wheel or two fingers over it. After a pull the pointer
  // still lies there: the bar lets them through to the pictures until the pointer moves, and the page scrolls as smoothly as anywhere.
  let through = $state(false);
  function aside() { through = true; addEventListener("pointermove", back); }
  function back(e: PointerEvent) { if (e.pointerType === "touch") return; through = false; removeEventListener("pointermove", back); } // a finger elsewhere is not the pointer
  $effect(() => () => removeEventListener("pointermove", back));
  function wheel(e: WheelEvent) { if (e.ctrlKey || !pane) return; pane.scrollTop += e.deltaMode ? e.deltaY * 40 : e.deltaY; use(); aside(); }
  function key(e: KeyboardEvent) {
    const by = { ArrowDown: 0.5, ArrowUp: -0.5, PageDown: 4, PageUp: -4 }[e.key];
    if (!pane || (by === undefined && e.key !== "Home" && e.key !== "End")) return;
    e.preventDefault(); e.stopPropagation();
    pane.scrollTop = by === undefined ? (e.key === "Home" ? 0 : pane.scrollHeight) : pane.scrollTop + by * pane.clientHeight;
    use(1500);
  }
</script>

<!-- svelte-ignore a11y_role_supports_aria_props -->
<div class="timebar" class:none={!bar} class:used class:through class:moving={moving || used} bind:this={track} role="scrollbar" tabindex={bar ? 0 : -1} aria-label={says === undefined ? "Scroll" : "Scroll through time"} aria-controls="wall-of-pictures" aria-orientation="vertical"
  aria-valuemin={0} aria-valuemax={100} aria-valuenow={bar ? Math.round(bar.part * 100) : 0} aria-valuetext={says}
  onpointerdown={down} onpointermove={move} onpointerup={up} onpointercancel={up} onwheel={wheel} onkeydown={key}>
  {#if bar}
    <div class="held" style:height="{bar.h}px" style:transform="translateY({bar.y}px)">
      <span class="thumb"></span>
      {#if says !== undefined}<span class="says float" aria-hidden="true">{says}</span>{/if}
    </div>
  {/if}
</div>

<style>
  .timebar { position: fixed; z-index: 6; top: max(96px, var(--foot, 0px) + 16px); bottom: 20px; right: 0; width: 26px; touch-action: none; border-radius: 13px; }
  :global(.duo) .timebar { top: calc(var(--top) + 30px); } /* clear of the tabs of its half */
  .none { visibility: hidden; }
  .through { pointer-events: none; }
  .held { position: relative; }
  .thumb { position: absolute; inset: 0 8px 0 10px; border-radius: 999px; background: var(--ink-faint); opacity: 0.55; transition: opacity 130ms var(--ease-out), transform 130ms var(--ease-out); }
  .timebar:hover .thumb, .used .thumb { opacity: 1; transform: scaleX(1.5); }
  .says { position: absolute; right: 34px; top: 50%; padding: 7px 14px; border-radius: 999px; font-size: 14.5px; font-weight: 600; white-space: nowrap; font-variant-numeric: tabular-nums; opacity: 0; transform: translate(6px, -50%); transition: opacity 130ms var(--ease-out), transform 130ms var(--ease-out); pointer-events: none; }
  .used .says { opacity: 1; transform: translate(0, -50%); }
  @media (max-width: 720px) {
    .timebar { top: calc(64px + env(safe-area-inset-top)); bottom: var(--bottom, 44px); width: 32px; pointer-events: none; opacity: 0; transition: opacity 200ms var(--ease-out); }
    .timebar.moving { opacity: 1; }
    .timebar.moving .held { pointer-events: auto; }
    .thumb { inset: 0 5px 0 21px; background: var(--ink-soft); opacity: 0.9; }
  }
</style>
