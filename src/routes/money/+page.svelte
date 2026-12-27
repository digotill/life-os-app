<!-- Money: how much there still is, and where it went. It opens on the newest month that has lines. -->
<script lang="ts">
  import Cards from "$lib/ui/Cards.svelte";
  import EditCards from "$lib/ui/EditCards.svelte";
  import "$lib/money/money.css";
  import Art from "$lib/art/Art.svelte";
  import HeadArt from "$lib/art/HeadArt.svelte";
  import Combo from "$lib/ui/Combo.svelte";
  import Select from "$lib/ui/Select.svelte";
  import Segmented from "$lib/settings/Segmented.svelte";
  import Fold from "$lib/settings/Fold.svelte";
  import { Sure } from "$lib/sure.svelte";
  import { remember } from "$lib/remember";
  import { dayNow } from "$lib/home/day.svelte";
  import * as api from "$lib/money/money";
  import { addMonth, byMonth, catList, daysIn, kindName, largest, listTx, low, money, monthOf, most, normal, notSpent, NONE, refundFor, rows, sources, summary, untilDay, type Plan, type Tx } from "$lib/money/money-logic";
  import { books, doubts, moves, passed, repeats, typed, until as newest, where } from "$lib/money/books";
  import { dayLong, monthLong } from "$lib/money/dates";
  import { Desk } from "$lib/money/desk.svelte";
  import Bar from "$lib/money/Bar.svelte";
  import Month from "$lib/money/Month.svelte";
  import Line from "$lib/money/Line.svelte";
  import Backs from "$lib/money/Backs.svelte";
  import Savings from "$lib/money/Savings.svelte";
  import PlanFold from "$lib/money/PlanFold.svelte";
  import Statement from "$lib/money/Statement.svelte";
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
  let shown = $state(5); // lines in the list; Load more adds 20
  let allKinds = $state(false);
  let whole = $state(false); // Where it went over every month, without targets and a normal month
  let open = $state(""); // the line whose kind is being picked
  let adding = $state(false), added = $state(""), addBtn = $state<HTMLButtonElement>(); // the window that reads a statement in
  const sure = new Sure();
  const desk = new Desk(load);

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
  const over = $derived(until >= `${month}-${daysIn(month)}`), part = $derived(untilDay(month, until)); // the lines go on to its end, or until this day

  const sum = $derived(summary(plan, txs, more.sheet)), purse = $derived(sum.plan ? Math.min(1, Math.max(0, sum.left / sum.plan)) : 1); // the coin of the drawing: how much is left to spend
  const usual = $derived(normal(by, month));
  const spent = $derived(whole ? rows(counted, "", empty, null, null) : rows(txs, month, plan, more.sheet, usual?.of ?? null));
  const kinds = $derived(spent.filter((k) => k.amount > 0)), unused = $derived(spent.filter((k) => !k.amount));
  const goals = $derived(kinds.some((k) => k.target)), top = $derived(Math.max(1, ...kinds.map((k) => Math.max(k.amount, k.normal ?? 0))));
  // The full bar is the target of the kind. A page without any target has all bars on one scale.
  const scale = (k: (typeof kinds)[number]) => (goals ? k.target ?? 0 : top);
  /** What a kind has beside its normal month and the sheet. The mark on the bar says enough when it is as normal. */
  const beside = (k: (typeof kinds)[number]) => {
    const d = k.normal === null ? 0 : Math.round(k.amount - k.normal);
    return [Math.abs(d) < Math.max(3, (k.normal ?? 0) * 0.05) ? "" : d > 0 ? `${money(d)} more than normal` : `${money(-d)} less than normal${over ? "" : " so far"}`,
      k.sheet !== null && Math.abs(k.sheet - k.amount) >= 1 ? `your sheet says ${money(k.sheet)}` : ""].filter(Boolean).join(", ");
  };
  const income = $derived(sources(txs)), big = $derived(largest(txs, 5));
  const places = $derived(where(whole ? counted : txs, kinds));
  const back = $derived(repeats(counted)), hasBacks = $derived(back.length > 0 || plan.back.some((b) => b.what === "trial"));
  const own = $derived(moves(txs)), on = $derived(passed(txs)), twice = $derived(everything.filter((t) => t.twice).sort((a, b) => (a.date < b.date ? 1 : -1)));

  const list = $derived(listTx(allMonths ? counted : txs, q, catF, came));
  const catNames = $derived(catList(allMonths ? counted : txs));
  const listSum = $derived(list.reduce((a, t) => a + (t.cur ? 0 : t.amount), 0));
  $effect(() => { month; q; catF; came; allMonths; shown = 5; });
  // A kind the new month does not have would leave an empty list and a select with no choice picked.
  $effect(() => { if (catF && !catNames.some((c) => low(c) === low(catF)) && !kinds.some((k) => k.name === catF)) catF = ""; });
  let lines = $state<HTMLElement>();
    /** `into`: only what came in as this kind. "From savings" has no payment into savings. */
  function filter(c: string, every = false, into = false) { [catF, came] = catF === c && came === into ? ["", false] : [c, into]; if (catF) allMonths = every; if (catF) lines?.scrollIntoView({ block: "nearest" }); }
  closes(() => picked || q || catF || allMonths || allKinds || whole || open || shown > 5, () => { picked = q = catF = open = ""; came = allMonths = allKinds = whole = false; shown = 5; });

  // The kinds to press: those of the sheet or the plan, then the others that lines have.
  const names = (l: string[]) => [...new Map(l.filter(Boolean).map((n) => [low(n), n])).values()];
  const outKinds = $derived(names([...(more.sheet?.kinds ?? plan.plan).map((k) => k.name), ...plan.bills.map((b) => b.name), ...everything.filter((t) => t.amount < 0 && !notSpent(t)).map((t) => t.cat)]));
  const inKinds = $derived([...names([...(more.sheet?.sources ?? []), ...plan.income.map((i) => i.name), ...everything.filter((t) => t.amount > 0 && !notSpent(t)).map((t) => t.cat)]), "From savings", "Own account", "Passed on", "Savings interest"]);
  const choice = $derived({ out: outKinds, in: inKinds, pay: more.pay, travel: more.travel });
  const guesses = $derived(txs.filter((t) => t.guess || !t.cat).length);

  // What only the user knows. The answers stand in rules.md, under "Only you know".
  const ASK = ["Whose is the investment money?", "Whose are the two other accounts?", "Are all lines of the joint account yours?", "Which account gets your pay?"];
  const answers = $derived(new Map(more.answers.map((x) => [x.q, x.a])));
  const and = (l: string[]) => (l.length < 2 ? l.join("") : `${l.slice(0, -1).join(", ")} and ${l.at(-1)}`);
  const CARDS = [{ id: "went", label: "Where it went" }, { id: "saved", label: "Savings" }, { id: "came", label: "What came in", col: 1 }, { id: "large", label: "Largest payments", col: 1 }, { id: "backs", label: "What comes back each month", col: 1 }];
