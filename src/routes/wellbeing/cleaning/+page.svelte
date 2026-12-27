<!-- Cleaning: repeating jobs in cleaning.md. Tick one and its last date moves to today. What there is to do now stands first, then each
     room with a bar from fresh to dusty. The page never says that something is late. -->
<script lang="ts">
  import Cards from "$lib/ui/Cards.svelte";
  import EditCards from "$lib/ui/EditCards.svelte";
  import { phone } from "$lib/phone";
  import { onBack } from "$lib/ui/back";
  import Combo from "$lib/ui/Combo.svelte";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import { remember } from "$lib/remember";
  import Select from "$lib/ui/Select.svelte";
  import { attempt, takeFocus } from "$lib/run";
  import { Sure } from "$lib/sure.svelte";
  import { flip } from "svelte/animate";
  import { SvelteMap, SvelteSet } from "svelte/reactivity";
  import { fade } from "svelte/transition";
  import Art from "$lib/art/Art.svelte";
  import HeadArt from "$lib/art/HeadArt.svelte";
  import MiniBars from "$lib/viz/MiniBars.svelte";
  import Fold from "$lib/wellbeing/Fold.svelte";
  import Tick from "$lib/wellbeing/Tick.svelte";
  import { everyText } from "$lib/wellbeing/today-logic";
  import { cleaning, addJob, editJob, doneJob, removeJob, type Job } from "$lib/home/home";
  import { isDue, nextDue, nextSays, nextText, doneThisWeek, byDue, dust, dustWord } from "$lib/home/home-logic";
  import { when, plus, parse } from "$lib/plan-logic";
  import { dayNow } from "$lib/home/day.svelte";
  import { closes } from "$lib/shell/first.svelte";

  const kept = remember("cleaning", () => ({ jobs, rooms: [...opened] }));
  let jobs: Job[] = $state(kept.jobs ?? []);
  let problem = $state("");
  let making = $state(false);
  let form = $state({ room: "", name: "", n: 1, unit: "weeks" });
  let often = $state<{ line: number; room: string; n: number; unit: string } | null>(null); // the job whose "every" line is open
  let loaded = $state(!!kept.jobs); // no empty line flashes before the first read
  const day = dayNow(() => stays.clear()), today = $derived(day.now); // the window can stay open past midnight
  const opened: SvelteSet<string> = new SvelteSet(kept.rooms ?? []); // the rooms whose jobs show
  const seen: SvelteSet<string> = new SvelteSet(kept.rooms ?? []); // once open, a room keeps its fields: a name that could not be saved is still in there
  const show = (room: string) => { opened.add(room); seen.add(room); };
  let later = $state(false);

  async function load() {
    try { jobs = await cleaning(); problem = ""; loaded = true; } catch (e) { problem = String(e); } // after a failed read the page does not say that there is nothing
  }
  load();
  $effect(() => {
    window.addEventListener("focus", load);
    return () => window.removeEventListener("focus", load);
  });

  // A job that was ticked stays in its place, ticked, until the page is left: nothing slides under the mouse. Holds the date it had before.
  const stays = new SvelteMap<string, string | null>();
  const id = (j: Job) => `${j.room}|${j.name}`;
  const was = (j: Job) => (stays.has(id(j)) ? { ...j, last: stays.get(id(j))! } : j);
  const listed = $derived(jobs.filter((j) => isDue(was(j), today)).sort((a, b) => byDue(was(a), was(b))));
  const notYet = $derived(jobs.filter((j) => !isDue(was(j), today)).sort((a, b) => byDue(was(a), was(b))));
  const coming = $derived(jobs.filter((j) => !isDue(j, today)).sort(byDue)[0]);
  const left = $derived(jobs.filter((j) => isDue(j, today)).length);
  const didWeek = $derived(doneThisWeek(jobs, today));
  const rooms = $derived([...new Set(jobs.map((j) => j.room))].map((room) => { const own = jobs.filter((j) => j.room === room); return { room, jobs: own, dust: dust(own, today) }; }));
  let laterN = $state(60); // jobs in "Not yet"; Load more adds 60

  // The next two weeks: jobs due now or overdue in the first bar, then each job on the day it next comes round.
  const ahead = $derived.by(() => {
    const days = Array.from({ length: 14 }, (_, i) => plus(today, i));
    const names: string[][] = days.map(() => []);
    for (const j of jobs) {
      const n = nextDue(j);
      const at = n === null || n <= today ? 0 : days.indexOf(n);
      if (at >= 0) names[at].push(j.name);
    }
    const short = (d: string) => parse(d).toLocaleDateString("en-GB", { weekday: "short", day: "numeric", month: "short" });
    const some = (n: string[]) => (n.length > 4 ? `${n.slice(0, 4).join(", ")} and ${n.length - 4} more` : n.join(", ") || "nothing");
    return {
      v: names.map((n) => n.length),
      labels: days.map((d, i) => (i === 0 && !phone.current ? "Now" : String(parse(d).getDate()))),
      lines: names.map((n, i) => ({ day: i === 0 ? "Now" : short(days[i]), jobs: some(n) })),
    };
  });
  let picked = $state(-1); // the day under the pointer; until then the next day with a job, as Due now is beside it
  const shown = $derived(picked >= 0 ? picked : Math.max(0, ahead.v.findIndex((n, i) => i > 0 && n)));
  const sure = new Sure();
  const run = (f: () => Promise<unknown>) => attempt(f, load, (m) => (problem = m));
  // One write at a time: a click on Done also saves a name that was being typed, and must not act on the old line.
  let queue: Promise<unknown> = Promise.resolve();
  /** True when it is in the file. `same`: the job is still on its line afterwards. */
  function write(j: Job, f: () => Promise<unknown>, same = true): Promise<boolean> {
    const mine = queue.then(async () => {
      const ok = await run(f);
      if (ok && same) Object.assign(j, jobs.find((x) => x.line === j.line)); // what still waits for j acts on the new line
      return ok;
    });
    queue = mine;
    return mine;
  }
  function tick(j: Job) {
    if (isDue(j, today) || !stays.has(id(j))) stays.set(id(j), j.last);
    j.last = today; // shows at once; the reload brings the file's truth
    write(j, () => doneJob(j, today));
  }
  async function rename(el: HTMLTextAreaElement, j: Job) {
    const name = el.value.replace(/\s+/g, " ").trim();
    if (name && name !== j.name && !(await write(j, () => editJob(j, j.room, name, j.every, j.unit)))) return show(j.room); // not saved: what was typed stays, beside the reason
    el.value = jobs.find((x) => x.line === j.line)?.name ?? j.name; // what the file holds
  }
  function nameKey(e: KeyboardEvent & { currentTarget: HTMLTextAreaElement }, j: Job) {
    if (e.key !== "Enter" && e.key !== "Escape") return;
    e.preventDefault();
    if (e.key === "Escape") e.currentTarget.value = j.name;
    e.currentTarget.blur();
  }
  const NUMBER = "Write a number from 1 to 365.";
  const fits = (n: number | null) => !!n && n >= 1 && n <= 365;
  let odd = $state(""); // the form that was sent with a number that does not fit: "new" or "often"
  /** True when the number fits. Else the reason stands beside the field, and the cursor in it. */
  function check(form: string, n: number, e: SubmitEvent) {
    odd = fits(n) ? "" : form;
    if (odd) (e.currentTarget as HTMLFormElement).querySelector<HTMLInputElement>("input[type=number]")?.select();
    return !odd;
  }
  function saveOften(e: SubmitEvent, j: Job) {
    e.preventDefault();
    const o = often;
    if (!o || !check("often", o.n, e)) return;
    often = null;
    write(j, () => editJob(j, o.room, j.name, Math.floor(o.n), o.unit), o.room.trim().toLowerCase() === j.room.toLowerCase() || !o.room.trim()).then((ok) => { if (!ok) often ??= o; });
  }
  async function make(e: SubmitEvent) {
    e.preventDefault();
    if (!form.name.trim() || !check("new", form.n, e)) return;
    const name = form.name;
    form.name = ""; // empty at once, so a second Enter cannot add it twice
    const room = form.room.trim() || "Whole house";
    if (await run(() => addJob(form.room, name, Math.floor(form.n), form.unit))) { show(jobs.find((j) => j.room.toLowerCase() === room.toLowerCase())?.room ?? room); making = false; form = { room: "", name: "", n: 1, unit: "weeks" }; }
    else form.name = name;
  }
  const closeForm = () => { making = false; often = null; odd = ""; }; // what was typed is still there when it opens again
  closes(() => making || often, closeForm);
  // Android's Back closes the form or the "every" line before it leaves the page.
  $effect(() => (phone.current && making ? onBack(() => (making = false)) : undefined));
  $effect(() => (phone.current && often ? onBack(() => (often = null)) : undefined));
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && (closeForm(), (problem = ""))} />

