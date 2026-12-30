<!-- Jarvis goes through a brain dump: one thing at a time, with the few questions that are open. Each question can be left empty, each thing can wait. -->
<script lang="ts">
  import { goto } from "$app/navigation";
  import { tick, untrack } from "svelte";
  import { attempt } from "$lib/run";
  import { offerBack } from "$lib/undo.svelte";
  import { badDay, dateField } from "$lib/ui/DatePop.svelte";
  import { prettyDay } from "$lib/ui/date";
  import { begin } from "./jarvis.svelte";
  import { doStep, moveLine, undoStep, type Dump } from "./dump";
  import { ASK, asValue, clear, fieldsOf, known, placeOf, type Field, type Step } from "./steps-logic";

  let { dump, load, oncopy, copied }: { dump: Dump; load: () => Promise<unknown>; oncopy: () => void; copied: boolean } = $props();

  let gone = $state<string[]>([]); // pressed: it leaves at once, the file follows
  let later = $state<string[]>([]); // "Later": to the end of the row
  let chosen = $state(""); // picked in the list
  let problem = $state(""), busy = $state(false);
  let form = $state<HTMLFormElement>();
  const done = (t: string) => gone.includes(t) || !!dump.sorted?.tasks.find((x) => x.text === t)?.done;
  const open = $derived(dump.steps.filter((s) => !done(s.text)));
  const queue = $derived([...open.filter((s) => !later.includes(s.text)), ...later.flatMap((t) => open.find((s) => s.text === t) ?? [])]);
  const now = $derived(open.find((s) => s.text === chosen) ?? queue[0]);
  const fields = $derived(now ? fieldsOf(now) : []);
  const easy = $derived(open.filter(clear));

  let given = $state<Record<string, string>>({});
  let wrong = $state(""); // the field whose words are no time
  let of = "";
  $effect.pre(() => {
    const s = now, id = s ? `${dump.file}/${s.text}` : "";
    untrack(() => { if (id === of) return; of = id; wrong = problem = ""; given = s ? Object.fromEntries(fieldsOf(s).map((f) => [f.key, known(s, f.key)])) : {}; });
  });
  const place = $derived(now ? placeOf(now, given) : "");

  function setTime(f: Field, words: string) {
    const v = asValue(f.kind, words);
    wrong = v == null ? f.key : wrong === f.key ? "" : wrong;
    given[f.key] = v ?? words;
  }
  async function next(focus = true) {
    chosen = "";
    await tick();
    if (focus) form?.querySelector<HTMLElement>("input, .go")?.focus({ preventScroll: true });
  }

  /** At once out of the row, then into its place. When that fails it comes back and says why. */
  async function put(all: { step: Step; given: Record<string, string>; to: string }[]) {
    if (busy || !all.length) return;
    busy = true; problem = "";
    const file = dump.file, texts = all.map((x) => x.step.text), went: string[] = [];
    gone = [...gone, ...texts];
    const moved = next();
    const ok = await attempt(async () => { for (const x of all) { await doStep(file, x.step.text, x.given); went.push(x.step.text); } }, load, (m) => (problem = m));
    await moved;
    gone = gone.filter((t) => !texts.includes(t));
    busy = false;
    if (!ok) { chosen = texts[went.length] ?? ""; await tick(); }
    if (went.length) offerBack(went.length === 1 ? `Added to ${all[0].to}:` : "Added:", went.length === 1 ? went[0] : `${went.length} things`, async () => { for (const t of [...went].reverse()) await undoStep(file, t); await load(); });
  }
  async function submit(e: Event) {
    e.preventDefault();
    if (!now || busy || badDay(form)) return;
    for (const f of fields) if (f.kind !== "day") setTime(f, given[f.key] ?? "");
    if (wrong) { await tick(); form?.querySelector<HTMLElement>("[aria-invalid]")?.focus(); return; }
    put([{ step: now, given: { ...given }, to: place }]);
  }
  /** Out, or among the ideas. The words stay in the text above. */
  async function away(s: Step, to: "" | "ideas") {
    if (busy) return;
    busy = true; problem = "";
    const file = dump.file, at = dump.sorted?.tasks.findIndex((t) => t.text === s.text) ?? 0;
    gone = [...gone, s.text];
    const moved = next(), ok = await attempt(() => moveLine(file, s.text, "tasks", to, 999), load, (m) => (problem = m));
    await moved;
    gone = gone.filter((t) => t !== s.text);
    busy = false;
    if (ok) offerBack(to ? "Now an idea:" : "Left out:", s.text, async () => { await moveLine(file, s.text, to, "tasks", at); await load(); });
    else chosen = s.text;
  }
  function wait(s: Step) { later = [...later.filter((t) => t !== s.text), s.text]; next(); }
  function toJarvis(s: Step) { begin(known(s, "question") || s.text); goto("/jarvis"); }
</script>

