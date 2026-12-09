import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {withTarget} from './card_metrics.mjs';

const bridge = await readFile(new URL('../src/hooks/use_image_mode.js', import.meta.url), 'utf8');

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  const results = await evaluate(`(async () => {
    const run = new ((async () => {}).constructor)('dioxus', ${JSON.stringify(bridge)});
    async function png(paint) {
      const canvas = new OffscreenCanvas(100, 100);
      paint(canvas.getContext('2d'));
      const blob = await canvas.convertToBlob();
      return 'data:image/png;base64,' + btoa(String.fromCharCode(...new Uint8Array(await blob.arrayBuffer())));
    }
    const flat = color => png(ctx => {
      ctx.fillStyle = color;
      ctx.fillRect(0, 0, 100, 100);
    });
    const split = await png(ctx => {
      ctx.fillStyle = '#000';
      ctx.fillRect(0, 0, 100, 100);
      ctx.fillStyle = '#fff';
      ctx.fillRect(0, 0, 50, 50);
    });
    const requests = [];
    const originalFetch = window.fetch;
    let onPending;
    let pending;
    window.fetch = (src, options) => {
      requests.push(options.mode);
      switch (src) {
        case '/cors': return Promise.reject(new TypeError('CORS denied'));
        case '/network': return Promise.reject(new TypeError('Network connection lost'));
        case '/missing': return Promise.resolve(new Response(new Blob(), {status: 404}));
        case '/pending': return new Promise((_, reject) => {
          options.signal.addEventListener('abort', () => reject(options.signal.reason), {once: true});
          onPending([options.signal, () => {}]);
        });
        case '/late': return new Promise(resolve => {
          onPending([options.signal, () => resolve(originalFetch(split, {mode: 'cors'}))]);
        });
        default: return originalFetch(src, options);
      }
    };
    async function sample(src, region = null, threshold = 0.5, cancel = false) {
      if (cancel) pending = new Promise(resolve => { onPending = resolve; });
      let stop;
      const control = new Promise(resolve => { stop = resolve; });
      let first = true;
      const messages = [];
      const task = run({
        recv() {
          if (!first) return control;
          first = false;
          return Promise.resolve([src, region, threshold]);
        },
        send(mode) { messages.push(mode); stop(); },
      });
      if (cancel) {
        const [signal, release] = await pending;
        stop();
        release();
        await task;
        return {aborted: signal.aborted, messages};
      }
      await task;
      return messages[0];
    }

    const red = await flat('#ff0000');
    const before = document.body.innerHTML;
    try {
      return {
        whole: await sample(split),
        topLeft: await sample(split, [0, 0, 0.5, 0.5]),
        topRight: await sample(split, [0.5, 0, 0.5, 0.5]),
        bottomLeft: await sample(split, [0, 0.5, 0.5, 0.5]),
        redAtMidpoint: await sample(red),
        redAtLowerThreshold: await sample(red, null, 0.4),
        blueAtPointThree: await sample(await flat('#0000ff'), null, 0.3),
        exactThreshold: await sample(await flat('#000'), null, 0),
        blocked: await sample('/cors'),
        disconnected: await sample('/network'),
        missing: await sample('/missing'),
        invalidImage: await sample('data:text/plain,not-an-image'),
        canceled: await sample('/pending', null, 0.5, true),
        late: await sample('/late', [0, 0, 0.5, 0.5], 0.5, true),
        cors: requests.every(mode => mode === 'cors'),
        unchangedDom: document.body.innerHTML === before,
      };
    } finally {
      window.fetch = originalFetch;
    }
  })()`);
  assert.deepEqual(results, {
    whole: 'dark', topLeft: 'light', topRight: 'dark', bottomLeft: 'dark',
    redAtMidpoint: 'dark', redAtLowerThreshold: 'light', blueAtPointThree: 'dark',
    exactThreshold: 'dark', blocked: null, disconnected: null, missing: null, invalidImage: null,
    canceled: {aborted: true, messages: []}, late: {aborted: true, messages: []},
    cors: true, unchangedDom: true,
  });
  assert.deepEqual(exceptions, []);
  console.log('useImageMode: real OffscreenCanvas sampling, APCA split, failures, and fetch cancellation');

  // Run the full hook against the named demo once it is wired into the showcase.
  const showcase = process.env.USE_IMAGE_MODE_SHOWCASE_URL;
  if (!showcase) {
    console.log('SKIP mounted useImageMode/MediaTheme: set USE_IMAGE_MODE_SHOWCASE_URL to the registered showcase');
    return;
  }
  await send('Page.addScriptToEvaluateOnNewDocument', {source: `
    window.imageModeRequests = [];
    const originalFetch = window.fetch;
    window.fetch = (src, options) => {
      const image = document.querySelector('#use-image-mode-examples img');
      if (!image || typeof src !== 'string' || new URL(src, location.href).href !== image.src) {
        return originalFetch(src, options);
      }
      return new Promise((resolve, reject) => {
        imageModeRequests.push({src, signal: options.signal,
          fail: message => reject(new TypeError(message)), release: () => {
          // Allow stale fetches to resolve even after abort, to exercise the late-result guard.
          resolve(originalFetch(src, {mode: 'cors'}));
        }});
      });
    };
  `});
  await send('Page.navigate', {url: showcase});
  const demo = `document.querySelector('#use-image-mode-examples')`;
  const media = `${demo}?.querySelector('[data-astryx-media]')?.dataset.astryxMedia`;
  const toggle = () => evaluate(`document.querySelector('#use-image-mode-beach').click()`);
  await waitFor(`imageModeRequests.length === 1 && ${media} === 'dark'`);
  await toggle();
  await waitFor(`imageModeRequests.length === 2 && imageModeRequests[0].signal.aborted`);
  assert.equal(await evaluate(media), 'dark', 'the new source uses fallback while loading');
  await evaluate('imageModeRequests[0].release(); imageModeRequests[1].release()');
  await waitFor(`${media} === 'light' && ${demo}.querySelector('img').naturalWidth > 0`);
  assert.match(await evaluate(`${demo}.textContent`), /Sky behind the caption: light/);
  await toggle();
  await waitFor(`imageModeRequests.length === 3 && ${media} === 'dark'`);
  assert.equal(await evaluate('imageModeRequests.length'), 3, 'each source replacement fetches again');
  await evaluate('imageModeRequests[2].fail("Network connection lost")');
  // Analysis drops its Eval after consuming the null result, acknowledging via abort.
  // This waits for the error to be processed, rather than only observing loading fallback.
  await waitFor('imageModeRequests[2].signal.aborted');
  assert.equal(await evaluate(media), 'dark', 'network failure retains the caller fallback in MediaTheme');
  assert.match(await evaluate(`${demo}.textContent`), /Sky behind the caption: dark/);

  await toggle();
  await waitFor(`imageModeRequests.length === 4 && ${media} === 'dark'`);
  await evaluate('imageModeRequests[3].fail("No Access-Control-Allow-Origin header")');
  await waitFor('imageModeRequests[3].signal.aborted');
  assert.equal(await evaluate(media), 'dark', 'CORS rejection retains fallback, not the previous light detection');

  await toggle();
  await waitFor('imageModeRequests.length === 5');
  await evaluate('imageModeRequests[4].release()');
  await waitFor('imageModeRequests[4].signal.aborted');
  await toggle();
  await waitFor('imageModeRequests.length === 6');
  await evaluate('imageModeRequests[5].release()');
  await waitFor(`${media} === 'light' && imageModeRequests[5].signal.aborted`);
  assert.match(await evaluate(`${demo}.textContent`), /Sky behind the caption: light/,
    'successful source analysis recovers after both failure categories');
  assert.equal(await evaluate(`${demo}.querySelector('canvas') === null`), true);
  assert.deepEqual(exceptions, []);
  console.log('useImageMode: source changes reanalyze, failures retain MediaTheme fallback, and later success recovers');
});
