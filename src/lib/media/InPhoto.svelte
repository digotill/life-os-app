<!-- Under the large photo: who is in it, and what. A face opens the person with all their photos, also one without a name yet. "Not Mum"
     takes a wrong face away with one press. A thing shows all photos with it. -->
<script lang="ts">
  import { facesBack, facesIn, notFace } from "$lib/people/api";
  import Face from "$lib/people/Face.svelte";
  import Namer from "$lib/people/Namer.svelte";
  import { onBack } from "$lib/ui/back";
  import { room } from "$lib/ui/room";
  import type { Here } from "$lib/people/people-logic";
  import { offerBack } from "$lib/undo.svelte";
  import { thingsOf } from "./find";

  let { photo, faces, things, onperson, onthing, onchange }: { photo: string; /** faces were looked for */ faces: boolean; /** the finder knows some */ things: boolean; onperson: (who: Here) => void; onthing: (name: string) => void; /** a face was put right */ onchange: () => void } = $props();
  let who = $state.raw<{ photo: string; l: Here[] }>({ photo: "", l: [] });
  let seen = $state.raw<{ photo: string; l: string[] }>({ photo: "", l: [] });
  let problem = $state("");
  let naming = $state(0); // the face that gets its name here
  $effect(() => (naming ? onBack(() => (naming = 0)) : undefined));
  const crowd = $derived(who.l.length > 5); // a stranger is only the face then, so everybody has room
  const read = (k: string) => facesIn(k).then((l) => { if (k === photo) who = { photo: k, l }; }, () => {});
  $effect(() => {
    const k = photo;
    problem = ""; naming = 0;
    if (faces) read(k);
    if (things) thingsOf(k).then((l) => { if (k === photo) seen = { photo: k, l }; });
  });
  const again = async () => { naming = 0; onchange(); await read(photo); };
  async function not(p: Here) {
    const k = photo, was = who;
    problem = "";
    who = { photo: k, l: who.l.filter((x) => x.id !== p.id) }; // at once
    const again = async () => { onchange(); await read(k); };
    try {
      const rev = await notFace(p.id, [k]);
      offerBack("Took a photo away from", p.name, () => facesBack(rev).finally(again));
      onchange();
    } catch (e) { if (k === photo) { who = was; problem = String(e); } }
  }
</script>

<div class="in" aria-label="In this photo" role="group">
  {#if problem}<span class="bad" role="alert">{problem}</span>{/if}
  {#if who.photo === photo}{#each who.l as p (p.id)}
    <span class="one">
      <button class="who" class:bare={!p.name} class:just={!p.name && crowd} onclick={() => (p.name ? onperson(p) : (naming = naming === p.id ? 0 : p.id))} aria-expanded={p.name ? undefined : naming === p.id} aria-label={p.name ? `All photos of ${p.name}` : "Who is this?"}><Face face={p.face} name={p.name} size={32} />{p.name || (crowd ? "" : "Who is this?")}</button>
      {#if naming === p.id}
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div class="ask" use:room data-nohold onkeydown={(e) => { if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); naming = 0; } }}>
          <Namer id={p.id} first onnamed={again} onagain={again} onproblem={(m) => (problem = m)} />
          <button class="all" onclick={() => onperson(p)}>All photos of this person</button>
        </div>
      {/if}
      {#if p.name}<button class="no" onclick={() => not(p)}>Not {p.name}</button>{/if}
    </span>
  {/each}{/if}
  {#if seen.photo === photo}{#each seen.l as t (t)}<button onclick={() => onthing(t)} aria-label="Photos with {t}">{t}</button>{/each}{/if}
</div>

<style>
  .in { position: absolute; z-index: 2; left: 16px; right: 16px; bottom: 18px; display: flex; flex-wrap: wrap; justify-content: center; gap: 8px; pointer-events: none; }
  button { pointer-events: auto; display: flex; align-items: center; gap: 8px; flex: 0 0 auto; min-height: 42px; padding: 4px 16px; border-radius: 999px; background: rgb(255 255 255 / 0.12); color: #fff; font-size: 14.5px; font-weight: 700; white-space: nowrap; transition: background-color 130ms var(--ease-out), transform 130ms var(--ease-out), opacity 130ms var(--ease-out); }
  .one { position: relative; flex: none; pointer-events: auto; }
  .who { padding-left: 5px; }
  .bare { font-weight: 400; }
  .just { padding-right: 5px; }
  /* Over the face it belongs to, only while the mouse is there: a small bridge below it keeps the way up. */
  .no { position: absolute; left: 50%; bottom: 100%; min-height: 34px; margin-bottom: 6px; padding: 2px 14px; background: rgb(40 28 32 / 0.96); font-size: 13.5px; translate: -50% 0; opacity: 0; pointer-events: none; }
  .no::after { content: ""; position: absolute; inset: 100% 0 -8px; }
  .one:hover .no, .one:focus-within .no { opacity: 1; pointer-events: auto; }
  .ask { position: absolute; left: 50%; bottom: calc(100% + 10px); display: grid; gap: 8px; width: 270px; padding: 12px; border-radius: 22px; background: rgb(40 28 32 / 0.96); translate: -50% 0; }
  .ask :global(.btn) { padding: 4px 14px; justify-content: center; }
  .all { justify-content: center; min-height: 36px; }
  .bad { align-self: center; color: #fff; font-size: 14px; }
  button:active { transform: scale(0.97); }
  @media (hover: hover) and (pointer: fine) { button:hover { background: rgb(255 255 255 / 0.22); } .no:hover { background: rgb(74 52 60); } }
  @media (max-width: 720px) {
    .in:has(.ask) { overflow: visible !important; }
    .in { left: 0; right: 0; bottom: calc(78px + env(safe-area-inset-bottom)); padding: 0 12px; flex-wrap: nowrap; justify-content: safe center; overflow-x: auto; scrollbar-width: none; pointer-events: auto; }
    button { min-height: 44px; }
    .no { display: none; }
  }
</style>
