// One page on which the user looks once whether the faces and the photo groups are right, and marks what is wrong.
//   node scripts/dev/look/serve.mjs <folder> [port]
// The folder has faces.json, things.json or both: { kind, groups: [{ id, title, photos: [{ id, file }] }], pairs?: [{ id, a: [file], b: [file] }] }.
// `file` is the name of a small copy inside the folder. The marks go to marks.json there, and count.mjs prints them as numbers.
// It answers this computer only (127.0.0.1), and nothing on the page asks the internet.
import fs from "node:fs";
import http from "node:http";
import path from "node:path";
import { fileURLToPath } from "node:url";

/** What the user sees, faces first. */
export const read = (dir) => ["faces", "things"].flatMap((k) => { const f = path.join(dir, `${k}.json`); return fs.existsSync(f) ? [{ ...JSON.parse(fs.readFileSync(f, "utf8")), kind: k }] : []; });

export function serve(dir, port = 0) {
  dir = fs.realpathSync(dir);
  const page = fs.readFileSync(fileURLToPath(new URL("./page.html", import.meta.url)));
  const marks = path.join(dir, "marks.json"), json = { "content-type": "application/json", "cache-control": "no-store" };
  const server = http.createServer((q, a) => {
    const here = `127.0.0.1:${server.address().port}`;
    // Another site that is open in the browser may not ask or write here.
    if (q.headers.host !== here || (q.headers.origin && q.headers.origin !== `http://${here}`)) return a.writeHead(403).end();
    const at = decodeURIComponent(new URL(q.url, "http://x").pathname);
    if (at === "/") return a.writeHead(200, { "content-type": "text/html; charset=utf-8", "content-security-policy": "default-src 'self' 'unsafe-inline'" }).end(page);
    if (at === "/groups") return a.writeHead(200, json).end(JSON.stringify({ sets: read(dir), marks: fs.existsSync(marks) ? JSON.parse(fs.readFileSync(marks, "utf8")) : {} }));
    if (at === "/marks" && q.method === "POST") {
      let b = "";
      q.on("data", (d) => { b += d; if (b.length > 2e6) q.destroy(); });
      return q.on("end", () => { try { const m = JSON.parse(b); fs.writeFileSync(`${marks}.part`, JSON.stringify(m)); fs.renameSync(`${marks}.part`, marks); a.writeHead(200, json).end("{}"); } catch { a.writeHead(400).end(); } });
    }
    const f = path.resolve(dir, `.${at.replace(/^\/pic/, "")}`);
    if (!at.startsWith("/pic/") || !f.startsWith(dir + path.sep) || !/\.(jpe?g|png|webp)$/i.test(f) || !fs.existsSync(f)) return a.writeHead(404).end();
    a.writeHead(200, { "content-type": /png$/i.test(f) ? "image/png" : /webp$/i.test(f) ? "image/webp" : "image/jpeg" }).end(fs.readFileSync(f));
  });
  return new Promise((r) => server.listen(port, "127.0.0.1", () => r({ server, url: `http://127.0.0.1:${server.address().port}/` })));
}

if (process.argv[1] && fs.realpathSync(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const { url } = await serve(process.argv[2], +(process.argv[3] ?? 0));
  console.log(url);
}
