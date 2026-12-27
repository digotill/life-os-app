<!-- Money: what a day may cost, a card for each kind with its payments beside it, and what comes back each month. It opens on the newest
     month that has lines. -->
<script lang="ts">
  import Cards from "$lib/ui/Cards.svelte";
  import EditCards from "$lib/ui/EditCards.svelte";
  import "$lib/money/money.css";
  import Art from "$lib/art/Art.svelte";
  import HeadArt from "$lib/art/HeadArt.svelte";
  import { phone } from "$lib/phone";
  import Combo from "$lib/ui/Combo.svelte";
  import Fold from "$lib/settings/Fold.svelte";
  import { inOrder } from "$lib/home/order";
  import { Sure } from "$lib/sure.svelte";
  import { remember } from "$lib/remember";
  import { dayNow } from "$lib/home/day.svelte";
  import * as api from "$lib/money/money";
  import { addMonth, besideText, byMonth, catList, daysIn, listTx, low, money, monthOf, most, normal, notSpent, NONE, rows, sources, summary, untilDay, usualRun, type Plan, type Tx } from "$lib/money/money-logic";
  import { books, doubts, moves, passed, repeats, typed, until as newest, where } from "$lib/money/books";
  import { kindIcon } from "$lib/money/kinds";
  import { dayLong, monthLong } from "$lib/money/dates";
  import { Desk } from "$lib/money/desk.svelte";
  import Bar from "$lib/money/Bar.svelte";
  import Month from "$lib/money/Month.svelte";
  import Line from "$lib/money/Line.svelte";
  import Backs from "$lib/money/Backs.svelte";
  import Savings from "$lib/money/Savings.svelte";
  import PlanFold from "$lib/money/PlanFold.svelte";
  import Statement from "$lib/money/Statement.svelte";
  import Waiting from "$lib/money/Waiting.svelte";
  import { onPhone } from "$lib/phone";
  import type { Statement as BankPaper } from "$lib/money/statement";
  import { closes } from "$lib/shell/first.svelte";

  const empty: Plan = { income: [], bills: [], plan: [], savings: 0, back: [] };
  const clock = dayNow(() => load());
  const today = $derived(clock.now), thisMonth = $derived(monthOf(today));
  const kept = remember("money", () => ({ plan, everything, accounts, more }));
  let plan: Plan = $state(kept.plan ?? empty);
  let everything: Tx[] = $state.raw(kept.everything ?? []); // every month, from the statements; long and only read
  let accounts: api.Account[] = $state(kept.accounts ?? []);
  let more: api.More = $state.raw(kept.more ?? { sheet: null, note: "", answers: [], pay: "Pay", travel: "Transport" });
  let loaded = $state(!!kept.plan);
  let picked = $state(""); // the month chosen with the buttons, "" for the newest with lines
  let q = $state(""), catF = $state(""), came = $state(false), allMonths = $state(false);
  const FEW = $derived(phone.current ? 8 : 40);
  let more20 = $state(0); // lines past the first ones: Load more adds 20
  const shown = $derived(FEW + more20);
  let allKinds = $state(false);
  let open = $state(""); // the line whose kind is being picked
  let adding = $state(false), added = $state(""), addBtn = $state<HTMLButtonElement>(); // the window that reads a statement in
  const here = !onPhone() || localStorage.getItem("review.trial") === "1"; // a paired phone does not look into Downloads
  let offered: { files: { name: string; got: BankPaper }[]; done: () => void } | null = $state.raw(null); // downloaded bank files, from the card that offers them
  const sure = new Sure();
  const desk = new Desk(load);
  const inTurn = inOrder(load, (m) => (desk.problem = m)); // the next answer is typed while the last one is saved

  async function load() {
    try {
      const [p, t, a, m] = await Promise.all([api.plan(), api.all(), api.accounts(), api.more()]);
      plan = p; everything = t; accounts = a; more = m; desk.problem = "";
      loaded = true; // after a failed read the page does not say that there is nothing
    } catch (e) { desk.problem = String(e); }
  }
  load();
  $effect(() => {
    window.addEventListener("focus", load);
    return () => window.removeEventListener("focus", load);
  });

  const until = $derived(newest(everything, today));
  const book = $derived(books(everything, typed(accounts), today));
  const counted = $derived(everything.filter((t) => !t.twice)), asked = $derived(doubts(counted));
  const by = $derived(byMonth(counted));
  const month = $derived(picked || monthOf(until) || thisMonth);
  const txs = $derived(by.get(month) ?? []);
  // The buttons stop at the first month with lines and at this one, or at the last that has any.
  const ends = $derived([...by.keys(), thisMonth].sort());
  function go(n: number) { const m = addMonth(month, n); if (m >= ends[0] && m <= ends.at(-1)!) picked = m; }
  const monthName = $derived(monthLong(month, today));
  const monthOver = $derived(until >= `${month}-${daysIn(month)}`), part = $derived(untilDay(month, until)); // the lines go on to its end, or until this day

  const sum = $derived(summary(plan, txs, more.sheet)), purse = $derived(sum.plan ? Math.min(1, Math.max(0, sum.left / sum.plan)) : 1); // the coin of the drawing: how much is left to spend
  const usual = $derived(normal(by, month));
  // Over all months the kinds have no plan and no normal month.
  const spent = $derived(allMonths ? rows(counted, "", empty, null, null) : rows(txs, month, plan, more.sheet, usual?.of ?? null));
  const kinds = $derived(spent.filter((k) => k.amount > 0));
  const goals = $derived(kinds.some((k) => k.target)), top = $derived(Math.max(1, ...kinds.map((k) => k.amount)));
  // The full bar is the plan of the kind. A page without any plan has all bars on one scale.
  const scale = (k: (typeof kinds)[number]) => (goals ? k.target ?? 0 : top);
  // The largest first. What has no kind yet closes the first nine, so it never hides.
  const MOST = 9, ordered = $derived.by(() => { const l = spent.filter((k) => k.name !== NONE), none = spent.find((k) => k.name === NONE); if (none) l.splice(MOST - 1, 0, none); return l; });
  const cards = $derived(allKinds ? ordered : ordered.slice(0, MOST));
  const income = $derived(sources(txs));
  const run = $derived(usualRun(by, month, plan.bills));
  const back = $derived(repeats(counted)), hasBacks = $derived(back.length > 0 || plan.back.some((b) => b.what === "trial"));
  const own = $derived(moves(txs)), on = $derived(passed(txs)), twice = $derived(everything.filter((t) => t.twice).sort((a, b) => (a.date < b.date ? 1 : -1)));

  const list = $derived(listTx(allMonths ? counted : txs, q, catF, came)), listSum = $derived(list.reduce((a, t) => a + (t.cur ? 0 : t.amount), 0));
  $effect(() => { month; q; catF; came; allMonths; more20 = 0; });
  // A kind the new month does not have would leave an empty list and no card that is pressed.
  $effect(() => { if (catF && !catList(allMonths ? counted : txs).some((c) => low(c) === low(catF)) && !kinds.some((k) => k.name === catF)) catF = ""; });
  const kindLabel = (k: string) => (k === NONE ? "No kind yet" : k);
  const chosen = $derived(came ? undefined : spent.find((k) => k.name === catF));
  /** One line over the payments: the sum of what is searched, where a kind mostly was, or what took the most. */
  const about = $derived.by(() => {
    if (q) return `${money(Math.round(listSum * 100) / 100)} in all`;
    if (!catF) return most(kinds);
    if (!chosen) return "";
    const at = where(allMonths ? counted : txs, [chosen])[0]?.text, off = chosen.sheet !== null && Math.abs(chosen.sheet - chosen.amount) >= 1;
    return [at ? `${at[0].toUpperCase()}${at.slice(1)}.` : "", off ? `Your sheet says ${money(chosen.sheet!)}.` : ""].filter(Boolean).join(" ");
  });
  let lines = $state<HTMLElement>(), pay = $state<HTMLElement>(), grid = $state<HTMLElement>();
  /** `into`: only what came in as this kind. "From savings" has no payment into savings. */
  function filter(c: string, into = false) {
    [catF, came] = catF === c && came === into ? ["", false] : [c, into];
    pay?.scrollTo({ top: 0 });
    // Beside the kinds the payments are in sight already. Under them, or from the cards at the end of the page, it goes there.
    if (catF && lines && (into || (grid && lines.offsetTop >= grid.offsetTop + grid.offsetHeight))) lines.scrollIntoView({ block: "nearest", behavior: "smooth" });
  }
  closes(() => picked || q || catF || allMonths || allKinds || open || more20, () => { picked = q = catF = open = ""; came = allMonths = allKinds = false; more20 = 0; });

  // The kinds to press: those of the sheet or the plan, then the others that lines have.
  const names = (l: string[]) => [...new Map(l.filter(Boolean).map((n) => [low(n), n])).values()];
  const outKinds = $derived(names([...(more.sheet?.kinds ?? plan.plan).map((k) => k.name), ...plan.bills.map((b) => b.name), ...everything.filter((t) => t.amount < 0 && !notSpent(t)).map((t) => t.cat)]));
  const inKinds = $derived([...names([...(more.sheet?.sources ?? []), ...plan.income.map((i) => i.name), ...everything.filter((t) => t.amount > 0 && !notSpent(t)).map((t) => t.cat)]), "From savings", "Own account", "Passed on", "Savings interest"]);
  const choice = $derived({ out: outKinds, in: inKinds, pay: more.pay, travel: more.travel });

  // What only the user knows. The answers stand in rules.md, under "Only you know".
  const ASK = ["Whose is the investment money?", "Whose are the two other accounts?", "Are all lines of the joint account yours?", "Which account gets your pay?"];
  const answers = $derived(new Map(more.answers.map((x) => [x.q, x.a])));
  const and = (l: string[]) => (l.length < 2 ? l.join("") : `${l.slice(0, -1).join(", ")} and ${l.at(-1)}`);
  const CARDS = [{ id: "backs", label: "Comes back each month" }, { id: "saved", label: "Savings" }, { id: "came", label: "What came in" }];
