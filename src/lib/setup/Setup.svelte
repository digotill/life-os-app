<!-- The first-time setup: one question at a time over a paper land that grows with each answer. What is chosen is saved at once, the folder
     at the end, as the window starts afresh with it. Then the real greeting comes and glides to Overview (shell/Opening.svelte). -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onMount, tick, type Snippet } from "svelte";
  import TabIcon from "$lib/icons/TabIcon.svelte";
  import { inDialog } from "$lib/idle/dialogs";
  import { prepare } from "$lib/look/wall.svelte";
  import { SMALL, WALLS } from "$lib/look/wall-logic";
  import { saveAll } from "$lib/mind/autosave";
  import { AREAS } from "$lib/nav";
  import { hiddenAfter, visibleAreas } from "$lib/prefs-logic";
  import { prefs, setPref } from "$lib/prefs.svelte";
  import Segmented from "$lib/settings/Segmented.svelte";
  import { choosePalette, palettes, reveal, schemeIsDark, setScheme, theme, type SchemePick } from "$lib/theme.svelte";
  import { COUNTRIES, countryOfZone, labelOf } from "$lib/updates/countries";
  import Land from "./Land.svelte";
  import { QUESTIONS, STEPS, beside, knows, numberOf, placesOf, samePath, type Home, type Step } from "./setup-logic";
  import { settled, setup } from "./state.svelte";

  let { shown, buttons }: { /** the window is there */ shown: Promise<unknown>; /** close, minimise and so on */ buttons?: Snippet } = $props();
  const first = setup.first;
  let step = $state<Step>("hello"), up = $state(false), away = $state(false), busy = $state(false), problem = $state(""), box = $state<HTMLElement>();
  const at = $derived(STEPS.indexOf(step)), n = $derived(numberOf(step));
  const reached = (s: Step) => at >= STEPS.indexOf(s);

  let name = $state(prefs.name), home = $state.raw<Home>(), folder = $state(""), own = $state("");
  const places = $derived(home ? placesOf(home, own) : []);
  const areas = AREAS.filter((a) => a.id !== "overview" && !a.always);
  let hidden = $state.raw([...prefs.hidden]);
  const on = (id: string) => visibleAreas(areas.filter((a) => a.id === id), hidden).length > 0;
  let country = $state(first ? countryOfZone(Intl.DateTimeFormat().resolvedOptions().timeZone) : "");
  const walls = WALLS.filter((w) => w.id !== "own" && w.id !== "grain" && w.id !== "plain").slice(0, 8);
  const schemes: { v: SchemePick; label: string }[] = [{ v: "light", label: "Light" }, { v: "dark", label: "Dark" }, { v: "auto", label: "Auto" }];

  onMount(() => {
    document.documentElement.dataset.setup = "";
    let live = true;
    (async () => {
      const file = first ? invoke<Record<string, unknown>>("settings_get").catch(() => ({})) : undefined;
      await shown;
      if (first && !setup.half && knows((await file) ?? {})) { settled(); setup.on = false; return; } // used before, only this window forgot it
      if (live) up = true;
      home = await invoke<Home>("home_folder");
      folder = home.path;
    })().catch((e) => (problem = String(e)));
    return () => { live = false; delete document.documentElement.dataset.setup; };
  });

  const TITLES: Record<Step, [string, string]> = {
    hello: ["Hello.", "This is Life OS, one calm place for your days. Five short questions and it is yours."],
    name: ["What is your name?", "Life OS says hello with it."],
    files: ["Where should your files live?", "They are plain files in a folder, and they stay yours."],
    look: ["How should it look?", "Try them. You can change it any day."],
    pages: ["What would you like to use?", "Press a flower to fold it away. You can bring it back at any time."],
    country: ["Where do you live?", "For the news, weather warnings and films."],
    done: ["All yours,", "Your first page is coming."],
  };
  const words = $derived(TITLES[step][0].split(" "));

  async function go(to: Step) {
    problem = "";
    step = to;
    await tick();
    (box?.querySelector<HTMLElement>("input") ?? box?.querySelector<HTMLElement>("h1"))?.focus({ preventScroll: true });
    if (to === "done") void finish();
  }
  /** Keeps the answer of the step that shows, then goes on. An answer that is not saved stays on the screen with the reason. */
  async function next() {
    if (busy || step === "done") return;
    busy = true;
    try {
      if (step === "name" && name.trim() !== prefs.name) await setPref("name", name.trim().slice(0, 60));
      if (step === "pages" && hidden.join() !== prefs.hidden.join()) await setPref("hidden", hidden);
      if (step === "country" && country) { await setPref("newsCountries", [country]); await setPref("country", country); }
      await go(beside(step, 1));
    } catch (e) { problem = String(e); }
    busy = false;
  }
  const back = () => { if (!busy && n) void go(beside(step, -1)); };

  async function pickFolder() {
    try {
      const to = await inDialog(invoke<string | null>("home_folder_pick"));
      if (to) { own = to; folder = to; }
      problem = "";
    } catch (e) { problem = String(e); }
  }
  let newest = 0;
  async function pickWall(id: string) {
    const me = ++newest;
    await prepare(schemeIsDark(), id);
    if (me === newest) void reveal(() => void setPref("background", id).catch((e) => (problem = String(e))));
  }
  const small = (id: string) => { const i = SMALL.indexOf(id); return i < 0 ? undefined : `url(/wall/small-${schemeIsDark() ? "d" : "l"}.jpg) 0 ${(100 * i) / (SMALL.length - 1)}% / 100% auto`; };

  /** `skip`: nothing of the questions is asked, the folder stays as it is. */
  async function finish(skip = false) {
    busy = true;
    const stood = new Promise((r) => setTimeout(r, skip ? 0 : 1500));
    try {
      if (!(await saveAll(true))) throw "Some words are not saved yet. Try again in a moment.";
      if (!skip && home && folder && !samePath(folder, home.path)) await invoke("home_folder_set", { path: folder });
    } catch (e) { busy = false; step = "files"; problem = String(e); return; }
    await stood;
    settled();
    away = true;
    setTimeout(() => location.replace("/"), skip ? 500 : 1250);
  }

  function keys(e: KeyboardEvent) {
    if (e.key === "Escape" && !first && !away) { e.preventDefault(); e.stopImmediatePropagation(); setup.on = false; return; }
    if (e.key !== "Enter" || e.repeat || (e.target as Element).closest?.("button, a")) { if (e.key !== "Tab") e.stopPropagation(); return; } // no key of the app behind it
    e.preventDefault(); e.stopPropagation();
    void next();
  }
