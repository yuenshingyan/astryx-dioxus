import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8207'});
  const query = selector => `document.querySelector(${JSON.stringify(selector)})`;
  const id = name => `#checkbox-list-item-${name}`;
  const count = name => `${query(id(name))}.textContent.trim()`;
  const checked = selector => `${query(selector)}.checked`;
  const busy = selector => `${query(selector)}.getAttribute('aria-busy')`;
  const spinner = selector => `${query(`${selector} .astryx-spinner__rotor`)} !== null`;
  const point = selector => evaluate(`(() => {
    const el = ${query(selector)};
    const rect = el.getBoundingClientRect();
    if (rect.top < 0 || rect.bottom > innerHeight) el.scrollIntoView({block: 'center'});
    const {x, y, width, height} = el.getBoundingClientRect();
    return {x: x + width / 2, y: y + height / 2};
  })()`);
  const mouse = (type, xy) => send('Input.dispatchMouseEvent', {type, ...xy, button: 'left', clickCount: 1});
  const click = async selector => {
    const xy = await point(selector);
    await mouse('mouseMoved', xy);
    await mouse('mousePressed', xy);
    await mouse('mouseReleased', xy);
  };
  const space = async selector => {
    await evaluate(`${query(selector)}.focus()`);
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key: ' ', code: 'Space', windowsVirtualKeyCode: 32});
    }
  };
  const afterPaint = () => evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve(true))))');
  const rowPaint = row => `getComputedStyle(${query(row)}).backgroundImage !== 'none'`;
  const boxPaint = row => `getComputedStyle(${query(`${row} > .astryx-item__start .astryx-checkbox-indicator`)}).backgroundImage !== 'none'`;
  const label = row => `${row} .astryx-item__label`;
  const description = row => `${row} .astryx-item__description`;

  await waitFor(`${query(id('change-requests'))} !== null`);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  assert.deepEqual(await evaluate(`['basic', 'showcase'].map(name => {
    const root = document.getElementById('checkbox-list-item-' + name);
    return [root.querySelector('ul').hasAttribute('data-dividers'), [...root.querySelectorAll('input')].map(input => [
      input.labels[0].textContent, input.checked, input.getAttribute('aria-disabled'),
      document.getElementById(input.getAttribute('aria-describedby')).textContent,
    ])];
  })`), [
    [false, [
      ['Product updates', true, null, 'New features and improvements'],
      ['Security alerts', false, null, 'Important account security notifications'],
      ['Marketing', false, null, 'Tips, offers, and promotions'],
    ]],
    [true, [
      ['Product updates', true, null, 'New features and improvements'],
      ['Security alerts', true, null, 'Important account security notifications'],
      ['Marketing', false, null, 'Tips, offers, and promotions'],
      ['Beta program', false, 'true', 'Currently closed to new members'],
    ]],
  ]);
  const valueLessItem = '#checkbox-list-select-all li:nth-child(3)';
  assert.equal(await evaluate(checked(`${valueLessItem} input`)), false);
  await click(label(valueLessItem));
  await waitFor(checked(`${valueLessItem} input`));

  const product = `${id('basic')} li:first-child`;
  const security = `${id('basic')} li:nth-child(2)`;
  await click(label(security));
  await waitFor(checked(`${security} input`));
  await space(`${product} input`);
  await waitFor(`!${checked(`${product} input`)} && ${checked(`${security} input`)}`);
  const beta = `${id('showcase')} li:last-child`;
  await click(label(beta));
  assert.equal(await evaluate(checked(`${beta} input`)), false);

  const rich = id('rich');
  const richInput = `${rich} input`;
  await waitFor(`${query(richInput)}.indeterminate`);
  const {nodes} = await send('Accessibility.getFullAXTree');
  const ax = name => nodes.find(node => !node.ignored && node.role?.value === 'checkbox' && node.name?.value === name);
  assert.equal(ax('Policy updates Learn more')?.description?.value, 'Notifications Details');
  assert.ok(ax('Pro plan Recommended option'));
  await click(`${rich} a`);
  assert.ok(await evaluate(`location.hash === ${JSON.stringify(id('standalone'))} && ${query(richInput)}.indeterminate`));
  await click(`${description(rich)} button`);
  await click(`${rich} .astryx-item__end button`);
  await waitFor(`${count('counts')} === '0:2' && ${query(richInput)}.indeterminate`);
  await click(label(rich));
  await waitFor(`${count('counts')} === '1:2' && ${checked(richInput)} && document.activeElement === ${query(richInput)}`);

  const loading = id('loading');
  assert.ok(await evaluate(`${busy(loading)} === 'true' && ${busy(`${loading} input`)} === 'true' && ${spinner(loading)}`));
  await click(label(loading));
  await click(`${loading} input`);
  await space(`${loading} input`);
  await afterPaint();
  assert.ok(await evaluate(`${count('counts')} === '1:2' && !${checked(`${loading} input`)}`));

  const sync = id('sync');
  const syncInput = `${sync} input`;
  const backup = id('backup');
  assert.ok(await evaluate(`!${checked(syncInput)} && !${query(syncInput)}.indeterminate`));
  await click(label(sync));
  await waitFor(`${count('change-requests')} === '1' && ${busy(sync)} === 'true' && ${busy(syncInput)} === 'true' && ${spinner(sync)} && ${checked(syncInput)}`);
  assert.ok(await evaluate(`${busy(backup)} === null && ${busy(`${backup} input`)} === null && !(${spinner(backup)}) && !${checked(`${backup} input`)}`));
  await click(label(sync));
  await click(syncInput);
  await space(syncInput);
  await afterPaint();
  assert.ok(await evaluate(`${count('change-requests')} === '1' && ${count('counts')} === '1:2' && ${checked(syncInput)}`));
  await click(id('settle'));
  await waitFor(`${busy(syncInput)} === null && !${checked(syncInput)} && !(${spinner(sync)})`);
  await space(syncInput);
  await waitFor(`${count('change-requests')} === '2' && ${busy(syncInput)} === 'true'`);
  await click(id('accept'));
  await waitFor(`${busy(syncInput)} === null && ${checked(syncInput)} && !(${spinner(sync)})`);

  // A second item remains interactive during the first item's pending action.
  await space(syncInput);
  await waitFor(`${count('change-requests')} === '3' && ${busy(syncInput)} === 'true' && !${checked(syncInput)}`);
  assert.ok(await evaluate(`${busy(backup)} === null && !(${spinner(backup)})`));
  await space(`${backup} input`);
  await waitFor(`${count('change-requests')} === '4' && ${checked(`${backup} input`)} && ${busy(`${backup} input`)} === 'true'`);
  assert.ok(await evaluate(`${busy(sync)} === 'true' && ${spinner(sync)} && ${spinner(backup)} && !${checked(syncInput)}`));
  await click(id('settle'));
  await waitFor(`${busy(sync)} === null && ${busy(syncInput)} === null && !(${spinner(sync)})`);
  assert.ok(await evaluate(`${busy(backup)} === 'true' && ${busy(`${backup} input`)} === 'true' && ${spinner(backup)}`));
  await click(id('accept'));
  await waitFor(`${busy(backup)} === null && ${busy(`${backup} input`)} === null && !(${spinner(backup)})`);
  assert.ok(await evaluate(`!${checked(syncInput)} && ${checked(`${backup} input`)} && ${count('change-requests')} === '4'`));

  const alignments = await evaluate(`[...document.querySelectorAll('${id('alignment')} li')].map(row => {
    const input = row.querySelector('input').getBoundingClientRect();
    const label = row.querySelector('.astryx-item__label').getBoundingClientRect();
    const bounds = row.getBoundingClientRect();
    return {align: row.dataset.align, labelHeight: label.height, relativeToLabel: input.top - label.top,
      centerOffset: Math.abs((input.top + input.bottom - bounds.top - bounds.bottom) / 2)};
  })`);
  assert.deepEqual(alignments.map(row => row.align), ['center', 'start', 'first-line']);
  assert.ok(alignments.every(row => row.labelHeight >= 64), JSON.stringify(alignments));
  assert.ok(alignments[0].centerOffset < 1, JSON.stringify(alignments));
  assert.ok(Math.abs(alignments[1].relativeToLabel) < 1, JSON.stringify(alignments));
  assert.ok(Math.abs(alignments[2].relativeToLabel - 4) < 4, JSON.stringify(alignments));

  // A fine-pointer hold on the box paints it, not the row.
  await send('Emulation.setTouchEmulationEnabled', {enabled: false});
  await waitFor(`matchMedia('(pointer: fine)').matches`);
  const fine = await point(`${product} input`);
  await mouse('mouseMoved', fine);
  await mouse('mousePressed', fine);
  assert.ok(await evaluate(`${boxPaint(product)} && !(${rowPaint(product)})`));
  await mouse('mouseReleased', fine);
  await waitFor(checked(`${product} input`));

  await send('Emulation.setTouchEmulationEnabled', {enabled: true, maxTouchPoints: 1});
  await waitFor(`matchMedia('(pointer: coarse)').matches && ${query(product)}.hasAttribute('data-astryx-container-press')`);
  for (const [index, target] of [`${product} input`, label(product), description(product)].entries()) {
    const {x, y} = await point(target);
    await send('Input.dispatchTouchEvent', {type: 'touchStart', touchPoints: [{x, y}]});
    await waitFor(`${rowPaint(product)} && ${boxPaint(product)}`);
    await send('Input.dispatchTouchEvent', {type: 'touchEnd', touchPoints: []});
    await waitFor(`${checked(`${product} input`)} === ${index % 2 === 1}`);
    await waitFor(`!(${rowPaint(product)}) && !(${boxPaint(product)})`);
  }
  assert.deepEqual(exceptions, []);
  console.log('CheckboxListItem: examples, collection and standalone activation, busy guards, rich content AX, layout, and modality paint passed');
});
