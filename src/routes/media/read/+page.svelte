<!-- Read: manga and comics from 02_Files\Media, read in the app (chapters, a page reader that remembers the page), in the room that Watch
     and Games have too (lib/media/Room.svelte). An open series stands in its place and colours the page from its cover. -->
<script module lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { list as plan } from "$lib/media/api";
  import { early } from "$lib/media/lists";
  early("library.read", () => scan("read"));
  early("progress", () => prog.load());
  early("history.read", () => history("read"));
  early("plan.reading", () => plan("reading"));
  early("foryou.read", () => invoke("foryou_list", { page: "read" }));
</script>

<script lang="ts">
  import { onBack } from "$lib/ui/back";
  import { tick } from "svelte";
  import { swap } from "$lib/motion";
  import { scan, held, type Library, type Entry, type Group } from "$lib/media/library";
  import { prog } from "$lib/media/progress.svelte";
  import { begunFirst, tonight } from "$lib/media/lib-logic";
  import { list as history } from "$lib/media/history-api";
  import { slug } from "$lib/media/cover-logic";
  import Reader from "$lib/media/Reader.svelte";
  import Room from "$lib/media/Room.svelte";
  import Tile from "$lib/media/Tile.svelte";
  import Show from "$lib/media/Show.svelte";
  import Tinted from "$lib/media/Tinted.svelte";
  import TitlePage from "$lib/media/TitlePage.svelte";
  import AskWatched from "$lib/media/AskWatched.svelte";
  import { askHistory } from "$lib/media/history-ask.svelte";
  import { earlyList, firstRead, onLists } from "$lib/media/lists";
  import { owns } from "$lib/media/open.svelte";
  import { remember, sameOr } from "$lib/remember";
  import { closes } from "$lib/shell/first.svelte";

  const kept = remember<{ lib: Library | undefined; seen: Set<string> }>("read", () => ({ lib, seen }));
  let lib: Library | undefined = $state.raw(kept.lib ?? earlyList<Library>("library.read"));
  let problem = $state("");
  let open = $state<{ name: string; kind: "manga" | "comics" }>(); // the series shown, none for the shelves
  let reading = $state<{ title: string; chapters: Entry[]; start: number }>();
  const slugs = (l: { title: string }[] = []) => new Set(l.map((e) => slug(e.title)));
  let seen: Set<string> = $state.raw(kept.seen ?? slugs(earlyList("history.read"))); // titles in the Read list
  const before = localStorage.getItem("read.top") ?? ""; // the banner's title last time, so the page holds its place in its colours
  const had = held(); // how many titles there were last time, so the page holds their places
  const own = () => scan("read");

  const seenNow = (read = () => history("read")) => read().then(slugs, () => seen);
  async function load(from?: unknown) {
    const first = from === "first";
    try {
      const [l, , s] = await Promise.all([first ? firstRead("library.read", own) : own(), prog.load(), first ? seenNow(() => firstRead("history.read", () => history("read"))) : seenNow()]);
      lib = sameOr(lib, l); seen = sameOr(seen, s); problem = "";
    } catch (e) { problem = String(e); }
    localStorage.setItem("read.top", top?.title.name ?? "");
  }
  load("first");
  $effect(() => onLists(async () => { seen = sameOr(seen, await seenNow()); }, load));

  const shown = $derived(open && lib?.[open.kind].find((g) => g.name === open!.name));
  const tag = $derived(open?.kind === "comics" ? "comic" : "manga");
  const read = (g: Group) => g.items.filter((e) => prog.map[e.rel]?.done).length;
  const mine = $derived(lib && begunFirst([...lib.manga.map((g) => ({ ...g, of: "manga" as const })), ...lib.comics.map((g) => ({ ...g, of: "comics" as const }))], prog.map, 2));
  type Mine = NonNullable<typeof mine>[number];
  const begun = (g: Group) => read(g) < g.items.length && g.items.some((e) => prog.map[e.rel]?.done || (prog.map[e.rel]?.pos ?? 0) > 1);
  type Title = Group & { kind: string };
  const top = $derived(!lib ? undefined : tonight([...lib.manga.map((g) => ({ ...g, kind: "manga" })), ...lib.comics.map((g) => ({ ...g, kind: "comic" }))], prog.map, 2, (e) => e.kind !== "cbr", (name) => seen.has(slug(name))));
  const said = $derived.by(() => {
    if (!top) return "";
    const { items } = top.title, n = items.length, p = prog.map[items[top.at].rel];
    if (!top.going) return `${n} chapter${n === 1 ? "" : "s"}`;
    return `Chapter ${top.at + 1} of ${n}${p && !p.done && p.pos > 1 ? ` · page ${p.pos}` : ""}`;
  });
  const label = (e: Entry) => {
    if (e.kind === "cbr") return "CBR, not supported";
    const p = prog.map[e.rel];
    return p?.done ? "Read" : p && p.pos > 1 ? `Page ${p.pos}` : "";
  };
  /** The reader goes from chapter to chapter, so it gets only those it can show. */
  const start = (g: Group, n: number) => { const chapters = g.items.filter((e) => e.kind !== "cbr"); reading = { title: g.name, chapters, start: Math.max(0, chapters.indexOf(g.items[n])) }; };
  const onkey = (e: KeyboardEvent) => { if (e.key === "Escape" && !e.defaultPrevented && !document.querySelector("[role=dialog]:not([inert] *)") && !reading && open) go(undefined); };
  $effect(() => (open ? onBack(() => go(undefined)) : undefined));
  /** A series opens out of its cover, and folds back into it. */
  const go = (to: typeof open) => swap(async () => { open = to; await tick(); });
  closes(() => open, () => go(undefined));
  const openMine = (g: Mine) => go({ name: g.name, kind: g.of });
  // A planned or finished title that is a series of his own opens that series.
  owns("reading", (title) => {
    const s = slug(title);
    for (const kind of ["manga", "comics"] as const) {
      const g = lib?.[kind].find((g) => slug(g.name) === s);
      if (g) { go({ name: g.name, kind }); return true; }
    }
    return false;
  });
