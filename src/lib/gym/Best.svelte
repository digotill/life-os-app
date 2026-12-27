<!-- The best set of a lift, at the right of its name. A set that beats it flies up from its row and pushes the old best out;
     when it is unticked it flies home. Each press starts from what is on screen, so it can turn round halfway. -->
<script module lang="ts">
  const made = new Map<string, { duration: number; easing: string }>();
  /** A spring as an easing. `k` is how stiff it is, `z` how calm: under 1 it goes a little past its place and comes back. */
  function spring(k: number, z: number) {
    let s = made.get(`${k} ${z}`);
    if (!s) {
      const w = Math.sqrt(k), d = w * Math.sqrt(Math.max(1e-6, 1 - z * z)), end = 6.2 / (z * w), n = Math.ceil(end * 60);
      const left = (t: number) => Math.exp(-z * w * t) * (Math.cos(d * t) + ((z * w) / d) * Math.sin(d * t));
      made.set(`${k} ${z}`, (s = { duration: end * 1000, easing: `linear(${Array.from({ length: n + 1 }, (_, i) => (i === n ? 1 : 1 - left((i / n) * end)).toFixed(4)).join()})` }));
    }
    return s;
  }
  type Move = [part: string, k: number, z: number, delay: number];
  // The part, its spring and when it starts: first the weight leaves its row, then the old best goes, then the gold fills.
  const ON: Move[] = [[".fx", 300, 0.95, 60], [".fy", 190, 0.8, 60], [".dark", 520, 1, 235], [".was", 520, 0.9, 235], [".a", 240, 1, 260], [".full", 320, 1, 250], [".nb", 320, 1, 250]];
  const OFF: Move[] = [[".fx", 340, 1, 0], [".fy", 340, 1, 0], [".dark", 900, 1, 0], [".was", 380, 0.8, 90], [".a", 240, 1, 0], [".full", 900, 1, 0], [".nb", 900, 1, 0]];
</script>

<script lang="ts">
  import { untrack } from "svelte";

  let { old, now, from }: { old: string; /** the set that beats it, "" when none does */ now: string; /** where that set stands */ from: () => Element | null | undefined } = $props();
  let pill: HTMLElement;
  // svelte-ignore state_referenced_locally
  let text = $state(now); // stays while it flies home
  // svelte-ignore state_referenced_locally
  const start = now; // a workout that is opened again shows its record at once
  let was = start; // what the pill shows

  $effect(() => { const n = now; untrack(() => turn(n)); });
  function turn(n: string) {
    if (n === was) return;
    const on = !!n, parts = (on ? ON : OFF).map(([q, ...m]) => ({ el: pill.querySelector<HTMLElement>(q)!, m }));
    const again = on && !!was; // a second set beats the first: its weight flies up too
    was = n;
    if (on) text = n;
    const seen = parts.map(({ el }) => { const c = getComputedStyle(el); return { transform: c.transform, opacity: c.opacity }; });
    const flying = Number(seen[1].opacity) > 0.01 && !again;
    for (const { el } of parts) for (const a of el.getAnimations()) a.cancel();
    for (const a of pill.getAnimations()) a.cancel();
    pill.classList.toggle("on", on);
    // How far the row of the set is from the place in the pill.
    const row = from()?.getBoundingClientRect(), place = pill.querySelector(".fx")!.getBoundingClientRect();
    const x = row ? `translateX(${row.left - place.left}px)` : "none", y = row ? `translateY(${row.top - place.top}px)` : "none";
    parts.forEach(({ el, m: [k, z, delay] }, i) => {
      const c = getComputedStyle(el), to = { transform: c.transform, opacity: c.opacity }, at = { ...seen[i] };
      const home = i === 0 ? x : i === 1 ? y : "";
      if (home && on && !flying) at.transform = home;
      if (home && !on) to.transform = home;
      el.animate({ transform: [at.transform, to.transform] }, { ...spring(k, z), delay, fill: "backwards" });
      const fast = i === 1 ? (on ? spring(2600, 1) : spring(900, 1)) : spring(k, z);
      el.animate({ opacity: [again && i === 1 ? "0" : at.opacity, to.opacity] }, { ...fast, delay, fill: "backwards" });
    });
    if (on) pill.animate([{ transform: "none" }, { transform: "translateY(-2px) scale(1.055)", offset: 0.22 }, { transform: "scale(0.99)", offset: 0.55 }, { transform: "none" }], { duration: 420, delay: 270 });
  }
</script>

<span class="best" class:on={!!start} bind:this={pill} role="img" aria-label={now ? `New best: ${now}` : `Best: ${old}`}>
  <i class="full"></i>
  <span class="a">Best <span class="was">{old}</span></span>
  <span class="nw"><span class="nb">Best</span> <span class="fx"><span class="fy">{text || old}<span class="dark">{text || old}</span></span></span></span>
</span>

<style>
  .best { position: relative; z-index: 2; flex: none; display: inline-grid; place-items: center; min-height: 34px; padding: 0 14px; border-radius: 99px; background: color-mix(in oklab, var(--gold) 20%, var(--card)); font-size: 14.5px; font-weight: 700; font-variant-numeric: tabular-nums; white-space: nowrap; }
  .best > span { position: relative; grid-area: 1 / 1; }
  .full { position: absolute; inset: 0; border-radius: inherit; background: var(--gold); }
  .nw { color: var(--gold-ink); }
  .was, .nb, .fx, .fy { display: inline-block; }
  .fy { position: relative; }
  .dark { position: absolute; inset: 0; color: var(--ink); }
  /* At rest: the old best, or the new one. */
  .full, .nb, .fy { opacity: 0; }
  .on :is(.full, .nb, .fy) { opacity: 1; }
  .on :is(.a, .dark, .was) { opacity: 0; }
  .on .was { transform: translateY(-26px); }
</style>
