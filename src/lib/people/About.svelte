<!-- What he knows about a person: tag, birthday, gift ideas and a note. The birthday is a line of people.md, so the calendar, the bell and
     Overview have it at once. -->
<script module lang="ts">
  /** A gift idea that is typed and not added yet, by name: it is there again when he comes back to this person. */
  const half = new Map<string, string>();
</script>

<script lang="ts">
  import { fmtDate } from "$lib/fmt";
  import { editPerson, type Gift, type Person } from "$lib/life/life";
  import { nextBirthday } from "$lib/life/life-logic";
  import { Keeper } from "$lib/mind/keep.svelte";
  import { personText } from "$lib/mind/kinds";
  import SaveLine from "$lib/mind/SaveLine.svelte";
  import { hold } from "$lib/mind/autosave";
  import { parse, ymd } from "$lib/plan-logic";
  import { attempt } from "$lib/run";
  import { bareDay, isoDay, prettyDay } from "$lib/ui/date";
  import { dateField } from "$lib/ui/DatePop.svelte";
  import Combo from "$lib/ui/Combo.svelte";
  import { offerBack } from "$lib/undo.svelte";
  import { addGift, removeGift, setGift, setTag } from "./api";
  import { soonSays } from "./people-logic";

  let { p, tags, reload, onproblem }: { p: Person; tags: string[]; reload: () => Promise<unknown>; onproblem: (text: string) => void } = $props();
  const run = (f: () => Promise<unknown>) => { onproblem(""); return attempt(f, reload, onproblem); };
  /** One after another: the second needs the line as the first one left it. */
  let line: Promise<unknown> = Promise.resolve();
  const inTurn = (f: (now: Person) => Promise<unknown>) => { const go = line.then(() => run(() => f(p))); line = go; return go; };

  // ---- The tag ----
  let tag = $state(""), tagging = $state(false);
  const tagNow = $derived(tagging ? tag : p.relation);
  async function saveTag() {
    if (!tagging) return;
    if (tag.trim() === p.relation) return void (tagging = false);
    if (await inTurn((now) => setTag(now.line, now.raw, tag))) tagging = false; // else his word stays
  }

  // ---- The birthday. One without a year is `12-28` in the file, and stands in the year 2000 here, which has a 29 February ----
  let noYear = $state(false), typed = "";
  $effect(() => { if (p.born) noYear = p.born.length === 5; });
  const born = $derived(p.born.length === 5 ? `2000-${p.born}` : p.born);
  const dayMonth = (v: string) => (v ? fmtDate(parse(v), { day: "numeric", month: "short" }) : "");
  const next = $derived(p.born ? nextBirthday(p.born, ymd(new Date())) : null);
  const nextSays = $derived(!next ? "" : `${next.days > 60 ? `Next on ${fmtDate(parse(next.date), { weekday: "short", day: "numeric", month: "short" })}` : soonSays(next.days)}${next.turning ? `, turning ${next.turning}` : ""}.`);
  function pickDay(v: string) {
    if (v && typed) noYear = bareDay(typed); // "28 Dec": the year is left out, not this one. "28 Dec 1965" says it
    typed = "";
    if (v && !noYear && v > isoDay(new Date())) return void onproblem("That day is still to come. Give the year of birth.");
    const to = v && noYear ? v.slice(5) : v;
    if (to !== p.born) inTurn((now) => editPerson(now, now.name, to));
  }
  function yearOrNot() {
    if (!p.born) return;
    if (noYear && p.born.length === 10) inTurn((now) => editPerson(now, now.name, now.born.slice(5)));
    else if (!noYear && p.born.length === 5) onproblem("Type the birthday with its year.");
  }

  // ---- Gifts ----
  // svelte-ignore state_referenced_locally
  let idea = $state(half.get(p.name) ?? ""), editing = $state(""), words = $state("");
  $effect(() => { if (idea.trim()) half.set(p.name, idea); else half.delete(p.name); });
  const gifts = $derived([...p.gifts.filter((g) => !g.done), ...p.gifts.filter((g) => g.done)]);
  async function add(e: SubmitEvent) {
    e.preventDefault();
    const text = idea.trim();
    if (!text) return;
    idea = ""; // empty at once, so a second Enter cannot add it twice
    if (!(await inTurn((now) => addGift(now.name, text)))) idea = idea ? `${text} ${idea}` : text;
  }
  const tick = (g: Gift) => inTurn((now) => setGift(now.name, g.text, { done: !g.done }));
  function drop(g: Gift) {
    const at = p.gifts.indexOf(g), name = p.name;
    inTurn((now) => removeGift(now.name, g.text)).then((ok) => { if (ok) offerBack("Removed", g.text, () => addGift(name, g.text, g.done, at)); });
  }
  const open = (g: Gift) => { editing = words = g.text; };
  /** False keeps the page: the words did not reach the file. */
  async function saveGift() {
    const was = editing, to = words.trim();
    if (!was) return true;
    if (!to || to === was) { editing = ""; return true; }
    const ok = await inTurn((now) => setGift(now.name, was, { new: to }));
    if (ok) editing = "";
    return ok;
  }
  // The page is left, or the window closes, with a word that is still open: it is saved first.
  $effect(() => hold(async () => { await saveTag(); return !tagging && (await saveGift()); }));
  const focus = (el: HTMLInputElement) => { el.focus(); el.select(); };

  // ---- The note ----
  let note = $state("");
  const text = new Keeper(personText, () => ({ note }), (v) => (note = v.note));
  // svelte-ignore state_referenced_locally
  text.open(p.name, { v: { note: p.note }, mtime: p.at });
  /** The page read the file again: gifts change its time too. */
  export async function look() { await text.look(); }
  export const flush = () => text.flush();
  $effect(() => { onproblem(text.problem); });
