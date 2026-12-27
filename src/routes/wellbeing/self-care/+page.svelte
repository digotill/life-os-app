<!-- Self-care: routines in self-care.md, each day's ticks in that day's file under ## Self-care.
     The menu holds the app's own ideas by time and his own lines from `## Ideas`. -->
<script lang="ts">
  import { phone } from "$lib/phone";
  import { onBack } from "$lib/ui/back";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import { remember } from "$lib/remember";
  import { takeFocus } from "$lib/run";
  import { dayNow } from "$lib/home/day.svelte";
  import { inOrder } from "$lib/home/order";
  import { Sure } from "$lib/sure.svelte";
  import { SvelteSet } from "svelte/reactivity";
  import { fade, fly } from "svelte/transition";
  import { quintOut } from "svelte/easing";
  import Art from "$lib/art/Art.svelte";
  import HeadArt from "$lib/art/HeadArt.svelte";
  import { clock } from "$lib/clock.svelte";
  import { opensOnNew } from "$lib/shell/new.svelte";
  import Fold from "$lib/wellbeing/Fold.svelte";
  import Tick from "$lib/wellbeing/Tick.svelte";
  import { offerBack } from "$lib/undo.svelte";
  import { MENU, flipped, isTicked, onMenu, pickOne, stepKey, type Idea } from "$lib/wellbeing/selfcare-logic";
  import { partOf, routineNow } from "$lib/wellbeing/today-logic";
  import { selfCare, tickStep, addLine, removeLine, renameLine, addRoutine, dropRoutine, putIdeaAway, type Routine, type SelfCare } from "$lib/wellbeing/wellbeing";
  import { closes } from "$lib/shell/first.svelte";
  import { LEAVE } from "$lib/shell/moves";

  const kept = remember("self-care", () => ({ sc, held, all }));
  let sc: SelfCare = $state(kept.sc ?? { routines: [], ideas: [], away: [], ticked: [] });
  const today = dayNow(() => load()); // past midnight the ticks start fresh
  let problem = $state("");
  let loaded = $state(!!kept.sc);
  let editing = $state(""); // the routine being edited: one card at a time, ended by its Done or Esc
  let making = $state(false);
  let routine = $state("");
  let idea = $state("");
  let step = $state<Record<string, string>>({});

  async function load() {
    try { sc = await selfCare(today.now); problem = ""; loaded = true; } catch (e) { problem = String(e); } // after a failed read the page does not say that there is nothing
  }
  load();
  $effect(() => {
    window.addEventListener("focus", load);
    return () => window.removeEventListener("focus", load);
  });

  opensOnNew(() => (making = true)); // "Make a routine" on Today
  const isOn = (r: string, s: string) => isTicked(sc.ticked, r, s);
  // The routine of this hour stands open at the left, the others are one line each.
  let held: string = $state(kept.held ?? "");
  const lead = $derived(routineNow(sc.routines, isOn, clock().getHours(), held));
  $effect(() => { if (lead) held = lead.name; });
  const opened = new SvelteSet<string>();
  const fold = (r: string) => { if (!opened.delete(r)) opened.add(r); if (editing === r) { editing = ""; opened.delete(r); } };
  closes(() => editing || making, () => { editing = ""; making = false; });
  const countText = (r: Routine, n: number) => (!r.steps.length ? "" : n === r.steps.length ? "all done" : n || partOf(r.name) !== "evening" || clock().getHours() >= 17 ? `${n} of ${r.steps.length}` : "this evening");
  const total = $derived(sc.routines.reduce((n, r) => n + r.steps.length, 0));
  const done = $derived(sc.routines.reduce((n, r) => n + r.steps.filter((s) => isOn(r.name, s)).length, 0));

  /** Runs a write, then reads the files again so the page shows what is on disk. */
  const run = inOrder(load, (m) => (problem = m));
  /** Lines written twice by hand must not break the page, so a second one gets its place in its key. */
  const once = (all: string[], i: number) => (all.indexOf(all[i]) === i ? all[i] : `${all[i]}\n${i}`);
  const sure = new Sure();
  const menu = $derived(onMenu(sc.ideas, sc.away ?? []));
  let all: boolean = $state(kept.all ?? false);
  let mins = $state(MENU[0].time);
  const idle = (last = "") => pickOne(menu.filter((g) => g.time === mins), last);
  // svelte-ignore state_referenced_locally
  let picked = $state.raw<Idea | null>(idle());
  const pick = () => (picked = idle(picked?.text));
  const choose = (time: string) => { mins = time; picked = idle(); };
  // The idea on show was put away or deleted: another one comes.
  $effect(() => { if (loaded && !(picked && menu.some((g) => g.ideas.includes(picked!.text)))) { if (!menu.some((g) => g.time === mins && g.ideas.length)) mins = menu.find((g) => g.ideas.length)?.time ?? mins; const next = idle(); if (next || picked) picked = next; } });
  async function putAway(t: string) {
    if (await run(() => putIdeaAway(t, true))) offerBack("Put away", t, () => putIdeaAway(t, false));
  }
  const bringAllBack = () => run(async () => { for (const t of sc.away) await putIdeaAway(t, false); });
  function toggle(r: string, s: string) {
    const on = !isOn(r, s), day = today.now;
    sc.ticked = flipped(sc.ticked, r, s);
    run(() => tickStep(day, stepKey(r, s), on));
  }
  function newRoutine(e: SubmitEvent) {
    e.preventDefault();
    if (!routine.trim()) return;
    const name = routine;
    routine = ""; // empty at once, so a second Enter cannot add it twice
    run(() => addRoutine(name)).then((ok) => { if (ok) { making = false; editing = name.trim(); } else routine = name; }); // a new routine opens ready for its steps
  }
  function newStep(e: SubmitEvent, r: string) {
    e.preventDefault();
    const t = (step[r] ?? "").trim();
    if (!t) return;
    step[r] = "";
    run(() => addLine(r, t)).then((ok) => { if (!ok) step[r] = t; });
  }
  function newIdea(e: SubmitEvent) {
    e.preventDefault();
    const t = idea.trim();
    if (!t) return;
    idea = "";
    run(() => addLine("Ideas", t)).then((ok) => { if (!ok) idea = t; });
  }
  // Android's Back closes the form or the edited routine before it leaves the page. A name still being typed counts.
  $effect(() => (phone.current && making ? onBack(() => (making = false)) : undefined));
  $effect(() => (phone.current && editing ? onBack(() => { (document.activeElement as HTMLElement | null)?.blur(); editing = ""; }) : undefined));
  function rename(section: string, old: string, e: Event) {
    if (editing !== section) return; // Escape took the field away with the words in it, and that is a "change" too
    const v = (e.currentTarget as HTMLInputElement).value.trim();
    const ticked = isOn(section, old), day = today.now; // a new name does not undo what was done today
    if (v && v !== old) run(async () => { await renameLine(section, old, v); if (ticked) await tickStep(day, stepKey(section, v), true); }); else (e.currentTarget as HTMLInputElement).value = old;
  }
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && ((making = false), (editing = ""), (problem = ""))} />

