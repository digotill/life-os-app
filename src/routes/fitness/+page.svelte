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
  import Advice from "$lib/gym/Advice.svelte";
  import { advice } from "$lib/gym/heard.svelte";
  import Finder from "$lib/gym/Finder.svelte";
  import MoveView from "$lib/gym/MoveView.svelte";
  import Match from "$lib/gym/Match.svelte";
  import Plan from "$lib/gym/Plan.svelte";
  import Still from "$lib/gym/Still.svelte";
  import { pairs, weekOf, type Move } from "$lib/gym/library";
  import { gymLib, needLib } from "$lib/gym/lib.svelte";
  import Select from "$lib/ui/Select.svelte";
  import Art from "$lib/art/Art.svelte";
  import HeadArt from "$lib/art/HeadArt.svelte";
  import Fold from "$lib/wellbeing/Fold.svelte";
  import Lead from "$lib/wellbeing/Lead.svelte";
  import Spark from "$lib/viz/Spark.svelte";
  import Strip from "$lib/viz/Strip.svelte";
  import {
    readRoutines, readSessions, unreadDays, saveRoutines, saveSession, lastRenamed, ownNames, rename, renameBack, volume, streak, monday, target, nextGym, lastDone,
    same, kg, bigKg, ago, day, type Routine, type Session, type Set,
  } from "$lib/gym/gym";
  import { beats, before, climb, clock, fillWorkout, isWarm, keptDate, KINDS, liftsOf, moreKg, numberOf, setsOf, setsText, setText, targetText, yearToo } from "$lib/gym/live";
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

  type View = { k: "home" } | { k: "log" } | { k: "session"; date: string; n?: number } | { k: "exercise"; name: string } | { k: "plan"; /** its place in the plan, or a new one after the others */ at: number } | { k: "library" };

  const today = dayNow();
  const noon = $derived(day(today.now));
  const DRAFT = "gym-draft";
  const kept = remember("fitness", () => ({ routines, sessions, folds })); // `loaded` still waits for the real read
  let routines: Routine[] = $state(kept.routines ?? []);
  let since = 0; // mtime of routines.md when it was read
  let sessions: Session[] = $state.raw(kept.sessions ?? []); // a long list that is only read: a proxy round each set opened the page slowly
  let problem = $state("");
  let bad: string[] = $state.raw([]); // days whose file would not open
  let loaded = $state(false); // false after a failed read: a save then could overwrite a session we cannot see
  let saving = $state(false);
  let folds: { lifts: boolean; past: boolean; muscles?: boolean } = $state(kept.folds ?? { lifts: false, past: false, muscles: false }); // what is unfolded stays so when a lift is opened and left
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
      bad = unreadDays;
      loaded = true;
      problem = "";
    } catch (e) { loaded = false; problem = String(e); }
  }
  load();
  needLib().catch(() => {}); // the pictures are extra: the page works without them
  // Another window, the phone or an Undo may have changed the files. A running workout and an open editor are left alone.
  $effect(() => {
    const again = () => { if ((view.k !== "log" && view.k !== "plan") && !saving) load(); };
    window.addEventListener("focus", again);
    return () => window.removeEventListener("focus", again);
  });
  // + New in the top bar opens ?new: the workouts to start from. Today opens ?start=Push.
  let shelf = $state<HTMLElement>();
  opensOnNew(() => { if (view.k === "home") { shelf?.scrollIntoView({ block: "start", behavior: "smooth" }); shelf?.querySelector<HTMLElement>("button.start")?.focus({ preventScroll: true }); } });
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
  const nameOf = (s: Session) => s.routine || "Free session", said = (names: string[]) => names.join(", ").replace(/, ([^,]*)$/, " and $1");
  // Monday to Sunday of this week: the workout of each day, done or in the plan.
  const week = $derived.by(() => {
    const mon = day(week1), plans = plansOf(routines, sessions, next, mon, today.now).filter((p) => !p.done);
    return Array.from({ length: 7 }, (_, i) => {
      const d = new Date(mon); d.setDate(mon.getDate() + i);
      const on = iso(d), did = thisWeek.filter((s) => s.date === on), plan = plans.find((p) => p.day === on);
      return { on, names: did.length ? did.map(nameOf) : plan ? [plan.name] : [], did: !!did.length, says: `${fmt(on, { weekday: "long" })}: ${did.length ? `${said(did.map(nameOf))}, done` : plan ? `${plan.name} is planned` : "rest"}` };
    });
  });
  const hasDays = $derived(routines.some((r) => r.when?.trim()));
  const run = $derived(streak(sessions, noon));
  const record = $derived.by(() => { // the newest best set, for the closed list of lifts
    for (const s of history) for (const e of s.exercises.toReversed()) { const x = setsOf(s, e.name).filter((x) => x.pr).reduce((a: Set | null, b) => (a && beats(a, b) >= 0 ? a : b), null); if (x) return `${e.name}, ${setText(x)}`; }
    return "";
  });
  // With days in the plan: what is done and what is still to come this week. Without: each routine once.
  const goal = $derived.by(() => { const plan = thisWeek.length + week.filter((d) => !d.did && d.names.length).length; return Math.max(1, hasDays ? plan : Math.max(plan, routines.length)); });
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
      const last = lastDone(past, p.name, r!.name, nth)?.sets;
      return { name: p.name, superset: t.superset, rest: t.rest || undefined, more: (last && !t.say && moreKg(last, t.sets)) || undefined, say: t.say || undefined, sets: last ?? t.sets };
    }), saved?.exercises ?? []);
    const exercises = [...plan, ...more.map((e) => ({ ...e, rest: undefined, more: undefined, say: undefined }))];
    show(() => {
      draft = { date, n: saved?.n ?? null, routine: r?.name ?? saved?.routine ?? "", exercises, restEnd: 0, restTotal: 90, was: saved && $state.snapshot(saved) };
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
    if (todays && !(r && coming.day <= today.now)) return { label: "Done today", title: said(doneToday.map(nameOf)), rows: doneToday.flatMap((s) => s.exercises.map((e): [string, string] => [e.name, setsText(e.sets)])), go: `Continue ${todays.routine || "today"}`, act: () => resume(todays) };
    return r ? { label: cap(whenSaid(coming, today.now)), title: r.name, rows: r.exercises.map((p) => { const t = target(p.target), was = lastDone(sessions, p.name, r.name); return [p.name, was ? setsText(was.sets) : t.say || setsText(t.sets)]; }), go: coming.day <= today.now ? "Start the workout" : "Start it now", act: () => start(r) } : null;
  });
  const after = $derived(coming && (hero?.label === "Done today" || coming.day > today.now) ? `Next is ${coming.name}, ${whenSaid(coming, today.now)}.` : "");
  // Android's Back closes the open view before it leaves the Gym. A workout closed this way is kept.
  /** Back, but what was typed is saved first. False when it is not: the view stays, with the words in it. */
  async function leave() {
    if (saving) return false;
    (document.activeElement as HTMLElement | null)?.blur(); // a number still being typed counts
    if (!(await saveAll())) return false; // changed routines are saved first
    if (view.k !== "home") back();
  }
  $effect(() => (phone.current && view.k !== "home" ? onBack(leave) : undefined));
  function close(to: View = { k: "home" }) {
    unsay("gym-rest"); unsay("gym-set"); // no "Rest over" after the workout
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
      .map((e) => ({ name: e.name, superset: !!e.superset, sets: e.sets.filter((x) => x.done).map(({ kg, reps, secs, kind }) => ({ kg, reps, secs, kind })) }))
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
      const at = (day.find((x) => x.n === s.n) ?? day.at(-1))?.n;
      justDone = `${s.date} ${at}`;
      close({ k: "session", date: s.date, n: at });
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
    try { await saveRoutines($state.snapshot(r), since); ok = true; await load(); } catch (e) { problem = String(e); }
    saving = false;
    return ok;
  }
  /** Saves a change of the plan that can be taken back. */
  async function change(next: Routine[], verb: string, what: string) {
    const was = $state.snapshot(routines), ok = await storeRoutines(next);
    if (ok) offerBack(verb, what, async () => { await load(); await saveRoutines(was, since); });
    return ok;
  }
  const known = $derived([...new Set(sessions.flatMap((s) => s.exercises.map((e) => e.name)).reverse())]); // the newest first
  /** A new workout gets a name that is free. */
  const freshName = () => { for (let i = routines.length + 1; ; i++) if (!routines.some((r) => same(r.name, `Workout ${i}`))) return `Workout ${i}`; };
  async function keepPlan(at: number, r: Routine) {
    const ok = await storeRoutines(at < routines.length ? routines.map((x, i) => (i === at ? r : x)) : [...routines, r]);
    if (ok) back();
    return ok;
  }
  async function dropPlan(at: number) { const name = routines[at].name; if (await change(routines.filter((_, i) => i !== at), "Deleted", name)) back(); }
  /** The rest that was chosen in a workout goes into its plan, and nothing else of the line changes. */
  function keepRest(name: string, nth: number, secs: number) {
    const r = routines.find((x) => same(x.name, draft?.routine ?? "")), p = r?.exercises.filter((x) => same(x.name, name))[nth];
    if (!p || target(p.target).say) return;
    p.target = targetText({ ...target(p.target), rest: secs });
    storeRoutines(routines);
  }
  /** What the workout had in other places than its plan: the plan as it was done, or null when both agree. */
  function asDone(s: Session): Routine | null {
    const r = routines.find((x) => same(x.name, s.routine));
    if (!r) return null;
    const left = [...r.exercises], exercises = s.exercises.map((e) => {
      const i = left.findIndex((p) => same(p.name, e.name)), p = i < 0 ? null : left.splice(i, 1)[0], t = p && target(p.target);
      return { name: p?.name ?? e.name, target: p && (t!.say || t!.superset === !!e.superset) ? p.target : targetText({ ...(t ?? { sets: e.sets.map(({ pr: _, ...x }) => x) }), superset: e.superset }) };
    });
    const names = (l: { name: string; target: string }[]) => l.map((p) => `${p.name.toLowerCase()} ${target(p.target).superset}`).join("|");
    return names(exercises) === names(r.exercises) ? null : { ...r, exercises };
  }
  let justDone = $state(""); // the workout that was just finished: only then it asks about the plan
  /** Puts an exercise of the library into a workout. */
  const addTo = (m: Move, name: string) => { const own = known.find((k) => gymLib.of(k)?.id === m.id) ?? m.name; return change(routines.map((r) => (r.name === name ? { ...r, exercises: [...r.exercises, { name: own, target: "3x8" }] } : r)), "Added", `${own} to ${name}`); };
  const lastOf = (name: string) => sessions.findLast((s) => same(s.routine, name));
  const muscles = $derived(gymLib.ready ? weekOf(thisWeek, gymLib.of) : null);
  const most = $derived(Math.max(10, ...(muscles?.sets.map((g) => g.n) ?? [])));
  // the user's own names beside those of the library (Match.svelte).
  const mine = $derived(ownNames(routines, sessions));
  let matching = $state<{ only?: string } | null>(null), keptNames = $state("");
  const matches = $derived(loaded && gymLib.ready && view.k === "library" ? pairs(mine, gymLib.all).length : 0);
  const seeKept = () => lastRenamed().then((k) => { keptNames = k; }, () => {});
  $effect(() => { if (view.k === "library") seeKept(); });
  /** The open views and a workout that is still open carry the names too. */
  function carryNames(all: { from: string; to: string }[]) {
    const to = (name: string) => all.find((r) => same(r.from, name))?.to ?? name;
    if (draft) {
      for (const e of [...draft.exercises, ...(draft.was?.exercises ?? [])]) e.name = to(e.name);
      localStorage.setItem(DRAFT, JSON.stringify(draft));
    }
    for (const v of [view, ...trail.map((t) => t.view)]) if (v.k === "exercise") v.name = to(v.name);
  }
  async function replaceNames(all: { from: string; to: string }[]) {
    saving = true;
    let why = "";
    try {
      const kept = await rename(all), turned = all.map((r) => ({ from: r.to, to: r.from }));
      carryNames(all);
      await load();
      keptNames = kept;
      offerBack("Replaced", all.length === 1 ? all[0].from : `${all.length} exercises`, async () => { await renameBack(kept); carryNames(turned); await seeKept(); });
    } catch (e) { why = String(e); await load(); }
    saving = false;
    return why;
  }
  async function namesBack() {
    try { await renameBack(keptNames); await seeKept(); await load(); return ""; } catch (e) { return String(e); }
  }
  let coach = $state<Advice>();
  let inside = $state(false); // an exercise is open in the library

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
  function onkey(e: KeyboardEvent) {
    if (e.key !== "Escape" || phone.current) return; // a phone's Back is above, and Escape there does the same
    if (e.defaultPrevented || document.querySelector("[role=dialog]:not([inert] *)")) return; // a window lies over the page
    if (view.k === "session" || view.k === "exercise" || view.k === "library") back();
    else if (view.k === "plan") leave();
  }
  /** The bar that is marked: the most weight, or the most reps for a lift without one. The latest of equals. */
  const topDay = $derived.by(() => { const v = (l: (typeof liftLog)[number]) => (liftLog.some((x) => x.top.kg) ? l.top.kg + (l.top.secs ?? l.top.reps) / 1e5 : l.most), s = liftLog.slice(-16), m = Math.max(...s.map(v)); return s.findLast((l) => v(l) === m); });
  const shown = $derived.by(() => { const v = view; return v.k === "session" ? sessions.find((s) => s.date === v.date && s.n === v.n) : undefined; });
  const lift = $derived(view.k === "exercise" ? (view as { name: string }).name : "");
  const liftLog = $derived(sessions.flatMap((s) => {
    const every = setsOf(s, lift), sets = every.some((x) => !isWarm(x)) ? every.filter((x) => !isWarm(x)) : every;
    if (!sets.length) return [];
    const top = sets.reduce((a, b) => (b.kg > a.kg || (b.kg === a.kg && (b.secs ?? b.reps) > (a.secs ?? a.reps)) ? b : a));
    return [{ date: s.date, n: s.n, top, most: Math.max(...sets.map((x) => x.secs ?? x.reps)), pr: sets.some((x) => x.pr), sets }];
  }));
