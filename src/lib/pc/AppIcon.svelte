<!-- The real icon of an app or a game. A drawn sign only when it has none: the mark of Windows for a part of it, a prompt for a command
     line tool, else its first letter. -->
<script lang="ts">
  import { near } from "$lib/media/near";
  import { iconOf, lostIcon, wantIcon } from "./icons.svelte";

  let { id, name, icon = null, tool = false, windows = false, wait = false, px = 34 }: { /** "" for one that is not installed any more */ id: string; name: string; icon?: string | null; tool?: boolean; /** a part of Windows itself */ windows?: boolean; /** its id is not known yet */ wait?: boolean; /** how large it stands */ px?: number } = $props();
  let broken = $state(""); // a picture that would not load shows the sign
  let ready = $state(false);
  let close = $state(false); // on screen or nearly
  $effect(() => { if (close && id && !icon) wantIcon(id); }); // also when the list comes back with a new version of the app
  const src = $derived(id ? iconOf(id, icon) : wait ? undefined : null);
  // One the browser still has shows at once, with no fade.
  const here = (i: HTMLImageElement) => { if (i.complete && i.naturalWidth) ready = true; };
</script>

<span class="ic" class:sign={src === null || src === broken} style:--px="{px}px" aria-hidden="true" use:near={() => (close = true)}>
  {#if src && src !== broken}<img {@attach here} {src} alt="" class:in={ready} draggable="false" decoding="async" onload={() => (ready = true)} onerror={() => { broken = src; if (id && !icon) lostIcon(id, src); }} />
  {:else if src === undefined}<i></i>
  {:else if windows}<svg class="win" viewBox="0 0 24 24"><path d="M4 5.8l7-1v6.7H4zM12.6 4.6L20 3.5v8h-7.4zM4 13h7v6.7l-7-1zM12.6 13H20v8l-7.4-1.1z" /></svg>
  {:else if tool}<svg viewBox="0 0 24 24"><path d="M6 8l4 4-4 4M12.5 16H18" /></svg>
  {:else}{(name.match(/[\p{L}\p{N}]/u)?.[0] ?? "·").toUpperCase()}{/if}
</span>

<style>
  .ic { flex: none; display: grid; place-items: center; width: var(--px); height: var(--px); }
  .sign { color: var(--accent); font-family: var(--serif); font-style: italic; font-size: calc(var(--px) * 0.9); line-height: 1; font-size-adjust: none; } /* as large as a real one, with nothing around it */
  i { width: 100%; height: 100%; border-radius: calc(var(--px) * 0.29); background: var(--hover); } /* its place, until the picture is here */
  img { width: 100%; height: 100%; object-fit: contain; opacity: 0; transition: opacity 180ms var(--ease-out); }
  img.in { opacity: 1; }
  svg { width: 100%; height: 100%; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .win { width: 65%; height: 65%; fill: color-mix(in srgb, var(--ink) 45%, transparent); stroke: none; } /* quiet: it is no app */
</style>
