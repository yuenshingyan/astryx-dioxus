import assert from 'node:assert/strict';
import {writeFile} from 'node:fs/promises';
import {join} from 'node:path';
import {withTarget} from './card_metrics.mjs';

const layouts = {
  wide: {width: 1024, height: 768, direction: 'ltr'},
  rtl: {width: 1024, height: 768, direction: 'rtl'},
  narrow: {width: 320, height: 720, direction: 'ltr'},
};
const layout = process.env.DIVIDER_LAYOUT ?? 'wide';
const mode = process.env.DIVIDER_MODE ?? 'light';
assert.ok(Object.hasOwn(layouts, layout), `Unknown divider layout: ${layout}`);
assert.ok(['light', 'dark'].includes(mode), `Unknown color scheme: ${mode}`);
const {width, height, direction} = layouts[layout];

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Emulation.setDeviceMetricsOverride', {width, height, deviceScaleFactor: 1, mobile: false});
  await send('Emulation.setEmulatedMedia', {features: [
    {name: 'prefers-color-scheme', value: mode}, {name: 'prefers-reduced-motion', value: 'reduce'},
  ]});
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8143'});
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
  const {geometry, ...observed} = await evaluate(`(() => {
    const node = ${divider};
    const menu = ${menu};
    const css = getComputedStyle(node);
    const line = node.firstElementChild;
    const paint = getComputedStyle(line).backgroundColor;
    const rootBox = node.getBoundingClientRect();
    const rule = line.getBoundingClientRect();
    const bounds = menu.getBoundingClientRect();
    const before = node.previousElementSibling.getBoundingClientRect();
    const after = node.nextElementSibling.getBoundingClientRect();
    return {
      geometry: {
        ruleWidth: rule.width,
        ruleThickness: rule.height,
        beforeGap: rule.top - before.bottom,
        afterGap: after.top - rule.bottom,
        paint,
        clip: {x: bounds.left + scrollX, y: bounds.top + scrollY, width: bounds.width, height: bounds.height, scale: 1},
      },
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
  if (process.env.DIVIDER_EVIDENCE_DIR) {
    const filename = join(process.env.DIVIDER_EVIDENCE_DIR, `neutral-${mode}-${layout}`);
    const {clip, ...rule} = geometry;
    const {data} = await send('Page.captureScreenshot', {format: 'png', clip, captureBeyondViewport: true});
    await writeFile(`${filename}.png`, Buffer.from(data, 'base64'));
    await writeFile(`${filename}.json`, `${JSON.stringify({...observed, rule}, null, 2)}\n`);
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
});
