import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8146'});
  await waitFor(`!!document.getElementById('field-label-phone-description')`);
  assert.deepEqual(await evaluate(`['basic', 'showcase'].map(name => {
    const stack = document.getElementById('field-label-' + name);
    return [stack.children.length, stack.querySelectorAll('input').length,
      getComputedStyle(stack).flexDirection,
      getComputedStyle(stack).rowGap === getComputedStyle(stack).getPropertyValue('--spacing-4').trim()
        || getComputedStyle(stack).rowGap === '16px'];
  })`), [[2, 0, 'column', true], [4, 0, 'column', true]]);
  assert.equal(await evaluate(`getComputedStyle(document.querySelector('label[for="field-label-disabled"]')).cursor`), 'default');
  await evaluate(`document.getElementById('field-label-phone-description').click()`);
  assert.equal(await evaluate(`document.activeElement.id`), 'field-label-phone');
  await evaluate(`document.querySelector('#field-label-digest-description a').click()`);
  assert.equal(await evaluate(`document.getElementById('field-label-digest').checked`), false);
  await evaluate(`document.getElementById('field-label-digest-description').click()`);
  assert.equal(await evaluate(`document.getElementById('field-label-digest').checked`), true);
  await evaluate(`document.getElementById('field-label-group-description').click()`);
  assert.equal(await evaluate(`document.getElementById('field-label-digest').checked`), true);
  const toggleDescription = `document.getElementById('field-label-toggle-description').click()`;
  const digestDescription = `document.getElementById('field-label-digest-description')`;
  await evaluate(toggleDescription);
  await waitFor(`!${digestDescription}`);
  await evaluate(toggleDescription);
  await waitFor(`!!${digestDescription}`);
  await evaluate(`${digestDescription}.click()`);
  assert.equal(await evaluate(`document.getElementById('field-label-digest').checked`), false);
  assert.deepEqual(await evaluate(`(() => {
    const label = document.querySelector('label[for="field-label-search"]');
    const group = document.getElementById('field-label-notifications');
    const description = document.getElementById('field-label-search-description');
    return [getComputedStyle(description.parentElement).display, getComputedStyle(label.parentElement).display,
      getComputedStyle(label).position, getComputedStyle(description).position,
      label.control.id, label.textContent.trim(), group.tagName, group.textContent.includes('Optional')];
  })()`), ['contents', 'contents', 'absolute', 'absolute', 'field-label-search', 'Search', 'SPAN', true]);
  const help = `document.querySelector('label[for="field-label-api-key"] + button')`;
  const hiddenHelp = `document.querySelector('.astryx-field-label__row:has(> label[for="field-label-search"]) > .astryx-info-tip')`;
  await waitFor(`!!document[Symbol.for('astryx.dioxus.button.runtime')]?.records.get(${help})`);
  assert.equal(await evaluate(`${help}.getAttribute('aria-label')`), 'About API key');
  const phoneHelp = `document.querySelector('label[for="field-label-phone"] + button')`;
  const point = target => evaluate(`(() => {
    const el = ${target};
    el.scrollIntoView({block: 'center'});
    const r = el.getBoundingClientRect();
    return {x: r.x + r.width / 2, y: r.y + r.height / 2};
  })()`);
  const key = async (key, code, windowsVirtualKeyCode) => {
    for (const type of ['keyDown', 'keyUp']) await send('Input.dispatchKeyEvent', {
      type, key, code, windowsVirtualKeyCode,
      ...(type === 'keyDown' && key === 'Enter' ? {text: '\r'} : {}),
    });
  };
  const p = await point(phoneHelp);
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...p});
  await waitFor(`${phoneHelp}.hasAttribute('aria-controls')`);
  for (const type of ['mousePressed', 'mouseReleased']) {
    await send('Input.dispatchMouseEvent', {type, ...p, button: 'left', clickCount: 1});
  }
  await waitFor(`${phoneHelp}.getAttribute('aria-expanded') === 'true'`);
  assert.notEqual(await evaluate(`document.activeElement.id`), 'field-label-phone');
  await key('Escape', 'Escape', 27);
  await waitFor(`${phoneHelp}.getAttribute('aria-expanded') !== 'true'`);

  const digestHelp = `document.querySelector('label[for="field-label-digest"] + button')`;
  await evaluate(`${digestHelp}.focus()`);
  await waitFor(`${digestHelp}.hasAttribute('aria-controls')`);
  await key('Enter', 'Enter', 13);
  await waitFor(`${digestHelp}.getAttribute('aria-expanded') === 'true'`);
  await key(' ', 'Space', 32);
  await waitFor(`${digestHelp}.getAttribute('aria-expanded') !== 'true'`);
  assert.equal(await evaluate(`document.getElementById('field-label-digest').checked`), false);

  await send('Emulation.setTouchEmulationEnabled', {enabled: true, maxTouchPoints: 1});
  const touchPoint = await point(digestHelp);
  await send('Input.dispatchTouchEvent', {type: 'touchStart', touchPoints: [{...touchPoint, id: 1}]});
  await send('Input.dispatchTouchEvent', {type: 'touchEnd', touchPoints: []});
  await waitFor(`${digestHelp}.getAttribute('aria-expanded') === 'true'`);
  assert.equal(await evaluate(`document.getElementById('field-label-digest').checked`), false);
  assert.notEqual(await evaluate(`document.activeElement.id`), 'field-label-digest');
  await send('Emulation.setTouchEmulationEnabled', {enabled: false});
  await key('Escape', 'Escape', 27);

  assert.equal(await evaluate(`getComputedStyle(${hiddenHelp}).position`), 'absolute');
  await evaluate(`(() => { const before = document.createElement('button'); ${hiddenHelp}.before(before); before.focus(); })()`);
  await key('Tab', 'Tab', 9);
  await waitFor(`document.activeElement === ${hiddenHelp} && getComputedStyle(${hiddenHelp}).position === 'relative'`);
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.name?.value === 'Search' && node.description?.value === 'Search the catalog'));
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'group' && node.name?.value.includes('Notifications')));
  assert.deepEqual(exceptions, []);
  console.log('FieldLabel: native association, hidden name and description, optionality, safe description activation, and independent help passed');
});
