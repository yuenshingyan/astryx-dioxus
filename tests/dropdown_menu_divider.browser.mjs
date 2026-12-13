import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {writeFile} from 'node:fs/promises';
import {join} from 'node:path';
import {withTarget} from './card_metrics.mjs';

const layouts = {
  wide: {width: 1024, height: 768, direction: 'ltr'},
  rtl: {width: 1024, height: 768, direction: 'rtl'},
  narrow: {width: 320, height: 720, direction: 'ltr'},
};
const modes = ['light', 'dark'];
const requestedLayout = process.env.DIVIDER_LAYOUT;
const requestedMode = process.env.DIVIDER_MODE;
assert.ok(requestedLayout === undefined || Object.hasOwn(layouts, requestedLayout), `Unknown divider layout: ${requestedLayout}`);
assert.ok(requestedMode === undefined || modes.includes(requestedMode), `Unknown color scheme: ${requestedMode}`);
const pin = '476a3153417dbf75c565f7df05b0784e94ddd59e';
const storyId = 'core-dropdownmenudivider--menu-separator';
const evidenceDir = process.env.DIVIDER_EVIDENCE_DIR;
const referenceUrl = process.env.DIVIDER_REFERENCE_URL;

async function configure({send}, {width, height, mode}) {
  await send('Emulation.setDeviceMetricsOverride', {width, height, deviceScaleFactor: 1, mobile: false});
  await send('Emulation.setEmulatedMedia', {features: [
    {name: 'prefers-color-scheme', value: mode}, {name: 'prefers-reduced-motion', value: 'reduce'},
  ]});
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
}

function measureRule(node) {
  const line = node.firstElementChild;
  const rule = line.getBoundingClientRect();
  const bounds = node.closest('[role="menu"]').getBoundingClientRect();
  const before = node.previousElementSibling.getBoundingClientRect();
  const after = node.nextElementSibling.getBoundingClientRect();
  const x = Math.floor(bounds.left + scrollX);
  const y = Math.floor(bounds.top + scrollY);
  const bandTop = Math.ceil(before.bottom + scrollY);
  return {
    ruleWidth: rule.width,
    ruleThickness: rule.height,
    beforeGap: rule.top - before.bottom,
    afterGap: after.top - rule.bottom,
    paint: getComputedStyle(line).backgroundColor,
    clip: {x, y, width: Math.ceil(bounds.right + scrollX) - x,
      height: Math.ceil(bounds.bottom + scrollY) - y, scale: 1},
    // Sample the rule and both gap bands without comparing parent-owned menu
    // corners, shadows or label glyphs. The separate width check uses the full rule.
    band: {x: Math.floor((rule.left + rule.right) / 2 + scrollX) - x - 4,
      y: bandTop - y, width: 8, height: Math.floor(after.top + scrollY) - bandTop,
      ruleRow: Math.floor((rule.top + rule.bottom) / 2 + scrollY) - bandTop},
  };
}

async function settlePaint({evaluate}) {
  await evaluate(`(async () => {
    const style = document.createElement('style');
    style.textContent = '*, *::before, *::after { animation-duration: 0s !important; animation-delay: 0s !important; transition-duration: 0s !important; transition-delay: 0s !important; }';
    document.head.append(style);
    await document.fonts.ready;
    await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
  })()`);
}

async function capture({send}, {clip}) {
  const {data} = await send('Page.captureScreenshot', {format: 'png', fromSurface: true, clip, captureBeyondViewport: true});
  return data;
}

