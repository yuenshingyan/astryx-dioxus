import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {gunzipSync} from 'node:zlib';
import {withTarget} from './card_metrics.mjs';

const read = path => readFileSync(new URL(path, import.meta.url));
const reference = JSON.parse(gunzipSync(read('./fixtures/token-closure/reference.json.gz')));
assert.equal(reference.pin, '476a3153417dbf75c565f7df05b0784e94ddd59e');
const font = read('../assets/fonts/Figtree-latin.woff2').toString('base64');
const cases = [
  ['token-showcase', 'Token', 48],
  ['token-clickable', 'Token — Clickable', 96],
  ['token-colors', 'Token — Colors', 256],
  ['token-end-content', 'Token — End Content', 96],
  ['token-icon', 'Token — Icon', 96],
  ['token-removable', 'Token — Removable', 192],
];
const tones = ['Default', 'Red', 'Orange', 'Yellow', 'Green', 'Teal', 'Cyan', 'Blue', 'Purple', 'Pink', 'Gray'];
const details = [
  ['Bug', 'red', 'Reports that something is not working as expected.'],
  ['Feature', 'blue', 'Requests for new capabilities.'],
  ['Enhancement', 'green', 'Improvements to existing capabilities.'],
  ['Documentation', 'gray', 'Updates to guides and reference materials.'],
];

function stageRecipe(host, recipe, height, mode) {
  document.getElementById('token-pixel-stage')?.remove();
  const stage = document.createElement('div');
  stage.id = 'token-pixel-stage';
  stage.style.cssText = `position:fixed;z-index:2147483647;left:0;top:0;width:424px;height:${height}px;
    padding:8px;box-sizing:border-box;overflow:hidden;background:var(--color-background-surface);
    color-scheme:${mode};font-family:var(--font-family-body);-webkit-font-smoothing:antialiased;`;
  const clone = recipe.cloneNode(true);
  clone.removeAttribute('id');
  stage.append(clone);
  // The pinned clickable recipe has no details readout. Its local behavior is
  // tested separately, so the added output is not part of the idle raster.
  stage.querySelector('output')?.remove();
  // Undo is a caller-owned addition, absent from the pinned two-group recipe.
  if (recipe.id === 'token-removable') clone.lastElementChild.remove();
  host.append(stage);
}

