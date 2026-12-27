<!-- "Will I regret it?" on one thing. What the laptop knows stands there at once; the word of Claude comes under it, so nothing
     moves away while it is read. A picture goes along only after it was seen here and "Ask again with it" was pressed. -->
<script lang="ts">
  import { isTauri } from "@tauri-apps/api/core";
  import { untrack } from "svelte";
  import { asJpeg } from "$lib/mind/jpeg";
  import { pictureIn } from "$lib/mind/more-logic";
  import Sheet from "$lib/mind/Sheet.svelte";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import Pic from "./Pic.svelte";
  import Said from "./Said.svelte";
  import { priced, type Album, type Thing } from "./shop-logic";
  import { facts as readFacts, regret, regretWith, regrets, type Regret } from "./shopping";

  let { t, role = "", day, onclose }: { t: Thing; role?: Album["role"]; /** today: an answer is for one day */ day: string; onclose: () => void } = $props();

  const desk = isTauri(); // a picture leaves from the laptop alone
  // svelte-ignore state_referenced_locally
  const at = { line: t.line, raw: t.raw }, key = `${day} ${t.raw}`; // the thing as it was when it was asked
  let facts = $state<string[] | null>(null);
  let said = $state<Regret | null>(null);
  let busy = $state(false), problem = $state("");
  let picture = $state(""), sent = $state(""); // `sent` is the one that the answer is about
  let turn = 0;

  async function ask(again = false) {
    const mine = ++turn, pic = picture || sent;
    busy = true;
    problem = "";
    said = null;
    try {
      const r = await regrets.ask(key, () => (pic ? regretWith(at, pic) : regret(at)), again);
      if (mine !== turn) return;
      facts = r.facts;
      said = r;
      if (r.say) [sent, picture] = [pic, ""];
    } catch (e) { if (mine === turn) problem = String(e); }
    if (mine === turn) busy = false;
  }
  untrack(() => { readFacts(at).then((f) => (facts ??= f), () => (facts ??= [])); ask(); });

  let pick = $state<HTMLInputElement>();
  async function show(f: Blob | null | undefined) {
    if (!f) return;
    problem = "";
    try { picture = await asJpeg(f); } catch { problem = "This picture cannot be read. Copy it again."; }
  }
  function paste(e: ClipboardEvent) {
    const f = desk && e.clipboardData ? pictureIn(e.clipboardData.files, e.clipboardData.types) : undefined;
    if (f) { e.preventDefault(); show(f); }
  }
  const sides = $derived(said ? [["For it", said.pro], ["Against it", said.con]] as const : []);
</script>

<svelte:window onpaste={paste} />

<Sheet label="Will I regret {t.name}?" {onclose}>
  {#snippet head()}
    <div class="who">
      <span class="pic art-host"><Pic name={t.name} photo={t.photo} {role} /></span>
      <div><h2>Will I regret it?</h2><p>{t.name}{t.price ? `, ${priced(t.price)}` : ""}</p></div>
    </div>
  {/snippet}
  {#if !facts}<Skeleton id="shopping-facts" lines={3} />
  {:else if facts.length}<ul class="facts" aria-label="What Life OS knows">{#each facts as f (f)}<li>{f}</li>{/each}</ul>{/if}

  <section aria-live="polite" aria-busy={busy} aria-label="What Claude says">
    {#if busy}
      <p class="wait" role="status">{sent || picture ? "Claude looks at it with your picture" : "Claude looks at it"}</p>
      <Skeleton id="shopping-regret" h={230} />
    {:else if said?.say}
      <p class="word serif-i">{said.say}</p>
      <div class="sides">
        {#each sides as [name, lines] (name)}
          {#if lines.length}<div><h3>{name}</h3><ul>{#each lines as l, i (i)}<li>{l}</li>{/each}</ul></div>{/if}
        {/each}
      </div>
      {#if said.yes_if}<p class="yes">It is a yes if {said.yes_if}.</p>{/if}
    {:else if said?.note}<Said note={said.note} onagain={() => ask(true)} />{/if}
    {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
  </section>

  {#if picture && !busy}
    <div class="with">
      <img src={picture} alt="The one you pasted" />
      <p>This picture goes to Claude when you ask again. It is not kept.</p>
      <div><button class="btn pri" onclick={() => ask(true)}>Ask again with it</button><button class="btn" onclick={() => (picture = "")}>Take it out</button></div>
    </div>
  {/if}
  {#snippet foot()}
    {#if desk && said?.say && !picture}
      <span class="left">Paste a picture of it, and ask again.</span>
      <button class="btn" onclick={() => pick?.click()}>Choose a picture</button>
    {/if}
    <input bind:this={pick} type="file" accept="image/*" hidden aria-label="Picture for this question" onchange={(e) => { const f = e.currentTarget.files?.[0]; e.currentTarget.value = ""; show(f); }} />
    <button class="btn" data-first onclick={onclose}>Close</button>
  {/snippet}
</Sheet>

<style>
  .who { flex: 1; min-width: 0; display: flex; align-items: center; gap: 16px; }
  .who > div { min-width: 0; }
  .pic { position: relative; flex: none; width: 68px; height: 68px; border-radius: 16px; overflow: hidden; background: var(--hover); }
  h2 { margin: 0; font-size: 26px; font-weight: 700; letter-spacing: -0.015em; line-height: 1.1; }
  .who p { margin: 3px 0 0; font-size: 15.5px; color: var(--ink-soft); overflow-wrap: anywhere; }
  ul { list-style: none; margin: 0; padding: 0; }
  li { overflow-wrap: anywhere; }
  .facts { flex: none; display: grid; gap: 5px; margin-top: 18px; font-size: 15.5px; line-height: 1.4; }
  section { flex: none; margin-top: 18px; padding-top: 18px; border-top: 1px solid var(--card-line); }
  .wait { margin: 0 0 10px; font-size: 15px; color: var(--ink-soft); }
  .word { margin: -6px 0 0; font-size: 60px; line-height: 1; color: var(--accent); }
  .sides { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 16px 28px; margin-top: 16px; }
  h3 { margin: 0 0 6px; font-size: 13.5px; font-weight: 600; color: var(--ink-soft); }
  .sides ul { display: grid; gap: 8px; font-size: 16px; line-height: 1.4; }
  .yes { margin: 18px 0 2px; font-size: 18px; font-weight: 600; line-height: 1.35; overflow-wrap: anywhere; }
  .problem { margin: 10px 0 0; color: var(--bad); font-size: 14.5px; }
  .with { flex: none; display: grid; grid-template-columns: 96px minmax(0, 1fr); align-items: center; gap: 8px 16px; margin-top: 18px; }
  .with img { grid-row: span 2; width: 96px; height: 96px; border-radius: 16px; object-fit: contain; background: var(--hover); } /* all of it shows: this is what leaves */
  .with p { margin: 0; font-size: 14.5px; color: var(--ink-soft); }
  .with div { display: flex; flex-wrap: wrap; gap: 8px; }
  @media (max-width: 720px) {
    h2 { font-size: 21px; }
    .pic { width: 56px; height: 56px; border-radius: 14px; }
    .word { font-size: 50px; }
    .sides { grid-template-columns: minmax(0, 1fr); }
    .with { grid-template-columns: 72px minmax(0, 1fr); }
    .with img { width: 72px; height: 72px; }
  }
</style>
