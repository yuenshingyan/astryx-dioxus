import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {withTarget} from './card_metrics.mjs';

const source = await readFile(new URL('../src/utils/use_streaming_text.js', import.meta.url));
const moduleUrl = `data:text/javascript;base64,${source.toString('base64')}`;

await withTarget(async ({evaluate, send, waitFor, exceptions}) => {
  await evaluate(`(async () => {
    const {createStreamingText} = await import(${JSON.stringify(moduleUrl)});
    // Control only the clock so burst and frame ordering is deterministic.
    let id = 0;
    const frames = new Map();
    window.requestAnimationFrame = fn => { frames.set(++id, fn); return id; };
    window.cancelAnimationFrame = id => frames.delete(id);
    window.makeStream = () => {
      const seen = [''];
      const controller = createStreamingText(text => seen.push(text));
      return {seen, controller};
    };
    window.pendingFrames = () => frames.size;
    window.paint = time => {
      const queued = [...frames.values()];
      frames.clear();
      for (const callback of queued) callback(time);
    };
  })()`);

  const bursts = await evaluate(`(() => {
    const {seen, controller} = makeStream();
    controller.update('hel', 50, false);
    paint(0);
    controller.update('hello wor', 50, false);
    paint(10); paint(59); paint(60); paint(109);
    const beforeBoundary = seen.at(-1);
    paint(110);
    const firstWord = seen.at(-1);
    controller.update('hello world! remainder', 50, false);
    const atArrival = seen.at(-1);
    paint(120);
    // Completing bypasses any unrevealed backlog and cancels the queued frame.
    controller.update('hello world! remainder', 0, false);
    const completed = seen.at(-1);
    controller.update('hello world! remainder again ', 50, false);
    paint(180);
    const resumed = seen.at(-1);
    controller.update('', 50, false);
    const cleared = seen.at(-1);
    controller.update('second response ', 50, false);
    paint(190);
    const restarted = seen.at(-1);
    controller.disconnect();
    paint(1000);
    return {beforeBoundary, firstWord, atArrival, completed, resumed, cleared, restarted,
      last: seen.at(-1), pending: pendingFrames()};
  })()`);
  assert.deepEqual(bursts, {
    beforeBoundary: '', firstWord: 'hello ', atArrival: 'hello ',
    completed: 'hello world! remainder', resumed: 'hello world! remainder',
    cleared: '', restarted: '', last: '', pending: 0,
  });

  const speeds = await evaluate(`(() => {
    const firstFrame = (target, cadence, isFast) => {
      const {seen, controller} = makeStream();
      controller.update(target, cadence, isFast);
      paint(0);
      controller.disconnect();
      return seen.at(-1);
    };
    return {
      natural: firstFrame('a '.repeat(100), 50, false),
      fast: firstFrame('a '.repeat(10), 8, true),
      backlog: firstFrame('a '.repeat(100), 8, true),
      instant: firstFrame('unconfirmed last word', 0, false),
    };
  })()`);
  assert.deepEqual(speeds, {natural: 'a ', fast: 'a a ', backlog: 'a a a ', instant: 'unconfirmed last word'});

  const units = [
    '# Heading ', 'with ', '**bold words** ', '`inline code` ',
    '[link label](https://example.com/a(b))\n\n', '```js\nconst n = 1;\n```\n',
    '- [x] 👩‍💻 ', 'cafe\u0301 ',
  ];
  const snapshots = await evaluate(`(() => {
    const chunks = ${JSON.stringify(units)};
    const {seen, controller} = makeStream();
    let target = '';
    let time = 0;
    for (const chunk of chunks) {
      // Splitting every construct midway must not yield new partial syntax.
      const emoji = chunk.indexOf('👩');
      const middle = emoji === -1 ? Math.floor(chunk.length / 2) : emoji + '👩‍'.length;
      controller.update(target + chunk.slice(0, middle), 8, true);
      for (let i = 0; i < 20; i++) paint(time += 16);
      target += chunk;
      controller.update(target, 8, true);
      for (let i = 0; i < 20; i++) paint(time += 16);
    }
    controller.disconnect();
    return seen;
  })()`);
  let prefix = '';
  assert.deepEqual(snapshots, ['', ...units.map(unit => prefix += unit)]);
  assert.deepEqual(exceptions, []);
  console.log('useStreamingText frame bridge: pacing, burst buffering, atomic syntax and Unicode, completion and cleanup');

  const example = process.env.USE_STREAMING_TEXT_EXAMPLE_URL;
  if (!example) {
    console.log('Skipping Dioxus/Markdown integration; set USE_STREAMING_TEXT_EXAMPLE_URL to the markdown_patterns example.');
    return;
  }
  const motion = value => send('Emulation.setEmulatedMedia', {
    features: [{name: 'prefers-reduced-motion', value}],
  });
  await motion('no-preference');
  await send('Page.navigate', {url: example});
  await waitFor("document.querySelector('#streaming-markdown button')");
  await evaluate(`(() => {
    const section = document.querySelector('#streaming-markdown');
    const preview = section.querySelector('[data-streamed-text]');
    window.preview = preview;
    window.streamHistory = [];
    new MutationObserver(() => {
      const {displayedLength, targetLength} = preview.dataset;
      streamHistory.push({shown: +displayedLength, target: +targetLength, text: preview.textContent,
        isStreaming: section.dataset.streaming === 'true',
        href: preview.querySelector('a')?.getAttribute('href') ?? null});
    }).observe(preview, {attributes: true, childList: true, subtree: true, characterData: true});
    section.querySelector('button').click();
  })()`);
  await waitFor("preview.textContent.includes('Finish with the latest target.') && "
    + "document.querySelector('#streaming-markdown').dataset.streaming === 'false'");
  assert.equal(await evaluate('streamHistory.some(({shown, target}) => shown > 0 && shown < target)'), true);
  assert.equal(await evaluate(`streamHistory.some(({text}) => /[\u002A\u0060\u005B]/.test(text))`), false);
  assert.equal(await evaluate(`preview.querySelector('strong')?.textContent`), 'assistant response');
  assert.equal(await evaluate(`preview.querySelector('code')?.textContent`), 'inline code');
  assert.equal(await evaluate(`preview.querySelector('a')?.getAttribute('href')`), 'https://example.com');
  assert.equal(await evaluate("streamHistory.every(({href}) => href === null || href === 'https://example.com')"), true);

  // All demo bursts leave a word or construct unfinished, so a full target
  // before completion can only be published by bypassing the frame clock.
  await evaluate("streamHistory.length = 0; document.querySelector('#streaming-markdown button').click()");
  await waitFor('streamHistory.some(({shown, target}) => shown > 0 && shown < target)');
  await motion('reduce');
  await waitFor('streamHistory.some(({shown, target, isStreaming}) => isStreaming && target > 0 && shown === target)');
  assert.deepEqual(exceptions, []);
  console.log('useStreamingText Dioxus example: streamed DOM, complete inline markup, reduced-motion bypass');
});
