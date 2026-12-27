// On a paired phone only (src/lib/link/door.ts): keeps the app and its small pictures, so it opens while the
// laptop is away, and catches what Android shares to Life OS. Commands and their answers do not pass here.
const APP = "life-app", PICS = "life-pics", SHARED = "life-shared";
const PICS_MAX = 400, PIC_MAX = 1.5 * 1024 * 1024;

self.addEventListener("install", (e) => { self.skipWaiting(); e.waitUntil(fill().catch(() => {})); });
self.addEventListener("activate", (e) => e.waitUntil(self.clients.claim()));
self.addEventListener("message", (e) => { if (e.data === "fill") e.waitUntil(Promise.allSettled([fill(), sweep()])); });

/** Keeps every file of the app as the laptop has it now, and lets the old ones go. */
async function fill() {
  const res = await fetch("/assets.json", { cache: "no-store" });
  if (!res.ok) return;
  const { v, files } = await res.json();
  const app = await caches.open(APP);
  if ((await (await app.match("/kept-version"))?.text()) === v) return;
  let whole = true;
  for (const f of files) {
    if (f.startsWith("/_app/immutable/") && (await app.match(f))) continue;
    const r = await fetch(f, { cache: "no-store" }).catch(() => null);
    if (r?.ok) await app.put(f, r);
    else whole = false;
  }
  if (!whole) return; // the old files stay until every new one is here
  const now = new Set(files);
  for (const r of await app.keys()) if (!now.has(new URL(r.url).pathname)) await app.delete(r);
  await app.put("/kept-version", new Response(v));
}

/** A photo moved to the private folder on the laptop is not kept here either. */
async function sweep() {
  const pics = await caches.open(PICS), kept = (await pics.keys()).map((r) => new URL(r.url).pathname);
  if (!kept.length) return;
  const res = await fetch("/gone", { method: "POST", headers: { "Content-Type": "application/json", "X-LifeOS": "1" }, body: JSON.stringify(kept) });
  if (!res.ok) return;
  for (const p of await res.json()) await pics.delete(p);
}

async function page(request) {
  const app = await caches.open(APP);
  try {
    const res = await fetch(request, { signal: AbortSignal.timeout(4000) });
    if (res.status >= 502) throw 0; // Tailscale answers, Life OS does not
    if (res.headers.get("X-LifeOS-App")) await app.put("/index.html", res.clone()); // never the pairing page
    return res;
  } catch {
    return (await app.match("/index.html")) ?? new Response("The laptop is away.", { status: 503, headers: { "Content-Type": "text/plain" } });
  }
}

async function picture(e) {
  const pics = await caches.open(PICS), kept = await pics.match(e.request);
  const fresh = fetch(e.request).then(async (res) => {
    if (res.status === 200 && /^image\//.test(res.headers.get("Content-Type") ?? "") && Number(res.headers.get("Content-Length")) <= PIC_MAX) {
      await pics.put(e.request, res.clone());
      const all = await pics.keys();
      for (const old of all.slice(0, Math.max(0, all.length - PICS_MAX))) await pics.delete(old);
    } else if (res.status === 404 || res.status === 401) await pics.delete(e.request);
    return res;
  });
  if (!kept) return fresh;
  e.waitUntil(fresh.catch(() => {}));
  return kept;
}

/** Stored only on the phone. Life OS asks before anything is added. */
async function shared(request) {
  const form = await request.formData();
  const text = (k) => String(form.get(k) ?? "");
  const files = form.getAll("files").filter((f) => f instanceof File && f.size);
  const at = `/shared/${crypto.randomUUID()}`, box = await caches.open(SHARED);
  for (const [i, f] of files.entries()) await box.put(`${at}/${i}`, new Response(f, { headers: { "Content-Type": f.type } }));
  await box.put(`${at}/meta`, new Response(JSON.stringify({ title: text("title"), text: text("text"), url: text("url"), files: files.map((f) => ({ name: f.name, modified: f.lastModified })) })));
  return Response.redirect("/?shared=1", 303);
}

self.addEventListener("fetch", (e) => {
  const { request } = e, url = new URL(request.url);
  if (url.origin !== location.origin) return;
  if (request.method === "POST" && url.pathname === "/share") return e.respondWith(shared(request));
  if (request.method !== "GET") return;
  if (request.mode === "navigate") return e.respondWith(page(request));
  if (url.pathname.startsWith("/file/")) {
    if (request.destination === "image" && !request.headers.has("range")) e.respondWith(picture(e));
    return;
  }
  if (["/events", "/who", "/assets.json"].includes(url.pathname)) return;
  e.respondWith(caches.open(APP).then((app) => app.match(request)).then((kept) => kept ?? fetch(request)));
});
