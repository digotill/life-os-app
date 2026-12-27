<!-- One answer of Jarvis. While it is written its words rise in one after the other, a dot runs along the line, and a thing that
     was done takes the dot as its tick. An answer that was there before the page only stands. -->
<script lang="ts">
  import { calm } from "$lib/claude";
  import Built from "$lib/make/Built.svelte";
  import { onPhone } from "$lib/phone";
  import KeyLink from "$lib/ui/KeyLink.svelte";
  import { untrack } from "svelte";
  import { spring } from "$lib/projects/motion";
  import { fade, fly } from "svelte/transition";
  import { invoke } from "@tauri-apps/api/core";
  import type { Card, Turn } from "./jarvis.svelte";
  import { lines, neat, numbered, siteOf, type Bit } from "./jarvis-logic";

  let { turn, doing, onpress, onopen }: { turn: Turn; doing: string; onpress: (id: string, yes: boolean) => void; onopen: (page: string) => void } = $props();

  const live = untrack(() => !turn.done); // written while it is on the screen
  const said = $derived(numbered(lines(turn.a)));
  const LONG = 200; // after this many words the lines come in as a whole

  // When each word comes in: those of one piece one after the other, the last a third of a second after it came.
  const comes: number[] = Array(untrack(() => said.count)).fill(-1e6);
  $effect.pre(() => {
    const more = said.count - comes.length, now = performance.now(), step = Math.min(24, 330 / more);
    const from = Math.min(Math.max(now, (comes.at(-1) ?? 0) + step), now + 330 - step * more); // never before the word in front of it
    for (let i = 0; i < more; i++) comes.push(from + step * i);
  });
  function come(node: HTMLElement, n: number) {
    const wait = comes[n] - performance.now(), s = spring(900, 1);
    if (!live || !(wait > -s.duration)) return;
    if (node.tagName === "SPAN") node.style.display = "inline-block"; // only while it moves: a comma after it must not break off
    node.animate([{ opacity: 0, transform: "translateY(7px)" }, { opacity: 1, transform: "none" }], { ...s, delay: wait, fill: "backwards" }).onfinish = () => (node.style.display = "");
  }

  // ---- The dot ----
  let box = $state<HTMLElement>(), dot = $state<HTMLElement>(), end = $state<HTMLElement>(), label = $state<HTMLElement>();
  let there = false; // it has a place already
  $effect(() => {
    turn.a; doing;
    if (!dot || !box) return;
    const at = (label ?? end)?.getBoundingClientRect(), o = box.getBoundingClientRect();
    if (!at) return;
    const to = `translate(${at.left - o.left + (label ? 0 : 6)}px, ${at.top - o.top + at.height / 2 - 4.5}px)`, was = getComputedStyle(dot).transform;
    for (const a of dot.getAnimations()) a.cancel();
    dot.style.transform = to;
    if (there) dot.animate([{ transform: was }, { transform: to }], spring(200, 1));
    there = true;
  });

  function rise(node: HTMLElement) {
    if (live) node.animate([{ opacity: 0, transform: "translateY(10px) scale(0.97)" }, { opacity: 1, transform: "none" }], spring(360, 0.9));
  }
  /** The dot flies to the card and is its tick from then on. */
  function lands(node: HTMLElement, c: Card) {
    if (!live || c.state !== "done" || !dot) return;
    const a = dot.getBoundingClientRect(), b = node.getBoundingClientRect();
    if (turn.done) dot.style.visibility = "hidden"; // else it goes on with the next words
    node.animate([{ transform: `translate(${a.left + a.width / 2 - b.left - b.width / 2}px, ${a.top + a.height / 2 - b.top - b.height / 2}px) scale(${9 / 22})` }, { transform: "none" }], spring(230, 0.9));
    node.querySelector("path")!.animate([{ clipPath: "inset(0 100% 0 0)" }, { clipPath: "inset(0 0 0 0)" }], { duration: 220, delay: 260, easing: "ease-out", fill: "backwards" });
  }
  const pop = spring(260, 0.7);
  let shut = $state(""); // why a link did not open
  const browse = (url: string) => { shut = ""; invoke("open_link", { url }).catch((e) => (shut = String(e))); };
