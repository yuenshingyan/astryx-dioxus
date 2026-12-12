import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';

import {withTarget} from './card_metrics.mjs';

const reference = readFileSync(new URL('./fixtures/chat-tokenized-text-closure/inline-reference.html', import.meta.url), 'utf8');
const clip = {x: 32, y: 32, width: 420, height: 40, scale: 1};

function mountCapture(clip, root, referenceHtml, scheme) {
  document.getElementById('chat-tokenized-text-capture')?.remove();
  const frame = document.createElement('div');
  frame.id = 'chat-tokenized-text-capture';
  frame.dir = 'ltr';
  frame.style.cssText = `position:fixed;z-index:2147483647;pointer-events:none;box-sizing:border-box;
    left:${clip.x}px;top:${clip.y}px;width:${clip.width}px;height:${clip.height}px;
    padding:8px;overflow:hidden;color-scheme:${scheme};background:light-dark(#fff,#1f1f22);
    color:light-dark(#0a1317,#dfe2e5);text-align:left;font:400 14px/1.4286 Figtree,sans-serif;`;
  if (referenceHtml === null) {
    frame.append(root.cloneNode(true));
  } else {
    frame.attachShadow({mode: 'open'}).innerHTML = referenceHtml;
  }
  root.closest('section').append(frame);
  return Array.from(frame.shadowRoot?.querySelectorAll('.badge') ?? [], badge => {
    const {left, top, height} = badge.getBoundingClientRect();
    // Sample inside the left padding at mid-height, away from the label and rounded corners.
    return [Math.floor(left + 5 - clip.x), Math.floor(top + height / 2 - clip.y)];
  });
}

