import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8139'});
  await send('Page.bringToFront');
  const byId = id => `document.getElementById(${JSON.stringify(id)})`;
  const avatar = byId('avatar-with-status');
  const toggle = () => evaluate(`${byId('avatar-status-toggle')}.click()`);
  const key = async (key, windowsVirtualKeyCode, text) => {
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key, code: key, windowsVirtualKeyCode, text});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key, code: key, windowsVirtualKeyCode});
  };
  const ax = async id => {
    const {root} = await send('DOM.getDocument');
    const {nodeId} = await send('DOM.querySelector', {nodeId: root.nodeId, selector: `#${id}`});
    const {nodes} = await send('Accessibility.getPartialAXTree', {nodeId, fetchRelatives: false});
    return nodes[0];
  };
  const checkStatusPlacement = async shape => {
    for (const direction of ['ltr', 'rtl']) {
      const offsets = await evaluate(`(() => {
        const face = ${avatar};
        face.dir = '${direction}';
        const box = face.getBoundingClientRect();
        const dot = face.querySelector('.astryx-avatar__status').getBoundingClientRect();
        const distance = face.dataset.shape === 'circle' ? box.width * (1 - 1 / Math.SQRT2) / 2 : 0;
        const isLtr = face.dir === 'ltr';
        const actualX = dot.left + dot.width / 2;
        const actualY = dot.top + dot.height / 2;
        const expectedX = isLtr ? box.right - distance : box.left + distance;
        const expectedY = box.bottom - distance;
        return [face.dataset.shape, actualX - expectedX, actualY - expectedY, dot.width, dot.height];
      })()`);
      assert.equal(offsets[0], shape);
      // The circle centers the dot on its edge; the corner leaves one quarter inside it.
      const expectedX = shape === 'circle' ? 0 : (direction === 'ltr' ? -1 : 1) * offsets[3] / 4;
      const expectedY = shape === 'circle' ? 0 : -offsets[4] / 4;
      assert.ok(Math.abs(offsets[1] - expectedX) < 0.1, `inline placement: ${offsets}`);
      assert.ok(Math.abs(offsets[2] - expectedY) < 0.1, `vertical placement: ${offsets}`);
    }
    await evaluate(`${avatar}.removeAttribute('dir')`);
  };
  await waitFor(`${avatar}?.getAttribute('aria-label') === 'Jane Doe, Online'`);
  assert.equal(await evaluate(`${avatar}.offsetWidth`), 36);
  assert.equal((await ax('avatar-with-status')).name.value, 'Jane Doe, Online');
  await checkStatusPlacement('circle');
  await toggle();
  await waitFor(`${avatar}.getAttribute('aria-label') === 'Jane Doe, Away'`);
  assert.equal((await ax('avatar-with-status')).name.value, 'Jane Doe, Away');
  assert.equal(await evaluate(`${avatar}.offsetWidth`), 128);
  await checkStatusPlacement('rounded');
  await toggle();
  await waitFor(`${avatar}.getAttribute('aria-label') === 'Jane Doe'`);
  assert.equal((await ax('avatar-with-status')).name.value, 'Jane Doe');
  await toggle();
  await waitFor(`${avatar}.getAttribute('aria-label') === 'Jane Doe, Online'`);
  assert.equal((await ax('avatar-with-status')).name.value, 'Jane Doe, Online');
  await waitFor(`document.querySelector('#avatar-fallback-image img')?.naturalWidth > 0`);
  await waitFor(`document.querySelector('#avatar-fallback-initials .astryx-avatar-fallback')`);
  await waitFor(`document.querySelector('#avatar-fallback-icon svg')`);
  assert.equal(await evaluate(`getComputedStyle(document.querySelector('#avatar-fallback-initials .astryx-avatar-fallback'),'::before').content.startsWith('"TU"')`), true);
  assert.equal(await evaluate(`document.getElementById('avatar-fallback-icon').getAttribute('role')`), 'presentation');
  await waitFor(`${byId('avatar-photo-failure')}?.querySelector('.astryx-avatar-fallback')`);
  const initials = await ax('avatar-fallback-initials');
  assert.equal(initials.role.value, 'image');
  assert.equal(initials.name.value, 'Test User');
  await waitFor(`(() => {
    const heading = [...document.querySelectorAll('#avatar-examples h3')]
      .find(node => node.textContent === 'Fallback Chain');
    return heading?.nextElementSibling.querySelector('img')?.naturalWidth > 0;
  })()`);
  const chain = await evaluate(`(() => {
    const heading = [...document.querySelectorAll('#avatar-examples h3')]
      .find(node => node.textContent === 'Fallback Chain');
    return [...heading.nextElementSibling.children].map(row => {
      const avatar = row.querySelector('.astryx-avatar--public');
      const image = avatar.querySelector('img');
      return [row.querySelector('.astryx-text').textContent, avatar.dataset.size,
        avatar.getAttribute('aria-label'), image ? image.naturalWidth > 0 && image.alt === '' : false,
        !!avatar.querySelector('.astryx-avatar-fallback'), !!avatar.querySelector('svg')];
    });
  })()`);
  assert.deepEqual(chain, [
    ['Valid src', 'lg', 'Daniela Gimenez', true, false, false],
    ['Invalid src, valid fallbackSrc', 'lg', 'Invalid User', true, false, false],
    ['Both invalid, has name', 'lg', 'Test User', false, true, false],
    ['All invalid, no name', 'lg', null, false, true, true],
  ]);
  assert.equal(await evaluate(`document.querySelector('#avatar-fallback-image img').getAttribute('src').includes('missing-avatar')`), false);
  const {nodes: initialNodes} = await send('Accessibility.getFullAXTree');
  const initialTree = new Map(initialNodes.map(node => [node.nodeId, node]));
  const rootImage = initialNodes.find(node => !node.ignored && node.role?.value === 'image' && node.name?.value === 'Test User');
  assert.ok(rootImage);
  const descendants = new Set(rootImage.childIds ?? []);
  for (const id of descendants) {
    const node = initialTree.get(id);
    assert.ok(node?.ignored, 'initials must not expose separately announced letters');
    for (const child of node.childIds ?? []) descendants.add(child);
  }

  const name = byId('avatar-tooltip-name');
  const custom = byId('avatar-tooltip');
  const disabled = byId('avatar-tooltip-disabled');
  const tooltip = trigger => `${trigger}.nextElementSibling`;
  const isOpen = trigger => `${tooltip(trigger)}?.matches('[role="tooltip"]:popover-open')`;
  assert.equal(await evaluate(`${name}.hasAttribute('aria-describedby')`), false);
  assert.equal(await evaluate(`${custom}.getAttribute('aria-describedby')`), await evaluate(`${tooltip(custom)}.id`));
  assert.equal((await ax('avatar-tooltip')).description.value, 'Itai Jordaan · Engineering Lead');
  assert.equal(await evaluate(`document.getElementById(${disabled}.dataset.astryxFeedbackId + '-tooltip') === null`), true);

  await waitFor('document.hasFocus()');
  await evaluate(`${name}.scrollIntoView({block: 'center'})`);
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x: 1, y: 1});
  const [x, y] = await evaluate(`(() => {
    const rect = ${name}.getBoundingClientRect();
    return [rect.left + rect.width / 2, rect.top + rect.height / 2];
  })()`);
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x, y});
  await waitFor(isOpen(name));
  assert.equal(await evaluate(`${tooltip(name)}.textContent`), 'Ana Thomas');
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x: 1, y: 1});
  await waitFor(`!${isOpen(name)}`);
  await evaluate(`${custom}.focus()`);
  await waitFor(isOpen(custom));
  await key('Escape', 27);
  await waitFor(`!${isOpen(custom)}`);
  await evaluate(`${disabled}.focus()`);
  await waitFor(`document.querySelector('[role="dialog"][aria-label="Profile preview"]')?.matches(':popover-open')`);
  assert.equal(await evaluate(`!document.querySelector('#avatar-examples [role="tooltip"]:popover-open')`), true);

  const link = byId('avatar-profile-link');
  const action = byId('avatar-action');
  assert.equal((await ax('avatar-profile-link')).role.value, 'link');
  assert.equal((await ax('avatar-action')).role.value, 'button');
  await evaluate(`${link}.focus()`);
  for (const trigger of [link, action]) {
    if (trigger === action) await key('Tab', 9);
    assert.equal(await evaluate(`document.activeElement === ${trigger}`), true);
    assert.equal(await evaluate(`${trigger}.matches(':focus-visible') && parseFloat(getComputedStyle(${trigger}).outlineWidth) > 0 && getComputedStyle(${trigger}).outlineStyle !== 'none'`), true);
  }
  await key('Enter', 13, '\r');
  await waitFor(byId('avatar-action-result'));
  assert.deepEqual(exceptions, []);
  console.log('Avatar: fallback chain, status geometry and naming, tooltips, focus rings, and keyboard activation passed');
});
