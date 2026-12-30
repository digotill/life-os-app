<!-- A course of your own: its name, its section and the order of its lessons. For a new one, and to change one. -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { flip } from "svelte/animate";
  import Sheet from "$lib/mind/Sheet.svelte";
  import Combo from "$lib/ui/Combo.svelte";
  import Problem from "$lib/ui/Problem.svelte";
  import { hold } from "$lib/mind/autosave";
  import { saving } from "$lib/run";
  import { moveLesson, newCourse, setCourse } from "./learning";
  import { sectionName, type Course } from "./learning-logic";

  let { c, draft, sections, onclose, onmade, onchange, ondelete }: {
    c?: Course; /** a new one that was begun: it waits in the page */ draft: { name: string; section: string }; sections: string[];
    onclose: () => unknown; onmade: (id: string) => unknown; onchange: () => Promise<unknown>; ondelete: () => unknown;
  } = $props();
  const start = untrack(() => (c ? { name: c.name, section: sectionName(c.section) } : draft));
  let v = $state(untrack(() => (c ? { ...start } : draft)));
  let was = $state({ ...start });
  let list = $derived(c?.lessons ?? []);
  let problem = $state(""), missing = $state(false), busy = $state(false);
  let box = $state<HTMLElement>();
  const line = (s: string) => s.trim().replace(/\s+/g, " ");

  // One change after another: the next one meets the file as the last one left it.
  let chain: Promise<unknown> = Promise.resolve();
  const next = (write: () => Promise<unknown>) => (chain = chain.then(() => saving(write())).then(() => { problem = ""; return true; }, (e) => { problem = String(e); return false; })) as Promise<boolean>;

  /** Only what changed is written. A name that was emptied is the old one again. */
  function save(): Promise<boolean> {
    if (!c) return Promise.resolve(true);
    return next(async () => {
      const name = line(v.name) || was.name, section = line(v.section);
      if (name === was.name && section === was.section) return;
      await setCourse(c.id, name === was.name ? null : name, section === was.section ? null : section);
      was = { name, section };
      await onchange();
    });
  }
  $effect(() => (c ? hold(save) : undefined));
  async function shut() { if (await save()) onclose(); }

  async function make(e: SubmitEvent) {
    e.preventDefault();
    if (c) { save(); return; }
    missing = !line(v.name);
    if (missing) { box?.closest("[role=dialog]")?.querySelector<HTMLElement>("input.name")?.focus(); return; }
    if (busy) return;
    busy = true;
    if (await next(async () => onmade(await newCourse(v.name, v.section)))) v.name = v.section = "";
    busy = false;
  }

  async function move(key: string, by: -1 | 1, on: HTMLElement) {
    const at = list.findIndex((l) => l.key === key), to = at + by;
    if (to < 0 || to >= list.length) return;
    list = list.toSpliced(at, 1).toSpliced(to, 0, list[at]); // it stands there at once
    tick().then(() => { const b = on as HTMLButtonElement; (b.disabled ? b.parentElement!.querySelector<HTMLElement>("button:not(:disabled)") : b)?.focus(); });
    await next(() => moveLesson(key, by));
    const m = problem;
    await onchange(); // the page shows the new order, or the sheet the old one again when it was not saved
    problem = m;
  }
</script>

<Sheet label={c ? v.name : "New course"} onclose={shut}>
  {#snippet head()}
    <input class="name" form="course" data-saves={c ? "" : undefined} bind:value={v.name} oninput={() => (missing = false)} onblur={save} placeholder={c ? was.name : "Name, like Algebra"} aria-label="Name" aria-invalid={missing} aria-describedby="course-says" autocomplete="off" data-prose data-first={c ? undefined : ""} />
  {/snippet}
  <Problem text={problem} />
  <form id="course" class="form" data-saves={c ? "" : undefined} bind:this={box} onsubmit={make}>
    <p id="course-says" class="says" role="status">{missing ? "Give the course a name." : ""}</p>
    <label>Section <input class="field" data-combo="course-sections" bind:value={v.section} onblur={save} placeholder="School, Music, Work" aria-label="Section" autocomplete="off" /></label>
    {#if list.length}
      <h3>Order of the lessons</h3>
      <ul>
        {#each list as l, i (l.key)}
          <li animate:flip={{ duration: 200 }}>
            <span>{l.title || "No name"}</span>
            <button type="button" class="round" disabled={!i} aria-label="Move up {l.title || "No name"}" onclick={(e) => move(l.key, -1, e.currentTarget)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 10l4-4 4 4" /></svg></button>
            <button type="button" class="round" disabled={i === list.length - 1} aria-label="Move down {l.title || "No name"}" onclick={(e) => move(l.key, 1, e.currentTarget)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 6l4 4 4-4" /></svg></button>
          </li>
        {/each}
      </ul>
    {/if}
  </form>
  <Combo id="course-sections" options={sections} />
  {#snippet foot()}
    {#if c}
      <span class="left">It saves by itself.</span>
      <button class="btn" onclick={async () => { await chain; ondelete(); }}>Delete course</button>
    {:else}
      <button class="btn pri" form="course" disabled={busy}>Add course</button>
    {/if}
  {/snippet}
</Sheet>

<style>
  .form { padding-right: 26px; }
  .says { min-height: 20px; margin: 0; font-size: 14px; color: var(--bad); }
  label { display: grid; gap: 4px; font-size: 14px; color: var(--ink-soft); }
  label input { width: 100%; }
  h3 { margin: 24px 0 4px; font-size: 16px; font-weight: 700; }
  ul { margin: 0; padding: 0; list-style: none; }
  li { display: flex; align-items: center; min-height: 44px; border-bottom: 1px solid var(--card-line); }
  li:last-child { border-bottom: 0; }
  li span { flex: 1; min-width: 0; overflow-wrap: anywhere; }
  li button:disabled { opacity: 0.3; }
  @media (max-width: 720px) { .form { padding-right: 16px; } .field { min-height: 44px; } }
</style>
