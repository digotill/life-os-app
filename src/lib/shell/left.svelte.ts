// Typed words that are in no file yet outlive a window that ends without a word: a crash, a forced end, no power. While he types they are
// also written down beside the settings (closing.rs), on a phone in its browser. At the next start a line such as the one in Plan stands in its
// field again. The words of a form, which may not be open now, are shown once, to copy (LeftWords.svelte).
// A text that saves itself has its own copy (mind/put.ts). A password is never written down, nor anything of a page behind the PIN.
import { invoke } from "@tauri-apps/api/core";
import { onPhone } from "$lib/phone";
import { titleOf } from "$lib/nav";
import { living } from "./keep.svelte";
import { comeBack, placed, placeless, waiting } from "./loose";
import { allTyped } from "./typed";

export type Word = { page: string; what: string; words: string };
export const left = $state({ words: [] as Word[] });

const PLACE = "typed.left", SOON = 700, THEN = 2000;
const read = async () => (onPhone() ? localStorage.getItem(PLACE) : await invoke<string>("typed_left")) || "";
const write = async (words: string) => { if (!onPhone()) await invoke("typed_keep", { words }); else if (words) localStorage.setItem(PLACE, words); else localStorage.removeItem(PLACE); };

const said = (f: HTMLInputElement | HTMLTextAreaElement) => f.getAttribute("aria-label") || f.labels?.[0]?.innerText.split("\n")[0].trim() || f.placeholder || "";

function forms(): Word[] {
  const seen = new Set<Element>(), out: Word[] = [];
  const take = (root: ParentNode, page: string, secret = false) => {
    for (const f of allTyped(root)) if (!seen.has(f)) { seen.add(f); if (!secret) out.push({ page, what: said(f), words: f.value }); }
  };
  for (const p of living.pages) p.holds((root) => { take(root, p.id.replace(/\/\[.*?\]+/g, "") || "/", p.never); return false; });
  take(document, "", living.pages.some((p) => p.on && p.never)); // a window of the frame
  return out;
}

let last = "", ready = false, quiet = 0, near = false, timer: ReturnType<typeof setTimeout> | undefined, going: Promise<unknown> = Promise.resolve();
const text = (put: Record<string, unknown>, words: Word[]) => (words.length || Object.keys(put).length ? JSON.stringify({ put, words }) : "");
function save(now: string) {
  if (now === last) return going;
  last = now;
  return (going = going.then(() => write(now)).catch(() => { last = "?"; })); // tried again at the next look
}
const after = (ms: number) => { clearTimeout(timer); near = ms === SOON; timer = setTimeout(look, ms); };
function look() {
  near = false;
  const put = placed(), here = JSON.stringify(Object.values(put));
  const words = [...left.words, ...placeless().map((words) => ({ page: "", what: "", words })), ...forms().filter((w) => !here.includes(JSON.stringify(w.words)))]; // a line with a place is a field too
  save(text(put, words));
  // Words can go without a key, as a save ends: it looks on while there are some, and a little after.
  if (last || ++quiet < 5) after(THEN);
}
/** Something was typed, sent or left. */
export function heard() { quiet = 0; if (ready && !near) after(SOON); }

/** Once, in the layout. */
export function watchTyped() {
  addEventListener("submit", heard, true);
  addEventListener("focusout", heard, true);
  (async () => {
    try {
      const was = JSON.parse((last = await read()) || "{}");
      left.words = Array.isArray(was.words) ? was.words : [];
      comeBack(was.put ?? {});
    } catch {}
    ready = true;
    heard();
  })();
  return () => { clearTimeout(timer); removeEventListener("submit", heard, true); removeEventListener("focusout", heard, true); };
}
/** The window closes and he knows what is not saved. What an earlier one left and he has not seen stays. */
export function letGo() {
  clearTimeout(timer);
  near = false;
  return ready ? save(text(waiting(), left.words)) : undefined;
}
/** He has seen them. */
export function seen() { left.words = []; heard(); }
export const nameOf = (page: string) => (page ? titleOf(page).replace(" · Life OS", "") : "");
