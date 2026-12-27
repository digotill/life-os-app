<script lang="ts">
  import Cards from "$lib/ui/Cards.svelte";
  import EditCards from "$lib/ui/EditCards.svelte";
  import { hold } from "$lib/ui/hold";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import { remember } from "$lib/remember";
  import { tick } from "svelte";
  import Bars from "$lib/gym/Bars.svelte";
  import Logger, { type Draft } from "$lib/gym/Logger.svelte";
  import RoutineIcon from "$lib/gym/RoutineIcon.svelte";
  import Routines from "$lib/gym/Routines.svelte";
  import Art from "$lib/art/Art.svelte";
  import HeadArt from "$lib/art/HeadArt.svelte";
  import Fold from "$lib/wellbeing/Fold.svelte";
  import Lead from "$lib/wellbeing/Lead.svelte";
  import Spark from "$lib/viz/Spark.svelte";
  import Strip from "$lib/viz/Strip.svelte";
  import {
    readRoutines, readSessions, unreadDays, saveRoutines, saveSession, volume, streak, weeklyVolume, bestSet, monday, target, nextGym, lastDone,
    same, kg, bigKg, ago, day, e1rm, type Routine, type Session, type Set,
  } from "$lib/gym/gym";
  import { before, climb, fillWorkout, keptDate, liftsOf, numberOf, setsOf, setsText, setText, yearToo } from "$lib/gym/live";
  import { nextUp, plansOf, whenSaid } from "$lib/gym/days";
  import { opensAt, opensOnNew } from "$lib/shell/new.svelte";
  import { dayNow } from "$lib/home/day.svelte";
  import { Sure } from "$lib/sure.svelte";
  import { offerBack } from "$lib/undo.svelte";
  import { iso } from "$lib/today";
  import { swap } from "$lib/motion";
  import { phone } from "$lib/phone";
  import { onBack } from "$lib/ui/back";
  import { unsay } from "$lib/pill";
  import { saveAll } from "$lib/mind/autosave";
  import { closes } from "$lib/shell/first.svelte";
  import { tip } from "$lib/viz/tip";
  import { card } from "$lib/ui/pop";

  type View = { k: "home" } | { k: "log" } | { k: "session"; date: string; n?: number } | { k: "exercise"; name: string } | { k: "routines" };

  const today = dayNow();
  const noon = $derived(day(today.now));
  const DRAFT = "gym-draft";
  const kept = remember("fitness", () => ({ routines, sessions, folds })); // `loaded` still waits for the real read
  let routines: Routine[] = $state(kept.routines ?? []);
  let since = 0; // mtime of routines.md when it was read
  let rev = $state(0); // a new number rebuilds the routine editor after a reload
  let sessions: Session[] = $state.raw(kept.sessions ?? []); // a long list that is only read: a proxy round each set opened the page slowly
  let problem = $state("");
  let bad: string[] = $state.raw([]); // days whose file would not open
  let loaded = $state(false); // false after a failed read: a save then could overwrite a session we cannot see
  let saving = $state(false);
  let picking = $state(false);
  let folds: { lifts: boolean; past: boolean; weight: boolean } = $state(kept.folds ?? { lifts: false, past: false, weight: false }); // what is unfolded stays so when a lift is opened and left
  let draft = $state<Draft | null>(null);
  let view = $state<View>({ k: "home" });

  // A workout in progress survives the window closing.
  try {
    const d = JSON.parse(localStorage.getItem(DRAFT) ?? "null");
    if (d?.exercises) { draft = { ...d, date: keptDate(d, iso(new Date())) }; view = { k: "log" }; }
  } catch {}
  $effect(() => {
    if (view.k === "log" && draft) localStorage.setItem(DRAFT, JSON.stringify(draft));
  });

  async function load() {
    try {
      let file;
      [file, sessions] = await Promise.all([readRoutines(), readSessions()]);
      ({ routines, mtime: since } = file);
      rev++;
      bad = unreadDays;
      loaded = true;
      problem = "";
    } catch (e) { loaded = false; problem = String(e); }
  }
  load();
  // Another window, the phone or an Undo may have changed the files. A running workout and an open editor are left alone.
  $effect(() => {
    const again = () => { if ((view.k !== "log" && view.k !== "routines") && !saving) load(); };
    window.addEventListener("focus", again);
    return () => window.removeEventListener("focus", again);
  });
  // + New in the top bar opens ?new: show the routine picker, unless a workout is already going. Today opens ?start=Push.
  opensOnNew(() => { if (view.k === "home") picking = true; });
  let wanted = $state("");
  opensAt("start", (name) => (wanted = name));
  $effect(() => {
    if (!wanted || !loaded) return;
    const r = routines.find((x) => same(x.name, wanted));
    wanted = "";
    if (r && view.k === "home") start(r);
  });

  // One formatter per options: toLocaleDateString builds a new one on every call, slow on a long history.
  const fmts = new Map<string, Intl.DateTimeFormat>();
  const fmt = (date: string, own: Intl.DateTimeFormatOptions) => {
    const o = yearToo(date, today.now, own);
    const k = JSON.stringify(o);
    if (!fmts.has(k)) fmts.set(k, new Intl.DateTimeFormat("en-GB", o));
    return fmts.get(k)!.format(day(date));
  };
  const week1 = $derived(monday(noon));
  const thisWeek = $derived(sessions.filter((s) => s.date >= week1 && s.date <= today.now));
  const weeks = $derived(weeklyVolume(sessions, 8, noon));
  const last = $derived(sessions.at(-1));
  let histN = $state(7); // sessions in the history list; Load more adds 20
  const next = $derived(nextGym(sessions, routines, noon));
  const history = $derived([...sessions].reverse());
  // How many sessions each day had.
  const perDay = $derived.by(() => {
    const m = new Map<string, number>();
    for (const s of sessions) m.set(s.date, (m.get(s.date) ?? 0) + 1);
    return m;
  });
  // The last 28 days, one cell each: 1 when a session was logged.
  const heatDays = $derived(Array.from({ length: 28 }, (_, i) => { const d = new Date(noon); d.setDate(d.getDate() - 27 + i); return iso(d); }));
  const heatTitles = $derived(heatDays.map((d) => {
    const n = perDay.get(d) ?? 0;
    return `${fmt(d, { weekday: "short", day: "numeric", month: "short" })}: ${n ? `${n} ${n === 1 ? "session" : "sessions"}` : "rest"}`;
  }));
  // Monday to Sunday of this week: the workout of each day, done or in the plan.
  const week = $derived.by(() => {
    const mon = day(week1), plans = plansOf(routines, sessions, next, mon, today.now).filter((p) => !p.done);
    return Array.from({ length: 7 }, (_, i) => {
      const d = new Date(mon); d.setDate(mon.getDate() + i);
      const on = iso(d), did = thisWeek.findLast((s) => s.date === on), plan = plans.find((p) => p.day === on);
      return { on, name: did ? did.routine || "Free session" : plan?.name ?? "", did: !!did, says: `${fmt(on, { weekday: "long" })}: ${did ? `${did.routine || "Free session"}, done` : plan ? `${plan.name} is planned` : "rest"}` };
    });
  });
  const hasDays = $derived(routines.some((r) => r.when?.trim()));
  const run = $derived(streak(sessions, noon));
  const lifted = $derived(thisWeek.reduce((a, s) => a + volume(s), 0));
  const record = $derived.by(() => { // the newest record, for the closed list of lifts
    for (const s of history) for (const e of s.exercises) { const x = setsOf(s, e.name).filter((x) => x.pr).reduce((a: Set | null, b) => (a && e1rm(a) >= e1rm(b) ? a : b), null); if (x) return `${e.name}, ${setText(x)}`; }
    return "";
  });
  // With days in the plan: what is done and what is still to come this week. Without: each routine once.
  const goal = $derived.by(() => { const plan = thisWeek.length + week.filter((d) => !d.did && d.name).length; return Math.max(1, hasDays ? plan : Math.max(plan, routines.length)); });
  const peak = $derived(Math.max(0, ...weeks.map((w) => w.value)));
  const doneToday = $derived(sessions.filter((s) => s.date === today.now));
  const todays = $derived(doneToday.at(-1)); // the one to go on with
  const lifts = $derived(liftsOf(sessions));
  let liftN = $state(6); // lifts in the list; Load more adds 20
  const nSets = (s: Session) => s.exercises.reduce((a, e) => a + e.sets.length, 0);
  const prCount = (s: Session) => s.exercises.flatMap((e) => e.sets).filter((x) => x.pr).length;

  function start(r: Routine | null, saved?: Session) {
    if (draft) return open({ k: "log" }); // one workout at a time: never write over a kept one
    // Each exercise starts with last time's sets, else the routine's own sets. A saved session keeps its
    // ticked sets and gets the rest of the routine back, so Continue and Edit show the whole workout.
    const date = saved?.date ?? today.now;
    const past = before(sessions, date, saved?.n);
    const planned = r?.exercises ?? [];
    const { plan, more } = fillWorkout(planned.map((p, i) => {
      const nth = planned.slice(0, i).filter((x) => same(x.name, p.name)).length;
      const t = target(p.target);
      return { name: p.name, superset: t.superset, say: t.say || undefined, sets: lastDone(past, p.name, r!.name, nth)?.sets ?? t.sets };
    }), saved?.exercises ?? []);
    const exercises = [...plan, ...more.map((e) => ({ ...e, superset: false, say: undefined }))];
    show(() => {
      draft = { date, n: saved?.n ?? null, routine: r?.name ?? saved?.routine ?? "", exercises, restEnd: 0, restTotal: 90, was: saved && $state.snapshot(saved) };
      picking = false;
      view = { k: "log" };
    });
  }
  /** A saved session with its routine's other exercises and sets back. */
  function resume(s: Session) {
    start(routines.find((r) => same(r.name, s.routine)) ?? null, s);
  }
  // The card on top starts in one press: the workout left open, the one of today, today's saved one again, else the next one.
  const cap = (s: string) => s[0].toUpperCase() + s.slice(1);
  const coming = $derived(nextUp(routines, sessions, next, noon));
  type Hero = { label: string; title: string; rows: [string, string][]; go: string; act: () => void };
  const hero = $derived.by((): Hero | null => {
    if (draft) return { label: "Still open", title: draft.routine || "Free session", rows: draft.exercises.map((e) => [e.name, `${e.sets.filter((s) => s.done).length} of ${e.sets.length} sets`]), go: `Resume ${draft.routine || "workout"}`, act: () => open({ k: "log" }) };
    const r = coming && routines.find((r) => same(r.name, coming.name));
    if (todays && !(r && coming.day <= today.now)) return { label: "Done today", title: todays.routine || "Free session", rows: todays.exercises.map((e) => [e.name, setsText(e.sets)]), go: `Continue ${todays.routine || "today"}`, act: () => resume(todays) };
    return r ? { label: cap(whenSaid(coming, today.now)), title: r.name, rows: r.exercises.map((p) => { const t = target(p.target), was = lastDone(sessions, p.name, r.name); return [p.name, was ? setsText(was.sets) : t.say || setsText(t.sets)]; }), go: coming.day <= today.now ? "Start the workout" : "Start it now", act: () => start(r) } : null;
  });
  const after = $derived(coming && (hero?.label === "Done today" || coming.day > today.now) ? `Next is ${coming.name}, ${whenSaid(coming, today.now)}.` : "");
  // Android's Back closes the picker or the open view before it leaves the Gym. A workout closed this way is kept.
  $effect(() => (phone.current && picking ? onBack(() => (picking = false)) : undefined));
  /** Back, but what was typed is saved first. False when it is not: the view stays, with the words in it. */
  async function leave() {
    if (saving) return false;
    (document.activeElement as HTMLElement | null)?.blur(); // a number still being typed counts
    if (!(await saveAll())) return false; // changed routines are saved first
    if (view.k !== "home") back();
  }
  $effect(() => (phone.current && view.k !== "home" ? onBack(leave) : undefined));
  function close(to: View = { k: "home" }) {
    unsay("rest"); // no "Rest over" after the workout
    trail = [];
    show(() => {
      localStorage.removeItem(DRAFT);
      draft = null;
      view = to;
    });
  }
  async function finish() {
    if (!draft || saving) return;
    saving = true;
    if (!loaded) await load(); // the first read can fail when the laptop is out of reach
    if (!loaded) { saving = false; return unsaved(problem); }
    const s: Session = { date: draft.date, n: numberOf(draft, sessions) ?? undefined, routine: draft.routine, exercises: draft.exercises
      .map((e) => ({ name: e.name, sets: e.sets.filter((x) => x.done).map(({ kg, reps }) => ({ kg, reps })) }))
      .filter((e) => e.sets.length) };
    try {
      let beside = false;
      try { await saveSession(s, draft.was); } catch (e) {
        if (!String(e).startsWith("Changed on disk")) throw e;
        beside = true; // the phone or the other computer changed that workout too: both stay
        await saveSession({ ...s, n: (s.n = undefined) });
      }
      await load();
      const day = sessions.filter((x) => x.date === s.date);
      close({ k: "session", date: s.date, n: (day.find((x) => x.n === s.n) ?? day.at(-1))?.n });
      if (beside) note = "This workout was also changed in another place. Yours stands beside it.";
    } catch (e) { unsaved(String(e)); }
    saving = false;
  }
  // The message is at the top, the Finish button of a phone at the bottom.
  function unsaved(why: string) {
    problem = `Not saved yet, the workout is kept here. ${why}`;
    document.querySelector(".main")?.scrollTo({ top: 0, behavior: "smooth" });
  }
  async function storeRoutines(r: Routine[]) {
    saving = true;
    let ok = false;
    try { await saveRoutines(r, since); ok = true; await load(); back(); } catch (e) { problem = String(e); }
    saving = false;
    return ok;
  }

  // A view change swaps the pane like a page does and starts at the top. Every view change goes through here,
  // so the old view is captured before it changes.
  let note = $state(""); // it stands until he goes on
  function show(change: () => void, top = 0) {
    note = "";
    swap(async () => { change(); await tick(); document.querySelector(".main")?.scrollTo({ top }); });
  }
  // Where each view was opened from, with its scroll place: Back goes one step back, not always home.
  let trail: { view: View; top: number }[] = [];
  function open(v: View) {
    trail.push({ view, top: document.querySelector(".main")?.scrollTop ?? 0 });
    show(() => (view = v));
  }
  function back() {
    // A workout is left for the start page, where its button waits.
    const to = view.k === "log" ? undefined : trail.pop();
    if (!to) trail = [];
    show(() => (view = to?.view ?? { k: "home" }), to?.top);
  }
  closes(() => view.k !== "home" && view.k !== "log", () => { trail = []; show(() => (view = { k: "home" }), 0); });
  const sure = new Sure();
  /** Takes a saved workout away. Its place in the day's file stays free, so Undo puts it back there. */
  async function removeSession(s: Session) {
    if (saving) return;
    saving = true;
    try {
      const none = { ...s, exercises: [] };
      await saveSession(none, s);
      await load();
      back();
      offerBack("Deleted", `${s.routine || "Free"} session, ${fmt(s.date, { day: "numeric", month: "short" })}`, () => saveSession(s, none));
    } catch (e) { await load(); problem = String(e); }
    saving = false;
  }
  // The routine picker closes on a press anywhere else.
  const away = (e: PointerEvent) => { if (picking && !(e.target as Element).closest(".actions")) picking = false; };
  function onkey(e: KeyboardEvent) {
    if (e.key !== "Escape" || phone.current) return; // a phone's Back is above, and Escape there does the same
    if (picking) picking = false;
    else if (view.k === "session" || view.k === "exercise") back();
    else if (view.k === "routines") leave();
  }
  const shown = $derived.by(() => { const v = view; return v.k === "session" ? sessions.find((s) => s.date === v.date && s.n === v.n) : undefined; });
  const lift = $derived(view.k === "exercise" ? (view as { name: string }).name : "");
  const liftLog = $derived(sessions.flatMap((s) => {
    const sets = setsOf(s, lift);
    if (!sets.length) return [];
    const top = sets.reduce((a, b) => (b.kg > a.kg || (b.kg === a.kg && b.reps > a.reps) ? b : a));
    return [{ date: s.date, n: s.n, top, most: Math.max(...sets.map((x) => x.reps)), pr: sets.some((x) => x.pr), sets }];
  }));
