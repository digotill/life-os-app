// A title goes to the list of what he finished: out of the plan, with its stars and the day.
import { invoke } from "@tauri-apps/api/core";
import { list as planList, done as planDone, undone } from "./api";
import { slug } from "./cover-logic";
import { planAs } from "./foryou-logic";
import { add, list, type Kind } from "./history-api";
import { rowOf } from "./history-logic";
import { listsChanged } from "./lists";
import { ymd } from "$lib/plan-logic";
import { saving } from "$lib/run";
import { offerBack } from "$lib/undo.svelte";
import { prog } from "./progress.svelte";

/** Its line leaves the plan, along with what it says. It gives the way back, none when it was not planned. */
async function unplan(kind: Kind, title: string, tag: string, date: string) {
  const { file, tag: is } = planAs(kind === "played" ? "game" : tag || (kind === "read" ? "manga" : "movie")), secs = ["To watch", "To read", "Backlog"];
  const mine = (await planList(file)).find((e) => slug(e.title) === slug(title) && secs.includes(e.section) && (!tag || !e.tag || e.tag === is));
  if (!mine) return;
  const was = await planDone(file, mine, date);
  return () => undone(file, was);
}

export async function finish(kind: Kind, title: string, tag: string, rating: number) {
  const date = ymd(new Date()); // the day is kept for "Newest" without asking; there is no note to fill in
  await unplan(kind, title, tag, date); // first: adding the title then only gives it the stars
  await add(kind, { title, tag, rating, date, note: "" });
  listsChanged(); // the banner looks again too
}

const busy = new Set<string>();
/** "Mark as watched": its files are done, it is out of the plan and in the list of finished titles, and Undo puts all three back.
    A title that is in the list already keeps its line there. Gives what went wrong, "" for nothing. */
export async function markSeen(kind: "watched" | "read", title: string, tag: string, rels: string[]) {
  const key = `${kind}:${tag}:${title}`;
  if (busy.has(key)) return "";
  busy.add(key);
  const back: (() => Promise<unknown>)[] = [];
  const undo = async () => {
    let bad = "";
    for (const f of back.reverse()) await f().catch((e) => (bad ||= String(e))); // one that fails does not keep the others
    listsChanged();
    if (bad) throw bad;
  };
  try {
    await saving((async () => {
      back.push(await prog.done(rels));
      const date = ymd(new Date()), planned = await unplan(kind, title, tag, date);
      if (planned) back.push(planned);
      if (!rowOf(await list(kind), title, tag)) {
        await add(kind, { title, tag, rating: 0, date, note: "" });
        back.push(async () => { const e = rowOf(await list(kind), title, tag); if (e) await invoke("history_remove", { kind, line: e.line, raw: e.raw }); }); // not `remove`: that offers an Undo of its own
      }
    })());
    listsChanged();
    offerBack(kind === "read" ? "Read" : "Watched", title, undo);
    return "";
  } catch (e) {
    await undo().catch(() => {});
    return `It was not marked. ${e}`;
  } finally { busy.delete(key); }
}
