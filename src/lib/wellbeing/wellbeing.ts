// Self-care, meals, recipes and groceries: Markdown files read and written by wellbeing.rs.
import { invoke } from "@tauri-apps/api/core";
import { ask } from "$lib/ahead";
import { binned, offerBack } from "$lib/undo.svelte";
import type { Grocery } from "./meals-logic";

export type Routine = { name: string; steps: string[] };
export type SelfCare = { routines: Routine[]; ideas: string[]; away: string[]; ticked: string[] };
export type Ingredient = { text: string; aisle: string };
export type Recipe = { file: string; name: string; tags: string[]; time: number | null; ingredients: Ingredient[]; method: string[]; /** a favourite */ star: boolean; serves: number | null; /** the web page it comes from */ source: string; mtime: number };

export const selfCare = (date: string) => ask<SelfCare>("wb_selfcare", { date });
export const tickStep = (date: string, key: string, done: boolean) => invoke<void>("wb_selfcare_tick", { date, key, done });
export const addLine = (section: string, text: string) => invoke<void>("wb_sc_add", { section, text });
export const removeLine = (section: string, text: string) => invoke<string>("wb_sc_remove", { section, text }).then(binned(text));
export const renameLine = (section: string, old: string, text: string) => invoke<void>("wb_sc_rename", { section, old, new: text });
/** The step stands before `before` then, or last. */
export const moveStep = (section: string, text: string, before: string | null) => invoke<void>("wb_sc_move", { section, text, before });
/** Takes a built-in idea off the menu, or brings it back. */
export const putIdeaAway = (text: string, away: boolean) => invoke<void>("wb_idea_away", { text, away });
export const addRoutine = (name: string) => invoke<void>("wb_sc_routine_add", { name });
export const dropRoutine = (name: string) => invoke<string>("wb_sc_routine_drop", { name }).then(binned(name));

/** What is in now; the `aisle` of each item is its meal. */
export const food = () => ask<Grocery[]>("wb_food");
export const addFood = (meal: string, text: string) => invoke<void>("wb_food_add", { meal, text });
export const setFood = (meal: string, text: string, done: boolean) => invoke<void>("wb_food_set", { meal, text, done });
export const removeFood = (meal: string, text: string) => invoke<string>("wb_food_remove", { meal, text }).then(binned(text));
export const clearFood = () => invoke<string>("wb_food_clear").then(binned("The food lists"));
/** One whose file would not open comes with `mtime` 0 and without its text. */
export const recipes = () => ask<Recipe[]>("wb_recipes");
/** Made today: the Journal tells it when it looks back at the day. `back` runs with Undo. */
export const cooked = async (name: string, back: () => void) => {
  const set = (on: boolean) => invoke<void>("day_cooked", { name, on });
  await set(true);
  offerBack("Cooked", name, () => { back(); return set(false); });
};
export const createRecipe = (r: { name: string; tags: string; time: number | null; ingredients: string; method: string }) => invoke<string>("wb_recipe_create", r);
/** Saves the form over the recipe; a new name renames its file. Returns the file name; fails if the file changed after `since`. */
export const saveRecipe = (file: string, r: { name: string; tags: string; time: number | null; ingredients: string; method: string }, since: number) => invoke<string>("wb_recipe_save", { file, ...r, since });
export const starRecipe = (file: string, on: boolean) => invoke<void>("wb_recipe_star", { file, on });
export const removeRecipe = (r: Recipe) => invoke<string>("wb_recipe_remove", { file: r.file }).then(binned(r.name));
export const groceries = () => ask<Grocery[]>("wb_groceries");
/** Gives the ones that were not on the list yet, with the aisle each got. No answer means that the phone keeps them until the laptop is there. */
export const addGroceries = (items: { aisle: string; text: string }[]) => invoke<{ aisle: string; text: string }[] | null>("wb_grocery_add", { items });
/** One thing of a recipe, with Undo. One that stands ticked on the list gets its tick back. */
export const putOnList = async (item: { aisle: string; text: string }, list: Grocery[]) => {
  const was = list.find((g) => g.done && g.text.toLowerCase() === item.text.toLowerCase()), on = await addGroceries([item]);
  if (!on || on.length) offerBack("On your list:", item.text, () => (was ? setGrocery(on?.[0]?.aisle ?? was.aisle, was.text, true) : dropGroceries(on ?? [item])));
};
/** Takes what `addGroceries` put on the list off it again. */
export const dropGroceries = (items: { aisle: string; text: string }[] | null) => (items?.length ? invoke<string>("wb_grocery_remove", { items: lines(items) }) : Promise.resolve(""));
/** Where each thing stands in the shop, as it was said before. */
export const aisles = () => ask<Grocery[]>("wb_aisles");
/** A thing goes to its aisle, and the list remembers it for the next time. */
export const toAisle = (g: Grocery, aisle: string) => addGroceries([{ aisle, text: g.text }]);
export const setGrocery = (aisle: string, text: string, done: boolean) => invoke<void>("wb_grocery_set", { aisle, text, done });
export const clearGroceries = () => invoke<string>("wb_grocery_clear").then(binned("Ticked groceries"));
const things = (n: number) => `${n} ${n === 1 ? "thing" : "things"}`;
const lines = (items: { aisle: string; text: string }[]) => items.map(({ aisle, text }) => ({ aisle, text }));
export const removeGrocery = (g: Grocery) => invoke<string>("wb_grocery_remove", { items: lines([g]) }).then(binned(g.text));
/** Everything ticked goes into the kitchen. */
export const putAway = (n: number) => invoke<{ key: string; new: string[]; again: string[] }>("wb_put_away").then((away) => offerBack("In the kitchen:", things(n), async () => {
  if (away.key) await invoke("bin_restore", { kept: away.key }); // the list first: when that fails, the things stay in the kitchen
  await invoke("wb_put_back", { away });
}));

/** What is always bought. */
/** Other words for one line. It keeps its tick and its place. `aisle` is the meal in the kitchen. */
export const reword = (list: "groceries" | "usual" | "kitchen", g: Grocery, to: string) => invoke<void>("wb_reword", { list, aisle: g.aisle, text: g.text, to });
export const usual = () => ask<Grocery[]>("wb_usual");
export const addUsual = (items: { aisle: string; text: string }[]) => invoke<void>("wb_usual_add", { items: lines(items) });
export const removeUsual = (g: Grocery) => invoke<string>("wb_usual_remove", { items: lines([g]) }).then(binned(g.text));
/** One press on "The usual". */
export const addTheUsual = (items: Grocery[]) => addGroceries(lines(items)).then((on) => offerBack("On the list:", things(items.length), () => dropGroceries(on ?? items)));
