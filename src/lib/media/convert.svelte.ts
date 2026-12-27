// The background "Make playable" job, shared by the library and the player. The app keeps the job; this only asks how far it is.
import { convertCancel, convertStart, convertStatus, type Convert } from "./library";

const idle: Convert = { busy: false, current: "", pct: 0, queued: [], failed: [], done: [] };

class Store {
  st = $state<Convert>(idle);
  problem = $state("");
  private timer = 0;
  /** Called when a job ends, so the page lists the new files. */
  onend: (() => void) | undefined;

  async poll() {
    try {
      const was = this.st.busy;
      this.st = await convertStatus();
      if (this.st.busy && !this.timer) this.timer = window.setInterval(() => this.poll(), 700);
      if (!this.st.busy && this.timer) { clearInterval(this.timer); this.timer = 0; }
      if (was && !this.st.busy) this.onend?.();
    } catch (e) { this.problem = String(e); }
  }
  async start(paths: string[]) {
    this.problem = "";
    try { await convertStart(paths); } catch (e) { this.problem = String(e); }
    await this.poll();
  }
  async cancel(path?: string) { await convertCancel(path).catch(() => {}); await this.poll(); }
  /** The new file for an original that was converted in this run. */
  fixed = (path: string) => this.st.done.find(([a]) => a === path)?.[1];
  failure = (path: string) => this.st.failed.find(([a]) => a === path)?.[1];
  working = (path: string) => this.st.current === path || this.st.queued.includes(path);
}
export const convert = new Store();
