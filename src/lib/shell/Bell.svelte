<!-- The bell in the top bar: what waits for you now. Each line opens its page; the x hides it until it changes.
     A script stays until he says Run it or Don't run.
     It reads on open, when the window comes back, and while the window shows: scripts each minute, the rest every 5. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { pop } from "$lib/ui/pop";
  import { goto } from "$app/navigation";
  import Waiting, { type Script } from "./Waiting.svelte";
  import { onPhone } from "$lib/phone";
  import { factsOf, knownFacts, noteFacts, summary, pageOn, shownCalendars, type Summary } from "$lib/overview/overview";
  import { left as leftOf, setFacts, steps } from "$lib/overview/setup";
  import { upcomingBirthdays } from "$lib/life/life-logic";
  import { AREAS } from "$lib/nav";
  import { prefs } from "$lib/prefs.svelte";
  import { isOff } from "$lib/prefs-logic";
  import { ticked, ymd } from "$lib/plan-logic";
  import { habitList } from "$lib/plan-lists.svelte";
  import { swapDone } from "$lib/motion";
  import { items, fresh, dismissed, earlier, missed, onPill, quiet, called, canWait, type Said } from "./bell-logic";
  import type { Due } from "$lib/documents/logic";
  import { fmtDate, fmtTime } from "$lib/fmt";

  let { open, toggle }: { open: boolean; toggle: (v: boolean) => void } = $props();

  type Ev = { id: string; title: string; start: string; all_day: boolean };
  let now = $state(new Date());
  let scripts: Script[] = $state([]);
  let sum = $state.raw<Summary>();
  let events: Ev[] = $state.raw([]);
  let papers: Due[] = $state.raw([]);
  let backup: number | null = $state(null);
  let backupKnown = $state(false);
  let problem = $state("");
  let btn = $state<HTMLButtonElement>();

  const KEY = "bell.off";
  let off: string[] = $state((() => { try { return JSON.parse(localStorage.getItem(KEY) ?? "[]"); } catch { return []; } })());
  function dismiss(key: string) {
    off = dismissed(off, key);
    try { localStorage.setItem(KEY, JSON.stringify(off)); } catch {}
    btn?.focus();
  }

  const today = $derived(ymd(now));
  const idOf = (s: Script) => `script ${s.space} ${s.name} ${s.hash}`;
  const setup = $derived.by(() => {
    void [now, sum]; // what they found is in knownFacts
    if (!sum) return [];
    return leftOf(steps({ ...knownFacts(), ...setFacts(localStorage.getItem("palette") !== null, localStorage.getItem("scheme") !== null), calPeriod: null }));
  });
  const list = $derived(items({
    now, today, events, backup, backupKnown, setup,
    journalToday: sum?.journal_today ?? true, habitsLeft: (sum?.habits_left ?? []).filter((h) => !ticked(habitList.shown.ticks, today, h)), // one ticked since the last look is done
    births: upcomingBirthdays(sum?.births ?? [], today, 1), dates: sum?.dates, papers,
    off: (href) => isOff(AREAS, prefs.hidden, href.split("#")[0]),
  }).filter((i) => !off.includes(i.key)));
  let said: Said[] = $state.raw([]);
  let seen = $state(Number(localStorage.getItem("bell.seen")) || 0); // when the panel was last open
  const before = $derived(earlier(said, now));
  const count = $derived(scripts.length + list.length + missed(before, seen));
  const when = (at: number) => `${ymd(new Date(at)) === today ? "" : `${fmtDate(new Date(at), { weekday: "long" })} `}${fmtTime(new Date(at), { hour: "2-digit", minute: "2-digit" })}`;

  const readScripts = async () => {
    const n = await invoke<number>("tasks_waiting");
    scripts = n ? (await invoke<{ tasks: { waiting: Script[] } }>("settings_info")).tasks.waiting : [];
  };
  const readRest = () => Promise.allSettled([
    !pageOn("/plan/documents") || onPhone() ? null : invoke<Due[]>("documents_due").then((d) => (papers = d ?? [])),
    summary(ymd(new Date())).then((s) => { noteFacts(factsOf(s)); sum = s; }),
    !pageOn("/calendar") ? (events = []) : shownCalendars().then((calendars) => invoke<Ev[]>("calendar_events", { calendars, from: new Date().toISOString(), to: new Date(Date.now() + 2 * 3600_000).toISOString() })).then((e) => (events = e)),
    invoke<{ last: { at: number } | null }>("backup_info", { dir: prefs.backupDir || null }).then((b) => { backup = b.last?.at ?? null; backupKnown = !onPhone(); }),
  ]);
  const MIN = 60_000;
  let lastScripts = 0, lastRest = 0;
  let ready = $state(false); // every read answered once: from here on a new line is news
  async function look(all = false) {
    now = new Date();
    invoke<Said[]>("pill_said").then((s) => (said = s ?? [])).catch(() => {});
    const t = Date.now(), jobs: Promise<unknown>[] = [];
    if (all || t - lastScripts >= MIN - 500) { lastScripts = t; jobs.push(readScripts().catch(() => {})); }
    if (all || t - lastRest >= 5 * MIN) { lastRest = t; jobs.push(readRest()); }
    await Promise.all(jobs);
    if (jobs.length) ready = true;
  }
  $effect(() => {
    const first = setTimeout(() => look(true), 1500); // the page in front reads its own things first
    const each = setInterval(() => { if (!document.hidden) look(); }, MIN);
    const back = () => { if (ready) look(); };
    const tasks = () => readScripts().catch(() => {});
    window.addEventListener("focus", back);
    window.addEventListener("tasks", tasks);
    return () => { clearTimeout(first); clearInterval(each); window.removeEventListener("focus", back); window.removeEventListener("tasks", tasks); };
  });

  // A line that comes in while the window is open says so once, under the bell: an event at once, the rest at the next call.
  // On the computer the pill says some of them, so the bell stays quiet about those.
  const onPc = !("web" in document.documentElement.dataset);
  let known: Set<string> | null = null;
  let held: string[] = [], last = new Date(); // what waits for the next call, and the last look that could say something
  let toast = $state<{ title: string; sub: string; href: string; script: boolean } | null>(null);
  $effect(() => {
    if (!ready) return;
    const keys = [...scripts.map(idOf), ...list.map((i) => i.key)], news = fresh(known, keys).filter((k) => !quiet(k) && !(onPc && onPill(k, prefs.says)));
    known = new Set([...(known ?? []), ...keys]);
    held = open ? [] : [...held, ...news.filter(canWait)];
    if (open || document.hidden) return;
    const event = list.find((x) => news.includes(x.key) && !canWait(x.key));
    if (event) { toast = { ...event, script: false }; return; } // a call at the same minute comes with the next look
    const call = called(last, now) ? held.filter((k) => keys.includes(k)) : [];
    last = now;
    if (!call.length) return;
    held = [];
    const i = list.find((x) => call.includes(x.key));
    toast = call.length > 1 ? { title: `${call.length} things wait for you`, sub: i?.title ?? "", href: "", script: true }
      : i ? { ...i, script: false } : { title: "A script waits for your yes", sub: scripts.find((s) => call.includes(idOf(s)))?.name ?? "", href: "", script: true };
  });
  $effect(() => {
    if (!toast) return;
    const t = setTimeout(() => (toast = null), 7000);
    return () => clearTimeout(t);
  });
  function follow() {
    const t = toast;
    toast = null;
    if (t?.script) toggle(true); else if (t) goto(t.href);
  }
  // The keys go into the panel as it opens. Tab past its last line closes it, so it never stands open behind the hand.
  let box = $state<HTMLElement>();
  $effect(() => box?.focus({ preventScroll: true }));
  const left = (e: FocusEvent) => { const to = e.relatedTarget as Node | null; if (to && !box?.contains(to) && !btn?.contains(to)) toggle(false); };
  // Its button opens the panel, and so do the small message and a click on the pill: all of them count as seen.
  $effect(() => {
    if (!open) return;
    toast = null;
    problem = "";
    const t = (seen = Date.now());
    try { localStorage.setItem("bell.seen", String(t)); } catch {}
    swapDone().then(() => look(true));
  });