<section class="card walk" data-tell="Jarvis goes through your words with you">
  <h2><span>{open.length ? "One by one" : "All in their place"} {#if open.length}<small>{open.length} left</small>{/if}</span>
    {#if easy.length > 1}<button class="btn sm" disabled={busy} onclick={() => put(easy.map((step) => ({ step, given: {}, to: placeOf(step) })))}>Add the {easy.length} clear ones</button>{/if}
    <button class="btn sm copy" aria-label="Copy tasks" onclick={oncopy}>{copied ? "Copied" : "Copy"}</button>
  </h2>
  {#if now}
    {#key now.text}
      <form class="now" bind:this={form} onsubmit={submit} novalidate>
        {#if now.said}<q>{now.said}</q>{/if}
        <h3>{now.text}</h3>
        {#if fields.length}
          <div class="asks">
            {#each fields as f (f.key)}
              <div class="ask" class:wide={f.asked}>
                <label for="dump-{f.key}">{f.label}</label>
                <div class="fill">
                  {#if f.kind === "day"}<input class="field" id="dump-{f.key}" data-date use:dateField={[given[f.key], (v) => (given[f.key] = v)]} placeholder="Can stay empty" />
                  {:else}<input class="field" id="dump-{f.key}" value={given[f.key] ?? ""} inputmode={f.kind === "number" ? "decimal" : undefined} autocomplete="off" placeholder="Can stay empty" aria-invalid={wrong === f.key || undefined}
                    oninput={(e) => { given[f.key] = e.currentTarget.value; if (wrong === f.key) wrong = ""; }} onchange={(e) => setTime(f, e.currentTarget.value)} />{/if}
                  {#each f.choices as c (c)}<button type="button" class="btn sm" aria-pressed={given[f.key] === c} onclick={() => { given[f.key] = given[f.key] === c ? "" : c; if (wrong === f.key) wrong = ""; }}>{f.kind === "day" ? prettyDay(c) : c}</button>{/each}
                </div>
                {#if wrong === f.key}<p class="bad" role="alert">That is no time. Try 19:00 or 7 pm.</p>{/if}
              </div>
            {/each}
          </div>
        {/if}
        <div class="acts">
          <button type="button" class="btn" onclick={() => away(now, "")}>Leave out</button>
          <button type="button" class="btn" onclick={() => away(now, "ideas")}>Only an idea</button>
          {#if open.length > 1}<button type="button" class="btn" onclick={() => wait(now)}>Later</button>{/if}
          {#if now.tool === ASK}<button type="button" class="btn pri go" onclick={() => toJarvis(now)}>Ask Jarvis</button>
          {:else}<button class="btn pri go" disabled={busy}>Add to {place}</button>{/if}
        </div>
      </form>
    {/key}
  {/if}
  {#if problem}<p class="bad" role="alert">{problem}</p>{/if}
  {#if dump.steps.length > 1 || !now}
    <ul>
      {#each dump.steps as s (s.text)}
        <li>{#if done(s.text)}<span class="line in"><span class="what">{s.text}</span><small>Added</small></span>
          {:else}<button class="line" class:here={s === now} aria-current={s === now ? "step" : undefined} onclick={() => (chosen = s.text)}><span class="what">{s.text}</span><small>{s.tool === ASK ? "Jarvis" : placeOf(s)}</small></button>{/if}</li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  section { margin-bottom: 16px; padding: 20px 22px; }
  h2 { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; min-height: 30px; margin: 0 0 6px; font-size: 16px; font-weight: 650; }
  h2 > span { margin-right: auto; }
  small { font-size: 14px; font-weight: 500; color: var(--ink-soft); }
  .copy { min-width: 66px; justify-content: center; }
  .now { padding: 8px 0 16px; }
  q { display: block; font-size: 14.5px; line-height: 1.5; color: var(--ink-soft); overflow-wrap: anywhere; }
  h3 { margin: 6px 0 0; font-size: 21px; line-height: 1.3; font-weight: 650; overflow-wrap: anywhere; }
  .asks { display: grid; grid-template-columns: repeat(auto-fill, minmax(180px, 1fr)); gap: 14px 16px; margin-top: 16px; }
  .ask { min-width: 0; display: grid; align-content: start; gap: 5px; }
  .ask.wide { grid-column: 1 / -1; }
  label { font-size: 14px; color: var(--ink-soft); }
  .wide label { font-size: 15.5px; font-weight: 550; color: var(--ink); }
  .fill { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .field { width: 190px; flex: none; max-width: 100%; }
  .fill [aria-pressed="true"] { background: var(--accent); color: var(--accent-ink); border-color: var(--accent); }
  .acts { display: flex; flex-wrap: wrap; justify-content: flex-end; gap: 8px; margin-top: 18px; }
  .acts .btn { justify-content: center; }
  .go { min-width: 168px; } /* its place may change with the day */
  .bad { margin: 0; font-size: 14px; color: var(--bad); }
  ul { list-style: none; margin: 0; padding: 8px 0 0; border-top: 1px solid var(--line); }
  .line { display: flex; align-items: baseline; gap: 14px; width: calc(100% + 20px); margin: 0 -10px; min-height: 38px; padding: 8px 10px; border-radius: 12px; text-align: left; font-size: 14.5px; }
  .line small { flex: none; font-size: 13px; }
  .here { background: var(--soft); }
  @media (hover: hover) and (pointer: fine) { button.line:hover { background: var(--soft); } }
  .in .what { color: var(--ink-soft); }
  .what { flex: 1; min-width: 0; overflow-wrap: anywhere; line-height: 1.45; }
  @media (max-width: 720px) {
    section { padding: 16px; }
    .line { min-height: 44px; }
    .field { width: 100%; min-height: 44px; }
    .acts .btn { flex: 1 1 40%; }
    .fill .btn { min-height: 44px; }
  }
</style>
