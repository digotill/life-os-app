// Answers that overlap: only the one asked for last counts. A slow older one would put old things back on the page.

/** Call it at each question; what it gives back says, when the answer is here, if a newer question was asked since. */
export function newest(): () => () => boolean {
  let n = 0;
  return () => {
    const mine = ++n;
    return () => mine === n;
  };
}

/** Runs jobs one after the other, in the order they were asked for. One that fails does not stop the next. */
export function inLine() {
  let last: Promise<unknown> = Promise.resolve();
  return <T>(job: () => Promise<T>): Promise<T> => {
    const run = last.then(job, job);
    last = run.catch(() => {});
    return run;
  };
}
