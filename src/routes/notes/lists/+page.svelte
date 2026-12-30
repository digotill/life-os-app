<!-- Lists: one checklist file per list, in lists\, the one used last first, the pinned ones in a part of their own on top. A tile shows the first lines to tick, a press opens the whole list over the page.
     The groceries of Meals (groceries.md) stand among them: the same lines, never a copy, and opened they are the part of Meals itself. -->
<script lang="ts">
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import { Opened } from "$lib/opened.svelte";
  import { comesBack, lastUsed, Order, use } from "$lib/used.svelte";
  import { remember } from "$lib/remember";
  import { attempt } from "$lib/run";
  import { opensAt } from "$lib/shell/new.svelte";
  import { findOnPage } from "$lib/shell/find";
  import { phone } from "$lib/phone";
  import { onDestroy, tick } from "svelte";
  import { fade } from "svelte/transition";
  import { leaves } from "$lib/shell/keep.svelte";
  import { undo } from "$lib/undo.svelte";
  import TaskRow from "$lib/TaskRow.svelte";
  import Problem from "$lib/ui/Problem.svelte";
  import { grow } from "$lib/pc/grow";
  import { lists as readLists, createList, renameList, archiveList, addCheck, setCheck, editCheck, removeCheck, pinList, clearList, type List } from "$lib/life/life";
  import type { Item } from "$lib/plan";
  import { ymd } from "$lib/plan-logic";
  import { keyed } from "$lib/projects/logic";
  import { hold, saveAll as saveRows } from "$lib/mind/autosave";
  import { finder, wordsOf } from "$lib/mind/notes-logic";
  import { find, lookEverywhere } from "$lib/mind/find.svelte";
  import { swapKind } from "$lib/mind/swap";
  import Away from "$lib/mind/Away.svelte";
  import ListTile from "$lib/mind/ListTile.svelte";
  import NotesHead from "$lib/mind/NotesHead.svelte";
  import Nothing from "$lib/mind/Nothing.svelte";
  import Sheet from "$lib/mind/Sheet.svelte";
  import { linesGlide } from "$lib/mind/lines-glide";
  import { listTall } from "$lib/mind/tall";
  import Wall from "$lib/mind/Wall.svelte";
  import { closes } from "$lib/shell/first.svelte";
  import { goto } from "$app/navigation";
  import Groceries from "$lib/shopping/Groceries.svelte";
  import { shop } from "$lib/shopping/shop.svelte";
  import type { Grocery } from "$lib/wellbeing/meals-logic";
  import { groceries, setGrocery } from "$lib/wellbeing/wellbeing";

  const FIRST = 60, FOOD = "groceries.md";
  const basket = (all: Grocery[]): List => ({ file: FOOD, name: "Groceries", pinned: false, items: all.map((g, i) => ({ line: i, raw: g.aisle, text: g.text, done: g.done, date: null })) });
  // What was typed and is not in its file yet stays here, also when the page is left: the new line of a list, by its file.
  const kept = remember("lists", (): { lists: List[]; adding: Record<string, string> } => ({ lists, adding }));
  let lists: List[] = $state.raw(kept.lists ?? []);
  const order = new Order(), times = () => lastUsed(lists, (l) => l.file);
  const arrive = () => order.open(times()); // what was used last stands first, and nothing moves until the page is opened again
  arrive();
  comesBack(arrive);
  let problem = $state("");
  let adding = $state<Record<string, string>>(kept.adding ?? {});
  let big = $state<string | null>(null); // file of the open list, "" for a new one that has no name yet
  let name = $state("");
  let built = $state(FIRST);
  let away = $state<Away>();
  let gone = $state(""); // the put-away list that Search found
  const open = $derived(big ? lists.find((l) => l.file === big) : undefined);
  const done = $derived(open?.items.filter((i) => i.done).length ?? 0);
  let loaded = $state(!!kept.lists); // no empty line flashes before the first read
  let today = $state(ymd(new Date()));

  const ticks = new Map<string, { done: boolean }>(); // ticks on their way to a file, by the key of their line
  /** The list with those ticks: a file read before one of them does not take it off the page. */
  const ahead = (l: List): List => ([...ticks.keys()].some((k) => k.startsWith(`${l.file}|`)) ? { ...l, items: keyed(l.file, l.items).map(({ key, it }) => ({ ...it, done: ticks.get(key)?.done ?? it.done })) } : l);
  async function load() {
    today = ymd(new Date());
    try {
      let lost = "";
      const [own, food] = await Promise.all([readLists(), groceries().catch((e) => { lost = String(e); return [] as Grocery[]; })]);
      lists = (own.length || food.length ? [...own, basket(food)] : own).map(ahead); order.take(times()); problem = lost;
      if (big && !lists.some((l) => l.file === big)) big = null; // put away elsewhere
    } catch (e) { problem = String(e); }
    loaded = true;
  }
  load();
  $effect(() => {
    window.addEventListener("focus", load);
    return () => window.removeEventListener("focus", load);
  });

  const run = (f: () => Promise<unknown>) => attempt(f, load, (m) => (problem = m));

  function pin(l: List) {
    lists = lists.map((x) => (x === l ? { ...l, pinned: !l.pinned } : x)); // it goes to its part at once
    return run(() => pinList(l.file, !l.pinned));
  }
  function show(l: List | null) { if (l) use(l.file); big = l?.file ?? ""; name = l?.name ?? ""; built = FIRST; problem = ""; }
  /** One at a time: Enter in the name also takes the focus from it, and must not make the list twice. */
  let chain: Promise<unknown> = Promise.resolve();
  const inLine = (f: () => Promise<boolean>) => { const next = chain.then(f); chain = next; return next; };
  const keyOf = (l: List, it: Item) => keyed(l.file, l.items).find((r) => r.it === it)?.key ?? "";
  /** Writes to a line as the write before it left it, wherever it stands by then: a quick second press is no change from elsewhere. */
  function on(l: List, it: Item, write: (now: Item) => Promise<unknown>) {
    const key = keyOf(l, it);
    return inLine(() => run(() => write(keyed(l.file, lists.find((x) => x.file === l.file)?.items ?? []).find((r) => r.key === key)?.it ?? it)));
  }
  // A failed edit keeps the row open, so the typed text is not lost.
  const edit = (l: List, it: Item, text: string) => on(l, it, (now) => editCheck(l.file, now, text)).then((ok) => { if (!ok) throw new Error(problem); });
  /** Shows at once. */
  function check(l: List, it: Item) {
    const key = keyOf(l, it), mine = { done: !it.done };
    ticks.set(key, mine);
    const wrote = on(l, it, (now) => (l.file === FOOD ? setGrocery(now.raw, now.text, mine.done) : setCheck(l.file, now, mine.done)).finally(() => ticks.get(key) === mine && ticks.delete(key)));
    lists = lists.map(ahead);
    return wrote;
  }
  /** The name is in the file. The first one of a new list makes that list. */
  const saveName = () => inLine(async () => {
    const to = name.trim().replace(/\s+/g, " ");
    if (big === null || (big && !open)) return true;
    if (!to) { name = open?.name ?? ""; return true; } // a list always has a name
    if (big) return to === open!.name || run(() => renameList(big!, to));
    let made = "";
    if (!(await run(async () => { made = await createList(to); }))) return false;
    if (adding[""]) { adding[made] = adding[""]; delete adding[""]; }
    big = made;
    return true;
  });
  const addItem = () => inLine(async () => {
    const file = big, text = file ? (adding[file] ?? "") : "";
    if (!file || !text.trim()) return true;
    adding[file] = ""; // empty at once, so a second Enter cannot add it twice
    const ok = await run(() => addCheck(file, text));
    if (!ok) adding[file] = text + (adding[file] ?? "");
    else { // the new line stands last, and in view
      built = Math.max(built, (lists.find((l) => l.file === file)?.items.length ?? 0));
      await tick();
      document.querySelector(".sheet .lines > .row:last-of-type")?.scrollIntoView({ block: "nearest", behavior: "smooth" });
    }
    return ok;
  });
  /** Everything typed into the open list is saved. False when it is not. */
  const save = async () => (await saveName()) && (await addItem());
  const typed = $derived(big !== null && ((!!name.trim() && name.trim().replace(/\s+/g, " ") !== (open?.name ?? "")) || !!adding[big]?.trim()));
  $effect(() => { if (typed) return hold(saveAll); }); // only then: a list that is just open holds nothing back
  const ASK = "Give the list a name first.";
  /** A new list with a line but no name: it says so and goes to the name, and nothing shuts. */
  function nameless() {
    if (problem === ASK) problem = "";
    if (big !== "" || name.trim() || !adding[""]?.trim()) return false;
    problem = ASK;
    document.querySelector<HTMLInputElement>(".sheet .name")?.focus();
    return true;
  }
  /** The page or the window goes: nobody can be asked for a name, so it gets a plain one. */
  function saveAll() {
    if (big === "" && !name.trim() && adding[""]?.trim()) name = "New list";
    return save();
  }
  /** The page is left with the list open. */
  async function saveLeft() {
    if (big === null) return;
    const left = [open ? "" : name.trim(), adding[big]?.trim()].filter(Boolean).join(", ");
    if (!(await saveAll())) undo.problem = `Not saved: ${left || name.trim()}`;
  }
  leaves(() => void saveLeft());
  onDestroy(saveLeft);
  async function close() {
    if (nameless()) return false;
    if (!(await saveRows()) || !(await save())) return false; // a line that is being edited too
    big = null;
  }
  closes(() => big !== null, close);
  async function enter(e: SubmitEvent) {
    e.preventDefault();
    if (nameless()) return;
    const box = (e.currentTarget as HTMLElement).closest(".sheet")!;
    if (await save()) box.querySelector<HTMLInputElement>(".add input")?.focus();
  }
  async function leave(how: (l: List) => Promise<unknown>) {
    if (!(await saveRows()) || !(await save()) || !open) return;
    if (await run(() => how(open))) { big = null; away?.load(); }
  }

  opensAt("new", () => show(null));
  opensAt("list", async (f) => { await load(); const l = lists.find((x) => x.file === f); if (l) show(l); });
  opensAt("away", (f) => (gone = f));

  const shut = new Opened("lists.shut"); // every card stands at its whole height, but these
  const words = $derived(wordsOf(find.q));
  const look = finder((l: List) => [l.name, l.items.map((i) => i.text).join("\n")]);
  const shown = $derived(look(order.sort(lists, (l) => l.file), words));
  const read = (l: List) => { show(l); if (words.length) findOnPage(find.q); };
