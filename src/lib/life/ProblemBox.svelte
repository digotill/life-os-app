<!-- One coding problem: question, editor, Run, Reset, Hint, Show solution (short with a why line, or step by step), Ask Claude. The answer file saves itself while one types.
     A paired phone only shows the code: the laptop takes no run, no save and no question to Claude from it. -->
<script lang="ts">
  import { onMount, onDestroy } from "svelte";
  import Blocks from "./Blocks.svelte";
  import Segmented from "$lib/settings/Segmented.svelte";
  import { codeAsk, codeLoad, codeRun, codeSave, codeSkip, codeSkipped, type Problem } from "./learning";
  import { mdBlocks, outputLines } from "./learning-logic";
  import { calm } from "$lib/claude";
  import KeyLink from "$lib/ui/KeyLink.svelte";
  import { link } from "$lib/link/link.svelte";
  import { autosave } from "$lib/mind/autosave";
  import { merge3 } from "$lib/mind/merge";
  import { put as store, take, type Doc, type Kind } from "$lib/mind/put";
  import { offerBack, undo } from "$lib/undo.svelte";

  let { p, lesson }: { p: Problem; lesson: string } = $props();

  const far = link.at > 0; // not the width: the laptop window can be as narrow as a phone
  let host = $state<HTMLElement>();
  let view: { destroy(): void; state: { doc: { length: number; toString(): string } }; dispatch(t: unknown): void } | undefined;
  let code = $state("");
  let dirty = false;
  let output = $state("");
  let review = $state("");
  let running = $state(false);
  let asking = $state(false);
  let showHint = $state(false);
  let problem = $state("");
  let ready = $state(false);
  let confirming = $state(false);
  let showSolution = $state(false);
  let skipped = $state(false);
  let version = $state<"short" | "steps">("short");
  const shown = $derived((version === "steps" ? p.steps : p.solution) ?? "");

  const lines = $derived(outputLines(output));
  const blocks = $derived(mdBlocks(review));

  /** The answer file, saved as every text that one types (put.ts): what another editor changed in it meanwhile stays. */
  const file: Kind<string> = {
    name: "code",
    read: async () => { const a = await codeLoad(p.lang, p.id); return a.text === null ? undefined : { v: a.text, mtime: a.since }; },
    write: async (id, v, since) => ({ id, mtime: await codeSave(p.lang, p.id, v, since) }),
    merge: (base, mine, theirs) => { const m = merge3(base, mine, theirs); return { v: m.text, both: m.both }; },
    clean: (v) => v,
  };
  /** Only what differs is replaced, so the caret stays where he types. */
  function write(text: string) {
    if (!view) { code = text; return; }
    let from = 0, end = 0;
    while (from < code.length && code[from] === text[from]) from++;
    while (end < Math.min(code.length, text.length) - from && code.at(-1 - end) === text.at(-1 - end)) end++;
    view.dispatch({ changes: { from, to: code.length - end, insert: text.slice(from, text.length - end) } });
  }
  const doc: Doc<string> = { id: "answer", key: "answer", base: "", since: 0, get: () => code, set: write };
  let unsaved = ""; // why the last save failed
  async function save() {
    if (!dirty) return true;
    dirty = false;
    try {
      if (await store(file, doc)) undo.problem = "This answer also changed in another place. Both are kept.";
      if (problem === unsaved) problem = "";
      unsaved = "";
      return true;
    } catch (e) { dirty = true; problem = unsaved = String(e); return false; }
  }
  const saver = autosave(save); // the code saves itself while it is typed, and after the lesson closes until it is in its file
  /** The window is in front again: with nothing typed the editor shows what the file holds now. */
  async function look() {
    if (!ready || dirty) return;
    const now = await file.read(doc.id).catch(() => undefined);
    if (now && !dirty) take(file, doc, now);
  }

  onMount(() => {
    (async () => {
      try {
        const [saved, cm] = await Promise.all([codeLoad(p.lang, p.id), far ? undefined : import("./cm")]);
        code = saved.text ?? p.starter;
        [doc.base, doc.since] = [saved.text ?? "", saved.since];
        if (cm) view = cm.makeEditor(host!, code, p.lang, (t) => { code = t; dirty = true; saver.queue(); }, run);
        ready = true;
        if (p.solution) { skipped = (await codeSkipped()).includes(p.id); showSolution = skipped; }
      } catch (e) { problem = String(e); }
    })();
    window.addEventListener("focus", look);
    return () => window.removeEventListener("focus", look);
  });
  onDestroy(() => { saver.done(); view?.destroy(); view = undefined; });

  async function run() {
    if (running) return;
    running = true; output = ""; problem = ""; review = ""; dirty = true; // Run always writes the file, even the untouched starter
    saver.queue();
    await saver.flush();
    try { output = await codeRun(p.lang, code, p.tests); } catch (e) { problem = String(e); }
    running = false;
  }

  /** Other text in the editor. What was written can come back, also after the lesson closed. */
  function put(text: string, verb: string) {
    const was = code;
    if (was === text) return;
    write(text);
    if (was.trim() && was !== p.starter) offerBack(verb, p.title, async () => { write(was); dirty = true; if (!(await saver.flush().then(save))) throw problem; });
  }
  function reset() { put(p.starter, "Reset"); output = ""; review = ""; }

  function toggleSolution() { if (skipped) showSolution = !showSolution; else confirming = true; }

  async function reveal() {
    confirming = false;
    try { await codeSkip(p.id); skipped = true; showSolution = true; } catch (e) { problem = String(e); }
  }

  const copySolution = () => put(shown, "Replaced");

  async function ask() {
    if (asking) return;
    asking = true; problem = "";
    await saver.flush();
    try { review = await codeAsk(lesson, p.q, code, output); } catch (e) { problem = String(e); }
    asking = false;
  }
