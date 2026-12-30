<!-- What comes back by itself, in sections: me, my room, my partner, and the user's own. The sections are the headings of cleaning.md, a thing is
     a line under one with how often it comes. Its ring fills while time goes by, and a little dust settles on the card of a section with
     something to do. A press on a thing changes it, a press on a heading gives it another name. The page never says that something is late. -->
<script lang="ts">
  import { SvelteMap } from "svelte/reactivity";
  import { dayNow } from "$lib/home/day.svelte";
  import { addJob, cleaning, doneJob, editJob, removeJob, renameRoom, undoneJob, type Job } from "$lib/home/home";
  import { byDue, isDue, signOf } from "$lib/home/home-logic";
  import { phone } from "$lib/phone";
  import { remember } from "$lib/remember";
  import { attempt, oneClick, takeFocus } from "$lib/run";
  import { closes } from "$lib/shell/first.svelte";
  import { onBack } from "$lib/ui/back";
  import { dateField } from "$lib/ui/DatePop.svelte";
  import Combo from "$lib/ui/Combo.svelte";
  import Problem from "$lib/ui/Problem.svelte";
  import Select from "$lib/ui/Select.svelte";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import DateIdeas from "./DateIdeas.svelte";
  import { everyText, isDate, newSections, offersFor } from "./today-logic";

  const kept = remember("cleaning", () => ({ jobs }));
  let jobs: Job[] = $state(kept.jobs ?? []);
  let problem = $state("");
  let loaded = $state(!!kept.jobs); // no empty line flashes before the first read
  const day = dayNow(() => stays.clear()), today = $derived(day.now); // the window can stay open past midnight

  async function load() {
    try { jobs = await cleaning(); problem = ""; loaded = true; } catch (e) { problem = String(e); } // after a failed read the page does not say that there is nothing
  }
  load();
  $effect(() => {
    window.addEventListener("focus", load);
    return () => window.removeEventListener("focus", load);
  });

  // ---- The sections ----
  // What was ticked stays in its place until the page is left: nothing slides under the mouse. Holds the thing as it was before.
  const stays = new SvelteMap<string, { last: string | null; raw: string }>();
  const id = (j: Job) => `${j.room}|${j.name}`;
  const was = (j: Job) => ({ ...j, last: (stays.get(id(j)) ?? j).last });
  let fresh = $state(""); // a new section, not written before it has its first thing
  const sections = $derived.by(() => {
    const names = [...new Set(jobs.map((j) => j.room))];
    if (fresh && !names.some((n) => n.toLowerCase() === fresh.toLowerCase())) names.push(fresh);
    return names.map((name) => {
      const own = jobs.filter((j) => j.room === name), due = (j: Job) => isDue(was(j), today);
      return { name, due: own.filter((j) => isDue(j, today)).length, jobs: [...own.filter(due).sort((a, b) => byDue(was(a), was(b))), ...own.filter((j) => !due(j)).sort((a, b) => byDue(was(a), was(b)))] };
    });
  });
  let picking = $state(false); // the parts that are not there yet stay behind a press
  const offers = $derived(newSections([...jobs.map((j) => j.room), fresh].filter(Boolean)));

  const run = (f: () => Promise<unknown>) => attempt(f, load, (m) => (problem = m));
  // One write at a time: a tick also saves a name that was being typed, and must not act on the old line.
  let queue: Promise<unknown> = Promise.resolve();
  /** True when it is in the file. `same`: the thing is still on its line afterwards. */
  function write(j: Job, f: () => Promise<unknown>, same = true): Promise<boolean> {
    const mine = queue.then(async () => {
      const ok = await run(f);
      if (ok && same) Object.assign(j, jobs.find((x) => x.line === j.line)); // what still waits for j acts on the new line
      return ok;
    });
    queue = mine;
    return mine;
  }
  function tick(j: Job, quiet = false) {
    const before = stays.get(id(j));
    if (j.last === today) { // a wrong press: the line is again as it was
      if (!before) return;
      j.last = before.last;
      write(j, () => undoneJob(j, before.raw));
      return;
    }
    if (!before) stays.set(id(j), { last: j.last, raw: j.raw });
    j.last = today; // shows at once; the reload brings the file's truth
    write(j, () => doneJob(j, today, quiet));
  }

  // ---- Change and add ----
  type Form = { name: string; n: number; unit: string; room: string; /** the day it was last done */ last: string };
  let open = $state(""); // "line 4", "add Me" or "name Me": one thing is open at a time
  let form = $state<Form>({ name: "", n: 1, unit: "weeks", room: "", last: "" });
  let odd = $state(false); // sent with a number that does not fit
  const fits = (n: number | null) => !!n && n >= 1 && n <= 365;
  const shut = () => { open = ""; odd = false; problem = fresh = ""; };
  function edit(j: Job) {
    if (open === `line ${j.line}`) return shut();
    shut();
    form = { name: j.name, n: j.every, unit: j.unit, room: j.room, last: j.last ?? "" };
    open = `line ${j.line}`;
  }
  function addTo(section: string) {
    odd = false;
    form = { name: "", n: 1, unit: "weeks", room: section, last: "" };
    open = `add ${section}`;
  }
  /** False when the number does not fit: the reason stands beside the field, and the cursor in it. */
  function check(e: SubmitEvent) {
    odd = !fits(form.n);
    if (odd) (e.currentTarget as HTMLFormElement).querySelector<HTMLInputElement>("input[type=number]")?.select();
    return !odd;
  }
  function save(e: SubmitEvent, j: Job) {
    e.preventDefault();
    if (!form.name.trim() || !check(e)) return;
    if (form.last > today) return void (e.currentTarget as HTMLFormElement).querySelector<HTMLInputElement>("[data-date]")?.focus(); // the reason stands under it
    const f = { ...form }, at = open, room = f.room.trim() || j.room, name = f.name.replace(/\s+/g, " ").trim(), last = f.last || null, n = Math.floor(f.n);
    open = "";
    if (name === j.name && n === j.every && f.unit === j.unit && room === j.room && last === j.last) return;
    stays.delete(id(j)); // taking a tick of today back must not bring the old line back over this one
    write(j, () => editJob(j, room, name, n, f.unit, last), room.toLowerCase() === j.room.toLowerCase()).then((ok) => { if (!ok && !open) { form = f; open = at; } });
  }
  async function add(e: SubmitEvent) {
    e.preventDefault();
    if (!form.name.trim() || !check(e)) return;
    const f = { ...form };
    form.name = ""; // empty at once, so a second Enter cannot add it twice
    if (!(await run(() => addJob(f.room, f.name, Math.floor(f.n), f.unit)))) form.name ||= f.name;
    else if (form.room === f.room) form = { ...form, n: 1, unit: "weeks" }; // the form stays, for the next one
  }
  function rename(e: Event & { currentTarget: HTMLInputElement }, old: string) {
    if (open !== `name ${old}`) return; // Escape took the field away with the words in it
    const name = e.currentTarget.value.replace(/\s+/g, " ").trim();
    open = "";
    if (!name || name === old) return;
    if (old === fresh) { fresh = name; addTo(name); } else run(() => renameRoom(old, name));
  }
  function start(name: string) { shut(); picking = false; fresh = name; if (name === OWN) open = `name ${OWN}`; else addTo(name); }
  const OWN = "New section";

  closes(() => open || picking, () => { shut(); picking = false; });
  $effect(() => (phone.current && open ? onBack(shut) : undefined));
  function key(e: KeyboardEvent) { if (e.key === "Escape" && (open || picking) && !e.defaultPrevented) { e.preventDefault(); shut(); picking = false; } }
  // Where the dust lies on the top of a card: always the same places, so nothing jumps when a page comes back.
  const SPECKS = Array.from({ length: 22 }, (_, i) => ({ x: (i * 37 + 11) % 97, y: (i * 53 + 7) % 90, s: 1.5 + ((i * 7) % 5) * 0.6 }));
