<!-- An earlier day, only to read: his words set like a page of a book, then a small card for each thing there was. All of it is read
     from the disk: with the calendar still at Google, its saved copy. A day with nothing in it gets one kind line. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { fly } from "svelte/transition";
  import { invoke } from "@tauri-apps/api/core";
  import Art from "$lib/art/Art.svelte";
  import { fmtDate } from "$lib/fmt";
  import { readSessions } from "$lib/gym/gym";
  import { photosCached, url } from "$lib/media/library";
  import { AREAS } from "$lib/nav";
  import { shownCalendars } from "$lib/overview/overview";
  import { allTasks, dayLook, focusLog, habitTicks } from "$lib/plan";
  import { hm, parse, plus } from "$lib/plan-logic";
  import { isOff, shownCals } from "$lib/prefs-logic";
  import { prefs } from "$lib/prefs.svelte";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import Dish from "$lib/wellbeing/Dish.svelte";
  import { recipes } from "$lib/wellbeing/wellbeing";
  import { nothing, pageOf, paragraphs, pieces, type Got, type Pieces } from "./look-logic";

  let { date, text, grateful, ago, dir, found = "" }: {
    date: string; text: string; grateful: string[]; /** "Yesterday" */ ago: string;
    /** 1 when the page was turned forward, -1 back. */ dir: number; /** The line a search found on this day. */ found?: string;
  } = $props();

  type Ev = Got["events"][number];
  type Wide = Pick<Got, "tasks" | "focus" | "gym" | "photos"> & { dishes: Map<string, string> };
  const or = <T,>(p: Promise<T>, d: T) => p.catch(() => d); // one file that cannot be read leaves out its own card only
  const off = (href: string) => isOff(AREAS, prefs.hidden, href);

  // The long lists are read once for all days, so the next page of the book is there at once.
  let wide: Promise<Wide> | undefined;
  const lists = () => (wide ??= (async () => {
    const [tasks, focus, gym, food, photos] = await Promise.all([
      or(allTasks(), []), or(focusLog(), []), or(readSessions(), []), or(recipes(), []),
      photosCached().catch(() => null), // the saved scan only, as in Recap: hiding a photo takes it out of this file
    ]);
    return { tasks, focus, gym, photos: photos?.library ?? [], dishes: new Map(food.map((r) => [r.name.toLowerCase(), r.file])) };
  })());
  let home: Promise<boolean> | undefined; // the events are in Life OS
  async function eventsOf(d: string): Promise<Ev[]> {
    const span = { from: parse(d).toISOString(), to: parse(plus(d, 1)).toISOString() };
    if (await (home ??= invoke<{ own: boolean }>("calendar_home").then((h) => h.own))) return invoke<Ev[]>("calendar_events", { calendars: await shownCalendars(), ...span });
    const kept = await invoke<[{ id: string; primary: boolean }[], Ev[]] | null>("calendar_saved", span); // never the network
    const on = new Set(shownCals(kept?.[0] ?? [], prefs.calOff).map((c) => c.id));
    return kept?.[1].filter((e) => on.has(e.calendar_id)) ?? [];
  }

  const days = new Map<string, Pieces>();
  let got = $state.raw<{ date: string; p: Pieces; dishes: Wide["dishes"] }>();
  async function gather(d: string) {
    const [w, look, ticks, events] = await Promise.all([lists(), or(dayLook(d), null), or(habitTicks(d, d), {}), or(eventsOf(d), [])]);
    const p = pieces(d, { ...w, look, habits: ticks[d] ?? [], events });
    if (off("/calendar")) p.events = [];
    if (off("/photos")) p.photos = { n: 0, shown: [] };
    if (off("/fitness")) p.gym = [];
    if (off("/wellbeing/meals")) p.cooked = [];
    days.set(d, p);
    return { date: d, p, dishes: w.dishes };
  }
  async function show(d: string) {
    const held = days.get(d);
    if (held && got) got = { ...got, date: d, p: held };
    const now = await gather(d);
    if (d !== date) return;
    got = now;
    if (!days.has(plus(d, -1))) gather(plus(d, -1)); // the page before it, for the next press
  }
  $effect(() => { const d = date; untrack(() => show(d)); });
  $effect(() => {
    const f = () => { wide = home = undefined; days.clear(); show(date); };
    window.addEventListener("focus", f);
    return () => window.removeEventListener("focus", f);
  });

  const p = $derived(got?.date === date ? got.p : undefined);
  const lines = $derived(paragraphs(text)), thanks = $derived(grateful.map((g) => g.trim()).filter(Boolean));
  const words = $derived(lines.length + thanks.length > 0);
  const short = $derived(lines.length === 1 && text.length < 130); // one line stands in the middle, more is set as a page
  const at = $derived(parse(date));
  const dish = (name: string) => got?.dishes.get(name.toLowerCase()) ?? "";
  let broken = $state<Record<string, true>>({});
</script>

