<!-- Behind the press "More": due soon, the gym week, how the week goes, and one number of each other page. It reads nothing before the press. -->
<script lang="ts">
  import { fmtDate } from "$lib/fmt";
  import { readRoutines, readSessions, nextGym, type Routine, type Session as Workout } from "$lib/gym/gym";
  import { countdown as daysTo, upcomingBirthdays } from "$lib/life/life-logic";
  import { pounds } from "$lib/money/money-logic";
  import { AREAS } from "$lib/nav";
  import { shownNear } from "$lib/near";
  import { focusLog } from "$lib/plan";
  import { between, hm, monday, plus, when, type Session } from "$lib/plan-logic";
  import { todoList } from "$lib/plan-lists.svelte";
  import { entries } from "$lib/projects";
  import { ends } from "$lib/projects/logic";
  import { isOff } from "$lib/prefs-logic";
  import { prefs } from "$lib/prefs.svelte";
  import Cards from "$lib/ui/Cards.svelte";
  import { cardOff } from "$lib/ui/edits.svelte";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import Columns from "$lib/viz/Columns.svelte";
  import { tip } from "$lib/viz/tip";
  import { dayWord, doing, dueSoon, dueWord, gymWeek } from "./brief";
  import type { Summary } from "./overview";

  let { sum, today }: { sum: Summary | null; today: string } = $props();
  let sessions = $state.raw<Workout[]>([]), routines = $state.raw<Routine[]>([]), last = $state.raw<ReturnType<typeof ends>>([]), log = $state.raw<Session[]>([]);
  let read = $state(false);
  // Each read fails alone: a broken file hides its own part and nothing else.
  const load = () => Promise.allSettled([
    readSessions().then((x) => (sessions = x)), readRoutines().then((x) => (routines = x.routines)), Promise.all([entries("projects"), entries("work")]).then((x) => (last = ends(x.flat()))), focusLog().then((x) => (log = x)),
  ]).then(() => (read = true));
  $effect(() => {
    load();
    window.addEventListener("focus", load);
    return () => window.removeEventListener("focus", load);
  });

  const noon = $derived(new Date(today + "T12:00"));
  const week = $derived(gymWeek(sessions, today));
  const workouts = $derived(week.reduce((n, d) => n + d.done.length, 0));
  const upNext = $derived(nextGym(sessions, routines, noon));
  const ahead = $derived(cardOff("overview", "things") ? todoList.shown : todoList.shown.filter((t) => t.date && t.date > today)); // the ones of today and before stand in "Things to do"
  const due = $derived(dueSoon(ahead, last, today, 7, 5, shownNear(sum?.dates)));
  const focusDays = $derived(Array.from({ length: 7 }, (_, i) => log.filter((x) => x.date === plus(monday(today), i)).reduce((a, x) => a + x.minutes, 0)));
  const line = $derived(doing({
    weekPct: sum?.week_of ? Math.round((sum.week_done / sum.week_of) * 100) : null,
    focus: sum?.focus_week ?? 0, gymWeek: workouts,
  }));

  // One small card for each page with data; a page with none stays out of the way.
  type Mini = { id: string; href: string; label: string; value: string; sub: string };
  const inDays = (n: number) => (n === 0 ? "Today" : n === 1 ? "1 day" : `${n} days`);
  const minis = $derived.by(() => {
    const s = sum, all: Mini[] = [], month = fmtDate(noon, { month: "long" });
    if (!s) return all;
    if (s.deadline && !due.some((d) => d.text === s.deadline!.name && d.date === s.deadline!.date)) all.push({ id: "deadline", href: s.deadline.href, label: "Next deadline", value: inDays(between(today, s.deadline.date)), sub: `${s.deadline.name} · ${when(s.deadline.date, today)}` });
    if (s.money_left !== null) all.push({ id: "money", href: "/money", label: "Left to spend", value: pounds(s.money_left), sub: s.money_left < 0 ? `over the plan in ${month}` : `in ${month}` });
    if (s.jobs) all.push({ id: "cleaning", href: "/wellbeing/self-care", label: "Self-care", value: `${s.cleaning_due}`, sub: s.cleaning_due ? (s.cleaning_due === 1 ? "thing to do again" : "things to do again") : "All fresh" });
    const b = upcomingBirthdays(s.births, today)[0];
    if (b) all.push({ id: "birthday", href: "/calendar/details#birthdays", label: "Next birthday", value: inDays(b.days), sub: `${b.name} · ${when(b.date, today)}` });
    // The ticket names the trip, unless it is off or counts an event.
    const n = s.trip && daysTo(s.trip, today), ticket = !cardOff("overview", "countdown") && !(prefs.countdown && prefs.countdown.date >= today);
    if (s.trip && !ticket) all.push({ id: "trip", href: "/travel", label: "Next trip", value: n === null ? "Away" : inDays(n), sub: s.trip.name });
    all.push({ id: "journal", href: "/journal", label: "Journal", value: s.journal_today ? "Written" : "Open", sub: "today" });
    const [w, p] = [s.watching[0], s.playing[0]];
    if (w || p) all.push({ id: "media", href: w ? "/media/watch" : "/games", label: w ? "Watching" : "Playing", value: w ?? p, sub: w && p ? `Playing ${p}` : "right now" });
    return all.filter((c) => !isOff(AREAS, prefs.hidden, c.href));
  });
  const TOP = [{ id: "due", label: "Due soon" }, { id: "gym", label: "Gym week" }, { id: "doing", label: "How you are doing" }];
  const MINIS = [["deadline", "Next deadline"], ["money", "Left to spend"], ["cleaning", "Self-care"], ["birthday", "Next birthday"], ["trip", "Next trip"], ["journal", "Journal"], ["media", "Watching"]].map(([id, label]) => ({ id, label }));
