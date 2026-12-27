<!-- The details of a piece, in place of its name: press the picture or the name to open it. -->
<script lang="ts">
  import Select from "$lib/ui/Select.svelte";
  import { takeFocus } from "$lib/run";
  import { onBack } from "$lib/ui/back";
  import type { Piece } from "$lib/home/home";
  import { keepPhoto } from "$lib/home/photo";

  let { p, options, onsave, onclose }: { p: Piece; options: string[]; onsave: (to: () => Promise<Omit<Piece, "line" | "raw">>) => Promise<boolean>; onclose: () => void } = $props();
  // svelte-ignore state_referenced_locally
  let to = $state({ name: p.name, category: p.category || "Other", price: p.price, link: p.link });
  let file = $state<File | null>(null);
  let pick = $state<HTMLInputElement>();
  let busy = $state(false);
  $effect(() => onBack(onclose)); // Android's Back closes it first

  async function save(e: SubmitEvent) {
    e.preventDefault();
    if (busy || !to.name.trim()) return;
    busy = true;
    const d = { ...to, category: !p.category && to.category === "Other" ? p.category : to.category }, f = file;
    // The new photo is saved first: when that fails the line keeps its old one, and the form stays open.
    if (await onsave(async () => ({ ...d, photo: f ? await keepPhoto(f) : p.photo }))) onclose();
    else busy = false;
  }
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && onclose()} />

<form class="ed" onsubmit={save} aria-label="Edit {p.name}">
  <input class="field" bind:value={to.name} placeholder="Name" aria-label="New name" use:takeFocus />
  <Select bind:value={to.category} label="New category" options={options.includes(to.category) ? options : [...options, to.category]} />
  <input bind:this={pick} type="file" accept="image/*" hidden aria-label="New photo" onchange={(e) => (file = e.currentTarget.files?.[0] ?? null)} />
  <button type="button" class="btn sm photo" class:on={file} onclick={() => pick?.click()}><span>{file ? file.name : p.photo ? "Change photo" : "Add photo"}</span></button>
  <div class="end">
    <button type="button" class="btn sm" onclick={onclose}>Cancel</button>
    <button class="btn pri sm" disabled={busy || !to.name.trim()}>Save</button>
  </div>
</form>

<style>
  .ed { display: grid; grid-template-columns: minmax(0, 1fr); gap: 8px; animation: in 180ms var(--ease-out) backwards; }
  @keyframes in { from { opacity: 0; transform: translateY(-4px); } }
  .photo { color: var(--ink-soft); }
  .photo span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .photo.on { color: var(--accent); border-color: var(--accent); }
  .end { display: flex; flex-wrap: wrap; gap: 8px; justify-content: flex-end; }
  @media (max-width: 720px) { .field { min-height: 44px; font-size: 16px; } .end .btn { flex: 1; } }
</style>
