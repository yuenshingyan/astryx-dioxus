import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8259'});
  const basic = '#segmented-control-item-basic + [role=radiogroup]';
  const showcase = '#segmented-control-item-showcase + div [role=radiogroup]';
  const saved = '#segmented-control-item-examples [aria-label="Saved view mode"][role=radiogroup]';
  const radio = value => ` [role=radio][data-value="${value}"]`;
  const element = selector => `document.querySelector(${JSON.stringify(selector)})`;
  const item = (group, value) => element(group + radio(value));
  const checked = group => `Array.from(${element(group)}.querySelectorAll('[role=radio][aria-checked=true]'), radio => radio.dataset.value)`;
  const tabStops = group => `Array.from(${element(group)}.querySelectorAll('[role=radio][tabindex="0"]'), radio => radio.dataset.value)`;
  const press = async (key, code, windowsVirtualKeyCode) => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key, code, windowsVirtualKeyCode});
    }
  };
  await waitFor(`${element(saved)}?.hasAttribute('data-segmented-lens')`);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');

  const contents = group => evaluate(`Array.from(${element(group)}.querySelectorAll('[role=radio]'), item => {
    const svg = item.querySelector('svg');
    const label = item.querySelector('.astryx-segmented-control__label');
    return {value: item.dataset.value, label: label?.textContent,
      isDisabled: item.getAttribute('aria-disabled') === 'true',
      hasIcon: !!svg,
      iconBeforeLabel: !!(svg && label && (svg.compareDocumentPosition(label) & Node.DOCUMENT_POSITION_FOLLOWING))};
  })`);
  assert.deepEqual(await contents(basic), ['Board', 'List', 'Timeline'].map(label => ({
    value: label.toLowerCase(), label, isDisabled: false, hasIcon: false, iconBeforeLabel: false,
  })));
  assert.deepEqual(await contents(showcase), ['Board', 'List', 'Timeline', 'Chart'].map(label => ({
    value: label.toLowerCase(), label, isDisabled: label === 'Chart', hasIcon: true, iconBeforeLabel: true,
  })));
  assert.deepEqual(await evaluate(checked(basic)), ['board']);
  assert.deepEqual(await evaluate(checked(showcase)), ['board']);

  await evaluate(`${item(basic, 'list')}.click()`);
  await waitFor(`${item(basic, 'list')}.matches('[aria-checked=true]')`);
  assert.deepEqual(await evaluate(checked(basic)), ['list']);
  assert.deepEqual(await evaluate(tabStops(basic)), ['list']);
  assert.deepEqual(await evaluate(checked(showcase)), ['board'], 'the two parents own independent values');

  await evaluate(`${item(showcase, 'chart')}.click()`);
  assert.deepEqual(await evaluate(checked(showcase)), ['board'], 'an unselected disabled radio cannot be selected');
  await evaluate(`${item(showcase, 'timeline')}.click()`);
  await waitFor(`${item(showcase, 'timeline')}.matches('[aria-checked=true]')`);
  assert.deepEqual(await evaluate(tabStops(showcase)), ['timeline']);
  assert.deepEqual(await evaluate(checked(basic)), ['list'], 'showcase updates leave Basic unchanged');

  // Exercise every enabled option in the actual templates, not a parallel fixture.
  for (const value of ['timeline', 'board', 'list']) {
    await evaluate(`${item(basic, value)}.click()`);
    await waitFor(`${item(basic, value)}.matches('[aria-checked=true]')`);
    assert.deepEqual(await evaluate(checked(basic)), [value]);
    assert.deepEqual(await evaluate(tabStops(basic)), [value]);
    assert.deepEqual(await evaluate(checked(showcase)), ['timeline']);
  }
  for (const value of ['list', 'board', 'timeline']) {
    await evaluate(`${item(showcase, value)}.click()`);
    await waitFor(`${item(showcase, value)}.matches('[aria-checked=true]')`);
    assert.deepEqual(await evaluate(checked(showcase)), [value]);
    assert.deepEqual(await evaluate(tabStops(showcase)), [value]);
    assert.deepEqual(await evaluate(checked(basic)), ['list']);
    await evaluate(`${item(showcase, 'chart')}.click()`);
    assert.deepEqual(await evaluate(checked(showcase)), [value], 'Chart cannot replace any enabled selection');
    assert.deepEqual(await evaluate(tabStops(showcase)), [value]);
  }

  // The saved view starts on a disabled radio even though its neighbors are enabled.
  assert.deepEqual(await evaluate(tabStops(saved)), ['chart']);
  await evaluate(`${item(showcase, 'timeline')}.focus()`);
  await press('Tab', 'Tab', 9);
  assert.ok(await evaluate(`document.activeElement === ${item(saved, 'chart')}`));
  await press(' ', 'Space', 32);
  await press('Enter', 'Enter', 13);
  assert.deepEqual(await evaluate(checked(saved)), ['chart']);
  assert.deepEqual(await evaluate(tabStops(saved)), ['chart']);
  await press('End', 'End', 35);
  await waitFor(`${item(saved, 'list')}.matches('[aria-checked=true]')`);
  assert.ok(await evaluate(`document.activeElement === ${item(saved, 'list')}`));
  assert.deepEqual(await evaluate(tabStops(saved)), ['list']);

  const {root} = await send('DOM.getDocument');
  const axNode = async selector => {
    const {nodeId} = await send('DOM.querySelector', {nodeId: root.nodeId, selector});
    const {nodes} = await send('Accessibility.getPartialAXTree', {nodeId, fetchRelatives: false});
    assert.equal(nodes.length, 1);
    assert.ok(!nodes[0].ignored);
    return nodes[0];
  };
  const visible = await axNode(showcase + radio('timeline'));
  assert.equal(visible.role.value, 'radio');
  assert.equal(visible.name.value, 'Timeline');
  const iconOnly = await axNode('#segmented-control-icon-only + [role=radiogroup]' + radio('grid'));
  assert.equal(iconOnly.role.value, 'radio');
  assert.equal(iconOnly.name.value, 'Grid');
  assert.equal(await evaluate(`${item('#segmented-control-icon-only + [role=radiogroup]', 'grid')}.textContent.trim()`), '');
  assert.deepEqual(exceptions, []);
  console.log('SegmentedControlItem: named examples, independent controlled selection, radio names, and disabled Tab stop passed');
});
