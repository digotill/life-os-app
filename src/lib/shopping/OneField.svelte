<!-- "Paste a link or a picture, or type a name". A pasted link or picture is taken at once, a name with Enter. While the page
     shows, a picture can be pasted anywhere else on it too: then the open thing gets it, when there is one (`onpicture`). -->
<script lang="ts">
  import { isLink } from "$lib/home/home-logic";
  import { keepPhoto } from "$lib/home/photo";
  import { phone } from "$lib/phone";
  import { here, shows } from "$lib/shell/keep.svelte";
  import { bareLink } from "./shop-logic";
  import { keepShoppingPhoto, type Typed } from "./shopping";

  let { text = $bindable(""), label, onput, onpicture, onfail }: {
    text?: string; label: string;
    onput: (thing: Typed) => unknown;
    /** gives true when an open thing took the picture */ onpicture?: (photo: string) => Promise<boolean> | false;
    onfail: (why: string) => void;
  } = $props();

  const page = here();
  let field = $state<HTMLInputElement>(), pick = $state<HTMLInputElement>();
  let short = $state(""); // "https://" alone: nothing to add yet
  let busy = $state(false); // a picture gets smaller before it is saved

  function send(e: SubmitEvent) {
    e.preventDefault();
    const t = text.trim();
    if (!t) return field?.focus();
    if (bareLink(t)) { short = text; return field?.focus(); }
    text = ""; // empty at once, so a second Enter cannot add it twice
    onput(isLink(t) ? { link: t } : { name: t });
  }
  /** `here`: it was given to this field itself, so it is a new thing, whatever is open. */
  async function picture(f: File | null | undefined, here: boolean) {
    if (!f || busy) return;
    busy = true;
    try {
      const photo = await keepPhoto(new File([f], f.name && !/^image\.\w+$/.test(f.name) ? f.name : "Picture.png", { type: f.type }), keepShoppingPhoto);
      if (!here && (await onpicture?.(photo))) return;
      const name = text.trim();
      text = "";
      onput(name && !isLink(name) ? { name, photo } : { photo });
    } catch (e) { onfail(String(e)); }
    finally { busy = false; }
  }
  function paste(e: ClipboardEvent) {
    if (!shows(page) || page?.quiet || document.querySelector("[aria-modal=true]")) return; // another page or a window has it
    const f = [...(e.clipboardData?.files ?? [])].find((f) => f.type.startsWith("image/"));
    if (f) { e.preventDefault(); picture(f, e.target === field); return; }
    const t = e.clipboardData?.getData("text/plain").trim() ?? "";
    if (e.target === field && !text.trim() && isLink(t)) { e.preventDefault(); onput({ link: t }); }
  }
</script>

<svelte:window onpaste={paste} />

<form class="put rise" style="--d: 60ms" onsubmit={send}>
  <span class="in">
    <input class="field" bind:this={field} bind:value={text} placeholder={phone.current ? "Link, picture or name" : "Paste a link or a picture, or type a name"} aria-label={label} autocomplete="off" />
    <button type="button" class="pic" aria-label="Choose a picture" disabled={busy} onclick={() => pick?.click()}><svg viewBox="0 0 16 16" aria-hidden="true"><rect x="2" y="3" width="12" height="10" rx="2.4" /><circle cx="5.8" cy="6.6" r="1.2" /><path d="M3 11.6l3-2.8 2.2 2 2.4-2.6 2.6 2.6" /></svg></button>
  </span>
  <input bind:this={pick} type="file" accept="image/*" hidden aria-label="Picture of what you want" onchange={(e) => { const f = e.currentTarget.files?.[0]; e.currentTarget.value = ""; picture(f, true); }} />
  <button class="btn pri" disabled={busy}>{busy ? "Adding…" : "Add"}</button>
</form>

{#if short && short === text}<p class="short" role="alert">The rest of the link is missing.</p>{/if}

<style>
  .short { margin: 8px 2px 0 18px; font-size: 14.5px; font-weight: 600; color: var(--bad); }
  .put { display: flex; gap: 10px; max-width: 760px; }
  .in { position: relative; flex: 1; min-width: 0; }
  .field { width: 100%; min-height: 48px; padding: 8px 54px 8px 18px; border-radius: 16px; font-size: 16.5px; }
  .pic { position: absolute; right: 6px; top: 50%; translate: 0 -50%; display: grid; place-items: center; width: 40px; height: 40px; border-radius: 12px; color: var(--ink-soft); transition: background-color 150ms var(--ease-out); }
  .pic svg { width: 19px; fill: none; stroke: currentColor; stroke-width: 1.4; stroke-linecap: round; stroke-linejoin: round; }
  .btn { min-height: 48px; padding-inline: 24px; border-radius: 16px; font-size: 15.5px; }
  @media (hover: hover) and (pointer: fine) { .pic:hover { background: var(--hover); color: var(--accent); } }
  @media (max-width: 720px) { .put { gap: 8px; } .field { padding-left: 14px; font-size: 16px; } .pic { width: 44px; height: 44px; right: 2px; } .btn { padding-inline: 16px; } }
</style>
