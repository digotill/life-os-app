// What Life OS costs the laptop while nobody touches it: processor, graphics chip and memory, page by page, in the real window.
//   python scripts/e2e/big-data.py <data>                       once, made-up data
//   python scripts/e2e/feel-launch.py <exe> <port> <data>       the test build, on a desktop of its own
//   node scripts/e2e/cost.mjs <port> <exe> [--json f]           about 5 minutes
//   node scripts/e2e/cost.mjs --only-read <exe> [--secs 20]     another running Life OS, such as the installed one: only its counters are read
// rest: 5 s with nothing touched. wheel: 5 s with the wheel turning. A page at rest should be near 0 on both chips.
// memory: what is asked for. in RAM: what of it lies there now, with what programs share counted for each, so it is a little too high.
// A part that asks for more than its limit (LIMITS in cost-logic.mjs) is a line "TOO MUCH", and the end says 1.
// cpu: percent of one core. gpu: percent of the graphics chip. It reads Windows' own counters and changes no setting.
import { execFile } from "node:child_process";
import { promisify } from "node:util";
import fs from "node:fs";
import path from "node:path";
import { costOf, tooMuch } from "./cost-logic.mjs";

const a = process.argv.slice(2), opt = (n, d) => { const i = a.indexOf("--" + n); return i < 0 ? d : a[i + 1]; }, sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const exe = path.resolve(a[1]);

const READ = (secs) => `
$cpu = { @(Get-CimInstance Win32_Process | ForEach-Object { [ordered]@{ id = $_.ProcessId; parent = $_.ParentProcessId; name = $_.Name; exe = $_.ExecutablePath; kind = $(if ($_.CommandLine -match '--type=([a-z-]+)') { $Matches[1] } else { '' }); ms = ($_.KernelModeTime + $_.UserModeTime) / 10000; bytes = [double]$_.PrivatePageCount; ram = [double]$_.WorkingSetSize } }) }
$list = { param($c) @($c.CounterSamples | Where-Object { $_.CookedValue -gt 0 } | ForEach-Object { [ordered]@{ of = $_.InstanceName; n = $_.CookedValue } }) }
$from = & $cpu; $t = [Diagnostics.Stopwatch]::StartNew()
$gpu = Get-Counter '\\GPU Engine(*)\\Utilization Percentage' -SampleInterval ${secs} -MaxSamples 1 -ErrorAction SilentlyContinue
$ms = $t.Elapsed.TotalMilliseconds; $to = & $cpu
$chip = Get-Counter '\\GPU Process Memory(*)\\Local Usage' -MaxSamples 1 -ErrorAction SilentlyContinue
[ordered]@{ ms = $ms; from = $from; to = $to; gpu = (& $list $gpu); chip = (& $list $chip) } | ConvertTo-Json -Compress -Depth 4`;
async function cost(secs) {
  if (process.platform !== "win32") { await sleep(secs * 1000); return costOf({ ms: 1, from: [], to: [], gpu: [], chip: [] }, exe); } // only the walk can be tried here
  const { stdout } = await promisify(execFile)("powershell", ["-NoProfile", "-Command", READ(secs)], { maxBuffer: 5e7 });
  const r = JSON.parse(stdout), list = (l) => [].concat(l ?? []); // PowerShell gives one of a kind without its list, and none as nothing
  return costOf({ ms: r.ms, from: list(r.from), to: list(r.to), gpu: list(r.gpu), chip: list(r.chip) }, exe);
}
const line = (name, c, wheel) => console.log(c.error ? `${name}: ${c.error}` : `${name.padEnd(22)} cpu ${String(c.cpu).padStart(5)}%  gpu ${String(c.gpu).padStart(5)}%  memory ${String(c.MB).padStart(5)} MB (in RAM ${c.ramMB})  on the chip ${String(c.chipMB).padStart(4)} MB${wheel ? `  | wheel: cpu ${wheel.cpu}% gpu ${wheel.gpu}%` : ""}`);

const over = (name, c) => { for (const x of tooMuch(c)) { console.log(`TOO MUCH ${name}: ${x}`); process.exitCode = 1; } };

if (a[0] === "--only-read") {
  const c = await cost(+opt("secs", 20));
  line("as it stands", c);
  over("as it stands", c);
  console.log(JSON.stringify(c, null, 1));
  process.exit();
}
const tab = (await (await fetch(`http://127.0.0.1:${a[0]}/json`)).json()).find((t) => t.type === "page" && t.url !== "about:blank");
const ws = new WebSocket(tab.webSocketDebuggerUrl);
await new Promise((r, j) => { ws.onopen = r; ws.onerror = j; });
let id = 0;
const wait = new Map();
ws.onmessage = (m) => { const d = JSON.parse(m.data); if (d.id) { wait.get(d.id)?.(d); wait.delete(d.id); } };
const call = (method, params = {}) => new Promise((r) => { const n = ++id; wait.set(n, r); ws.send(JSON.stringify({ id: n, method, params })); });
const ev = async (x) => (await call("Runtime.evaluate", { expression: x, awaitPromise: true, returnByValue: true })).result?.result?.value;
const go = (to) => ev(`(() => { const e = Object.assign(document.createElement("a"), { href: ${JSON.stringify(to)} }); document.body.append(e); e.click(); e.remove(); })()`);

const WHEEL = ["/photos", "/notes", "/media/watch", "/media/read"];
const PAGES = ["/", "/calendar/week", "/plan", "/media/watch", "/media/read", "/media/lyrics", "/games", "/photos", "/photos/clips", "/people", "/notes", "/money", "/wellbeing/self-care", "/pc/apps", "/pc/activity", "/pc/cat", "/settings/wallpapers", "/settings/screensaver"];
const out = {}, size = await ev("({ w: innerWidth, h: innerHeight, dpr: devicePixelRatio })");
console.log(`window ${size.w} x ${size.h} at ${size.dpr}`);
for (const to of opt("only") ? opt("only").split(",") : PAGES) {
  await go(to); await sleep(7000);
  if ((await ev("location.pathname.replace(/(.)\\/$/, '$1')")) !== to) { console.log(`${to}: not opened`); continue; }
  const rest = await cost(5);
  let wheel;
  if (WHEEL.includes(to)) {
    let on = true;
    const turn = (async () => { for (let i = 0; on; i++) { await call("Input.dispatchMouseEvent", { type: "mouseWheel", x: size.w * 0.6, y: size.h * 0.6, deltaX: 0, deltaY: i % 120 < 80 ? 120 : -160 }); await sleep(40); } })();
    wheel = await cost(5); on = false; await turn;
  }
  out[to] = { rest, wheel };
  line(to, rest, wheel);
  over(to, rest);
}
await go("/"); await sleep(5000);
line("/ after all pages", (out.end = await cost(5)));
over("/ after all pages", out.end);
if (opt("json")) fs.writeFileSync(opt("json"), JSON.stringify({ size, out }, null, 1));
process.exit();
