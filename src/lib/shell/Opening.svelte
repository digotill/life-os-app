<!-- The greeting of a real start. The window opens on the wallpaper, and that never changes. The words rise and the name is written, then the
     greeting glides to its place on Overview. Once it has landed, and only then, the page comes to be seen in a circle that grows from it: the
     circle of light and dark (theme.svelte.ts).
     It is drawn in the letters of its place, so nothing changes when it lands. A press or a key shows the finished page at once. -->
<script lang="ts">
  import { greeting } from "$lib/calendar-time";
  import { prefs } from "$lib/prefs.svelte";
  import { ALONE, GREET, alone, nameAt, way } from "./opening-logic";
  import { reveal, standNow } from "$lib/theme.svelte";
  import { endOpening, opening, pageIn } from "./opens.svelte";

  let { shown }: { shown: Promise<unknown> } = $props(); // the window is there
  const off = -((ALONE - 1) / 2) * 100, BIG = `translate(${off}%, ${off}%) scale(${ALONE})`; // bigger round its middle, while the move counts from its corner
  const words = `${greeting(new Date().getHours())},`.split(" ");
  let h1 = $state<HTMLElement>();
  const OUT = "cubic-bezier(0.22, 1, 0.36, 1)", SOFT = "cubic-bezier(0.65, 0, 0.2, 1)";
  let grows = false; // the circle is on its way
  const place = () => document.querySelector<HTMLElement>("main.main h1");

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
      parts.forEach((w, i) => w.animate([{ opacity: 0, transform: "translateY(0.55em)" }, { opacity: 1, transform: "none" }], { duration: GREET.word, delay: i * GREET.gap, easing: OUT, fill }));
      name.animate([{ clipPath: "inset(-60% 140% -60% -40%)" }, { clipPath: "inset(-60% -40% -60% -40%)" }], { duration: GREET.name, delay: nameAt(parts.length), easing: SOFT, fill }); // wide of the letters: they have a soft light round them
      await el.animate([{ transform: BIG }, { transform: BIG }], { duration: alone(parts.length), fill }).finished;
      const to = here ? place() : null;
      if (!to) return here ? endOpening() : undefined;
      // Measured without the size it has now: the move ends in the page's own letters.
      const from = el.parentElement!.getBoundingClientRect(), at = to.getBoundingClientRect();
      const move = el.animate([{ transform: BIG }, { transform: way(from, at) }], { duration: GREET.glide, easing: SOFT, fill });
      await move.finished;
      if (!here) return;
      grows = true;
      await reveal(() => { pageIn(); el.style.visibility = "hidden"; }, [at.left + (from.width * at.height) / from.height / 2, at.top + at.height / 2]); // the greeting of the page takes over in the same place
      grows = false;
      if (here) endOpening();
    })().catch(() => {}); // cancelled with the element
    return () => { here = false; for (const a of el.getAnimations({ subtree: true })) a.cancel(); if (grows) standNow(); };
  });

  // Until the page is there a press reaches nothing: what is under it cannot be seen yet. A key keeps its use.
  let over = $state(false);
  function stop(e: Event) {
    if (opening.at === "alone" && e.type === "pointerdown") { over = true; setTimeout(() => (over = false), 400); }
    endOpening();
  }
</script>

<svelte:window onpointerdowncapture={stop} onkeydowncapture={stop} onclickcapture={() => setTimeout(() => (over = false))} />
{#if opening.at}
  <div class="opening" class:through={opening.at === "in"} aria-hidden="true"><div class="at"><h1 bind:this={h1}>{#each words as w, i (i)}<span class="w">{w}</span>{" "}{/each}<span class="serif-i n">{prefs.name || "friend"}</span></h1></div></div>
{:else if over}<div class="opening"></div>{/if}

<style>
  .opening { position: fixed; inset: 0; z-index: 70; display: grid; place-content: center; }
  .at { position: relative; }
  .w, .n { display: inline-block; } /* each has a move of its own */
  .through { pointer-events: none; }
  h1 { margin: 0; font-size: 44px; font-weight: 600; letter-spacing: -0.025em; line-height: 1.1; white-space: nowrap; opacity: 0; transform-origin: 0 0; } /* as on Overview, so the move lands exactly */
  h1 .serif-i { font-size: 52px; color: var(--accent); letter-spacing: 0; }
</style>
