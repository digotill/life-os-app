<!-- One recipe, whole: its picture, what it needs and what of it is at home, and how to make it. Started, it leads through: collect the
     ingredients, then a step at a time, each with Done, and with a timer beside it where the step names a time. The screen stays on then. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { phone } from "$lib/phone";
  import { whileShown } from "$lib/shell/keep.svelte";
  import { stayAwake } from "./awake";
  import CookTimer from "./CookTimer.svelte";
  import HandsFree from "./HandsFree.svelte";
  import { cooking, goTo, going, startTimer } from "./cooking.svelte";
  import { atHome, missing, sameKey, timesIn, type Grocery } from "./meals-logic";
  import { proteinText } from "./protein";
  import Tick from "./Tick.svelte";
  import type { Recipe } from "./wellbeing";

  type Shown = Pick<Recipe, "name" | "tags" | "time" | "serves" | "ingredients" | "method" | "source">;
  let { r, file = "", why = "", food, list, problem = "", onbuy, ondone, pic, acts }: {
    r: Shown; /** an own recipe can be started */ file?: string; why?: string; food: Grocery[]; list: Grocery[]; problem?: string;
    onbuy: (items: { text: string; aisle: string }[], /** a press on its word, with Undo */ one?: boolean) => Promise<boolean>; /** the last step is done: this ends the cooking */ ondone?: () => void;
    pic: Snippet; /** the buttons in its head; `start` begins, or goes to the step he is at */ acts: Snippet<[{ start: () => void; on: boolean }]>;
  } = $props();

  // ---- What it needs ----
  let all = $state(false); // "Buy it all the same", for one who does not write down what is in the house
  const needs = $derived(new Set(missing(r, atHome(food)).map((i) => sameKey(i.text))));
  const onList = $derived(new Set(list.filter((g) => !g.done).map((g) => sameKey(g.text)))), bought = $derived(new Set(list.filter((g) => g.done).map((g) => sameKey(g.text))));
  const rows = $derived(r.ingredients.map((i) => { const k = sameKey(i.text); return { ...i, needed: needs.has(k) && !bought.has(k), listed: onList.has(k), got: needs.has(k) && bought.has(k) }; }));
  const buy = $derived(rows.filter((x) => !x.listed && (all || x.needed)));
  let note = $state("");
  async function add() {
    const n = buy.length;
    if (await onbuy(buy.map(({ text, aisle }) => ({ text, aisle })))) note = `${n} ${n === 1 ? "thing is" : "things are"} on your list now.`;
  }

  // ---- Making it ----
  const now = $derived(file ? going(file) : undefined), last = $derived(r.method.length);
  const at = $derived(now ? Math.min(now.at, last) : -1); // the file may have lost a step meanwhile
  const pieces = $derived(r.method.map((m) => timesIn(m)));
  let steps = $state<HTMLElement>(), watched = $state(false), awake = $state(true);
  const timers = $derived(cooking.timers.filter((t) => t.file === file)), loose = $derived(timers.filter((t) => !t.step || !now || t.step > last));
  whileShown(() => {
    if (!now) return;
    watched = true;
    const end = stayAwake((on) => (awake = on));
    return () => { watched = false; end(); };
  });
  const see = () => requestAnimationFrame(() => steps?.querySelector('[aria-current="step"]')?.scrollIntoView({ block: "nearest", behavior: "smooth" }));
  function start() { if (!now) goTo(file, rows.length ? 0 : 1, []); see(); }
  function done(i: number) {
    if (i < last) { goTo(file, i + 1); return see(); }
    large = false;
    ondone?.();
  }
  let large = $state(false); // one large step, that also listens
  const count = $derived(rows.length ? 0 : 1);
  const has = (text: string) => !!now?.got.includes(text);
  const take = (text: string) => goTo(file, now!.at, has(text) ? now!.got.filter((g) => g !== text) : [...now!.got, text]);
  const host = $derived(r.source ? r.source.replace(/^https?:\/\/(www\.)?/, "").split("/")[0] : "");
  const facts = $derived([r.time ? `${r.time} minutes` : "", r.serves ? `for ${r.serves}` : "", proteinText(r), ...r.tags].filter(Boolean).join(", "));
</script>

