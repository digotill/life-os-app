<!-- The trip that shows, as a card for a journey. Left its paper scene (PopUp.svelte), which turns after the mouse, or his own photo. Right the
     torn-off part of a ticket: name, dates and the days until it starts. On the trip: the days left of it. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { keptAs } from "$lib/media/cover-logic";
  import { pickCover, wideOf } from "$lib/media/covers.svelte";
  import { onPhone } from "$lib/phone";
  import { countdown, goingHome, tripDays } from "./life-logic";
  import { tick } from "svelte";
  import { hold } from "$lib/mind/autosave";
  import { takeFocus } from "$lib/run";
  import PopUp from "./PopUp.svelte";
  import type { Trip } from "./life";

  let { t, today, away, range, onname, children }: { t: Trip; today: string; away: boolean; range: string; /** a new name; false when it was not saved */ onname: (name: string) => Promise<boolean>; /** its buttons */ children: Snippet } = $props();
  const on = $derived(away ? tripDays(t, today) : null);
  const kept = $derived(keptAs("place", t.file)), photo = $derived(wideOf(kept)); // only what he chose himself
  let broken = $state(""), here = $state("");
  const change = () => pickCover(kept, "place", true, t.name);
  // A press on the name writes it anew.
  let name = $state<string | null>(null), field = $state<HTMLElement>(), nameAt = $state<HTMLButtonElement>();
  async function rename(back: boolean) {
    const to = name?.trim();
    if (name === null || (to && to !== t.name && !(await onname(to)))) return;
    name = null;
    if (back) { await tick(); nameAt?.focus(); }
  }
  $effect(() => { if (field) return hold(() => rename(false).then(() => name === null)); });
  const n = $derived(on ? on.left : countdown(t, today));

  // The layers follow the mouse by 6 px at most, the front one the furthest.
  let tilt = $state("");
  function lean(e: PointerEvent) {
    if (e.pointerType !== "mouse") return;
    const r = (e.currentTarget as Element).getBoundingClientRect();
    const x = (e.clientX - r.left) / r.width - 0.5, y = (e.clientY - r.top) / r.height - 0.5;
    tilt = `rotateX(${(-y * 2.2).toFixed(2)}deg) rotateY(${(x * 2.8).toFixed(2)}deg)`;
  }
</script>

