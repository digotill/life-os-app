<!-- On this day: his words and photos from this date in other years (life/years.ts), beside the page of today. A press opens that day in the
     Journal. No other year has anything: no card. -->
<script lang="ts">
  import { fly } from "svelte/transition";
  import { fmtDate } from "$lib/fmt";
  import { agoSays, otherYears } from "$lib/life/years";
  import { photosCached, url } from "$lib/media/library";
  import type { Clip } from "$lib/media/library";
  import { AREAS } from "$lib/nav";
  import { parse } from "$lib/plan-logic";
  import { isOff } from "$lib/prefs-logic";
  import { prefs } from "$lib/prefs.svelte";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import { paragraphs } from "./look-logic";
  import { journalRead, type Past } from "./mind";

  let { past, whole, today, onopen }: { past: Past[]; /** `past` holds every year */ whole: boolean; today: string; onopen: (date: string) => void } = $props();
  let photos = $state.raw<Clip[]>();
  let said = $state.raw<Record<string, string>>({}); // the words of a day
  // The saved scan only, read again at each look: hiding a photo takes it out of this file. Nothing of it is remembered.
  const load = () => { isOff(AREAS, prefs.hidden, "/photos") ? (photos = []) : photosCached().then((a) => (photos = a?.library ?? []), () => (photos ??= [])); };
  load();
  $effect(() => { window.addEventListener("focus", load); return () => window.removeEventListener("focus", load); });

  const read = $derived(whole && !!photos);
  const years = $derived(read ? otherYears(past, photos!, today) : []);
  let picked = $state(0); // how many years ago
  const day = $derived(years.find((y) => y.ago === picked) ?? years[0]);
  $effect(() => { for (const y of years) if (y.words) journalRead(y.date).then((e) => (said = { ...said, [y.date]: e.text.trim() || e.grateful.filter(Boolean).join(", ") }), () => {}); });
  const lines = $derived(day?.words ? paragraphs(said[day.date] ?? "") : []);
  const pic = $derived(day?.photos[day.photos.length >> 1]);
  let broken = $state<Record<string, true>>({});
  // There was a card last time: its place is kept while the files are read, so the list under it stays where it is.
  const KEY = "years.shown", had = localStorage.getItem(KEY) !== null;
  $effect(() => { if (read) day ? localStorage.setItem(KEY, "1") : localStorage.removeItem(KEY); });
</script>

{#if day}
  <section class="card fill years">
    {#key day.date}
      <button class="day" onclick={() => onopen(day.date)} aria-label="Open {fmtDate(parse(day.date), { day: 'numeric', month: 'long', year: 'numeric' })}" in:fly={{ y: 8, duration: 220 }}>
        {#if pic && !broken[pic.path]}<img src={url(pic.thumb)} alt="" draggable="false" decoding="async" onerror={() => (broken[pic.path] = true)} />{/if}
        <span class="words"><b class="serif-i">{agoSays(day.ago)}</b><span class="date">{fmtDate(parse(day.date), { weekday: "long", day: "numeric", month: "long", year: "numeric" })}</span>
          {#if lines.length}<span class="said">{lines.map((l) => l.text).join(" ")}</span>{/if}</span>
      </button>
    {/key}
    {#if years.length > 1}
      <div class="pick" role="group" aria-label="Years">
        {#each years as y (y.ago)}<button aria-pressed={y === day} onclick={() => (picked = y.ago)}>{+today.slice(0, 4) - y.ago}</button>{/each}
      </div>
    {/if}
  </section>
{:else if !read && had}<Skeleton id="years" cards={1} lines={3} h={330} />{/if}

<style>
  .years { padding: 0; margin-bottom: 20px; overflow: hidden; }
  .day { display: block; width: 100%; padding: 0; color: inherit; text-align: left; transition: transform 130ms var(--ease-out); }
  .day:active { transform: scale(0.985); }
  img { display: block; width: 100%; height: 200px; object-fit: cover; }
  .words { display: grid; gap: 3px; padding: 18px 22px; }
  b { font-size: 36px; font-weight: 400; line-height: 1.05; }
  .date { font-size: 16px; opacity: 0.86; }
  .said { display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 4; line-clamp: 4; overflow: hidden; margin-top: 8px; font-family: var(--serif); font-size-adjust: none; font-size: 21px; line-height: 1.36; overflow-wrap: anywhere; }
  .pick { display: flex; flex-wrap: wrap; gap: 2px; padding: 0 14px 14px; }
  .pick button { min-height: 34px; padding: 0 10px; border-radius: 999px; font-size: 16px; font-weight: 700; color: inherit; opacity: 0.8; font-variant-numeric: tabular-nums; }
  .pick [aria-pressed="true"] { opacity: 1; background: color-mix(in srgb, var(--accent-ink) 20%, transparent); }
  @media (hover: hover) and (pointer: fine) { .pick button:hover { opacity: 1; } }
  @media (max-width: 720px) { .pick button { min-height: 44px; } }
</style>
