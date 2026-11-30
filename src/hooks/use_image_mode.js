// Adapted from Astryx useImageMode. See THIRD_PARTY_NOTICES.md.
const [src, region, threshold] = await dioxus.recv();
const controller = new AbortController();
const {signal} = controller;
const abort = () => controller.abort();
const stopped = dioxus.recv().then(abort, abort);

async function sample() {
  let bitmap;
  try {
    const response = await fetch(src, {mode: 'cors', signal});
    if (!response.ok) return null;
    bitmap = await createImageBitmap(await response.blob());
    if (signal.aborted) return null;

    const [x, y, width, height] = region ?? [0, 0, 1, 1];
    const sx = Math.round(x * bitmap.width);
    const sy = Math.round(y * bitmap.height);
    const sw = Math.round(width * bitmap.width);
    const sh = Math.round(height * bitmap.height);
    if (!sw || !sh) return null;

    // Browsers can resample inaccurately at 1×1; use the upstream 10×10 average.
    const size = 10;
    const canvas = new OffscreenCanvas(size, size);
    const ctx = canvas.getContext('2d');
    if (!ctx) return null;
    ctx.drawImage(bitmap, sx, sy, sw, sh, 0, 0, size, size);
    const pixels = ctx.getImageData(0, 0, size, size).data;
    let r = 0, g = 0, b = 0;
    for (let i = 0; i < pixels.length; i += 4) {
      r += pixels[i];
      g += pixels[i + 1];
      b += pixels[i + 2];
    }
    const linearize = total => (total / (size * size * 255)) ** 2.4;
    const yLinear = 0.2126729 * linearize(r) + 0.7151522 * linearize(g) + 0.072175 * linearize(b);
    const lightness = yLinear ** 0.56;
    return lightness > threshold ? 'light' : 'dark';
  } catch {
    // Includes CORS, network, decode, and unavailable browser APIs.
    return null;
  } finally {
    bitmap?.close();
  }
}

const mode = await sample();
if (!signal.aborted) dioxus.send(mode);
// Keep the browser Eval channel open until Rust reads the result or cancels.
await stopped;
