<!-- Focus: one clock. It lives in $lib/focus.svelte.ts, so it runs on other pages, and its minutes go to focus.md. -->
<script lang="ts">
  import { untrack } from "svelte";
  import HeadArt from "$lib/art/HeadArt.svelte";
  import { fmtDate } from "$lib/fmt";
  import { focus, music } from "$lib/focus.svelte";
  import { keys } from "$lib/media/keys.svelte";
  import { askFocus } from "$lib/alarms/store.svelte";
  import { link } from "$lib/link/link.svelte";
  import Glide from "$lib/ui/Glide.svelte";
  import { change } from "./flight";
  import Sessions from "./Sessions.svelte";
  import { focusLog } from "$lib/plan";
  import { takeFocus } from "$lib/run";
  import { lengthOf, type Session } from "$lib/plan-logic";
  import { whileShown } from "$lib/shell/keep.svelte";
  import { dayNow } from "$lib/home/day.svelte";

  const secs = $derived(Math.ceil(focus.left / 1000));
  const gone = $derived(1 - Math.min(1, secs / (focus.minutes * 60)));
  let clock = $state<HTMLElement>(), start = $state<HTMLElement>();
  const till = $derived(fmtDate(new Date(focus.end), { hour: "2-digit", minute: "2-digit" }));
  // The second press of a double click falls on the button that took the place of the first: it does nothing.
  const once = (go: () => void) => (e: MouseEvent) => { if (e.detail < 2) go(); };

  const tune = $derived(focus.running && !link.away ? (keys.tune ?? (music.auto && music.sound ? music : undefined)) : undefined);

  // A press on the big number: any length, typed where it stands. What is no length leaves the old one.
  let typed = $state<string | null>(null);
  function set(to = lengthOf(typed ?? "")) { if (typed !== null && to) focus.long(to); typed = null; }
  function typing(e: KeyboardEvent) {
    if (e.key === "Enter") { e.preventDefault(); set(); start?.focus(); } // Enter once more starts it
    else if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); typed = null; }
  }

  // What is in the file: for a session that is wrong. Out of the way until it is asked for.
  const today = dayNow();
  let past = $state.raw<Session[]>([]), looking = $state(false);
  const load = () => focusLog().then((l) => { past = l; if (!l.length) looking = false; }, () => {});
  $effect(() => { void focus.saved; void load(); });
  whileShown(() => void load()); // Jarvis may have noted one meanwhile

  let ran = untrack(() => focus.running);
  $effect(() => {
    if (ran && !focus.running) clock!.animate({ opacity: [0.2, 1] }, { duration: 260, easing: "ease-out" }); // it is full again
    ran = focus.running;
  });
</script>

<svelte:window onfocus={load} />