</script>

{#snippet run(bits: Bit[])}{#each bits as b}{#if b.k === "b"}<b>{@render run(b.kids)}</b>{:else if b.k === "c"}<code>{b.words[0].s}</code>{:else if b.k === "a"}<button class="web" onclick={() => browse(b.url!)}>{b.words[0].s}</button>{#if b.words[0].s !== b.url}<small>{siteOf(b.url!)}</small>{/if}{:else}{#each b.words as w}{#if live && w.n >= 0 && w.n < LONG}<span use:come={w.n}>{w.s}</span>{:else}{w.s}{/if}{/each}{/if}{/each}{/snippet}
{#snippet foot(i: number)}{#if live && i === said.lines.length - 1}<i class="end" bind:this={end}></i>{/if}{/snippet}

<div class="answer" bind:this={box} aria-busy={!turn.done}>
  {#each said.lines as l, i (i)}
    {#if l.code !== undefined}<pre class="nobar" use:come={l.first}><code>{l.code}</code></pre>{@render foot(i)}
    {:else if live && l.first >= LONG}<p class:dot={l.dot} class:strong={l.head} use:come={l.first}>{@render run(l.bits)}{@render foot(i)}</p>
    {:else}<p class:dot={l.dot} class:strong={l.head}>{@render run(l.bits)}{@render foot(i)}</p>{/if}
  {/each}
  {#if !turn.done}
    {#if doing !== "Writes" || !said.count}
      <p class="doing" role="status"><i bind:this={label}></i><span class="slot">{#key doing.replace(/[,.].*$/, "")}<span in:fly={{ y: 16, duration: 260 }} out:fly={{ y: -16, duration: 180 }}>{doing}</span>{/key}</span></p>
    {/if}
    <span class="run" bind:this={dot} out:fade={{ duration: 160 }} aria-hidden="true"><i></i></span>
  {/if}
  {#if shut}<p class="problem" role="alert">{shut}</p>{/if}
  {#if turn.problem}<p class="problem" class:calm={calm(turn.problem)}>{turn.problem}</p><KeyLink problem={turn.problem} />{/if}
  {#each turn.cards as c (c.id)}
    {#if c.state === "builds"}
    <div class="card change builds" data-tell="A tool that Jarvis builds; it stands below the box." use:rise>{#if onPhone()}<b>Going to build this</b><p>{c.after}</p>{:else}<Built wish={c.after} />{/if}</div>
    {:else}
    <div class="card change" data-tell="A change that Jarvis makes; Undo takes it back." class:asks={c.state === "asks"} use:rise>
      <b class="what">{#if !c.id.startsWith("ask")}<span class="tick" class:on={c.state === "done"} style:--pop="{Math.round(pop.duration)}ms {pop.easing}" use:lands={c} aria-hidden="true"><svg viewBox="0 0 22 22"><path d="M6.5 11.4l3 3 6-6.4" /></svg></span>{/if}{c.state === "asks" ? c.title : c.title.replace(/\?$/, "")}</b>
      {#if c.before}
        <p class="was"><span>Now</span>{c.before}</p>
        <p><span>New</span>{c.after}</p>
      {:else}<p>{c.id.startsWith("ask") ? c.after : neat(c.after)}</p>{/if}
      <div class="row">
        {#if c.state === "asks"}
          <button class="btn pri sm" onclick={() => onpress(c.id, true)}>Yes, do it</button>
          <button class="btn sm" onclick={() => onpress(c.id, false)}>No</button>
        {:else if c.state === "done"}
          <span class="soft">Done</span>
          {#if c.page}<button class="btn sm" onclick={() => onopen(c.page!)}>{c.page.startsWith("/calendar") ? "Open the day" : "Open"}</button>{/if}
          <button class="btn sm" onclick={() => onpress(c.id, false)}>Undo</button>
        {:else}<span class="soft">{{ undone: "Taken back", yes: "You said Yes", no: "Not done" }[c.state]}</span>{/if}
      </div>
    </div>
    {/if}
  {/each}
</div>

<style>
  .answer { position: relative; display: flex; flex-direction: column; gap: 7px; min-width: 0; }
  p :global(span) { max-width: 100%; }
  p { margin: 0; font-size: 18px; line-height: 1.45; overflow-wrap: anywhere; }
  p.dot { position: relative; padding-left: 18px; }
  p.dot::before { content: "•"; position: absolute; left: 4px; color: var(--accent); }
  p.strong { font-weight: 700; }
  code { font-size: 0.85em; padding: 1px 5px; border-radius: 6px; background: var(--hover); }
  pre { margin: 0; padding: 12px 16px; border-radius: 14px; background: var(--hover); font: 14.5px/1.5 ui-monospace, Consolas, monospace; tab-size: 2; overflow-x: auto; user-select: text; }
  pre code { padding: 0; background: none; font: inherit; }
  .web { display: inline; padding: 0; color: var(--accent); font: inherit; text-align: left; text-decoration: underline; text-underline-offset: 3px; overflow-wrap: anywhere; }
  small { margin-left: 0.35em; font-size: 0.78em; color: var(--ink-soft); }
  .end { display: inline-block; width: 0; height: 1em; vertical-align: middle; }
  p.doing { display: flex; align-items: center; gap: 9px; color: var(--ink-soft); font-size: 16px; }
  .doing i { flex: none; width: 9px; height: 9px; }
  .slot { display: grid; }
  .slot > span { grid-area: 1 / 1; }
  .run { position: absolute; left: 0; top: 0; width: 9px; height: 9px; pointer-events: none; }
  .run i { display: block; width: 100%; height: 100%; border-radius: 99px; background: var(--accent); animation: beat 900ms ease-in-out 60 alternate; }
  @keyframes beat { to { opacity: 0.55; transform: scale(1.45); } }
  p.problem { font-size: 15.5px; }
  p.problem.calm { color: var(--ink-soft); }
  .change { display: grid; grid-template-columns: minmax(0, 1fr); overflow-wrap: anywhere; gap: 6px; padding: 12px 16px; justify-self: start; align-self: flex-start; min-width: min(260px, 100%); max-width: 100%; }
  .change:is(.asks, .builds) { border-color: var(--accent); }
  .change p { white-space: pre-wrap; font-size: 16px; }
  .change p span { display: inline-block; min-width: 40px; margin-right: 8px; font-size: 12px; color: var(--ink-soft); }
  .change p.was { color: var(--ink-soft); }
  .what { display: flex; align-items: flex-start; gap: 9px; }
  /* The ring of a to-do that is not done yet; the full circle grows over it. */
  .tick { position: relative; flex: none; width: 22px; height: 22px; border-radius: 99px; box-shadow: inset 0 0 0 1.5px var(--card-line); }
  .tick::before { content: ""; position: absolute; inset: 0; border-radius: inherit; background: var(--accent); transform: scale(0); transition: transform var(--pop); }
  .tick.on::before { transform: none; }
  .tick svg { position: relative; display: block; width: 22px; fill: none; stroke: var(--accent-ink); stroke-width: 2.2; stroke-linecap: round; stroke-linejoin: round; }
  .tick path { clip-path: inset(0 100% 0 0); transition: clip-path 160ms var(--ease-out); }
  .tick.on path { clip-path: inset(0 0 0 0); transition: clip-path 220ms ease-out 140ms; }
  .row { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .soft { color: var(--ink-soft); }
  @media (max-width: 720px) { .row .btn { min-height: 44px; } }
</style>