</script>

<svelte:window onkeydown={onkey} />

{#if bad.length && view.k === "home"}<p class="soft beside" role="status">Could not read the workouts of {bad.slice(0, 3).map((d) => fmt(d, { day: "numeric", month: "short", year: "numeric" })).join(", ")}{bad.length > 3 ? ` and ${bad.length - 3} more days` : ""}. All others are here.</p>{/if}
{#if note}<p class="soft beside" role="status">{note}</p>{/if}
{#if problem}<p class="problem" role="alert">{problem}{#if problem.includes("Changed on disk")} <button class="ghost" onclick={load}>Reload</button>{/if}</p>{/if}

{#if view.k === "log" && draft}
  <Logger bind:draft history={sessions} {saving} onfinish={finish} oncancel={() => close()} onrest={keepRest} />
{:else if view.k === "plan"}
  {@const at = view.at}
  {#key at}<Plan routine={routines[at] ?? { name: freshName(), exercises: [] }} fresh={at >= routines.length} {known} {saving} onsave={(r) => keepPlan(at, r)} oncancel={back} ondelete={() => dropPlan(at)} />{/key}
{:else if view.k === "library"}
  <header class="page-head">
    <div><h1 class="page-title rise" style="--d: 40ms">Exercises</h1></div>
    <div class="acts rise" style="--d: 70ms">{#if !inside}{#if matches || keptNames}<button class="btn" onclick={() => (matching = {})}>Your exercises</button>{/if}<button class="ghost" onclick={back}>Back</button>{/if}</div>
  </header>
  <section class="card panel" data-tell="Look up an exercise and see how it goes">
    <Finder bind:inside>
      {#snippet act(m)}{#if routines.length}<Select label="Add {m.name} to a workout" value="" options={[{ value: "", label: "Add to a workout" }, ...routines.map((r) => ({ value: r.name, label: r.name }))]} onchange={(v) => { if (v) addTo(m, v); }} />{/if}{/snippet}
    </Finder>
  </section>
  <details class="from"><summary>Where the exercises come from</summary>
    <p class="soft">The moving bodies are by TalktoFit, built on gym3d, and drawn with three.js. All three are free to use and to copy.</p>
    {#await import("$lib/gym/body/licences.txt?raw") then t}<pre>{t.default}</pre>{/await}
  </details>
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
  {#if justDone === `${s.date} ${s.n}`}{@const now = asDone(s)}{#if now}
    <section class="card ask"><p>You did it another way than the plan of {now.name}.</p><button class="btn" disabled={saving} onclick={async () => { if (await change(routines.map((r) => (same(r.name, now.name) ? now : r)), "Changed", now.name)) justDone = ""; }}>Keep it for next time</button></section>
  {/if}{/if}
  <div class="cols">
    {#each s.exercises as e, i}
      <button class="card ex rise" style:--d="{90 + i * 30}ms" onclick={() => open({ k: "exercise", name: e.name })}>
        <span class="ex-name">{e.name}{#if e.superset && s.exercises[i + 1]}<small> superset with {s.exercises[i + 1].name}</small>{/if}</span>
        <span class="chips">
          {#each e.sets as x}<span class="chip" class:pr={x.pr}>{#if x.kind}<small>{KINDS[x.kind]}</small>{/if}{x.secs ? setText(x) : `${x.kg ? kg(x.kg) : "bw"} × ${x.reps}`}{#if x.pr}<b>PR</b>{/if}</span>{/each}
        </span>
      </button>
    {/each}
  </div>
{:else if view.k === "exercise"}
  {@const bare = !liftLog.some((l) => l.top.kg)}
  {@const timed = bare && liftLog.some((l) => l.top.secs)}
  {@const move = gymLib.of(lift)}
  <header class="page-head">
    <div><h1 class="page-title own rise" style="--d: 40ms">{lift} history</h1></div>
    <div class="acts rise" style="--d: 70ms">{#if gymLib.ready && !gymLib.all.some((m) => same(m.name, lift))}<button class="ghost" onclick={() => (matching = { only: lift })}>Another name</button>{/if}<button class="ghost" onclick={back}>Back</button></div>
  </header>
  <section class="card panel rise" style="--d: 80ms">
    <div class="hh"><h2>{timed ? "Longest time" : bare ? "Most reps in a set" : "Top set weight"}</h2>{#if topDay}<b class="top serif-i">{timed ? clock(topDay.most) : bare ? `${topDay.most} reps` : setText(topDay.top)}</b>{/if}</div>
    <Bars height={220} id="lift:{lift}" bars={liftLog.slice(-16).map((l) => ({ value: bare ? l.most : l.top.kg, label: fmt(l.date, { day: "numeric", month: "short" }), title: `${fmt(l.date, { day: "numeric", month: "short" })}: ${timed ? clock(l.most) : bare ? `${l.most} reps` : setText(l.top)}`, hi: l === topDay, says: l !== topDay ? "" : timed ? clock(l.most) : bare ? `${l.most}` : `${kg(l.top.kg)} kg` }))} />
  </section>
  <section class="card panel rise" style="--d: 110ms">
    <h2>Every session</h2>
    <ul class="log">
      {#each [...liftLog].reverse() as l (`${l.date} ${l.n}`)}
        <li><button onclick={() => open({ k: "session", date: l.date, n: l.n })}>
          <span class="when">{fmt(l.date, { weekday: "short", day: "numeric", month: "short" })}</span>
          <span class="what">{l.sets.map((x) => (x.secs ? setText(x) : `${x.kg ? kg(x.kg) : "bw"}×${x.reps}`)).join(", ")}</span>
          {#if l.pr}<span class="pill gold">PR</span>{/if}
        </button></li>
      {/each}
    </ul>
  </section>
  {#if move}<section class="card panel rise" style="--d: 140ms"><h2>How it goes</h2><MoveView {move} /></section>{/if}
{:else}
  <header class="page-head">
    <div>
      <h1 class="page-title rise" style="--d: 40ms">Fitness</h1>
    </div>
    <div class="acts rise" style="--d: 70ms"><EditCards page="fitness" />
      <button class="btn" onclick={() => open({ k: "library" })}>Exercises</button>
    </div>
    {#if !loaded || sessions.length || routines.length}<HeadArt name="empty/fitness" />{/if}
  </header>

  <div class="two">
    {#snippet starter(go: string, act: () => void)}
        <div class="actions">
          <button class="btn go" class:pri={!hero} disabled={!loaded && !draft} onclick={act}>
            <svg viewBox="0 0 16 16" aria-hidden="true"><path class="full" d="M5 3.4v9.2l7.4-4.6z" /></svg>{go}
          </button>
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
      <section class="card panel blank rise">
        <Art name="empty/fitness" width={190} />
        <p>Start free, and add exercises as you go. Or make your workouts below, then each waits here on its day.</p>
        {@render starter("Start a workout", () => start(null))}
      </section>
    {:else}<section class="card panel"><Skeleton id="fit.hero" lines={5} h={300} /></section>{/if}
    {/snippet}

    {#snippet thisWeekCard()}
    <section class="card panel rise" style="--d: 90ms" use:hold={{ id: "fitness-week", wait: !loaded && !sessions.length }}>
      <div class="hh"><h2>This week</h2><span class="soft num">{!routines.length && !thisWeek.length ? "" : thisWeek.length > goal ? `${thisWeek.length} workouts` : `${thisWeek.length} of ${goal}`}{run > 1 ? `, ${run} weeks in a row` : ""}</span></div>
      <ul class="week">
        {#each week as d (d.on)}
          <li class:now={d.on === today.now} use:tip={d.says} aria-label={d.says}>
            <span class="day" class:did={d.did} class:plan={!d.did && d.names.length} class:more={d.names.length > 1}>{#each d.names.slice(-2) as name, i (i)}<RoutineIcon {name} />{/each}</span>{fmt(d.on, { weekday: "short" })}
          </li>
        {/each}
      </ul>
      <p class="soft">{after} {hasDays ? "Your gym days stand in the calendar too." : routines.length ? "Give a workout its days, then it stands in the calendar too." : ""}</p>
    </section>
    {/snippet}
    <Cards group="fitness" cards={[{ id: "next", label: "Your next workout" }, { id: "week", label: "This week" }]} card={one} />
  </div>

  <section class="shelf" bind:this={shelf} data-tell="Your workouts: start one, or change what is in it">
    <div class="hh"><h2>Workouts</h2>
      {#if routines.some((r) => r.exercises.length)}<button class="btn" disabled={advice.busy || !loaded} onclick={() => coach?.ask()}>Ask Claude to check them</button>{/if}</div>
    <Advice bind:this={coach} {routines} onapply={(next, what) => change(next, "Changed", what)} />
    <ul class="wos">
      {#if !loaded && !routines.length}{#each { length: 3 } as _, i (i)}<li class="card"><Skeleton id="wo.{i}" lines={3} h={150} /></li>{/each}
      {:else}
        {#each routines as r, i (r.name)}
          {@const was = lastOf(r.name)}
          <li class="card wo">
            <button class="face" onclick={() => open({ k: "plan", at: i })} aria-label="Change {r.name}">
              <b>{r.name}</b>
              <small>{[r.when?.trim(), was ? `last ${ago(was.date, noon).replace(/^[TY]/, (c) => c.toLowerCase())}` : "not done yet"].filter(Boolean).join(" · ")}</small>
              <span class="pics">{#each r.exercises.slice(0, 5) as p, k (k)}<span><Still id={gymLib.of(p.name)?.id} name={p.name} /></span>{/each}</span>
              <small class="names">{r.exercises.map((p) => p.name).join(", ") || "Nothing in it yet"}</small>
            </button>
            <div class="do"><button class="btn start" disabled={!loaded || !!draft} aria-label="Start {r.name}" onclick={() => start(r)}>Start</button><button class="btn" onclick={() => open({ k: "plan", at: i })} aria-label="Change {r.name}, its days and exercises">Change</button></div>
          </li>
        {/each}
        <li class="card wo own2">
          <button class="btn" disabled={!loaded} onclick={() => open({ k: "plan", at: routines.length })}>+ New workout</button>
          <button class="btn start" disabled={!loaded || !!draft} onclick={() => start(null)}>Free session</button>
          <small>A free session has no plan: add as you go.</small>
        </li>
      {/if}
    </ul>
  </section>

  {#if muscles && thisWeek.length}
    <Fold name="Muscles this week" hint={muscles.none.length ? `Left out so far: ${said([...muscles.none]).toLowerCase()}` : "Every muscle had a turn"} bind:open={folds.muscles}>
      <ul class="mus">{#each muscles.sets.toSorted((a, b) => b.n - a.n) as g (g.group)}<li class:none={!g.n}><span>{g.group}</span><i><b style:transform="scaleX({g.n / most})"></b></i><span class="num">{g.n ? `${g.n} ${g.n === 1 ? "set" : "sets"}` : "none"}</span></li>{/each}</ul>
      <p class="soft">Hard sets, without warm-ups. A muscle that only helps counts half.{muscles.other.length ? ` Not counted, as the library does not know them: ${muscles.other.join(", ")}.` : ""}</p>
    </Fold>
  {/if}
  <Fold name="Lifts" hint={record ? `Newest best set: ${record}` : "How strong each one got"} bind:open={folds.lifts}>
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
          </button></li>
        {/each}
      </ul>
      {#if history.length > histN}<button class="more" onclick={() => (histN += 20)}>Load more</button>{/if}
    {:else if !loaded}<Skeleton id="sessions" lines={6} h={300} />{:else}<p class="empty">No workouts yet.</p>{/if}
  </Fold>
{/if}

{#if matching}<Match own={mine} only={matching.only} kept={!!keptNames} onreplace={replaceNames} onback={namesBack} onclose={() => (matching = null)} />{/if}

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
  .soft { font-size: 14.5px; color: var(--ink-soft); }
  p.soft { margin: 0; }
  p.beside { margin-bottom: 8px; }

  .week { display: grid; grid-template-columns: repeat(7, 1fr); align-items: end; margin: 8px 0 20px; padding: 0; list-style: none; }
  .week li { display: grid; justify-items: center; gap: 6px; font-size: 14px; color: var(--ink-soft); }
  .week .now { color: var(--accent); font-weight: 700; }
  .day { width: 42px; height: 42px; display: grid; place-items: center; border-radius: 50%; color: var(--accent); background: color-mix(in oklab, var(--accent) 8%, var(--card)); }
  .day.more { grid-auto-flow: row; align-content: center; gap: 0; height: 74px; border-radius: 21px; } /* two workouts on one day */
  .day.plan { background: none; box-shadow: inset 0 0 0 1.6px var(--accent); }
  .day.did { background: var(--accent); color: var(--accent-ink); }
  .day :global(.ic) { border: 0; color: inherit; }
  .day :global(b) { background: var(--card); color: var(--ink); }

  .month { max-width: 420px; margin: 2px 0 10px; }
  .grew { flex: none; }
  .blank { position: relative; align-items: center; justify-content: center; text-align: center; }
  .blank p { margin: 6px 0 0; max-width: 40ch; color: var(--ink-soft); }
  .blank :global(.art) { margin: 0; }

  .vm { flex: none; font-size: 12.5px; color: var(--ink-faint); font-variant-numeric: tabular-nums; }

  .cols { display: grid; grid-template-columns: repeat(auto-fill, minmax(320px, 1fr)); gap: 14px; margin-bottom: 14px; }
  .top { font-size: 34px; line-height: 1.1; font-weight: 400; color: var(--gold); white-space: nowrap; }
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

  .shelf { margin: 26px 0 10px; scroll-margin-top: calc(var(--top) + 12px); }
  .wos { display: grid; grid-template-columns: repeat(auto-fill, minmax(270px, 1fr)); gap: 14px; margin: 0; padding: 0; list-style: none; }
  .wo { display: flex; flex-direction: column; padding: 16px 16px 14px; }
  .face { flex: 1; display: grid; align-content: start; gap: 2px; text-align: left; border-radius: 12px; }
  .face b { font-size: 21px; font-weight: 700; letter-spacing: -0.01em; overflow-wrap: anywhere; }
  .wo small { font-size: 14px; color: var(--ink-soft); }
  .names { display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; }
  .pics { display: grid; grid-template-columns: repeat(5, minmax(0, 1fr)); gap: 5px; margin: 10px 0 8px; }
  .pics > span { padding: 2px; border-radius: 12px; background: color-mix(in oklab, var(--accent) 6%, var(--card)); }
  .do { display: flex; gap: 8px; margin-top: 12px; }
  .do .btn { flex: 1; }
  .start:not(:disabled) { background: var(--accent-tint); color: var(--accent); }
  .own2 { justify-content: center; gap: 10px; text-align: center; }
  .mus { margin: 0 0 10px; padding: 0; list-style: none; }
  .mus li { display: grid; grid-template-columns: 110px minmax(0, 1fr) 64px; align-items: center; gap: 14px; min-height: 32px; }
  .mus i { height: 10px; border-radius: 5px; background: var(--hover); overflow: hidden; }
  .mus i b { display: block; height: 100%; border-radius: 5px; background: var(--accent); transform-origin: left; }
  .mus .none { color: var(--ink-soft); }
  .mus .num { text-align: right; }
  .ask { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 10px; margin-bottom: 14px; padding: 12px 18px; }
  .ask p { margin: 0; }
  .ex-name small, .chip small { font-size: 13px; font-weight: 500; color: var(--ink-soft); }
  .from { margin: 4px 0 20px; font-size: 14px; color: var(--ink-soft); }
  .from summary { cursor: pointer; }
  .from pre { white-space: pre-wrap; font-size: 12.5px; }

  .empty { margin: 0; color: var(--ink-faint); }
  .problem { margin: 0 0 12px; color: var(--accent); font-size: 12px; }

  /* Phone: the start button first and full width, cards in two columns, lists in one. */
  @media (max-width: 720px) {
    .acts { flex: 1 1 100%; }
    .actions, .acts { flex-wrap: wrap; }
    .primary, .ghost { justify-content: center; min-height: 44px; }
    .acts .ghost { flex: 1; padding: 0 10px; font-size: 14px; white-space: nowrap; }
    .two { grid-template-columns: minmax(0, 1fr); gap: 10px; margin-bottom: 6px; }
    .go { flex: 1 1 100%; min-height: 60px; font-size: 19px; }
    .day { width: 38px; height: 38px; }
    .day.more { height: 70px; }
    .grew { display: none; }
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
    .panel .hh, .shelf .hh { flex-wrap: wrap; gap: 8px; }
    .more { min-height: 44px; }
    .problem { font-size: 14px; }
  }
</style>
