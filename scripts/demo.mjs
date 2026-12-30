// @ts-nocheck
// The demo of the website: the pages of the app with the made-up data of src/lib/dev/mock.ts, as plain files that work in any folder of any site.
//   node scripts/demo.mjs <out folder>      makes <out>/index.html (the bar and the frame) and <out>/app.html (the app)
//   DEMO_ONE=1 before it: one script instead of some hundred, for a place that counts files
// The app thinks that it stands at "/", so its links stay as they are: the first lines of app.html set the address, and keep where the files lie.
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

/** For the build (vite.config.js): files are asked for beside app.html, and a fresh start goes back to app.html. */
export const relative = (file) => file.replace(/^[^]*?(?=<style|$(?![^]))/, words); // the build finds what stands in a style by itself
const words = (code) => code
  .replace(/(["'`(])\/(wall|grain|dither|gym|theory|cat)(?=[/."])/g, "$1./$2")
  .replaceAll('"/tests/sample/"', '(globalThis.__here + "tests/sample/")')
  .replace(/\blocation\.(?:reload\(\)|replace\("\/"\))/g, "globalThis.__again()");
export const anywhere = () => ({ name: "demo", enforce: /** @type {const} */ ("pre"), transform: (code, id) => (/[\\/]src[\\/].*\.(ts|svelte)(\?|$)/.test(id) && !id.includes("type=style") ? { code: relative(code), map: null } : null) });

/** Runs before all else. What the visitor changes lies in this tab only, so nothing of an earlier visit comes back. */
function START() {
  const here = new URL(".", location.href).href, base = document.createElement("base");
  base.href = here;
  document.head.append(base);
  let kept;
  try { kept = sessionStorage; kept.getItem("x"); } catch { const m = {}; kept = { getItem: (k) => m[k] ?? null, setItem: (k, v) => { m[k] = String(v); }, removeItem: (k) => { delete m[k]; }, clear() { for (const k in m) delete m[k]; } }; }
  Object.defineProperty(window, "localStorage", { value: kept, configurable: true });
  if (!kept.getItem("prefs") && !kept.getItem("mock.new")) {
    kept.setItem("prefs", JSON.stringify({ user_name: "Alex", glass: true, glass_kind: "frosted", background: "black-cliff" }));
    kept.setItem("start.seen", "1");
  }
  window.__here = here;
  window.__again = () => location.replace(here + "app.html");
  history.replaceState(null, "", "/");
}

const BAR = `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Life OS demo</title>
<style>
html, body { height: 100%; margin: 0; }
body { display: flex; flex-direction: column; background: #2a1a1d; color: #f8e9dc; font: 15px/1.3 system-ui, sans-serif; }
nav { display: flex; align-items: center; gap: 6px; padding: 0 8px 0 16px; min-height: 48px; }
p { flex: 1; min-width: 0; margin: 0; }
button { min-height: 44px; padding: 0 14px; border: 0; border-radius: 22px; background: none; color: #f4c6cf; font: inherit; font-weight: 600; cursor: pointer; white-space: nowrap; }
button:hover { background: #ffffff14; } button:focus-visible { outline: 2px solid #f4c6cf; outline-offset: -3px; }
iframe { flex: 1; width: 100%; border: 0; background: #fdf3e7; }
@media (max-width: 720px) { .more { display: none; } nav { padding-left: 12px; gap: 0; } button { padding: 0 10px; } }
</style>
</head>
<body>
<nav>
  <p>Demo<span class="more"> with made-up data. What you change stays in this tab.</span></p>
  <button id="first">See the first start</button>
  <button id="over">Start over</button>
  <button id="full" class="more">Full screen</button>
</nav>
<iframe src="app.html" title="Life OS, the demo" allow="fullscreen; autoplay"></iframe>
<script>
const frame = document.querySelector("iframe"), on = (id, go) => document.getElementById(id).addEventListener("click", go);
const again = (first) => { try { sessionStorage.clear(); if (first) sessionStorage.setItem("mock.new", "1"); } catch {} frame.src = "app.html"; };
on("over", () => again(false));
on("first", () => again(true));
on("full", () => { if (document.fullscreenElement) document.exitFullscreen(); else document.documentElement.requestFullscreen?.().catch(() => {}); });
if (!document.fullscreenEnabled) document.getElementById("full").remove();
</script>
</body>
</html>
`;

/** The page of the build with its addresses beside it, and START in front. */
export const page = (html) => html.replace("<head>", () => `<head>\n    <script>(${START})();</script>`).replace(/\n.*rel="manifest".*/, "").replace(/(["'`])\/(_app\/|favicon)/g, "$1./$2");

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), ".."), out = path.resolve(process.argv[2] ?? "demo");
  if (fs.existsSync(out) && !fs.existsSync(path.join(out, "app.html"))) { console.error(`${out} is there already and holds no demo.`); process.exit(1); }
  execFileSync(process.execPath, [path.join(root, "node_modules/vite/bin/vite.js"), "build", "--logLevel", "error"], { cwd: root, stdio: "inherit", env: { ...process.env, VITE_MOCK: "1", VITE_DEMO: "1" } });
  const built = path.join(root, "build");
  fs.rmSync(out, { recursive: true, force: true });
  fs.cpSync(built, out, { recursive: true });
  for (const f of ["index.html", "manifest.webmanifest", "sw.js", "phone"]) fs.rmSync(path.join(out, f), { recursive: true, force: true });
  fs.writeFileSync(path.join(out, "app.html"), page(fs.readFileSync(path.join(built, "index.html"), "utf8")));
  fs.writeFileSync(path.join(out, "index.html"), BAR);
  fs.cpSync(path.join(root, "tests/sample"), path.join(out, "tests/sample"), { recursive: true, filter: (f) => fs.statSync(f).isDirectory() || /\.(jpe?g|png|webp|mp4|vtt)$/.test(f) });
  fs.cpSync(path.join(root, "scripts/demo-pictures"), path.join(out, "tests/sample"), { recursive: true }); // drawn pictures in the place of the coloured boxes
  for (const f of ["Screen Recordings/Screen Recording 2026-11-26 101112.mp4", "Clipchamp/Trip/Exports/Trip to the sea.mp4"]) { // the page server has none of these two
    fs.mkdirSync(path.dirname(path.join(out, "tests/sample/02_Files/Videos", f)), { recursive: true });
    fs.copyFileSync(path.join(out, "tests/sample/02_Files/Media/Movies/Tiny Film.mp4"), path.join(out, "tests/sample/02_Files/Videos", f));
  }
  fs.writeFileSync(path.join(out, ".nojekyll"), ""); // GitHub leaves out folders that begin with "_" without it
  fs.rmSync(built, { recursive: true }); // never taken into the app by mistake
}
