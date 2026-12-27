<!-- The head of a project or a goal: name, area, date, and the colour of a project. For a new one, and to change one in place. What
     only older files have (details, status, budget, spent) shows here for the projects that have it. -->
<script lang="ts">
  import { badDay, dateField } from "$lib/ui/DatePop.svelte";
  import Select from "$lib/ui/Select.svelte";
  import { hold } from "$lib/mind/autosave";
  import { takeFocus } from "$lib/run";
  import { use } from "$lib/used.svelte";
  import { areaOf, colourName, COLOURS, freshColour, num, status, STATUSES, type Group } from "./logic";
  import type { Desk } from "./desk.svelte";

  let { desk, g, is = "project", onclose, onmade }: { desk: Desk; g?: Group; is?: "project" | "goal"; onclose: () => void; onmade?: (id: string) => void } = $props();
  // svelte-ignore state_referenced_locally
  const aim = is === "goal";

  // svelte-ignore state_referenced_locally
  const e = g?.e; // what it was when the form opened
  const has = (k: string) => !!e?.fields[k]?.trim();
  const more = [...(has("details") ? ["details"] : []), ...(has("budget") ? ["budget", "spent"] : [])];
  // svelte-ignore state_referenced_locally
  let own = $state<Record<string, string>>({
    title: e?.title ?? "", area: e ? areaOf(e) : "", due: g?.due ?? "", ...(aim ? {} : { colour: g ? colourName(g.colour) : freshColour(desk.groups) }),
    ...(has("status") ? { status: status(e!) } : {}), ...Object.fromEntries(more.map((k) => [k, e!.fields[k] ?? ""])),
  });
  // svelte-ignore state_referenced_locally
  if (g) use(g.file); // opened to write
  else desk.forms[is] ??= own; // a new one waits with its list while the page is away
  const v = $derived(g ? own : (desk.forms[is] ?? own));
  // svelte-ignore state_referenced_locally
  const was = { ...v }; // what he does not change is not written: the file may have a newer one, and a colour nobody picked goes into no old file
  let busy = $state(false);
  let problem = $state("");
  const LABEL: Record<string, string> = { details: "Details", budget: "Budget £", spent: "Spent £" };

  // Escape only folds a new one away: its words wait for the next press on New.
  const cancel = () => { if (!g) desk.forms[is] = null; onclose(); };
  async function save(ev?: SubmitEvent) {
    ev?.preventDefault();
    if (!v.title.trim() || busy || badDay(form)) return;
    const next = { ...v };
    for (const k of ["budget", "spent"]) if (next[k]?.trim()) {
      const n = num(next[k]);
      if (n === null) return void (problem = "Use a number, like 618");
      next[k] = String(n);
    }
    problem = "";
    busy = true;
    if (g) {
      for (const k in next) if (next[k] === was[k]) delete next[k];
      if (await desk.set(g.id, next)) { over = true; onclose(); }
    } else {
      const id = await desk.make(is, next);
      if (id) { cancel(); onmade?.(id); }
    }
    busy = false;
  }
  // Another row that opens saves this one first. Still open after that means it failed. With no name there is nothing to save.
  let form = $state<HTMLElement>(), over = false;
  $effect(() => { if (g) return hold(async () => { if (v.title.trim()) await save(); else over = true; if (over) onclose(); return over; }); });
  function arrows(ev: KeyboardEvent) {
    const step = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[ev.key];
    if (!step) return;
    ev.preventDefault();
    const n = (COLOURS.findIndex(([, name]) => name === v.colour) + step + COLOURS.length) % COLOURS.length;
    v.colour = COLOURS[n][1];
    (ev.currentTarget as HTMLElement).querySelectorAll<HTMLElement>("button")[n].focus();
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<form class="form" bind:this={form} onsubmit={save} onkeydown={(ev) => { if (ev.key === "Escape" && !ev.defaultPrevented) { ev.stopPropagation(); onclose(); } }}>
  <input class="field title" bind:value={v.title} placeholder={aim ? "Run my first 10k" : "Leo's 7th birthday"} aria-label="Name" use:takeFocus />
  <input class="field area" data-combo="project-areas" autocomplete="off" bind:value={v.area} placeholder={aim ? "Area, like Health" : "Area, like Home"} aria-label="Area" />
  <input class="field" data-date use:dateField={[v.due, (d) => (v.due = d)]} aria-label="Date, may stay empty" />
  {#if "status" in v}<Select bind:value={v.status} label="Status" options={STATUSES} />{/if}
  {#each more as k (k)}
    <label class:wide={k === "details"}>{LABEL[k]} <input class="field" inputmode={k === "details" ? "text" : "decimal"} bind:value={v[k]} /></label>
  {/each}
  {#if !aim}
  <!-- The radios take focus, not the group. -->
  <!-- svelte-ignore a11y_interactive_supports_focus -->
  <div class="colours" role="radiogroup" aria-label="Colour" onkeydown={arrows}>
    {#each COLOURS as [hex, name] (name)}
      <button type="button" role="radio" aria-checked={v.colour === name} tabindex={v.colour === name ? 0 : -1} aria-label={name} style:--pc={hex} onclick={() => (v.colour = name)}><i></i></button>
    {/each}
  </div>
  {/if}
  <span class="go">
    {#if g}<button type="button" class="btn away" onclick={() => { onclose(); desk.putAway(g.id); }}>Put away</button>{/if}
    <button type="button" class="btn" onclick={cancel}>Cancel</button>
    <button class="btn pri" disabled={busy || !v.title.trim()}>{g ? "Save" : aim ? "Make goal" : "Make project"}</button>
  </span>
  {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
</form>

<style>
  .form { display: flex; flex-wrap: wrap; gap: 10px; align-items: center; }
  .title { flex: 1 1 260px; min-width: 0; }
  .area { flex: 0 1 180px; min-width: 0; }
  label { display: flex; align-items: center; gap: 8px; font-size: 12.5px; color: var(--ink-soft); }
  label input { width: 110px; }
  .wide { flex: 1 1 300px; }
  .wide input { flex: 1; min-width: 0; }
  .colours { display: flex; flex-wrap: wrap; gap: 2px; }
  .colours button { width: 32px; height: 32px; display: grid; place-items: center; border-radius: 50%; }
  .colours i { width: 20px; height: 20px; border-radius: 50%; background: var(--pc); box-shadow: 0 0 0 2px transparent; transition: transform 150ms var(--ease-out); }
  .colours button:active i { transform: scale(0.9); }
  .colours [aria-checked="true"] i { box-shadow: 0 0 0 2px var(--card), 0 0 0 4px var(--ink); }
  .go { display: flex; gap: 8px; margin-left: auto; }
  .problem { flex: 1 1 100%; margin: 0; color: var(--accent); font-size: 12px; }

  @media (max-width: 720px) {
    .title, .area, .wide, .colours, .go { flex: 1 1 100%; }
    .form > input[data-date] { flex: 1 1 100%; min-width: 0; width: 0; }
    label { flex: 1 1 40%; }
    label input { flex: 1; min-width: 0; width: 0; }
    .colours { gap: 0; }
    .colours button { flex: 0 0 20%; height: 44px; }
    .go .btn { flex: 1; }
  }
</style>
