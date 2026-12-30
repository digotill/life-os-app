// The drawings a section can have, by a plain word (the same words stand in the tool make_section of jarvis_do.rs). They are drawings the
// icons of the menu left over, so nothing new is drawn. No Tauri or $lib imports, so node can test it.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { DRAWN, type Drawing } from "../icons/drawings.ts";
// @ts-expect-error the same
import { OTHERS } from "../icons/others.ts";

const from = (id: string, n?: number): Drawing => (n === undefined ? DRAWN[id] : OTHERS[id][n]);
export const ICONS: Record<string, Drawing> = {
  box: from("/notes/papers", 1), folder: from("/plan#projects"), puzzle: from("/pc/apps", 1), tools: from("/settings", 1), mouse: from("pc", 1), keyboard: from("/settings#dict"),
  code: from("/learning#coding"), work: from("/learning#work"), plant: from("/overview/habits", 1), home: from("/", 0), heart: from("wellbeing"), star: from("/overview/today", 1), book: from("/media/read", 0),
  pen: from("/learning", 1), camera: from("/photos", 1), music: from("/updates#music"), map: from("/travel", 1), tag: from("/shopping", 1), money: from("/money", 0), food: from("/wellbeing/meals", 1),
  coffee: from("/journal/reset", 0), gift: from("/games/discover", 1), idea: from("/learning", 0), animal: from("/settings#animal"), football: from("/updates#football"), science: from("/updates#science"), ticket: from("/media/watch", 1),
};

const WORDS: [RegExp, string][] = [
  [/install|setup|program|download|driver|app/, "puzzle"], [/mouse/, "mouse"], [/keyboard/, "keyboard"], [/code|script|website|repo/, "code"], [/work|job|client|office/, "work"],
  [/plant|garden|flower/, "plant"], [/cat|dog|pet|animal/, "animal"], [/book|read/, "book"], [/recipe|food|cook|eat/, "food"], [/coffee|tea/, "coffee"], [/photo|picture|camera/, "camera"], [/music|song|guitar|piano/, "music"],
  [/money|bill|save|price/, "money"], [/gift|present|birthday/, "gift"], [/idea/, "idea"], [/tool|repair|car|bike/, "tools"], [/home|house|flat|room/, "home"], [/map|place|city/, "map"], [/health|love/, "heart"], [/football|sport/, "football"],
  [/shop|cloth|buy/, "tag"], [/film|cinema|ticket|event/, "ticket"], [/write|draw|art/, "pen"], [/file|document|paper/, "folder"],
];
/** The drawing of a section: the one that was chosen, else what its name says, else a box. */
export const iconOf = (icon: string, name: string): string => (Object.hasOwn(ICONS, icon) ? icon : (WORDS.find(([w]) => new RegExp(`\\b(?:${w.source})`, "i").test(name))?.[1] ?? "box"));
