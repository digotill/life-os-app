<!-- One thing with all it has: its picture, its fields and what to do with it. Under its row, or beside the list where there is room.
     A field is saved when it is left, and the page lets nobody go before that (`hold`). -->
<script lang="ts">
  import { untrack } from "svelte";
  import { openLink } from "$lib/home/home";
  import { keepPhoto } from "$lib/home/photo";
  import { hold } from "$lib/mind/autosave";
  import Select from "$lib/ui/Select.svelte";
  import Pic from "./Pic.svelte";
  import { shop } from "./shop.svelte";
  import { badPrice, bareLink, type Album, type Thing } from "./shop-logic";
  import { keepShoppingPhoto } from "./shopping";

  let { t, role = "", album, albums, wide = false, first = false, onmove, ongot, onlet, onremove, onask }: {
    t: Thing; role?: Album["role"]; album: string; albums: string[]; wide?: boolean; /** the name is typed next */ first?: boolean;
    onmove: (to: string) => void; ongot: () => void; onlet: () => void; onremove: () => void; /** without it there is nothing to ask */ onask?: () => void;
  } = $props();

  const KEYS = ["name", "price", "link", "why"] as const;
  const fields = (t: Thing) => ({ name: t.unnamed ? "" : t.name, price: t.price, link: t.link, why: t.why });
  // svelte-ignore state_referenced_locally
  let was = fields(t);
  let draft = $state({ ...was });
  // What the shop said, or another computer, comes into the fields that nobody has typed in.
  $effect(() => { const now = fields(t); untrack(() => { for (const k of KEYS) if (draft[k] === was[k]) draft[k] = now[k]; was = now; }); });

  async function save(): Promise<boolean> {
    if (!draft.name.trim() && !t.unnamed) draft.name = t.name; // a thing keeps its name until it gets another
    refused = { price: badPrice(draft.price) && draft.price, link: bareLink(draft.link) ? draft.link : "" };
    const bad = refused.price ? "price" : refused.link ? "link" : "", now = fields(t);
    const sent = { ...draft, ...(refused.price ? { price: now.price } : {}), ...(refused.link ? { link: now.link } : {}) }; // the good fields are saved all the same
    if (KEYS.every((k) => sent[k].trim() === now[k])) return !bad;
    const ok = await shop.set(t.id, sent);
    if (ok) { const file = fields(t); for (const k of KEYS) if (draft[k] === sent[k]) draft[k] = file[k]; }
    return ok && !bad;
  }
  let refused = $state({ price: "", link: "" }); // the words that were not taken: the note goes when they change
  const wrong = (k: string) => (k === "price" && refused.price && refused.price === draft.price ? badPrice(draft.price) : k === "link" && refused.link && refused.link === draft.link ? "The rest of the link is missing" : "");
  /** Before the page goes: what holds it back gets the cursor. */
  async function leave() {
    const ok = await save(), at = wrong("price") ? "price" : wrong("link") ? "link" : "";
    if (!ok && at) document.getElementById(`${id}-${at}`)?.focus();
    return ok;
  }
  const typed = $derived.by(() => { const now = fields(t); return KEYS.some((k) => draft[k].trim() !== now[k]); });
  $effect(() => { if (typed) return hold(leave); }); // only then: a thing that is just open holds nothing back
  const keys = (k: (typeof KEYS)[number]) => (e: KeyboardEvent & { currentTarget: HTMLInputElement }) => {
    if (e.key === "Enter") { e.preventDefault(); save(); }
    else if (e.key === "Escape" && draft[k] !== was[k]) { e.preventDefault(); e.stopPropagation(); draft[k] = was[k]; } // the words go, the thing stays open
  };

  let pick = $state<HTMLInputElement>();
  async function picture(f: File | null) {
    if (!f) return;
    try { const photo = await keepPhoto(f, keepShoppingPhoto); await shop.set(t.id, { photo }); } catch (e) { shop.problem = String(e); }
  }
  const asking = $derived(shop.reading.has(t.id));
  const id = $props.id();
</script>

