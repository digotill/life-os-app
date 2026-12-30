// What Photos, Screenshots, Clips and Albums do with files of all three kinds in one go: to the bin, hide, unhide. Each has one Undo.
import { invoke } from "@tauri-apps/api/core";
import { offerBack } from "$lib/undo.svelte";
import { countSays, filesOf, kindOfFile, type Kind } from "./album-logic";
import { lists } from "./captures.svelte";
import { fileSays } from "./names";
import { heldPhotos, privateAlbumHide, privateAlbumShow, privateHide, privateRestore, privateUndo, recycle, type Clip, type Done } from "./library";
import { dropEarly } from "./lists";
import { split } from "$lib/shell/split.svelte";

/** More than this at once go to the bin only after a question. Fewer go at once: Undo stands there. */
export const ASKS = 20;

/** Moves the files to the bin. */
export function binThings(items: Clip[]) {
  const by: Partial<Record<Kind, string[]>> = {};
  const files = filesOf(items);
  for (const c of files) (by[kindOfFile(c.path)] ??= []).push(c.path);
  return recycle(by, files.length > items.length ? (items.length === 1 ? fileSays(items[0].path) : countSays(items)) : undefined);
}

/** What was hidden since the app began, by its old path. A page that waited behind another one takes these off before it shows (`leaves`):
    it reads its files again only a moment later. */
export const hides = new Set<string>();
/** The lists the app keeps between visits, and the folders of Clips from the last one: a hidden thing stays in none of them. */
function forget() {
  delete heldPhotos.list; delete lists.clips; delete lists.shots;
  dropEarly("clips");
  localStorage.removeItem("lifeos.clips.boxes.clips");
  if (split.on) window.dispatchEvent(new Event("focus")); // the page beside it may show one of them: it reads its files again
}
/** The Undo bar says how many, never a name: it stays a while after the page was locked. What could not move is an error in words. */
async function move(job: Promise<Done>, verb: string, items: Clip[]) {
  const paths = filesOf(items).map((c) => c.path);
  if (verb === "Hidden") for (const p of paths) hides.add(p); else hides.clear(); // what comes back can have another name, and the files are read again
  try {
    const d = await job;
    if (d.undo) offerBack(verb, d.n && d.n === filesOf(items).length ? countSays(items) : d.n ? `${d.n} of them` : "the album", () => { hides.clear(); return privateUndo(d.undo).finally(forget); });
    if (d.left) throw d.left;
  } finally { forget(); }
}
export const hideThings = (items: Clip[]) => move(privateHide(filesOf(items).map((c) => c.path)), "Hidden", items);
export const unhideThings = (items: Clip[]) => move(privateRestore(filesOf(items).map((c) => c.path)), "Unhidden", items);
/** Makes an album private with all in it, or, with `rest`, hides what stayed outside of one that is private already. */
export const hideAlbum = (name: string, items: Clip[], rest = false) => move(privateAlbumHide(name, rest), "Hidden", items);
export const showAlbum = (name: string, items: Clip[]) => move(privateAlbumShow(name), "Unhidden", items);

/** Undo for a new album, or for what was added to one. */
export const undoAdd = (name: string, isNew: boolean, rels: string[]) => (isNew ? invoke("album_delete", { name }) : invoke("album_take", { name, rels }));
