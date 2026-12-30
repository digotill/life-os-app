// A browser that nobody sees, for the few page tests that need a real engine. Edge on the laptop, Chromium elsewhere, none: the test is left out.
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { spawn } from "node:child_process";

const EXE = ["C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe", "/opt/pw-browsers/chromium", "/usr/bin/chromium", "/usr/bin/google-chrome"].find((p) => fs.existsSync(p));
export const there = !!EXE;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

// Edge signs a new profile in with the account of Windows and syncs the browsing data: both are off, and the profile goes at the end.
/** Opens `url`. `ev` runs an expression in its page, `errors` are the exceptions of that page. `every`: a script that runs first in the
    page and in each frame of it, also in a frame of a frame, as WebView2 runs the scripts of an app. */
export async function open(url, args = [], every = "") {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "life-os-page-"));
  const p = spawn(EXE, ["--headless=new", ...(process.platform === "win32" ? [] : ["--no-sandbox"]), "--no-first-run", "--disable-sync", "--disable-features=msImplicitSignin", "--mute-audio", "--no-proxy-server", "--remote-debugging-port=0", `--user-data-dir=${dir}`, "--window-size=1200,800", ...args, "about:blank"], { stdio: "ignore" });
  const file = path.join(dir, "DevToolsActivePort");
  const up = () => fs.existsSync(file) && fs.readFileSync(file, "utf8").includes("\n");
  for (let i = 0; i < 450 && !up(); i++) await sleep(100); // several at once on a small machine take long
  if (!up()) { p.kill("SIGKILL"); throw new Error("the browser did not start in 45 s"); } // left running, it would hold the test for ever
  const port = fs.readFileSync(file, "utf8").split("\n")[0];
  const tabs = async () => (await fetch(`http://127.0.0.1:${port}/json`)).json();
  const ws = new WebSocket((await tabs()).find((t) => t.type === "page").webSocketDebuggerUrl);
  await new Promise((y, n) => { ws.onopen = y; ws.onerror = n; });
  let id = 0; const wait = new Map(), errors = [];
  ws.onmessage = (m) => { const d = JSON.parse(m.data); if (d.method === "Target.attachedToTarget") return void first(d.params.sessionId); if (d.id) { wait.get(d.id)?.(d); wait.delete(d.id); } else if (d.method === "Runtime.exceptionThrown") errors.push(d.params.exceptionDetails.exception?.description ?? d.params.exceptionDetails.text); };
  const call = (method, params = {}, sessionId) => new Promise((r) => { wait.set(++id, r); ws.send(JSON.stringify({ id, method, params, sessionId })); });
  // A frame from another address is a program of its own here: it waits until it has the script.
  const first = (s) => { call("Page.enable", {}, s); call("Page.addScriptToEvaluateOnNewDocument", { source: every, runImmediately: true }, s); call("Target.setAutoAttach", { autoAttach: true, waitForDebuggerOnStart: true, flatten: true }, s); return call("Runtime.runIfWaitingForDebugger", {}, s); };
  await call("Runtime.enable"); await call("Page.enable");
  if (every) await first();
  const ev = async (x) => { const { result: r } = await call("Runtime.evaluate", { expression: x, awaitPromise: true, returnByValue: true }); if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description ?? r.exceptionDetails.text); return r.result.value; };
  await call("Page.navigate", { url }); await sleep(400);
  return { ev, call, tabs, errors, pid: p.pid, dir, close: async () => { await Promise.race([call("Browser.close"), sleep(3000)]); ws.close(); /* it can be gone before it answers */ await Promise.race([new Promise((r) => p.once("exit", r)), sleep(3000)]); p.kill(); fs.rmSync(dir, { recursive: true, force: true, maxRetries: 20, retryDelay: 100 }); } };
}
