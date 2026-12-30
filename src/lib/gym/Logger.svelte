<!-- The logging view: steppers for kg and reps or a time, tick a set to start the rest, finish saves. A set can be a warm-up, one to failure or a drop set, and two exercises can go in turns. -->
<script lang="ts" module>
  import { here, shows, whileShown } from "$lib/shell/keep.svelte";
  import { fmtDate } from "$lib/fmt";
  import type { Kind } from "./live";
  export type LiveSet = { kg: number; reps: number; secs?: number; kind?: Kind; done: boolean };
  export type Draft = { date: string; n?: number | null; routine: string; exercises: { name: string; sets: LiveSet[]; superset?: boolean; /** seconds after each set */ rest?: number; /** the weight to try, when all reps were done last time */ more?: number; /** The words of the plan that are no set, such as "to failure". */ say?: string }[]; restEnd: number; restTotal: number; /** The set that is held right now: its exercise and its number. */ hold?: [number, number]; at?: number; /** The saved workout that is open again, as it was. */ was?: Session };
</script>

<script lang="ts">
  import { strip } from "$lib/shell/strips";
  import { beforeOut } from "$lib/shell/split.svelte";
  import { fade, fly } from "svelte/transition";
  import { quintOut } from "svelte/easing";
  import Best from "./Best.svelte";
  import RestTimer from "./RestTimer.svelte";
  import { phone } from "$lib/phone";
  import { Sure } from "$lib/sure.svelte";
  import { afterSet, clock, isWarm, KINDS, liftAt, dropSet, before, setsText, setText, turnsOf, typedKg, typedReps, typedSecs, yearToo } from "./live";
  import PicMenu, { menuAt, type Menu } from "$lib/media/PicMenu.svelte";
  import Select from "$lib/ui/Select.svelte";
  import MoveSheet from "./MoveSheet.svelte";
  import Pick from "./Pick.svelte";
  import Still from "./Still.svelte";
  import { isTimed, type Move } from "./library";
  import { gymLib, needLib } from "./lib.svelte";
  import { iso } from "$lib/today";
  import { bestSet, lastDone, e1rm, kg, bigKg, same, setsVolume, day, type Session } from "./gym";

  let { draft = $bindable(), history, saving, onfinish, oncancel, onrest }: {
    draft: Draft; history: Session[]; saving: boolean; onfinish: () => void; oncancel: () => void; /** The rest of an exercise was changed: the plan keeps it. */ onrest?: (name: string, nth: number, secs: number) => void;
  } = $props();

  const REST = 90;
  needLib().catch(() => {}); // the pictures are extra
  const earlier = $derived(before(history, draft.date, draft.n ?? undefined));
  const known = $derived([...new Set(history.flatMap((s) => s.exercises.map((e) => e.name)))].sort());
  const done = $derived(draft.exercises.flatMap((e) => e.sets.filter((s) => s.done)));
  const total = $derived(draft.exercises.reduce((a, e) => a + e.sets.length, 0));

  /** The index of this exercise's ticked set that beats every earlier session, or -1. */
  function prIndex(name: string, sets: LiveSet[]) {
    const best = bestSet(earlier, name);
    let at = -1;
    sets.forEach((s, i) => { if (s.done && s.kg > 0 && !s.secs && !isWarm(s) && (at < 0 || e1rm(s) > e1rm(sets[at]))) at = i; });
    return best && at >= 0 && e1rm(sets[at]) > e1rm(best) + 1e-9 ? at : -1;
  }
  // A lift that stands twice in the workout looks at its own place in the last one.
  const nth = (i: number) => draft.exercises.slice(0, i).filter((e) => same(e.name, draft.exercises[i].name)).length;
  function lastTime(name: string, i: number) {
    const e = lastDone(earlier, name, draft.routine, nth(i));
    return e ? `${setsText(e.sets)} · ${fmtDate(day(e.date), yearToo(e.date, draft.date, { day: "numeric", month: "short" }))}` : "";
  }

  const clampKg = (n: number) => Math.max(0, Math.min(999, Math.round(n * 100) / 100));
  const clampReps = (n: number) => Math.max(1, Math.min(100, n));
  // What a field holds counts when it is left. What is no number falls back to the number that was there.
  type Field = Event & { currentTarget: HTMLInputElement };
  const putKg = (e: Field, s: LiveSet) => { s.kg = typedKg(e.currentTarget.value, s.kg); e.currentTarget.value = kg(s.kg); };
  const putReps = (e: Field, s: LiveSet) => { s.reps = typedReps(e.currentTarget.value, s.reps); e.currentTarget.value = String(s.reps); };

  // A time is typed as "0:45" or "45". Its steps are 5 seconds, and a minute for what takes over 5.
  const putSecs = (e: Field, s: LiveSet) => { s.secs = typedSecs(e.currentTarget.value, s.secs!); e.currentTarget.value = clock(s.secs); };
  const stepSecs = (s: LiveSet, by: number) => { const one = s.secs! + (by < 0 ? -1 : 0) >= 300 ? 60 : 5; s.secs = Math.min(36_000, Math.max(5, Math.round((s.secs! + by * one) / one) * one)); };

  // A phone shows one lift. Set once when the workout opens, so ticking the last set does not jump away.
  draft.at = liftAt(draft.exercises, draft.at);
  const at = $derived(liftAt(draft.exercises, draft.at));
  const nextLift = $derived(draft.exercises[at + 1]);
  const step = $derived.by(() => { const e = draft.exercises.find((e) => e.sets.some((s) => !s.done)); return e?.name ?? ""; }); // after the rest
  const liftDone = $derived(!!draft.exercises[at]?.sets.every((s) => s.done));
  function go(i: number) {
    draft.at = i;
    document.querySelector(".main")?.scrollTo({ top: 0 });
  }
  const sure = new Sure();
  function removeLift(i: number) {
    draft.exercises.splice(i, 1);
    draft.at = liftAt(draft.exercises, i);
  }
  // Only what is ticked asks twice: the rest is a press away again.
  function removeSet(ei: number, si: number) {
    const go = () => draft.exercises[ei].sets.splice(si, 1);
    if (draft.exercises[ei].sets[si].done) sure.hit(`set ${ei} ${si}`, go);
    else { sure.key = ""; go(); }
  }
  // The next set comes into view above the dock, so the thumb stays where it is.
  function follow(b: HTMLElement) {
    if (phone.current) requestAnimationFrame(() => b.closest(".row")?.nextElementSibling?.scrollIntoView({ block: "nearest", behavior: "smooth" }));
  }
  // A typed number counts only once its field is left. Back and leaving the app must not lose it.
  const commit = () => (document.activeElement as HTMLElement | null)?.blur();
  const mine = here();
  beforeOut(() => { if (shows(mine)) commit(); }); // behind another page it would take the focus of that one
  // A phone keyboard's Done key only closes it: the big tick says a set is done.
  function enter(e: KeyboardEvent & { currentTarget: HTMLInputElement }, s: LiveSet, step: (by: number) => void) {
    const by = e.key === "ArrowUp" ? 1 : e.key === "ArrowDown" ? -1 : 0;
    if (by) {
      e.preventDefault();
      e.currentTarget.dispatchEvent(new Event("change", { bubbles: true })); // what is typed first, then a step from there
      return step(by);
    }
    if (e.key !== "Enter") return;
    if (phone.current) return e.currentTarget.blur();
    e.currentTarget.dispatchEvent(new Event("change", { bubbles: true }));
    tick(s);
  }
  // A phone in a gym: the screen stays on. The browser drops the lock when the app is left, so ask again.
  whileShown(() => {
    if (!phone.current) return;
    let lock: WakeLockSentinel | undefined, gone = false;
    const keep = async () => {
      if (document.visibilityState !== "visible") return void commit();
      const l = await navigator.wakeLock?.request("screen").catch(() => undefined);
      if (gone) l?.release(); else lock = l;
    };
    keep();
    document.addEventListener("visibilitychange", keep);
    return () => { gone = true; lock?.release(); document.removeEventListener("visibilitychange", keep); };
  });

  const stepKg = (s: LiveSet, by: number) => (s.kg = clampKg(s.kg + by * 2.5));
  const stepReps = (s: LiveSet, by: number) => (s.reps = clampReps(s.reps + by));
  // A saved workout of another day is only corrected here: nobody rests between its sets.
  const live = $derived(draft.n == null || draft.date === iso(new Date()));
  let turned = ""; // the kg field of the set that was turned last: a record that is unticked flies back there
  const tickOf = (ei: number) => (turned.startsWith(`kg-${ei}-`) ? document.getElementById(turned) : null);
  let rests: LiveSet | undefined; // the set whose tick began the rest
  function tick(s: LiveSet) {
    draft.exercises.forEach((e, i) => { const k = e.sets.indexOf(s); if (k >= 0) turned = `kg-${i}-${k}`; });
    s.done = !s.done;
    if (!s.done) { if (rests === s) draft.restEnd = 0; return; } // ticked by mistake
    if (!live) return;
    const ei = draft.exercises.findIndex((e) => e.sets.includes(s)), then = afterSet(draft.exercises, ei, draft.exercises[ei].sets.indexOf(s));
    draft.hold = undefined;
    draft.restEnd = 0;
    if (then.rest) { const secs = draft.exercises[ei].rest || REST; draft.restEnd = Date.now() + secs * 1000; draft.restTotal = secs; rests = s; }
    const [a, b] = turnsOf(draft.exercises, ei);
    if (then.next !== ei && then.next >= a && then.next <= b) { // the partner's turn
      draft.at = then.next;
      if (!phone.current) requestAnimationFrame(() => document.getElementById(`lift-${then.next}`)?.scrollIntoView({ block: "nearest", behavior: "smooth" }));
    }
  }

  // ---- A set that is held: its time runs in the place of the rest, and it is ticked when the time is up.
  const held = $derived(draft.hold ? draft.exercises[draft.hold[0]]?.sets[draft.hold[1]] : undefined);
  function begin(ei: number, si: number) {
    commit();
    const s = draft.exercises[ei].sets[si];
    draft.hold = [ei, si];
    draft.restTotal = s.secs!;
    draft.restEnd = Date.now() + s.secs! * 1000;
  }
  /** Stopped before the end, it counts as long as it was held. */
  function heldFor() {
    const s = held, left = Math.ceil((draft.restEnd - Date.now()) / 1000);
    draft.hold = undefined;
    draft.restEnd = 0;
    if (!s || s.done) return;
    s.secs = Math.max(1, draft.restTotal - Math.max(0, left));
    tick(s);
  }
  if (draft.hold && draft.restEnd <= Date.now()) { const s = draft.exercises[draft.hold[0]]?.sets[draft.hold[1]]; if (s?.secs) s.done = true; draft.hold = undefined; draft.restEnd = 0; } // it ran out while the app was closed

  // ---- What a set is, and what stands around it
  let menu = $state<Menu>();
  const nameOf = (s: LiveSet, si: number, all: LiveSet[]) => (s.kind ? KINDS[s.kind] : `Set ${all.slice(0, si + 1).filter((x) => !isWarm(x)).length}`);
  const sign = (s: LiveSet, si: number, all: LiveSet[]) => (s.kind ? { warm: "W", fail: "F", drop: "D" }[s.kind] : String(all.slice(0, si + 1).filter((x) => !isWarm(x)).length));
  function kindMenu(e: MouseEvent, ei: number, si: number) {
    const s = draft.exercises[ei].sets[si], to = (kind?: Kind) => () => (s.kind = kind);
    menu = menuAt(e, `Set ${si + 1}`, [
      ...(s.kind ? [{ label: "Plain set", run: to() }] : []),
      ...(Object.keys(KINDS) as Kind[]).filter((k) => k !== s.kind).map((k) => ({ label: KINDS[k], run: to(k) })),
      { label: s.secs ? "Count reps" : "Count the time", run: () => { for (const x of draft.exercises[ei].sets.filter((x) => !x.done || x === s)) if (s.secs === undefined ? !x.secs : x.secs) Object.assign(x, x.secs ? { secs: undefined, reps: 8 } : { secs: 45, reps: 0 }); } },
      { label: "Remove it", run: () => draft.exercises[ei].sets.splice(si, 1), sure: s.done },
    ], true);
  }
  const RESTS = [30, 45, 60, 90, 120, 150, 180, 240, 300];
  const restsOf = (now: number) => [...new Set([...RESTS, now])].sort((a, b) => a - b).map((n) => ({ value: String(n), label: `Rest ${clock(n)}` }));
  function setRest(i: number, secs: number) { draft.exercises[i].rest = secs; onrest?.(draft.exercises[i].name, nth(i), secs); }
  const partner = (i: number) => { const [a, b] = turnsOf(draft.exercises, i); return a === b ? "" : draft.exercises.slice(a, b + 1).filter((_, k) => a + k !== i).map((e) => e.name).join(" and "); };
  /** All sets that are still to do get the weight. */
  function heavier(i: number) { const e = draft.exercises[i]; for (const s of e.sets) if (!s.done && !isWarm(s) && s.kind !== "drop") s.kg = e.more!; e.more = undefined; }
  let look = $state.raw<{ move: Move; name: string }>(), adding = $state(false);
  function addSet(sets: LiveSet[]) {
    const last = sets[sets.length - 1];
    sets.push({ kg: last?.kg ?? 0, reps: last?.reps ?? 8, ...(last?.secs ? { secs: last.secs } : {}), done: false });
  }

  const quit = new Sure();
  function addExercise(typed: string, move?: Move) {
    const name = typed.trim().replace(/:/g, " ");
    if (!name) return;
    // Prefill from the last time this exercise was done.
    const last = lastDone(earlier, name, draft.routine, draft.exercises.filter((x) => same(x.name, name)).length);
    draft.exercises.push({ name, sets: last ? last.sets.map(({ pr: _, ...s }) => ({ ...s, done: false })) : move && move.set === "r" ? [{ kg: 0, reps: 0, secs: 1200, done: false }]
      : Array.from({ length: 3 }, () => (move && isTimed(move) ? { kg: 0, reps: 0, secs: 45, done: false } : { kg: 0, reps: 8, done: false })) });
    draft.at = draft.exercises.length - 1;
  }
  // A saved workout that was only looked at closes at once: it asks about what was changed, not about what was saved.
  const bare = (all: { name: string; superset?: boolean; sets: Omit<LiveSet, "done">[] }[]) => JSON.stringify(all.filter((e) => e.sets.length).map((e) => [e.name, !!e.superset, e.sets.map((s) => [s.kg, s.reps, s.secs ?? 0, s.kind ?? ""])]));
  const changed = $derived(bare(draft.exercises.map((e) => ({ name: e.name, superset: e.superset, sets: e.sets.filter((s) => s.done) }))) !== bare(draft.was?.exercises ?? []));
  const ask = $derived(draft.was ? "Leave the changes out?" : "Discard ticked sets?");
  function cancel() {
    if (changed) quit.hit("quit", oncancel); else oncancel();
  }
