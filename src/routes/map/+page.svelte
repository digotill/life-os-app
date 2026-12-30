<!-- Map: where is what today, and when do I have to leave? The map fills the page, the list beside it says the same in words.
     Places are made here, by their address or by a press on the map, and stay on this laptop (places.rs). -->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { addDays, hhmm, midnight } from "$lib/calendar-time";
  import { fmtDate } from "$lib/fmt";
  import { here, lookHere, mayLook, shutOut, toWindows } from "$lib/life/here.svelte";
  import { byDay, inLondon, leaveWords, long, placeless, waysOf, wayWords } from "$lib/life/places-logic";
  import { findPlaces, lookWay, places, stopsOf, type Found, type Place, type Stop } from "$lib/life/places.svelte";
  import Map, { type Pin } from "$lib/map/Map.svelte";
  import type { Spot } from "$lib/map/pieces";
  import { onPhone } from "$lib/phone";
  import { prefs, setPref } from "$lib/prefs.svelte";
  import { remember, sameOr } from "$lib/remember";
  import { takeFocus } from "$lib/run";
  import Segmented from "$lib/settings/Segmented.svelte";
  import Switch from "$lib/settings/Switch.svelte";
  import { closes } from "$lib/shell/first.svelte";
  import Problem from "$lib/ui/Problem.svelte";
  import Select from "$lib/ui/Select.svelte";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import { offerBack } from "$lib/undo.svelte";

  type Range = "today" | "week" | "all";
  const kept: { range?: Range; stops?: Stop[] } = remember("map", () => ({ range, stops }));
  let range = $state<Range>(kept.range ?? "today");
  let stops = $state.raw<Stop[]>(kept.stops ?? []); // of a week from today
  let loaded = $state(!!kept.stops);
  let problem = $state("");
  let now = $state(new Date());
  let map = $state<Map>();
  let chosen = $state("");
  /** A new place while it is made. `spot` is null until one is chosen. */
  let making = $state<{ words: string; name: string; spot: Spot | null; found: Found[] | null; busy: boolean; for?: string; /** a place that moves */ was?: Place } | null>(null);

  const say = (e: unknown) => { problem = String(e); };
  const run = async (f: () => Promise<unknown>) => { try { await f(); problem = ""; await load(); return true; } catch (e) { say(e); return false; } };
  async function load() {
    if (onPhone()) return; // the places stay on the laptop
    now = new Date();
    try {
      const day = midnight(now);
      const [, got] = await Promise.all([places.load(), stopsOf(day, addDays(day, 7))]);
      stops = sameOr(stops, got);
      if (/calendar|places/i.test(problem)) problem = "";
    } catch (e) {
      // Without a calendar the places still stand.
      if (!/^not (set up|signed in)$|^offline$/.test(String(e))) say(e);
    }
    loaded = true;
  }
  onMount(() => {
    void load().then(() => frame(true));
    if (prefs.position) void lookHere();
    const tick = setInterval(() => (now = new Date()), 30_000), focus = () => { void load(); if (prefs.position) void lookHere(); };
    window.addEventListener("focus", focus);
    return () => { clearInterval(tick); window.removeEventListener("focus", focus); };
  });

  const shown = $derived(range === "all" ? [] : stops.filter((s) => (range === "week" || new Date(s.all_day ? `${s.start}T00:00` : s.start) < addDays(midnight(now), 1)) && (s.all_day || new Date(s.end) > now)));
  const placed = $derived(shown.filter((s) => s.at));
  const none = $derived(placeless(shown, prefs.noPlace));
  const me = $derived(prefs.position && here.now?.by === "position" ? { lat: here.now.lat, lon: here.now.lon } : null);
  const pins = $derived<Pin[]>(places.list.filter((p) => range === "all" || p.home || p.name === chosen || placed.some((s) => s.at === p.name)).map((p) => ({ name: p.name, lat: p.lat, lon: p.lon, home: p.home, n: placed.filter((s) => s.at === p.name).length })));
  const open = $derived(places.list.find((p) => p.name === chosen));

  /** Everything that is asked for in one look. */
  function frame(at = false) {
    const on = pins.length ? pins : places.list;
    if (on.length) map?.show([...on, ...(me && on.some((p) => Math.hypot(p.lat - me.lat, p.lon - me.lon) < 1) ? [me] : [])], at);
    else if (me) map?.show([me], at, 13);
  }
  function choose(r: Range) { range = r; chosen = ""; making = null; queueMicrotask(() => frame()); }
  function pick(name: string) {
    making = null;
    chosen = chosen === name ? "" : name;
    const p = places.list.find((p) => p.name === chosen);
    if (p) map?.show([p]);
  }
  closes(() => !!chosen || !!making, () => { chosen = ""; making = null; });

  // ---- A new place ----

  const start = (title = "") => { chosen = ""; making = { words: "", name: "", spot: null, found: null, busy: false, ...(title ? { for: title } : {}) }; };
  async function search(e: SubmitEvent) {
    e.preventDefault();
    const m = making;
    if (!m || !m.words.trim() || m.busy) return;
    m.busy = true;
    try { m.found = await findPlaces(m.words); problem = ""; } catch (e) { say(e); }
    m.busy = false;
  }
  function take(f: Found) { if (!making) return; making.spot = { lat: f.lat, lon: f.lon }; making.name ||= f.name; map?.show([f], false, 16); }
  async function save(e: SubmitEvent) {
    e.preventDefault();
    const m = making;
    if (!m?.spot || !m.name.trim()) return;
    const name = m.name.trim().replace(/\s+/g, " ");
    if (!(await run(async () => { await places.set(m.was?.name ?? "", { name, ...m.spot!, home: m.was ? m.was.home : !places.list.length }); if (m.for) await places.event(m.for, name); }))) return;
    making = null;
    chosen = name;
  }
  const spot = (s: Spot) => { if (making) making.spot = s; else chosen = ""; };

  // ---- One place ----

  const other = $derived(places.list.filter((p) => p.name !== chosen));
  async function rename(p: Place, name: string) {
    if (!name.trim() || name === p.name) return;
    if (await run(() => places.set(p.name, { ...p, name }))) chosen = name.trim().replace(/\s+/g, " ");
  }
  function drop(p: Place) {
    void run(() => places.remove(p.name)).then((ok) => { if (ok) { chosen = ""; offerBack("Deleted", p.name, () => run(() => places.set("", $state.snapshot(p) as Place))); } });
  }
  const mins = (a: Place, b: Place, v: string) => { const n = Math.round(Number(v)); if (v.trim() && !(n >= 0)) return say("Type the minutes as a number"); if (n !== waysOf(a, b)) void run(() => places.way(a.name, b.name, n || 0)); };
  let asks = $state(""); // the way that is being looked up
  async function look(a: Place, b: Place) { asks = b.name; await run(async () => places.way(a.name, b.name, await lookWay(a.name, b.name))); asks = ""; }

  const NEW = "\n", NONE = "\n-"; // no name can be these
  const choice = $derived([{ value: NONE, label: "No place" }, ...places.list.map((p) => ({ value: p.name, label: p.name })), { value: NEW, label: "A new place…" }]);
  const never = (title: string, on: boolean) => { const t = title.toLowerCase(), rest = prefs.noPlace.filter((x) => x !== t); return setPref("noPlace", on ? [...rest, t] : rest); };
  const give = (title: string, at: string) => { if (at === NEW) start(title); else if (at === NONE) never(title, true).then(() => offerBack("No place for", title, () => never(title, false)), say); else void run(() => places.event(title, at)); };
  const dayName = (d: string) => { const n = Math.round((+new Date(`${d}T00:00`) - +midnight(now)) / 864e5); return n === 0 ? "Today" : n === 1 ? "Tomorrow" : fmtDate(new Date(`${d}T00:00`), { weekday: "long", day: "numeric", month: "short" }); };
  $effect(() => { if (!pins.some((p) => p.name === chosen) && !places.list.some((p) => p.name === chosen)) untrack(() => (chosen = "")); });
