<!-- PC > Activity: a task manager on one screen. On top the whole PC, each part with its number and the line of the last minute; a press
     on one sorts the apps by it. Below who uses it: a bar of the apps, Windows and the rest, then the apps, and folded what Windows and the background are
     made of. Every program but Windows and its guards can be ended; what needs an administrator only after "End more tasks". It asks every two seconds, and only while
     somebody can see it: Rust measures nothing in between and forgets it all soon after. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import { flip } from "svelte/animate";
  import { fade } from "svelte/transition";
  import HeadArt from "$lib/art/HeadArt.svelte";
  import AppIcon from "$lib/pc/AppIcon.svelte";
  import Pop from "$lib/pc/Pop.svelte";
  import Problem from "$lib/ui/Problem.svelte";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import { COLS, EIGHT, Order, add, busy, charge, chip, loses, offers, path, percent, room, scale, shares, speed, speeds, sure, tint, value, type By, type Line, type Now, type Row } from "$lib/pc/activity-logic";
  import { idle } from "$lib/idle/away.svelte";
  import { onPhone } from "$lib/phone";
  import { remember } from "$lib/remember";
  import { closes } from "$lib/shell/first.svelte";
  import { leaves } from "$lib/shell/keep.svelte";

  type Lines = { cpu: Line; mem: Line; disk: Line; down: Line; up: Line; gpu: Line; battery: Line };
  const kept: Partial<{ by: By }> = remember("pc.activity", () => ({ by }));
  let by = $state<By>(kept.by ?? "mem");
  let lines = $state.raw<Lines>({ cpu: [], mem: [], disk: [], down: [], up: [], gpu: [], battery: [] });
  let full = $state.raw<By[]>([]); // what is busy
  let now = $state.raw<Now | null>(null);
  let problem = $state("");
  const phone = onPhone(); // a phone may look, and nothing else

  const PARTS = { windows: "Windows", back: "Background" } as const;
  type Part = keyof typeof PARTS;
  const order = new Order(), orders = { windows: new Order(), back: new Order() };
  let shown = $state.raw<Row[] | null>(null);
  let rest = $state.raw<Record<Part, Row[]>>({ windows: [], back: [] });
  let open = $state<Record<Part, boolean>>({ windows: false, back: false });
  let all = $state(false); // every app, not only the first eight
  let more = $state(localStorage.getItem("pc.more") === "1"); // he wants a button also where Windows asks for an administrator
  let last = 0; // when the last answer came

  function take(n: Now) {
    const t = performance.now(), gap = last ? Math.round((t - last) / 2000) - 1 : 0;
    last = t;
    const put = (l: Line, v: number | null) => add(l, v, gap);
    lines = {
      cpu: put(lines.cpu, n.cpu), mem: put(lines.mem, (n.mem / n.mem_total) * 100), disk: put(lines.disk, n.disk), down: put(lines.down, n.net_down), up: put(lines.up, n.net_up),
      gpu: put(lines.gpu, n.gpu), battery: put(lines.battery, n.battery?.percent ?? null),
    };
    now = n; full = busy(n, full);
    line(n, t);
  }
  function line(n: Now, t: number) {
    if (n.rows) shown = order.step(n.rows, by, t, 99);
    if (n.back?.length || n.windows?.length) rest = { windows: orders.windows.step(n.windows ?? [], by, t, 99), back: orders.back.step(n.back ?? [], by, t, 99) };
  }
  function sort(v: By) { by = v; if (now) line(now, performance.now()); }
  function fold(p: Part) { open[p] = !open[p]; if (open[p] && !rest[p].length) look(); }
  function wantMore() {
    more = !more;
    try { localStorage.setItem("pc.more", more ? "1" : ""); } catch {}
    if (more && !open.back) fold("back");
  }

  // One question after the other, two seconds apart. Nothing is asked behind the idle screen, in a hidden window or on another page.
  let timer = 0, here = true, asking = false;
  const seen = () => here && document.visibilityState === "visible" && !idle.open;
  async function look() {
    clearTimeout(timer);
    if (!seen() || asking) return;
    asking = true;
    const from = performance.now();
    let wait = 2000;
    try {
      const n = await invoke<Now | null>("activity_now", { rest: open.back || open.windows });
      if (!here) return;
      if (!now) problem = ""; // later it is what End said, and that stays to be read
      // No answer: the window is small, and Rust knows it before the page does.
      if (n) take(n);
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

  let quits = $state<{ row: Row; at: HTMLElement } | null>(null);
  closes(() => quits, () => { quits = null; });
  let ending = $state(""); // Windows may ask for a yes, and that takes as long as it takes
  async function endNow(r: Row) {
    quits = null; problem = ""; ending = r.key;
    try { await (r.kind === "life" ? invoke("activity_quit") : invoke("activity_end", { key: r.key })); said = `${r.name} was closed.`; } catch (e) { problem = String(e); }
    ending = "";
    look();
  }

  const calm = $derived(!!now?.battery && !now.battery.plugged);
  /** On battery nothing glides by itself. */
  const ms = (n: number) => (calm ? 0 : n);
  const net = $derived(scale(lines.down, lines.up));
</script>

<header class="page-head">
  <div><h1 class="page-title rise" style="--d: 40ms">The PC now{#if now}: <span class="mood" class:busy={full.length}>{full.length ? "Busy" : "Quiet"}</span>{/if}</h1></div>
  <HeadArt name="empty/activity" />
</header>

<Problem text={problem} />
<p class="sr" role="status">{said}</p>

{#snippet part(title: string, big: string, unit: string, sub: string, line: Line, most = 100, second: Line = [])}
  <span class="name">{title}</span>
  <span class="big">{big}{#if unit}<small>{unit}</small>{/if}</span>
  <span class="sub">{sub}</span>
  <svg viewBox="0 0 30 100" preserveAspectRatio="none" aria-hidden="true">
    <path class="area" d={path(line, most, true)} /><path class="line" d={path(line, most)} />
    {#if second.length}<path class="line two" d={path(second, most)} />{/if}
  </svg>
{/snippet}
{#snippet tile(id: By, title: string, big: string, sub: string, line: Line)}
  <button class="card part" class:on={by === id} class:hot={full.includes(id)} aria-pressed={by === id} aria-label="{title}, {big}. Sort the apps by it" onclick={() => sort(id)}>{@render part(title, big, "", sub, line)}</button>
{/snippet}

{#if now || !problem}
<div class="screen">
<section class="whole rise" style="--d: 80ms" aria-label="The whole PC" data-still>
  {#if now}
    {@const n = now}
    {@const down = speed(n.net_down)}
    {@render tile("mem", "Memory", percent((n.mem / n.mem_total) * 100), `${room(n.mem).replace(" GB", "")} of ${room(n.mem_total)}`, lines.mem)}
    {@render tile("cpu", "Processor", percent(n.cpu), chip(n.cpu_name) || "All cores", lines.cpu)}
    {@render tile("gpu", "Graphics", n.gpu === null ? "–" : percent(n.gpu), n.gpu === null ? "Not counted" : chip(n.gpu_name), lines.gpu)}
    {@render tile("disk", "Disk", n.disk === null ? "–" : percent(n.disk), n.disk === null ? "Not counted" : speeds(n.disk_read + n.disk_write), lines.disk)}
    <div class="card part">{@render part("Network", down[0], down[1], `Up ${speeds(n.net_up)}`, lines.down, net, lines.up)}</div>
    {#if n.battery}<div class="card part">{@render part("Battery", percent(n.battery.percent), "", charge(n.battery), lines.battery)}</div>{/if}
  {:else}{#each { length: 6 } as _, i (i)}<div class="card part"><Skeleton stat h={104} /></div>{/each}{/if}
</section>

<section class="card list rise" class:calm style="--d: 120ms" aria-label="Apps">
  <div class="row head">
    <h2>Apps</h2>
    {#each COLS as c (c.v)}<button class="col {c.v}" class:on={by === c.v} aria-pressed={by === c.v} aria-label="Sort by {c.label.toLowerCase()}" onclick={() => sort(c.v)}>{c.label}</button>{/each}
    {#if !phone}<span class="do"></span>{/if}
  </div>
  {#if now?.sums && shown}
    {@const s = shares(now, by)}
    <div class="shares" data-still>
      <div class="bar" aria-hidden="true">{#each s as p (p.id)}<i class={p.id} style:flex-grow={Math.max(0, p.far)}></i>{/each}</div>
      <p>{#each s as p (p.id)}<span><i class={p.id} aria-hidden="true"></i>{p.label} <b>{p.value}</b></span>{/each}</p>
    </div>
  {/if}
  {#snippet rowsOf(some: Row[])}
      {#each some as r (r.key)}
        {@const what = phone ? "" : offers(r, more)}
        <div class="row" animate:flip={{ duration: ms(420) }} in:fade={{ duration: ms(200) }} out:fade={{ duration: ms(160) }}>
          <AppIcon id="run:{r.key}" name={r.name} icon={r.icon} tool={r.tool} px={30} />
          <b class="who">{r.name}{#if r.count > 1 && r.kind === "windows"}<small>{r.count}</small>{:else if r.part}<small>{r.part === "admin" ? "administrator" : "service"}</small>{/if}</b>
          {#each COLS as c (c.v)}<span class="val {c.v}" class:on={by === c.v}><i style:opacity={tint(shown ?? some, r, c.v)} aria-hidden="true"></i><em>{value(r, c.v)}</em></span>{/each}
          {#if !phone}
            <span class="do">
              {#if what === "end"}<button class="end" aria-label="End {r.name}" onclick={() => end(r)}>End</button>
              {:else if ending === r.key}<span class="closing">Closing</span>
              {:else if what === "sure"}<button class="end" aria-haspopup="dialog" aria-expanded={quits?.row.key === r.key} aria-label="End {r.name}" onclick={(e) => (quits = { row: r, at: e.currentTarget })}>End</button>
              {:else if what === "wait"}<span class="closing">Closing</span>
              {:else if what === "force"}<button class="end force" aria-haspopup="dialog" aria-expanded={ask?.row.key === r.key} aria-label="Force {r.name} to close" onclick={(e) => (ask = { row: r, at: e.currentTarget })}>Force it</button>{/if}
            </span>
          {/if}
        </div>
      {/each}
  {/snippet}
  {#if shown}
    <div class="rows" data-still>
      {@render rowsOf(all ? shown : shown.slice(0, EIGHT))}
      {#if !shown.length}<p class="none" in:fade={{ duration: 200 }}>No app uses much now.</p>{/if}
    </div>
    {#if shown.length > EIGHT}<button class="more" aria-expanded={all} onclick={() => (all = !all)}>{all ? "Fewer apps" : `All ${shown.length} apps`}</button>{/if}
    {#if now?.sums}
      {#each Object.entries(PARTS) as [p, name] (p)}
        {@const id = p as Part}
        {@const sum = { ...now.sums[id], key: id } as unknown as Row}
        <button class="row group" aria-expanded={open[id]} onclick={() => fold(id)}>
          <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4.5 6.5L8 10l3.5-3.5" /></svg><b class="who">{name}</b>
          {#each COLS as c (c.v)}<span class="val {c.v}" class:on={by === c.v}><em>{value(sum, c.v)}</em></span>{/each}
          {#if !phone}<span class="do"></span>{/if}
        </button>
        {#if open[id]}
          <div class="rows in" data-still>{#if rest[id].length}{@render rowsOf(rest[id])}{:else}<Skeleton id="pc.activity.{id}" lines={4} h={184} />{/if}</div>
        {/if}
      {/each}
    {/if}
    {#if !phone}<div class="foot">{#if more}<span>Windows asks for your yes each time.</span>{/if}<button class="btn sm" aria-pressed={more} onclick={wantMore}>{more ? "Hide them again" : "End more tasks"}</button></div>{/if}
  {:else}<Skeleton id="pc.activity.rows" lines={8} h={368} />{/if}
</section>
</div>
{/if}

{#if ask}
  {@const r = ask.row}
  <Pop at={ask.at} label="Force {r.name} to close?" question onclose={() => (ask = null)}>
    <p><b>Force {r.name} to close?</b> {loses(r)}</p>
    <div class="two"><button class="btn" data-first onclick={() => (ask = null)}>Leave it open</button><button class="btn pri" onclick={() => force(r)}>Force to close</button></div>
  </Pop>
{/if}

{#if quits}
  {@const r = quits.row}
  <Pop at={quits.at} label="End {r.name}?" question onclose={() => (quits = null)}>
    <p><b>End {r.name}?</b> {sure(r)}</p>
    <div class="two"><button class="btn" data-first onclick={() => (quits = null)}>Leave it open</button><button class="btn pri" onclick={() => endNow(r)}>End it</button></div>
  </Pop>
{/if}

<style>
  .shares { padding: 6px 0 10px; border-bottom: 1px solid var(--card-line); margin-bottom: 6px; }
  .bar { display: flex; gap: 2px; height: 16px; border-radius: 999px; overflow: hidden; }
  .bar i { flex: 0 1 0; min-width: 0; }
  i.apps { background: var(--accent); } i.windows { background: var(--gold); } i.back { background: color-mix(in srgb, var(--ink) 42%, transparent); } i.free { background: color-mix(in srgb, var(--ink) 9%, transparent); }
  .shares p { display: flex; flex-wrap: wrap; gap: 4px 22px; margin: 9px 0 0; font-size: 14px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .shares p span { display: inline-flex; align-items: center; gap: 7px; }
  .shares p i { width: 10px; height: 10px; border-radius: 50%; }
  .shares b { color: var(--ink); }
  .group { width: 100%; padding: 0; text-align: left; border-radius: 12px; }
  .group svg { justify-self: center; width: 16px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; rotate: -90deg; transition: rotate 200ms var(--ease-out); }
  .group[aria-expanded="true"] svg { rotate: 0deg; }
  .rows.in { padding-bottom: 8px; }
  .rows.in .who { font-weight: 600; }
  .who small { margin-left: 8px; font-size: 12.5px; font-weight: 500; color: var(--ink-soft); }
  .more { min-height: 38px; margin: 2px 0; padding: 0 14px; border-radius: 999px; font-size: 13.5px; font-weight: 700; color: var(--ink-soft); }
  .foot { display: flex; justify-content: flex-end; align-items: center; gap: 12px; min-height: 44px; font-size: 13.5px; color: var(--ink-soft); }
  .page-head { margin-bottom: 20px; }
  .mood { color: var(--good); } .mood.busy { color: var(--accent); }
  .screen { container-type: inline-size; }
  .whole { display: grid; grid-auto-flow: column; grid-auto-columns: minmax(0, 1fr); gap: 12px; margin-bottom: 14px; }
  .part { position: relative; display: grid; align-content: start; min-width: 0; min-height: 142px; padding: 13px 0 0; overflow: hidden; text-align: left; }
  .part > span { padding-inline: 15px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .name { font-size: 14px; font-weight: 700; color: var(--ink-soft); }
  .big { font-family: var(--serif); font-size-adjust: none; font-size: 36px; line-height: 1.15; font-variant-numeric: tabular-nums; }
  .big small { margin-left: 5px; font-family: var(--sans); font-size: 14px; font-weight: 600; color: var(--ink-soft); }
  .sub { font-size: 13px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .part svg { display: block; width: 100%; height: 40px; margin-top: 6px; }
  .area { fill: var(--accent); opacity: 0.12; }
  .line { fill: none; stroke: var(--accent); stroke-width: 2; vector-effect: non-scaling-stroke; }
  .two { stroke: var(--ink-soft); }
  .part.on .name, .hot .big { color: var(--accent); }
  .part.on::after { content: ""; position: absolute; inset: 0; border-radius: inherit; box-shadow: inset 0 0 0 2px var(--accent); pointer-events: none; }
  button.part:active { transform: scale(0.985); }

  .list { padding: 10px 18px; }
  .rows { position: relative; }
  .row { display: grid; grid-template-columns: 30px minmax(0, 1fr); grid-auto-flow: column; grid-auto-columns: 112px; align-items: center; gap: 0 10px; min-height: 46px; }
  .head { min-height: 38px; }
  h2 { grid-column: 1 / 3; margin: 0; font-size: 19px; font-weight: 700; }
  .col { min-height: 32px; padding: 0 12px; border-radius: 10px; text-align: right; font-size: 14px; font-weight: 700; color: var(--ink-soft); }
  .col.on { color: var(--accent); }
  .who { min-width: 0; font-size: 15.5px; font-weight: 700; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .val { position: relative; display: grid; align-items: center; height: 36px; padding: 0 12px; text-align: right; font-size: 14.5px; font-variant-numeric: tabular-nums; white-space: nowrap; }
  .val i { position: absolute; inset: 0; border-radius: 10px; background: color-mix(in srgb, var(--accent) 26%, transparent); transition: opacity 420ms var(--ease-out); }
  .calm .val i { transition-duration: 0s; }
  .val em { position: relative; font-style: normal; }
  .val.on { font-weight: 700; }
  .do { display: flex; justify-content: flex-end; }
  .end { min-height: 32px; padding: 4px 14px; border-radius: 999px; font-size: 13.5px; font-weight: 700; color: var(--ink-soft); background: color-mix(in srgb, var(--ink) 6%, transparent); white-space: nowrap; }
  .end:active { transform: scale(0.97); }
  .force { color: var(--bad); }
  .closing { padding: 4px 14px; font-size: 13.5px; color: var(--ink-soft); }
  @media (hover: hover) and (pointer: fine) { .end:hover { color: var(--ink); background: var(--hover); } .force:hover { color: var(--bad); } .col:hover, .group:hover, .more:hover { background: var(--hover); } }
  .none { margin: 0; padding: 26px 0; text-align: center; color: var(--ink-soft); }
  .sr { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }

  @media (max-height: 760px) and (min-width: 721px) { /* a low window: still one screen */
    .part { min-height: 116px; padding-top: 8px; }
    .big { font-size: 28px; }
    .part svg { height: 28px; }
    .row { min-height: 37px; } .head { min-height: 34px; }
    .val, .end { height: 30px; min-height: 0; }
  }
  @container (max-width: 760px) { /* half a window: the memory, the processor, and what the apps are sorted by */
    .whole { grid-auto-flow: row; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 10px; }
    .part { min-height: 116px; padding-top: 9px; }
    .big { font-size: 28px; }
    .part svg { height: 28px; }
    .row { grid-auto-columns: 92px; gap: 0 8px; }
    :is(.col, .val):is(.gpu, .disk):not(.on) { display: none; }
  }
  @media (max-width: 720px) { /* only what the apps are sorted by */
    .whole { grid-template-columns: repeat(2, minmax(0, 1fr)); }
    .list { padding: 10px 14px; }
    .row { grid-template-columns: 30px minmax(0, 1fr) 96px; grid-auto-columns: auto; min-height: 48px; }
    .val:not(.on), .col:not(.on) { display: none; }
    .col { min-height: 44px; }
    .do { min-width: 56px; }
    .end { min-height: 44px; }
  }
</style>
