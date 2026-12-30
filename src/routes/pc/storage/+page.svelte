<!-- PC > Storage: where does the room on a disk go? On top the whole disk as one bar, under it the blocks (lib/pc/BlockMap.svelte).
     The picture is of the last look, which Rust keeps. A look happens on a press, and by itself while this page is open,
     when the last one is older than 7 days and the laptop is on the charger.
     The page says what is there. What to do with it is the user's to say: nothing here tells him to delete anything. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onMount, tick, untrack } from "svelte";
  import { fade } from "svelte/transition";
  import HeadArt from "$lib/art/HeadArt.svelte";
  import BlockMap from "$lib/pc/BlockMap.svelte";
  import Pop from "$lib/pc/Pop.svelte";
  import Segmented from "$lib/settings/Segmented.svelte";
  import Problem from "$lib/ui/Problem.svelte";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import { room } from "$lib/pc/activity-logic";
  import { BLOCKS, count, crumb, far, hidden, holds, inApps, nameOf, pieces, place, sentence, share, warns, type Ask, type Item, type Open, type Piece, type State } from "$lib/pc/storage-logic";
  import { idle } from "$lib/idle/away.svelte";
  import { onPhone } from "$lib/phone";
  import { remember } from "$lib/remember";
  import { closes } from "$lib/shell/first.svelte";
  import { leaves } from "$lib/shell/keep.svelte";
  import { steps } from "$lib/shell/split.svelte";
  import { tip } from "$lib/viz/tip";

  const kept: Partial<{ s: State | null; open: Open | null }> = remember("pc.storage", () => ({ s, open: open?.way.length === 1 ? open : null }));
  let s = $state.raw<State | null>(kept.s ?? null);
  let open = $state.raw<Open | null>(kept.open ?? null);
  let problem = $state("");
  let freed = $state(0); // what lies in the bin of Windows since this page opened: the disk has it back once the bin is empty
  let said = $state(""); // the line under the blocks, after something was done
  const phone = onPhone(); // a phone may look at the picture, and nothing else
  const disk = $derived(s?.disk ?? "");
  const busy = $derived(!!s?.looking);
  const growing = $derived(busy && !s!.looking!.quiet);

  // ---- The picture ----
  let timer = 0, here = true, turn = 0, round = 0;
  const seen = () => here && document.visibilityState === "visible" && !idle.open;
  /** What may be opened next is read when the press begins, so it is there when it ends. */
  const near = new Map<string, Promise<Open | null>>();
  const read = (d: string, at: string) => invoke<Open | null>("storage_open", { disk: d, at });
  const trail = steps(), spot = () => (trail.state as { storage?: { disk: string; at: string } }).storage;

  /** How it stands now, and again in a moment while a look goes on. */
  async function look(want: string | null = disk || null) {
    clearTimeout(timer);
    const mine = ++turn;
    try {
      const was = s, n = await invoke<State>("storage_state", { disk: want });
      if (!here || mine !== turn) return;
      const chain = spot()?.disk === n.disk ? spot()!.at : "";
      // The big blocks grow with each answer. Inside one of them the picture is made again every third time: it has no fixed places.
      const later = growing && !!n.looking && !!chain && !!open && round++ % 3 > 0;
      const other = !was || was.disk !== n.disk || was.at !== n.at || was.part !== n.part || !!was.looking !== !!n.looking || (n.looking && !n.looking.quiet);
      if ((other || !open) && !later) {
        near.clear();
        const o = await read(n.disk, chain);
        if (!here || mine !== turn) return;
        open = o;
      }
      s = n;
      if (n.error) problem = n.error;
      if (n.looking && seen()) timer = window.setTimeout(look, 750);
    } catch (e) { if (here && mine === turn) problem = String(e); }
  }
  // A look that began by itself stops when nobody sees the page, so each time it is seen again Rust is asked again.
  let halted = false; // one that the user stopped stays stopped until the page is opened again
  const back = () => { if (seen()) { look(); if (!phone && !halted) alone(); } };
  $effect(() => { if (!idle.open) untrack(back); else clearTimeout(timer); });
  onMount(() => {
    document.addEventListener("visibilitychange", back);
    return () => { here = false; clearTimeout(timer); document.removeEventListener("visibilitychange", back); };
  });
  leaves(() => { here = false; clearTimeout(timer); return () => { here = true; halted = false; back(); }; }); // the page waits behind another one
  /** Rust says if it is time: only after 7 days, and on the charger. */
  async function alone() {
    try {
      const d = (await invoke<State>("storage_state", { disk: null })).disk;
      if (here && (await invoke<boolean>("storage_look", { disk: d, alone: true })) && here) look();
    } catch { /* the page says what is wrong when it reads the picture */ }
  }

  async function start() {
    problem = ""; said = "";
    if (open && open.way.length > 1) visit("");
    try { await invoke("storage_look", { disk, alone: false }); } catch (e) { problem = String(e); }
    look();
  }
  async function halt() { halted = true; try { await invoke("storage_stop", { disk }); } catch (e) { problem = String(e); } setTimeout(look, 150); }
  let next = $state(""); // the disk on its way: the blocks of the old one stay until those of the new one are there
  function change(d: string) {
    if (d === (next || disk)) return;
    said = ""; next = d; going++;
    try { if (spot()) trail.push({}); } catch { /* the app is still starting */ }
    look(d).finally(() => { if (next === d) next = ""; });
  }

  // Each place is a step in the history, so Back goes to the one before.
  function visit(at: string) {
    menu = null; said = "";
    try { trail.push({ storage: { disk, at } } as App.PageState); } catch { go(at); }
  }
  $effect(() => { const at = spot()?.at ?? "", d = spot()?.disk; untrack(() => { if (s && (!d || d === s.disk)) go(at); }); });
  let going = 0;
  async function go(at: string) {
    if (!open || next || open.way.at(-1)!.chain === at) { going++; return; }
    const mine = ++going;
    try {
      const o = await (near.get(at) ?? read(disk, at));
      if (mine === going && here && o) open = o;
    } catch (e) { if (mine === going) problem = String(e); }
  }
  const ready = (i: Item) => { if (i.chain !== null && !growing && !near.has(i.chain)) near.set(i.chain, read(disk, i.chain)); };
  const up = () => { const w = open?.way; if (w && w.length > 1) visit(w.at(-2)!.chain); };

  // ---- What a block can do ----
  type Menu = { item: Item; at: HTMLElement; point?: { x: number; y: number }; step: "menu" | "wait" | "ask" | "no"; ask?: Ask; no?: string };
  let menu = $state.raw<Menu | null>(null);
  let few = $state.raw<{ list: Item[]; at: HTMLElement; point: { x: number; y: number } } | null>(null);
  let moving = $state(""); // the path on its way to the bin
  closes(() => menu || few, () => { menu = few = null; });
  const show = (item: Item, at: HTMLElement, point?: { x: number; y: number }) => { few = null; menu = { item, at, point, step: "menu" }; };
  async function reveal(i: Item) {
    menu = null;
    try { await invoke("storage_show", { path: i.path }); } catch (e) { problem = String(e); }
  }
  async function question(m: Menu) {
    menu = { ...m, step: "wait" };
    const mine = menu;
    try { const ask = await invoke<Ask>("storage_ask", { path: m.item.path }); if (menu === mine) menu = { ...m, step: "ask", ask }; }
    catch (e) { if (menu === mine) menu = { ...m, step: "no", no: String(e) }; }
  }
  async function bin(m: Menu) {
    menu = null; problem = ""; said = "";
    moving = m.item.path!;
    try {
      const there = await invoke<boolean>("storage_bin", { path: m.item.path, ask: m.ask });
      if (there) freed += m.item.size;
      said = there ? `“${m.item.name}” is in the Recycle Bin of Windows. It can be brought back from there.` : `“${m.item.name}” is gone from its folder, but Life OS does not see it in the Recycle Bin.`;
    } catch (e) { problem = String(e); }
    moving = "";
    near.clear();
    const at = open?.way.at(-1)?.chain ?? "", o = await read(disk, at).catch(() => null);
    if (here && o && (open?.way.at(-1)?.chain ?? "") === at) open = o;
    look();
  }
  const one = $derived(s?.disks.find((d) => d.id === disk));
  const bar = $derived(s && one ? pieces(s, one) : []);
  const opened = $derived(open?.way[1]?.block ?? null);
  const ofApps = (b: string | null) => b === "apps" || b === "games";
  const day = new Date();
  /** A long way shows its end: that is where one is. */
  function end(node: HTMLElement, _way: number) { const go = () => tick().then(() => { node.scrollLeft = node.scrollWidth; }); go(); return { update: go }; }
