<!-- A quiet bar when a bank file that the user downloaded has payments Money lacks. It looks when the page opens and when he comes back to
     the window. Look opens the list of the lines (Statement.svelte), so nothing is added without a yes. -->
<script lang="ts">
  import { untrack } from "svelte";
  import * as api from "./money";
  import { lift } from "$lib/ui/pop";
  import { undo } from "$lib/undo.svelte";
  import { dayLong } from "./dates";
  import type { Tx } from "./money-logic";
  import type { Read } from "./waiting";
  import type { Statement } from "./statement";

  let { have, today, onlook }: { /** every line of Money, once it is read */ have: Tx[]; today: string; /** `done`: the lines were added */ onlook: (files: { name: string; got: Statement; data: string }[], done: () => void) => void } = $props();

  let offer = $state.raw<{ id: string; name: string; many: number; got: Statement; data: string }[]>([]);
  let at = 0; // the newest look: one that ends later says nothing
  const read = new Map<string, Statement | null>(), datas = new Map<string, string>(); // null: no list of payments
  const settled = new Set<string>(); // he answered here, and the file with the answers may not be written yet

  async function look() {
    const mine = ++at;
    try {
      const w = await api.waiting().then((w) => ({ ...w, files: w.files.filter((f) => !settled.has(f.id)) })), files: Read[] = [], bad: Record<string, { account: string; state: "out" }> = {};
      if (w.files.length) {
        const { readFile, unpack } = await import("./file");
        for (const f of w.files) {
          if (!read.has(f.id)) {
            datas.set(f.id, await api.waitingRead(f.id));
            read.set(f.id, await readFile(f.name, unpack(datas.get(f.id)!)).catch(() => null));
          }
          const got = read.get(f.id);
          if (got) files.push({ id: f.id, got }); else bad[f.id] = { account: "", state: "out" };
        }
      }
      const { decide } = await import("./waiting"), d = decide(files, have, w.looks, w.first), said = { ...bad, ...d.said };
      if (mine !== at) return;
      offer = d.offer.map((o) => ({ ...o, name: w.files.find((f) => f.id === o.id)!.name, data: datas.get(o.id)! }));
      if (w.first || Object.keys(said).length) await api.waitingSaid(said);
    } catch { /* a phone, or a file that OneDrive has not brought yet: the next look finds it */ }
  }
  $effect(() => { have; untrack(look); }); // also after lines were added or removed
  $effect(() => { window.addEventListener("focus", look); return () => window.removeEventListener("focus", look); });

  const many = $derived(offer.reduce((a, o) => a + o.many, 0)), days = $derived({ from: offer.map((o) => o.got.from).sort()[0], to: offer.map((o) => o.got.to).sort().at(-1)! });
  const accounts = $derived([...new Set(offer.map((o) => o.got.account).filter(Boolean))].join(" and "));
  function settle(state: "in" | "out") {
    const said = Object.fromEntries(offer.map((o) => [o.id, { account: o.got.account, state }]));
    at++;
    for (const o of offer) settled.add(o.id);
    offer = [];
    api.waitingSaid(said).catch(() => {}); // then it asks once more
  }
</script>

<!-- A bar over the page, so nothing moves when it comes. The Undo bar has the same place and goes first. -->
{#if offer.length && !undo.key && !undo.problem}
  <div class="offer float" transition:lift role="group" aria-label="New payments you downloaded">
    <p role="status"><b>{many} new {many === 1 ? "payment" : "payments"}</b> in {offer.length === 1 ? "a file" : `${offer.length} files`} you downloaded<small>{accounts ? `${accounts}, ` : ""}{dayLong(days.from, today)} to {dayLong(days.to, today)}</small></p>
    <button class="btn sm pri" onclick={() => onlook(offer, () => settle("in"))}>Look</button>
    <button class="btn sm" onclick={() => settle("out")}>Not now</button>
  </div>
{/if}

<style>
  .offer {
    position: fixed; left: 50%; bottom: 24px; translate: -50% 0; z-index: 55;
    display: flex; align-items: center; gap: 8px; width: max-content; max-width: min(620px, calc(100% - 32px));
    padding: 10px 12px 10px 20px; border-radius: 26px; color: var(--ink);
  }
  p { flex: 1; min-width: 0; margin: 0 10px 0 0; font-size: 14px; }
  small { display: block; margin-top: 1px; font-size: 13px; color: var(--ink-soft); }
  .btn { flex: none; }
  /* Phone size: above the bar at the bottom, as the Undo bar. */
  @media (max-width: 720px) {
    .offer { bottom: calc(max(8px, env(safe-area-inset-bottom, 0px) - 10px) + 126px); flex-wrap: wrap; width: calc(100% - 32px); padding: 14px 16px; }
    p { flex-basis: 100%; margin: 0; }
    .btn { flex: 1; min-height: 44px; }
  }
</style>
