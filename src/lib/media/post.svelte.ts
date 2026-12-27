// "Post to YouTube": how far the one video is that is on its way (ytpost.rs), and which clips are there already.
import { invoke } from "@tauri-apps/api/core";
import { keep, saved } from "./captures.svelte";

export type Who = "private" | "unlisted" | "public";
export type Job = { path: string; title: string; how: "going" | "done" | "failed" | "stopped"; pct: number; id: string; said: string };
export type State = { app: boolean; on: boolean; channel: string; job: Job | null };
export type Draft = { title: string; about: string; who: Who; kids: boolean };
const THERE = "lifeos.clips.posted";

class Post {
  job = $state<Job | null>(null);
  /** path -> the video at YouTube */
  there = $state<Record<string, string>>(saved(THERE, {}));
  /** What he typed for a clip and did not post: closing the window keeps it. */
  drafts: Record<string, Draft> = {};
  private timer = 0;

  look = async () => { this.take(await invoke<Job | null>("post_job").catch(() => this.job)); };
  take(j: Job | null) {
    if (this.shut && j && j.how !== "going") j = null; // he closed the line
    this.job = j;
    if (j?.how === "done" && j.id && this.there[j.path] !== j.id) { this.there[j.path] = j.id; keep(THERE, this.there); delete this.drafts[j.path]; }
    if (j?.how === "going") this.timer ||= window.setInterval(this.look, 700);
    else { clearInterval(this.timer); this.timer = 0; }
  }
  private shut = false;
  async start(path: string, d: Draft, game: boolean) {
    await invoke("post_start", { post: { path, ...d, game } });
    this.shut = false;
    await this.look();
  }
  stop = () => invoke("post_stop").then(this.look);
  close() { this.shut = true; this.job = null; }
  /** The file has another name now. */
  moved(from: string, to: string) {
    if (this.there[from]) { this.there[to] = this.there[from]; delete this.there[from]; keep(THERE, this.there); }
    if (this.drafts[from]) { this.drafts[to] = this.drafts[from]; delete this.drafts[from]; }
  }
}
export const post = new Post();
export const openLink = (url: string) => invoke("open_link", { url });
export const videoAt = (id: string) => `https://www.youtube.com/watch?v=${encodeURIComponent(id)}`;
