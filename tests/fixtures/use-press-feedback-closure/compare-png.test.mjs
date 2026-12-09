import assert from 'node:assert/strict';
import { test } from 'node:test';
import { deflateSync } from 'node:zlib';

import { assertMatchingPaint, decodePng } from './compare-png.mjs';

function chunk(type, data) {
  const body = Buffer.concat([Buffer.from(type), data]);
  let crc = 0xffffffff;
  for (const byte of body) {
    crc ^= byte;
    for (let bit = 0; bit < 8; bit++) crc = (crc >>> 1) ^ ((crc & 1) ? 0xedb88320 : 0);
  }
  const size = Buffer.alloc(4), checksum = Buffer.alloc(4);
  size.writeUInt32BE(data.length);
  checksum.writeUInt32BE((crc ^ 0xffffffff) >>> 0);
  return Buffer.concat([size, body, checksum]);
}

function png(rows, { filter = 0, level = 6, channels = 4 } = {}) {
  const width = rows[0].length / channels;
  const header = Buffer.alloc(13);
  header.writeUInt32BE(width, 0);
  header.writeUInt32BE(rows.length, 4);
  header[8] = 8; header[9] = channels === 4 ? 6 : 2;
  const raw = rows.flatMap((row, y) => [filter, ...row.map((value, x) => {
    const left = x >= channels ? row[x - channels] : 0;
    const up = y > 0 ? rows[y - 1][x] : 0;
    const upperLeft = y > 0 && x >= channels ? rows[y - 1][x - channels] : 0;
    const p = left + up - upperLeft;
    const a = Math.abs(p - left), b = Math.abs(p - up), c = Math.abs(p - upperLeft);
    const paeth = a <= b && a <= c ? left : b <= c ? up : upperLeft;
    return (value - [0, left, up, Math.floor((left + up) / 2), paeth][filter]) & 255;
  })]);
  return Buffer.concat([
    Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', header),
    chunk('IDAT', deflateSync(Buffer.from(raw), { level })), chunk('IEND', Buffer.alloc(0)),
  ]);
}

const rows = [[201, 202, 203, 255, 101, 102, 103, 255], [51, 52, 53, 255, 21, 22, 23, 255]];

test('decodes every PNG row filter and ignores compression differences', () => {
  for (let filter = 0; filter <= 4; filter++) {
    const capture = png(rows, { filter, level: 0 });
    assert.deepEqual([...decodePng(capture).pixels], rows.flat());
    assertMatchingPaint(capture, png(rows, { level: 9 }), 'equivalent pixels');
    const rgb = rows.map(row => row.filter((_, i) => i % 4 !== 3));
    assertMatchingPaint(png(rgb, { channels: 3, filter }), capture, 'RGB equals opaque RGBA');
  }
});

test('allows only one RGB quantization step per pixel', () => {
  const dithered = rows.map(row => row.map((value, i) => i % 4 === 3 ? value : value + (i % 2 ? -1 : 1)));
  assertMatchingPaint(png(dithered), png(rows), 'one step');
  const wrong = rows.map(row => [...row]);
  wrong[0][0] += 2;
  assert.throws(() => assertMatchingPaint(png(wrong), png(rows), 'wrong paint'), /delta 2 > 1/);
  assert.throws(() => assertMatchingPaint(png([[255, 255, 255, 255]]), png([[201, 202, 203, 255]]), 'missing overlay'), /delta 54 > 1/);
});

test('rejects alpha changes and geometry changes', () => {
  const transparent = rows.map(row => [...row]);
  transparent[0][3]--;
  assert.throws(() => assertMatchingPaint(png(transparent), png(rows), 'alpha'), /delta 1 > 0/);
  assert.throws(() => assertMatchingPaint(png([rows[0]]), png(rows), 'size'), /size/);
});
