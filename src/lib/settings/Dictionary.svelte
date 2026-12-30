<!-- The Dictionary of PC > Settings: the words that are right, in fields and in speech, and nothing but the words. A press takes one out with
     all it has, Undo brings all of it back. What one typed or what was heard for a word still counts and stands in words.txt (dictation/words.rs).
     Under it, the last dictation: a wrong word put right there goes into the Dictionary too. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { tick, untrack } from "svelte";
  import Row from "$lib/settings/Row.svelte";
  import { saving, takeFocus } from "$lib/run";
  import { near } from "$lib/media/near";
  import { offerBack, undo } from "$lib/undo.svelte";
  import { readHis } from "$lib/typing/spelling";
  import { dictionary, lastWords, linesOf, type Line, type Lists } from "$lib/settings/words-logic";

  /** `speech`: dictation is on, so what it wrote last can be corrected here. */
  let { onerror, speech = false }: { onerror: (e: unknown) => void; speech?: boolean } = $props();
  const STEP = 120;
  let w = $state.raw<Lists | null>(null);
  let add = $state(""), busy = $state(false), wrong = $state("");
  let going = $state.raw<string[]>([]); // pressed, and not out of the file yet
  let most = $state(STEP); // so many are built, more as the end comes near
  let list = $state<HTMLElement>();
  const all = $derived(dictionary(w).filter((x) => !going.includes(x)));

  function take(now: Lists) { w = now; onerror(""); readHis(true); } // the fields of this window know it at once
  async function run(cmd: string, args: Record<string, unknown> = {}, bad = onerror) {
    busy = true;
    try {
      const now = invoke<Lists>(cmd, args);
      if (cmd === "dict_words") w = await now; else take(await saving(now));
      return true;
    } catch (e) { bad(e); return false; } finally { busy = false; }
  }
  $effect(() => {
    untrack(() => run("dict_words"));
    const focus = () => run("dict_words"); // back from a dictation, or changed by hand or on the other computer
    window.addEventListener("focus", focus);
    return () => window.removeEventListener("focus", focus);
  });

  async function put(e: SubmitEvent) {
    e.preventDefault();
    const word = add.trim();
    if (busy || !word) return;
    add = wrong = ""; // empty at once, so a second Enter adds nothing
    if (!(await run("dict_mine_set", { old: null, word, typed: [], heard: "" }, (e) => (wrong = String(e))))) { add = word; return; }
    most = Math.max(most, all.indexOf(word) + 1);
    await tick();
    [...(list?.querySelectorAll<HTMLElement>("[data-word]") ?? [])].find((x) => x.dataset.word === word)?.scrollIntoView({ block: "nearest" });
  }

  // ---- A press takes a word out. Some in a row have one Undo, or only the last could come back. ----
  let out: { word: string; lines: Line[] }[] = [];
  const back = async () => { take(await saving(invoke<Lists>("dict_mine_back", { lines: out.flatMap((x) => x.lines) }))); };
  async function remove(word: string, e: MouseEvent) {
    if (e.detail > 1 || going.includes(word)) return; // the second press of a double click meets the next word
    const lines = linesOf(w, word);
    going = [...going, word];
    try {
      take(await saving(invoke<Lists>("dict_mine_remove", { word })));
      out = [...(undo.key && undo.back === back ? out : []), { word, lines }];
      offerBack("Removed", out.length > 1 ? `${out.length} words` : word, back);
    } catch (x) { onerror(x); }
    going = going.filter((x) => x !== word);
  }

  // ---- The last dictation ----
  let picked = $state(""), meant = $state("");
  let asking = $state(false); // the right word is typed: it is learned only after Yes
  const said = $derived(speech ? lastWords(w?.last ?? "") : []);
  function pick(x: string) { picked = meant = picked === x ? "" : x; asking = false; }
  async function learn() {
    if (await run("dict_learn", { heard: picked, written: meant })) picked = meant = "";
    asking = false;
  }
</script>

