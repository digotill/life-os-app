<!-- The search of Photos, at the top left. While it is empty a panel under it offers people, things and months to press. -->
<script lang="ts">
  import { url } from "$lib/media/library";
  import Face from "$lib/people/Face.svelte";
  import { pop } from "$lib/ui/pop";
  import SearchField from "./SearchField.svelte";

  let { q = $bindable(""), people, things, dates }: { q: string; people: { name: string; face: string }[]; things: { name: string; src: string }[]; dates: string[] } = $props();
  let box = $state<HTMLElement>(), on = $state(false);
  const open = $derived(on && !q.trim() && people.length + things.length + dates.length > 0);
  function key(e: KeyboardEvent) {
    if (e.key !== "Escape" || !open) return;
    on = false;
    e.preventDefault(); e.stopPropagation();
  }
  const pick = (words: string) => { q = words; on = false; };
</script>

<!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events -->
<div class="seekbox" bind:this={box} onfocusin={() => (on = true)} onclick={(e) => { if (e.target instanceof HTMLInputElement) on = true; }} onfocusout={(e) => { if (!box?.contains(e.relatedTarget as Node | null)) on = false; }} onkeydown={key}>
  <SearchField bind:q hint="Thing, person or month" label="Search photos" />
  {#if open}
    <!-- A press beside a button keeps the panel: the field stays the one in use. -->
    <div class="float panel nobar" data-tell="People, things and months to look for in your photos." transition:pop onpointerdown={(e) => { if (!(e.target as Element).closest("button")) e.preventDefault(); }} onmousedown={(e) => e.preventDefault()}>
      {#if people.length}
        <p>People</p>
        <div class="faces">{#each people.slice(0, 8) as p (p.name)}<button onclick={() => pick(p.name)}><Face face={p.face} name={p.name} size={60} /><span>{p.name}</span></button>{/each}</div>
      {/if}
      {#if things.length}
        <p>Things</p>
        <div class="things">{#each things as t (t.name)}<button onclick={() => pick(t.name)}>{#if t.src}<img src={url(t.src)} alt="" decoding="async" draggable="false" />{/if}<span>{t.name}</span></button>{/each}</div>
      {/if}
      {#if dates.length}
        <p>When</p>
        <div class="dates">{#each dates as d (d)}<button class="btn sm" onclick={() => pick(d)}>{d}</button>{/each}</div>
      {/if}
    </div>
  {/if}
</div>

<style>
  .seekbox { position: relative; flex: 0 1 340px; min-width: 0; display: flex; }
  .seekbox > :global(.find) { flex: 1 1 auto; }
  .panel { position: absolute; z-index: 5; top: calc(100% + 8px); left: 0; width: min(620px, calc(100vw - 48px)); max-height: calc(100vh - 190px); overflow-y: auto; padding: 16px 20px 20px; border-radius: 22px; transform-origin: 90px 0; }
  p { margin: 14px 0 8px; font-size: 14px; font-weight: 700; color: var(--ink-soft); }
  p:first-child { margin-top: 0; }
  .faces { display: grid; grid-template-columns: repeat(8, minmax(0, 1fr)); gap: 4px; }
  .faces button { display: grid; justify-items: center; gap: 4px; min-width: 0; padding: 4px 0; border-radius: 14px; font-size: 14px; font-weight: 700; }
  .faces span:last-child { max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .things { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 10px; }
  .things button { position: relative; height: 74px; padding: 0; border-radius: 13px; overflow: hidden; background: var(--hover); }
  .things img { display: block; width: 100%; height: 100%; object-fit: cover; }
  .things span { position: absolute; left: 6px; bottom: 6px; max-width: calc(100% - 12px); padding: 2px 10px; border-radius: 999px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; background: var(--card); font-size: 13.5px; font-weight: 700; }
  .dates { display: flex; flex-wrap: wrap; gap: 8px; }
  .faces button, .things button { transition: transform 130ms var(--ease-out), background-color 130ms var(--ease-out); }
  .faces button:active, .things button:active { transform: scale(0.97); }
  @media (hover: hover) and (pointer: fine) { .faces button:hover { background: var(--hover); } }
  @media (max-width: 720px) {
    .seekbox { flex: 1 1 100%; }
    .panel { width: 100%; padding: 14px 14px 16px; }
    .faces { grid-template-columns: repeat(4, minmax(0, 1fr)); }
    .things { grid-template-columns: repeat(2, minmax(0, 1fr)); }
    .dates .btn { min-height: 44px; }
  }
</style>
