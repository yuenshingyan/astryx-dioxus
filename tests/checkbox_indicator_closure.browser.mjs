import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdir, readFile, writeFile} from 'node:fs/promises';
import {join} from 'node:path';

import {withTarget} from './card_metrics.mjs';

const pin = '476a3153417dbf75c565f7df05b0784e94ddd59e';
const viewport = {width: 1024, height: 768, deviceScaleFactor: 1, mobile: false};
const clip = {x: 16, y: 16, width: 40, height: 40, scale: 1};
const checkbox = '.astryx-checkbox-indicator';
const check = `${checkbox}-check`;
const dash = `${checkbox}-dash`;
const radio = '.astryx-radio-indicator';
const restyleCases = [
  ...['brand-unchecked', 'brand-checked', 'brand-disabled'].map(name => [name, `#ci-${name}`, name, checkbox]),
  ...['brand-owner', 'brand-disabled-owner'].map(name => [name, `#ci-${name} + ${checkbox}`, name, checkbox]),
  ...[`${radio}[data-checked]`, `${radio}:not([data-checked])`].map((selector, i) =>
    [`brand-radio-${i ? 'unchecked' : 'checked'}`, `#ci-brand-radio ${selector}`, 'brand-radio', selector]),
];
const cases = [
  ...['unchecked', 'checked', 'mixed', 'disabled'].map(name => [name, `#ci-${name}`, name, checkbox]),
  ...restyleCases,
];

async function setup({send}) {
  await send('Page.bringToFront');
  await send('Emulation.setDeviceMetricsOverride', viewport);
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x: 0, y: 0});
  await send('Network.enable');
}

async function media({send}, forced = false) {
  await send('Emulation.setEmulatedMedia', {features: [
    {name: 'prefers-color-scheme', value: 'light'},
    {name: 'prefers-reduced-motion', value: 'reduce'},
    {name: 'forced-colors', value: forced ? 'active' : 'none'},
  ]});
}

async function assertThemeTargets({evaluate}) {
  // Change the tokens, so matching default pixel values alone cannot pass.
  const styles = `#checkbox-indicator-examples {
    --color-accent: rgb(21, 60, 92); --color-on-accent: rgb(250, 229, 164);
    --color-background-muted: rgb(222, 206, 180); --color-background-surface: rgb(240, 235, 227);
    --color-border-emphasized: rgb(43, 59, 37); --color-border: rgb(114, 118, 101);
    --radius-inner: 6px; --radius-full: 19px; --border-width: 3px;
  }`;
  const result = await evaluate(`(() => {
    const sheet = document.createElement('style');
    sheet.textContent = ${JSON.stringify(styles)};
    document.head.append(sheet);
    try {
      const paint = element => {
        const css = getComputedStyle(element);
        return [css.borderTopLeftRadius, css.borderTopWidth, css.borderTopColor, css.backgroundColor, css.opacity];
      };
      const id = name => document.getElementById('ci-' + name);
      const scope = document.getElementById('checkbox-indicator-scope');
      scope.removeAttribute('data-astryx-indicator-scope');
      try {
        const boxes = ['unchecked', 'checked', 'disabled', 'brand-unchecked', 'brand-checked', 'brand-disabled']
          .map(name => paint(id(name)));
        const hosted = ['brand-owner', 'brand-disabled-owner'].map(name => paint(id(name).nextElementSibling));
        const check = id('checked').querySelector(${JSON.stringify(check)});
        const dash = id('mixed').querySelector(${JSON.stringify(dash)});
        const defaultMarks = [getComputedStyle(check).color, getComputedStyle(dash).backgroundColor];
        sheet.textContent += '#checkbox-indicator-scope .astryx-checkbox-indicator-check { color: var(--color-border); }' +
          '#checkbox-indicator-scope .astryx-checkbox-indicator-dash { background-color: var(--color-accent); }';
        const restyledMarks = [getComputedStyle(check).color, getComputedStyle(dash).backgroundColor];
        const radios = [...id('brand-radio').querySelectorAll('${radio}')].map(root => {
          const dot = root.querySelector('${radio}-dot');
          return [getComputedStyle(root).borderTopWidth,
            dot ? [getComputedStyle(dot).borderTopLeftRadius, getComputedStyle(dot).backgroundColor] : null];
        });
        const brand = ['star', 'star-pending'].map(name => {
          const root = id(name), css = getComputedStyle(root);
          const spinner = root.querySelector('.astryx-spinner');
          return [css.borderTopLeftRadius, css.borderTopWidth, css.borderTopColor, css.color,
            root.getAttribute('aria-hidden'), root.textContent.trim(),
            spinner ? [spinner.dataset.shade, spinner.getAttribute('aria-hidden')] : null];
        });
        return {boxes, hosted, defaultMarks, restyledMarks, radios, brand};
      } finally {
        scope.setAttribute('data-astryx-indicator-scope', '');
      }
    } finally {
      sheet.remove();
    }
  })()`);
  const accent = 'rgb(21, 60, 92)', onAccent = 'rgb(250, 229, 164)', muted = 'rgb(222, 206, 180)';
  const surface = 'rgb(240, 235, 227)', emphasized = 'rgb(43, 59, 37)', border = 'rgb(114, 118, 101)';
  assert.deepEqual(result.boxes, [
    ['6px', '3px', emphasized, surface, '1'], ['6px', '3px', accent, accent, '1'],
    ['6px', '3px', border, muted, '0.5'], ['19px', '2px', emphasized, surface, '1'],
    ['19px', '2px', accent, accent, '1'], ['19px', '2px', accent, muted, '0.5'],
  ]);
  assert.deepEqual(result.hosted, result.boxes.slice(-2));
  assert.deepEqual(result.defaultMarks, [onAccent, onAccent]);
  assert.deepEqual(result.restyledMarks, [border, accent]);
  assert.deepEqual(result.radios, [['2px', ['2px', onAccent]], ['2px', null]]);
  assert.deepEqual(result.brand, [
    ['6px', '3px', emphasized, accent, 'true', '★', null],
    ['6px', '3px', emphasized, accent, 'true', '', ['inherit', 'true']],
  ]);
}

