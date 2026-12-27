// @ts-nocheck A script of node, read by vite.config.js.
// The locked frame of a tool in the page server, for the hidden browser and the page tests: the same files and rules that
// src-tauri/src/make/frame.rs serves on http://tool.<key>.invalid. Here it is <key>.localhost while the pages stand on 127.0.0.1, so
// each tool has a foreign address of its own here too. Never part of a build.
import fs from "node:fs";
import { randomBytes } from "node:crypto";

const read = (n) => fs.readFileSync(new URL(`../../src-tauri/src/make/frame/${n}`, import.meta.url), "utf8");

/** What Rust sends for an address: its status, heads and page. `probe`: with the script that looks at the tool. */
export function answer(path, kept) {
  const rules = JSON.parse(read("rules.json"));
  const [, kind, key] = /^\/(s|t)\/([0-9a-f]{32})$/.exec(path) ?? [];
  const page = kept.get(key);
  if (!page) return { status: 404, heads: { "content-security-policy": rules.outer }, body: "" };
  const heads = { "content-type": "text/html; charset=utf-8", ...rules.heads, ...(kind === "s" ? rules.outerHeads : rules.toolHeads), "content-security-policy": kind === "s" ? rules.outer : `${rules.tool}; sandbox allow-scripts` };
  if (kind === "s") return { status: 200, heads, body: read("outer.html").replace("KEY", key) };
  return { status: 200, heads, body: `<!doctype html><meta charset="utf-8"><meta http-equiv="Content-Security-Policy" content="${rules.tool}">${page.probe ? `<script>${read("look.js")}</script>` : ""}<script>${read("first.js")}</script>${page.html}` };
}

export default function toolFrame() {
  const kept = new Map();
  return {
    name: "tool-frame", apply: "serve",
    configureServer(server) {
      server.middlewares.use("/__tool", (req, res) => {
        if (req.method === "POST") {
          let t = ""; req.on("data", (d) => (t += d)).on("end", () => {
            const key = randomBytes(16).toString("hex");
            kept.set(key, JSON.parse(t)); if (kept.size > 40) kept.delete(kept.keys().next().value);
            res.end(`http://${key}.localhost:${server.config.server.port}/__tool/s/${key}`);
          });
          return;
        }
        const a = answer(req.url, kept);
        res.writeHead(a.status, a.heads); res.end(a.body);
      });
    },
  };
}
