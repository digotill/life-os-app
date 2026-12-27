// A minimal zip reader for .cbz comics. Pure: it reads through `read(start, end)`, so the page can use ranged fetches and a test can use a buffer.
// shortcut: no zip64 and no encryption, so a comic over 4 GB or with 65535+ files is refused; upgrade if one shows up.

export type Reader = (start: number, end: number) => Promise<Uint8Array>;
export type ZipEntry = { name: string; method: number; csize: number; usize: number; offset: number };

const IMAGE = /\.(jpe?g|png|webp|gif|avif|bmp)$/i;
const MIME: Record<string, string> = { jpg: "image/jpeg", jpeg: "image/jpeg", png: "image/png", webp: "image/webp", gif: "image/gif", avif: "image/avif", bmp: "image/bmp" };
export const mimeOf = (name: string) => MIME[name.slice(name.lastIndexOf(".") + 1).toLowerCase()] ?? "application/octet-stream";

/** Compares text with digit runs as numbers, ignoring case: `p2` before `p10`. */
export const natural = (a: string, b: string) => a.localeCompare(b, "en", { numeric: true, sensitivity: "base" });

const view = (b: Uint8Array) => new DataView(b.buffer, b.byteOffset, b.byteLength);

/** The entries in the central directory, read from the end of the file. */
export async function openZip(size: number, read: Reader): Promise<ZipEntry[]> {
  const tailStart = Math.max(0, size - 65557); // the end record is 22 bytes plus a comment of at most 65535
  const tail = await read(tailStart, size);
  const t = view(tail);
  let at = tail.length - 22;
  while (at >= 0 && t.getUint32(at, true) !== 0x06054b50) at--;
  if (at < 0) throw new Error("Not a zip file");
  const count = t.getUint16(at + 10, true), cdSize = t.getUint32(at + 12, true), cdAt = t.getUint32(at + 16, true);
  if (count === 0xffff || cdAt === 0xffffffff) throw new Error("Zip64 files are not supported");
  const cd = await read(cdAt, cdAt + cdSize);
  const d = view(cd);
  const out: ZipEntry[] = [];
  for (let p = 0, i = 0; i < count; i++) {
    if (p + 46 > cd.length || d.getUint32(p, true) !== 0x02014b50) throw new Error("Broken zip directory");
    const n = d.getUint16(p + 28, true), x = d.getUint16(p + 30, true), c = d.getUint16(p + 32, true);
    const flags = d.getUint16(p + 8, true);
    if (flags & 1) throw new Error("Encrypted zip files are not supported");
    out.push({ name: new TextDecoder().decode(cd.subarray(p + 46, p + 46 + n)), method: d.getUint16(p + 10, true), csize: d.getUint32(p + 20, true), usize: d.getUint32(p + 24, true), offset: d.getUint32(p + 42, true) });
    p += 46 + n + x + c;
  }
  return out;
}

/** The image entries in reading order. */
export const pageEntries = (all: ZipEntry[]) =>
  all.filter((e) => IMAGE.test(e.name) && !e.name.startsWith("__MACOSX/") && !e.name.split("/").pop()!.startsWith(".")).sort((a, b) => natural(a.name, b.name));

/** One entry's bytes: stored ones are sliced, deflated ones inflated. */
export async function extract(e: ZipEntry, read: Reader): Promise<Uint8Array> {
  const h = await read(e.offset, e.offset + 30);
  const v = view(h);
  if (h.length < 30 || v.getUint32(0, true) !== 0x04034b50) throw new Error("Broken zip entry");
  const start = e.offset + 30 + v.getUint16(26, true) + v.getUint16(28, true);
  const data = await read(start, start + e.csize);
  if (e.method === 0) return data;
  if (e.method !== 8) throw new Error(`Zip method ${e.method} is not supported`);
  const out = new Blob([data as BlobPart]).stream().pipeThrough(new DecompressionStream("deflate-raw"));
  return new Uint8Array(await new Response(out).arrayBuffer());
}