<div class="book">
  <p>Right when you type and when you talk. Press one to take it out.</p>
  {#if all.length}
    <ul class="scrolls" bind:this={list}>
      {#each all.slice(0, most) as x (x)}
        <li><button class="chip" data-word={x} aria-label="Remove {x}" onclick={(e) => remove(x, e)}>{x}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 5l6 6M11 5l-6 6" /></svg></button></li>
      {/each}
      {#if all.length > most}{#key most}<li class="more" use:near={() => (most += STEP)}></li>{/key}{/if}
    </ul>
  {/if}
  <form onsubmit={put}>
    <input class="field" aria-label="New word" placeholder="Add a word" maxlength="60" autocomplete="off" spellcheck="false" bind:value={add} />
    <button class="btn sm pri" disabled={busy || !add.trim()}>Add</button>
  </form>
  {#if wrong}<p class="wrong" role="alert">{wrong}</p>{/if}
</div>

{#if speech}
  <Row label="Fix the last dictation" help="Press a wrong word and type what you said. It goes into the Dictionary.">
    {#snippet detail()}
      {#if said.length}
        <div class="said" role="group" aria-label="Words of the last dictation">
          {#each said as x (x)}<button class="chip" aria-pressed={picked === x} onclick={() => pick(x)}>{x}</button>{/each}
        </div>
        {#if picked && asking}
          <div class="ask" role="group" aria-label="Learn this word?">
            <span class="yes">Always write <b>{meant.trim()}</b> when it hears “{picked}”?</span>
            <button class="btn sm pri" use:takeFocus disabled={busy} onclick={learn}>Learn it</button>
            <button class="btn sm" disabled={busy} onclick={() => (picked = meant = "")}>Leave it</button>
          </div>
        {:else if picked}
          <form class="ask" onsubmit={(e) => { e.preventDefault(); asking = true; }}>
            <span>{picked} →</span>
            <input class="field" aria-label="Should be" placeholder="Should be" bind:value={meant} />
            <button class="btn sm pri" disabled={busy || !meant.trim() || meant.trim().toLowerCase() === picked.toLowerCase()}>Add</button>
          </form>
        {/if}
      {:else}
        <p class="none">Nothing dictated yet. Hold Alt + Space and talk, then come back.</p>
      {/if}
    {/snippet}
  </Row>
{/if}

<style>
  .said { display: flex; flex-wrap: wrap; gap: 6px; margin-top: 10px; }
  .chip { min-height: 32px; padding: 2px 12px; border-radius: 999px; font-size: 13.5px; font-weight: 600; background: var(--card-2); color: var(--ink-soft); transition: background-color 150ms var(--ease-out), color 150ms var(--ease-out), transform 120ms var(--ease-out); }
  .chip[aria-pressed="true"] { background: var(--accent-tint); color: var(--accent); }
  .chip:active { transform: scale(0.96); }
  @media (hover: hover) and (pointer: fine) { .chip[aria-pressed="false"]:hover { background: var(--hover); color: var(--ink); } }
  .book { padding: 4px 0 14px; }
  .book p { margin: 0; font-size: 13px; color: var(--ink-soft); }
  .book .wrong { margin-top: 6px; color: var(--bad); }
  .none { margin: 8px 0 0; font-size: 13px; color: var(--ink-soft); }
  ul { display: flex; flex-wrap: wrap; gap: 6px; max-height: 300px; margin: 10px 0 0; padding: 0; overflow-y: auto; list-style: none; --edge: 28px; }
  li .chip { display: inline-flex; align-items: center; gap: 6px; padding-right: 9px; color: var(--ink); overflow-wrap: anywhere; text-align: left; }
  svg { flex: none; width: 12px; height: 12px; fill: none; stroke: var(--ink-faint); stroke-width: 1.8; stroke-linecap: round; }
  .more { width: 1px; height: 1px; }
  form { display: flex; gap: 8px; margin-top: 12px; }
  .book .field { flex: 0 1 240px; min-width: 0; }
  .btn { justify-content: center; }
  @media (hover: hover) and (pointer: fine) { li .chip:hover { background: var(--hover); } li .chip:hover svg { stroke: var(--bad); } }
  @media (max-width: 720px) { .chip, form .btn { min-height: 44px; } }
  .ask { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; min-height: 44px; margin-top: 8px; font-size: 14px; }
  .ask input { flex: 0 1 240px; }
  .yes { overflow-wrap: anywhere; }
</style>
