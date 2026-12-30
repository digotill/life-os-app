<!-- What to do on a trip, or in the town at home: a box for what he wants, the best day and hour for each from Claude, and the plan by day.
     Claude gets the place, the dates, these words and what is in the plan (travel.rs). It books nothing. At home there is no trip to keep
     things in, so a thing goes to the calendar. -->
<script lang="ts">
  import { tick } from "svelte";
  import KeyLink from "$lib/ui/KeyLink.svelte";
  import { calm } from "$lib/claude";
  import { badDay, dateField } from "$lib/ui/DatePop.svelte";
  import { parseClock, toHHMM } from "$lib/calendar-time";
  import { invoke } from "@tauri-apps/api/core";
  import { inOrder } from "$lib/home/order";
  import { attempt, takeFocus } from "$lib/run";
  import { addEvent, putEvent } from "$lib/shell/do";
  import { shownCalendars } from "$lib/overview/overview";
  import { offerBack } from "$lib/undo.svelte";
  import { parse, plus } from "$lib/plan-logic";
  import { openLink } from "$lib/home/home";
  import { hold } from "$lib/mind/autosave";
  import { addSteps, planWith, removeStep, setPlace, setStep, tick as tickLine, trips, type Step, type Trip } from "./life";
  import { daysOf } from "./here-logic";
  import { byDay, mapsLink, moment, times, townIn } from "./life-logic";
  import { planning, sameName } from "./planning.svelte";

  let { t = null, guess = "", town = "", over = false, today, reload }: { /** the trip is made: only what was done */ over?: boolean; /** none: a plan at home */ t?: Trip | null; /** the town he is in, while the trip says no more than the country */ guess?: string; town?: string; today: string; /** the files were changed */ reload: () => unknown } = $props();
  // svelte-ignore state_referenced_locally
  const file = t?.file ?? "", p = planning(file), ask = p.online;
  /** The towns of the trip. One is planned for at a time. */
  const places = $derived(t ? (guess ? [guess] : t.places.length ? t.places : [townIn(t.name)].filter(Boolean)) : []);
  const where = $derived((t ? places.find((x) => x === p.where) ?? places[0] ?? "" : p.where ?? town).trim());
  let another = $state("");
  /** The town that was only a guess goes into the file, in place of a country that stood there. */
  async function settle() {
    if (!t || !where || t.places.includes(where)) return;
    const old = guess ? [...t.places] : [];
    await setPlace(file, where);
    for (const x of old) await setPlace(file, x, true);
  }
  async function addPlace(e?: Event) {
    e?.preventDefault();
    const x = another.trim();
    if (!x) return;
    another = "";
    if (await run(async () => { await settle(); await setPlace(file, x); })) p.where = t?.places.find((y) => y.toLowerCase() === x.toLowerCase()) ?? x; else another = x;
  }
  async function dropPlace(x: string) {
    if (await run(() => setPlace(file, x, true))) offerBack("Took out", x, () => setPlace(file, x));
  }
  const steps = $derived(over ? (t?.steps ?? []) : (t?.steps ?? []).filter((s) => s.day || s.done));
  /** Things without a day: they wait below the plan until one is chosen. */
  const ideas = $derived(over ? [] : (t?.steps ?? []).filter((s) => !s.day && !s.done));
  const free = $derived(t ? daysOf(t.from, t.to, today, plus) : []);
  let idea = $state(""), placing = $state(""); // the words of a new one, and the one that gets a day (its line in the file)
  async function addIdea(e: SubmitEvent) {
    e.preventDefault();
    const title = idea.trim();
    if (!title) return;
    idea = ""; // empty at once, so a second Enter cannot add it twice
    if (!(await run(() => addSteps(file, [{ title }])))) idea = title;
  }
  async function putOn(s: Step, day: string) {
    if (!day || !(await run(() => setStep(file, s, { ...s, day })))) return;
    placing = "";
    offerBack("Moved", s.title, async () => {
      const now = (await trips()).find((x) => x.file === file)?.steps.find((x) => x.title === s.title && x.day === day);
      if (now) await setStep(file, now, { ...now, day: "" });
      await reload();
    });
  }
  let problem = $state("");
  const read = () => { problem = ""; return reload(); }, say = (m: string) => (problem = m); // a write that works takes the last error away
  const run = (f: () => Promise<unknown>) => attempt(f, read, say), ticks = inOrder(read, say);
  /** A line without its box, so its row stays the same one when it is ticked. */
  const bodyOf = (s: Step) => s.raw.replace(/^\s*[-*+] (\[[ xX]\] )?/, "");

  const from = $derived(t?.from && t.from > today ? t.from : today);
  async function plan(ideas: boolean, wish = p.wish) {
    if (ask.busy || !where) return;
    problem = "";
    if (wish === p.wish) p.sent = wish.trim();
    if (t && !t.places.includes(where)) await run(settle); // so it is there next time
    p.ask(where, (id) => planWith(id, { file, place: where, from: t?.from ? from : "", to: t?.to ?? "", wish, ideas }));
  }
  const drop = (s: Step) => { p.not(s); offerBack("Not this:", s.title, async () => p.again(s)); };

  // What is in the calendar already, so nothing goes in twice. Unknown: then every thing can be added.
  let events = $state.raw<{ title: string; start: string }[]>([]);
  const inCalendar = (s: Step) => !!s.day && events.some((e) => e.title.trim().toLowerCase() === s.title.trim().toLowerCase() && Math.abs(+new Date(e.start) - +new Date(`${s.day}T12:00`)) < 36 * 36e5);
  async function readEvents() {
    const days = [...steps, ...p.items].map((s) => s.day).filter(Boolean).sort();
    if (!days.length) return;
    try { events = await invoke("calendar_events", { calendars: await shownCalendars(), from: parse(plus(days[0], -1)).toISOString(), to: parse(plus(days.at(-1)!, 2)).toISOString() }); } catch { /* no calendar, or offline */ }
  }
  const daysNow = $derived([...steps, ...p.items].map((s) => s.day).sort().join());
  $effect(() => { daysNow; void readEvents(); window.addEventListener("calendar", readEvents); return () => window.removeEventListener("calendar", readEvents); });
  let zone: Promise<string> | undefined, zoneOf = "";
  /** The thing as an event, at the hour of the place itself. Without an hour it is for the whole day. */
  async function eventOf(s: Step) {
    const at = times(s), more = { title: s.title, location: s.place, note: [s.why, s.tip, s.link].filter(Boolean).join("\n") };
    if (!at) return { ...more, start: s.day, end: plus(s.day, 1), allDay: true };
    if (!zone || zoneOf !== where) { zoneOf = where; zone = where ? invoke<string>("travel_zone", { place: where }).catch(() => "") : Promise.resolve(""); }
    const z = (await zone) || Intl.DateTimeFormat().resolvedOptions().timeZone;
    return { ...more, start: moment(at.start, z), end: moment(at.end, z) };
  }

  /** Into the plan of the trip, and what has a day into the calendar too, with one Undo. The card stays and says where it went. */
  let keeping = $state<string[]>([]);
  async function keep(all: Step[]) {
    const some = all.filter((s) => !p.kept[s.title] && !keeping.includes(s.title)).map((s) => $state.snapshot(s) as Step);
    if (!some.length) return;
    keeping.push(...some.map((s) => s.title));
    try { await keepAll(some); } finally { keeping = keeping.filter((x) => !some.some((s) => s.title === x)); }
  }
  async function keepAll(some: Step[]) {
    // A loose idea that gets its day is changed, not added a second time.
    const same = sameName;
    const moved = some.flatMap((s) => { const old = s.day ? ideas.find((i) => same(i, s)) : undefined; return old ? [{ old, s }] : []; }), added = some.filter((s) => !moved.some((m) => m.s === s));
    const ok = await run(async () => {
      for (const { old, s } of moved) {
        const now = (await trips()).find((x) => x.file === file)?.steps.find((x) => !x.day && same(x, old)); // each change can move the lines
        if (now) await setStep(file, now, { ...now, ...s, place: s.place || now.place, line: now.line, raw: now.raw }); else added.push(s);
      }
      if (added.length) await addSteps(file, added);
    });
    if (!ok) return;
    const undo: (() => Promise<void>)[] = [];
    let fault = "";
    for (const s of some) {
      let to = "On your trip";
      if (s.day && inCalendar(s)) to = "On your trip. It was in your calendar already";
      else if (s.day && !fault) try { undo.push(await putEvent(await eventOf(s))); to = "On your trip and in your calendar"; } catch (e) { fault = String(e); }
      p.put(s, to);
    }
    if (fault) problem = `It is on your trip, but not in your calendar. ${fault}`;
    offerBack(undo.length ? "On your trip and in your calendar:" : "On your trip:", some.length === 1 ? some[0].title : `${some.length} things`, async () => {
      for (const s of some) {
        const now = (await trips()).find((x) => x.file === file)?.steps.findLast((x) => x.title.toLowerCase() === s.title.toLowerCase() && x.day === s.day && x.start === s.start);
        const old = moved.find((m) => m.s === s)?.old;
        if (now && old) await setStep(file, now, old);
        else if (now) await invoke("life_check_remove", { file, line: now.line, raw: now.raw });
      }
      for (const f of undo) await f();
      some.forEach((s) => p.back(s));
      await reload();
    });
  }
  let sending = $state<Step | null>(null);
  /** Into the calendar, at the hour of the place itself. */
  async function toCalendar(s: Step) {
    if (!s.day || sending) return;
    sending = s;
    const ok = await run(async () => {
      await addEvent({ ...(await eventOf(s)), back: t ? undefined : () => p.back(s) });
    });
    sending = null;
    if (ok && !t) p.put(s, "In your calendar");
  }

  // One thing is typed or changed at a time: "new", or the line of the one that is open.
  let open = $state<"" | "new" | number>("");
  let was = $state.raw<Step | null>(null), form = $state<HTMLElement>(), saving = $state(false);
  let draft = $state({ title: "", place: "", day: "", start: "", end: "" });
  const badTime = $derived([draft.start, draft.end].some((x) => x.trim() && parseClock(x) === null));
  const start = (s: Step | null) => { was = s; draft = { title: s?.title ?? "", place: s?.place ?? "", day: s?.day ?? "", start: s?.start ?? "", end: s?.end ?? "" }; open = s ? s.line : "new"; };
  const time = (x: string) => { const m = x.trim() ? parseClock(x) : null; return m === null ? "" : toHHMM(m); };
  /** False when it did not reach the file. */
  async function save(e?: Event) {
    e?.preventDefault();
    if (saving || badTime || badDay(form)) return false;
    if (!draft.title.trim()) { open = ""; return true; }
    const next = { ...(was ?? {}), ...draft, start: time(draft.start), end: time(draft.end) } as Step, old = was;
    saving = true;
    const ok = await run(() => (old ? setStep(file, old, next) : addSteps(file, [next])));
    saving = false;
    if (!ok) return false;
    if (old) open = "";
    else { start(null); await tick(); form?.querySelector("input")?.focus(); }
    return true;
  }
  $effect(() => { if (open !== "") return hold(save); });
  const esc = (e: KeyboardEvent) => { if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); open = ""; } };

  const day = (d: string) => (d ? parse(d).toLocaleDateString("en-GB", { weekday: "long", day: "numeric", month: "long" }) : "No day yet");
  const host = (l: string) => { try { return new URL(l).host.replace(/^www\./, ""); } catch { return ""; } };
  const wait = $derived(`${ask.secs < 20 ? "This takes a minute or two." : `${ask.secs} seconds so far.`} You can leave the page, it goes on.`);
