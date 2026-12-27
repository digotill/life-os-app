// The words of a PDF, each with its place on the page. Only what a bank statement needs: no pictures, no drawing. It reads the file as
// it is on the disk and sends it nowhere. A PDF is a list of objects; a page is a small program that puts letters somewhere.
// No Tauri or $lib imports, so node can test it.

/** One word: its left and right edge, its line (up is more) and the size of its letters, in points. */
export type Word = { page: number; x: number; x2: number; y: number; size: number; text: string };

type Dict = Map<string, Val>;
class Name { n: string; constructor(n: string) { this.n = n; } }
class Ref { to: number; constructor(to: number) { this.to = to; } }
class Stream { dict: Dict; raw: Uint8Array; id: number; gen: number; constructor(dict: Dict, raw: Uint8Array, id: number, gen: number) { [this.dict, this.raw, this.id, this.gen] = [dict, raw, id, gen]; } }
class Op { op: string; constructor(op: string) { this.op = op; } }
type Val = number | boolean | null | Uint8Array | Name | Ref | Stream | Op | Val[] | Dict;

const latin = new TextDecoder("latin1"), WHITE = " \t\r\n\f\0", ENDS = "()<>[]{}/%";
const concat = (parts: Uint8Array[]) => { const out = new Uint8Array(parts.reduce((n, p) => n + p.length, 0)); let at = 0; for (const p of parts) { out.set(p, at); at += p.length; } return out; };
const bytes = (s: string) => Uint8Array.from(s, (c) => c.charCodeAt(0));

