<!-- Edit routines.md: rename routines, add or remove exercises and their sets x reps. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { fly } from "svelte/transition";
  import { quintOut } from "svelte/easing";
  import { parseClock, toHHMM } from "$lib/calendar-time";
  import { DAY_NAMES, parseWhen } from "$lib/calendar/gymdays";
  import { whenText } from "./days";
  import type { Routine } from "./gym";
  import { hold } from "$lib/mind/autosave";

  let { routines, saving, onsave, oncancel }: {
    routines: Routine[]; saving: boolean; onsave: (r: Routine[]) => Promise<boolean>; oncancel: () => void;
  } = $props();

  let list = $state(untrack(() => $state.snapshot(routines))); // a copy: Cancel leaves the saved routines as they were
  // The days and the time stand in the `When:` line of the plan, which the calendar reads. What is written there by hand and is
  // neither a day nor a time stays until a day or a time is chosen here.
  const NAMES = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
  const whenOf = (r: Routine) => parseWhen(r.when ?? "") ?? { days: [], at: null };
  const odd = (r: Routine) => !!r.when?.trim() && !parseWhen(r.when);
  function turn(r: Routine, d: number) {
    const w = whenOf(r);
    r.when = whenText(w.days.includes(d) ? w.days.filter((x) => x !== d) : [...w.days, d], w.at);
  }
  /** "18", "6pm" and "18:30" are times. What is none keeps the old one. */
  function setTime(r: Routine, el: HTMLInputElement) {
    const w = whenOf(r), at = el.value.trim() ? parseClock(el.value) ?? w.at : null;
    if (at !== w.at) r.when = whenText(w.days, at);
    el.value = at === null ? "" : toHHMM(at);
  }

  // A click on the open tab, or Escape, saves what was changed, then goes back.
  const changed = $derived(JSON.stringify(list) !== JSON.stringify(routines));
  $effect(() => { if (changed) return hold(async () => onsave(list)); });
</script>

<div class="head rise">
  <div>
    <h1>Routines</h1>
    <p class="sub">Press the days for your calendar. Write each set, like <code>40kg x 10, bw x 12</code>, or only <code>3x8</code>.</p>
  </div>
  <div class="actions">
    <button class="ghost" onclick={oncancel}>Cancel</button>
    <button class="primary" disabled={saving} onclick={() => onsave(list)}>{saving ? "Saving…" : "Save routines"}</button>
  </div>
</div>