{#snippet cross()}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 5l6 6M11 5l-6 6" /></svg>{/snippet}
{#snippet plus()}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" /></svg>{/snippet}

<header class="page-head">
  <div>
    <h1 class="page-title rise" style="--d: 40ms">Look after yourself</h1>
    {#if total}<p class="page-sub num rise" style="--d: 70ms">{done} of {total} {total === 1 ? "step" : "steps"} done today</p>{/if}
  </div>
  {#if !loaded || sc.routines.length}<button class="btn pri rise" style="--d: 70ms" onclick={() => (making = !making)} aria-expanded={making}>
    {@render plus()}New routine
  </button>{/if}
  {#if !loaded || total}<HeadArt name="empty/self-care" fact={total ? done / total : 0} />{/if}
</header>

{#if making}
  <form class="card make" data-tell="Name the routine; its steps come after." onsubmit={newRoutine}>
    <input bind:value={routine} placeholder="Lunch break" aria-label="New routine" use:takeFocus />
    <button class="btn pri" disabled={!routine.trim()}>Add routine</button>
  </form>
{/if}

{#if problem}<p class="problem" role="alert">{problem}</p>{/if}

{#snippet card(r: Routine, first: boolean)}
  {@const on = first || opened.has(r.name) || editing === r.name}
  {@const n = r.steps.filter((s) => isOn(r.name, s)).length}
  <section class="card rise" data-tell="One routine; tick each step." data-real="This is your real list." style:--d={first ? "90ms" : "120ms"}>
    <div class="top">
      {#if first}<h2>{r.name}</h2><span class="of num">{countText(r, n)}</span>
      {:else}<button class="name" aria-expanded={on} onclick={() => fold(r.name)}><h2>{r.name}</h2><span class="of num">{countText(r, n)}</span><svg class="chev" viewBox="0 0 16 16" aria-hidden="true"><path d="M4 6l4 4 4-4" /></svg></button>{/if}
      <button class="btn sm ed" aria-pressed={editing === r.name} aria-label={editing === r.name ? undefined : `Edit ${r.name}`} onclick={() => (editing = editing === r.name ? "" : r.name)}>{editing === r.name ? "Done" : "Edit"}</button>
      {#if editing === r.name}<button class="x" class:ask={sure.key === r.name} aria-label={sure.key === r.name ? `Confirm: delete the routine ${r.name}` : `Delete the routine ${r.name}`} onclick={() => sure.hit(r.name, () => run(() => dropRoutine(r.name)))} onblur={() => sure.key === r.name && (sure.key = "")}>{#if sure.key === r.name}Delete?{:else}{@render cross()}{/if}</button>{/if}
    </div>
    {#if on}
      <div class="steps">
        {#each r.steps as s, k (once(r.steps, k))}
          {#if editing === r.name}
            {@const ask = `line:${r.name}:${s}`}
            <div class="edit">
              <input class="field" value={s} aria-label="Step: {s}" onchange={(e) => rename(r.name, s, e)} />
              <button class="x on" class:ask={sure.key === ask} aria-label={sure.key === ask ? `Confirm: delete ${s}` : `Delete ${s}`} onclick={() => sure.hit(ask, () => run(() => removeLine(r.name, s)))} onblur={() => sure.key === ask && (sure.key = "")}>{#if sure.key === ask}Delete?{:else}{@render cross()}{/if}</button>
            </div>
          {:else}
            <Tick done={isOn(r.name, s)} label={s} ontoggle={() => toggle(r.name, s)} />
          {/if}
        {:else}
          <p class="none">No steps yet.</p>
        {/each}
        {#if editing === r.name}
          <form class="add" onsubmit={(e) => newStep(e, r.name)}>
            <input class="field" bind:value={step[r.name]} placeholder="Add a step" aria-label="Add a step to {r.name}" use:takeFocus />
            <button class="btn sm" disabled={!step[r.name]?.trim()}>Add</button>
          </form>
        {/if}
      </div>
    {/if}
  </section>
{/snippet}

<div class="two">
  {#if lead}{@render card(lead, true)}
  {:else if loaded}
    <section class="card blank rise" data-tell="Your routines will stand here, each with its steps.">
      <Art name="empty/self-care" width={190} />
      <p>{sc.routines.length ? "Nothing for this hour. Your other routines stand beside it." : "A routine keeps small steps for you, new each day."}</p>
      {#if !sc.routines.length && !making}<button class="btn pri" onclick={() => (making = true)}>{@render plus()}New routine</button>{/if}
    </section>
  {:else}<section class="card" data-tell="Your routine of this hour."><Skeleton id="care.now" lines={5} h={250} /></section>{/if}

  <div class="stack">
    {#each sc.routines as r, i (once(sc.routines.map((x) => x.name), i))}{#if r !== lead}{@render card(r, false)}{/if}{/each}

    <section class="card gold idea rise" data-tell="Ideas for a break; press a time, or Another one." style="--d: 150ms">
      <p class="ask-line">Need a break? I have</p>
      <div class="chips" role="group" aria-label="How much time">
        {#each menu.filter((g) => g.ideas.length) as g (g.time)}<button class="chip" aria-pressed={mins === g.time} onclick={() => choose(g.time)}>{g.time === "Yours" ? "my own ideas" : g.time.toLowerCase()}</button>{/each}
      </div>
      <div class="say" role="status">
        {#key picked}<p class="serif-i" in:fly={{ y: 8, duration: 200, delay: LEAVE, easing: quintOut }} out:fade={{ duration: LEAVE }} onoutrostart={(e) => e.currentTarget.classList.add("gone")}>{picked?.text ?? "You put all of these away."}</p>{/key}
      </div>
      <button class="btn" onclick={pick} disabled={!loaded || (menu.find((g) => g.time === mins)?.ideas.length ?? 0) < 2}>Another one</button>
    </section>
  </div>
</div>

<Fold name="All ideas" hint={`${menu.reduce((n, g) => n + g.ideas.length, 0)} things to do in a break`} bind:open={all}>
  <div class="groups">
    {#each menu as g (g.time)}
      {@const own = g.time === "Yours"}
      <div class="group">
        <h3>{g.time}</h3>
        <ul>
          {#each g.ideas as t, i (once(g.ideas, i))}
            {@const k = `line:Ideas:${t}`}
            <li class:now={picked?.text === t}><span>{t}</span>
              {#if own}
                <button class="x" class:ask={sure.key === k} aria-label={sure.key === k ? `Confirm: delete ${t}` : `Delete ${t}`} onclick={() => sure.hit(k, () => run(() => removeLine("Ideas", t)))} onblur={() => sure.key === k && (sure.key = "")}>{#if sure.key === k}Delete?{:else}{@render cross()}{/if}</button>
              {:else}
                <button class="x" aria-label="Put away {t}" onclick={() => putAway(t)}>{@render cross()}</button>
              {/if}
            </li>
          {:else}
            <li class="none">{own ? "Nothing of yours yet." : "All put away."}</li>
          {/each}
        </ul>
        {#if own}
          <form class="add" onsubmit={newIdea}>
            <input class="field" bind:value={idea} placeholder="Add an idea" aria-label="Add an idea" />
            <button class="btn sm" disabled={!idea.trim()}>Add</button>
          </form>
        {/if}
      </div>
    {/each}
  </div>
  {#if sc.away?.length}
    <button class="back" onclick={bringAllBack}>Bring back the {sc.away.length} you put away</button>
  {/if}
</Fold>

<style>
  .num { font-variant-numeric: tabular-nums; }
  .make { display: flex; gap: 10px; padding: 10px 10px 10px 18px; margin-bottom: 14px; }
  .make input { flex: 1; min-width: 0; padding: 4px 10px; border: 0; background: none; }
  .two { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 14px; align-items: start; margin-bottom: 14px; }
  .stack { display: grid; gap: 14px; }
  section { min-width: 0; padding: 18px 22px 16px; }
  .top { display: flex; align-items: center; gap: 8px; min-height: 32px; }
  h2 { margin: 0; min-width: 0; font-size: 21px; font-weight: 700; letter-spacing: -0.01em; line-height: 1.2; text-align: left; overflow-wrap: anywhere; }
  .top > h2 { flex: 0 1 auto; }
  .of { flex: none; font-size: 14.5px; color: var(--ink-soft); }
  .top > .of { margin-left: 6px; }
  .name { flex: 1; min-width: 0; display: flex; align-items: center; gap: 14px; min-height: 32px; padding: 0; }
  .name:active h2 { transform: scale(0.98); }
  .name h2 { transition: transform 120ms var(--ease-out); transform-origin: left; }
  .chev { flex: none; width: 16px; height: 16px; margin-left: auto; fill: none; stroke: var(--ink-faint); stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; transition: transform 200ms var(--ease-out); }
  .name[aria-expanded="true"] .chev { transform: rotate(180deg); }
  .ed { margin-left: auto; }
  .name + .ed { margin-left: 0; }
  .steps { margin-top: 8px; }
  .blank { display: grid; justify-items: center; text-align: center; padding-block: 26px; }
  .blank .btn { margin-top: 14px; }
  .blank p { max-width: 40ch; margin: 8px 0 0; color: var(--ink-soft); }

  .idea { padding-bottom: 20px; }
  .ask-line { margin: 0; color: var(--ink-soft); }
  .chips { display: flex; flex-wrap: wrap; gap: 8px; margin: 8px 0 16px; }
  .chip { min-height: 36px; padding: 6px 16px; border-radius: 999px; background: var(--glass); font-weight: 600; transition: transform 120ms var(--ease-out), background-color 150ms var(--ease-out), color 150ms var(--ease-out); }
  .chip:active { transform: scale(0.97); }
  .chip[aria-pressed="true"] { background: var(--gold); color: var(--gold-ink); }
  /* As tall as its words, so the button stands under them with one gap. The words that leave take no room any more. */
  .say { position: relative; margin-bottom: 16px; }
  .say :global(.gone) { position: absolute; inset: 0 0 auto; }
  .say p { margin: 0; font-size: 32px; line-height: 1.15; color: var(--gold); text-wrap: balance; overflow-wrap: anywhere; }

  .groups { display: grid; grid-template-columns: repeat(auto-fit, minmax(200px, 1fr)); gap: 18px 24px; margin-top: 4px; }
  .group { min-width: 0; }
  h3 { margin: 0 0 2px; font-size: 14.5px; font-weight: 700; color: var(--ink-soft); }
  .back { margin-top: 10px; padding: 0; font-size: 14px; text-decoration: underline; text-underline-offset: 3px; color: var(--ink-soft); }
  ul { margin: 0; padding: 0; list-style: none; }
  li { display: flex; align-items: center; justify-content: space-between; gap: 8px; min-height: 36px; padding: 4px 0; line-height: 1.3; border-bottom: 1px solid color-mix(in srgb, var(--ink) 8%, transparent); }
  li span { min-width: 0; overflow-wrap: anywhere; }
  /* The crosses show when the line has the pointer or the keys: 28 at once are noise. */
  @media (hover: hover) and (pointer: fine) { li .x { opacity: 0; } li:hover .x, li .x:focus-visible, li .x.ask { opacity: 1; } }
  li.now span { font-weight: 700; color: var(--accent); }
  li:last-child { border-bottom: 0; }
  .none { margin: 6px 0; font-size: 14px; color: var(--ink-faint); }
  .edit, .add { display: flex; align-items: center; gap: 8px; margin: 4px 0; }
  .edit input, .add input { flex: 1; }
  .x {
    flex: none; width: 28px; height: 28px; border-radius: 50%; display: grid; place-items: center;
    color: var(--ink-faint); transition: background-color 150ms var(--ease-out);
  }
  .x svg { width: 12px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  .x.ask { width: auto; padding: 0 8px; border-radius: 14px; font-size: 12px; font-weight: 600; color: var(--accent); }
  @media (hover: hover) and (pointer: fine) { .x:hover { background: var(--hover); color: var(--accent); } .chip:not([aria-pressed="true"]):hover { background: var(--card); } }
  .problem { margin: 0 0 12px; color: var(--accent); font-size: 14px; }

  @media (max-width: 720px) {
    .two { grid-template-columns: minmax(0, 1fr); gap: 10px; margin-bottom: 6px; }
    .stack { gap: 10px; }
    section { padding: 14px 16px; }
    h2 { font-size: 18px; }
    .name { flex-wrap: wrap; row-gap: 0; }
    .name h2 { flex: 1; }
    .name .of { order: 1; flex: 1 0 100%; text-align: left; }
    input { min-height: 44px; font-size: 16px; }
    .make .btn, .add .btn, .ed, .name, .chip { min-height: 44px; }
    .x { width: 44px; height: 44px; }
    .say p { font-size: 27px; }
    li, .back { min-height: 44px; }
  }
</style>
