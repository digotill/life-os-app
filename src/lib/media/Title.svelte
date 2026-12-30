<!-- The page of a title he has no file of: what it is about, who has it, its trailer, his plan and his stars. The same picture and the same
     places as on the page of one he has (Show.svelte), so both feel like one. -->
<script lang="ts">
  import { setContext, untrack } from "svelte";
  import { attempt } from "$lib/run";
  import { leftAt } from "$lib/motion";
  import { sameOr } from "$lib/remember";
  import { undo } from "$lib/undo.svelte";
  import { add, list, remove } from "./api";
  import { inner } from "./dialog";
  import { LATER, planAs, planKey, planKeys } from "./foryou-logic";
  import ForYou from "./ForYou.svelte";
  import Hero from "./Hero.svelte";
  import { listsChanged, onLists } from "./lists";
  import { inPlan, planned, playTrailer, type Pressed } from "./open.svelte";
  import { kindWord } from "./said-logic";
  import Score from "./Score.svelte";
  import WatchOn from "./WatchOn.svelte";
  import { kindOf } from "./where-logic";

  let { open, onback }: { open: Pressed; onback: () => void } = $props();
  setContext("flat", true); // see Room
  setContext("round", true);
  const plan = $derived(planAs(open.kind)), read = $derived(plan.file === "reading"), kind = $derived(kindOf(open.kind) || (open.kind === "comic" ? "comic" : ""));
  const on = $derived(inPlan(open.title, open.kind));
  let busy = false;
  // The plan itself is not on this page: after Undo, or stars that took the title off it, the button reads it again.
  async function look() {
    const { file } = plan, l = await list(file).catch(() => undefined);
    if (l && !busy) planned[file] = sameOr(planned[file], l.filter((e) => /^(To |Backlog)/.test(e.section)).flatMap((e) => planKeys(e, file)));
  }
  $effect(() => { untrack(look); return onLists(look); });
  async function turn() {
    if (busy) return;
    busy = true;
    const { file, tag } = plan, s = planKey(open.title, open.kind), was = planned[file] ?? [];
    planned[file] = on ? was.filter((x) => x !== s) : [...was, s]; // at once
    const ok = await attempt(async () => {
      if (was.includes(s)) { const all = (await list(file)).filter((e) => planKeys(e, file).includes(s) && /^To /.test(e.section)), mine = all.find((e) => e.tag === tag) ?? all[0]; if (mine) await remove(file, mine); }
      else await add(file, open.title, tag);
    }, async () => listsChanged(), (m) => (undo.problem = m));
    if (!ok) planned[file] = was;
    busy = false;
    if (ok) look();
  }
</script>

<section class="show" use:inner={{ was: leftAt(), grow: open.grow }} aria-label={open.title}>
  {#key open.title}
    <Hero page title={open.title} {kind} poster={open.art} scene={read ? "read" : "watch"} grow={open.grow || `cover:${open.title}`} top={kind && kindWord(kind)} cta={read ? "" : "Trailer"} onplay={() => playTrailer(open.title, open.kind, open.link)} {onback}>
      {#snippet acts()}
        <button class="btn" class:on aria-pressed={on} aria-label="{on ? "In " : ""}{LATER[plan.file]}: {open.title}" onclick={turn}><svg viewBox="0 0 16 16" aria-hidden="true"><path d={on ? "M3.5 8.5l3 3 6-7" : "M8 3v10M3 8h10"} /></svg>{LATER[plan.file]}</button>
      {/snippet}
      {#snippet foot()}
        {#if kindOf(kind)}<div class="where"><WatchOn title={open.title} {kind} /></div>{/if}
        <Score line kind={read ? "read" : "watched"} title={open.title} tag={kind} />
      {/snippet}
    </Hero>
    <ForYou page={read ? "read" : "watch"} row />
  {/key}
</section>

<style>
  .where { margin-top: 16px; }
</style>
