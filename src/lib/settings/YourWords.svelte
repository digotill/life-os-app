<!-- "Your words" on Settings: one list. A word alone is right: no red line, and a name is favoured in speech. Beside it stands what he
     types for it, and what speech hears in its place. Inside they are apart (dictation/words.rs), so one never changes the other. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { tick, untrack } from "svelte";
  import Row from "$lib/settings/Row.svelte";
  import { hold } from "$lib/mind/autosave";
  import { saving, takeFocus } from "$lib/run";
  import { Sure } from "$lib/sure.svelte";
  import { readHis } from "$lib/typing/spelling";
  import { lastWords, matchWords, shownForms, split, yourWords, type Lists, type Mine } from "$lib/settings/words-logic";

  /** `speech`: dictation is on, so what it wrote last can be corrected here. */
  let { onerror, speech = false }: { onerror: (e: unknown) => void; speech?: boolean } = $props();
  const sure = new Sure(); // asks twice before it goes
  let w = $state.raw<Lists | null>(null);
  const none = () => ({ word: "", typed: "", heard: "" });
  let add = $state(none()), draft = $state(none());
  let editing = $state<string | null>(null); // the word whose row is open
  let busy = $state(false), wrong = $state(""), q = $state("");
  const all = $derived(yourWords(w));
  const found = $derived(new Set(matchWords(all, q)));
  const shown = $derived(all.filter((m) => found.has(m) || m.word === editing)); // the open one stays, whatever the search says
  let list = $state<HTMLElement>();

  async function run(cmd: string, args: Record<string, unknown> = {}, bad = onerror) {
    busy = true;
    try {
      const now = invoke<Lists>(cmd, args);
      w = await (cmd === "dict_words" ? now : saving(now));
      if (cmd !== "dict_words") { bad(""); readHis(true); } // the fields of this window know it at once
      return true;
    } catch (e) { bad(e); return false; } finally { busy = false; }
  }
  $effect(() => {
    untrack(() => run("dict_words"));
    const focus = () => run("dict_words"); // back from a dictation, or changed by hand or on the other computer
    window.addEventListener("focus", focus);
    return () => window.removeEventListener("focus", focus);
  });

  const parts = (f: typeof add) => ({ word: f.word, typed: split(f.typed), heard: split(f.heard).join("|") });
  const here = (e: unknown) => (wrong = String(e)); // beside the fields: his words stay in them
  async function put(e: SubmitEvent) {
    e.preventDefault();
    if (busy || !add.word.trim()) return;
    const was = add;
    add = none(); // empty at once, so a second Enter adds nothing
    if (!(await run("dict_mine_set", { old: null, ...parts(was) }, here))) add = was;
  }

  const rowOf = (word: string) => [...(list?.children ?? [])].find((li) => (li as HTMLElement).dataset.word === word);
  const of = (m: Mine) => ({ word: m.word, typed: m.typed.join(", "), heard: m.heard.join(", ") });
  function edit(m: Mine) { draft = of(m); editing = m.word; wrong = ""; }
  /** The open row, saved. It stays open when that failed, with his words. */
  async function keep(): Promise<boolean> {
    const old = editing, m = all.find((x) => x.word === old);
    if (old === null || busy) return !busy;
    if (!m || (["word", "typed", "heard"] as const).every((k) => draft[k].trim() === of(m)[k])) { editing = null; return true; }
    if (!(await run("dict_mine_set", { old, ...parts(draft) }, here))) return false;
    if (editing === old) editing = null;
    return true;
  }
  $effect(() => { if (editing !== null) return hold(keep); });
  async function close(save: boolean) {
    const word = save ? draft.word.trim() : (editing ?? "");
    if (save) { if (!(await keep())) return; } else { editing = null; wrong = ""; }
    await tick();
    rowOf(word)?.querySelector<HTMLElement>("button")?.focus();
  }
  const left = (e: FocusEvent) => { if (!(e.currentTarget as HTMLElement).contains(e.relatedTarget as Node | null)) keep(); };
  const remove = (m: Mine) => sure.hit(m.word, () => run("dict_mine_remove", { word: m.word }));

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

