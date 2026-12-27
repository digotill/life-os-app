// Makes a large picture smaller, beside the page: a JPEG that the browser shows like any other (ahead.ts).
addEventListener("message", async ({ data: { id, blob, how } }) => {
  let out: Blob | undefined, tiny: ImageBitmap | undefined;
  try {
    const bmp = await createImageBitmap(blob, { ...how, resizeQuality: "high" }), at = new OffscreenCanvas(bmp.width, bmp.height);
    at.getContext("2d", { alpha: false, colorSpace: "display-p3" })!.drawImage(bmp, 0, 0); // a photo of a phone has colours that sRGB has not
    tiny = await createImageBitmap(bmp, { resizeWidth: bmp.width >> 1, resizeQuality: "medium" });
    bmp.close();
    out = await at.convertToBlob({ type: "image/jpeg", quality: 0.92 });
  } catch { /* it cannot be read here: the file itself is shown */ }
  postMessage({ id, out, tiny }, tiny ? { transfer: [tiny] } : undefined);
});
