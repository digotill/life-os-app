/** Answers that were asked for once, by what was asked. A second press on the same thing gets the same answer, also while the
    first one is still on its way. One that has a `note` is no answer: it is asked again. */
export class Told<T extends { note: string }> {
  #all = new Map<string, Promise<T>>();
  ask(key: string, call: () => Promise<T>, again = false): Promise<T> {
    const old = this.#all.get(key);
    if (old && !again) return old;
    const now = call(), out = () => { if (this.#all.get(key) === now) this.#all.delete(key); };
    this.#all.set(key, now);
    now.then((r) => { if (r.note) out(); }, out);
    return now;
  }
}
