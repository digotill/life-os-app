// From one song to the next without a hard cut: the old one goes down, then the next one comes up. About a second in all.
// No imports, so `npm test` runs it.
export const DOWN = 400, UP = 600; // ms

export class Swap {
  /** The old one is on its way out. What is shown is the next one already. */
  leaving = false;
  #timer: ReturnType<typeof setTimeout> | undefined;
  #next = () => {};

  /** `down` starts the way out, `next` runs at its end. Pressed again meanwhile only the last one comes, and it takes no longer. */
  change(down: () => void, next: () => void) {
    this.#next = next;
    if (this.leaving) return;
    this.leaving = true;
    down();
    this.#timer = setTimeout(() => { this.leaving = false; this.#next(); }, DOWN);
  }
  /** Nothing comes any more. */
  cut() { clearTimeout(this.#timer); this.leaving = false; }
}
