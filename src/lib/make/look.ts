// The look before the app says that a tool is done: it opens in a second locked frame that nobody sees, 360 px wide, and
// make/frame/look.js tries it there. It keeps nothing of what the tool wants to keep. A look that did not end says so, and gives no point.
import { best, says, type Point } from "./door";
import { lock, shell } from "./frame";
import { letters, theme } from "./theme";

/** Nothing happened for so long, in ms: it hangs. A tool with thirty buttons is through in five seconds. */
const STILL = 12_000;

export type Seen = { points: string[]; bad: string[] };

export async function look(src: string, step: (what: string) => void = () => {}): Promise<Seen> {
  await letters();
  return new Promise((done) => {
    const el = shell(src, "");
    let other = false, now = "opening", kept = "", timer: ReturnType<typeof setTimeout>;
    const wrong: string[] = [];
    const end = (points: Point[], bad: string[]) => { clearTimeout(timer); hold.end(); el.remove(); done({ points: best(points).map(says), bad }); };
    const wait = () => { clearTimeout(timer); timer = setTimeout(() => end([], [...wrong, `the page stopped answering while ${now}`]), STILL); };
    // In view and see-through, not away from the window: a frame out of sight is not drawn, and then nothing in it can be measured.
    Object.assign(el, { tabIndex: -1, inert: true, ariaHidden: "true" });
    el.style.cssText = "position:fixed;inset:0 auto auto 0;width:360px;height:640px;border:0;opacity:0;pointer-events:none;z-index:-1";
    const hold = lock(el, () => theme(other), {
      ready: () => hold.begin(),
      keep: async (t) => { kept = t; return true; },
      kept: async () => kept,
      wrong: (t) => { if (wrong.length < 3) wrong.push(`${now}: ${t}`); },
      over: (why) => end([], [why === "much" ? "the page sends messages without an end" : `the page stopped answering while ${now}`]),
      look: (w) => {
        wait();
        if (w.tool === "looked") return end(w.points, w.bad);
        step((now = w.step));
        if (w.other) { other = true; hold.theme(); }
      },
    });
    wait();
    document.body.append(el);
  });
}
