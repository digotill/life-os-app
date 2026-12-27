// The shopping albums and their file (lists.svelte.ts): a change shows at once, then goes to shopping.md. One copy for the app.
import { invoke } from "@tauri-apps/api/core";
import { SvelteSet } from "svelte/reactivity";
import { Lists } from "$lib/lists.svelte";
import { shopOf } from "$lib/home/home-logic";
import { ymd } from "$lib/plan-logic";
import { offer, offerBack } from "$lib/undo.svelte";
import { addGroceries } from "$lib/wellbeing/wellbeing";
import * as file from "./shopping";
import type { Typed } from "./shopping";
import { moved, Rows, type Shopping, type Thing } from "./shop-logic";

const GONE = "This is not on the list any more.";
const NEW: Thing = { id: "", line: -1, raw: "", name: "", price: "", link: "", photo: "", added: "", state: "", on: "", why: "", kind: "", more: [], unnamed: false, days: 0 };
const fieldsOf = ({ name, price, link, photo, why, kind }: Thing) => ({ name, price, link, photo, why, kind });
const at = (t: Thing) => ({ line: t.line, raw: t.raw });
/** A link as the file will have it, for the row that shows before the file has it. */
const whole = (link: string) => (!link || /^https?:\/\//i.test(link) ? link : `https://${link}`);

class Shop extends Lists<Shopping> {
  #rows = new Rows();
  /** The rows whose shop is being asked. */
  reading = new SvelteSet<string>();
  /** What a page can wait for: the answer of the shop of a row. */
  reads = new Map<string, Promise<void>>();
  /** A calm line about the last thing that was put in. */
  said = $state("");

  constructor() { super({ loose: [], albums: [], note: "" }); }
  /** The links whose shop was asked since the app started. */
  #asked = new Set<string>();
  protected read = async () => {
    const s = this.#rows.read(await file.shopping());
    this.#late([...s.loose, ...s.albums.flatMap((a) => a.things)]);
    return s;
  };
  /** A link that came today by voice, from the phone or from Jarvis: nobody asked its shop yet. */
  #late(all: Thing[]) {
    const today = ymd(new Date());
    for (const t of all) if (t.link && t.added === today && !t.state && !t.price && !t.photo && t.line >= 0 && !this.#asked.has(t.link)) { this.#asked.add(t.link); setTimeout(() => this.look(t.id)); }
  }

  /** The thing of a row as the file has it. */
  #at(id: string) {
    const t = this.#rows.at(id);
    if (!t) throw GONE;
    return t;
  }
  /** Shows a row as `f` gives it back; null takes it out. */
  #row(id: string, f: (t: Thing) => Thing | null) {
    const list = (all: Thing[]) => all.flatMap((t) => (t.id !== id ? [t] : (f(t) ?? [])));
    this.show((s) => ({ ...s, loose: list(s.loose), albums: s.albums.map((a) => ({ ...a, things: list(a.things) })) }));
  }
  find = (id: string) => [...this.shown.loose, ...this.shown.albums.flatMap((a) => a.things)].find((t) => t.id === id);
  /** The album of a row, "" for one that has none yet. */
  albumOf = (id: string) => this.shown.albums.find((a) => a.things.some((t) => t.id === id))?.name ?? "";

  // ---- Things ----

  /** Puts a thing on the list at once, and then asks its shop. `album` "" is for one that still needs an album. */
  async add(album: string, thing: Typed): Promise<string> {
    const id = this.#rows.fresh(), link = whole(thing.link?.trim() ?? "");
    const t: Thing = { ...NEW, ...thing, id, link, name: thing.name?.trim() || shopOf(link) || "Picture", unnamed: !thing.name?.trim() };
    this.said = "";
    if (link) { this.reading.add(id); this.#asked.add(link); }
    this.show((s) => (album ? { ...s, albums: s.albums.map((a) => (a.name === album ? { ...a, things: [t, ...a.things] } : a)) } : { ...s, loose: [t, ...s.loose] }));
    let put: file.Put | undefined;
    const ok = await this.put(thing.name || thing.link || "A picture", async () => { put = await file.addThing(album, thing); if (put && !put.again) this.#rows.wrote(id, put.raw); }, () => this.add(album, thing));
    if (!ok || !put) { this.reading.delete(id); return ""; }
    if (put.again) {
      this.reading.delete(id);
      const old = [...this.shown.loose, ...this.shown.albums.flatMap((a) => a.things)].find((x) => x.raw === put!.raw);
      this.said = `“${put.name}” is on the list already${put.album ? `, in ${put.album}` : ""}.`;
      if (old?.unnamed && old.link) this.look(old.id);
      return old?.id ?? "";
    }
    if (link) this.look(id);
    return id;
  }
  /** Asks the shop of a row for what is still empty. It is no change that others wait for: a shop can take ten seconds. */
  look(id: string) {
    const read = this.#look(id);
    this.reads.set(id, read);
    return read.finally(() => this.reads.delete(id));
  }
  async #look(id: string) {
    this.reading.add(id);
    try { this.#rows.wrote(id, await file.readLink(at(this.#at(id)))); } catch { /* the row itself says that the shop did not */ }
    await this.refresh();
    this.reading.delete(id);
  }
  /** New details in place, with Undo. The row changes when the file has them: a price it does not take stays in its field. */
  async set(id: string, to: Typed): Promise<boolean> {
    let asks = false;
    const ok = await this.run(async () => {
      const was = this.#at(id), raw = await file.setThing(at(was), { ...fieldsOf(was), ...to });
      if (raw === was.raw) return;
      this.#rows.wrote(id, raw);
      asks = !!to.link && whole(to.link) !== was.link;
      offerBack("Changed:", to.name || was.name, () => this.#again(async () => this.#rows.wrote(id, await file.setThing(at(this.#at(id)), fieldsOf(was)))));
    });
    if (asks) this.look(id);
    return ok;
  }
  /** For Undo: its error goes to the bar. */
  async #again(write: () => Promise<unknown>) {
    let err: unknown;
    await this.run(async () => { try { await write(); } catch (e) { err = e; } });
    if (err) throw err;
  }
  /** To another album, or to another place in its own: `to` counts the wanted ones. */
  move(id: string, album: string, to?: number) {
    const from = this.albumOf(id), t = this.find(id);
    if (!t || (from === album && to === undefined)) return Promise.resolve(true);
    const wanted = (name: string) => (name ? (this.shown.albums.find((a) => a.name === name)?.things ?? []) : this.shown.loose).filter((x) => !x.state).map((x) => x.id);
    const mine = wanted(from), before = mine[mine.indexOf(id) + 1]; // where it stood, for Undo
    const next = to === undefined ? wanted(album)[0] : moved(mine, mine.indexOf(id), to)[to + 1];
    this.#row(id, () => null);
    const put = (all: Thing[]) => { const i = all.findIndex((x) => x.id === next), end = i < 0 ? all.findLastIndex((x) => !x.state) + 1 : i; return [...all.slice(0, end), t, ...all.slice(end)]; };
    this.show((s) => (album ? { ...s, albums: s.albums.map((a) => (a.name === album ? { ...a, things: put(a.things) } : a)) } : { ...s, loose: put(s.loose) }));
    const go = (name: string, above?: string) => { const over = above ? this.#rows.at(above) : undefined; return file.moveThing(at(this.#at(id)), name, over && at(over)); };
    return this.run(async () => {
      await go(album, next);
      if (from !== album) offerBack(`Now in ${album}:`, t.name, () => this.#again(() => go(from, before)));
    });
  }
  /** A thing that is only a name goes to the list of groceries.md. */
  toGroceries(id: string, name: string) {
    this.#row(id, () => null);
    return this.run(async () => {
      const t = this.#at(id), on = await addGroceries([{ aisle: "", text: t.name }]), kept = await file.removeThing(at(t), on);
      offerBack(`Now in ${name}:`, t.name, () => invoke("bin_restore", { kept }));
    });
  }
  remove(id: string) {
    this.#row(id, () => null);
    return this.run(async () => { const t = this.#at(id); offer(await file.removeThing(at(t)), t.name); });
  }
  /** Bought. In the album for clothes it goes to the closet too, under `kind`. */
  got(id: string, kind: string, today: string) {
    this.#row(id, (t) => ({ ...t, state: "got", on: today }));
    return this.run(async () => {
      const t = this.#at(id), got = await file.gotIt(at(t), kind);
      this.#rows.wrote(id, got.now);
      offerBack("Got it:", t.name, () => this.#again(async () => { await file.ungot(t.line, t.raw, got); this.#rows.wrote(id, t.raw); }));
    });
  }
  letGo(id: string, today: string) {
    this.#row(id, (t) => ({ ...t, state: "let", on: today }));
    return this.run(async () => {
      const t = this.#at(id), now = await file.letGo(at(t));
      this.#rows.wrote(id, now);
      offerBack("Let go:", t.name, () => this.#again(async () => { await file.backTo(t.line, now, t.raw); this.#rows.wrote(id, t.raw); }));
    });
  }

  // ---- Albums ----

  /** Gives the name as the file has it. It throws when the file did not take it, so the typed name stays. */
  async addAlbum(name: string) { let made = ""; await this.#must(async () => { made = await file.addAlbum(name); }); return made; }
  async renameAlbum(name: string, to: string) { let now = ""; await this.#must(async () => { now = await file.renameAlbum(name, to); }); return now; }
  async #must(write: () => Promise<unknown>) {
    let err: unknown;
    await this.run(async () => { try { await write(); } catch (e) { err = e; } }, false);
    if (err) throw err;
  }
  /** `to` is its new place on the wall. */
  moveAlbum(name: string, to: number) {
    const names = this.shown.albums.map((a) => a.name), next = moved(names, names.indexOf(name), to);
    if (next.join("\n") === names.join("\n")) return;
    this.show((s) => ({ ...s, albums: next.map((n) => s.albums.find((a) => a.name === n)!) }));
    return this.run(() => file.moveAlbum(name, next[next.indexOf(name) + 1] ?? null), false);
  }
  /** `to` is the album its things go to; "" takes them into the bin with it. */
  removeAlbum(name: string, to: string) {
    this.show((s) => ({ ...s, albums: s.albums.filter((a) => a.name !== name) }));
    return this.run(async () => { const away = await file.removeAlbum(name, to); offerBack("Deleted", name, () => this.#again(() => file.albumBack(away))); }, false);
  }
}

export const shop = new Shop();
