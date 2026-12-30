// The updates, kept outside the page: one goes on while the user looks at something else.
import { invoke } from "@tauri-apps/api/core";
import type { Updates } from "./apps-logic";

class Store {
  state = $state<Updates | null>(null);
  problem = $state("");
  checking = $state(false);
  /** The app that is updating, and those that wait. */
  now = $state("");
  queue = $state<string[]>([]);
  /** The app whose hold is on its way: Windows' tool takes some seconds, and a second press would fail. */
  holding = $state("");

  /** The last answer at once, then, with `ask`, winget again when that is older than an hour or from before the groups. */
  open = async (ask: boolean) => {
    try {
      const s = await invoke<Updates>("updates_last");
      if (!this.now && !this.checking) this.state = s;
      if (ask && (Date.now() - s.at > 36e5 || !s.apps?.length)) await this.check();
    } catch (e) { this.problem = String(e); }
  };
  check = async () => {
    if (this.checking || this.now) return;
    this.checking = true;
    this.problem = "";
    try { this.state = await invoke<Updates>("updates_check"); } catch (e) { this.problem = String(e); }
    this.checking = false;
  };
  add = async (ids: string[]) => {
    this.queue.push(...ids.filter((id) => id !== this.now && !this.queue.includes(id)));
    if (this.now) return;
    this.problem = "";
    while ((this.now = this.queue.shift() ?? "")) {
      try { this.state = await invoke<Updates>("updates_run", { id: this.now }); } catch (e) { this.problem = String(e); }
    }
  };
  /** Looks again while the page shows, so an update of the background shows too. */
  again = async () => { if (this.now || this.checking || this.holding) return; try { const s = await invoke<Updates>("updates_last"); if (!this.now && !this.checking && !this.holding) this.state = s; } catch { /* the next look */ } };
  hold = async (id: string, on: boolean) => {
    if (this.holding) return;
    this.holding = id;
    this.problem = "";
    try {
      this.state = await invoke<Updates>("updates_hold", { id, on });
      if (!on && !this.state.items.find((i) => i.id === id)?.available) await this.check(); // its new version was never seen
    } catch (e) { this.problem = String(e); }
    this.holding = "";
  };
}
export const updates = new Store();