</script>

<header class="page-head">
  <div>
    <h1 class="page-title rise" style="--d: 40ms">Storage</h1>
    <p class="page-sub rise" style="--d: 70ms">{s ? sentence(s, day) : problem ? "Life OS cannot look at the disk." : "Getting the last look"}</p>
  </div>
  <div class="acts rise" style="--d: 80ms">
    {#if s && s.disks.length > 1}<Segmented options={s.disks.map((d) => ({ v: d.id, label: d.name && d.name.length < 15 ? `${d.name} (${d.id})` : d.id }))} value={next || disk} label="Disk" onchange={change} />{/if}
    {#if s && !phone}{#if busy}<button class="btn" onclick={halt}>Stop</button>{:else if s.at || s.part || open}<button class="btn" class:pri={!s.at} onclick={start}>Check again</button>{/if}{/if}
  </div>
  <HeadArt name="empty/storage" />
</header>

<Problem text={problem} />

<!-- A piece is cut out of the whole bar: this stands exactly where it is seen, for the words at the mouse. -->
{#snippet over(p: Piece)}<i style:left="{p.from * 100}%" style:width="{(p.to - p.from) * 100}%" use:tip={p.key === "free" ? "" : `${p.name}, ${room(p.size)}`}></i>{/snippet}

{#if s && one}
  <section class="card disk rise" style="--d: 90ms" aria-label="The whole disk">
    <div class="nums"><p><b>{room(one.free)}</b> free of {room(one.total)}</p><p class="right">{room(one.total - one.free)} in use</p></div>
    <div class="bar" data-still>
      {#each bar as p (p.key)}
        {@const cut = `inset(0 calc(${((1 - p.to) * 100).toFixed(3)}% + 1px) 0 calc(${(p.from * 100).toFixed(3)}% + 1px) round 4px)`}
        {@const at = Object.keys(BLOCKS).indexOf(p.key) + 1}
        {#if at}<button style:clip-path={cut} style:background={p.color} aria-label="{p.name}, {room(p.size)}" tabindex="-1" onclick={() => visit(`b${at}`)}>{@render over(p)}</button>
        {:else}<span style:clip-path={cut} style:background={p.color} role="img" aria-label="{p.name}, {room(p.size)}">{@render over(p)}</span>{/if}
      {/each}
    </div>
    <div class="under">
      {#if busy}<div class="far" role="progressbar" aria-label="How far the look is" aria-valuenow={Math.round(far(s) * 100)} transition:fade={{ duration: 160 }}><i style:transform="translateX({((far(s) - 1) * 100).toFixed(2)}%)"></i></div>
      {:else if hidden(s)}<p in:fade={{ duration: 200 }}>{hidden(s)}</p>{/if}
    </div>
  </section>

  {#if open}
    <section class="card picture rise" style="--d: 110ms" aria-label="What is on it">
      <div class="path">
        <button class="up" aria-label="One folder up" disabled={open.way.length < 2} onclick={up}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M15 5l-7 7 7 7" /></svg></button>
        <nav class="nobar" aria-label="Where you are" use:end={open.way.length}><ol>
          {#each open.way as c, i (c.chain)}
            <li in:fade={{ duration: 180 }}>{#if i}<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 5l7 7-7 7" /></svg>{/if}<button aria-current={i === open.way.length - 1 ? "page" : undefined} onclick={() => i < open!.way.length - 1 && visit(c.chain)}>{crumb(c)}</button></li>
          {/each}
        </ol></nav>
        <span class="sum">{room(open.size)}{#if open.way.length > 1}<span class="part">, {share(open.size, one.total - one.free)} of what is in use</span>{/if}</span>
      </div>
      {#if open.parts.length || open.small[0]}
        <BlockMap {disk} {open} live={growing} onopen={(i) => visit(i.chain!)} onitem={show} onfew={(list, at, point) => (few = { list, at, point })} onup={up} onnear={ready} />
      {:else}<div class="empty" in:fade={{ duration: 200 }}>{growing ? "The first blocks come in a moment." : "Nothing in here takes room on this disk."}</div>{/if}
      <p class="said" role="status">
        {#if said}<span in:fade={{ duration: 200 }}>{said} {#if freed}<a href="/pc/bin">Empty the bin to get {room(freed)} back</a>{/if}</span>
        {:else if moving}<span in:fade={{ duration: 200 }}>Moving it to the Recycle Bin</span>
        {:else if ofApps(opened)}<span>An app goes through the Apps page. <a href="/pc/apps">Open Apps</a></span>
        {:else if !phone}<span class="soft">A press opens a block. A right click shows what it can do.</span>{/if}
      </p>
    </section>
  {:else if s.looking}<section class="card picture"><Skeleton id="pc.storage.map" h={420} lines={7} /></section>
  {:else}
    <section class="card first rise" style="--d: 110ms">
      <h2>No look at this disk yet</h2>
      <p>{phone ? "Start one in Life OS on the laptop. Then the picture is here too." : `Life OS reads the list of each folder and opens no file. ${s.charger ? "" : "On the charger it does that by itself. "}You can use the laptop meanwhile, and stop it at any time.`}</p>
      {#if !phone}<button class="btn pri" onclick={start}>Look now</button>{/if}
    </section>
  {/if}
{:else if !problem}
  <section class="card disk"><Skeleton stat h={96} /></section>
  <section class="card picture"><Skeleton id="pc.storage.map" h={420} lines={7} /></section>
{/if}

{#if few}
  <Pop at={few.at} point={few.point} label="Smaller things" onclose={() => (few = null)}>
    <div class="many nobar">
      {#each few.list as i (i.key)}<button class="li" onclick={(e) => { if (i.chain !== null && !i.closed) { few = null; visit(i.chain); } else { const { at, point } = few!; e.stopPropagation(); show(i, at, point); } }}><span class="n">{nameOf(i)}</span><span class="v">{room(i.size)}</span></button>{/each}
    </div>
    {#if open && open.small[1]}<p>{few.list.length ? "And " : ""}{count(open.small[1])} more, {room(open.small[0])} together.</p>{/if}
  </Pop>
{/if}

{#if menu}
  {@const m = menu}
  {@const i = m.item}
  <Pop at={m.at} point={m.point} label={nameOf(i)} question={m.step === "ask" || m.step === "no"} onclose={() => (menu = null)}>
    {#if m.step === "menu" || m.step === "wait"}
      <p><b>{nameOf(i)}</b><br />{room(i.size)}{i.chain !== null ? `, ${count(i.files)} ${i.files === 1 ? "file" : "files"}` : ""}{#if i.path}<br /><span class="where">{place(i.path)}</span>{/if}</p>
      {#if i.chain !== null && !i.closed}<button class="li" onclick={() => visit(i.chain!)}>Open it here</button>{/if}
      {#if !phone}
        {#if i.path}<button class="li" onclick={() => reveal(i)}>Show in folder</button>{/if}
        {#if ofApps(i.block) && (i.app || !i.path)}<a class="li" href={inApps(i)}>{i.app ? "See it in Apps" : "Open Apps"}</a>{/if}
        {#if !i.why}<button class="li" disabled={m.step === "wait" || !!moving} onclick={() => question(m)}>{m.step === "wait" ? "Looking at it" : "Move to the Recycle Bin"}</button>
        {:else if i.path}<p class="why">It cannot go to the Recycle Bin. {i.why}</p>{/if}
      {/if}
    {:else if m.step === "ask"}
      <p><b>Move “{m.ask!.name}” to the Recycle Bin?</b><br />{warns(m.ask!)}</p>
      <div class="two"><button class="btn" data-first onclick={() => (menu = null)}>Leave it</button><button class="btn pri" onclick={() => bin(m)}>Move it</button></div>
    {:else}
      <p><b>“{i.name}” stays where it is.</b><br />{m.no}</p>
      <div class="two"><button class="btn" data-first onclick={() => (menu = null)}>OK</button></div>
    {/if}
  </Pop>
{/if}

<style>
  .card { margin-bottom: 16px; }
  h2 { margin: 0; font-size: 19px; }

  .disk { --bar-free: color-mix(in srgb, var(--ink) 9%, transparent); padding: 16px 20px 12px; }
  .nums { display: flex; align-items: baseline; justify-content: space-between; gap: 16px; }
  .nums p { margin: 0; font-size: 15px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .nums b { font-family: var(--serif); font-size-adjust: none; font-size: 34px; font-weight: 400; line-height: 1.1; color: var(--ink); }
  .bar { position: relative; height: 28px; margin: 10px -1px 0; }
  .bar > * { position: absolute; inset: 0; width: 100%; height: 100%; padding: 0; transition: clip-path 800ms linear; }
  .bar i { position: absolute; top: 0; height: 100%; }
  .under { height: 22px; padding-top: 6px; font-size: 13px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .under p { margin: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .far { height: 5px; margin-top: 4px; border-radius: 999px; overflow: hidden; background: var(--bar-free); }
  .far i { display: block; height: 100%; border-radius: 999px; background: var(--accent); transition: transform 800ms linear; }

  .picture { padding: 10px 14px 10px; }
  .path { display: flex; align-items: center; gap: 6px; min-height: 40px; margin-bottom: 8px; }
  .up { flex: none; display: grid; place-items: center; width: 36px; height: 36px; border-radius: 12px; }
  .up:disabled { opacity: 0.35; }
  svg { width: 20px; height: 20px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  nav { flex: 1; min-width: 0; overflow: auto hidden; }
  ol { display: flex; align-items: center; margin: 0; padding: 0; list-style: none; }
  nav li { display: flex; align-items: center; flex: none; }
  nav li svg { width: 14px; height: 14px; color: var(--ink-soft); }
  nav button { max-width: 260px; min-height: 36px; padding: 4px 8px; border-radius: 10px; font-size: 15px; font-weight: 600; color: var(--ink-soft); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  nav button[aria-current] { color: var(--ink); font-weight: 700; }
  .sum { flex: none; padding-right: 6px; font-size: 15px; font-weight: 700; font-variant-numeric: tabular-nums; }
  .part { font-weight: 400; color: var(--ink-soft); }
  .said { min-height: 34px; margin: 0; padding: 9px 6px 0; font-size: 13.5px; line-height: 1.4; }
  .said a { font-weight: 650; color: var(--accent); text-decoration: none; }
  .soft { color: var(--ink-soft); }
  .empty { display: grid; place-items: center; height: clamp(340px, 50vh, 560px); color: var(--ink-soft); }

  @media (hover: hover) and (pointer: fine) { .up:not(:disabled):hover, nav button:not([aria-current]):hover { background: var(--hover); color: var(--ink); } }
  .first { padding: 40px 24px 44px; text-align: center; }
  .first p { max-width: 56ch; margin: 8px auto 0; color: var(--ink-soft); }
  .first .btn { margin-top: 18px; }

  .where { font-size: 13px; }
  .why { border-top: 1px solid var(--card-line); }
  .many { max-height: 320px; overflow: hidden auto; }
  .many .li { justify-content: space-between; gap: 14px; }
  .many .n { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .many .v { flex: none; font-weight: 600; font-variant-numeric: tabular-nums; color: var(--ink-soft); }

  @media (max-width: 720px) {
    .acts { width: 100%; }
    .disk { padding: 14px 14px 10px; }
    .bar > * { pointer-events: none; } /* too low for a finger: the blocks below open the same */
    .under { height: auto; min-height: 22px; }
    .under p { white-space: normal; }
    .picture { padding: 6px 8px 8px; }
    .up { width: 44px; height: 44px; }
    nav button { min-height: 44px; }
    .part { display: none; }
  }
</style>
