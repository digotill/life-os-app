<!-- "Ask Jarvis": a small button at the corner of a page that told what it shows (helper.svelte.ts), and the panel it opens. He gets the open
     lesson with the question and answers from the course first. The talk (talk.svelte.ts) is in the same panel, on every page with Ctrl+Shift+J. -->
<script lang="ts">
  import { fade } from "svelte/transition";
  import { invoke } from "@tauri-apps/api/core";
  import { goto } from "$app/navigation";
  import { calm, NO_KEY } from "$lib/claude";
  import { AREAS } from "$lib/nav";
  import { prefs } from "$lib/prefs.svelte";
  import { isOff } from "$lib/prefs-logic";
  import { ear as dump } from "./dump-ear.svelte";
  import KeyLink from "$lib/ui/KeyLink.svelte";
  import { lift, pop } from "$lib/ui/pop";
  import Answer from "./Answer.svelte";
  import { about, ask, helper, hide, home, marked, mine, show, speak } from "./helper.svelte";
  import { busy, jarvis, press, stop } from "./jarvis.svelte";
  import { waiting } from "./jarvis-logic";
  import { end, press as cut, talk } from "./talk.svelte";

  let { path }: { path: string } = $props();

  const here = $derived(helper.abouts[path]);
  const off = $derived(isOff(AREAS, prefs.hidden, "/jarvis"));
  // Another page, or the lesson is shut: a talk goes on, the rest is over. On the page of Jarvis the panel is the talk alone.
  $effect(() => { if (helper.on && !talk.step && (helper.at !== path || (helper.had && !about()) || (home() && !talk.problem))) hide(); });

  let key = $state(true), field = $state<HTMLTextAreaElement>(), box = $state<HTMLElement>(), words = $state(""), mark = $state(""), button = $state<HTMLElement>();
  $effect(() => {
    if (!helper.on) return;
    invoke<{ on: boolean }>("claude_key").then((k) => { key = k.on; if (!k.on) void end(); }, () => {});
  });
  const turns = $derived(home() || !mine() ? [] : (jarvis.chat?.turns ?? []));
  const waits = $derived(jarvis.sending && !home() ? jarvis.asking : "");
  const problem = $derived(talk.problem || (mine() || jarvis.sending || jarvis.error ? jarvis.error : "") || (jarvis.offline ? "You are offline, so Jarvis cannot answer." : ""));
  /** An answer is being written somewhere else. */
  const taken = $derived(busy() && !mine() && !jarvis.sending);

  function open() { mark = marked(); jarvis.error = jarvis.offline = ""; void show(path); requestAnimationFrame(() => field?.focus({ preventScroll: true })); }
  const shut = () => { hide(); button?.focus({ preventScroll: true }); };
  async function say(q: string) {
    if (!q.trim() || busy()) return;
    const m = mark, all = m ? `${q.trim()}\n"${m}"` : q.trim(), draft = jarvis.draft;
    words = mark = "";
    await ask(all);
    // It did not go out: the question stands in this field again, and not in the box of the page Jarvis.
    if (jarvis.offline !== all && (jarvis.draft === draft || !jarvis.draft.startsWith(all))) return;
    jarvis.draft = draft;
    words ||= q.trim(); mark ||= m;
  }
  const keys = (e: KeyboardEvent) => { if (e.key === "Enter" && !e.shiftKey && !e.isComposing) { e.preventDefault(); say(words); } };
  function escape(e: KeyboardEvent) {
    if (e.key !== "Escape" || e.defaultPrevented || !helper.on) return;
    e.preventDefault(); // one thing at a time, and never the lesson behind it
    e.stopPropagation();
    if (talk.step && !home()) void end(); else shut();
  }
  // The answer is followed until one scrolls up.
  let stick = true;
  const scrolled = () => { if (box) stick = box.scrollHeight - box.scrollTop - box.clientHeight < 60; };
  $effect(() => { turns.at(-1)?.a; turns.length; turns.at(-1)?.done; turns.at(-1)?.cards.length; waits; if (box && stick) box.scrollTop = box.scrollHeight; });
  let now = $state(0);
  $effect(() => { if (!busy()) return; now = Date.now(); const t = setInterval(() => (now = Date.now()), 1000); return () => clearInterval(t); });
  const secs = (from: number) => Math.max(0, Math.round((now - from) / 1000));

  const STEPS = { hears: "I am listening", writes: "Writing", thinks: "Thinking", speaks: "Speaking", "": "" };
  const DOES = { hears: "Done", writes: "", thinks: "Stop", speaks: "Stop", "": "" };
