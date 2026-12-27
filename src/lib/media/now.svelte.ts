// What plays on this PC: our own player and every other one that Windows knows. Windows says when something changes (`music-now`), so
// nothing is asked in a loop, and it listens only while a page shows it. All of it stays in memory: no file, no Search, nothing sent.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { onPhone } from "$lib/phone";
import { shared } from "$lib/shell/keep.svelte";
import { url } from "./library";
import { begins, inTurn, lookReady, type Player } from "./play-logic";
import { OWN, player } from "./own.svelte";
import { read } from "./tints.svelte";

class Now {
  others = $state.raw<Player[]>([]);
  /** The players were asked once, so "nothing plays" is known. */
  known = $state(onPhone());
  problem = $state("");
  /** Windows tells of each change now, so the list is true. */
  hears = $state(false);
  /** The player that was chosen, until another one begins. */
  pick = $state("");
  #pics = $state<Record<string, string>>({}); // the covers of other players, by their short name
  #tints = $state<Record<string, string>>({}); // the colours of a cover, by the same
  #asked = new Set<string>();
  #shown = 0;
  #end: (() => void) | undefined;
  #went = false; // our own sound played a moment ago

  readonly list = $derived(inTurn(player.told, this.others));
  readonly one = $derived(this.list.find((p) => p.id === this.pick) ?? this.list[0]);

  constructor() {
    if (typeof document !== "undefined") shared(() => document.addEventListener("visibilitychange", () => this.#look()));
  }
  /** In a component, with `whileShown`: listens while it shows. Gives what ends it. */
  watch() {
    this.#shown++;
    this.#look();
    return () => { this.#shown--; this.#look(); };
  }
  #look() {
    const on = this.#shown > 0 && document.visibilityState === "visible" && !onPhone();
    if (on === !!this.#end) return;
    if (!on) this.hears = false;
    if (!on) { this.#end!(); this.#end = undefined; return; }
    let gone = false, off = () => {};
    this.#end = () => { gone = true; off(); invoke("music_now_stop").catch(() => {}); };
    listen<Player[]>("music-now", (e) => { if (!gone) this.#take(e.payload); })
      .then((f) => { if (gone) return void f(); off = f; return invoke<Player[]>("music_now").then((l) => { if (!gone) this.#take(l); }); })
      .catch(() => {}).finally(() => (this.known = true));
  }
  #take(list: Player[]) {
    if (begins(this.others, list)) this.pick = "";
    this.others = list;
    this.known = this.hears = true;
    this.problem = "";
    for (const p of list) if (p.cover) this.#pic(p.cover);
  }
  async #pic(key: string) {
    if (this.#asked.has(key)) return;
    this.#asked.add(key);
    try { this.#pics[key] = await invoke<string>("music_now_cover", { key }); } catch { this.#asked.delete(key); this.#pics[key] ??= ""; }
  }

  /** The cover to draw, "" for none. */
  picOf(p: Player | undefined) { return !p?.cover ? "" : p.id === OWN ? url(p.cover) : (this.#pics[p.cover] ?? ""); }
  /** The colours of its cover as palette variables, "" until they are known. In memory only, unlike those of a film. */
  tintOf(p: Player | undefined) {
    const src = this.picOf(p), key = p?.cover ?? "";
    if (!src) return "";
    if (!this.#asked.has("tint " + key)) {
      this.#asked.add("tint " + key);
      read(src).then((v) => (this.#tints[key] = v), () => (this.#tints[key] = ""));
    }
    return this.#tints[key] ?? "";
  }
  /** Both, and whether they may be shown: a page keeps the ones before until then, so cover and colour change together. */
  lookOf(p: Player | undefined) {
    const pic = this.picOf(p), tint = this.tintOf(p), key = p?.cover ?? "";
    return { pic, tint, ready: lookReady(key, p?.id === OWN ? pic : this.#pics[key], this.#tints[key]) };
  }

  /** Our own sound begins: the banner turns to it, and stays there when a station is silent. */
  own(playing: boolean) { if (playing && !this.#went) this.pick = OWN; this.#went = playing; }

  /** What Focus would press: the player that plays, else another one, as our own songs and stations are choices of their own there. */
  readonly there = $derived(this.list[0]?.playing ? this.list[0] : (this.others[0] ?? this.list[0]));
  /** That one goes on, for the start of Focus. No page may be listening then, so Windows is asked which one it is. Gives the player that did it. */
  async goOn(): Promise<string> {
    const p = this.hears || player.playing ? this.there : undefined;
    if (p) return p.playing ? p.id : this.press(p.id, "play");
    try { if (!this.hears) return await invoke<string>("music_now_do", { id: "", what: "play" }); } catch { /* none is open */ }
    if (player.kind) return this.press(OWN, "play");
    throw "No player is open. Open one and play something, then it works.";
  }

  /** A button of a player. It shows at once, and stands as before when the player says no. Gives the player that did it. */
  async press(id: string, what: "play" | "pause" | "next" | "prev"): Promise<string> {
    this.pick = id; // it stays in the banner after its pause, also when another one plays
    if (id === OWN) { player[what](); return OWN; }
    const was = this.others, at = Date.now();
    this.problem = "";
    // It counted up to now: it stands there, or goes on from there.
    if (what === "play" || what === "pause") this.others = was.map((p) => (p.id === id ? { ...p, playing: what === "play", pos: p.playing && p.at ? p.pos + (at - p.at) / 1000 * (p.rate || 1) : p.pos, at } : p));
    try { return await invoke<string>("music_now_do", { id, what }); } catch (e) {
      if (this.others.some((p) => p.id === id)) this.others = was;
      this.problem = `${was.find((p) => p.id === id)?.app ?? "The player"} did not answer.`;
      throw e;
    }
  }
}
export const now = new Now();
