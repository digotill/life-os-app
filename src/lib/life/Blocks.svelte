<!-- Lesson blocks (p, h, ul, ol, code, note) as Svelte elements. Text is never parsed as HTML. -->
<script lang="ts">
  import { openLink } from "$lib/home/home";
  import { undo } from "$lib/undo.svelte";
  import { inline, linked, type Part } from "./learning-logic";
  import type { Block } from "./learning";

  let { blocks, own = false }: { blocks: Block[]; /** typed in the app: links open, and line breaks stay */ own?: boolean } = $props();
  const go = (e: Event, url: string) => { e.preventDefault(); openLink(url).catch((x) => (undo.problem = String(x))); };
</script>

{#snippet parts(list: Part[])}{#each list as x}{#if x.k === "t"}{x.s}{:else if x.k === "c"}<code>{x.s}</code>{:else if x.k === "b"}<strong>{@render parts(x.kids)}</strong>{:else if x.k === "a"}<a href={x.href} onclick={(e) => go(e, x.href)}>{x.s}</a>{/if}{/each}{/snippet}
{#snippet txt(s: string)}{@render parts((own ? linked : inline)(s))}{/snippet}

<div class="blocks" class:own>
  {#each blocks as b}
    {#if b.h !== undefined}
      <h3>{@render txt(b.h)}{#if b.src}<span class="src">From the code, not the video: {@render txt(b.src)}</span>{/if}</h3>
    {:else if b.p !== undefined}<p>{@render txt(b.p)}</p>
    {:else if b.note !== undefined}<p class="note">{@render txt(b.note)}</p>
    {:else if b.ul}<ul>{#each b.ul as i}<li>{@render txt(i)}</li>{/each}</ul>
    {:else if b.ol}<ol start={b.start}>{#each b.ol as i}<li>{@render txt(i)}</li>{/each}</ol>
    {:else if b.code !== undefined}<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
      <pre tabindex="0"><code>{b.code}</code></pre>
    {/if}
  {/each}
</div>

<style>
  .blocks { line-height: 1.6; overflow-wrap: anywhere; }
  p, ul, ol { margin: 0 0 0.85em; text-wrap: pretty; }
  ul, ol { padding-left: 22px; }
  li { margin-bottom: 5px; }
  h3 { margin: 1.5em 0 0.4em; font-size: 1.12em; font-weight: 600; line-height: 1.3; }
  .own p { white-space: pre-line; }
  a { color: var(--accent); text-decoration: underline; text-underline-offset: 3px; }
  .src { display: block; margin-top: 1px; font-size: 12px; font-weight: 400; color: var(--ink-faint); }
  code { padding: 1px 6px; border-radius: 6px; background: var(--hover); font-family: ui-monospace, Consolas, monospace; font-size: 0.88em; font-size-adjust: none; overflow-wrap: anywhere; }
  pre { margin: 0 0 12px; padding: 12px 14px; border-radius: 10px; background: var(--card-2); overflow-x: auto; }
  pre code { padding: 0; background: none; font-size: 13px; white-space: pre; overflow-wrap: normal; }
  .note { padding: 8px 14px; border-radius: 10px; background: var(--gold-soft); border-left: 3px solid var(--gold); }
</style>