{#snippet field(k: (typeof KEYS)[number], label: string, hint: string, wideField = false)}
  <div class="f" class:whole={wideField}>
    <span class="top"><label for="{id}-{k}">{label}</label>{#if wrong(k)}<span class="wrong" role="alert" id="{id}-{k}-no">{wrong(k)}</span>{/if}</span>
    <input id="{id}-{k}" class="field" bind:value={draft[k]} placeholder={hint} autocomplete="off" aria-invalid={!!wrong(k) || undefined} aria-describedby={wrong(k) ? `${id}-${k}-no` : undefined} inputmode={k === "price" ? "decimal" : k === "link" ? "url" : undefined} onchange={save} onkeydown={keys(k)} {@attach (el) => { if (first && k === "name") el.focus({ preventScroll: true }); }} />
  </div>
{/snippet}

<section class="details" class:wide aria-label={t.name} data-tell="All about one thing, saved as you type it.">
  <button class="pic art-host" aria-label="{t.photo ? "Change" : "Add"} the picture of {t.name}" onclick={() => pick?.click()}>
    <Pic name={t.name} photo={t.photo} {role} />
    <span class="chg">{t.photo ? "Change" : "Add a picture"}</span>
  </button>
  <input bind:this={pick} type="file" accept="image/*" hidden aria-label="Picture of {t.name}" onchange={(e) => { const f = e.currentTarget.files?.[0] ?? null; e.currentTarget.value = ""; picture(f); }} />
  <div class="all">
    {#if t.unnamed && !asking}<p class="calm">{t.link ? "The shop does not say what it is. Type its name here, or paste a picture." : "Type what it is."}</p>{/if}
    <div class="fields">
      {@render field("name", "Name", "Headphones", true)}
      {@render field("price", "Price", "£45")}
      <div class="f"><span class="lb">Album</span><Select value={album} label="Album of {t.name}" options={album ? albums : [{ value: "", label: "Choose one" }, ...albums]} onchange={onmove} /></div>
      {@render field("why", "Why do you want it?", "Calls in a loud house", true)}
      {@render field("link", "Link", "shop.com/headphones", true)}
    </div>
    <div class="acts">
      {#if t.link}<button class="btn" onclick={() => openLink(t.link).catch((e) => (shop.problem = String(e)))}>Open the shop</button>{/if}
      {#if album}
        <button class="btn" onclick={ongot}>Got it</button>
        <button class="btn" onclick={onlet}>Let go</button>
        {#if onask}<button class="btn ask" onclick={onask}>Will I regret it?</button>{/if}
      {/if}
      <button class="btn del" onclick={onremove}>Delete</button>
    </div>
  </div>
</section>

<style>
  .details { display: grid; grid-template-columns: 168px minmax(0, 1fr); gap: 20px; padding: 6px 0 22px; animation: in 180ms var(--ease-out) backwards; }
  .details.wide { grid-template-columns: minmax(0, 1fr); padding: 0; }
  @keyframes in { from { opacity: 0; transform: translateY(-4px); } }
  .pic { position: relative; display: block; width: 100%; padding: 0; aspect-ratio: 1; border-radius: 18px; overflow: hidden; background: var(--hover); box-shadow: var(--shadow); transition: transform 160ms var(--ease-out); }
  .wide .pic { aspect-ratio: 4 / 3; border-radius: 22px; }
  .pic:active { transform: scale(0.99); }
  .chg { position: absolute; right: 10px; bottom: 10px; padding: 4px 12px; border-radius: 999px; font-size: 13px; font-weight: 600; background: var(--glass-solid); color: var(--ink); opacity: 0; transition: opacity 150ms var(--ease-out); }
  .pic:hover .chg, .pic:focus-visible .chg { opacity: 1; }
  .all { min-width: 0; display: grid; align-content: start; gap: 14px; }
  .fields { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 12px; }
  .f { display: grid; gap: 4px; min-width: 0; align-content: start; }
  .whole { grid-column: 1 / -1; }
  label, .lb { font-size: 13.5px; font-weight: 600; color: var(--ink-soft); }
  .top { display: flex; justify-content: space-between; gap: 8px; }
  .wrong { white-space: nowrap; font-size: 13.5px; font-weight: 600; color: var(--bad); }
  .f :global(.sel) { width: 100%; min-height: 36px; }
  .calm { margin: 0; font-size: 14.5px; color: var(--ink-soft); }
  .acts { display: flex; flex-wrap: wrap; gap: 8px; }
  .del { margin-left: auto; color: var(--ink-soft); background: none; border-color: transparent; box-shadow: none; }
  @media (hover: none), (max-width: 720px) { .chg { opacity: 1; } }
  @media (max-width: 720px) {
    .details { grid-template-columns: minmax(0, 1fr); gap: 14px; padding: 4px 0 20px; }
    .pic { aspect-ratio: 16 / 10; }
    .acts .btn { flex: 1 1 auto; }
    .acts .del { flex: 0 1 auto; }
  }
</style>
