<!-- A mock test with the rules of the real one: 50 questions, 57 minutes, a flag, and going back to any answer. The last three belong to
     one story, which stands for the silent video of the real test. It is kept on this computer, so leaving the page stops the clock and loses nothing. -->
<script lang="ts" module>
  /** The test that is on the page, so that Undo reaches it also after the page was left and opened again. */
  let shown: ((s: Sitting) => void) | undefined;
</script>

<script lang="ts">
  import { tick, untrack } from "svelte";
  import Meter from "$lib/viz/Meter.svelte";
  import Problem from "$lib/ui/Problem.svelte";
  import { openLink } from "$lib/home/home";
  import { whileShown } from "$lib/shell/keep.svelte";
  import { offerBack } from "$lib/undo.svelte";
  import Ask from "./Ask.svelte";
  import { data, save, theory } from "./store.svelte";
  import { answersOf, clock, goesOn, newTest, OFFICIAL, pointsOf, REAL, ticked, topicOf, type Q, type Sitting } from "./theory";
  import NAMES from "./topics.json";

  let { onclose }: { onclose: () => void } = $props();
  const KEY = "lo.theory.mock";
  const kept = () => { try { return localStorage.getItem(KEY); } catch { return null; } };
  let s = $state<Sitting>(untrack(() => goesOn(kept(), data.questions, data.cases) ?? newTest(data.questions, data.cases)));
  let view = $state<"ask" | "list" | "end">("ask");
  let box = $state<HTMLElement>(), head = $state<HTMLElement>();
  const story = $derived(data.cases.find((c) => c.id === s.story)!);
  const all = $derived(new Map([...data.questions, ...story.questions].map((q) => [q.id, q])));
  const qs = $derived(s.ids.map((id) => all.get(id)!));
  const q = $derived(qs[s.at]);
  const open = $derived(s.picks.filter((p) => p === null).length);
  const flags = $derived(s.flags.filter(Boolean).length);
  const points = $derived(pointsOf(s));

  const keep = () => { try { if (view === "end" || !answersOf(s)) localStorage.removeItem(KEY); else localStorage.setItem(KEY, JSON.stringify(s)); } catch { /* then only this visit has it */ } };
  // The clock goes by the time of day, so a slow second loses none. It stands while the page is away, and while the laptop sleeps.
  whileShown(() => {
    let last = Date.now();
    const t = setInterval(() => {
      if (view === "end") return;
      s.left = ticked(s.left, Date.now() - last);
      last = Date.now();
      keep();
      if (!s.left) finish();
    }, 1000);
    return () => { clearInterval(t); keep(); };
  });

  const look = async () => { await tick(); head?.focus({ preventScroll: true }); box?.closest("main")?.scrollTo({ top: 0, behavior: "instant" }); };
  $effect(() => { untrack(look); });
  function to(n: number) { s.at = n; view = "ask"; keep(); void look(); }
  const next = () => (s.at + 1 < qs.length ? to(s.at + 1) : list());
  function list() { view = "list"; void look(); }
  function pick(o: number) { s.picks[s.at] = o; keep(); }
  function finish() {
    if (view === "end") return;
    view = "end";
    void save(qs.map((x, i) => ({ id: x.id, right: s.picks[i] === 0 })), { kind: "mock", points, of: qs.length, seconds: Math.round(REAL.minutes * 60 - s.left) });
    keep();
    void look();
  }
  function again() { s = newTest(data.questions, data.cases); view = "ask"; keep(); void look(); }
  $effect(() => { const back = (old: Sitting) => { s = old; view = "list"; keep(); void look(); }; shown = back; return () => { if (shown === back) shown = undefined; }; });
  /** Another test in the place of the half one. Undo brings the half one back, with its clock. */
  function anew() {
    const old = $state.snapshot(s) as Sitting, n = answersOf(old);
    again();
    offerBack("Cleared", n === 1 ? "a test with 1 answer" : `a test with ${n} answers`, async () => { if (shown) shown(old); else localStorage.setItem(KEY, JSON.stringify(old)); });
  }
  function key(e: KeyboardEvent) {
    if (view !== "ask" || e.ctrlKey || e.altKey || e.metaKey || !box?.contains(document.activeElement)) return;
    const n = +e.key;
    if (n >= 1 && n <= s.mixes[s.at].length) { e.preventDefault(); pick(s.mixes[s.at][n - 1]); }
    else if (e.key === "ArrowRight") { e.preventDefault(); next(); }
    else if (e.key === "ArrowLeft" && s.at) { e.preventDefault(); to(s.at - 1); }
  }

  const topics = $derived(OFFICIAL.map((ids) => {
    const at = qs.flatMap((x, i) => (i < qs.length - story.questions.length && ids.includes(topicOf(x.lesson)) ? [i] : []));
    return { name: ids.length > 1 ? "Road and traffic signs" : NAMES[ids[0] as keyof typeof NAMES], right: at.filter((i) => s.picks[i] === 0).length, of: at.length };
  }).sort((a, b) => a.right / a.of - b.right / b.of));
  const wrong = $derived(qs.map((x, i) => ({ q: x, picked: s.picks[i] })).filter((x) => x.picked !== 0));
  const lesson = (x: Q) => `/learning?lesson=${encodeURIComponent(`driving#${x.lesson}`)}&from=driving`;
