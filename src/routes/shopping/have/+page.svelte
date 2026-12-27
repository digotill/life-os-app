<!-- What you have, a tile at the end of the Shopping wall: clothes for today, then what there is by category. All in closet.md and
     closet\. What is wanted stands in the album Clothes, and "Got it" there puts it here. -->
<script lang="ts">
  import { phone } from "$lib/phone";
  import { onBack } from "$lib/ui/back";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import { remember, sameOr } from "$lib/remember";
  import Select from "$lib/ui/Select.svelte";
  import { Sure } from "$lib/sure.svelte";
  import { attempt, takeFocus } from "$lib/run";
    import { invoke } from "@tauri-apps/api/core";
  import TabIcon from "$lib/icons/TabIcon.svelte";
  import Glide from "$lib/ui/Glide.svelte";
  import Art from "$lib/art/Art.svelte";
  import { clock } from "$lib/clock.svelte";
  import ClosetPic from "$lib/home/ClosetPic.svelte";
  import { dayNow } from "$lib/home/day.svelte";
  import { nowDegrees, oldSky } from "$lib/updates/logic";
  import type { CityWeather } from "$lib/updates/types";
  import { wearToday } from "$lib/wellbeing/today-logic";
  import ClosetEdit from "$lib/home/ClosetEdit.svelte";
  import { keepPhoto } from "$lib/home/photo";
  import { closet, addPiece, removePiece, setPiece, type Closet, type Piece } from "$lib/home/home";
  import { CATEGORIES, keysOf, rackTabs } from "$lib/home/home-logic";
  import { closes } from "$lib/shell/first.svelte";

  const kept = remember("closet", () => ({ data, sky, tab }));
  let data: Closet = $state.raw(kept.data ?? { items: [] });
  let problem = $state("");
  let tab: string = $state(kept.tab ?? "");
  const iconOf = (t: string) => (CATEGORIES.includes(t) ? t : "other"); // a kind of your own shares one icon
  let making = $state(false);
  let form = $state({ name: "", category: CATEGORIES[0] });
  let file = $state<File | null>(null);
  let filePick = $state<HTMLInputElement>();
  let editing = $state(""); // the key of the piece with its form open
  let shown = $state<Record<string, number>>({}); // cards per tab; Load more adds 60
  const FEW = 60;
  let loaded = $state(!!kept.data); // no empty line flashes before the first read

  async function load() {
    try { data = sameOr(data, await closet()); problem = ""; loaded = true; } catch (e) { problem = String(e); } // after a failed read the page does not say that there is nothing
  }
  load();
  $effect(() => {
    window.addEventListener("focus", load);
    return () => window.removeEventListener("focus", load);
  });

  const sure = new Sure();
  const run = (f: () => Promise<unknown>) => attempt(f, load, (m) => (problem = m));
  const tabs = $derived(rackTabs(data.items));
  const byTab = $derived(Map.groupBy(data.items, (p) => p.category || "Other"));
  const inTab = (c: string) => byTab.get(c) ?? [];
  const cur = $derived(tabs.includes(tab) ? tab : (tabs.find((t) => inTab(t).length) ?? tabs[0]));

  // Clothes for today: the same as on Overview, and "Something else" goes one further.
  const today = dayNow();
  let sky: CityWeather | null = $state.raw(kept.sky ?? null);
  invoke<CityWeather[]>("updates_weather").then((all) => (sky = all?.find((c) => c.here) ?? all?.[0] ?? null), () => {}); // no weather: clothes without it
  let turn = $state(0);
  const degrees = $derived(sky ? nowDegrees(sky, clock()) : null);
  const count = $derived(Math.floor(Date.parse(today.now) / 864e5) + turn);
  const wear = $derived(wearToday(data.items, degrees, count));
  const others = $derived(wearToday(data.items, degrees, count + 1).some((p, i) => p !== wear[i]));
  const worn = $derived(wear.map((p) => p.name).join(", "));
  const outside = $derived(sky && degrees !== null ? `, ${degrees} degrees${oldSky(sky, clock()) || !sky.rain ? "" : `. ${sky.rain}`}` : "");

  async function add(e: SubmitEvent) {
    e.preventDefault();
    if (!form.name.trim()) return;
    const f = file, name = form.name;
    form.name = ""; // empty at once, so a second Enter cannot add it twice
    if (await run(async () => addPiece(name, form.category, "", "", await keepPhoto(f)))) {
      tab = form.category || tab; file = null; if (filePick) filePick.value = ""; making = false;
    } else form.name = name;
  }
  const askFor = (c: string) => { form.category = c; making = true; };
  const pick = (set: (f: File | null) => void) => (e: Event & { currentTarget: HTMLInputElement }) => set(e.currentTarget.files?.[0] ?? null);
  const keys = $derived(keysOf(data.items));
  const key = (p: Piece) => keys.get(p) ?? "";
  const edit = (p: Piece) => { problem = ""; editing = key(p); };
  closes(() => editing, () => (editing = ""));
  const change = (p: Piece) => (to: () => Promise<Omit<Piece, "line" | "raw">>) => {
    let c = "";
    return run(async () => { const d = await to(); c = d.category; await setPiece(p, d); }).then((ok) => { if (ok && data.items.length && tabs.includes(c) && p.category !== c) tab = c; return ok; });
  };
  $effect(() => (phone.current && making ? onBack(() => (making = false)) : undefined)); // Android's Back closes the form first
  const del = (p: Piece) => sure.hit(key(p), () => run(() => removePiece(p)));
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && ((making = false), (problem = ""))} />

