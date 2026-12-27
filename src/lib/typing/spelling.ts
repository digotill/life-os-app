// What the red lines should accept, and what the right-click menu offers. WebView2 checks English only, so names and Portuguese
// words are added to the page's own word list. Nothing here touches the Windows dictionary, and nothing leaves the PC.
import { invoke } from "@tauri-apps/api/core";
import { people } from "$lib/life/life";
import { scan } from "$lib/media/library";
import { onPhone } from "$lib/phone";
import { offer } from "./autocorrect";

const SLANG = "youtube netflix spotify whatsapp instagram tiktok github reddit onedrive dropbox iphone anime manga manhwa isekai shonen " +
  "yk tho idk tbh ngl rn btw lol lmao omg brb pls thx wyd wdym imo imho gonna wanna gotta kinda sorta gf bf uni";

type Dictionary = { addWords(words: string[]): void; removeWords?(words: string[]): void };
const dictionary = () => (document as Document & { spellCheckCustomDictionary?: Dictionary }).spellCheckCustomDictionary;
const added = new Set<string>();
/** As written, in lower case and with a capital. */
const forms = (w: string) => [w, w.toLowerCase(), w[0].toUpperCase() + w.slice(1).toLowerCase()];

/** Every word of these names and phrases. */
export function accept(phrases: string[]) {
  const fresh: string[] = [];
  for (const p of phrases) {
    for (const w of p.match(/\p{L}+(['’]\p{L}+)*/gu) ?? []) {
      if (w.length < 2 || w.length > 60) continue;
      for (const f of forms(w)) if (!added.has(f)) added.add(f), fresh.push(f);
    }
  }
  if (fresh.length) dictionary()?.addWords(fresh);
}

type Words = { typing?: { typed: string; written: string }[]; fixes?: { written: string }[]; prioritise?: string[]; spelling?: string[] };
/** "Your words" (Settings > Typing and dictation, dictation/own.rs): the pairs of autocorrect, and the words that are right. */
export const his = { pairs: new Map<string, string>(), words: new Set<string>() };
let read = 0;

function follow(w: Words) {
  const words = w.spelling ?? [], gone = [...his.words].filter((x) => !words.includes(x)).flatMap(forms);
  if (gone.length) { for (const f of gone) added.delete(f); dictionary()?.removeWords?.(gone); } // taken out in Settings
  his.pairs = new Map((w.typing ?? []).map((p) => [p.typed.toLowerCase(), p.written]));
  his.words = new Set(words);
  accept([...(w.typing ?? []).map((p) => p.written), ...(w.fixes ?? []).map((f) => f.written), ...(w.prioritise ?? []), ...words]);
}
/** `now`: also when it was read a moment ago. */
export async function readHis(now = false) {
  if (!now && Date.now() - read < 3000) return;
  read = Date.now();
  await invoke<Words>("dict_words").then(follow, () => {}); // autocorrect still has its built-in words
}
/** "Add to your words" in the menu. */
export const addMine = (word: string) => invoke<Words>("dict_spell_add", { word }).then(follow);
/** One of his own words: never corrected, unless he made a pair for it. */
export const isHis = (word: string) => !his.pairs.has(word.toLowerCase()) && forms(word).some((f) => his.words.has(f));

/** What the menu offers for a word: what autocorrect knows, then what Windows says (spell.rs), which a
 *  paired phone cannot ask. `wrong`: it has a red line. */
export async function suggest(word: string): Promise<{ fixes: string[]; wrong: boolean }> {
  const own = offer(word, his.pairs);
  const late = new Promise<null>((r) => setTimeout(r, 400, null)); // the menu never waits longer
  const more = added.has(word) || onPhone() ? null : await Promise.race([invoke<string[] | null>("spell_suggest", { word }).catch(() => null), late]);
  return { fixes: [...new Set([...(own ? [own] : []), ...(more ?? [])])].filter((f) => f !== word).slice(0, 4), wrong: !!more };
}

let named = false;
/** The names of people.md, the library, the lists and the games, once, at the first field typed in. A source that fails is skipped. */
export function knowNames() {
  if (named) return;
  named = true;
  accept([SLANG]);
  const take = <T>(from: Promise<T>, names: (x: T) => string[]) => from.then((x) => accept(names(x)), () => {});
  take(people(), (l) => l.map((p) => p.name));
  take(scan(), (l) => [...l.movies, ...l.youtube].map((e) => e.name).concat([...l.series, ...l.anime, ...l.manga, ...l.comics].map((g) => g.name)));
  take(invoke<{ name: string }[]>("games_installed"), (l) => l.map((g) => g.name));
  for (const file of ["watch", "games", "reading"]) take(invoke<{ title: string }[]>("media_list", { file }), (l) => l.map((e) => e.title));
  for (const kind of ["watched", "read", "played"]) take(invoke<{ title: string }[]>("history_list", { kind }), (l) => l.map((e) => e.title));
}

const asked = new Set<string>();
const queue: string[] = [];
let timer: ReturnType<typeof setTimeout>;
/** Accepts the words of `text` that Windows knows as Portuguese. Each word is asked about once. */
export function acceptPortuguese(text: string) {
  for (const w of text.match(/\p{L}+(-\p{L}+)*/gu) ?? []) {
    if (w.length > 1 && w.length <= 60 && !asked.has(w)) asked.add(w), queue.push(w);
  }
  clearTimeout(timer);
  timer = setTimeout(() => {
    while (queue.length) invoke<string[]>("spell_other", { words: queue.splice(0, 500) }).then(accept, () => {});
  }, 300);
}
