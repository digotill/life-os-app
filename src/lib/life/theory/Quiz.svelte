<!-- Practice: one question at a time, with the reason at once. Each answer is written down (store.svelte.ts). Keys: 1 to 4, then Enter. -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import Meter from "$lib/viz/Meter.svelte";
  import Problem from "$lib/ui/Problem.svelte";
  import { openLink } from "$lib/home/home";
  import Ask from "./Ask.svelte";
  import { save, theory } from "./store.svelte";
  import { mix, type Q } from "./theory";

  let { questions, onclose, starts = false }: { questions: Q[]; /** the button Done at the end; without it there is none */ onclose?: () => void; /** it takes the keys at once */ starts?: boolean } = $props();
  const deal = (qs: Q[]) => qs.map((q) => ({ q, mix: mix(q), picked: null as number | null }));
  let list = $state(untrack(() => deal(questions)));
  let at = $state(0);
  let box = $state<HTMLElement>(), head = $state<HTMLElement>(), go = $state<HTMLButtonElement>();
  const now = $derived(list[at]);
  const shown = $derived(!!now && now.picked !== null);
  const wrong = $derived(list.filter((x) => x.picked !== null && x.picked !== 0));
  const right = $derived(list.filter((x) => x.picked === 0).length);

  const look = async () => { await tick(); head?.focus({ preventScroll: true }); head?.scrollIntoView({ block: "nearest" }); };
  $effect(() => { if (starts) untrack(look); });
  async function pick(o: number) {
    if (!now || shown) return;
    list[at].picked = o;
    void save([{ id: now.q.id, right: o === 0 }]);
    await tick();
    go?.focus({ preventScroll: true });
    go?.scrollIntoView({ block: "nearest" });
  }
  function next() { at++; void look(); }
  function again(qs: Q[]) { list = deal(qs); at = 0; void look(); }
  function key(e: KeyboardEvent) {
    const n = +e.key;
    if (!now || shown || !(n >= 1 && n <= now.mix.length) || e.ctrlKey || e.altKey || e.metaKey || !box?.contains(document.activeElement)) return;
    e.preventDefault();
    void pick(now.mix[n - 1]);
  }
</script>

<svelte:window onkeydown={key} />

<div class="quiz" bind:this={box}>
  <Problem text={theory.problem} />
  {#if now}
    <div class="way"><span class="line"><Meter value={at / list.length} height={6} label="Question {at + 1} of {list.length}" /></span><span class="soft">{at + 1} of {list.length}</span></div>
    {#key now}<Ask q={now.q} mix={now.mix} picked={now.picked} {shown} onpick={pick} bind:head />{/key}
    <div class="after" role="status">
      {#if shown}
        <p><b>{now.picked === 0 ? "Right." : "Not right."}</b> {now.q.why}</p>
        <a class="src" href={now.q.url} onclick={(e) => { e.preventDefault(); void openLink(now.q.url); }}>{now.q.src}</a>
      {/if}
    </div>
    {#if shown}<button class="btn pri" bind:this={go} onclick={next}>{at + 1 < list.length ? "Next question" : "See how many"}</button>{/if}
  {:else}
    <div class="end">
      <h3 bind:this={head} tabindex="-1"><span class="serif-i">{right} of {list.length}</span> right</h3>
      <div class="acts">
        {#if wrong.length}<button class="btn pri" onclick={() => again(wrong.map((x) => x.q))}>{wrong.length === 1 ? "Try the wrong one again" : `Try the ${wrong.length} wrong ones again`}</button>{:else}<button class="btn" onclick={() => again(questions)}>Ask me all again</button>{/if}
        {#if onclose}<button class="btn" class:pri={!wrong.length} onclick={onclose}>Done</button>{/if}
      </div>
    </div>
  {/if}
</div>

<style>
  .quiz { scroll-margin: calc(var(--top) + 12px) 0 calc(var(--bottom, 0px) + 20px); }
  .way { display: flex; align-items: center; gap: 14px; margin-bottom: 18px; }
  .line { flex: 1; }
  .soft { font-size: 14px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .after { margin: 14px 0; }
  .after p { margin: 0 0 4px; line-height: 1.5; text-wrap: pretty; }
  .src { font-size: 14px; color: var(--accent); text-decoration: underline; text-underline-offset: 3px; }
  .btn { min-height: 44px; padding: 8px 22px; scroll-margin-bottom: calc(var(--bottom, 0px) + 24px); }
  .end { display: grid; gap: 14px; }
  .quiz :global(h3) { scroll-margin: 170px; } /* the menu and the line of the way stand above it */
  h3 { margin: 0; font-size: 21px; font-weight: 600; }
  h3 span { font-size: 46px; font-weight: 400; line-height: 1.1; }
  h3:focus-visible { outline: none; }
  .acts { display: flex; flex-wrap: wrap; gap: 10px; }
  @media (max-width: 720px) { .btn { width: 100%; } .src { display: inline-flex; align-items: center; min-height: 44px; } }
</style>