async function checkShowcase(target, {layout, width, height, direction, mode}) {
  const {send, evaluate, waitFor, exceptions} = target;
  await configure(target, {width, height, mode});
  const navigation = await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8143'});
  assert.ok(!navigation.errorText, navigation.errorText);
  const story = `document.getElementById('dropdown-menu-divider-example')`;
  const divider = `${story}.querySelector('[data-testid="dropdown-menu-divider-evidence"]')`;
  const trigger = `${story}.querySelector('[aria-haspopup="menu"]')`;
  const menu = `${divider}.closest('[role="menu"]')`;
  const focused = `document.activeElement.textContent.trim()`;
  const arrow = async (key, windowsVirtualKeyCode) => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key, code: key, windowsVirtualKeyCode});
    }
  };
  await waitFor(`!!${story} && !!${divider} && !!${trigger}`);
  assert.equal(await evaluate(`${trigger}.textContent.trim()`), 'Open divider evidence');
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  await evaluate(`(async () => {
    const story = ${story};
    story.dir = ${JSON.stringify(direction)};
    story.style.colorScheme = ${JSON.stringify(mode)};
    await document.fonts.ready;
    const trigger = ${trigger};
    trigger.scrollIntoView({block: 'center', inline: 'nearest'});
    trigger.focus({preventScroll: true});
  })()`);
  await arrow('ArrowDown', 40);
  await waitFor(`${menu}.matches(':popover-open') && ${focused} === 'Edit'`);
  await arrow('ArrowDown', 40);
  await waitFor(`${focused} === 'Delete'`);
  await arrow('ArrowUp', 38);
  await waitFor(`${focused} === 'Edit'`);
  assert.ok(await evaluate(`${divider}.focus(); document.activeElement === ${menu}.querySelector('[role="menuitem"]')`));
  await arrow('Escape', 27);
  await waitFor(`!${menu}.matches(':popover-open') && document.activeElement === ${trigger}`);

  // Open with a native pointer click, as in the pinned MenuSeparator story.
  const point = await evaluate(`(() => {
    const {left, top, width, height} = ${trigger}.getBoundingClientRect();
    return {x: left + width / 2, y: top + height / 2};
  })()`);
  assert.ok(await evaluate(`${trigger}.contains(document.elementFromPoint(${point.x}, ${point.y}))`));
  await send('Input.dispatchMouseEvent', {type: 'mousePressed', ...point, button: 'left', buttons: 1, clickCount: 1});
  await send('Input.dispatchMouseEvent', {type: 'mouseReleased', ...point, button: 'left', clickCount: 1});
  // Native pointer opening focuses the menu until the user moves onto a row.
  await waitFor(`${menu}.matches(':popover-open') && document.activeElement === ${menu}`);
  await settlePaint(target);
  const {geometry, ...observed} = await evaluate(`(() => {
    const node = ${divider};
    const menu = ${menu};
    const css = getComputedStyle(node);
    const line = node.firstElementChild;
    const paint = getComputedStyle(line).backgroundColor;
    const rootBox = node.getBoundingClientRect();
    const rule = line.getBoundingClientRect();
    const bounds = menu.getBoundingClientRect();
    return {
      geometry: (${measureRule})(node),
      theme: ${story}.dataset.astryxTheme,
      viewport: [innerWidth, innerHeight],
      direction: css.direction,
      mode: css.colorScheme,
      rows: [...menu.children].map(child => child.matches('[role="separator"]')
        ? child.getAttribute('role') : child.textContent.trim()),
      destructive: node.nextElementSibling.dataset.variant,
      targets: ['astryx-divider', 'astryx-dropdown-menu-divider'].every(name => node.classList.contains(name)),
      semantics: [node.getAttribute('role'), node.getAttribute('aria-orientation'), node.getAttribute('tabindex')],
      margins: [css.marginBlockStart, css.marginBlockEnd],
      spacingToken: css.getPropertyValue('--spacing-1').trim(),
      hasFullRule: rule.height === 1 && rule.width > 0 && rule.width === rootBox.width,
      hasPaint: paint !== 'transparent' && paint !== 'rgba(0, 0, 0, 0)',
      fits: bounds.left >= -1 && bounds.right <= innerWidth + 1 && menu.scrollWidth <= menu.clientWidth + 1
        && bounds.top >= -1 && bounds.bottom <= innerHeight + 1
        && rootBox.left >= bounds.left - 1 && rootBox.right <= bounds.right + 1,
    };
  })()`);
  assert.deepEqual(observed, {
    theme: 'neutral', viewport: [width, height], direction, mode, rows: ['Edit', 'separator', 'Delete'],
    destructive: 'destructive', targets: true, semantics: ['separator', 'horizontal', null],
    margins: ['4px', '4px'], spacingToken: '0.25rem', hasFullRule: true, hasPaint: true, fits: true,
  });
  assert.ok(geometry.beforeGap >= 0 && geometry.afterGap >= 0, JSON.stringify(geometry));
  const {root} = await send('DOM.getDocument');
  const {nodeId} = await send('DOM.querySelector', {nodeId: root.nodeId, selector: '#dropdown-menu-divider-demo'});
  const {nodes} = await send('Accessibility.getPartialAXTree', {nodeId, fetchRelatives: false});
  assert.equal(nodes[0].ignored, false);
  assert.equal(nodes[0].role.value, 'separator');
  assert.equal(nodes[0].name?.value ?? '', '');
  const png = evidenceDir || referenceUrl ? await capture(target, geometry) : null;
  if (evidenceDir) {
    const filename = join(evidenceDir, `neutral-${mode}-${layout}`);
    await writeFile(`${filename}.png`, Buffer.from(png, 'base64'));
    await writeFile(`${filename}.json`, `${JSON.stringify({...observed, rule: geometry}, null, 2)}\n`);
  }
  const signature = separator => evaluate(`(() => {
    const node = ${separator};
    const clone = node.cloneNode(true);
    clone.removeAttribute('id');
    clone.removeAttribute('data-testid');
    const css = getComputedStyle(node);
    const rule = node.firstElementChild.getBoundingClientRect();
    return [clone.outerHTML, css.marginBlockStart, css.marginBlockEnd,
      rule.height, rule.width > 0 && rule.width === node.getBoundingClientRect().width];
  })()`);
  const compound = await signature(divider);
  await arrow('Escape', 27);
  await waitFor(`!${menu}.matches(':popover-open')`);
  for (const [section, firstRow, adjacentRows] of [
    ['dropdown-menu-actions', 'Edit', ['Archive', 'Delete']],
    ['breadcrumbs-menu', 'Design', ['Engineering', 'Data']],
  ]) {
    const control = `document.querySelector('#${section} [aria-haspopup="menu"]')`;
    const surface = `document.getElementById(${control}.getAttribute('aria-controls'))`;
    await waitFor(control);
    await evaluate(`${control}.scrollIntoView({block: 'center', inline: 'nearest'}); ${control}.focus({preventScroll: true})`);
    await arrow('ArrowDown', 40);
    await waitFor(`${surface}.matches(':popover-open') && ${focused} === '${firstRow}'`);
    const dataDivider = `${surface}.querySelector('[role="separator"]')`;
    assert.equal(await evaluate(`${surface}.querySelectorAll('[role="separator"]').length`), 1);
    assert.deepEqual(await evaluate(`(() => {
      const separator = ${dataDivider};
      return [separator.previousElementSibling?.textContent.trim(), separator.nextElementSibling?.textContent.trim()];
    })()`), adjacentRows, `${section} data separator must stay between the authored rows`);
    assert.deepEqual(await signature(dataDivider), compound, `${section} data separator differs from compound`);
    await arrow('Escape', 27);
    await waitFor(`!${surface}.matches(':popover-open') && document.activeElement === ${control}`);
  }
  assert.deepEqual(exceptions, []);
  console.log(`DropdownMenuDivider: Neutral ${mode} ${layout} story and DropdownMenu/BreadcrumbItem data parity passed`);
  return {png, geometry};
}

