<!-- Adding from YouTube by a link, in the window of AddBox.svelte. A video downloads at 1080p into 02_Files\Media\YouTube. A channel is
     followed at once, and a playlist first says how many videos it has and how big they are. How far a download is stands on the page. -->
<script lang="ts">
  import { chan } from "./chan.svelte";
  import { linkFor, offerOf, type Look } from "./channels-logic";
  import { yt } from "./yt.svelte";

  let { what }: { what: "video" | "channel" } = $props();
  let link = $state(""), said = $state(""), problem = $state("");
  let looking = $state(false); // YouTube is asked who a channel is, or what a playlist holds
  let offer = $state<Look>(); // a playlist that waits for "Download all"
  let input: HTMLInputElement;

  const clear = () => { problem = ""; said = ""; offer = undefined; };
  /** The field is free for the next link, unless he typed one meanwhile. */
  function ok(words: string, was: string) { said = words; if (link.trim() === was) link = ""; input?.focus(); }
  async function follow(id: string) { if (await chan.add(id)) return true; problem = chan.problem; chan.problem = ""; return false; }

  async function submit(e: SubmitEvent) {
    e.preventDefault();
    const typed = link.trim();
    if (!typed || looking) return;
    clear();
    const to = linkFor(typed, what);
    if (to.problem) { problem = to.problem; return; }
    looking = true;
    try {
      if (what === "video") {
        if (await yt.start(to.link)) ok("It downloads now. You find it under Videos.", typed);
        else { problem = yt.problem; yt.problem = ""; }
      } else {
        const got = await chan.look(to.link);
        if (got.had) ok(`You follow ${got.name} already.`, typed);
        else if (got.kind === "playlist") offer = got;
        else if (await follow(got.id)) ok(`You follow ${got.name} now.`, typed);
      }
    } catch (x) { problem = String(x); }
    looking = false;
  }
  async function all() {
    if (!offer) return;
    const { id, name } = offer, typed = link.trim();
    if (await follow(id)) { offer = undefined; ok(`${name} is in your list. Its videos come one by one.`, typed); }
  }
  const facts = $derived(offer && offerOf(offer));
</script>

<form onsubmit={submit}>
  <!-- svelte-ignore a11y_autofocus -->
  <input class="field" autofocus bind:this={input} bind:value={link} oninput={clear} placeholder={what === "video" ? "Link of a YouTube video" : "Link of a channel or playlist"} aria-label="YouTube link" spellcheck="false" autocomplete="off" />
  <button class="btn pri" disabled={!link.trim() || looking}>Add</button>
</form>
<div class="under">
  {#if problem}<p class="problem" role="alert">{problem}</p>
  {:else if said}<p role="status">{said}</p>
  {:else if looking}<p role="status">Looking on YouTube…</p>
  {:else if offer && facts}
    <div class="offer">
      <span class="what"><b>{offer.name}</b><span>{facts.size}</span>{#if facts.warn}<span class="problem">{facts.warn}</span>{/if}</span>
      <button class="btn pri sm" onclick={all}>Download all</button><button class="btn sm" onclick={clear}>Not now</button>
    </div>
  {:else}<p>{what === "video" ? "It is saved on this PC, and plays here without YouTube." : "New videos of a channel come by themselves. A playlist first says how big it is."}</p>{/if}
</div>

<style>
  form { display: flex; gap: 10px; }
  input { flex: 1; min-width: 0; min-height: 42px; padding: 6px 16px; border-radius: 999px; }
  .under { min-height: 64px; padding-top: 14px; font-size: 14px; color: var(--ink-soft); }
  .under p { margin: 0; }
  .under .problem { color: var(--accent); }
  .offer { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 10px; }
  .what { flex: 1 1 200px; min-width: 0; display: grid; gap: 2px; font-variant-numeric: tabular-nums; }
  .what b { color: var(--ink); font-weight: 650; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  @media (max-width: 720px) { input { min-height: 46px; font-size: 16px; } }
</style>
