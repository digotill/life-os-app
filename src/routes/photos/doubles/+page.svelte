<!-- Double photos, opened from Photos: the same picture more than once, with the best one chosen. Then one shot in other colours, and shots
     that are nearly the same: there nothing is chosen. The finder works by itself in the background (src-tauri/src/doubles). What goes, goes to the bin, with one Undo. -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import Art from "$lib/art/Art.svelte";
  import { changed, doublesBack, doublesClean, doublesHold, doublesKeep, doublesList, doublesState, here, saw, type Cleaned, type Work } from "$lib/media/doubles.svelte";
  import { copiesSay, factsSay, goesSay, kept, photosSay, pickOf, picksOf, pieces, presses, spare, without, type Item, type List, type Part, type Pick, type Press, type Same } from "$lib/media/doubles-logic";
  import DoublesBig from "$lib/media/DoublesBig.svelte";
  import { home } from "$lib/media/fly";
  import Justified from "$lib/media/Justified.svelte";
  import { bytes } from "$lib/media/lib-logic";
  import type { Clip } from "$lib/media/library";
  import { whenSays } from "$lib/media/names";
  import Pop from "$lib/pc/Pop.svelte";
  import { makePreviews } from "$lib/media/previews";
  import type { Ratios } from "$lib/media/ratios.svelte";
  import { redraws } from "$lib/media/signs";
  import { binThings, hides } from "$lib/media/things";
  import Thumb from "$lib/media/Thumb.svelte";
  import { stateSays, type FaceState } from "$lib/people/people-logic";
  import { phone } from "$lib/phone";
  import { remember, sameOr } from "$lib/remember";
  import Segmented from "$lib/settings/Segmented.svelte";
  import { closes } from "$lib/shell/first.svelte";
  import { here as keptPage, leaves, shows } from "$lib/shell/keep.svelte";
  import { onBack } from "$lib/ui/back";
  import { lift } from "$lib/ui/pop";
  import Problem from "$lib/ui/Problem.svelte";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import { offerBack, undo } from "$lib/undo.svelte";

  const TABS: [Part, string][] = [["same", "The same"], ["colour", "Other colours"], ["near", "Nearly the same"]]; // three with a number are too wide for a phone
  const loose = (l: List) => [...l.near, ...l.colour].flat(); // where he picks himself
  const was = remember("doubles", () => ({ list, work, view }));
  const outside = (l: List) => (hides.size ? without(l, new Set([...l.same.flatMap((s) => s.items), ...loose(l)].filter((i) => hides.has(i.path)).map((i) => i.key))) : l); // without what is behind the PIN now
  let list: List = $state.raw(was.list ? outside(was.list) : { same: [], near: [], colour: [] });
  let work: Work | undefined = $state.raw(was.work);
  let view: Part = $state(was.view ?? "same");
  let loaded = $state(!!was.list || !here);
  let problem = $state("");
  leaves(() => () => { list = outside(list); });
  const mine = keptPage();

  // ---- Reading ----
  let asked = 0, changes = 0, unread = $state(""); // unread: why the list could not be read
  async function load() {
    if (!here || changes) return; // a change reads all of it again at its end
    const n = ++asked;
    try {
      const [l, s] = await Promise.all([doublesList(), doublesState()]);
      if (n !== asked) return;
      list = sameOr(list, l); work = sameOr(work, s);
      const can = spare(l.same);
      saw(can.n, can.bytes, l.same.length + l.near.length + l.colour.length);
      if (unread && problem === unread) problem = "";
      unread = "";
    } catch (e) { if (n === asked) problem = unread = String(e); }
    loaded = true;
  }
  load();
  $effect(() => { window.addEventListener("focus", load); return () => window.removeEventListener("focus", load); });
  const looking = $derived(!!work?.on && work.step !== "done");
  $effect(() => {
    if (!looking) return;
    let n = 0;
    const t = setInterval(async () => {
      if (document.hidden || !shows(mine)) return;
      const s = await doublesState().catch(() => undefined);
      if (!s) return;
      const over = work?.step !== s.step;
      work = sameOr(work, s);
      if (over || ++n % 10 === 0) load();
    }, 3000);
    return () => clearInterval(t);
  });
  const doing = $derived(!work ? "" : work.on && !work.problem && work.step === "sort" ? "Putting the same ones together…" : stateSays(work as FaceState, ["", "Looking for doubles"]));
  async function hold(on: boolean) {
    problem = "";
    try { await doublesHold(on); } catch (e) { problem = String(e); }
    load();
  }

  // ---- The pictures ----
  const made = $state<Record<string, string>>({}); // key -> a small picture that was made just now
  const picOf = (i: Item) => made[i.key] || i.thumb;
  $effect(() => makePreviews([...list.same.flatMap((s) => s.items), ...loose(list)].filter((i) => !i.thumb && !i.cloud) as Clip[], new Map(), (key, path) => (made[key] = path), 2));

  // ---- The same ----
  const can = $derived(spare(list.same));
  const sure = $derived(list.same.filter((s) => s.sure)), edits = $derived(list.same.filter((s) => s.loses === "edit")), unsure = $derived(list.same.filter((s) => !s.sure && s.loses !== "edit"));
  const sameGroups = $derived([{ key: "sure", items: sure, head: 0 }, { key: "edit", items: edits, head: phone.current ? 48 : 40 }, { key: "unsure", items: unsure, head: phone.current ? 74 : 62 }].filter((g) => g.items.length));

  /** Runs one change of the list, which shows at once, and reads all of it again when the last one is through. */
  async function change(now: List, f: () => Promise<unknown>) {
    changes++; asked++; problem = "";
    list = now;
    try { await f(); } catch (e) { problem = String(e); }
    if (!--changes) await load();
  }
  let done = $state(0), all = $state(0), stopped = false; // a long clean
  const cleaning = $derived(all > 0);
  /** One stays of each, the others go to the bin. Many go in pieces. */
  function clean(picks: Pick[], part: Part = "same") {
    const sum: Cleaned = { kept: [], added: [], n: 0, stayed: 0 }, parts = pieces(picks, picks.length > 3000 ? 1000 : 300);
    if (parts.length > 1) { all = picks.reduce((a, p) => a + p.go.length, 0); done = 0; stopped = false; }
    return change(list, async () => {
      try {
        for (const p of parts) {
          if (stopped) break;
          list = without(list, new Set(p.flatMap((x) => x.go)));
          const d = await doublesClean(p, part);
          sum.kept.push(...d.kept); sum.added.push(...d.added); sum.n += d.n; sum.stayed += d.stayed;
          done += p.reduce((a, x) => a + x.go.length, 0);
        }
        if (sum.stayed) throw `${photosSay(sum.stayed)} stayed. Another program may have ${sum.stayed === 1 ? "it" : "them"} open.`;
      } finally {
        all = 0; stopped = false;
        if (sum.kept.length) { offerBack("Deleted", part === "same" ? copiesSay(sum.n) : photosSay(sum.n), () => doublesBack(sum)); changed(); }
      }
    });
  }
  const many = $derived(presses(list, view));
  let asks = $state<{ p: Press; at: HTMLElement }>(); // a press that takes more than copies is asked once
  function press(p: Press, at: HTMLElement) {
    if (cleaning) return;
    if (p.ask && !asks) { asks = { p, at }; return; }
    asks = undefined; picked = {};
    clean(p.picks, p.part);
  }
  /** He wants all of these. */
  function keepAll(items: Item[]) {
    const keys = items.map((i) => i.key);
    return change(kept(list, items), async () => { await doublesKeep(keys, false); offerBack("Kept", photosSay(keys.length), () => doublesKeep(keys, true)); });
  }
  /** A press on a button that goes with its group: the next group has the focus, not the top of the page. */
  async function cleanOne(s: Same, n: number) {
    const job = clean([pickOf(s.items)]);
    await tick();
    if (document.activeElement === document.body) sheet?.querySelector<HTMLElement>(`[data-n="${Math.min(n, list.same.length - 1)}"] .btn`)?.focus({ preventScroll: true });
    await job;
  }

  // ---- Other colours, and nearly the same ----
  const shots = $derived(view === "colour" ? list.colour : list.near);
  const nearGroups = $derived(shots.map((items) => ({ key: items[0].key, items, head: 54 })));
  const shape = $derived(new Map(loose(list).map((i) => [i.key, i.w && i.h ? i.w / i.h : 0])));
  const shapes = { get ver() { return 0; }, get: (k: string) => shape.get(k) || undefined } as unknown as Ratios;
  let picked = $state<Record<string, boolean>>({});
  const chosen = $derived(shots.flat().filter((i) => picked[i.key]));
  let stood = "";
  const says = $derived(chosen.length ? (stood = `${photosSay(chosen.length)}, ${bytes(chosen.reduce((a, i) => a + i.size, 0))}`) : stood); // the bar goes away with the words it had
  function drop(items: Item[]) {
    picked = {};
    return change(without(list, new Set(items.map((i) => i.key))), async () => { try { await binThings(items.map((i) => ({ ...i, live: i.film ? { ...i, path: i.film } : undefined }) as unknown as Clip)); } finally { changed(); } });
  }

  // ---- One group in large ----
  let open = $state(""), at = $state(0); // the first key of the group
  let sheet = $state<HTMLElement>();
  $effect.pre(() => { void list; untrack(() => redraws(sheet, [], () => null, true)); }); // one goes or comes back: the others glide over
  const groups = $derived(view === "same" ? [...sure, ...edits, ...unsure].map((s) => s.items) : shots);
  const big = $derived(open ? groups.find((g) => g[0].key === open) : undefined);
  const now = $derived(big ? Math.min(at, big.length - 1) : 0);
  const tileOf = () => sheet?.querySelector<HTMLElement>(`[data-key="${big?.[view === "same" ? 0 : now]?.key}"] .pic`) ?? null;
  const show = (items: Item[], n = 0) => { open = items[0].key; at = n; };
  const close = () => { if (!big) return; home(tileOf()); open = ""; };
  closes(() => !!big, close);
  $effect(() => (big ? onBack(close) : undefined));
  /** After a choice the next group comes. */
  function then(act: (items: Item[]) => unknown) {
    const items = big!, i = groups.indexOf(items), next = groups[i + 1] ?? groups[i - 1];
    if (next) show(next); else open = "";
    act(items);
  }
  const only = () => { const n = now; then((l) => (view === "same" ? clean([pickOf(l, n)]) : drop(l.filter((_, i) => i !== n)))); };
  function deleteOne() {
    const l = big!, i = l[now];
    if (l.length < 3) return then(() => drop([i]));
    if (!now) open = l[1].key;
    drop([i]);
  }
