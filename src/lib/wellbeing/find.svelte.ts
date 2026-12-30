// Recipes from outside, for Meals > Discover: TheMealDB without a key, and Claude with the owner's own (recipes.rs). What was found stays while
// the app is open, so going to a recipe and back asks nothing again.
import { invoke } from "@tauri-apps/api/core";
import { Online, type Found } from "$lib/mind/online.svelte";
import { isLink } from "$lib/home/home-logic";
import { HIGH, highProtein } from "./high-protein";
import { url } from "$lib/media/library";
import type { Ingredient } from "./wellbeing";

export type Whole = { name: string; tags: string[]; time: number | null; serves: number | null; ingredients: Ingredient[]; method: string[]; source: string; id: string; pic: string; area: string };
export type Hit = { id: string; name: string; pic: string; /** what of the search is in it */ uses: string[]; /** protein in all of it, where it was counted */ grams?: number };
type Idea = { name: string; why: string; minutes: number; serves: number; tags: string[]; ingredients: string[]; steps: string[]; link: string };

export const KINDS = [HIGH, "Pasta", "Chicken", "Vegetarian", "Seafood", "Breakfast", "Beef", "Vegan", "Dessert", "Lamb", "Pork", "Starter", "Side"];
export const found = $state({ q: "", /** the words, or the kind, that the hits are for */ of: "", hits: [] as Hit[], busy: false, problem: "" });
export const ideas = new Online<Idea>("recipes");
export const askIdeas = (q: string) => ideas.run((id) => invoke<Found<Idea>>("recipes_ask", { id, q: found.of === HIGH ? `${q}. High in protein: at least 35 g for each person` : q }));
export const ideaAs = (i: Idea): Whole => ({ name: i.name, tags: i.tags, time: i.minutes > 0 ? i.minutes : null, serves: i.serves > 0 ? i.serves : null, ingredients: i.ingredients.map((text) => ({ text, aisle: "Other" })), method: i.steps, source: i.link, id: "", pic: "", area: "" });

// ---- A link becomes a recipe (recipe_link.rs) ----
type Linked = { whole: Whole | null; url: string; words: string; pic: string };
export const linked = $state({ url: "", busy: false, problem: "", whole: null as Whole | null });
export const reader = new Online<Idea>("recipe-link");
/** The link in what was pasted: apps often share it in the middle of a sentence. */
export const linkIn = (q: string) => { const l = q.match(/https:\/\/\S+/i)?.[0] ?? (isLink(q) ? `https://${q.trim().replace(/^http:\/\//i, "")}` : ""); return l.replace(/[).,"']+$/, ""); };
export function forget() { reader.clear(); Object.assign(linked, { url: "", busy: false, problem: "", whole: null }); }
/** The page itself first; what it does not say in one piece, Claude reads. Gives the recipe, null without one or when another link came. */
export async function fromLink(url: string): Promise<Whole | null> {
  forget();
  Object.assign(linked, { url, busy: true });
  const mine = () => linked.url === url && linked.busy;
  try {
    const l = await invoke<Linked>("recipes_link", { url });
    if (!mine()) return null;
    let w = l.whole;
    if (!w) {
      if (!(await reader.run((id) => invoke<Found<Idea>>("recipes_ask_link", { id, url: l.url, words: l.words })))) throw reader.problem;
      if (!mine()) return null;
      if (reader.items[0]) w = { ...ideaAs(reader.items[0]), pic: "", source: l.url };
      else throw reader.note || "There is no recipe on that page.";
    }
    linked.whole = w;
    return w;
  } catch (e) { if (mine()) linked.problem = String(e); return null; } finally { if (mine()) linked.busy = false; }
}

let turn = 0;
/** Fills the hits. An answer that a newer question has overtaken is dropped. */
async function fill(of: string, ask: () => Promise<Hit[]>) {
  const me = ++turn;
  Object.assign(found, { of, busy: true, problem: "" });
  try { const hits = await ask(); if (me === turn) found.hits = hits; } catch (e) { if (me === turn) Object.assign(found, { hits: [], problem: String(e) }); }
  if (me === turn) found.busy = false;
}
export const search = (q: string) => fill(q, () => invoke<Hit[]>("recipes_find", { q }));
export const ofKind = (kind: string) => { found.q = ""; return fill(kind, async () => (kind === HIGH ? highProtein() : invoke<Hit[]>("recipes_kind", { kind }))); };
export const show = (id: string) => invoke<Whole>("recipes_show", { id });
export const addWhole = (recipe: Whole) => invoke<string>("recipes_add", { recipe });

const pics = new Map<string, Promise<string>>();
/** The address of a picture, "" when it cannot come. The app keeps it on this PC. */
export function picture(h: { id: string; pic: string }): Promise<string> {
  if (!h.id || !h.pic) return Promise.resolve("");
  let p = pics.get(h.id);
  if (!p) pics.set(h.id, (p = invoke<string | null>("recipes_picture", { id: h.id, pic: h.pic }).catch(() => null).then((f) => { if (!f) pics.delete(h.id); return f ? url(f) : ""; })));
  return p;
}
