// How far the scan of his photos is (src-tauri/src/scan.rs). Kept between two visits, so the line stands there at once and nothing moves.
import { invoke } from "@tauri-apps/api/core";
import { onPhone } from "$lib/phone";
import type { Scan, Speed } from "./scan-logic";

export const scan = $state({ now: undefined as Scan | undefined, problem: "", /** he pressed the button, and it is not done yet */ pressed: false });
/** `review.trial` is for the app test, whose pages come over the link too: only a test build answers it. */
const here = () => !onPhone() || localStorage.getItem("review.trial") === "1";
let asked = 0;
export async function lookScan() {
  if (!here()) return;
  const n = ++asked, s = await invoke<Scan>("scan_state").catch(() => undefined);
  if (s && n === asked && JSON.stringify(s) !== JSON.stringify(scan.now)) scan.now = s;
  if (s && !s.todo) scan.pressed = false;
}
const run = async (cmd: string, a?: Record<string, unknown>) => { scan.problem = await invoke(cmd, a).then(() => "", String); await lookScan(); };
export const scanStart = () => { scan.pressed = true; return run("scan_start"); };
export const scanStop = () => { scan.pressed = false; return run("scan_stop"); };
/** The choice shows at once, and the next look says what really stands. */
export const scanSpeed = (to: Speed) => { if (scan.now) scan.now.speed = to; return run("scan_speed", { to }); };
export const scanAuto = (on: boolean) => { if (scan.now) scan.now.auto = on; return run("scan_auto", { on }); };