<header class="page-head">
  <div>
    <h1 class="page-title rise" style="--d: 40ms">{left ? `${left} ${left === 1 ? "job" : "jobs"} to do` : "Cleaning"}</h1>
  </div>
  <div class="acts rise" style="--d: 70ms">
  {#if jobs.length}<EditCards page="cleaning" />{/if}
  <button class="btn pri" onclick={() => { const was = making; closeForm(); making = !was; }} aria-expanded={making}>
    <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" /></svg>New job
  </button>
  </div>
  {#if !loaded || jobs.length}<HeadArt name="empty/cleaning" />{/if}
</header>

{#if making}
  <form class="card make" data-tell="A job, its room, and how often it comes back." novalidate onsubmit={make}>
    <input class="field grow" bind:value={form.name} placeholder="Wipe benches" aria-label="Job" use:takeFocus />
    <input class="field" bind:value={form.room} data-combo="rooms" autocomplete="off" placeholder="Room, like Kitchen" aria-label="Room" />
    <label class="every">Every <input class="field" type="number" min="1" max="365" bind:value={form.n} aria-label="Number" />
      <Select bind:value={form.unit} label="Days or weeks" options={["days", "weeks"]} />
    </label>
    <button class="btn pri" disabled={!form.name.trim()}>Add job</button>
    {#if odd === "new" && !fits(form.n)}<p class="odd" role="alert">{NUMBER}</p>{/if}
  </form>
{/if}
<Combo id="rooms" options={rooms.map((r) => r.room)} />

{#if problem}<p class="problem" role="alert">{problem}</p>{/if}

{#if !loaded}
  <Skeleton id="cleaning" cards={2} lines={5} h={420} min={380} />
{:else if !jobs.length}
  <div class="card none" data-tell="Your house jobs will stand here, sorted by room.">
    <Art name="empty/cleaning" width={170} />
    <div><p>Write down a job once, such as "Change sheets". It comes back by itself when it is time.</p>{#if !making}<button class="btn pri" onclick={() => (making = true)}>Add the first job</button>{/if}</div>
  </div>
{:else}
  {#snippet card(id: string)}
  {#if id === "now"}
    <section class="card due rise" data-tell={listed.length ? "Tick a job, and it comes back when it is time again." : "Jobs stand here when it is time for them."} style="--d: 80ms">
      <div class="head"><h2>Now</h2>{#if didWeek}<span class="soft num">{didWeek} done this week</span>{/if}</div>
      {#each listed as j (j.line)}
        <div class="todo" animate:flip={{ duration: 240 }} out:fade={{ duration: 150 }}>
          <Tick done={!isDue(j, today)} label={j.name} ontoggle={() => isDue(j, today) && tick(j)} /><span class="soft">{j.room}, {everyText(j)}</span>
        </div>
      {:else}
        <p class="rest">Nothing to do now.</p>{#if coming}<p class="soft">{nextSays(coming.name, when(nextDue(coming)!, today))}.</p>{/if}
      {/each}
    </section>
  {:else}
    <div class="rooms pane bare rise" style="--d: 110ms">
      {#each rooms as r (r.room)}
        {@const on = opened.has(r.room)}
        <section class="room" data-tell="How a room is; press it to see and change its jobs." style:--jobs={r.jobs.length}>
          <button class="rname" aria-expanded={on} onclick={() => opened.delete(r.room) || show(r.room)}>
            <h2>{r.room}</h2>
            <span class="bar" style:--dust={Math.round(r.dust * 100) / 100} aria-hidden="true"><i></i></span>
            <span class="soft word">{dustWord(r.dust)}</span>
            <svg class="chev" viewBox="0 0 16 16" aria-hidden="true"><path d="M4 6l4 4 4-4" /></svg>
          </button>
          {#if seen.has(r.room)}
            <div class="jobs" hidden={!on}>
              {#each r.jobs as j (j.line)}
                <div class="job">
                  <div class="what">
                    <textarea class="name" rows="1" value={j.name} aria-label="Name of {j.name}" onkeydown={(e) => nameKey(e, j)} onblur={(e) => rename(e.currentTarget, j)}></textarea>
                    {#if often?.line === j.line}
                      <form class="often" novalidate onsubmit={(e) => saveOften(e, j)}>
                        <label>Every <input class="field" type="number" min="1" max="365" bind:value={often.n} aria-label="Number" use:takeFocus /></label>
                        <Select bind:value={often.unit} label="Days or weeks" options={["days", "weeks"]} />
                        <input class="field in" bind:value={often.room} data-combo="rooms" autocomplete="off" aria-label="Room" />
                        <button class="btn sm pri" >Save</button>
                        <button type="button" class="btn sm" onclick={() => (often = null)}>Cancel</button>
                        {#if odd === "often" && !fits(often.n)}<p class="odd" role="alert">{NUMBER}</p>{/if}
                      </form>
                    {:else}
                      <button class="when" onclick={() => (often = { line: j.line, room: j.room, n: j.every, unit: j.unit })}>{everyText(j)}, {isDue(j, today) ? "now" : nextText(j, today)}</button>
                    {/if}
                  </div>
                  <button class="btn sm" class:pri={isDue(j, today)} onclick={() => tick(j)} aria-label="Done: {j.name}">Done</button>
                  <button class="x" class:ask={sure.key === j.raw + j.line} aria-label={sure.key === j.raw + j.line ? `Confirm: delete ${j.name}` : `Delete ${j.name}`} onclick={() => sure.hit(j.raw + j.line, () => write(j, () => removeJob(j), false))} onblur={() => sure.key === j.raw + j.line && (sure.key = "")}>
                    {#if sure.key === j.raw + j.line}Delete?{:else}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 5l6 6M11 5l-6 6" /></svg>{/if}
                  </button>
                </div>
              {/each}
            </div>
          {/if}
        </section>
      {/each}
    </div>
  {/if}
  {/snippet}
  <div class="two"><Cards group="cleaning" cards={[{ id: "now", label: "Now" }, { id: "rooms", label: "Your rooms" }]} {card} /></div>

  {#if notYet.length}
    <Fold name="Not yet" hint={coming ? nextSays(coming.name, when(nextDue(coming)!, today)) : ""} bind:open={later}>
      {#if later}
        <section class="ahead" data-tell="When the next jobs come, for two weeks.">
          <MiniBars values={ahead.v} labels={ahead.labels} tips={ahead.lines.map((l) => `${l.day}: ${l.jobs}`)} mark={shown} onpick={(i) => (picked = i)} height={90} wide={36} label="Jobs of the next 14 days" />
          <p class="dayline"><strong>{ahead.lines[shown].day}</strong> · {ahead.lines[shown].jobs}</p>
        </section>
        {#each notYet.slice(0, laterN) as j (j.line)}
          {@const did = stays.has(id(j)) && j.last === today}
          <div class="next" class:did><b>{j.name}</b><span class="soft">{j.room}</span><span class="day num">{when(nextDue(j)!, today)}</span><button class="btn sm" disabled={did} aria-label="Done already: {j.name}" onclick={() => tick(j)}>Done</button></div>
        {/each}
        {#if notYet.length > laterN}<button class="btn more" onclick={() => (laterN += 60)}>Load more</button>{/if}
      {/if}
    </Fold>
  {/if}
{/if}

<style>
  .page-head .btn svg { margin-left: -2px; }
  .make { display: flex; flex-wrap: wrap; gap: 10px; padding: 12px 12px 12px 18px; margin-bottom: 14px; align-items: center; transform-origin: top right; }
  .make .grow { flex: 2 1 220px; }
  .make [data-combo] { flex: 1 1 150px; width: auto; min-width: 0; } /* the job is the longer text */
  .every { display: flex; align-items: center; gap: 8px; color: var(--ink-soft); }
  .every input { width: 64px; font-variant-numeric: tabular-nums; }
  h2 { margin: 0; font-size: 20px; font-weight: 700; letter-spacing: -0.01em; }
  .soft { font-size: 14.5px; color: var(--ink-soft); }
  .two { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: var(--between, 36px); align-items: start; margin-bottom: 18px; }
  .due { padding: 20px 24px; }
  .head { display: flex; align-items: baseline; justify-content: space-between; gap: 12px; margin-bottom: 6px; }
  .todo { display: flex; align-items: center; gap: 12px; min-height: 48px; font-size: 17px; font-weight: 600; }
  .todo :global(.row) { flex: 1; min-width: 0; width: auto; }
  .todo .soft { max-width: 45%; font-weight: 400; text-align: right; text-wrap: balance; overflow-wrap: anywhere; }
  .rest { margin: 4px 0 2px; font-size: 18px; font-weight: 700; }
  p.soft { margin: 0; }
  .none { display: flex; align-items: center; gap: 28px; padding: 22px 28px; }
  .none > :global(.art) { flex: none; margin: 0; }
  .none p { margin: 0 0 12px; font-size: 17px; font-weight: 600; }

  .room { border-bottom: 1px solid var(--card-line); content-visibility: auto; contain-intrinsic-height: auto 62px; } /* a room off screen costs nothing */
  .room:last-child { border: 0; }
  .rname { display: grid; grid-template-columns: minmax(0, 1.1fr) minmax(60px, 1fr) 104px 16px; align-items: center; gap: 14px; width: 100%; min-height: 62px; padding: 8px 0; text-align: left; }
  .rname h2 { font-size: 18px; overflow-wrap: anywhere; }
  .word { text-align: right; white-space: nowrap; }
  .bar { height: 10px; border-radius: 999px; overflow: hidden; background: color-mix(in oklab, var(--ink) 8%, transparent); }
  .bar i { display: block; height: 100%; border-radius: inherit; background: color-mix(in oklab, var(--gold) calc(var(--dust) * 100%), var(--ring-3)); transform: translateX(calc((max(0.06, 1 - var(--dust)) - 1) * 100%)); transition: transform 520ms var(--ease-out); }
  .chev { width: 16px; height: 16px; fill: none; stroke: var(--ink-faint); stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; transition: transform 200ms var(--ease-out); }
  [aria-expanded="true"] .chev { transform: rotate(180deg); }
  .jobs { padding: 0 0 10px; }

  .ahead { max-width: 620px; margin-bottom: 12px; }
  .ahead :global(.bars) { margin: 10px 0 26px; }
  .dayline { margin: 0; min-height: 2.8em; font-size: 14px; line-height: 1.4; color: var(--ink-soft); overflow-wrap: anywhere; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; }
  .dayline strong { color: var(--ink); }
  .next { display: grid; grid-template-columns: minmax(0, 2fr) minmax(0, 1fr) 170px auto; align-items: center; gap: 12px; min-height: 48px; border-top: 1px solid var(--card-line); overflow-wrap: anywhere; transition: opacity 160ms var(--ease-out); }
  .next b { font-weight: 600; }
  .day { font-size: 14.5px; text-align: right; }
  .did { opacity: 0.6; }
  .did b { text-decoration: line-through; }
  .more { margin-top: 12px; }
  @media (max-width: 920px) { .two { grid-template-columns: minmax(0, 1fr); gap: 20px; } }
  .job { display: flex; align-items: center; gap: 8px; min-height: 52px; padding: 6px 0; }
  .job + .job { border-top: 1px solid var(--card-line); }
  .what { flex: 1; min-width: 0; display: grid; justify-items: start; gap: 2px; margin-left: -8px; }
  .name { width: 100%; border: 0; background: none; padding: 1px 8px; line-height: 1.35; overflow: hidden; overflow-wrap: anywhere; cursor: text; }
  .when { max-width: 100%; padding: 1px 8px; border-radius: 8px; font-size: 12px; line-height: 1.4; text-align: left; color: var(--ink-faint); font-variant-numeric: tabular-nums; }
  @media (hover: hover) and (pointer: fine) { .name:hover, .when:hover { background: var(--hover); } .rname:hover h2 { color: var(--accent); } }
  .often { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; padding: 2px 8px; font-size: 12.5px; color: var(--ink-soft); }
  .often label { display: flex; align-items: center; gap: 6px; }
  .often input { padding: 3px 8px; min-height: 28px; }
  .often input[type="number"] { width: 58px; }
  .often .in { width: 130px; }
  .x { flex: none; width: 26px; height: 26px; border-radius: 50%; display: grid; place-items: center; color: var(--ink-faint); }
  .x svg { width: 12px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  .x.ask { width: auto; padding: 0 8px; border-radius: 13px; font-size: 12px; font-weight: 600; color: var(--accent); }
  @media (hover: hover) and (pointer: fine) { .x:hover { background: var(--hover); } }
  .odd { flex: 1 1 100%; margin: 0; font-size: 14px; color: var(--accent); }
  .problem { margin: 0 0 12px; color: var(--accent); font-size: 14px; }

  @media (max-width: 720px) {
    .make input, .make .grow, .make [data-combo] { flex: 1 1 100%; min-height: 44px; font-size: 16px; }
    .every input { flex: none; width: 76px; }
    .due { padding: 14px 16px; }
    .todo { flex-wrap: wrap; gap: 0 12px; padding: 4px 0; font-size: 16px; }
    .todo :global(.row) { flex: 1 1 100%; }
    .todo .soft { max-width: 100%; margin: -8px 0 6px 36px; font-size: 13.5px; text-align: left; }
    .none { gap: 14px; padding: 14px 16px; }
    .none > :global(.art) { width: 104px !important; }
    .none p { font-size: 15px; }
    .rname { grid-template-columns: minmax(0, 1fr) auto 16px; gap: 6px 10px; padding: 12px 2px; }
    .rname .bar { grid-area: 2 / 1 / 3 / 4; }
    .next { grid-template-columns: minmax(0, 1fr) auto auto; gap: 0 12px; padding: 6px 0; }
    .next .soft { grid-area: 2 / 1; font-size: 13.5px; }
    .next .day { grid-area: 1 / 2 / 3; }
    .next .btn { grid-area: 1 / 3 / 3; min-height: 44px; }
    .job .btn { min-height: 44px; padding: 0 14px; }
    .when { min-height: 44px; margin-top: -14px; } /* the two are one text; the lower one is on top where they meet */
    .name { min-height: 44px; padding-block: 11px; }
  }
  @container half (max-width: 900px) { .rname { grid-template-columns: minmax(0, 1.7fr) minmax(36px, 0.7fr) auto 16px; gap: 10px; } }
</style>