</script>

{#if !read || !sum}<Skeleton id="ov.more" cards={2} lines={4} h={220} />
{:else}
  {#snippet part(id: string)}
    {#if id === "due" && due.length}
      <section class="card panel">
        <header><h2>Due soon</h2><a class="to" href="/plan/todo">Open Plan</a></header>
        <ul>
          {#each due as d, i (i)}
            <li><a href={d.href} class="row"><span class="text">{d.text}<span class="tag">{d.tag}</span></span><span class="chip" class:late={d.days < 0} class:soon={d.days === 0}>{dueWord(d, today)}</span></a></li>
          {/each}
        </ul>
      </section>
    {:else if id === "gym" && (routines.length || sessions.length)}
      <section class="card panel">
        <header><h2>Gym week</h2><a class="to" href="/fitness">Open Fitness</a></header>
        <ol class="week" aria-label="Workouts this week">
          {#each week as d}
            <li class:today={d.today} class:past={d.past}><span class="dot" class:on={d.done.length} use:tip={d.done.length ? `${d.name}: ${d.done.join(" and ")}` : ""}>{d.done.slice(0, 2).map((r) => r[0].toUpperCase()).join("")}</span><span class="dn">{d.name}</span></li>
          {/each}
        </ol>
        <p>{workouts} {workouts === 1 ? "workout" : "workouts"} so far{#if upNext}. Next: <strong>{upNext.routine.name}</strong>, {dayWord(between(today, upNext.date)).toLowerCase()}{/if}.</p>
      </section>
    {:else if id === "doing" && line}
      <a href="/plan/focus" class="card doing">
        <span class="dtext"><span class="label">How you are doing</span><span class="dline serif-i">{line}</span></span>
        {#if focusDays.some((m) => m)}
          <span class="bars"><Columns id="ov" height={44} cols={focusDays.map((m, i) => ({ value: m, hi: i === week.findIndex((d) => d.today), label: ["M", "T", "W", "T", "F", "S", "S"][i], tip: `${["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"][i]}: ${m ? hm(m) : "no focus"}` }))} /></span>
        {/if}
      </a>
    {/if}
  {/snippet}
  {#snippet mini(id: string)}
    {#each minis.filter((c) => c.id === id) as c (c.id)}
      <a href={c.href} class="card mini" data-grow="ov-{c.href}{c.label}"><span class="label">{c.label}</span><span class="value">{c.value}</span><span class="sub">{c.sub}</span></a>
    {/each}
  {/snippet}
  <div class="grid"><Cards group="overview.more" cards={TOP} card={part} wide={["doing"]} /></div>
  <div class="minis"><Cards group="overview.pages" cards={MINIS} card={mini} /></div>
{/if}

<style>
  a { color: inherit; text-decoration: none; }
  .grid { display: flex; flex-wrap: wrap; align-items: start; gap: 16px; } /* two cards share the row, one alone fills it */
  .grid > :global(.slot) { flex: 1 1 380px; }
  .grid > :global(.slot.wide) { flex-basis: 100%; }
  .panel { padding: 18px 22px 14px; }
  header { display: flex; align-items: baseline; justify-content: space-between; margin-bottom: 6px; }
  h2 { margin: 0; font-size: 17px; font-weight: 600; }
  .to { display: inline-flex; align-items: center; min-height: 28px; font-size: 13px; font-weight: 600; color: var(--accent); }
  ul, ol { list-style: none; margin: 0; padding: 0; }
  ul li + li { border-top: 1px solid var(--card-line); }
  .row { display: flex; align-items: center; gap: 12px; padding: 8px 6px; border-radius: 10px; transition: background-color 150ms var(--ease-out); }
  @media (hover: hover) and (pointer: fine) { .row:hover, .mini:hover { background: var(--hover); } }
  .text { flex: 1; min-width: 0; overflow-wrap: anywhere; }
  .tag { display: block; font-size: 12px; color: var(--ink-faint); }
  .chip { flex: none; padding: 2px 9px; border-radius: 999px; background: var(--hover); font-size: 12px; color: var(--ink-soft); }
  .chip.soon { background: var(--accent); color: var(--accent-ink); }
  .chip.late { background: color-mix(in srgb, var(--accent) 18%, var(--card)); color: var(--accent); }
  .week { margin: 4px 0 12px; display: grid; grid-template-columns: repeat(7, 1fr); gap: 6px; }
  .week li { display: grid; justify-items: center; gap: 4px; }
  .dot { width: 34px; height: 34px; border-radius: 50%; display: grid; place-items: center; background: var(--hover); font-family: var(--serif); font-size-adjust: none; font-size: 17px; color: var(--accent-ink); }
  .dot.on { background: var(--accent); }
  .today .dot { box-shadow: 0 0 0 2px var(--card), 0 0 0 4px var(--accent); }
  .past .dot:not(.on) { opacity: 0.5; }
  .dn { font-size: 12px; color: var(--ink-faint); }
  .today .dn { color: var(--ink); font-weight: 600; }
  p { margin: 0; color: var(--ink-soft); }
  strong { color: var(--ink); }
  .doing { display: flex; flex-wrap: wrap; align-items: center; gap: 12px 18px; padding: 16px 22px; }
  .dtext { flex: 1 1 260px; min-width: 0; display: grid; gap: 2px; }
  .label { font-size: 12.5px; font-weight: 600; }
  .dline { font-size: 22px; line-height: 1.25; }
  .bars { flex: none; width: 190px; }
  .minis { display: grid; grid-template-columns: repeat(auto-fit, minmax(190px, 1fr)); gap: 16px; margin-top: 16px; }
  .mini { display: flex; flex-direction: column; gap: 2px; min-width: 0; padding: 14px 18px; transition: transform 160ms var(--ease-out); }
  .mini:active { transform: scale(0.97); }
  .value { font-family: var(--serif); font-size-adjust: none; font-size: 27px; line-height: 1.1; margin-top: 4px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-variant-numeric: tabular-nums; }
  .sub { font-size: 12.5px; color: var(--ink-soft); overflow-wrap: anywhere; }
  @media (max-width: 720px) {
    .panel { padding: 12px 14px; }
    .to, .row { min-height: 44px; }
    .grid, .minis { gap: 10px; }
    .minis, .doing { margin-top: 10px; }
    .minis { grid-template-columns: repeat(2, minmax(0, 1fr)); }
    .dot { width: 100%; max-width: 34px; height: auto; aspect-ratio: 1; }
    .bars { width: 100%; }
  }
</style>
