// The way to Documents (documents/mod.rs). Only the page uses it (tests/documents.test.mjs), and all but `dueDays` need the PIN.
import { invoke } from "@tauri-apps/api/core";
import type { Doc } from "./logic";

/** A deleted paper that can still come back, for `left` days. */
export type Gone = { id: string; name: string; left: number };
/** `shut` cards cannot be read: encrypted by an older Life OS, or damaged. `lost` ones miss a piece. */
export type Papers = { list: Doc[]; shut: number; lost: number; gone: Gone[] };

export const listDocs = () => invoke<Papers>("documents_list");
/** Opens the file picker. Gives the ids of the new ones. */
export const addDocs = () => invoke<string[]>("documents_add");
/** null: it did not change here. */
export const setDoc = (id: string, name: string | null, kind: string | null, ends: string | null) => invoke<void>("documents_set", { id, name, kind, ends });
export const keepSmall = (id: string, small: string) => invoke<void>("documents_small", { id, small });
export const pagesOf = (id: string) => invoke<number>("documents_pages", { id });
export const copyOut = (id: string) => invoke<void>("documents_copy_out", { id });
export const deleteDoc = (id: string) => invoke<void>("documents_delete", { id });
export const undeleteDoc = (id: string) => invoke<void>("documents_undelete", { id });
/** While the papers are on the screen, a screenshot shows a black window. */
export const blackOut = (on: boolean) => invoke<void>("documents_screen", { on }).catch(() => {});

/** The photo, or page `page` of a PDF, as an address in the memory of this window. Give it back with `URL.revokeObjectURL`. */
export async function pictureOf(d: Pick<Doc, "id" | "what">, page = 0, width = 1600): Promise<string> {
  const bytes = await invoke<ArrayBuffer>("documents_picture", { id: d.id, page, width });
  return URL.createObjectURL(new Blob([bytes], { type: `image/${d.what === "pdf" ? "png" : d.what === "jpg" ? "jpeg" : d.what}` }));
}

/** A small JPEG of the first page, for the card. */
export async function smallOf(d: Pick<Doc, "id" | "what">): Promise<string> {
  const src = await pictureOf(d, 0, 900);
  try {
    const img = new Image();
    img.src = src;
    await img.decode();
    const by = Math.min(1, 520 / img.naturalWidth), c = document.createElement("canvas");
    c.width = Math.round(img.naturalWidth * by);
    c.height = Math.round(Math.min(img.naturalHeight * by, c.width * 1.5)); // a long scan: its top is enough
    const g = c.getContext("2d")!;
    g.fillStyle = "#fff";
    g.fillRect(0, 0, c.width, c.height);
    g.drawImage(img, 0, 0, c.width, img.naturalHeight * by);
    return c.toDataURL("image/jpeg", 0.8);
  } finally { URL.revokeObjectURL(src); }
}
