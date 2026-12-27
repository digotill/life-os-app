<!-- What to do next, and what it is for: the main list and the projects, beside them the goals and the way to the board. One Markdown
     file each: todo.md, projects\, goals\. -->
<script lang="ts">
  import { strip } from "$lib/shell/strips";
  import { onDestroy, tick, untrack } from "svelte";
  import { goto } from "$app/navigation";
  import { page } from "$app/state";
  import Art from "$lib/art/Art.svelte";
  import HeadArt from "$lib/art/HeadArt.svelte";
  import Combo from "$lib/ui/Combo.svelte";
  import { dateField } from "$lib/ui/DatePop.svelte";
  import Select from "$lib/ui/Select.svelte";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import TypedLine from "$lib/ui/TypedLine.svelte";
  import { onBack } from "$lib/ui/back";
  import { phone } from "$lib/phone";
  import { keepFresh } from "$lib/lists.svelte";
  import Unsaved from "$lib/Unsaved.svelte";
  import { afterSwap } from "$lib/motion";
  import { opensAt, opensOnNew } from "$lib/shell/new.svelte";
  import Air from "$lib/projects/Air.svelte";
  import BoardStrip from "$lib/projects/BoardStrip.svelte";
  import DueLine from "$lib/projects/DueLine.svelte";
  import GoalCard from "$lib/projects/GoalCard.svelte";
  import ProjectCard from "$lib/projects/ProjectCard.svelte";
  import ProjectForm from "$lib/projects/ProjectForm.svelte";
  import TaskPop from "$lib/projects/TaskPop.svelte";
  import { desk } from "$lib/projects/desk.svelte";
  import { areaOf, listNames, MAIN, nextUp } from "$lib/projects/logic";
  import { foldNow } from "$lib/ui/glides";
  import { glide, sendOff, tops, type From } from "$lib/projects/motion";
  import { closes } from "$lib/shell/first.svelte";
  import { comesBack } from "$lib/used.svelte";

  desk.arrive();
  comesBack(() => desk.arrive());
  const ready = keepFresh(desk);
  onDestroy(() => desk.leave());

  let whole = $state<HTMLElement>(); // both sides
  let left = $state<HTMLElement>(); // the lists a task can be dragged over
  let air = $state<Air>();
  let field = $state<HTMLInputElement>();
  let making = $state(desk.forms.goal?.title ? "goal" : desk.forms.project?.title ? "project" : ""); // words that were typed before the page went away
  let putAway = $state(false); // the list of what was put away is open
  closes(() => desk.asked || desk.editing || making || putAway, () => { desk.asked = null; desk.editing = making = ""; putAway = false; });

  const lists = $derived(desk.groups.filter((g) => g.is !== "goal")); // the main list is the first
  const aims = $derived(desk.groups.filter((g) => g.is === "goal"));
  const areas = $derived([...new Set(["Home", "Work", "Course", ...desk.groups.map((g) => g.area)].filter(Boolean))].sort());
  const allShut = $derived(lists.slice(1).every((g) => desk.folded.has(g.id)));
  const next = $derived(nextUp(desk.groups, desk.today));
  // Over 100 tasks: only the rows near the screen are built, the first ones at once.
  const early = $derived.by(() => {
    let n = 0;
    const ids = lists.map((g) => { const at = n; if (!desk.folded.has(g.id)) n += desk.rows(g).open.length; return [g.id, at] as const; });
    return new Set(ids.filter(([, at]) => n <= 100 || at < 40).map(([id]) => id));
  });

  // ---- Where an address leads ----

  /** The lists are read and the page change is over: the layout puts a page at its top until then. */
  const here = async () => { await ready; await afterSwap(); };

  opensOnNew(async () => {
    making = page.url.hash === "#goals" ? "goal" : page.url.hash === "#projects" ? "project" : making;
    const at = page.url.hash;
    await here();
    if (making && at) whole?.querySelector(making === "goal" ? "aside .make" : ".make")?.scrollIntoView({ block: "center" }); else field?.focus();
  });
  /** A link to one goal or project: it opens with its done tasks, so the words that Search found are on the page. */
  opensAt("goal", async (file) => { await here(); show(file); });
  opensAt("project", async (file) => {
    await here();
    if (file.includes("/archive/")) return void (putAway = true);
    const id = file.replace(/^.*\//, "").replace(/\.md$/i, "");
    const g = desk.groups.find((x) => x.file === file) ?? desk.group(id);
    if (g) { desk.all.add(g.id); show(g.id); }
  });
  opensAt("tab", async (tab) => { await here(); desk.most.set(MAIN, Infinity); if (tab === "done") desk.all.add(MAIN); show(MAIN); });
  /** One line of a list, such as `projects/Flat.md 12`: from the calendar. */
  opensAt("task", async (at) => {
    await here();
    const [, file, line] = /^(.*) (\d+)$/.exec(at) ?? [];
    for (const g of desk.groups) { const r = desk.rows(g).open.find((r) => g.file === file && r.it.line === +line); if (r) return void show(g.id, r.key); }
  });
  // "/plan#goals", as the old pages of these names lead here.
  $effect(() => {
    const at = page.url.hash;
    if (!at || page.url.search) return;
    untrack(async () => {
      goto(page.url.pathname, { replaceState: true, keepFocus: true, noScroll: true });
      await here();
      document.querySelector(at)?.scrollIntoView();
    });
  });

  // What stands under a change glides to its new place.
  let was: ReturnType<typeof tops> = new Map();
  const watch = () => [desk.groups, desk.editing, desk.all.size, desk.loaded, making, putAway];
  $effect.pre(() => { watch(); was = tops(whole); });
  $effect(() => { watch(); foldNow(); glide(whole, was); });

  const find = (id: string, key = "") => {
    const list = whole?.querySelector<HTMLElement>(`[data-group="${CSS.escape(id)}"]`);
    return (key && list?.querySelector<HTMLElement>(`[data-task="${CSS.escape(key)}"]`)) || list;
  };
  /** Opens a list and brings it, or one of its tasks, into view. */
  async function show(id: string, key = "", behavior: ScrollBehavior = "smooth") {
    const g = desk.group(id);
    if (!g) return;
    if (g.is === "goal") desk.goals.turn(id, true); else desk.fold(id, false);
    if (key) desk.most.set(id, Infinity);
    await tick();
    const at = find(id, key), r = at?.getBoundingClientRect();
    if (key && r && r.top > 200 && r.bottom < innerHeight - 40) {} // it is in view
    else at?.scrollIntoView({ block: key ? "center" : "start", behavior });
    at?.classList.add("flash");
    setTimeout(() => at?.classList.remove("flash"), 1500);
    return at;
  }
  /** The task to do next, with its pop-up open: the clock is one press away. */
  async function whatNow() {
    if (!next) return;
    const { id, key } = next, row = await show(id, key, "instant"), words = row?.querySelector<HTMLElement>(".text");
    if (words && desk.asked?.key !== key) desk.ask(id, key, words);
  }

  // ---- The field ----

  $effect(() => { if (desk.loaded && !desk.group(desk.to)) desk.to = MAIN; }); // its list was put away
  const addTo = (id: string) => { desk.to = id; field?.focus(); };
  async function add(e: SubmitEvent) {
    e.preventDefault();
    if (!desk.draft.text.trim() || !desk.loaded) return;
    const { to } = desk, words = desk.draft.read.name, from: From = { box: field!.getBoundingClientRect(), as: "words" }, d = desk.draft.send();
    desk.from = from;
    desk.add(to, d.text, d.date);
    await tick();
    if (desk.from !== from) return; // its row took it
    desk.from = null;
    sendOff(words, from, find(to));
  }

  /** Alt with an arrow moves the task that has the focus, over the edge of its list too. */
  async function arrow(e: KeyboardEvent) {
    const step = e.key === "ArrowUp" ? -1 : e.key === "ArrowDown" ? 1 : 0;
    const row = e.altKey && step ? (e.target as Element).closest<HTMLElement>("[data-task]") : null;
    if (!row || (e.target as Element).closest("form")) return;
    e.preventDefault();
    const id = row.closest<HTMLElement>("[data-group]")!.dataset.group!, i = lists.findIndex((g) => g.id === id);
    const rows = desk.rows(lists[i]).open, at = rows.findIndex((r) => r.key === row.dataset.task), focus = (e.target as Element).className.split(" ")[0];
    if (at < 0) return; // a done one under its list
    let to = id, place = at + (step < 0 ? -1 : 2);
    if (at + step < 0 || at + step >= rows.length) {
      const next = lists[i + step];
      if (!next) return;
      [to, place] = [next.id, step < 0 ? desk.rows(next).open.length : 0];
      desk.fold(to, false);
      desk.most.set(to, Infinity);
      desk.from = { box: row.getBoundingClientRect(), as: "row" };
    }
    const key = desk.move(id, row.dataset.task!, to, place);
    if (!key) return;
    await tick();
    const now = find(to, key);
    now?.querySelector<HTMLElement>(`.${focus}`)?.focus({ preventScroll: true });
    now?.scrollIntoView({ block: "nearest" });
  }

  /** A form that opens at the foot of the window comes into view. */
  const seen = (el: HTMLElement) => void afterSwap().then(() => el.scrollIntoView({ block: "nearest", behavior: "smooth" }));
  const made = (id: string) => { making = ""; show(id); addTo(id); };
  $effect(() => (phone.current && making ? onBack(() => (making = "")) : undefined)); // Android's Back closes the form first
</script>

{#snippet plus()}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" /></svg>{/snippet}
{#snippet form(is: "project" | "goal")}
  <div class="card make" use:seen data-tell="A new one needs a name; the rest can wait.">
    <ProjectForm {desk} {is} onclose={() => (making = "")} onmade={made} />
  </div>
{/snippet}

<header class="page-head">
  <div>
    <h1 class="page-title rise">Plan</h1>
    <DueLine {desk} onopen={show} />
  </div>
  {#if next}<button class="btn pri rise" style="--d: 70ms" onclick={whatNow}><svg viewBox="0 0 16 16" aria-hidden="true"><path class="full" d="M5 3.4v9.2l7.4-4.6z" /></svg>What now?</button>{/if}
  {#if !desk.loaded || desk.groups.some((g) => g.items.length)}<HeadArt name="empty/todo" />{/if}
</header>

<Combo id="project-areas" options={areas} />

<div class="box">
<div class="plan" bind:this={whole}>
  <div class="left" bind:this={left}>
    <div class="bar" use:strip>
      <form class="add pane" data-tell="Type a task with its day, pick a list, press Enter." data-real="It goes into your real list." onsubmit={add}>
        <TypedLine draft={desk.draft} bind:el={field} placeholder="Add: call the bank Friday" label="New task" />
        <!-- A day in the words stands there already. -->
        {#if !desk.draft.read.marks.some((m) => m.kind === "day")}
          <input class="day" data-date placeholder="Day" use:dateField={[desk.draft.date, (v) => (desk.draft.date = v)]} aria-label="Day of the new task, may stay empty" />
        {/if}
        <Select class="sm" bind:value={desk.to} label="List of the new task" options={listNames(desk.groups)} />
        <button class="go" aria-label="Add" disabled={!desk.draft.text.trim() || !desk.loaded}>{@render plus()}</button>
      </form>
      <Unsaved list={desk} />
    </div>

    {#if !desk.loaded}
      <Skeleton id="plan" cards={3} lines={4} min={2000} />
    {:else}
      <!-- The rows take the press and the keys, this only listens. -->
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div class="pane bare" class:dragging={!!desk.held} onpointerdown={(e) => air?.grab(e)} onkeydown={arrow}>
        <ProjectCard {desk} g={lists[0]} built onadd={addTo} />
        <div id="projects">
          {#each lists.slice(1) as g (g.id)}<ProjectCard {desk} {g} built={early.has(g.id)} onadd={addTo} />{/each}
        </div>
      </div>
      {#if lists.length === 1 && !desk.problem}<div class="empty" data-glide><Art name="empty/projects" width={150} /><p>A project keeps its own tasks together.</p></div>{/if}
      {#if making === "project"}{@render form("project")}{/if}
      <div class="ends" data-glide>
        <button class="btn" onclick={() => (making = making === "project" ? "" : "project")} aria-expanded={making === "project"}>{@render plus()}New project</button>
        {#if lists.length > 2}<button class="more" onclick={() => { const to = !allShut; for (const g of lists.slice(1)) desk.fold(g.id, to); }}>{allShut ? "Open all" : "Fold all"}</button>{/if}
        {#if desk.shown.away.length}<button class="more" aria-expanded={putAway} onclick={() => (putAway = !putAway)}>{desk.shown.away.length} put away</button>{/if}
      </div>
      {#if putAway && desk.shown.away.length}
        <div class="card old" data-tell="Projects you put away; Restore brings one back.">
          {#each desk.shown.away as e (e.file)}
            <div class="gone"><span class="what">{e.title}{#if areaOf(e)}<small>{areaOf(e)}</small>{/if}</span><button class="btn sm" aria-label="Restore {e.title}" onclick={() => desk.restore(e.file)}>Restore</button></div>
          {/each}
        </div>
      {/if}
    {/if}
  </div>

  <aside id="goals" aria-label="Goals">
    <div class="stick">
      <header>
        <h2>What it is for</h2>
        {#if aims.length > 1}<Select class="sm" label="Order of the goals" value={desk.by} options={[{ value: "used", label: "Last used" }, { value: "date", label: "By date" }]} onchange={(v) => desk.sortBy(v)} />{/if}
        <button class="btn sm" onclick={() => (making = making === "goal" ? "" : "goal")} aria-expanded={making === "goal"}>{@render plus()}New goal</button>
      </header>
      {#if making === "goal"}{@render form("goal")}{/if}
      {#if desk.loaded}
        <ul>{#each aims as g (g.id)}<GoalCard {desk} {g} onadd={addTo} />{/each}</ul>
        {#if !aims.length && !desk.problem}<div class="empty"><Art name="empty/goals" width={170} /><p>What do you want to reach? Give it a name, then small steps.</p></div>{/if}
      {/if}
      <BoardStrip />
    </div>
  </aside>
</div>
</div>
<Air bind:this={air} {desk} root={left} />
<TaskPop {desk} />

<style>
  .page-head { --under: 8px; } /* a row of buttons starts there, not a card */
  .page-head .full { fill: currentColor; stroke: none; }
  .box { container-type: inline-size; }
  .plan { display: grid; grid-template-columns: minmax(0, 1.45fr) minmax(0, 1fr); gap: var(--between, 44px); align-items: start; }
  .stick { position: sticky; top: calc(var(--top) + 4px); }
  aside { align-self: stretch; scroll-margin-top: var(--top); }
  #projects { scroll-margin-top: calc(var(--top) + 76px); }
  .bar { position: sticky; top: calc(var(--top) + 4px); z-index: 4; margin-bottom: 12px; }
  .bar :global(.problem) { position: static; margin: 8px 0 0; }
  .add { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 10px; padding: 7px 8px 7px 16px; border-radius: 24px; background: var(--glass-solid); border: 1px solid var(--glass-edge); box-shadow: var(--shadow), var(--glass-shine); }
  .add:focus-within { border-color: var(--gold); }
  .add:has(:global(.typed input:focus-visible)) { outline: 2px solid color-mix(in oklab, var(--accent) 55%, transparent); outline-offset: -2px; } /* inside: the page ends at the edge of the strip */
  .add :global(.typed input:focus-visible) { outline: none; } /* the whole field shows it */
  .day { width: 104px; padding: 4px 8px; border: 0; background: none; color: var(--ink-soft); font-size: 14px; }
  .go { flex: none; width: 36px; height: 36px; display: grid; place-items: center; border-radius: 50%; background: var(--accent); color: var(--accent-ink); transition: transform 120ms var(--ease-out), opacity 150ms var(--ease-out); }
  .go:active { transform: scale(0.94); }
  .go:disabled { opacity: 0.45; }
  .go svg { width: 16px; fill: none; stroke: currentColor; stroke-width: 1.9; stroke-linecap: round; }
  .add :global(.sel) { max-width: 190px; margin-left: auto; }
  aside header { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 8px; min-height: 50px; margin-bottom: 8px; }
  aside header h2 { margin-right: auto; }
  h2 { margin: 0; font-size: 21px; font-weight: 700; letter-spacing: -0.01em; }
  ul { display: grid; gap: 12px; margin: 0; padding: 0; }
  .make { padding: 14px 16px; margin: 14px 0; scroll-margin: calc(var(--top) + 76px) 0 20px; }
  aside .make { margin: 0 0 12px; }
  .ends { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 18px; margin-top: 18px; }
  .more { min-height: 36px; padding: 0; font-size: 14px; color: var(--ink-soft); }
  .dragging, .dragging :global(*) { cursor: grabbing !important; }
  .empty { display: grid; justify-items: center; gap: 6px; padding: 18px 0 8px; text-align: center; }
  .empty p { margin: 0; color: var(--ink-soft); }
  .old { padding: 6px 20px; margin-top: 10px; }
  .gone { display: flex; align-items: center; gap: 12px; min-height: 48px; }
  .what { flex: 1; min-width: 0; display: grid; overflow-wrap: anywhere; }
  .what small { font-size: 12px; color: var(--ink-faint); }
  @media (hover: hover) and (pointer: fine) { .more:hover { color: var(--ink); } }

  /* One column: the goals come after the lists. */
  @container (max-width: 1080px) { .plan { grid-template-columns: minmax(0, 1.25fr) minmax(0, 1fr); gap: 36px; } .add { column-gap: 6px; } .day { padding-inline: 4px; } .day:placeholder-shown { width: 56px; } } /* the head of the goals stays one row */
  @container (max-width: 860px) { .plan { grid-template-columns: minmax(0, 1fr); gap: 34px; } .stick { position: static; } }
  @media (max-width: 720px) {
    .bar { position: static; }
    .add { padding: 8px 8px 8px 12px; border-radius: 20px; }
    .add > :global(.typed) { flex-basis: 100%; }
    .day { flex: 1 1 60px; width: 0; min-width: 0; min-height: 44px; font-size: 16px; }
    .go { width: 44px; height: 44px; }
    .more { min-height: 44px; }
    .old { padding: 4px 14px; }
  }
</style>
