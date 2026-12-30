<!-- Sunday reset: one step at a time, a look back, and below them the week in numbers. The review is in reset\<Sunday>.md, the steps every week starts from are in reset.md, edited here with Edit list. -->
<script lang="ts">
  import { flip } from "svelte/animate";
  import { fly } from "svelte/transition";
  import Art from "$lib/art/Art.svelte";
  import HeadArt from "$lib/art/HeadArt.svelte";
  import { fmtDate } from "$lib/fmt";
  import ListEditor from "$lib/ListEditor.svelte";
  import { Keeper } from "$lib/mind/keep.svelte";
  import { weekText } from "$lib/mind/kinds";
  import { resetRead, resetTick, resetStepAdd, resetStepRename, resetStepRemove, type Reset } from "$lib/mind/mind";
  import { isBigThree, placeOf, resetWhen, sundayOf, threeOf, withLine } from "$lib/mind/mind-logic";
  import { recapSunday } from "$lib/mind/recap-logic";
  import Recap from "$lib/mind/Recap.svelte";
  import SaveLine from "$lib/mind/SaveLine.svelte";
  import { AREAS } from "$lib/nav";
  import { ymd, plus, parse } from "$lib/plan-logic";
  import { isOff } from "$lib/prefs-logic";
  import { prefs } from "$lib/prefs.svelte";
  import TaskRow from "$lib/TaskRow.svelte";
  import Problem from "$lib/ui/Problem.svelte";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import Strip from "$lib/viz/Strip.svelte";
  import { closes } from "$lib/shell/first.svelte";

  let now = $state(ymd(new Date()));
  let sunday = $state(recapSunday(new Date()));
  let week = recapSunday(new Date()); // the week it opened on
  let r = $state<Reset>({ checklist: [], wins: "", hard: "", next: "", mtime: 0, steps: [] });
  let listing = $state(false); // editing the steps in reset.md
  // A step change reloads the week, so the checklist shows it at once. Typed review text is kept.
  const after = (job: Promise<unknown>) => job.then(() => load());
  let set = $state<string[]>([]); // the big three that the reset before this one set for this week
  let weeks = $state<number[]>([]); // the share of the checklist done in each of the 8 weeks to the one shown, oldest first
  let problem = $state("");
  let loaded = $state(false);
  let reading = $state(true); // the boxes stay locked until the week's text has arrived

  const text = new Keeper(weekText, () => ({ wins: r.wins, hard: r.hard, next: r.next }), (v) => { r = { ...r, ...v }; });

  async function load() {
    now = ymd(new Date());
    const s = sunday;
    try {
      await text.ready;
      const [got, last] = await Promise.all([resetRead(s), resetRead(plus(s, -7)).catch(() => null)]);
      if (s !== sunday) return; // the week changed while reading
      const there = { v: { wins: got.wins, hard: got.hard, next: got.next }, mtime: got.mtime };
      r = { ...got, wins: r.wins, hard: r.hard, next: r.next };
      if (text.id !== s) text.open(s, there);
      else await text.look(async () => there); // typed text is never replaced
      set = last ? threeOf(last.next).map((l) => l.trim()).filter(Boolean) : [];
      reading = false;
      problem = "";
    } catch (e) {
      if (s !== sunday) return;
      problem = String(e);
      if (text.id !== undefined && text.id !== s) { sunday = text.id; reading = false; } // that week did not come: the one that shows keeps its own date
    }
    loaded = true;
    try {
      const all = await Promise.all(Array.from({ length: 8 }, (_, i) => resetRead(plus(s, (i - 7) * 7))));
      if (s === sunday) weeks = all.map((x) => (x.checklist.length ? x.checklist.filter((t) => t.done).length / x.checklist.length : 0));
    } catch {}
  }
  load();
  $effect(() => {
    // A window left open for days: the reset of its week is over, so the week of now shows. One he looked up stays, and so does a text with the cursor in it.
    const f = () => {
      const due = recapSunday(new Date()), over = sunday === week && ymd(new Date()) > plus(sunday, 1);
      if (over && !document.activeElement?.matches(".back textarea")) go(due).then(() => (week = sunday)); else load();
    };
    window.addEventListener("focus", f);
    return () => window.removeEventListener("focus", f);
  });

  async function go(to: string) {
    reading = true;
    if (!(await text.flush())) { reading = false; return; }
    sunday = to;
    load();
  }
  closes(() => listing || sunday !== recapSunday(new Date()), () => { listing = false; return go(recapSunday(new Date())); });
  async function toggle(name: string) {
    const t = r.checklist.find((x) => x.text === name)!;
    t.done = !t.done; // shows at once; a failed write reloads the file's truth
    // After a text save that failed, the tick would hide why.
    if (!(await text.flush())) { t.done = !t.done; return; }
    try { await resetTick(sunday, name, t.done); problem = ""; if (weeks.length === 8) weeks = weeks.with(7, done / r.checklist.length); } catch (e) { await load(); problem = String(e); }
  }

  /** Done on the card. The next step comes under the same button, so the second half of a double press is not for it. */
  let pressed = -1e4;
  function next(e: MouseEvent, name: string) { if (e.timeStamp - pressed > 350) { pressed = e.timeStamp; toggle(name); } }

  const done = $derived(r.checklist.filter((t) => t.done).length);
  const open = $derived(sunday >= recapSunday(new Date())); // not a week of long ago
  const step = $derived(r.checklist.find((t) => !t.done)?.text);
  const place = $derived.by(() => { const p = step && placeOf(step); return p && !isOff(AREAS, prefs.hidden, p.href) ? p : undefined; });
  // The step on the card is not in the list; what is done goes to its end.
  const rest = $derived([...r.checklist.filter((t) => !t.done && (!open || t.text !== step)), ...r.checklist.filter((t) => t.done)]);
  const lines = $derived(threeOf(r.next)), inCard = $derived(open && !!step && isBigThree(step)); // the big three stand in one place: in the card while their step is there
  const label = (d: string) => fmtDate(parse(d), { day: "numeric", month: "long" });
  const wk = (i: number) => label(plus(sunday, (i - 7) * 7));
  const fields: [string, "wins" | "hard", string][] = [["What went well?", "wins", "What went better than you hoped this week?"], ["What was hard?", "hard", "It may stay short"]];
