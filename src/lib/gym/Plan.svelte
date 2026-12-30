<!-- One workout of the plan: its name, its days, its exercises in order, with their sets. Saved to routines.md. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { flip } from "svelte/animate";
  import { parseClock, toHHMM } from "$lib/calendar-time";
  import { DAY_NAMES, parseWhen } from "$lib/calendar/gymdays";
  import Select from "$lib/ui/Select.svelte";
  import { hold } from "$lib/mind/autosave";
  import { whenText } from "./days";
  import { clock, KINDS, target, targetText, typedKg, typedReps, typedSecs } from "./live";
  import { isTimed, type Move } from "./library";
  import { gymLib, needLib } from "./lib.svelte";
  import MoveSheet from "./MoveSheet.svelte";
  import Pick from "./Pick.svelte";
  import Still from "./Still.svelte";
  import { kg, type Routine } from "./gym";

  let { routine, known, saving, fresh = false, onsave, oncancel, ondelete }: {
    routine: Routine; /** the names in the user's own workouts */ known: string[]; saving: boolean; /** It is not in the file yet. */ fresh?: boolean;
    onsave: (r: Routine) => Promise<boolean>; oncancel: () => void; ondelete: () => void;
  } = $props();

  needLib().catch(() => {}); // the pictures are extra
  type Row = { id: number; name: string; target: string; /** each set has its own fields */ each: boolean };
  let ids = 0;
  const row = (p: { name: string; target: string }): Row => { const { sets } = target(p.target); return { id: ids++, ...p, each: sets.some((s) => s.kind || s.kg !== sets[0].kg || s.reps !== sets[0].reps || s.secs !== sets[0].secs) }; };
  let r = $state(untrack(() => ({ name: routine.name, when: routine.when, rows: routine.exercises.map(row) }))); // a copy: Cancel leaves the saved one as it was
  const out = $derived<Routine>({ name: r.name.trim() || routine.name, when: r.when, exercises: r.rows.map(({ name, target }) => ({ name, target })) });
  const bare = (x: Routine) => JSON.stringify([x.name, x.when ?? "", x.exercises.map((p) => [p.name, p.target])]);
  // Escape, Back or a click on the open tab saves what was changed, then goes back.
  const changed = $derived(bare(out) !== bare(routine));
  $effect(() => { if (changed) return hold(async () => onsave(out)); });

  // The days and the time stand in the `When:` line of the plan, which the calendar reads. What is written there by hand and is
  // neither a day nor a time stays until a day or a time is chosen here.
  const NAMES = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
  const when = $derived(parseWhen(r.when ?? "") ?? { days: [], at: null });
  const odd = $derived(!!r.when?.trim() && !parseWhen(r.when));
  const turn = (d: number) => (r.when = whenText(when.days.includes(d) ? when.days.filter((x) => x !== d) : [...when.days, d], when.at));
  /** "18", "6pm" and "18:30" are times. What is none keeps the old one. */
  function setTime(el: HTMLInputElement) {
    const at = el.value.trim() ? parseClock(el.value) ?? when.at : null;
    if (at !== when.at) r.when = whenText(when.days, at);
    el.value = at === null ? "" : toHHMM(at);
  }

  type Goal = ReturnType<typeof target>;
  /** Writes the line of an exercise again. A line that nobody touches stays as it was typed. */
  function put(p: Row, change: (g: Goal) => unknown) { const g = target(p.target); change(g); p.target = targetText(g); }
  const all = (g: Goal, to: (s: Goal["sets"][number]) => unknown) => g.sets.forEach(to);
  const count = (p: Row, n: number) => put(p, (g) => { g.sets = Array.from({ length: Math.min(10, Math.max(1, n)) }, (_, i) => ({ ...(g.sets[i] ?? g.sets.at(-1)!) })); });
  type Field = Event & { currentTarget: HTMLInputElement };
  /** Reps or a time, by what the exercise counts. */
  const amount = (e: Field, s: Goal["sets"][number]) => { const v = e.currentTarget.value; return s.secs ? { secs: typedSecs(v, s.secs) } : { reps: typedReps(v, s.reps) }; };
  const RESTS = [0, 30, 45, 60, 90, 120, 150, 180, 240, 300];
  const restsOf = (now: number) => [...new Set([...RESTS, now])].sort((a, b) => a - b).map((n) => ({ value: String(n), label: n ? `Rest ${clock(n)}` : "Rest 1:30, as usual" }));
  const move = (i: number, by: number) => { const [x] = r.rows.splice(i, 1); r.rows.splice(i + by, 0, x); };
  function gripKey(e: KeyboardEvent, i: number) {
    const by = e.key === "ArrowUp" ? -1 : e.key === "ArrowDown" ? 1 : 0;
    if (!by || !e.altKey || !r.rows[i + by]) return;
    e.preventDefault();
    move(i, by);
  }
  const add = (name: string, m?: Move) => r.rows.push(row({ name: name.trim().replace(/:/g, " "), target: m?.set === "r" ? "1x20 min" : m && isTimed(m) ? "3x45s" : "3x8" }));
  let look = $state.raw<{ move: Move; name: string }>(), adding = $state(false);
  const first = (el: HTMLInputElement) => { if (fresh) queueMicrotask(() => el.select()); };
