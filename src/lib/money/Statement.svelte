<!-- The small window that reads bank statements in: choose the files, look at the list, press Add. Nothing is saved before that. A payment
     that Money has already comes without a tick, and so does all of an account whose lines are not in Money: only its balance counts there.
     The files themselves are kept in money\statements. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { fade, scale } from "svelte/transition";
  import { onBack } from "$lib/ui/back";
  import { dialog } from "$lib/media/dialog";
  import { portal } from "$lib/media/portal";
  import Switch from "$lib/settings/Switch.svelte";
  import * as api from "./money";
  import { dayLong, dayShort } from "./dates";
  import { money, pounds, type Tx } from "./money-logic";
  import { factOf, type Fact } from "./papers";
  import { already, isInterestLine, seen, type Paid, type Statement, type There } from "./statement";

  let { have, until, main, keeps, today, back, load, onadded, onclose, first = [] }: {
    /** the day of the newest line */ until: string; /** the accounts whose lines Money has */ main: string[]; /** a paired phone keeps no files */ keeps: boolean;
    /** every line of Money */ have: Tx[]; today: string; /** what has the focus again at the end */ back: () => HTMLElement | null | undefined;
    /** reads the files of the page again */ load: () => Promise<unknown>; /** `newest`: the day of the newest line that was added, "" with none */ onadded: (many: number, newest: string) => void; onclose: () => void;
    /** files that were read already, from Waiting.svelte */ first?: { name: string; got: Statement; data: string }[];
  } = $props();

  type One = { id: number; name: string; data: string; got: Statement; /** only its balance counts, and the interest of savings */ saver: boolean; /** its signs are read the other way */ turned: boolean; most: number };
  let count = 0;
  const one = (name: string, got: Statement, data: string): One => ({ id: ++count, name, data, got, saver: got.saver || (!!got.account && main.length > 0 && !main.includes(got.account)), turned: false, most: PAGE });
  const PAGE = 60;
  let list: One[] = $state(untrack(() => first.map((f) => one(f.name, f.got, f.data)))), bad: { name: string; why: string }[] = $state([]);
  let busy = $state<"" | "reading" | "saving">(""), problem = $state("");
  let said: Record<string, boolean> = $state({}); // the ticks he set himself, by statement and line
  let pick = $state<HTMLInputElement>();

  async function choose(e: Event & { currentTarget: HTMLInputElement }) {
    const files = [...(e.currentTarget.files ?? [])];
    e.currentTarget.value = ""; // the same file again is a choice too
    if (!files.length || busy) return;
    [busy, problem, bad] = ["reading", "", []];
    const { readFile, pack } = await import("./file");
    for (const f of files) {
      try {
        const bytes = new Uint8Array(await f.arrayBuffer()), got = await readFile(f.name, bytes);
        // A bank gives each of its files the same name, so only the lines tell that it is the same one.
        if (list.some((o) => JSON.stringify(o.got) === JSON.stringify(got))) { bad.push({ name: f.name, why: "This statement is on the list already." }); continue; }
        list.push(one(f.name, got, pack(bytes)));
      } catch (why) { bad.push({ name: f.name, why: typeof why === "string" ? why : "This file cannot be read. It may be broken." }); }
    }
    busy = "";
  }

  const linesOf = (o: One) => (o.turned ? o.got.lines.map((l) => ({ ...l, amount: -l.amount })) : o.got.lines);
  /** What it says beside a line that Money may have. */
  function says(x: There, l: Paid, here: boolean) {
    if (here) return x.how === "perhaps" ? "Perhaps in a statement above too" : "In a statement above too";
    const day = x.tx.date === l.date ? "" : `, on ${dayShort(x.tx.date, today)}`;
    return x.how === "sure" ? "There already" : `${x.how === "likely" ? "Likely" : "Perhaps"} there already${day}, as ${x.tx.desc}`;
  }
  // What is there already: in Money, or in a statement above this one in the list. One that only may be there keeps its tick.
  const rows = $derived.by(() => {
    const before: Tx[] = [];
    return list.map((o) => {
      const lines = linesOf(o), there = already(lines, [...have, ...before]);
      const out = lines.map((l, i) => {
        const key = `${o.id}:${i}`, interest = o.got.saver && isInterestLine(l), own = !o.saver || interest, x = there[i];
        return { ...l, key, on: said[key] ?? ((!x || x.how === "perhaps") && own), cat: o.saver && interest ? "Savings interest" : "",
          doubt: own && !!x && x.how !== "sure", why: x ? says(x, l, before.includes(x.tx)) : own ? "" : o.got.saver ? "A move of your savings" : "Of your other account" };
      });
      before.push(...lines.map((l) => ({ ...l, line: 0, raw: "", cat: "" })));
      return out;
    });
  });
  const chosen = $derived(rows.flat().filter((r) => r.on));
  const total = (l: { amount: number }[], way: 1 | -1) => l.reduce((a, r) => a + Math.max(0, r.amount * way), 0);
  const many = (n: number) => `${n} ${n === 1 ? "line" : "lines"}`;

  let added = $state(0), newest = ""; // the lines are in, and a second press only keeps the files that were not kept
  async function save() {
    if (busy || !list.length) return;
    [busy, problem] = ["saving", ""];
    const lines = chosen.map(({ date, amount, desc, cat }) => ({ date, amount, desc, cat }));
    try {
      if (lines.length && !added) {
        await api.addLines(lines, seen(lines, have));
        [added, newest] = [lines.length, lines.reduce((a, l) => (l.date > a ? l.date : a), "")];
      }
      if (keeps) {
        const facts: Record<string, Fact> = {};
        for (const o of list) facts[await api.keepPaper(o.name, o.data)] = { ...factOf(o.got, have), mine: !o.saver, saver: o.got.saver };
        await api.tellPapers(facts);
      }
      onadded(added, newest);
      onclose();
    } catch (e) { problem = added ? `The lines are added, but the file is not kept yet. ${e}` : String(e); }
    await load(); // also after a no: the list then shows what is there now
    busy = "";
  }
  const key = (e: KeyboardEvent) => { if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); onclose(); } };
  $effect(() => onBack(onclose));
