// Dev only: the answers of shopping.rs in memory, for mock.ts. It cleans and refuses as the Rust does.
type A = Record<string, any>;
type Tools = {
  D: (k: number) => string; L: () => number;
  /** puts something in the made-up bin and gives its key */ keep: (file: string, what: string, back: () => void) => string;
  restore: (kept: string) => unknown;
  groceries: () => A[]; setGroceries: (list: A[]) => void;
  /** a bought piece goes to the closet; the function takes it out again */ piece: (name: string, kind: string, photo: string) => () => void;
  setting: (key: string) => any;
  /** why there is no answer, if there is none */ noClaude: () => string | undefined;
  /** what hangs in the closet */ have: () => string[];
};

export function shoppingMock({ D, L, keep, restore, groceries, setGroceries, piece, setting, noClaude, have }: Tools): Record<string, (a: A) => unknown> {
  const CHANGED = "The file changed. Reload and try again.";
  const clean = (s = "") => String(s).split(/\s+/).join(" ").replace(/·/g, "-").trim();
  const line = (t: A) => `- [${t.state ? "x" : " "}] ${[t.name, t.price, t.link, t.photo && `photo ${t.photo}`, t.added && `added ${t.added}`, t.on && `${t.state === "let" ? "let go" : "got"} ${t.on}`, t.why && `why: ${t.why}`, t.kind && `kind: ${t.kind}`].filter(Boolean).join(" · ")}`;
  const make = (t: A): A => { const x: A = { line: L(), price: "", link: "", photo: "", added: "", state: "", on: "", why: "", kind: "", more: [], ...t }; x.raw = line(x); return x; };
  const photos: Record<string, string> = {};
  const albums: A[] = [
    { name: "Clothes", role: "clothes", things: [
      make({ name: "Linen dress", price: "£45", link: "https://shop.example/linen-dress", photo: "Linen dress.jpg", added: D(-3), why: "the wedding in June", kind: "Dresses" }),
      make({ name: "Leather tote", price: "£120", link: "https://bags.example/tote", photo: "Leather tote.jpg", added: D(-34) }),
      make({ name: "Rain boots", price: "£59", added: D(-1) }),
      make({ name: "Grey hoodie", photo: "Hoodie.jpg", price: "£30", added: D(-60), state: "got", on: D(-21) }),
    ] },
    { name: "Accessories", role: "", things: [make({ name: "Silver hoops", price: "£18", photo: "Silver hoops.jpg", added: D(-2) }), make({ name: "Umbrella", added: D(-9) })] },
    { name: "Tech", role: "", things: [
      make({ name: "Headphones", price: "£80", link: "https://sound.example/headphones", photo: "Headphones.jpg", added: D(-6), why: "calls in a loud house" }),
      make({ name: "Phone stand", price: "£12", link: "https://shop.example/stand", photo: "Phone stand.jpg", added: D(0) }),
      make({ name: "Mechanical keyboard with quiet keys and a wrist rest", price: "£129", photo: "Keyboard.jpg", added: D(-31) }),
      make({ name: "Laptop sleeve", price: "R$120", added: D(-4) }),
      make({ name: "USB-C cable", price: "£9", added: D(-44), state: "got", on: D(-40) }),
      make({ name: "Smart watch", price: "£219", added: D(-52), state: "let", on: D(-20) }),
    ] },
    { name: "Groceries", role: "groceries", things: [] },
  ];
  const loose: A[] = [];
  const same = (a: string, b: string) => a.trim().toLowerCase() === b.trim().toLowerCase();
  const album = (name: string) => albums.find((a) => same(a.name, name));
  const list = (name: string): A[] => {
    if (!name) return loose;
    const a = album(name);
    if (!a) throw "That album is not there any more. Reload.";
    if (a.role === "groceries") throw `${a.name} has a list of its own`;
    return a.things;
  };
  const lists = () => [loose, ...albums.map((a) => a.things)];
  const find = (a: A) => { const l = lists().find((l) => l.some((x: A) => x.raw === a.raw)), t = l?.find((x: A) => x.line === a.line && x.raw === a.raw) ?? l?.find((x: A) => x.raw === a.raw); if (!l || !t) throw CHANGED; return { l, t }; };
  const host = (link: string) => { try { return new URL(link).hostname.replace(/^www\./, ""); } catch { return ""; } };
  const seen = (t: A): A => {
    const open = !t.state && t.added, days = open ? Math.max(0, Math.round((Date.parse(D(0)) - Date.parse(t.added)) / 864e5)) : null;
    return { ...t, more: [...t.more], days, unnamed: (!!t.link && t.name === host(t.link)) || (!!t.photo && t.name === "Picture") };
  };
  const typed = (x: A) => {
    let link = clean(x.link);
    if (link && !/^https?:\/\//i.test(link)) link = `https://${link}`;
    const p = clean(x.price), m = /^(£|€|R\$|\$)?\s*(\d[\d.,]*)\s*([a-z]{3})?$/i.exec(p);
    if (p && !m) throw "Type the price as a number, such as £45";
    const n = m ? Number(m[2].replace(/[.,](?=\d{1,2}$)/, "p").replace(/[.,]/g, "").replace("p", ".")) : 0;
    const price = !m ? "" : m[3] ? `${n} ${m[3].toUpperCase()}` : `${m[1] ?? "£"}${Number.isInteger(n) ? n : n.toFixed(2)}`;
    const photo = clean(x.photo), name = clean(x.name) || host(link) || (photo ? "Picture" : "");
    if (!name) throw "Give it a name";
    return { name, price, link, photo, why: clean(x.why), kind: clean(x.kind) };
  };
  const pause = (ms: number) => new Promise((r) => setTimeout(r, ms));
  const named = (name: string, but = "") => { const n = clean(name); if (!n) throw "Give the album a name"; if (album(n) && !same(n, but)) throw `There is an album ${n} already`; return n; };
  const ungot = new Map<string, () => void>();
  const copy = <T>(v: T): T => structuredClone(v);

  return {
    shopping: () => copy({ loose: loose.map(seen), albums: albums.map((a) => ({ ...a, things: a.things.map(seen), open: a.role === "groceries" ? groceries().filter((g) => !g.done).length : 0 })), note: "" }),
    shopping_add: (a) => {
      const to = list(a.album), t = make({ ...typed(a.thing), added: D(0) });
      for (const [name, l] of [["", loose], ...albums.map((x) => [x.name, x.things])] as [string, A[]][]) {
        const old = l.find((x) => !x.state && (t.link ? x.link === t.link : !t.photo && same(x.name, t.name)));
        if (old) return { line: old.line, raw: old.raw, name: old.name, album: name, again: true };
      }
      to.unshift(t);
      return { line: t.line, raw: t.raw, name: t.name, album: a.album, again: false };
    },
    shopping_set: (a) => { const { t } = find(a); Object.assign(t, typed(a.thing)); return (t.raw = line(t)); },
    shopping_move: (a) => {
      const { l, t } = find(a), to = list(a.to);
      l.splice(l.indexOf(t), 1);
      const over = a.above ? to.findIndex((x) => x.raw === a.above[1]) : -1, end = to.findLastIndex((x) => !x.state) + 1;
      if (a.above && over < 0) { l.push(t); throw CHANGED; }
      to.splice(over < 0 ? end : over, 0, t);
    },
    shopping_remove: (a) => { const { l, t } = find(a), i = l.indexOf(t); l.splice(i, 1); return keep("shopping.md", t.name, () => { l.splice(i, 0, t); if (a.groceries) setGroceries(groceries().filter((g) => !a.groceries.some((x: A) => x.aisle === g.aisle && x.text === g.text))); }); },
    // A link with "no-answer" is a shop that refuses, all others sell the same lamp.
    shopping_read_link: async (a) => {
      await pause(700);
      const { t } = find(a);
      if (/no-answer/.test(t.link)) throw "The shop did not answer";
      if (seen(t).unnamed) t.name = "Desk lamp";
      t.price ||= "£35"; t.photo ||= "Desk lamp.jpg";
      return (t.raw = line(t));
    },
    shopping_got: (a) => {
      const { l, t } = find(a), clothes = albums.find((x) => x.things === l)?.role === "clothes";
      if (t.state) throw CHANGED;
      Object.assign(t, { state: "got", on: D(0) });
      t.raw = line(t);
      if (clothes) ungot.set(t.raw, piece(t.name, a.kind, t.photo));
      return { now: t.raw, piece: clothes ? `- ${t.name} [${a.kind}]` : "", photo: "" };
    },
    shopping_ungot: (a) => { const { t } = find({ line: a.line, raw: a.got.now }); ungot.get(a.got.now)?.(); Object.assign(t, { state: "", on: "", raw: a.was }); },
    shopping_let_go: (a) => { const { t } = find(a); if (t.state) throw CHANGED; Object.assign(t, { state: "let", on: D(0) }); return (t.raw = line(t)); },
    shopping_back: (a) => { const { t } = find({ line: a.line, raw: a.now }); Object.assign(t, { state: "", on: "", raw: a.was }); },
    shopping_album_add: (a) => { const name = named(a.name); albums.push({ name, role: "", things: [] }); return name; },
    shopping_album_rename: (a) => { const x = album(a.name); if (!x) throw "That album is not there any more. Reload."; return (x.name = named(a.to, a.name)); },
    shopping_album_move: (a) => { const i = albums.findIndex((x) => same(x.name, a.name)), [x] = albums.splice(i, 1), to = a.above ? albums.findIndex((y) => same(y.name, a.above)) : -1; albums.splice(to < 0 ? albums.length : to, 0, x); },
    shopping_album_remove: (a) => {
      const i = albums.findIndex((x) => same(x.name, a.name)), was = albums[i], old = groceries(), all = [...was.things];
      const to = a.to ? list(a.to) : undefined, moved = was.role === "groceries" ? old.filter((g) => !g.done).map((g) => make({ name: g.text, added: D(0) })) : all;
      if (to) to.push(...moved);
      if (was.role === "groceries") setGroceries([]);
      albums.splice(i, 1);
      return { key: keep("shopping.md", was.name, () => { albums.splice(i, 0, was); was.things = all; if (was.role === "groceries") setGroceries(old); if (to) for (const t of moved) to.splice(to.indexOf(t), 1); }), groceries: "", to: a.to, moved: [], name: was.name };
    },
    shopping_album_back: async (a) => { await restore(a.away.key); },
    shopping_photo_add: (a) => { photos[a.name] = a.data; return a.name; },
    shopping_photo: (a) => {
      if (photos[a.file]) return `data:image/webp;base64,${photos[a.file]}`;
      const h = [...String(a.file)].reduce((n, c) => (n * 31 + c.charCodeAt(0)) % 360, 7);
      return `data:image/svg+xml,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" width="400" height="400"><defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="hsl(${h} 32% 86%)"/><stop offset="1" stop-color="hsl(${(h + 40) % 360} 30% 66%)"/></linearGradient></defs><rect width="400" height="400" fill="url(#g)"/><circle cx="200" cy="205" r="92" fill="hsl(${h} 26% 44%)"/><circle cx="172" cy="176" r="30" fill="hsl(${h} 30% 62%)"/></svg>`)}`;
    },
    // localStorage "mock.help": "slow" waits half a minute, "fail" gives no answer, "none" picks nothing.
    shopping_facts: (a) => facts(find(a).t),
    shopping_regret: (a) => regret(find(a).t, false),
    shopping_regret_picture: (a) => {
      if (!String(a.picture).startsWith("data:image/jpeg;base64,")) throw "This picture cannot be sent. Copy it again and paste it.";
      return regret(find(a).t, true);
    },
    shopping_next: async () => {
      const all = [["", loose] as [string, A[]], ...albums.map((x) => [x.name, x.things] as [string, A[]])].flatMap(([album, l]) => l.map(seen).filter((t) => !t.state && !t.unnamed).map((t) => ({ album, t })))
        .sort((x, y) => Number(!x.t.why) - Number(!y.t.why) || (y.t.days ?? 1e9) - (x.t.days ?? 1e9));
      const pick = ({ album, t }: A, why: string) => ({ line: t.line, raw: t.raw, name: t.name, album, why });
      const note = await asked(1200);
      if (note) return { picks: all.slice(0, 3).map((x) => pick(x, facts(x.t).filter((f) => !/did not write|this month/.test(f)).slice(0, 2).join(" "))), claude: false, note };
      if (help() === "none") return { picks: [], claude: true, note: "" };
      const says = ["You need it for work most days.", "You type all day, and it is on the list for a while.", "It is cheap, and nothing you have does the same."];
      return { picks: all.slice(0, 3).map((x, i) => pick(x, says[i])), claude: true, note: "" };
    },
  };

  function help() { return localStorage.getItem("mock.help"); }
  async function asked(ms: number): Promise<string> {
    if (setting("shopping_claude") === false) return "Shopping does not ask Claude. The switch is on the page of Jarvis.";
    const none = noClaude();
    if (none) return none;
    await pause(help() === "slow" ? 30_000 : ms);
    return help() === "fail" ? "Claude cannot be reached. Look at your internet." : "";
  }
  function facts(x: A): string[] {
    const t = seen(x), n = (k: number) => `${k} ${k === 1 ? "day" : "days"}`, last = (s: string) => s.toLowerCase().split(" ").at(-1);
    return [
      t.days === null ? "" : `${t.days ? `On the list for ${n(t.days)}` : "On the list since today"}.`,
      /^£/.test(t.price) ? (Number(t.price.slice(1)) > 100 ? "It takes more than half of what is left this month." : "There is room for it this month.") : "",
      ...[have().filter((p) => last(p) === last(t.name)).slice(0, 8).join(", ")].filter(Boolean).map((p) => `You have: ${p}.`),
      t.why ? `You wrote: ${t.why}.` : "You did not write why you want it.",
    ].filter(Boolean);
  }
  async function regret(t: A, picture: boolean) {
    const note = await asked(1200), none = { say: "", pro: [], con: [], yes_if: "", facts: facts(t), note };
    if (note) return none;
    return { ...none, say: !t.why ? "Wait" : /£(1[0-9]{2}|2)/.test(t.price) ? "Leave it" : "Buy",
      pro: [picture ? "The one in your picture looks solid and folds flat." : "It does something that nothing you have does.", "You would use it most days, not once a year."],
      con: ["You have not held one in a shop yet.", "A cheaper one may do the same for calls."], yes_if: "your old one is worn out" };
  }
}