</script>

<div class="page-head">
  <div><h1 class="page-title">Map</h1></div>
  <div class="acts">
    <Segmented label="What the map shows" value={range} options={[{ v: "today", label: "Today" }, { v: "week", label: "This week" }, { v: "all", label: "My places" }]} onchange={choose} />
    <button class="btn pri" aria-expanded={!!making} onclick={() => (making ? (making = null) : start())}>Add a place</button>
  </div>
</div>
<Problem text={problem} />

{#if onPhone()}<p class="soft">Your places stay on the laptop.</p>{:else}
<div class="both">
  <section class="card land">
    <Map bind:this={map} {pins} {me} draft={making?.spot} {chosen} label="Map of your places" onpick={pick} onspot={making || chosen ? spot : undefined} />
    <div class="tools">
      <button class="btn round" aria-label="Nearer" onclick={() => map?.nearer(1)}><svg viewBox="0 0 16 16"><path d="M8 3v10M3 8h10" /></svg></button>
      <button class="btn round" aria-label="Farther" onclick={() => map?.nearer(-1)}><svg viewBox="0 0 16 16"><path d="M3 8h10" /></svg></button>
      <button class="btn round" aria-label="Show all" onclick={() => frame()}><svg viewBox="0 0 16 16"><path d="M3 6V3h3M10 3h3v3M13 10v3h-3M6 13H3v-3" /></svg></button>
      {#if me}<button class="btn round" aria-label="Where I am" onclick={() => map?.show([me], false, 15)}><svg viewBox="0 0 16 16"><circle cx="8" cy="8" r="3.4" /><path d="M8 1.5v2M8 12.5v2M1.5 8h2M12.5 8h2" /></svg></button>{/if}
    </div>
  </section>

  <section class="card side scrolls whole" aria-label="Places and events">
    {#if making}
      <h2>{making.for ? `Where is ${making.for}?` : making.was ? `Where is ${making.was.name}?` : "A new place"}</h2>
      <form class="line" onsubmit={search}>
        <input class="field" bind:value={making.words} placeholder="Address or name" aria-label="Address or name" maxlength="200" autocomplete="off" use:takeFocus />
        <button class="btn" disabled={making.busy || !making.words.trim()}>{making.busy ? "Looks…" : "Find"}</button>
      </form>
      {#if making.found}
        <ul class="found">
          {#each making.found as f (f.line + f.lat)}<li><button onclick={() => take(f)} aria-pressed={making.spot?.lat === f.lat && making.spot?.lon === f.lon}><strong>{f.name}</strong><span>{f.line}</span></button></li>
          {:else}<li class="soft">Nothing found. Try the postcode.</li>{/each}
        </ul>
      {/if}
      {#if making.spot}
        <form class="line" onsubmit={save}>
          <input class="field" bind:value={making.name} placeholder="Its name, like Home" aria-label="Name of the place" maxlength="60" autocomplete="off" />
          <button class="btn pri" disabled={!making.name.trim()}>Save</button>
        </form>
      {:else}<p class="soft">Or press the spot on the map. Then nothing is sent for the search.</p>{/if}
      <button class="btn sm end" onclick={() => (making = null)}>Cancel</button>
    {:else if open}
      {@const p = open}
      <button class="back" onclick={() => (chosen = "")}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M10 4L6 8l4 4" /></svg>All</button>
      {#key p.name}<input class="field name" value={p.name} aria-label="Name of the place" maxlength="60" autocomplete="off" onchange={(e) => rename(p, e.currentTarget.value)} />{/key}
      <label class="flip"><Switch small on={p.home} label="I live here" onchange={(home) => run(() => places.set(p.name, { ...p, home }))} />I live here</label>
      {#if other.length}
        <h3>How long it takes</h3>
        <ul class="ways">
          {#each other as o (o.name)}
            {@const n = waysOf(p, o)}
            <li><span class="to">{o.name}</span>
              {#if !n && inLondon(p) && inLondon(o)}<button class="btn sm" disabled={!!asks} onclick={() => look(p, o)}>{asks === o.name ? "Looks…" : "Look up"}</button>{/if}
              <input class="field num" inputmode="numeric" value={n || ""} placeholder="min" aria-label="Minutes to {o.name}" maxlength="3" onchange={(e) => mins(p, o, e.currentTarget.value)} />
            </li>
          {/each}
        </ul>
        {#if inLondon(p) && other.some((o) => !waysOf(p, o) && inLondon(o))}<p class="soft">Look up asks Transport for London for the way.</p>{/if}
      {/if}
      {#if p.events.length}
        <h3>What is here</h3>
        <ul class="evs">{#each p.events as e (e)}<li><span>{e}</span><button class="x" aria-label="{e} is not here" onclick={() => give(e, "")}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4.5 4.5l7 7M11.5 4.5l-7 7" /></svg></button></li>{/each}</ul>
      {/if}
      <div class="line end"><button class="btn sm" onclick={() => { chosen = ""; making = { words: "", name: p.name, spot: null, found: null, busy: false, was: $state.snapshot(p) as Place }; }}>Move it</button><button class="btn sm" onclick={() => drop(p)}>Delete</button></div>
    {:else if !loaded}
      <Skeleton lines={5} />
    {:else if range === "all"}
      {#each places.list as p (p.name)}
        <button class="row" onclick={() => pick(p.name)}><strong>{p.name}</strong><span>{[p.home ? "Home" : "", p.events.length ? p.events.join(", ") : ""].filter(Boolean).join(" · ")}</span></button>
      {:else}<p class="soft">Add your home first, then where your lectures are. Life OS then says when to leave.</p>{/each}
      {#if places.list.length}<label class="flip line2"><Switch small on={prefs.leave} label="Say when to leave" onchange={(on) => setPref("leave", on).catch(say)} />Say when to leave, 10 minutes to spare</label>{/if}
    {:else}
      {#each byDay(placed) as d (d.day)}
        {#if range === "week"}<h3>{dayName(d.day)}</h3>{/if}
        {#each d.stops as s (s.id + s.start)}
          <button class="row" onclick={() => pick(s.at)}>
            <strong>{s.title}</strong><time>{s.all_day ? "All day" : hhmm(new Date(s.start))}</time>
            <span>{s.at}</span>
            {#if s.way}<span class="go" class:soon={+new Date(s.way.leave) - +now < 36e5}>{leaveWords(s.way, now)}, {wayWords(s.way)}</span>{/if}
          </button>
        {/each}
      {:else}
        <p class="soft">{!places.list.length ? "Add your home first, then where your lectures are. Life OS then says when to leave." : range === "today" ? "Nothing with a place today." : "Nothing with a place this week."}</p>
      {/each}
      {#if none.length && places.list.length}
        <h3>Where are these?</h3>
        <ul class="ways">{#each none as t (t.toLowerCase())}<li><span class="to">{t}</span><Select class="sm" label="Place of {t}" options={choice} value="Where?" onchange={(v) => give(t, v)} /></li>{/each}</ul>
      {/if}
    {/if}

    {#if !making && !open && loaded}
      {#if shutOut()}<p class="soft">Windows gives no location to apps.</p><button class="btn sm end" onclick={() => toWindows().catch(say)}>Open Windows settings</button>
      {:else if !prefs.position}<button class="btn sm end" onclick={() => mayLook(true).then(() => me && map?.show([me], false, 14), say)}>Show where I am</button>
      {:else if here.now?.late}<p class="soft">Windows did not say where you are.</p>{/if}
    {/if}
  </section>
</div>
{/if}

<style>
  .both { display: grid; grid-template-columns: minmax(0, 1fr) 340px; gap: 18px; height: calc(100dvh - var(--top) - 100px); min-height: 440px; margin-bottom: calc(-1 * var(--bottom)); }
  .acts > :global(.seg) { background: var(--glass-solid); } /* words on the bare wallpaper are hard to read */
  .land { position: relative; padding: 0; overflow: hidden; }
  .tools { position: absolute; right: 14px; top: 14px; display: grid; gap: 8px; }
  .round { width: 38px; min-height: 38px; padding: 0; background: color-mix(in oklab, var(--card) 88%, var(--ink) 12%); }
  :global([data-scheme="light"]) .round { background: var(--card); }
  .side { --edge: 18px; padding: 18px; overflow-y: auto; }
  h2 { margin: 0 0 12px; font-size: 17px; font-weight: 600; overflow-wrap: anywhere; }
  h3 { margin: 18px 0 6px; font-size: 14px; font-weight: 600; color: var(--ink-soft); }
  h3:first-child { margin-top: 0; }
  .soft { margin: 10px 0; color: var(--ink-soft); font-size: 14px; line-height: 1.45; }
  .line { display: flex; gap: 8px; margin-top: 10px; }
  .field { flex: 1; min-width: 0; width: 100%; min-height: 38px; padding: 0 12px; font-size: 14.5px; }
  ul { margin: 0; padding: 0; list-style: none; }

  .row, .found button { display: grid; grid-template-columns: minmax(0, 1fr) auto; gap: 1px 10px; width: calc(100% + 20px); margin: 0 -10px; padding: 9px 10px; border-radius: 12px; text-align: left; font-size: 14px; transition: background-color 120ms var(--ease-out); }
  .row:hover, .found button:hover, .found [aria-pressed="true"] { background: var(--hover); }
  .found { margin-top: 10px; }
  .row strong, .found strong { font-size: 15px; font-weight: 600; overflow-wrap: anywhere; }
  .row time { font-variant-numeric: tabular-nums; }
  .row span, .found span { grid-column: 1 / -1; color: var(--ink-soft); overflow-wrap: anywhere; }
  .row span:empty { display: none; }
  .row .go { font-weight: 600; color: var(--ink); }
  .row .go.soon { color: var(--accent); }

  .ways li, .evs li { display: flex; align-items: center; gap: 8px; min-height: 40px; }
  .to, .evs span { flex: 1; min-width: 0; font-size: 14.5px; overflow-wrap: anywhere; }
  .num { flex: none; width: 58px; min-height: 32px; padding: 0 8px; text-align: center; font-variant-numeric: tabular-nums; }
  .name { font-size: 17px; font-weight: 600; margin: 8px 0 4px; }
  .flip { display: flex; align-items: center; gap: 10px; min-height: 38px; font-size: 14.5px; cursor: pointer; }
  .line2 { margin-top: 10px; }
  .end { margin-top: 16px; }
  .back { display: inline-flex; align-items: center; gap: 4px; min-height: 28px; margin-left: -4px; padding: 0 8px 0 2px; border-radius: 999px; font-size: 14px; color: var(--ink-soft); }
  .back:hover { color: var(--ink); }
  .back svg, .x svg, .tools svg { width: 16px; height: 16px; fill: none; stroke: currentColor; stroke-width: 1.7; stroke-linecap: round; stroke-linejoin: round; }
  .x { display: grid; place-items: center; width: 30px; height: 30px; border-radius: 50%; color: var(--ink-soft); }
  .x:hover { background: var(--hover); color: var(--ink); }

  @container half (max-width: 900px) { .both { grid-template-columns: minmax(0, 1fr) 300px; } }
</style>