</script>

{#snippet facts(s: Step)}
  <span class="when">{#if s.start}<b>{s.start}</b>{#if s.end}<small>to {s.end}</small>{/if}{:else}<small>Any time</small>{/if}</span>
{/snippet}
{#snippet more(s: Step)}
  {#if s.place && s.place.toLowerCase() !== s.title.toLowerCase()}<button class="place" aria-label="{s.place} on Google Maps" onclick={() => openLink(mapsLink(s.place, places.length > 1 ? "" : where)).catch((e) => (problem = String(e)))}>{s.place}</button>{/if}
  {#if s.why}<span class="why">{s.why}</span>{/if}
  {#if s.tip}<span class="tip">{s.tip}</span>{/if}
{/snippet}
{#snippet page(s: Step)}{#if s.link}<button class="link" onclick={() => openLink(s.link)}>{host(s.link)}</button>{/if}{/snippet}
{#snippet editor()}
  <form class="ed" bind:this={form} onsubmit={save}>
    <input class="field grow" bind:value={draft.title} placeholder="What to do" aria-label="What to do" use:takeFocus onkeydown={esc} />
    <input class="field" bind:value={draft.place} placeholder="Where" aria-label="Where it is" onkeydown={esc} />
    <input class="field" data-date use:dateField={[draft.day, (v) => (draft.day = v)]} aria-label="Day" />
    <input class="field t" bind:value={draft.start} placeholder="18:00" aria-label="Starts" aria-invalid={!!draft.start.trim() && parseClock(draft.start) === null} onkeydown={esc} />
    <input class="field t" bind:value={draft.end} placeholder="19:30" aria-label="Ends" aria-invalid={!!draft.end.trim() && parseClock(draft.end) === null} onkeydown={esc} />
    <span class="acts"><button class="btn sm pri" disabled={saving || badTime || !draft.title.trim()}>{was ? "Save" : "Add"}</button><button type="button" class="btn sm" onclick={() => (open = "")}>{was ? "Cancel" : "Done"}</button></span>
  </form>
{/snippet}

{#snippet found()}
<div class="found">
  <div class="fhead"><p>{ask.busy ? "Found so far" : ask.note}</p>{#if t && p.items.filter((s) => !p.kept[s.title]).length > 1}<button class="btn sm" disabled={!!keeping.length} onclick={() => keep(p.items)}>Add all to the trip</button>{/if}{#if !ask.busy}<button class="btn sm" onclick={() => p.clear()}>Clear</button>{/if}</div>
  <div class="days">
    {#each byDay(p.items) as g (g.day)}
      <div class="day">
        <h3>{day(g.day)}</h3>
        {#each g.steps as s (s.title)}
          <article class="step">
            {@render facts(s)}
            <div class="txt"><b class="title">{s.title}</b>{@render more(s)}
              <span class="acts">
                {#if p.kept[s.title]}<span class="went"><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3.5 8.5l3 3 6-7" /></svg>{p.kept[s.title]}</span>
                {:else}
                  {#if t}<button class="btn sm pri" disabled={keeping.includes(s.title)} onclick={() => keep([s])}>{keeping.includes(s.title) ? "Adding" : "Add to trip"}</button>
                  {:else if s.day}<button class="btn sm pri" disabled={!!sending} onclick={() => toCalendar(s)}>{sending === s ? "Adding" : "Add to calendar"}</button>{/if}
                  <button class="btn sm" aria-label="Not this: {s.title}" onclick={() => drop(s)}>Not this</button>
                {/if}{@render page(s)}
              </span>
            </div>
          </article>
        {/each}
      </div>
    {/each}
  </div>
</div>
{/snippet}

<section class="planner pane bare">
  <header>
    <h2>{#if t}The <span class="serif-i">plan</span>{:else}Things to <span class="serif-i">do</span>{/if}</h2>
    {#if t}
      <div class="where" role="group" aria-label="The towns of this trip"><span>in</span>
        {#each places as x (x)}
          <span class="town" class:on={x === where && places.length > 1}><button aria-pressed={x === where} onclick={() => (p.where = x)}>{x}</button>{#if t.places.length > 1 && !over}<button class="x" aria-label="Take {x} out of the trip" onclick={() => dropPlace(x)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 5l6 6M11 5l-6 6" /></svg></button>{/if}</span>
        {/each}
        {#if !over}<form onsubmit={addPlace}><input bind:value={another} onblur={() => addPlace()} placeholder={places.length ? "Another town" : "Which town?"} aria-label="Another town of this trip" spellcheck="false" /></form>{/if}
      </div>
    {:else}<label class="where"><span>in</span><input value={p.where ?? town} oninput={(e) => (p.where = e.currentTarget.value)} placeholder="which town?" aria-label="The town" spellcheck="false" /></label>{/if}
  </header>

  {#if !over}
  <div class="box">
    <textarea bind:value={p.wish} oninput={() => ask.problem && ask.clear()} rows="2" aria-label="What you want to do" placeholder={t ? "See the castle when it is quiet and sunny. A long lunch near the water. The tram at 6." : "A day out with a friend, something new, not too dear."}></textarea>
    <div class="row">
      <button class="btn pri" disabled={ask.busy || !where || !p.wish.trim()} onclick={() => plan(false)}>Find the best times</button>
      <button class="btn" disabled={ask.busy || !where} onclick={() => plan(true)}>Give me ideas</button>
      <small>Claude gets the town, the dates, these words and the plan. It books nothing.</small>
    </div>
  </div>
  {/if}

  {#if ask.busy}
    <div class="busy" role="status">{#key ask.secs}<span class="dot"></span>{/key}<b>{ask.doing}</b><span class="soft">{wait}</span><button class="btn sm" onclick={() => ask.stop()}>Stop</button></div>
    {#if p.items.length}{@render found()}{/if}
  {:else if ask.problem}
    <div class="busy" role="alert"><p class:bad={!calm(ask.problem)}>{ask.problem}</p><KeyLink problem={ask.problem} /></div>
  {:else if ask.done}
    {#if p.items.length}{@render found()}
    {:else if ask.note}<p class="soft">{ask.note}</p>{/if}
  {/if}
  {#if problem}<p class="bad" role="alert">{problem}</p>{/if}

  {#if t && !over}
    <div class="ideas">
      <h3>Ideas{#if !ideas.length}<small>What you might do. Give it a day when you know.</small>{/if}{#if ideas.length && where}<button class="btn sm" disabled={ask.busy} onclick={() => plan(false, "Find a good day and hour for each of my loose ideas.")}>Let Claude find days</button>{/if}</h3>
      {#each ideas as s (s.raw)}
        {#if open === s.line}{@render editor()}
        {:else}
          <article class="idea">
            <div class="txt"><button class="title" aria-label="Edit {s.title}" onclick={() => start(s)}>{s.title}</button>{@render more(s)}{@render page(s)}</div>
            <button class="btn sm" aria-expanded={placing === s.raw} aria-label="Put {s.title} on a day" onclick={() => (placing = placing === s.raw ? "" : s.raw)}>Pick a day</button>
            <button class="x" aria-label="Delete {s.title}" onclick={() => run(() => removeStep(file, s))}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 5l6 6M11 5l-6 6" /></svg></button>
            {#if placing === s.raw}
              <div class="pick" role="group" aria-label="The day for {s.title}">{#each free as d (d)}<button class="btn sm" onclick={() => putOn(s, d)}>{parse(d).toLocaleDateString("en-GB", { weekday: "short", day: "numeric", month: "short" })}</button>{/each}</div>
            {/if}
          </article>
        {/if}
      {/each}
      <form class="new" onsubmit={addIdea}><input bind:value={idea} placeholder="Something I might do" aria-label="New idea" /><button class="btn sm" disabled={!idea.trim()}>Add</button></form>
    </div>
  {/if}

  {#if t}
    {#if steps.length}
      <div class="days kept">
        {#each byDay(steps) as g (g.day)}
          <div class="day">
            <h3>{day(g.day)}{#if g.day === today}<small>Today</small>{:else if g.day === plus(today, 1)}<small>Tomorrow</small>{/if}</h3>
            {#each g.steps as s, i (`${bodyOf(s)}|${g.steps.slice(0, i).filter((x) => bodyOf(x) === bodyOf(s)).length}`)}
              {#if open === s.line}{@render editor()}
              {:else}
                <article class="step" class:done={s.done}>
                  {@render facts(s)}
                  <div class="txt">
                    <button class="title" aria-label="Edit {s.title}" onclick={() => start(s)}>{s.title}</button>{@render more(s)}
                    <span class="acts">
                      {#if inCalendar(s)}<span class="went">In your calendar</span>{:else if s.day && !s.done && !over}<button class="btn sm" disabled={!!sending} onclick={() => toCalendar(s)}>{sending === s ? "Adding" : "Add to calendar"}</button>{/if}{@render page(s)}
                    </span>
                  </div>
                  <button class="tick" role="checkbox" aria-checked={s.done} aria-label="{s.title}{s.done ? ', done' : ''}" onclick={() => tickLine(file, s, ticks)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 8.5l2.6 2.5L12 5.5" /></svg></button>
                  <button class="x" aria-label="Delete {s.title}" onclick={() => run(() => removeStep(file, s))}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 5l6 6M11 5l-6 6" /></svg></button>
                </article>
              {/if}
            {/each}
          </div>
        {/each}
      </div>
    {/if}
    {#if open === "new"}{@render editor()}{:else if !over}<button class="btn sm own" onclick={() => start(null)}>Add one yourself</button>{/if}
  {/if}
</section>

<style>
  .planner { margin-top: 26px; }
  header { display: flex; flex-wrap: wrap; align-items: baseline; gap: 4px 10px; }
  h2 { margin: 0; font-size: 26px; font-weight: 700; letter-spacing: -0.01em; }
  h2 .serif-i { font-size: 1.12em; color: var(--accent); }
  .where { display: flex; align-items: baseline; gap: 8px; min-width: 0; font-size: 18px; color: var(--ink-soft); }
  .where input { field-sizing: content; min-width: 90px; max-width: 320px; min-height: 34px; padding: 2px 10px; border: 0; border-radius: 10px; background: var(--field); font-size: 18px; font-weight: 600; color: var(--ink); }
  .where { flex-wrap: wrap; }
  .town { display: inline-flex; align-items: center; border-radius: 10px; background: var(--field); color: var(--ink); }
  .town button:first-child { min-height: 34px; padding: 2px 10px; border-radius: 10px; font-size: 18px; font-weight: 600; overflow-wrap: anywhere; }
  .town.on { background: var(--accent); color: var(--accent-ink); }
  .town.on .x { color: inherit; }
  .where form input { min-width: 130px; font-size: 16px; font-weight: 400; background: none; }
  .where form input:focus { background: var(--field); }
  .went { display: inline-flex; align-items: center; gap: 6px; min-height: 28px; font-size: 14px; font-weight: 600; color: var(--accent); }
  .went svg { width: 15px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .box { margin-top: 12px; padding: 12px 12px 12px 18px; border-radius: 22px; background: var(--hover); }
  .box:focus-within { outline: 2px solid color-mix(in oklab, var(--accent) 55%, transparent); outline-offset: 1px; }
  .box textarea { display: block; width: 100%; min-height: 56px; max-height: 240px; padding: 4px 0; border: 0; background: none; box-shadow: none; outline: none; font-size: 17px; line-height: 1.45; color: var(--ink); }
  .row { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 10px; margin-top: 8px; }
  .row small { flex: 1 1 240px; font-size: 13px; color: var(--ink-soft); }
  .busy { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 12px; min-height: 52px; margin-top: 10px; }
  .busy p, .fhead p { margin: 0; }
  .dot { width: 10px; height: 10px; border-radius: 50%; background: var(--accent); animation: beat 900ms var(--ease-out); }
  @keyframes beat { from { opacity: 0.35; transform: scale(0.7); } }
  .soft { font-size: 14px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .bad { color: var(--bad); }
  .found { margin-top: 14px; padding: 16px 18px 6px; border-radius: 22px; border: 1.5px dashed color-mix(in oklab, var(--accent) 50%, transparent); }
  .fhead { display: flex; align-items: center; gap: 10px; }
  .fhead p { flex: 1; min-width: 0; font-weight: 600; }
  .days { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(420px, 100%), 1fr)); gap: 10px 40px; margin-top: 14px; }
  .kept { margin-top: 20px; }
  .day { min-width: 0; }
  h3 { display: flex; align-items: baseline; gap: 10px; margin: 0 0 2px; padding-bottom: 6px; border-bottom: 1px solid var(--card-line); font-size: 16px; font-weight: 700; }
  h3 small { font-size: 13px; font-weight: 400; color: var(--ink-soft); }
  .step { display: flex; align-items: flex-start; gap: 14px; padding: 12px 0; }
  .when { flex: none; display: grid; width: 74px; white-space: nowrap; font-variant-numeric: tabular-nums; }
  .when b { font-size: 18px; line-height: 1.3; }
  small { font-size: 13px; color: var(--ink-soft); }
  .txt { flex: 1; min-width: 0; display: grid; justify-items: start; gap: 2px; overflow-wrap: anywhere; }
  .title { padding: 0; font-size: 17px; font-weight: 650; line-height: 1.35; text-align: left; }
  button.title { cursor: text; border-radius: 4px; }
  .place { max-width: 100%; padding: 0; border-radius: 8px; font-size: 14px; font-weight: 600; text-align: left; color: var(--accent); text-decoration: underline; text-decoration-color: transparent; text-underline-offset: 3px; transition: text-decoration-color 150ms var(--ease-out); }
  .why { font-size: 15px; line-height: 1.45; }
  .tip { font-size: 14px; line-height: 1.45; color: var(--ink-soft); }
  .acts { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .txt .acts:not(:empty) { margin-top: 6px; }
  .link { padding: 4px 6px; border-radius: 8px; font-size: 14px; color: var(--ink-soft); text-decoration: underline; text-underline-offset: 3px; }
  .done .title { color: var(--ink-faint); text-decoration: line-through; }
  .done :is(.why, .tip, .place) { opacity: 0.55; }
  .tick, .x { flex: none; display: grid; place-items: center; width: 26px; height: 26px; border-radius: 50%; }
  .tick { border: 1.5px solid var(--ink-faint); color: transparent; transition: transform 120ms var(--ease-out); }
  .tick[aria-checked="true"] { background: var(--accent); border-color: var(--accent); color: var(--accent-ink); }
  .x { color: var(--ink-faint); }
  .tick svg, .x svg { width: 15px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .ed { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; padding: 10px 0; }
  .ed .field { flex: 1 1 130px; min-width: 0; }
  .ed .grow { flex: 1 1 100%; }
  .ed .t { flex: 0 1 84px; }
  .ideas { margin-top: 20px; }
  .ideas h3 { flex-wrap: wrap; }
  .ideas h3 .btn { margin-left: auto; }
  .idea { display: flex; flex-wrap: wrap; align-items: flex-start; gap: 8px 12px; padding: 9px 0; }
  .idea .txt { flex: 1 1 200px; }
  .pick { display: flex; flex-wrap: wrap; gap: 8px; flex: 1 1 100%; }
  .new { display: flex; align-items: center; gap: 10px; max-width: 520px; margin-top: 6px; padding: 4px 6px 4px 14px; border-radius: 999px; background: var(--hover); }
  .new input { flex: 1; min-width: 0; min-height: 34px; padding: 0; border: 0; border-radius: 6px; background: none; }
  .new:focus-within { outline: 2px solid color-mix(in oklab, var(--accent) 55%, transparent); outline-offset: 1px; }
  .new input:focus-visible { outline: none; box-shadow: none; }
  .own { margin-top: 12px; }
  @media (hover: hover) and (pointer: fine) { .x:hover { color: var(--bad); background: var(--hover); } .link:hover { color: var(--ink); } .place:hover { text-decoration-color: currentColor; } }
  @media (max-width: 720px) {
    .where input, .town button:first-child { font-size: 16px; min-height: 44px; }
    .planner :global(.btn), .link, .place { min-height: 44px; }
    .place { text-decoration-color: currentColor; }
    .box { padding: 12px 14px; }
    .box .btn { flex: 1 1 auto; }
    .found { padding: 14px 12px 4px; }
    .fhead { flex-wrap: wrap; }
    .fhead p { flex: 1 1 100%; }
    .step { gap: 8px; }
    .when { width: 66px; } .when b { font-size: 17px; }
    .tick, .x { width: 44px; height: 44px; margin: -8px -4px 0 0; }
    .tick { background-clip: content-box; border: 0; position: relative; }
    .tick::before { content: ""; position: absolute; inset: 9px; border: 1.5px solid var(--ink-faint); border-radius: 50%; }
    .tick[aria-checked="true"] { padding: 9px; }
    .tick[aria-checked="true"]::before { border-color: var(--accent); }
    .tick svg { width: 18px; }
    .ed .field, .new input { min-height: 44px; font-size: 16px; }
  }
</style>