</script>

{#snippet timer()}<RestTimer bind:end={draft.restEnd} bind:total={draft.restTotal} next={step} hold={held ? draft.exercises[draft.hold![0]].name : ""} ondone={heldFor} />{/snippet}

<div class="head card rise" use:strip>
  <div>
    <div class="eyebrow" class:old={draft.date !== iso(new Date())}>{fmtDate(day(draft.date), { weekday: "long", day: "numeric", month: "long" })}</div>
    <h1>{draft.routine || "Free"} session</h1>
    <p class="sub"><span class="num">{done.length}</span> of <span class="num">{total}</span> sets{phone.current ? "" : " done"} · <span class="num">{bigKg(setsVolume(done))}</span> kg{phone.current ? "" : " lifted"}</p>
  </div>
  {#if !phone.current}{@render timer()}{/if}
  <div class="actions">
    <button class="ghost cancel" onclick={cancel}>{quit.key ? ask : "Cancel"}</button>
    <button class="primary" onclick={onfinish} disabled={!done.length || saving}>{saving ? "Saving…" : phone.current ? "Finish" : "Finish and save"}</button>
  </div>
</div>

{#if phone.current && draft.exercises.length > 1}
  <nav class="lifts nobar" aria-label="Lifts">
    {#each draft.exercises as ex, i (ex)}
      <button class="lift" class:on={i === at} aria-current={i === at ? "true" : undefined} onclick={() => go(i)}
        {@attach (el) => { if (i === at) el.parentElement!.scrollLeft = el.offsetLeft - 60; }}>
        {ex.name}<small>{ex.sets.filter((s) => s.done).length}/{ex.sets.length}</small>
      </button>
    {/each}
  </nav>
{/if}

<div class="list">
  {#each draft.exercises as ex, ei (ex)}
    {#if !phone.current || ei === at}
    {@const pr = prIndex(ex.name, ex.sets)}
    {@const hint = lastTime(ex.name, ei)}
    {@const best = bestSet(earlier, ex.name)}
    {@const move = gymLib.of(ex.name)}
    {@const mate = partner(ei)}
    <section class="card ex rise" id="lift-{ei}" class:mate style:--d="{phone.current ? 0 : 40 + ei * 30}ms" in:fly={{ y: 8, duration: 220, easing: quintOut }} out:fade={{ duration: phone.current ? 0 : 150 }}>
      <header>
        {#if move}<button class="thumb" aria-label="How {ex.name} goes" onclick={() => (look = { move, name: ex.name })}><Still id={move.id} /></button>{/if}
        <div class="who">
          <h2>{ex.name}</h2>{#if mate && !ex.superset}<span class="ss">Superset with {mate}</span>{/if}
          <p class="hint">{hint ? `Last time ${hint}` : "First time logged"}</p>{#if ex.say}<p class="hint">Plan: {ex.say}</p>{/if}
          {#if ex.more}<p class="hint">All reps done. <button class="try" onclick={() => heavier(ei)}>Try {kg(ex.more)} kg</button></p>{/if}
        </div>
        {#if best}<Best old={setText(best)} now={pr >= 0 ? setText(ex.sets[pr]) : ""} from={() => document.getElementById(`kg-${ei}-${pr}`) ?? tickOf(ei)} />{/if}
        <button class="icon" class:ask={sure.key === `lift ${ei}`} aria-label="{sure.key === `lift ${ei}` ? "Confirm: remove" : "Remove"} {ex.name}" onclick={() => sure.hit(`lift ${ei}`, () => removeLift(ei))}>
          {#if sure.key === `lift ${ei}`}Remove?{:else}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8" /></svg>{/if}
        </button>
      </header>
      <div class="rows">
        {#each ex.sets as s, si}
          <div class="row" class:done={s.done} class:pr={pr === si}>
            <button class="n" class:odd={s.kind} aria-haspopup="menu" aria-label="Kind of set {si + 1}: {nameOf(s, si, ex.sets)}" onclick={(e) => kindMenu(e, ei, si)}>{#if phone.current}{sign(s, si, ex.sets)}{:else}<svg viewBox="0 0 16 16" aria-hidden="true"><circle cx="3.5" cy="8" r="1.2" /><circle cx="8" cy="8" r="1.2" /><circle cx="12.5" cy="8" r="1.2" /></svg>{/if}</button>
            <div class="step kg">
              <button tabindex="-1" aria-label="Less weight" onclick={() => stepKg(s, -1)}>−</button>
              <input id="kg-{ei}-{si}" inputmode="decimal" autocomplete="off" aria-label="Set {si + 1} kilograms" value={kg(s.kg)} onfocus={(e) => { if (phone.current) e.currentTarget.select(); }}
                onchange={(e) => putKg(e, s)}
                onkeydown={(e) => enter(e, s, (by) => stepKg(s, by))} />
              <button tabindex="-1" aria-label="More weight" onclick={() => stepKg(s, 1)}>+</button>
              <span class="unit">kg</span>
            </div>
            {#if s.secs !== undefined}
            <div class="step reps">
              <button tabindex="-1" aria-label="Less time" onclick={() => stepSecs(s, -1)}>−</button>
              <input inputmode="numeric" autocomplete="off" aria-label="Set {si + 1} time" value={clock(s.secs)} onfocus={(e) => { if (phone.current) e.currentTarget.select(); }}
                onchange={(e) => putSecs(e, s)}
                onkeydown={(e) => enter(e, s, (by) => stepSecs(s, by))} />
              <button tabindex="-1" aria-label="More time" onclick={() => stepSecs(s, 1)}>+</button>
              <button class="run" aria-label="Start the time of set {si + 1}" disabled={s.done || !live} onclick={() => begin(ei, si)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 3.4v9.2l7.4-4.6z" /></svg></button>
            </div>
            {:else}
            <div class="step reps">
              <button tabindex="-1" aria-label="Fewer reps" onclick={() => stepReps(s, -1)}>−</button>
              <input inputmode="numeric" autocomplete="off" aria-label="Set {si + 1} reps" value={s.reps} onfocus={(e) => { if (phone.current) e.currentTarget.select(); }}
                onchange={(e) => putReps(e, s)}
                onkeydown={(e) => enter(e, s, (by) => stepReps(s, by))} />
              <button tabindex="-1" aria-label="More reps" onclick={() => stepReps(s, 1)}>+</button>
              <span class="unit">reps</span>
            </div>
            {/if}
            <span class="badge" aria-hidden={pr !== si}>PR</span>
            <button class="tick" role="checkbox" aria-checked={s.done} aria-label="Set {si + 1} done" onclick={(e) => { tick(s); if (s.done) follow(e.currentTarget); }}>
              <small aria-hidden="true">{nameOf(s, si, ex.sets)}</small>
              <svg viewBox="0 0 20 20" aria-hidden="true"><path d="M5 10.5l3.2 3.2L15 6.8" /></svg>
            </button>
            <button class="icon drop" class:ask={sure.key === `set ${ei} ${si}`} aria-label="{sure.key === `set ${ei} ${si}` ? "Confirm: remove" : "Remove"} set {si + 1}" onclick={() => removeSet(ei, si)}>
              {#if sure.key === `set ${ei} ${si}`}Sure?{:else}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8" /></svg>{/if}
            </button>
          </div>
        {/each}
      </div>
      {#if phone.current}
        <div class="under">
          <button class="add" onclick={() => addSet(ex.sets)}>+ Set</button>
          <button class="add" disabled={!ex.sets.some((s) => !s.done)} onclick={() => dropSet(ex.sets)}>− Set</button>
          <button class="add" onclick={() => sure.hit(`lift ${ei}`, () => removeLift(ei))}>{sure.key === `lift ${ei}` ? "Sure? Remove" : "Remove lift"}</button>
        </div>
      {/if}
      <div class="around">
        {#if !phone.current}<button class="add" onclick={() => addSet(ex.sets)}>+ Add set</button>{/if}
        <Select class="sm" label="Rest after a set of {ex.name}" value={String(ex.rest || REST)} options={restsOf(ex.rest || REST)} onchange={(v) => setRest(ei, +v)} />
        {#if draft.exercises[ei + 1]}<button class="chip" aria-pressed={!!ex.superset} onclick={() => (ex.superset = !ex.superset)}>Superset with {draft.exercises[ei + 1].name}</button>{/if}
      </div>
    </section>
    {/if}
  {/each}

  <button class="card new rise" style:--d="{60 + draft.exercises.length * 30}ms" onclick={() => (adding = true)}>+ Add an exercise</button>
  {#if phone.current}<button class="ghost" onclick={cancel}>{quit.key ? ask : "Cancel workout"}</button>{/if}
</div>

{#if menu}<PicMenu {...menu} onclose={() => (menu = undefined)} />{/if}
{#if look}<MoveSheet {...look} onclose={() => (look = undefined)} />{/if}
{#if adding}<Pick {known} picked={draft.exercises.map((e) => e.name)} onpick={addExercise} onclose={() => (adding = false)} />{/if}

{#if phone.current}
  <div class="dock">
    {@render timer()}
    {#if draft.exercises.length}
      <div class="nav float">
        <button class="ghost prev" disabled={at === 0} onclick={() => go(at - 1)} aria-label="Previous lift">‹</button>
        {#if nextLift}
          <button class={liftDone ? "primary" : "ghost"} onclick={() => go(at + 1)}>Next: {nextLift.name}</button>
        {:else}
          <button class="primary" onclick={onfinish} disabled={!done.length || saving}>{saving ? "Saving…" : "Finish and save"}</button>
        {/if}
      </div>
    {/if}
  </div>
{/if}

<style>
  /* It stays in view, so the rest and Finish have a place of their own and lie over no set. */
  .head { position: sticky; top: calc(var(--top) + 4px); z-index: 4; display: flex; align-items: center; justify-content: space-between; gap: 8px 16px; min-height: 86px; margin-bottom: 14px; padding: 10px 14px 10px 20px; background: var(--glass-solid); }
  .head > div:first-child { flex: 1; min-width: 0; }
  h1 { font-size: 27px; font-weight: 700; letter-spacing: -0.02em; line-height: 1.1; margin: 2px 0 0; overflow-wrap: anywhere; }
  .sub { margin: 2px 0 0; color: var(--ink-soft); font-size: 15px; }
  .num { font-variant-numeric: tabular-nums; color: var(--ink); font-weight: 600; }
  .actions { flex: none; display: flex; gap: 8px; }

  .primary, .ghost {
    min-height: 40px; padding: 0 18px; border-radius: 999px; font-weight: 600;
    transition: transform 160ms var(--ease-out), opacity 150ms var(--ease-out);
  }
  .primary { background: var(--accent); color: var(--accent-ink); box-shadow: 0 6px 14px -8px var(--accent-deep); }
  .ghost { background: var(--glass); border: 1px solid var(--card-line); color: var(--ink-soft); }
  .primary:active, .ghost:active { transform: scale(0.97); }
  .primary:disabled { opacity: 0.45; cursor: default; transform: none; }

  .list { display: grid; gap: 14px; }
  .ex { padding: 16px 18px 12px; }
  header { display: flex; align-items: flex-start; gap: 10px; margin-bottom: 12px; }
  .who { flex: 1; min-width: 0; overflow-wrap: anywhere; }
  header .icon { margin-top: 3px; }
  h2 { margin: 0; font-size: 21px; font-weight: 700; letter-spacing: -0.01em; }
  .ss { display: inline-block; margin: 4px 0 2px; padding: 2px 10px; border-radius: 999px; font-size: 13px; font-weight: 600; background: color-mix(in oklab, var(--accent) 14%, transparent); color: var(--accent); }
  .thumb { flex: none; width: 64px; height: 64px; padding: 3px; border-radius: 16px; background: color-mix(in oklab, var(--accent) 6%, var(--card)); transition: transform 160ms var(--ease-out); }
  .thumb:active { transform: scale(0.95); }
  .try { padding: 2px 11px; border-radius: 999px; background: color-mix(in oklab, var(--gold) 24%, transparent); color: var(--ink); font-weight: 600; }
  .around { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; margin-top: 10px; }
  .chip { min-height: 32px; max-width: 100%; padding: 4px 13px; border: 1px solid var(--card-line); border-radius: 999px; background: var(--glass); font-size: 13.5px; font-weight: 600; overflow-wrap: anywhere; transition: transform 160ms var(--ease-out); }
  .chip:active { transform: scale(0.97); }
  .chip[aria-pressed="true"] { background: var(--accent); border-color: transparent; color: var(--accent-ink); }
  .step .run { background: var(--accent); color: var(--accent-ink); display: grid; place-items: center; }
  .step .run:disabled { opacity: 0.4; }
  .run svg { width: 15px; fill: currentColor; }
  .hint { margin: 2px 0 0; font-size: 14px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .icon { width: 28px; height: 28px; border-radius: 8px; display: grid; place-items: center; color: var(--ink-faint); }
  .icon.ask { width: auto; justify-self: center; font-size: 12px; font-weight: 600; color: var(--accent); }
  .icon, .add { transition: transform 120ms var(--ease-out), background-color 150ms var(--ease-out), color 150ms var(--ease-out); }
  .icon:active { transform: scale(0.9); }
  .add:active { transform: scale(0.97); }
  .icon svg { width: 14px; fill: none; stroke: currentColor; stroke-width: 1.6; stroke-linecap: round; }
  @media (hover: hover) and (pointer: fine) { .icon:hover, .add:hover, .n:hover { background: var(--hover); color: var(--ink); } }

  .rows { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(326px, 100%), 1fr)); gap: 10px; }
  .row {
    position: relative; display: grid; grid-template-columns: minmax(0, 1fr) 82px 28px; grid-template-areas: "kg tick drop" "reps tick kind"; align-items: center; gap: 4px 10px;
    padding: 8px 6px 8px 12px; border-radius: 20px; background: color-mix(in oklab, var(--accent) 3%, transparent);
    transition: background-color 200ms var(--ease-out);
  }
  .step.kg { grid-area: kg; }
  .step.reps { grid-area: reps; }
  .tick { grid-area: tick; }
  .drop { grid-area: drop; }
  .row.done { background: color-mix(in srgb, var(--accent) 7%, transparent); }
  .row.pr { background: color-mix(in srgb, var(--gold) 16%, transparent); }
  .n { grid-area: kind; display: grid; place-items: center; width: 28px; height: 28px; border-radius: 8px; color: var(--ink-soft); font-size: 15px; font-weight: 700; font-variant-numeric: tabular-nums; }
  .n svg { width: 16px; fill: currentColor; }
  .n.odd { color: var(--accent); }
  .step { display: flex; align-items: center; gap: 4px; }
  .step button {
    flex: none; width: 34px; height: 34px; border-radius: 50%; background: var(--hover); color: var(--ink-soft);
    font-size: 16px; line-height: 1; transition: transform 120ms var(--ease-out);
  }
  .step button:active { transform: scale(0.9); }
  .step input {
    flex: 1; width: 0; min-width: 0; max-width: 92px; height: 38px; text-align: center; border-radius: 12px;
    border: 1px solid transparent; background: transparent;
    font-family: var(--serif); font-size-adjust: none; font-size: 30px; line-height: 1; font-variant-numeric: tabular-nums;
  }
  @media (hover: hover) and (pointer: fine) { .step input:hover { border-color: var(--card-line); } }
  .step input:focus { background: var(--field); border-color: var(--card-line); }
  .unit { font-size: 13px; color: var(--ink-soft); width: 30px; }
  .badge {
    position: absolute; z-index: 1; top: 0; right: 32px; padding: 2px 8px; border-radius: 999px; pointer-events: none;
    background: var(--gold); color: var(--gold-ink); font-size: 11px; font-weight: 700; letter-spacing: 0.08em;
    opacity: 0; transform: scale(0.8); transition: opacity 120ms var(--ease-out), transform 120ms var(--ease-out);
  }
  /* It comes when the weight has landed in the pill beside the name (Best.svelte). */
  .pr .badge { opacity: 1; transform: none; transition: opacity 160ms var(--ease-out) 380ms, transform 420ms cubic-bezier(0.34, 1.56, 0.64, 1) 380ms; }

  .tick {
    width: 82px; height: 82px; border-radius: 22px;
    border: 1.6px solid var(--ink-faint); display: grid; place-content: center; justify-items: center; gap: 2px;
    transition: background-color 180ms var(--ease-out), border-color 180ms var(--ease-out), transform 160ms var(--ease-out);
  }
  .tick:active { transform: scale(0.95); }
  .tick small { font-size: 13px; font-weight: 600; white-space: nowrap; letter-spacing: -0.01em; }
  .done .tick { color: var(--accent-ink); }
  .tick svg { width: 30px; fill: none; stroke: var(--accent-ink); stroke-width: 2.2; stroke-linecap: round; stroke-linejoin: round; }
  .tick path { stroke-dasharray: 16; stroke-dashoffset: 16; transition: stroke-dashoffset 220ms var(--ease-out); }
  .tick:not([aria-checked="true"]) path { stroke: var(--ink-faint); stroke-dashoffset: 0; opacity: 0.35; }
  .done .tick { background: var(--accent); border-color: var(--accent); }
  .done .tick path { stroke-dashoffset: 0; transition-delay: 60ms; }

  .add { padding: 6px 10px; border-radius: 10px; font-size: 12px; font-weight: 600; color: var(--ink-soft); }

  .new { min-height: 60px; padding: 10px; font-size: 16px; font-weight: 600; text-align: center; }

  /* Phone: one lift, big buttons for one thumb, the rest timer and the next lift held at the bottom. */
  @media (max-width: 720px) {
    .head { position: static; min-height: 0; padding: 0; border: 0; background: none; box-shadow: none; gap: 10px; margin-bottom: 10px; }
    .eyebrow:not(.old), .cancel { display: none; } /* the day only when it is not today */
    h1 { font-size: 20px; margin: 0; letter-spacing: -0.01em; }
    .sub { font-size: 13.5px; margin-top: 2px; }
    .primary, .ghost { min-height: 44px; }
    .primary:disabled, .ghost:disabled { opacity: 0.45; }

    .lifts { display: flex; gap: 8px; overflow-x: auto; margin-bottom: 10px; overscroll-behavior-x: contain; }
    .lift { flex: none; min-height: 44px; padding: 0 14px; border-radius: 999px; background: var(--glass); border: 1px solid var(--card-line); font-weight: 600; white-space: nowrap; }
    .lift small { margin-left: 8px; font-size: 12px; font-variant-numeric: tabular-nums; opacity: 0.7; }
    .lift.on { background: var(--accent); border-color: var(--accent); color: var(--accent-ink); }

    .list { grid-template-columns: minmax(0, 1fr); padding-bottom: 0; }
    .ex { padding: 12px 10px; }
    header .icon { display: none; }
    header { flex-wrap: wrap; justify-content: space-between; gap: 4px 10px; }
    .who { display: contents; }
    .who h2 { flex: 1; align-self: center; }
    .hint { order: 1; width: 100%; }
    .rows { grid-template-columns: minmax(0, 1fr); gap: 8px; }
    .row { background: none; border-radius: 12px; grid-template-columns: 34px minmax(0, 1fr) 60px; grid-template-areas: "n kg tick" "badge reps tick"; gap: 6px 8px; padding: 8px 4px; scroll-margin: 60px 0 calc(var(--bottom, 40px) + 130px); }
    .n { grid-area: n; width: 100%; height: 44px; background: var(--hover); }
    .chip { min-height: 44px; }
    .thumb { width: 52px; height: 52px; }
    .ss { order: 1; }
    .step button { width: 46px; height: 46px; font-size: 24px; }
    .step input { max-width: none; height: 46px; padding: 0; font-size: 28px !important; } /* over the shell's 16 px for every field */
    .unit { width: 28px; }
    .badge { position: static; grid-area: badge; justify-self: center; padding: 2px 4px; font-size: 10px; letter-spacing: 0; }
    .drop, .tick small { display: none; }
    .tick { width: 60px; height: 100%; border-radius: 18px; }

    .under { display: flex; justify-content: space-between; margin-top: 8px; }
    .add { min-height: 44px; padding: 0 14px; font-size: 14px; margin: 0; }
    .add:disabled { opacity: 0.4; }

    /* Above the shell's bottom bar. When the bar slides away on a scroll, the dock follows it down. */
    .dock { position: sticky; bottom: calc(var(--bottom, 8px) - 4px); z-index: 5; margin-top: 12px; transition: translate 320ms cubic-bezier(0.32, 0.72, 0, 1); }
    :global(.chrome.away ~ .room) .dock { translate: 0 calc(var(--bottom) - var(--floor) - 12px); }
    :global(.chrome.typing ~ .room) .dock { visibility: hidden; } /* the keyboard leaves no room, and it would lie over the number */
    .nav { display: flex; gap: 6px; padding: 6px; border-radius: 28px; }
    .nav button { flex: 1; min-width: 0; min-height: 48px; font-size: 16px; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
    .nav .prev { flex: 0 0 56px; font-size: 26px; padding: 0; }
  }
</style>
