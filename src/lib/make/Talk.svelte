<!-- The talk beside a tool: what was asked for, what was made of it, and what was looked at. The wish that is on its way stands last. -->
<script lang="ts">
  import { calm, money } from "$lib/claude";
  import { phone } from "$lib/phone";
  import KeyLink from "$lib/ui/KeyLink.svelte";
  import Box from "./Box.svelte";
  import OpenIn from "./OpenIn.svelte";
  import { busy, here, make } from "./make.svelte";
  import { doing, STOPPED, way, type Tool } from "./make-logic";

  let { tool }: { /** none yet: the first version is being written */ tool?: Tool } = $props();
  const FEW = 12;
  let all = $state(false);
  let talk = $state<HTMLDivElement>(), field = $state<HTMLTextAreaElement>();
  let now = $state(Date.now());
  const job = $derived(here() ? make.job : null);
  /** The version under work is on the disk already: its place in the talk is the live one. */
  const turns = $derived((tool ? way(tool) : []).filter((v) => !(job && job.tool === tool?.name && job.version === v.n)));
  const shown = $derived(all ? turns : turns.slice(-FEW));
  const wish = $derived(job?.wish ?? "");
  $effect(() => { if (!job) return; now = Date.now(); const t = setInterval(() => (now = Date.now()), 1000); return () => clearInterval(t); });
  // The list hangs from its lower end (column-reverse), so the newest stands in view by itself. Only one that was scrolled up goes back.
  $effect(() => { turns.length; job?.step; make.error; if (talk?.scrollTop) talk.scrollTop = 0; });
  $effect(() => { if (!phone.current) field?.focus({ preventScroll: true }); });
  const cost = $derived([tool ? `This tool: ${money(tool.dollars)}.` : "", make.month !== null ? `This month, all tools: ${money(make.month)}.` : ""].filter(Boolean));
</script>

{#snippet found(points: string[], bad: string[])}
  {#if points.length}<ul class="points" aria-label="Looked at">{#each points as p (p)}<li>{p}</li>{/each}</ul>{/if}
  {#if bad.length}<div class="bad"><p>Still wrong:</p><ul>{#each bad as b (b)}<li>{b}</li>{/each}</ul></div>{/if}
{/snippet}

<div class="talk" data-tell="What you asked for, and what was looked at in it.">
  <div class="turns nobar" bind:this={talk} aria-live="polite"><div class="list">
    {#if turns.length > shown.length}<button class="btn sm early" onclick={() => (all = true)}>Show the first {turns.length - shown.length}</button>{/if}
    {#each shown as v (v.n)}
      <p class="q">{v.wish}</p>
      <div class="a pane">
        {#if v.said}<p>{v.said}</p>{/if}
        {@render found(v.points, v.bad)}
        {#if !v.points.length && !v.bad.length}<p class="soft">Nobody looked at this version.</p>{/if}
      </div>
    {/each}
    {#if wish || make.sending}
      {#if wish}<p class="q">{wish}</p>{/if}
      <div class="a pane">
        {#if job?.version && job.said}<p>{job.said}</p>{/if}
        {#if job?.step === "repairing" && job.bad.length}<div class="bad"><p>It found this:</p><ul>{#each job.bad as b (b)}<li>{b}</li>{/each}</ul></div>{/if}
        <p class="doing" role="status"><i aria-hidden="true"></i>{make.stopping ? "Stops" : job ? doing(job, Math.floor((now - make.since) / 1000)) : "Thinks"}{job?.step === "looking" && make.looks ? `: ${make.looks}` : ""}</p>
      </div>
    {/if}
  </div></div>
  {#if make.error}<div class="trouble"><p class="problem" class:calm={calm(make.error)} role="alert">{make.error}</p><KeyLink problem={make.error} /></div>
  {:else if !busy() && tool && make.job?.tool === tool.name && make.job.problem === STOPPED}<p class="soft" role="status">Stopped. This version is kept.</p>{/if}
  <Box box={make.open} label="What to change" hint={tool ? "What shall I change?" : "The next wish, for when this is done"} bind:field />
  {#if tool}<OpenIn words={make.words[tool.name] ?? ""} tool={tool.name} />{/if}
  {#if cost.length}<p class="soft cost">{#each cost as c (c)}<span>{c}</span>{" "}{/each}</p>{/if}
</div>

<style>
  .talk { display: flex; flex-direction: column; gap: 10px; min-width: 0; min-height: 0; }
  .turns { flex: 1; min-height: 0; overflow-y: auto; overscroll-behavior: contain; display: flex; flex-direction: column-reverse; padding: 4px 2px; }
  .list { display: flex; flex-direction: column; gap: 10px; }
  p { margin: 0; overflow-wrap: anywhere; }
  .q { align-self: flex-end; max-width: 88%; margin-top: 8px; padding: 10px 16px; border-radius: 20px 20px 6px 20px; background: var(--accent); color: var(--accent-ink); font-size: 16px; white-space: pre-wrap; text-shadow: none; }
  .a { display: grid; gap: 6px; min-width: 0; padding: 0 2px; font-size: 16px; }
  :global(html[data-bg="pic"]) .a { padding: 10px 14px 12px; border: 1px solid var(--glass-edge); border-radius: 18px; background: var(--glass); box-shadow: var(--glass-shine); } /* as in the chat */
  .points { list-style: none; margin: 0; padding: 0; display: grid; gap: 3px; font-size: 15px; color: var(--ink-soft); }
  .points li { position: relative; padding-left: 22px; }
  .points li::before { content: ""; position: absolute; left: 4px; top: 0.32em; width: 9px; height: 5px; border: solid var(--good); border-width: 0 0 2px 2px; rotate: -45deg; }
  .bad { font-size: 15px; }
  .bad ul { margin: 2px 0 0; padding-left: 20px; overflow-wrap: anywhere; }
  .bad p { color: var(--bad); }
  .doing { display: flex; align-items: baseline; gap: 8px; color: var(--ink-soft); }
  .doing i { flex: none; width: 8px; height: 8px; border-radius: 999px; background: var(--accent); animation: beat 900ms ease-in-out 60 alternate; }
  @keyframes beat { to { opacity: 0.25; } }
  .early { align-self: center; }
  .trouble { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .problem { color: var(--bad); font-size: 15px; }
  .calm, .soft { color: var(--ink-soft); }
  .soft { font-size: 14px; }
  .cost { font-size: 13.5px; }
  .cost span { display: inline-block; }
  @media (max-width: 720px) { .early { min-height: 44px; } }
</style>
