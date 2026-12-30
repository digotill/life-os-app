<!-- A topic on the page, with its biggest story: its picture with the words on glass. One whose picture is not there has a drawn view. The big one is the same, larger. A press opens it. -->
<script lang="ts">
  import { url } from "$lib/media/library";
  import { newIn, opens, sizeOf, spare, type Pick } from "./logic";
  import { up } from "./updates.svelte";

  let { p, name, left = "", big = false, onopen }: { p: Pick; /** the topic */ name: string; /** how many wait in it */ left?: string; big?: boolean; onopen: () => void } = $props();
  let lost = $state(""); // a picture whose file is gone
  const s = $derived(p.s), pic = $derived(s.picture && lost !== s.picture ? url(s.picture) : spare(s.id));
</script>

<button class="story" class:big disabled={!opens(s)} data-story={s.id} onclick={onopen}>
  <img src={pic} alt="" draggable="false" decoding="async" loading={big ? "eager" : "lazy"} onerror={() => (lost = s.picture ?? "")} />
  <span class="topic onpic">{name}{#if left === "All read"}<svg viewBox="0 0 16 16" role="img" aria-label="All read"><path d="M3.8 8.4l2.8 2.8 5.6-6" /></svg>{:else if left}<small>{left}</small>{/if}</span>
  <span class="words onpic">
    {#if s.isNew || p.by !== name}{@const mark = s.isNew ? newIn(s.isNew).mark : ""}<span class="by">{mark ? `${p.by}, ${mark[0].toLowerCase()}${mark.slice(1)}` : p.by}</span>{/if}
    <span class="say {big ? sizeOf(s.line) : ''}">{s.line}</span>
  </span>
</button>

<style>
  .story { position: relative; display: flex; align-items: flex-end; width: 100%; height: 100%; min-width: 0; min-height: 0; padding: 12px; border-radius: 22px; overflow: hidden; isolation: isolate; text-align: left; color: var(--ink); box-shadow: var(--shadow); }
  img { position: absolute; inset: 0; z-index: -1; width: 100%; height: 100%; object-fit: cover; object-position: 50% 30%; transition: transform 600ms var(--ease-out); }
  .words { display: grid; gap: 2px; width: 100%; padding: 10px 14px 12px; border-radius: 16px; text-shadow: none; }
  .words.onpic { box-shadow: var(--glass-shine); }
  :global([data-scheme="dark"]) .onpic { --pane: 78%; } /* a white picture must not come through under pale words */
  .by { font-size: 14px; font-weight: 700; color: var(--accent); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .say { font-size: 18px; font-weight: 700; line-height: 1.32; overflow-wrap: anywhere; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 3; line-clamp: 3; overflow: hidden; }
  .big { padding: 20px; border-radius: 26px; }
  .big .words { width: auto; max-width: min(680px, 100%); padding: 16px 24px 20px; border-radius: 22px; }
  .big .by { font-size: 16px; }
  .big .say { font-family: var(--serif); font-size-adjust: none; font-weight: 400; font-size: 52px; line-height: 1.06; letter-spacing: -0.012em; -webkit-line-clamp: 4; line-clamp: 4; }
  .big .say.l { font-size: 38px; line-height: 1.1; }
  .big .say.m { font-size: 28px; line-height: 1.18; -webkit-line-clamp: 5; line-clamp: 5; }
  @container paper (max-width: 860px) { .big .say.xl { font-size: 38px; } .big .say.l { font-size: 30px; } .big .say.m { font-size: 23px; } .big { padding: 14px; } }
  .topic { position: absolute; top: 12px; left: 12px; display: flex; align-items: baseline; gap: 9px; max-width: calc(100% - 24px); padding: 6px 15px 7px; border-radius: 999px; font-size: 19px; font-weight: 700; line-height: 1.25; text-shadow: none; }
  .topic.onpic { box-shadow: var(--glass-shine); }
  .topic small { font-size: 13.5px; font-weight: 500; color: var(--ink-soft); white-space: nowrap; }
  .big .topic { top: 20px; left: 20px; padding: 8px 20px 9px; font-size: 25px; }
  .big .topic small { font-size: 15px; }
  .topic svg { align-self: center; color: var(--good); width: 17px; height: 17px; fill: none; stroke: currentColor; stroke-width: 2.2; stroke-linecap: round; stroke-linejoin: round; }
  .story:active:not(:disabled) img { transform: scale(1.01); }
  @media (hover: hover) and (pointer: fine) { .story:hover:not(:disabled) img { transform: scale(1.03); } }
  @media (max-width: 1500px) { .big .say { font-size: 44px; } .big .say.l { font-size: 33px; } .big .say.m { font-size: 25px; } .say { font-size: 16px; } }
  @media (max-width: 720px) { .big { padding: 10px; border-radius: 22px; } .big .words { padding: 12px 16px 14px; border-radius: 16px; } .big .say { font-size: 31px; } .big .say.l { font-size: 25px; } .big .say.m { font-size: 20px; } }
  @media (prefers-reduced-motion: reduce) { img { transition: none; } }
</style>
