<!-- This PC: how much of the processor, the graphics and the memory is in use, and how warm the laptop is, if Windows says so without administrator rights. Numbers only, no lines and no bars, so a still page stays still.
     It asks every five seconds and only while somebody can see it; Rust answers nothing for a window behind others, and forgets the rest soon after.
     "Edit" on Overview takes the card out, and then nothing is asked at all. A press opens PC > Activity. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { idle } from "$lib/idle/away.svelte";
  import { percent } from "$lib/pc/activity-logic";
  import { remember } from "$lib/remember";
  import { whileShown } from "$lib/shell/keep.svelte";
  import { quiet } from "$lib/warm";

  type Pulse = { cpu: number; mem: number; gpu: number | null; warm: number | null };
  const was = remember("overview.pc", () => ({ n }));
  let n: Pulse | null = $state.raw(was.n ?? null);

  const look = () => { if (!document.hidden && !idle.open) invoke<Pulse | null>("activity_pulse").then((p) => { if (p) n = p; }, () => (n = null)); };
  whileShown(() => {
    let gone = false, t: ReturnType<typeof setInterval> | undefined;
    quiet().then(() => { if (!gone) { look(); t = setInterval(look, 5000); } }); // never in the opening, nor in a scroll
    return () => { gone = true; clearInterval(t); };
  });

  const parts = $derived([["Processor", n?.cpu], ["Graphics", n?.gpu], ["Memory", n?.mem]] as const);
</script>

<a class="card pc" href="/pc/activity" aria-label="This PC, open Activity">
  <h2>This PC</h2>
  {#each parts as [name, v] (name)}<span><b>{v == null ? "–" : percent(v)}</b>{name}</span>{/each}
  {#if n?.warm != null}<span><b>{Math.round(n.warm)}°C</b>Laptop</span>{/if}
</a>

<style>
  .pc { container-type: inline-size; display: flex; flex-wrap: wrap; align-items: center; gap: 2px 12px; padding: 12px 22px; color: inherit; text-decoration: none; }
  h2 { flex: 1; margin: 0; font-size: 16px; font-weight: 700; white-space: nowrap; }
  span { display: grid; min-width: 50px; text-align: right; font-size: 13px; color: var(--ink-soft); }
  b { font-size: 18px; line-height: 1.25; color: var(--ink); font-variant-numeric: tabular-nums; }
  @container (max-width: 385px) { h2 { flex-basis: 100%; } span { flex: 1; text-align: left; } } /* a narrow window: the name goes on top, or the last number leaves the card */
  @media (max-width: 720px) { .pc { padding: 12px 16px; flex-wrap: wrap; } h2 { flex-basis: 100%; } span { flex: 1; min-width: 0; text-align: left; } }
</style>