</script>

<button class="bell" bind:this={btn} class:on={open} aria-label={count ? `Waiting for you, ${count}` : "Waiting for you"} aria-haspopup="dialog" aria-expanded={open} onclick={() => toggle(!open)}>
  <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6.5 16.8v-5.6a5.5 5.5 0 0 1 11 0v5.6l1.5 1.7H5zM10.2 21a2 2 0 0 0 3.6 0" /></svg>
  {#if count}<b aria-hidden="true">{count > 9 ? "9+" : count}</b>{/if}
</button>

{#if open}
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div class="bellbox scrolls whole float" role="dialog" aria-label="Waiting for you" tabindex="-1" bind:this={box} onkeydown={(e) => { if (e.key === "Escape") btn?.focus(); }} onfocusout={left} transition:pop>
    <h2>Waiting for you</h2>
    <!-- Always here while the panel is open: after the last answer it still says what will happen. -->
    <div class="scripts" class:line-under={scripts.length && list.length}>
      <Waiting items={scripts} onerror={(e) => (problem = String(e))} ondone={() => window.dispatchEvent(new Event("tasks"))} />
    </div>
    {#if problem}<p class="bad" role="alert">{problem}</p>{/if}
    {#each list as i (i.key)}
      <div class="line">
        <a href={i.href} onclick={() => toggle(false)}><b>{i.title}</b><span>{i.sub}</span></a>
        <button class="x" aria-label="Hide {i.title}" onclick={() => dismiss(i.key)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8" /></svg></button>
      </div>
    {/each}
    {#if before.length}
      <h3>Earlier</h3>
      {#each before as s (s.topic)}
        {#snippet words()}<b>{s.title}</b><span>{when(s.at)}{s.line ? ` · ${s.line}` : ""}{s.shown ? "" : " · you were busy"}</span>{/snippet}
        <div class="line old">
          {#if s.page && s.page !== "bell"}<a href={s.page} onclick={() => toggle(false)}>{@render words()}</a>{:else}<p>{@render words()}</p>{/if}
        </div>
      {/each}
    {/if}
    {#if !count && !before.length}<p class="none">{ready ? "Nothing waits for you." : "Looking…"}</p>{/if}
  </div>
{:else if toast}
  <div class="belltoast float" role="status" transition:pop><button onclick={follow}><b>{toast.title}</b><span>{toast.sub}</span></button></div>
{/if}

<style>
  .bell {
    position: relative; width: 36px; height: 36px; display: grid; place-items: center; border-radius: 999px; color: var(--ink-soft);
    transition: background-color 150ms var(--ease-out), color 150ms var(--ease-out), transform 120ms var(--ease-out);
  }
  .bell:active { transform: scale(0.95); }
  .bell.on { color: var(--accent); background: var(--accent-tint); }
  .bell svg { width: 18px; fill: none; stroke: currentColor; stroke-width: 1.7; stroke-linecap: round; stroke-linejoin: round; }
  .bell b {
    position: absolute; top: 1px; right: 0; min-width: 16px; height: 16px; padding: 0 4px; border-radius: 999px;
    background: var(--accent); color: var(--accent-ink); font-size: 11px; line-height: 16px; text-align: center; font-variant-numeric: tabular-nums;
  }
  .bellbox, .belltoast {
    position: absolute; top: calc(100% + 18px); right: 0; z-index: 20; border-radius: 18px; transform-origin: calc(100% - 18px) -18px; text-align: left;
  }
  .bellbox:focus-visible { outline: none; }
  .bellbox { width: min(412px, calc(100vw - 48px)); max-height: calc(100vh - 140px); overflow: hidden auto; padding: 14px 14px 12px; --edge: 14px; }
  h2 { margin: 0 10px 6px; font-size: 16px; }
  .line { display: flex; align-items: center; gap: 4px; border-radius: 12px; transition: background-color 120ms var(--ease-out); }
  h3 { margin: 10px 10px 2px; font-size: 13px; font-weight: 700; color: var(--ink-soft); }
  .line a, .line p { flex: 1; min-width: 0; margin: 0; display: grid; gap: 1px; padding: 8px 10px; border-radius: 12px; color: inherit; text-decoration: none; }
  .old b { font-weight: 600; }
  .line b, .belltoast b { font-size: 14.5px; font-weight: 700; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .line span, .belltoast span { font-size: 13px; color: var(--ink-soft); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .x { flex: none; width: 32px; height: 32px; margin-right: 6px; display: grid; place-items: center; border-radius: 50%; color: var(--ink-faint); transition: background-color 120ms var(--ease-out); }
  .x svg { width: 14px; height: 14px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  .none, .bad { margin: 4px 10px 10px; font-size: 14px; color: var(--ink-soft); }
  .bad { color: var(--bad); }
  /* A script's name gets its own row: three buttons and a long file name do not fit side by side here. */
  .line-under { margin-bottom: 4px; border-bottom: 1px solid var(--card-line); }
  .scripts :global(.wait) { padding: 0 6px 8px 10px; }
  .scripts :global(.wait .top) { flex-wrap: wrap; }
  .scripts :global(.wait .tx) { flex: 1 0 calc(100% - 40px); max-width: calc(100% - 40px); }
  .belltoast button { display: grid; gap: 1px; width: max-content; max-width: 300px; padding: 10px 16px; border-radius: 17px; text-align: left; }
  @media (hover: hover) and (pointer: fine) {
    .bell:hover, .line:hover, .belltoast button:hover { background: var(--soft); color: var(--ink); }
    .x:hover { background: var(--hover); color: var(--ink); }
  }
  @media (max-width: 1080px) { .bell { width: 32px; } }
  /* Phone size: the bell sits at the bottom, so what it opens goes up. */
  @media (max-width: 720px) {
    .bell { width: 44px; height: 44px; }
    .bellbox, .belltoast { top: auto; bottom: calc(100% + 10px); transform-origin: calc(100% - 70px) calc(100% + 10px); }
    .bellbox { width: calc(100vw - 20px); max-height: calc(100dvh - 200px); }
    .x { width: 44px; height: 44px; margin-right: 0; }
  }
</style>
