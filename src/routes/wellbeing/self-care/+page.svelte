<!-- Self-care: the routine of this hour at the left, and at the right all that comes back by itself, in sections (Sections.svelte). Routines are
     in self-care.md, each day's ticks in that day's file under ## Self-care. The ideas for a break stand behind a press. -->
<script lang="ts">
  import { phone } from "$lib/phone";
  import { onBack } from "$lib/ui/back";
  import Problem from "$lib/ui/Problem.svelte";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import { remember } from "$lib/remember";
  import { takeFocus } from "$lib/run";
  import { dayNow } from "$lib/home/day.svelte";
  import { inOrder } from "$lib/home/order";
  import { Sure } from "$lib/sure.svelte";
  import HeadArt from "$lib/art/HeadArt.svelte";
  import { clock } from "$lib/clock.svelte";
  import { opensOnNew } from "$lib/shell/new.svelte";
  import Sheet from "$lib/mind/Sheet.svelte";
  import Ideas from "$lib/wellbeing/Ideas.svelte";
  import Sections from "$lib/wellbeing/Sections.svelte";
  import Steps from "$lib/wellbeing/Steps.svelte";
  import Tick from "$lib/wellbeing/Tick.svelte";
  import { flipped, isTicked, stepKey } from "$lib/wellbeing/selfcare-logic";
  import { partOf, routineNow } from "$lib/wellbeing/today-logic";
  import { selfCare, tickStep, addLine, removeLine, renameLine, moveStep, addRoutine, dropRoutine, type Routine, type SelfCare } from "$lib/wellbeing/wellbeing";
  import { closes } from "$lib/shell/first.svelte";

  const kept = remember("self-care", () => ({ sc, held }));
  let sc: SelfCare = $state(kept.sc ?? { routines: [], ideas: [], away: [], ticked: [] });
  const today = dayNow(() => { held = ""; load(); }); // past midnight the ticks start fresh
  let problem = $state("");
  let loaded = $state(!!kept.sc);
  let editing = $state(""); // the routine being edited, ended by its Done or Esc
  let blank = $state(""); // that routine when it had no step yet: the cursor goes to its line, and stays there after the first one
  let making = $state(false), ideas = $state(false); // the windows
  let routine = $state("");
  let step = $state("");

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
  // The routine of this hour stands open, until another one is pressed at the top.
  let held: string = $state(kept.held ?? "");
  const lead = $derived(sc.routines.find((r) => r.name === held) ?? routineNow(sc.routines, isOn, clock().getHours()) ?? sc.routines[0] ?? null);
  $effect(() => { if (lead) held = lead.name; });
  const names = $derived([...new Set(sc.routines.map((r) => r.name))]);
  const HOUR: Record<string, string> = { morning: "This morning", evening: "This evening", "": "Any time" };
  closes(() => editing || making || ideas, () => { editing = ""; making = ideas = false; });
  const total = $derived(sc.routines.reduce((n, r) => n + r.steps.length, 0));
  const done = $derived(sc.routines.reduce((n, r) => n + r.steps.filter((s) => isOn(r.name, s)).length, 0));

  /** Runs a write, then reads the files again so the page shows what is on disk. */
  const run = inOrder(load, (m) => (problem = m));
  /** Lines written twice by hand must not break the page, so a second one gets its place in its key. */
  const once = (all: string[], i: number) => (all.indexOf(all[i]) === i ? all[i] : `${all[i]}\n${i}`);
  const sure = new Sure();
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
    run(() => addRoutine(name)).then((ok) => { if (ok) { making = false; held = editing = blank = name.trim(); } else routine = name; }); // a new routine opens ready for its steps
  }
  function newStep(e: SubmitEvent, r: string) {
    e.preventDefault();
    const t = step.trim();
    if (!t) return;
    step = "";
    run(() => addLine(r, t)).then((ok) => { if (!ok) step ||= t; });
  }
  // Android's Back ends the editing before it leaves the page. A name still being typed counts.
  $effect(() => (phone.current && editing ? onBack(() => { (document.activeElement as HTMLElement | null)?.blur(); editing = ""; }) : undefined));
  /** The step of a new, empty routine is written at once. */
  const first = (node: HTMLElement) => { if (editing && blank === editing) takeFocus(node); };
  /** Shows at once, as the file has it a moment later. */
  function move(r: Routine, from: number, to: number) {
    const [s] = r.steps.splice(from, 1), before = r.steps[to] ?? null;
    r.steps.splice(to, 0, s);
    run(() => moveStep(r.name, s, before));
  }
  function rename(section: string, old: string, e: Event) {
    if (editing !== section) return; // Escape took the field away with the words in it, and that is a "change" too
    const v = (e.currentTarget as HTMLInputElement).value.trim();
    const ticked = isOn(section, old), day = today.now; // a new name does not undo what was done today
    if (!v || v === old) return void ((e.currentTarget as HTMLInputElement).value = old);
    const steps = sc.routines.find((r) => r.name === section)?.steps, i = steps?.indexOf(old) ?? -1;
    if (steps && i >= 0 && !steps.includes(v)) { steps[i] = v; if (ticked) sc.ticked = flipped(sc.ticked, section, v); } // at once, so a drag right after it knows the step
    run(async () => { await renameLine(section, old, v); if (ticked) await tickStep(day, stepKey(section, v), true); });
  }
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && ((editing = ""), (problem = ""))} />

