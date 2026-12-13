import assert from 'node:assert/strict';
import { inflateSync } from 'node:zlib';

// Chromium may independently dither two equivalent translucent gradients.
// Compare decoded pixels, not PNG compression streams. Only one 8-bit RGB
// quantization step is allowed; geometry and alpha must match exactly.
export function decodePng(png) {
  assert.deepEqual(png.subarray(0, 8), Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]));
  const chunks = [];
  let width, height, channels;
  for (let offset = 8; offset < png.length;) {
    const length = png.readUInt32BE(offset);
    const type = png.toString('ascii', offset + 4, offset + 8);
    const data = png.subarray(offset + 8, offset + 8 + length);
    assert.equal(data.length, length, 'complete PNG chunk');
    if (type === 'IHDR') {
      width = data.readUInt32BE(0);
      height = data.readUInt32BE(4);
      assert.equal(data[8], 8, '8-bit samples');
      assert.ok(data[9] === 2 || data[9] === 6, 'RGB or RGBA capture');
      channels = data[9] === 2 ? 3 : 4;
      assert.deepEqual([...data.subarray(10)], [0, 0, 0], 'standard compression, filtering, no interlace');
    }
    if (type === 'IDAT') chunks.push(data);
    offset += length + 12;
    if (type === 'IEND') break;
  }
  assert.ok(width > 0 && height > 0 && channels, 'PNG header');
  const raw = inflateSync(Buffer.concat(chunks));
  const stride = width * channels;
  assert.equal(raw.length, height * (stride + 1));
  const pixels = Buffer.alloc(width * height * 4);
  let previous = Buffer.alloc(stride);
  for (let y = 0; y < height; y++) {
    const filter = raw[y * (stride + 1)];
    assert.ok(filter <= 4, 'known PNG row filter');
    const row = Buffer.alloc(stride);
    for (let x = 0; x < stride; x++) {
      const left = x >= channels ? row[x - channels] : 0;
      const up = previous[x];
      const upperLeft = x >= channels ? previous[x - channels] : 0;
      const p = left + up - upperLeft;
      const distances = [Math.abs(p - left), Math.abs(p - up), Math.abs(p - upperLeft)];
      const paeth = distances[0] <= distances[1] && distances[0] <= distances[2] ? left
        : distances[1] <= distances[2] ? up : upperLeft;
      const prediction = [0, left, up, Math.floor((left + up) / 2), paeth][filter];
      row[x] = (raw[y * (stride + 1) + 1 + x] + prediction) & 255;
    }
    for (let x = 0; x < width; x++) {
      const out = (y * width + x) * 4;
      row.copy(pixels, out, x * channels, x * channels + 3);
      pixels[out + 3] = channels === 4 ? row[x * channels + 3] : 255;
    }
    previous = row;
  }
  return { width, height, pixels };
}

export function assertMatchingPaint(actualPng, referencePng, message) {
  const actual = decodePng(actualPng), reference = decodePng(referencePng);
  assert.deepEqual([actual.width, actual.height], [reference.width, reference.height], message);
  for (let i = 0; i < actual.pixels.length; i++) {
    const delta = Math.abs(actual.pixels[i] - reference.pixels[i]);
    const limit = i % 4 === 3 ? 0 : 1;
    assert.ok(delta <= limit,
      `${message}: pixel ${Math.floor(i / 4)}, channel ${i % 4}, delta ${delta} > ${limit}`);
  }
}
