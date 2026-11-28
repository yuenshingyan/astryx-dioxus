import assert from 'node:assert/strict';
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
  for (const type of ['mousePressed', 'mouseReleased']) {
    await send('Input.dispatchMouseEvent', {type, ...point, button: 'left', clickCount: 1});
  }
  await waitFor(`${menu}.matches(':popover-open') && ${focused} === 'Edit'`);
  assert.deepEqual(await evaluate(`(() => {
    const node = ${divider};
    const menu = ${menu};
    const css = getComputedStyle(node);
    const line = node.firstElementChild;
    const paint = getComputedStyle(line).backgroundColor;
    const rootBox = node.getBoundingClientRect();
    const rule = line.getBoundingClientRect();
    const bounds = menu.getBoundingClientRect();
    return {
      theme: ${story}.dataset.astryxTheme,
      viewport: [innerWidth, innerHeight],
      direction: css.direction,
      mode: css.colorScheme,
      rows: [...menu.children].map(child => child.matches('[role="separator"]')
        ? child.getAttribute('role') : child.textContent.trim()),
      targets: ['astryx-divider', 'astryx-dropdown-menu-divider'].every(name => node.classList.contains(name)),
      semantics: [node.getAttribute('role'), node.getAttribute('aria-orientation'), node.getAttribute('tabindex')],
      margins: [css.marginBlockStart, css.marginBlockEnd],
      spacingToken: css.getPropertyValue('--spacing-1').trim(),
      hasFullRule: rule.height === 1 && rule.width > 0 && rule.width === rootBox.width,
      hasPaint: paint !== 'transparent' && paint !== 'rgba(0, 0, 0, 0)',
      fits: bounds.left >= -1 && bounds.right <= innerWidth + 1 && menu.scrollWidth <= menu.clientWidth + 1
        && rootBox.left >= bounds.left - 1 && rootBox.right <= bounds.right + 1,
    };
  })()`), {
    theme: 'neutral', viewport: [width, height], direction, mode, rows: ['Edit', 'separator', 'Delete'],
    targets: true, semantics: ['separator', 'horizontal', null], margins: ['4px', '4px'], spacingToken: '0.25rem',
    hasFullRule: true, hasPaint: true, fits: true,
  });
  const {root} = await send('DOM.getDocument');
  const {nodeId} = await send('DOM.querySelector', {nodeId: root.nodeId, selector: '#dropdown-menu-divider-demo'});
  const {nodes} = await send('Accessibility.getPartialAXTree', {nodeId, fetchRelatives: false});
  assert.equal(nodes[0].role.value, 'separator');
  assert.equal(nodes[0].name?.value ?? '', '');
  assert.deepEqual(exceptions, []);
  console.log(`DropdownMenuDivider: Neutral ${mode} ${layout} pointer story, separator geometry and arrow traversal passed`);
});