</script>

<svelte:window onkeydown={key} />

{#snippet plus()}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" /></svg>{/snippet}
{#snippet often()}
  <label>Every <input class="field" type="number" min="1" max="365" bind:value={form.n} aria-label="Number" /></label>
  <Select bind:value={form.unit} label="Days, weeks or months" options={["days", "weeks", "months"]} />
{/snippet}

<div class="sections">
  <Problem text={problem} />
  {#if !loaded}{#if !problem}{#each [4, 3, 3, 2] as n, i (i)}<section class="card"><Skeleton id="care.{i}" lines={n} h={210} /></section>{/each}{/if}
  {:else}
    {#each sections as s, i (s.name)}
      <section class="card rise" style="--d: {90 + Math.min(i, 5) * 30}ms" aria-label={s.name} data-section={s.name}>
        <div class="dust" aria-hidden="true" style:opacity={s.jobs.length ? s.due / s.jobs.length : 0}>{#each SPECKS as p}<i style="left: {p.x}%; top: {p.y}%; width: {p.s}px; height: {p.s}px"></i>{/each}</div>
        <header>
          {#if open === `name ${s.name}`}
            <input class="field title" value={s.name === OWN ? "" : s.name} placeholder="Car, plants, family" aria-label="Name of the section" use:takeFocus onkeydown={(e) => { if (e.key === "Enter") e.currentTarget.blur(); }} onblur={(e) => rename(e, s.name)} />
          {:else}
            <h2><button aria-label="Rename {s.name}" onclick={() => { shut(); fresh = s.jobs.length ? "" : s.name; open = `name ${s.name}`; }}>{s.name}</button></h2>
          {/if}
          <span class="sum" class:some={s.due}>{!s.jobs.length ? "" : s.due ? `${s.due} to do` : "All fresh"}</span>
        </header>
        <ul>
          {#each s.jobs as j (`${j.line} ${j.name}`)}
            {@const sign = signOf(j, today)}
            <li class:done={j.last === today} data-state={sign.state}>
              <div class="line">
                <button class="tick" role="checkbox" aria-checked={j.last === today} aria-label="Done: {j.name}" onclick={() => tick(j)}>
                  <svg class="ring" viewBox="0 0 32 32" aria-hidden="true"><circle cx="16" cy="16" r="13.5" /><circle class="part" cx="16" cy="16" r="13.5" pathLength="100" stroke-dasharray="{sign.part * 100} 100" /></svg>
                  <svg class="ok" viewBox="0 0 16 16" aria-hidden="true"><path d="M4 8.5l2.6 2.5L12 5.5" /></svg>
                </button>
                <button class="what" aria-expanded={open === `line ${j.line}`} onclick={() => edit(j)}><b>{j.name}</b><small>{everyText(j)}<span class="says">{j.last === today ? "done today" : sign.says}</span></small></button>
              </div>
              {#if open === `line ${j.line}`}
                <form class="form" novalidate onsubmit={(e) => save(e, j)}>
                  <input class="field wide" bind:value={form.name} aria-label="Name of {j.name}" use:takeFocus />
                  {@render often()}
                  <input class="field in" bind:value={form.room} data-combo="care-sections" autocomplete="off" aria-label="Section" />
                  <label class="last">Last done <input class="field" data-date use:dateField={[form.last, (v) => (form.last = v)]} placeholder="Not yet" aria-label="Last done: {j.name}" /></label>
                  {#if form.last > today}<p class="odd" role="alert">Choose today or a day before it.</p>{/if}
                  {#if odd && !fits(form.n)}<p class="odd" role="alert">Write a number from 1 to 365.</p>{/if}
                  <div class="acts">
                    <button class="btn sm pri" disabled={!form.name.trim()}>Save</button>
                    <button type="button" class="btn sm" onclick={shut}>Cancel</button>
                    <button type="button" class="btn sm del" aria-label="Delete {j.name}" onclick={oneClick(() => { open = ""; write(j, () => removeJob(j), false); })}>Delete</button>
                  </div>
                </form>
              {:else if isDate(j.room, j.name) && isDue(j, today)}<DateIdeas planned={() => j.last !== today && tick(j, true)} back={() => { const now = jobs.find((x) => id(x) === id(j)); if (now?.last === today) tick(now); }} />{/if}
            </li>
          {/each}
        </ul>
        {#if open === `add ${s.name}`}
          {@const more = offersFor(s.name, s.jobs.map((j) => j.name))}
          {#if more.length}<div class="offers">{#each more as o (o.name)}<button class="chip" onclick={() => run(() => addJob(s.name, o.name, o.every, o.unit))}>{o.name}<small>{everyText(o)}</small></button>{/each}</div>{/if}
          <form class="form new" novalidate onsubmit={add}>
            <input class="field wide" bind:value={form.name} placeholder={more.length ? "Or something of your own" : "What comes back here?"} aria-label="New in {s.name}" use:takeFocus />
            {@render often()}
            {#if odd && !fits(form.n)}<p class="odd" role="alert">Write a number from 1 to 365.</p>{/if}
            <div class="acts"><button class="btn sm pri" disabled={!form.name.trim()}>Add</button><button type="button" class="btn sm" onclick={shut}>Done</button></div>
          </form>
        {:else if s.name !== OWN}<button class="add" aria-label="Add to {s.name}" onclick={() => { shut(); if (!s.jobs.length) fresh = s.name; addTo(s.name); }}>{@render plus()}Add</button>{/if}
      </section>
    {/each}
    <div class="more rise" class:card={!jobs.length && !fresh} style="--d: 260ms">
      {#if !jobs.length && !fresh}<p>Write a thing down once, such as "Dentist" every 6 months. It comes back by itself when it is time.</p>{/if}
      {#if picking || (!jobs.length && !fresh)}
        {#each offers as name (name)}<button class="btn" onclick={() => start(name)}>{@render plus()}{name}</button>{/each}
        <button class="btn" onclick={() => start(OWN)}>{@render plus()}My own</button>
      {:else if fresh !== OWN}<button class="btn" aria-expanded="false" onclick={() => (picking = true)}>{@render plus()}Section</button>{/if}
    </div>
  {/if}
</div>
<Combo id="care-sections" options={sections.map((s) => s.name).filter((n) => n !== OWN)} />

<style>
  .sections { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(100%, 330px), 1fr)); align-items: start; gap: 14px; min-width: 0; }
  .card { position: relative; min-width: 0; padding: 16px 20px 12px; }
  header { position: relative; display: flex; align-items: center; justify-content: space-between; gap: 12px; min-height: 36px; margin-bottom: 4px; }
  h2 { min-width: 0; margin: 0 0 0 -8px; font-size: 20px; font-weight: 700; letter-spacing: -0.01em; }
  h2 button { padding: 3px 8px; border-radius: 10px; text-align: left; overflow-wrap: anywhere; }
  .title { flex: 1; min-width: 0; margin-left: -8px; font-size: 18px; font-weight: 700; }
  .sum { flex: none; font-size: 14px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .some { font-weight: 700; color: var(--accent); }
  /* Dust lies on the head of a card, and goes with the ticks. */
  .dust { position: absolute; inset: 6px 14px auto; height: 48px; pointer-events: none; transition: opacity 700ms var(--ease-out); }
  .dust i { position: absolute; border-radius: 50%; background: var(--ink-soft); opacity: 0.42; }
  ul { margin: 0; padding: 0; list-style: none; }
  li { border-bottom: 1px solid var(--card-line); }
  .line { display: flex; align-items: center; gap: 4px; }
  .tick { position: relative; flex: none; display: grid; place-items: center; width: 40px; height: 44px; margin-left: -6px; color: transparent; }
  .tick svg { grid-area: 1 / 1; fill: none; stroke-linecap: round; stroke-linejoin: round; }
  .ring { width: 28px; height: 28px; transform: rotate(-90deg); border-radius: 50%; transition: background-color 150ms var(--ease-out); }
  .ring circle { stroke: var(--card-line); stroke-width: 2.6; }
  .ring .part { stroke: var(--ink-faint); stroke-linecap: butt; }
  [data-state="soon"] .part { stroke: var(--gold); }
  :is([data-state="due"], [data-state="new"]) .part { stroke: var(--accent); }
  [data-state="new"] .part { stroke-dasharray: 5 5; }
  .ok { position: relative; width: 17px; stroke: currentColor; stroke-width: 2.2; transform: scale(0.6); opacity: 0; transition: transform 200ms var(--ease-out), opacity 150ms var(--ease-out); }
  .tick:active .ring { transform: rotate(-90deg) scale(0.9); }
  .done .ring { background: var(--accent); }
  .done .ring circle { stroke: transparent; }
  .done .ok { transform: none; opacity: 1; color: var(--accent-ink); }
  .what { flex: 1; min-width: 0; min-height: 48px; padding: 5px 8px; border-radius: 10px; text-align: left; }
  .what b { display: block; font-size: 16px; font-weight: 600; line-height: 1.3; overflow-wrap: anywhere; }
  .what small { display: flex; flex-wrap: wrap; justify-content: space-between; gap: 0 10px; font-size: 14px; line-height: 1.35; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  [data-state="due"]:not(.done) .says { color: var(--accent); font-weight: 600; }
  .form { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; padding: 4px 0 12px; font-size: 14.5px; color: var(--ink-soft); }
  .form .field { min-height: 36px; padding: 5px 12px; font-size: 15px; }
  .form .wide { flex: 1 1 100%; min-width: 0; }
  .form .in { flex: 1 1 110px; min-width: 0; }
  .last { flex: 1 1 100%; }
  .last input { flex: 1; min-width: 0; }
  .form label { display: flex; align-items: center; gap: 8px; }
  .form input[type="number"] { width: 66px; font-variant-numeric: tabular-nums; }
  .acts { flex: 1 1 100%; display: flex; flex-wrap: wrap; gap: 6px; }
  .del { margin-left: auto; }
  .new { padding-top: 8px; }
  .offers { display: flex; flex-wrap: wrap; gap: 6px; padding-top: 12px; }
  .chip { display: inline-flex; flex-wrap: wrap; align-items: baseline; gap: 0 7px; min-height: 34px; max-width: 100%; padding: 6px 13px; border: 1px solid var(--card-line); border-radius: 999px; background: var(--glass); font-size: 14.5px; font-weight: 600; text-align: left; transition: transform 160ms var(--ease-out); }
  .chip:active { transform: scale(0.97); }
  .chip small { font-size: 13px; font-weight: 400; color: var(--ink-soft); }
  .add { display: inline-flex; align-items: center; gap: 7px; min-height: 40px; margin: 4px 0 0 -8px; padding: 4px 10px; border-radius: 10px; font-size: 14.5px; font-weight: 600; color: var(--ink-soft); }
  svg { flex: none; }
  .add svg, .btn svg { width: 14px; height: 14px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  .more { grid-column: 1 / -1; display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .more.card { padding-block: 18px 20px; }
  .more p { flex: 1 1 100%; margin: 0; font-size: 16px; }
  .sections > :global(.problem) { grid-column: 1 / -1; margin: 0; }
  .odd { flex: 1 1 100%; margin: 0; color: var(--accent); }
  @media (hover: hover) and (pointer: fine) { :is(.what, h2 button, .add, .chip):hover { background: var(--hover); } .add:hover { color: var(--ink); } }
  @media (max-width: 720px) {
    .sections { gap: 10px; }
    .card { padding: 12px 16px 10px; }
    h2 button, .add, .chip, .form .field, .form .btn, .more .btn, .title { min-height: 44px; }
    .form .field { font-size: 16px; }
    .tick { width: 44px; }
  }
</style>