async function assertDirectSingleSelectionExample({evaluate}) {
  const example = await evaluate(`(() => {
    const section = document.querySelector('#checkbox-indicator-examples');
    const heading = [...section.querySelectorAll('h3')].find(h => h.textContent === 'Use radio visuals for single selection');
    const [, emptyCheck, checkedCheck, , emptyRadio, checkedRadio] = heading.nextElementSibling.nextElementSibling.children;
    return {
      check: [emptyCheck.childElementCount, checkedCheck.matches('.astryx-icon')],
      radios: [emptyRadio, checkedRadio].map(root => [root.matches('${radio}'), root.dataset.checked ?? null,
        !!root.querySelector('${radio}-dot')]),
      mixedCheckbox: getComputedStyle(section.querySelector('#ci-mixed ${dash}')).display,
    };
  })()`);
  assert.deepEqual(example, {
    check: [0, true], radios: [[true, null, false], [true, 'checked', true]], mixedCheckbox: 'block',
  });
}

// Stage a rendered indicator in its original ancestor (theme/host) context.
// Only the frame and its backdrop are test CSS; do not set indicator paint.
async function capture({send, evaluate}, selector, hiddenMark = null) {
  await evaluate(`(() => {
    const root = document.querySelector(${JSON.stringify(selector)});
    if (!root || root.getBoundingClientRect().width === 0) throw new Error('Missing visible indicator: ' + ${JSON.stringify(selector)});
    const stage = document.createElement('div');
    stage.id = 'ci-raster-frame';
    stage.style.cssText = 'position:fixed;z-index:2147483647;left:${clip.x}px;top:${clip.y}px;' +
      'width:${clip.width}px;height:${clip.height}px;display:grid;place-items:center;background:white;color-scheme:light';
    const clone = root.cloneNode(true);
    clone.removeAttribute('id');
    const mark = ${JSON.stringify(hiddenMark)};
    if (mark) clone.querySelector(mark).style.visibility = 'hidden';
    stage.append(clone);
    root.parentElement.append(stage);
  })()`);
  try {
    const frame = await evaluate(`(async () => {
      await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
      const {x, y, width, height} = document.getElementById('ci-raster-frame').getBoundingClientRect();
      return [x, y, width, height];
    })()`);
    assert.deepEqual(frame, [clip.x, clip.y, clip.width, clip.height], `${selector}: locate screenshot frame`);
    const {data} = await send('Page.captureScreenshot', {format: 'png', fromSurface: true, clip});
    return data;
  } finally {
    await evaluate('document.getElementById("ci-raster-frame").remove()');
  }
}

