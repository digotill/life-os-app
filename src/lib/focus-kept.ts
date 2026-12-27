// Finished focus sessions until focus.md has them. No browser calls here: tests import it.
import type { Session } from "./plan-logic";

/** The laptop slept: a running clock is noted every 10 s, and once a minute when the window is hidden. The session ends where it was seen last. */
export const slept = (seen: number, now: number) => seen > 0 && now - seen > 3 * 60_000;

/** Memory counts, `save` is only the copy for when the window closes: it may fail, and the sessions still go to the file. */
export class Kept {
  #list: Session[];
  #save: (list: Session[]) => void;
  #send: (s: Session) => Promise<unknown>;
  #going: Promise<string> | undefined;

  constructor(list: Session[], save: (list: Session[]) => void, send: (s: Session) => Promise<unknown>) {
    this.#list = list;
    this.#save = save;
    this.#send = send;
  }
  get waiting() { return this.#list.length; }
  #set(list: Session[]) { this.#list = list; try { this.#save(list); } catch {} }
  add(s: Session) { this.#set([...this.#list, s]); }
  /** Sends what waits, oldest first, each one once. Says what went wrong, or "". */
  flush(): Promise<string> {
    return (this.#going ??= (async () => {
      try {
        while (this.#list.length) { await this.#send(this.#list[0]); this.#set(this.#list.slice(1)); }
        return "";
      } catch (e) { return String(e); } finally { this.#going = undefined; }
    })());
  }
}
