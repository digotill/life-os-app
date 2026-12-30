// The shopping albums: shopping.md, read and written by shopping.rs. `line` and `raw` let a write find a line again.
import { invoke } from "@tauri-apps/api/core";
import type { Shopping } from "./shop-logic";
import type { Found } from "$lib/mind/online.svelte";
import { Told } from "./told";

export type Typed = { name?: string; price?: string; link?: string; photo?: string; why?: string; kind?: string };
/** `again`: it was on the list already, and this is where. */
export type Put = { line: number; raw: string; name: string; album: string; again: boolean };
/** What a taken away album needs to come back. */
export type Away = { key: string; groceries: string; to: string; moved: string[]; name: string };
type At = { line: number; raw: string };

export const shopping = () => invoke<Shopping>("shopping");
export const addThing = (album: string, thing: Typed) => invoke<Put>("shopping_add", { album, thing });
export const setThing = ({ line, raw }: At, thing: Typed) => invoke<string>("shopping_set", { line, raw, thing });
/** `above` is the thing it comes to stand before; without one it goes to the end of what is wanted. */
export const moveThing = ({ line, raw }: At, to: string, above?: At) => invoke<void>("shopping_move", { line, raw, to, above: above ? [above.line, above.raw] : null });
/** `groceries`: what it became there. It leaves that list again when the thing comes back out of the bin. */
export const removeThing = ({ line, raw }: At, groceries: { aisle: string; text: string }[] | null = null) => invoke<string>("shopping_remove", { line, raw, groceries });
/** Reads the page of its link and fills in what is still empty. */
export const readLink = ({ line, raw }: At) => invoke<string>("shopping_read_link", { line, raw });
export const gotIt = ({ line, raw }: At) => invoke<string>("shopping_got", { line, raw });
export const letGo = ({ line, raw }: At) => invoke<string>("shopping_let_go", { line, raw });
/** One that was bought or let go is wanted again. */
export const wantAgain = ({ line, raw }: At) => invoke<string>("shopping_again", { line, raw });
/** Undo of a change of one line: `now` reads `was` again. */
export const backTo = (line: number, now: string, was: string) => invoke<void>("shopping_back", { line, now, was });
export const addAlbum = (name: string) => invoke<string>("shopping_album_add", { name });
export const renameAlbum = (name: string, to: string) => invoke<string>("shopping_album_rename", { name, to });
export const moveAlbum = (name: string, above: string | null) => invoke<void>("shopping_album_move", { name, above });
/** `to` "": its things go into the bin with it. */
export const removeAlbum = (name: string, to: string) => invoke<Away>("shopping_album_remove", { name, to });
export const albumBack = (away: Away) => invoke<void>("shopping_album_back", { away });
export const keepShoppingPhoto = (name: string, data: string) => invoke<string>("shopping_photo_add", { name, data });
export const shoppingPhotoUrl = (file: string) => invoke<string>("shopping_photo", { file });

/** "Will I regret it?": the facts of the laptop, and the word of Claude when there is one. Without one `say` is "" and `note` says why. */
export type Regret = { say: "" | "Buy" | "Wait" | "Leave it"; pro: string[]; con: string[]; yes_if: string; facts: string[]; note: string };
export type Pick = { line: number; raw: string; name: string; album: string; why: string };
/** "What next?": in the order of Claude, else in that of the laptop and `note` says why. */
export type Next = { picks: Pick[]; claude: boolean; note: string };
export const regrets = new Told<Regret>(), nexts = new Told<Next>();
export const facts = ({ line, raw }: At) => invoke<string[]>("shopping_facts", { line, raw });
export const regret = ({ line, raw }: At) => invoke<Regret>("shopping_regret", { line, raw });
export const regretWith = ({ line, raw }: At, picture: string) => invoke<Regret>("shopping_regret_picture", { line, raw, picture });
/** One option that Claude found, the best first. */
export type Option = { name: string; price: string; shop: string; state: string; why: string; but: string; link: string };
export const findFor = (id: string, album: string, wish: string) => invoke<Found<Option>>("shopping_find", { id, album, wish });
export const whatNext = () => invoke<Next>("shopping_next");
