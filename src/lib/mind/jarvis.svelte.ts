// The chat on the Jarvis page (jarvis.rs). It lives here, so leaving the page does not lose it: the answer goes on.
// Everything goes through commands and the "jarvis" event, so the phone's server can carry it with no change here.
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { loadPrefs, prefs } from "$lib/prefs.svelte";
import { loose } from "$lib/shell/loose";
import { offerBack } from "$lib/undo.svelte";
import { catchUp, GONE, take, type Heard } from "./jarvis-logic";

export type Card = { id: string; title: string; before: string; after: string; state: "asks" | "done" | "undone" | "no" | "yes" | /** a tool: make/Built.svelte */ "builds"; page?: string };
export type Used = { name: string; file: string; route: string };
export type Turn = { q: string; a: string; doing: string; files: Used[]; cards: Card[]; problem: string; done: boolean; pic?: boolean };
export type Chat = { id: string; turns: Turn[] };
/** A chat in the list. `asked` is its first question, when that got an answer. */
export type Head = { id: string; title: string; asked: string };

/** `offline` holds the question that was asked with no internet: the page answers it from the files. `ask` asks for the cursor.
    `asking` is the question on its way, `since` and `heard` are when it went out and when the last sign of life came.
    `picture` waits in the box with its words, `showing` is the one on its way. Both are what Claude gets, as a data address.
    `room` goes up when another chat takes the page, so nothing of the old one stays. `heads` are all chats, the newest first. */
export const jarvis = $state({ chat: null as Chat | null, draft: "", offline: "", error: "", sending: false, stopping: false, asking: "", since: 0, heard: 0, ask: 0, room: 0, picture: "", showing: "", heads: null as Head[] | null });
loose.add(() => jarvis.draft, "jarvis", undefined, (v) => (jarvis.draft = String(v)));
/** The pictures of this visit, by chat and turn. They are kept nowhere else. */
export const shots = $state<Record<string, string>>({});

export const busy = () => jarvis.sending || jarvis.chat?.turns.at(-1)?.done === false;

let turn = 0; // a question, a new chat and an opened chat each take the next number: what comes back for an older one is dropped
let going: Promise<unknown> = Promise.resolve(); // questions go out one after the other
let last: Heard<Turn> | null = null; // the newest event: it can be here before the chat it is about

let listening: Promise<unknown> | null = null;
const hear = () => (listening ??= getCurrentWindow().listen<Heard<Turn>>("jarvis", ({ payload }) => {
  last = payload;
  if (jarvis.chat?.id !== payload.id) return;
  jarvis.heard = Date.now();
  const did = () => jarvis.chat?.turns.at(-1)?.cards.filter((c) => c.state === "done").length ?? 0, before = did();
  take(jarvis.chat, payload);
  if (did() > before) dispatchEvent(new Event("focus")); // the page behind the answer shows at once what Jarvis added
}).catch(() => (listening = null)));

function show(c: Chat) {
  if (last) catchUp(c, last);
  jarvis.chat = c;
  watch();
}

/** An event can get lost, on a phone that slept above all. With no word for a while the page asks for the chat itself. */
let timer: ReturnType<typeof setInterval> | undefined;
function watch() {
  if (timer || !busy()) return;
  timer = setInterval(async () => {
    if (!busy()) { clearInterval(timer); timer = undefined; return; }
    const mine = turn, id = jarvis.chat?.id;
    if (!id || jarvis.sending || jarvis.stopping || Date.now() - jarvis.heard < 8000) return;
    const c = await invoke<Chat>("jarvis_open", { id }).catch(() => null);
    if (c && mine === turn && busy()) { if (last) catchUp(c, last); jarvis.chat = c; }
  }, 4000);
}

/** The words of a question that did not go out go back in the box, before what was typed since. */
function giveBack(q: string) {
  jarvis.picture ||= jarvis.showing;
  jarvis.draft = jarvis.draft.trim() ? `${q}\n${jarvis.draft}` : q;
}

/** Where a question was asked (`Near` in jarvis.rs): the open lesson, what the page says of itself, and whether it was spoken. */
export type Near = { lesson: string; page: string; aloud: boolean };

