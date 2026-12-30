<!-- Travel, under its title: the country this laptop is in. When it is another one than before, a card asks if there should be a trip for it. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { slide } from "svelte/transition";
  import { badDay, dateField } from "$lib/ui/DatePop.svelte";
  import Problem from "$lib/ui/Problem.svelte";
  import { plus } from "$lib/plan-logic";
  import { prefs } from "$lib/prefs.svelte";
  import { here, lookHere, mayLook, seenHere, shutOut, toWindows } from "./here.svelte";
  import { bare, moveOf } from "./here-logic";
  import { createTrip, setPlace, setTrip, type Trip } from "./life";

  let { away, home, today, onmade }: { /** the trip that runs */ away?: Trip; /** the town at home */ home: string; today: string; /** the files were changed; the new trip, if there is one */ onmade: (file?: string) => unknown } = $props();
  const look = () => void lookHere();
  $effect(() => { untrack(look); window.addEventListener("focus", look); return () => window.removeEventListener("focus", look); });

  const h = $derived(here.now);
  let move = $state<"" | "trip" | "home">("");
  let name = $state(""), until = $state(""), busy = $state(false), problem = $state(""), form = $state<HTMLElement>();
  // The trip that runs may be the one to this country: then nothing is asked.
  $effect(() => {
    const now = h, at = away?.place || away?.name || "", town = home;
    if (!now?.was) { move = ""; return; }
    let old = false;
    Promise.all([at, town].map((t) => (t ? invoke<string>("here_of", { town: t }).catch(() => "") : ""))).then(([trip, mine]) => {
      if (old) return;
      const next = moveOf(now, trip, mine);
      if (next === "known") return void seenHere().catch(() => {});
      if (!move) name = now.town || bare(now.country);
      move = next;
    });
    return () => { old = true; };
  });

  const act = async (f: () => Promise<unknown>) => {
    if (busy) return;
    busy = true;
    try { await f(); problem = ""; } catch (e) { problem = String(e); }
    busy = false;
  };
  const make = (e: SubmitEvent) => {
    e.preventDefault();
    if (!name.trim() || badDay(form)) return;
    void act(async () => {
      const file = await createTrip(name.trim(), today, until), town = h?.town;
      if (town) await setPlace(file, town).catch(() => {}); // the trip is there: a missing town is no reason to make it again
      await seenHere();
      await onmade(file);
    });
  };
  const end = (t: Trip) => act(async () => { await setTrip(t.file, { name: t.name, from: t.from, to: plus(today, -1) < t.from ? t.from : plus(today, -1) }, { name: t.name, from: t.from, to: t.to }); await seenHere(); await onmade(); });
</script>

<p class="now" aria-live="polite">
  {#if h?.country}
    <span>You are in <b>{h.town ? `${h.town}, ${bare(h.country)}` : h.country}</b></span>
    {#if shutOut()}<span class="how">Only by the clock, as Windows gives no location to apps.</span><button class="link" onclick={() => toWindows().catch((e) => (problem = String(e)))}>Turn it on in Windows</button>
    {:else if h.by === "clock"}<span class="how">by this laptop's clock</span>{#if !prefs.position && !here.looks}<button class="link" onclick={() => mayLook(true).catch((e) => (problem = String(e)))}>Use its position</button>{/if}{/if}
  {/if}
</p>

{#if h?.was && move}
  <section class="card moved" transition:slide={{ duration: 220 }} aria-label="You are in another country">
    {#if move === "home"}
      <p><b>You are not in {h.was} any more.</b> Welcome back to {h.country}.</p>
      <div class="acts">{#if away}{@const t = away}<button class="btn pri" disabled={busy} onclick={() => end(t)}>End the trip {t.name}</button>{/if}<button class="btn" class:pri={!away} disabled={busy} onclick={() => act(seenHere)}>{away ? "Leave it open" : "Thanks"}</button></div>
    {:else}
      <p><b>You are not in {h.was} any more.</b> Shall I make a travel plan for {h.country}?</p>
      <form bind:this={form} onsubmit={make}>
        <input class="field grow" bind:value={name} aria-label="Name of the trip" />
        <label>How long are you staying? Until <input class="field" data-date use:dateField={[until, (v) => (until = v), today]} aria-label="Until" /></label>
        <span class="acts"><button class="btn pri" disabled={busy || !name.trim()}>Make the trip</button><button type="button" class="btn" disabled={busy} onclick={() => act(seenHere)}>Not now</button></span>
      </form>
    {/if}
  </section>
{/if}
<Problem text={problem} />

<style>
  /* Its line is there before the answer, so nothing below moves when it comes. */
  .now { display: flex; flex-wrap: wrap; align-items: baseline; gap: 2px 10px; min-height: 30px; margin: -8px 0 0; font-size: 17px; color: var(--ink-soft); }
  .now b { color: var(--ink); }
  .how { font-size: 14px; }
  .link { padding: 4px 2px; border-radius: 6px; font-size: 14px; color: var(--ink-soft); text-decoration: underline; text-underline-offset: 3px; }
  .moved { margin-top: 14px; padding: 16px 18px; display: grid; grid-template-columns: minmax(0, 1fr); gap: 12px; }
  .moved p { margin: 0; font-size: 17px; line-height: 1.4; }
  form, .acts, label { display: flex; flex-wrap: wrap; align-items: center; gap: 10px; }
  label { color: var(--ink-soft); }
  .grow { flex: 1 1 200px; min-width: 0; }
  @media (hover: hover) and (pointer: fine) { .link:hover { color: var(--ink); } }
  @media (max-width: 720px) {
    .now { margin-top: 0; }
    .link { min-height: 44px; }
    .field { min-height: 44px; font-size: 16px; }
    label, .grow { flex: 1 1 100%; }
  }
</style>