</script>

<svelte:window onkeydown={onkey} />

{#snippet tile(g: Mine)}
  <Tile title={g.name} kind={g.of === "manga" ? "manga" : "comic"} note={read(g) ? `${read(g)} of ${g.items.length} read` : `${g.items.length} chapter${g.items.length === 1 ? "" : "s"}`} label="{g.name}, {read(g)} of {g.items.length} read"
    progress={begun(g) ? read(g) / g.items.length : -1} done={read(g) === g.items.length ? "Read" : ""} grow="cover:{g.name}" onopen={() => openMine(g)} />
{/snippet}

<Tinted title={open?.name ?? ""}>
{#if problem || prog.problem}<p class="problem" role="alert">{problem || prog.problem}</p>{/if}

{#if shown}
  <h1 class="sr">Your comics</h1>
  <Show group={shown} kind={tag} unit="chapter" done="Read" {label} off={(e) => e.kind === "cbr"} onback={() => go(undefined)} onplay={(n) => start(shown!, n)} onhistory={() => { askHistory("read", shown!.name, tag); go(undefined); }}
    note={shown.items.some((e) => e.kind === "cbr") ? "CBR files are not supported. Convert them to CBZ." : ""} />
{:else}
  <Room page="read" {before} {mine} {tile} {load} id={(g) => `${g.of}:${g.name}`} onopen={openMine}
    stage={!lib ? undefined : top ? { title: top.title.name, kind: top.title.kind, top: top.going ? "Continue reading" : "Not read yet", note: said, ratio: top.going ? read(top.title) / top.title.items.length : -1, cta: top.going ? "Continue" : "Start", onplay: () => start(top!.title, top!.at) } : null}
    rows={[{ v: "comics", title: "Comics", wait: had.comics }, { v: "manga", title: "Manga", wait: had.manga }]} none="Nothing here yet. Press Add for your first comic or manga." />
{/if}
</Tinted>

<TitlePage />
<AskWatched />

{#if reading}<Reader title={reading.title} chapters={reading.chapters} start={reading.start} onclose={() => (reading = undefined)} />{/if}

<style>
  .sr { position: absolute; width: 1px; height: 1px; margin: 0; overflow: hidden; clip-path: inset(50%); }
  .problem { margin: 0 0 12px; color: var(--accent); font-size: 13px; }
</style>
