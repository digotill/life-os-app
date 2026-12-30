<!-- The steps of a routine while it is edited: each in a field, with a handle to drag it by. With the keyboard: hold Alt on the handle and
     press Up or Down. While one is dragged the order lives here, and it is saved once, when it is let go. As shopping/Things.svelte. -->
<script lang="ts">
  import { flushSync, tick } from "svelte";
  import { flip } from "svelte/animate";
  import { oneClick } from "$lib/run";
  import { buzz } from "$lib/ui/touch";

  let { steps, onrename, onremove, onmove }: { steps: string[]; onrename: (old: string, e: Event) => void; onremove: (s: string) => void; /** the step at `from` goes to place `to` */ onmove: (from: number, to: number) => void } = $props();
  let box = $state<HTMLElement>(), live = $state.raw<string[] | null>(null), drag = $state(""), dy = $state(0);
  let py = 0, grabAt = 0;
  /** A step written twice by hand gets its place in its key. */
  const ids = $derived(steps.map((s, i) => (steps.indexOf(s) === i ? s : `${s}\n${i}`)));
  const shown = $derived(live ?? ids);
  const rows = () => [...(box?.querySelectorAll<HTMLElement>("[data-row]") ?? [])];
  const put = (list: string[], from: number, to: number) => { const l = [...list]; l.splice(to, 0, ...l.splice(from, 1)); return l; };
  function follow() {
    const all = rows(), el = all.find((r) => r.dataset.row === drag), end = all.at(-1);
    if (el && end) dy = Math.min(Math.max(py - grabAt, all[0].offsetTop), end.offsetTop + end.offsetHeight - el.offsetHeight) - el.offsetTop;
  }
  function grab(e: PointerEvent, i: number) {
    if (e.button !== 0 || !box || drag) return;
    if (e.pointerType === "touch") buzz();
    flushSync(() => (document.activeElement as HTMLElement | null)?.blur()); // words being typed are the step's name before it moves
    live = [...ids];
    drag = live[i];
    py = e.clientY - box.getBoundingClientRect().top;
    grabAt = py - (rows()[i]?.offsetTop ?? 0);
    dy = 0;
    for (const [t, f] of EVENTS) window.addEventListener(t, f as EventListener);
  }
  function over(e: PointerEvent) {
    if (!drag || !box || !live) return;
    py = e.clientY - box.getBoundingClientRect().top;
    const from = live.indexOf(drag), above = rows().findLastIndex((r) => r.dataset.row !== drag && py > r.offsetTop + r.offsetHeight / 2), to = above < from ? above + 1 : above;
    follow();
    if (to !== from) { live = put(live, from, to); tick().then(follow); }
  }
  function end(keep: boolean) {
    for (const [t, f] of EVENTS) window.removeEventListener(t, f as EventListener);
    const from = ids.indexOf(drag), to = live?.indexOf(drag) ?? -1;
    drag = ""; dy = 0;
    if (keep && from >= 0 && to >= 0 && to !== from) onmove(from, to);
    live = null;
  }
  const drop = () => end(true), stop = () => end(false), esc = (e: KeyboardEvent) => { if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); stop(); } };
  const EVENTS = [["pointermove", over], ["pointerup", drop], ["pointercancel", stop], ["blur", stop], ["keydown", esc]] as const;
  $effect(() => stop); // taken off the page in the middle of a drag
  function nudge(e: KeyboardEvent, i: number) {
    if (!e.altKey || (e.key !== "ArrowUp" && e.key !== "ArrowDown")) return;
    e.preventDefault();
    const to = i + (e.key === "ArrowUp" ? -1 : 1);
    if (to < 0 || to >= ids.length) return;
    nudged = ids[i];
    onmove(i, to);
  }
  // A button that moves in the page lets go of the keyboard. The list also comes from the file a moment later, maybe one step behind a quick second press.
  let nudged = "";
  $effect(() => {
    const at = shown.indexOf(nudged);
    if (nudged && at >= 0 && (document.activeElement ?? document.body) === document.body) rows()[at]?.querySelector<HTMLElement>(".grip")?.focus();
  });
</script>

<svelte:window onpointerdown={() => (nudged = "")} />

<div class="edit" bind:this={box}>
  {#each shown as id, i (id)}
    {@const s = id.split("\n")[0]}
    <div class="step" data-row={id} class:drag={drag === id} style:transform={drag === id ? `translateY(${dy}px)` : null} animate:flip={{ duration: drag === id ? 0 : 200 }}>
      <button class="grip" aria-label="Move {s}. Hold Alt and press Up or Down" onpointerdown={(e) => grab(e, i)} onkeydown={(e) => nudge(e, i)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 4h6M5 8h6M5 12h6" /></svg></button>
      <input class="field" value={s} aria-label="Step: {s}" onchange={(e) => onrename(s, e)} />
      <button class="x" aria-label="Delete {s}" onclick={oneClick(() => onremove(s))}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 5l6 6M11 5l-6 6" /></svg></button>
    </div>
  {/each}
</div>

<style>
  .edit { position: relative; }
  .step { position: relative; display: flex; align-items: center; gap: 8px; min-height: 46px; border-bottom: 1px solid color-mix(in srgb, var(--on) 22%, transparent); }
  .drag { z-index: 2; border-color: transparent; }
  .drag .field { box-shadow: var(--shadow-float); }
  .field { flex: 1; min-width: 0; font-size: 15.5px; color: var(--ink); }
  .grip { flex: none; display: grid; place-items: center; width: 28px; height: 44px; margin: 0 -4px 0 -8px; border-radius: 8px; color: inherit; cursor: grab; touch-action: none; }
  .grip:active { cursor: grabbing; }
  .x { flex: none; display: grid; place-items: center; min-width: 36px; height: 36px; border-radius: 999px; color: inherit; }
  svg { width: 13px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  .grip svg { width: 16px; }
  @media (max-width: 720px) { .field { min-height: 44px; } .x { min-width: 44px; height: 44px; } .grip { width: 44px; margin: 0 -8px 0 -14px; } }
</style>