{#snippet card(kind: "done" | "events" | "photos" | "cooked" | "habits" | "focus" | "gym", i: number, title: string, n: string, body: import("svelte").Snippet, href = "")}
  <section class="card bit {kind}" style="--i: {i}" in:fly|global={{ y: 14, duration: 320, delay: 40 * i }}
    data-tell={kind === "done" ? "The to-dos you ticked on that day." : kind === "events" ? "What stood in the calendar on that day." : kind === "photos" ? "Photos and videos from that day."
      : kind === "cooked" ? "What you cooked on that day." : kind === "habits" ? "The habits you kept on that day." : kind === "focus" ? "Your quiet time on that day." : "Your training on that day."}>
    <h3>{#if href}<a {href}>{title}</a>{:else}{title}{/if}{#if n}<span>{n}</span>{/if}</h3>
    {@render body()}
  </section>
{/snippet}

<article class="look" aria-label="{ago}, {fmtDate(at, { day: 'numeric', month: 'long' })}">
  {#key date}
    <section class="card page rise" data-tell="An earlier day, to read." in:fly={{ x: 26 * dir, duration: 260 }}>
      <p class="run">{ago}</p>
      <h2>{fmtDate(at, { weekday: "long" })}<br /><span>{fmtDate(at, { day: "numeric", month: "long" })}</span></h2>
      <svg class="orn" viewBox="0 0 120 12" aria-hidden="true"><path d="M4 6h40M76 6h40M60 2l4 4-4 4-4-4z" /></svg>
      {#if words}
        <div class="words">
          {#each lines as l}<p class:short class:item={l.item} class:hit={!!found && l.text.includes(found)}>{l.text}</p>{/each}
          {#if thanks.length}<div class="thanks" class:alone={!lines.length}><b>Grateful for</b>{#each thanks as g}<p class:hit={!!found && g.includes(found)}>{g}</p>{/each}</div>{/if}
        </div>
      {:else if p}
        <div class="none" in:fly={{ y: 8, duration: 260 }}>
          {#if nothing(p)}<Art name="empty/journal" width={170} /><p>Nothing was kept on this day.</p>
          {:else}<p>No words on this day.</p>{/if}
        </div>
      {:else}<div class="none"></div>{/if}
      <p class="folio">Day {pageOf(date)} of {date.slice(0, 4)}</p>
    </section>
  {/key}

  {#if !p}
    <div class="bits" aria-hidden="true"><Skeleton cards={3} lines={2} min={210} /></div>
  {:else if !nothing(p)}
    {#key date}
      <div class="bits">
        {#if p.done.length}
          {#snippet body()}<ul class="ticks">{#each p.done as t}<li><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3.5 8.5l3 3 6-7" /></svg><span>{t}</span></li>{/each}</ul>{/snippet}
          {@render card("done", 0, "Ticked off", p.done.length > 3 ? String(p.done.length) : "", body)}
        {/if}
        {#if p.events.length}
          {#snippet body()}<ul class="when">{#each p.events as e (e.id)}<li><i>{e.time}</i><span>{e.title}</span></li>{/each}</ul>{/snippet}
          {@render card("events", 1, "Calendar", "", body, `/calendar/day?day=${date}`)}
        {/if}
        {#if p.photos.n}
          {#snippet body()}
            {#if p.photos.shown.length}
              <a class="pics" href="/photos?find={encodeURIComponent(fmtDate(at, { month: 'long', year: 'numeric' }))}" aria-label="Open the photos of {fmtDate(at, { month: 'long', year: 'numeric' })}">
                {#each p.photos.shown as f (f.path)}{#if !broken[f.path]}<img src={url(f.thumb)} alt="" loading="lazy" decoding="async" draggable="false" onerror={() => (broken[f.path] = true)} />{/if}{/each}
              </a>
            {/if}
          {/snippet}
          {@render card("photos", 2, p.photos.n === 1 ? "Photo" : "Photos", p.photos.n > 1 ? p.photos.n.toLocaleString("en-GB") : "", body)}
        {/if}
        {#if p.cooked.length}
          {#snippet body()}<ul class="dishes">{#each p.cooked as c}<li><div><Dish file={dish(c)} name={c} /></div><span>{c}</span></li>{/each}</ul>{/snippet}
          {@render card("cooked", 3, "Cooked", "", body)}
        {/if}
        {#if p.habits.length}
          {#snippet body()}<ul class="chips">{#each p.habits as h}<li>{h}</li>{/each}</ul>{/snippet}
          {@render card("habits", 4, "Habits", "", body)}
        {/if}
        {#if p.focus.minutes}
          {#snippet body()}
            <p class="big">{hm(p.focus.minutes)}</p>
            {#if p.focus.parts.length > 1}<ul class="when">{#each p.focus.parts as x}<li><i>{hm(x.minutes)}</i><span>{x.what || "Focus"}</span></li>{/each}</ul>
            {:else if p.focus.parts[0].what}<p class="soft">{p.focus.parts[0].what}</p>{/if}
          {/snippet}
          {@render card("focus", 5, "Focus", "", body)}
        {/if}
        {#if p.gym.length}
          {#snippet body()}{#each p.gym as g}<p class="big">{g.name}</p><p class="soft">{g.exercises.join(", ")}{#if g.sets}<br />{g.sets} {g.sets === 1 ? "set" : "sets"} in all{/if}</p>{/each}{/snippet}
          {@render card("gym", 6, "Training", "", body)}
        {/if}
      </div>
    {/key}
  {/if}
</article>

<style>
  .look { min-width: 0; }
  .page { display: grid; justify-items: center; min-height: 340px; padding: 30px clamp(22px, 8cqi, 72px) 20px; container-type: inline-size; }
  .run, .folio { margin: 0; font-size: 14px; color: var(--ink-soft); }
  h2 { margin: 12px 0 0; text-align: center; font-family: var(--serif); font-size-adjust: none; font-weight: 400; font-size: 21px; line-height: 1.15; color: var(--ink-soft); }
  h2 span { font-style: italic; font-size: 44px; line-height: 1.05; color: var(--accent); }
  .orn { width: 120px; height: 12px; margin: 14px 0 20px; fill: none; stroke: var(--gold); stroke-width: 1.2; }
  .words { width: 100%; max-width: 31em; font-family: var(--serif); font-size-adjust: none; font-size: 23px; line-height: 1.46; overflow-wrap: anywhere; hyphens: auto; }
  .words p { margin: 0; text-wrap: pretty; }
  .words p + p:not(.item) { text-indent: 1.3em; }
  .words > .short { text-align: center; font-size: 1.12em; text-wrap: balance; }
  .words > p:first-child:not(.item, .short)::first-letter { float: left; margin: 0.06em 0.09em 0 0; font-size: 3.05em; line-height: 0.78; color: var(--accent); }
  .words .item { padding-left: 1.3em; text-indent: -0.9em; }
  .words .item::before { content: "–"; margin-right: 0.4em; color: var(--accent); }
  .hit { border-radius: 6px; background: var(--gold-soft); box-shadow: 0 0 0 5px var(--gold-soft); }
  .thanks { margin-top: 26px; text-align: center; font-style: italic; }
  .thanks.alone { margin-top: 0; }
  .thanks b { display: block; margin-bottom: 4px; font: normal 600 19px/1.4 var(--sans); color: var(--ink-soft); }
  .thanks p + p { text-indent: 0 !important; }
  .none { display: grid; justify-items: center; align-content: center; gap: 10px; min-height: 120px; text-align: center; font-size: 17px; color: var(--ink-soft); }
  .none p { margin: 0; max-width: 24em; text-wrap: balance; }
  .folio { align-self: end; margin-top: 24px; font-variant-numeric: tabular-nums; }

  .bits { columns: 230px 3; column-gap: 16px; margin-top: 16px; }
  .bit { break-inside: avoid; margin: 0 0 16px; padding: 16px 18px; }
  h3 { display: flex; align-items: baseline; justify-content: space-between; gap: 10px; margin: 0 0 8px; font-size: 17px; font-weight: 700; }
  h3 a { color: inherit; text-decoration: underline; text-decoration-thickness: 1px; text-underline-offset: 4px; text-decoration-color: var(--ink-faint); }
  h3 span { font-size: 14px; font-weight: 400; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  ul { display: grid; gap: 6px; margin: 0; padding: 0; list-style: none; }
  li { min-width: 0; line-height: 1.35; overflow-wrap: anywhere; }
  .ticks li { display: grid; grid-template-columns: 16px minmax(0, 1fr); gap: 8px; }
  .ticks svg { width: 16px; height: 1.35em; fill: none; stroke: var(--good); stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .when li { display: grid; grid-template-columns: 62px minmax(0, 1fr); gap: 8px; }
  .when i { font-style: normal; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .pics { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 6px; }
  .pics img { width: 100%; aspect-ratio: 1; object-fit: cover; border-radius: 10px; }
  .pics img:only-child { grid-column: 1 / -1; aspect-ratio: 3 / 2; }
  .dishes li { display: grid; grid-template-columns: 64px minmax(0, 1fr); align-items: center; gap: 12px; }
  .dishes div { aspect-ratio: 3 / 2; overflow: hidden; border-radius: 10px; }
  .chips { display: flex; flex-wrap: wrap; }
  .chips li { padding: 4px 11px; border-radius: 999px; background: var(--gold-soft); font-size: 14.5px; }
  .big { margin: 0 0 6px; font-family: var(--serif); font-size-adjust: none; font-size: 34px; line-height: 1.1; color: var(--accent); overflow-wrap: anywhere; }
  .big:last-child { margin: 0; }
  .soft { margin: 0; font-size: 14.5px; color: var(--ink-soft); }
  .soft + .big { margin-top: 12px; }
  @media (max-width: 720px) {
    .page { min-height: 300px; padding: 20px 20px 16px; }
    h2 span { font-size: 36px; }
    .words { font-size: 21px; }
    .bits { columns: auto; }
    h3 a { display: flex; align-items: center; min-height: 44px; margin: -11px 0; }
  }
</style>
