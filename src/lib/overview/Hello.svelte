<!-- The top of Overview: the greeting, the day, the sky, and one piece of the vision board, another one each day. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import type { Snippet } from "svelte";
  import { greeting } from "$lib/calendar-time";
  import { clock } from "$lib/clock.svelte";
  import { fmtDate } from "$lib/fmt";
  import { keepFresh } from "$lib/lists.svelte";
  import { ahead } from "$lib/media/ahead";
  import OnePic from "$lib/media/OnePic.svelte";
  import { parse } from "$lib/plan-logic";
  import { vision } from "$lib/plan-lists.svelte";
  import { prefs } from "$lib/prefs.svelte";
  import { photoUrl } from "$lib/projects";
  import { piece } from "./day-logic";
  import { sky } from "./morning-logic";

  let { date, today, open = $bindable(), children }: { date: string; today: string; open: boolean; children?: Snippet } = $props();
  const greet = $derived(greeting(clock().getHours()));

  type Weather = { temp: number; max: number; min: number; code: number };
  let weather = $state<Weather | null>(null);
  // Again on focus, on a new day and with another town. The Rust side keeps an answer for an hour.
  $effect(() => {
    const town = prefs.town, ask = () => { invoke<Weather | null>("weather").then((w) => prefs.town === town && (weather = w), () => {}); };
    void today;
    if (!town) return void (weather = null);
    ask();
    window.addEventListener("focus", ask);
    return () => window.removeEventListener("focus", ask);
  });

  keepFresh(vision);
  const board = $derived([...vision.shown.tiles.map(({ text, photo }) => ({ text, photo })), ...(vision.shown.word ? [{ text: vision.shown.word, photo: null }] : [])]);
  const print = $derived(piece(board, today));
  let src = $state("");
  $effect(() => {
    const file = print?.photo;
    if (!file) return void (src = "");
    let here = true;
    photoUrl(file).then((u) => here && (src = u), () => {});
    return () => (here = false);
  });
  let img = $state<HTMLImageElement>(), large = $state(false);
</script>

<header class="hello">
  <h1 class="rise">{greet}, <span class="serif-i">{prefs.name || "friend"}</span></h1>
  <div class="sub rise" style="--d: 40ms">
    <button class="date" aria-expanded={open} data-tell="Press the date to see another day." onclick={() => (open = !open)}>{fmtDate(parse(date), { weekday: "long", day: "numeric", month: "long" })}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4.5 6.5L8 10l3.5-3.5" /></svg></button>
    {#if weather && date === today}<span>{sky(weather.code)}, {Math.round(weather.min)} to {Math.round(weather.max)}°.</span>{/if}
    {@render children?.()}
  </div>
  {#if print?.photo}
    <button class="print photo rise" data-tell="One piece of your vision board, another one each day." aria-label="Vision: {print.text || 'a picture'}" disabled={!src} onpointerdown={() => ahead([src])} onclick={() => (large = !!img)}>
      {#if src}<span class="pic"><img bind:this={img} {src} alt="" data-turn="3" /></span>{/if}{#if print.text}<span class="cap serif-i">{print.text}</span>{/if}
    </button>
  {:else if print}
    <a class="print rise" href="/plan/vision" data-tell="One piece of your vision board, another one each day." aria-label="Vision: {print.text}"><span class="word serif-i" class:long={print.text.length > 14}>{print.text}</span></a>
  {/if}
</header>
{#if large && src}<OnePic {src} pic={() => img} name={print?.text || "From your vision board"} href="/plan/vision" where="Vision board" onclose={() => (large = false)} />{/if}

<style>
  .hello { display: grid; grid-template: "h1 print" auto "sub print" auto / minmax(0, 1fr) auto; align-content: center; column-gap: 24px; min-height: 124px; margin-bottom: 14px; }
  h1 { grid-area: h1; margin: 0 0 4px; font-size: 44px; font-weight: 600; letter-spacing: -0.025em; line-height: 1.1; }
  h1 .serif-i { font-size: 52px; color: var(--accent); letter-spacing: 0; }
  .hello:has(.word) { grid-template-areas: "h1 print" "sub sub"; } /* words leave the line under them to the button at its end */
  h1 { align-self: center; }
  .sub { grid-area: sub; display: flex; flex-wrap: wrap; align-items: center; gap: 0 16px; min-height: 28px; color: var(--ink-soft); }
  .date { display: inline-flex; align-items: center; gap: 4px; min-height: 28px; margin-left: -8px; padding: 2px 6px 2px 8px; border-radius: 9px; color: inherit; transition: background-color 150ms var(--ease-out); }
  .date svg { width: 14px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; transition: transform 200ms var(--ease-out); }
  .date[aria-expanded="true"] svg { transform: rotate(180deg); }
  @media (hover: hover) and (pointer: fine) { .date:hover { background: var(--hover); } }
  .print { grid-area: print; align-self: center; max-width: 300px; margin-right: 14px; color: inherit; text-decoration: none; text-align: right; }
  .print.photo { padding: 0; display: grid; justify-items: center; gap: 2px; max-width: 170px; transform: rotate(3deg); }
  .pic { border: 5px solid #fffdf8; border-radius: 5px; background: var(--hover); box-shadow: var(--shadow); overflow: hidden; }
  img { display: block; max-width: 138px; max-height: 92px; } /* its own shape, never cut */
  .cap { font-size: 15px; line-height: 1.2; max-width: 160px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .word { font-size: 46px; line-height: 1.05; color: var(--accent); overflow-wrap: anywhere; }
  .word.long { display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 3; line-clamp: 3; overflow: hidden; font-size: 25px; line-height: 1.2; }
  @media (max-width: 720px) {
    .hello { grid-template: "h1 print" auto "sub sub" auto / minmax(0, 1fr) auto; column-gap: 10px; min-height: 0; margin-bottom: 4px; }
    h1 { font-size: 26px; }
    h1 .serif-i { font-size: 30px; }
    .date { min-height: 44px; }
    .print { display: grid; align-items: center; min-height: 44px; max-width: 128px; margin-right: 2px; }
    .print.photo { max-width: 104px; }
    .pic { border-width: 4px; }
    img { max-width: 92px; max-height: 64px; }
    .cap { font-size: 12px; max-width: 98px; }
    .word { font-size: 26px; }
    .word.long { font-size: 16px; }
  }
</style>
