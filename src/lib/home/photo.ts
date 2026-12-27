// A photo for the closet or for Shopping, made small enough before it is sent: a phone photo is 3 to 15 MB, a card shows it 460 pixels wide.
import { addClosetPhoto } from "./home";
import { fitIn } from "./home-logic";

const SIDE = 1600, LARGE = 1024 * 1024;

/** The same picture with its longest side at 1600 pixels at most. A small file and a moving gif stay as they are. */
async function shrunk(f: File): Promise<File> {
  if (f.type === "image/gif") return f;
  let bmp: ImageBitmap;
  try { bmp = await createImageBitmap(f); } catch { throw "Life OS cannot read that photo. Save it as a JPG first."; }
  const { w, h } = fitIn(bmp.width, bmp.height, SIDE);
  if (w === bmp.width && f.size <= LARGE && /^image\/(png|jpeg|webp)$/.test(f.type)) { bmp.close(); return f; }
  const c = document.createElement("canvas");
  c.width = w; c.height = h;
  c.getContext("2d")!.drawImage(bmp, 0, 0, w, h);
  bmp.close();
  const small = await new Promise<Blob | null>((ok) => c.toBlob(ok, "image/webp", 0.86)); // keeps a see-through background, as JPG does not
  if (!small) throw "Life OS cannot read that photo. Save it as a JPG first.";
  return new File([small], f.name.replace(/\.[^.]*$/, "") + ".webp", { type: "image/webp" });
}

/** Saves a chosen photo and gives its file name, or "" for none. Do it first, so a line never points at a missing file.
    `keep` is where it goes: the closet, or the pictures of Shopping. */
export async function keepPhoto(f: File | null, keep = addClosetPhoto): Promise<string> {
  if (!f) return "";
  const small = await shrunk(f);
  const data = await new Promise<string>((ok, no) => {
    const r = new FileReader();
    r.onload = () => ok(String(r.result).split(",")[1] ?? "");
    r.onerror = () => no("Could not read that photo");
    r.readAsDataURL(small);
  });
  return keep(small.name, data);
}