{#snippet fields(f: typeof add, names: string[], hints: string[])}
  <input class="field" aria-label={names[0]} placeholder={hints[0]} maxlength="80" autocomplete="off" spellcheck="false" bind:value={f.word} use:takeFocus={f === draft} />
  <input class="field" aria-label={names[1]} placeholder={hints[1]} maxlength="200" autocomplete="off" spellcheck="false" bind:value={f.typed} />
  <input class="field" aria-label={names[2]} placeholder={hints[2]} maxlength="400" autocomplete="off" spellcheck="false" bind:value={f.heard} />
{/snippet}

<Row label="Your words" help="No red line under these. Add what you type or what it hears too, and it becomes your word. Put a comma between two.">
  {#snippet detail()}
    <form class="line new" onsubmit={put}>
      {@render fields(add, ["Your word", "When I type, may stay empty", "When it hears, may stay empty"], ["A word or name", "When I type", "When it hears"])}
      <button class="btn sm pri" disabled={busy || !add.word.trim()}>Add</button>
    </form>
    {#if wrong}<p class="wrong" role="alert">{wrong}</p>{/if}
    {#if all.length > 12}<input class="field find" type="search" aria-label="Search your words" placeholder="Search {all.length} words" bind:value={q} />{/if}
    {#if all.length}
      <ul class="scrolls" bind:this={list}>
        {#each shown as m (m.word)}
          <li data-word={m.word}>
            {#if editing === m.word}
              <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
              <form class="line" onsubmit={(e) => { e.preventDefault(); close(true); }} onfocusout={left} onkeydown={(e) => { if (e.key === "Escape") { e.stopPropagation(); close(false); } }}>
                {@render fields(draft, [`Word of ${m.word}`, `When I type, for ${m.word}`, `When it hears, for ${m.word}`], ["A word or name", "When I type", "When it hears"])}
                <button class="btn sm pri" disabled={busy || !draft.word.trim()}>Save</button>
              </form>
            {:else}
              <div class="line">
                <button class="word" aria-label="Change {m.word}" onclick={() => edit(m)}>
                  <b>{m.word}</b><span>{#if m.typed.length}<i>type</i> {m.typed.join(", ")}{/if}</span><span>{#if m.heard.length}<i>hear</i> {shownForms(m.heard).join(", ")}{/if}</span>
                </button>
                <button class="btn sm" aria-label={sure.key === m.word ? `Confirm: remove ${m.word}` : `Remove ${m.word}`} onclick={() => remove(m)} onblur={() => sure.key === m.word && (sure.key = "")}>{sure.key === m.word ? "Sure?" : "Remove"}</button>
              </div>
            {/if}
          </li>
        {:else}
          <li class="none">No word has these letters.</li>
        {/each}
      </ul>
    {/if}
  {/snippet}
</Row>

{#if speech}
  <Row label="Fix last dictation" help="Press a wrong word and type what you said.">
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
  /* One line, open or not: the same columns and the same height, so nothing moves when a word opens. */
  .line { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr) minmax(0, 1.4fr) 84px; align-items: center; gap: 8px; min-height: 44px; }
  .new { margin-top: 10px; }
  .find { width: 100%; margin-top: 4px; }
  input::placeholder { color: var(--ink-soft); opacity: 1; }
  ul { max-height: 352px; margin: 8px 0 0; padding: 0; overflow-y: auto; list-style: none; --edge: 28px; }
  li + li { border-top: 1px solid var(--card-line); }
  .word { position: relative; isolation: isolate; grid-column: 1 / 4; display: grid; grid-template-columns: subgrid; align-items: center; min-height: 44px; padding: 4px 0; font-size: 14px; text-align: left; color: var(--ink-soft); overflow-wrap: anywhere; }
  .word::before { content: ""; position: absolute; z-index: -1; inset: 3px 0 3px -10px; border-radius: 10px; }
  .word b { color: var(--ink); font-weight: 600; }
  .word i { font-style: normal; font-size: 12px; color: var(--ink-faint); }
  @media (hover: hover) and (pointer: fine) { .word:hover::before { background: var(--hover); } }
  ul { padding-left: 10px; margin-left: -10px; }
  .btn { justify-content: center; }
  .wrong { margin: 6px 0 0; font-size: 13px; color: var(--bad); }
  .none { margin: 8px 0 0; font-size: 13px; color: var(--ink-soft); }
  .said { display: flex; flex-wrap: wrap; gap: 6px; margin-top: 10px; }
  .chip { min-height: 32px; padding: 2px 12px; border-radius: 999px; font-size: 13.5px; font-weight: 600; background: var(--card-2); color: var(--ink-soft); transition: background-color 150ms var(--ease-out), color 150ms var(--ease-out), transform 120ms var(--ease-out); }
  .chip[aria-pressed="true"] { background: var(--accent-tint); color: var(--accent); }
  .chip:active { transform: scale(0.96); }
  @media (hover: hover) and (pointer: fine) { .chip[aria-pressed="false"]:hover { background: var(--hover); color: var(--ink); } }
  .ask { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; min-height: 44px; margin-top: 8px; font-size: 14px; }
  .ask input { flex: 0 1 240px; }
  .yes { overflow-wrap: anywhere; }
</style>
