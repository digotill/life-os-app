import { fit } from "./more-logic";

/** A picture that is about to leave: a new, smaller JPEG from its pixels alone, as a data address. What the page shows of it is what leaves. */
export async function asJpeg(file: Blob): Promise<string> {
  const img = await createImageBitmap(file), { w, h } = fit(img.width, img.height), c = document.createElement("canvas"), g = c.getContext("2d")!;
  [c.width, c.height] = [w, h];
  g.fillStyle = "#fff"; // a JPEG has no see-through parts
  g.fillRect(0, 0, w, h);
  g.drawImage(img, 0, 0, w, h);
  img.close();
  return c.toDataURL("image/jpeg", 0.9);
}
