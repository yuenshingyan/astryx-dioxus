import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8136'});
  const token = id => `document.getElementById('token-${id}')`;
  const message = `document.getElementById('token-message').textContent`;
  await waitFor(`${token('action')}?.querySelector('button')`);
  await evaluate(`${token('action')}.click()`);
  await waitFor(`${message} === 'Activated'`);
  await evaluate(`${token('action')}.querySelector('.astryx-token__remove').click()`);
  await waitFor(`${message} === 'Removed'`);
  await evaluate(`${token('action')}.querySelectorAll('button')[1].click()`);
  await waitFor(`${message} === 'Nested'`);
  await evaluate(`${token('disabled')}.querySelector('button').focus()`);
  assert.equal(await evaluate(`document.activeElement.getAttribute('aria-disabled')`), 'true');
  await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13, text: '\r'});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13});
  await evaluate(`${token('disabled')}.querySelector('.astryx-token__remove').click()`);
  assert.equal(await evaluate(message), 'Nested');
  for (const selector of ['.astryx-token__action', '.astryx-token__remove']) {
    const control = `${token('disabled')}.querySelector('${selector}')`;
    await evaluate(`${control}.focus()`);
    assert.equal(await evaluate(`document.activeElement === ${control}`), true);
    for (const key of [
      {key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13, text: '\r'},
      {key: ' ', code: 'Space', windowsVirtualKeyCode: 32, text: ' '},
    ]) {
      await send('Input.dispatchKeyEvent', {...key, type: 'keyDown'});
      await send('Input.dispatchKeyEvent', {...key, text: undefined, type: 'keyUp'});
    }
    await evaluate(`${control}.click()`);
    assert.equal(await evaluate(message), 'Nested', `${selector} must remain inert for Enter, Space and click`);
  }
  assert.deepEqual(await evaluate(`(() => {
    const root = ${token('action')};
    const button = root.querySelector('.astryx-token__action');
    const style = getComputedStyle(button);
    return [root.tagName, button.tagName, button.type, style.backgroundColor,
      style.borderTopWidth, style.color === getComputedStyle(root).color];
  })()`), ['SPAN', 'BUTTON', 'button', 'rgba(0, 0, 0, 0)', '0px', true],
  'Clickable token retains a real accessible button without independent button paint');
  assert.equal(await evaluate(`${token('link')}.querySelector('a').nextElementSibling.matches('button')`), true);
  await evaluate(`${token('link')}.click()`);
  await waitFor(`${message} === 'Navigated' && location.hash === '#token-examples'`);
  await evaluate(`${token('link')}.querySelector('button').click()`);
  await waitFor(`${message} === 'Removed link'`);
  const tones = ['default', 'red', 'orange', 'yellow', 'green', 'teal', 'cyan', 'blue', 'purple', 'pink', 'gray'];
  const paint = await evaluate(`(() => {
    const section = document.querySelector('#token-colors');
    const probe = section.appendChild(document.createElement('span'));
    try {
      return [...section.querySelectorAll('.astryx-token')].map(node => {
        const tone = node.dataset.color;
        const style = getComputedStyle(node);
        probe.style.backgroundColor = 'var(--color-' + (tone === 'default' ? 'neutral' : 'background-' + tone) + ')';
        probe.style.color = 'var(--color-text-' + (tone === 'default' ? 'primary' : tone) + ')';
        const expected = getComputedStyle(probe);
        return [tone, style.opacity, style.pointerEvents, style.backgroundColor === expected.backgroundColor, style.color === expected.color];
      });
    } finally {
      probe.remove();
    }
  })()`);
  assert.deepEqual(paint, [
    ...tones.map(tone => [tone, '1', 'auto', true, true]),
    ...tones.map(tone => [tone, '0.5', 'none', true, true]),
  ]);
  assert.deepEqual(await evaluate(`(() => {
    const sizes = document.querySelector('#token-sizes');
    const probe = sizes.appendChild(document.createElement('span'));
    try {
      return [...sizes.querySelectorAll('.astryx-token')].map(node => {
        probe.style.height = 'calc(var(--size-element-' + node.dataset.size + ') - 8px)';
        return [node.dataset.size, getComputedStyle(node).height === getComputedStyle(probe).height];
      });
    } finally {
      probe.remove();
    }
  })()`), [['sm', true], ['md', true], ['lg', true]]);

  const {root} = await send('DOM.getDocument');
  const {nodeId} = await send('DOM.querySelector', {nodeId: root.nodeId, selector: '#token-hidden > button'});
  const {nodes: [ax]} = await send('Accessibility.getPartialAXTree', {nodeId, fetchRelatives: false});
  assert.equal(ax.role.value, 'button');
  assert.equal(ax.name.value, 'Design');
  assert.equal(ax.description.value, 'View design details');
  assert.deepEqual(await evaluate(`(() => {
    const labels = [...document.querySelectorAll('#token-direction .astryx-token__label')];
    function inOrder(label, step, ltr) {
      const text = label.firstChild;
      const range = document.createRange();
      const left = offset => {
        range.setStart(text, offset);
        range.setEnd(text, offset + 1);
        return range.getBoundingClientRect().left;
      };
      return (left(step + 1) > left(step)) === ltr;
    }
    const clipped = document.querySelector('#token-overflow .astryx-token__label');
    const hidden = document.querySelector('#token-hidden .astryx-token__label');
    return [
      ...labels.slice(0, 3).map(label => Array.from(label.textContent.slice(1), (_, i) => inOrder(label, i, true)).every(Boolean)),
      inOrder(labels[3], 7, false),
      clipped.scrollWidth > clipped.clientWidth && getComputedStyle(clipped).textOverflow === 'ellipsis',
      getComputedStyle(hidden).clipPath === 'inset(50%)',
    ];
  })()`), [true, true, true, true, true, true]);

  await evaluate(`document.querySelector('#token-clickable .astryx-token').click()`);
  await waitFor(`document.querySelector('#token-clickable output').textContent.startsWith('Bug:')`);
  const remove = label => `document.querySelector('#token-removable [aria-label="Remove ${label}"]')`;
  const undo = `document.querySelector('#token-removable button:not(.astryx-token__remove)')`;
  assert.equal(await evaluate(`${undo}.disabled`), true);
  for (const label of ['Status: Open', 'Sarah Chen']) {
    await evaluate(`${remove(label)}.click()`);
    await waitFor(`!${remove(label)}`);
  }
  for (const label of ['Sarah Chen', 'Status: Open']) {
    await evaluate(`${undo}.click()`);
    await waitFor(remove(label));
  }
  assert.equal(await evaluate(`${undo}.disabled`), true);
  assert.deepEqual(exceptions, []);
  console.log('Token: paint, sizes, hidden name and description, bidi and overflow, action contracts, details, and undo passed');
});