async function checkReference(target, base, {mode, direction, width, height}) {
  const {send, evaluate, waitFor, exceptions} = target;
  await configure(target, {width, height, mode});
  const url = new URL('iframe.html', base);
  url.search = new URLSearchParams({id: storyId, viewMode: 'story',
    globals: `colorMode:${mode};astryxTheme:neutral;direction:${direction}`});
  const navigation = await send('Page.navigate', {url: url.href});
  assert.ok(!navigation.errorText, navigation.errorText);
  const divider = `document.querySelector('[data-testid="dropdown-menu-divider-evidence"]')`;
  // MenuSeparator's play function opens the menu. A hidden/closed fixture is not a baseline.
  await waitFor(`${divider}?.checkVisibility() && ${divider}.getBoundingClientRect().width > 0`);
  await send('Page.bringToFront');
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x: 0, y: 0});
  await settlePaint(target);
  const observed = await evaluate(`(() => {
    const node = ${divider};
    return {
      theme: document.querySelector('[data-astryx-theme]')?.dataset.astryxTheme,
      mode: document.documentElement.dataset.theme,
      direction: getComputedStyle(node).direction,
      viewport: [innerWidth, innerHeight],
      rows: [...node.parentElement.children].map(child => [child.getAttribute('role'), child.textContent.trim()]),
      destructive: node.nextElementSibling.dataset.variant,
      geometry: (${measureRule})(node),
    };
  })()`);
  const {geometry, ...state} = observed;
  assert.deepEqual(state, {theme: 'neutral', mode, direction, viewport: [width, height],
    rows: [['menuitem', 'Edit'], ['separator', ''], ['menuitem', 'Delete']], destructive: 'destructive'});
  const png = await capture(target, geometry);
  assert.deepEqual(exceptions, []);
  return {png, geometry};
}

