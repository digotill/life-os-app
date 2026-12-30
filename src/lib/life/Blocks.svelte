<!-- Lesson blocks (p, h, ul, ol, code, note, table, pics, video) as Svelte elements. Text is never parsed as HTML. -->
<script lang="ts">
  import { openLink } from "$lib/home/home";
  import { undo } from "$lib/undo.svelte";
  import { trailer } from "$lib/media/open.svelte";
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
    {:else if b.table}
      <div class="wide"><table><thead><tr>{#each b.table.head as h}<th>{@render txt(h)}</th>{/each}</tr></thead><tbody>{#each b.table.rows as r}<tr>{#each r as c}<td>{@render txt(c)}</td>{/each}</tr>{/each}</tbody></table></div>
    {:else if b.pics}
      <div class="pics" class:one={b.pics.length === 1}>{#each b.pics as p}<figure><span class="plate"><img src="/theory/{p.src}" alt={p.alt} loading="lazy" /></span>{#if p.cap}<figcaption>{@render txt(p.cap)}</figcaption>{/if}</figure>{/each}</div>
    {:else if b.video}
      {@const v = b.video}
      <button class="video" onclick={() => (trailer.open = { title: v.title, id: new URL(v.url).searchParams.get("v") ?? "", link: v.url })}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 3.2v9.6L12.6 8z" /></svg><span><b>{v.title}</b><span class="by">Video by {v.by}</span></span></button>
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
  .wide { margin: 0 0 1em; overflow-x: auto; }
  table { width: 100%; border-collapse: collapse; font-size: 0.95em; line-height: 1.4; font-variant-numeric: tabular-nums; }
  th, td { padding: 8px 14px 8px 0; border-bottom: 1px solid var(--card-line); text-align: left; vertical-align: top; overflow-wrap: break-word; }
  th { font-weight: 700; }
  .pics { display: grid; grid-template-columns: repeat(auto-fill, minmax(135px, 1fr)); gap: 16px 14px; margin: 4px 0 1.2em; }
  figure { display: grid; align-content: start; gap: 6px; margin: 0; min-width: 0; }
  /* Signs are drawn for a light ground: black words and thin edges are lost on a dark card. */
  .plate { display: grid; place-items: center; height: 124px; padding: 10px; border-radius: 14px; background: #fff; }
  .plate img { display: block; max-width: 100%; max-height: 104px; object-fit: contain; }
  .one .plate { height: auto; min-height: 124px; }
  .one .plate img { max-height: 300px; min-height: 90px; }
  figcaption { font-size: 14px; line-height: 1.35; }
  .video { display: flex; align-items: center; gap: 14px; width: 100%; min-height: 60px; margin: 0 0 1em; padding: 10px 16px; border-radius: 14px; background: var(--hover); text-align: left; line-height: 1.3; }
  .video svg { flex: none; width: 22px; fill: var(--accent); }
  .video > span { display: grid; gap: 2px; min-width: 0; }
  .by { font-size: 14px; color: var(--ink-soft); }
  .note { padding: 8px 14px; border-radius: 10px; background: var(--gold-soft); border-left: 3px solid var(--gold); }
</style>