</script>

<svelte:window onkeydowncapture={escape} />

{#snippet wave()}<svg viewBox="0 0 20 20" aria-hidden="true"><path d="M3.5 8.5v3M7 5.5v9M10.5 3v14M14 6.5v7M17 8.5v3" /></svg>{/snippet}

{#if here && !off && !helper.on}
  <button class="ask float" class:up={dump.on} bind:this={button} transition:lift onmousedown={(e) => e.preventDefault()} onclick={open}>
    <svg viewBox="0 0 20 20" aria-hidden="true"><path d="M10 3.2c4 0 7.2 2.6 7.2 6s-3.2 6-7.2 6c-.8 0-1.6-.1-2.3-.3L4 16.6l.9-3C3.6 12.5 2.8 11 2.8 9.2c0-3.4 3.2-6 7.2-6z" /></svg>Ask Jarvis
  </button>
{/if}

{#if helper.on}
  <section class="helper float" class:up={dump.on} class:small={home()} transition:pop aria-label="Ask Jarvis">
    {#if !home()}<header>
      <h2>{about()?.name ?? "Jarvis"}</h2>
      {#if turns.length}<button class="link" onclick={() => { const go = () => goto("/jarvis"); hide(); go(); }}>Whole talk</button>{/if}
      <button class="x" aria-label="Close Jarvis" onclick={shut}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8" /></svg></button>
    </header>{/if}
    {#if !key}
      <div class="row"><p class="soft">{NO_KEY}</p><KeyLink problem={NO_KEY} /></div>
    {:else}
      {#if turns.length || waits}
        <div class="turns nobar" bind:this={box} onscroll={scrolled} aria-live="polite">
          {#each turns as t, n (`${jarvis.chat?.id}.${n}`)}
            <p class="q">{t.q}</p>
            <Answer turn={t} doing={t.cards.some((c) => c.id.startsWith("ask") && c.state === "asks") ? "Waits for your Yes" : jarvis.stopping ? "Stops" : waiting(t.doing, secs(jarvis.since), secs(jarvis.heard), navigator.onLine)} onpress={press} onopen={goto} />
          {/each}
          {#if waits}<p class="q">{waits}</p><p class="soft">Thinking</p>{/if}
        </div>
      {:else if !talk.step && about()}
        <div class="tries">{#each about()!.asks as q (q)}<button class="btn sm" disabled={taken} onclick={() => say(q)}>{q}</button>{/each}</div>
      {/if}
      {#if problem}<div class="row"><p class="problem flat" class:calm={calm(problem)} role="alert">{problem}</p><KeyLink {problem} /></div>
      {:else if taken}<p class="soft">Jarvis still answers another question.</p>{/if}
      {#if talk.step}
        <div class="talks" in:fade={{ duration: 140 }}>
          <span class="ball {talk.step}" aria-hidden="true"><i style:transform="scale({1 + 0.7 * talk.level})"></i></span>
          <span class="step" role="status">{STEPS[talk.step]}</span>
          {#if DOES[talk.step]}<button class="btn sm" onclick={cut}>{DOES[talk.step]}</button>{/if}
          <button class="btn sm" onclick={() => (home() ? hide() : void end())}>End</button>
        </div>
      {:else}
        {#if mark}<p class="mark"><span>"{mark}"</span><button class="x" aria-label="Ask without these words" onclick={() => (mark = "")}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8" /></svg></button></p>{/if}
        <form class="say" onsubmit={(e) => { e.preventDefault(); say(words); }}>
          <textarea data-at bind:this={field} bind:value={words} rows="1" placeholder="What is not clear?" aria-label="Your question" onkeydown={keys}></textarea>
          <button type="button" class="round" aria-label="Speak with Jarvis" disabled={busy()} onclick={speak}>{@render wave()}</button>
          {#if busy() && mine()}<button type="button" class="round go" aria-label="Stop" onclick={stop}><svg viewBox="0 0 20 20" aria-hidden="true"><rect x="6" y="6" width="8" height="8" rx="1.5" class="solid" /></svg></button>
          {:else}<button type="submit" class="round go" aria-label="Send" disabled={!words.trim() || busy()}><svg viewBox="0 0 20 20" aria-hidden="true"><path d="M10 16V4.5M5 9.5l5-5 5 5" /></svg></button>{/if}
        </form>
        {#if about() && !turns.length}<p class="soft note">{about()!.note}</p>{/if}
      {/if}
    {/if}
  </section>
{/if}

<style>
  .ask { position: fixed; right: 24px; bottom: 24px; z-index: 50; display: flex; align-items: center; gap: 8px; min-height: 44px; padding: 6px 18px 6px 14px; border-radius: 999px; color: var(--ink); font-size: 15px; font-weight: 600; }
  .up { bottom: 80px !important; }
  svg { width: 20px; height: 20px; flex: none; fill: none; stroke: currentColor; stroke-width: 1.7; stroke-linecap: round; stroke-linejoin: round; }
  .solid { fill: currentColor; stroke: none; }
  .helper { position: fixed; right: 24px; bottom: 24px; z-index: 50; width: clamp(340px, calc((100vw - 690px) / 2 - 16px), 440px); max-height: min(640px, calc(100dvh - 156px)); /* under the names and the tabs */ display: flex; flex-direction: column; gap: 12px; padding: 14px 16px 16px; border-radius: 24px; color: var(--ink); transform-origin: 100% 100%; }
  header { display: flex; align-items: center; gap: 10px; min-height: 32px; }
  h2 { flex: 1; min-width: 0; margin: 0; font-size: 17px; font-weight: 700; line-height: 1.25; overflow-wrap: anywhere; }
  /* On the page of Jarvis: the talk alone, in the middle, above his field. */
  .helper.small { right: auto; left: 50%; bottom: 112px; width: 360px; padding: 8px 14px; margin-left: -180px; }
  .x { flex: none; width: 32px; height: 32px; display: grid; place-items: center; border-radius: 999px; color: var(--ink-soft); }
  .x svg { width: 16px; height: 16px; }
  .link { flex: none; min-height: 32px; color: var(--accent); font-size: 14px; }
  .turns { flex: 1; min-height: 0; overflow-y: auto; overscroll-behavior: contain; display: flex; flex-direction: column; gap: 10px; font-size: 15.5px; }
  .q { align-self: flex-end; max-width: 88%; margin: 4px 0 0; padding: 8px 14px; border-radius: 18px 18px 5px 18px; background: var(--accent); color: var(--accent-ink); white-space: pre-wrap; overflow-wrap: anywhere; text-shadow: none; }
  .soft { margin: 0; font-size: 14px; color: var(--ink-soft); }
  .note { font-size: 13px; }
  .tries { display: flex; flex-wrap: wrap; gap: 8px; }
  .row { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .row p { margin: 0; }
  .calm { color: var(--ink-soft); }
  .mark { display: flex; align-items: center; gap: 6px; margin: 0; padding: 4px 4px 4px 12px; border-radius: 12px; background: var(--accent-tint); font-size: 14px; }
  .mark span { flex: 1; min-width: 0; display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; overflow-wrap: anywhere; }
  .say { display: flex; align-items: flex-end; gap: 4px; padding: 4px 4px 4px 14px; border-radius: 23px; border: 1px solid var(--glass-edge); background: var(--field); }
  .say:focus-within { border-color: var(--accent); }
  textarea { flex: 1; min-width: 0; field-sizing: content; min-height: 38px; max-height: 130px; padding: 8px 0; border: 0; background: none; box-shadow: none; resize: none; font-size: 16px; line-height: 1.4; color: var(--ink); }
  textarea:focus-visible { outline: none; }
  .round { flex: none; width: 38px; height: 38px; display: grid; place-items: center; border-radius: 999px; color: var(--ink-soft); transition: transform 120ms var(--ease-out); }
  .round:active { transform: scale(0.94); }
  .round:disabled { opacity: 0.4; }
  .round.go { background: var(--accent); color: var(--accent-ink); }
  .talks { display: flex; align-items: center; gap: 8px; min-height: 46px; }
  .step { flex: 1; min-width: 0; margin-left: 2px; font-size: 16px; font-weight: 600; }
  .ball { position: relative; flex: none; width: 26px; height: 26px; margin: 8px; border-radius: 50%; background: var(--accent); transition: transform 260ms var(--ease-out), opacity 260ms var(--ease-out); }
  .ball i { position: absolute; inset: 0; border-radius: 50%; background: var(--accent); opacity: 0.35; transition: transform 90ms linear; }
  .ball:is(.thinks, .writes) { transform: scale(0.7); opacity: 0.6; }
  @media (hover: hover) and (pointer: fine) { .x:hover, .round:not(.go, :disabled):hover { background: var(--hover); color: var(--ink); } }
  @media (max-width: 720px) {
    .ask, .helper { right: 12px; bottom: 96px; }
    .helper { left: 12px; width: auto; }
    .x, .round { width: 44px; height: 44px; }
    .helper :global(.btn), .link { min-height: 44px; }
  }
</style>
