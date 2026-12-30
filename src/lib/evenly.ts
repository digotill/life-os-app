// A big move starts once all it needs is there, and then runs without a stop (two seconds of waiting are better than a
// stutter). The first pictures of something new are slow, as the browser still draws its parts. So the new look or page is put there
// first, unseen, the move waits here, and it starts when the pictures come at their usual pace.
//   put it there with an opacity of 0.004: with 0 or a clip that shows nothing, the browser leaves its work for the move
//   await steady();  then start the move

/** Whether the pictures come at a steady pace now, by the gaps between them in ms: three in a row that keep up with the screen, or after a
    while three that are about the same. A window under much load has a slow pace too, and to wait for a better one there helps nobody. */
export const evenly = (gaps: number[]) => {
  const last = gaps.slice(-3);
  return gaps.length >= 4 && Math.max(...last) <= Math.max(20, gaps.length >= 7 ? Math.min(...last) * 1.5 : 0);
};

/** Resolves when pictures come steadily, after `most` ms at the latest. */
export function steady(most = 2000): Promise<void> {
  return new Promise((done) => {
    const gaps: number[] = [], end = setTimeout(stop, most);
    let last = performance.now(), frame = requestAnimationFrame(look);
    function look() { // the clock and not the time of the picture: a picture that waited for work says the time it was meant for
      const at = performance.now();
      gaps.push(at - last);
      last = at;
      if (evenly(gaps)) stop(); else frame = requestAnimationFrame(look);
    }
    function stop() { clearTimeout(end); cancelAnimationFrame(frame); done(); }
  });
}

/** The same for a move that is made of animations and begins from rest: they stand at their first step until the pictures come steadily.
    Already a hair on their way, as the browser draws nothing ahead that is quite clear. One that was ended or turned round meanwhile stays so. */
export function onceDrawn(runs: Animation[], most = 700) {
  for (const a of runs) { a.pause(); a.currentTime = 2; }
  void steady(most).then(() => { for (const a of runs) if (a.playState === "paused") a.play(); });
}
