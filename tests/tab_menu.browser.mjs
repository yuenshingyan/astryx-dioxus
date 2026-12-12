import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8267'});
  const showcase = "document.getElementById('tab-menu-examples')";
  const trigger = `${showcase}?.querySelector('[aria-haspopup=menu]')`;
  const panel = `document.getElementById(${trigger}.getAttribute('aria-controls'))`;
  const stripStops = section => `[...${section}.querySelectorAll('.astryx-tab-strip > .astryx-tab')]
    .map(node => node.hasAttribute('data-tab-menu') ? 'menu' : node.dataset.tabValue)`;
  const radio = index => `${panel}.querySelectorAll('[role=menuitemradio]')[${index}]`;
  const press = async (key, windowsVirtualKeyCode, text) => {
    await send('Input.dispatchKeyEvent', {type:'keyDown', key, code:key, windowsVirtualKeyCode, text});
    await send('Input.dispatchKeyEvent', {type:'keyUp', key, code:key, windowsVirtualKeyCode});
  };
  // Navigation can finish before the showcase and its controlled popup are rendered.
  await waitFor(`!!${trigger} && !!${panel}`);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  assert.equal(await evaluate(`${showcase}.querySelector('h2').textContent`), 'Tab Menu');
  assert.deepEqual(await evaluate(stripStops(showcase)), ['overview', 'activity', 'menu']);
  assert.equal(await evaluate(`${trigger}.textContent.trim()`), 'Settings⌄');
  assert.equal(await evaluate(`${trigger}.getAttribute('aria-current')`), 'true');
  assert.equal(await evaluate(`${trigger}.tabIndex`), 0);
  assert.equal(await evaluate(`${trigger}.tagName`), 'BUTTON');
  assert.equal(await evaluate(`${trigger}.dataset.view`), 'overflow');
  assert.equal(await evaluate(`${trigger}.getAttribute('aria-describedby')`), 'tab-menu-example-description');
  assert.equal(await evaluate(`${panel}.matches('[data-view], [aria-describedby]') || !!${panel}.querySelector('[data-view], [aria-describedby]')`), false);
  await evaluate(`${trigger}.scrollIntoView({block:'center'}); ${trigger}.focus()`);
  const open = `${panel}.matches(':popover-open')`;
  const closed = `!${open} && ${trigger}.getAttribute('aria-expanded') === 'false'`;
  await waitFor(closed);
  const drag = target => evaluate(`{
    const dataTransfer = new DataTransfer();
    for (const type of ['dragover', 'drop']) {
      ${target}.dispatchEvent(new DragEvent(type, {bubbles:true, cancelable:true, dataTransfer}));
    }
  }`);
  await drag(trigger);
  await waitFor(`${closed} && ${showcase}.dataset.triggerDragovers === '1' && ${showcase}.dataset.triggerDrops === '1'`);
  await press('Enter', 13, '\r');
  await waitFor(`${open} && ${trigger}.getAttribute('aria-expanded') === 'true' && document.activeElement === ${radio(0)} && ${showcase}.dataset.triggerClicks === '1'`);
  await drag(panel);
  await drag(radio(0));
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'menu' && node.name?.value === 'More'));
  for (const name of ['Settings', 'Integrations', 'Billing']) {
    assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'menuitemradio' && node.name?.value === name));
  }
  assert.equal(await evaluate(`${panel}.firstElementChild.textContent`), 'More');
  assert.equal(await evaluate(`${radio(0)}.getAttribute('aria-checked')`), 'true');
  await press('b', 66, 'b');
  await waitFor(`document.activeElement === ${radio(2)}`);
  await press('Home', 36);
  await waitFor(`document.activeElement === ${radio(0)}`);
  await press('ArrowDown', 40);
  await waitFor(`document.activeElement === ${radio(1)}`);
  await press('Enter', 13, '\r');
  await waitFor(`${closed} && document.activeElement === ${trigger} && ${trigger}.textContent.includes('Integrations')`);
  assert.deepEqual(await evaluate(`[
    ${showcase}.dataset.triggerClicks, ${showcase}.dataset.triggerDragovers, ${showcase}.dataset.triggerDrops
  ]`), ['1', '1', '1']);
  await press('Enter', 13, '\r');
  await waitFor(`${open} && document.activeElement === ${radio(0)}`);
  assert.equal(await evaluate(`${radio(1)}.getAttribute('aria-checked')`), 'true');
  await press('Escape', 27);
  await waitFor(`${closed} && document.activeElement === ${trigger}`);
  await press('Enter', 13, '\r');
  await waitFor(`${open} && document.activeElement === ${radio(0)}`);
  await press('Tab', 9);
  await waitFor(`${closed} && document.activeElement.id === 'tab-menu-after'`);
  await evaluate(`${trigger}.click()`);
  await waitFor(`${open} && ${showcase}.dataset.triggerClicks === '4'`);
  await evaluate(`${trigger}.click()`);
  await waitFor(`${closed} && ${showcase}.dataset.triggerClicks === '5'`);

  const basic = "document.getElementById('tab-menu-basic')";
  const basicStrip = `${basic}.querySelector('.astryx-tab-strip')`;
  const basicTrigger = `${basicStrip}.querySelector('[aria-haspopup=menu]')`;
  const basicPanel = `document.getElementById(${basicTrigger}.getAttribute('aria-controls'))`;
  const basicOverview = `${basicStrip}.querySelector('[data-tab-value=overview]')`;
  const basicActivity = `${basicStrip}.querySelector('[data-tab-value=activity]')`;
  const basicClosed = `!${basicPanel}.matches(':popover-open') && ${basicTrigger}.getAttribute('aria-expanded') === 'false'`;
  assert.equal(await evaluate(`${basic}.querySelector('h2').textContent`), 'TabMenu — Basic');
  assert.deepEqual(await evaluate(stripStops(basic)), ['overview', 'activity', 'menu']);
  assert.equal(await evaluate(`${basicOverview}.getAttribute('aria-current')`), 'true');
  assert.equal(await evaluate(`${basicTrigger}.textContent.trim()`), 'More⌄');
  assert.equal(await evaluate(`${basicTrigger}.tabIndex`), -1);
  await waitFor(basicClosed);
  await evaluate(`${basicTrigger}.click()`);
  await waitFor(`${basicPanel}.matches(':popover-open') && ${basicTrigger}.getAttribute('aria-expanded') === 'true'`);
  assert.deepEqual(await evaluate(`[...${basicPanel}.querySelectorAll('[role=menuitemradio]')]
    .map(node => [node.getAttribute('aria-label'), node.getAttribute('aria-checked')])`), [['Settings', 'false'], ['Billing', 'false']]);
  await evaluate(`${basicPanel}.querySelector('[aria-label=Billing]').click()`);
  await waitFor(`${basicClosed} && ${basicTrigger}.textContent.trim() === 'Billing⌄' && ${basicTrigger}.tabIndex === 0`);
  assert.equal(await evaluate(`${basicTrigger}.getAttribute('aria-current')`), 'true');
  assert.equal(await evaluate(`${basicOverview}.getAttribute('aria-current')`), null);
  // A pointer activation focuses Activity; click() alone would keep the trigger's roving stop.
  await evaluate(`${basicActivity}.focus(); ${basicActivity}.click()`);
  await waitFor(`${basicActivity}.getAttribute('aria-current') === 'true' && ${basicTrigger}.textContent.trim() === 'More⌄' && ${basicTrigger}.tabIndex === -1`);
  assert.equal(await evaluate(`${trigger}.textContent.trim()`), 'Integrations⌄');
  assert.deepEqual(exceptions, []);
  console.log('TabMenu: trigger forwarding, disclosure, controlled selection, keyboard and both examples passed');
});