async function pixelDiff({evaluate}, a, b) {
  return evaluate(`(${async function compare(a, b, width, height) {
    async function decode(png) {
      const bytes = Uint8Array.from(atob(png), c => c.charCodeAt(0));
      const image = await createImageBitmap(new Blob([bytes], {type: 'image/png'}));
      if (image.width !== width || image.height !== height) throw new Error('Unexpected PNG dimensions');
      const ctx = new OffscreenCanvas(width, height).getContext('2d');
      ctx.drawImage(image, 0, 0);
      image.close();
      return ctx.getImageData(0, 0, width, height).data;
    }
    function luminance(bytes, offset) {
      return [0.2126, 0.7152, 0.0722].reduce((sum, weight, i) => {
        const channel = bytes[offset + i] / 255;
        return sum + weight * (channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4);
      }, 0);
    }
    const [left, right] = await Promise.all([decode(a), decode(b)]);
    let changed = 0, contrastPixels = 0, leftInk = 0, rightInk = 0;
    for (let i = 0; i < left.length; i += 4) {
      const l = luminance(left, i), r = luminance(right, i);
      leftInk += Number(l < 0.99);
      rightInk += Number(r < 0.99);
      if ([0, 1, 2, 3].some(channel => left[i + channel] !== right[i + channel])) {
        changed++;
        if ((Math.max(l, r) + 0.05) / (Math.min(l, r) + 0.05) >= 3) contrastPixels++;
      }
    }
    return {changed, contrastPixels, leftInk, rightInk};
  }})(${[a, b, clip.width, clip.height].map(value => JSON.stringify(value)).join(',')})`);
}

async function assertForcedColorRaster(target) {
  await media(target, true);
  assert.equal(await target.evaluate('matchMedia("(forced-colors: active)").matches'), true);
  for (const [id, mark] of [['ci-checked', check], ['ci-mixed', dash]]) {
    const actual = await capture(target, `#${id}`);
    const unpainted = await capture(target, `#${id}`, mark);
    const raster = await pixelDiff(target, actual, unpainted);
    assert.ok(raster.contrastPixels >= 8, `${id}: expected at least eight mark pixels with 3:1 contrast: ${JSON.stringify(raster)}`);
  }
}

const referencePath = process.env.CHECKBOX_INDICATOR_REFERENCE_HTML;
const upstream = referencePath && await readFile(referencePath, 'utf8');
const reference = upstream && await withTarget(async target => {
  const {send, evaluate} = target;
  await setup(target);
  await media(target);
  await send('Network.setBlockedURLs', {urls: ['http://*', 'https://*']});
  const {frameTree} = await send('Page.getFrameTree');
  await send('Page.setDocumentContent', {frameId: frameTree.frame.id, html: upstream});
  assert.equal(await evaluate('document.querySelector(\'meta[name="astryx-source"]\')?.content'), pin);
  const shots = new Map();
  for (const [name, , frame, selector] of cases) {
    shots.set(name, await capture(target, `[data-ci-reference="${frame}"] ${selector}`));
  }
  return shots;
});

await withTarget(async target => {
  const {browser, send, evaluate, waitFor} = target;
  await setup(target);
  await media(target);
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8122'});
  await waitFor('!!document.querySelector("#ci-brand-radio .astryx-radio-indicator-dot")');
  await waitFor(`getComputedStyle(document.getElementById('ci-brand-checked')).borderTopWidth === '2px' &&
    getComputedStyle(document.getElementById('ci-checked')).width === '24px'`);
  assert.equal(await evaluate('getComputedStyle(document.getElementById("ci-checked")).transitionDuration'), '0s');
  await assertThemeTargets(target);
  await assertDirectSingleSelectionExample(target);
  await assertForcedColorRaster(target);
  console.log('CheckboxIndicator: token-driven targets, direct examples, reduced motion and forced-color raster visibility passed');

  if (!reference) {
    console.log('BLOCKED: pinned raster comparison needs CHECKBOX_INDICATOR_REFERENCE_HTML (see tests/fixtures/checkbox-indicator-closure/README.md)');
    return;
  }
  await media(target);
  const out = process.env.CHECKBOX_INDICATOR_RASTER_DIR;
  if (out) await mkdir(out, {recursive: true});
  const report = [];
  for (const [name, selector] of cases) {
    const expected = reference.get(name);
    const actual = await capture(target, selector);
    if (out) {
      await writeFile(join(out, `${name}-upstream.png`), Buffer.from(expected, 'base64'));
      await writeFile(join(out, `${name}-dioxus.png`), Buffer.from(actual, 'base64'));
    }
    report.push({name, ...await pixelDiff(target, expected, actual)});
  }
  const referenceSha256 = createHash('sha256').update(upstream).digest('hex');
  console.log(JSON.stringify({pin, referenceSha256, browser: browser.Browser, viewport, clip, report}, null, 2));
  for (const {name, changed, leftInk, rightInk} of report) {
    assert.ok(leftInk > 0 && rightInk > 0, `${name}: neither capture may be blank`);
    assert.equal(changed, 0, `${name}: expected identical decoded pixels`);
  }
});
