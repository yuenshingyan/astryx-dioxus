import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Contract checks only: these measurements are not pinned raster comparisons.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8259'});
  const group = id => `document.querySelector('#segmented-control-${id} + *')${id === 'fill-layout' || id === 'narrow-card' ? '.querySelector("[role=radiogroup]")' : ''}`;
  const item = (id, value) => `${group(id)}.querySelector('[data-value="${value}"]')`;
  for (const id of ['showcase', 'with-icons', 'disabled-item', 'fill-layout', 'icon-only', 'narrow-card']) {
    await waitFor(`${group(id)}?.hasAttribute('data-segmented-lens')`);
  }
  await evaluate('document.fonts.ready');
  const press = async (key, windowsVirtualKeyCode) => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key, code: key, windowsVirtualKeyCode});
    }
  };
  const selection = async (id, value) => {
    await waitFor(`${item(id, value)}.getAttribute('aria-checked') === 'true'`);
    assert.deepEqual(await evaluate(`({
      checked: [...${group(id)}.querySelectorAll('[aria-checked=true]')].map(el => el.dataset.value),
      stops: [...${group(id)}.querySelectorAll('[tabindex="0"]')].map(el => el.dataset.value)
    })`), {checked: [value], stops: [value]});
  };
  const axName = async (expression, expected) => {
    const {result} = await send('Runtime.evaluate', {expression});
    try {
      const {nodes} = await send('Accessibility.getPartialAXTree', {objectId: result.objectId});
      assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'radio' && node.name?.value === expected), `computed radio name: ${expected}`);
    } finally {
      await send('Runtime.releaseObject', {objectId: result.objectId});
    }
  };

  // 13–14: scope by heading because all view switchers share the same AX label.
  const options = [['grid', 'Grid'], ['list', 'List'], ['table', 'Table']];
  for (const id of ['showcase', 'with-icons']) {
    await selection(id, 'grid');
    assert.equal(await evaluate(`${group(id)}.getAttribute('aria-label')`), 'View mode');
    assert.deepEqual(await evaluate(`[...${group(id)}.querySelectorAll('[role=radio]')].map(el => el.dataset.value)`), options.map(([value]) => value));
    for (const [value, label] of options) {
      const radio = item(id, value);
      await axName(radio, label);
      assert.equal(await evaluate(`${radio}.querySelector('.astryx-segmented-control__label').textContent`), label);
      assert.equal(await evaluate(`${radio}.hasAttribute('aria-disabled')`), false);
      assert.equal(await evaluate(`${radio}.querySelectorAll('svg').length`), id === 'with-icons' ? 1 : 0);
      if (id === 'with-icons') {
        assert.ok(await evaluate(`(() => {
          const radio = ${radio};
          const icon = radio.querySelector('.astryx-segmented-control__icon');
          const label = radio.querySelector('.astryx-segmented-control__label');
          return icon.getAttribute('aria-hidden') === 'true' &&
            !!(icon.compareDocumentPosition(label) & Node.DOCUMENT_POSITION_FOLLOWING);
        })()`), 'decorative icon precedes the visible label');
      }
    }
  }
  for (const id of ['showcase', 'with-icons']) {
    const other = id === 'showcase' ? 'with-icons' : 'showcase';
    for (const [value] of [...options, options[0]]) {
      await evaluate(`${item(id, value)}.click()`);
      await selection(id, value);
      await selection(other, 'grid');
    }
    await evaluate(`${item(id, 'grid')}.focus()`);
    for (const [key, code, value] of [
      ['ArrowRight', 39, 'list'], ['End', 35, 'table'],
      ['ArrowRight', 39, 'grid'], ['ArrowLeft', 37, 'table'], ['Home', 36, 'grid'],
    ]) {
      await press(key, code);
      await selection(id, value);
      assert.ok(await evaluate(`document.activeElement === ${item(id, value)}`));
      await selection(other, 'grid');
    }
  }

  // 09: exercise both intrinsic and constrained Hug inside the actual Card/VStack.
  const narrow = group('narrow-card');
  const geometry = await evaluate(`(() => {
    const track = ${narrow}, stack = track.parentElement;
    const cap = track.closest('.astryx-card').parentElement;
    const previous = cap.style.inlineSize;
    const sample = width => {
      cap.style.inlineSize = width + 'px';
      const box = track.getBoundingClientRect();
      return {
        width: box.width, parent: stack.clientWidth,
        overflow: track.scrollWidth > track.clientWidth,
        labels: [...track.querySelectorAll('.astryx-segmented-control__label')].map(label => ({
          text: label.textContent, clipped: label.scrollWidth > label.clientWidth + 1,
          ellipsis: getComputedStyle(label).textOverflow,
          overflow: getComputedStyle(label).overflow,
        })),
        contained: [...track.children].every(el => {
          const item = el.getBoundingClientRect();
          return item.left >= box.left - 1 && item.right <= box.right + 1;
        }),
      };
    };
    try { return {wide: sample(480), narrow: sample(264), restored: sample(480)}; }
    finally { cap.style.inlineSize = previous; }
  })()`);
  assert.ok(geometry.wide.width < geometry.wide.parent, 'Hug does not stretch in VStack');
  assert.ok(geometry.wide.labels.every(label => !label.clipped));
  assert.ok(Math.abs(geometry.narrow.width - geometry.narrow.parent) <= 1, 'Hug caps at Card content');
  assert.equal(geometry.narrow.overflow, false);
  assert.equal(geometry.narrow.contained, true);
  assert.ok(geometry.narrow.labels.some(label => label.clipped && label.ellipsis === 'ellipsis' && label.overflow === 'hidden'));
  assert.deepEqual(geometry.restored, geometry.wide, 'Hug recovers after widening');
  for (const [value, label] of [['overview', 'Overview'], ['activity', 'Activity'], ['members', 'Members'], ['billing', 'Billing']]) {
    assert.equal(await evaluate(`${item('narrow-card', value)}.textContent`), label);
    await axName(item('narrow-card', value), label);
  }

  // 10: the named Disabled Item example, not the unrelated RTL fixture.
  await selection('disabled-item', 'hourly');
  assert.equal(await evaluate(`${item('disabled-item', 'weekly')}.getAttribute('aria-disabled')`), 'true');
  for (const value of ['daily', 'hourly']) {
    assert.equal(await evaluate(`${item('disabled-item', value)}.hasAttribute('aria-disabled')`), false);
    await evaluate(`${item('disabled-item', value)}.click()`);
    await selection('disabled-item', value);
    await evaluate(`${item('disabled-item', 'weekly')}.click()`);
    await selection('disabled-item', value);
  }
  await evaluate(`${item('disabled-item', 'hourly')}.focus()`);
  await press('End', 35);
  await selection('disabled-item', 'daily');
  assert.ok(await evaluate(`document.activeElement === ${item('disabled-item', 'daily')}`));
  await press('ArrowRight', 39);
  await selection('disabled-item', 'hourly');

  // 11: equal widths at two container sizes, retained after controlled updates.
  for (const width of [400, 240]) {
    const widths = await evaluate(`(() => {
      const track = ${group('fill-layout')};
      track.parentElement.style.inlineSize = '${width}px';
      return {track: track.getBoundingClientRect().width, parent: track.parentElement.clientWidth,
        items: [...track.children].map(el => el.getBoundingClientRect().width)};
    })()`);
    assert.equal(widths.items.length, 3);
    assert.ok(Math.abs(widths.track - widths.parent) <= 1, 'Fill spans container');
    assert.ok(Math.max(...widths.items) - Math.min(...widths.items) < 0.1, 'Fill divides width equally');
    for (const value of ['monthly', 'daily', 'weekly']) {
      await evaluate(`${item('fill-layout', value)}.click()`);
      await selection('fill-layout', value);
    }
  }

  // 12: the small icon-only template hides text, but exposes real AX names.
  assert.equal(await evaluate(`${group('icon-only')}.dataset.size`), 'sm');
  for (const [value, label] of [['list', 'List'], ['grid', 'Grid']]) {
    const radio = item('icon-only', value);
    assert.equal(await evaluate(`${radio}.querySelector('.astryx-segmented-control__label') === null`), true);
    assert.equal(await evaluate(`${radio}.querySelector('.astryx-segmented-control__icon').getAttribute('aria-hidden')`), 'true');
    assert.equal(await evaluate(`${radio}.querySelectorAll('svg').length`), 1);
    await axName(radio, label);
    await evaluate(`${radio}.click()`);
    await selection('icon-only', value);
  }
  await evaluate(`${item('icon-only', 'grid')}.focus()`);
  await press('ArrowRight', 39);
  await selection('icon-only', 'list');
  assert.deepEqual(exceptions, []);
  console.log('SegmentedControl closure 09–14 contract assertions passed');
});
