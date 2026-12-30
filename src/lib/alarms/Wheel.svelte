<!-- One number of a clock: turn it with the mouse wheel, pull it, press the number over or under it, type it, or use the arrow keys. Round at both ends. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { typed } from "./logic";

  let { value, max, label, onchange, onenter }: { value: number; max: number; label: string; onchange: (v: number) => void; onenter?: () => void } = $props();
  const two = (n: number) => String(n).padStart(2, "0"), round = (n: number) => ((n % (max + 1)) + max + 1) % (max + 1);
  let strip = $state<HTMLElement>(), box = $state<HTMLElement>(), field = $state<HTMLInputElement>();
  let text = $state(untrack(() => two(value)));
  let writes = false;
  $effect(() => { const v = value; if (!writes) text = two(v); });

  /** How high one number stands. */
  const step = () => (box ? box.clientHeight / 3 : 60);
  let glide: Animation | undefined;
  function go(by: number, from = by * step()) {
    onchange(round(value + by));
    writes = false;
    glide?.cancel();
    glide = strip?.animate({ transform: [`translateY(${from}px)`, "none"] }, { duration: 200, easing: "cubic-bezier(0.22, 1, 0.36, 1)" });
  }
  function keys(e: KeyboardEvent) {
    const by = { ArrowUp: 1, ArrowDown: -1, PageUp: 10, PageDown: -10 }[e.key];
    if (by) { e.preventDefault(); e.stopPropagation(); go(by, Math.sign(by) * step()); }
    else if (e.key === "Enter") { e.preventDefault(); onenter?.(); }
  }
  function types() {
    writes = true;
    text = text.replace(/\D/g, "").slice(-2);
    onchange(typed(text, max));
    // Two figures are a whole number: the cursor goes on to the next one.
    if (text.length === 2) { const all = [...(box?.closest(".wheels")?.querySelectorAll("input") ?? [])], next = all[all.indexOf(field!) + 1]; next?.focus(); }
  }

  // The wheel turns the number only when the page did not just scroll under the mouse.
  let sum = 0, scrolled = 0;
  function turns(node: HTMLElement) {
    const roll = (e: WheelEvent) => {
      if (e.ctrlKey || Date.now() - scrolled < 250) return;
      e.preventDefault();
      sum += e.deltaY;
      if (Math.abs(sum) < 40) return;
      go(sum > 0 ? 1 : -1);
      sum = 0;
    };
    const moved = () => (scrolled = Date.now());
    node.addEventListener("wheel", roll, { passive: false });
    addEventListener("scroll", moved, true);
    return { destroy: () => removeEventListener("scroll", moved, true) };
  }

  let y0 = 0, pulled = false, id = -1;
  const down = (e: PointerEvent) => { if (e.button) return; y0 = e.clientY; pulled = false; id = e.pointerId; };
  function move(e: PointerEvent) {
    if (e.pointerId !== id) return;
    const h = step();
    let d = e.clientY - y0;
    if (!pulled) { if (Math.abs(d) < 6) return; pulled = true; box!.setPointerCapture(id); field?.blur(); }
    glide?.cancel();
    while (Math.abs(d) >= h / 2) { const s = Math.sign(d); onchange(round(value - s)); y0 += s * h; d -= s * h; }
    strip!.style.transform = `translateY(${d}px)`;
  }
  function up(e: PointerEvent) {
    if (e.pointerId !== id) return;
    id = -1;
    if (!pulled) return;
    const from = strip!.style.transform;
    strip!.style.transform = "";
    glide = strip!.animate({ transform: [from || "none", "none"] }, { duration: 180, easing: "ease-out" });
  }
  /** A pull ends in a click on what lies under the hand: that one does nothing. */
  const click = (e: MouseEvent) => { if (pulled) { e.stopPropagation(); e.preventDefault(); pulled = false; } };
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="wheel" bind:this={box} use:turns onpointerdown={down} onpointermove={move} onpointerup={up} onpointercancel={up} onclickcapture={click}>
  <div class="strip" bind:this={strip}>
    <button type="button" class="by" tabindex="-1" aria-label="{label}, one less" onclick={() => go(-1)}>{two(round(value - 1))}</button>
    <input class="now" inputmode="numeric" autocomplete="off" role="spinbutton" aria-label={label} aria-valuenow={value} aria-valuemin="0" aria-valuemax={max} maxlength="3" bind:this={field} bind:value={text} oninput={types} onkeydown={keys}
      onfocus={(e) => e.currentTarget.select()} onblur={() => { writes = false; text = two(value); }} />
    <button type="button" class="by" tabindex="-1" aria-label="{label}, one more" onclick={() => go(1)}>{two(round(value + 1))}</button>
  </div>
</div>

<style>
  .wheel { position: relative; width: 1.24em; height: 2.7em; font: 400 1em/1 var(--serif-clock); font-size-adjust: none; font-variant-numeric: tabular-nums; touch-action: none; user-select: none; overflow: clip; overflow-clip-margin: 0; cursor: ns-resize; }
  .strip { display: grid; grid-template-rows: repeat(3, 1fr); height: 100%; }
  .by { display: grid; place-items: center; width: 100%; min-height: 0; padding: 0; font: inherit; font-size: 0.62em; color: inherit; opacity: 0.52; transition: opacity 140ms var(--ease-out); }
  @media (hover: hover) and (pointer: fine) { .by:hover { opacity: 0.85; } }
  .now { width: 100%; min-width: 0; height: 100%; padding: 0; border: 0; border-radius: 0.16em; background: none; font: inherit; color: inherit; text-align: center; letter-spacing: -0.02em; }
  @media (max-width: 720px) { .wheel .now.now { font-size: 1em !important; } } /* the app gives each field 16 px there */
  .now:focus-visible { outline: none; background: color-mix(in srgb, currentColor 10%, transparent); }
</style>