<header class="page-head"><div><h1 class="page-title rise">Focus</h1></div>{#if past.length}<div class="acts rise"><button class="btn" aria-expanded={looking} onclick={() => (looking = !looking)}>Your sessions</button></div>{/if}<HeadArt name="empty/focus" /></header>

{#if focus.problem}<p class="problem" role="alert">{focus.problem}</p>{/if}

<section class="card one fill rise" style="--d: 40ms">
  <span class="label" role="status">{focus.running ? `Until ${till}` : typed !== null ? "How many minutes?" : focus.last || "How long?"}</span>
  <div class="time" role="timer" aria-live="off" bind:this={clock}>
    {#if focus.running}{Math.floor(secs / 60)}:{String(secs % 60).padStart(2, "0")}
    {:else if typed !== null}<input class="len" bind:value={typed} inputmode="numeric" maxlength="3" autocomplete="off" aria-label="Minutes" onfocus={(e) => e.currentTarget.select()} use:takeFocus onblur={() => set()} onkeydown={typing} />
    {:else}<button class="len" aria-label="{focus.minutes} minutes. Choose another length" onclick={() => (typed = String(focus.minutes))}>{focus.minutes}:00</button>{/if}
  </div>
  <div class="mid">
    {#if focus.running}
      <span class="track" aria-hidden="true"><i style:transform="scaleX({gone})"></i></span>
      {#if focus.what}<b class="what">{focus.what}</b>{/if}
    {:else}
      <div class="lens" role="radiogroup" aria-label="Session length">
        <Glide />
        {#each [15, 25, 45, 60] as m}<button class="glide-chip" role="radio" aria-checked={focus.minutes === m} onclick={() => focus.long(m)}>{m} min</button>{/each}
      </div>
    {/if}
  </div>
  <div class="go">
    <!-- One button for both, so the keyboard stays on it. -->
    <button class="b" bind:this={start} onclick={once(() => (focus.running ? change(clock!, () => focus.stop()) : askFocus(() => change(clock!, () => focus.go()))))}>
      {#key focus.running}<span class="roll">{#if focus.running}Stop, keep the minutes{:else}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 3.4v9.2l7.4-4.6z" /></svg>Start{/if}</span>{/key}
    </button>
    <!-- The play and pause key of the keyboard, on the screen: it shows what really plays, whoever stopped it. -->
    {#if tune}<button class="tune" aria-label={tune.playing ? "Pause the music" : "Play the music"} onclick={() => (tune.playing ? tune.pause() : tune.play())}><svg viewBox="0 0 16 16" aria-hidden="true"><path d={tune.playing ? "M4.4 3.6h2.4v8.8H4.4zM9.2 3.6h2.4v8.8H9.2z" : "M5.4 3.6v8.8L12.2 8z"} /></svg></button>{/if}
  </div>
  <!-- The sounds that are saved with the data, and two that the app makes. -->
  {#if !link.away}
    <div class="sound" role="radiogroup" aria-label="Calm sound with the clock">
      <Glide />
      {#each [{ id: "", name: "No sound" }, ...music.beats] as s (s.id)}<button class="glide-chip" role="radio" aria-checked={s.id === (music.auto ? music.sound?.id ?? "" : "")} onclick={() => music.pick(s.id)}>{s.name}</button>{/each}
    </div>
    {#if music.problem}<p class="bad" role="alert">{music.problem}</p>{/if}
  {/if}
</section>
{#if looking}<Sessions list={past} today={today.now} onchange={load} />{/if}

<style>
  .one { display: grid; justify-items: center; align-content: center; min-height: min(720px, 100dvh - 250px); padding: 32px 30px 24px; text-align: center; }
  .label { font-size: 20px; font-weight: 700; color: var(--fill-label); font-variant-numeric: tabular-nums; }
  .time { margin: 10px 0 6px; font: 400 clamp(150px, 17vw, 260px)/1 var(--serif-clock); font-size-adjust: none; font-variant-numeric: tabular-nums; letter-spacing: -0.02em; transform-origin: 50% 60%; }
  .len { font: inherit; font-size-adjust: none; letter-spacing: inherit; color: inherit; padding: 0 0.08em; border-radius: 0.16em; }
  button.len { transition: background 150ms var(--ease-out); }
  @media (hover: hover) { button.len:hover { background: color-mix(in srgb, var(--accent-ink) 10%, transparent); } }
  input.len { width: 2.6ch; height: 1em; border: 0; text-align: center; background: color-mix(in srgb, var(--accent-ink) 14%, transparent); }
  input.len::selection { background: color-mix(in srgb, var(--accent-ink) 34%, transparent); color: inherit; }
  .mid { display: grid; align-content: center; justify-items: center; gap: 10px; width: min(480px, 100%); height: 72px; margin-bottom: 16px; }
  .track { width: 100%; height: 7px; border-radius: 7px; background: color-mix(in srgb, var(--accent-ink) 24%, transparent); overflow: hidden; }
  .track i { display: block; height: 100%; border-radius: 7px; background: var(--fill-label); transform-origin: left; }
  .lens { --glide: var(--accent-ink); --glide-shadow: none; --rest: color-mix(in srgb, var(--accent-ink) 16%, transparent); display: flex; gap: 8px; width: 100%; }
  .lens button { flex: 1; min-height: 44px; padding: 4px 0; border-radius: 999px; font-weight: 700; white-space: nowrap; color: inherit; transition: color 150ms var(--ease-out); }
  .lens button[aria-checked="true"] { color: var(--accent); }
  .what { display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; line-height: 1.3; overflow-wrap: anywhere; animation: roll 140ms var(--ease-out); }
  .b { display: grid; place-items: center; min-height: 52px; padding: 6px 30px; border-radius: 999px; font-size: 18px; font-weight: 700; background: var(--accent-ink); color: var(--accent); transition: transform 160ms var(--ease-out); }
  .go { position: relative; }
  .tune { position: absolute; left: calc(100% + 10px); top: 0; display: grid; place-items: center; width: 52px; height: 52px; border-radius: 50%; color: inherit; background: color-mix(in srgb, var(--accent-ink) 20%, transparent); transition: transform 160ms var(--ease-out); animation: roll 140ms var(--ease-out); }
  .tune:active { transform: scale(0.94); }
  .tune svg { width: 22px; fill: currentColor; }
  .b::before { content: "Stop, keep the minutes" / ""; grid-area: 1 / 1; visibility: hidden; } /* as wide as its longer words, also when it says Start */
  .roll { display: inline-flex; align-items: center; gap: 8px; grid-area: 1 / 1; animation: roll 140ms var(--ease-out); }
  .b:active { transform: scale(0.96); }
  @keyframes roll { from { opacity: 0.4; transform: translateY(4px); } }
  .b svg { width: 15px; fill: currentColor; }
  .sound { --glide: color-mix(in srgb, var(--accent-ink) 26%, transparent); --glide-shadow: none; --rest: transparent; display: flex; flex-wrap: wrap; justify-content: center; gap: 4px; max-width: 880px; margin-top: 24px; }
  .sound button { min-height: 40px; padding: 4px 16px; border-radius: 999px; font-weight: 600; white-space: nowrap; color: inherit; }
  .bad { margin: 8px 0 0; }

  .problem { margin: 0 0 12px; color: var(--accent); }

  @media (max-width: 720px) {
    .one { min-height: 0; padding: 18px 16px 14px; }
    .time { font-size: 118px; }
    .time input.len { font-size: inherit !important; }
    .lens { gap: 6px; }
    .go { display: flex; gap: 10px; width: 100%; }
    .b { flex: 1; }
    .tune { position: static; flex: none; }
    .sound { margin-top: 14px; }
    .sound button { min-height: 44px; padding-inline: 13px; }
  }
</style>