export async function send(text: string, picture = "", near?: Near) {
  const q = text.trim() || (picture && "What is this?");
  if (!q || busy()) return;
  const mine = ++turn, chat = jarvis.chat?.id ?? null;
  jarvis.sending = true;
  jarvis.asking = q;
  jarvis.showing = picture;
  if (jarvis.picture === picture) jarvis.picture = "";
  jarvis.since = jarvis.heard = Date.now();
  jarvis.error = jarvis.offline = "";
  if (jarvis.draft.trim() === q) jarvis.draft = "";
  try {
    await hear();
    const go = going.then(() => invoke<Chat>(picture ? "jarvis_send_picture" : near ? "jarvis_ask" : "jarvis_send", { chat, text: q, model: prefs.model, ...(picture && { picture }), ...(near && { near }) }));
    going = go.then(() => (mine === turn ? null : invoke("jarvis_stop"))).catch(() => {}); // stopped, or left, on its way out
    const c = await go;
    if (picture) shots[`${c.id}.${c.turns.length - 1}`] = picture;
    if (mine === turn) { jarvis.sending = false; show(c); }
  } catch (e) {
    if (mine !== turn) return;
    if (String(e) === "offline") { jarvis.offline = q; jarvis.picture ||= picture; }
    else {
      jarvis.error = String(e);
      giveBack(q);
      if (jarvis.error === GONE) jarvis.chat = null; // deleted on the other screen: the words in the box start a new one
    }
  } finally {
    if (mine === turn) { jarvis.sending = false; jarvis.asking = jarvis.showing = ""; }
  }
}

/** Ends the answer. A question that is still on its way out comes back in the box. */
export async function stop() {
  if (jarvis.sending) {
    turn++;
    giveBack(jarvis.asking);
    jarvis.sending = false;
    jarvis.asking = jarvis.showing = "";
    return;
  }
  const mine = turn, id = jarvis.chat?.id;
  jarvis.stopping = true;
  try {
    // Nothing there to stop: the app started again since, so the chat is read as it was saved.
    const c = (await invoke<Chat | null>("jarvis_stop")) ?? (id ? await invoke<Chat>("jarvis_open", { id }) : null);
    if (c && c.id === id && mine === turn) jarvis.chat = c;
  } catch (e) { if (mine === turn) jarvis.error = String(e); }
  jarvis.stopping = false;
}

export function fresh() {
  if (busy()) stop();
  turn++;
  jarvis.room++;
  jarvis.chat = null;
  jarvis.error = jarvis.offline = "";
}

export async function open(id: string) {
  if (jarvis.sending) stop();
  const mine = ++turn;
  await hear();
  jarvis.error = jarvis.offline = "";
  try {
    const c = await invoke<Chat>("jarvis_open", { id });
    if (mine === turn) { jarvis.since = jarvis.heard = Date.now(); jarvis.room++; show(c); }
  } catch (e) { if (mine === turn) jarvis.error = String(e); }
}

/** Reads the list of chats again. */
export const heads = async () => (jarvis.heads = await invoke<Head[]>("jarvis_chats"));

/** A new name for a chat. With no words its first question is its name again. */
export async function rename(c: Head, name: string) {
  const title = await invoke<string>("jarvis_rename", { id: c.id, name });
  const now = jarvis.heads?.find((x) => x.id === c.id); // the list may have been read again meanwhile
  if (now) now.title = title;
}

/** Deletes a chat, with Undo. An answer that still runs ends first. The files go once the Undo is over (`sweep` in jarvis.rs). */
export async function remove(c: Head) {
  const here = () => jarvis.chat?.id === c.id;
  if (here() && busy()) await stop();
  await invoke("jarvis_delete", { id: c.id });
  const was = here();
  if (was) fresh();
  jarvis.heads = jarvis.heads?.filter((x) => x.id !== c.id) ?? null;
  offerBack("Deleted", c.title, async () => {
    await invoke("jarvis_undelete", { id: c.id });
    await heads();
    if (was && !jarvis.chat && !busy()) await open(c.id);
  }, () => { for (const k in shots) if (k.startsWith(`${c.id}.`)) delete shots[k]; });
}

let pressing = false;
/** Yes, No or Undo on a card, or Undo on many: the last one first, as each was made on top of the one before. */
export async function press(card: string | string[], yes: boolean) {
  const chat = jarvis.chat?.id, cards = [card].flat().reverse();
  if (!chat || pressing) return;
  pressing = true;
  jarvis.error = "";
  try {
    for (const card of cards) {
      const c = await invoke<Chat>("jarvis_card", { chat, card, yes });
      if (yes && card.startsWith("ask")) loadPrefs(); // the first yes to the calendar or the list turns its switch on
      if (jarvis.chat?.id === chat) { jarvis.heard = Date.now(); show(c); }
    }
  } catch (e) { jarvis.error = String(e); }
  pressing = false;
  dispatchEvent(new Event("focus")); // the page beside this one reads what the Yes or the Undo wrote
}

/** Another page starts a sentence in the box. What was typed there before stays above it. */
export function begin(text: string) {
  jarvis.draft = jarvis.draft.trim() ? `${jarvis.draft.trimEnd()}\n${text}` : text;
  jarvis.ask++;
}