<header class="page-head">
  <div><h1 class="page-title rise" style="--d: 40ms">What you have</h1></div>
  <div class="acts rise" style="--d: 70ms">
    <a class="btn" href="/shopping"><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M9.5 3.5L5 8l4.5 4.5" /></svg>Shopping</a>
    <button class="btn pri" onclick={() => { making = !making; if (making) form.category = cur; }} aria-expanded={making}>
      <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" /></svg>Add piece
    </button>
  </div>
</header>

{#if making}
  <form class="card make" data-tell="A name, a kind, and a photo if you like." onsubmit={add}>
    <input class="field grow" bind:value={form.name} placeholder="Cream knit" aria-label="Name" use:takeFocus />
    <Select bind:value={form.category} label="Category" options={tabs} />
    <input bind:this={filePick} type="file" accept="image/*" hidden aria-label="Photo" onchange={pick((f) => (file = f))} />
    <button type="button" class="btn sm photo" class:on={file} onclick={() => filePick?.click()}>
      <svg viewBox="0 0 16 16" aria-hidden="true"><rect x="2" y="4" width="12" height="9" rx="2" /><circle cx="8" cy="8.5" r="2" /></svg><span>{file ? file.name : "Add photo"}</span>
    </button>
    <button class="btn pri" disabled={!form.name.trim()}>Add</button>
  </form>
{/if}

{#if problem}<p class="problem" role="alert">{problem}</p>{/if}

{#snippet cross()}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 5l6 6M11 5l-6 6" /></svg>{/snippet}
{#snippet away(p: Piece)}
  <button class="x" class:ask={sure.key === key(p)} aria-label={sure.key === key(p) ? `Confirm: delete ${p.name}` : `Delete ${p.name}`} onclick={() => del(p)} onblur={() => sure.key === key(p) && (sure.key = "")}>{#if sure.key === key(p)}Delete?{:else}{@render cross()}{/if}</button>
{/snippet}

{#if wear.length}
  <section class="fit pane bare rise" data-tell="Clothes for today, from what you have." style="--d: 110ms">
    <span class="pics">{#each wear as p (key(p))}<span class="pc"><ClosetPic name={p.name} category={p.category} photo={p.photo} /></span>{/each}</span>
    <div class="say"><span class="soft">For today{outside}</span><b>{worn}</b></div>
    {#if others}<button class="btn" onclick={() => turn++}>Something else</button>{/if}
  </section>
{/if}

<section class="have rise" style="--d: 140ms" data-tell={data.items.length ? "Your clothes by kind, each with its picture." : "Your clothes will stand here, each with its picture."}>
  {#if loaded && !data.items.length && !making}
    <div class="card none">
      <Art name="empty/closet" width={170} />
      <div><p>Add what you wear, with a photo if you like. Then clothes for the day stand here.</p><button class="btn pri" onclick={() => askFor(cur)}>Add the first piece</button></div>
    </div>
  {:else}
    <div class="tabs swipe" role="group" aria-label="Kind">
      <Glide />
      {#each tabs as t (t)}
        <button class="tab glide-chip" class:on={cur === t} aria-pressed={cur === t} onclick={() => (tab = t)}><TabIcon of="/shopping/have#{iconOf(t)}" on={cur === t} />{t}<span class="n">{inTab(t).length}</span></button>
      {/each}
    </div>
    {#key cur}
      <section class="panel pane bare cur" aria-label={cur}>
        {#each inTab(cur).slice(0, shown[cur] ?? FEW) as p (key(p))}
          <div class="piece">
            <button class="pic art-host" aria-label="Edit {p.name}" onclick={() => edit(p)}><ClosetPic name={p.name} category={p.category} photo={p.photo} /></button>
            {#if editing === key(p)}<ClosetEdit {p} options={tabs} onsave={change(p)} onclose={() => (editing = "")} />{:else}
              <div class="row"><button class="nm" onclick={() => edit(p)}>{p.name}</button>{@render away(p)}</div>
            {/if}
          </div>
        {:else}
          {#if loaded}
            <div class="nothing"><p>No {cur.toLowerCase()} yet.</p><button class="btn sm" onclick={() => askFor(cur)}>Add {cur.toLowerCase()}</button></div>
          {:else}{#each [4, 5, 4, 5] as lines}<div class="piece"><Skeleton {lines} h={200} /></div>{/each}{/if}
        {/each}
      </section>
    {/key}
    {#if inTab(cur).length > (shown[cur] ?? FEW)}<button class="btn more" onclick={() => (shown[cur] = (shown[cur] ?? FEW) + FEW)}>Load more <span class="n">{shown[cur] ?? FEW} of {inTab(cur).length}</span></button>{/if}
  {/if}
</section>

<style>
  .page-head .btn svg { margin-left: -2px; }
  .make { display: flex; flex-wrap: wrap; gap: 10px; padding: 12px 12px 12px 18px; margin-bottom: 14px; align-items: center; transform-origin: top right; }
  .make .grow { flex: 1 1 200px; }
  .photo { max-width: 150px; color: var(--ink-soft); }
  .photo span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .photo.on { color: var(--accent); border-color: var(--accent); }
  .soft { margin: 0; font-size: 14.5px; color: var(--ink-soft); }
  .problem { margin: 0 0 12px; color: var(--accent); font-size: 14px; }

  .piece { min-width: 0; display: grid; grid-template-columns: minmax(0, 1fr); align-content: start; gap: 2px; }
  .pic { position: relative; display: block; width: 100%; padding: 0; overflow: hidden; aspect-ratio: 3 / 4; border-radius: 18px; background: var(--hover); box-shadow: var(--shadow); transition: transform 160ms var(--ease-out); }
  .pic:active { transform: scale(0.98); }
  .piece :global(.ed) { margin-top: 10px; }
  .row { display: flex; align-items: center; gap: 4px; min-height: 34px; margin-top: 6px; }
  .nm { flex: 1; min-width: 0; padding: 0; text-align: left; font-size: 16px; font-weight: 700; line-height: 1.3; overflow: hidden; overflow-wrap: anywhere; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 3; line-clamp: 3; }
  .x { position: relative; flex: none; width: 28px; height: 28px; border-radius: 50%; display: grid; place-items: center; color: var(--ink-faint); opacity: 0; transition: opacity 150ms var(--ease-out), background-color 150ms var(--ease-out); }
  .x svg { width: 12px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  .piece:hover .x, .x:focus-visible { opacity: 1; }
  .x.ask { width: auto; padding: 0 8px; border-radius: 14px; opacity: 1; font-size: 12.5px; font-weight: 600; color: var(--accent); }

  .fit { display: flex; align-items: center; gap: 22px; margin: 0 0 24px; padding: 18px 0; border: solid var(--card-line); border-width: 1px 0; }
  .pics { flex: none; display: flex; gap: 8px; }
  .pc { position: relative; width: 74px; aspect-ratio: 3 / 4; border-radius: 12px; overflow: hidden; background: var(--hover); }
  .say { flex: 1; min-width: 0; display: grid; gap: 2px; overflow-wrap: anywhere; }
  .say b { font-size: 20px; font-weight: 700; line-height: 1.3; }

  .tabs { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; margin: 12px 0 16px; --glide: var(--accent); --glide-shadow: none; }
  .tab { --ic-m: 0; display: inline-flex; align-items: center; gap: 8px; min-height: 32px; padding: 0 14px; border-radius: 999px; font-weight: 600; color: var(--ink-soft); transition: color 150ms var(--ease-out), transform 120ms var(--ease-out); }
  .tab:active { transform: scale(0.97); }
  .tab.on { color: var(--accent-ink); --ic-lit: var(--fill-label); }
  .n { font-size: 12.5px; font-variant-numeric: tabular-nums; }
  .more { margin-top: 16px; }
  .panel { display: grid; grid-template-columns: repeat(auto-fill, minmax(158px, 1fr)); gap: 16px 18px; align-content: start; animation: in 200ms var(--ease-out); }
  @keyframes in { from { opacity: 0; transform: translateY(6px); } }
  .none { display: flex; align-items: center; gap: 28px; margin-top: 12px; padding: 22px 28px; }
  .none > :global(.art) { flex: none; margin: 0; }
  .none p { margin: 0 0 12px; font-size: 17px; font-weight: 600; }
  .nothing { grid-column: 1 / -1; display: grid; justify-items: start; gap: 8px; padding: 10px 0 20px; color: var(--ink-soft); }
  .nothing p { margin: 0; }
  @media (hover: hover) and (pointer: fine) { .x:hover { background: var(--hover); } }
  @media (hover: none), (max-width: 720px) { .x { opacity: 1; } }

  @media (max-width: 720px) {
    .make .grow { flex-basis: 100%; }
    .field { min-height: 44px; font-size: 16px; }
    .tab { min-height: 44px; }
    .row { min-height: 44px; margin-top: 2px; }
    .nm { font-size: 15px; -webkit-line-clamp: 6; line-clamp: 6; }
    .x { width: 44px; height: 44px; margin: 0 -10px 0 -4px; }
    .x::after { inset: 0; } /* already 44 px: more made the page wider than the screen */
    .x.ask { height: 44px; border-radius: 22px; margin-right: 0; }
    .fit { flex-wrap: wrap; gap: 12px 16px; margin: 0 0 18px; }
    .pc { width: 62px; }
    .say { flex: 1 1 100%; order: 1; }
    .say b { font-size: 17px; }
    .fit .btn { order: 2; }
    .none { gap: 14px; padding: 14px 16px; }
    .none > :global(.art) { width: 104px !important; }
    .none p { font-size: 15px; }
  }
</style>