</script>

<section class="prob" aria-label={p.title}>
  <h3>{p.title}<span class="lang">{p.lang === "cpp" ? "C++" : p.lang === "python" ? "Python" : "Lua"}</span>{#if skipped}<span class="lang skip">Skipped</span>{/if}</h3>
  <Blocks blocks={[{ p: p.q }]} />
  {#if far}
    {#if ready}<Blocks blocks={[{ code }]} />{/if}
    <p class="meta">Write and run it on the laptop.</p>
  {:else}
    <div class="ed" bind:this={host} role="group" aria-label="Code editor for {p.title}"></div>
    {#if !ready && !problem}<p class="meta">Opening the editor…</p>{/if}
  {/if}
  <div class="bar">
    {#if !far}
      <button class="btn pri sm" onclick={run} disabled={running || !ready}>{running ? "Running…" : "Run"}</button>
      <button class="btn sm" onclick={reset} disabled={!ready}>Reset to starter</button>
      <button class="btn sm" onclick={ask} disabled={asking || !ready}>{asking ? "Asking…" : "Ask Claude"}</button>
    {/if}
    {#if p.hint}<button class="btn sm" aria-expanded={showHint} onclick={() => (showHint = !showHint)}>{showHint ? "Hide hint" : "Hint"}</button>{/if}
    {#if p.solution}<button class="btn sm" disabled={!ready || confirming} onclick={toggleSolution}>{showSolution ? "Hide solution" : "Show solution"}</button>{/if}
    {#if !far}<span class="meta">Ctrl+Enter runs</span>{/if}
  </div>
  {#if confirming}
    <div class="confirm" role="alertdialog" aria-label="Show the solution">
      <span>Show the solution? This problem will be marked as skipped.</span>
      <button class="btn sm" onclick={() => (confirming = false)}>Cancel</button>
      <button class="btn pri sm" onclick={reveal}>Show</button>
    </div>
  {/if}
  {#if showHint && p.hint}<div class="hint"><Blocks blocks={[{ p: p.hint }]} /></div>{/if}
  {#if showSolution && p.solution}
    <div class="sol" aria-label="Solution">
      {#if p.steps}
        <div class="ver"><Segmented options={[{ v: "short", label: "Short" }, { v: "steps", label: "Step by step" }]} value={version} label="Solution version" onchange={(v) => (version = v)} /></div>
      {/if}
      {#if p.why && version === "short"}<div class="why"><Blocks blocks={[{ p: p.why }]} /></div>{/if}
      <Blocks blocks={[{ code: shown }]} />
      {#if !far}<button class="btn sm" onclick={copySolution}>Copy into editor</button>{/if}
    </div>
  {/if}
  {#if problem}<p class="problem" class:calm={calm(problem)} role="alert">{problem}</p><KeyLink {problem} />{/if}
  {#if output || running}
    <div class="out" role="log" aria-label="Run output" aria-live="polite">
      {#each lines as l}<div class={l.kind}>{l.text}</div>{/each}
      {#if running && !lines.length}<div class="plain">{p.lang === "cpp" ? "Compiling…" : "Running…"}</div>{:else if !lines.length}<div class="plain">No output.</div>{/if}
    </div>
  {/if}
  {#if review}<div class="review" aria-label="Claude review"><Blocks {blocks} /></div>{/if}
</section>

<style>
  .prob { margin: 14px 0 20px; padding-top: 4px; }
  h3 { margin: 0 0 4px; font-size: 17px; font-weight: 600; display: flex; align-items: center; gap: 8px; }
  .lang { padding: 1px 8px; border-radius: 999px; background: var(--accent-tint); color: var(--ink-soft); font-size: 12px; font-weight: 600; }
  .skip { background: var(--gold-soft); }
  .confirm { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; margin-top: 8px; padding: 8px 14px; border-radius: 10px; background: var(--gold-soft); font-size: 13.5px; }
  .sol { margin-top: 10px; }
  .ver { display: inline-block; margin-bottom: 6px; }
  .why { font-size: 14px; }
  .ed { margin: 8px 0; min-height: 80px; }
  .bar { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .bar .meta { margin-left: auto; }
  .meta { font-size: 12.5px; color: var(--ink-soft); }
  .btn:disabled { opacity: 0.5; cursor: default; }
  .hint { margin-top: 8px; padding: 4px 14px; border-radius: 10px; background: var(--gold-soft); border-left: 3px solid var(--gold); }
  .out { margin-top: 10px; padding: 10px 14px; border-radius: 10px; background: var(--card-2); font-family: ui-monospace, Consolas, monospace; font-size: 13px; white-space: pre-wrap; overflow-wrap: anywhere; }
  .out .pass { color: var(--good); }
  .out .fail { color: var(--bad); }
  .review { margin-top: 10px; padding: 6px 16px; border-radius: 10px; background: var(--accent-tint); }
  .problem { margin: 8px 0 6px; color: var(--bad); font-size: 12.5px; }
  .problem.calm { color: var(--ink-soft); font-size: 13px; }
</style>
