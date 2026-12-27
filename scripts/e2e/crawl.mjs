// Clicks every button, link and select of a page in turn and reports the dead ones: no change on screen, on disk or in the URL.
// Usage: E2E_PORT=9355 node crawl.mjs <data folder (the OneDrive copy)> <path> [path ...]
import fs from "node:fs";
import path from "node:path";
import { connect, HELPERS, testData } from "./cdp.mjs";

const ROOT = path.join(testData(process.argv[2]), "01_Personal", "Life OS");
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const SAMPLE = path.join(path.dirname(new URL(import.meta.url).pathname.slice(1)), "..", "..", "tests", "sample", "01_Personal", "Life OS");
const reset = () => { fs.rmSync(ROOT, { recursive: true, force: true }); fs.cpSync(SAMPLE, ROOT, { recursive: true }); }; // every click starts from the same files
const disk = (d = ROOT) => fs.readdirSync(d, { withFileTypes: true }).map((e) => e.isDirectory() ? disk(path.join(d, e.name)) : e.name + fs.statSync(path.join(d, e.name)).mtimeMs).join("|");
const { ev, errors } = await connect();
await ev(HELPERS);
const ensure = async () => { if ((await ev("typeof T")) !== "object") { console.log("  (window reloaded)"); await sleep(800); await ev(HELPERS); } }; // a click that reloads the window drops the helpers
const LIST = `(() => [...document.querySelectorAll("main button, main a[href], main select, main summary, main [role=button], main [role=checkbox], main [role=tab]")]
  .filter((e) => T.vis(e) && !e.disabled && !e.closest("[inert]")).map((e, i) => i + " " + T.label(e).slice(0, 40) + " <" + e.tagName.toLowerCase() + ">")
)()`;
for (const p of process.argv.slice(3)) {
  await ensure(); reset(); await ev(`T.go("/")`); await sleep(500); await ev(`T.go(${JSON.stringify(p)})`); await sleep(1500);
  const list = await ev(LIST);
  const seen = {}; // the same kind of button (every "Done: <job>") is tried twice, not for every row
  for (let i = 0; i < list.length; i++) {
    const kind = list[i].replace(/^\d+ /, "").split(/[ :,]/).slice(0, 2).join(" ") + list[i].slice(-4);
    if ((seen[kind] = (seen[kind] ?? 0) + 1) > 2) continue;
    await ensure(); reset(); await ev(`T.go("/")`); await sleep(400); await ev(`T.go(${JSON.stringify(p)})`); await sleep(700);
    const before = { text: await ev("T.text()"), url: await ev("location.pathname"), disk: disk() };
    errors.length = 0;
    const r = await ev(`(async () => { const e = [...document.querySelectorAll("main button, main a[href], main select, main summary, main [role=button], main [role=checkbox], main [role=tab]")].filter((e) => T.vis(e) && !e.disabled && !e.closest("[inert]"))[${i}];
      if (!e) return "gone"; e.scrollIntoView({ block: "center" }); await T.sleep(50);
      if (e.tagName === "SELECT") { const o = [...e.options].find((o) => o.value && o.value !== e.value); if (!o) return "no option"; T.fill(e, null, o.value); } else e.click();
      await T.sleep(600); return "ok"; })()`);
    await ensure();
    const after = { text: await ev("T.text()"), url: await ev("location.pathname"), disk: disk(), problem: await ev("T.problem()"), open: await ev(`T.all("[role=dialog],dialog[open],form,.pop,.menu").length`) };
    const changed = after.text !== before.text || after.url !== before.url || after.disk !== before.disk;
    const tag = r !== "ok" ? r : !changed ? "DEAD?" : after.url !== before.url ? "nav" : after.disk !== before.disk ? "disk" : "screen";
    console.log(p, list[i], "=>", tag, after.problem ? "PROBLEM: " + after.problem : "", errors.length ? "ERR: " + [...new Set(errors)].join("; ") : "");
  }
}
process.exit(0);
