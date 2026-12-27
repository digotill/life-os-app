// Serves a built app with the browser mock in it (VITE_MOCK=1 npx vite build), the sample files and the test pictures.
// Usage: node bench-serve.mjs <port> <build folder> <picture folder>
import http from "node:http"; import fs from "node:fs"; import path from "node:path"; import { fileURLToPath } from "node:url";
const [port, build, pics] = process.argv.slice(2);
const sample = path.join(path.dirname(fileURLToPath(import.meta.url)), "../../tests/sample");
const TYPES = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".json": "application/json", ".svg": "image/svg+xml", ".png": "image/png", ".jpg": "image/jpeg", ".woff2": "font/woff2", ".woff": "font/woff", ".mp4": "video/mp4" };
const under = (root, rel) => { const f = path.join(root, rel); return f.startsWith(path.resolve(root)) && fs.existsSync(f) && fs.statSync(f).isFile() ? f : ""; };
http.createServer((req, res) => {
  const p = decodeURIComponent(req.url.split("?")[0]);
  const file = p.startsWith("/bench/") ? under(pics, p.slice(7)) : p.startsWith("/tests/sample/") ? under(sample, p.slice(14)) : under(build, p) || under(build, "index.html");
  if (!file) { res.writeHead(404).end(); return; }
  res.writeHead(200, { "content-type": TYPES[path.extname(file).toLowerCase()] ?? "application/octet-stream" });
  fs.createReadStream(file).pipe(res);
}).listen(+port, "127.0.0.1", () => console.log(`http://127.0.0.1:${port}`));