</script>

{#snippet row(t: Tx, at = "", year = false)}<Line {t} {desk} {sure} kinds={choice} bind:open {at} {today} {year} />{/snippet}

<header class="page-head">
  <div>
    <h1 class="page-title rise" style="--d: 40ms">Spending {#if loaded && everything.length}<span class="serif-i">{monthName}</span>{/if}</h1>
    {#if until}<p class="page-sub rise" role="status" style="--d: 70ms">{added ? `${added} ` : ""}{part ? `Bank lines ${part}.` : `Data until ${dayLong(until, today)}.`}</p>{/if}
  </div>
  <div class="acts rise" style="--d: 70ms">
    {#if everything.length}<EditCards page="money" />{/if}
    <button bind:this={addBtn} class="btn stm" aria-label="Add a bank statement" disabled={!loaded} onclick={() => ((adding = true), (added = ""))}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 2.5h5l3 3v8H4zM8 7v4M6 9h4" /></svg><span>Add a statement</span></button>
    <button class="btn round" aria-label="Previous month" disabled={!loaded || month <= ends[0]} onclick={() => go(-1)}><svg viewBox="0 0 16 16"><path d="M10 3.5L5.5 8l4.5 4.5" /></svg></button>
    <button class="btn round" aria-label="Next month" disabled={!loaded || month >= ends.at(-1)!} onclick={() => go(1)}><svg viewBox="0 0 16 16"><path d="M6 3.5L10.5 8 6 12.5" /></svg></button>
  </div>
  {#if !loaded || everything.length}<HeadArt name="empty/money" fact={purse} />{/if}
</header>

{#if desk.problem}<p class="problem" role="alert">{desk.problem}</p>{/if}
{#if adding}<Statement have={everything} {today} back={() => addBtn} {load} onadded={(n, newest) => { added = `${n} ${n === 1 ? "line" : "lines"} added.`; picked = monthOf(newest); }} onclose={() => (adding = false)} />{/if}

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
    <Month {txs} before={by.get(addMonth(month, -1)) ?? []} {month} {today} {until} book={book.get(month)} bookBefore={book.get(addMonth(month, -1))} {accounts} {plan} sheet={more.sheet} {loaded} {desk} />
  {/if}

  {#each asked as d (d.from)}
    <section class="card pad twice" data-tell="Lines that may be there two times, for you to check." aria-label="Lines that may stand twice">
      <h2>{d.list.length} lines may stand twice</h2>
      <p>On {d.from === d.to ? dayLong(d.from, today) : `${dayLong(d.from, today)} to ${dayLong(d.to, today)}`} every line is there two times. It is one payment when two statements have the same days, and two when you paid twice. Now both count.</p>
      {#each d.list.slice(0, 3) as t (t.date + t.line)}<div class="line"><span class="grow">{t.desc}</span><span class="amt">{money(t.amount, t.cur)}</span></div>{/each}
      <div class="acts"><button class="btn" disabled={desk.busy} onclick={() => desk.run(() => api.setTwice(d.from, d.to, true))}>Count them once</button><button class="btn" disabled={desk.busy} onclick={() => desk.run(() => api.setTwice(d.from, d.to, false))}>I paid twice</button></div>
    </section>
  {/each}

  {#snippet card(id: string)}
      {#if id === "went" && (kinds.length || whole)}
        <section class="card pad went rise" data-tell="Where the money went; press a kind to see its lines." style="--d: 120ms">
          <div class="head"><h2>Where it went</h2><span class="key">{#if goals}<span><i class="k"></i>full bar: your target</span>{/if}{#if usual && !whole}<span><i class="k mark"></i>your normal month</span>{/if}</span></div>
          {#if by.size > 1}<div class="span"><Segmented label="Where it went in" value={whole ? "all" : "month"} options={[{ v: "month", label: monthName }, { v: "all", label: "All months" }]} onchange={(v) => (whole = v === "all")} /></div>{/if}
          {#if most(kinds)}
            <p class="most serif-i">{most(kinds)}</p>
            <ul class="places">{#each places as w (w.name)}<li><b>{w.name}</b> {w.text}</li>{/each}</ul>
          {/if}
          {#each allKinds ? kinds : kinds.slice(0, 8) as k (k.name)}
            {@const full = scale(k)}
            <button class="part" class:on={catF === k.name && !came} aria-pressed={catF === k.name && !came} onclick={() => filter(k.name, whole)}>
              <span class="pname">{k.name === NONE ? "No kind yet" : k.name}</span><span class="amt" class:bad={k.target !== null && k.amount > k.target}>{money(k.amount)}{#if k.target !== null}<span class="of">of {money(k.target)}</span>{/if}</span>
              {#if full}<span class="scale"><Bar id="kind:{k.name}" value={k.amount / full} over={k.target !== null && k.amount > k.target} />{#if k.normal}<i class="mark" style:left="{Math.min(1, k.normal / full) * 100}%"></i>{/if}</span>{/if}
              {#if beside(k)}<span class="meta">{beside(k)}</span>{/if}
            </button>
          {/each}
          {#if kinds.length > 8}<button class="btn sm more" onclick={() => (allKinds = !allKinds)}>{allKinds ? "Show less" : `Show all ${kinds.length}`}</button>{/if}
          {#if unused.length}<p class="meta">Nothing spent on {and(unused.map((k) => k.name))}.</p>{/if}
          {#if usual && !whole}<p class="meta">Normal is the average of your last {usual.months === 3 ? "three" : "two"} months.</p>{/if}
          {#if !whole}<p class="meta">{more.sheet ? "Kinds and targets are from Cashflow.xlsx." : `${more.note} The kinds are those of your plan and your lines.`}</p>{/if}
        </section>
      {/if}
      {#if id === "saved" && loaded}<Savings {accounts} all={counted} {txs} {month} {today} {desk} />{/if}
      {#if id === "came" && income.length}
        <section class="card pad came rise" data-tell="Where the money came from." style="--d: 130ms">
          <h2>What came in</h2>
          {#each income as s (s.cat)}
            {@const c = s.cat === "From savings" ? "Savings" : s.cat === "Not sorted" ? NONE : s.cat}
            <button class="part" class:on={catF === c && came} aria-pressed={catF === c && came} onclick={() => filter(c, false, true)}><span class="pname">{s.cat}</span><span class="amt">{money(s.amount)}</span></button>
          {/each}
        </section>
      {/if}
      {#if id === "large" && big.length}
        <section class="card pad large rise" data-tell="The five largest payments of the month." style="--d: 150ms">
          <h2>Largest payments</h2>
          {#each big as t (t.date + t.line)}{@render row(t, "big")}{/each}
        </section>
      {/if}
      {#if id === "backs" && hasBacks}<Backs list={back} {plan} {today} {desk} {sure} />{/if}
  {/snippet}
  <div class="both"><Cards group="money" cards={CARDS} {card} cols={2} /></div>
  </div>
  {/key}

  {#if everything.length}
    <section bind:this={lines} class="card pad lines rise" data-tell="Every line of the month, with a search." style="--d: 190ms">
      <div class="head"><h2>{allMonths ? "All lines" : `Lines in ${monthName}${part ? `, ${part}` : ""}`}</h2><span class="meta">{list.length} {list.length === 1 ? "line" : "lines"}{q || catF ? `, ${money(Math.round(listSum * 100) / 100)} in all` : ""}</span></div>
      <div class="sub find">
        <input class="field grow" type="search" bind:value={q} placeholder="Search" aria-label="Search lines" />
        <Select bind:value={catF} onchange={() => (came = false)} label="Show only" options={[{ value: "", label: "All kinds" }, ...catNames.map((c) => ({ value: c, label: c === NONE ? "No kind yet" : kindName(c) }))]} />
        <label class="chk"><input type="checkbox" bind:checked={allMonths} />All months</label>
      </div>
      {#if guesses && !allMonths}<p class="meta">{guesses === 1 ? "One line has" : `${guesses} lines have`} no kind, or a guess. Press it to say what it is.</p>{/if}
      {#each list.slice(0, shown) as t (t.raw + t.line + t.date)}{@render row(t, "", allMonths)}
      {:else}<p class="empty">{q || catF ? "No line matches." : "Nothing here yet."}</p>{/each}
      {#if list.length > 5}
        <div class="further">
          {#if list.length > shown}<button class="btn" onclick={() => (shown += 20)}>Load more <span class="of">{shown} of {list.length}</span></button>{/if}
          {#if shown > 5}<button class="btn" onclick={() => (shown = 5)}>Show less</button>{/if}
        </div>
      {/if}
    </section>
  {/if}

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
            <label class="ask"><span>{x}</span><input class="field" value={answers.get(x) ?? ""} onchange={(e) => { const a = e.currentTarget.value; desk.run(() => api.answer(x, a)); }} /></label>
          {/each}
          <p class="meta">No sum uses the answers yet. They stand in rules.md under "Only you know".</p>
        </div>
      </Fold>
    </section>
  {/if}

  <PlanFold {plan} sheet={!!more.sheet?.kinds.some((k) => k.target !== null)} {txs} {month} {today} {loaded} {desk} {sure} />
</div>

<style>
  .round { width: 36px; padding: 0; }
  .none { display: flex; flex-wrap: wrap; align-items: center; gap: 12px 28px; margin-bottom: 14px; }
  .none > :global(:first-child) { margin: 0; }
  .none p { max-width: 46ch; margin: 0; color: var(--ink-soft); }
  .both { --gap: 14px; margin-bottom: 14px; }
  .lines, .folds { margin-bottom: 14px; }
  .part { display: grid; grid-template-columns: minmax(0, 1fr) auto; gap: 4px 12px; margin: 0 -10px; width: calc(100% + 20px); padding: 8px 10px; border-radius: 12px; text-align: left; }
  .part:hover, .part.on { background: var(--hover); }
  .pname { font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .part .meta { grid-column: 1 / -1; }
  .amt.bad { color: var(--bad); }
  .amt .of { margin-left: 6px; }
  .scale { position: relative; grid-column: 1 / -1; }
  .scale .mark { position: absolute; top: -3px; bottom: -3px; width: 2px; margin-left: -1px; border-radius: 1px; background: var(--ink); }
  .key { display: flex; flex-wrap: wrap; justify-content: flex-end; gap: 2px 12px; font-size: 12.5px; color: var(--ink-soft); }
  .key span { display: flex; align-items: center; gap: 6px; }
  .k { width: 16px; height: 8px; border-radius: 999px; background: var(--accent); }
  .k.mark { width: 2px; height: 14px; background: var(--ink); }
  .span { max-width: 260px; margin: 2px 0 10px; }
  .most { margin: 0 0 8px; font-size: 21px; line-height: 1.25; text-wrap: balance; }
  .places { list-style: none; margin: 0 0 10px; padding: 0; font-size: 14px; line-height: 1.5; color: var(--ink-soft); }
  .places li { overflow-wrap: anywhere; }
  .places b { color: var(--ink); }
  .more { margin-top: 6px; }
  .twice { margin-bottom: 14px; }
  .twice p { margin: 0 0 8px; }
  .twice .acts { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 8px; }
  .further { display: flex; gap: 8px; margin-top: 10px; }
  .folds { overflow: hidden; }
  .ask { display: flex; flex-wrap: wrap; align-items: center; gap: 4px 14px; padding: 5px 0; }
  .ask span { flex: 1 1 260px; }
  .ask input { flex: 1 1 220px; }
  .problem { margin: 0 0 12px; color: var(--accent); font-size: 12px; }

  @media (max-width: 720px) {
    .page-head > div:first-child { flex-basis: 0; } /* the small buttons fit beside the title */
    .round, .stm { width: 44px; height: 44px; padding: 0; }
    .stm span { display: none; } /* its name is on the empty page, and in the window it opens */
    .both { --cols: minmax(0, 1fr); }
    .part { min-height: 44px; padding-block: 10px; align-content: center; }
    .find input.grow { flex-basis: 100%; }
  }
</style>
