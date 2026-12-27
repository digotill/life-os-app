// "Make it a list" and "Make it a note". One line is one line, and the old file is put away as it was (life.rs, swap_in).
import { invoke } from "@tauri-apps/api/core";
import { goto } from "$app/navigation";
import { offerBack } from "$lib/undo.svelte";

/** `file` is the note or the list that changes. Opens the new one on its own tab, and Undo goes back. */
export async function swapKind(file: string, name: string) {
  const [made, kept] = await invoke<[string, string]>("life_swap", { file });
  const isList = made.startsWith("lists/"), stem = made.replace(/^notes\/|\.md$/g, "");
  offerBack(isList ? "Made a list of" : "Made a note of", name, async () => {
    await (isList ? invoke("life_list_archive", { file: made }) : invoke("notes_archive", { file: stem }));
    await invoke("life_put_back", { kept, file });
    await goto(isList ? "/notes" : "/notes/lists");
  });
  await goto(isList ? `/notes/lists?list=${encodeURIComponent(made)}` : `/notes?note=${encodeURIComponent(stem)}`);
}
