// What protein costs in the shops today (shopping/find.rs). It lives here, so leaving the page loses neither the question nor the answer.
import { invoke } from "@tauri-apps/api/core";
import { Online, type Found } from "$lib/mind/online.svelte";

/** `costs` is for 100 g of protein, the one number that compares a tin with a bag. */
export type Pack = { name: string; price: string; grams: number; protein: number; costs: string; shop: string; but: string; link: string };
export const packs = new Online<Pack>("protein");
export const asked = $state({ what: "Protein powder", at: "" });
export function askPacks() {
  asked.at = new Date().toLocaleDateString("en-GB", { day: "numeric", month: "short" });
  return packs.run((id) => invoke<Found<Pack>>("protein_find", { id, what: asked.what.trim() }));
}
/** Good sources in every supermarket: grams of protein in 100 g as it is bought (USDA FoodData Central). */
export const SOURCES: { text: string; grams: number; aisle: string }[] = [
  { text: "Eggs", grams: 13, aisle: "Dairy + eggs" }, { text: "Chicken breast", grams: 21, aisle: "Meat + fish" }, { text: "Tinned tuna", grams: 24, aisle: "Pantry" }, { text: "Red lentils", grams: 25, aisle: "Pantry" },
  { text: "Greek yogurt", grams: 10, aisle: "Dairy + eggs" }, { text: "Cottage cheese", grams: 11, aisle: "Dairy + eggs" }, { text: "Turkey mince", grams: 20, aisle: "Meat + fish" }, { text: "Tofu", grams: 11, aisle: "Produce" },
  { text: "Peanut butter", grams: 22, aisle: "Pantry" }, { text: "Prawns", grams: 20, aisle: "Frozen" }, { text: "Tinned kidney beans", grams: 8, aisle: "Pantry" }, { text: "Salmon", grams: 20, aisle: "Meat + fish" },
];