</script>

{#snippet tile(l: List, i: number, first: boolean, tall: number)}
  <ListTile {l} {words} {tall} open={!shut.has(l.file)} rise={first && i < 12} delay={90 + i * 25} onopen={() => read(l)} onpin={l.file === FOOD ? undefined : () => pin(l)} onturn={() => shut.turn(l.file)} ontick={(it) => check(l, it)} />
{/snippet}

{#snippet fresh()}<button class="btn pri" onclick={() => show(null)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" /></svg>New list</button>{/snippet}

<NotesHead name="lists" one="list" all={lists.length} shown={shown.length} {loaded} hint="Find a word" about="Restaurants to try, things to watch, anything to tick.">
  {#if lists.length || !loaded}{@render fresh()}{/if}
</NotesHead>
{#if big === null}<Problem text={problem} />{/if}

{#if shown.length}
  <Wall of={shown} about={find.q} visit={order.visit} tall={(l, room) => listTall(l, !shut.has(l.file), room)} {tile} />
{:else if lists.length}
  <Nothing art="search" text="Nothing with these words.">
    <button class="btn" onclick={() => lookEverywhere(find.q.trim())}>Look everywhere</button>
  </Nothing>
{:else if loaded}
  <Nothing art="lists" text="No lists yet.">{@render fresh()}</Nothing>
{:else}
  <Skeleton id="lists" cards={3} lines={5} h={300} />
{/if}
{#if loaded}<Away bind:this={away} kind="List" {words} show={gone} onback={load} onerror={(e) => (problem = String(e))} />{/if}

{#if big === FOOD}
  <Sheet label="Groceries" card={FOOD} wide onclose={close}>
    {#snippet head()}<h2 class="food">Groceries</h2>{/snippet}
    <Groceries first={!phone.current} onlink={(link) => shop.add("", { link }).then(() => goto("/shopping"))} onchange={load} />
    {#snippet foot()}<a class="btn" href="/wellbeing/meals">Open Meals</a>{/snippet}
  </Sheet>
{:else if big !== null}
  <Sheet label={open?.name ?? "New list"} card={big} onclose={close}>
    {#snippet head()}
      <form class="named" data-saves onsubmit={enter}><input class="name" bind:value={name} onblur={saveName} placeholder="Name of the list" aria-label="List name" data-first={big ? undefined : ""} /></form>
      {#if open}{@const l = open}<button class="round" class:on={l.pinned} role="switch" aria-checked={l.pinned} aria-label="Pin this list" onclick={() => pin(l)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M6 2.5h4l-.6 4 2.1 2.2H4.5l2.1-2.2zM8 8.7V13.5" /></svg></button>{/if}
    {/snippet}
    <Problem text={problem} />
    {#if open}
      {@const l = open}
      <div class="lines" class:long={l.items.length > 40} data-found use:linesGlide>
        {#each keyed(l.file, l.items).slice(0, built) as { key, it } (key)}
          <TaskRow {it} {key} {today} full dated={false} ontoggle={() => check(l, it)} onremove={() => on(l, it, (now) => removeCheck(l.file, now))} onedit={(x) => edit(l, it, x)} onlost={(x) => (problem = `That line changed elsewhere. Your words: ${x}`)} />
        {/each}
        {#if l.items.length > built}<span class="next" use:grow={() => (built += 30)}></span>{/if}
      </div>
    {/if}
    {#snippet foot()}
      <!-- An open list has the cursor here, but not on a phone: the keys would lie over the lines. -->
      <form class="add" class:only={!open} onsubmit={enter}>
        <input class="field" data-prose data-first={open && !phone.current ? "" : undefined} bind:value={adding[big!]} placeholder="Add a line" aria-label={open ? `Add to ${open.name}` : "Add a line"} />
        <button class="btn pri" disabled={!(adding[big!] ?? "").trim()}>Add</button>
      </form>
      {#if open}
        <span class="left" role="status">{open.items.length ? `${done} of ${open.items.length} done` : "Nothing on it yet"}</span>
        {#if done}<button class="btn" transition:fade={{ duration: 120 }} onclick={() => inLine(() => run(() => clearList(open, done)))}>Take out {done} ticked</button>{/if}
        <button class="btn" onclick={() => leave((l) => swapKind(l.file, l.name))}>Make it a note</button>
        <button class="btn" onclick={() => leave(archiveList)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M2.5 4.5h11v2h-11zM3.5 6.5v6h9v-6M6.5 9h3" /></svg>Put away</button>
      {/if}
    {/snippet}
  </Sheet>
{/if}

<style>
  .named { flex: 1; min-width: 0; display: flex; }
  .food { flex: 1; margin: 0; font-size: 22px; font-weight: 700; }
  .lines { margin-top: 6px; }
  .long :global(.row) { content-visibility: auto; contain-intrinsic-height: auto 44px; }
  .next { display: block; height: 1px; }
  .add { flex: 1 1 100%; display: flex; gap: 8px; padding-bottom: 12px; border-bottom: 1px solid var(--card-line); margin-bottom: 4px; }
  .only { padding: 0; margin: 0; border: 0; }
  .add input { flex: 1; min-height: 40px; padding: 6px 14px; font-size: 15.5px; }
  @media (max-width: 720px) { .add input { min-height: 44px; font-size: 16px; } .add .btn { flex: none; } }
</style>
