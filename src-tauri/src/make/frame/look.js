// The look at a tool before the app says that it is done. It runs only in a second frame that nobody sees, 360 px wide, on a page
// that keeps nothing. Each point is something that was done here just now: what did not run is not said.
(() => {
  document.currentScript.remove();
  const app = window.top, say = (m) => app.postMessage({ tool: "look", ...m }, "*");
  const rest = (ms) => new Promise((r) => setTimeout(r, ms));
  let faults = [];
  addEventListener("error", (e) => { if (e.message && !/^ResizeObserver loop/.test(e.message)) faults.push(e.message); }, true);
  addEventListener("unhandledrejection", (e) => faults.push(String(e.reason?.message ?? e.reason)));
  const took = () => { const f = [...new Set(faults)]; faults = []; return f; };
  const seen = (e) => e.isConnected && !e.disabled && e.getClientRects().length > 0 && getComputedStyle(e).visibility !== "hidden";
  const all = (sel) => [...document.querySelectorAll(sel)].filter(seen);
  const name = (e) => (e.getAttribute("aria-label") || e.labels?.[0]?.textContent || e.textContent || e.placeholder || e.title || e.value || e.id || e.tagName).trim().replace(/\s+/g, " ").slice(0, 40);
  const FIELDS = "input:not([type=button]):not([type=submit]):not([type=reset]):not([type=image]):not([type=hidden]):not([type=file]), textarea, select";
  const BUTTONS = "button, input[type=button], input[type=submit], [role=button]";
  const TEXT = /^(text|search|number|email|tel|url|password|date|time|month|week|datetime-local|textarea)$/;

  const type = (e, v) => {
    if (!TEXT.test(e.type)) return;
    try { e.value = v; } catch { return; }
    e.dispatchEvent(new Event("input", { bubbles: true })); e.dispatchEvent(new Event("change", { bubbles: true }));
  };
  const WORD = { number: "12", date: "2026-03-14", time: "09:30", month: "2026-03", week: "2026-W11", "datetime-local": "2026-03-14T09:30", email: "a@b.example", tel: "0123", url: "https://a.example" };
  // Each button once. 30 at most, so a keyboard of 200 keys does not take a minute.
  const press = async () => {
    const wrong = [], done = new Set();
    for (const b of all(BUTTONS)) {
      if (done.size >= 30 || !seen(b)) continue;
      done.add(b);
      say({ step: `pressing "${name(b)}"` });
      b.click(); await rest(20);
      for (const f of took()) wrong.push(`after pressing "${name(b)}": ${f}`);
    }
    return { wrong, count: done.size };
  };

  // The contrast of the words, by the colours that the engine worked out.
  const dot = Object.assign(document.createElement("canvas"), { width: 1, height: 1 }).getContext("2d", { willReadFrequently: true });
  const over = (stack) => { dot.clearRect(0, 0, 1, 1); for (const c of stack) { dot.fillStyle = c; dot.fillRect(0, 0, 1, 1); } return [...dot.getImageData(0, 0, 1, 1).data]; };
  const light = ([r, g, b]) => [r, g, b].map((v) => v / 255).map((v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4)).reduce((s, v, i) => s + v * [0.2126, 0.7152, 0.0722][i], 0);
  const pale = () => {
    const bad = [];
    for (const e of document.body.querySelectorAll("*")) {
      if (bad.length >= 3) break;
      if (![...e.childNodes].some((n) => n.nodeType === 3 && n.data.trim()) || /^(SCRIPT|STYLE|OPTION)$/.test(e.tagName) || !seen(e) || e.closest(":disabled, [aria-disabled=true]")) continue;
      const under = [];
      let picture = false;
      for (let n = e; n; n = n.parentElement) { const s = getComputedStyle(n); under.unshift(s.backgroundColor); picture ||= s.backgroundImage !== "none" || s.opacity !== "1"; }
      if (picture) continue; // not to be judged by its colours alone
      const ground = [getComputedStyle(document.documentElement).colorScheme.includes("dark") ? "#121212" : "#fff", ...under];
      const [a, b] = [light(over([...ground, getComputedStyle(e).color])), light(over(ground))].sort((x, y) => y - x);
      const c = (a + 0.05) / (b + 0.05);
      if (c < 3) bad.push(`the words "${name(e)}" are hard to read, contrast ${c.toFixed(1)} to 1`);
    }
    return bad;
  };

  // This script stands before first.js, which lets no word of the app through to what comes after it.
  let turned = () => {}, begun = false;
  addEventListener("message", (e) => {
    if (e.source !== app) return;
    if (e.data?.tool === "theme") turned();
    if (e.data?.tool === "begin" && !begun) { begun = true; e.stopImmediatePropagation(); go(); }
  }, true);
  const go = async () => {
    const points = [], bad = [];
    // `id`: one of the points in src/lib/make/door.ts, which holds the words. The app never shows words that came out of here as its own.
    const point = (wrong, id, n = 0) => { if (wrong.length) bad.push(...wrong); else points.push({ id, n }); };
    say({ step: "opening" });
    await rest(300);
    const text = document.body.innerText.trim();
    point([...took().map((f) => `on opening: ${f}`), ...(text || all(FIELDS + "," + BUTTONS + ", canvas, svg, img").length ? [] : ["the page is empty"])], "opens");

    const fields = all(FIELDS).filter((f) => TEXT.test(f.type));
    if (fields.length) {
      say({ step: "emptying the fields" });
      for (const f of fields) type(f, "");
      await rest(30);
      const wrong = took().map((f) => `with empty fields: ${f}`);
      const pressed = await press();
      point([...wrong, ...pressed.wrong.map((w) => `with empty fields, ${w}`)], "empty");
    }
    const now = all(FIELDS);
    say({ step: "filling the fields" });
    for (const f of now) type(f, WORD[f.type] ?? "Apple");
    await rest(30);
    const wrong = took().map((f) => `with filled fields: ${f}`);
    const pressed = await press();
    if (pressed.count) point([...wrong, ...pressed.wrong], "press", pressed.count);
    else if (now.length) point(wrong, "filled");

    say({ step: "measuring" });
    const r = document.documentElement, wide = Math.max(r.scrollWidth, document.body.scrollWidth) - innerWidth;
    point(wide > 1 ? [`at 360 px wide the page scrolls sideways by ${wide} px`] : [], "fits");
    // What is pressed with a hand cursor and is no real button cannot be reached with Tab.
    const stuck = all("body *").filter((n) => getComputedStyle(n).cursor === "pointer" && getComputedStyle(n.parentElement).cursor !== "pointer" && !n.closest("button, a, input, select, textarea, label, summary, [tabindex]"));
    if (all(BUTTONS + "," + FIELDS).length) point(stuck.slice(0, 2).map((n) => `"${name(n)}" can be pressed but not reached with the keyboard`), "keys");
    say({ step: "changing to the other colours", other: true });
    const here = pale();
    await new Promise((r) => { turned = r; setTimeout(r, 1000); });
    await rest(60);
    point([...new Set([...here, ...pale().map((w) => `in the other colours, ${w}`)])], "read");
    const last = took().map((f) => `later: ${f}`);
    say({ done: true, points: last.length ? points.filter((p) => !/opens|empty|press|filled/.test(p.id)) : points, bad: [...bad, ...last].slice(0, 8) });
  };
})();