</script>

<svelte:window onkeydowncapture={key} />

<div class="scrim" use:portal transition:fade={{ duration: 140 }} role="presentation" onclick={(e) => e.target === e.currentTarget && !list.length && onclose()}>
  <div class="panel float" role="dialog" aria-modal="true" aria-label="Add a bank statement" use:dialog={back} in:scale={{ start: 0.97, duration: 180 }}>
    <header><h2>Add a statement</h2><button class="btn sm" onclick={onclose}>Close</button></header>
    <input bind:this={pick} type="file" accept="application/pdf,.pdf,.csv" multiple hidden aria-label="Bank statements" onchange={choose} />
    <div class="body scrolls">
      {#if !list.length}<p class="say">In your bank's app or on its website, open Statements and download the PDF{until ? ` with the days from ${dayLong(new Date(Date.parse(until + "T00:00:00Z") + 86400000).toISOString().slice(0, 10), today)} on` : ""}. A list of payments as a CSV works too. You see every line before anything is saved. {keeps ? "Life OS keeps a copy of the file under Statements." : "The file stays where it is."}</p>{/if}
      {#each bad as b (b.name)}<p class="say bad" role="alert"><b>{b.name}</b> {b.why}</p>{/each}
      {#each list as o, k (o.id)}
        {@const mine = rows[k]}
        {@const doubt = mine.filter((r) => r.doubt).length}
        <section aria-label={o.name}>
          <h3>{o.name}</h3>
          <p class="say">{many(o.got.lines.length)}, {dayLong(o.got.from, today)} to {dayLong(o.got.to, today)}.
            {#if o.got.off === null}It has no balance to check them with: {pounds(total(mine, -1), 2)} out and {pounds(total(mine, 1), 2)} in.{:else if o.got.off < 0.005}They add up to the balance on it.{:else}<b class="off">They differ from the balance on it by {money(o.got.off)}. Check each line.</b>{/if}</p>
          {#if o.got.lost}<p class="say"><b class="off">{many(o.got.lost)} of this file cannot be read, so {o.got.lost === 1 ? "it is" : "they are"} not on this list.</b> Download the file again, or look at your bank.</p>{/if}
          {#if o.got.foreign}<p class="say"><b class="off">{many(o.got.foreign)} of this file {o.got.foreign === 1 ? "is" : "are"} not in pounds, so {o.got.foreign === 1 ? "it is" : "they are"} not on this list.</b></p>{/if}
          {#if o.got.off === null}<p class="say">Is what you bought shown as money in? <button class="btn sm" aria-pressed={o.turned} onclick={() => (o.turned = !o.turned)}>Turn the signs round</button></p>{/if}
          {#if doubt}<p class="say"><b>{doubt === 1 ? "One line may" : `${doubt} lines may`} be in Money already.</b> {doubt === 1 ? "It says" : "They say"} so. Look at the tick.</p>{/if}
          <div class="sw"><span>Only its balance counts<small>{o.got.saver ? "It is a savings account: its interest is added too." : "For an account that you do not spend from."}</small></span><Switch on={o.saver} label="Only the balance of {o.name} counts" onchange={(v) => (o.saver = v)} /></div>
          {#each mine.slice(0, o.most) as r (r.key)}
            <label class="row" class:no={!r.on}>
              <input type="checkbox" checked={r.on} onchange={(e) => (said[r.key] = e.currentTarget.checked)} />
              <span class="d">{dayShort(r.date, today)}</span>
              <span class="text"><b>{r.desc}</b>{#if r.why || r.cat}<small class:doubt={r.doubt}>{r.why || r.cat}</small>{/if}</span>
              <span class="amt" class:got={r.amount > 0}>{pounds(r.amount, 2)}</span>
            </label>
          {/each}
          {#if mine.length > o.most}<button class="btn sm more" onclick={() => (o.most += 200)}>Show {Math.min(200, mine.length - o.most)} more</button>{/if}
        </section>
      {/each}
    </div>
    {#if problem}<p class="say bad" role="alert">{problem}</p>{/if}
    <footer>
      <button class="btn" class:pri={!list.length} disabled={!!busy} aria-busy={busy === "reading"} onclick={() => pick?.click()}>{busy === "reading" ? "Reading…" : list.length ? "Choose more" : "Choose files"}</button>
      {#if list.length}<button class="btn pri" disabled={!!busy || (!keeps && !chosen.length)} onclick={save}>{added ? "Keep the file" : chosen.length ? `Add ${many(chosen.length)}` : !keeps ? "Nothing new to add" : list.length > 1 ? "Keep the statements" : "Keep the statement"}</button>{/if}
    </footer>
  </div>
</div>

<style>
  .scrim { position: fixed; inset: 0; z-index: 60; display: grid; place-items: start center; --from: 10vh; padding-top: 10vh; }
  .panel { display: flex; flex-direction: column; width: min(640px, calc(100vw - 64px)); max-height: 80vh; padding: 22px 26px; --edge: 26px; border-radius: 22px; }
  header { display: flex; align-items: center; gap: 12px; margin-bottom: 10px; }
  h2 { flex: 1; margin: 0; font-size: 24px; font-weight: 700; letter-spacing: -0.02em; }
  h3 { margin: 0; font-size: 15px; font-weight: 650; overflow-wrap: anywhere; }
  .body { min-height: 0; overflow-y: auto; margin-left: -10px; padding-left: 10px; }
  section + section { margin-top: 22px; padding-top: 18px; border-top: 1px solid var(--card-line); }
  .say { margin: 0; padding: 4px 0 8px; font-size: 14px; line-height: 1.45; color: var(--ink-soft); }
  .say b { font-weight: 650; }
  .bad, .off { color: var(--bad); }
  .doubt { color: var(--warn); font-weight: 600; }
  .sw { display: flex; align-items: center; gap: 14px; padding: 6px 0 10px; font-weight: 600; }
  .sw span { flex: 1; min-width: 0; }
  small { display: block; font-size: 12.5px; font-weight: 400; color: var(--ink-soft); }
  .row { display: flex; align-items: center; gap: 12px; min-height: 46px; padding: 6px 0; border-top: 1px solid var(--card-line); cursor: pointer; content-visibility: auto; contain-intrinsic-height: auto 46px; }
  .row input { flex: none; width: 18px; height: 18px; margin: 0; accent-color: var(--accent); }
  .row .d { flex: none; width: 52px; font-size: 12.5px; color: var(--ink-soft); }
  .text { flex: 1; min-width: 0; }
  .text b { display: block; font-size: 14px; font-weight: 600; overflow-wrap: anywhere; }
  .amt { flex: none; font-weight: 600; font-variant-numeric: tabular-nums; }
  .amt.got { color: var(--good); }
  .no b, .no .amt { color: var(--ink-soft); font-weight: 400; }
  .more { margin-top: 8px; }
  footer { display: flex; flex-wrap: wrap; gap: 10px; padding-top: 16px; }
  @media (max-width: 720px) {
    .scrim { place-items: end stretch; padding-top: 0; }
    .panel { width: 100%; max-height: calc(100dvh - 48px); padding: 20px 16px max(20px, env(safe-area-inset-bottom, 0px)); --edge: 16px; border-radius: 28px 28px 0 0; }
    .panel :global(.btn) { min-height: 44px; }
    footer .btn { flex: 1 1 auto; }
    .row { display: grid; grid-template-columns: auto minmax(0, 1fr) auto; min-height: 56px; gap: 0 12px; align-items: center; }
    .row input { grid-row: 1 / 3; }
    .row .d { grid-area: 2 / 2; width: auto; }
    .row .amt { grid-row: 1 / 3; grid-column: 3; }
    .row input { width: 22px; height: 22px; }
    .sw { min-height: 44px; }
  }
</style>
