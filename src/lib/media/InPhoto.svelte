<!-- Under the large photo: who is in it, and what. A face opens the person, a thing shows all photos with it. -->
<script lang="ts">
  import Face from "$lib/people/Face.svelte";
  import { thingsOf } from "./find";

  let { photo, people, things, onperson, onthing }: { photo: string; people: { name: string; face: string; keys: string[] }[]; /** the finder knows some */ things: boolean; onperson: (name: string) => void; onthing: (name: string) => void } = $props();
  const who = $derived(people.filter((p) => p.keys.includes(photo)).slice(0, 5));
  let seen = $state.raw<{ photo: string; l: string[] }>({ photo: "", l: [] });
  $effect(() => {
    const k = photo;
    if (things) thingsOf(k).then((l) => { if (k === photo) seen = { photo: k, l }; });
  });
</script>

<div class="in" aria-label="In this photo" role="group">
  {#each who as p (p.name)}<button class="who" onclick={() => onperson(p.name)} aria-label="Open {p.name}"><Face face={p.face} name={p.name} size={32} />{p.name}</button>{/each}
  {#if seen.photo === photo}{#each seen.l as t (t)}<button onclick={() => onthing(t)} aria-label="Photos with {t}">{t}</button>{/each}{/if}
</div>

<style>
  .in { position: absolute; z-index: 2; left: 16px; right: 16px; bottom: 18px; display: flex; justify-content: center; gap: 8px; pointer-events: none; }
  button { pointer-events: auto; display: flex; align-items: center; gap: 8px; flex: 0 0 auto; min-height: 42px; padding: 4px 16px; border-radius: 999px; background: rgb(255 255 255 / 0.12); color: #fff; font-size: 14.5px; font-weight: 700; white-space: nowrap; transition: background-color 130ms var(--ease-out), transform 130ms var(--ease-out); }
  .who { padding-left: 5px; }
  button:active { transform: scale(0.97); }
  @media (hover: hover) and (pointer: fine) { button:hover { background: rgb(255 255 255 / 0.22); } }
  @media (max-width: 720px) {
    .in { left: 0; right: 0; bottom: calc(78px + env(safe-area-inset-bottom)); padding: 0 12px; justify-content: safe center; overflow-x: auto; scrollbar-width: none; pointer-events: auto; }
    button { min-height: 44px; }
  }
</style>