async function comparePixels(expected, actual) {
  async function decode(base64) {
    const image = new Image();
    image.src = `data:image/png;base64,${base64}`;
    await image.decode();
    const canvas = new OffscreenCanvas(image.width, image.height);
    const context = canvas.getContext('2d');
    context.drawImage(image, 0, 0);
    return context.getImageData(0, 0, canvas.width, canvas.height);
  }
  const [a, b] = await Promise.all([decode(expected), decode(actual)]);
  const dimensions = [[a.width, a.height], [b.width, b.height]];
  if (a.width !== b.width || a.height !== b.height) return {dimensions};
  const rgb = [0, 1, 2];
  let ink = 0;
  let changed = 0;
  for (let i = 0; i < a.data.length; i += 4) {
    if (rgb.some(c => a.data[i + c] !== a.data[c] || b.data[i + c] !== b.data[c])) ink++;
    if (rgb.some(c => Math.abs(a.data[i + c] - b.data[i + c]) > 3)) changed++;
  }
  return {dimensions, ink, changed};
}

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'reduce'}]});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8136'});
  await waitFor(`document.querySelector('#token-end-content .astryx-badge')`);
  await send('Page.bringToFront');
  await waitFor(`document.hasFocus()`);
  // The full showcase can still reflow as fonts load. Settle layout before
  // scrolling to native input targets, rather than clicking stale coordinates.
  await evaluate(`document.fonts.ready.then(() => void 0)`);
  const q = selector => `document.querySelector(${JSON.stringify(selector)})`;
  const readout = `${q('#token-clickable output')}.textContent`;
  assert.equal(await evaluate(readout), '');
  for (const [id, title] of cases) {
    assert.equal(await evaluate(`${q(`#${id}`)}.previousElementSibling.textContent`), title);
  }
  const recipe = (id, body) => evaluate(`(() => { const recipe = ${q(`#${id}`)};
    const tokens = [...recipe.querySelectorAll('.astryx-token')]; ${body} })()`);
  assert.deepEqual(await recipe('token-showcase', `return tokens.map(t => [
    t.querySelector('.astryx-token__label').textContent, t.dataset.color,
    t.querySelector('button')?.getAttribute('aria-label') ?? null, !!t.querySelector('svg')]);`), [
    ['Default', 'default', null, false],
    ['Removable', 'blue', 'Remove Removable', true],
    ['Design', 'purple', null, true],
  ]);
  assert.deepEqual(await recipe('token-clickable', `return tokens.map(t => [
    t.querySelector('button').textContent, t.dataset.color]);`), details.map(([label, tone]) => [label, tone]));
  for (const [index, [label, , description]] of details.entries()) {
    const button = q(`#token-clickable .astryx-token:nth-child(${index + 1}) button`);
    if (index < 2) {
      const point = await evaluate(`(async () => {
        const button = ${button};
        button.scrollIntoView({block: 'center', inline: 'center', behavior: 'instant'});
        // Let the scroll reach the compositor before sending viewport input.
        await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
        const {x, y, width, height} = button.getBoundingClientRect();
        const point = {x: x + width / 2, y: y + height / 2};
        const hit = document.elementFromPoint(point.x, point.y);
        return {...point, isTarget: button.contains(hit), hit: hit?.outerHTML ?? null};
      })()`);
      assert.equal(point.isTarget, true, `${label} pointer target must be unobscured: ${JSON.stringify(point)}`);
      const {x, y} = point;
      await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x, y});
      await send('Input.dispatchMouseEvent', {type: 'mousePressed', button: 'left', clickCount: 1, x, y});
      await send('Input.dispatchMouseEvent', {type: 'mouseReleased', button: 'left', clickCount: 1, x, y});
    } else {
      await evaluate(`${button}.focus()`);
      assert.equal(await evaluate(`document.activeElement === ${button}`), true);
      const enter = index === 2;
      const key = {key: enter ? 'Enter' : ' ', code: enter ? 'Enter' : 'Space', windowsVirtualKeyCode: enter ? 13 : 32};
      await send('Input.dispatchKeyEvent', {...key, type: 'keyDown', text: enter ? '\r' : ' '});
      await send('Input.dispatchKeyEvent', {...key, type: 'keyUp'});
    }
    await waitFor(`${readout} === ${JSON.stringify(`${label}: ${description}`)}`);
  }
  assert.deepEqual(await recipe('token-colors', `return [...recipe.children].map(group => [
    group.firstElementChild.textContent, [...group.querySelectorAll('.astryx-token')].map(t => [
      t.textContent, t.dataset.color, getComputedStyle(t).opacity, getComputedStyle(t).pointerEvents])]);`),
  [['Default', '1', 'auto'], ['Disabled', '0.5', 'none']].map(([caption, opacity, pointer]) =>
    [caption, tones.map(tone => [tone, tone.toLowerCase(), opacity, pointer])]));
  assert.deepEqual(await recipe('token-end-content', `return tokens.map(token => {
    const label = token.firstElementChild;
    const badge = label.nextElementSibling;
    return [label.textContent, token.dataset.color, badge.matches('.astryx-badge'), badge.dataset.variant,
      badge.textContent, badge === token.lastElementChild, badge.getBoundingClientRect().left > label.getBoundingClientRect().right];
  });`), [
    ['Inbox', 'blue', true, 'info', '12', true, true],
    ['Reviews', 'purple', true, 'purple', '3', true, true],
    ['Resolved', 'green', true, 'success', 'Done', true, true],
  ]);
  assert.deepEqual(await recipe('token-icon', `return tokens.map(token => {
    const icon = token.firstElementChild;
    const label = icon.nextElementSibling;
    return [label.textContent, token.dataset.color, icon.matches('.astryx-icon'),
      icon.getAttribute('aria-hidden'), !!icon.querySelector('svg path'),
      getComputedStyle(icon).color === getComputedStyle(token).color,
      icon.getBoundingClientRect().right <= label.getBoundingClientRect().left];
  });`), [
    ['Sarah Chen', 'blue'], ['Featured', 'yellow'], ['Design', 'purple'], ['Verified', 'green'],
  ].map(([label, tone]) => [label, tone, true, 'true', true, true, true]));

  const selections = [
    ['Status: Open', 'green'], ['Priority: High', 'red'], ['Team: Design', 'purple'],
    ['Sarah Chen', 'blue'], ['Alex Rivera', 'blue'], ['Jordan Lee', 'blue'],
  ];
  const selectionState = () => recipe('token-removable', `return tokens.map(token => [
    token.querySelector('.astryx-token__label').textContent, token.dataset.color,
    token.querySelector('button').getAttribute('aria-label'), token.querySelector('button').type]);`);
  const expectedSelections = entries => entries.map(([label, tone]) => [label, tone, `Remove ${label}`, 'button']);
  const undo = q('#token-removable button:not(.astryx-token__remove)');
  const removedOutput = `${q('#token-removable output')}.textContent`;
  const activate = async (button, index) => {
    await evaluate(`${button}.focus()`);
    assert.equal(await evaluate(`document.activeElement === ${button}`), true);
    const key = index % 2 === 0
      ? {key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13, text: '\r'}
      : {key: ' ', code: 'Space', windowsVirtualKeyCode: 32, text: ' '};
    await send('Input.dispatchKeyEvent', {...key, type: 'keyDown'});
    await send('Input.dispatchKeyEvent', {...key, text: undefined, type: 'keyUp'});
  };
  assert.deepEqual(await selectionState(), expectedSelections(selections));
  assert.deepEqual(await recipe('token-removable', `return tokens.map(token => {
    const icon = token.querySelector('button > .astryx-icon');
    const svg = icon?.querySelector('svg');
    const bounds = svg?.getBoundingClientRect();
    return [icon?.dataset.size, icon?.getAttribute('aria-hidden'),
      svg?.getAttribute('stroke-width'), svg?.getAttribute('stroke-linejoin'),
      [...(svg?.querySelectorAll('path') ?? [])].map(path => path.getAttribute('d')),
      bounds?.width, bounds?.height];
  });`), selections.map(() => ['xsm', 'true', '2', 'round', ['M18 6 6 18', 'm6 6 12 12'], 12, 12]),
  'Each Remove uses the pinned decorative 12px close artwork before raster comparison');
  assert.equal(await evaluate(`${undo}.disabled`), true);
  assert.equal(await evaluate(removedOutput), '');
  for (const [index, [label]] of selections.entries()) {
    const button = q(`#token-removable [aria-label="Remove ${label}"]`);
    await activate(button, index);
    await waitFor(`!${button}`);
    assert.deepEqual(await selectionState(), expectedSelections(selections.slice(index + 1)), `Remove only ${label}`);
    assert.equal(await evaluate(removedOutput), `Last removed: ${label}.`);
    assert.equal(await evaluate(`${undo}.disabled`), false);
  }
  for (let index = selections.length - 1; index >= 0; index--) {
    await activate(undo, index);
    await waitFor(q(`#token-removable [aria-label="Remove ${selections[index][0]}"]`));
    assert.deepEqual(await selectionState(), expectedSelections(selections.slice(index)), 'Undo restores original group and order');
    assert.equal(await evaluate(removedOutput), index ? `Last removed: ${selections[index - 1][0]}.` : '');
  }
  assert.equal(await evaluate(`${undo}.disabled`), true);
  // A new cycle must not retain stale history or duplicate restored tokens.
  const sarah = q('#token-removable [aria-label="Remove Sarah Chen"]');
  const point = await evaluate(`(async () => {
    const button = ${sarah};
    button.scrollIntoView({block: 'center', behavior: 'instant'});
    await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
    const {x, y, width, height} = button.getBoundingClientRect();
    const point = {x: x + width / 2, y: y + height / 2};
    return {...point, isTarget: button.contains(document.elementFromPoint(point.x, point.y))};
  })()`);
  assert.equal(point.isTarget, true, 'Recipient Remove pointer target is unobscured');
  for (const type of ['mouseMoved', 'mousePressed', 'mouseReleased']) {
    await send('Input.dispatchMouseEvent', {type, x: point.x, y: point.y, button: type === 'mouseMoved' ? 'none' : 'left', clickCount: 1});
  }
  await waitFor(`${removedOutput} === 'Last removed: Sarah Chen.'`);
  await activate(undo, 1);
  await waitFor(`${undo}.disabled`);
  assert.deepEqual(await selectionState(), expectedSelections(selections));

  await evaluate(`document.activeElement.blur(); window.scrollTo({left: 0, top: 0, behavior: 'instant'});`);
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x: 1000, y: 1000});
  await waitFor(`!document.querySelector('#token-clickable [data-astryx-press]')`);

  const fontCss = `@font-face{font-family:Figtree;src:url(data:font/woff2;base64,${font});font-weight:300 900;}`;
  const inject = css => evaluate(`document.head.appendChild(document.createElement('style')).textContent = ${JSON.stringify(css)}; void 0`);
  const capture = async (host, node, height, mode) => {
    await evaluate(`(${stageRecipe})(${host}, ${node}, ${height}, ${JSON.stringify(mode)})`);
    assert.deepEqual(await evaluate(`(async () => {
      const faces = await Promise.all([400, 500].map(weight => document.fonts.load(weight + ' 12px Figtree')));
      await document.fonts.ready;
      return faces.map(matches => matches.some(face => face.status === 'loaded'));
    })()`), [true, true]);
    assert.ok(await evaluate(`(() => {
      const stage = document.querySelector('#token-pixel-stage');
      const {bottom, right} = stage.getBoundingClientRect();
      return [...stage.querySelectorAll('.astryx-token')].every(t => {
        const bounds = t.getBoundingClientRect();
        return bounds.height > 0 && bounds.width > 0 && bounds.bottom <= bottom && bounds.right <= right;
      });
    })()`), 'No token is clipped by the capture frame');
    return (await send('Page.captureScreenshot', {format: 'png', captureBeyondViewport: false,
      clip: {x: 0, y: 0, width: 424, height, scale: 1}})).data;
  };
  await inject(fontCss);
  const captures = {};
  for (const mode of ['light', 'dark']) {
    captures[mode] = [];
    for (const [id, , height] of cases) {
      captures[mode].push(await capture(q('#token-examples'), q(`#${id}`), height, mode));
    }
  }
  assert.deepEqual(exceptions, []);

  await send('Page.navigate', {url: 'about:blank'});
  await waitFor(`location.href === 'about:blank' && document.readyState === 'complete'`);
  const {frameTree} = await send('Page.getFrameTree');
  await send('Page.setDocumentContent', {frameId: frameTree.frame.id,
    html: '<!doctype html><html lang="en"><head><meta charset="utf-8"></head><body></body></html>'});
  await inject(`${reference.css}\n${fontCss}`);
  const differences = [];
  for (const mode of ['light', 'dark']) {
    await evaluate(`document.body.innerHTML = ${JSON.stringify(reference.markup[mode])}; void 0`);
    for (const [index, [, title, height]] of cases.entries()) {
      const baseline = await capture(q('[data-astryx-theme="neutral"]'), q(`[data-token-reference="${index}"]`), height, mode);
      const result = await evaluate(`(${comparePixels})(${JSON.stringify(baseline)}, ${JSON.stringify(captures[mode][index])})`);
      assert.deepEqual(result.dimensions, [[424, height], [424, height]], `${title} ${mode} capture dimensions`);
      assert.ok(result.ink > 500, `${title} ${mode} must have rendered content`);
      // Budget isolated rounding/antialias edges, not a change to token paint or layout.
      if (result.changed / result.ink > 0.01) {
        differences.push(`${title} ${mode}: ${result.changed} of ${result.ink} painted pixels exceed RGB delta 3`);
      }
    }
  }
  assert.deepEqual(differences, [], `Allowed 1% of painted pixels per recipe:\n${differences.join('\n')}`);
  assert.deepEqual(exceptions, []);
  console.log('Token catalog: content, details, category glyphs, six-selection LIFO undo, and twelve pinned neutral raster comparisons passed');
});
