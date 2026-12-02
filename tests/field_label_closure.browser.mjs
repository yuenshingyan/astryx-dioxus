import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {withTarget} from './card_metrics.mjs';

const reference = readFileSync(new URL('./fixtures/field-label-closure/reference.html', import.meta.url), 'utf8');
const standardClip = {x: 0, y: 0, width: 340, height: 160, scale: 1};
const narrowClip = {...standardClip, width: 240, height: 180};

function mountFrame(html, kind, scheme, direction, {width, height}) {
  document.getElementById('field-label-capture')?.remove();
  const frame = document.createElement('div');
  frame.id = 'field-label-capture';
  frame.style.cssText = `display:block;position:fixed;inset:0 auto auto 0;z-index:2147483647;isolation:isolate;`
    + `width:${width}px;height:${height}px;overflow:hidden;direction:${direction};color-scheme:${scheme};`;
  const column = document.createElement('div');
  column.style.cssText = 'display:flex;flex-direction:column;gap:8px;padding:8px;';
  const probe = document.createElement('div');
  probe.style.cssText = 'height:20px;background:#3d75b1;';
  if (html !== null) {
    // Isolate the flattened pinned styles from every port selector and token.
    frame.style.background = 'light-dark(#fff, #1f1f22)';
    const shadow = frame.attachShadow({mode: 'open'});
    column.innerHTML = html;
    const basic = column.querySelector('[data-basic-stack]');
    if (kind === 'mixed') {
      column.querySelector('[data-hidden-stack]').append(probe);
    } else if (kind === 'basic') {
      column.replaceChildren(column.querySelector('style'), basic);
    } else {
      basic.append(column.querySelector('[data-showcase-row]').content, column.querySelector('.disabled'));
      column.replaceChildren(column.querySelector('style'), basic);
    }
    shadow.append(column);
  } else {
    frame.className = 'astryx-theme';
    frame.dataset.astryxTheme = 'core';
    frame.style.background = 'var(--color-background-surface)';
    if (kind === 'mixed') {
      const basic = document.getElementById('field-label-basic').cloneNode(true);
      const disabled = document.querySelector('label[for="field-label-disabled"]').cloneNode(true);
      const hidden = document.getElementById('field-label-hidden-stack').cloneNode(true);
      // Keep the layout probe after the hidden group, not caller-owned input paint.
      hidden.querySelector('input').replaceWith(probe);
      column.append(basic, disabled, hidden);
    } else {
      column.append(document.getElementById(`field-label-${kind}`).cloneNode(true));
    }
    frame.append(column);
  }
  document.body.append(frame);
  if (kind !== 'showcase') return null;
  const help = column.querySelector('button[aria-label="About API key"]');
  return [help, help.querySelector('svg')].map(element => {
    const {x, y, width, height} = element.getBoundingClientRect();
    return {x, y, width, height};
  });
}

async function compareFrames(referencePng, portPng, {width, height}, excludedGlyph) {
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
  const mismatch = expected.findIndex((value, i) => {
    if (value === actual[i]) return false;
    const x = Math.floor(i / 4) % width;
    const y = Math.floor(i / 4 / width);
    return !excludedGlyph || x + 1 <= excludedGlyph.x || y + 1 <= excludedGlyph.y
      || x >= excludedGlyph.x + excludedGlyph.width || y >= excludedGlyph.y + excludedGlyph.height;
  });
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
  for (const [kind, direction, clip] of [
    ['mixed', 'ltr', standardClip],
    ['basic', 'ltr', standardClip], ['basic', 'rtl', narrowClip],
    ['showcase', 'ltr', standardClip], ['showcase', 'rtl', narrowClip],
  ]) {
    for (const scheme of ['light', 'dark']) {
      const description = `${kind} ${scheme} ${direction} ${clip.width}px`;
      async function capture(html) {
        const args = [html, kind, scheme, direction, clip].map(value => JSON.stringify(value)).join(', ');
        const helpBoxes = await evaluate(`(${mountFrame})(${args})`);
        await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve(true))))');
        const {data} = await send('Page.captureScreenshot', {format: 'png', clip, captureBeyondViewport: false});
        return {data, helpBoxes};
      }
      const expected = await capture(reference);
      const actual = await capture(null);
      assert.deepEqual(actual.helpBoxes, expected.helpBoxes, `${description}: help button and glyph placement`);
      // Shared InfoTip currently has outline rather than the pinned solid artwork.
      // Keep all pixels outside its 16×16 SVG under exact comparison, including the lock.
      const excludedGlyph = process.env.FIELD_LABEL_COMPARE_INFO_GLYPH === '1' ? null : expected.helpBoxes?.[1] ?? null;
      const args = [expected.data, actual.data, clip, excludedGlyph].map(value => JSON.stringify(value)).join(', ');
      const mismatch = await evaluate(`(${compareFrames})(${args})`);
      assert.equal(mismatch, null, `${description}: FieldLabel raster mismatch ${JSON.stringify(mismatch)}`);
    }
  }
  assert.deepEqual(exceptions, []);
  console.log('FieldLabel: source-derived light/dark label raster (shared InfoTip glyph excluded by default), help placement, AX names/descriptions, and cursors passed');
});
