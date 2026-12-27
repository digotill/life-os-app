// A title goes to the list of what he finished: out of the plan, with its stars and the day.
import { list as planList, done as planDone } from "./api";
import { slug } from "./cover-logic";
import { planAs } from "./foryou-logic";
import { add, type Kind } from "./history-api";
import { listsChanged } from "./lists";
import { ymd } from "$lib/plan-logic";
import { prog } from "./progress.svelte";

/** `rels`: its files on this PC, marked as done with it. */
export async function finish(kind: Kind, title: string, tag: string, rating: number, rels: string[] = []) {
  const date = ymd(new Date()); // the day is kept for "Newest" without asking; there is no note to fill in
  // Out of the plan first: its line goes along with what it says. Adding the title then only gives it the stars.
  const { file: plan, tag: is } = planAs(kind === "played" ? "game" : tag || (kind === "read" ? "manga" : "movie")), secs = ["To watch", "To read", "Backlog"];
  const mine = (await planList(plan)).find((e) => slug(e.title) === slug(title) && secs.includes(e.section) && (!tag || !e.tag || e.tag === is));
  if (mine) await planDone(plan, mine, date);
  await add(kind, { title, tag, rating, date, note: "" });
  await prog.done(rels);
  listsChanged(); // the banner looks again too
}