</script>

<header class="page-head">
  <div class="name rise">
    <input class="title" bind:value={r.name} aria-label="Workout name" autocomplete="off" onblur={() => { if (!r.name.trim()) r.name = routine.name; }} use:first />
    <div class="when" role="group" aria-label="Gym days">
      {#each DAY_NAMES as d, i (d)}<button class="d" aria-pressed={when.days.includes(i)} aria-label={NAMES[i]} onclick={() => turn(i)}>{d[0]}</button>{/each}
      <label>at <input class="field" value={when.at === null ? "" : toHHMM(when.at)} placeholder="time" autocomplete="off" aria-label="Time" onchange={(e) => setTime(e.currentTarget)} /></label>
    </div>
    {#if odd}<p class="soft">In your file: {r.when}</p>{/if}
  </div>
  <div class="acts rise">
    {#if !fresh}<button class="btn" disabled={saving} onclick={ondelete}>Delete</button>{/if}
    <button class="btn" onclick={oncancel}>Cancel</button>
    <button class="btn pri" disabled={saving} onclick={() => onsave(out)}>{saving ? "Saving…" : "Save workout"}</button>
  </div>
</header>

<ol class="rows">
  {#each r.rows as p, i (p.id)}
    {@const g = target(p.target)}
    {@const s = g.sets[0]}
    {@const m = gymLib.of(p.name)}
    <li class="card" animate:flip={{ duration: 220 }}>
      {#if m}<button class="thumb" aria-label="How {p.name} goes" onclick={() => (look = { move: m, name: p.name })}><Still id={m.id} /></button>{:else}<span class="thumb"><Still name={p.name} /></span>{/if}
      <div class="what">
        <input class="ex" bind:value={p.name} aria-label="Name of exercise {i + 1}" autocomplete="off" onblur={() => { if (!p.name.trim()) p.name = "Exercise"; }} />
        {#if g.say}
          <input class="field words" bind:value={p.target} aria-label="Sets of {p.name}" autocomplete="off" />
        {:else if p.each}
          <div class="each">
            {#each g.sets as x, si (si)}
              <span class="set">
                {#if x.kind}<small>{KINDS[x.kind]}</small>{/if}
                <input class="field" inputmode="decimal" value={x.kg ? kg(x.kg) : ""} placeholder="kg" aria-label="Kilograms of set {si + 1} of {p.name}" onchange={(e) => put(p, (g) => (g.sets[si].kg = typedKg(e.currentTarget.value || "0", x.kg)))} />
                <span>×</span>
                <input class="field" value={x.secs ? clock(x.secs) : x.reps} aria-label="{x.secs ? "Time" : "Reps"} of set {si + 1} of {p.name}" onchange={(e) => { put(p, (g) => Object.assign(g.sets[si], amount(e, x))); }} />
                {#if g.sets.length > 1}<button class="x" aria-label="Remove set {si + 1} of {p.name}" onclick={() => put(p, (g) => g.sets.splice(si, 1))}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8" /></svg></button>{/if}
              </span>
            {/each}
            <button class="chip" onclick={() => put(p, (g) => g.sets.push({ ...g.sets.at(-1)! }))}>+ Set</button>
          </div>
        {:else}
          <div class="one">
            <button class="round" aria-label="Fewer sets of {p.name}" disabled={g.sets.length < 2} onclick={() => count(p, g.sets.length - 1)}>−</button>
            <span class="n"><b>{g.sets.length}</b> {g.sets.length === 1 ? "set" : "sets"}</span>
            <button class="round" aria-label="More sets of {p.name}" disabled={g.sets.length > 9} onclick={() => count(p, g.sets.length + 1)}>+</button>
            <label>of <input class="field" value={s.secs ? clock(s.secs) : s.reps} aria-label="{s.secs ? "Time" : "Reps"} of {p.name}" onchange={(e) => { const to = amount(e, s); put(p, (g) => all(g, (x) => Object.assign(x, to))); e.currentTarget.value = to.secs ? clock(to.secs) : String(to.reps); }} /> {s.secs ? "" : "reps"}</label>
            {#if s.kg}<label>at <input class="field" inputmode="decimal" value={kg(s.kg)} aria-label="Kilograms of {p.name}" onchange={(e) => { const to = typedKg(e.currentTarget.value || "0", s.kg); put(p, (g) => all(g, (x) => (x.kg = to))); }} /> kg</label>{/if}
          </div>
        {/if}
        {#if !g.say}
          <div class="more">
            <Select class="sm" label="Rest of {p.name}" value={String(g.rest)} options={restsOf(g.rest)} onchange={(v) => put(p, (g) => (g.rest = +v))} />
            <button class="chip" aria-pressed={p.each} onclick={() => { if (p.each) put(p, (g) => { const { kind: _, ...one } = g.sets.find((x) => !x.kind) ?? g.sets[0]; g.sets = g.sets.map(() => ({ ...one })); }); p.each = !p.each; }}>Each set by itself</button>
            <button class="chip" aria-pressed={!!s.secs} onclick={() => put(p, (g) => all(g, (x) => Object.assign(x, x.secs ? { secs: undefined, reps: 8 } : { secs: 45, reps: 0 })))}>For a time</button>
            {#if r.rows[i + 1]}<button class="chip" aria-pressed={g.superset} onclick={() => put(p, (g) => (g.superset = !g.superset))}>Superset with {r.rows[i + 1].name}</button>{/if}
          </div>
        {/if}
      </div>
      <div class="order">
        <button class="x" aria-label="Remove {p.name}" onclick={() => r.rows.splice(i, 1)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8" /></svg></button>
        <button class="x" aria-label="Move {p.name} up" disabled={!i} onclick={() => move(i, -1)} onkeydown={(e) => gripKey(e, i)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 10l4-4 4 4" /></svg></button>
        <button class="x" aria-label="Move {p.name} down" disabled={i === r.rows.length - 1} onclick={() => move(i, 1)} onkeydown={(e) => gripKey(e, i)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 6l4 4 4-4" /></svg></button>
      </div>
    </li>
  {/each}
</ol>
<button class="card new" onclick={() => (adding = true)}>+ Add exercises</button>

{#if look}<MoveSheet {...look} onclose={() => (look = undefined)} />{/if}
{#if adding}<Pick {known} picked={r.rows.map((p) => p.name)} stays onpick={add} onclose={() => (adding = false)} />{/if}

<style>
  .page-head > .name { flex: 1; display: block; min-width: 0; }
  .title { width: 100%; padding: 0; border: 0; background: none; font-size: 40px; font-weight: 700; letter-spacing: -0.025em; line-height: 1.1; }
  .title:focus-visible, .ex:focus-visible { outline: none; } /* the caret says where you are */
  .when { display: flex; flex-wrap: wrap; align-items: center; gap: 5px; margin-top: 8px; font-size: 15px; color: var(--ink-soft); }
  .d { width: 34px; height: 34px; border-radius: 50%; background: var(--hover); font-weight: 600; transition: transform 120ms var(--ease-out), background-color 150ms var(--ease-out), color 150ms var(--ease-out); }
  .d:active, .round:active { transform: scale(0.92); }
  .d[aria-pressed="true"], .chip[aria-pressed="true"] { background: var(--accent); color: var(--accent-ink); border-color: transparent; }
  label { display: inline-flex; align-items: center; gap: 7px; }
  .when label { margin-left: 8px; }
  .when .field { width: 84px; }
  .field { width: 66px; min-height: 34px; text-align: center; font-variant-numeric: tabular-nums; }
  .field.words { width: 100%; text-align: left; }
  .soft { margin: 6px 0 0; font-size: 14px; color: var(--ink-soft); overflow-wrap: anywhere; }

  .rows { display: grid; gap: 10px; margin: 0; padding: 0; list-style: none; }
  li { display: flex; gap: 16px; padding: 12px 12px 12px 14px; }
  .thumb { flex: none; align-self: start; width: 92px; height: 92px; padding: 4px; border-radius: 18px; background: color-mix(in oklab, var(--accent) 6%, var(--card)); transition: transform 160ms var(--ease-out); }
  button.thumb:active { transform: scale(0.96); }
  .what { flex: 1; min-width: 0; display: grid; gap: 8px; align-content: center; }
  .ex { width: 100%; min-width: 0; padding: 0; border: 0; background: none; font-size: 19px; font-weight: 700; }
  .one, .more, .each { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .one { gap: 7px; font-size: 15.5px; color: var(--ink-soft); }
  .one label { margin-left: 6px; }
  .n { min-width: 48px; text-align: center; } .n b { color: var(--ink); font-size: 18px; font-variant-numeric: tabular-nums; }
  .round { width: 32px; height: 32px; border-radius: 50%; background: var(--hover); font-size: 16px; line-height: 1; transition: transform 120ms var(--ease-out); }
  .round:disabled, .x:disabled { opacity: 0.35; cursor: default; }
  .set { display: inline-flex; align-items: center; gap: 5px; padding: 3px 4px 3px 8px; border-radius: 14px; background: color-mix(in oklab, var(--accent) 5%, transparent); color: var(--ink-soft); }
  .set .field { width: 56px; padding: 6px; }
  .set small { font-size: 13px; font-weight: 600; color: var(--accent); }
  .chip { min-height: 32px; max-width: 100%; padding: 4px 13px; border: 1px solid var(--card-line); border-radius: 999px; background: var(--glass); font-size: 13.5px; font-weight: 600; overflow-wrap: anywhere; transition: transform 160ms var(--ease-out); }
  .chip:active { transform: scale(0.97); }
  .order { flex: none; display: grid; align-content: start; gap: 2px; }
  .x { display: grid; place-items: center; width: 28px; height: 28px; border-radius: 8px; color: var(--ink-soft); }
  .x svg { width: 14px; fill: none; stroke: currentColor; stroke-width: 1.7; stroke-linecap: round; stroke-linejoin: round; }
  .new { width: 100%; min-height: 60px; margin-top: 10px; font-size: 16px; font-weight: 600; text-align: center; }
  @media (hover: hover) and (pointer: fine) { .x:not(:disabled):hover, .new:hover, .chip:not([aria-pressed="true"]):hover { background: var(--hover); } }
  @media (max-width: 720px) {
    .title { font-size: 26px !important; } /* over the 16 px of every field */
    .acts { flex: 1 1 100%; display: flex; } .acts .btn { flex: 1; padding-inline: 8px; }
    .when { gap: 4px 2px; justify-content: space-between; } .d { width: 44px; height: 44px; }
    .when label { margin-left: 0; }
    li { flex-wrap: wrap; gap: 10px; padding: 12px; }
    .thumb { width: 60px; height: 60px; border-radius: 14px; }
    .what { display: contents; } .ex { flex: 1; width: 0; align-self: center; font-size: 18px !important; }
    .one, .more, .each, .words { order: 2; flex: 1 1 100%; }
    .field, .chip, .round { min-height: 44px; } .round { width: 44px; }
    .order { grid-auto-flow: column; } .order .x { width: 36px; height: 44px; }
    .set .x { height: 44px; }
  }
</style>
