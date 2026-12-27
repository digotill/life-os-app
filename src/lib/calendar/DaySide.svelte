<!-- Beside the hours of one day: whose birthday it is, the quiet period it lies in, what lasts all day, the to-dos, and what comes soon.
     A to-do can be dragged from here into the hours. -->
<script lang="ts">
  import { AREAS } from "$lib/nav";
  import { begin } from "$lib/mind/jarvis.svelte";
  import { isOff } from "$lib/prefs-logic";
  import { prefs } from "$lib/prefs.svelte";
  import { goto } from "$app/navigation";
  import { dayCount, daysBetween, instanceOn, longThings, runs, type Run } from "../calendar-time";
  import type { Beside, Due } from "./beside.svelte";
  import DayCards from "./DayCards.svelte";
  import Mark from "./Mark.svelte";
  import { dayOf, isStretch, type Quiet } from "./quiet";
  import type { CalendarStore, Ev } from "./store.svelte";
  import TaskChip from "./TaskChip.svelte";
  import "./bar.css";
  import { toHHMM } from "../calendar-time";

  let { cal, beside, day, clock, open = null, onevent, ontodo, onpull }: {
    cal: CalendarStore; beside: Beside; day: Date; clock: Date; open?: string | null;
    onevent: (ev: Ev, el: Element) => void; ontodo: (t: Due, d: Date, el: Element) => void; onpull: (e: PointerEvent, t: Due) => void;
  } = $props();

  const now = $derived(beside.quiet.filter((q) => q.from <= day && q.to > day));
  const all = $derived(runs(beside.events).filter((r) => !isStretch(r)));
  const long = $derived(longThings(all, day));
  const born = $derived(long.filter((r) => r.kind === "birthday" && r.from <= day));
  const cards = $derived(long.filter((r) => r.kind !== "birthday" && r.from <= day));
  // What begins in the next seven days, one line each.
  type Soon = { key: string; name: string; when: string; tone: string; cake: boolean; go: ((el: Element) => void) | null };
  const soon = $derived.by((): Soon[] => [
    ...beside.quiet.filter((q) => q.from > day && daysBetween(day, q.from) <= 7).map((q) => ({ from: q.from, to: q.to, key: q.key, name: q.name, tone: q.tone, cake: false, go: goOf(q) })),
    ...long.filter((r) => r.from > day).map((r) => ({ from: r.from, to: r.to, key: r.key, name: r.kind === "birthday" ? `${r.name}'s birthday` : r.name, tone: cal.runColor(r), cake: r.kind === "birthday", go: (el: Element) => openRun(r, el) })),
  ].sort((a, b) => +a.from - +b.from).slice(0, 6).map(({ from, to, ...x }) => ({ ...x, when: dayCount(from, to, day, clock).text })));

  const todo = $derived(beside.dueOn(day).toSorted((a, b) => (a.time?.s ?? -1) - (b.time?.s ?? -1)));
  let more = $state(false);
  const MORE = 12;
  const jarvis = $derived(!isOff(AREAS, prefs.hidden, "/jarvis"));

  function openRun(r: Run<Ev>, el: Element) { const ev = instanceOn(r, day); if (!cal.openPerson(ev, el)) onevent(ev, el); }
  function goOf(q: Quiet<Ev>) {
    if (q.trip) return () => void goto("/plan/travel");
    return q.events.length ? (el: Element) => onevent(q.events[0], el) : null;
  }
</script>