{#snippet plus()}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" /></svg>{/snippet}

<header class="page-head">
  <div><h1 class="page-title rise" style="--d: 40ms">Self-care</h1></div>
  {#if !loaded || total}<HeadArt name="empty/self-care" fact={total ? done / total : 0} />{/if}
</header>

<Problem text={making || ideas ? "" : problem} />

<div class="two">
  {#if lead}
    {@const r = lead}
    <section class="card now fill rise" style="--d: 90ms">
      {#if names.length > 1}<div class="which" role="radiogroup" aria-label="Routine">{#each names as n (n)}<button role="radio" aria-checked={n === r.name} onclick={() => { held = n; editing = ""; step = ""; }}>{n}</button>{/each}</div>{/if}
      <div class="top">
        <p class="label">{HOUR[partOf(r.name)]}<span>{r.steps.filter((s) => isOn(r.name, s)).length} of {r.steps.length}</span></p>
        <button class="btn ed" aria-pressed={editing === r.name} aria-label={editing === r.name ? undefined : `Edit ${r.name}`} onclick={() => { editing = editing === r.name ? "" : r.name; blank = r.steps.length ? "" : editing; }}>{editing === r.name ? "Done" : "Edit"}</button>
      </div>
      <h2 class="serif-i" class:sr={names.length > 1}>{r.name}</h2>
      <div class="steps">
        {#if editing === r.name}<Steps steps={r.steps} onrename={(s, e) => rename(r.name, s, e)} onremove={(s) => run(() => removeLine(r.name, s))} onmove={(from, to) => move(r, from, to)} />
        {:else}{#each r.steps as s, k (r.name + once(r.steps, k))}<div class="step"><Tick done={isOn(r.name, s)} label={s} ontoggle={() => toggle(r.name, s)} /></div>{/each}{/if}
      </div>
      {#key editing === r.name && blank === r.name}<form class="add" onsubmit={(e) => newStep(e, r.name)}>
        {@render plus()}
        <input bind:value={step} placeholder="Add a step" aria-label="Add a step to {r.name}" use:first />
        {#if step.trim()}<button class="btn">Add</button>{/if}
      </form>{/key}
      <div class="foot">
        <button class="btn" aria-haspopup="dialog" onclick={() => (making = true)}>{@render plus()}Routine</button>
        <button class="btn" aria-haspopup="dialog" onclick={() => (ideas = true)}>A break?</button>
      </div>
      {#if editing === r.name}<button class="btn drop" class:ask={sure.key === r.name} onclick={() => sure.hit(r.name, () => run(() => dropRoutine(r.name)))} onblur={() => sure.key === r.name && (sure.key = "")}>{sure.key === r.name ? "Delete the whole routine?" : "Delete this routine"}</button>{/if}
    </section>
  {:else if loaded}
    <section class="card now fill rise">
      <h2 class="serif-i">Small steps, new each day</h2>
      <p>A routine keeps small steps for you, for the morning or the evening.</p>
      <div class="foot"><button class="btn start" onclick={() => (making = true)}>{@render plus()}New routine</button><button class="btn" aria-haspopup="dialog" onclick={() => (ideas = true)}>A break?</button></div>
    </section>
  {:else}<section class="card now fill"><Skeleton id="care.now" lines={5} h={420} /></section>{/if}

  <Sections />
</div>

{#if making}
  <Sheet label="New routine" onclose={() => (making = false)}>
    {#snippet head()}<h2 class="sheet-t">New routine</h2>{/snippet}
    {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
    <form class="make" id="new-routine" onsubmit={newRoutine}><input class="field" data-first bind:value={routine} placeholder="Lunch break" aria-label="New routine" /></form>
    {#snippet foot()}<button class="btn pri" form="new-routine" disabled={!routine.trim()}>Add routine</button>{/snippet}
  </Sheet>
{/if}
{#if ideas}<Ideas {sc} {problem} {run} onclose={() => (ideas = false)} />{/if}

<style>
  .two { display: grid; grid-template-columns: minmax(300px, 30%) minmax(0, 1fr); align-items: start; gap: 14px; }
  .now { --on: var(--accent-ink); --off: var(--accent); min-width: 0; padding: 18px 22px 16px; }
  .which { display: flex; flex-wrap: wrap; gap: 2px 4px; margin: 0 0 6px -12px; }
  .which button { min-height: 38px; padding: 5px 13px; border-radius: 999px; font-size: 15.5px; font-weight: 600; text-align: left; overflow-wrap: anywhere; }
  .which [aria-checked="true"] { background: var(--on); color: var(--off); }
  .sr { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  .top { display: flex; align-items: center; justify-content: space-between; gap: 12px; min-height: 36px; }
  .label { display: flex; flex-wrap: wrap; gap: 0 12px; margin: 0; font-size: 15px; font-weight: 700; color: var(--fill-label); }
  .label span { font-weight: 400; color: var(--on); font-variant-numeric: tabular-nums; }
  .now h2 { margin: 0 0 8px; font-size: 32px; font-weight: 400; line-height: 1.12; letter-spacing: -0.01em; overflow-wrap: anywhere; }
  .now p:not(.label) { margin: 0 0 16px; font-size: 16px; }
  .step { display: flex; align-items: center; gap: 8px; min-height: 46px; font-size: 16.5px; border-bottom: 1px solid color-mix(in srgb, var(--on) 22%, transparent); }
  .steps :global(.row) { --accent: var(--on); --accent-ink: var(--off); --ink-faint: color-mix(in srgb, var(--on) 78%, transparent); min-height: 46px; }
  .field { color: var(--ink); }
  .add { display: flex; align-items: center; gap: 14px; min-height: 48px; padding-left: 5px; }
  .add svg, .btn svg { flex: none; width: 14px; height: 14px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  .add input { flex: 1; min-width: 0; min-height: 44px; padding: 0; border: 0; background: none; font-size: 16px; color: inherit; }
  .add input::placeholder { color: inherit; opacity: 0.85; }
  .foot { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 8px; }
  .now .btn { background: color-mix(in srgb, var(--on) 14%, transparent); border-color: transparent; color: var(--on); box-shadow: none; backdrop-filter: none; }
  .now :is(.start, .drop.ask) { background: var(--on); color: var(--off); }
  .drop { margin-top: 8px; }
  .sheet-t { flex: 1; margin: 0; font-size: 24px; line-height: 40px; }
  .make { padding: 10px 2px 4px; }
  .make .field { width: 100%; font-size: 18px; }
  .problem { margin: 0 0 12px; color: var(--accent); }
  @media (hover: hover) and (pointer: fine) { .which button:not([aria-checked="true"]):hover { background: color-mix(in srgb, var(--on) 14%, transparent); } }
  @media (max-width: 920px) { .two { grid-template-columns: minmax(0, 1fr); } }
  @container half (max-width: 900px) { .two { grid-template-columns: minmax(0, 1fr); } }
  @media (max-width: 720px) {
    .two { gap: 10px; }
    .now { padding: 14px 16px; }
    .foot .btn { flex: 1; }
    .now .btn, .which button, .drop, .field { min-height: 44px; }
  }
</style>