</script>

{#snippet three()}
  <ol class="three">
    {#each lines as l, i (i)}<li><input class="field" data-prose value={l} disabled={reading} aria-label="Big three, {i + 1}" placeholder={["What matters most?", "What else?", "And one more"][i]} autocomplete="off"
      oninput={(e) => { r.next = withLine(r.next, i, e.currentTarget.value); text.edit(); }} onblur={() => text.flush()} onkeydown={(e) => { if (e.key !== "Enter" || e.isComposing) return; e.preventDefault(); const next = e.currentTarget.closest("li")?.nextElementSibling?.querySelector("input"); if (next) next.focus(); else e.currentTarget.blur(); }} /></li>{/each}
  </ol>
{/snippet}

<header class="page-head">
  <div>
    <h1 class="page-title rise">Sunday reset</h1>
    <p class="page-sub rise" style="--d: 40ms">{resetWhen(sunday, now) || `The week that ended on Sunday ${label(sunday)}.`}</p>
  </div>
  <div class="acts rise" style="--d: 40ms">
    <button class="btn round" aria-label="Previous week" onclick={() => go(plus(sunday, -7))}><svg viewBox="0 0 16 16"><path d="M10 3.5L5.5 8l4.5 4.5" /></svg></button>
    <button class="btn round" aria-label="Next week" disabled={sunday >= sundayOf(now)} onclick={() => go(plus(sunday, 7))}><svg viewBox="0 0 16 16"><path d="M6 3.5L10.5 8 6 12.5" /></svg></button>
  </div>
  {#if !loaded || r.checklist.length}<HeadArt name="empty/reset" />{/if}
</header>

<Problem text={text.problem || problem} drop={text.problem ? text.drop : undefined} />

<div class="two">
  <section aria-label="Steps">
    {#if loaded && !r.checklist.length && !listing}
      <div class="card none"><Art name="empty/reset" width={200} /><p>The list is empty. Add the first step.</p><button class="btn pri" onclick={() => (listing = true)}>Add steps</button></div>
    {:else if !loaded || open}
      <div class="card fill now rise">
        {#if !loaded}<Skeleton lines={3} h={132} />
        {:else}
          {#key step}
            <div in:fly={{ y: 10, duration: 200 }}>
              <p class="lab">{!step ? "Every step is done" : done ? "Next" : "First"}</p>
              <h2>{step ?? "Nothing left to do"}</h2>
              {#if inCard}{@render three()}{/if}
              {#if step}
                <p class="acts"><button class="btn white" onclick={(e) => next(e, step)}>Done</button>{#if place}<a class="btn ghost" href={place.href}>Open {place.name}</a>{/if}</p>
              {/if}
            </div>
          {/key}
        {/if}
      </div>
    {/if}
    {#if r.checklist.length || listing}
      <div class="pane bare">
      <div class="head">
        <h2>{#if !open}Steps{:else if step}After that{:else}Done{/if}</h2>
        <button class="btn sm" aria-pressed={listing} onclick={() => (listing = !listing)}>{listing ? "Close" : "Edit list"}</button>
      </div>
      {#if listing}
        <p class="soft">Every week starts from these steps. Ticks stay with their week.</p>
        <ListEditor items={r.steps} what="Step" placeholder="Add a step, like Water the plants" onadd={(t) => after(resetStepAdd(t))} onrename={(o, t) => after(resetStepRename(o, t))} onremove={(t) => after(resetStepRemove(t))} />
      {:else}
        <div class="rows">
          {#each rest as t (t.text)}
            <div animate:flip={{ duration: 240 }}><TaskRow full it={{ line: 0, raw: "", text: t.text, done: t.done, date: null }} today={now} ontoggle={() => toggle(t.text)} /></div>
          {/each}
        </div>
        <p class="soft">{done} of {r.checklist.length} done</p>
      {/if}
      </div>
    {/if}
  </section>

  <section class="back pane bare rise" style="--d: 60ms">
    {#if set.length}<p class="set">Your big three for this week: {set.join(" · ")}</p>{/if}
    <h2>Look back</h2>
    {#each fields as [name, key, ph]}
      <label><b>{name}</b><textarea aria-label={name} bind:value={r[key]} disabled={reading} oninput={() => text.edit()} onblur={() => text.flush()} rows="2" placeholder={reading ? "" : ph}></textarea></label>
    {/each}
    {#if !inCard}<div class="big"><b>The big three for next week</b>{@render three()}</div>{/if}
    <SaveLine of={text} />
  </section>
</div>

<Recap {sunday}>
  {#if weeks.some(Boolean)}
    <div><h3>The last 8 weeks</h3><Strip values={weeks} titles={weeks.map((w, i) => `Week to ${wk(i)}${w ? `: ${Math.round(w * 100)}% done` : ""}`)} today={7} label="Steps done in the last 8 weeks" /></div>
  {/if}
</Recap>

<style>
  .round { width: 36px; padding: 0; }
  .round:disabled { opacity: 0.4; }
  .two { display: grid; grid-template-columns: minmax(0, 1.2fr) minmax(0, 1fr); gap: var(--between, 36px); align-items: start; }
  section { min-width: 0; }
  h2 { margin: 0; font-size: 21px; font-weight: 700; letter-spacing: -0.01em; }
  .back h2 { margin-bottom: 10px; }
  .set { margin: 0 0 10px; font-size: 15px; line-height: 1.45; color: var(--ink-soft); overflow-wrap: anywhere; text-wrap: pretty; }
  .now { margin-bottom: 14px; min-height: 184px; overflow: clip; padding: 22px 28px 24px; } /* a step that goes fades out inside its card, also when the next one is shorter */
  .now .lab { margin: 0; font-weight: 600; color: var(--fill-label); }
  .now h2 { margin: 2px 0 18px; font-family: var(--serif); font-size-adjust: none; font-style: italic; font-weight: 400; font-size: 42px; line-height: 1.04; letter-spacing: 0; overflow-wrap: anywhere; }
  .now .acts { display: flex; flex-wrap: wrap; gap: 8px; margin: 0; }
  .white { background: var(--accent-ink); border-color: transparent; color: var(--accent); box-shadow: none; }
  .ghost { background: none; border-color: color-mix(in srgb, currentColor 45%, transparent); color: inherit; box-shadow: none; }
  @media (hover: hover) and (pointer: fine) {
    .white:hover:hover { background: color-mix(in srgb, var(--accent-ink) 90%, var(--accent)); }
    .ghost:hover:hover { background: color-mix(in srgb, currentColor 14%, transparent); }
  }
  .head { display: flex; align-items: center; justify-content: space-between; min-height: 36px; margin: 0 0 2px; }
  .rows > div { border-bottom: 1px solid var(--card-line); }
  .rows > div:last-child { border: 0; }
  .soft { margin: 8px 0 10px; color: var(--ink-soft); }
  label { display: block; margin-bottom: 14px; }
  textarea { display: block; width: 100%; min-height: 72px; margin-top: 6px; padding: 11px 16px; border: 1px solid var(--glass-edge); border-radius: 16px; background: var(--glass-see) var(--glass); line-height: 1.5; }
  textarea:focus-visible { outline-offset: 0; }
  .three { display: grid; gap: 6px; margin: 6px 0 14px; padding: 0; list-style: none; }
  .now .three { max-width: 520px; margin: 0 0 16px; }
  .three input { width: 100%; min-height: 42px; }
  .none { display: grid; justify-items: center; gap: 14px; padding: 20px 12px; text-align: center; }
  .none p { margin: 0; color: var(--ink-soft); }
  @media (max-width: 900px) { .two { grid-template-columns: minmax(0, 1fr); gap: 28px; } }
  @media (max-width: 720px) {
    .round { width: 44px; }
    .three input { min-height: 44px; font-size: 16px; }
    .page-head > div:first-child { flex-basis: 0; } /* the arrows stand beside the short title */
    .now { min-height: 160px; padding: 16px 18px 18px; }
    .now h2 { font-size: 34px; }
  }
</style>
