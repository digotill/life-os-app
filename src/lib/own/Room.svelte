<!-- One section of one's own: its name, and its parts as cards. All of it is changed right here. Each write looks up its line again, so a
     quick second one is no change from elsewhere. -->
<script lang="ts">
  import { invoke, isTauri } from "@tauri-apps/api/core";
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import { SvelteMap } from "svelte/reactivity";
  import { fade } from "svelte/transition";
  import { hold } from "$lib/mind/autosave";
  import { openLink } from "$lib/media/post.svelte";
  import { ownHref, PAGES } from "$lib/nav";
  import PicMenu, { menuAt, type Act, type Menu } from "$lib/media/PicMenu.svelte";
  import { onPhone } from "$lib/phone";
  import { remember } from "$lib/remember";
  import { attempt } from "$lib/run";
  import { elementAt } from "$lib/shell/half-place";
  import { whileShown } from "$lib/shell/keep.svelte";
  import TaskRow from "$lib/TaskRow.svelte";
  import { isoDay, prettyDay } from "$lib/ui/date";
  import { dateField } from "$lib/ui/DatePop.svelte";
  import Problem from "$lib/ui/Problem.svelte";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import { binned } from "$lib/undo.svelte";
  import Spark from "$lib/viz/Spark.svelte";
  import { ownActs } from "./acts";
  import { bareOf, cardName, copied, endOf, KINDS, siteOf, sizeSays, wides } from "./logic";
  import Notes from "./Notes.svelte";
  import { loadOwn, own, type Held, type Line, type Part } from "./own.svelte";

  let { id }: { id: string } = $props();
  const LOT = 100, NOBODY = "That part is gone. Nothing was changed.";
  const s = $derived(own.all?.find((s) => s.id === id));
  const wide = $derived(wides(s?.parts.map((p) => p.kind) ?? []));
  const laptop = !onPhone();

  // What was typed and not added yet stays, also when the page is left. By the place and name of its part.
  // svelte-ignore state_referenced_locally
  const kept = remember(`own:${id}`, (): { drafts: Record<string, string[]> } => ({ drafts }));
  let drafts = $state<Record<string, string[]>>(kept.drafts ?? {});
  let problem = $state(""), menu = $state.raw<Menu>(), more = $state<Record<string, boolean>>({}), busy = $state(""), over = $state("");
  let says = $state<{ key: string; text: string }>({ key: "", text: "" });
  let editing = $state(""), draft = $state<string[]>([]); // the open card
  const keyOf = (p: Part, i = (s?.parts ?? []).filter((x) => x.line < p.line && x.raw === p.raw).length) => `${p.raw}|${i}`;
  const rowKey = (p: Part, r: Line) => `${p.raw}|${r.raw}|${p.rows.filter((x) => x.line < r.line && x.raw === r.raw).length}`;

  /** A line of a list keeps its row when it is ticked. */
  const lineKey = (p: Part, r: Line) => `${p.raw}|${r.fields[0]}|${p.rows.filter((x) => x.line < r.line && x.fields[0] === r.fields[0]).length}`;

  // ---- Writes, one after the other
  let chain: Promise<unknown> = Promise.resolve(), ok = true;
  const now = () => own.all?.find((s) => s.id === id)?.parts ?? [];
  function run(write: () => Promise<unknown>): Promise<boolean> {
    const next = chain.then(() => { problem = ""; return attempt(write, loadOwn, (m) => (problem = m)); });
    chain = next.then((v) => (ok = v));
    return next;
  }
  /** `write` gets the part as it stands by then, also when it has another name by now. */
  function onPart(p: Part, write: (at: { id: string; line: number; raw: string }, now: Part) => Promise<unknown>) {
    const was = now(), i = was.findIndex((x) => x.line === p.line), same = was.slice(0, i).filter((x) => x.raw === p.raw).length;
    return run(async () => {
      const all = now(), at = all.filter((x) => x.raw === p.raw)[same] ?? (all.length === was.length && all[i]?.kind === p.kind ? all[i] : undefined);
      if (!at) throw NOBODY;
      return write({ id, line: at.line, raw: at.raw }, at);
    });
  }
  function onRow(p: Part, r: Line, write: (at: { id: string; line: number; raw: string }, now: Line) => Promise<unknown>) {
    const list = r === p.head ? [] : p.rows, i = list.indexOf(r), same = list.slice(0, i).filter((x) => x.raw === r.raw).length;
    return onPart(p, (_, part) => {
      const at = r === p.head ? part.head : (part.rows.filter((x) => x.raw === r.raw)[same] ?? (part.rows.length === list.length ? part.rows[i] : undefined));
      if (!at) throw "That line is gone. Nothing was changed.";
      return write({ id, line: at.line, raw: at.raw }, at);
    });
  }
  // A field that is being typed in saves when it is left. Shutting the window, or leaving the page, leaves it.
  let root = $state<HTMLElement>();
  $effect(() => hold(async () => {
    const el = document.activeElement;
    if (el instanceof HTMLInputElement && root?.contains(el) && el.hasAttribute("data-saves")) el.blur();
    await chain;
    const v = ok;
    ok = true;
    return v;
  }));
  const enter = (e: KeyboardEvent) => { if (e.key === "Enter") (e.currentTarget as HTMLElement).blur(); };

  // ---- Parts
  const addPart = (k: (typeof KINDS)[number]) => run(() => invoke("section_part_add", { id, title: k.title, kind: k.v }));
  const kindActs = (): Act[] => KINDS.map((k) => ({ label: k.label, run: () => addPart(k) }));
  const under = (e: MouseEvent, label: string, acts: Act[]) => { const r = (e.currentTarget as HTMLElement).getBoundingClientRect(); menu = { x: r.right - 190, y: r.bottom + 6, label, acts }; };
  function rename(p: Part, el: HTMLInputElement) {
    if (!el.value.trim()) return void (el.value = p.title);
    if (el.value.trim() !== p.title) void onPart(p, (at) => invoke("section_part_set", { ...at, title: el.value }));
  }
  const partActs = (p: Part, i: number): Act[] => [
    ...(p.kind === "files" && laptop ? [{ label: "Open the folder", run: () => onPart(p, (at) => invoke("section_file_open", { ...at, name: "", show: false })) }] : []),
    ...(p.kind === "table" ? [{ label: "Add a column", run: () => addColumn(p) }] : []),
    ...(i ? [{ label: "Move up", run: () => onPart(p, (at) => invoke("section_part_move", { ...at, down: false })) }] : []),
    ...(i < s!.parts.length - 1 ? [{ label: "Move down", run: () => onPart(p, (at) => invoke("section_part_move", { ...at, down: true })) }] : []),
    { label: `Remove ${p.title}`, run: () => onPart(p, (at) => invoke<string>("section_part_cut", at).then(binned(p.title))) },
  ];

  // ---- Lines
  const fresh = (p: Part): string[] => (p.kind === "numbers" ? [isoDay(new Date()), ""] : p.kind === "cards" ? ["", "", ""] : p.kind === "table" ? cols(p).map(() => "") : [""]);
  const draftOf = (p: Part) => drafts[keyOf(p)] ?? fresh(p);
  const type = (p: Part, i: number, v: string) => { const d = [...draftOf(p)]; d[i] = v; drafts[keyOf(p)] = d; };
  const filled = (p: Part) => (p.kind === "numbers" ? !!draftOf(p)[1]?.trim() : draftOf(p).some((x) => x.trim()));
  async function add(e: Event, p: Part) {
    e.preventDefault();
    if (!filled(p)) return;
    const key = keyOf(p), mine = [...draftOf(p)];
    let fields = mine;
    if (p.kind === "cards") { // a link alone, or in front of its words, is found
      const words = mine[0].split(/\s+/), at = words.findIndex((w) => /^(https?:\/\/|www\.)\S/i.test(w));
      if (at >= 0 && !mine[1].trim()) fields = [words.filter((_, i) => i !== at).join(" "), words[at], mine[2]];
      fields[1] = linked(fields[1]);
    }
    delete drafts[key]; // empty at once, so a second Enter cannot add it twice
    if (!(await onPart(p, (at) => invoke("section_row_add", { ...at, fields }))) && !drafts[key]) drafts[key] = mine;
    else more[key] ||= p.rows.length >= LOT;
  }
  const linked = (v: string) => { const t = v.trim(); return !t || /^https?:\/\//i.test(t) ? t : /^[^\s/]+\.[^\s]+$/.test(t) ? `https://${t}` : t; };
  const setRow = (p: Part, r: Line, to: (now: Line) => { fields?: string[]; done?: boolean }) => onRow(p, r, (at, n) => invoke("section_row_set", { ...at, fields: n.fields, done: n.done, ...to(n) }));
  /** The ticks on their way to the file: they show with the press. */
  const ticks = new SvelteMap<string, boolean>();
  function tick(p: Part, r: Line) {
    const key = lineKey(p, r), done = !(ticks.get(key) ?? r.done);
    ticks.set(key, done);
    void setRow(p, r, () => ({ done })).then((ok) => { if (!ok || ticks.get(key) === done) ticks.delete(key); });
  }
  const cut = (p: Part, r: Line) => onRow(p, r, (at) => invoke<string>("section_row_cut", at).then(binned(r.fields.find((f) => f.trim()) ?? "Line")));
  const cardActs = (p: Part, r: Line): Act[] => [...(r.fields[1] ? [{ label: "Open", run: () => go(r) }] : []), { label: "Edit", run: () => edit(p, r) }, { label: "Delete", run: () => cut(p, r) }];
  const go = (r: Line) => openLink(r.fields[1]).catch((e) => (problem = String(e)));
  function edit(p: Part, r: Line) { draft = [r.fields[0], r.fields[1] ?? "", r.fields[2] ?? ""]; editing = rowKey(p, r); }
  async function saveCard(e: Event, p: Part, r: Line) {
    e.preventDefault();
    const fields = [draft[0], linked(draft[1]), draft[2]];
    if (await setRow(p, r, () => ({ fields }))) editing = "";
  }

  // ---- Tables
  const cols = (p: Part) => { const n = Math.max(p.head?.fields.length ?? 0, ...p.rows.map((r) => r.fields.length), 1); return Array.from({ length: n }, (_, i) => p.head?.fields[i] ?? ""); };
  const setCell = (p: Part, r: Line, i: number, el: HTMLInputElement) => {
    if (el.value.trim() === (r.fields[i] ?? "")) return;
    const v = el.value;
    void setRow(p, r, (n) => { const f = cols(p).map((_, k) => n.fields[k] ?? ""); f[i] = v; return { fields: f }; }).then((ok) => { if (!ok) problem ||= "Not saved"; });
  };
  const addColumn = (p: Part) => {
    const head = [...cols(p).map((c, i) => c || `Column ${i + 1}`), `Column ${cols(p).length + 1}`];
    return p.head ? setRow(p, p.head, () => ({ fields: head })) : onPart(p, (at) => invoke("section_row_add", { ...at, fields: head }));
  };

  // ---- Files
  type Copy = { copied: number; skipped: number };
  async function files(p: Part, cmd: "section_file_pick" | "section_file_drop", paths?: string[]) {
    if (busy) return;
    const key = keyOf(p);
    let got: Copy | null = null;
    busy = key; says = { key: "", text: "" };
    await onPart(p, async (at) => { got = await invoke<Copy | null>(cmd, paths ? { ...at, paths } : at); });
    busy = "";
    if (got) says = { key, text: copied(got) };
  }
  const openFile = (p: Part, f: Held, show = false) => onPart(p, (at) => invoke("section_file_open", { ...at, name: f.name, show }));
  const fileActs = (p: Part, f: Held): Act[] => [
    ...(laptop ? [{ label: "Open", run: () => openFile(p, f) }, { label: "Show in folder", run: () => openFile(p, f, true) }] : []),
    { label: "Delete", run: () => onPart(p, (at) => invoke<string>("section_file_cut", { ...at, name: f.name }).then(binned(f.name))) },
  ];
  /** The part under the pointer, else the first one for files. */
  function aim(x: number, y: number): string {
    const el = elementAt(x / devicePixelRatio, y / devicePixelRatio);
    if (!el || !root?.contains(el)) return "";
    const key = el.closest<HTMLElement>("[data-files]")?.dataset.files, p = s?.parts.find((p) => p.kind === "files");
    return key ?? (p ? keyOf(p) : "new");
  }
  async function dropped(key: string, paths: string[]) {
    if (key === "new" && !(await addPart(KINDS[0]))) return;
    const p = key === "new" ? now().find((p) => p.kind === "files") : s?.parts.find((p) => keyOf(p) === key);
    if (p) await files(p, "section_file_drop", paths);
  }
  whileShown(() => {
    if (!isTauri() || !laptop) return;
    const off = getCurrentWebview().onDragDropEvent(({ payload: p }) => {
      if (p.type === "leave") over = "";
      else if (p.type === "drop") { const to = aim(p.position.x, p.position.y); over = ""; if (to && s && p.paths.length) void dropped(to, p.paths); }
      else over = s ? aim(p.position.x, p.position.y) : "";
    });
    return () => { over = ""; off.then((f) => f(), () => {}); };
  });
</script>

<div class="own" bind:this={root}>
{#if s}
  <header class="page-head">
    <div><h1 class="page-title rise" style="--d: 40ms">{s.name}</h1></div>
    <div class="acts">
      <button class="btn" aria-haspopup="menu" onclick={(e) => under(e, "Add a part", kindActs())}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" /></svg>Add a part</button>
      <button class="dots" aria-label="More for {s.name}" aria-haspopup="menu" onclick={(e) => under(e, s.name, ownActs(id))}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3 8h.01M8 8h.01M13 8h.01" /></svg></button>
    </div>
  </header>
  <Problem text={problem || own.problem} />
  {#if !s.parts.length}
    <section class="card start" data-tell="What this page is made of" class:over={over === "new"}>
      <h2>What goes in here?</h2>
      <div class="kinds">{#each KINDS as k (k.v)}<button class="btn" onclick={() => addPart(k)}>{k.label}</button>{/each}</div>
    </section>
  {/if}
  <div class="parts">
    {#each s.parts as p, i (keyOf(p))}
      {@const key = keyOf(p)}
      {@const all = more[key]}
      <section class="card part" class:wide={wide[i]} class:over={over === key} data-tell="One part of a section you made" data-kind={p.kind} data-files={p.kind === "files" ? key : undefined}>
        <header>
          <input class="title" data-prose data-saves value={p.title} aria-label="Name of this part" maxlength="60" onchange={(e) => rename(p, e.currentTarget)} onkeydown={enter} />
          {#if p.kind === "files" && laptop && p.files.length}<button class="btn sm" disabled={!!busy} onclick={() => files(p, "section_file_pick")}>{busy === key ? "Adding…" : "Add files"}</button>{/if}
          <button class="dots" aria-label="More for {p.title}" aria-haspopup="menu" onclick={(e) => under(e, p.title, partActs(p, i))}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3 8h.01M8 8h.01M13 8h.01" /></svg></button>
        </header>
        {#if p.kind === "files"}
          {#if p.files.length}
            <div class="tiles">
              {#each all ? p.files : p.files.slice(0, LOT) as f (f.name)}
                <button class="file" onclick={(e) => (laptop ? openFile(p, f) : under(e, f.name, fileActs(p, f)))} oncontextmenu={(e) => { const m = menuAt(e, f.name, fileActs(p, f)); if (m) menu = m; }}>
                  <span class="sheet-of" class:dir={f.folder} aria-hidden="true">{f.folder ? "" : endOf(f.name)}</span>
                  <span class="what"><b>{f.folder ? f.name : bareOf(f.name)}</b><small>{f.folder ? "Folder" : sizeSays(f.size)}</small></span>
                </button>
              {/each}
            </div>
          {:else if laptop}
            <button class="none" disabled={!!busy} onclick={() => files(p, "section_file_pick")}><b>{busy === key ? "Adding…" : "Add files"}</b><small>or drop them here</small></button>
          {:else}<p class="quiet">No files yet</p>{/if}
          {#if says.key === key}<p class="quiet" role="status" in:fade={{ duration: 150 }}>{says.text}</p>{/if}
        {:else if p.kind === "notes"}
          <Notes text={p.text} label={p.title} save={(was, text) => onPart(p, (at) => invoke("section_notes", { ...at, was, text }))} />
        {:else if p.kind === "list"}
          <div class="list">
            {#each all ? p.rows : p.rows.slice(0, LOT) as r (lineKey(p, r))}
              <TaskRow full dated={false} today="" key={lineKey(p, r)} it={{ line: r.line, raw: r.raw, text: r.fields[0], done: ticks.get(lineKey(p, r)) ?? r.done, date: null } as never}
                ontoggle={() => tick(p, r)} onremove={() => cut(p, r)} onedit={(t) => setRow(p, r, () => ({ fields: [t] }))} onlost={(t) => type(p, 0, t)} />
            {/each}
          </div>
        {:else if p.kind === "cards"}
          {#if p.rows.length}
            <div class="tiles">
              {#each all ? p.rows : p.rows.slice(0, LOT) as r (rowKey(p, r))}
                {#if editing === rowKey(p, r)}
                  <form class="cardform" onsubmit={(e) => saveCard(e, p, r)}>
                    <input class="field" data-prose bind:value={draft[0]} aria-label="Name" placeholder="Name" />
                    <input class="field" bind:value={draft[1]} aria-label="Link" placeholder="Link" />
                    <input class="field" data-prose bind:value={draft[2]} aria-label="Words" placeholder="A few words" />
                    <span><button class="btn sm pri">Save</button><button type="button" class="btn sm" onclick={() => (editing = "")}>Cancel</button></span>
                  </form>
                {:else}
                  <div class="link">
                    <button class="file" onclick={() => (r.fields[1] ? go(r) : edit(p, r))} oncontextmenu={(e) => { const m = menuAt(e, cardName(r.fields), cardActs(p, r)); if (m) menu = m; }}>
                      <span class="what"><b>{cardName(r.fields)}</b>{#if r.fields[2] && (r.fields[0].trim() || r.fields[1])}<span class="words">{r.fields[2]}</span>{/if}{#if r.fields[1] && r.fields[0].trim()}<small>{siteOf(r.fields[1])}</small>{/if}</span>
                    </button>
                    <button class="dots" aria-label="More for {cardName(r.fields)}" aria-haspopup="menu" onclick={(e) => under(e, cardName(r.fields), cardActs(p, r))}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3 8h.01M8 8h.01M13 8h.01" /></svg></button>
                  </div>
                {/if}
              {/each}
            </div>
          {/if}
        {:else if p.kind === "table"}
          <div class="table scrolls">
            <table style:--cols={cols(p).length}>
              {#if p.head}<thead><tr>{#each cols(p) as c, k (k)}<th><input data-prose data-saves value={c} aria-label="Name of column {k + 1}" onchange={(e) => setCell(p, p.head!, k, e.currentTarget)} onkeydown={enter} /></th>{/each}<th class="end"></th></tr></thead>{/if}
              <tbody>
                {#each all ? p.rows : p.rows.slice(0, LOT) as r, n (n)}
                  <tr>{#each cols(p) as c, k (k)}<td><input data-prose data-saves value={r.fields[k] ?? ""} aria-label="{c || `Column ${k + 1}`}, row {n + 1}" onchange={(e) => setCell(p, r, k, e.currentTarget)} onkeydown={enter} /></td>{/each}<td class="end"><button class="x" aria-label="Delete row {n + 1}" onclick={() => cut(p, r)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8" /></svg></button></td></tr>
                {/each}
              </tbody>
            </table>
          </div>
        {:else if p.kind === "numbers" && p.rows.length}
          {@const by = [...p.rows].sort((a, b) => a.fields[0].localeCompare(b.fields[0]))}
          {@const end = by[by.length - 1]}
          <div class="figure"><div><strong class="num">{Number(end.fields[1]).toLocaleString("en-GB")}</strong><small>{prettyDay(end.fields[0])}</small></div>{#if by.length > 1}<Spark values={by.slice(-60).map((r) => +r.fields[1])} width={220} height={64} label={p.title} />{/if}</div>
          <ul class="days">
            {#each (all ? by : by.slice(-4)).toReversed() as r (rowKey(p, r))}
              <li><span>{prettyDay(r.fields[0])}</span><b>{Number(r.fields[1]).toLocaleString("en-GB")}</b><button class="x" aria-label="Delete {r.fields[1]} of {prettyDay(r.fields[0])}" onclick={() => cut(p, r)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8" /></svg></button></li>
            {/each}
          </ul>
        {/if}
        {#if !all && (p.kind === "files" ? p.files.length : p.rows.length) > (p.kind === "numbers" ? 4 : LOT)}<button class="btn sm all" onclick={() => (more[key] = true)}>Show all {p.kind === "files" ? p.files.length : p.rows.length}</button>{/if}
        {#if p.kind !== "files" && p.kind !== "notes"}
          <form class="add" class:cells={p.kind === "table"} onsubmit={(e) => add(e, p)}>
            {#if p.kind === "numbers"}
              <input class="field day" data-date use:dateField={[draftOf(p)[0], (v) => type(p, 0, v)]} aria-label="Day" />
              <input class="field" inputmode="decimal" value={draftOf(p)[1]} oninput={(e) => type(p, 1, e.currentTarget.value)} aria-label="Number" placeholder="Number" />
            {:else if p.kind === "table"}
              {#each cols(p) as c, k (k)}<input class="field" data-prose value={draftOf(p)[k] ?? ""} oninput={(e) => type(p, k, e.currentTarget.value)} aria-label="New {c || `column ${k + 1}`}" placeholder={c || (p.head ? `Column ${k + 1}` : "Names of the columns, one at a time")} />{/each}
            {:else}
              <input class="field" data-prose value={draftOf(p)[0]} oninput={(e) => type(p, 0, e.currentTarget.value)} aria-label="Add to {p.title}" placeholder={p.kind === "cards" ? "Add a name or a link" : "Add a line"} />
            {/if}
            <button class="btn sm" disabled={!filled(p)}>Add</button>
          </form>
        {/if}
      </section>
    {/each}
  </div>
{:else if own.all}
  <header class="page-head"><div><h1 class="page-title">Not here any more</h1></div></header>
  <Problem text={own.problem} />
  <p class="quiet">This section was removed. Nothing in it is lost.</p>
  <a class="btn" href="/pc/bin">Open the bin</a>
{:else}
  <header class="page-head"><div><h1 class="page-title">{PAGES.find((p) => p.href === ownHref(id))?.label ?? "Section"}</h1></div></header>
  <Skeleton id="own-{id}" cards={2} lines={4} />
{/if}
</div>

{#if menu}<PicMenu {...menu} onclose={() => (menu = undefined)} />{/if}

<style>
  .parts { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 14px; align-items: start; }
  .own { container: own / inline-size; }
  .part { min-width: 0; padding: 14px 18px 18px; border-radius: 22px; }
  .part.wide { grid-column: 1 / -1; }
  .part.over, .start.over { outline: 2px solid var(--accent); outline-offset: -2px; }
  .part > header { display: flex; align-items: center; gap: 6px; margin: 0 -8px 8px 0; }
  .title { flex: 1; min-width: 0; min-height: 36px; margin-left: -8px; padding: 2px 8px; border: 0; border-radius: 10px; background: none; color: var(--ink); font-size: 18px; font-weight: 700; text-overflow: ellipsis; }
  .title:focus { background: var(--field); outline: none; }
  .dots { flex: none; display: grid; place-items: center; width: 36px; height: 36px; border-radius: 50%; color: var(--ink-soft); transition: background-color 120ms var(--ease-out), transform 120ms var(--ease-out); }
  .dots:active, .file:active { transform: scale(0.97); }
  .dots svg { width: 16px; fill: none; stroke: currentColor; stroke-width: 2.6; stroke-linecap: round; }
  .acts .btn svg { width: 14px; height: 14px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  .start { padding: 28px; border-radius: 22px; display: grid; gap: 16px; justify-items: center; text-align: center; }
  .start h2 { margin: 0; font-size: 20px; }
  .kinds { display: flex; flex-wrap: wrap; justify-content: center; gap: 10px; }
  .quiet { margin: 8px 0; color: var(--ink-soft); }

  .tiles { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(250px, 100%), 1fr)); gap: 10px; }
  .file { display: flex; align-items: center; gap: 12px; width: 100%; min-height: 64px; padding: 10px 14px; border-radius: 16px; background: var(--hover); text-align: left; transition: background-color 150ms var(--ease-out), transform 120ms var(--ease-out); }
  .what { flex: 1; min-width: 0; display: grid; gap: 1px; }
  .what b { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-weight: 650; }
  .words { font-size: 14px; color: var(--ink-soft); overflow-wrap: anywhere; }
  small { font-size: 13px; color: var(--ink-soft); }
  .sheet-of { flex: none; display: grid; place-items: center; width: 40px; height: 46px; border-radius: 9px; background: var(--accent-tint); color: var(--accent); font-size: 12px; font-weight: 800; text-transform: uppercase; }
  .sheet-of.dir { height: 34px; border-radius: 5px 10px 10px 10px; background: var(--accent); }
  .link { position: relative; }
  .link .file { padding-right: 48px; height: 100%; }
  .link .dots { position: absolute; top: calc(50% - 18px); right: 8px; }
  .cardform { display: grid; gap: 8px; }
  .cardform span { display: flex; gap: 8px; }
  .none { display: grid; place-content: center; justify-items: center; gap: 2px; width: 100%; min-height: 120px; border-radius: 16px; border: 1.5px dashed var(--ink-faint); transition: background-color 150ms var(--ease-out); }

  .table { overflow-x: auto; }
  table { width: 100%; min-width: calc(var(--cols) * 110px); border-collapse: collapse; table-layout: fixed; }
  th, td { padding: 0; border-bottom: 1px solid var(--card-line); }
  th input { font-weight: 700; color: var(--ink-soft); }
  td input, th input { width: 100%; min-height: 42px; padding: 4px 10px; border: 0; border-radius: 8px; background: none; color: var(--ink); text-overflow: ellipsis; }
  table input:focus { background: var(--field); outline: none; }
  .end { width: 40px; }
  .x { flex: none; display: grid; place-items: center; width: 32px; height: 32px; border-radius: 50%; color: var(--ink-faint); opacity: 0; transition: opacity 150ms var(--ease-out), background-color 150ms var(--ease-out); }
  .x svg { width: 12px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  tr:hover .x, li:hover .x, .x:focus-visible { opacity: 1; }

  .figure { display: flex; align-items: center; justify-content: space-between; gap: 18px; }
  .figure div { display: grid; }
  .figure strong { font-size: 34px; line-height: 1.15; }
  .days { list-style: none; margin: 10px 0 0; padding: 0; }
  .days li { display: flex; align-items: center; gap: 10px; min-height: 36px; border-top: 1px solid var(--card-line); }
  .days span { flex: 1; color: var(--ink-soft); }
  .days b { font-variant-numeric: tabular-nums; }

  .add { display: flex; gap: 8px; margin-top: 10px; }
  .add .field { flex: 1; width: 0; min-height: 40px; }
  .add .day { flex: 0 0 140px; }
  .add .btn, .all { min-height: 40px; }
  .all { margin-top: 10px; }
  @media (hover: hover) and (pointer: fine) {
    .file:hover, .none:hover { background: var(--soft); }
    .dots:hover, .x:hover { background: var(--hover); color: var(--ink); }
    .title:not(:focus):hover, table input:not(:focus):hover { background: var(--field); }
  }
  @media (hover: none) { .x { opacity: 1; } }
  @container own (max-width: 760px) { .part { grid-column: 1 / -1; } }
  @media (max-width: 720px) {
    .part { padding: 12px 14px 14px; }
    .dots, .x { width: 44px; height: 44px; }
    .x { opacity: 1; }
    .title, td input, th input, .add .field, .add .btn, .all, .kinds .btn, .part > header .btn, .cardform :is(.field, .btn) { min-height: 44px; }
    .add.cells { flex-wrap: wrap; }
    .add.cells .field { flex: 1 1 40%; }
  }
</style>
