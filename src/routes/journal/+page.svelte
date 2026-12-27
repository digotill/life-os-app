<!-- Journal: how was today? One Markdown file per day in journal\. The writing comes first, the days before stand beside it, the numbers after it.
     An earlier day is only to read (LookBack.svelte). Until 04:00 the day before can still be written. -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { fly } from "svelte/transition";
  import HeadArt from "$lib/art/HeadArt.svelte";
  import { clock } from "$lib/clock.svelte";
  import { fmtDate } from "$lib/fmt";
  import { sinceSeen } from "$lib/life/life-logic";
  import Days from "$lib/mind/Days.svelte";
  import { Keeper } from "$lib/mind/keep.svelte";
  import { dayText } from "$lib/mind/kinds";
  import { writable } from "$lib/mind/look-logic";
  import LookBack from "$lib/mind/LookBack.svelte";
  import { journalList, type Past } from "$lib/mind/mind";
  import { pastOf, prompt, wordsInMonth } from "$lib/mind/mind-logic";
  import { recapOpen } from "$lib/mind/recap-logic";
  import SaveLine from "$lib/mind/SaveLine.svelte";
  import { afterSwap } from "$lib/motion";
  import { phone } from "$lib/phone";
  import { between, parse, plus, ymd } from "$lib/plan-logic";
  import { remember, sameOr } from "$lib/remember";
  import { cursorAt } from "$lib/shell/find";
  import { opensAt, opensOnNew } from "$lib/shell/new.svelte";
  import Problem from "$lib/ui/Problem.svelte";
  import Columns from "$lib/viz/Columns.svelte";
  import { closes } from "$lib/shell/first.svelte";

  let today = $state(ymd(new Date()));
  let date = $state(ymd(new Date()));
  let text = $state("");
  let grateful = $state(["", "", ""]);
  const kept: { past?: Past[]; whole?: boolean } = remember("journal", () => ({ past, whole }));
  let past: Past[] = $state.raw(kept.past ?? []); // newest first
  let whole = $state(kept.whole ?? false); // `past` holds every day, not only the last weeks
  let problem = $state("");
  let recap = $state(recapOpen(new Date())); // Saturday evening to Monday noon
  let stands = $state(false); // the page has moved in: the bars are built then, and grow in the room kept for them
  afterSwap().then(() => (stands = true));
  let turn = $state(0); // another question

  let reading = $state(true); // the boxes stay locked until the day's text has arrived
  let onToday = true; // it was opened on today: past midnight it goes along, but never from under a sentence
  let want = "", dir = $state(-1); // which way the page was turned
  let found = $state(""); // the line of an earlier day that the search found
  const put = (d: string, v: { text: string; grateful: string[] }) => { past = sameOr(past, [...past.filter((p) => p.date !== d), ...pastOf(d, v)].sort((a, b) => b.date.localeCompare(a.date))); };
  const day = new Keeper(dayText, () => ({ text, grateful: [...grateful] }), (v) => { text = v.text; grateful = [...v.grateful]; }, {
    after: (v) => put(date, v), // the list follows what was just saved, so no file is read again for it
  });

  /** Another day did not come: the one that shows stays. */
  const stays = () => { want = date; onToday = date === today; reading = false; };
  async function open(d: string, line = "") {
    want = d;
    onToday = d === ymd(new Date());
    reading = true;
    if (!(await day.flush())) { if (want === d) stays(); return; }
    try {
      await day.ready;
      const now = await dayText.read(d);
      if (want !== d) return;
      dir = d < date ? -1 : 1;
      found = line;
      date = d;
      day.open(d, now!);
      problem = "";
    } catch (e) {
      if (want !== d) return;
      problem = String(e);
      if (day.id === undefined) return; // no day is open yet: the boxes stay locked, for words typed now would go nowhere
      return stays();
    }
    if (want === d) reading = false;
  }
  // The first read failed: it is tried again until it works.
  $effect(() => {
    if (!problem || day.id !== undefined) return;
    const t = setInterval(() => open(want), 5000);
    return () => clearInterval(t);
  });
  /** From the list: that day on top, and the cursor at the line that was found. */
  async function pick(d: string, line?: string) {
    await open(d, line);
    document.querySelector(".main")?.scrollTo({ top: 0 });
    if (line && date === d && canWrite && !phone.current) cursorAt(line);
  }
  // From + New: today's entry, with the cursor in the text once it has loaded.
  let wantFocus = $state(false);
  opensOnNew(() => { wantFocus = true; if (date !== ymd(new Date())) open(ymd(new Date())); });
  $effect(() => { if (wantFocus && !reading) { wantFocus = false; tick().then(() => document.querySelector<HTMLElement>("textarea[aria-label='Journal entry']")?.focus()); } });
  opensAt("day", (d) => open(d));

  /** The last weeks first: they fill the page. A phone away from the laptop may only have kept the whole list. */
  const from = $derived(plus(`${today.slice(0, 7)}-01`, -31));
  async function load() {
    today = ymd(new Date());
    recap = recapOpen(new Date());
    if (onToday && want !== today && !document.activeElement?.matches(".diary :is(textarea, input)")) open(today);
    try { const got = await journalList(from).catch(() => journalList()); past = sameOr(past, [...got.filter((p) => p.date >= from), ...past.filter((p) => p.date < from)]); } catch (e) { problem = String(e); }
  }
  // Then all the years, quietly. A day saved while they were read is newer than what came back.
  open(ymd(new Date()));
  closes(() => date !== ymd(new Date()), () => open(ymd(new Date())));
  load().then(async () => {
    try { const got = await journalList(); past = sameOr(past, [...past.filter((p) => p.date >= from), ...got.filter((p) => p.date < from)]); whole = true; } catch (e) { problem = String(e); }
  });
  $effect(() => {
    // Looked at again: the last days are read again, and the open one follows its file while nothing is typed in it.
    const f = () => { load(); if (!reading) day.look().catch(() => {}); };
    window.addEventListener("focus", f);
    return () => window.removeEventListener("focus", f);
  });

  const long = $derived(fmtDate(parse(date), { weekday: "long", day: "numeric", month: "long", ...(date.slice(0, 4) === today.slice(0, 4) ? {} : { year: "numeric" }) }));
  const back = $derived(between(date, today));
  const ago = $derived(back === 1 ? "Yesterday" : back < 0 ? "Not here yet" : sinceSeen(date, today).slice(2) || `${back} days ago`);
  const canWrite = $derived(writable(date, clock()));
  $effect(() => { if (!canWrite && onToday) untrack(load); }); // a window left open with the cursor in the text: the morning has the new day
  const late = $derived(date === today && writable(plus(today, -1), clock())); // after midnight, before the morning
  const words = $derived(wordsInMonth(past, today));
  const counts = $derived(new Map(past.map((p) => [p.date, p.words])));
  const last = $derived.by(() => { const n = phone.current ? 14 : 28; return Array.from({ length: n }, (_, i) => plus(today, i - n + 1)); });
