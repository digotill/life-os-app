// A name for a face, from the photo it is on or from Photos > Review. People reads the same lines, so the person stands there too.
import { invoke } from "@tauri-apps/api/core";
import { people as readPeople } from "$lib/life/life";
import { offerBack } from "$lib/undo.svelte";
import { facesBack, nameFace } from "./api";

/** `again` runs after Undo. Throws what went wrong. */
export async function nameIt(id: number, name: string, again: () => unknown) {
  const had = new Set((await readPeople()).map((p) => p.line + p.raw)), [, rev] = await nameFace(id, name);
  const l = await readPeople(), made = l.length > had.size ? l.find((p) => !had.has(p.line + p.raw) && p.name.toLowerCase() === name.toLowerCase()) : undefined;
  // Undo takes a line that this name brought along too, unless something was written on it since.
  offerBack("Named", name, async () => {
    try {
      await facesBack(rev);
      const now = made && (await readPeople()).find((p) => p.raw === made.raw);
      if (now && !now.note && !now.gifts.length) await invoke("life_person_remove", { line: now.line, raw: now.raw });
    } finally { await again(); }
  });
}
