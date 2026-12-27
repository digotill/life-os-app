<!-- Focus: a timer, a calm sound and the minutes of this week. The clock itself lives in $lib/focus.svelte.ts, so it runs on other pages. -->
<script lang="ts">
  import { untrack } from "svelte";
  import HeadArt from "$lib/art/HeadArt.svelte";
  import { focus } from "$lib/focus.svelte";
  import { link } from "$lib/link/link.svelte";
  import { fmtDate } from "$lib/fmt";
  import { focusLog } from "$lib/plan";
  import { ymd, type Session } from "$lib/plan-logic";
  import { remember } from "$lib/remember";
  import Glide from "$lib/ui/Glide.svelte";
  import { leaves } from "$lib/shell/keep.svelte";
  import { change, drop, lift } from "./flight";
  import Music from "./Music.svelte";
  import Week from "./Week.svelte";

  // ---- The log ----

  const kept: { log?: Session[] } = remember("focus", () => ({ log })); // a second visit shows full at once
  let log = $state.raw<Session[]>(kept.log ?? []);
  let loaded = $state(!!kept.log);
  let problem = $state("");
  let today = $state(ymd(new Date()));
  let landed: Promise<void> | undefined; // new minutes count when they have fallen into today's bar

  async function load() {
    today = ymd(new Date());
    try {
      const next = await focusLog();
      await landed;
      log = next;
      problem = "";
    } catch (e) { problem = String(e); }
    loaded = true;
  }
  $effect(() => { focus.saved; load(); });
  $effect(() => {
    window.addEventListener("focus", load);
    return () => window.removeEventListener("focus", load);
  });

  // ---- The clock ----

  const secs = $derived(Math.ceil(focus.left / 1000));
  const gone = $derived(1 - Math.min(1, secs / (focus.minutes * 60)));
  let clock = $state<HTMLElement>(), chip = $state<HTMLElement>(), bar = $state<HTMLElement>();
  const till = $derived(fmtDate(new Date(focus.end), { hour: "2-digit", minute: "2-digit" }));
  // The second press of a double click falls on the button that took the place of the first: it does nothing.
  const once = (go: () => void) => (e: MouseEvent) => { if (e.detail < 2) go(); };

  let ran = focus.running;
  leaves(() => () => { ran = focus.running; }); // begun or ended on another page: no flight for that
  let land = () => {};
  $effect(() => {
    if (focus.running === ran) return;
    ran = focus.running;
    untrack(() => {
      land(); // the minutes before this count now
      if (ran) return lift();
      clock!.animate({ opacity: [0.2, 1] }, { duration: 260, easing: "ease-out" }); // it is full again
      if (!focus.gain) return;
      landed = new Promise((ok) => (land = ok));
      chip!.textContent = `+${focus.gain}`;
      drop(chip!, clock!, () => bar, land);
    });
  });
</script>

