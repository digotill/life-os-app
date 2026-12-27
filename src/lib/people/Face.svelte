<!-- The round face of somebody: cut out of the photo that shows it best, else the first letter of the name. -->
<script module lang="ts">
  import { facePicture } from "./api";
  // Asked for once in a visit. The file stays where it is, so the same face shows at once on the way back.
  const files = new Map<string, Promise<string>>(), here = new Map<string, string>();
  const get = (face: string) => {
    if (!files.has(face)) files.set(face, facePicture(face).then((f) => { here.set(face, f); return f; }, () => { files.delete(face); return ""; }));
    return files.get(face)!;
  };
  /** All of it was deleted: no old face shows again. */
  export const forgetFaces = () => { files.clear(); here.clear(); };
</script>

<script lang="ts">
  import { url } from "$lib/media/library";
  import { letterOf } from "./people-logic";

  let { face = "", name = "", size = 96 }: { face?: string; name?: string; size?: number } = $props();
  let file = $derived(here.get(face) ?? "");
  let broken = $state("");
  $effect(() => {
    const f = face;
    if (!f || here.has(f)) return;
    let live = true;
    get(f).then((x) => { if (live) file = x; });
    return () => { live = false; };
  });
</script>

<span class="face" style:--size="{size}px" aria-hidden="true">
  {#if name}<i>{letterOf(name)}</i>{/if}
  {#if file && broken !== file}<img src={url(file)} alt="" draggable="false" decoding="async" onerror={() => (broken = file)} />{/if}
</span>

<style>
  .face { position: relative; flex: none; display: grid; place-items: center; width: var(--size); height: var(--size); border-radius: 50%; overflow: hidden; background: linear-gradient(var(--accent-tint), var(--accent-tint)), var(--bg); color: var(--accent); }
  i { font-family: var(--serif); font-size: calc(var(--size) * 0.46); font-size-adjust: none; line-height: 1; }
  img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; animation: come 180ms var(--ease-out); }
  @keyframes come { from { opacity: 0; } }
</style>