/** Reads the values of a PDF one after the other: numbers, names, strings, lists, and words such as `obj` or `Tj`. */
class Reader {
  private b: Uint8Array;
  at: number;
  constructor(b: Uint8Array, at = 0) { this.b = b; this.at = at; }
  private c = (i = this.at) => (i < this.b.length ? String.fromCharCode(this.b[i]) : "");
  private skip() {
    for (;;) {
      const c = this.c();
      if (c && WHITE.includes(c)) this.at++;
      else if (c === "%") while (this.at < this.b.length && !"\r\n".includes(this.c())) this.at++;
      else return;
    }
  }
  /** undefined at the end. */
  next(): Val | undefined {
    this.skip();
    const c = this.c();
    if (!c) return undefined;
    if (c === "/") { this.at++; return new Name(this.word().replace(/#([0-9a-f]{2})/gi, (_, h) => String.fromCharCode(parseInt(h, 16)))); }
    if (c === "(") return this.string();
    if (c === "<" && this.c(this.at + 1) === "<") { this.at += 2; return this.dict(); }
    if (c === "<") { const from = ++this.at; while (this.at < this.b.length && this.c() !== ">") this.at++; const hex = latin.decode(this.b.subarray(from, this.at++)).replace(/[^0-9a-f]/gi, ""); return Uint8Array.from({ length: Math.ceil(hex.length / 2) }, (_, i) => parseInt(hex.slice(i * 2, i * 2 + 2).padEnd(2, "0"), 16)); }
    if (c === "[") { this.at++; return this.list("]"); }
    if ("]{})".includes(c)) { this.at++; return new Op(c); }
    if (c === ">") { this.at += this.c(this.at + 1) === ">" ? 2 : 1; return new Op(">>"); }
    const w = this.word();
    if (/^[-+]?(\d+\.?\d*|\.\d+)$/.test(w)) return this.ref(Number(w));
    if (/^[-+.\d]+$/.test(w)) return parseFloat(w.replace(/^-+/, "-")) || 0; // `--5` and `5.-3` of careless programs
    return w === "true" ? true : w === "false" ? false : w === "null" ? null : new Op(w);
  }
  private word() { const from = this.at; while (this.at < this.b.length && !WHITE.includes(this.c()) && !ENDS.includes(this.c())) this.at++; return latin.decode(this.b.subarray(from, this.at)); }
  /** `12 0 R` is a pointer to object 12. */
  private ref(n: number): Val {
    if (!Number.isInteger(n) || n < 0) return n;
    const m = /^\s+\d+\s+R(?![\w.])/.exec(latin.decode(this.b.subarray(this.at, this.at + 24)));
    if (!m) return n;
    this.at += m[0].length;
    return new Ref(n);
  }
  private list(end: string) { const out: Val[] = []; for (let v = this.next(); v !== undefined && !(v instanceof Op && v.op === end); v = this.next()) out.push(v); return out; }
  private dict(): Dict { const l = this.list(">>"), d: Dict = new Map(); for (let i = 0; i + 1 < l.length; i += 2) { const k = l[i]; if (k instanceof Name) d.set(k.n, l[i + 1]); } return d; }
  private string() {
    const out: number[] = [];
    let depth = 0;
    for (this.at++; this.at < this.b.length; this.at++) {
      const c = this.c();
      if (c === "(") depth++;
      if (c === ")" && depth-- === 0) { this.at++; break; }
      if (c !== "\\") { out.push(this.b[this.at]); continue; }
      const n = this.c(++this.at), oct = /^[0-7]{1,3}/.exec(latin.decode(this.b.subarray(this.at, this.at + 3)));
      if (oct) { out.push(parseInt(oct[0], 8) & 255); this.at += oct[0].length - 1; }
      else if (n === "\r" && this.c(this.at + 1) === "\n") this.at++;
      else if (n !== "\r" && n !== "\n") out.push("nrtbf".includes(n) ? "\n\r\t\b\f".charCodeAt("nrtbf".indexOf(n)) : n.charCodeAt(0));
    }
    return Uint8Array.from(out);
  }
  /** What stands between `stream` and `endstream`. A length that does not fit is not believed. */
  body(length: number) {
    if (this.c() === "\r") this.at++;
    if (this.c() === "\n") this.at++;
    const from = this.at, ends = (i: number) => /^\s*endstream/.test(latin.decode(this.b.subarray(i, i + 14)));
    let to = from + length;
    if (!(length >= 0) || !ends(to)) {
      to = find(this.b, "endstream", from);
      if (to < 0) to = this.b.length;
      if (this.c(to - 1) === "\n") to--;
      if (this.c(to - 1) === "\r") to--;
    }
    this.at = to;
    return this.b.subarray(from, to);
  }
}
function find(b: Uint8Array, word: string, from = 0) {
  const w = bytes(word);
  for (let i = b.indexOf(w[0], from); i >= 0; i = b.indexOf(w[0], i + 1)) if (w.every((c, k) => b[i + k] === c)) return i;
  return -1;
}

// ---------- packed and locked parts ----------

async function through(data: Uint8Array, kind: CompressionFormat) {
  return new Uint8Array(await new Response(new Blob([data as BlobPart]).stream().pipeThrough(new DecompressionStream(kind))).arrayBuffer());
}
/** Some files have a line break too many behind the packed part. */
const inflate = (d: Uint8Array) => through(d, "deflate").catch(() => through(d.subarray(0, d.findLastIndex((c) => c !== 10 && c !== 13) + 1), "deflate"));

function ascii85(d: Uint8Array) {
  const out: number[] = [];
  let n = 0, k = 0;
  const put = (many: number) => { for (let i = 0; i < many; i++) out.push(Math.floor(n / 256 ** (3 - i)) & 255); n = k = 0; };
  for (const c of d) {
    if (c === 126) break; // ~>
    if (c === 122 && !k) { out.push(0, 0, 0, 0); continue; }
    if (c < 33 || c > 117) continue;
    n = n * 85 + c - 33;
    if (++k === 5) put(4);
  }
  if (k) { const have = k; for (; k < 5; k++) n = n * 85 + 84; put(have - 1); }
  return Uint8Array.from(out);
}

function md5(d: Uint8Array) {
  const S = [7, 12, 17, 22, 5, 9, 14, 20, 4, 11, 16, 23, 6, 10, 15, 21], pad = new Uint8Array(((d.length + 8) >> 6 << 6) + 64), v = new DataView(pad.buffer);
  pad.set(d); pad[d.length] = 128; v.setUint32(pad.length - 8, d.length * 8, true);
  let [a0, b0, c0, d0] = [0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476];
  for (let at = 0; at < pad.length; at += 64) {
    let [a, b, c, e] = [a0, b0, c0, d0];
    for (let i = 0; i < 64; i++) {
      const r = i >> 4, f = r === 0 ? (b & c) | (~b & e) : r === 1 ? (e & b) | (~e & c) : r === 2 ? b ^ c ^ e : c ^ (b | ~e);
      const g = r === 0 ? i : r === 1 ? (5 * i + 1) % 16 : r === 2 ? (3 * i + 5) % 16 : (7 * i) % 16, s = S[r * 4 + (i % 4)];
      const x = (a + f + Math.floor(Math.abs(Math.sin(i + 1)) * 2 ** 32) + v.getUint32(at + g * 4, true)) | 0;
      [a, e, c, b] = [e, c, b, (b + ((x << s) | (x >>> (32 - s)))) | 0];
    }
    [a0, b0, c0, d0] = [(a0 + a) | 0, (b0 + b) | 0, (c0 + c) | 0, (d0 + e) | 0];
  }
  const out = new DataView(new ArrayBuffer(16));
  [a0, b0, c0, d0].forEach((n, i) => out.setInt32(i * 4, n, true));
  return new Uint8Array(out.buffer);
}

function rc4(key: Uint8Array, d: Uint8Array) {
  const s = Uint8Array.from({ length: 256 }, (_, i) => i);
  for (let i = 0, j = 0; i < 256; i++) { j = (j + s[i] + key[i % key.length]) & 255; [s[i], s[j]] = [s[j], s[i]]; }
  let i = 0, j = 0;
  return d.map((c) => { i = (i + 1) & 255; j = (j + s[i]) & 255; [s[i], s[j]] = [s[j], s[i]]; return c ^ s[(s[i] + s[j]) & 255]; });
}

const aes = (key: Uint8Array, use: "encrypt" | "decrypt") => crypto.subtle.importKey("raw", key as BufferSource, "AES-CBC", false, [use]);
const locked = async (key: Uint8Array, iv: Uint8Array, d: Uint8Array) => new Uint8Array(await crypto.subtle.encrypt({ name: "AES-CBC", iv: iv as BufferSource }, await aes(key, "encrypt"), d as BufferSource));
const opened = async (key: Uint8Array, iv: Uint8Array, d: Uint8Array) => new Uint8Array(await crypto.subtle.decrypt({ name: "AES-CBC", iv: iv as BufferSource }, await aes(key, "decrypt"), d as BufferSource));
const sha = async (bits: 256 | 384 | 512, d: Uint8Array) => new Uint8Array(await crypto.subtle.digest(`SHA-${bits}`, d as BufferSource));
const equal = (a: Uint8Array, b: Uint8Array) => a.length === b.length && a.every((c, i) => c === b[i]);

/** The hash of the newest kind of lock (ISO 32000-2, 2.B), for an empty password. `six`: with its many rounds. */
async function hash(salt: Uint8Array, six: boolean) {
  let k = await sha(256, salt);
  if (!six) return k;
  for (let i = 0; ; i++) {
    const e = (await locked(k.subarray(0, 16), k.subarray(16, 32), concat(Array(64).fill(k)))).slice(0, k.length * 64);
    k = await sha(([256, 384, 512] as const)[e.subarray(0, 16).reduce((a, c) => a + c, 0) % 3], e);
    if (i >= 63 && e[e.length - 1] <= i - 31) return k.slice(0, 32);
  }
}

export const LOCKED = "This PDF asks for a password. Open it, print it to a new PDF, and choose that one.";
const PAD = bytes("\x28\xBF\x4E\x5E\x4E\x75\x8A\x41\x64\x00\x4E\x56\xFF\xFA\x01\x08\x2E\x2E\x00\xB6\xD0\x68\x3E\x80\x2F\x0C\xA9\xFE\x64\x53\x69\x7A");

/** Many banks lock a statement against changes only: it opens without a password. Gives what opens one stream. */
async function unlock(e: Dict, id: Uint8Array): Promise<(s: Stream) => Promise<Uint8Array>> {
  const n = (k: string, or = 0) => { const v = e.get(k); return typeof v === "number" ? v : or; }, s = (k: string) => e.get(k) as Uint8Array;
  const V = n("V"), R = n("R");
  const cf = e.get("CF"), kind = e.get("StmF"), one = cf instanceof Map && kind instanceof Name ? cf.get(kind.n) : undefined;
  const method = V >= 4 ? (one instanceof Map && one.get("CFM") instanceof Name ? (one.get("CFM") as Name).n : "None") : "V2";
  let key: Uint8Array;
  if (R >= 5) {
    const U = s("U");
    if (!equal(await hash(U.subarray(32, 40), R > 5), U.subarray(0, 32))) throw LOCKED;
    const by = await hash(U.subarray(40, 48), R > 5), ue = s("UE").subarray(0, 32), none = new Uint8Array(16);
    key = await opened(by, none, concat([ue, await locked(by, ue.subarray(16), new Uint8Array(0))])); // the block more is the end that this way of reading wants
  } else {
    const P = new Uint8Array(4); new DataView(P.buffer).setInt32(0, n("P") | 0, true);
    const size = V === 1 ? 5 : V === 4 ? 16 : n("Length", 40) / 8;
    key = md5(concat([PAD, s("O").subarray(0, 32), P, id, ...(R >= 4 && e.get("EncryptMetadata") === false ? [new Uint8Array(4).fill(255)] : [])]));
    if (R >= 3) for (let i = 0; i < 50; i++) key = md5(key.subarray(0, size));
    key = key.slice(0, size);
    let u = rc4(key, R >= 3 ? md5(concat([PAD, id])) : PAD);
    if (R >= 3) for (let i = 1; i < 20; i++) u = rc4(key.map((c) => c ^ i), u);
    if (!equal(u, s("U").subarray(0, u.length))) throw LOCKED;
  }
  return async (st) => {
    if (method === "None" || st.id < 0) return st.raw;
    const own = R >= 5 ? key : md5(concat([key, Uint8Array.of(st.id, st.id >> 8, st.id >> 16, st.gen, st.gen >> 8), ...(method === "AESV2" ? [bytes("sAlT")] : [])])).subarray(0, Math.min(16, key.length + 5));
    return method === "V2" ? rc4(own, st.raw) : opened(own, st.raw.subarray(0, 16), st.raw.subarray(16));
  };
}

// ---------- the objects ----------

class Pdf {
  objects = new Map<number, Val>();
  private open: (s: Stream) => Promise<Uint8Array> = async (s) => s.raw;

  static async read(b: Uint8Array) {
    const p = new Pdf(), packed: Stream[] = [], tails: Dict[] = [];
    const text = latin.decode(b), head = /(\d+)\s+(\d+)\s+obj\b|\btrailer\b/g;
    for (let m = head.exec(text); m; m = head.exec(text)) {
      const r = new Reader(b, head.lastIndex);
      let v = r.next();
      if (m[1] === undefined) { if (v instanceof Map) tails.push(v); continue; }
      const id = Number(m[1]);
      if (v instanceof Map) {
        const after = /^\s*stream(?=\r?\n)/.exec(latin.decode(b.subarray(r.at, r.at + 40)));
        if (after) {
          r.at += after[0].length;
          let n = v.get("Length");
          if (n instanceof Ref) n = Number(new RegExp(`(?:^|[^\\d])${n.to}\\s+0\\s+obj\\s+(\\d+)`).exec(text)?.[1] ?? NaN);
          v = new Stream(v, r.body(typeof n === "number" ? n : NaN), id, Number(m[2]));
          const type = v.dict.get("Type");
          if (type instanceof Name && type.n === "ObjStm") packed.push(v);
          if (type instanceof Name && type.n === "XRef") tails.push(v.dict);
        }
      }
      head.lastIndex = Math.max(head.lastIndex, r.at);
      if (v !== undefined) p.objects.set(id, v);
    }
    const lock = tails.map((t) => p.get(t.get("Encrypt") ?? null)).find((d) => d instanceof Map);
    if (lock) {
      const id = tails.map((t) => p.get(t.get("ID") ?? null)).find(Array.isArray)?.[0];
      p.open = await unlock(new Map([...lock].map(([k, v]) => [k, p.get(v)])), id instanceof Uint8Array ? id : new Uint8Array(0));
    }
    for (const s of packed) {
      const d = await p.data(s), first = Number(p.get(s.dict.get("First") ?? 0)), r = new Reader(d), at: [number, number][] = [];
      for (let i = Number(p.get(s.dict.get("N") ?? 0)); i > 0; i--) at.push([Number(r.next()), Number(r.next())]);
      for (const [id, off] of at) { const v = new Reader(d, first + off).next(); if (v !== undefined && !p.objects.has(id)) p.objects.set(id, v); }
    }
    return p;
  }

  get(v: Val | undefined): Val { for (let i = 0; v instanceof Ref && i < 20; i++) v = this.objects.get(v.to) ?? null; return v ?? null; }
  dict(v: Val | undefined): Dict { const d = this.get(v); return d instanceof Stream ? d.dict : d instanceof Map ? d : new Map(); }
  list(v: Val | undefined): Val[] { const l = this.get(v); return Array.isArray(l) ? l : l === null ? [] : [l]; }
  name(v: Val | undefined) { const n = this.get(v); return n instanceof Name ? n.n : ""; }

  async data(s: Stream): Promise<Uint8Array> {
    let d = await this.open(s);
    for (const f of this.list(s.dict.get("Filter"))) {
      const n = this.name(f);
      if (/^(FlateDecode|Fl)$/.test(n)) d = await inflate(d);
      else if (/^(ASCII85Decode|A85)$/.test(n)) d = ascii85(d);
      else if (/^(ASCIIHexDecode|AHx)$/.test(n)) d = new Reader(concat([bytes("<"), d])).next() as Uint8Array;
      else if (n !== "Crypt") return new Uint8Array(0); // a picture, or a way of packing that no statement uses for its words
    }
    return d;
  }

  pages(): Dict[] {
    const out: Dict[] = [], seen = new Set<Dict>();
    const walk = (v: Val | undefined, up: Dict) => {
      const d = this.dict(v);
      if (seen.has(d)) return;
      seen.add(d);
      const all = new Map([...["Resources", "Rotate"].flatMap((k) => (up.has(k) ? [[k, up.get(k)!] as const] : [])), ...d]);
      if (d.has("Kids")) this.list(d.get("Kids")).forEach((k) => walk(k, all)); else if (d.has("Contents")) out.push(all);
    };
    const roots = [...this.objects.values()].filter((o): o is Dict => o instanceof Map && this.name(o.get("Type")) === "Catalog");
    if (roots.length) walk(roots.at(-1)!.get("Pages"), new Map());
    return out;
  }
}

// ---------- letters ----------

type Font = { wide: boolean; text: (code: number) => string; width: (code: number) => number };
const GLYPHS: Record<string, string> = { space: " ", period: ".", comma: ",", hyphen: "-", minus: "-", sterling: "£", Euro: "€", dollar: "$", slash: "/", colon: ":", semicolon: ";", parenleft: "(", parenright: ")", ampersand: "&", asterisk: "*", plus: "+", at: "@", numbersign: "#", percent: "%", underscore: "_", quotesingle: "'", quoteright: "'", quoteleft: "'", endash: "-", bullet: "•", equal: "=", exclam: "!", question: "?", zero: "0", one: "1", two: "2", three: "3", four: "4", five: "5", six: "6", seven: "7", eight: "8", nine: "9" };
const glyph = (n: string) => GLYPHS[n] ?? (/^uni[0-9A-F]{4}/.test(n) ? String.fromCharCode(parseInt(n.slice(3, 7), 16)) : n.length === 1 ? n : "");
/** About how wide a letter of Helvetica is: a file may leave that out for the oldest fonts. */
const rough = (c: string) => (/[\d£$+#?_]/.test(c) ? 556 : /[ilj.,:;!'|]/.test(c) ? 250 : /[ ftIr()\-/*]/.test(c) ? 310 : /[mMW%@]/.test(c) ? 860 : /[A-Z&]/.test(c) ? 690 : 530);
const big = (b: Uint8Array) => b.reduce((n, c) => n * 256 + c, 0);
const utf16 = (b: Uint8Array) => { let s = ""; for (let i = 0; i + 1 < b.length; i += 2) s += String.fromCharCode(b[i] * 256 + b[i + 1]); return s; };

/** What a font says its codes mean. */
function meanings(d: Uint8Array) {
  const map = new Map<number, string>(), r = new Reader(d);
  let part: Val[] = [];
  for (let v = r.next(); v !== undefined; v = r.next()) {
    if (!(v instanceof Op)) { part.push(v); continue; }
    if (v.op === "endbfchar") for (let i = 0; i + 1 < part.length; i += 2) { const [a, t] = [part[i], part[i + 1]]; if (a instanceof Uint8Array && t instanceof Uint8Array) map.set(big(a), utf16(t)); }
    if (v.op === "endbfrange") for (let i = 0; i + 2 < part.length; i += 3) {
      const [a, z, t] = [part[i], part[i + 1], part[i + 2]];
      if (!(a instanceof Uint8Array && z instanceof Uint8Array)) continue;
      for (let c = big(a), k = 0; c <= big(z) && k < 65536; c++, k++) {
        if (Array.isArray(t)) { const one = t[k]; if (one instanceof Uint8Array) map.set(c, utf16(one)); }
        else if (t instanceof Uint8Array) { const s = utf16(t); map.set(c, s.slice(0, -1) + String.fromCharCode(s.charCodeAt(s.length - 1) + k)); }
      }
    }
    part = [];
  }
  return map;
}

async function font(p: Pdf, f: Dict): Promise<Font> {
  const said = p.get(f.get("ToUnicode")), map = said instanceof Stream ? meanings(await p.data(said)) : new Map<number, string>();
  if (p.name(f.get("Subtype")) === "Type0") {
    const d = p.dict(p.list(f.get("DescendantFonts"))[0]), w = p.list(d.get("W")), all = new Map<number, number>(), usual = Number(p.get(d.get("DW")) ?? 1000);
    for (let i = 0; i < w.length;) {
      const from = Number(p.get(w[i])), next = p.get(w[i + 1]);
      if (Array.isArray(next)) { next.forEach((n, k) => all.set(from + k, Number(p.get(n)))); i += 2; }
      else { for (let c = from; c <= Number(next) && c - from < 65536; c++) all.set(c, Number(p.get(w[i + 2]))); i += 3; }
    }
    return { wide: true, text: (c) => map.get(c) ?? "", width: (c) => all.get(c) ?? usual };
  }
  const enc = p.get(f.get("Encoding")), base = enc instanceof Map ? p.name(enc.get("BaseEncoding")) : p.name(enc);
  const plain = new TextDecoder(base === "MacRomanEncoding" ? "macintosh" : "windows-1252"), names = new Map<number, string>();
  if (enc instanceof Map) { let at = 0; for (const v of p.list(enc.get("Differences"))) { if (typeof v === "number") at = v; else if (v instanceof Name) names.set(at++, glyph(v.n)); } }
  const text = (c: number) => map.get(c) ?? names.get(c) ?? plain.decode(Uint8Array.of(c)), widths = p.list(f.get("Widths")), first = Number(p.get(f.get("FirstChar")) ?? 0);
  const scale = p.name(f.get("Subtype")) === "Type3" ? Math.abs(Number(p.list(f.get("FontMatrix"))[0] ?? 0.001)) * 1000 : 1, mono = /courier|mono/i.test(p.name(f.get("BaseFont")));
  return { wide: false, text, width: (c) => { const w = p.get(widths[c - first]); return typeof w === "number" ? w * scale : mono ? 600 : rough(text(c)); } };
}

// ---------- the pages ----------

type M = [number, number, number, number, number, number];
const times = (a: M, b: M): M => [a[0] * b[0] + a[1] * b[2], a[0] * b[1] + a[1] * b[3], a[2] * b[0] + a[3] * b[2], a[2] * b[1] + a[3] * b[3], a[4] * b[0] + a[5] * b[2] + b[4], a[4] * b[1] + a[5] * b[3] + b[5]];
const TURN: Record<number, M> = { 90: [0, -1, 1, 0, 0, 0], 180: [-1, 0, 0, -1, 0, 0], 270: [0, 1, -1, 0, 0, 0] };
type Letter = { x: number; x2: number; y: number; size: number; ch: string };

/** Runs the small program of a page and notes where each letter goes. */
async function letters(p: Pdf, code: Uint8Array, res: Dict, ctm: M, out: Letter[], fonts: Map<Dict, Font>, deep = 0) {
  const r = new Reader(code), saved: typeof g[] = [];
  let g = { ctm, f: null as Font | null, size: 0, tc: 0, tw: 0, th: 1, tl: 0, rise: 0 }, tm: M = [1, 0, 0, 1, 0, 0], line = tm, a: Val[] = [];
  const n = (i: number) => { const v = a[i]; return typeof v === "number" ? v : 0; };
  const down = (x: number, y: number) => { tm = line = times([1, 0, 0, 1, x, y], line); };
  const show = (s: Val | undefined) => {
    if (!(s instanceof Uint8Array) || !g.f) return;
    for (let i = 0; i < s.length; i += g.f.wide ? 2 : 1) {
      const c = g.f.wide ? s[i] * 256 + (s[i + 1] ?? 0) : s[i], at = times([1, 0, 0, 1, 0, g.rise], times(tm, g.ctm)), w = (g.f.width(c) / 1000) * g.size * g.th;
      const size = Math.abs(g.size) * Math.hypot(at[2], at[3]);
      if (Math.abs(at[0]) > Math.abs(at[1])) out.push({ x: at[4], x2: at[4] + w * at[0], y: at[5], size, ch: g.f.text(c) }); // not what runs up the edge
      tm = times([1, 0, 0, 1, w + (g.tc + (c === 32 && !g.f.wide ? g.tw : 0)) * g.th, 0], tm);
    }
  };
  for (let v = r.next(); v !== undefined; v = r.next()) {
    if (!(v instanceof Op)) { a.push(v); continue; }
    switch (v.op) {
      case "q": saved.push({ ...g }); break;
      case "Q": g = saved.pop() ?? g; break;
      case "cm": g.ctm = times([n(0), n(1), n(2), n(3), n(4), n(5)], g.ctm); break;
      case "BT": tm = line = [1, 0, 0, 1, 0, 0]; break;
      case "Tf": {
        const f = p.dict(p.dict(res.get("Font")).get(a[0] instanceof Name ? a[0].n : ""));
        if (!fonts.has(f)) fonts.set(f, await font(p, f));
        g.f = fonts.get(f)!; g.size = n(1);
        break;
      }
      case "Tc": g.tc = n(0); break;
      case "Tw": g.tw = n(0); break;
      case "Tz": g.th = n(0) / 100; break;
      case "TL": g.tl = n(0); break;
      case "Ts": g.rise = n(0); break;
      case "Td": down(n(0), n(1)); break;
      case "TD": g.tl = -n(1); down(n(0), n(1)); break;
      case "Tm": tm = line = [n(0), n(1), n(2), n(3), n(4), n(5)]; break;
      case "T*": down(0, -g.tl); break;
      case "Tj": show(a[0]); break;
      case "'": down(0, -g.tl); show(a[0]); break;
      case '"': g.tw = n(0); g.tc = n(1); down(0, -g.tl); show(a[2]); break;
      case "TJ": if (Array.isArray(a[0])) for (const x of a[0]) { if (typeof x === "number") tm = times([1, 0, 0, 1, (-x / 1000) * g.size * g.th, 0], tm); else show(x); } break;
      case "ID": r.at = Math.max(r.at, find(code, "EI", r.at) + 2); break; // a small picture in the middle of the program
      case "Do": {
        const x = p.get(p.dict(res.get("XObject")).get(a[0] instanceof Name ? a[0].n : ""));
        if (x instanceof Stream && p.name(x.dict.get("Subtype")) === "Form" && deep < 8) {
          const m = p.list(x.dict.get("Matrix")).map((k) => Number(p.get(k))), own = x.dict.has("Resources") ? p.dict(x.dict.get("Resources")) : res;
          await letters(p, await p.data(x), own, m.length === 6 ? times(m as M, g.ctm) : g.ctm, out, fonts, deep + 1);
        }
      }
    }
    a = [];
  }
}

/** Letters side by side on one line are a word. A space, or room for one, ends it. */
function join(all: Letter[], page: number): Word[] {
  const rows: { y: number; l: Letter[] }[] = [];
  for (const c of all.filter((c) => c.ch && c.size > 0).sort((a, b) => b.y - a.y)) {
    const row = rows.at(-1);
    if (row && row.y - c.y < Math.max(1.5, c.size * 0.3)) row.l.push(c); else rows.push({ y: c.y, l: [c] });
  }
  return rows.flatMap(({ y, l }) => {
    const out: Word[] = [];
    let w: Word | null = null, last: Letter | null = null;
    for (const c of l.sort((a, b) => a.x - b.x)) {
      if (last && c.ch === last.ch && c.x - last.x < c.size * 0.1) continue; // bold made by drawing it twice
      if (!c.ch.trim()) w = null;
      else if (w && c.x - w.x2 < c.size * 0.17) { w.text += c.ch; w.x2 = Math.max(w.x2, c.x2); }
      else out.push((w = { page, x: c.x, x2: c.x2, y, size: c.size, text: c.ch }));
      last = c;
    }
    return out;
  });
}

/** Every word of the file, page by page, line by line, from left to right. Throws one line for the page when it cannot be read. */
export async function words(file: Uint8Array): Promise<Word[]> {
  if (find(file.subarray(0, 1024), "%PDF") < 0) throw "This is not a PDF.";
  const p = await Pdf.read(file), out: Word[] = [], fonts = new Map<Dict, Font>();
  for (const [i, page] of p.pages().entries()) {
    const parts: Uint8Array[] = [];
    for (const s of p.list(page.get("Contents"))) { const v = p.get(s); if (v instanceof Stream) parts.push(await p.data(v), bytes("\n")); }
    const all: Letter[] = [];
    await letters(p, concat(parts), p.dict(page.get("Resources")), TURN[(Number(p.get(page.get("Rotate"))) + 360) % 360] ?? [1, 0, 0, 1, 0, 0], all, fonts);
    out.push(...join(all, i));
  }
  return out;
}
