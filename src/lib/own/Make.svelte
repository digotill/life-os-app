<!-- The window that makes a section of one's own, or gives one another name, place or icon. It is asked for in own.making. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { goto } from "$app/navigation";
  import { AREAS, HOMES, ownHref } from "$lib/nav";
  import Sheet from "$lib/mind/Sheet.svelte";
  import { saving } from "$lib/run";
  import Problem from "$lib/ui/Problem.svelte";
  import Select from "$lib/ui/Select.svelte";
  import Icon from "./Icon.svelte";
  import { ICONS, iconOf } from "./icons";
  import { KINDS } from "./logic";
  import { loadOwn, own } from "./own.svelte";

  const from = own.making!, old = from.id ? own.all?.find((s) => s.id === from.id) : undefined;
  const ALONE = " "; // no name is a space
  let name = $state(from.name), under = $state(from.under || ALONE), icon = $state(old?.icon ?? ""), kinds = $state<string[]>([]), problem = $state(""), busy = $state(false);
  const mine = AREAS.filter((a) => a.id.startsWith("own-") && !(a.subs.length === 1 && a.subs[0].href === ownHref(from.id ?? ""))).map((a) => a.label);
  // A place that is written in the file but not in the menu stays one to choose.
  const places = [{ value: ALONE, label: "A name of its own" }, ...[...new Set([...HOMES, ...mine, ...(from.under ? [from.under] : [])])].map((h) => ({ value: h, label: `Under ${h}` }))];
  const shown = $derived(iconOf(icon, name));
  const turn = (v: string) => (kinds = kinds.includes(v) ? kinds.filter((k) => k !== v) : [...kinds, v]);
  const close = () => { if (!busy) own.making = undefined; };

  async function save(e: Event) {
    e.preventDefault();
    if (busy) return;
    if (!name.trim()) { problem = "Give it a name first."; return; }
    busy = true; problem = "";
    try {
      if (old) await saving(invoke("section_set", { id: old.id, name, under: under.trim(), icon }));
      else {
        const parts = KINDS.filter((k) => kinds.includes(k.v)).map((k) => ({ title: k.title, kind: k.v, lines: [] }));
        const id = await saving(invoke<string>("section_make", { name, under: under.trim(), icon, parts }));
        await loadOwn();
        await goto(ownHref(id));
      }
      await loadOwn();
      own.making = undefined;
    } catch (x) { problem = String(x); }
    busy = false;
  }
</script>

<Sheet label={old ? `Change ${old.name}` : "New section"} onclose={close}>
  {#snippet head()}<form class="named" id="own-make" onsubmit={save}><input class="name" data-prose bind:value={name} placeholder="Name of the section" aria-label="Name of the section" maxlength="60" data-first /></form>{/snippet}
  <Problem text={problem} />
  <div class="rows">
    <div class="row"><span>Place</span><Select bind:value={under} options={places} label="Where it stands in the menu" /></div>
    {#if !old}
      <div class="row top"><span>What goes in</span>
        <div class="chips">{#each KINDS as k (k.v)}<button type="button" class="chip" class:on={kinds.includes(k.v)} aria-pressed={kinds.includes(k.v)} onclick={() => turn(k.v)}>{k.label}</button>{/each}</div>
      </div>
    {/if}
    <div class="row top"><span>Icon</span>
      <div class="icons">{#each Object.keys(ICONS) as k (k)}<button type="button" class:on={shown === k} aria-pressed={shown === k} aria-label={k} onclick={() => (icon = k)}><Icon name={k} /></button>{/each}</div>
    </div>
  </div>
  {#snippet foot()}<button class="btn pri" form="own-make" disabled={busy || !name.trim()}>{old ? "Save" : "Make it"}</button>{/snippet}
</Sheet>

<style>
  .named { flex: 1; min-width: 0; display: flex; }
  .rows { display: grid; gap: 18px; padding: 14px 0 6px; }
  .row { display: grid; grid-template-columns: 124px minmax(0, 1fr); align-items: center; justify-items: start; }
  .row > span { font-weight: 700; color: var(--ink-soft); }
  .top { align-items: start; }
  .top > span { padding-top: 7px; }
  .chips { display: flex; flex-wrap: wrap; gap: 8px; }
  .chip { min-height: 36px; padding: 6px 14px; border-radius: 999px; background: var(--hover); font-weight: 600; transition: background-color 150ms var(--ease-out), color 150ms var(--ease-out), transform 120ms var(--ease-out); }
  .chip:active, .icons button:active { transform: scale(0.96); }
  .chip.on { background: var(--accent); color: var(--accent-ink); }
  .icons { display: grid; grid-template-columns: repeat(auto-fill, minmax(40px, 1fr)); gap: 4px; width: 100%; }
  .icons button { display: grid; place-items: center; height: 40px; border-radius: 12px; color: var(--ink); --ic: 22px; transition: background-color 150ms var(--ease-out), transform 120ms var(--ease-out); }
  .icons button.on { background: var(--accent-tint); box-shadow: inset 0 0 0 1.5px var(--accent); }
  @media (hover: hover) and (pointer: fine) { .chip:not(.on):hover, .icons button:not(.on):hover { background: color-mix(in oklab, var(--accent) 16%, var(--hover)); } }
  @media (max-width: 720px) { .row { grid-template-columns: minmax(0, 1fr); gap: 6px; } .top > span { padding: 0; } .chip, .icons button { min-height: 44px; } }
</style>
