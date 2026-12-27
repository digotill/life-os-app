// Cleaning and Closet: Markdown files read and written by home.rs. `line` and `raw` let a write find a line again.
import { invoke } from "@tauri-apps/api/core";
import { ask } from "$lib/ahead";
import { binned, offerBack } from "$lib/undo.svelte";

export type Job = { line: number; raw: string; room: string; name: string; every: number; unit: "days" | "weeks"; days: number; last: string | null };
export type Piece = { line: number; raw: string; name: string; category: string; price: string; link: string; photo: string };
export type Closet = { items: Piece[] };

export const cleaning = () => ask<Job[]>("home_cleaning");
export const addJob = (room: string, name: string, n: number, unit: string) => invoke<void>("home_job_add", { room, name, n, unit });
export const editJob = (j: Job, room: string, name: string, n: number, unit: string) => invoke<void>("home_job_set", { line: j.line, raw: j.raw, room, name, n, unit });
/** Undo puts the very line back. No answer means that the phone keeps the tick until the laptop is there. */
export const doneJob = ({ line, raw: was, name }: Job, today: string) => invoke<string | null>("home_job_done", { line, raw: was, today })
  .then((raw) => { if (raw && raw !== was) offerBack("Done:", name, () => invoke("home_job_undone", { line, raw, was })); });
export const removeJob = (j: Job) => invoke<string>("home_job_remove", { line: j.line, raw: j.raw }).then(binned(j.name));

export const closet = () => ask<Closet>("home_closet");
export const addPiece = (name: string, category: string, price: string, link: string, photo: string) => invoke<void>("home_closet_add", { name, category, price, link, photo });
/** New details in place. Undo writes the old ones back, with the old photo. */
export const setPiece = (p: Piece, to: Omit<Piece, "line" | "raw">) => {
  const write = (raw: string, d: typeof to) => invoke<string | null>("home_closet_set", { line: p.line, raw, name: d.name, category: d.category, price: d.price, link: d.link, photo: d.photo });
  return write(p.raw, to).then((now) => { if (now && now !== p.raw) offerBack("Changed:", to.name, () => write(now, p)); });
};
export const removePiece = (p: Piece) => invoke<string>("home_closet_remove", { line: p.line, raw: p.raw }).then(binned(p.name));
/** Saves a photo's bytes (base64) in closet\ and returns the stored file name. */
export const addClosetPhoto = (name: string, data: string) => invoke<string>("home_closet_photo_add", { name, data });
export const closetPhotoUrl = (file: string) => invoke<string>("home_closet_photo", { file });
export const openLink = (url: string) => invoke<void>("open_link", { url });
