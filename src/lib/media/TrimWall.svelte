<!-- Photos > Review: the parts of the library to go through, each a card with one of its photos. A press opens it (trim-logic.ts). -->
<script lang="ts">
  import Thumb from "./Thumb.svelte";
  import type { Snippet } from "svelte";
  import type { Part } from "./trim-logic";

  type Card = Part & { src: string; href?: string };
  let { rows, watch, onopen, children }: { /** stands after the first row */ children?: Snippet; rows: { title: string; parts: Card[]; /** said in place of the cards */ none?: string; /** what to do about it */ act?: Snippet }[]; watch: (node: HTMLElement) => { destroy: () => void }; onopen: (id: string) => void } = $props();
</script>

{#snippet inside(p: Card)}
  <span class="pic" data-album="part:{p.id}">{#key p.key}<span class="in" data-key={p.key ?? ""} use:watch><Thumb fill src={p.src} /></span>{/key}</span>
  <span class="nm">{p.name}</span>
  <span class="n">{p.says}</span>
{/snippet}

{#each rows as r, i (r.title)}
  {#if r.parts.length || r.none}
    <section>
      <h2>{r.title}</h2>
      {#if r.parts.length}
        <ul>
          {#each r.parts as p (p.id)}
            <li>{#if p.href}<a class="one" href={p.href} draggable="false">{@render inside(p)}</a>{:else}<button class="one" onclick={() => onopen(p.id)}>{@render inside(p)}</button>{/if}</li>
          {/each}
        </ul>
      {:else}<p class="none">{r.none}</p>{@render r.act?.()}{/if}
    </section>
  {/if}
  {#if !i}{@render children?.()}{/if}
{/each}

<style>
  section { margin-bottom: 30px; }
  h2 { margin: 0 2px 12px; font-size: 20px; letter-spacing: -0.01em; }
  ul { display: grid; grid-template-columns: repeat(auto-fill, minmax(190px, 1fr)); gap: 22px 18px; margin: 0; padding: 0; list-style: none; }
  .one { display: grid; width: 100%; padding: 0; border-radius: 18px; color: var(--ink); text-align: left; text-decoration: none; transition: transform 140ms var(--ease-out); }
  .one:active { transform: scale(0.98); }
  .one:focus-visible { outline-offset: 5px; }
  .pic { position: relative; display: block; aspect-ratio: 5 / 4; margin-bottom: 9px; border-radius: 18px; }
  .in { position: absolute; inset: 0; border-radius: 18px; overflow: hidden; border: 3px solid var(--card); background: var(--card); box-shadow: var(--shadow); }
  .nm { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 17px; font-weight: 700; line-height: 1.3; }
  .n { font-size: 14px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .none { margin: 0 2px 12px; font-size: 15px; color: var(--ink-soft); }
  @media (max-width: 720px) { ul { grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 18px 14px; } .nm { font-size: 16px; } }
</style>
