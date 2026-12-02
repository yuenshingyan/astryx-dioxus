import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {withTarget} from './card_metrics.mjs';

const bridge = await readFile(new URL('../src/hooks/use_media_query/browser.js', import.meta.url));
const moduleUrl = `data:text/javascript;base64,${bridge.toString('base64')}`;
const query = 'print, screen and (width >= 48rem)';
const viewportQuery = 'screen and (min-width: 48rem)';
const widerViewportQuery = 'screen and (min-width: 80rem)';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  const resize = width => send('Emulation.setDeviceMetricsOverride', {
    width, height: 900, deviceScaleFactor: 1, mobile: false,
  });
  const preferences = (scheme, motion) => send('Emulation.setEmulatedMedia', {
    media: 'screen',
    features: [
      {name: 'prefers-color-scheme', value: scheme},
      {name: 'prefers-reduced-motion', value: motion},
    ],
  });
  await resize(1200);
  await preferences('light', 'no-preference');

  await evaluate(`(async () => {
    window.subscribe = (await import(${JSON.stringify(moduleUrl)})).subscribeToMediaQuery;
    window.watchLog = {queries: [], added: 0, removed: 0, a: [], b: [], dark: [], reduce: []};
    const nativeMatchMedia = window.matchMedia;
    window.matchMedia = function (query) {
      watchLog.queries.push(query);
      const list = nativeMatchMedia.call(this, query);
      if (query === ${JSON.stringify(query)}) {
        const add = list.addEventListener.bind(list);
        const remove = list.removeEventListener.bind(list);
        list.addEventListener = (...args) => { watchLog.added++; add(...args); };
        list.removeEventListener = (...args) => { watchLog.removed++; remove(...args); };
      }
      return list;
    };
    window.a = subscribe(${JSON.stringify(query)}, match => watchLog.a.push(match));
    window.b = subscribe(${JSON.stringify(query)}, match => watchLog.b.push(match));
    window.dark = subscribe('(prefers-color-scheme: dark)', match => watchLog.dark.push(match));
    window.reduce = subscribe('(prefers-reduced-motion: reduce)', match => watchLog.reduce.push(match));
    window.matchMedia = nativeMatchMedia;
  })()`);
  assert.deepEqual(await evaluate('watchLog'), {
    queries: [query, '(prefers-color-scheme: dark)', '(prefers-reduced-motion: reduce)'],
    added: 1, removed: 0, a: [true], b: [true], dark: [false], reduce: [false],
  });
  await resize(600);
  await preferences('dark', 'reduce');
  await waitFor('watchLog.a.at(-1) === false && watchLog.b.at(-1) === false && '
    + 'watchLog.dark.at(-1) === true && watchLog.reduce.at(-1) === true');
  await evaluate('a.disconnect()');
  assert.equal(await evaluate('watchLog.removed'), 0, 'the other reader still owns the watch');
  await resize(1200);
  await preferences('light', 'no-preference');
  await waitFor('watchLog.b.at(-1) === true && watchLog.dark.at(-1) === false && '
    + 'watchLog.reduce.at(-1) === false');
  await evaluate('b.disconnect(); b.disconnect(); dark.disconnect(); reduce.disconnect()');
  assert.deepEqual(await evaluate('watchLog'), {
    queries: [query, '(prefers-color-scheme: dark)', '(prefers-reduced-motion: reduce)'],
    added: 1, removed: 1, a: [true, false], b: [true, false, true],
    dark: [false, true, false], reduce: [false, true, false],
  });

  const compatibility = await evaluate(`(() => {
    const original = window.matchMedia;
    const wouldMatch = original.call(window, 'all').matches;
    const missing = [], legacy = [];
    const handlers = new Set();
    const list = {
      matches: false,
      addListener: listener => handlers.add(listener),
      removeListener: listener => handlers.delete(listener),
    };
    try {
      window.matchMedia = undefined;
      subscribe('all', match => missing.push(match)).disconnect();
      window.matchMedia = () => list;
      const watch = subscribe('all', match => legacy.push(match));
      list.matches = true;
      for (const listener of handlers) listener();
      watch.disconnect();
      return {wouldMatch, missing, legacy, listeners: handlers.size};
    } finally {
      window.matchMedia = original;
    }
  })()`);
  assert.deepEqual(compatibility, {
    wouldMatch: true, missing: [false], legacy: [false, true], listeners: 0,
  }, 'even an always-matching query falls back to false without matchMedia');
  assert.deepEqual(exceptions, []);
  console.log('useMediaQuery: native width and preference changes, shared listener cleanup, missing and legacy API');

  const showcase = process.env.USE_MEDIA_QUERY_SHOWCASE_URL;
  if (!showcase) {
    console.log('Skipping compiled useMediaQuery case; set USE_MEDIA_QUERY_SHOWCASE_URL to a preview that mounts UseMediaQueryExamples.');
    return;
  }
  await send('Page.addScriptToEvaluateOnNewDocument', {source: `
    (() => {
      window.viewportReads = [];
      const nativeMatchMedia = window.matchMedia;
      window.matchMedia = function (query) {
        if ([${JSON.stringify(viewportQuery)}, ${JSON.stringify(widerViewportQuery)}].includes(query)) {
          viewportReads.push({query, direction: document.querySelector('#use-media-query-layout')?.dataset.direction});
        }
        return nativeMatchMedia.call(this, query);
      };
    })();
  `});
  await send('Page.navigate', {url: showcase});
  const direction = `document.querySelector('#use-media-query-layout')?.dataset.direction`;
  const color = `document.querySelector('#use-media-query-color')?.textContent`;
  const motion = `document.querySelector('#use-media-query-motion')?.textContent`;
  await waitFor(`${direction} === 'horizontal'`);
  assert.deepEqual(await evaluate('viewportReads'), [{query: viewportQuery, direction: 'vertical'}]);
  await evaluate(`document.querySelector('#use-media-query-examples button').click()`);
  await waitFor(`${direction} === 'vertical' && viewportReads.length === 2`);
  assert.deepEqual(await evaluate('viewportReads.map(read => read.query)'), [viewportQuery, widerViewportQuery]);
  await resize(1400);
  await preferences('dark', 'reduce');
  await waitFor(`${direction} === 'horizontal' && ${color} === 'Dark' && ${motion} === 'Reduce'`);
  await resize(600);
  await preferences('light', 'no-preference');
  await waitFor(`${direction} === 'vertical' && ${color} === 'No dark match' && ${motion} === 'No reduce match'`);
  assert.deepEqual(exceptions, []);
  console.log('useMediaQuery showcase: first client render, changing query, viewport and preference changes');
});
