<!-- One thing first: what runs now, or what comes next, and from eight in the evening how tomorrow starts. The rest of the day stands behind "The whole day". -->
<script lang="ts">
  import { goto } from "$app/navigation";
  import Art from "$lib/art/Art.svelte";
  import { hhmm } from "$lib/calendar-time";
  import { keepDay } from "$lib/calendar/day";
  import { clock } from "$lib/clock.svelte";
  import { focus } from "$lib/focus.svelte";
  import { askFocus } from "$lib/alarms/store.svelte";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import { countdown, firstCard, left } from "./brief";
  import { events, isTomorrow, shownOn, timeOf, type Ev } from "./events.svelte";

  let { whole, night = false, onwhole }: { whole: boolean; /** it is evening: today is nearly over */ night?: boolean; onwhole?: () => void } = $props();
  const now = $derived(clock());
  const card = $derived(firstCard(events.list, +now, night && !!onwhole));
  const next = $derived(card.next); // the events of tomorrow, null while today goes on
  const pick = $derived(card.pick);
  const first = $derived(pick?.ev);
  const rest = $derived(card.rest);
  const part = $derived(first && pick?.on ? (+now - Date.parse(first.start)) / (Date.parse(first.end) - Date.parse(first.start)) : 0);
  const head = $derived.by(() => {
    if (!first) return "";
    if (pick?.on) return `Now, until ${hhmm(new Date(first.end))}`;
    const tomorrow = isTomorrow(first, now);
    if (next) return first.all_day ? "Tomorrow, all day" : `Tomorrow starts at ${timeOf(first, now)}`;
    if (first.all_day) return tomorrow ? "Tomorrow, all day" : "All day today";
    if (Date.parse(first.start) <= +now) return `Now, ${timeOf(first, now).toLowerCase()}`; // it runs over days
    return tomorrow ? `Tomorrow, ${timeOf(first, now)}` : `Next, at ${timeOf(first, now)}`;
  });
  const away = $derived(!first || first.all_day ? "" : pick?.on || Date.parse(first.start) <= +now ? left(Date.parse(first.end) - +now) : `Starts ${countdown(Date.parse(first.start) - +now)}`);
  const minutes = $derived(Math.max(1, Math.ceil(focus.left / 60_000)));
  const show = (e: Ev) => { keepDay(shownOn(e, now)); goto("/calendar/day"); };
</script>

{#snippet clockButton()}
  {#if focus.running}<a class="go" href="/plan/focus">{minutes} min of focus left</a>
  {:else}<button class="go" onclick={() => askFocus(() => focus.go())}>Focus {focus.minutes} min</button>{/if}
{/snippet}

{#if first}
  <section class="card now fill" data-grow="ov-next">
    <div class="top"><span class="label">{head}</span>{#if onwhole && !(next && !whole)}<button class="whole" data-stays aria-expanded={whole} onclick={onwhole}>{whole ? "Close the day" : "The whole day"}</button>{/if}</div>
    <button class="name serif-i" onclick={() => show(first)}>{first.title}</button>
    {#if pick?.on}<span class="track" aria-hidden="true"><i style:transform="scaleX({Math.min(1, part)})"></i></span>{/if}
    {#if !next}<div class="foot"><span class="away">{away}</span>{@render clockButton()}</div>{/if}
    {#if rest.length}
      <ul>
        {#each rest as e (e.id)}
          <li><button onclick={() => show(e)}><b>{!next && isTomorrow(e, now) ? "Tomorrow, " : ""}{timeOf(e, now)}</b><span>{e.title}</span></button></li>
        {/each}
      </ul>
    {/if}
  </section>
{:else if !events.read}
  <section class="card now fill"><div class="hold"><Skeleton id="ov.now" lines={3} h={170} /></div></section>
{:else}
  <section class="card free">
    <Art name="empty/today" width={150} />
    <div>
      {#if events.note}<p>{#if events.note.href}<a href={events.note.href}>{events.note.text}</a>{:else}{events.note.text}{/if}</p>
      {:else if next}<p>Nothing in the calendar tomorrow.</p>
      {:else if onwhole}<p>A free day. Press Anything to plan something.</p>
      {:else}<p>Nothing planned.</p>{/if}
      {#if !next || whole}<div class="row">{@render clockButton()}{#if onwhole}<button class="whole" data-stays aria-expanded={whole} onclick={onwhole}>{whole ? "Close the day" : "The whole day"}</button>{/if}</div>{/if}
    </div>
  </section>
{/if}

<style>
  .now { padding: 18px 24px 16px; }
  .hold { opacity: 0.35; }
  .top, .foot { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
  .label { font-size: 13.5px; font-weight: 600; color: var(--fill-label); }
  .name { display: block; max-width: 100%; margin: 4px 0 12px; padding: 0 8px 0 0; text-align: left; font-size: 52px; line-height: 1.08; color: inherit; overflow-wrap: anywhere; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; padding-bottom: 4px; }
  .track { display: block; height: 7px; margin-bottom: 12px; border-radius: 7px; background: color-mix(in srgb, var(--accent-ink) 22%, transparent); overflow: hidden; }
  .track i { display: block; height: 100%; border-radius: 7px; background: var(--fill-label); transform-origin: left; transition: transform 600ms var(--ease-out); }
  .away { font-size: 15px; font-variant-numeric: tabular-nums; color: color-mix(in srgb, var(--accent-ink) 88%, transparent); }
  .go { display: inline-flex; align-items: center; min-height: 36px; padding: 6px 18px; border-radius: 999px; background: var(--accent-ink); color: var(--accent); font-weight: 700; white-space: nowrap; text-decoration: none; transition: transform 160ms var(--ease-out); }
  .go:active { transform: scale(0.97); }
  .whole { min-height: 28px; padding: 2px 10px; margin-right: -10px; border-radius: 9px; font-size: 13px; font-weight: 600; color: inherit; opacity: 0.9; }
  @media (hover: hover) and (pointer: fine) { .whole:hover, li button:hover { background: color-mix(in srgb, currentColor 12%, transparent); } }
  ul { list-style: none; display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 8px; margin: 14px -10px 0; padding: 10px 0 0; border-top: 1px solid color-mix(in srgb, var(--accent-ink) 20%, transparent); }
  li button { width: 100%; padding: 6px 10px; border-radius: 10px; text-align: left; color: inherit; display: grid; gap: 1px; }
  li b { font-size: 13px; font-weight: 600; font-variant-numeric: tabular-nums; color: var(--fill-label); }
  li span { display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; overflow-wrap: anywhere; }
  .free { display: flex; align-items: center; gap: 28px; padding: 22px 28px; }
  .free > :global(.art) { flex: none; margin: 0; }
  .free p { margin: 0 0 12px; font-size: 17px; font-weight: 600; }
  .free a:not(.go) { color: var(--accent); }
  .free .row { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 14px; }
  .free .go { background: var(--accent); color: var(--accent-ink); }
  .free .whole { margin: 0; color: var(--ink-soft); }
  @media (max-width: 720px) {
    .now { padding: 12px 16px 10px; }
    .name { min-height: 44px; font-size: 34px; margin-bottom: 8px; }
    .go, .whole { min-height: 44px; }
    .go { padding-inline: 14px; }
    ul { grid-template-columns: minmax(0, 1fr); gap: 0; margin-top: 8px; padding-top: 4px; }
    li button { grid-template-columns: 96px minmax(0, 1fr); align-items: center; min-height: 44px; }
    .free { gap: 14px; padding: 14px 16px; }
    .free > :global(.art) { width: 104px !important; }
    .free p { font-size: 15px; }
  }
</style>
