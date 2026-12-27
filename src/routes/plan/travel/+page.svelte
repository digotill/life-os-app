<!-- Travel: when do I go, and what must I still do before? One trip shows, the running one or the next; the others are a press away.
     One file per trip in trips\, with dates, a packing list, a Bring back list and a plan. -->
<script module lang="ts">
  import { loose } from "$lib/shell/loose";
  /** The new trip. It stays while the form is folded away or another page shows, and the window asks before it closes with words in it. */
  const form = $state({ name: "", from: "", to: "" });
  loose.add(() => form.name);
</script>

<script lang="ts">
  import { badDay, dateField } from "$lib/ui/DatePop.svelte";
  import Glide from "$lib/ui/Glide.svelte";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import Problem from "$lib/ui/Problem.svelte";
  import Art from "$lib/art/Art.svelte";
  import HeadArt from "$lib/art/HeadArt.svelte";
  import { keptAs, keptBefore } from "$lib/media/cover-logic";
  import { coverMove, wideOf } from "$lib/media/covers.svelte";
  import TripFace from "$lib/life/TripFace.svelte";
  import TripCover from "$lib/life/TripCover.svelte";
  import TaskRow from "$lib/TaskRow.svelte";
  import { remember } from "$lib/remember";
  import { Sure } from "$lib/sure.svelte";
  import { opensAt, opensOnNew } from "$lib/shell/new.svelte";
  import { attempt, takeFocus } from "$lib/run";
  import { tick } from "svelte";
  import { fly } from "svelte/transition";
  import { quintOut } from "svelte/easing";
  import { tip } from "$lib/viz/tip";
  import { onPhone, phone } from "$lib/phone";
  import { onBack } from "$lib/ui/back";
  import { trips as readTrips, createTrip, setTrip, archiveTrip, addCheck, addBack, setCheck, editCheck, removeCheck, type Trip } from "$lib/life/life";
  import { runningTrip, goingHome, notOnList, isPast, countdown, nextTrip, packed, lastList } from "$lib/life/life-logic";
  import { ymd, parse } from "$lib/plan-logic";
  import { days } from "$lib/projects/logic";
  import type { Item } from "$lib/plan";
  import { swap } from "$lib/motion";
  import { hold } from "$lib/mind/autosave";
  import { Keeper } from "$lib/mind/keep.svelte";
  import { planText } from "$lib/mind/kinds";
  import { closes } from "$lib/shell/first.svelte";
  import { LEAVE } from "$lib/shell/moves";
  const sure = new Sure(); // asks twice before it goes

  const kept = remember("travel", () => ({ list, open, year, all }));
  let list: Trip[] = $state(kept.list ?? []);
  let problem = $state("");
  let open: string = $state(runningTrip(kept.list ?? [], ymd(new Date()))?.file ?? kept.open ?? ""); // the file of the trip that shows, "" when no trip is ahead
  let side = $state(0); // where the trip that comes in starts from: 1 is the right
  let making = $state(false);
  opensOnNew(() => (making = true));
  let head = $state<typeof form | null>(null); // the trip's name and dates while they are edited
  let headWas = { name: "", from: "", to: "" }; // and as they were when that began
  let busy = $state(false);
  let pack = $state("");
  let rest = $state<{ file: string; things: string[] } | null>(null); // what of the last list did not reach the file
  let home = $state(""); // a thing typed for the Bring back list
  let year: boolean = $state(kept.year ?? false); // the year ahead is open
  let all: boolean = $state(kept.all ?? false); // every trip made, not the last eight
  let loaded = $state(!!kept.list); // no empty line flashes before the first read
  let today = $state(ymd(new Date()));

  const shown = $derived(list.find((t) => t.file === open));
  // svelte-ignore state_referenced_locally
  let plan = $state(shown?.plan ?? "");
  const text = new Keeper(planText, () => ({ plan }), (v) => { plan = v.plan; }, { after: (v) => { const t = list.find((x) => x.file === text.id); if (t) t.plan = v.plan; } });
  let gone = false; // the page was left while the files were read
  /** False when the files could not be read. */
  async function load() {
    today = ymd(new Date());
    try {
      await text.ready;
      const got = await readTrips();
      if (gone) return false;
      list = got; problem = "";
      loaded = true;
      if (!text.id) place(!away && got.some((t) => t.file === open) ? open : first()); // a running trip leads
      // Typed plan text is never replaced; a clean box follows the file. Its trip can be gone: then the next one shows.
      else if (!(await text.look(async () => { const t = got.find((x) => x.file === text.id); return t && { v: { plan: t.plan }, mtime: t.mtime }; }))) place(first());
      return true;
    } catch (e) { problem = String(e); }
    loaded = true;
    return false;
  }
  load();
  $effect(() => {
    window.addEventListener("focus", load);
    return () => { gone = true; window.removeEventListener("focus", load); };
  });

  const away = $derived(runningTrip(list, today));
  const ahead = $derived([...(away ? [away] : []), ...list.filter((t) => t !== away && !isPast(t, today))]);
  const were = $derived(list.filter((t) => isPast(t, today)).sort((a, b) => b.from.localeCompare(a.from)));
  const first = () => (away ?? nextTrip(list, today) ?? ahead[0])?.file ?? "";
  // The names on top: the first six, and the one that shows. The rest stand in the year ahead.
  const tabs = $derived(ahead.filter((t, i) => i < 6 || t.file === open));

  const short = (d: string, y: boolean) => parse(d).toLocaleDateString("en-GB", { day: "numeric", month: "short", ...(y ? { year: "numeric" } : {}) });
  /** "10 to 13 Jan". The year stands there only when it is not clear. */
  function range(t: Trip) {
    if (!t.from) return "No dates yet";
    const y = isPast(t, today) || days(today, t.to || t.from) > 300, one = !t.to || t.to === t.from;
    if (one) return short(t.from, y);
    return `${t.from.slice(0, 7) === t.to.slice(0, 7) ? parse(t.from).getDate() : short(t.from, y && t.from.slice(0, 4) !== t.to.slice(0, 4))} to ${short(t.to, y)}`;
  }
  const inDays = (t: Trip) => { const n = countdown(t, today); return n === null ? (t.from ? "Now" : "") : n === 0 ? "Today" : n === 1 ? "Tomorrow" : `in ${n} days`; };
  const things = (n: number) => `${n} ${n === 1 ? "thing" : "things"}`;

  // The year ahead: 12 months from this one, each dated trip a bar placed by its dates.
  const span = $derived.by(() => {
    const t = parse(today), a = new Date(t.getFullYear(), t.getMonth(), 1), b = new Date(t.getFullYear(), t.getMonth() + 12, 1);
    const at = (d: Date) => Math.max(0, Math.min(1, (d.getTime() - a.getTime()) / (b.getTime() - a.getTime())));
    const months = Array.from({ length: 12 }, (_, i) => new Date(a.getFullYear(), a.getMonth() + i, 1));
    const bars = ahead.filter((x) => x.from).map((x) => {
      const f = parse(x.from), e = parse(x.to || x.from);
      e.setDate(e.getDate() + 1);
      return { t: x, left: at(f) * 100, width: Math.max(1.4, (at(e) - at(f)) * 100), out: f >= b };
    }).filter((x) => !x.out);
    return { months, bars, now: at(t) * 100 };
  });
  const run = (f: () => Promise<unknown>) => attempt(f, load, (m) => (problem = m));
  // A failed edit keeps the row open, so the typed text is not lost.
  const edit = (t: Trip, it: Item, words: string) => run(() => editCheck(t.file, it, words)).then((ok) => { if (!ok) throw new Error(problem); });

  function place(file: string) {
    const t = list.find((x) => x.file === file), at = (f: string) => ahead.findIndex((x) => x.file === f);
    side = open && t ? Math.sign(at(file) - at(open)) : 0;
    open = t ? file : "";
    head = null;
    if (t) text.open(file, { v: { plan: t.plan }, mtime: t.mtime }); else { text.close(); plan = ""; }
  }
  /** Another trip. It stays where it is when the plan typed here did not reach its file, with the reason above it. */
  async function show(file: string, near = false) {
    if (file === text.id || !(await text.flush()) || !(await keepHead())) return;
    const turn = async () => {
      if (!(await text.flush()) || !(await load())) return; // a letter typed meanwhile, and the plan as the file has it now
      place(file);
      await tick();
      if (!near) document.querySelector(".main")?.scrollTo({ top: 0 });
      document.querySelector(".seg [aria-checked=true]")?.scrollIntoView({ block: "nearest", inline: "center" });
    };
    await (near ? turn() : swap(turn));
  }
  opensAt("trip", async (f) => { await load(); if (list.some((t) => t.file === f)) show(f); });

  async function make(e: SubmitEvent) {
    e.preventDefault();
    if (!form.name.trim()) return;
    let file = "";
    const f = { ...form };
    Object.assign(form, { name: "", from: "", to: "" }); // empty at once, so a second Enter cannot make it twice
    await run(async () => (file = await createTrip(f.name, f.from, f.to)));
    if (file) { if (!form.name) making = false; show(file, true); } else Object.assign(form, f);
  }
  async function addPack(e: SubmitEvent, file: string) {
    e.preventDefault();
    if (!pack.trim()) return;
    const t = pack;
    pack = ""; // empty at once, so a second Enter cannot add it twice
    if (!(await run(() => addCheck(file, t)))) pack = t;
  }
  /** Takes over a list with all ticks off. What did not reach the file stays behind the button. */
  async function takeList(file: string, from: string[]) {
    if (busy) return;
    busy = true;
    rest = { file, things: [...from] };
    await run(async () => { while (rest?.things.length) { await addCheck(file, rest.things[0]); rest.things.shift(); } });
    if (!rest.things.length) rest = null;
    busy = false;
  }
  async function addHome(e: SubmitEvent, file: string) {
    e.preventDefault();
    if (!home.trim()) return;
    const t = home;
    home = "";
    if (!(await run(() => addBack(file, [t])))) home = t;
  }
  async function putAway(t: Trip) {
    if (!(await text.flush())) return; // the plan goes with it, whole
    await run(() => archiveTrip(t));
  }
  let headForm = $state<HTMLElement>();
  async function editHead(t: Trip) {
    if (head) return void keepHead();
    headWas = { name: t.name, from: t.from, to: t.to };
    head = { ...headWas };
  }
  async function saveHead(t: Trip) {
    if (busy || !head?.name.trim()) return;
    const f = head;
    busy = true;
    if (await run(() => setTrip(t.file, f, headWas))) head = null; // not saved: the form stays, with the reason
    busy = false;
  }
  /** What was typed for the name and the dates is saved before another trip shows. False when it did not reach the file. */
  async function keepHead() {
    if (!head || !shown || badDay(headForm)) return !head;
    if (!head.name.trim() || (head.name === headWas.name && head.from === headWas.from && head.to === headWas.to)) head = null;
    else await saveHead(shown);
    return !head;
  }
  $effect(() => { if (head) return hold(keepHead); });
  const past = $derived(!!shown && isPast(shown, today));
  const leave = () => show(first());
  closes(() => making || head || year || open !== first(), () => { making = year = false; head = null; if (open !== first()) return leave(); });
  // Android's Back closes what is open before it leaves the page.
  $effect(() => (phone.current && past ? onBack(leave) : undefined));
  $effect(() => (phone.current && making ? onBack(() => (making = false)) : undefined));
  $effect(() => (phone.current && head ? onBack(() => (head = null)) : undefined));
  let newBtn = $state<HTMLButtonElement>();
  const onkey = (e: KeyboardEvent) => {
    if (e.key !== "Escape" || e.defaultPrevented) return;
    if (making) { making = false; newBtn?.focus(); }
    else if (head) head = null;
    else if (past && !(e.target as HTMLElement).closest("textarea")) leave();
  };
