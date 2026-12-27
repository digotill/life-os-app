<!-- A paired phone's one line at the top (laptop away, sending, adding files), the changes the laptop did not take,
     and what another app shared. Mounted by door.ts, never in the window. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { keepPhoto } from "$lib/home/photo";
  import { shared } from "$lib/shopping/shop-logic";
  import { addThing, keepShoppingPhoto } from "$lib/shopping/shopping";
  import { link, type Share } from "./link.svelte";

  let { add, dropShare, forget }: {
    add: (files: File[], kind: string) => Promise<{ copied: number; skipped: number }>;
    dropShare: (s: Share) => Promise<void>;
    forget: (id: string) => void;
  } = $props();

  const many = (n: number, one: string) => `${n} ${n === 1 ? one : one + "s"}`;
  function when(ms: number) {
    const d = new Date(ms), t = d.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
    return d.toDateString() === new Date().toDateString() ? t : `${d.toLocaleDateString([], { day: "numeric", month: "short" })} ${t}`;
  }
  const line = $derived(
    link.progress || link.note
    || (link.away ? `Laptop away${link.at ? `, as of ${when(link.at)}` : ""}${link.waiting ? `. ${link.waiting} waiting` : ""}`
      : link.waiting ? `Sending ${many(link.waiting, "change")}`
      : link.lost.length ? `${many(link.lost.length, "change")} not taken. Show` : ""));
  // The shell's room at the top grows by this much (+layout.svelte).
  $effect(() => { document.documentElement.style.setProperty("--away", line ? "30px" : "0px"); });
  $effect(() => { if (link.note) { const t = setTimeout(() => (link.note = ""), 6000); return () => clearTimeout(t); } });

  let lostBox: HTMLDialogElement | undefined = $state();
  let shareBox: HTMLDialogElement | undefined = $state();
  let busy = $state(false);
  let problem = $state("");
  const files = $derived(link.share?.files.filter((f) => /^(image|video)\//.test(f.type)) ?? []);
  $effect(() => {
    if (link.share && !shareBox?.open) shareBox?.showModal();
    if (!link.share && shareBox?.open) shareBox.close();
  });
  $effect(() => { if (!link.lost.length && lostBox?.open) lostBox.close(); });

  async function take(s: Share, job: () => Promise<unknown>, said: (r: any) => string) {
    busy = true; problem = "";
    try {
      const r = await job();
      link.note = said(r);
      await dropShare(s);
    } catch (e) { problem = String(e); }
    busy = false;
  }
  const toPhotos = (s: Share) => take(s, () => add(files, "photos"), (r) => (r.copied ? `Added ${many(r.copied, "photo")}.` : "Those photos are there already."));
  const toTodo = (s: Share) => take(s, () => invoke("plan_item_add", { file: "todo.md", text: s.text, date: "" }), () => "Added to your to-do list.");
  const picture = $derived(files.length === 1 && files[0].type.startsWith("image/") ? files[0] : undefined);
  /** It waits on the page for its album. */
  const toShopping = (s: Share) => take(s, async () => addThing("", { ...shared(s.text), ...(picture ? { photo: await keepPhoto(picture, keepShoppingPhoto) } : {}) }), (p) => (p?.again ? "That is in Shopping already." : "Added to Shopping."));
</script>

{#if line}
  {#if !link.away && !link.progress && !link.note && link.lost.length && !link.waiting}
    <button class="line" onclick={() => lostBox?.showModal()}>{line}</button>
  {:else}<div class="line" class:away={link.away} role="status">{line}</div>{/if}
{/if}

<dialog bind:this={lostBox} class="card scrolls whole" aria-labelledby="lost-title">
  <h2 id="lost-title">Not taken by the laptop</h2>
  {#each link.lost as c (c.id)}
    <div class="one">
      <p>{c.text}</p>
      <p class="why">{c.why}</p>
      <button class="btn sm" onclick={() => navigator.clipboard.writeText(c.text)}>Copy text</button>
      <button class="btn sm" onclick={() => forget(c.id)}>Discard</button>
    </div>
  {/each}
  <button class="btn" onclick={() => lostBox?.close()}>Close</button>
</dialog>

<dialog bind:this={shareBox} class="card scrolls whole" aria-labelledby="share-title">
  {#if link.share}
    {@const s = link.share}
    <h2 id="share-title">Add to Life OS?</h2>
    {#if s.text}<p class="text">{s.text}</p>{/if}
    {#if files.length}<p>{many(files.length, "file")}</p>{/if}
    {#if problem}<p class="why" role="alert">{problem}</p>{/if}
    <div class="acts">
      {#if files.length}<button class="btn pri" disabled={busy || link.away} onclick={() => toPhotos(s)}>{link.away ? "Laptop away" : "Add to Photos"}</button>{/if}
      {#if s.text}<button class="btn" class:pri={!files.length} disabled={busy} onclick={() => toTodo(s)}>Add to to-do</button>{/if}
      {#if picture || (s.text && !files.length)}<button class="btn" disabled={busy || (link.away && !!picture)} onclick={() => toShopping(s)}>Add to Shopping</button>{/if}
      <button class="btn" disabled={busy} onclick={() => dropShare(s)}>Discard</button>
      <button class="btn" onclick={() => shareBox?.close()}>Later</button>
    </div>
  {/if}
</dialog>

<style>
  .line {
    position: fixed; z-index: 60; top: env(safe-area-inset-top, 0px); left: 0; right: 0; height: 30px;
    text-align: center; line-height: 30px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; border: 0; padding: 0 16px;
    font: inherit; font-size: 12.5px; color: var(--ink-soft); background: var(--card-2);
  }
  .away { color: var(--ink); font-weight: 600; }
  dialog { width: min(420px, calc(100vw - 32px)); max-height: 80dvh; overflow-y: auto; padding: 20px; --edge: 20px; color: var(--ink); }
  dialog.scrolls.whole { margin-inline: auto; } /* in the middle: `.whole` alone takes the margin at the right */
  dialog::backdrop { background: rgb(0 0 0 / 0.35); }
  h2 { margin: 0 0 12px; font-size: 18px; }
  p { margin: 0 0 8px; }
  .text { display: -webkit-box; -webkit-line-clamp: 6; line-clamp: 6; -webkit-box-orient: vertical; overflow: hidden; overflow-wrap: anywhere; }
  .why { font-size: 13px; color: var(--ink-soft); }
  .one { padding: 10px 0; border-top: 1px solid var(--card-line); overflow-wrap: anywhere; }
  .acts { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 12px; }
</style>