</script>

<svelte:window onkeydown={onkey} onpointerdown={away} />

{#if bad.length && view.k === "home"}<p class="soft beside" role="status">Could not read the workouts of {bad.slice(0, 3).map((d) => fmt(d, { day: "numeric", month: "short", year: "numeric" })).join(", ")}{bad.length > 3 ? ` and ${bad.length - 3} more days` : ""}. All others are here.</p>{/if}
{#if note}<p class="soft beside" role="status">{note}</p>{/if}
{#if problem}<p class="problem" role="alert">{problem}{#if problem.includes("Changed on disk")} <button class="ghost" onclick={load}>Reload</button>{/if}</p>{/if}

{#if view.k === "log" && draft}
  <Logger bind:draft history={sessions} {saving} onfinish={finish} oncancel={() => close()} />
{:else if view.k === "routines"}
  {#key rev}<Routines {routines} {saving} onsave={storeRoutines} oncancel={back} />{/key}
{:else if view.k === "session" && shown}
  {@const s = shown}
  <header class="page-head">
    <div class="under">
      <h1 class="page-title own rise" style="--d: 40ms">{s.routine || "Free"} session</h1>
      <p class="page-sub rise" style="--d: 70ms">{fmt(s.date, { weekday: "long", day: "numeric", month: "long", year: "numeric" })} · {s.exercises.length} {s.exercises.length === 1 ? "exercise" : "exercises"} · {nSets(s)} {nSets(s) === 1 ? "set" : "sets"} · {bigKg(volume(s))} kg{prCount(s) ? ` · ${prCount(s)} PR` : ""}</p>
    </div>
    <div class="acts rise" style="--d: 70ms">
      <button class="ghost" onclick={back}>Back</button>
      <button class="ghost" disabled={saving} onclick={() => sure.hit("session", () => removeSession(s))} onblur={() => (sure.key = "")}>{sure.key ? "Delete it?" : "Delete"}</button>
      <button class="primary" onclick={() => resume(s)}>{draft ? `Resume ${draft.routine || "workout"}` : "Edit session"}</button>
    </div>
  </header>
  <div class="cols">
    {#each s.exercises as e, i}
      <button class="card ex rise" data-tell="One lift of this workout; press it to see it grow." style:--d="{90 + i * 30}ms" onclick={() => open({ k: "exercise", name: e.name })}>
        <span class="ex-name">{e.name}</span>
        <span class="chips">
          {#each e.sets as x}<span class="chip" class:pr={x.pr}>{x.kg ? kg(x.kg) : "bw"} × {x.reps}{#if x.pr}<b>PR</b>{/if}</span>{/each}
        </span>
      </button>
    {/each}
  </div>
{:else if view.k === "exercise"}
  {@const best = bestSet(sessions, lift)}
  {@const bare = !liftLog.some((l) => l.top.kg)}
  <header class="page-head">
    <div><h1 class="page-title own rise" style="--d: 40ms">{lift} history</h1></div>
    <div class="acts rise" style="--d: 70ms"><button class="ghost" onclick={back}>Back</button></div>
  </header>
  <div class="stats">
    <div class="card stat fill rise" data-tell="Your best set." style="--d: 80ms"><span class="lbl">Best set</span><span class="big">{best ? `${best.kg ? kg(best.kg) : "bw"}×${best.reps}` : "–"}</span>{#if best && !bare}<span class="foot">about {Math.round(e1rm(best))} kg for one rep</span>{/if}</div>
    {#if bare}<div class="card stat rise" data-tell="All reps of your best day." style="--d: 110ms"><span class="lbl">Most in one session</span><span class="big">{Math.max(0, ...liftLog.map((l) => l.sets.reduce((a, x) => a + x.reps, 0)))}<small>reps</small></span><span class="foot">all sets together</span></div>
    {:else}<div class="card stat rise" data-tell="The most weight you lifted here." style="--d: 110ms"><span class="lbl">Top weight</span><span class="big">{kg(Math.max(0, ...liftLog.map((l) => l.top.kg)))}<small>kg</small></span><span class="foot">heaviest set logged</span></div>{/if}
    <div class="card stat rise" data-tell="How often you did this lift." style="--d: 140ms"><span class="lbl">Sessions</span><span class="big">{liftLog.length}</span><span class="foot">since {liftLog[0] ? fmt(liftLog[0].date, { day: "numeric", month: "short" }) : "–"}</span></div>
  </div>
  <section class="card panel rise" data-tell="Your best set each time." style="--d: 170ms">
    <h2>{bare ? "Most reps in a set" : "Top set weight"}</h2>
    <Bars id="lift:{lift}" bars={liftLog.slice(-16).map((l) => ({ value: bare ? l.most : l.top.kg, label: fmt(l.date, { day: "numeric", month: "short" }), title: `${fmt(l.date, { day: "numeric", month: "short" })}: ${bare ? `${l.most} reps` : `${kg(l.top.kg)} kg × ${l.top.reps}`}`, hi: l.pr }))} />
  </section>
  <section class="card panel rise" data-tell="Every time you did this lift." style="--d: 200ms">
    <h2>Every session</h2>
    <ul class="log">
      {#each [...liftLog].reverse() as l (`${l.date} ${l.n}`)}
        <li><button onclick={() => open({ k: "session", date: l.date, n: l.n })}>
          <span class="when">{fmt(l.date, { weekday: "short", day: "numeric", month: "short" })}</span>
          <span class="what">{l.sets.map((x) => `${x.kg ? kg(x.kg) : "bw"}×${x.reps}`).join(", ")}</span>
          {#if l.pr}<span class="pill gold">PR</span>{/if}
        </button></li>
      {/each}
    </ul>
  </section>
{:else}
  <header class="page-head">
    <div>
      <h1 class="page-title rise" style="--d: 40ms">Fitness</h1>
    </div>
    <div class="acts rise" style="--d: 70ms"><EditCards page="fitness" />
      <button class="btn" class:spare={routines.length} onclick={() => open({ k: "routines" })}>Edit routines</button>
    </div>
    {#if !loaded || sessions.length || routines.length}<HeadArt name="empty/fitness" />{/if}
  </header>

  <div class="two">
    {#snippet starter(go: string, act: () => void)}
        <div class="actions">
          <button class="btn go" class:pri={!hero} disabled={!loaded && !draft} onclick={act}>
            <svg viewBox="0 0 16 16" aria-hidden="true"><path class="full" d="M5 3.4v9.2l7.4-4.6z" /></svg>{go}
          </button>
          {#if !draft && (hero || routines.length)}<button class="other" aria-expanded={picking} disabled={!loaded} onclick={() => (picking = !picking)}>Other workout</button>{/if}
          {#if picking}
            <!-- Grows from the button that opened it. -->
            <div class="picker float" data-tell="Pick a routine, or go on with today's." data-real="A finished workout goes into your log." transition:card>
              {#if todays}
                {#each doneToday as s (s.n)}<button class="pick" onclick={() => resume(s)}>Continue {s.routine || "free session"}<small>saved today</small></button>{/each}
                <span class="lbl">Or start another workout</span>
              {:else}<span class="lbl">Pick a routine</span>{/if}
              {#each routines as r}
                <button class="pick" onclick={() => start(r)}>{r.name}<small>{r.exercises.length} {r.exercises.length === 1 ? "exercise" : "exercises"}</small></button>
              {/each}
              <button class="pick" onclick={() => start(null)}>Free session<small>add as you go</small></button>
            </div>
          {/if}
        </div>
    {/snippet}
    {#snippet one(id: string)}
    {#if id === "week"}{@render thisWeekCard()}
    {:else if hero}
      <Lead label={hero.label} title={hero.title}>
        <ul class="list">
          {#each hero.rows.slice(0, 8) as [name, sets], i (`${name} ${i}`)}<li><span>{name}</span><span class="num">{sets}</span></li>{/each}
          {#if hero.rows.length > 8}<li>and {hero.rows.length - 8} more</li>{/if}
        </ul>
        {@render starter(hero.go, hero.act)}
      </Lead>
    {:else if loaded}
      <section class="card panel blank rise" data-tell="Your next workout will stand here.">
        <Art name="empty/fitness" width={190} />
        <p>Start free, and add lifts as you go. Or make a routine, then it waits here on its day.</p>
        {@render starter("Start a workout", () => start(null))}
      </section>
    {:else}<section class="card panel" data-tell="Your next workout, one press to start it."><Skeleton id="fit.hero" lines={5} h={300} /></section>{/if}
    {/snippet}

    {#snippet thisWeekCard()}
    <section class="card panel rise" data-tell="This week: what you did, and what is planned." style="--d: 90ms" use:hold={{ id: "fitness-week", wait: !loaded && !sessions.length }}>
      <div class="hh"><h2>This week</h2><span class="soft num">{!routines.length && !thisWeek.length ? "" : thisWeek.length > goal ? `${thisWeek.length} workouts` : `${thisWeek.length} of ${goal}`}{run > 1 ? `, ${run} weeks in a row` : ""}</span></div>
      <ul class="week">
        {#each week as d (d.on)}
          <li class:now={d.on === today.now} use:tip={d.says} aria-label={d.says}>
            <span class="day" class:did={d.did} class:plan={!d.did && d.name}>{#if d.name}<RoutineIcon name={d.name} />{/if}</span>{fmt(d.on, { weekday: "short" })}
          </li>
        {/each}
      </ul>
      <p class="soft">{after} {hasDays ? "Your gym days stand in the calendar too." : routines.length ? "Give a routine its days, then it stands in the calendar too." : ""}</p>
      {#if routines.length}<button class="btn days" onclick={() => open({ k: "routines" })}>{phone.current ? "Edit routines and days" : hasDays ? "Change the days" : "Set the days"}</button>{/if}
    </section>
    {/snippet}
    <Cards group="fitness" cards={[{ id: "next", label: "Your next workout" }, { id: "week", label: "This week" }]} card={one} />
  </div>

  <Fold name="Lifts" hint={record ? `Newest record: ${record}` : "How strong each one got"} bind:open={folds.lifts}>
    {#if lifts.length}
      <ul class="log">
        {#each lifts.slice(0, liftN) as l (l.name)}
          <li><button onclick={() => open({ k: "exercise", name: l.name })}>
            <span class="what strong">{l.name}</span>
            {#if l.n > 1}<span class="grew"><Spark values={climb(sessions, l.name)} width={90} height={28} label="{l.name}, your last workouts" /></span>{/if}
            <span class="vm">{l.n} {l.n === 1 ? "session" : "sessions"}</span>
            <span class="pill best">{setText(l.best)}</span>
          </button></li>
        {/each}
      </ul>
      {#if lifts.length > liftN}<button class="more" onclick={() => (liftN += 20)}>Load more</button>{/if}
    {:else if !loaded}<Skeleton id="lifts" lines={5} h={250} />{:else}<p class="empty">Finish a workout to see your lifts here.</p>{/if}
  </Fold>
  <Fold name="Past workouts" hint={last ? `Last: ${last.routine || "Free session"}, ${ago(last.date, noon).replace(/^./, (c) => c.toLowerCase())}` : ""} bind:open={folds.past}>
    {#if history.length}
      <div class="month"><Strip values={heatDays.map((d) => (perDay.has(d) ? 1 : 0))} titles={heatTitles} today={27} label="Sessions in the last 28 days" /></div>
      <ul class="log hist">
        {#each history.slice(0, histN) as s (`${s.date} ${s.n}`)}
          <li><button onclick={() => open({ k: "session", date: s.date, n: s.n })}>
            <RoutineIcon name={s.routine} />
            <span class="when">{fmt(s.date, { weekday: "short", day: "numeric", month: "short" })}</span>
            <span class="what strong">{s.routine || "Free session"}</span>
            <span class="meta">{s.exercises.length} {s.exercises.length === 1 ? "exercise" : "exercises"}</span>
            {#if prCount(s)}<span class="pill gold">{prCount(s)} PR</span>{/if}
            <span class="pill">{bigKg(volume(s))} kg</span>
          </button></li>
        {/each}
      </ul>
      {#if history.length > histN}<button class="more" onclick={() => (histN += 20)}>Load more</button>{/if}
    {:else if !loaded}<Skeleton id="sessions" lines={6} h={300} />{:else}<p class="empty">No workouts yet.</p>{/if}
  </Fold>
  <Fold name="Weight you lifted" hint={peak ? `${bigKg(lifted)} kg this week. Best of the last 8 weeks: ${bigKg(peak)} kg` : ""} bind:open={folds.weight}>
    {#if history.length}
      <Bars id="gym-volume" bars={weeks.map((w, i) => ({ value: w.value, hi: i === weeks.length - 1, label: i === weeks.length - 1 ? "This week" : fmt(w.week, { day: "numeric", month: "short" }), title: `Week of ${fmt(w.week, { day: "numeric", month: "short" })}: ${bigKg(w.value)} kg` }))} />
    {:else if !loaded}<Skeleton id="gym-weight" lines={4} h={200} />{:else}<p class="empty">All you lift in a week will stand here, added up.</p>{/if}
  </Fold>
{/if}

<style>
  .own { flex: 0 1 auto; white-space: normal; overflow-wrap: anywhere; } /* a name the user gave: it may be long */
  .page-head > .under { display: block; } /* the line with the numbers is long too: beside it the name had room for a few letters */
  .actions { position: relative; z-index: 3; display: flex; gap: 8px; flex: none; }
  .primary, .ghost {
    display: inline-flex; align-items: center; gap: 8px;
    min-height: 40px; padding: 0 18px; border-radius: 999px; font-weight: 600;
    transition: transform 160ms var(--ease-out);
  }
  .primary { background: var(--accent); color: var(--accent-ink); box-shadow: 0 6px 14px -8px var(--accent-deep); }
  .ghost { background: var(--glass); border: 1px solid var(--card-line); color: var(--ink-soft); }
  .primary:active, .ghost:active { transform: scale(0.97); }

  .two { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 14px; margin-bottom: 14px; }
  .two :global(.lead) { align-items: stretch; position: relative; }
  .two :global(.lead:has(.picker)) { z-index: 3; } /* its list of routines opens over what stands below */
  .two .panel { margin: 0; }
  .list { margin: 4px 0 0; padding: 0; list-style: none; }
  .list li { display: flex; align-items: center; justify-content: space-between; gap: 16px; min-height: 36px; border-top: 1px solid color-mix(in srgb, var(--accent-ink) 18%, transparent); overflow-wrap: anywhere; }
  .list .num { flex: none; text-align: right; }
  .num { font-variant-numeric: tabular-nums; }
  .two .actions { flex-wrap: wrap; margin-top: 18px; align-items: center; } /* a long routine name: the second button goes under the first */
  .go { min-height: 42px; padding-inline: 20px; font-size: 15px; font-weight: 700; }
  .go svg { flex: none; }
  .full { fill: currentColor; stroke: none; }
  .go { max-width: 100%; white-space: normal; overflow-wrap: anywhere; }
  .other { white-space: nowrap; min-height: 42px; padding: 0 14px; border-radius: 999px; font-weight: 600; transition: transform 120ms var(--ease-out), background-color 150ms var(--ease-out); }
  .other:active { transform: scale(0.97); }
  @media (hover: hover) and (pointer: fine) { .other:hover { background: color-mix(in srgb, currentColor 12%, transparent); } }
  .soft { font-size: 14.5px; color: var(--ink-soft); }
  p.soft { margin: 0; }
  p.beside { margin-bottom: 8px; }

  .week { display: grid; grid-template-columns: repeat(7, 1fr); margin: 8px 0 20px; padding: 0; list-style: none; }
  .week li { display: grid; justify-items: center; gap: 6px; font-size: 14px; color: var(--ink-soft); }
  .week .now { color: var(--accent); font-weight: 700; }
  .day { width: 42px; height: 42px; display: grid; place-items: center; border-radius: 50%; color: var(--accent); background: color-mix(in oklab, var(--accent) 8%, var(--card)); }
  .day.plan { background: none; box-shadow: inset 0 0 0 1.6px var(--accent); }
  .day.did { background: var(--accent); color: var(--accent-ink); }
  .day :global(.ic) { border: 0; color: inherit; }
  .day :global(b) { background: var(--card); color: var(--ink); }
  .days { align-self: flex-start; margin-top: 16px; }

  .month { max-width: 420px; margin: 2px 0 10px; }
  .grew { flex: none; }
  .blank:has(.picker) { z-index: 3; } /* only then: a card with a z-index paints its glass over its own edge */
  .blank { position: relative; align-items: center; justify-content: center; text-align: center; }
  .blank p { margin: 6px 0 0; max-width: 40ch; color: var(--ink-soft); }
  .blank :global(.art) { margin: 0; }

  .picker {
    color: var(--ink);
    position: absolute; top: calc(100% + 8px); left: 0;
    display: grid; gap: 2px; min-width: 240px; padding: 8px;
    transform-origin: top left;
    border-radius: var(--radius);
  }
  .picker .lbl { padding: 4px 10px 6px; font-size: 12px; }
  .pick {
    display: grid; text-align: left; padding: 8px 10px; border-radius: 12px;
    font-weight: 600; transition: transform 120ms var(--ease-out), background-color 150ms var(--ease-out);
  }
  .pick small { font-weight: 400; font-size: 12px; color: var(--ink-faint); }
  .pick:active { transform: scale(0.97); }
  @media (hover: hover) and (pointer: fine) { .pick:hover { background: var(--hover); } }

  .stats { display: grid; grid-template-columns: repeat(3, 1fr); gap: 14px; margin-bottom: 14px; }
  .stat { display: grid; gap: 4px; align-content: start; padding: 18px 20px; }
  .lbl { font-size: 14px; font-weight: 500; color: var(--ink-soft); }
  .fill .lbl { color: var(--fill-label); }
  .big { font-family: var(--serif); font-size-adjust: none; font-size: 44px; line-height: 1.05; font-variant-numeric: tabular-nums; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .big small { font-size: 17px; margin-left: 4px; font-family: var(--sans); color: var(--ink-faint); }
  .fill .foot { color: color-mix(in srgb, var(--accent-ink) 70%, transparent); }
  .foot { font-size: 12px; color: var(--ink-faint); }
  .vm { flex: none; font-size: 12.5px; color: var(--ink-faint); font-variant-numeric: tabular-nums; }

  .cols { display: grid; grid-template-columns: repeat(auto-fill, minmax(320px, 1fr)); gap: 14px; margin-bottom: 14px; }
  .panel { display: flex; flex-direction: column; padding: 18px 20px; margin-bottom: 14px; }
  h2 { margin: 0 0 14px; font-size: 17px; font-weight: 600; }
  .hh { display: flex; align-items: center; justify-content: space-between; gap: 16px; margin-bottom: 14px; }
  .hh h2 { margin: 0; font-size: 21px; font-weight: 700; letter-spacing: -0.01em; }

  .log { list-style: none; margin: 0; padding: 0; }
  .log li + li { border-top: 1px solid var(--card-line); }
  /* Rows off screen skip style, layout and paint, so a long history opens fast. */
  .log li { content-visibility: auto; contain-intrinsic-size: auto 46px; }
  .log button {
    width: 100%; display: flex; align-items: center; gap: 14px; padding: 11px 8px; margin: 0 -8px; box-sizing: content-box;
    border-radius: 10px; text-align: left; transition: background-color 150ms var(--ease-out);
  }
  @media (hover: hover) and (pointer: fine) { .log button:hover, .ex:hover { background: var(--hover); } }
  .more { display: block; margin: 10px auto 0; padding: 7px 18px; border-radius: 999px; background: var(--hover); font: inherit; font-size: 14px; font-weight: 600; color: var(--ink); }
  .more:hover { background: color-mix(in oklab, var(--ink) 10%, var(--hover)); }
  .when { width: 110px; flex: none; color: var(--ink-soft); font-size: 12px; font-variant-numeric: tabular-nums; }
  .what { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-variant-numeric: tabular-nums; }
  .strong { font-weight: 600; }
  .meta { color: var(--ink-faint); font-size: 12px; }
  .pill { padding: 3px 10px; border-radius: 999px; background: var(--hover); font-size: 12px; font-weight: 600; font-variant-numeric: tabular-nums; white-space: nowrap; }
  .pill.best { background: color-mix(in oklab, var(--gold) 20%, var(--card)); font-size: 13px; }
  .pill.gold, .chip b { background: var(--gold); color: var(--gold-ink); }

  .ex { display: grid; gap: 10px; padding: 16px 18px; text-align: left; transition: background-color 150ms var(--ease-out), transform 160ms var(--ease-out); }
  .ex:active { transform: scale(0.99); }
  .ex-name { font-size: 17px; font-weight: 600; }
  .chips { display: flex; flex-wrap: wrap; gap: 6px; }
  .chip { display: inline-flex; align-items: center; gap: 6px; padding: 4px 10px; border-radius: 999px; background: var(--hover); font-variant-numeric: tabular-nums; }
  .chip.pr { background: color-mix(in srgb, var(--gold) 22%, transparent); }
  .chip b { font-size: 10px; padding: 1px 6px; border-radius: 999px; letter-spacing: 0.08em; }

  .empty { margin: 0; color: var(--ink-faint); }
  .problem { margin: 0 0 12px; color: var(--accent); font-size: 12px; }

  /* Phone: the start button first and full width, cards in two columns, lists in one. */
  @media (max-width: 720px) {
    .acts { flex: 1 1 100%; }
    .actions, .acts { flex-wrap: wrap; }
    .primary, .ghost { justify-content: center; min-height: 44px; }
    .acts .ghost { flex: 1; padding: 0 10px; font-size: 14px; white-space: nowrap; }
    .spare { display: none; } /* the card of the week has it, below the thumb */
    .two { grid-template-columns: minmax(0, 1fr); gap: 10px; margin-bottom: 6px; }
    .go { flex: 1 1 100%; min-height: 60px; font-size: 19px; }
    .other { flex: 1; min-height: 44px; }
    .day { width: 38px; height: 38px; }
    .grew { display: none; }
    .picker { left: 0; right: 0; transform-origin: top center; }
    .pick { min-height: 56px; align-content: center; }
    .stats { grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 10px; margin-bottom: 10px; }
    .stat:first-child { grid-column: 1 / -1; }
    .stat:last-child:nth-child(3) { grid-column: auto; }
    .stat { padding: 12px 14px; }
    .big { font-size: 32px; }
    .cols { grid-template-columns: minmax(0, 1fr); gap: 10px; margin-bottom: 10px; }
    .panel { padding: 14px; margin-bottom: 10px; }
    .log button { gap: 10px; min-height: 30px; } /* 52 with its padding */
    .log li { contain-intrinsic-size: auto 52px; }
    .hist li { contain-intrinsic-size: auto 66px; }
    .when { width: auto; min-width: 86px; white-space: nowrap; }
    /* A session's name has the first line for itself, its date stands under it: beside a record it was cut to "L...". */
    .hist button { display: grid; grid-template-columns: auto minmax(0, 1fr) auto auto; gap: 0 10px; }
    .hist button > :global(*) { grid-row: 1 / 3; }
    .hist button > .what { grid-area: 1 / 2; }
    .hist button > .when { grid-area: 2 / 2; }
    .hist .pill { grid-column: 3; }
    .hist .pill:last-child { grid-column: 4; }
    .meta { display: none; }
    .panel .hh { flex-wrap: wrap; gap: 8px; }
    .more { min-height: 44px; }
    .problem { font-size: 14px; }
  }
</style>
