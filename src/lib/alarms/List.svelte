<!-- The tab Alarms: all of them at the left, the open one at the right. A press opens one, and what was changed in the one before is saved. On a phone the open one takes the place of the list. -->
<script lang="ts">
  import { onDestroy, untrack } from "svelte";
  import { flip } from "svelte/animate";
  import { fade } from "svelte/transition";
  import Switch from "$lib/settings/Switch.svelte";
  import { phone } from "$lib/phone";
  import { prefs, setPref } from "$lib/prefs.svelte";
  import { leaves } from "$lib/shell/keep.svelte";
  import { onBack } from "$lib/ui/back";
  import { alarms } from "./store.svelte";
  import { FRESH, lineOf, nextOf, sameWant, sorted, until, wantOf, type Alarm, type Want } from "./logic";
  import Editor from "./Editor.svelte";
  import { begin, draft } from "./draft.svelte";

  const all = $derived(sorted(alarms.data?.alarms ?? []));
  const next = $derived(nextOf(all));
  /** The open one, by its line as it was read: `raw` finds it again after a change of the file. */
  const chosen = $derived(draft.fresh ? null : (all.find((a) => a.raw === draft.raw && a.line === draft.line) ?? all.find((a) => a.raw === draft.raw) ?? all.find((a) => a.line === draft.line) ?? (phone.current ? null : (next ?? all[0] ?? null))));
  const open = $derived(draft.fresh || !!chosen);
  const from = $derived(chosen ? { ...wantOf(chosen), name: chosen.name === "Alarm" ? "" : chosen.name } : wantOf(FRESH));
  const changed = $derived(draft.fresh || (!!draft.want && !sameWant(draft.want, from)));
  let shown = $state<Want>(untrack(() => draft.want ?? from));
  // Another one was opened, or the file has a newer line and nothing was typed here.
  $effect(() => { const f = from, fresh = draft.fresh; untrack(() => { if (!draft.want || (fresh && !sameWant(draft.want, shown))) shown = draft.want ? wantOf(draft.want) : f; }); });
  // Which one it is stays noted, or a switch in the list would open another one here. While something is typed it is the line as it was then: a line that changed meanwhile is refused.
  $effect(() => { const c = chosen; untrack(() => { if (c && !draft.want) { draft.raw = c.raw; draft.line = c.line; } }); });
  $effect(() => { const s = $state.snapshot(shown) as Want; untrack(() => { if (draft.fresh || !sameWant(s, from)) draft.want = s; else draft.want = null; }); });

  async function save(): Promise<boolean> {
    if (!changed) return true;
    const want = $state.snapshot(shown) as Want, a = chosen, before = new Set(all.map((x) => x.raw));
    if (!(await alarms.save(a && { ...a, line: draft.line, raw: draft.raw }, want))) return false; // the words stay in their fields
    const is = sorted(alarms.data?.alarms ?? []).find((x) => !before.has(x.raw)) ?? sorted(alarms.data?.alarms ?? []).find((x) => x.time === want.time && x.line === a?.line);
    draft.want = null; draft.fresh = false;
    if (is) { draft.raw = is.raw; draft.line = is.line; }
    return true;
  }
  async function done() { if (await save() && phone.current) shut(); }
  function shut() { Object.assign(draft, { want: null, fresh: false, raw: "", line: -1 }); }
  async function pick(a: Alarm) {
    if (chosen?.raw === a.raw && !draft.fresh) return;
    // A new one that was begun is only thrown away by Cancel.
    if (changed && !(await save())) return;
    const is = alarms.data?.alarms.find((x) => x.raw === a.raw) ?? a;
    Object.assign(draft, { raw: is.raw, line: is.line, fresh: false, want: null });
  }
  async function make() {
    if (draft.fresh) return;
    if (changed && !(await save())) return;
    begin();
  }
  async function turn(a: Alarm, on: boolean) {
    const mine = chosen?.raw === a.raw;
    if (await alarms.turn(a, on) && mine && !draft.fresh) { const is = alarms.data?.alarms.find((x) => x.line === a.line); if (is) { draft.raw = is.raw; draft.line = is.line; } }
  }
  function drop() { const a = chosen; if (!a) return; shut(); alarms.remove(a); }
  // Leaving the page or the tab keeps what was typed (draft.svelte.ts); one that is in the file already is saved.
  const keep = () => { if (changed && !draft.fresh) save(); };
  onDestroy(keep);
  leaves(keep);
  $effect(() => (phone.current && open ? onBack(() => shut()) : undefined));
</script>

