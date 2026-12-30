<!-- The top of Overview: the greeting, the day, the sky. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import type { Snippet } from "svelte";
  import { greeting } from "$lib/calendar-time";
  import { clock } from "$lib/clock.svelte";
  import { fmtDate } from "$lib/fmt";
  import { parse } from "$lib/plan-logic";
  import { prefs } from "$lib/prefs.svelte";
  import { sky } from "./morning-logic";

  let { date, today, open = $bindable(), children }: { date: string; today: string; open: boolean; children?: Snippet } = $props();
  const greet = $derived(greeting(clock().getHours()));

  type Weather = { temp: number; max: number; min: number; code: number };
  let weather = $state<Weather | null>(null);
  // Again on focus, on a new day, with another town and after Updates asked. The Rust side keeps an answer for an hour.
  $effect(() => {
    const town = prefs.town, ask = () => { invoke<Weather | null>("weather").then((w) => prefs.town === town && (weather = w), () => {}); };
    void today;
    if (!town) return void (weather = null);
    ask();
    window.addEventListener("focus", ask);
    const told = getCurrentWindow().listen("updates-weather", ask); // Updates has newer weather: the same stands here
    return () => { window.removeEventListener("focus", ask); told.then((off) => off()); };
  });
</script>

<header class="hello">
  <h1 class="rise">{greet}, <span class="serif-i">{prefs.name || "friend"}</span></h1>
  <div class="sub rise" style="--d: 40ms">
    <button class="date" aria-expanded={open} onclick={() => (open = !open)}>{fmtDate(parse(date), { weekday: "long", day: "numeric", month: "long" })}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4.5 6.5L8 10l3.5-3.5" /></svg></button>
    {#if weather && date === today}<span>{sky(weather.code)}, {Math.round(weather.min)} to {Math.round(weather.max)}°.</span>{/if}
    {@render children?.()}
  </div>
</header>

<style>
  .hello { display: grid; align-content: center; min-height: 124px; margin-bottom: 14px; }
  h1 { margin: 0 0 4px; font-size: 44px; font-weight: 600; letter-spacing: -0.025em; line-height: 1.1; }
  h1 .serif-i { font-size: 52px; color: var(--accent); letter-spacing: 0; }
  .sub { display: flex; flex-wrap: wrap; align-items: center; gap: 0 16px; min-height: 28px; color: var(--ink-soft); }
  .date { display: inline-flex; align-items: center; gap: 4px; min-height: 28px; margin-left: -8px; padding: 2px 6px 2px 8px; border-radius: 9px; color: inherit; transition: background-color 150ms var(--ease-out); }
  .date svg { width: 14px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; transition: transform 200ms var(--ease-out); }
  .date[aria-expanded="true"] svg { transform: rotate(180deg); }
  @media (hover: hover) and (pointer: fine) { .date:hover { background: var(--hover); } }
  @media (max-width: 720px) {
    .hello { min-height: 0; margin-bottom: 4px; }
    h1 { font-size: 26px; }
    h1 .serif-i { font-size: 30px; }
    .date { min-height: 44px; }
  }
</style>