async function compareCaptures(expectedPng, actualPng, {width, height}, samples) {
  const decode = async png => {
    const image = new Image();
    image.src = `data:image/png;base64,${png}`;
    await image.decode();
    if (image.naturalWidth !== width || image.naturalHeight !== height) {
      throw new Error(`Expected ${width}×${height} PNG, got ${image.naturalWidth}×${image.naturalHeight}`);
    }
    const context = new OffscreenCanvas(width, height).getContext('2d');
    context.drawImage(image, 0, 0);
    return context.getImageData(0, 0, width, height).data;
  };
  const [expected, actual] = await Promise.all([decode(expectedPng), decode(actualPng)]);
  const rgba = (pixels, offset) => Array.from(pixels.subarray(offset, offset + 4));
  let firstDifference = null;
  for (let i = 0; i < expected.length; i += 4) {
    if ([0, 1, 2, 3].every(channel => expected[i + channel] === actual[i + channel])) continue;
    firstDifference = {x: (i / 4) % width, y: Math.floor(i / 4 / width),
      expected: rgba(expected, i), actual: rgba(actual, i)};
    break;
  }
  return {firstDifference, backdrop: rgba(expected, 0),
    fills: samples.map(([x, y]) => rgba(expected, (y * width + x) * 4))};
}

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8190'});
  const section = '#chat-tokenized-text-examples';
  const selector = `${section} [role="log"] article[data-sender="system"] .astryx-chat-message-bubble .astryx-chat-tokenized-text`;
  await waitFor(`document.querySelectorAll('${selector}').length === 3`);
  const titles = await evaluate(`Array.from(document.querySelectorAll('${section} h3'), heading => heading.textContent)`);
  assert.deepEqual(titles, ['ChatTokenizedText', 'ChatTokenizedText — Basic', 'ChatTokenizedText — Colors']);
  assert.equal(await evaluate(`document.querySelector('${section} h2').textContent`), 'Chat Tokenized Text');
  const rows = await evaluate(`Array.from(document.querySelectorAll('${selector}'), root => ({
    text: root.textContent,
    display: getComputedStyle(root).display,
    tokens: Array.from(root.querySelectorAll('.astryx-chat-tokenized-text__token'), wrapper => [
      wrapper.textContent, wrapper.firstElementChild.dataset.variant, getComputedStyle(wrapper).display,
      Math.abs(wrapper.getBoundingClientRect().height - Number.parseFloat(getComputedStyle(root).lineHeight)) <= 1 / 64,
    ]),
  }))`);
  const mixed = {
    text: '@Cindy filed #bug and #feature for the sprint', display: 'inline',
    tokens: [['@Cindy', 'blue', 'inline-flex', true], ['#bug', 'red', 'inline-flex', true], ['#feature', 'green', 'inline-flex', true]],
  };
  assert.deepEqual(rows, [mixed, {
    text: 'Assign @Cindy and @Alex as reviewers.', display: 'inline',
    tokens: [['@Cindy', 'blue', 'inline-flex', true], ['@Alex', 'blue', 'inline-flex', true]],
  }, mixed]);
  const basicBadges = await evaluate(`Array.from(document.querySelectorAll('${selector}')[1]
    .querySelectorAll(':scope > .astryx-chat-tokenized-text__token > .astryx-badge'), badge => [
      badge.textContent, badge.dataset.variant,
    ])`);
  assert.deepEqual(basicBadges, [['@Cindy', 'blue'], ['@Alex', 'blue']]);
  await send('Page.bringToFront');
  assert.equal(await evaluate('getComputedStyle(document.documentElement).fontSize'), '16px');
  assert.deepEqual(await evaluate(`Promise.all([[400,14], [500,12]].map(async ([weight, size]) => {
    const faces = await document.fonts.load(weight + ' ' + size + 'px Figtree', '@Cindy filed #bug and #feature for the sprint');
    return faces.some(face => face.family === 'Figtree' && face.status === 'loaded');
  }))`), [true, true], 'use the bundled Figtree for both captures');

  const mixedRecipes = [titles[0], titles[2]];
  for (const scheme of ['light', 'dark']) {
    await send('Emulation.setEmulatedMedia', {features: [
      {name: 'prefers-color-scheme', value: scheme}, {name: 'forced-colors', value: 'none'},
    ]});
    async function capture(title, html) {
      const args = [clip, html, scheme].map(value => JSON.stringify(value));
      const samples = await evaluate(`(() => {
        const heading = Array.from(document.querySelectorAll('${section} h3'))
          .find(node => node.textContent === ${JSON.stringify(title)});
        const log = heading.nextElementSibling;
        if (!log.matches('[role="log"]') || log.querySelectorAll('article').length !== 1) {
          throw new Error('Expected a single message in ' + heading.textContent);
        }
        const root = log.querySelector('article[data-sender="system"] .astryx-chat-message-bubble .astryx-chat-tokenized-text');
        return (${mountCapture})(${args[0]}, root, ${args[1]}, ${args[2]});
      })()`);
      await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
      const {data} = await send('Page.captureScreenshot', {format: 'png', fromSurface: true, clip});
      return {data, samples};
    }

    const expected = await capture(mixedRecipes[0], reference);
    assert.equal(expected.samples.length, 3);
    assert.ok(expected.samples.every(([x, y]) => x >= 0 && x < clip.width && y >= 0 && y < clip.height),
      'all three reference badge samples must lie inside the clip');
    for (const title of mixedRecipes) {
      const actual = await capture(title, null);
      const args = [expected.data, actual.data, clip, expected.samples].map(value => JSON.stringify(value));
      const {firstDifference, backdrop, fills} = await evaluate(`(${compareCaptures})(${args.join(',')})`);
      assert.equal(new Set([backdrop, ...fills].map(pixel => pixel.join(','))).size, 4,
        `${scheme}: the reference must paint three distinct badge fills over the backdrop`);
      assert.equal(firstDifference, null, `${title} (${scheme}): ${JSON.stringify(firstDifference)}`);
    }
  }
  assert.deepEqual(exceptions, []);
  console.log('ChatTokenizedText: example names, inline Badge variants and light/dark Colors/Showcase rasters passed');
});
