<!-- The greeting of a real start. The window opens on the page's own colour, a soft light comes up, the words rise and the name is written.
     Then the greeting glides to its place on Overview, or on the morning page when that opens, and the page comes in round it.
     It is drawn in the letters of its place, so nothing changes when it lands. A press or a key shows the finished page at once. -->
<script lang="ts">
  import { greeting } from "$lib/calendar-time";
  import { prefs } from "$lib/prefs.svelte";
  import { morning } from "$lib/overview/morning-state.svelte";
  import { ALONE, GREET, alone, nameAt, way } from "./opening-logic";
  import { cardsIn, endOpening, opening } from "./opens.svelte";

  let { shown }: { shown: Promise<unknown> } = $props(); // the window is there
  const off = -((ALONE - 1) / 2) * 100, BIG = `translate(${off}%, ${off}%) scale(${ALONE})`; // bigger round its middle, while the move counts from its corner
  const words = `${greeting(new Date().getHours())},`.split(" ");
  let h1 = $state<HTMLElement>(), glow = $state<HTMLElement>(), ground = $state<HTMLElement>();
  const OUT = "cubic-bezier(0.22, 1, 0.36, 1)", SOFT = "cubic-bezier(0.65, 0, 0.2, 1)";
  let to: HTMLElement | null = null;
  const place = () => document.querySelector<HTMLElement>(morning.open ? ".morning h1" : "main.main h1");

  $effect(() => {
    const el = h1;
    if (!el) return;
    let here = true;
    (async () => {
      await shown;
      if (!here) return;
      if (!place()) return endOpening();
      const fill = "both" as const, parts = [...el.querySelectorAll<HTMLElement>(".w")], name = el.querySelector<HTMLElement>(".n")!;
      el.style.opacity = "1";
      ground?.animate([{ opacity: 0.99 }, { opacity: 0 }], { duration: 900, delay: 80, easing: SOFT, fill }); // the wallpaper comes out of it, so nobody sees it arrive
      glow?.animate([{ opacity: 0, transform: "scale(0.55)" }, { opacity: 1, transform: "scale(1)" }], { duration: alone(parts.length), easing: OUT, fill });
      parts.forEach((w, i) => w.animate([{ opacity: 0, transform: "translateY(0.55em)" }, { opacity: 1, transform: "none" }], { duration: GREET.word, delay: i * GREET.gap, easing: OUT, fill }));
      name.animate([{ clipPath: "inset(-30% 110% -30% -10%)" }, { clipPath: "inset(-30% -10% -30% -10%)" }], { duration: GREET.name, delay: nameAt(parts.length), easing: SOFT, fill });
      await el.animate([{ transform: BIG }, { transform: BIG }], { duration: alone(parts.length), fill }).finished;
      to = here ? place() : null;
      if (!to) return here ? endOpening() : undefined;
      cardsIn();
      glow?.animate([{ opacity: 1, transform: "scale(1)" }, { opacity: 0, transform: "scale(1.7)" }], { duration: GREET.glide, easing: OUT, fill });
      // Measured without the size it has now: the move ends in the page's own letters.
      const from = el.parentElement!.getBoundingClientRect(), at = to.getBoundingClientRect();
      const move = el.animate([{ transform: BIG }, { transform: way(from, at) }], { duration: GREET.glide, easing: SOFT, fill });
      await move.finished;
      if (!here) return;
      to.style.opacity = "1"; // it takes over from here
      el.style.visibility = "hidden";
      await el.animate([{ opacity: 1 }, { opacity: 1 }], GREET.last - GREET.glide).finished; // the last cards
      if (here) endOpening();
    })().catch(() => {}); // cancelled with the element
    return () => { here = false; for (const a of [...el.getAnimations({ subtree: true }), ...(glow?.getAnimations() ?? []), ...(ground?.getAnimations() ?? [])]) a.cancel(); if (to) to.style.opacity = ""; };
  });

  // Until the page is there a press reaches nothing: what is under it cannot be seen yet. A key keeps its use.
  let over = $state(false);
  function stop(e: Event) {
    if (opening.at && morning.open && e.type === "keydown") { e.stopImmediatePropagation(); e.preventDefault(); } // or the same key would close the morning page too
    if (opening.at === "alone" && e.type === "pointerdown") { over = true; setTimeout(() => (over = false), 400); }
    endOpening();
  }
</script>

<svelte:window onpointerdowncapture={stop} onkeydowncapture={stop} onclickcapture={() => setTimeout(() => (over = false))} />
{#if opening.at}
  <div class="opening" class:through={opening.at === "in"} aria-hidden="true"><div class="ground" bind:this={ground}></div><div class="glow" bind:this={glow}></div><div class="at"><h1 bind:this={h1}>{#each words as w, i (i)}<span class="w">{w}</span>{" "}{/each}<span class="serif-i n">{prefs.name || "friend"}</span></h1></div></div>
{:else if over}<div class="opening"></div>{/if}

<style>
  .opening { position: fixed; inset: 0; z-index: 70; display: grid; place-content: center; }
  .ground { position: absolute; inset: 0; background: var(--bg); opacity: 0.99; } /* not 1: what lies under it would not be drawn ahead */
  .glow { position: absolute; left: 50%; top: 50%; width: 110vmin; height: 70vmin; margin: -35vmin 0 0 -55vmin; opacity: 0; background: radial-gradient(closest-side, color-mix(in oklab, var(--accent) 24%, transparent), color-mix(in oklab, var(--accent) 9%, transparent) 55%, transparent); }
  .at { position: relative; }
  .w, .n { display: inline-block; } /* each has a move of its own */
  .through { pointer-events: none; }
  h1 { margin: 0; font-size: 44px; font-weight: 600; letter-spacing: -0.025em; line-height: 1.1; white-space: nowrap; opacity: 0; transform-origin: 0 0; } /* as on Overview, so the move lands exactly */
  h1 .serif-i { font-size: 52px; color: var(--accent); letter-spacing: 0; }
</style>
