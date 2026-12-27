<!-- Start here: the setup steps, each ticked by itself once its data exists. Linked from Overview while some are left. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import HeadArt from "$lib/art/HeadArt.svelte";
  import type { Cal } from "$lib/calendar/EventPopover.svelte";
  import Gate from "$lib/calendar/Gate.svelte";
  import { cardOn, own } from "$lib/calendar/home.svelte";
  import { iso } from "$lib/today";
  import { summary, calendarMarks, knownFacts, noteFacts, factsOf } from "$lib/overview/overview";
  import { steps, setFacts } from "$lib/overview/setup";
  import { palettes, theme, choosePalette, setScheme, schemeIsDark, type SchemePick } from "$lib/theme.svelte";
  import Segmented from "$lib/settings/Segmented.svelte";
  import ThemeCard from "$lib/settings/ThemeCard.svelte";
  import { askAgain } from "$lib/setup/state.svelte";
  import { onPhone } from "$lib/phone";
  import { startTutorial } from "$lib/tutorial/tutorial.svelte";

  const schemes: { v: SchemePick; label: string }[] = [{ v: "light", label: "Light" }, { v: "dark", label: "Dark" }, { v: "auto", label: "Match Windows" }];
  // Each choice shows once, so reaching this page is enough to stop the first-launch redirect.
  localStorage.setItem("start.seen", "1");

  let problem = $state("");
  const fail = (e: unknown) => (problem = String(e));
  // Which steps are open for editing. A ticked step folds up; its Change button opens it again.
  let open = $state<Record<string, boolean>>({});

  // Every step shows from the first frame, ticked as it was at the last look. The files and the calendar answer each
  // on their own: a slow one moves only its own ticks, and never holds back the list.
  let known = $state(knownFacts());
  const chosen = $derived((theme.palette, theme.picks, localStorage.getItem("palette") !== null)); // a palette was picked, also the one in use
  const list = $derived.by(() => {
    theme.picks; // the look is in localStorage, so this tells the list to run again
    return steps({ ...known, ...setFacts(chosen, localStorage.getItem("scheme") !== null) });
  });
  let cals = $state.raw<Cal[]>([]), why = $state(""); // for the card that brings the calendar out of Google
  const learn = (f: Parameters<typeof noteFacts>[0]) => { known = noteFacts(f); };
  function load() {
    summary(iso(new Date())).then((s) => { learn(factsOf(s)); problem = ""; }, fail);
    own();
    invoke<Cal[]>("calendar_list").then((l) => { cals = l; why = ""; learn({ calendar: true }); }, (e) => { why = String(e); if (why !== "offline") learn({ calendar: false }); });
    calendarMarks().then((m) => { if (m) learn({ calPeriod: m.period }); });
  }
  $effect(() => {
    load();
    window.addEventListener("focus", load);
    return () => window.removeEventListener("focus", load);
  });
  const done = $derived(list.filter((s) => s.done).length);
</script>

<header class="page-head">
  <div>
    <h1 class="page-title rise" style="--d: 40ms">Start here</h1>
    <p class="page-sub rise" style="--d: 70ms">{done} of {list.length} steps done</p>
  </div>
  <div class="acts rise" style="--d: 70ms">
    <button class="btn" onclick={startTutorial}>Start tutorial</button>
    {#if !onPhone()}<button class="btn" onclick={askAgain}>Set up again</button>{/if}
    <a class="btn" href="/">Back to Overview</a>
  </div>
  <HeadArt name="empty/start" />
</header>

{#if problem}<p class="problem" role="alert">{problem}</p>{/if}

<ol class="card steps rise" data-tell="The steps to set up Life OS; press one to do it." style="--d: 120ms">
  {#each list as s, i (s.title)}
    <li class:done={s.done} class:wide={s.inline && open[s.title] !== false && (!s.done || open[s.title])}>
      <span class="tick" aria-hidden="true">
        {#if s.done}<svg viewBox="0 0 16 16"><path d="M4 8.4l2.6 2.6L12 5.4" /></svg>{:else}{i + 1}{/if}
      </span>
      <span class="text">
        <span class="title">{s.title}<span class="sr">{s.done ? ", done" : ", not done yet"}</span></span>
        <span class="help">{s.help}</span>
      </span>
      {#if s.inline}
        {#if s.done}
          <button class="btn sm" aria-expanded={!!open[s.title]} onclick={() => (open[s.title] = !open[s.title])}>{open[s.title] ? "Close" : "Change"}</button>
        {/if}
        {#if !s.done || open[s.title]}
          <div class="ctl">
            {#if s.inline === "look"}
              <Segmented label="Light or dark" options={schemes} value={theme.scheme} onchange={(v) => { open[s.title] = true; setScheme(v); }} />
              <div class="grid">
                {#each palettes() as t (t.id)}
                  <ThemeCard id={t.id} label={t.label} dark={schemeIsDark()} on={t.id === theme.palette && chosen} onpick={() => { open[s.title] = true; choosePalette(t.id); }} />
                {/each}
              </div>
            {/if}
          </div>
        {/if}
      {:else}
        <a class="btn sm" href={s.href}>{s.action}</a>
        {#if s.href === "/calendar/details" && cardOn()}<div class="ctl"><Gate {why} {cals} /></div>{/if}
      {/if}
    </li>
  {/each}
</ol>

<p class="tip pane bare rise" style="--d: 150ms">Each step ticks itself once its data is there. Everything is saved as plain Markdown in your own folder. A page you will not use: right click its name in the menu to hide it. Edit on Overview moves its cards or takes them out.</p>

<style>
  .problem { margin: 0 0 12px; color: var(--accent); font-size: 12px; }
  .steps { list-style: none; margin: 0; padding: 8px 22px; }
  li { display: flex; flex-wrap: wrap; align-items: center; gap: 10px 14px; padding: 12px 0; }
  .ctl { flex-basis: 100%; display: grid; gap: 12px; justify-items: start; padding: 4px 0 8px 44px; min-width: 0; }
  .ctl :global(.gate) { width: 100%; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(140px, 1fr)); gap: 14px; width: 100%; }
  li + li { border-top: 1px solid var(--card-line); }
  .tick {
    flex: none; width: 30px; height: 30px; border-radius: 50%;
    display: grid; place-items: center;
    background: var(--hover); color: var(--ink-soft);
    font-family: var(--serif); font-size-adjust: none; font-size: 18px; font-variant-numeric: tabular-nums;
  }
  .done .tick { background: var(--accent); }
  .tick svg { width: 16px; fill: none; stroke: var(--accent-ink); stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .text { flex: 1; min-width: 0; display: grid; gap: 2px; }
  .title { font-weight: 600; }
  .done .title { color: var(--ink-soft); }
  .help { font-size: 12.5px; color: var(--ink-soft); }
  .sr { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  .tip { margin: 16px 4px 0; font-size: 12.5px; color: var(--ink-faint); }
  @media (max-width: 720px) {
    .steps { padding: 8px 14px; }
    .ctl { padding-left: 0; }
    .grid { grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 10px; }
  }
</style>
