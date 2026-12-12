import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Standalone replay of the plain-text branches at Meta Astryx
// 476a3153417dbf75c565f7df05b0784e94ddd59e. See the port notes for the input
// blobs. Do not read the Rust classes or tokens to build the reference.
const font = '-apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, Arial, sans-serif';
const cases = [
  {variant: 'default', text: 'Conversation marked as resolved', width: 320},
  {variant: 'default', text: 'Conversation marked as resolved', width: 128},
  {variant: 'divider', text: 'Today', width: 320},
  {variant: 'divider', text: 'Today', width: 128},
];

function reference({variant, text}) {
  if (variant === 'default') {
    return `<div style="display:flex;align-items:center;justify-content:center;gap:0.5rem;padding-block:0.25rem;font-size:0.75rem;font-weight:400;color:light-dark(#4e606f,#aaafb5);text-align:center"><span style="display:inline-flex;align-items:center;gap:0.375rem">${text}</span></div>`;
  }
  const rule = '<div style="height:1px;flex-grow:1;flex-shrink:1;background-color:light-dark(#05365919,#f2f4f619)"></div>';
  const label = `<div style="flex-shrink:0;padding-inline:0.75rem;font-size:0.75rem;line-height:1.6667;color:light-dark(#4e606f,#aaafb5)">${text}</div>`;
  return `<div style="width:100%"><div style="display:flex;align-items:center;width:100%">${rule}${label}${rule}</div></div>`;
}

async function compareRaster(expected, actual) {
  async function decode(data) {
    const bitmap = await createImageBitmap(await (await fetch('data:image/png;base64,' + data)).blob());
    const {width, height} = bitmap;
    const ctx = new OffscreenCanvas(width, height).getContext('2d');
    ctx.drawImage(bitmap, 0, 0);
    bitmap.close();
    return {width, height, pixels: ctx.getImageData(0, 0, width, height).data};
  }
  const a = await decode(expected);
  const b = await decode(actual);
  if (a.width !== b.width || a.height !== b.height) {
    throw new Error(`Reference ${a.width}×${a.height}, port ${b.width}×${b.height}`);
  }
  let painted = 0;
  let changed = 0;
  for (let i = 0; i < a.pixels.length; i += 4) {
    if ([0, 1, 2].some(c => a.pixels[i + c] !== a.pixels[c])) painted++;
    if ([0, 1, 2, 3].some(c => a.pixels[i + c] !== b.pixels[i + c])) changed++;
  }
  return {painted, changed};
}

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8181'});
  const rows = `document.querySelectorAll('#chat-system-message-examples .astryx-chat-system-message')`;
  await waitFor(`${rows}.length === 20`);
  await evaluate('window.scrollTo(0, 0)');
  const capture = async clip => {
    await evaluate(`(async () => {
      await document.fonts.ready;
      await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
    })()`);
    const {data} = await send('Page.captureScreenshot', {format: 'png', clip});
    return data;
  };
  for (const mode of ['light', 'dark']) {
    for (const testCase of cases) {
      const {text, variant, width} = testCase;
      const clip = {x: 16, y: 16, width, height: 96, scale: 1};
      const name = `${variant}, ${mode}, ${width}px`;
      await evaluate(`(() => {
        const frame = document.createElement('div');
        frame.id = 'chat-system-message-raster-frame';
        Object.assign(frame.style, {
          position: 'fixed', top: '16px', left: '16px', zIndex: '2147483647',
          width: '${width}px', height: '96px', background: '${mode === 'light' ? '#fff' : '#1f1f22'}',
          colorScheme: '${mode}', direction: 'ltr', fontFamily: ${JSON.stringify(font)},
        });
        frame.innerHTML = ${JSON.stringify(reference(testCase))};
        document.body.append(frame);
      })()`);
      try {
        const expected = await capture(clip);
        await evaluate(`(() => {
          const source = [...${rows}].find(row => row.dataset.variant === ${JSON.stringify(variant)}
            && row.textContent.trim() === ${JSON.stringify(text)} && !row.querySelector('svg'));
          if (!source) throw new Error('Missing showcase row: ' + ${JSON.stringify(name)});
          document.getElementById('chat-system-message-raster-frame').replaceChildren(source.cloneNode(true));
        })()`);
        const actual = await capture(clip);
        const result = await evaluate(`(${compareRaster})(${JSON.stringify(expected)}, ${JSON.stringify(actual)})`);
        assert.ok(result.painted > 0, `${name}: blank reference capture`);
        assert.equal(result.changed, 0, `${name}: pixels differ from the pinned source replay`);
      } finally {
        await evaluate(`document.getElementById('chat-system-message-raster-frame').remove()`);
      }
    }
  }
  assert.deepEqual(exceptions, []);
  console.log('ChatSystemMessage: both variants match pinned source replay pixels at 320px and 128px in light and dark');
});
