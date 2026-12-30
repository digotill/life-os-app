<!-- Settings > General: the font, then the app and your files side by side. Only what is for all of
     Life OS stands here: each other setting is where its thing is. No folds to open first and no search: it all
     stands on one screen. What is only needed when something is wrong shows only then. A link such as #s-data goes to its card. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { untrack } from "svelte";
  import { afterNavigate, goto } from "$app/navigation";
  import { page } from "$app/state";
  import HeadArt from "$lib/art/HeadArt.svelte";
  import { PHONE } from "$lib/link/on";
  import PhonePart from "$lib/link/PhonePart.svelte";
  import { nowAt } from "$lib/moved";
  import { TEXT_SIZES } from "$lib/prefs-logic";
  import { prefs, setPref } from "$lib/prefs.svelte";
  import Backup from "$lib/settings/Backup.svelte";
  import Fonts from "$lib/settings/Fonts.svelte";
  import Health from "$lib/settings/Health.svelte";
  import HomeFolder from "$lib/settings/HomeFolder.svelte";
  import Row from "$lib/settings/Row.svelte";
  import Segmented from "$lib/settings/Segmented.svelte";
  import Switch from "$lib/settings/Switch.svelte";
  import WhereRow from "$lib/life/WhereRow.svelte";
  import { here as keptPage, shows } from "$lib/shell/keep.svelte";
  import Problem from "$lib/ui/Problem.svelte";

  type Info = { version: string };
  let info = $state<Info | null>(null);
  let problem = $state("");
  let home = $state(""); // the folder of all files
  const fail = (e: unknown) => (problem = String(e));
  const loadInfo = () => void invoke<Info>("settings_info").then((i) => (info = i), fail);
  // On a paired phone only what a phone can do shows: the rest works the laptop itself, and its door says no (link/table.rs).
  const onPhone = "web" in document.documentElement.dataset;
  const save = (k: Parameters<typeof setPref>[0], v: never) => setPref(k, v).then(() => (problem = ""), fail);
  untrack(loadInfo);

  // A link to a card opens what it stands in, and keeps it at the top while what is above it still loads. The first wheel, press or key ends that.
  let body: HTMLElement;
  let pin = "";
  function toPin() {
    const el = pin && body.querySelector<HTMLElement>(`#${CSS.escape(pin)}`);
    if (!el) return;
    for (let d = el.closest("details"); d; d = d.parentElement!.closest("details")) d.open = true;
    el.scrollIntoView({ behavior: "instant", block: "start" });
  }
  const mine = keptPage();
  function toHash() {
    if (!shows(mine)) return;
    const at = "/settings" + (page.url.pathname === location.pathname ? location.hash : page.url.hash), // a second quick press is in the window's address first
      to = nowAt(at);
    if (to !== at) return void goto(to, { replaceState: true });
    pin = at.split("#")[1] ?? "";
    toPin();
  }
  afterNavigate(toHash);
  $effect(() => {
    const ro = new ResizeObserver(toPin), free = () => (pin = "");
    ro.observe(body);
    const by = ["wheel", "pointerdown", "keydown"];
    for (const e of by) window.addEventListener(e, free, { passive: true, capture: true });
    return () => { ro.disconnect(); for (const e of by) window.removeEventListener(e, free, { capture: true }); };
  });
</script>

<svelte:window onhashchange={toHash} />

<div class="set">
  <header class="page-head">
    <div><h1 class="page-title rise" style="--d: 40ms">General</h1></div>
    <HeadArt name="empty/settings" />
  </header>
  <Problem text={problem} />

  <div class="body rise" style="--d: 90ms" bind:this={body}>
    <Fonts onerror={fail} />
    <div class="two" class:one={onPhone}>
      <section class="card" id="s-app">
        <h2>The app</h2>
        {#if !onPhone}
          <Row label="Text size">
            <Segmented label="Text size" options={TEXT_SIZES.map(([v, l]) => ({ v, label: l }))} value={String(prefs.size)} onchange={(v) => save("size", Number(v) as never)} />
          </Row>
        {/if}
        <Row label="Sounds">
          <Switch label="Sounds" on={prefs.sounds} onchange={(on) => save("sounds", on as never)} />
        </Row>
        {#if !onPhone}
          <Row id="s-dict" label="Correct what I type" help="i becomes I, dont becomes don't. Ctrl + Z takes it back.">
            <Switch label="Correct what I type" on={prefs.autocorrect} onchange={(on) => save("autocorrect", on as never)} />
          </Row>
          <WhereRow onerror={fail} />
        {/if}
      </section>
      {#if !onPhone}
        <div class="col"><section class="card" id="s-data">
          <h2>My files</h2>
          <Backup {home} onerror={fail} />
          <HomeFolder bind:path={home} onerror={fail} />
        </section>
        <Health onerror={fail} /></div>
      {/if}
    </div>
    {#if PHONE && !onPhone}<PhonePart onerror={fail} />{/if}
    <p class="foot pane bare words" id="s-about">
      <a class="btn" href="/settings/start">First steps</a>
      <span>Life OS {info?.version ?? ""}</span>
    </p>
  </div>
</div>

<style>
  .set { max-width: 1240px; margin: 0 auto; }
  .body { display: grid; gap: 14px; }
  .two { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: 14px; align-items: start; }
  .col { display: grid; gap: 14px; min-width: 0; }
  .two > .card, .col > .card { padding: 16px 20px 8px; }
  .one { grid-template-columns: minmax(0, 1fr); }
  .card { scroll-margin-top: calc(var(--top) + 4px); }
  .card > h2 { margin: 0 0 2px; font-size: 19px; font-weight: 700; }
  .card > h2 + :global(.row)::before { display: none; }
  .card :global(.row) { padding-inline: 0; }
  .card :global(.row::before) { left: 0; }
  .two :global(.row > .text) { flex-basis: 150px; }
  .foot { display: flex; flex-wrap: wrap; align-items: center; gap: 10px 14px; margin: 0; justify-self: start; }
  .foot span { font-size: 14px; color: var(--ink-soft); font-variant-numeric: tabular-nums; user-select: text; }
  @media (max-width: 900px) { .two { grid-template-columns: minmax(0, 1fr); } }
  @container half (max-width: 900px) { .two { grid-template-columns: minmax(0, 1fr); } }
  @media (max-width: 720px) { .two > .card, .col > .card { padding-inline: 14px; } }
</style>
