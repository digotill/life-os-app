<!-- Journal: how was today? One Markdown file per day in journal\. The writing comes first, this day in other years and the days before stand beside it.
     An earlier day is a page to read (LookBack.svelte), and a press on its words opens it. What the day held stands below it, also below the box of today (DayBits.svelte). Until 04:00 the day before can still be written. -->
<script lang="ts">
  import { tick, untrack, type ComponentProps } from "svelte";
  import { fly } from "svelte/transition";
  import HeadArt from "$lib/art/HeadArt.svelte";
  import { clock } from "$lib/clock.svelte";
  import { fmtDate } from "$lib/fmt";
  import { sinceSeen } from "$lib/life/life-logic";
  import { yearsAgo } from "$lib/life/years";
  import DayBits from "$lib/mind/DayBits.svelte";
  import Days from "$lib/mind/Days.svelte";
  import { Keeper } from "$lib/mind/keep.svelte";
  import { dayText } from "$lib/mind/kinds";
  import { writable } from "$lib/mind/look-logic";
  import OtherYears from "$lib/mind/OtherYears.svelte";
  import LookBack from "$lib/mind/LookBack.svelte";
  import { journalList, type Past } from "$lib/mind/mind";
  import { pastOf, prompt } from "$lib/mind/mind-logic";
  import { recapOpen } from "$lib/mind/recap-logic";
  import SaveLine from "$lib/mind/SaveLine.svelte";
  import { phone } from "$lib/phone";
  import { between, parse, plus, ymd } from "$lib/plan-logic";
  import { remember, sameOr } from "$lib/remember";
  import { cursorAt } from "$lib/shell/find";
  import { opensAt, opensOnNew } from "$lib/shell/new.svelte";
  import Problem from "$lib/ui/Problem.svelte";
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
  let turn = $state(0); // another question

  let reading = $state(true); // the boxes stay locked until the day's text has arrived
  let within = $state(false); // the cursor is in the day: at 04:00 the boxes stay under it until it goes, also from the text to a line under it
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
    within = false; // locked boxes let go of the cursor, and not every one says so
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
    const t = setInterval(() => { open(want); lists(); }, 5000);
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
    try { const got = await journalList(from).catch(() => journalList()); past = sameOr(past, [...got.filter((p) => p.date >= from), ...past.filter((p) => p.date < from)]); if (day.id !== undefined) problem = ""; } catch (e) { problem = String(e); }
  }
  const lists = () => load().then(() => { if (!whole) return years(); });
  // Then all the years, quietly. A day saved while they were read is newer than what came back.
  open(ymd(new Date()));
  closes(() => date !== ymd(new Date()), () => open(ymd(new Date())));
  async function years() {
    try {
      const got = await journalList();
      past = sameOr(past, [...past.filter((p) => p.date >= from), ...got.filter((p) => p.date < from)]);
      whole = true;
      if (day.id !== undefined) problem = "";
    } catch (e) { problem = String(e); }
  }
  lists();
  $effect(() => {
    // Looked at again: the last days are read again, and the open one follows its file while nothing is typed in it.
    const f = () => { lists(); if (!reading) day.look().catch(() => {}); };
    window.addEventListener("focus", f);
    return () => window.removeEventListener("focus", f);
  });

  const long = $derived(fmtDate(parse(date), { weekday: "long", day: "numeric", month: "long", ...(date.slice(0, 4) === today.slice(0, 4) ? {} : { year: "numeric" }) }));
  const back = $derived(between(date, today));
  const ago = $derived(back === 1 ? "Yesterday" : back < 0 ? "Not here yet" : yearsAgo(date, today) ?? (sinceSeen(date, today).slice(2) || `${back} days ago`));
  let mending = $state(""); // an earlier day that is open to change, by its button
  const canWrite = $derived(within || writable(date, clock()) || mending === date);
  $effect(() => { if (!canWrite && onToday) untrack(load); }); // a window left open with the cursor in the text: the morning has the new day
  let held = $state.raw<ComponentProps<typeof DayBits>["got"]>(); // what the day held besides its words
  let diary = $state<HTMLElement>();
  const empty = $derived(!text.trim() && !grateful.some((g) => g.trim()));
  /** Opens an earlier day, with the cursor where the words were pressed: at a place of the text, or of one line of thanks. */
  async function write(at = text.length, thanks?: number) {
    mending = date;
    await tick();
    const el = diary?.querySelectorAll<HTMLInputElement | HTMLTextAreaElement>("textarea, input")[thanks === undefined ? 0 : thanks + 1];
    el?.focus();
    el?.setSelectionRange(at, at);
  }
  const late = $derived(date === today && writable(plus(today, -1), clock())); // after midnight, before the morning