<div class="two" class:alone={phone.current && open}>
  <div class="side">
    <div class="list" role="list">
      {#each all as a, i (a.id)}
        <div class="card row rise" class:on={chosen === a} class:off={!a.on} role="listitem" style:--d="{Math.min(i, 8) * 30}ms" animate:flip={{ duration: 240 }}>
          <button class="open" aria-current={chosen === a ? "true" : undefined} onclick={() => pick(a)}>
            <span class="time">{a.time}</span>
            <span class="words"><b>{a.name}</b><span>{a.skip ? `${lineOf(a, Date.now())}, one is skipped` : lineOf(a, Date.now())}{a.before ? ` · ${a.before} before` : ""}</span></span>
          </button>
          <Switch on={a.on} label="{a.name}, {a.time}" onchange={(on) => turn(a, on)} />
        </div>
      {/each}
      {#if all.length || phone.current}<button class="new" class:on={draft.fresh} onclick={() => make()}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3.5v9M3.5 8h9" /></svg>New alarm</button>{/if}
    </div>

    <div class="card opts">
      <div class="opt"><span>Ring when the sound is off</span><Switch on={prefs.alarmLoud} label="Ring when the sound is off" onchange={(on) => setPref("alarmLoud", on)} /></div>
      <div class="opt"><span>Stay awake when plugged in</span><Switch on={prefs.alarmAwake} label="Stay awake when plugged in" onchange={(on) => setPref("alarmAwake", on)} /></div>
      <p>{#if alarms.data && !alarms.data.rings}<b>Life OS is not running in the background, so nothing rings.</b> Start Life OS again.{:else}Keep the laptop plugged in with the lid open. On battery, with the lid shut or switched off, an alarm can stay silent.{/if}</p>
    </div>
  </div>

  {#if open}
    <section class="card ed rise" style="--d: 60ms" data-tell="Rings a few times before the time you set" aria-label={chosen ? chosen.name : "New alarm"}>
      {#if phone.current}<button class="btn sm back" onclick={() => shut()}>All alarms</button>{/if}
      {#key chosen?.id ?? "new"}<div in:fade={{ duration: 160 }}><Editor bind:want={shown} alarm={chosen} {changed} onsave={done} oncancel={() => { if (draft.fresh || phone.current) shut(); else { draft.want = null; shown = from; } }} ondelete={drop} /></div>{/key}
    </section>
  {:else if !phone.current}
    <section class="card ed none rise" style="--d: 60ms"><p>No alarm yet.</p><button class="btn pri" onclick={() => make()}>New alarm</button></section>
  {/if}
</div>
{#if next && phone.current && !open}<p class="next">Next ring {until(next.next!, Date.now())}</p>{/if}

<style>
  .two { display: grid; grid-template-columns: minmax(300px, 5fr) minmax(0, 7fr); gap: var(--between, 24px); align-items: start; }
  .side { display: grid; gap: var(--between, 24px); }
  .list { display: grid; gap: 10px; }
  .row { position: relative; display: flex; align-items: center; gap: 12px; padding: 0 18px 0 0; }
  .row::after { content: ""; position: absolute; inset: 0; border-radius: inherit; box-shadow: inset 0 0 0 2px var(--accent); opacity: 0; pointer-events: none; transition: opacity 160ms var(--ease-out); }
  .row.on::after { opacity: 1; }
  .open { display: flex; flex: 1; align-items: center; gap: 16px; min-width: 0; min-height: 84px; padding: 10px 0 10px 20px; border-radius: 20px; text-align: left; color: inherit; }
  .time { min-width: 2.3em; font: 400 50px/1 var(--serif-clock); font-size-adjust: none; font-variant-numeric: tabular-nums; letter-spacing: -0.02em; transition: opacity 160ms var(--ease-out); }
  .words { display: grid; min-width: 0; line-height: 1.35; transition: opacity 160ms var(--ease-out); }
  .words b { font-size: 17px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .words span { font-size: 14px; color: var(--ink-soft); }
  .off .time { opacity: 0.6; } .off .words { opacity: 0.7; }
  .new { display: flex; align-items: center; justify-content: center; gap: 8px; min-height: 60px; border: 1.5px dashed color-mix(in oklab, var(--ink) 26%, transparent); border-radius: 20px; font-weight: 700; color: var(--ink-soft); transition: color 140ms var(--ease-out), border-color 140ms var(--ease-out); }
  .new svg { width: 16px; fill: none; stroke: currentColor; stroke-width: 1.9; stroke-linecap: round; }
  .new.on { color: var(--accent); border-color: var(--accent); }
  .opts { display: grid; gap: 4px; padding: 14px 18px; }
  .opt { display: flex; align-items: center; justify-content: space-between; gap: 12px; min-height: 40px; font-weight: 600; }
  .opts p { margin: 6px 0 0; font-size: 13.5px; line-height: 1.45; color: var(--ink-soft); }
  .opts p b { color: var(--ink); }
  .ed { padding: 18px 28px 24px; }
  .none { display: grid; place-items: center; align-content: center; gap: 12px; min-height: 340px; }
  .none p { margin: 0; font-size: 17px; }
  .back { margin-bottom: 4px; }
  .next { margin: 14px 4px 0; text-align: center; color: var(--ink-soft); }
  @container clock (max-width: 760px) { .two { grid-template-columns: minmax(0, 1fr); } .ed { order: -1; } } /* the open one on top, or a press on the list would change what is out of sight */
  @media (hover: hover) and (pointer: fine) { .new:hover { color: var(--accent); border-color: var(--accent); } }
  @media (max-width: 720px) {
    .two { grid-template-columns: minmax(0, 1fr); gap: 14px; }
    .two.alone .side { display: none; }
    .ed { padding: 12px 16px 16px; }
    .open { gap: 12px; padding-left: 16px; } .time { font-size: 44px; } .row { gap: 8px; padding-right: 14px; }
    .opt { min-height: 44px; }
  }
</style>
