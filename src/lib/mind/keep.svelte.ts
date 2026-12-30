// The text boxes of a page over one file. They save themselves, follow a file that changes elsewhere, and lose no letter:
// not when the page changes in the middle of a word, not when two windows write, not when the disk says no.
import { onDestroy, tick } from "svelte";
import { whileShown } from "$lib/shell/keep.svelte";
import { undo } from "$lib/undo.svelte";
import { autosave } from "./autosave";
import { caretAfter } from "./merge";
import { draftOf, dropDraft, keepDraft, put, rescue, root, same, take, type Doc, type Found, type Kind } from "./put";

/** So often a page that shows asks for the time of its file: the other computer and the phone write it too. */
const PEEK = 15_000;

/** Texts on a page now, or of a page that is gone and still waiting for the disk. */
const live = new Map<string, Keeper<any>>();

export class Keeper<V> {
  /** Why the last save did not reach its file. */
  problem = $state("");
  saved = $state(true);
  /** The file whose text is on the page: "" for a new one that has none yet, and undefined for no text at all. */
  id = $state<string>();
  /** Done once what an earlier window left behind is in its file: read the first time after it. */
  ready: Promise<unknown>;
  #kind: Kind<V>;
  #get: () => V;
  #set: (v: V) => void;
  #more: { before?: () => Promise<unknown>; after?: (v: V) => void };
  #doc: Doc<V> | undefined;
  #edits = 0; // counts typing, so a save that ends after newer typing does not mark it saved
  #saver;

  /** Make it while the page is made. `get` and `set` are the page's fields. `before` runs in line with every save, ahead of it, and `after` with what the file holds then. */
  constructor(kind: Kind<V>, get: () => V, set: (v: V) => void, more: { before?: () => Promise<unknown>; after?: (v: V) => void } = {}) {
    this.#kind = kind; this.#get = get; this.#set = set; this.#more = more;
    this.#saver = autosave(() => this.#save());
    this.ready = rescue(kind, (key) => live.has(this.#name(key)));
    if (kind.peek) whileShown(() => { const t = setInterval(() => void this.#peek(), PEEK); return () => clearInterval(t); });
    onDestroy(async () => { await this.#saver.done(); if (this.saved) this.#leave(); });
  }
  #name(key: string) { return `${this.#kind.name}.${key}`; }
  #leave() { if (this.#doc && live.get(this.#name(this.#doc.key)) === this) live.delete(this.#name(this.#doc.key)); }

  /** Shows this text. What was typed into it before and never reached the file comes back with it. Call `flush` first. */
  open(id: string, now: Found<V>) {
    this.#leave();
    const key = id || `?${Math.random().toString(36).slice(2)}`;
    live.get(this.#name(key))?.letGo(); // a page that is gone still waits to save the same text: this one goes on with it
    this.#doc = { id, key, base: this.#kind.clean(now.v), since: now.mtime, get: this.#get, set: (v) => this.#place(v) };
    live.set(this.#name(key), this);
    this.id = id;
    this.saved = true;
    this.problem = "";
    const left = draftOf(this.#kind, key);
    if (left && !same(this.#kind.clean(left.v), this.#doc.base)) { this.#set(this.#kind.merge(root(this.#kind, left, now.v), left.v, now.v).v); this.edit(); }
    else this.#set(now.v);
  }
  /** No text is on the page any more. */
  close() { this.#leave(); this.#doc = this.id = undefined; }
  /** The file has a new name, and so another time. */
  renamed(id: string, now: Found<V>) {
    const doc = this.#doc;
    if (!doc) return;
    dropDraft(this.#kind, doc.key);
    this.#leave();
    this.id = doc.id = doc.key = id;
    live.set(this.#name(id), this);
    if (same(this.#kind.clean(now.v), doc.base)) doc.since = now.mtime; else take(this.#kind, doc, now);
    if (!this.saved) keepDraft(this.#kind, doc);
  }

  edit() {
    if (!this.#doc) return;
    this.#edits++;
    this.saved = false;
    keepDraft(this.#kind, this.#doc);
    this.#saver.queue();
  }

  /** Saves until nothing typed is left, also what is typed meanwhile. False when it did not reach the file: keep the page and its text. */
  async flush(): Promise<boolean> {
    for (let i = 0; i < 20; i++) {
      if ((await this.#saver.flush()) === false) return false;
      if (this.saved) return true;
    }
    return true;
  }

  async #save() {
    const doc = this.#doc, n = this.#edits;
    if (!doc) return;
    try {
      await this.#more.before?.();
      if (await put(this.#kind, doc)) undo.problem = "This text also changed in another place. Both are kept.";
      this.problem = "";
      if (doc === this.#doc) this.id = doc.id;
      this.#more.after?.(doc.base);
      if (n !== this.#edits) return;
      this.saved = true;
      dropDraft(this.#kind, doc.key);
    } catch (e) { this.problem = String(e); return false; }
  }

  /** Reads the file again, when the window is looked at again: a page with nothing typed shows what it holds now. False when the file is gone. */
  async look(read: () => Promise<Found<V> | undefined> = () => this.#kind.read(this.#doc!.id)): Promise<boolean> {
    const doc = this.#doc, n = this.#edits, clean = this.saved;
    const now = await read();
    if (!doc?.id || !clean || doc !== this.#doc || n !== this.#edits || !this.saved) return true; // typed text is never replaced: its save puts both together
    if (!now) return false;
    if (now.mtime < doc.since) return true; // older than our own last save
    if (same(this.#kind.clean(now.v), doc.base)) doc.since = now.mtime;
    else take(this.#kind, doc, now);
    return true;
  }

  async #peek() {
    const doc = this.#doc;
    if (!doc?.id || !this.saved || document.hidden) return;
    try { if ((await this.#kind.peek!(doc.id)) > doc.since) await this.look(); } catch {} // gone or away: the next save or look says so
  }

  /** Lets go of the typed text on purpose and shows the file. False when there is no file to show. */
  drop = async (): Promise<boolean> => {
    const doc = this.#doc;
    if (!doc) return false;
    let now: Found<V> | undefined;
    try { now = doc.id ? await this.#kind.read(doc.id) : undefined; } catch (e) { this.problem = String(e); return true; } // the file cannot be read, so the text stays
    this.letGo();
    dropDraft(this.#kind, doc.key);
    this.problem = "";
    if (now) this.open(doc.id, now);
    return !!now;
  };
  /** Nothing typed is saved any more: another keeper has it, or it goes on purpose. */
  letGo() { this.#edits++; this.#saver.drop(); this.saved = true; }

  /** New text around the cursor keeps it by the word it was at. */
  #place(v: V) {
    const el = document.activeElement, box = el instanceof HTMLTextAreaElement || (el instanceof HTMLInputElement && el.type === "text") ? el : undefined;
    const was = box?.value ?? "", a = box?.selectionStart ?? 0, b = box?.selectionEnd ?? 0, top = box?.scrollTop ?? 0;
    this.#set(v);
    if (box) tick().then(() => {
      if (box.value === was || document.activeElement !== box) return;
      box.setSelectionRange(caretAfter(was, box.value, a), caretAfter(was, box.value, b));
      box.scrollTop = top;
    });
  }
}