</script>

<header class="page-head">
  <div><h1 class="page-title rise">Journal</h1></div>
  <div class="acts rise" style="--d: 40ms">
    {#if recap}<a class="btn" href="/journal/reset">Open Sunday reset</a>{/if}
    {#if !canWrite && !reading && empty}<button class="btn" onclick={() => write()}>Write this day</button>
    {:else if mending === date && !writable(date, clock())}<button class="btn pri" onclick={async () => { if (await day.flush()) mending = ""; }}>Done</button>{/if}
    {#if date !== today}<button class="btn" onclick={() => open(today)}>Back to today</button>
    {:else if late}<button class="btn" onclick={() => open(plus(today, -1))}>Write yesterday</button>{/if}
    <button class="btn round" aria-label="Previous day" onclick={() => open(plus(date, -1))}><svg viewBox="0 0 16 16"><path d="M10 3.5L5.5 8l4.5 4.5" /></svg></button>
    <button class="btn round" aria-label="Next day" disabled={date >= today} onclick={() => open(plus(date, 1))}><svg viewBox="0 0 16 16"><path d="M6 3.5L10.5 8 6 12.5" /></svg></button>
  </div>
  {#if !whole || past.length}<HeadArt name="empty/journal" />{/if}
</header>

<Problem text={day.problem || problem} drop={day.problem ? day.drop : undefined} />

<div class="grid" class:now={date === today}>
  {#if !canWrite}<div class="diary read"><LookBack {date} {text} {grateful} {ago} {dir} {found} p={held?.date === date ? held.p : undefined} onwrite={(at, g) => { if (!reading) void write(at, g); }} /></div>
  {:else}<section class="card diary rise" bind:this={diary} onfocusin={() => (within = true)} onfocusout={(e) => (within = e.currentTarget.contains(e.relatedTarget as Node | null))}>
    <!-- Another day has its name in the place of the question, so nothing below moves, and it is clear where the words go. -->
    <p class="when">{date === today ? long : back === 1 && writable(date, clock()) ? "Yesterday, open until 04:00" : ago}</p>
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

  <div class="bits"><DayBits {date} waits={!canWrite} bind:got={held} /></div>
  <div class="before"><OtherYears {past} {whole} {today} onopen={(d) => pick(d)} /><div class="pane bare rise" style="--d: 60ms"><Days {past} {date} {today} {whole} onopen={pick} /></div></div>

</div>

<style>
  .round { width: 36px; padding: 0; }
  .round:disabled { opacity: 0.4; }
  .grid { display: grid; grid-template: "diary before" "bits before" 1fr / minmax(0, 1.75fr) minmax(0, 1fr); gap: var(--between, 24px) var(--between, 36px); align-items: start; }
  .diary { grid-area: diary; padding: 22px 30px 16px; container-type: inline-size; }
  .read { padding: 0; }
  .bits { grid-area: bits; min-width: 0; }
  .bits:empty { display: none; }
  .before { grid-area: before; min-width: 0; }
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
  @media (max-width: 980px) { .grid { grid-template: "diary" "bits" "before" / minmax(0, 1fr); } .now { grid-template: "diary" "before" "bits" / minmax(0, 1fr); } } /* today they come below the days: those do not move when the cards arrive */
  @media (max-width: 720px) {
    .round { width: 44px; }
    .page-head > div:first-child { flex-basis: auto; } /* the arrows stand beside the short title */
    .diary:not(.read) { padding: 16px 18px 12px; }
    .ask { min-height: 66px; }
    textarea { min-height: 140px; font-size: 18px; }
  }
</style>