async function compareBands(reference, showcase) {
  async function decode({png, geometry: {clip, band}}) {
    const image = new Image();
    image.src = `data:image/png;base64,${png}`;
    await image.decode();
    if (image.width !== clip.width || image.height !== clip.height ||
        band.ruleRow < 0 || band.ruleRow >= band.height || band.x < 0 || band.y < 0 ||
        band.x + band.width > image.width || band.y + band.height > image.height) {
      throw new Error('Divider band is outside the captured menu');
    }
    const context = new OffscreenCanvas(image.width, image.height).getContext('2d');
    context.drawImage(image, 0, 0);
    const pixels = new Uint32Array(context.getImageData(band.x, band.y, band.width, band.height).data.buffer);
    const firstRulePixel = band.ruleRow * band.width;
    return {pixels, rule: pixels.subarray(firstRulePixel, firstRulePixel + band.width)};
  }
  const [expected, actual] = await Promise.all([decode(reference), decode(showcase)]);
  return {
    colors: [new Set(expected.pixels).size, new Set(actual.pixels).size],
    rulePaintMatches: expected.rule.every((pixel, i) => pixel === actual.rule[i]),
    differentPixels: expected.pixels.length === actual.pixels.length
      ? expected.pixels.reduce((count, pixel, i) => count + Number(pixel !== actual.pixels[i]), 0)
      : null,
    pixelCounts: [expected.pixels.length, actual.pixels.length],
  };
}

let referenceBase;
if (referenceUrl) {
  referenceBase = new URL(referenceUrl.endsWith('/') ? referenceUrl : `${referenceUrl}/`);
  assert.ok(referenceBase.protocol === 'http:' && ['localhost', '127.0.0.1', '[::1]'].includes(referenceBase.hostname),
    'DIVIDER_REFERENCE_URL must point to a locally served pinned Storybook build');
  const stamp = await fetch(new URL('astryx-build-sha.txt', referenceBase), {redirect: 'error', signal: AbortSignal.timeout(5000)});
  assert.ok(stamp.ok, `Pinned Storybook SHA stamp returned HTTP ${stamp.status}`);
  assert.equal((await stamp.text()).trim(), pin, 'Storybook was not built from the pinned upstream revision');
} else {
  console.log('BLOCKED: pinned raster comparison requires DIVIDER_REFERENCE_URL (SHA-stamped Storybook build). Running Neutral showcase assertions only.');
}

const failures = [];
const pngHash = png => createHash('sha256').update(png, 'base64').digest('hex');
for (const mode of requestedMode ? [requestedMode] : modes) {
  for (const layout of requestedLayout ? [requestedLayout] : Object.keys(layouts)) {
    const cell = {mode, layout, ...layouts[layout]};
    const showcase = await withTarget(target => checkShowcase(target, cell));
    if (!referenceBase) continue;
    await withTarget(async target => {
      const reference = await checkReference(target, referenceBase, cell);
      const comparison = await target.evaluate(`(${compareBands})(${JSON.stringify(reference)}, ${JSON.stringify(showcase)})`);
      const report = {pin, storyId, browser: target.browser.Browser, cell, comparison,
        reference: {...reference.geometry, pngSha256: pngHash(reference.png)},
        showcase: {...showcase.geometry, pngSha256: pngHash(showcase.png)}};
      if (evidenceDir) {
        const filename = join(evidenceDir, `neutral-${mode}-${layout}-pinned`);
        await writeFile(`${filename}.png`, Buffer.from(reference.png, 'base64'));
        await writeFile(`${filename}.json`, `${JSON.stringify(report, null, 2)}\n`);
      }
      console.log(JSON.stringify(report));
      const expectedGeometry = ['ruleWidth', 'ruleThickness', 'beforeGap', 'afterGap'];
      const mismatches = expectedGeometry.filter(key => showcase.geometry[key] !== reference.geometry[key]);
      if (!comparison.colors.every(count => count > 1)) mismatches.push('blank raster band');
      if (!comparison.rulePaintMatches) mismatches.push('decoded rule-row RGBA paint');
      if (comparison.differentPixels !== 0) mismatches.push('decoded rule/gap RGBA band');
      if (mismatches.length) failures.push(`Neutral ${mode}/${layout}: ${mismatches.join(', ')}`);
    });
  }
}
assert.deepEqual(failures, [], 'Pinned MenuSeparator comparisons differed (see per-cell capture reports)');
