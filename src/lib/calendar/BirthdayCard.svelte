<!-- The card of a birthday: the name and the date of birth. It writes one line of people.md, and leaves all other parts of that line alone. -->
<script module lang="ts">
  import { keeper } from "./kept";
  const card = keeper<{ name: string; born: string; noYear: boolean }>();
</script>

<script lang="ts">
  import { onDestroy } from "svelte";
  import { fmtDate } from "$lib/fmt";
  import { addPerson, editPerson, removeBirthday, type Person } from "$lib/life/life";
  import { dialog } from "$lib/media/dialog";
  import { portal } from "$lib/media/portal";
  import { phone } from "$lib/phone";
  import { parse } from "$lib/plan-logic";
  import { hold } from "$lib/mind/autosave";
  import { onBack } from "$lib/ui/back";
  import { bareDay, isoDay, prettyDay, readDay } from "$lib/ui/date";
  import { dateField } from "$lib/ui/DatePop.svelte";
  import { pop } from "$lib/ui/pop";
  import type { CalendarStore } from "./store.svelte";
  import { under } from "./under";

  let { cal, p, by, day }: { cal: CalendarStore; p: Person | null; by: Element; day?: () => void } = $props();
  const close = () => (cal.birthday = null);

  // A birthday without a year is `12-28` in the file. Here it stands in the year 2000, which has a 29 February.
  // svelte-ignore state_referenced_locally
  const noYearYet = p?.born.length === 5, was = { name: p?.name ?? "", born: noYearYet ? `2000-${p!.born}` : (p?.born ?? ""), noYear: noYearYet };
  // What was typed here before a press beside the card closed it.
  // svelte-ignore state_referenced_locally
  const kept = card(p?.name ?? null), before = kept.get();
  let { name, born, noYear } = $state({ ...was, ...before });
  const changed = $derived(name.trim() !== was.name || born !== was.born || noYear !== was.noYear);
  $effect(() => {
    kept.set(changed ? { name, born, noYear } : undefined);
    if (changed) return hold(async () => { await leave(); return !kept.get(); }); // the window closes
  });
  onDestroy(kept.close);

  let who = $state<HTMLInputElement>(), date = $state<HTMLInputElement>();
  let problem = $state(""), typed = "", busy = false;
  let madeUp = before?.noYear ?? noYearYet; // the year in `born` is not one that anybody gave
  function pick(v: string) {
    if (bareDay(typed) && readDay(typed) === v) noYear = true; // "28 Dec": the year is left out, not this one
    [typed, born, madeUp, problem] = ["", v, noYear, ""];
  }
  function yearOrNot() {
    problem = "";
    if (noYear || !madeUp) return;
    born = "";
    date?.focus();
  }
  $effect(() => { if (date) date.value = born && noYear ? fmtDate(parse(born), { day: "numeric", month: "short" }) : prettyDay(born); });

  const wrong = (text: string, at?: HTMLElement) => { problem = text; at?.focus(); };
  /** One press, one write. What was typed stays when it fails. */
  async function write(f: () => Promise<unknown>, said = "") {
    if (busy) return;
    busy = true;
    try {
      await f();
      kept.set();
      close();
      if (said) cal.say(said);
    } catch (e) { problem = String(e); }
    await cal.readPeople().catch(() => {});
    busy = false;
  }
  function save(e?: SubmitEvent) {
    e?.preventDefault();
    if (!name.trim()) return wrong("Give the name.", who);
    if (!born) return wrong("Give the date of birth.", date);
    if (!noYear && born > isoDay(new Date())) return wrong("That day is still to come. Give the year of birth.", date);
    if (p && !changed) return close();
    const to = noYear ? born.slice(5) : born, said = `${p ? "Saved" : "Added"}: ${name.trim()}'s birthday, ${fmtDate(parse(born), { day: "numeric", month: "long" })}.`;
    return write(() => (p ? editPerson(cal.asNow(p), name, to) : addPerson(name, to)), said);
  }
  $effect(() => onBack(close));
  const outside = (e: PointerEvent) => !(e.target as HTMLElement).closest(".birthcard, .selmenu") && leave();
  /** A press beside it saves. What is only half there waits for the next time it opens, and a line says so. */
  function leave() {
    if (changed && name.trim() && born && (noYear || born <= isoDay(new Date()))) return save();
    if (changed) cal.say(name.trim() ? `${name.trim()}'s birthday is not saved. The date is not right yet.` : "The birthday is not saved. It has no name yet.");
    close();
  }
</script>

<svelte:window onpointerdown={outside} onscrollcapture={(e) => !phone.current && !(e.target as HTMLElement).closest?.(".selmenu") && leave()} />

<!-- svelte-ignore a11y_no_noninteractive_element_to_interactive_role -->
<form class="birthcard float" role="dialog" aria-label={p ? `${p.name}'s birthday` : "New birthday"} use:portal use:dialog use:under={by} transition:pop onsubmit={save}
  onkeydown={(e) => { if (e.key === "Escape") { e.stopPropagation(); kept.set(); close(); } }}>
  <!-- svelte-ignore a11y_autofocus -->
  <label>Name<input class="field" aria-label="Name" bind:this={who} bind:value={name} oninput={() => (problem = "")} maxlength="200" autocomplete="off" autofocus={!p || !phone.current} /></label>
  <label>Date of birth<input class="field" aria-label="Date of birth" data-date bind:this={date} use:dateField={[born, pick]} oninput={(e) => (typed = e.currentTarget.value)} placeholder="Type 14 May 1999" /></label>
  <label class="ny"><input type="checkbox" bind:checked={noYear} onchange={yearOrNot} />Year not known</label>
  {#if problem}<p class="bad" role="alert">{problem}</p>{:else if before && p}<p>Your changes from before, not saved yet.</p>{/if}
  <div class="foot">
    {#if p?.born}<button type="button" class="quiet" onclick={() => write(() => removeBirthday(cal.asNow(p)))}>Delete</button>{/if}
    {#if day}<button type="button" class="quiet" onclick={() => { leave(); day(); }}>Open the day</button>{/if}
    <button class="save">{p ? "Save" : "Add birthday"}</button>
  </div>
</form>

<style>
  .birthcard { position: fixed; z-index: 80; width: 300px; display: grid; gap: 10px; padding: 14px; border-radius: 18px; }
  label { display: grid; gap: 4px; font-size: 12.5px; font-weight: 600; color: var(--ink-soft); }
  .field { width: 100%; font-size: 14.5px; }
  .ny { display: flex; align-items: center; gap: 8px; min-height: 28px; font-weight: 400; }
  p { margin: 0; font-size: 12.5px; color: var(--ink-soft); }
  .bad { color: var(--bad); }
  .foot { display: flex; flex-wrap: wrap; gap: 6px; }
  .foot button { min-height: 32px; padding: 0 12px; border-radius: 999px; font-size: 12.5px; font-weight: 600; transition: transform 160ms var(--ease-out); }
  .foot button:active { transform: scale(0.97); }
  .quiet { color: var(--ink-soft); }
  .save { margin-left: auto; background: var(--accent); color: var(--accent-ink); }
  @media (hover: hover) and (pointer: fine) { .quiet:hover { background: var(--hover); color: var(--ink); } }
  @media (max-width: 720px) {
    .birthcard { left: 10px; right: 10px; bottom: calc(env(safe-area-inset-bottom, 0px) + 10px); width: auto; }
    .field, .ny { min-height: 44px; }
    .foot button { min-height: 44px; font-size: 14px; }
    .save { flex: 1 0 100%; }
  }
</style>
