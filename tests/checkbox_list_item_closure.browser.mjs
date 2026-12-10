import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8207'});
  const root = '#checkbox-list-item-closure';
  const query = selector => `document.querySelector(${JSON.stringify(selector)})`;
  const input = query(`${root} input`);
  const requests = `${query('#checkbox-list-item-closure-requests')}.textContent.trim()`;
  const previews = `${query('#checkbox-list-item-closure-previews')}.textContent.trim()`;
  await waitFor(`${input} !== null && ${input}.indeterminate`);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  const space = async selector => {
    await evaluate(`${query(selector)}.focus()`);
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key: ' ', code: 'Space', windowsVirtualKeyCode: 32});
    }
  };
  const click = async selector => {
    const point = await evaluate(`(() => {
      const el = ${query(selector)};
      el.scrollIntoView({block: 'center'});
      const rect = el.getBoundingClientRect();
      return {x: rect.x + rect.width / 2, y: rect.y + rect.height / 2};
    })()`);
    for (const type of ['mouseMoved', 'mousePressed', 'mouseReleased']) {
      await send('Input.dispatchMouseEvent', {type, ...point, button: 'left', clickCount: 1});
    }
  };

  // Resolve the exact checkbox, not a same-named node elsewhere in the showcase.
  const {root: documentRoot} = await send('DOM.getDocument');
  const {nodeId} = await send('DOM.querySelector', {nodeId: documentRoot.nodeId, selector: `${root} input`});
  assert.ok(nodeId);
  const {nodes} = await send('Accessibility.getPartialAXTree', {nodeId});
  const checkbox = nodes.find(node => !node.ignored && node.role?.value === 'checkbox');
  assert.equal(checkbox?.name?.value, 'Delivery Preview option');
  assert.equal(checkbox?.description?.value, 'Choose delivery updates');
  assert.equal(checkbox?.properties?.find(prop => prop.name === 'checked')?.value?.value, 'mixed');
  const visibleWords = await evaluate(`${query(`${root} .astryx-item__label`)}.textContent.trim().split(/\\s+/)`);
  for (const word of visibleWords) assert.ok(checkbox.name.value.includes(word), word);
  assert.equal(await evaluate(`${query(`${root} .astryx-item__end`)}.textContent.trim()`), 'Optional');
  assert.equal(await evaluate(`${query(`${root} li`)}.hasAttribute('aria-label')`), false);
  assert.ok(await evaluate(`${input}.getAttribute('aria-describedby') !== null`));

  // A button inside the visible label owns pointer and keyboard activation.
  await click(`${root} .astryx-item__label button`);
  await waitFor(`${previews} === '1'`);
  assert.ok(await evaluate(`${requests} === '[]' && ${input}.indeterminate`));
  await space(`${root} .astryx-item__label button`);
  await waitFor(`${previews} === '2'`);
  assert.ok(await evaluate(`${requests} === '[]' && ${input}.indeterminate`));

  // Value-less CheckboxList uses on_check: mixed -> true -> false -> true.
  await space(`${root} input`);
  await waitFor(`${requests} === '[true]' && ${input}.checked && !${input}.indeterminate`);
  await click(`${root} .astryx-item__description`);
  await waitFor(`${requests} === '[true, false]' && !${input}.checked && !${input}.indeterminate`);
  await space(`${root} input`);
  await waitFor(`${requests} === '[true, false, true]' && ${input}.checked`);
  assert.equal(await evaluate(previews), '2');
  assert.deepEqual(exceptions, []);
  console.log('CheckboxListItem closure: value-less standalone booleans, rich label button isolation and scoped AX passed');
});