{#each born as r (r.key)}
  {@const p = cal.person(r.events[0])}
  <section class="card born">
    <Mark is="cake" />
    <div>
      <h2>{r.name}'s birthday</h2>
      {#if r.events[0].turning}<p>Turns {r.events[0].turning}.</p>{/if}
      {#if p?.gift}<p>Gift idea: {p.gift}</p>{/if}
      {#if p?.note.trim()}<p class="note">{p.note.trim()}</p>{/if}
      {#if p}
        <span class="ways">
          <button class="link" onclick={(e) => cal.openPerson(r.events[0], e.currentTarget)}>Change it</button>
          {#if jarvis}<button class="link" onclick={() => { begin(`Change ${p.name}'s birthday to `); goto("/jarvis"); }}>Jarvis can change it</button>{/if}
        </span>
      {:else}<button class="link" onclick={(e) => onevent(r.events[0], e.currentTarget)}>Open the event</button>{/if}
    </div>
  </section>
{/each}

{#each now as q (q.key)}
  {@const go = goOf(q)}
  <svelte:element this={go ? "button" : "div"} class="quiet daycard stretch" role={go ? undefined : "note"} style:--tone={q.tone} onclick={go && ((e: MouseEvent) => go(e.currentTarget as Element))}><span class="serif-i">{q.name}</span><small>{dayOf(q, day)}</small></svelte:element>
{/each}

<DayCards {cal} runs={cards} {day} today={clock} {open} onopen={openRun} />

<section class="card todo">
  <h2>{todo.length ? "To do on this day" : "Nothing to do on this day"}</h2>
  {#if todo.length}
    <ul>
      {#each todo as t (t.key)}
        <li><TaskChip due={t} {beside} wrap onopen={(el) => ontodo(t, day, el)} onpull={(e) => onpull(e, t)} />{#if t.time}<small>{toHHMM(t.time.s)}</small>{/if}</li>
      {/each}
    </ul>
  {/if}
  {#if beside.someday.length}
    <button class="link" aria-expanded={more} onclick={() => (more = !more)}>{more ? "Hide the others" : `Pull in another, ${beside.someday.length} without a day`}</button>
    {#if more}
      <ul class="others">
        {#each beside.someday.slice(0, MORE) as t (t.key)}
          <li><TaskChip due={t} {beside} wrap onopen={(el) => ontodo(t, day, el)} onpull={(e) => onpull(e, t)} /></li>
        {/each}
      </ul>
      {#if beside.someday.length > MORE}<a href="/plan/todo">All to-dos</a>{/if}
    {/if}
  {/if}
</section>

{#if soon.length}
  <section class="soon pane bare" aria-label="Soon">
    {#each soon as x (x.key)}
      <svelte:element this={x.go ? "button" : "div"} class="line daycard" role={x.go ? undefined : "note"} style:--tone={x.tone} onclick={x.go && ((e: MouseEvent) => x.go!(e.currentTarget as Element))}>
        {#if x.cake}<Mark is="cake" />{:else}<i class="dot" aria-hidden="true"></i>{/if}<span>{x.name}</span><small>{x.when}</small>
      </svelte:element>
    {/each}
  </section>
{/if}

<style>
  h2 { margin: 0; font-size: 16px; font-weight: 700; }
  p { margin: 2px 0 0; font-size: 13.5px; color: var(--ink-soft); }
  .note { white-space: pre-line; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 3; line-clamp: 3; overflow: hidden; }
  .born { display: flex; gap: 12px; padding: 14px 16px; font-size: 18px; }
  .born > :global(.mark) { color: var(--born, var(--gold)); }
  a, .link { display: inline-flex; align-items: center; min-height: 28px; padding: 0; font-size: 13px; color: var(--ink-soft); text-decoration: underline; text-underline-offset: 3px; text-align: left; }
  .ways { display: flex; flex-wrap: wrap; gap: 0 16px; }
  .quiet { display: flex; align-items: baseline; gap: 12px; width: 100%; padding: 12px 18px; border-radius: 18px; text-align: left; background-color: color-mix(in oklab, var(--tone) var(--stretch), var(--card)); text-shadow: none; } /* it lies on the wallpaper itself, so it is no veil as over the hours */
  .quiet .serif-i { flex: 1; min-width: 0; overflow-wrap: anywhere; font-size: 25px; line-height: 1.05; color: color-mix(in oklab, var(--tone) 55%, var(--ink)); }
  small { font-size: 12.5px; color: var(--ink-soft); font-variant-numeric: tabular-nums; white-space: nowrap; }
  .todo { padding: 14px 16px 10px; }
  ul { list-style: none; margin: 8px 0 4px; padding: 0; display: grid; grid-template-columns: minmax(0, 1fr); gap: 4px; }
  li { display: flex; align-items: center; gap: 8px; }
  li :global(.task) { flex: 1; min-height: 34px; overflow-wrap: anywhere; margin: 0; font-size: 14px; line-height: 19px; --box: 34px; --ring: 17px; }
  .others :global(.task) { border-style: dashed; }
  .soon { display: grid; grid-template-columns: minmax(0, 1fr); gap: 2px; padding: 0 6px; }
  :global(html[data-bg="pic"]) .soon.pane.bare { margin-inline: 0; padding: 10px 6px; } /* on a picture it is a card like those above it, as wide as they are */
  .line { display: flex; align-items: center; gap: 10px; min-height: 28px; padding: 0 10px; border-radius: 999px; text-align: left; font-size: 13.5px; }
  .line > :global(.mark) { color: var(--born, var(--gold)); margin: 0 -3px; }
  .line span { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .dot { flex: none; width: 9px; height: 9px; border-radius: 50%; background: var(--tone); }
  button.quiet, button.line { transition: transform 160ms var(--ease-out), background-color 150ms var(--ease-out); }
  button.quiet:active, button.line:active { transform: scale(0.98); }
  @media (hover: hover) and (pointer: fine) {
    button.quiet:hover { background: color-mix(in oklab, var(--tone) calc(var(--stretch) + 6%), var(--card)); }
    button.line:hover { background: var(--hover); }
    a:hover, .link:hover { color: var(--ink); }
  }
  @media (max-width: 720px) {
    a, .link, .line { min-height: 44px; }
    li :global(.task) { min-height: 44px; font-size: 15px; --box: 44px; }
  }
</style>