</script>

<svelte:window onkeydowncapture={keys} />

{#snippet garden()}
  {#each areas as a, i (a.id)}
    {@const lives = reached("pages") && on(a.id)}
    <button class="flower" class:lives class:asks={step === "pages"} style="--i: {i}; --h: {[0, 18, 7, 24, 11][i % 5]}px; --c: var(--area-{a.id}, var(--accent))" aria-pressed={on(a.id)} aria-label={a.label} tabindex={step === "pages" ? 0 : -1} disabled={step !== "pages"} onclick={() => (hidden = hiddenAfter(AREAS, hidden, a.id, on(a.id)))}>
      <span class="stem"><i></i></span>
      <span class="head"><svg viewBox="0 0 80 80" aria-hidden="true"><path d="M40 6c8 0 12 6 11 13 6-5 14-4 17 3s-1 13-8 15c7 2 11 8 8 15s-11 8-17 3c1 8-4 14-11 14s-12-6-11-14c-6 5-14 4-17-3s1-13 8-15c-7-2-11-8-8-15s11-8 17-3C28 12 32 6 40 6z" /></svg><b><TabIcon of={a.id} /></b></span>
      <span class="tag">{a.label}</span>
    </button>
  {/each}
{/snippet}

<div class="setup" class:up class:away role="dialog" aria-modal="true" aria-label="Set up Life OS">
  <div class="cover"></div>
  <div class="drag" data-tauri-drag-region></div>
  {#if buttons}<div class="wins">{@render buttons()}</div>{/if}
  {#if n || step === "hello"}
    {#if first}<button class="quiet skip" disabled={busy} onclick={() => finish(true)}>Skip the questions</button>
    {:else}<button class="quiet skip" disabled={busy} onclick={() => (setup.on = false)}>Close</button>{/if}
  {/if}
  <div class="beads" class:in={n > 0} role="img" aria-label="Question {n || 1} of {QUESTIONS}">{#each { length: QUESTIONS } as _, i (i)}<i class:on={i < n}></i>{/each}</div>

  <Land {up} {away} {name} house={reached("name")} box={reached("files")} flag={reached("look")} plane={reached("country") && country ? labelOf(country) : ""} flowers={garden} />

  {#if up}
    {#key step}
      <section class="q at-{step}" bind:this={box} out:leave|global>
        <h1 tabindex="-1">{#each words as w, i (i)}<span class="w" style="--i: {i}">{w}</span>{" "}{/each}{#if step === "done"}<span class="w serif-i" style="--i: 2">{name.trim() || "now"}</span>{/if}</h1>
        <p class="sub" style="--i: {words.length}">{TITLES[step][1]}</p>
        <div class="body" style="--i: {words.length + 1}">
          {#if step === "name"}
            <input class="name serif-i" aria-label="Your name" placeholder="Your name" maxlength="60" autocomplete="off" spellcheck="false" bind:value={name} />
          {:else if step === "files"}
            <div class="places" role="group" aria-label="Folder">
              {#each places as p (p.path)}
                <button class="card place" aria-pressed={samePath(p.path, folder)} onclick={() => (folder = p.path)}><strong>{p.label}</strong><span>{p.help}</span><small>{p.path}</small></button>
              {/each}
            </div>
            <button class="btn" onclick={pickFolder}>Another folder</button>
          {:else if step === "look"}
            <div class="look card">
              <div class="walls" role="group" aria-label="Wallpaper">
                {#each walls as w (w.id)}<button aria-pressed={w.id === prefs.background} onclick={() => pickWall(w.id)}><i class={w.id} style:background={small(w.id)}></i>{w.label}</button>{/each}
              </div>
              <div class="row">
                <div class="dots" role="group" aria-label="Colour">
                  {#each palettes() as t (t.id)}<button aria-pressed={t.id === theme.palette} aria-label={t.label} onclick={(e) => choosePalette(t.id, e)}><i data-palette={t.id} data-scheme={schemeIsDark() ? "dark" : "light"}></i></button>{/each}
                </div>
                <Segmented label="Light or dark" options={schemes} value={theme.scheme} onchange={setScheme} />
              </div>
            </div>
          {:else if step === "country"}
            <div class="lands" role="group" aria-label="Country">
              {#each COUNTRIES as c (c.id)}<button class="btn" class:pri={country === c.id} aria-pressed={country === c.id} onclick={() => (country = c.id)}>{c.label}</button>{/each}
            </div>
          {/if}
        </div>
        {#if step !== "done"}
          <div class="acts" style="--i: {words.length + 2}">
            {#if n}<button class="btn" onclick={back}>Back</button>{/if}
            <button class="btn pri" disabled={busy} onclick={next}>{step === "hello" ? "Start" : step === "country" ? "Finish" : "Next"}</button>
          </div>
        {/if}
        {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
      </section>
    {/key}
  {/if}
</div>

<script module lang="ts">
  /** What leaves goes up and is gone early: the next question is already coming. */
  const leave = (_: Element) => ({ duration: 240, css: (t: number, u: number) => `opacity: ${t}; transform: translateY(${u * -26}px)` });
</script>

<style>
  :global(html[data-setup] .shell > :not(.wall)) { visibility: hidden; } /* the page behind stands, only the wallpaper shows */
  .setup { position: fixed; inset: 0; z-index: 60; overflow: clip; user-select: none; }
  .cover { position: absolute; inset: 0; background: var(--bg); transition: opacity 1100ms var(--ease); }
  .up .cover { opacity: 0; }
  .away .cover { opacity: 1; z-index: 3; transition: opacity 1000ms var(--ease) 150ms; }
  .drag { position: absolute; inset: 0 0 auto; height: 60px; }
  .wins { position: absolute; top: 14px; right: 16px; z-index: 2; }
  .quiet { position: absolute; z-index: 2; top: 16px; left: 22px; min-height: 36px; padding: 4px 10px; color: var(--ink-soft); font-size: 15px; border-radius: 999px; }
  .quiet:hover { color: var(--ink); }
  .beads { position: absolute; top: 28px; left: 50%; display: flex; gap: 12px; margin-left: -54px; opacity: 0; transition: opacity 300ms; }
  .beads.in { opacity: 1; }
  .beads i { width: 12px; height: 12px; border-radius: 50%; border: 2px solid var(--accent); position: relative; }
  .beads i::after { content: ""; position: absolute; inset: 0; border-radius: 50%; background: var(--accent); transform: scale(0); transition: transform 380ms cubic-bezier(0.3, 1.5, 0.5, 1); }
  .beads i.on::after { transform: scale(1.1); }

  .q { position: absolute; z-index: 1; inset: clamp(72px, 11vh, 150px) 0 auto; display: grid; justify-items: center; padding: 0 40px; text-align: center; pointer-events: none; }
  .q > * { pointer-events: auto; }
  h1 { margin: 0; font-size: 50px; line-height: 1.1; font-weight: 600; letter-spacing: -0.025em; outline: none; }
  h1 .serif-i { font-size: 60px; color: var(--accent); max-width: 80vw; overflow-wrap: anywhere; }
  .w { display: inline-block; }
  .sub { margin: 10px 0 0; font-size: 18px; color: var(--ink-soft); }
  .body { margin-top: 24px; display: grid; justify-items: center; gap: 14px; }
  .body:empty { display: none; }
  .acts { margin-top: 24px; display: flex; gap: 10px; }
  .acts .btn { min-width: 112px; min-height: 42px; justify-content: center; font-size: 16px; }
  .w, .sub, .body, .acts { transition: opacity 520ms var(--ease-out), transform 620ms var(--ease-out); transition-delay: calc(140ms + var(--i) * 75ms); }
  @starting-style { .w { opacity: 0; transform: translateY(0.55em); } .sub, .body, .acts { opacity: 0; transform: translateY(14px); } }
  .problem { margin: 14px 0 0; max-width: 560px; color: var(--bad); font-weight: 600; }

  .at-hello, .at-done { top: 17vh; }
  .at-hello h1 { font-size: clamp(84px, 15vh, 150px); font-weight: 400; font-family: var(--serif); font-style: italic; font-size-adjust: none; color: var(--accent); letter-spacing: -0.02em; line-height: 1; }
  .at-hello .sub { max-width: 520px; text-wrap: balance; font-size: 20px; margin-top: 18px; }
  .q .name { box-shadow: none; border-radius: 0; width: min(560px, 80vw); padding: 4px 10px; border: 0; border-bottom: 3px solid var(--accent); background: none; color: var(--accent); font-size: 54px; line-height: 1.2; text-align: center; outline: none !important; user-select: text; }
  .name::placeholder { color: var(--ink-faint); opacity: 0.6; }
  .places { display: flex; gap: 14px; }
  .place { width: 270px; display: grid; align-content: start; gap: 4px; padding: 16px 18px; text-align: left; }
  .place strong { font-size: 19px; }
  .place span { color: var(--ink-soft); }
  .place small { margin-top: 6px; font-size: 13px; color: var(--ink-faint); overflow-wrap: anywhere; }
  .place[aria-pressed="true"], .walls [aria-pressed="true"] i { outline: 3px solid var(--accent); outline-offset: 2px; }
  .look { display: grid; gap: 16px; width: min(900px, 80vw); padding: 16px 18px; }
  .walls { display: grid; grid-template-columns: repeat(8, minmax(0, 1fr)); gap: 10px; }
  .walls button { display: grid; gap: 6px; font-size: 13.5px; line-height: 1.1; color: var(--ink-soft); align-content: start; }
  .walls [aria-pressed="true"] { color: var(--ink); font-weight: 700; }
  .walls i { display: block; aspect-ratio: 16 / 10; border-radius: 10px; border: 1px solid var(--card-line); }
  .walls i.tint { background: radial-gradient(circle at 20% 25%, color-mix(in srgb, var(--accent) 45%, transparent), transparent 60%), radial-gradient(circle at 85% 70%, color-mix(in srgb, var(--gold) 38%, transparent), transparent 60%), var(--bg); }
  .row { display: flex; align-items: center; justify-content: space-between; gap: 20px; }
  .dots { display: flex; gap: 12px; }
  .dots button { width: 36px; height: 36px; display: grid; place-items: center; }
  .dots i { width: 32px; height: 32px; border-radius: 50%; background: linear-gradient(135deg, var(--accent) 50%, var(--fill) 50%); }
  .dots [aria-pressed="true"] i { outline: 3px solid var(--accent); outline-offset: 2px; }
  .lands { display: flex; flex-wrap: wrap; justify-content: center; gap: 10px; max-width: 760px; }

  /* The flowers stand along the near hill. One that is folded away leaves a bud. */
  .setup :global(.bed) { display: flex; justify-content: center; align-items: flex-end; gap: clamp(4px, 1vw, 22px); padding: 0 24px 16px; }
  .flower { position: relative; width: 84px; height: 210px; flex: none; color: var(--art-i); }
  .stem { position: absolute; left: 50%; bottom: 30px; width: 5px; height: calc(60px + var(--h)); margin-left: -2.5px; border-radius: 3px; background: var(--art-l); transform-origin: 50% 100%; transform: scaleY(0); }
  .stem i { position: absolute; left: 4px; top: 48%; width: 22px; height: 12px; border-radius: 0 100% 0 100%; background: var(--art-l); }
  .head { position: absolute; left: 50%; bottom: calc(54px + var(--h)); width: 76px; height: 76px; margin-left: -38px; transform-origin: 50% 90%; transform: translateY(calc(60px + var(--h))) scale(0); }
  .head svg:first-child { position: absolute; inset: 0; fill: oklch(from var(--c) 0.68 max(c, 0.09) h); filter: drop-shadow(2px 3px 0 var(--art-s)); }
  .head b { position: absolute; inset: 19px; display: grid; place-items: center; border-radius: 50%; background: var(--art-w); --ic: 25px; --ic-m: 0; }
  .tag { position: absolute; left: 50%; bottom: 0; padding: 2px 9px; border-radius: 6px; background: var(--art-w); color: var(--art-i); font-size: 14px; font-weight: 700; white-space: nowrap; transform: translateX(-50%) translateY(50px); opacity: 0; }
  .stem, .head, .tag { transition: transform 620ms cubic-bezier(0.22, 1.3, 0.36, 1), opacity 260ms; }
  .up .asks:not(:active) :is(.stem, .head, .tag) { transition-delay: 0ms; }
  .asks .stem { transform: scaleY(0.16); }
  .asks .head { transform: translateY(calc(42px + var(--h))) scale(0.42) rotate(-24deg); opacity: 0.75; }
  .asks .tag { transform: translateX(-50%); opacity: 0.72; }
  .lives .stem { transform: none; }
  .lives .head { transform: none; opacity: 1; }
  .asks.lives .tag { opacity: 1; }
  .flower:not(.asks) { cursor: default; }
  @media (hover: hover) and (pointer: fine) { .asks.lives:hover .head { transform: rotate(8deg) scale(1.06); } .asks:not(.lives):hover .head { opacity: 1; } }
</style>
