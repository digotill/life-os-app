// What may happen only once the Undo bar is gone, such as a delete that cannot be taken back (tests/undo-wait.test.mjs).

/** Holds one act. The next bar, the end of the bar's time and its cross let it go; Undo drops it. */
export function waiting() {
  let act: undefined | (() => unknown);
  const go = () => { const f = act; act = undefined; f?.(); };
  return { hold(f?: () => unknown) { go(); act = f; }, go, drop() { act = undefined; } };
}
