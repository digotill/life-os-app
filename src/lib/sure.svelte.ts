// Two-step confirm for a delete: the first click arms a key for 3 s, the second click on the same key runs it.
export class Sure {
  key = $state("");
  #timer: ReturnType<typeof setTimeout> | undefined;
  hit(key: string, go: () => unknown) {
    clearTimeout(this.#timer);
    if (this.key !== key) { this.key = key; this.#timer = setTimeout(() => (this.key = ""), 3000); return; }
    this.key = "";
    go();
  }
}
