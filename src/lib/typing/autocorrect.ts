// Autocorrect at the end of a word, for notes, journal, to-dos and other free text. No Svelte or Tauri here: tests import it.

/** Left out on purpose, because each is also right as typed: its, well, were, wed, hell, shell, shed, google, discord, steam,
 *  march, may, august. id, ill and lets are in CLEAR. None is a Portuguese word: he writes both. */
const PAIRS = new Map<string, string>([
  ...Object.entries({
    i: "I", im: "I'm", "i'm": "I'm", ive: "I've", "i've": "I've", "i'll": "I'll", "i'd": "I'd",
    dont: "don't", cant: "can't", wont: "won't", doesnt: "doesn't", didnt: "didn't", isnt: "isn't", arent: "aren't",
    wasnt: "wasn't", werent: "weren't", hasnt: "hasn't", havent: "haven't", hadnt: "hadn't", couldnt: "couldn't",
    wouldnt: "wouldn't", shouldnt: "shouldn't", mustnt: "mustn't", aint: "ain't", youre: "you're", theyre: "they're",
    youve: "you've", theyve: "they've", weve: "we've", youll: "you'll", theyll: "they'll", itll: "it'll",
    thats: "that's", whats: "what's", wheres: "where's", theres: "there's", heres: "here's", hows: "how's",
    hes: "he's", shes: "she's", shouldve: "should've", couldve: "could've", wouldve: "would've", mustve: "must've",
    teh: "the", recieve: "receive", definately: "definitely", seperate: "separate", wich: "which", becuase: "because",
    tommorow: "tomorrow", tommorrow: "tomorrow", untill: "until", alot: "a lot", thier: "their", freind: "friend",
    wierd: "weird", swtich: "switch", dissapear: "disappear", favorate: "favorite", poruguese: "Portuguese",
  }),
  ...["YouTube", "Netflix", "Spotify", "WhatsApp", "iPhone", "Instagram", "TikTok", "GitHub", "Reddit", "OneDrive",
    "Dropbox", "English", "Portuguese", "Japanese", "Christmas", "Claude", "Monday", "Tuesday", "Wednesday", "Thursday",
    "Friday", "Saturday", "Sunday", "January", "February", "April", "June", "July", "September", "October", "November",
    "December", "Brazil", "Japan", "London"].map((w): [string, string] => [w.toLowerCase(), w]),
]);

const cap = (s: string) => s[0].toUpperCase() + s.slice(1);

/** What one typed word should be, or null to leave it. `own` holds his pairs (typed in lower case -> written). */
export function fixWord(word: string, own: ReadonlyMap<string, string> = new Map()): string | null {
  const low = word.toLowerCase().replaceAll("’", "'");
  const to = own.get(low) ?? PAIRS.get(low);
  if (!to) return null;
  // Only all lower case or a leading capital: anything else was typed on purpose.
  if (word !== low && word.replaceAll("’", "'") !== cap(low)) return null;
  const out = word === low ? to : cap(to);
  return out === word ? null : out;
}

const set = (words: string) => new Set(words.split(" "));
const DO = set("go do be see get make take try have start stop finish check call ask tell send give put add read write play watch look find keep leave " +
  "move meet talk eat cook clean buy pay bring book plan pick use help wait stay come run work think say change fix build test show open close " +
  "just not also never always probably");
type Clear = { to: string; next: Set<string>; after: Set<string>; comma?: boolean };
/** Right as typed too, so the words beside one decide: `next` is the word that follows it, `after` one that may stand before it.
 *  It may also begin a line or a sentence, and with `comma` a part of one. "id like", "ill go", "lets see", never "my id", "feel ill", "he lets go". */
const CLEAR = new Map<string, Clear>(Object.entries({
  id: { to: "I'd", next: set("like love hate prefer rather say go be want need get have take suggest recommend never also just probably really still"),
    after: set("but so because cause then well ok okay yes yeah maybe think thought"), comma: true },
  ill: { to: "I'll", next: DO, after: set("and but so or if because cause then well ok okay yes yeah maybe think thought what that when until"), comma: true },
  lets: { to: "let's", next: DO, after: set("so ok okay yes yeah hey please well now guys") },
}));

