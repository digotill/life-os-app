<!-- PC > Cat: our own one, drawn by Life OS itself (src-tauri/src/pet). A press is on the screen with the next picture, so nothing here waits.
     On top who it is and how it looks, then each move and each toy as it is, with its switch. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { untrack } from "svelte";
  import Row from "$lib/settings/Row.svelte";
  import Switch from "$lib/settings/Switch.svelte";
  import Segmented from "$lib/settings/Segmented.svelte";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import CatFilm from "./CatFilm.svelte";

  let { onerror }: { onerror: (e: unknown) => void } = $props();
  type Named = { value: string; label: string };
  type Colour = Named & { colour: string | null };
  type Pet = {
    on: boolean; who: string; size: number; collar: string; pace: string; ball: boolean; /** the moves and toys that are switched off */ off: string[];
    sizes: number[]; all: Named[]; paces: Named[]; toys: Named[]; collars: (Named & { colour: string | null })[]; moves: (Named & { when: string; part: string })[];
    /** another animal every day, and the one of today */ daily: boolean; today: string; solid: number; solids: number[]; wear: string; /** `dyes`: it can have another colour */ wears: (Named & { dyes: boolean })[];
    /** the colour of the clothes */ dye: string; dyes: Colour[]; /** away while a game or a film is in front */ games: boolean;
    /** the animal he makes: a name from each of the lists */ own: Record<string, string>; builds: Named[]; patterns: Named[]; furs: Colour[]; eyes: Colour[];
  };
  type Change = Partial<Pick<Pet, "on" | "who" | "size" | "collar" | "pace" | "ball" | "off" | "daily" | "solid" | "wear" | "dye" | "games" | "own">>;

  let pet = $state<Pet | null>(null), faces = $state("");
  let open = 0, sore = false;
  async function load() {
    try { const p = await invoke<Pet>("pet_state"); if (!open) pet = p; } catch (e) { sore = true; onerror(e); }
  }
  $effect(() => {
    untrack(load);
    window.addEventListener("focus", load);
    return () => window.removeEventListener("focus", load);
  });

  $effect(() => { invoke<string>("pet_faces").then((f) => (faces = f), () => {}); });

  let line: Promise<unknown> = Promise.resolve();
  /** Shown at once, told one after the other: the last press is the one that stays. */
  async function set(change: Change) {
    if (!pet) return;
    const { own, ...rest } = change;
    Object.assign(pet, rest);
    Object.assign(pet.own, own); // only the part that changed
    open++;
    try {
      const p = await (line = line.catch(() => {}).then(() => invoke<Pet>("pet_set", { change }))) as Pet;
      if (open === 1) pet = p;
      if (sore) { sore = false; onerror(""); }
    } catch (e) { sore = true; onerror(e); open--; load(); return; }
    open--;
  }
  const turn = (id: string, on: boolean) => pet && set({ off: on ? pet.off.filter((o) => o !== id) : [...pet.off, id] });

  const who = $derived(pet?.daily ? pet.today : (pet?.who ?? ""));
  /** One picture of an animal with its clothes, drawn once for each look. */
  const drawn = new Map<string, Promise<string>>();
  const still = (look: object, side: number) => {
    const key = JSON.stringify([look, side]);
    if (drawn.size > 400) drawn.clear();
    if (!drawn.has(key)) { const p = invoke<string>("pet_still", { look, side }); p.catch(() => drawn.delete(key)); drawn.set(key, p); }
    return drawn.get(key)!;
  };
  /** As it came, it moves: that film is made ahead. In clothes, with another collar, or his own one, it stands as a picture. */
  const plain = $derived(!!pet && who !== "own" && pet.wear === "none" && pet.collar === "own");
  const look = $derived(pet ? { who, collar: pet.collar, wear: pet.wear, dye: pet.dye, ...(who === "own" ? { own: pet.own } : {}) } : null);
  let posed = $state(""), mine = $state("");
  $effect(() => {
    if (!look || plain) { posed = ""; return; }
    let old = false;
    still($state.snapshot(look)!, 520).then((p) => { if (!old) posed = p; }, () => {});
    return () => { old = true; };
  });
  $effect(() => {
    if (!pet) return;
    let old = false;
    still({ who: "own", collar: "own", wear: "none", own: $state.snapshot(pet.own) }, 168).then((p) => { if (!old) mine = p; }, () => {});
    return () => { old = true; };
  });
  /** The animal of now in each piece. The old pictures stay until the new ones are there. */
  let closet = $state<Record<string, string>>({});
  const wears = $derived(pet?.wears.map((w) => w.value).join() ?? "");
  $effect(() => {
    if (!look || !wears) return;
    const { wear: _, ...bare } = $state.snapshot(look)!;
    let old = false;
    for (const wear of wears.split(",")) still({ ...bare, wear }, 168).then((p) => { if (!old) closet[wear] = p; }, () => {});
    return () => { old = true; };
  });
  const piece = $derived(pet?.wears.find((w) => w.value === pet!.wear));
  /** Another one than now. */
  const other = <T extends Named>(all: T[], ...not: string[]) => { const some = all.filter((x) => !not.includes(x.value)); return some[Math.floor(Math.random() * some.length)]; };
  function surprise() {
    if (!pet) return;
    const main = other(pet.furs, pet.own.main).value;
    set({ own: { build: other(pet.builds, pet.own.build).value, pattern: other(pet.patterns).value, main, more: other(pet.furs, main).value, eye: other(pet.eyes).value } });
  }
  function dress() {
    if (!pet) return;
    const w = other(pet.wears, "none", DAILY, pet.wear);
    set({ wear: w.value, dye: w.dyes ? other(pet.dyes).value : "own" });
  }
  /** The animals, his own one, and at the end the one that changes every day. */
  const DAILY = "daily";
  const animals = $derived([...(pet?.all ?? []), { value: DAILY, label: "One a day" }]);
  const picked = $derived(pet?.daily ? DAILY : (pet?.who ?? ""));
  const pick = (id: string) => set(id === DAILY ? { daily: true } : { who: id, daily: false });
  const PARTS = [["pill", "At the pill"], ["day", "Through your day"], ["mouse", "With the mouse"]];
  const CLEAR = ["No", "A little", "Half", "A ghost"];

  const SIZES: Record<number, string> = { 55: "Small", 132: "Normal", 168: "Big", 330: "Huge" };

  /** Arrow keys go through a row of radios. */
  const arrows = (all: Named[], now: string, pick: (v: string) => void) => (e: KeyboardEvent) => {
    const step = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[e.key];
    if (!step) return;
    e.preventDefault();
    const n = (all.findIndex((c) => c.value === now) + step + all.length) % all.length;
    pick(all[n].value);
    (e.currentTarget as HTMLElement).querySelectorAll<HTMLElement>("button")[n].focus();
  };