</script>

<svelte:window onkeydown={key} />

<div class="mock" bind:this={box}>
  <Problem text={theory.problem} />
  {#if view === "end"}
    {@const pass = points >= REAL.pass}
    <div class="result">
      <h2 bind:this={head} tabindex="-1"><span class="serif-i">{points} of {qs.length}</span> {pass ? "Passed" : "Not passed"}</h2>
      <p class="soft">The real test needs {REAL.pass}. You took {clock(REAL.minutes * 60 - s.left)} of {REAL.minutes} minutes.</p>
      <div class="acts"><button class="btn pri" onclick={onclose}>Done</button><button class="btn" onclick={again}>Take another test</button></div>
    </div>
    <h3>By topic</h3>
    <ul class="topics">
      {#each topics as t (t.name)}<li><span>{t.name}</span><Meter value={t.right / t.of} label="{t.right} of {t.of} right" /><b>{t.right} of {t.of}</b></li>{/each}
    </ul>
    {#if wrong.length}
      <h3>What went wrong</h3>
      <ol class="wrongs">
        {#each wrong as x (x.q.id)}
          <li>
            {#if x.q.pic}<img src="/theory/{x.q.pic}" alt="What the question is about" />{/if}
            <p><b>{x.q.q}</b></p>
            <p>Right: {x.q.options[0]}</p>
            <p class="soft">{x.picked === null ? "You gave no answer." : `Your answer: ${x.q.options[x.picked]}`}</p>
            <p>{x.q.why}</p>
            <p class="links"><a href={lesson(x.q)}>Read the lesson</a><a href={x.q.url} onclick={(e) => { e.preventDefault(); void openLink(x.q.url); }}>{x.q.src}</a></p>
          </li>
        {/each}
      </ol>
    {/if}
  {:else}
    <div class="top">
      <b class="time" class:late={s.left < 300}>{clock(s.left)}</b>
      <span class="line"><Meter value={(qs.length - open) / qs.length} height={6} label="{qs.length - open} of {qs.length} answered" /></span>
      <button class="btn" onclick={() => (view === "list" ? to(s.at) : list())}>{view === "list" ? "Back to the question" : "All questions"}</button>
    </div>
    {#if view === "list"}
      <h2 bind:this={head} tabindex="-1">{open ? `${open} ${open === 1 ? "question has" : "questions have"} no answer yet` : "Every question has an answer"}</h2>
      <p class="soft">{flags ? `${flags} with a flag. ` : ""}Press a number to go there.</p>
      <div class="grid">
        {#each qs as x, i (x.id)}<button class:done={s.picks[i] !== null} aria-label="Question {i + 1}, {s.picks[i] === null ? "no answer" : "answered"}{s.flags[i] ? ", with a flag" : ""}" onclick={() => to(i)}>{i + 1}{#if s.flags[i]}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 14V2.5h8L9.8 5.7 12 9H4" /></svg>{/if}</button>{/each}
      </div>
      <div class="acts"><button class="btn pri" onclick={finish}>{open ? "Finish with what I have" : "Finish the test"}</button>{#if open < qs.length}<button class="btn" onclick={anew}>Start a new one</button>{/if}</div>
    {:else}
      {#if s.at >= qs.length - story.questions.length}
        <div class="story"><h3>{story.title}</h3><p>{story.story}</p><p class="soft">The real test shows a short silent video here. The last three questions belong to it.</p></div>
      {/if}
      <p class="soft n">Question {s.at + 1} of {qs.length}</p>
      {#key s.at}<Ask {q} mix={s.mixes[s.at]} picked={s.picks[s.at]} onpick={pick} bind:head />{/key}
      <div class="foot">
        <button class="btn" disabled={!s.at} onclick={() => to(s.at - 1)}>Previous</button>
        <button class="btn flag" aria-pressed={s.flags[s.at]} onclick={() => { s.flags[s.at] = !s.flags[s.at]; keep(); }}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 14V2.5h8L9.8 5.7 12 9H4" /></svg>Flag</button>
        <button class="btn pri" onclick={next}>{s.at + 1 < qs.length ? "Next" : "Look over all"}</button>
      </div>
    {/if}
  {/if}
</div>

<style>
  .mock { scroll-margin-top: calc(var(--top) + 12px); }
  .soft { font-size: 14px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .top { display: flex; align-items: center; gap: 16px; margin-bottom: 20px; }
  .time { min-width: 62px; font-size: 21px; font-variant-numeric: tabular-nums; }
  .late { color: var(--bad); }
  .line { flex: 1; }
  .n { margin: 0 0 6px; }
  .story { margin-bottom: 20px; padding: 14px 18px; border-radius: 16px; background: var(--accent-tint); }
  .story p { margin: 0 0 6px; line-height: 1.55; text-wrap: pretty; }
  h2 { margin: 0 0 4px; font-size: 24px; font-weight: 700; }
  h2:focus-visible { outline: none; }
  h3 { margin: 28px 0 8px; font-size: 19px; font-weight: 700; }
  .story h3 { margin: 0 0 4px; }
  .result h2 span { display: block; font-size: 64px; font-weight: 400; line-height: 1.05; }
  .acts, .foot { display: flex; flex-wrap: wrap; gap: 10px; margin-top: 18px; }
  .foot .pri { margin-left: auto; }
  .btn { min-height: 44px; padding: 8px 20px; }
  .flag[aria-pressed="true"] { border-color: var(--accent); background: var(--accent-tint); }
  .flag[aria-pressed="true"] svg { fill: currentColor; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(52px, 1fr)); gap: 8px; margin: 16px 0 2px; }
  .grid button { position: relative; min-height: 46px; border: 1.5px solid var(--card-line); border-radius: 13px; font-weight: 600; font-variant-numeric: tabular-nums; }
  .grid .done { border-color: transparent; background: var(--accent); color: var(--accent-ink); }
  .grid svg { position: absolute; top: 4px; right: 4px; width: 13px; fill: currentColor; stroke: currentColor; stroke-width: 1.4; }
  .topics { margin: 0; padding: 0; list-style: none; }
  .topics li { display: grid; grid-template-columns: minmax(0, 1fr) 160px 56px; align-items: center; gap: 14px; min-height: 40px; border-bottom: 1px solid var(--card-line); }
  .topics b { text-align: right; font-size: 14px; font-variant-numeric: tabular-nums; }
  .wrongs { display: grid; gap: 20px; margin: 0; padding-left: 26px; }
  .wrongs p { margin: 0 0 4px; line-height: 1.5; text-wrap: pretty; }
  .wrongs img { display: block; height: 96px; max-width: 100%; margin: 0 0 8px; padding: 8px; border-radius: 12px; background: #f4f2ec; object-fit: contain; }
  .links { display: flex; flex-wrap: wrap; gap: 2px 18px; font-size: 14px; }
  .links a { color: var(--accent); text-decoration: underline; text-underline-offset: 3px; }
  @media (max-width: 720px) {
    .top { flex-wrap: wrap; gap: 8px 14px; }
    .foot .btn { flex: 1; }
    .foot .pri { flex: 1 1 100%; order: -1; margin: 0; }
    .topics li { grid-template-columns: minmax(0, 1fr) 70px 52px; gap: 10px; }
    .links a { display: inline-flex; align-items: center; min-height: 44px; }
  }
</style>
