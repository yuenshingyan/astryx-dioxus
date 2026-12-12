import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';
import {contrast, over} from './contrast/colors.mjs';

async function checkContrast({evaluate, send, center}) {
  // Use a fixed fixture so the sampled backdrop is known. Read resolved CSS,
  // including overlays, rather than assuming the alpha colors are opaque.
  const fixture = 'document.getElementById("segmented-contrast-fixture")';
  const track = `${fixture}.firstElementChild`;
  const label = `${track}.children[0]`;
  const icon = `${track}.children[1]`;
  const selected = `${track}.children[2]`;
  await evaluate(`(() => {
    const source = document.querySelector('#segmented-control-showcase + [role=radiogroup]');
    const iconSource = document.querySelector('#segmented-control-icon-only + [role=radiogroup]');
    const host = document.createElement('div');
    host.id = 'segmented-contrast-fixture';
    host.className = 'astryx-theme';
    host.style.cssText = 'display:block;position:fixed;z-index:9999;inset:8px auto auto 8px;padding:16px';
    const clone = source.cloneNode(true);
    clone.removeAttribute('id');
    for (const attr of ['lens', 'fade', 'transition', 'tracking', 'carry']) clone.removeAttribute('data-segmented-' + attr);
    clone.children[1].replaceWith(iconSource.children[1].cloneNode(true));
    [...clone.children].forEach((item, index) => {
      item.setAttribute('aria-checked', String(index === 2));
      item.tabIndex = index === 2 ? 0 : -1;
    });
    host.append(clone);
    document.body.append(host);
  })()`);
  const sample = (selector, property) => evaluate(`(() => {
    const ctx = document.createElement('canvas').getContext('2d', {willReadFrequently:true});
    const value = getComputedStyle(${selector})[${JSON.stringify(property)}];
    ctx.fillStyle = ${property === 'boxShadow' ? 'value.match(/(?:rgba?|color)\\([^)]*\\)/)[0]' : 'value'};
    ctx.fillRect(0, 0, 1, 1);
    return Array.from(ctx.getImageData(0, 0, 1, 1).data, value => value / 255);
  })()`);
  const moveTo = point => send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...point});
  for (const theme of ['core', 'astryx', 'neutral']) {
    for (const scheme of ['light', 'dark']) {
      for (const backdrop of ['body', 'surface', 'card', 'custom']) {
        const background = backdrop === 'custom' ? (scheme === 'light' ? '#f0e4ff' : '#242126') : `var(--color-background-${backdrop})`;
        await evaluate(`${fixture}.dataset.astryxTheme = '${theme}'; ${fixture}.style.colorScheme = '${scheme}'; ${fixture}.style.background = '${background}'`);
        const behind = await sample(fixture, 'backgroundColor');
        const trackColor = over(await sample(track, 'backgroundColor'), behind);
        const description = `${theme}/${scheme}/${backdrop}`;
        const check = (fore, back, minimum, state) => {
          const ratio = contrast(over(fore, back), back);
          assert.ok(ratio >= minimum, `${description} ${state}: ${ratio.toFixed(2)} < ${minimum}`);
        };
        await moveTo({x: 0, y: 0});
        check(await sample(label, 'color'), trackColor, 4.5, 'rest label');
        check(await sample(icon, 'color'), trackColor, 3, 'icon-only glyph');
        const selectedColor = over(await sample(selected, 'backgroundColor'), trackColor);
        check(await sample(selected, 'color'), selectedColor, 4.5, 'selected label');
        check(await sample(selected, 'boxShadow'), trackColor, 3, 'selection boundary against track');
        check(await sample(selected, 'boxShadow'), selectedColor, 3, 'selection boundary against fill');
        await moveTo(await center(label));
        const hover = await sample(label, 'backgroundColor');
        assert.ok(hover[3] > 0, 'hover overlay paints');
        check(await sample(label, 'color'), over(hover, trackColor), 4.5, 'hover label');
        await evaluate(`${track}.setAttribute('data-segmented-tracking', ''); ${label}.setAttribute('data-segmented-pressed', '')`);
        const pressed = await sample(label, 'backgroundColor');
        assert.ok(pressed[3] > hover[3], 'pressed overlay replaces hover');
        check(await sample(label, 'color'), over(pressed, trackColor), 4.5, 'pressed label');
        await evaluate(`${track}.removeAttribute('data-segmented-tracking'); ${label}.removeAttribute('data-segmented-pressed')`);
        for (const [item, surface] of [[icon, trackColor], [selected, selectedColor]]) {
          await evaluate(`${item}.focus()`);
          assert.equal(await evaluate(`getComputedStyle(${item}).outlineStyle`), 'solid');
          check(await sample(item, 'outlineColor'), surface, 3, 'focus indicator');
        }
      }
    }
  }
  await evaluate(`${fixture}.remove()`);
}

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8259'});
  const group = name => `document.querySelector('#segmented-control-examples [aria-label="${name}"][role=radiogroup]')`;
  const option = (name, value) => `${group(name)}.querySelector('[data-value="${value}"]')`;
  const checked = (name, value) => `${option(name, value)}.getAttribute('aria-checked') === 'true'`;
  const press = async (key, windowsVirtualKeyCode) => {
    for (const type of ['keyDown', 'keyUp']) await send('Input.dispatchKeyEvent', {type, key, code:key, windowsVirtualKeyCode});
  };
  const center = async selector => evaluate(`(() => {
    const box = ${selector}.getBoundingClientRect();
    return {x: box.x + box.width / 2, y: box.y + box.height / 2};
  })()`);
  const mouse = (type, point, pointerType = 'mouse') => send('Input.dispatchMouseEvent', {
    type, ...point, pointerType,
    // This helper only dispatches held drags, never unpressed hover. Keep
    // Chromium's changed button and button mask consistent during movement.
    button: 'left',
    buttons: type === 'mouseReleased' ? 0 : 1,
    clickCount: 1,
  });
  await waitFor(`${group('View mode')}?.hasAttribute('data-segmented-lens')`);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'radio' && node.name?.value === 'Timeline'));
  await evaluate(`${option('View mode', 'grid')}.focus()`);
  await press('ArrowRight', 39);
  await waitFor(checked('View mode', 'list'));
  await press('End', 35);
  await waitFor(checked('View mode', 'table'));
  assert.equal(await evaluate(`${group('View mode')}.querySelectorAll('[tabindex="0"]').length`), 1);
  await evaluate(`${option('Board views', 'board')}.focus()`);
  await press('ArrowLeft', 37);
  await waitFor(checked('Board views', 'timeline'));
  assert.equal(await evaluate(`${option('Board views', 'chart')}.getAttribute('aria-disabled')`), 'true');
  await evaluate(`${option('Board views', 'chart')}.click(); ${option('Board views', 'list')}.click()`);
  assert.ok(await evaluate(checked('Board views', 'timeline')));

  const fill = await evaluate(`(() => {
    const fill = ${group('Time range')};
    return {width: fill.offsetWidth, parent: fill.parentElement.clientWidth,
      items: [...fill.children].map(item => item.getBoundingClientRect().width)};
  })()`);
  assert.equal(fill.width, fill.parent);
  assert.ok(Math.max(...fill.items) - Math.min(...fill.items) < 0.1);
  const narrow = group('Workspace view');
  const narrowGeometry = await evaluate(`(() => {
    const track = ${narrow};
    const parent = track.parentElement;
    const labels = [...track.querySelectorAll('.astryx-segmented-control__label')];
    const truncates = () => labels.some(label => label.scrollWidth > label.clientWidth + 1 &&
      getComputedStyle(label).textOverflow === 'ellipsis');
    const capped = track.offsetWidth === parent.clientWidth && track.scrollWidth === track.clientWidth && truncates();
    const cap = track.closest('.astryx-card').parentElement;
    cap.style.inlineSize = '480px';
    const hugs = track.offsetWidth < parent.clientWidth && !truncates();
    cap.style.removeProperty('inline-size');
    cap.style.inlineSize = '264px';
    return {capped, hugs};
  })()`);
  assert.deepEqual(narrowGeometry, {capped: true, hugs: true});
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'radio' && node.name?.value === 'Overview'));
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'radiogroup' && node.name?.value === 'Workspace view'));

  const archived = 'Archived workspace view';
  await evaluate(`${group(archived)}.scrollIntoView({block: 'center'})`);
  const reason = await evaluate(`${option(archived, 'grid')}.getAttribute('aria-describedby')`);
  assert.ok(reason);
  assert.equal(await evaluate(`${option(archived, 'list')}.getAttribute('aria-describedby')`), reason);
  assert.equal(await evaluate(`${group(archived)}.querySelector('[tabindex="0"]').dataset.value`), 'grid');
  await evaluate(`${option(archived, 'grid')}.focus()`);
  const tip = `document.getElementById(${JSON.stringify(reason)})`;
  await waitFor(`${tip}?.matches(':popover-open')`);
  await press('ArrowRight', 39);
  await evaluate(`${option(archived, 'list')}.click()`);
  assert.ok(await evaluate(checked(archived, 'grid')));
  await evaluate('document.activeElement.blur()');
  await waitFor(`!${tip}?.matches(':popover-open')`);
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...await center(option(archived, 'list'))});
  await waitFor(`${tip}?.matches(':popover-open')`);

  const view = group('View mode');
  const viewItem = value => option('View mode', value);
  await evaluate(`${view}.scrollIntoView({block: 'center'}); ${viewItem('grid')}.click()`);
  await waitFor(checked('View mode', 'grid'));
  for (const pointerType of ['mouse', 'pen']) {
    // Establish the active pointer and focus before measuring. In particular,
    // switching from mouse to pen must not reuse the previous pointer's hover
    // position or coordinates captured before native button focus scrolled.
    await evaluate(`${viewItem('grid')}.focus({preventScroll:true}); ${view}.scrollIntoView({block: 'center', behavior: 'instant'})`);
    const grid = await center(viewItem('grid'));
    const table = await center(viewItem('table'));
    await send('Input.dispatchMouseEvent', {
      type: 'mouseMoved', ...grid, pointerType, button: 'none', buttons: 0,
    });
    assert.ok(await evaluate(`document.elementFromPoint(${grid.x}, ${grid.y})?.closest('[role=radio]') === ${viewItem('grid')}`), `${pointerType} drag starts on Grid`);
    await evaluate(`(() => {
      const track = ${view};
      window.segmentedDragEvents = [];
      const record = event => window.segmentedDragEvents.push({
        type: event.type, pointerId: event.pointerId, pointerType: event.pointerType,
        buttons: event.buttons, x: event.clientX, y: event.clientY,
      });
      track.addEventListener('pointerdown', record, {once:true});
      track.addEventListener('pointermove', record, {once:true});
    })()`);
    await mouse('mousePressed', grid, pointerType);
    await waitFor(`${view}.hasAttribute('data-segmented-tracking')`);
    assert.ok(await evaluate(`${view}.hasAttribute('data-segmented-carry')`), `${pointerType} press carries the checked Grid surface`);
    await mouse('mouseMoved', table, pointerType);
    const events = await evaluate('window.segmentedDragEvents');
    assert.equal(events.length, 2, `${pointerType} delivers down and captured move`);
    assert.equal(events[0].type, 'pointerdown');
    assert.equal(events[1].type, 'pointermove');
    assert.equal(events[1].pointerId, events[0].pointerId, 'movement belongs to the held pointer');
    assert.equal(events[1].pointerType, pointerType);
    assert.equal(events[1].buttons, 1, 'movement retains the primary button');
    assert.ok(Math.abs(events[1].x - table.x) < 1 && Math.abs(events[1].y - table.y) < 1,
      `${pointerType} captured movement reaches Table`);
    assert.ok(await evaluate(checked('View mode', 'grid')), 'a held drag does not commit');
    await waitFor(`${view}.querySelector('[data-segmented-face]')?.dataset.value === 'table'`);
    assert.equal(await evaluate(`${view}.querySelector('[data-segmented-face]')?.dataset.value`), 'table');
    await press('Escape', 27);
    await mouse('mouseReleased', table, pointerType);
    assert.ok(await evaluate(checked('View mode', 'grid')), 'Escape cancels even if release hits another option');
    await mouse('mousePressed', grid, pointerType);
    await mouse('mouseMoved', table, pointerType);
    await mouse('mouseMoved', grid, pointerType);
    await mouse('mouseReleased', grid, pointerType);
    assert.ok(await evaluate(checked('View mode', 'grid')), 'returning to origin is a no-op');
    // The projection uses x even outside the control on either axis.
    const beyond = {x: table.x + 60, y: table.y + 50};
    await mouse('mousePressed', grid, pointerType);
    await mouse('mouseMoved', beyond, pointerType);
    await mouse('mouseReleased', beyond, pointerType);
    await waitFor(checked('View mode', 'table'));
    assert.ok(await evaluate(`${view}.hasAttribute('data-segmented-transition')`), 'drag release settles with the themed transition');
    await mouse('mousePressed', grid, pointerType);
    assert.ok(await evaluate(`${viewItem('grid')}.hasAttribute('data-segmented-pressed')`));
    assert.equal(await evaluate(`getComputedStyle(${viewItem('grid')}).opacity`), '1');
    await mouse('mouseReleased', grid, pointerType);
    await waitFor(checked('View mode', 'grid'));
  }

  await send('Emulation.setTouchEmulationEnabled', {enabled: true, maxTouchPoints: 1});
  await waitFor('matchMedia("(pointer: coarse)").matches');
  // A matching media query does not mean its queued change listeners have run.
  // The motion controller resets its surface on that change; let that reset
  // and layout observation finish before testing a new selection transition.
  await evaluate(`new Promise(resolve => {
    ${group('Board views')}.scrollIntoView({block: 'center', behavior: 'instant'});
    requestAnimationFrame(() => requestAnimationFrame(resolve));
  })`);
  await waitFor(`${group('Board views')}.hasAttribute('data-segmented-lens')`);
  assert.ok(await evaluate(checked('Board views', 'timeline')), 'reset changes an established Timeline selection');
  await evaluate('document.getElementById("segmented-control-reset-board").click()');
  await waitFor(checked('Board views', 'board'));
  assert.ok(await evaluate(`${group('Board views')}.hasAttribute('data-segmented-transition')`), 'programmatic selection slides on a coarse pointer');
  await evaluate(`${option('Board views', 'board')}.focus({preventScroll:true})`);
  await press('ArrowLeft', 37);
  await waitFor(checked('Board views', 'timeline'));
  assert.ok(await evaluate(`${group('Board views')}.hasAttribute('data-segmented-transition')`), 'keyboard selection slides on a coarse pointer');
  const touch = (type, point) => send('Input.dispatchTouchEvent', {
    type, touchPoints: point ? [{...point, id: 1}] : [],
  });
  await evaluate(`${view}.scrollIntoView({block: 'center'})`);
  await touch('touchStart', await center(viewItem('grid')));
  await waitFor(`new DOMMatrixReadOnly(getComputedStyle(${view}, '::before').transform).a > 1`);
  await touch('touchCancel');
  await waitFor(`!${view}.hasAttribute('data-segmented-tracking')`);
  assert.ok(await evaluate(checked('View mode', 'grid')));
  await touch('touchStart', await center(viewItem('table')));
  await touch('touchEnd');
  await waitFor(checked('View mode', 'table'));
  assert.ok(await evaluate(`${view}.hasAttribute('data-segmented-transition')`), 'a touch tap also slides');

  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'reduce'}]});
  await waitFor('matchMedia("(prefers-reduced-motion: reduce)").matches');
  const list = await center(viewItem('list'));
  await touch('touchStart', await center(viewItem('table')));
  await touch('touchMove', {...list, x: list.x + 9});
  await waitFor(`${viewItem('list')}.hasAttribute('data-segmented-face')`);
  const carried = await evaluate(`(() => {
    const lens = getComputedStyle(${view}, '::before');
    return parseFloat(lens.left) + new DOMMatrixReadOnly(lens.transform).e;
  })()`);
  await touch('touchEnd');
  await waitFor(checked('View mode', 'list'));
  assert.equal(await evaluate(`getComputedStyle(${view}, '::before').transform`), 'none');
  const fadeFrom = await evaluate(`parseFloat(getComputedStyle(${view}, '::after').left)`);
  assert.ok(Math.abs(fadeFrom - carried) < 1, 'the leaving surface fades where the drag left it');
  await send('Emulation.setTouchEmulationEnabled', {enabled: false});
  await send('Emulation.setEmulatedMedia', {features: []});
  await waitFor('matchMedia("(hover: hover)").matches');
  await press('Tab', 9);

  await checkContrast({evaluate, send, center});
  assert.deepEqual(exceptions, []);
  console.log('SegmentedControl: names, layouts, disabled reason, keyboard, pointer tracking, reduced motion, and contrast passed');
});