</script>

<!-- Colours to pick from, and words where there is no colour. -->
{#snippet dots(label: string, all: Colour[], now: string, go: (v: string) => void)}
  <!-- The radios take the focus, not the group. -->
  <!-- svelte-ignore a11y_interactive_supports_focus -->
  <div class="collars" role="radiogroup" aria-label={label} onkeydown={arrows(all, now, go)}>
    {#each all as c (c.value)}
      <button type="button" role="radio" aria-label={c.label} aria-checked={c.value === now} tabindex={c.value === now ? 0 : -1} onclick={() => go(c.value)}>
        {#if c.colour}<span class="dot" style:background={c.colour}></span>{:else}<span class="word">{c.label}</span>{/if}
      </button>
    {/each}
  </div>
{/snippet}

{#snippet tiles(name: string, all: (Named & { when?: string })[], now: Pet)}
  {@const some = all.filter((m) => now.off.includes(m.value))}
  <section class="card">
    <div class="top"><h2>{name}</h2>{#if some.length}<button class="btn sm" onclick={() => set({ off: now.off.filter((o) => !all.some((m) => m.value === o)) })}>Switch all on</button>{/if}</div>
    <div class="tiles">
      {#each all as m (m.value)}
        <label class="tile" class:off={now.off.includes(m.value)}>
          <span class="pic"><CatFilm of={m.value} /></span>
          <span class="said"><b>{m.label}</b>{#if m.when}<span class="when">{m.when}</span>{/if}</span>
          <Switch label={m.label} on={!now.off.includes(m.value)} onchange={(on) => turn(m.value, on)} />
          {#if m.value === "letter" && now.on && !now.off.includes("letter")}
            <button type="button" class="btn sm try" onclick={(e) => { e.preventDefault(); invoke("pet_do", { act: "post" }).catch(onerror); }}>Show me</button>
          {/if}
        </label>
      {/each}
    </div>
  </section>
{/snippet}

{#if !pet}
  <section class="card"><Skeleton id="pc-cat" lines={4} h={560} /></section>
{:else}
  <section class="card">
    <div class="lead">
      <div class="stage">
        {#if plain}{#key who}<CatFilm of="hello-{who}" />{/key}{:else}<span class="posed" style:background-image={posed ? `url("${posed}")` : null}></span>{/if}
      </div>
      <div class="set">
        <Row label="Follow my mouse" help="It rests in slow scenes.">
          <Switch label="Cat" on={pet.on} onchange={(on) => set({ on })} />
        </Row>
        <Row label="Away in games" help={pet.games ? "Also in full-screen films. It comes back by itself." : "It stays, also in games and full-screen films."}>
          <Switch label="Away in games" on={pet.games} onchange={(games) => set({ games })} />
        </Row>
        <Row label="Size">
          <Segmented label="Size" options={pet.sizes.map((n) => ({ v: String(n), label: SIZES[n] ?? `${n}%` }))} value={String(pet.size)} onchange={(v) => set({ size: Number(v) })} />
        </Row>
        <Row label="Mood" help={pet.pace === "lively" ? "It plays after 4 seconds and sleeps after 24." : pet.pace === "calm" ? "It plays after 14 seconds and sleeps after 94." : "It plays after 7 seconds and sleeps after 47."}>
          <Segmented label="Mood" options={pet.paces.map((p) => ({ v: p.value, label: p.label }))} value={pet.pace} onchange={(pace) => set({ pace })} />
        </Row>
        <Row label="Collar" help={["cape", "scarf", "jumper"].includes(pet.wear) ? `Under the ${piece?.label.toLowerCase()} now` : pet.collar === "own" ? "As it came" : pet.collar === "none" ? "No collar" : pet.collars.find((c) => c.value === pet!.collar)?.label}>
          {@render dots("Collar", pet.collars, pet.collar, (collar) => set({ collar }))}
        </Row>
        <Row label="See-through">
          <Segmented label="See-through" options={pet.solids.map((n, i) => ({ v: String(n), label: CLEAR[i] ?? `${100 - n}%` }))} value={String(pet.solid)} onchange={(v) => set({ solid: Number(v) })} />
        </Row>
      </div>
    </div>
    <!-- svelte-ignore a11y_interactive_supports_focus -->
    <div class="who" role="radiogroup" aria-label="Which one" onkeydown={arrows(animals, picked, pick)}>
      {#each animals as c (c.value)}
        {@const n = pet.all.findIndex((a) => a.value === (c.value === DAILY ? pet!.today : c.value))}
        <button type="button" role="radio" aria-checked={c.value === picked} tabindex={c.value === picked ? 0 : -1} onclick={() => pick(c.value)}>
          {#if c.value === "own"}<span class="face own-one" style:background-image={mine ? `url("${mine}")` : null}></span>
          {:else}<span class="face" style:background-image={faces ? `url("${faces}")` : null} style:background-position="{((n % 4) / 3) * 100}% {(Math.floor(n / 4) / 2) * 100}%"></span>{/if}
          <span class="name">{c.label}</span>
        </button>
      {/each}
    </div>
    {#if picked === "own"}
      <div class="own">
        <div class="top"><h2>My own</h2><button type="button" class="btn sm" onclick={surprise}>Random</button></div>
        <Row label="Animal"><Segmented label="Animal" options={pet.builds.map((b) => ({ v: b.value, label: b.label }))} value={pet.own.build} onchange={(build) => set({ own: { build } })} /></Row>
        <Row label="Pattern"><Segmented label="Pattern" options={pet.patterns.map((b) => ({ v: b.value, label: b.label }))} value={pet.own.pattern} onchange={(pattern) => set({ own: { pattern } })} /></Row>
        <Row label="Fur">{@render dots("Fur", pet.furs, pet.own.main, (main) => set({ own: { main } }))}</Row>
        <Row label="Second colour">{@render dots("Second colour", pet.furs, pet.own.more, (more) => set({ own: { more } }))}</Row>
        <Row label="Eyes">{@render dots("Eyes", pet.eyes, pet.own.eye, (eye) => set({ own: { eye } }))}</Row>
      </div>
    {/if}
  </section>
  <section class="card">
    <div class="top"><h2>Clothes</h2><button type="button" class="btn sm" onclick={dress}>Random clothes</button></div>
    <!-- svelte-ignore a11y_interactive_supports_focus -->
    <div class="who closet" role="radiogroup" aria-label="Clothes" onkeydown={arrows(pet.wears, pet.wear, (wear) => set({ wear }))}>
      {#each pet.wears as w (w.value)}
        <button type="button" role="radio" aria-checked={w.value === pet.wear} tabindex={w.value === pet.wear ? 0 : -1} onclick={() => set({ wear: w.value })}>
          <span class="face own-one" style:background-image={closet[w.value] ? `url("${closet[w.value]}")` : null}></span>
          <span class="name">{w.label}</span>
        </button>
      {/each}
    </div>
    {#if piece?.dyes}
      <div class="own"><Row label="Colour" help={piece.label}>{@render dots("Colour of the clothes", pet.dyes, pet.dye, (dye) => set({ dye }))}</Row></div>
    {/if}
  </section>
  {#each PARTS as [part, name] (part)}{@render tiles(name, pet.moves.filter((m) => m.part === part), pet)}{/each}
  {@render tiles("Its toys", pet.toys, pet)}
  <section class="card">
    <Row label="Round pointer" help={pet.ball ? "A small ball in place of the arrow. It changes shape over words, links and edges." : "The pointer of Windows stays as it is."}>
      <Switch label="Round pointer" on={pet.ball} onchange={(ball) => set({ ball })} />
    </Row>
  </section>
{/if}

<style>
  .card { padding: 16px 20px; }
  .card + .card { margin-top: 14px; }
  .card :global(.row) { padding-inline: 0; }
  .card :global(.row::before) { left: 0; }
  h2 { margin: 0; font-size: 19px; font-weight: 700; }
  .top { display: flex; align-items: center; justify-content: space-between; gap: 12px; min-height: 34px; margin-bottom: 8px; }
  .lead { display: grid; grid-template-columns: minmax(200px, 300px) minmax(0, 1fr); gap: 28px; align-items: center; }
  .stage { padding: 4px; border-radius: 20px; background: color-mix(in oklab, var(--ink) 5%, transparent); }
  .who button, .tile { position: relative; min-width: 0; border-radius: 16px; background: color-mix(in oklab, var(--ink) 5%, transparent); }
  .who { display: grid; grid-template-columns: repeat(7, minmax(0, 1fr)); gap: 8px; margin-top: 16px; }
  .who button { display: flex; flex-direction: column; align-items: center; gap: 2px; padding: 8px 4px 10px; color: var(--ink-soft); }
  .who button::after { content: ""; position: absolute; inset: 0; border-radius: inherit; box-shadow: inset 0 0 0 2px var(--accent); opacity: 0; transition: opacity 150ms var(--ease-out); }
  .who button[aria-checked="true"] { color: var(--ink); }
  .who button[aria-checked="true"]::after { opacity: 1; }
  .face { width: 100%; max-width: 84px; aspect-ratio: 1; background-size: 400% 300%; transition: transform 200ms var(--ease-out); }
  .own-one { background-size: contain; }
  .posed { display: block; width: 100%; aspect-ratio: 1; background: center / contain no-repeat; }
  .name { max-width: 100%; font-size: 13px; font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .who button:active .face { transform: scale(0.96); }
  .closet { margin-top: 0; }
  .own { margin-top: 12px; }
  .own .top { margin-top: 20px; }
  .collars { display: flex; flex-wrap: wrap; justify-content: flex-end; }
  .collars button { position: relative; display: grid; place-items: center; min-width: 38px; height: 44px; font-size: 14px; font-weight: 600; color: var(--ink-soft); }
  .word { padding: 5px 12px; }
  .dot { width: 24px; height: 24px; border-radius: 50%; box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--shade) 22%, transparent); }
  .collars button::after { content: ""; position: absolute; inset: 5px 2px; border-radius: 999px; box-shadow: inset 0 0 0 2px var(--accent); opacity: 0; transition: opacity 150ms var(--ease-out); }
  .collars button[aria-checked="true"] { color: var(--ink); }
  .collars button[aria-checked="true"]::after { opacity: 1; }
  .tiles { display: grid; grid-template-columns: repeat(auto-fill, minmax(172px, 1fr)); gap: 10px; }
  .tile { display: grid; grid-template-columns: minmax(0, 1fr) auto; align-items: center; gap: 0 10px; padding: 4px 14px 14px; cursor: pointer; }
  .pic { grid-column: 1 / -1; width: 100%; max-width: 168px; justify-self: center; transition: opacity 200ms var(--ease-out); }
  .tile.off .pic { opacity: 0.32; }
  .tile b { min-width: 0; font-size: 14.5px; font-weight: 700; line-height: 1.3; }
  .said { display: grid; gap: 1px; min-width: 0; align-self: start; }
  .try { position: absolute; top: 10px; right: 10px; }
  .when { font-size: 13px; line-height: 1.3; color: var(--ink-soft); }
  @media (hover: hover) {
    .who button:hover .face { transform: scale(1.06); }
    .tile:hover, .who button:hover { background: color-mix(in oklab, var(--ink) 8%, transparent); }
  }
  @media (max-width: 760px) {
    .lead { grid-template-columns: minmax(0, 1fr); gap: 8px; }
    .stage { width: min(240px, 100%); justify-self: center; }
    .tile:has(.try) .pic { margin-top: 40px; }
    .who { grid-template-columns: repeat(4, minmax(0, 1fr)); }
    .closet { grid-template-columns: repeat(3, minmax(0, 1fr)); }
    .tiles { grid-template-columns: repeat(auto-fill, minmax(140px, 1fr)); }
  }
</style>
