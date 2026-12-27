<!-- PC > Activity: what does the computer do now? On top the whole PC, each part with one large number and the line of its last
     minute. Below the apps that use the most, eight at most, and all of Windows as one quiet row.
     It asks once a second, and only while somebody can see it: Rust measures nothing in between and forgets it all soon after. -->
<script lang="ts">
  import Cards from "$lib/ui/Cards.svelte";
  import EditCards from "$lib/ui/EditCards.svelte";
  import { cardOff, edits } from "$lib/ui/edits.svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import { flip } from "svelte/animate";
  import { fade } from "svelte/transition";
  import HeadArt from "$lib/art/HeadArt.svelte";
  import AppIcon from "$lib/pc/AppIcon.svelte";
  import Flow from "$lib/pc/Flow.svelte";
  import Pop from "$lib/pc/Pop.svelte";
  import Segmented from "$lib/settings/Segmented.svelte";
  import Problem from "$lib/ui/Problem.svelte";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import { BEAT, Order, SORTS, add, bars, charge, loses, offers, percent, room, scale, sentence, slide, speed, speeds, stairs, value, type By, type Line, type Now, type Row } from "$lib/pc/activity-logic";
  import { idle } from "$lib/idle/away.svelte";
  import { onPhone, phone as small } from "$lib/phone";
  import { remember } from "$lib/remember";
  import { closes } from "$lib/shell/first.svelte";
  import { leaves } from "$lib/shell/keep.svelte";

  type Lines = { cpu: Line; mem: Line; disk: Line; down: Line; up: Line; gpu: Line; battery: Line };
  const none = (): Lines => ({ cpu: [], mem: [], disk: [], down: [], up: [], gpu: [], battery: [] });
  const kept: Partial<{ by: By }> = remember("pc.activity", () => ({ by }));
  let by = $state<By>(kept.by ?? "mem");
  let now = $state.raw<Now | null>(null);
  let lines = $state.raw(none());
  let tick = $state(0);
  let problem = $state("");
  const MOVE = 18; // so many pictures a bar takes to its new place
  const phone = onPhone(); // a phone may look, and nothing else

  let chosen = $state(false); // another sort was pressed: that move is an answer to a press, and is smooth on battery too

  let order = new Order();
  let shown = $state.raw<{ rows: Row[]; windows: Row | null } | null>(null);
  let last = 0; // when the last answer came

  function take(n: Now) {
    const t = performance.now(), gap = last ? Math.round((t - last) / 1000) - 1 : 0;
    last = t;
    const put = (l: Line, v: number | null) => add(l, v, gap);
    lines = {
      cpu: put(lines.cpu, n.cpu), mem: put(lines.mem, n.mem_total ? (n.mem / n.mem_total) * 100 : null), disk: put(lines.disk, n.disk), down: put(lines.down, n.net_down), up: put(lines.up, n.net_up),
      gpu: put(lines.gpu, n.gpu), battery: put(lines.battery, n.battery?.percent ?? null),
    };
    now = n; chosen = false;
    if (n.rows) shown = order.step(n.rows, by, t);
    tick++;
  }
  function sort(v: By) { by = v; chosen = true; if (now?.rows) shown = order.step(now.rows, by, performance.now()); }

  // One question after the other, a second apart. Nothing is asked behind the idle screen, in a hidden window or on another page.
  let timer = 0, here = true, asking = false;
  const seen = () => here && document.visibilityState === "visible" && !idle.open;
  async function look() {
    clearTimeout(timer);
    if (!seen() || asking) return;
    asking = true;
    const from = performance.now();
    let wait = 1000;
    try {
      const n = await invoke<Now | null>("activity_now");
      if (!here) return;
      if (!now) problem = ""; // later it is what End said, and that stays to be read
      // No answer: the window is small, and Rust knows it before the page does.
      if (n) take(n); else wait = 2000;
    } catch (e) { if (!now) problem = String(e); wait = 3000; }
    finally { asking = false; }
    clearTimeout(timer);
    if (seen()) timer = window.setTimeout(look, Math.max(200, wait - (performance.now() - from)));
  }
  $effect(() => { if (!idle.open) look(); else clearTimeout(timer); });
  onMount(() => {
    const back = () => look();
    document.addEventListener("visibilitychange", back);
    window.addEventListener("focus", back);
    return () => { here = false; clearTimeout(timer); document.removeEventListener("visibilitychange", back); window.removeEventListener("focus", back); };
  });
  leaves(() => { here = false; clearTimeout(timer); return () => { here = true; look(); }; }); // the page waits behind another one

  // ---- End ----
  let ask = $state<{ row: Row; at: HTMLElement } | null>(null);
  let said = $state(""); // for a screen reader
  closes(() => ask, () => { ask = null; });
  async function end(r: Row) {
    problem = "";
    try { await invoke("activity_close", { key: r.key }); said = `${r.name} was asked to close.`; } catch (e) { problem = String(e); }
    look();
  }
  async function force(r: Row) {
    ask = null;
    problem = "";
    try { await invoke("activity_force", { key: r.key }); said = `${r.name} was closed.`; } catch (e) { problem = String(e); }
    look();
  }

  const long = $derived(bars(shown?.rows ?? [], shown?.windows ?? null, by));
  const net = $derived(scale(lines.down, lines.up));
  const calm = $derived(!!now?.battery && !now.battery.plugged);
  /** On battery nothing glides by itself. */
  const ms = (n: number) => (calm && !chosen ? 0 : n);
  /** The second under the mouse, for one card at a time. */
  let point = $state<{ card: string; ago: number } | null>(null);
  const was = (l: Line, ago: number) => l[l.length - 1 - ago] ?? 0;
  const when = (ago: number) => (ago ? `${ago} s ago` : "now");
  const spread = (l: Line) => { const all = l.filter((v) => v !== null); return all.length ? `between ${percent(Math.min(...all))} and ${percent(Math.max(...all))}` : "not known yet"; };
  const PARTS = { service: "Works in the background", admin: "Runs with admin rights" };
  const noteOf = (r: Row) => (r.part ? PARTS[r.part] : "");
  const GAUGES = [["cpu", "Processor"], ["mem", "Memory"], ["disk", "Disk"], ["net", "Network"], ["gpu", "Graphics"], ["battery", "Battery"]].map(([id, label]) => ({ id, label }));
  const gauges = $derived(now?.battery ? GAUGES : GAUGES.slice(0, 5));
  const across = $derived(edits.page === "activity" ? gauges.length : gauges.filter((g) => !cardOff("activity.gauges", g.id)).length || 1);
