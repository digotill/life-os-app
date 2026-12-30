// What comes back in Self-care: a Markdown file read and written by home.rs. `line` and `raw` let a write find a line again.
import { invoke } from "@tauri-apps/api/core";
import { ask } from "$lib/ahead";
import { binned, offerBack } from "$lib/undo.svelte";

export type Job = { line: number; raw: string; room: string; name: string; every: number; unit: "days" | "weeks" | "months"; days: number; last: string | null };

export const cleaning = () => ask<Job[]>("home_cleaning");
export const addJob = (room: string, name: string, n: number, unit: string) => invoke<void>("home_job_add", { room, name, n, unit });
/** Name, time, section and the day it was last done go in one write. Undo looks for the line again, as it may stand in another section now. */
export const editJob = (j: Job, room: string, name: string, n: number, unit: string, last: string | null) => {
  const was = { ...j };
  return invoke<string | null>("home_job_set", { line: j.line, raw: j.raw, room, name, n, unit, last: last === j.last ? null : last ?? "" }).then((raw) => {
    if (raw && raw !== was.raw) offerBack("Changed:", name, async () => {
      const same = (await invoke<Job[]>("home_cleaning")).filter((x) => x.raw === raw), now = same.find((x) => x.room.toLowerCase() === room.toLowerCase()) ?? same[0];
      if (!now) throw "The file changed. Nothing was taken back.";
      await invoke("home_job_set", { line: now.line, raw, room: was.room, name: was.name, n: was.every, unit: was.unit, last: was.last ?? "" });
    });
  });
};
/** The section of a thing is its heading in the file. */
export const renameRoom = (old: string, name: string) => invoke<void>("home_room_rename", { old, new: name }).then(() => offerBack("Section:", name, () => invoke("home_room_rename", { old: name, new: old })));
/** Takes a tick of today back: `was` is the line before it. */
export const undoneJob = (j: Job, was: string) => invoke<void>("home_job_undone", { line: j.line, raw: j.raw, was });
/** Undo puts the very line back, unless `quiet`: then another Undo takes it back too. No answer means that the phone keeps the tick until the laptop is there. */
export const doneJob = ({ line, raw: was, name }: Job, today: string, quiet = false) => invoke<string | null>("home_job_done", { line, raw: was, today })
  .then((raw) => { if (raw && raw !== was && !quiet) offerBack("Done:", name, () => invoke("home_job_undone", { line, raw, was })); });
export const removeJob = (j: Job) => invoke<string>("home_job_remove", { line: j.line, raw: j.raw }).then(binned(j.name));

export const openLink = (url: string) => invoke<void>("open_link", { url });
