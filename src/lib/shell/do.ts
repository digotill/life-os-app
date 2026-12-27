// Does what a line of Search says (do-logic.ts), with the commands the pages use, and offers Undo.
import { invoke } from "@tauri-apps/api/core";
import { addItem, habits, habitTicks, setDone, setHabit, todos, type Item } from "$lib/plan";
import { addGroceries, dropGroceries, groceries, setGrocery } from "$lib/wellbeing/wellbeing";
import { isLink } from "$lib/home/home-logic";
import { addThing, removeThing, shopping, type Put } from "$lib/shopping/shopping";
import { addCheck, lists } from "$lib/life/life";
import { ymd } from "$lib/plan-logic";
import { focus } from "$lib/focus.svelte";
import { noteDone } from "$lib/overview/kept.svelte";
import { offerBack } from "$lib/undo.svelte";
import type { Act, Known } from "./do-logic";

export async function read(): Promise<Known<Item>> {
  const day = ymd(new Date());
  const [h, t, d, l, s] = await Promise.all([habits(), habitTicks(day, day), todos(), lists(), shopping()]);
  return { habits: h, ticked: t[day] ?? [], todos: d, lists: l, albums: s.albums };
}

const same = (a: string, b: string) => a.trim().toLowerCase() === b.trim().toLowerCase();
/** The newest open line with these words, for Undo: its place in the file may have moved. */
function newest(all: Item[], text: string, date: string | null, done = false) {
  const it = all.findLast((x) => x.done === done && same(x.text, text) && x.date === date);
  if (!it) throw "That line changed since. Undo it on its page.";
  return it;
}

/** Puts things on the groceries and gives the way back. What is on the list already keeps its aisle: a ticked one opens again, an open one is not doubled. */
async function buyFood(items: string[]) {
  const all = await groceries(), was = items.map((text) => all.find((g) => !g.done && same(g.text, text)) ?? all.find((g) => same(g.text, text)) ?? { aisle: "", text, done: null });
  const change = was.filter((g) => g.done !== false);
  if (!change.length) return;
  const asked = change.map(({ aisle, text }) => ({ aisle, text })), on = (await addGroceries(asked)) ?? asked.map((g) => ({ aisle: g.aisle || "Other", text: g.text }));
  const ticked = (g: { text: string }) => change.some((c) => c.done && same(c.text, g.text));
  return async () => {
    for (const g of on.filter(ticked)) await setGrocery(g.aisle, g.text, true);
    await dropGroceries(on.filter((g) => !ticked(g)));
  };
}

/** Throws when it was not saved, so the typed words can stay. */
export async function run(a: Act<Item>) {
  if (a.kind === "todo") {
    await addItem("todo.md", a.text, a.date);
    offerBack("Added", a.text, async () => { const it = newest(await todos(), a.text, a.date || null); await invoke("plan_item_remove", { file: "todo.md", line: it.line, raw: it.raw }); });
  } else if (a.kind === "list") {
    await addCheck(a.file, a.text);
    offerBack("Added", a.text, async () => { const it = newest((await lists()).find((l) => l.file === a.file)?.items ?? [], a.text, null); await invoke("life_check_remove", { file: a.file, line: it.line, raw: it.raw }); });
  } else if (a.kind === "grocery") {
    const undo = await buyFood(a.items);
    if (!undo) throw "It is on the groceries already.";
    offerBack("Added", a.items.join(", "), undo);
  } else if (a.kind === "shop") {
    const put: Put[] = [];
    for (const t of a.things) put.push(await addThing(t.album, isLink(t.name) ? { link: t.name } : { name: t.name }));
    const made = put.filter((p) => p && !p.again), undo = a.items.length ? await buyFood(a.items) : undefined;
    if (put.every((p) => p?.again) && !undo) throw `It is on the list already${put[0]?.album ? `, in ${put[0].album}` : ""}.`;
    offerBack("Added", [...a.things.map((t) => t.name), ...a.items].join(", "), async () => {
      for (const p of made) await removeThing(p);
      await undo?.();
    });
  } else if (a.kind === "habit") {
    const day = ymd(new Date());
    await setHabit(day, a.name, true);
    offerBack("Ticked", a.name, () => setHabit(day, a.name, false));
  } else if (a.kind === "done") {
    const it = a.item;
    await setDone("todo.md", it, true);
    noteDone(it.text, true);
    offerBack("Ticked", it.text, async () => { await setDone("todo.md", newest(await todos(), it.text, it.date, true), false); noteDone(it.text, false); });
  } else if (a.kind === "focus") {
    const was = focus.minutes;
    focus.minutes = a.minutes;
    focus.go(a.what);
    offerBack("Started", `${a.minutes} min of focus`, async () => { focus.stop(); focus.minutes = was; }); // under a minute, so nothing is kept
  }
}