</script>

<section class="card about" data-tell="Birthday, gift ideas and a note about this person.">
  <div class="two">
    <label>Tag<input class="field" value={tagNow} data-combo="person-tags" oninput={(e) => { tagging = true; tag = e.currentTarget.value; }} onblur={saveTag} onkeydown={(e) => { if (e.key === "Enter" && !e.isComposing) e.currentTarget.blur(); else if (e.key === "Escape" && tagging) { e.preventDefault(); tagging = false; e.currentTarget.value = p.relation; } }} placeholder="Add a tag" maxlength="60" autocomplete="off" /></label>
    {#key `${p.born} ${noYear}`}
      <label>Birthday<input class="field" data-date use:dateField={[born, pickDay, "", noYear || p.born.length === 5 ? dayMonth : prettyDay]} oninput={(e) => (typed = e.currentTarget.value)} placeholder="Add a day" aria-label="Birthday" autocomplete="off" /></label>
    {/key}
  </div>
  <Combo id="person-tags" options={tags} />
  <div class="under">
    {#if nextSays}<span>{nextSays}</span>{/if}
    <label class="ny"><input type="checkbox" bind:checked={noYear} onchange={yearOrNot} />Year not known</label>
  </div>

  <h2>Gift ideas</h2>
  {#if gifts.length}
    <ul>
      {#each gifts as g (g.text)}
        <li class:done={g.done}>
          <input type="checkbox" checked={g.done} onchange={() => tick(g)} aria-label="{g.text} is given" />
          {#if editing === g.text}
            <input class="field" bind:value={words} use:focus onblur={saveGift} onkeydown={(e) => { if (e.isComposing) return; if (e.key === "Enter") saveGift(); else if (e.key === "Escape") { e.preventDefault(); editing = ""; } }} aria-label="Gift idea" />
          {:else}<button class="what" onclick={() => open(g)}>{g.text}</button>{/if}
          <button class="x" onclick={() => drop(g)} aria-label="Remove {g.text}"><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4.5 4.5l7 7M11.5 4.5l-7 7" /></svg></button>
        </li>
      {/each}
    </ul>
  {/if}
  <form onsubmit={add}><input class="field" bind:value={idea} placeholder="Add an idea" aria-label="New gift idea" autocomplete="off" data-prose /><button class="btn sm">Add</button></form>

  <h2>Note</h2>
  <textarea class="field" bind:value={note} oninput={() => text.edit()} onblur={() => text.flush()} rows="4" placeholder="What you want to remember" aria-label="Note about {p.name}"></textarea>
  <SaveLine of={text} />
</section>

<style>
  .about { display: grid; gap: 10px; padding: 18px; }
  .two { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; }
  .two label { display: grid; gap: 4px; min-width: 0; font-size: 13px; font-weight: 600; color: var(--ink-soft); }
  .field { width: 100%; min-width: 0; font-size: 14.5px; }
  .under { display: flex; flex-wrap: wrap; align-items: center; gap: 2px 14px; min-height: 28px; font-size: 13px; color: var(--ink-soft); }
  .ny { display: flex; align-items: center; gap: 8px; min-height: 28px; }
  h2 { margin: 12px 0 0; font-size: 17px; font-weight: 700; text-transform: none; letter-spacing: normal; color: var(--ink); }
  ul { display: grid; gap: 2px; margin: 0; padding: 0; list-style: none; }
  li { display: flex; align-items: center; gap: 10px; min-height: 36px; }
  li input[type="checkbox"] { flex: none; }
  .what { flex: 1; min-width: 0; padding: 6px 0; text-align: left; overflow-wrap: anywhere; cursor: text; }
  .done .what { color: var(--ink-soft); text-decoration: line-through; }
  .x { position: relative; flex: none; display: grid; place-items: center; width: 28px; height: 28px; padding: 0; border-radius: 50%; color: var(--ink-soft); }
  .x svg { width: 13px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  .x:active { transform: scale(0.94); }
  @media (hover: hover) and (pointer: fine) { .x:hover { background: var(--hover); color: var(--ink); } }
  form { display: flex; gap: 8px; }
  form .btn { flex: none; min-height: 36px; padding: 4px 14px; font-size: 14px; }
  textarea { min-height: 110px; padding: 10px 12px; line-height: 1.5; field-sizing: content; resize: none; }
  @media (max-width: 720px) { .field, .what, form .btn, .ny { min-height: 44px; } }
</style>