</script>

<header class="page-head">
  <div><h1 class="page-title rise">Journal</h1></div>
  <div class="acts rise" style="--d: 40ms">
    {#if recap}<a class="btn" href="/journal/reset">Open Sunday reset</a>{/if}
    {#if date !== today}<button class="btn" onclick={() => open(today)}>Back to today</button>
    {:else if late}<button class="btn" onclick={() => open(plus(today, -1))}>Write yesterday</button>{/if}
    <button class="btn round" aria-label="Previous day" onclick={() => open(plus(date, -1))}><svg viewBox="0 0 16 16"><path d="M10 3.5L5.5 8l4.5 4.5" /></svg></button>
    <button class="btn round" aria-label="Next day" disabled={date >= today} onclick={() => open(plus(date, 1))}><svg viewBox="0 0 16 16"><path d="M6 3.5L10.5 8 6 12.5" /></svg></button>
  </div>
  {#if !whole || past.length}<HeadArt name="empty/journal" />{/if}
</header>

<Problem text={day.problem || problem} drop={day.problem ? day.drop : undefined} />

<div class="grid">
  {#if !canWrite}<div class="diary read"><LookBack {date} {text} {grateful} {ago} {dir} {found} /></div>
  {:else}<section class="card diary rise" data-tell="Write about the day; it saves itself.">
    <!-- Another day has its name in the place of the question, so nothing below moves, and it is clear where the words go. -->
    <p class="when">{date === today ? long : back === 1 ? "Yesterday, open until 04:00" : ago}</p>
    {#if date === today}
      <button class="ask" onclick={() => turn++} aria-label="{prompt(date, turn)} Press for another question.">{#key turn}<span in:fly={{ y: 8, duration: 180 }}>{prompt(date, turn)}</span>{/key}</button>
    {:else}<h2 class="ask">{long}</h2>{/if}
    <textarea data-at bind:value={text} disabled={reading} oninput={() => day.edit()} onblur={() => day.flush()} aria-label="Journal entry" placeholder={reading ? "" : "Start anywhere. One line is enough."}></textarea>
    <div class="thanks">
      <h2>Grateful for</h2>
      <ol>
        {#each grateful as _, i}
          <li><input data-prose data-at bind:value={grateful[i]} disabled={reading} oninput={() => day.edit()} onblur={() => day.flush()} aria-label="Grateful for {i + 1}" placeholder={["Something small", "Someone", "Anything"][i]} /></li>
        {/each}
      </ol>
      <SaveLine of={day} />
    </div>
  </section>{/if}

  <div class="before pane bare rise" style="--d: 60ms"><Days {past} {date} {today} {whole} onopen={pick} /></div>

  {#if past.length && canWrite}
    <section class="nums pane bare rise" style="--d: 90ms" aria-label="Numbers" data-tell="Your days and words, counted.">
      <p><b class:wait={!whole}>{whole ? past.length.toLocaleString("en-GB") : "\u00a0"}</b>{past.length === 1 && whole ? "day" : "days"} written</p>
      <p><b>{words.toLocaleString("en-GB")}</b>{words === 1 ? "word" : "words"} in {fmtDate(parse(today), { month: "long" })}</p>
      <div class="bars">{#if stands}<Columns id="journal" height={44} cols={last.map((d, i) => ({ value: counts.get(d) ?? 0, hi: d === today, label: (last.length - 1 - i) % 7 ? "" : String(parse(d).getDate()), tip: fmtDate(parse(d), { weekday: "short", day: "numeric", month: "short" }) + (counts.get(d) ? `: ${counts.get(d)} words` : "") }))} />{/if}</div>
    </section>
  {/if}
</div>

<style>
  .round { width: 36px; padding: 0; }
  .round:disabled { opacity: 0.4; }
  .grid { display: grid; grid-template: "diary before" auto "nums before" 1fr / minmax(0, 1.75fr) minmax(0, 1fr); gap: var(--between, 24px) var(--between, 36px); align-items: start; }
  .diary { grid-area: diary; padding: 22px 30px 16px; container-type: inline-size; }
  .read { grid-row: 1 / -1; padding: 0; }
  .before { grid-area: before; min-width: 0; }
  .nums { grid-area: nums; }
  .when { margin: 0; font-size: 16px; color: var(--ink-soft); }
  .ask { display: block; width: 100%; min-height: 44px; margin: 2px 0 10px; padding: 0; text-align: left; font-family: var(--serif); font-size-adjust: none; font-style: italic; font-weight: 400; font-size: clamp(30px, 6cqi, 38px); line-height: 1.08; text-wrap: balance; color: var(--accent); letter-spacing: 0; }
  .ask span { display: block; }
  button.ask { border-radius: 10px; transition: transform 130ms var(--ease-out); transform-origin: 0 50%; }
  button.ask:active { transform: scale(0.985); }
  textarea { display: block; width: 100%; min-height: 176px; padding: 0 0 12px; border: 0; background: none; font-size: 19px; line-height: 1.6; }
  textarea:focus-visible { outline: none; } /* the caret says where you are, as in Notes */
  .thanks { padding-top: 12px; border-top: 1px solid var(--card-line); }
  .thanks h2 { margin: 0; font-size: 21px; font-weight: 700; letter-spacing: -0.01em; }
  ol { margin: 0; padding: 0; list-style: none; counter-reset: g; }
  li { counter-increment: g; display: flex; align-items: center; gap: 12px; }
  li::before { content: counter(g); flex: none; width: 30px; height: 30px; border-radius: 50%; display: grid; place-items: center; background: var(--gold-soft); font-family: var(--serif); font-size-adjust: none; font-size: 17px; }
  input { flex: 1; min-width: 0; min-height: 44px; padding: 0 2px; border: 0; border-bottom: 1px solid transparent; border-radius: 0; background: none; font-size: 17px; }
  input:focus-visible { outline: none; border-color: var(--accent); }
  .nums { display: flex; flex-wrap: wrap; align-items: flex-end; gap: 14px 34px; padding: 0 30px; }
  .nums p { margin: 0; color: var(--ink-soft); }
  .nums b { display: block; font-family: var(--serif); font-size-adjust: none; font-weight: 400; font-size: 34px; line-height: 1.1; color: var(--ink); font-variant-numeric: tabular-nums; }
  .nums .wait { width: 2.2em; border-radius: 10px; background: color-mix(in oklab, var(--ink) 9%, transparent); }
  .bars { flex: 1 1 260px; min-width: 0; height: 66px; }
  @media (max-width: 980px) { .grid { grid-template: "diary" "before" "nums" / minmax(0, 1fr); } .read { grid-row: auto; } }
  @media (max-width: 720px) {
    .round { width: 44px; }
    .page-head > div:first-child { flex-basis: auto; } /* the arrows stand beside the short title */
    .diary:not(.read) { padding: 16px 18px 12px; }
    .ask { min-height: 66px; }
    textarea { min-height: 140px; font-size: 18px; }
    .nums { padding: 0 4px; }
  }
</style>
