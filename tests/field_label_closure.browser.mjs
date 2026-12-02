import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {withTarget} from './card_metrics.mjs';

const reference = readFileSync(new URL('./fixtures/field-label-closure/reference.html', import.meta.url), 'utf8');
const clip = {x: 0, y: 0, width: 340, height: 160, scale: 1};

function mountFrame(html, scheme, {width, height}) {
  document.getElementById('field-label-capture')?.remove();
  const frame = document.createElement('div');
  frame.id = 'field-label-capture';
  frame.style.cssText = `display:block;position:fixed;inset:0 auto auto 0;z-index:2147483647;isolation:isolate;`
    + `width:${width}px;height:${height}px;overflow:hidden;direction:ltr;color-scheme:${scheme};`;
  const column = document.createElement('div');
  column.style.cssText = 'display:flex;flex-direction:column;gap:8px;padding:8px;';
  const probe = document.createElement('div');
  probe.style.cssText = 'height:20px;background:#3d75b1;';
  if (html !== null) {
    // Isolate the flattened pinned styles from every port selector and token.
    frame.style.background = 'light-dark(#fff, #1f1f22)';
    const shadow = frame.attachShadow({mode: 'open'});
    column.innerHTML = html;
    column.querySelector('[data-hidden-stack]').append(probe);
    shadow.append(column);
  } else {
    frame.className = 'astryx-theme';
    frame.dataset.astryxTheme = 'core';
    frame.style.background = 'var(--color-background-surface)';
    const basic = document.getElementById('field-label-basic').cloneNode(true);
    const disabled = document.querySelector('label[for="field-label-disabled"]').cloneNode(true);
    const hidden = document.getElementById('field-label-hidden-stack').cloneNode(true);
    // Caller-owned input paint is not under test. Use the same layout probe
    // after the actual hidden label group to catch any leaked row or gap.
    hidden.querySelector('input').replaceWith(probe);
    column.append(basic, disabled, hidden);
    frame.append(column);
  }
  document.body.append(frame);
}

async function compareFrames(referencePng, portPng, {width, height}) {
  async function decode(png) {
    const image = new Image();
    image.src = `data:image/png;base64,${png}`;
    await image.decode();
    if (image.width !== width || image.height !== height) {
      throw new Error(`Unexpected capture size: ${image.width}×${image.height}`);
    }
    const context = new OffscreenCanvas(width, height).getContext('2d');
    context.drawImage(image, 0, 0);
    return context.getImageData(0, 0, width, height).data;
  }
  const [expected, actual] = await Promise.all([decode(referencePng), decode(portPng)]);
  const mismatch = expected.findIndex((value, i) => value !== actual[i]);
  return mismatch === -1 ? null : {
    x: Math.floor(mismatch / 4) % width, y: Math.floor(mismatch / 4 / width),
    channel: mismatch % 4, expected: expected[mismatch], actual: actual[mismatch],
  };
}

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8146'});
  await send('Page.bringToFront');
  await waitFor(`!!document.querySelector('#field-label-hidden-stack input') &&
    !!document.querySelector('#field-label-basic label') &&
    getComputedStyle(document.querySelector('#field-label-basic label')).display === 'flex'`);

  const {root} = await send('DOM.getDocument');
  async function axControl(id) {
    const {nodeId} = await send('DOM.querySelector', {nodeId: root.nodeId, selector: `input#${id}`});
    assert.notEqual(nodeId, 0, id);
    const {nodes: [control]} = await send('Accessibility.getPartialAXTree', {nodeId, fetchRelatives: false});
    assert.equal(control.ignored, false, id);
    return {name: control.name?.value, description: control.description?.value};
  }
  assert.deepEqual(await axControl('field-label-search'), {name: 'Search', description: 'Search the catalog'});
  const phone = await axControl('field-label-phone');
  assert.match(phone.name, /^Phone number\s*Optional$/);
  assert.equal(phone.description, 'Include country code for international numbers');
  assert.deepEqual(await evaluate(`['field-label-showcase-email', 'field-label-disabled'].map(id =>
    getComputedStyle(document.querySelector('label[for="' + id + '"]')).cursor)`), ['pointer', 'default']);

  assert.equal(await evaluate('getComputedStyle(document.documentElement).fontSize'), '16px');
  for (const scheme of ['light', 'dark']) {
    async function capture(html) {
      await evaluate(`(${mountFrame})(${JSON.stringify(html)}, ${JSON.stringify(scheme)}, ${JSON.stringify(clip)})`);
      await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve(true))))');
      const {data} = await send('Page.captureScreenshot', {format: 'png', clip, captureBeyondViewport: false});
      return data;
    }
    const expected = await capture(reference);
    const actual = await capture(null);
    const mismatch = await evaluate(`(${compareFrames})(${JSON.stringify(expected)}, ${JSON.stringify(actual)}, ${JSON.stringify(clip)})`);
    assert.equal(mismatch, null, `${scheme}: FieldLabel paint/layout mismatch ${JSON.stringify(mismatch)}`);
  }
  assert.deepEqual(exceptions, []);
  console.log('FieldLabel: pinned light/dark raster, native control AX names/descriptions, and disabled cursor passed');
});