</script>

<header class="page-head">
  <div><h1 class="page-title rise" style="--d: 40ms">Double photos</h1></div>
  <div class="acts rise" style="--d: 70ms">
    <Segmented label="Which photos" options={TABS.map(([v, text]) => ({ v, label: list[v].length && !phone.current ? `${text} ${list[v].length.toLocaleString("en-GB")}` : text }))} value={view} onchange={(v) => { view = v; picked = {}; }} />
    <a class="btn" href="/photos/review"><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M9.5 3.5L5 8l4.5 4.5" /></svg>Review</a>
  </div>
</header>

<Problem text={problem} />

{#if !here}<p class="soft">Only the laptop can look for doubles.</p>
{:else if unread && !list.same.length && !loose(list).length}<button class="btn" onclick={load}>Try again</button>
{:else if !loaded}<Skeleton id="doubles" cards={6} lines={5} min={280} />
{:else}
  {#if doing}
    <div class="work"><p role="status">{doing}</p>{#if work && (looking || !work.on)}<button class="btn sm" onclick={() => hold(!!work!.on)}>{work.on ? "Pause" : "Go on"}</button>{/if}</div>
  {/if}
  <!-- Each wall lies in a <div>: the page fades a view out when another comes, and never the wall by itself (data-still). -->
  <div class="sheet" bind:this={sheet}>
    {#if cleaning}
      <section class="clean">
        <div role="status"><h2>{done.toLocaleString("en-GB")} of {photosSay(all)} cleaned</h2><p>They go to the bin. You can undo all of it at the end.</p></div>
        <button class="btn" onclick={() => (stopped = true)}>Stop</button>
      </section>
    {:else}
      {#each many as p, n (p.key)}
        <section class="clean" class:more={n} data-press={p.key}>
          <div><h2>{p.title}</h2><p>{p.text}</p></div>
          <button class="btn" class:pri={!n} aria-haspopup={p.ask ? "dialog" : undefined} aria-expanded={p.ask ? asks?.p.key === p.key : undefined} aria-label="Bin {p.n.toLocaleString("en-GB")}, {p.title}" onclick={(e) => press(p, e.currentTarget)}>Bin {p.n.toLocaleString("en-GB")}</button>
        </section>
      {/each}
    {/if}
    {#if view === "same"}
      {#if list.same.length}
        <div><Justified groups={sameGroups} ratios={shapes} def={1.2} target={phone.current ? 310 : 262} gap={phone.current ? 14 : 20} even={1.2} id={(s) => s.items[0].key} tile={twin} label={own} /></div>
      {:else if work?.step === "done"}<div class="none"><Art name="empty/photos" width={150} /><p>No photo is here twice.</p></div>
      {:else}<div class="none"><Art name="empty/photos" width={150} /><p>None found yet.</p></div>{/if}
    {:else if shots.length}
      <div><Justified groups={nearGroups} ratios={shapes} def={4 / 3} target={(phone.current ? 130 : 190) * (view === "colour" ? 1.3 : 1)} gap={phone.current ? 4 : 8} id={(i) => i.key} tile={shot} label={moment} /></div>
    {:else}<div class="none"><Art name="empty/photos" width={150} /><p>{work?.step === "done" ? view === "colour" ? "No photo is here in other colours." : "No photos are nearly the same." : "None found yet."}</p></div>{/if}
  </div>
{/if}

{#snippet own(g: { key: string })}<div class="own"><h2>{g.key === "edit" ? "Edited copies" : "Look at these yourself"}</h2>{#if g.key !== "edit"}<p>A copy has something that the best one lacks.</p>{/if}</div>{/snippet}

{#snippet twin(s: Same, n: number, x: number, w: number, h: number)}
  {@const [best, ...rest] = s.items}
  <div class="twin" data-glides data-n={n} data-key={best.key} style:left="{x}px" style:width="{w}px" style:height="{h}px">
    <button class="pics" aria-label="Compare {best.name} with {copiesSay(rest.length)}" onclick={() => show(s.items)}>
      <span class="pic"><Thumb fill src={picOf(best)} cloud={best.cloud} /></span>
      <span class="rest">{#each rest.slice(0, 2) as i, k (i.key)}<span><Thumb fill src={picOf(i)} cloud={i.cloud} />{#if k === 1 && rest.length > 2}<b>+{rest.length - 2}</b>{/if}</span>{/each}</span>
      <span class="tag">Stays</span>
    </button>
    <div class="foot">
      {#if s.sure}<p><b>{factsSay(best)}</b><span>{goesSay(s)}</span></p>{:else}<p class="why">{goesSay(s)}</p>{/if}
      <button class="btn sm" disabled={cleaning} aria-label="Clean {best.name}" onclick={() => cleanOne(s, n)}>Clean</button>
    </div>
  </div>
{/snippet}

{#snippet moment(g: { items: Item[] })}
  <div class="moment"><h2>{whenSays(g.items[0].mtime)}</h2>{#if picksOf([g.items]).length}<button class="btn sm" disabled={cleaning} aria-label="Clean {whenSays(g.items[0].mtime)}" onclick={() => clean(picksOf([g.items]), view)}>Clean</button>{/if}<button class="btn sm" aria-label="Keep all of {whenSays(g.items[0].mtime)}" onclick={() => keepAll(g.items)}>Keep all</button></div>
{/snippet}

{#snippet shot(i: Item, n: number, x: number, w: number, h: number)}
  <div class="shot" data-glides class:on={picked[i.key]} data-n={n} data-key={i.key} style:left="{x}px" style:width="{w}px" style:height="{h}px">
    <button class="pic" aria-label="Open {i.name}" onclick={() => { const g = shots.find((l) => l.includes(i))!; show(g, g.indexOf(i)); }}><Thumb fill src={picOf(i)} cloud={i.cloud} />{#if i.stays}<span class="tag">Stays</span>{/if}</button>
    <button class="chk" aria-label="Pick {i.name}" aria-pressed={!!picked[i.key]} onclick={() => (picked[i.key] = !picked[i.key])}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3.5 8.5l3 3 6-7" /></svg></button>
  </div>
{/snippet}

{#if asks}
  {@const { p, at } = asks}
  <Pop {at} label="Delete {photosSay(p.n)}?" question onclose={() => (asks = undefined)}>
    <p><b>Delete {photosSay(p.n)}?</b><br />{p.ask} You can undo it.</p>
    <div class="two"><button class="btn" data-first onclick={() => { at.focus({ preventScroll: true }); asks = undefined; }}>Keep them</button><button class="btn pri" onclick={() => press(p, at)}>Delete</button></div>
  </Pop>
{/if}

{#if chosen.length && view !== "same" && !big}
  <div class="bar selbar float" class:up={!!undo.key} data-foot transition:lift>
    <span role="status">{says}</span>
    <button class="btn pri sm" onclick={() => drop(chosen)}>Delete</button>
    <button class="btn sm" onclick={() => (picked = {})}>Clear</button>
  </div>
{/if}

{#if big}
  <DoublesBig items={big} at={now} same={view === "same"} label={{ same: "The same photo", colour: "The same photo in other colours", near: "Nearly the same" }[view]} {picOf} tile={tileOf} onat={(n) => (at = n)} onclose={close} ononly={only} onall={() => then(keepAll)} ondelete={deleteOne} />
{/if}

<style>
  .soft { color: var(--ink-soft); }
  .acts :global(.seg) { background: color-mix(in oklab, var(--ink) 9%, color-mix(in srgb, var(--bg) 82%, transparent)); } /* it lies on the wallpaper here, not on a card */
  .work { display: flex; align-items: center; gap: 14px; min-height: 36px; margin-bottom: 14px; }
  .work p { margin: 0; font-size: 14.5px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .work .btn { flex: none; }
  h2 { margin: 0; font-size: 20px; font-weight: 700; letter-spacing: -0.02em; line-height: 1.2; font-variant-numeric: tabular-nums; }
  .clean { display: flex; align-items: center; justify-content: space-between; gap: 20px; margin: 4px 0 24px; }
  .clean h2 { font-size: 30px; }
  .clean.more { margin-top: -6px; }
  .clean.more h2 { font-size: 20px; }
  .clean p, .own p { margin: 4px 0 0; font-size: 15px; color: var(--ink-soft); text-wrap: pretty; }
  .clean .btn { flex: none; min-width: 120px; min-height: 48px; font-size: 16px; }
  .own { padding-bottom: 12px; }
  .twin { position: absolute; top: 0; display: grid; grid-template-rows: minmax(0, 1fr) 52px; }
  .pics { position: relative; display: grid; grid-template-columns: 2.1fr 1fr; gap: 4px; padding: 0; border-radius: 16px; overflow: hidden; transition: transform 140ms var(--ease-out); }
  .pics:active { transform: scale(0.985); }
  .pics:focus-visible { outline-offset: 2px; }
  .pics .pic, .rest, .rest > span { min-width: 0; min-height: 0; overflow: hidden; }
  .rest { display: grid; grid-auto-rows: minmax(0, 1fr); gap: 4px; }
  .rest > span { position: relative; }
  .rest :global(.th) { opacity: 0.5; transition: opacity 140ms var(--ease-out); }
  .pics:hover .rest :global(.th) { opacity: 0.8; }
  .rest b { position: absolute; inset: 0; display: grid; place-items: center; font-size: 20px; color: #fff; background: rgb(0 0 0 / 0.4); }
  .tag { position: absolute; left: 8px; bottom: 8px; padding: 2px 10px; border-radius: 999px; font-size: 12.5px; font-weight: 600; color: var(--ink); background: color-mix(in srgb, var(--bg) 88%, transparent); }
  .foot { display: flex; align-items: center; justify-content: space-between; gap: 6px; min-width: 0; }
  .foot p { display: grid; min-width: 0; margin: 0; font-size: 13px; line-height: 1.3; font-variant-numeric: tabular-nums; }
  .foot p > * { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .foot span, .foot .why { color: var(--ink-soft); }
  .foot .why { font-size: 13.5px; text-wrap: balance; }
  .foot .btn { flex: none; }
  .moment { display: flex; align-items: center; gap: 8px; padding-bottom: 8px; }
  .moment h2 { margin-right: 6px; font-size: 16px; }
  .shot { --tile: 12px; position: absolute; top: 0; }
  .shot .pic { position: relative; display: block; width: 100%; height: 100%; padding: 0; border-radius: var(--tile); overflow: hidden; transition: transform 140ms var(--ease-out); }
  .shot.on .pic { transform: scale(0.92); }
  .shot.on { border-radius: var(--tile); background: var(--hover); }
  .chk { position: absolute; z-index: 1; top: 8px; left: 8px; display: grid; place-items: center; width: 30px; height: 30px; padding: 0; border-radius: 50%; border: 2px solid #fff; background: rgb(18 8 10 / 0.35); transition: background-color 120ms var(--ease-out); }
  .chk svg { width: 15px; height: 15px; fill: none; stroke: #fff; stroke-width: 2.2; stroke-linecap: round; stroke-linejoin: round; opacity: 0; }
  .on .chk { background: var(--accent); border-color: var(--accent); }
  .on .chk svg { opacity: 1; stroke: var(--accent-ink); }
  .bar { position: fixed; z-index: 7; left: 50%; bottom: 24px; translate: -50% 0; display: flex; align-items: center; gap: 8px; width: max-content; max-width: calc(100vw - 32px); padding: 8px 10px 8px 20px; border-radius: 26px; font-size: 14.5px; font-variant-numeric: tabular-nums; transition: translate 200ms var(--ease-out); }
  .bar.up { translate: -50% -56px; } /* over the line that offers Undo */
  .none { display: grid; justify-items: center; gap: 12px; padding: 40px 0; text-align: center; font-size: 16px; color: var(--ink-soft); }
  @media (max-width: 720px) {
    .acts { flex-wrap: wrap; max-width: 100%; }
    .clean { flex-wrap: wrap; gap: 12px; }
    .clean h2, .clean.more h2 { font-size: 24px; }
    .clean .btn { flex: 1 1 100%; }
    .bar { bottom: var(--bottom, 44px); }
    .chk { width: 44px; height: 44px; top: 2px; left: 2px; border-width: 8px; border-color: transparent; background-clip: padding-box; box-shadow: inset 0 0 0 2px #fff; }
    .on .chk { border-color: transparent; }
  }
</style>
