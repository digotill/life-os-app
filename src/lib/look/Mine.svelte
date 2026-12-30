<!-- The gallery of your own pictures: the folder Wallpapers and what Wallpaper Engine saved (wall.rs), and any file. A moving one gives a still
     picture. One that is only in OneDrive comes down when it is pressed, never for its preview. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { url, type Clip } from "$lib/media/library";
  import { makeThumbs } from "$lib/media/thumbs";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import { takeOwn } from "./wall.svelte";

  let { on, onback, ontaken, onsay }: { /** your own picture is the wallpaper now */ on: boolean; onback: () => void; ontaken: () => void; onsay: (text: string) => void } = $props();
  let list = $state<Clip[] | null>(null);
  const KEY = "wall.mine"; // which one was taken, kept on this computer
  let taken = $state(localStorage.getItem(KEY));
  let busy = $state(""); // the key of the one that is made ready
  let file = $state<HTMLInputElement>();
  const film = (c: Clip) => /\.mp4$/i.test(c.path);

  $effect(() => {
    let live = true;
    const stops: (() => void)[] = [];
    invoke<Clip[]>("walls_list").then((l) => {
      if (!live) return;
      list = l;
      const done = (key: string, path: string) => { const c = list?.find((c) => c.key === key); if (c) c.thumb = path; };
      const seen = new Set(l.map((c) => c.key));
      for (const v of [false, true]) { const some = l.filter((c) => film(c) === v && !c.cloud); if (some.length) stops.push(makeThumbs(some, v, seen, Object.fromEntries(some.filter((c) => c.thumb).map((c) => [c.key, 1])), done, () => {})); }
    }, (e) => { if (live) { list = []; onsay(String(e)); } });
    return () => { live = false; stops.forEach((s) => s()); };
  });

  async function take(key: string, src: string, moving: boolean) {
    if (busy) return;
    busy = key;
    try {
      const wide = await takeOwn(src, moving);
      localStorage.setItem(KEY, (taken = key));
      ontaken();
      if (wide < 2880) onsay(`This picture is ${wide} wide. A larger one looks sharper.`);
      else if (moving) onsay("A moving wallpaper shows as a still picture.");
    } catch (e) { onsay(String(e)); }
    busy = "";
  }
  async function own(e: Event & { currentTarget: HTMLInputElement }) {
    const f = e.currentTarget.files?.[0];
    e.currentTarget.value = "";
    if (!f) return;
    const src = URL.createObjectURL(f);
    await take("file", src, f.type.startsWith("video/"));
    URL.revokeObjectURL(src);
  }
</script>

<button class="tile" onclick={onback}><i><svg viewBox="0 0 16 16"><path d="M10 3.5L5.5 8l4.5 4.5" /></svg></i><span>Back</span></button>
<button class="tile" onclick={() => file?.click()} disabled={!!busy}><i><svg viewBox="0 0 16 16"><path d="M8 3v10M3 8h10" /></svg></i><span>{busy === "file" ? "Making it ready…" : "Open a file"}</span></button>
<input type="file" accept="image/*,video/mp4" hidden bind:this={file} onchange={own} />
{#if list === null}
  {#each { length: 6 } as _}<div class="tile"><i><Skeleton h={62} /></i></div>{/each}
{:else}
  {#each list as c (c.key)}
    <button class="tile" aria-pressed={on && taken === c.key} aria-busy={busy === c.key} disabled={!!busy && busy !== c.key} onclick={() => take(c.key, url(c.path), film(c))}>
      <i style:background-image={c.thumb ? `url("${url(c.thumb)}")` : undefined}>{#if !c.thumb}<svg viewBox="0 0 16 16"><path d={c.cloud ? "M4.6 12.2a2.8 2.8 0 0 1 .2-5.6 3.6 3.6 0 0 1 6.9.8 2.5 2.5 0 0 1-.3 4.8z" : film(c) ? "M6 4.5v7l5.5-3.5z" : "M3 11.5l3.4-3.6 2.4 2.4 1.7-1.6L13 11.5"} /></svg>{/if}</i>
      <span>{busy === c.key ? (c.cloud ? "Comes from OneDrive…" : "Making it ready…") : c.name}</span>
    </button>
  {/each}
{/if}
