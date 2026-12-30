<!-- What plays, as one small cover in the frame of the app. It is there while something plays, and five minutes after
     a pause; `on` tells the frame, which makes room for it. A press pauses it or goes on. A right click, the menu key or a hold shows the song and a way to Music. -->
<script lang="ts">
  import { goto } from "$app/navigation";
  import { whileShown } from "$lib/shell/keep.svelte";
  import { now } from "./now.svelte";
  import { byLine } from "./play-logic";
  import { player } from "./own.svelte";
  import PicMenu, { menuAt, type Menu } from "./PicMenu.svelte";
  import Sleeve from "./Sleeve.svelte";

  let { on = $bindable(false) }: { on?: boolean } = $props();
  const REST = 5 * 60_000;
  whileShown(() => now.watch());
  $effect(() => now.own(player.playing));

  const p = $derived(now.list[0]);
  let last = $state(""); // the player that played while we looked
  $effect(() => {
    if (p?.playing) { last = p.id; return; }
    if (!last) return;
    const t = setTimeout(() => (last = ""), REST);
    return () => clearTimeout(t);
  });
  const shown = $derived(p?.playing ? p : now.list.find((x) => x.id === last));
  const there = $derived(!!shown); // by itself: `shown` is new with every tick of a song
  $effect.pre(() => { on = there; return () => { on = false; }; });
  const can = $derived(shown && (shown.playing ? shown.can.pause : shown.can.play));
  const what = $derived(shown ? [shown.title || shown.app, byLine(shown)].filter(Boolean) : []);
  let held = { pic: "", tint: "" }; // the last ones that were ready
  const look = $derived.by(() => { const l = now.lookOf(shown); return l.ready ? (held = l) : held; });
  let menu = $state<Menu>();
</script>

{#if on && shown}
  <button class="now-small" class:rest={!shown.playing} aria-label="{!can ? "Open Music" : shown.playing ? "Pause" : "Go on"}: {what[0]}"
    onclick={() => { if (can) now.press(shown.id, shown.playing ? "pause" : "play").catch(() => {}); else goto("/media/music"); }}
    oncontextmenu={(e) => (menu = menuAt(e, "What plays", [{ label: "Open Music", run: () => goto("/media/music") }], true, what))}>
    <Sleeve name={what[0]} src={look.pic} />
    {#if can}<svg viewBox="0 0 16 16" aria-hidden="true"><path d={shown.playing ? "M4.4 3.6h2.4v8.8H4.4zM9.2 3.6h2.4v8.8H9.2z" : "M5.4 3.6v8.8L12.2 8z"} /></svg>{/if}
  </button>
{/if}
{#if menu}<PicMenu {...menu} onclose={() => (menu = undefined)} />{/if}

<style>
  .now-small { position: relative; flex: none; display: grid; width: 36px; height: 36px; padding: 0; border-radius: 10px; box-shadow: var(--shadow); isolation: isolate; animation: in 220ms var(--ease-out) backwards; transition: transform 130ms var(--ease-out); }
  .now-small:active { transform: scale(0.95); }
  svg { position: absolute; inset: 0; width: 100%; height: 100%; padding: 9px; border-radius: inherit; fill: #fff; background: rgb(0 0 0 / 0.46); opacity: 0; transition: opacity 140ms var(--ease-out); }
  .rest svg, .now-small:focus-visible svg { opacity: 1; }
  .now-small:hover svg { opacity: 1; }
  @keyframes in { from { opacity: 0; transform: scale(0.8); } }
  @media (max-width: 720px) { .now-small { width: 44px; height: 44px; } svg { padding: 12px; } }
</style>