</script>

<svelte:window onkeydown={onkey} />

{#snippet plus()}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" /></svg>{/snippet}

{#snippet bag(t: Trip)}
  {@const p = packed(t.packing)}
  {@const from = t.packing.length ? undefined : lastList(list, t, today)}
  <section class="pane bare" data-tell="What to pack; tick it when it is in the bag.">
    <header><h2>In the <span class="serif-i">bag</span></h2>{#if p.of}<span class="soft">{p.done === p.of ? "all in" : `${p.done} of ${p.of} in`}</span>{/if}</header>
    {#if t.packing.length}
      <div class="rows">
        {#each t.packing as it (it.line)}
          <TaskRow {it} {today} full dated={false} ontoggle={() => run(() => setCheck(t.file, it, !it.done))} onremove={() => run(() => removeCheck(t.file, it))} onedit={(x) => edit(t, it, x)} />
        {/each}
      </div>
    {:else}<p class="soft">Nothing to pack yet.</p>{/if}
    {#if rest?.file === t.file && !busy}
      <button class="btn take" onclick={() => takeList(t.file, rest!.things)}><span>Add the {things(rest.things.length)} that are left</span></button>
    {:else if from}
      <button class="btn take" disabled={busy} onclick={() => takeList(t.file, from.packing.map((i) => i.text))}><span>Start from {from.name}</span><small>{things(from.packing.length)}</small></button>
    {/if}
    <form class="add" onsubmit={(e) => addPack(e, t.file)}>
      <input bind:value={pack} placeholder="Add something to pack" aria-label="New packing item" />
      <button class="btn pri sm" disabled={!pack.trim()}>Add</button>
    </form>
  </section>
{/snippet}

{#snippet back(t: Trip)}
  {@const more = notOnList(t.packing, t.back)}
  <section data-tell="What to bring back home.">
    <header>
      <h2>{#if away?.file === t.file && goingHome(t, today)}Do not forget to <span class="serif-i">bring back</span>{:else}Bring <span class="serif-i">back</span>{/if}</h2>
      {#if t.back.length}<span class="soft">{t.back.filter((i) => i.done).length} of {t.back.length}</span>{/if}
    </header>
    {#if t.back.length}
      <div class="rows">
        {#each t.back as it (it.line)}
          <TaskRow {it} {today} full dated={false} ontoggle={() => run(() => setCheck(t.file, it, !it.done))} onremove={() => run(() => removeCheck(t.file, it))} onedit={(x) => edit(t, it, x)} />
        {/each}
      </div>
    {:else}<p class="soft">Nothing to bring back yet.</p>{/if}
    {#if more.length}
      <button class="btn take" onclick={() => run(() => addBack(t.file, more))}><span>{t.back.length ? `Add ${more.length} more I packed` : "Start from what I packed"}</span></button>
    {/if}
    <form class="add" onsubmit={(e) => addHome(e, t.file)}>
      <input bind:value={home} placeholder="Something to bring home" aria-label="New thing to bring back" />
      <button class="btn pri sm" disabled={!home.trim()}>Add</button>
    </form>
  </section>
{/snippet}

{#snippet words()}
  <section class="plan pane bare" data-tell="The plan for this trip; it saves itself.">
    <header><h2>The <span class="serif-i">plan</span></h2></header>
    <!-- Nothing can be typed before the box knows its file, or its letters would be lost. -->
    <textarea class="field" bind:value={plan} readonly={text.id === undefined} oninput={() => text.edit()} onblur={() => text.flush()} placeholder="Flights, where you stay, things to book" aria-label="Plan"></textarea>
  </section>
{/snippet}

<header class="page-head">
  <h1 class="page-title rise">Travel</h1>
  <button class="btn rise" style="--d: 70ms" bind:this={newBtn} onclick={() => (making = !making)} aria-expanded={making}>{@render plus()}New trip</button>
  {#if shown}<HeadArt name="empty/travel" />{/if}
</header>
{#if tabs.length > 1 || (past && tabs.length)}
  <!-- On a line of its own, so every name shows whole. -->
  <div class="seg nobar rise" role="radiogroup" aria-label="Your trips" style="--d: 40ms">
    <Glide />
    {#each tabs as t (t.file)}<button role="radio" aria-checked={t.file === open} class:on={t.file === open} onclick={() => show(t.file, true)}>{t.name}</button>{/each}
  </div>
{/if}

{#if making}
  <form class="card make" data-tell="A new trip needs a place and its dates." onsubmit={make}>
    <input class="field grow" bind:value={form.name} placeholder="Where to? Such as: Lisbon long weekend" aria-label="Trip" use:takeFocus />
    <label>From <input class="field" data-date use:dateField={[form.from, (v) => (form.from = v)]} aria-label="From" /></label>
    <label>To <input class="field" data-date use:dateField={[form.to, (v) => (form.to = v), form.from]} aria-label="To" /></label>
    <button class="btn pri" disabled={!form.name.trim()}>Make trip</button>
  </form>
{/if}

<Problem text={text.problem || problem} drop={text.problem ? async () => { if (!(await text.drop())) place(first()); } : undefined} />

{#if !loaded}
  <div class="face-to-come"></div>
  <Skeleton id="travel" lines={6} h={300} />
{:else}
  {#if shown}
    {@const t = shown}
    {@const on = away?.file === t.file}
    {#key t.file}
      <div class="trip" in:fly|local={{ x: 24 * side, y: 0, duration: side ? 260 : 0, delay: side ? LEAVE : 0, easing: quintOut }}>
        <TripFace {t} {today} away={on} range={range(t)}>
          {#if past}<button class="btn sm" onclick={leave}>Back</button>{/if}
          <button class="btn sm" onclick={() => editHead(t)} aria-expanded={!!head}>Edit</button>
          <button class="btn sm" onclick={() => sure.hit(t.file, () => putAway(t))} onblur={() => sure.key === t.file && (sure.key = "")}>{sure.key === t.file ? "Put it away?" : "Put away"}</button>
        </TripFace>
        {#if head}
          <form class="card make" data-tell="The name and the dates of this trip." bind:this={headForm} onsubmit={(e) => { e.preventDefault(); saveHead(t); }}>
            <input class="field grow" bind:value={head.name} placeholder="Name" aria-label="Trip" use:takeFocus />
            <label>From <input class="field" data-date use:dateField={[head.from, (v) => (head!.from = v)]} aria-label="From" /></label>
            <label>To <input class="field" data-date use:dateField={[head.to, (v) => (head!.to = v), head.from]} aria-label="To" /></label>
            <span class="acts"><button class="btn pri" disabled={busy || !head.name.trim()}>Save</button><button type="button" class="btn" onclick={() => (head = null)}>Cancel</button></span>
            {#if !onPhone() && wideOf(keptBefore(t.file)) && !wideOf(keptAs("place", t.file))}<button type="button" class="btn before" onclick={async () => (problem = await coverMove(keptBefore(t.file), keptAs("place", t.file)))}><img src={wideOf(keptBefore(t.file))} alt="" />Use the photo from before</button>{/if}
          </form>
        {/if}
        <div class="two">
          {#if on || t.back.length}
            {#if on && goingHome(t, today)}{@render back(t)}{@render bag(t)}{:else}{@render bag(t)}{@render back(t)}{/if}
          {:else}{@render bag(t)}{/if}
          {@render words()}
        </div>
      </div>
    {/key}
  {:else if text.id}
    <!-- The trip went away in another place while its plan was not saved here: the words stay until they are let go. -->
    {@render words()}
  {:else if !problem}
    <div class="empty" data-tell="Your next trip will stand here.">
      <Art name="empty/travel" width={250} />
      <p>{were.length ? "No trip ahead." : "No trips yet."} The sea is packed.</p>
      <button class="btn pri" onclick={() => (making = true)}>{@render plus()}New trip</button>
    </div>
  {/if}

  {#if ahead.length}
    <section class="fold pane bare" data-tell="Your trips in the months ahead.">
      <button class="ghead" aria-expanded={year} onclick={() => (year = !year)}>
        <h2>The year <span class="serif-i">ahead</span></h2><span class="soft">{ahead.length} {ahead.length === 1 ? "trip" : "trips"}</span>
        <svg class="chev" viewBox="0 0 16 16" aria-hidden="true"><path d="M4 6l4 4 4-4" /></svg>
      </button>
      {#if year}
        <div>
          {#if span.bars.length}
            <div class="months" role="img" aria-label="Your trips over the next 12 months">
              <span class="line" style:left="{span.now}%"></span>
              {#each span.months as m, i}<span class="m" class:first={i === 0}>{m.toLocaleDateString("en-GB", { month: phone.current ? "narrow" : "short" })}</span>{/each}
              {#each span.bars as b (b.t.file)}<span class="trk" style:left="{b.left}%" style:width="{b.width}%" use:tip={`${b.t.name}: ${range(b.t)}`}></span>{/each}
            </div>
          {/if}
          <ul class="list">
            {#each ahead as t (t.file)}
              {@const p = packed(t.packing)}
              <li><button class="line-of" onclick={() => show(t.file)}><b>{t.name}</b><span class="soft">{range(t)}</span><span class="soft">{inDays(t)}</span><span class="soft">{p.of ? `${p.done} of ${p.of} packed` : ""}</span></button></li>
            {/each}
          </ul>
        </div>
      {/if}
    </section>
  {/if}

  {#if were.length}
    <section class="were" data-tell="Trips you made; press one for its list and plan.">
      <header><h2>Where you <span class="serif-i">were</span></h2></header>
      <div class="covers">
        {#each all ? were : were.slice(0, 8) as t (t.file)}
          <!-- It grows into its trip, and Back folds the trip into it. While its trip shows it is only a stamp. -->
          <button class="art-host" data-grow={t.file === open ? undefined : `trip:${t.file}`} onclick={() => show(t.file)}>
            <TripCover {t} />
            <b>{t.name}</b><span class="soft">{parse(t.from || t.to).toLocaleDateString("en-GB", { month: "long", year: "numeric" })}</span>
          </button>
        {/each}
      </div>
      {#if were.length > 8 && !all}<button class="btn more" onclick={() => (all = true)}>All {were.length} trips</button>{/if}
    </section>
  {/if}
{/if}

<style>
  .seg { display: flex; flex-wrap: wrap; width: fit-content; max-width: 100%; gap: 2px; margin: 28px 0 18px; padding: 4px; border-radius: 22px; background: var(--hover); }
  .seg button { flex: none; max-width: 100%; min-height: 34px; padding: 4px 16px; border-radius: 999px; font-size: 15px; font-weight: 600; color: var(--ink-soft); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; transition: color 150ms var(--ease-out); }
  .seg .on { color: var(--ink); }

  .make { display: flex; flex-wrap: wrap; gap: 10px; padding: 12px 12px 12px 18px; margin-bottom: 14px; align-items: center; transform-origin: top right; }
  .trip .make { margin: 14px 0 0; }
  .make .grow { flex: 1 1 260px; }
  .make label { display: flex; align-items: center; gap: 8px; color: var(--ink-soft); }
  .acts { display: flex; gap: 10px; }
  .before { padding-left: 6px; }
  .before img { width: 42px; height: 26px; border-radius: 999px; object-fit: cover; }

  .face-to-come { height: 306px; margin-bottom: 26px; border-radius: 26px; background: var(--hover); }
  h2 { margin: 0; font-size: 21px; font-weight: 700; letter-spacing: -0.01em; }
  h2 .serif-i { font-size: 1.12em; color: var(--accent); }
  section > header { display: flex; align-items: baseline; justify-content: space-between; gap: 12px; margin-bottom: 6px; }
  .soft { font-size: 14px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  p.soft { margin: 6px 0 10px; }
  .two { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(360px, 100%), 1fr)); gap: var(--between, 26px) var(--between, 44px); align-items: start; margin-top: 26px; }
  .two > section { min-width: 0; }
  .rows { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(210px, 100%), 1fr)); column-gap: 24px; }
  .rows :global(.row.full) { min-height: 42px; padding: 5px 0; align-items: center; }
  .take { max-width: 100%; margin: 2px 0 6px; }
  .take span { overflow: hidden; text-overflow: ellipsis; }
  .take small { flex: none; font-size: 13px; font-weight: 400; color: var(--ink-soft); }
  .add { display: flex; gap: 10px; align-items: center; margin-top: 6px; padding: 4px 6px 4px 14px; border-radius: 999px; background: var(--hover); }
  .add input { flex: 1; min-width: 0; min-height: 34px; padding: 0; border: 0; border-radius: 6px; background: none; }
  .add:focus-within { outline: 2px solid color-mix(in oklab, var(--accent) 55%, transparent); outline-offset: 1px; }
  .add input:focus-visible { outline: none; box-shadow: none; }
  textarea { display: block; width: 100%; min-height: 168px; margin-top: 8px; border-radius: 16px; padding: 12px 16px; line-height: 1.5; }

  .empty { display: grid; justify-items: center; gap: 12px; padding: 26px 0 40px; text-align: center; }
  .empty p { margin: 0; font-size: 18px; color: var(--ink-soft); }

  .fold { margin-top: 30px; border-bottom: 1px solid var(--card-line); }
  .ghead { display: flex; align-items: center; gap: 12px; width: 100%; min-height: 56px; padding: 0; text-align: left; }
  .chev { width: 18px; margin-left: auto; fill: none; stroke: currentColor; stroke-width: 1.7; stroke-linecap: round; stroke-linejoin: round; transition: transform 200ms var(--ease-out); }
  [aria-expanded="true"] .chev { transform: rotate(180deg); }
  .months { position: relative; display: grid; grid-template-columns: repeat(12, 1fr); height: 64px; margin: 8px 0 12px; }
  .m { display: flex; align-items: flex-end; height: 100%; padding-left: 6px; border-left: 1px solid var(--card-line); font-size: 13px; color: var(--ink-faint); }
  .m.first { color: var(--ink-soft); font-weight: 600; }
  .line { position: absolute; z-index: 1; top: 0; bottom: 0; width: 2px; margin-left: -1px; border-radius: 1px; background: var(--ink-faint); opacity: 0.7; pointer-events: none; }
  .trk { position: absolute; top: 6px; height: 24px; border-radius: 6px; background: var(--accent); }
  .list { margin: 0; padding: 0 0 10px; list-style: none; }
  .line-of { display: grid; grid-template-columns: minmax(0, 1.6fr) minmax(0, 1fr) minmax(0, 0.7fr) minmax(0, 0.8fr); align-items: center; gap: 4px 16px; width: 100%; min-height: 44px; padding: 6px 10px; margin: 0 -10px; width: calc(100% + 20px); border-radius: 12px; text-align: left; }
  .line-of b { overflow-wrap: anywhere; }

  .were { margin-top: 34px; }
  .covers { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(220px, 46%), 1fr)); gap: 20px 18px; margin-top: 12px; }
  .covers button { content-visibility: auto; contain-intrinsic-height: auto 230px; display: grid; align-content: start; gap: 2px; min-width: 0; padding: 0; text-align: left; transition: transform 160ms var(--ease-out); }
  .covers button:active { transform: scale(0.98); }
  .covers b { margin-top: 8px; line-height: 1.25; overflow-wrap: anywhere; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; }
  .more { margin-top: 18px; }
  @media (hover: hover) and (pointer: fine) { .line-of:hover { background: var(--hover); } .seg button:hover { color: var(--ink); } }

  @media (max-width: 720px) {
    .page-head { --under: 14px; }
    .page-title { flex: 1; }
    .seg { flex-wrap: nowrap; width: auto; border-radius: 999px; overflow-x: auto; }
    .seg button { min-height: 40px; max-width: 200px; }
    .make input, .make .grow { min-height: 44px; font-size: 16px; }
    .make .grow, .make label { flex: 1 1 100%; }
    .make label input { flex: 1; min-width: 0; }
    .face-to-come { height: 326px; }
    .two { margin-top: 20px; }
    .m { padding-left: 3px; }
    .line-of { grid-template-columns: minmax(0, 1fr) auto; }
    .add input, textarea { min-height: 44px; font-size: 16px; }
    .add { padding: 2px 4px 2px 14px; }
    .take { min-height: 44px; }
  }
</style>