/** What the menu offers for one word: the same as fixWord, and id, ill and lets whatever stands beside them. */
export const offer = (word: string, own?: ReadonlyMap<string, string>): string | null => {
  const to = CLEAR.get(word.toLowerCase())?.to;
  return fixWord(word, own) ?? (to ? (/^\p{Lu}/u.test(word) ? cap(to) : to) : null);
};

/** `before` ends inside `code` on its line, or inside a ``` block. One stray ` lines ago changes nothing. */
const inCode = (before: string) =>
  !!((before.match(/^[ \t]*```/gm)?.length ?? 0) % 2) || !!((before.slice(before.lastIndexOf("\n") + 1).split("`").length - 1) % 2);

type Hit = { from: number; word: string; fix: string };

/** The id, ill or lets right before the word that starts at `from`, when both sides make its sense clear. */
function clearAt(near: string, from: number, next: string): Hit | null {
  const m = near.match(/(^|[\s("“])(id|ill|lets) +$/i);
  if (!m) return null;
  const word = m[2], low = word.toLowerCase(), c = CLEAR.get(low)!;
  if (!c.next.has(next.toLowerCase()) || (word !== low && word !== cap(low))) return null;
  const lead = near.slice(0, m.index! + m[1].length);
  const starts = /((^|\n)\s*([-*•]\s)?|[.!?:]["”)]*\s|["“(])\s*$/.test(lead) || (c.comma && /,\s+$/.test(lead));
  if (!starts && !c.after.has(lead.match(/(\p{L}+),?\s+$/u)?.[1].toLowerCase() ?? "")) return null;
  return { from: from - (near.length - m.index! - m[1].length), word, fix: offer(word)! };
}

/** The word that ends at `end` and its fix, else that of an id, ill or lets that this word makes clear. Null in code, links and addresses. */
export function fixAt(text: string, end: number, own?: ReadonlyMap<string, string>): Hit | null {
  const near = text.slice(Math.max(0, end - 200), end);
  const token = near.match(/(?<!\S)\S+$/)?.[0];
  if (!token) return null;
  const head = token.match(/^[("'“‘*_~]*/)![0];
  const word = token.slice(head.length).replace(/[.,!?;:…)"'”’*_~]+$/, "");
  if (!/^\p{L}+(['’]\p{L}+)*$/u.test(word)) return null; // a dot, slash, @ or digit inside: a link, a path or a name
  if (/^i[.)]/.test(token + (text[end] ?? "")) && /(^|\n)\s*$/.test(near.slice(0, -token.length))) return null; // "i." and "i)" count lines
  const from = end - token.length + head.length, fix = fixWord(word, own);
  const hit = fix ? { from, word, fix } : head ? null : clearAt(near.slice(0, near.length - token.length), from, word);
  return hit && !inCode(text.slice(0, end)) ? hit : null;
}

/** The same for the sign typed right before `at`. After a full stop or a colon a link can go on (youtube.com, i.e.), so there only
 *  the short forms change; the rest waits for the space. */
export function fixTyped(text: string, at: number, own?: ReadonlyMap<string, string>): Hit | null {
  const sign = text[at - 1] ?? "";
  if (!/[\s.,!?;:…)"”]/.test(sign)) return null;
  const hit = fixAt(text, at - 1, own);
  return hit && /[.:]/.test(sign) && !hit.fix.includes("'") ? null : hit;
}

/** The whole word at the caret, or the one that is picked. Null in a link, a path, a number and a wider choice. */
export function wordAt(text: string, from: number, to = from): { from: number; word: string } | null {
  while (from < to && /\s/.test(text[from])) from++;
  while (from < to && /\s/.test(text[to - 1])) to--;
  const near = Math.max(0, from - 200), a = near + text.slice(near, from).search(/(?<!\S)\S*$/), token = text.slice(a, to) + text.slice(to, to + 200).match(/^\S*/)![0];
  if (/[\s\d@\\/_]|\p{L}[.:]\p{L}/u.test(token)) return null;
  for (const m of token.matchAll(/\p{L}+(['’]\p{L}+)*/gu)) {
    if (a + m.index <= from && to <= a + m.index + m[0].length) return m[0].length <= 60 ? { from: a + m.index, word: m[0] } : null;
  }
  return null;
}