</script>

<header class="page-head">
  <div>
    <h1 class="page-title rise" style="--d: 40ms">What the PC does now</h1>
    <p class="page-sub rise" style="--d: 70ms">{now ? sentence(now) : problem ? "Life OS cannot measure it now." : "Taking a first look"}</p>
  </div>
  <div class="acts rise" style="--d: 70ms"><EditCards page="activity" /></div>
  <HeadArt name="empty/activity" />
</header>

<Problem text={problem} />
<p class="sr" role="status">{said}</p>

{#snippet card(id: string, title: string, big: string, unit: string, sub: string, line: Line, tell: string, words: (ago: number) => string, more: { most?: number; second?: Line; label?: string } = {})}
  <section class="card part" aria-label={title} data-tell={tell}>
    <h2>{title}</h2>
    <!-- A changed number rolls on from the old one (lib/count.ts). From 562 KB/s to 2.1 MB/s it must not: with another unit it is a new text. -->
    <div class="big">{#key unit}{big}{/key}{#if unit}<small>{unit}</small>{/if}</div>
    <p class="sub">{point?.card === id ? `${words(point.ago)}, ${when(point.ago)}` : sub}</p>
    <Flow {line} {tick} {calm} second={more.second} most={more.most} label="{title} in the last minute: {more.label ?? spread(line)}" onpoint={(ago) => { if (ago !== null) point = { card: id, ago }; else if (point?.card === id) point = null; }} />
  </section>
{/snippet}

<div class="whole rise" style="--d: 90ms; --n: {now ? across : 6}" data-still data-count={calm ? "still" : "beat"}>
  {#if now}
    {@const n = now}
    {#snippet gauge(id: string)}
    {#if id === "cpu"}{@render card("cpu", "Processor", percent(n.cpu), "", n.cpu_name || "All cores together", lines.cpu, "How busy the processor was in the last minute.", (a) => percent(was(lines.cpu, a)))}
    {:else if id === "mem"}{@render card("mem", "Memory", percent((n.mem / n.mem_total) * 100), "", `${room(n.mem).replace(" GB", "")} of ${room(n.mem_total)}`, lines.mem, "How much of the memory is in use.", (a) => percent(was(lines.mem, a)))}
    {:else if id === "disk"}{@render card("disk", "Disk", n.disk === null ? "–" : percent(n.disk), "", n.disk === null ? "Windows does not count it" : small.current ? `${speeds(n.disk_read + n.disk_write)} in all` : `Reads ${speeds(n.disk_read)}, writes ${speeds(n.disk_write)}`, lines.disk, "How much of the time the disk is at work.", (a) => percent(was(lines.disk, a)))}
    {:else if id === "net"}{@const down = speed(n.net_down)}{@render card("net", "Network", down[0], down[1], `Up ${speeds(n.net_up)}`, lines.down, "What comes in and goes out, for the whole PC.", (a) => `${speeds(was(lines.down, a))}, up ${speeds(was(lines.up, a))}`, { most: net, second: lines.up, label: `up to ${speeds(Math.max(0, ...lines.down.map((v) => v ?? 0)))} down` })}
    {:else if id === "gpu"}{@render card("gpu", "Graphics", n.gpu === null ? "–" : percent(n.gpu), "", n.gpu === null ? "Windows does not count it" : n.gpu_name || "The graphics chip", lines.gpu, "How busy the graphics chip was in the last minute.", (a) => percent(was(lines.gpu, a)))}
    {:else if id === "battery" && n.battery}{@render card("battery", "Battery", percent(n.battery.percent), "", charge(n.battery), lines.battery, "How full the battery is, and how long it lasts.", (a) => percent(was(lines.battery, a)))}
    {/if}
    {/snippet}
    <Cards group="activity.gauges" cards={gauges} card={gauge} />
  {:else if !problem}
    {#each { length: 6 } as _, i (i)}<div class="card part wait"><Skeleton stat h={104} /></div>{/each}
  {/if}
</div>

{#snippet one(r: Row, still = false)}
  {@const what = phone ? "" : offers(r)}
  <div class="row" class:still>
    <AppIcon id={still ? "" : `run:${r.key}`} name={r.name} icon={r.icon} tool={r.tool} windows={still} px={34} />
    <div class="who"><b>{r.name}</b>{#if noteOf(r)}<span>{noteOf(r)}</span>{/if}</div>
    <div class="bar" aria-hidden="true"><i style:transform="translateX({slide(long(r))}%)"></i></div>
    <span class="val">{value(r, by)}</span>
    {#if !phone}
      <span class="do">
        {#if what === "end"}<button class="end" aria-label="End {r.name}" onclick={() => end(r)}>End</button>
        {:else if what === "wait"}<span class="closing">Closing</span>
        {:else if what === "force"}<button class="end force" aria-haspopup="dialog" aria-expanded={ask?.row.key === r.key} aria-label="Force {r.name} to close" onclick={(e) => (ask = { row: r, at: e.currentTarget })}>Force it to close</button>{/if}
      </span>
    {/if}
  </div>
{/snippet}

{#if shown || !problem}
{#snippet most()}
<section class="card list rise" class:calm class:chosen style="--d: 120ms; --stairs: {stairs(MOVE)}; --move: {(MOVE / BEAT) * 1000}ms" aria-labelledby="most" data-tell="The apps that use the most, with all their parts together." data-real="End closes a real app.">
  <div class="top">
    <h2 id="most">Uses the most</h2>
    <Segmented options={SORTS} value={by} label="Sort by" onchange={sort} />
  </div>
  {#if shown}
    <div class="rows" data-still>
      {#each shown.rows as r (r.key)}
        <div animate:flip={{ duration: ms(420) }} in:fade={{ duration: ms(200) }} out:fade={{ duration: ms(160) }}>{@render one(r)}</div>
      {:else}<p class="none" in:fade={{ duration: 200 }}>No app uses much now.</p>{/each}
    </div>
    {#if shown.windows}{@render one(shown.windows, true)}{/if}
  {:else}<Skeleton id="pc.activity.rows" lines={8} h={440} />{/if}
</section>
{/snippet}
<Cards group="activity.list" cards={[{ id: "most", label: "Uses the most" }]} card={most} />
{/if}

{#if ask}
  {@const r = ask.row}
  <Pop at={ask.at} label="Force {r.name} to close?" question onclose={() => (ask = null)}>
    <p><b>Force {r.name} to close?</b> {loses(r)}</p>
    <div class="two"><button class="btn" data-first onclick={() => (ask = null)}>Leave it open</button><button class="btn pri" onclick={() => force(r)}>Force to close</button></div>
  </Pop>
{/if}

<style>
  .whole { display: grid; grid-template-columns: repeat(var(--n, 6), minmax(0, 1fr)); gap: 14px; margin-bottom: 16px; }
  .part { min-width: 0; padding: 15px 0 0; overflow: hidden; --flow-h: 66px; }
  .part.wait { padding: 15px 17px; min-height: 184px; }
  .part > h2, .part > .big, .part > .sub { padding-inline: 17px; }
  h2 { margin: 0; font-size: 14px; font-weight: 700; color: var(--accent); }
  .big { margin-top: 6px; font-family: var(--serif); font-size-adjust: none; font-size: 42px; line-height: 1.05; letter-spacing: -0.01em; font-variant-numeric: tabular-nums; white-space: nowrap; }
  .big small { margin-left: 5px; font-family: var(--sans); font-size: 15px; font-weight: 600; letter-spacing: 0; color: var(--ink-soft); }
  .sub { height: 2.7em; margin: 3px 0 6px; font-size: 13.5px; line-height: 1.35; color: var(--ink-soft); font-variant-numeric: tabular-nums; overflow: hidden; }

  .list { padding: 18px 20px 12px; }
  .top { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 10px 20px; margin-bottom: 10px; }
  .list h2 { font-size: 19px; color: var(--ink); }
  .rows { position: relative; }
  .row { display: grid; grid-template-columns: 34px minmax(120px, 1.1fr) minmax(0, 2fr) 84px 164px; align-items: center; gap: 0 16px; min-height: 52px; }
  .who { min-width: 0; display: grid; line-height: 1.25; }
  .who b { font-size: 16px; font-weight: 700; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .who span { font-size: 13px; color: var(--ink-soft); }
  .bar { height: 10px; border-radius: 999px; background: color-mix(in srgb, var(--ink) 7%, transparent); overflow: hidden; }
  .bar i { display: block; height: 100%; border-radius: 999px; background: var(--accent); transition: transform var(--move) var(--stairs); }
  .calm .bar i { transition-duration: 0s; }
  .chosen .bar i { transition: transform 420ms var(--ease-out); }
  .val { text-align: right; font-size: 15px; font-weight: 700; font-variant-numeric: tabular-nums; white-space: nowrap; }
  .do { display: flex; justify-content: flex-end; }
  .end { min-height: 32px; padding: 4px 14px; border-radius: 999px; font-size: 13.5px; font-weight: 700; color: var(--ink-soft); background: color-mix(in srgb, var(--ink) 6%, transparent); white-space: nowrap; }
  .end:active { transform: scale(0.97); }
  .force { color: var(--bad); }
  .closing { padding: 4px 14px; font-size: 13.5px; color: var(--ink-soft); }
  @media (hover: hover) and (pointer: fine) { .end:hover { color: var(--ink); background: var(--hover); } .force:hover { color: var(--bad); } }
  .still { margin-top: 6px; border-top: 1px solid var(--card-line); }
  .still .who b, .still .val { color: var(--ink-soft); font-weight: 600; }
  .still .bar i { background: color-mix(in srgb, var(--ink) 30%, transparent); }
  .none { margin: 0; padding: 26px 0; text-align: center; color: var(--ink-soft); }
  .sr { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }

  @media (max-width: 1500px) { .sub { height: 4.05em; } .part.wait { min-height: 202px; } } /* six beside each other are narrow: what the disk writes was cut off */
  @media (max-width: 1180px) { .whole { grid-template-columns: repeat(3, minmax(0, 1fr)); } .part { --flow-h: 54px; } .sub { height: 2.7em; } .part.wait { min-height: 170px; } }
  @media (max-width: 720px) {
    .whole { grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 10px; }
    .part { padding-top: 12px; --flow-h: 44px; }
    .part > h2, .part > .big, .part > .sub { padding-inline: 14px; }
    .big { font-size: 34px; }
    .sub { height: 2.7em; font-size: 13px; }
    .list { padding: 14px 14px 8px; }
    .top :global(.seg) { width: 100%; }
    .row { grid-template-columns: 34px minmax(0, 1fr) auto; grid-template-areas: "ic who val" "ic bar bar"; gap: 5px 12px; min-height: 60px; align-content: center; }
    .row > :global(:first-child) { grid-area: ic; }
    .who { grid-area: who; }
    .bar { grid-area: bar; height: 8px; }
    .val { grid-area: val; }
    .do { grid-column: 2 / -1; } /* a narrow window on the PC: a phone has none */
    .end { min-height: 44px; }
  }
</style>
