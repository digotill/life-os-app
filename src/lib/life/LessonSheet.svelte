<!-- One lesson of your own, open to write. It saves itself (Keeper); the page makes that, so it lives as long as the page. -->
<script lang="ts">
  import { tick } from "svelte";
  import Sheet from "$lib/mind/Sheet.svelte";
  import Problem from "$lib/ui/Problem.svelte";
  import { offerBack } from "$lib/undo.svelte";
  import { attempt } from "$lib/run";
  import { isNew, lessonText } from "$lib/mind/kinds";
  import { put } from "$lib/mind/put";
  import type { Keeper } from "$lib/mind/keep.svelte";
  import type { Words } from "./learning";

  let { words = $bindable(), text, course, onclose, ondelete }: { words: Words; text: Keeper<Words>; course: string; onclose: () => unknown; ondelete: () => unknown } = $props();
  let form = $state<HTMLElement>();

  /** Enter in the title goes on to the text. */
  function toText(e: KeyboardEvent) {
    if (e.key !== "Enter" || e.isComposing) return;
    e.preventDefault();
    form?.querySelector("textarea")?.focus();
  }
  async function add() {
    words.asks.push({ q: "", answer: "" });
    await tick();
    [...form!.querySelectorAll<HTMLElement>("[data-q]")].at(-1)?.focus();
  }
  function drop(i: number) {
    const id = text.id, was = $state.snapshot(words.asks[i]);
    words.asks.splice(i, 1);
    text.edit();
    if (!was.q.trim() && !was.answer.trim()) return;
    offerBack("Deleted", was.q.trim() || was.answer.trim(), async () => {
      if (text.id && (text.id === id || isNew(id))) { words.asks.splice(i, 0, was); text.edit(); return; }
      const now = await lessonText.read(id!); // the lesson was closed meanwhile
      if (!now) throw "That lesson is gone.";
      let v = { ...now.v, asks: now.v.asks.toSpliced(i, 0, was) }, problem = "";
      await attempt(() => put(lessonText, { id: id!, key: id!, base: now.v, since: now.mtime, get: () => v, set: (x) => { v = x; } }), () => {}, (m) => (problem = m));
      if (problem) throw problem;
    });
  }
  const letGo = async () => { if (!(await text.drop())) onclose(); };
</script>

<Sheet label={words.title || "New lesson"} {onclose}>
  {#snippet head()}
    <input class="name" bind:value={words.title} oninput={() => text.edit()} onblur={() => text.flush()} onkeydown={toText} placeholder="Title" aria-label="Title" autocomplete="off" data-prose data-first={isNew(text.id) ? "" : undefined} />
  {/snippet}
  <Problem text={text.problem} drop={text.problem ? letGo : undefined} />
  <div class="form" bind:this={form}>
    <textarea class="text" bind:value={words.text} oninput={() => text.edit()} onblur={() => text.flush()} rows="8" placeholder={"Write the lesson.\n\n## makes a heading\n- makes a list\n``` above and below makes code"} aria-label="Lesson"></textarea>
    <label>Video link <input class="field" type="url" aria-label="Video link" bind:value={words.video} oninput={() => text.edit()} onblur={() => text.flush()} placeholder="https://" autocomplete="off" spellcheck="false" /></label>
    {#each words.asks as a, i}
      <fieldset>
        <legend>Question {i + 1}</legend>
        <button class="round" aria-label="Delete question {i + 1}" onclick={() => drop(i)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8" /></svg></button>
        <textarea class="field" data-q bind:value={a.q} oninput={() => text.edit()} onblur={() => text.flush()} rows="1" placeholder="Why does it work?" aria-label="Question {i + 1}"></textarea>
        <textarea class="field" bind:value={a.answer} oninput={() => text.edit()} onblur={() => text.flush()} rows="2" placeholder="The answer, hidden until you press Show answer" aria-label="Answer {i + 1}"></textarea>
      </fieldset>
    {/each}
    <button class="btn sm add" onclick={add}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" /></svg>Add question</button>
  </div>
  {#snippet foot()}
    <span class="left">In {course}. It saves by itself.</span>
    <button class="btn" disabled={isNew(text.id)} onclick={ondelete}>Delete lesson</button>
  {/snippet}
</Sheet>

<style>
  .form { display: grid; grid-template-columns: minmax(0, 1fr); gap: 14px; padding-right: 26px; }
  .text { min-height: 200px; padding: 8px 0 4px; border: 0; background: none; font-size: 16.5px; line-height: 1.6; }
  .text:focus-visible { outline: none; } /* the caret says where you are: no box round the whole lesson */
  label, legend { font-size: 14px; color: var(--ink-soft); }
  label { display: grid; gap: 4px; }
  label input { width: 100%; }
  fieldset { position: relative; display: grid; grid-template-columns: minmax(0, 1fr); gap: 6px; min-width: 0; margin: 0; padding: 0; border: 0; }
  legend { padding: 0 0 4px; }
  fieldset textarea { width: 100%; font-size: 15px; line-height: 1.5; }
  fieldset .round.round { position: absolute; top: -36px; right: -10px; }
  .add { justify-self: start; }
  @media (max-width: 720px) {
    .form { padding-right: 16px; }
    .text { min-height: 30dvh; }
    fieldset .round.round { top: -38px; }
    .field { min-height: 44px; }
  }
</style>
