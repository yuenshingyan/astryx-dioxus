import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8161'});
  await waitFor(`!!document.getElementById('input-group-closure-success')`);

  assert.deepEqual(await evaluate(`['sm', 'md', 'lg'].map(size => {
    const row = document.getElementById('input-group-closure-' + size);
    return [row.dataset.size, row.offsetHeight, row.querySelector('.astryx-text-input').dataset.size,
      row.hasAttribute('aria-disabled'), row.closest('.astryx-field').hasAttribute('data-label-hidden')];
  })`), [['sm', 28, 'sm', false, false], ['md', 32, 'md', false, false], ['lg', 36, 'lg', false, false]],
  'Default md and explicit sm/lg provide size to actual TextInputs');

  assert.deepEqual(await evaluate(`(() => {
    const row = name => document.getElementById('input-group-closure-' + name);
    const field = name => row(name).closest('.astryx-field');
    const label = name => document.getElementById(row(name).getAttribute('aria-labelledby'));
    const hidden = label('hidden').getBoundingClientRect();
    return [label('hidden').textContent.trim(), hidden.width <= 1 && hidden.height <= 1,
      row('disabled').getAttribute('aria-disabled'), row('disabled').querySelector('button').getAttribute('aria-disabled'),
      getComputedStyle(row('disabled')).opacity, getComputedStyle(row('disabled')).cursor,
      !!field('optional').querySelector('.astryx-field-label__marker')?.textContent.includes('Optional'),
      !!field('required').querySelector('.astryx-field-label__marker')?.textContent.includes('Required'),
      !!field('md').querySelector('.astryx-field-label__marker')];
  })()`), ['Hidden account', true, 'true', 'true', '0.5', 'default', true, true, false]);

  for (const status of ['warning', 'error', 'success']) {
    assert.deepEqual(await evaluate(`(() => {
      const status = ${JSON.stringify(status)};
      const row = document.getElementById('input-group-closure-' + status);
      const refs = row.getAttribute('aria-describedby').split(/\\s+/).map(id => document.getElementById(id));
      const style = getComputedStyle(row);
      return [row.dataset.status, refs.map(node => node.textContent.trim()), refs[1].dataset.variant,
        refs[0].getBoundingClientRect().bottom <= row.getBoundingClientRect().top,
        refs[1].getBoundingClientRect().top >= row.getBoundingClientRect().bottom,
        ...['Top', 'Right', 'Bottom', 'Left'].map(side => style['border' + side + 'Width'])];
    })()`), [status, [`Helper ${status}`, `Message ${status}`], 'detached', true, true,
      '0px', '0px', '0px', '0px'], `${status}: ordered helper/message, detached below row, no automatic border`);
  }

  const {nodes} = await send('Accessibility.getFullAXTree');
  for (const name of ['Hidden account', 'Size sm', 'Size md', 'Size lg']) {
    assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'group' && node.name?.value === name),
      `Accessible group name: ${name}`);
  }
  for (const status of ['warning', 'error', 'success']) {
    assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'group'
      && node.name?.value === `Status ${status}`
      && node.description?.value === `Helper ${status} Message ${status}`));
  }
  assert.deepEqual(exceptions, []);
  console.log('InputGroup closure: size inheritance, independent flags, accessible names, detached statuses and border contract passed');
});
