<!-- The bell in the top bar. It opens large in the middle of the window, as Anything does: what is near, what the day still holds with a tick
     to do it from here, and this PC. The x puts a line away until it changes; a calm line goes once it was opened. The small jobs stand folded
     at the end, and nothing on the screen ever speaks of them.
     What is news shows as one large card in the middle for some seconds. With another program in front the same card stands in the middle of the screen (pill/window.rs).
     It reads on open, when the window comes back, and every 5 minutes while the window shows. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { card, from } from "$lib/ui/pop";
  import { portal } from "$lib/media/portal";
  import Unfold from "$lib/ui/Unfold.svelte";
  import TabIcon from "$lib/icons/TabIcon.svelte";
  import { page } from "$app/state";
  import { flip } from "svelte/animate";
  import { fade } from "svelte/transition";
  import { allTasks, setDone, setHabit, type Task } from "$lib/plan";
  import { updates } from "$lib/pc/updates.svelte";
  import { sky } from "$lib/overview/morning-logic";
  import { goto } from "$app/navigation";
  import { here, lookHere } from "$lib/life/here.svelte";
  import { onPhone } from "$lib/phone";
  import { summary, pageOn, shownCalendars, type Summary } from "$lib/overview/overview";
  import { upcomingBirthdays } from "$lib/life/life-logic";
  import { AREAS } from "$lib/nav";
  import { prefs } from "$lib/prefs.svelte";
  import { isOff } from "$lib/prefs-logic";
  import { offerBack } from "$lib/undo.svelte";
  import { ymd } from "$lib/plan-logic";
  import { swapDone } from "$lib/motion";
  import ScanNote from "./ScanNote.svelte";
  import { lookScan, scan } from "$lib/media/scan.svelte";
  import { inBell, ring, waitsForYou } from "$lib/media/scan-logic";
  import { items, fresh, dismissed, earlier, missed, large, todoKey, aside, type Item, type Said } from "./bell-logic";
  import type { Due } from "$lib/documents/logic";
  import { fmtDate, fmtTime } from "$lib/fmt";

  let { open, toggle }: { open: boolean; toggle: (v: boolean) => void } = $props();

  type Ev = { id: string; title: string; start: string; all_day: boolean };
  let now = $state(new Date());
  let sum = $state.raw<Summary>();
  let events: Ev[] = $state.raw([]);
  let papers: Due[] = $state.raw([]);
  let failed = $state(0);
  let tasks: Task[] = $state.raw([]);
  let weather = $state.raw<{ temp: number; min: number; max: number; code: number } | null>(null);
  let free: { title: string; until: string }[] = $state.raw([]);
  let minutes = $state(0); // of today's Updates
  let kept: string[] = $state([]); // ticked while the bell is open
  let problem = $state("");
  let btn = $state<HTMLButtonElement>();

  const KEY = "bell.off";
  let off: string[] = $state((() => { try { return JSON.parse(localStorage.getItem(KEY) ?? "[]"); } catch { return []; } })());
  const save = () => { try { localStorage.setItem(KEY, JSON.stringify(off)); } catch {} };
  const put = (key: string) => { off = dismissed(off, key); save(); };
  function dismiss(key: string, what: string) {
    put(key);
    box?.focus({ preventScroll: true });
    offerBack("Hidden:", what, async () => { off = off.filter((k) => k !== key); save(); box?.focus({ preventScroll: true }); });
  }

  const today = $derived(ymd(now));
  const newApps = $derived.by(() => {
    const u = updates.state;
    if (!u || u.missing || !pageOn("/pc/apps") || onPhone()) return undefined;
    const open = u.items.filter((i) => i.ok !== true && !i.held), on = updates.now || u.doing;
    return { doing: on ? (u.items.find((i) => i.id === on)?.name ?? "an app") : "", ready: open.map((i) => i.id), names: open.map((i) => i.name) };
  });
  const list = $derived(items({
    now, today, events, failed, tasks, kept, weather, minutes,
    free,
    habits: sum?.habits ? { left: sum.habits_left, of: sum.habits } : undefined,
    reset: sum?.reset_left, journal: !!sum?.journal && !sum.journal_today, cleaning: sum?.cleaning_due, deadline: sum?.deadline, trip: sum?.trip, moved: here.now?.was ? here.now : null,
    apps: newApps,
    births: upcomingBirthdays(sum?.births ?? [], today, 1), dates: sum?.dates, papers,
    off: (href) => isOff(AREAS, prefs.hidden, href.split("#")[0]),
  }).filter((i) => !off.includes(i.key)));
  // Two columns: what there is to do, and what is good to know.
  const near = $derived(list.filter((i) => i.group === "now")), first = $derived(list.filter((i) => i.group !== "now" && !aside(i))), second = $derived(list.filter((i) => i.group !== "now" && aside(i)));
  // The scan of his photos: the one thing here without a time, because he asked for it. It only counts while it waits for a press, and
  // "Not now" puts that away for a week. A scan that runs has no number: a ring round the bell shows how far it is, also while the bell is shut.
  const scanKey = $derived(`scan ${Math.floor(now.getTime() / (7 * 864e5))}`);
  const scanAsks = $derived(waitsForYou(scan.now) && !off.includes(scanKey) && pageOn("/photos"));
  const scanShows = $derived(pageOn("/photos") && inBell(scan.now, scan.pressed) && (scanAsks || !waitsForYou(scan.now)));
  const far = $derived(pageOn("/photos") ? ring(scan.now) : undefined);
  let said: Said[] = $state.raw([]);
  let seen = $state(Number(localStorage.getItem("bell.seen")) || 0); // when the panel was last open
  const before = $derived(earlier(said.filter((s) => !s.topic.startsWith("script ")), now));
  const count = $derived(list.filter((i) => !i.calm && !i.done).length + +scanAsks + missed(before, seen));
  const when = (at: number) => `${ymd(new Date(at)) === today ? "" : `${fmtDate(new Date(at), { weekday: "long" })} `}${fmtTime(new Date(at), { hour: "2-digit", minute: "2-digit" })}`;

  const readTasks = () => (pageOn("/plan") ? allTasks().then((t) => (tasks = t)) : null);
  const readRest = () => Promise.allSettled([
    !pageOn("/photos/albums/documents") || onPhone() ? null : invoke<Due[]>("documents_due").then((d) => (papers = d ?? [])),
    summary(ymd(new Date())).then((s) => (sum = s)),
    !pageOn("/calendar") ? (events = []) : shownCalendars().then((calendars) => invoke<Ev[]>("calendar_events", { calendars, from: new Date().toISOString(), to: new Date(new Date().setHours(48, 0, 0, 0)).toISOString() })).then((e) => (events = e)),
    readTasks(),
    prefs.town ? invoke<typeof weather>("weather").then((w) => (weather = w)) : null,
    !onPhone() && pageOn("/games/discover") ? invoke<typeof free | null>("free_games").then((g) => (free = (g ?? []).filter((x) => x.until))) : null,
    pageOn("/updates") ? invoke<{ date: string; minutes: number } | null>("updates_today").then((e) => (minutes = e?.date === ymd(new Date()) ? Math.max(1, Math.round(e.minutes || 0)) : 0)) : null,
    onPhone() || !pageOn("/travel") ? null : lookHere(),
    onPhone() ? null : updates.open(false),
    onPhone() ? null : invoke<{ failed?: number }>("backup_info", { dir: prefs.backupDir || null }).then((b) => (failed = b.failed ?? 0)),
  ]);
  const MIN = 60_000;
  let lastRest = 0;
  let ready = $state(false); // every read answered once: from here on a new line is news
  async function look(all = false) {
    now = new Date();
    invoke<Said[]>("pill_said").then((s) => (said = s ?? [])).catch(() => {});
    lookScan();
    const t = Date.now(), jobs: Promise<unknown>[] = [];
    if (all || t - lastRest >= 5 * MIN) { lastRest = t; jobs.push(readRest()); }
    await Promise.all(jobs);
    if (jobs.length) ready = true;
  }
  $effect(() => {
    const first = setTimeout(() => look(true), 1500); // the page in front reads its own things first
    const each = setInterval(() => { if (!document.hidden) look(); }, MIN);
    const large = onPc ? setInterval(() => { if (document.hasFocus()) sayLarge(); }, 3000) : 0;
    const back = () => { if (ready) look(); };
    window.addEventListener("focus", back);
    return () => { clearTimeout(first); clearInterval(each); clearInterval(large); window.removeEventListener("focus", back); };
  });

  // What comes up by itself is remind.rs's to say: large here while Life OS is in front, else in the middle of the screen. All other
  // lines wait here without a word. In a browser nobody else says it, so there an event that comes near does.
  const onPc = !("web" in document.documentElement.dataset);
  let known: Set<string> | null = null;
  let toast = $state<{ title: string; sub: string; href: string; icon?: string; opens: boolean } | null>(null);
  let told = Date.now();
  $effect(() => {
    if (!ready || onPc) return;
    const near = list.filter((i) => i.group === "now"), news = fresh(known, near.map((i) => i.key));
    known = new Set([...(known ?? []), ...near.map((i) => i.key)]);
    const event = near.find((x) => news.includes(x.key));
    if (event && !open && !document.hidden) toast = { ...event, icon: "/calendar/day", opens: false };
  });
  /** What the pill left to this window, because it is in front. */
  async function sayLarge() {
    if (open || toast || document.fullscreenElement) return;
    const n = large(await invoke<Said[]>("pill_said").then((s) => (said = s ?? []), () => []), told, Date.now());
    if (!n || open || toast) return;
    told = n.at;
    toast = { title: n.title, sub: n.line, href: n.page && n.page !== "bell" ? n.page : "", icon: n.page && n.page !== "/" && n.page !== "bell" ? n.page.split(/[?#]/)[0].replace(/\/$/, "") : ICON[n.kind], opens: !n.page || n.page === "bell" };
  }
  const ICON: Record<string, string> = { event: "/calendar/day", birthday: "/people", todo: "/plan", photos: "/photos" };
  /** Another page has something to say once, such as a plan that is ready. */
  $effect(() => {
    const say = (e: Event) => { toast = { opens: false, ...(e as CustomEvent<{ title: string; sub: string; href: string; icon?: string }>).detail }; };
    window.addEventListener("tell", say);
    return () => window.removeEventListener("tell", say);
  });
  let over = $state(false); // the mouse rests on it: it waits
  // It never comes under a hand: it waits until the mouse stood still for a moment. A press or the wheel beside it sends it away, the bell keeps the line.
  let shown = $state(false), moved = 0;
  $effect(() => {
    const go = () => { moved = Date.now(); }, away = (e: Event) => { moved = Date.now(); if (shown && !(e.target as Element).closest?.(".belltoast")) toast = null; };
    window.addEventListener("pointermove", go, { passive: true });
    window.addEventListener("pointerdown", away, true);
    window.addEventListener("wheel", away, { passive: true, capture: true });
    return () => { window.removeEventListener("pointermove", go); window.removeEventListener("pointerdown", away, true); window.removeEventListener("wheel", away, true); };
  });
  $effect(() => {
    if (!toast) { shown = over = false; return; }
    const t = setInterval(() => { if (Date.now() - moved > 1200) { shown = true; clearInterval(t); } }, 200);
    return () => clearInterval(t);
  });
  $effect(() => {
    if (!toast || !shown || over) return;
    const t = setTimeout(() => (toast = null), 9000);
    return () => clearTimeout(t);
  });
  function follow() {
    const t = toast;
    toast = null;
    if (t?.opens) toggle(true); else if (t) goto(t.href);
  }
  const iconOf = (i: Pick<Item, "href" | "icon">) => i.icon ?? i.href.split(/[?#]/)[0].replace(/\/$/, "");

  // Done from here. The line stays with its tick until the bell is shut, so a wrong press can be taken back.
  const again = () => window.dispatchEvent(new Event("focus")); // open pages read their file again
  const keep = (k: string) => { if (!kept.includes(k)) kept = [...kept, k]; };
  async function tick(x: Item) {
    const t = x.task as Task, id = todoKey(t);
    keep(id);
    tasks = tasks.map((y) => (y === t ? { ...y, done: !t.done } : y));
    try { await setDone(t.file, t, !t.done); again(); } catch (e) { problem = String(e); }
    await readTasks();
  }
  async function habit(name: string) {
    if (!sum) return;
    const on = sum.habits_left.includes(name);
    keep(name);
    sum = { ...sum, habits_left: on ? sum.habits_left.filter((h) => h !== name) : [...sum.habits_left, name] };
    try { await setHabit(ymd(new Date()), name, on); again(); } catch (e) { problem = String(e); await summary(today).then((s) => (sum = s), () => {}); }
  }
  function visit(i: Item) { if (i.calm && i.kind !== "habits") put(i.key); toggle(false); }
  $effect(() => { if (minutes && page.url.pathname.startsWith("/updates")) { const k = `paper ${today}`; if (!off.includes(k)) put(k); } });
  let old = $state(false); // what the pill said before

  // The keys go into the panel as it opens. Tab past its last line closes it, so it never stands open behind the hand.
  let box = $state<HTMLElement>();
  $effect(() => box?.focus({ preventScroll: true }));
  const left = (e: FocusEvent) => { const to = e.relatedTarget as Node | null; if (to && !box?.contains(to) && !btn?.contains(to) && !(to as Element).closest?.(".undo")) toggle(false); }; // the Undo of a hidden line lies beside the panel
  // Its button opens the panel, and so do the small message and a click on the pill: all of them count as seen.
  $effect(() => {
    if (!open) return void (kept = []);
    toast = null;
    problem = "";
    old = false;
    const t = (seen = Date.now());
    try { localStorage.setItem("bell.seen", String(t)); } catch {}
    swapDone().then(() => look(true));
  });
</script>

<button class="bell" bind:this={btn} class:on={open} aria-label={count ? `Waiting for you, ${count}` : "Waiting for you"} {...far === undefined ? {} : { "aria-description": `Scanning your photos, ${Math.floor(far * 100)}%` }} aria-haspopup="dialog" aria-expanded={open} onclick={() => toggle(!open)}>
  {#if far !== undefined}<svg class="ring" viewBox="0 0 36 36" aria-hidden="true"><circle cx="18" cy="18" r="16.5" /><circle class="far" cx="18" cy="18" r="16.5" pathLength="100" stroke-dasharray="{Math.max(3, far * 100)} 100" /></svg>{/if}
  <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6.5 16.8v-5.6a5.5 5.5 0 0 1 11 0v5.6l1.5 1.7H5zM10.2 21a2 2 0 0 0 3.6 0" /></svg>
  {#if count}<b aria-hidden="true">{count > 9 ? "9+" : count}</b>{/if}
</button>

{#snippet line(i: Item)}
  <div class="line" class:done={i.done}>
    {#if i.task}
      <button class="tick" role="checkbox" aria-checked={!!i.done} aria-label={i.title} onclick={() => tick(i)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 8.5l2.6 2.5L12 5.5" /></svg></button>
    {:else}<span class="ic" aria-hidden="true"><TabIcon of={iconOf(i)} /></span>{/if}
    <a href={i.href} onclick={() => visit(i)}><b>{i.title}</b>{#if i.sub}<span>{i.sub}</span>{/if}</a>
    {#if i.all}<button class="btn sm" onclick={() => updates.add(i.all!)}>{i.all.length === 1 ? "Update" : "Update all"}</button>{/if}
    <button class="x" aria-label="Hide {i.title}" onclick={() => dismiss(i.key, i.title)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8" /></svg></button>
    {#if i.habits}
      <div class="habits">
        {#each i.habits as h (h)}{@const on = !sum?.habits_left.includes(h)}<button class="habit" class:on role="checkbox" aria-checked={on} onclick={() => habit(h)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 8.5l2.6 2.5L12 5.5" /></svg>{h}</button>{/each}
      </div>
    {/if}
  </div>
{/snippet}

{#snippet fold(name: string, n: number, on: boolean, press: () => void)}
  <button class="fold" aria-expanded={on} onclick={press}>{name}<span>{n}</span><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4.5 6.5L8 10l3.5-3.5" /></svg></button>
{/snippet}

{#if open}
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div class="bellbox palette float" use:portal role="dialog" aria-label="Waiting for you" tabindex="-1" bind:this={box} onkeydown={(e) => { if (e.key === "Escape") btn?.focus(); }} onfocusout={left} transition:from={() => btn}>
    <header>
      <h2>{fmtDate(now, { weekday: "long", day: "numeric", month: "long" })}</h2>
      {#if weather}<span>{sky(weather.code)}, {Math.round(weather.min)} to {Math.round(weather.max)}°</span>{/if}
    </header>
    {#snippet lines(some: Item[])}{#each some as i (i.key)}<div animate:flip={{ duration: 200 }} out:fade={{ duration: 120 }}>{@render line(i)}</div>{/each}{/snippet}
    <div class="in scrolls whole">
      {#if problem}<p class="bad" role="alert">{problem}</p>{/if}
      {#if near.length}<div class="near">{@render lines(near)}</div>{/if}
      <div class="cols" class:two={!!first.length && (!!second.length || scanShows)}>
        {#if first.length}<div>{@render lines(first)}</div>{/if}
        <div>
          {#if scanShows}<ScanNote onhide={() => dismiss(scanKey, "The scan of your photos")} onopen={() => toggle(false)} />{/if}
          {@render lines(second)}
          {#if !list.length && !scanShows}<p class="none">{ready ? "Nothing waits for you." : "Looking…"}</p>{/if}
      {#if before.length}
        {@render fold("Earlier", before.length, old, () => (old = !old))}
        <Unfold open={old}>
          {#each before as s (s.topic)}
            {#snippet words()}<b>{s.title}</b><span>{when(s.at)}{s.line ? ` · ${s.line}` : ""}{s.shown ? "" : " · you were busy"}</span>{/snippet}
            <div class="line old">
              {#if s.page && s.page !== "bell"}<a href={s.page} onclick={() => toggle(false)}>{@render words()}</a>{:else}<p>{@render words()}</p>{/if}
            </div>
          {/each}
        </Unfold>
      {/if}
        </div>
      </div>
    </div>
  </div>
{:else if toast && shown}
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div class="belltoast palette float" use:portal role="status" transition:card onpointerenter={() => (over = true)} onpointerleave={() => (over = false)}>
    <button class="say" onclick={follow}>
      <span class="ic" aria-hidden="true"><TabIcon of={toast.icon ?? "/calendar/day"} /></span>
      <span class="tx"><b>{toast.title}</b>{#if toast.sub}<span>{toast.sub}</span>{/if}</span>
    </button>
    <button class="x" aria-label="Close" onclick={() => { over = false; toast = null; }}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8" /></svg></button>
  </div>
{/if}

<style>
  .bell {
    position: relative; width: 36px; height: 36px; display: grid; place-items: center; border-radius: 999px; color: var(--ink-soft);
    transition: background-color 150ms var(--ease-out), color 150ms var(--ease-out), transform 120ms var(--ease-out);
  }
  .bell:active { transform: scale(0.95); }
  .bell.on { color: var(--accent); background: var(--accent-tint); }
  .bell svg { width: 18px; fill: none; stroke: currentColor; stroke-width: 1.7; stroke-linecap: round; stroke-linejoin: round; }
  /* How far the scan is. It begins at three o'clock, clear of the number, and stands still between two
     looks, so it costs nothing. */
  .bell .ring { position: absolute; inset: 0; width: 100%; height: 100%; stroke-width: 2.2; stroke: color-mix(in srgb, var(--accent) 22%, transparent); }
  .bell .ring .far { stroke: var(--accent); }
  .bell b {
    position: absolute; top: 1px; right: 0; min-width: 16px; height: 16px; padding: 0 4px; border-radius: 999px;
    background: var(--accent); color: var(--accent-ink); font-size: 11px; line-height: 16px; text-align: center; font-variant-numeric: tabular-nums;
  }
  .bellbox { width: min(920px, calc(100vw - 48px)); border-radius: 26px; display: flex; flex-direction: column; max-height: calc(100vh - var(--from) - 32px); --from: clamp(64px, 11vh, 130px); text-align: left; }
  .bellbox:focus-visible { outline: none; }
  header { flex: none; display: flex; align-items: baseline; gap: 14px; padding: 20px 26px 10px; }
  h2 { flex: 1; min-width: 0; margin: 0; font-size: 26px; font-weight: 600; letter-spacing: -0.02em; line-height: 1.2; }
  header span { flex: none; font-size: 14.5px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .in { flex: 1; min-height: 0; overflow: hidden auto; padding: 2px 14px 16px; --edge: 16px; }
  .cols { display: grid; gap: 0 20px; align-items: start; }
  .cols > div { min-width: 0; }
  .cols.two { grid-template-columns: minmax(0, 1.15fr) minmax(0, 1fr); }
  .line { display: flex; flex-wrap: wrap; align-items: center; gap: 0 4px; min-height: 52px; padding: 0 8px 0 12px; border-radius: 15px; transition: background-color 120ms var(--ease-out); }
  .ic, .tick { flex: none; width: 34px; height: 34px; display: grid; place-items: center; border-radius: 50%; --ic: 19px; --ic-m: 0; }
  .ic { background: var(--accent-tint); color: var(--accent); }
  .tick::before { content: ""; grid-area: 1 / 1; width: 25px; height: 25px; border-radius: 50%; border: 1.7px solid var(--ink-faint); transition: background-color 150ms var(--ease-out), border-color 150ms var(--ease-out); }
  .tick svg { grid-area: 1 / 1; z-index: 1; width: 15px; opacity: 0; transition: opacity 120ms var(--ease-out); }
  .tick svg, .habit svg { fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .tick:active { transform: scale(0.92); }
  .tick[aria-checked="true"] { color: var(--accent-ink); }
  .tick[aria-checked="true"]::before { background: var(--accent); border-color: var(--accent); }
  .tick[aria-checked="true"] svg { opacity: 1; }
  .line a, .line p { flex: 1; min-width: 0; min-height: 52px; margin: 0; display: grid; align-content: center; gap: 1px; padding: 6px 10px; border-radius: 12px; color: inherit; text-decoration: none; }
  .line b { font-size: 16px; font-weight: 600; line-height: 1.3; overflow: hidden; overflow-wrap: anywhere; display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; transition: color 150ms var(--ease-out); }
  .line span:not(.ic) { font-size: 13.5px; color: var(--ink-soft); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-variant-numeric: tabular-nums; }
  .done b { color: var(--ink-faint); text-decoration: line-through; }
  .near .line { min-height: 76px; margin: 6px 0 8px; padding-left: 16px; border-radius: 20px; background: var(--accent-tint); }
  .near .ic { width: 44px; height: 44px; --ic: 24px; background: var(--accent); color: var(--accent-ink); --ic-lit: var(--accent-ink); }
  .near b { font-size: 21px; letter-spacing: -0.01em; }
  .near a { padding-left: 14px; }
  .near a span { font-size: 15px; color: var(--ink); }
  .habits { flex: 1 0 100%; display: flex; flex-wrap: wrap; gap: 8px; padding: 2px 0 12px 44px; }
  .habit { display: inline-flex; align-items: center; gap: 7px; min-height: 36px; max-width: 100%; padding: 5px 15px 5px 11px; border-radius: 999px; background: var(--hover); font-size: 14px; font-weight: 550; overflow-wrap: anywhere; text-align: left; transition: background-color 150ms var(--ease-out), color 150ms var(--ease-out), transform 120ms var(--ease-out); }
  .habit svg { flex: none; width: 16px; opacity: 0.35; }
  .habit:active { transform: scale(0.97); }
  .habit.on { background: var(--accent); color: var(--accent-ink); }
  .habit.on svg { opacity: 1; }
  .x { flex: none; width: 34px; height: 34px; display: grid; place-items: center; border-radius: 50%; color: var(--ink-faint); transition: background-color 120ms var(--ease-out); }
  .x svg { width: 14px; height: 14px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  .fold { display: flex; align-items: center; gap: 8px; min-height: 40px; margin-top: 10px; padding: 0 12px; border-radius: 12px; font-size: 13.5px; font-weight: 700; color: var(--ink-soft); transition: background-color 120ms var(--ease-out); }
  .fold span { font-weight: 500; font-variant-numeric: tabular-nums; }
  .fold svg { width: 14px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; transition: transform 200ms var(--ease-out); }
  .fold[aria-expanded="true"] svg { transform: rotate(180deg); }
  .none, .bad { margin: 10px 12px 14px; font-size: 16px; color: var(--ink-soft); }
  .bad { color: var(--bad); }
  .belltoast { width: min(620px, calc(100vw - 48px)); display: flex; align-items: center; padding-right: 14px; border-radius: 28px; text-align: left; transform-origin: 50% 50%; }
  .say { flex: 1; min-width: 0; display: flex; align-items: center; gap: 20px; min-height: 112px; padding: 20px 8px 20px 26px; text-align: left; }
  .say .ic { width: 60px; height: 60px; --ic: 32px; }
  .say .tx { min-width: 0; display: grid; gap: 4px; }
  .say b { font-size: 25px; font-weight: 600; letter-spacing: -0.02em; line-height: 1.2; overflow-wrap: anywhere; display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }
  .say .tx span { font-size: 16px; color: var(--ink-soft); overflow-wrap: anywhere; }
  @media (hover: hover) and (pointer: fine) {
    .bell:hover { background: var(--soft); color: var(--ink); }
    .bellbox .line:hover, .fold:hover { background: var(--hover); }
    .near .line:hover { background: color-mix(in srgb, var(--accent) 20%, transparent); }
    .habit:not(.on):hover { background: var(--accent-tint); }
    .x:hover { background: var(--hover); color: var(--ink); }
  }
  @media (max-width: 1080px) { .bell { width: 32px; } }
  @media (max-width: 860px) { .cols.two { grid-template-columns: minmax(0, 1fr); } }
  @media (max-width: 720px) {
    .bell { width: 44px; height: 44px; }
    .bellbox { width: auto; --from: 14px; max-height: calc(100dvh - 160px); }
    .belltoast { width: auto; }
    header { padding: 16px 20px 8px; }
    h2 { font-size: 21px; }
    .in { padding: 2px 8px 12px; }
    .habits { padding-left: 0; }
    .habit { min-height: 44px; }
    .x, .tick, .fold { min-height: 44px; }
    .x { width: 44px; }
  }
</style>
