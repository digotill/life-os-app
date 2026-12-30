// "Ask Jarvis" on a page (mind/AskJarvis.svelte): what the page tells of itself, and the chat that belongs to it. A lesson keeps its own chat
// until the app closes, so going back to it goes on with its questions.
import { fresh, jarvis, open as openChat, busy, send, type Near } from "./jarvis.svelte";
import { end, start, talk } from "./talk.svelte";

/** `lesson`: its key, "" when there is none. `page`: what stands there now, asked only when a question goes out. `asks`: to press. */
export type About = { name: string; lesson: string; page: () => string; asks: string[]; note: string };

/** `abouts` by the address of the page. `on`: the panel is open, `at`: the page it was opened on, `had`: that one told
    something of itself. */
export const helper = $state({ abouts: {} as Record<string, About | undefined>, on: false, at: "", had: false });
const chats = $state<Record<string, string>>({}); // by the name of the subject, "" is a talk about nothing in particular

export const about = () => helper.abouts[helper.at];
/** On the page of Jarvis himself the chat of that page goes on, and the panel shows no words twice. */
export const home = () => helper.at === "/jarvis";
const subject = () => { const a = about(); return a ? a.lesson || a.name : ""; };
/** The chat that shows is the one of this subject. */
export const mine = () => home() || (!!jarvis.chat && jarvis.chat.id === chats[subject()]);

export async function show(path: string) {
  if (helper.on && helper.at === path) return;
  Object.assign(helper, { on: true, at: path, had: !!helper.abouts[path] });
  const id = chats[subject()];
  if (!home() && id && jarvis.chat?.id !== id && !busy()) await openChat(id);
}
export function hide() { helper.on = false; void end(); talk.problem = ""; }

/** Asks from this page. `aloud`: it was spoken. */
export async function ask(words: string, aloud = false) {
  const a = about(), key = subject();
  const id = chats[key];
  if (!mine()) await (id ? openChat(id) : fresh());
  await send(words, "", { lesson: a?.lesson ?? "", page: a?.page() ?? "", aloud } satisfies Near);
  if (!home() && jarvis.chat && !jarvis.error && !jarvis.offline) chats[key] = jarvis.chat.id;
}
export const speak = () => start((words) => ask(words, true));

/** The words that are marked on the page, for "explain this". */
export const marked = () => { const s = getSelection(); return s && !s.isCollapsed && !document.activeElement?.closest("input, textarea") ? s.toString().replace(/\s+/g, " ").trim().slice(0, 600) : ""; };
