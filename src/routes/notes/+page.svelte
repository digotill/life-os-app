<!-- Notes: one Markdown file per note in notes\, the one used last first, the pinned ones in a part of their own on top. A press opens a note over the page, and it saves itself.
     Put away moves a note to notes\archive\, and it can come back from the line under the notes. -->
<script lang="ts">
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import { Opened } from "$lib/opened.svelte";
  import { comesBack, lastUsed, Order, use } from "$lib/used.svelte";
  import { remember } from "$lib/remember";
  import { opensAt, opensOnNew } from "$lib/shell/new.svelte";
  import { cursorAt } from "$lib/shell/find";
  import { fmtDate } from "$lib/fmt";
  import { attempt } from "$lib/run";
  import { tick } from "svelte";
  import { notesList, notesArchive, type Note } from "$lib/mind/mind";
  import { Keeper } from "$lib/mind/keep.svelte";
  import { noteText, type NoteText } from "$lib/mind/kinds";
  import { put } from "$lib/mind/put";
  import { finder, keepSame, plain, wordsOf } from "$lib/mind/notes-logic";
  import { find, lookEverywhere } from "$lib/mind/find.svelte";
  import { noteTall } from "$lib/mind/tall";
  import { swapKind } from "$lib/mind/swap";
  import Away from "$lib/mind/Away.svelte";
  import NoteTile from "$lib/mind/NoteTile.svelte";
  import NotesHead from "$lib/mind/NotesHead.svelte";
  import Nothing from "$lib/mind/Nothing.svelte";
  import Sheet from "$lib/mind/Sheet.svelte";
  import Wall from "$lib/mind/Wall.svelte";
  import Problem from "$lib/ui/Problem.svelte";
  import { parse } from "$lib/plan-logic";
  import { phone } from "$lib/phone";
  import { closes } from "$lib/shell/first.svelte";

  const kept = remember("notes", () => ({ list }));
  let list: Note[] = $state.raw(kept.list ?? []);
  let problem = $state("");
  let loaded = $state(!!kept.list);
  const order = new Order(), fileOf = (n: Note) => `notes/${n.file}.md`, times = () => lastUsed(list, (n) => n.file, fileOf);
  const arrive = () => order.open(times()); // what was used last stands first, and nothing moves until the page is opened again
  arrive();
  comesBack(arrive);
  opensOnNew(() => show(fresh));
  let ed = $state<NoteText | null>(null);
  let away = $state<Away>();
  let gone = $state(""); // the put-away note that Search found

  const text = new Keeper(noteText, () => ({ title: ed!.title, body: ed!.body, pinned: ed!.pinned }), (v) => { ed = { ...v }; });
  const of = (n: Note) => ({ v: { title: n.title, body: n.body, pinned: n.pinned }, mtime: n.mtime });
  const fresh = { file: "", title: "", body: "", pinned: false, modified: "", mtime: 0 };
  const same = (a: Note, b: Note) => a.mtime === b.mtime && a.pinned === b.pinned && a.modified === b.modified && a.title === b.title && a.body === b.body;

  async function load() {
    await text.ready;
    try { list = keepSame(list, await notesList(), (n) => n.file, same); order.take(times()); problem = ""; } catch (e) { problem = String(e); }
    loaded = true;
  }
  load();
  $effect(() => {
    // The open note follows its file while nothing is typed in it.
    const f = async () => {
      if (!ed) return load();
      const there = await text.look(async () => { await load(); const n = list.find((x) => x.file === text.id); return problem || !text.id ? { v: { ...ed! }, mtime: 0 } : n && of(n); });
      if (!there) show(null);
    };
    window.addEventListener("focus", f);
    return () => window.removeEventListener("focus", f);
  });

  const write = (n: Note) => { if (n.file) use(fileOf(n)); text.open(n.file, of(n)); };
  /** Opens a note, or closes the open one. False when its text is not in the file: it stays open, with the reason. */
  async function show(n: Note | null) {
    if (!(await text.flush())) return false;
    if (n) write(n);
    else { ed = null; text.close(); load(); }
  }
  closes(() => ed, () => show(null));
  /** A press on a tile found by a word goes to that word. */
  async function read(n: Note) {
    if ((await show(n)) === false || !words.length || phone.current) return;
    const low = plain(n.body), at = Math.min(...words.map((w) => low.indexOf(w)).filter((i) => i >= 0));
    if (at < Infinity) { await tick(); cursorAt(n.body.slice(at).split("\n", 1)[0]); }
  }
  opensAt("note", async (f) => {
    if (!(await text.flush())) return;
    await load();
    const n = list.find((x) => x.file === f);
    if (n) write(n);
  });
  opensAt("away", (f) => (gone = f));
  function pin(n: Note) {
    let v = { ...of(n).v, pinned: !n.pinned };
    list = list.map((x) => (x === n ? { ...n, pinned: v.pinned } : x)); // it goes to its part at once
    return attempt(() => put(noteText, { id: n.file, key: n.file, base: of(n).v, since: n.mtime, get: () => v, set: (x) => { v = x; } }), load, (m) => (problem = m));
  }
  const drop = async () => { if (!(await text.drop())) show(null); };
  /** Puts the open note away, or makes a list of it. What was typed is in its file first. */
  async function leave(how: (file: string, title: string) => Promise<unknown>) {
    if (!(await text.flush()) || !text.id) return;
    const file = text.id, title = ed!.title.trim() || file;
    try { await how(file, title); } catch (e) { text.problem = String(e); return; }
    await show(null);
    away?.load();
  }

  /** Enter in the title goes on to the text. */
  function toText(e: KeyboardEvent & { currentTarget: HTMLElement }) {
    if (e.key !== "Enter" || e.isComposing) return;
    e.preventDefault();
    e.currentTarget.closest("[role=dialog]")!.querySelector("textarea")!.focus();
  }

  const shut = new Opened("notes.shut"); // every card stands at its whole height, but these
  const words = $derived(wordsOf(find.q));
  const look = finder((n: Note) => [n.title, n.body]);
  const shown = $derived(look(order.sort(list, (n) => n.file), words));
  const changed = $derived(list.find((n) => n.file === text.id)?.modified ?? "");
  const date = (d: string) => (d ? fmtDate(parse(d), { day: "numeric", month: "short", year: "numeric" }) : "");
