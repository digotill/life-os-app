// The YouTube channels and playlists he follows (channels/mod.rs), shared by the row, the tiles and an open channel.
import { invoke } from "@tauri-apps/api/core";
import { binned, offerBack } from "$lib/undo.svelte";
import { prog } from "./progress.svelte";
import type { Going, Look, Vid, View } from "./channels-logic";

const idle: Going = { note: "", id: "", link: false, title: "", pct: 0, speed: "", eta: "", stamp: 0 };

class Store {
  view = $state.raw<View>();
  now = $state.raw<Going>(idle);
  problem = $state("");
  #users = 0;
  #timer: ReturnType<typeof setTimeout> | undefined;

  /** Something downloads or is about to. */
  get moving() { return !!this.now.id || !!this.view?.sources.some((s) => s.videos.some((v) => v.state === "wait")); }

  async load() {
    try {
      this.view = await invoke<View>("channels_list");
      localStorage.setItem("channels.held", String(this.view.sources.length));
    } catch (e) { this.problem = String(e); }
  }
  async #look() {
    if (!document.hidden) {
      try {
        const was = this.now.stamp, now = await invoke<Going>("channels_now");
        if (JSON.stringify(now) !== JSON.stringify(this.now)) this.now = now; // the same answer draws nothing again
        if (!this.view || this.now.stamp !== was) await Promise.all([this.load(), prog.load()]);
      } catch { if (!this.view) await this.load(); } // the next look tells; only a list that never came is a problem to show
    }
    clearTimeout(this.#timer);
    if (this.#users) this.#timer = setTimeout(() => this.#look(), this.moving && !this.view?.note ? 900 : 8000);
  }
  /** Reads the list, and goes on asking what is new while something on the page shows it. Gives the way to stop. */
  watch() {
    if (!this.#users++) this.#look();
    return () => { if (!--this.#users) clearTimeout(this.#timer); };
  }
  /** Runs a command and shows at once what it changed. */
  async #do(cmd: string, args: Record<string, unknown> = {}) {
    this.problem = "";
    try { await invoke(cmd, args); } catch (e) { this.problem = String(e); }
    await this.load();
    clearTimeout(this.#timer);
    this.#look();
    return !this.problem;
  }
  look = (link: string) => invoke<Look>("channels_look", { link });
  add = (id: string) => this.#do("channels_add", { id });
  check = () => this.#do("channels_check");
  here = (on: boolean) => this.#do("channels_here", { on });
  /** null: that number did not change here. */
  set = (id: string, first: number | null, most: number | null) => this.#do("channels_set", { id, first, most });
  get = (id: string) => this.#do("channels_get", { id });
  all = (id: string) => this.#do("channels_all", { id });
  stop = (id: string) => this.#do("channels_stop", { id });
  keep = (id: string) => this.#do("channels_keep", { id });
  drop = (id: string) => this.#do("channels_drop", { id });
  /** Stops following. The videos stay, and Undo brings it back. */
  async remove(id: string, name: string) {
    this.problem = "";
    if (this.view) this.view = { ...this.view, sources: this.view.sources.filter((s) => s.id !== id) };
    await invoke<string>("channels_remove", { id }).then(binned(name), (e) => (this.problem = String(e)));
    await this.load();
  }
  /** The tick for watched. The 3 days of a channel's video start with it, so a slip can be taken back. */
  mark(v: Vid) {
    const p = prog.map[v.rel], done = !p?.done, pos = p?.pos ?? 0;
    prog.set(v.rel, pos, done);
    if (done) offerBack("Watched", v.title, async () => prog.set(v.rel, pos, false));
  }
}
export const chan = new Store();
/** How many tiles there were last time, so the page holds their places. */
export const heldChannels = () => Number(localStorage.getItem("channels.held")) || 0;
