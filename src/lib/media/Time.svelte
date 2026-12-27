<!-- The time played: a button with the hours of this week, and behind it each game with its week and all its time.
     It counts only with the switch on. -->
<script module lang="ts">
  /** Seconds. `last` is a day, as 2026-12-23. */
  export type Played = { game: string; week: number; total: number; last: string };
</script>

<script lang="ts">
  import { fade, scale } from "svelte/transition";
  import AppIcon from "$lib/pc/AppIcon.svelte";
  import { FIRST, STEP, grow } from "$lib/pc/grow";
  import { fmtDate } from "$lib/fmt";
  import { onPhone } from "$lib/phone";
  import { prefs, setPref } from "$lib/prefs.svelte";
  import { onBack } from "$lib/ui/back";
  import Row from "$lib/settings/Row.svelte";
  import Switch from "$lib/settings/Switch.svelte";
  import { dialog } from "./dialog";
  import { hours, span } from "./lib-logic";
  import { portal } from "./portal";

  let { list, icons }: { list: Played[] | undefined; /** an installed game by the name its time has */ icons: Record<string, { app: string; icon: string | null }> } = $props();
  let open = $state(false), built = $state(FIRST), problem = $state("");
  const close = () => (open = false);
  $effect(() => (open ? onBack(close) : undefined));
  const save = (on: boolean) => setPref("playtime", on).then(() => (problem = ""), (e) => (problem = String(e)));

  const week = $derived((list ?? []).reduce((n, g) => n + g.week, 0));
  const all = $derived((list ?? []).reduce((n, g) => n + g.total, 0));
  const most = $derived(Math.max(1, ...(list ?? []).map((g) => g.total)));
  const day = (d: string) => fmtDate(new Date(d + "T12:00"), { day: "numeric", month: "short", year: "numeric" });
</script>

<svelte:window onkeydowncapture={(e) => { if (open && e.key === "Escape") { e.preventDefault(); e.stopPropagation(); close(); } }} />

<button class="btn sm" aria-haspopup="dialog" aria-label={week ? `Time played: ${hours(week)} this week` : "Time played"} onclick={() => (open = true)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 2.2a5.8 5.8 0 1 0 0 11.6A5.8 5.8 0 0 0 8 2.2zM8 5v3.2l2.2 1.4" /></svg>{#if week}<span>{hours(week)} <span class="week">this week</span></span>{:else}Time played{/if}</button>

{#if open}
  <div class="scrim" use:portal transition:fade={{ duration: 140 }} role="presentation" onclick={(e) => e.target === e.currentTarget && close()}>
    <div class="panel scrolls whole float" role="dialog" aria-modal="true" aria-label="Time played" use:dialog in:scale={{ start: 0.97, duration: 180 }}>
      <header><h2>Time played</h2><button class="btn sm" onclick={close}>Close</button></header>
      <p class="sum">{week ? `${span(week)} since Monday, ${span(all)} in all` : all ? `Nothing this week, ${span(all)} in all` : "How long each game was in front"}</p>
      {#if problem}<p class="bad" role="alert">{problem}</p>{/if}
      {#if !onPhone()}
        <Row label="Count the time I play" help="Life OS looks every 30 seconds which game is in front. It stays on this PC.">
          <Switch label="Count the time I play" on={prefs.playtime} onchange={save} />
        </Row>
      {/if}
      {#if list?.length}
        <ul>
          {#each list.slice(0, built) as g (g.game)}
            <li>
              <AppIcon id={icons[g.game]?.app ?? ""} name={g.game} icon={icons[g.game]?.icon} />
              <div class="text"><div class="name">{g.game}</div><div class="last">Last on {day(g.last)}</div></div>
              <div class="num"><b>{g.week ? span(g.week) : "–"}</b><span>this week</span></div>
              <div class="num"><b>{span(g.total)}</b><span>in all</span></div>
              <i style:transform="scaleX({g.total / most})" aria-hidden="true"></i>
            </li>
          {/each}
        </ul>
        {#if list.length > built}<span class="next" use:grow={() => (built += STEP)}></span>{/if}
      {:else}<p class="none">{onPhone() || prefs.playtime ? "No time yet. Play a game for a minute, then look here again." : "No time yet. Switch it on, and your games show up here as you play."}</p>{/if}
    </div>
  </div>
{/if}

<style>
  .scrim { position: fixed; inset: 0; z-index: 60; display: grid; place-items: center; }
  .panel { width: min(680px, calc(100vw - 64px)); max-height: calc(100dvh - 64px); padding: 24px 28px; --edge: 28px; overflow-y: auto; border-radius: 22px; }
  header { display: flex; align-items: center; gap: 12px; }
  h2 { flex: 1; margin: 0; font-size: 26px; font-weight: 700; letter-spacing: -0.02em; }
  .sum { margin: 4px 0 10px; color: var(--ink-soft); }
  .bad { margin: 0 0 8px; color: var(--accent); }
  .none { margin: 14px 0 4px; color: var(--ink-soft); }
  .next { display: block; height: 1px; }
  ul { list-style: none; margin: 8px 0 0; padding: 0; }
  li { position: relative; display: flex; flex-wrap: wrap; align-items: center; gap: 4px 14px; min-height: 66px; padding: 10px 0 16px; }
  .text { flex: 1 1 0; min-width: 0; }
  .name { font-size: 15px; font-weight: 650; overflow-wrap: anywhere; }
  .last, .num span { font-size: 13px; color: var(--ink-soft); }
  .num { flex: 0 0 116px; text-align: right; font-variant-numeric: tabular-nums; white-space: nowrap; }
  .num b { display: block; font-size: 15px; font-weight: 650; }
  /* Each game beside the most played one. */
  li::after, i { content: ""; position: absolute; left: 0; right: 0; bottom: 6px; height: 4px; border-radius: 999px; background: var(--hover); }
  i { z-index: 1; background: var(--accent); transform-origin: left; }
  @media (max-width: 720px) {
    .week { display: none; }
    .scrim { place-items: end stretch; }
    .panel { width: 100%; max-height: calc(100dvh - 48px); padding: 20px 16px max(20px, env(safe-area-inset-bottom, 0px)); --edge: 16px; border-radius: 28px 28px 0 0; }
    .text { flex-basis: calc(100% - 48px); }
    .num { text-align: left; flex: 1 1 0; }
    .text + .num { margin-left: 48px; } /* under the name, past the icon */
    li { padding-bottom: 18px; }
  }
</style>
