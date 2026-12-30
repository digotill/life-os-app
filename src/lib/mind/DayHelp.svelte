<!-- Help with today: "What now?", "Plan my day" and "Make today lighter" in one list, then what leaves the laptop at the first press, and the answer. A plan is only written after its Yes. -->
<script lang="ts">
  import { isTauri } from "@tauri-apps/api/core";
  import { onDestroy } from "svelte";
  import { calm } from "$lib/claude";
  import { leaves } from "$lib/shell/keep.svelte";
  import { focus } from "$lib/focus.svelte";
  import { askFocus } from "$lib/alarms/store.svelte";
  import KeyLink from "$lib/ui/KeyLink.svelte";
  import { begin, close, help, keep, leaveOut, other, PREF, run, yes } from "./help.svelte";
  import { more, span } from "./more-logic";

  let { asks = true, onlighter }: { /** Jarvis is not put away */ asks?: boolean; onlighter?: () => void } = $props();
  const desk = isTauri(); // only the laptop can say yes to what leaves it
  const minutes = $derived(Math.max(1, Math.ceil(focus.left / 60_000)));
  let saving = $state(false);
  const plan = async () => { saving = true; await keep().finally(() => (saving = false)); };
  // What waits for a word or is over does not stand here on the next visit; an answer does.
  onDestroy(() => { if (help.state === "ask" || help.state === "kept") close(); });
  leaves(() => { if (help.state === "kept") close(); });
</script>

{#if !help.kind}
  <div class="card ways">
    {#if asks}
      <button onclick={() => begin("now")}><b>What now?</b><span>One thing to begin with, and its first five minutes.</span></button>
      <button onclick={() => begin("plan")}><b>Plan my day</b><span>Puts two or three to-dos into your free hours.</span></button>
    {/if}
    {#if onlighter}<button onclick={onlighter}><b>Make today lighter</b><span>Three small things are enough. The rest waits.</span></button>{/if}
  </div>
{:else}
  <section class="card help" aria-live="polite">
    {#if help.state === "ask"}
      {@const m = more(PREF[help.kind])}
      <b>{m.name}</b>
      <p>{m.goes}</p>
      <div class="row">
        {#if desk}<button class="btn pri" onclick={yes}>Yes, do it</button><button class="btn" onclick={close}>No</button>
        {:else}<p>Say yes once on the laptop, in Jarvis, Settings.</p><button class="btn" onclick={close}>Close</button>{/if}
      </div>
    {:else if help.state === "busy"}
      <div class="wait"><i class="dot" aria-hidden="true"></i><p role="status">{help.kind === "now" ? "Looks for one thing to begin with" : "Looks at your free hours"}</p><button class="btn" onclick={close}>Stop</button></div>
    {:else if help.state === "kept"}
      <p>They stand in your day, each with its time.</p>
      <div class="row"><a class="btn" href="/calendar/day">Open the day</a><button class="btn" onclick={close}>Close</button></div>
    {:else if help.task}
      <span class="label">Now</span>
      <p class="name serif-i">{help.task}</p>
      <p><b>First 5 minutes:</b> {help.step}</p>
      <div class="row">
        {#if focus.running}<a class="btn pri" href="/plan/focus">{minutes} min of focus left</a>{:else}<button class="btn pri" onclick={() => { const task = help.task; askFocus(() => focus.go(task)); }}>Focus {focus.minutes} min</button>{/if}
        <button class="btn" onclick={other}>Something else</button>
        <button class="btn" onclick={close}>Close</button>
      </div>
    {:else if help.puts.length}
      <span class="label">A plan for today</span>
      <ul>
        {#each help.puts as p (p.line)}
          <li><span class="when">{span(p)}</span><span class="what">{p.text}{#if p.known}<small>Such a task took you about {p.e - p.s} minutes.</small>{/if}</span>
            <button class="x" aria-label="Leave out {p.text}" onclick={() => leaveOut(p)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 5l6 6M11 5l-6 6" /></svg></button></li>
        {/each}
      </ul>
      {#if help.note}<p>{help.note}</p>{/if}
      <div class="row">
        <button class="btn pri" disabled={saving} onclick={plan}>Yes, put {help.puts.length === 1 ? "it" : "them"} in my day</button>
        <button class="btn" onclick={run}>Another plan</button>
        <button class="btn" onclick={close}>No</button>
      </div>
    {:else}
      <p>{help.note || (help.problem ? "" : "Nothing is left of this plan.")}</p>
      <div class="row">{#if help.problem}<button class="btn" onclick={run}>Try again</button>{/if}<button class="btn" onclick={close}>Close</button></div>
    {/if}
    {#if help.problem}<p class="problem" class:calm={calm(help.problem)} role="alert">{help.problem}</p><KeyLink problem={help.problem} />{/if}
  </section>
{/if}

<style>
  .ways { display: grid; max-width: 760px; padding: 6px 8px; }
  .ways button { display: grid; grid-template-columns: 220px minmax(0, 1fr); align-items: baseline; gap: 2px 14px; min-height: 48px; align-content: center; padding: 8px 14px; border-radius: 12px; text-align: left; transition: background-color 150ms var(--ease-out); }
  .ways b { font-size: 16px; }
  .ways span { color: var(--ink-soft); }
  .row { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .help { display: grid; grid-template-columns: minmax(0, 1fr); gap: 10px; width: 100%; max-width: 760px; padding: 18px 22px; text-align: left; overflow-wrap: anywhere; }
  .help > .row { order: 1; } /* a problem stands above the buttons */
  .help p { margin: 0; max-width: none; font-size: 15.5px; line-height: 1.45; color: var(--ink); }
  .help p:empty { display: none; }
  .label { font-size: 13px; font-weight: 600; color: var(--ink-soft); }
  .help .name { font-size: 30px; line-height: 1.15; }
  .help .problem { color: var(--bad); font-size: 14px; }
  .help .problem.calm { color: var(--ink-soft); }
  .wait { display: flex; align-items: center; gap: 14px; }
  .wait p { flex: 1; min-width: 0; }
  .dot { flex: none; width: 9px; height: 9px; margin: 0 5px; border-radius: 99px; background: var(--accent); animation: beat 900ms ease-in-out 60 alternate; }
  @keyframes beat { to { opacity: 0.55; } }
  ul { list-style: none; margin: 0; padding: 0; }
  li { display: flex; align-items: center; gap: 14px; min-height: 48px; padding: 6px 0; border-top: 1px solid var(--card-line); }
  li:first-child { border-top: 0; }
  .when { flex: none; min-width: 124px; white-space: nowrap; font-weight: 600; font-variant-numeric: tabular-nums; color: var(--accent); }
  .what { flex: 1; min-width: 0; font-size: 16px; }
  small { display: block; font-size: 13px; color: var(--ink-soft); }
  .x { flex: none; width: 32px; height: 32px; display: grid; place-items: center; border-radius: 999px; color: var(--ink-faint); transition: background-color 150ms var(--ease-out); }
  .x svg { width: 14px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  @media (hover: hover) and (pointer: fine) { .ways button:hover { background: var(--hover); } .x:hover { background: var(--hover); color: var(--accent); } }
  @media (max-width: 720px) {
    .ways button { grid-template-columns: minmax(0, 1fr); padding-block: 10px; }
    .help { padding: 16px; }
    .help .name { font-size: 26px; }
    li { flex-wrap: wrap; gap: 2px 10px; }
    .when { width: 100%; }
    .x { width: 44px; height: 44px; }
  }
</style>