<div class="grid">
  {#each list as r, ri}
    <section class="card r rise" data-tell="One routine with its lifts, in your order." style:--d="{40 + ri * 40}ms" in:fly={{ y: 8, duration: 220, easing: quintOut }}>
      <header>
        <input class="title" bind:value={r.name} aria-label="Routine name" {@attach (el) => { if (!ri) untrack(() => el.focus({ preventScroll: true })); }} />
        <button class="icon" aria-label="Remove routine {r.name}" onclick={() => list.splice(ri, 1)}>
          <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8" /></svg>
        </button>
      </header>
      <div class="when" role="group" aria-label="Gym days of {r.name}">
        {#each DAY_NAMES as d, i (d)}<button class="d" aria-pressed={whenOf(r).days.includes(i)} aria-label={NAMES[i]} onclick={() => turn(r, i)}>{d[0]}</button>{/each}
        <label>at <input value={whenOf(r).at === null ? "" : toHHMM(whenOf(r).at!)} placeholder="time" autocomplete="off" aria-label="Time of {r.name}" onchange={(e) => setTime(r, e.currentTarget)} /></label>
      </div>
      {#if odd(r)}<p class="odd">In your file: {r.when}</p>{/if}
      {#each r.exercises as p, pi}
        <div class="row">
          <input bind:value={p.name} aria-label="Exercise name" placeholder="Exercise" {@attach (el) => { if (!p.name) el.focus(); }} />
          <input class="t" bind:value={p.target} aria-label="Sets for {p.name}" placeholder="40kg x 10, 60kg x 9" />
          <button class="icon" aria-label="Remove {p.name}" onclick={() => r.exercises.splice(pi, 1)}>
            <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8" /></svg>
          </button>
        </div>
      {/each}
      <button class="add" onclick={() => r.exercises.push({ name: "", target: "bw x 10, bw x 10, bw x 10" })}>+ Add exercise</button>
    </section>
  {/each}
  <button class="card newr" data-tell="Add a new routine." onclick={() => list.push({ name: "New routine", exercises: [] })}>+ Add routine</button>
</div>

<style>
  .head { display: flex; align-items: flex-end; justify-content: space-between; gap: 16px; margin-bottom: 22px; }
  h1 { font-size: 40px; font-weight: 700; letter-spacing: -0.025em; line-height: 1.05; margin: 4px 0 2px; }
  .sub { margin: 4px 0 0; color: var(--ink-soft); font-size: 15.5px; }
  .actions { display: flex; flex: none; gap: 8px; }
  .primary, .ghost { min-height: 40px; padding: 0 18px; border-radius: 999px; font-weight: 600; transition: transform 160ms var(--ease-out); }
  .primary { background: var(--accent); color: var(--accent-ink); }
  .ghost { background: var(--glass); border: 1px solid var(--card-line); color: var(--ink-soft); }
  .primary:active, .ghost:active { transform: scale(0.97); }

  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(300px, 1fr)); gap: 14px; align-items: start; }
  .r { padding: 14px 16px; }
  header { display: flex; align-items: center; gap: 6px; margin-bottom: 6px; }
  input { height: 32px; border-radius: 8px; border: 1px solid transparent; background: transparent; padding: 0 8px; min-width: 0; }
  input:focus { border-color: var(--card-line); background: var(--field); }
  .when { display: flex; flex-wrap: wrap; align-items: center; gap: 4px; margin: 2px 0 10px; padding-left: 6px; font-size: 14px; color: var(--ink-soft); }
  .d { width: 30px; height: 30px; border-radius: 50%; background: var(--hover); font-weight: 600; transition: transform 120ms var(--ease-out), background-color 150ms var(--ease-out), color 150ms var(--ease-out); }
  .d:active { transform: scale(0.92); }
  .d[aria-pressed="true"] { background: var(--accent); color: var(--accent-ink); }
  .when label { display: flex; align-items: center; gap: 6px; margin-left: 6px; }
  .when input { width: 78px; text-align: center; background: var(--field); font-variant-numeric: tabular-nums; }
  .odd { margin: -4px 0 8px; padding-left: 8px; font-size: 13px; color: var(--ink-soft); overflow-wrap: anywhere; }
  .title { flex: 1; font-size: 17px; font-weight: 600; }
  .row { display: flex; flex-wrap: wrap; gap: 4px; align-items: center; }
  .row input:first-child { flex: 1; }
  /* Its own line under the name: a set list like `40kg x 10, 60kg x 9` is long. */
  .t { order: 3; flex: 1 1 100%; font-size: 13px; font-variant-numeric: tabular-nums; color: var(--ink-soft); }
  .icon { width: 28px; height: 28px; flex: none; border-radius: 8px; display: grid; place-items: center; color: var(--ink-faint); }
  .icon svg { width: 13px; fill: none; stroke: currentColor; stroke-width: 1.6; stroke-linecap: round; }
  .add { margin-top: 6px; padding: 6px 8px; border-radius: 10px; font-size: 12px; font-weight: 600; color: var(--ink-soft); }
  .newr { min-height: 90px; font-weight: 600; color: var(--ink-soft); border-style: dashed; box-shadow: none; background: transparent; }
  .icon, .add { transition: transform 120ms var(--ease-out), background-color 150ms var(--ease-out), color 150ms var(--ease-out); }
  .icon:active { transform: scale(0.9); }
  .add:active, .newr:active { transform: scale(0.97); }
  @media (hover: hover) and (pointer: fine) {
    .icon:hover, .add:hover { background: var(--hover); color: var(--ink); }
    input:hover { border-color: var(--card-line); background: var(--field); }
  }
  code { font-size: 12px; background: var(--hover); padding: 1px 5px; border-radius: 6px; }
  @media (max-width: 720px) {
    .head { flex-direction: column; align-items: stretch; gap: 10px; }
    h1 { font-size: 20px; margin: 2px 0; }
    .actions > button { flex: 1; min-height: 44px; }
    .grid { grid-template-columns: minmax(0, 1fr); }
    /* No mouse to point at them: the fields show that they are fields. */
    input { height: 44px; font-size: 16px; border-color: var(--card-line); background: var(--field); }
    .when { gap: 4px 2px; justify-content: space-between; padding-left: 0; }
    .d { width: 44px; height: 44px; }
    .when label { margin-left: 0; }
    .when input { width: 88px; }
    .row + .row { margin-top: 10px; }
    .t { font-size: 16px; }
    .icon { width: 44px; height: 44px; }
    .add { min-height: 44px; font-size: 14px; }
  }
</style>
