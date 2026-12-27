<!-- The days before: the last five, and behind "All days" every one of them, by month, with a search. -->
<script lang="ts">
  import Art from "$lib/art/Art.svelte";
  import { fmtDate } from "$lib/fmt";
  import { near } from "$lib/media/near";
  import { phone } from "$lib/phone";
  import { parse, plus } from "$lib/plan-logic";
  import Seek from "$lib/settings/Seek.svelte";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import { journalFind, type Past } from "./mind";
  import { marks } from "./mind-logic";

  let { past, date, today, whole, onopen }: {
    /** Newest first. */ past: Past[]; date: string; today: string;
    /** `past` holds every day, not only the last ones. */ whole: boolean;
    /** `line` is the one that was found in it. */ onopen: (date: string, line?: string) => void;
  } = $props();

  const STEP = 60;
  let all = $state(false), q = $state(""), many = $state(STEP), problem = $state("");
  let hits = $state.raw<Past[]>(); // undefined: nothing is looked for, or the first answer is not there yet
  let list = $state<HTMLElement>();
  const words = $derived(q.trim());

  $effect(() => {
    const look = words, days = past; // a day that was just saved is looked through too
    if (!look || !days) { hits = undefined; problem = ""; return; }
    let here = true;
    const t = setTimeout(() => journalFind(look).then((l) => { if (here) { hits = l; problem = ""; } }, (e) => { if (here) problem = String(e); }), 120);
    return () => { here = false; clearTimeout(t); };
  });
  $effect(() => { words; many = STEP; list?.scrollTo({ top: 0 }); });

  const last = $derived(past.filter((p) => p.date !== date && p.date !== today).slice(0, 5));
  const every = $derived(words ? hits ?? [] : past);
  const shown = $derived(all ? every.slice(0, many) : last);
  const none = $derived(!past.length && whole);

  const name = (d: string) => (d === today ? "Today" : d === plus(today, -1) ? "Yesterday"
    : fmtDate(parse(d), { weekday: "short", day: "numeric", month: "short", ...(d.slice(0, 4) === today.slice(0, 4) ? {} : { year: "numeric" }) }));
  const month = (d: string) => fmtDate(parse(d), { month: "long", year: "numeric" });
  const starts = (i: number) => all && (i === 0 || shown[i - 1].date.slice(0, 7) !== shown[i].date.slice(0, 7));
  function turn() { all = !all; q = ""; many = STEP; }
</script>

<section class="days" class:all aria-label="Days before" data-tell={none ? "What you write will stand here, day by day." : "What you wrote before; press a day to read it."}>
  {#if none}
    <div class="none"><Art name="empty/journal" width={190} /><p>No days yet. Write one line about today.</p></div>
  {:else}
    <header>
      <h2>{all ? "All days" : "Days before"}</h2>
      {#if all}<button class="btn sm" onclick={turn}>Close</button>{/if}
    </header>
    {#if all}<Seek bind:q hint={'A word, or "march 2025"'} label="Find a day" />{/if}
    {#if problem}<p class="soft" role="alert">{problem}</p>{/if}
    {#if last.length || all}
      <ul class:scrolls={all} bind:this={list}>
        {#each shown as p, i (p.date)}
          {#if starts(i)}<li class="month">{month(p.date)}</li>{/if}
          <li>
            <button aria-current={p.date === date ? "date" : undefined} onclick={() => onopen(p.date, words ? p.first : undefined)}>
              <b>{name(p.date)}</b>
              <span>{#if words}{#each marks(p.first, words) as t, k}{#if k % 2}<mark>{t}</mark>{:else}{t}{/if}{/each}{:else}{p.first || "Grateful for"}{/if}</span>
            </button>
          </li>
        {/each}
        {#if all && every.length > many}{#key many}<li class="next" aria-hidden="true" use:near={() => (many += STEP)}></li>{/key}{/if}
      </ul>
      {#if words && hits && !hits.length}<div class="none" role="status"><Art name="empty/search" width={150} /><p>No day has these words.</p></div>{/if}
    {:else if whole}<p class="soft">Nothing before today yet.</p>
    {:else}<Skeleton id="days" lines={5} h={360} />{/if}
    {#if !all && last.length}<button class="btn more" onclick={turn}>All days</button>{/if}
  {/if}
</section>

<style>
  .days { min-width: 0; }
  header { display: flex; align-items: center; justify-content: space-between; min-height: 36px; }
  h2 { margin: 0; font-size: 21px; font-weight: 700; letter-spacing: -0.01em; }
  .days :global(.seek) { width: 100%; margin: 6px 0 8px; }
  ul { list-style: none; margin: 0 -8px; padding: 0 8px; }
  li { border-bottom: 1px solid var(--card-line); }
  li:last-child { border: 0; }
  .month { padding: 12px 0 5px; border: 0; font-size: 13px; font-weight: 600; color: var(--eyebrow); }
  li button { display: block; width: calc(100% + 16px); margin: 0 -8px; padding: 11px 8px; border-radius: 12px; text-align: left; transition: background-color 120ms var(--ease-out), transform 130ms var(--ease-out); }
  li button:active { transform: scale(0.985); }
  li button[aria-current] { background: var(--soft); }
  @media (hover: hover) and (pointer: fine) { li button:hover { background: var(--hover); } }
  b { display: block; font-variant-numeric: tabular-nums; }
  li span { display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; padding-bottom: 2px; line-height: 1.4; color: var(--ink-soft); overflow-wrap: anywhere; }
  mark { background: var(--accent-tint); color: var(--ink); border-radius: 3px; box-shadow: 0 0 0 1px var(--accent-tint); }
  .next { height: 600px; margin-top: -600px; border: 0; pointer-events: none; visibility: hidden; } /* seen before the end is */
  .all ul { --edge: 24px; max-height: calc(100vh - var(--top) - 210px); min-height: 200px; overflow-y: auto; overscroll-behavior: contain; }
  .more { margin-top: 14px; }
  .soft { margin: 8px 0; color: var(--ink-soft); }
  .none { display: grid; justify-items: center; gap: 12px; padding: 22px 12px; text-align: center; }
  .none p { margin: 0; color: var(--ink-soft); text-wrap: balance; }
  @media (max-width: 720px) {
    .all ul { --edge: 0px; max-height: none; overflow: visible; } /* the page scrolls, not a box in it */
  }
</style>