<header class="page-head"><div><h1 class="page-title rise">Focus</h1></div>{#if !loaded || log.length}<HeadArt name="empty/focus" />{/if}</header>

{#if problem || focus.problem}<p class="problem" role="alert">{problem || focus.problem}</p>{/if}

<div class="two">
  <section class="card one fill rise" style="--d: 40ms" data-tell="Pick the minutes and press Start." data-real="A finished session goes into your log.">
    <div class="top"><span class="label">{focus.running ? `Until ${till}` : "How long?"}</span><small role="status">{focus.last}</small></div>
    <div class="time" role="timer" aria-live="off" bind:this={clock}>{Math.floor(secs / 60)}:{String(secs % 60).padStart(2, "0")}</div>
    <div class="mid">
      {#if focus.running}<span class="track" aria-hidden="true"><i style:transform="scaleX({gone})"></i></span>
      {:else}
        <div class="lens" role="radiogroup" aria-label="Session length">
          <Glide />
          {#each [15, 25, 45, 60] as m}<button class="glide-chip" role="radio" aria-checked={focus.minutes === m} onclick={() => (focus.minutes = m)}>{m} min</button>{/each}
        </div>
      {/if}
    </div>
    <div class="go">
      <!-- One button for both, so the keyboard stays on it. -->
      <button class="b" onclick={once(() => change(clock!, () => (focus.running ? focus.stop() : focus.go())))}>
        {#key focus.running}<span class="roll">{#if focus.running}Stop, keep the minutes{:else}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 3.4v9.2l7.4-4.6z" /></svg>Start{/if}</span>{/key}
      </button>
      {#if focus.running && focus.what}<b class="what">{focus.what}</b>{/if}
    </div>
  </section>

  <div class="side">
    {#if !link.away}<Music />{/if}
    <Week {log} {loaded} {today} bind:bar />
  </div>
</div>
<b class="chip" aria-hidden="true" bind:this={chip}></b>

<style>
  .two { display: grid; grid-template-columns: minmax(0, 1.2fr) minmax(0, 1fr); gap: var(--between, 28px); align-items: start; }
  .side { display: grid; grid-template-columns: minmax(0, 1fr); gap: var(--between, 26px); min-width: 0; }
  .one { display: grid; align-content: center; min-height: 372px; padding: 24px 30px 28px; }
  .top { display: flex; align-items: baseline; justify-content: space-between; gap: 12px; white-space: nowrap; }
  .label { font-weight: 700; color: var(--fill-label); }
  .top small { font-size: 15px; font-variant-numeric: tabular-nums; }
  .time { justify-self: start; margin: 14px 0 4px; font: 400 132px/1 var(--serif-clock); font-size-adjust: none; font-variant-numeric: tabular-nums; letter-spacing: -0.02em; transform-origin: 0 60%; }
  .mid { display: grid; align-content: center; height: 40px; margin: 8px 0 14px; }
  .track { height: 7px; border-radius: 7px; background: color-mix(in srgb, var(--accent-ink) 24%, transparent); overflow: hidden; }
  .track i { display: block; height: 100%; border-radius: 7px; background: var(--fill-label); transform-origin: left; }
  .lens { --glide: var(--accent-ink); --glide-shadow: none; --rest: color-mix(in srgb, var(--accent-ink) 16%, transparent); display: flex; gap: 8px; }
  .lens button { flex: 0 1 96px; min-height: 36px; padding: 4px 0; border-radius: 999px; font-weight: 700; white-space: nowrap; color: inherit; transition: color 150ms var(--ease-out); }
  .lens button[aria-checked="true"] { color: var(--accent); }
  .go { display: flex; align-items: center; gap: 16px; }
  .what { min-width: 0; display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; line-height: 1.3; max-height: 2.6em; margin-block: -6px; overflow-wrap: anywhere; animation: roll 140ms var(--ease-out); }
  .b { flex: none; display: grid; place-items: center; min-height: 42px; padding: 6px 22px; border-radius: 999px; font-weight: 700; background: var(--accent-ink); color: var(--accent); transition: transform 160ms var(--ease-out); }
  .b::before { content: "Stop, keep the minutes" / ""; grid-area: 1 / 1; visibility: hidden; } /* as wide as its longer words, also when it says Start */
  .roll { display: inline-flex; align-items: center; gap: 8px; grid-area: 1 / 1; animation: roll 140ms var(--ease-out); }
  .b:active { transform: scale(0.96); }
  @keyframes roll { from { opacity: 0.4; transform: translateY(4px); } }
  .b svg { width: 15px; fill: currentColor; }

  .problem { margin: 0 0 12px; color: var(--accent); }
  /* The minutes that fall into today: seen only while they fly (flight.ts). */
  .chip { position: fixed; left: 0; top: 0; z-index: 60; padding: 5px 14px; border-radius: 999px; background: var(--gold); color: var(--gold-ink); font-variant-numeric: tabular-nums; opacity: 0; pointer-events: none; }

  @media (max-width: 900px) { .two { grid-template-columns: minmax(0, 1fr); } }
  @media (max-width: 720px) {
    .two { gap: 18px; }
    .one { grid-template-columns: minmax(0, 1fr); min-height: 0; padding: 14px 16px 18px; }
    .top { gap: 8px; }
    .top small { font-size: 14px; }
    .time { margin-top: 6px; font-size: 104px; }
    .mid { height: 48px; margin: 6px 0 10px; }
    .lens { gap: 6px; }
    .lens button { flex: 1; min-height: 44px; padding: 4px 0; }
    .b { flex: 1; min-height: 52px; font-size: 17px; }
  }
  @container half (max-width: 900px) { .lens { gap: 6px; } .lens button { padding-inline: 10px; } }
</style>