</script>

{#snippet pinIcon()}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M6 2.5h4l-.6 4 2.1 2.2H4.5l2.1-2.2zM8 8.7V13.5" /></svg>{/snippet}

{#snippet tile(n: Note, i: number, first: boolean, tall: number)}
  <NoteTile {n} {words} {tall} open={!shut.has(n.file)} rise={first && i < 12} delay={90 + i * 25} onopen={() => read(n)} onpin={() => pin(n)} onturn={() => shut.turn(n.file)} />
{/snippet}

<NotesHead name="notes" one="note" all={list.length} shown={shown.length} {loaded} hint="Find a word" about="Gift ideas, house info, anything worth keeping.">
  <button class="btn pri" onclick={() => show(fresh)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" /></svg>New note</button>
</NotesHead>
{#if !ed}<Problem text={problem} />{/if}

{#if shown.length}
  <Wall of={shown} about={find.q} visit={order.visit} tall={(n, room) => noteTall(n, !shut.has(n.file), room)} {tile} />
{:else if list.length}
  <Nothing art="search" text="Nothing with these words.">
    <button class="btn" onclick={() => lookEverywhere(find.q.trim())}>Look everywhere</button>
  </Nothing>
{:else if loaded}
  <Nothing art="notes" text="No notes yet. Write the first one.">
    <button class="btn" onclick={() => show(fresh)}>Write a note</button>
  </Nothing>
{:else}
  <Skeleton id="notes" cards={6} lines={3} h={360} />
{/if}
{#if loaded}<Away bind:this={away} kind="Note" {words} show={gone} onback={load} onerror={(e) => (problem = String(e))} />{/if}

{#if ed}
  <Sheet label={text.id ? ed.title || "Note" : "New note"} card={text.id} onclose={() => show(null)}>
    {#snippet head()}
      <input class="name" bind:value={ed!.title} oninput={() => text.edit()} onblur={() => text.flush()} onkeydown={toText} placeholder="Title" aria-label="Title" data-first={text.id ? undefined : ""} />
      <button class="round" class:on={ed!.pinned} role="switch" aria-checked={ed!.pinned} aria-label="Pin this note" onclick={() => { ed!.pinned = !ed!.pinned; text.edit(); }}>{@render pinIcon()}</button>
    {/snippet}
    <Problem text={text.problem || problem} drop={text.problem ? drop : undefined} />
    <textarea class="scrolls" data-at bind:value={ed.body} oninput={() => text.edit()} onblur={() => text.flush()} rows="10" placeholder="Write anything" aria-label="Note"></textarea>
    {#snippet foot()}
      <span class="left">{changed ? `Changed ${date(changed)}` : "It saves by itself."}</span>
      <button class="btn" disabled={!text.id} onclick={() => leave((file, title) => swapKind(`notes/${file}.md`, title))}>Make it a list</button>
      <button class="btn" disabled={!text.id} onclick={() => leave(notesArchive)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M2.5 4.5h11v2h-11zM3.5 6.5v6h9v-6M6.5 9h3" /></svg>Put away</button>
    {/snippet}
  </Sheet>
{/if}

<style>
  textarea { flex: 0 1 auto; width: calc(100% + var(--edge) - var(--bar)); min-height: 220px; field-sizing: content; overflow-y: auto; resize: none; border: 0; background: none; padding: 8px 0 4px; font-size: 16.5px; line-height: 1.6; }
  textarea:focus-visible { outline: none; } /* the caret says where you are: no box round the whole note */
  @media (max-width: 720px) {
    textarea { min-height: 45dvh; }
    span.left.left { flex-basis: 100%; } /* the two buttons share the row under it */
  }
</style>