<div class="room">
  <section class="face" aria-label="The trip {t.name}" onpointermove={lean} onpointerleave={() => (tilt = "")}>
    <div class="sky" role="presentation" oncontextmenu={(e) => { e.preventDefault(); change(); }}>
      <PopUp {t} {tilt} />
      {#if photo && broken !== photo}<img src={photo} alt="" class:in={here === photo} draggable="false" decoding="async" onload={() => (here = photo)} onerror={() => (broken = photo)} />{/if}
      <!-- The menu key goes to what has the focus, so the picture can have it. -->
      <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
      {#if !onPhone()}<div class="at" role="group" aria-label="The picture of {t.name}. A right click or the menu key changes it." tabindex="0"></div>{/if}
    </div>
    <div class="stub">
      <div class="who">
        {#if on}<span class="eyebrow">{goingHome(t, today) ? "Nearly home time" : "On your trip"}</span>{/if}
        {#if name !== null}
          <form onsubmit={(e) => { e.preventDefault(); void rename(true); }}><input class="field" bind:this={field} bind:value={name} aria-label="Name of the trip" use:takeFocus onfocus={(e) => e.currentTarget.select()} onblur={() => rename(false)} onkeydown={(e) => { if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); name = null; tick().then(() => nameAt?.focus()); } }} /></form>
        {:else}
          <h2 class="serif-i" class:long={t.name.length > 22} class:longer={t.name.length > 60}><button bind:this={nameAt} aria-label="Rename {t.name}" onclick={() => (name = t.name)}>{t.name}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3 13l.7-2.8L10.6 3.3a1.2 1.2 0 0 1 1.7 0l.4.4a1.2 1.2 0 0 1 0 1.7L5.8 12.3z" /></svg></button></h2>
        {/if}
        <p>{range}</p>
      </div>
      {#if n !== null}
        <p class="count">
          {#if n}<b>{n}</b>{n === 1 ? "day" : "days"}{on ? " left" : ""}{:else}<b class="word">Today</b>{on ? "you go home" : "it starts"}{/if}
        </p>
      {/if}
      {#if on}<div class="way"><span class="rail"><span class="gone" style:transform="scaleX({on.day / on.of})"></span></span>Day {on.day} of {on.of}</div>{/if}
      <div class="acts">{@render children()}</div>
    </div>
  </section>
</div>

<style>
  .room { container-type: inline-size; }
  .face { --cut: 13px; display: grid; grid-template-columns: minmax(0, 1fr) 330px; min-height: 306px; filter: drop-shadow(0 6px 14px rgb(0 0 0 / 0.09)); }
  /* The ticket is torn where its two parts meet: half a hole in each, above and below (overview/Countdown.svelte). */
  .sky, .stub { mask: radial-gradient(circle var(--cut) at var(--at) 0, transparent 96%, #000) top / 100% 51% no-repeat, radial-gradient(circle var(--cut) at var(--at) 100%, transparent 96%, #000) bottom / 100% 50% no-repeat; }
  .sky { --at: 100%; position: relative; overflow: hidden; border-radius: 26px 0 0 26px; }
  .at { position: absolute; inset: 5px; z-index: 2; border-radius: 21px 0 0 21px; } /* over the layers: a frame on .sky lies under them */
  .sky img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; opacity: 0; transition: opacity 260ms var(--ease-out); }
  .sky img.in { opacity: 1; }
  .stub { --at: 0; display: flex; flex-direction: column; gap: 10px; min-width: 0; padding: 24px 24px 18px 28px; border-left: 2px dashed var(--card-line); border-radius: 0 26px 26px 0; background: var(--card); }
  .who { min-width: 0; }
  .eyebrow { display: block; margin-bottom: 4px; }
  h2 { margin: 0; font-size: 40px; line-height: 1.05; color: var(--accent); overflow-wrap: anywhere; text-wrap: balance; }
  h2 button { padding: 0; border-radius: 8px; font: inherit; color: inherit; letter-spacing: inherit; line-height: inherit; text-align: left; cursor: text; }
  h2 svg { width: 16px; height: 16px; margin-left: 8px; vertical-align: baseline; fill: none; stroke: var(--ink-faint); stroke-width: 1.3; stroke-linejoin: round; }
  .who input { width: 100%; min-height: 44px; font-size: 20px; }
  h2.long { font-size: 30px; line-height: 1.1; }
  h2.longer { font-size: 22px; line-height: 1.15; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 5; line-clamp: 5; overflow: hidden; }
  p { margin: 0; }
  .who p { margin-top: 6px; font-size: 16px; font-weight: 600; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .count { display: flex; align-items: baseline; gap: 10px; font-size: 16px; font-weight: 700; color: var(--ink-soft); }
  .count b { font-family: var(--serif); font-size-adjust: none; font-size: 76px; font-weight: 400; line-height: 0.95; color: var(--ink); font-variant-numeric: tabular-nums; }
  .count .word { font-size: 46px; font-style: italic; line-height: 1.1; }
  .way { display: grid; gap: 6px; font-size: 14px; font-weight: 700; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .rail { height: 8px; border-radius: 999px; overflow: hidden; background: var(--hover); }
  .gone { display: block; height: 100%; background: var(--accent); transform-origin: left; transition: transform 400ms var(--ease-out); }
  .acts { display: flex; flex-wrap: wrap; gap: 8px; margin-top: auto; padding-top: 4px; }
  /* Narrow, as on a phone or in a half: the ticket hangs under its scene. */
  @container (max-width: 760px) {
    .face { grid-template-columns: minmax(0, 1fr); grid-template-rows: auto 1fr; min-height: 0; }
    .sky, .stub { mask: radial-gradient(circle var(--cut) at 0 var(--at), transparent 96%, #000) left / 51% 100% no-repeat, radial-gradient(circle var(--cut) at 100% var(--at), transparent 96%, #000) right / 50% 100% no-repeat; }
    .sky { height: clamp(190px, 32cqw, 240px); border-radius: 26px 26px 0 0; }
    .stub { display: grid; grid-template-columns: minmax(0, 1fr) auto; align-items: center; gap: 10px 18px; padding: 16px 22px; border-left: 0; border-top: 2px dashed var(--card-line); border-radius: 0 0 26px 26px; }
    .way, .acts { grid-column: 1 / -1; }
    .count { display: grid; justify-items: center; gap: 0; font-size: 14px; }
    .count b { font-size: 60px; }
    .count .word { font-size: 38px; }
    h2 { font-size: 36px; }
    h2.long { font-size: 28px; }
    h2.longer { font-size: 22px; }
  }
</style>