</script>

{#snippet row(t: Tx, at = "", year = false, tidy = false)}<Line {t} {desk} {sure} kinds={choice} bind:open {at} {today} {year} {tidy} />{/snippet}

<header class="page-head">
  <div>
    <h1 class="page-title rise" style="--d: 20ms">{monthName}</h1>
    <span class="turn rise" style="--d: 40ms">
      <button class="btn round" aria-label="Previous month" disabled={!loaded || month <= ends[0]} onclick={() => go(-1)}><svg viewBox="0 0 16 16"><path d="M10 3.5L5.5 8l4.5 4.5" /></svg></button>
      <button class="btn round" aria-label="Next month" disabled={!loaded || month >= ends.at(-1)!} onclick={() => go(1)}><svg viewBox="0 0 16 16"><path d="M6 3.5L10.5 8 6 12.5" /></svg></button>
    </span>
    {#if until}<p class="page-sub rise" role="status" style="--d: 50ms">{added ? `${added} ` : ""}{part ? `Bank lines ${part}.` : `Data until ${dayLong(until, today)}.`}</p>{/if}
  </div>
  <div class="acts rise" style="--d: 50ms">
    {#if everything.length}<EditCards page="money" />{/if}
    <button bind:this={addBtn} class="btn stm" aria-label="Add a bank statement" disabled={!loaded} onclick={() => ((adding = true), (added = ""))}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 2.5h5l3 3v8H4zM8 7v4M6 9h4" /></svg><span>Add a statement</span></button>
  </div>
  {#if !loaded || everything.length}<HeadArt name="empty/money" fact={purse} />{/if}
</header>

{#if desk.problem}<p class="problem" role="alert">{desk.problem}</p>{/if}
{#if adding}<Statement have={everything} {today} back={() => addBtn} {load} first={offered?.files} onadded={(n, newest) => { offered?.done(); added = `${n} ${n === 1 ? "line" : "lines"} added.`; picked = monthOf(newest); }} onclose={() => { adding = false; offered = null; }} />{/if}
{#if loaded && here}<Waiting have={everything} {today} onlook={(files, done) => { offered = { files, done }; adding = true; added = ""; }} />{/if}

<Combo id="cats" options={[...outKinds, ...inKinds]} />

<div class="mny">
  <!-- Another month is another view: the old one goes, then this one comes (ui/glides.ts). -->
  {#key picked}
  <div class="view">
  {#if loaded && !everything.length}
    <section class="card pad none rise" data-tell="Your money will stand here.">
      <Art name="empty/money" width={170} />
      <div><h2>No lines yet</h2><p>This page needs the lines of your bank. Add a statement as a PDF, or put a month in <code>money\{thisMonth}.md</code>.</p></div>
    </section>
  {:else}
    <Month {txs} usual={run} {month} {today} {until} book={book.get(month)} {accounts} {plan} sheet={more.sheet} {loaded} {desk} />
  {/if}

  {#each asked as d (d.from)}
    <section class="card pad twice" data-tell="Lines that may be there two times, for you to check." aria-label="Lines that may stand twice">
      <h2>{d.list.length} lines may stand twice</h2>
      <p>On {d.from === d.to ? dayLong(d.from, today) : `${dayLong(d.from, today)} to ${dayLong(d.to, today)}`} every line is there two times. It is one payment when two statements have the same days, and two when you paid twice. Now both count.</p>
      {#each d.list.slice(0, 3) as t (t.date + t.line)}<div class="line"><span class="grow">{t.desc}</span><span class="amt">{money(t.amount, t.cur)}</span></div>{/each}
      <div class="acts"><button class="btn" disabled={desk.busy} onclick={() => desk.run(() => api.setTwice(d.from, d.to, true))}>Count them once</button><button class="btn" disabled={desk.busy} onclick={() => desk.run(() => api.setTwice(d.from, d.to, false))}>I paid twice</button></div>
    </section>
  {/each}

  {#if everything.length}
    <div class="spend">
      <div class="kinds" bind:this={grid} data-tell="What each kind cost; press one to see its payments.">
        {#each cards as k (k.name)}
          {@const full = scale(k)}
          {@const over = !allMonths && k.target !== null && k.amount > k.target}
          <button class="card kind rise" class:over aria-pressed={catF === k.name && !came} style="--d: 90ms" onclick={() => filter(k.name)}>
            <span class="pname"><svg viewBox="0 0 24 24" aria-hidden="true"><path d={kindIcon(k.name)} /></svg><span>{kindLabel(k.name)}</span></span>
            <b class="serif-i">{money(k.amount)}</b>
            <Bar id="kind:{k.name}" value={full ? k.amount / full : 0} {over} />
            {#if !allMonths}<span class="sub">{besideText(k, monthOver) || (goals ? "Not in your plan" : "")}</span>{/if}
          </button>
        {:else}<p class="card pad nothing">Nothing spent {allMonths ? "yet" : `in ${monthName}`}.</p>{/each}
        {#if ordered.length > MOST}<button class="btn rest" aria-expanded={allKinds} onclick={() => (allKinds = !allKinds)}>{allKinds ? "Show less" : `Show all ${spent.length} kinds`}</button>{/if}
      </div>

      <section bind:this={lines} class="card pad lines rise" data-tell="Every payment, with a search." style="--d: 120ms">
        <div class="head">
          <h2>{catF ? kindLabel(catF) : allMonths ? "All payments" : "Every payment"}<span class="n">{list.length}</span></h2>
          {#if catF}<button class="btn sm" onclick={() => { catF = ""; came = false; }}>Show all</button>{/if}
        </div>
        <div class="sub find">
          <input class="field grow" type="search" bind:value={q} placeholder="Search" aria-label="Search lines" />
          <label class="chk"><input type="checkbox" bind:checked={allMonths} />All months</label>
        </div>
        {#if about}<p class="meta about">{about}</p>{/if}
        <div class="pay nobar" bind:this={pay}>
          {#each list.slice(0, shown) as t (t.raw + t.line + t.date)}{@render row(t, "", allMonths, true)}
          {:else}<p class="empty">{q || catF ? "No line matches." : "Nothing here yet."}</p>{/each}
          {#if list.length > shown}<button class="btn further" onclick={() => (more20 += 20)}>Load more <span class="of">{shown} of {list.length}</span></button>{/if}
        </div>
      </section>
    </div>
  {/if}

  {#snippet card(id: string)}
      {#if id === "backs" && hasBacks}<Backs list={back} {plan} {today} {desk} {sure} />{/if}
      {#if id === "saved" && loaded}<Savings {accounts} all={counted} {txs} {month} {today} {desk} {sure} />{/if}
      {#if id === "came" && income.length}
        <section class="card pad came rise" data-tell="Where the money came from." style="--d: 170ms">
          <h2>What came in</h2>
          {#each income as s (s.cat)}
            {@const c = s.cat === "From savings" ? "Savings" : s.cat === "Not sorted" ? NONE : s.cat}
            <button class="part" class:on={catF === c && came} aria-pressed={catF === c && came} onclick={() => filter(c, true)}><span>{s.cat}</span><span class="amt">{money(s.amount)}</span></button>
          {/each}
        </section>
      {/if}
  {/snippet}
  <div class="both"><Cards group="money" cards={CARDS} {card} wide={["backs"]} /></div>
  </div>
  {/key}

  {#if loaded}
    <section class="card folds rise" data-tell="Moves between your accounts, and what only you know." style="--d: 200ms">
      {#if own.length}
        <Fold label="Moves between your own accounts" hint="{own.length} {own.length === 1 ? 'line' : 'lines'}, in no sum">
          <div class="pad">{#each own as t (t.date + t.line)}{@render row(t, "own")}{/each}</div>
        </Fold>
      {/if}
      {#if on.length}
        <Fold label="Money you passed on" hint="{on.length} {on.length === 1 ? 'line' : 'lines'}, not in In or Out">
          <div class="pad">{#each on as t (t.date + t.line)}{@render row(t, "on")}{/each}</div>
        </Fold>
      {/if}
      {#if twice.length}
        <Fold label="Lines that stand twice" hint="{twice.length} count once">
          <div class="pad"><p class="meta">Two statements have the same days, as your balances or you said. The second copy is here and in no sum. You can remove it.</p>{#each twice as t (t.date + t.line)}{@render row(t, "twice", true)}{/each}</div>
        </Fold>
      {/if}
      {#if !hasBacks}<Fold label="Free trials" hint="Get its last day on your list"><div class="pad"><Backs bare list={[]} {plan} {today} {desk} {sure} /></div></Fold>{/if}
      <Fold label="4 things only you know" hint="{ASK.filter((x) => answers.get(x)).length} of 4 answered">
        <div class="pad">
          {#each ASK as x (x)}
            <label class="ask"><span>{x}</span><input class="field" value={answers.get(x) ?? ""} onchange={(e) => { const a = e.currentTarget.value; inTurn(() => api.answer(x, a)); }} /></label>
          {/each}
          <p class="meta">No sum uses the answers yet. They stand in rules.md under "Only you know".</p>
        </div>
      </Fold>
    </section>
  {/if}

  <PlanFold {plan} sheet={!!more.sheet?.kinds.some((k) => k.target !== null)} {txs} {month} {today} {loaded} {desk} {sure} />
</div>

<style>
  .mny { container: money / inline-size; }
  .turn { display: flex; align-self: center; gap: 8px; }
  .round { width: 36px; padding: 0; }
  .round[aria-label="Next month"]:disabled { visibility: hidden; } /* its room stays */
  .none { display: flex; flex-wrap: wrap; align-items: center; gap: 12px 28px; margin-bottom: 16px; }
  .none > :global(:first-child) { margin: 0; }
  .none p { max-width: 46ch; margin: 0; color: var(--ink-soft); }

  .spend { display: grid; grid-template-columns: minmax(0, 1fr) minmax(350px, 30%); grid-template-rows: minmax(540px, auto); gap: 16px; margin-bottom: 16px; }
  .kinds { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); grid-auto-rows: minmax(158px, auto); align-content: start; gap: 16px; }
  .kind { display: flex; flex-direction: column; gap: 7px; min-width: 0; padding: 15px 20px 14px; text-align: left; transition: transform 140ms var(--ease-out), border-color 150ms var(--ease-out); }
  .pname { display: flex; align-items: center; gap: 9px; max-width: 100%; font-size: 17px; font-weight: 700; }
  .pname span { min-width: 0; overflow-wrap: anywhere; line-height: 1.15; }
  .pname svg { flex: none; width: 22px; height: 22px; fill: none; stroke: var(--accent); stroke-width: 1.9; stroke-linecap: round; stroke-linejoin: round; }
  .kind > b { margin-top: auto; font-size: 38px; font-weight: 400; line-height: 1.05; font-size-adjust: none; font-variant-numeric: tabular-nums; overflow-wrap: anywhere; }
  .kind .sub { min-height: 36px; font-size: 13.5px; line-height: 1.3; color: var(--ink-soft); }
  .kind.over > b, .kind.over .sub { color: var(--bad); }
  .kind[aria-pressed="true"] { outline: 2.5px solid var(--accent); outline-offset: -1px; }
  .kind:active { transform: scale(0.985); }
  @media (hover: hover) and (pointer: fine) { .kind:hover { border-color: var(--accent); } }
  .rest { grid-column: 1 / -1; justify-self: start; align-self: start; }
  .nothing { grid-column: 1 / -1; margin: 0; }

  /* As high as the kinds beside it, however many payments there are: they scroll in it. */
  .lines { display: flex; flex-direction: column; height: 0; min-height: 100%; }
  .n { margin-left: 8px; font-size: 14.5px; font-weight: 400; color: var(--ink-soft); }
  .lines .head { min-height: 30px; }
  .about { margin: 2px 0 6px; }
  .pay { flex: 1; min-height: 0; margin: 0 -8px; padding: 0 8px; overflow-y: auto; }
  .further { margin-top: 10px; }

  .both { display: flex; flex-wrap: wrap; align-items: stretch; gap: 16px; --gap: 16px; margin-bottom: 16px; }
  .both > :global(.slot) { flex: 1 1 360px; }
  .both > :global(.slot.wide) { flex-basis: 100%; }
  .part { display: flex; justify-content: space-between; gap: 12px; margin: 0 -10px; width: calc(100% + 20px); padding: 8px 10px; border-radius: 12px; font-weight: 600; text-align: left; }
  .part:hover, .part.on { background: var(--hover); }
  .folds { margin-bottom: 16px; overflow: hidden; }
  .twice { margin-bottom: 16px; }
  .twice p { margin: 0 0 8px; }
  .twice .acts { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 8px; }
  .ask { display: flex; flex-wrap: wrap; align-items: center; gap: 4px 14px; padding: 5px 0; }
  .ask span { flex: 1 1 260px; }
  .ask input { flex: 1 1 220px; }
  .problem { margin: 0 0 12px; color: var(--accent); font-size: 12px; }

  @container money (max-width: 1020px) { .kinds { grid-template-columns: repeat(2, minmax(0, 1fr)); } }
  @container money (max-width: 760px) {
    .spend { grid-template-columns: minmax(0, 1fr); grid-template-rows: auto; }
    .lines { height: auto; min-height: 0; max-height: 560px; }
  }
  @media (max-width: 720px) {
    .turn { position: absolute; top: 0; right: 0; }
    .round, .stm { width: 44px; height: 44px; padding: 0; }
    .stm span { display: none; } /* its name is on the empty page, and in the window it opens */
    .spend, .kinds, .both { gap: 10px; }
    .kinds { grid-auto-rows: minmax(132px, auto); }
    .kind { padding: 12px 14px; }
    .kind > b { font-size: 30px; }
    .lines { max-height: none; }
    .pay { overflow: visible; }
    .part { min-height: 44px; align-items: center; }
  }
</style>