{#snippet plus()}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3.5v9M3.5 8h9" /></svg>{/snippet}
{#snippet bell()}<svg viewBox="0 0 16 16" aria-hidden="true"><circle cx="8" cy="9" r="5" /><path d="M8 6.4V9l1.8 1.2M6.4 1.8h3.2" /></svg>{/snippet}

<article class="recipe" aria-label={r.name} data-watched={watched ? "" : undefined}>
  <header class="top art-host" data-file={file || undefined}>
    <div class="cov" data-pic>{@render pic()}</div>
    <div class="say">
      {#if facts}<p class="label">{facts}</p>{/if}
      <h2 class="serif-i">{r.name}</h2>
      {#if why}<p class="why">{why}</p>{/if}
      <div class="acts">{@render acts({ start, on: !!now })}</div>
      {#if problem}<p class="why" role="alert">Not saved. {problem}</p>{/if}
    </div>
  </header>
  <div class="cols">
    <section class="card need">
      <h3>What it needs{#if now && at === 0 && rows.length}<span>{rows.filter((x) => has(x.text)).length} of {rows.length}</span>{/if}</h3>
      <ul>{#each rows as x}<li>{#if now && at === 0}<Tick done={has(x.text)} label={x.text} ontoggle={() => take(x.text)} />{:else}<span>{x.text}</span>{/if}{#if x.listed || x.got}<i>{x.listed ? "on your list" : "bought"}</i>{:else}{@const word = x.needed ? "missing" : "you have it"}<button class="onto" class:miss={x.needed} aria-label="{x.text}, {word}. Put it on my list" onclick={() => { note = ""; onbuy([{ text: x.text, aisle: x.aisle }], true); }}>{@render plus()}{word}</button>{/if}</li>{:else}<li>No ingredients yet.</li>{/each}</ul>
      {#if buy.length}<button class="btn sm" onclick={add}>{all ? "Put all on my list" : `Put ${buy.length} on my list`}</button>
      {:else if rows.some((x) => !x.listed)}<button class="plain" onclick={() => (all = true)}>Buy it all the same</button>{/if}
      {#if note}<p class="soft" role="status">{note}</p>{/if}
    </section>
    <section class="card how" bind:this={steps}>
      <h3>How to make it<span>{now && at ? `Step ${at} of ${last}` : ""}{#if file && last}<button class="btn sm" aria-haspopup="dialog" onclick={() => { start(); large = true; }}>Hands free</button>{/if}</span></h3>
      {#each loose as t (t.id)}<div class="timer"><CookTimer {t} /></div>{/each}
      <ol class:going={now}>
        {#if now && rows.length}
          <li class:past={at > 0} aria-current={at === 0 ? "step" : undefined}>
            <button class="n" aria-label="Go to: collect the ingredients" onclick={() => goTo(file, 0)}>{#if at > 0}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 8.5l2.6 2.5L12 5.5" /></svg>{:else}0{/if}</button>
            <div class="what"><p>Collect the ingredients.</p>{#if at === 0}<div class="do"><button class="btn pri" onclick={() => done(0)}>Done</button></div>{/if}</div>
          </li>
        {/if}
        {#each pieces as p, k}
          {@const i = k + 1}
          <li class:past={now && i < at} aria-current={now && at === i ? "step" : undefined}>
            {#if now}<button class="n" aria-label="Go to step {i}" onclick={() => goTo(file, i)}>{#if i < at}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 8.5l2.6 2.5L12 5.5" /></svg>{:else}{i}{/if}</button>{:else}<span class="n">{i}</span>{/if}
            <div class="what">
              <p>{#each p as x}{#if x.secs}<strong>{x.text}</strong>{:else}{x.text}{/if}{/each}</p>
              {#if now && at === i}
                <div class="do">
                  <button class="btn pri" onclick={() => done(i)}>{i === last ? "Finish" : "Done"}</button>
                  {#each p.filter((x) => x.secs) as x}<button class="btn time" onclick={() => startTimer(file, r.name, x.text, x.secs, i)}>{@render bell()}Start {x.text}</button>{/each}
                </div>
              {/if}
              {#if now}{#each timers.filter((t) => t.step === i) as t (t.id)}<div class="timer"><CookTimer {t} /></div>{/each}{/if}
            </div>
          </li>
        {:else}<li><div class="what"><p>No steps yet.</p></div></li>{/each}
      </ol>
      {#if now}<p class="soft end">{awake ? "The screen stays on." : phone.current ? "The screen may turn off by itself." : ""}<button class="plain" onclick={() => goTo(file, undefined)}>Stop cooking</button></p>{/if}
      {#if host}<p class="soft">From <a href={r.source} target="_blank" rel="noreferrer">{host}</a></p>{/if}
    </section>
  </div>
</article>
{#if large && now}
  <HandsFree name={r.name} {at} {last} step={at ? pieces[at - 1] : []} needs={rows.map((x) => x.text)} {timers} onnext={() => done(at)} onback={at > count ? () => goTo(file, at - 1) : undefined}
    ontimer={(x) => startTimer(file, r.name, x.text, x.secs, at)} onclose={() => (large = false)} />
{/if}

<style>
  .recipe { display: grid; gap: 14px; container: recipe / inline-size; }
  .top { position: relative; display: flex; align-items: flex-end; min-height: clamp(250px, 38vh, 400px); border-radius: 22px; overflow: hidden; }
  .cov { position: absolute; inset: 0; overflow: hidden; }
  .cov :global(.paper > svg) { translate: 24% 0; overflow: visible; } /* a drawing stands beside the words, not under them */
  .say { position: relative; min-width: 0; max-width: calc(100% - 36px); margin: 18px; padding: 16px 22px 18px; border-radius: 20px; background: rgb(28 22 18 / 0.8); color: #fbf5ec; text-shadow: none; }
  .label { margin: 0; font-size: 15px; font-weight: 700; color: #f0cf8e; overflow-wrap: anywhere; }
  h2 { margin: 2px 0 12px; font-size: clamp(32px, 3.2vw, 48px); font-weight: 400; line-height: 1.08; letter-spacing: -0.01em; overflow-wrap: anywhere; }
  .why { margin: -4px 0 12px; font-size: 15.5px; line-height: 1.4; }
  .acts { display: flex; flex-wrap: wrap; gap: 8px; }
  .acts :global(.btn:not(.pri)) { background: rgb(255 255 255 / 0.14); border-color: transparent; color: inherit; box-shadow: none; backdrop-filter: none; }
  .cols { display: grid; grid-template-columns: minmax(0, 2fr) minmax(0, 3fr); align-items: start; gap: 14px; }
  .card { min-width: 0; padding: 18px 22px 18px; }
  h3 { display: flex; align-items: baseline; justify-content: space-between; gap: 10px; margin: 0 0 8px; font-size: 18px; font-weight: 700; }
  h3 span { display: flex; align-items: center; gap: 12px; font-size: 14px; font-weight: 400; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  ul, ol { margin: 0 0 12px; padding: 0; list-style: none; overflow-wrap: anywhere; }
  ul li { display: flex; align-items: center; justify-content: space-between; gap: 14px; min-height: 42px; border-bottom: 1px solid var(--card-line); }
  ul li > span { min-width: 0; padding: 6px 0; }
  ul i { flex: none; font-size: 14px; font-style: normal; color: var(--ink-soft); }
  .onto { flex: none; display: inline-flex; align-items: center; gap: 5px; min-height: 32px; margin-right: -9px; padding: 2px 9px; border-radius: 999px; font-size: 14px; color: var(--ink-soft); transition: transform 160ms var(--ease-out); }
  .onto svg { width: 12px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  .onto:active { transform: scale(0.96); }
  ul .miss { color: var(--accent); font-weight: 600; }
  ol li { display: grid; grid-template-columns: 38px minmax(0, 1fr); gap: 0 10px; padding: 8px 0; border-radius: 16px; }
  .n { display: grid; place-items: center; width: 32px; height: 32px; margin-left: 2px; border-radius: 50%; font-family: var(--serif); font-size-adjust: none; font-style: italic; font-size: 22px; line-height: 1; color: var(--accent); }
  .n svg { width: 17px; fill: none; stroke: currentColor; stroke-width: 2.2; stroke-linecap: round; stroke-linejoin: round; }
  .what { min-width: 0; }
  .what p { margin: 0; padding-top: 4px; font-size: 16.5px; line-height: 1.45; transition: color 200ms var(--ease-out); }
  .what strong { font-weight: 700; }
  .going li { padding: 10px 12px 10px 4px; }
  .going [aria-current] { background: var(--accent-tint); }
  .going [aria-current] .what p { font-size: 20px; font-weight: 600; line-height: 1.35; padding-top: 2px; }
  .going .past .what p { color: var(--ink-faint); }
  .do { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 12px; }
  .time svg { width: 17px; height: 17px; fill: none; stroke: currentColor; stroke-width: 1.6; stroke-linecap: round; stroke-linejoin: round; }
  .timer { margin-top: 10px; }
  .soft { display: flex; flex-wrap: wrap; align-items: center; gap: 4px 14px; margin: 8px 0 0; font-size: 14px; color: var(--ink-soft); }
  .soft a { color: inherit; }
  .plain { min-height: 32px; padding: 0; font-size: 14px; color: var(--ink-soft); text-decoration: underline; text-decoration-thickness: 1px; text-underline-offset: 3px; }
  @container recipe (max-width: 640px) { .cols { grid-template-columns: minmax(0, 1fr); } }
  @media (hover: hover) and (pointer: fine) { :is(button.n, .onto):hover { background: var(--hover); } }
  @media (max-width: 720px) {
    .recipe, .cols { gap: 10px; }
    .top { min-height: 300px; }
    .cov :global(.paper > svg) { translate: none; }
    .say { max-width: none; margin: 10px; padding: 12px 16px 14px; }
    .card { padding: 14px 16px; }
    .plain, .onto, .acts :global(.btn), .btn { min-height: 44px; }
    button.n { position: relative; }
    button.n::after { content: ""; position: absolute; inset: -6px; }
  }
</style>
