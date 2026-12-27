// The background YouTube download, shared by the Watch page. The app keeps the job; this only asks how far it is.
import { ytCancel, ytForget, ytStart, ytStatus, type YouTube } from "./library";
import { ytLink } from "./lib-logic";

const idle: YouTube = { busy: false, current: "", title: "", pct: 0, speed: "", eta: "", queued: [], failed: [], done: [] };

class Store {
  st = $state<YouTube>(idle);
  problem = $state("");
  private timer = 0;
  /** Called when a download ends, so the page lists the new file. */
  onend: (() => void) | undefined;

  async poll() {
    try {
      const was = this.st.busy;
      this.st = await ytStatus();
      if (this.st.busy && !this.timer) this.timer = window.setInterval(() => this.poll(), 700);
      if (!this.st.busy && this.timer) { clearInterval(this.timer); this.timer = 0; }
      if (was && !this.st.busy) this.onend?.();
    } catch (e) { this.problem = String(e); }
  }
  /** Checks the link here first, so a wrong link answers at once. Returns true when it was queued. */
  async start(link: string) {
    this.problem = ytLink(link);
    if (this.problem) return false;
    try { await ytStart(link.trim()); } catch (e) { this.problem = String(e); }
    await this.poll();
    return !this.problem;
  }
  async forget(link: string) { this.problem = ""; await ytForget(link).catch((e) => (this.problem = String(e))); await this.poll(); }
  async cancel() { await ytCancel().catch(() => {}); await this.poll(); }
}
export const yt = new Store();
