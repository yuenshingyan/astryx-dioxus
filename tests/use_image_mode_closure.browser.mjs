import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {withTarget} from './card_metrics.mjs';

const bridge = await readFile(new URL('../src/hooks/use_image_mode.js', import.meta.url), 'utf8');

// Real browser decoding/rasterization; no showcase, network service, or visible canvas.
await withTarget(async ({evaluate, exceptions}) => {
  const results = await evaluate(`(async () => {
    const run = new ((async () => {}).constructor)('dioxus', ${JSON.stringify(bridge)});
    const colors = [[0,0,0], [255,255,255], [255,0,0], [0,255,0], [0,0,255],
      [128,128,128], [32,170,220], [230,80,140]];
    async function image(paint) {
      const canvas = new OffscreenCanvas(137, 83);
      paint(canvas.getContext('2d'));
      return URL.createObjectURL(await canvas.convertToBlob());
    }
    const urls = [];
    for (const rgb of colors) urls.push(await image(ctx => {
      ctx.fillStyle = 'rgb(' + rgb.join(',') + ')';
      ctx.fillRect(0, 0, 137, 83);
    }));
    const split = await image(ctx => {
      ctx.fillStyle = '#000'; ctx.fillRect(0, 0, 137, 83);
      ctx.fillStyle = '#fff'; ctx.fillRect(69, 42, 68, 41);
    });
    const draws = [];
    const forbidden = [];
    const restore = [];
    function guard(owner, key) {
      const descriptor = Object.getOwnPropertyDescriptor(owner, key);
      if (!descriptor || !descriptor.configurable) throw new Error('Cannot guard ' + key);
      Object.defineProperty(owner, key, {configurable: true, value() {
        forbidden.push(key); throw new Error('Sampling must not call ' + key);
      }});
      restore.push(() => Object.defineProperty(owner, key, descriptor));
    }
    // Fail even on transient DOM creation or layout reads, not only final DOM changes.
    guard(Document.prototype, 'createElement');
    guard(Node.prototype, 'appendChild');
    guard(Element.prototype, 'getBoundingClientRect');
    guard(Element.prototype, 'getClientRects');
    guard(window, 'getComputedStyle');
    const draw = OffscreenCanvasRenderingContext2D.prototype.drawImage;
    OffscreenCanvasRenderingContext2D.prototype.drawImage = function(...args) {
      draws.push(args.slice(1));
      return draw.apply(this, args);
    };
    restore.push(() => { OffscreenCanvasRenderingContext2D.prototype.drawImage = draw; });
    async function sample(src, region, threshold) {
      let stop;
      const stopped = new Promise(resolve => { stop = resolve; });
      let first = true;
      const messages = [];
      await run({
        recv() {
          if (!first) return stopped;
          first = false;
          return Promise.resolve([src, region, threshold]);
        },
        send(mode) { messages.push(mode); stop(); },
      });
      if (messages.length !== 1) throw new Error('Expected exactly one result');
      return messages[0];
    }
    try {
      const matrix = [];
      const thresholds = [0, 0.1, 0.3, 0.4, 0.5, 0.6, 0.8, 1];
      for (const url of urls) {
        const modes = [];
        for (const threshold of thresholds) modes.push(await sample(url, null, threshold));
        matrix.push(modes);
      }
      const wholeDraw = draws[0];
      const regionMode = await sample(split, [0.5, 0.5, 0.49, 0.49], 0.5);
      const regionDraw = draws.at(-1);
      const wholeMode = await sample(split, null, 0.5);
      const averagedMode = await sample(split, null, 0.2);
      const zeroPixelMode = await sample(split, [0, 0, 0.001, 1], 0.5);
      return {matrix, wholeDraw, regionMode, regionDraw, wholeMode, averagedMode, zeroPixelMode, forbidden};
    } finally {
      restore.reverse().forEach(fn => fn());
      [...urls, split].forEach(url => URL.revokeObjectURL(url));
    }
  })()`);

  const colors = [[0, 0, 0], [255, 255, 255], [255, 0, 0], [0, 255, 0], [0, 0, 255],
    [128, 128, 128], [32, 170, 220], [230, 80, 140]];
  const thresholds = [0, 0.1, 0.3, 0.4, 0.5, 0.6, 0.8, 1];
  const expected = colors.map(([r, g, b]) => {
    // Independent transcription of perceptualLightness in pinned useImageMode.ts.
    const luminance = 0.2126729 * Math.pow(r / 255, 2.4)
      + 0.7151522 * Math.pow(g / 255, 2.4) + 0.072175 * Math.pow(b / 255, 2.4);
    return thresholds.map(threshold => Math.pow(luminance, 0.56) > threshold ? 'light' : 'dark');
  });
  assert.deepEqual(results.matrix, expected, 'decoded RGB threshold matrix matches pinned APCA formula');
  assert.deepEqual(results.wholeDraw, [0, 0, 137, 83, 0, 0, 10, 10], 'default samples the entire non-square bitmap');
  assert.deepEqual(results.regionDraw, [69, 42, 67, 41, 0, 0, 10, 10], 'normalized region rounds each source coordinate');
  assert.equal(results.regionMode, 'light', 'bottom-right text area selects white pixels');
  assert.equal(results.wholeMode, 'dark', 'whole-image RGB average differs from text area');
  assert.equal(results.averagedMode, 'dark', 'RGB is averaged before APCA, not per-pixel lightness');
  assert.equal(results.zeroPixelMode, null, 'a region rounding to zero pixels cannot produce a detection');
  assert.deepEqual(results.forbidden, [], 'sampling creates no DOM canvas and calls no guarded layout API');
  assert.deepEqual(exceptions, []);
  console.log('useImageMode closure: APCA threshold matrix, normalized crop, off-DOM sampling');
});
