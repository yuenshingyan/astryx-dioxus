import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8175'});
  await waitFor(`!!document.getElementById('typeahead-item-narrow')`);
  assert.deepEqual(await evaluate(`Array.from(document.querySelectorAll('#typeahead-item-examples > :is(h2, h3)'),
    heading => heading.textContent).slice(0, 3)`), ['TypeaheadItem', 'TypeaheadItem — Basic', 'Typeahead Item']);
  assert.deepEqual(await evaluate(`(() => {
    const item = document.getElementById('typeahead-item-narrow');
    const [icon, content] = item.children;
    return [getComputedStyle(item).opacity, item.tabIndex, item.getAttribute('role'),
      icon.getBoundingClientRect().left > content.getBoundingClientRect().left,
      [...content.children].every(line => line.scrollWidth > line.clientWidth && getComputedStyle(line).textOverflow === 'ellipsis')];
  })()`), ['0.5', -1, null, true, true]);

  const input = id => `document.querySelector('#${id} input[role=combobox]')`;
  const listbox = field => `document.getElementById(${field}.getAttribute('aria-controls'))`;
  const rows = field => `${listbox(field)}?.querySelectorAll('[role=option]')`;
  const content = field => `Array.from(${rows(field)}, row => {
    const item = row.querySelector('.astryx-typeahead-item');
    return [item.querySelector('.astryx-typeahead-item__label').textContent,
      item.querySelector('.astryx-typeahead-item__description').textContent,
      item.firstElementChild.matches('.astryx-avatar')];
  })`;
  const basic = input('typeahead-item-basic');
  const showcase = input('typeahead-item-people');
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');

  const grouped = input('typeahead-item-grouped');
  await evaluate(`${grouped}.focus()`);
  await waitFor(`${rows(grouped)}?.length === 3`);
  const defaultContent = await evaluate(content(grouped));
  assert.deepEqual(await evaluate(`(() => {
    const popup = ${listbox(grouped)};
    const names = owner => Array.from(owner.querySelectorAll('[role=option] .astryx-typeahead-item__label'),
      label => label.textContent);
    return Array.from(popup.children, owner => [owner.getAttribute('role'),
      document.getElementById(owner.getAttribute('aria-labelledby'))?.textContent ?? null,
      names(owner)]);
  })()`), [
    ['presentation', null, ['Alice Johnson']],
    ['group', 'Design and Product', ['Bob Smith', 'Charlie Brown']],
  ], 'source group creates a named parent, not a per-item attribute');

  await evaluate(`${basic}.focus()`);
  await waitFor(`${rows(basic)}?.length === 3`);
  const basicContent = await evaluate(content(basic));
  assert.deepEqual(basicContent, [
    ['Alice Johnson', 'Engineer', false],
    ['Bob Smith', 'Designer', false],
    ['Charlie Brown', 'Product Manager', false],
  ]);
  assert.deepEqual(defaultContent, basicContent, 'default and custom TypeaheadItem renderers share the same result content');
  assert.equal(await evaluate(`getComputedStyle(${rows(basic)}[0].querySelector('.astryx-typeahead-item')).opacity`), '1');
  const {nodes} = await send('Accessibility.getFullAXTree');
  for (const name of ['Alice Johnson', 'Product management and planning']) {
    assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'StaticText' && node.name?.value === name), name);
  }
  await send('Input.insertText', {text: 'bOb'});
  await waitFor(`${rows(basic)}?.length === 1`);
  assert.deepEqual(await evaluate(content(basic)), [['Bob Smith', 'Designer', false]]);

  await evaluate(`${showcase}.focus()`);
  await waitFor(`${rows(showcase)}?.length === 4`);
  assert.deepEqual(await evaluate(content(showcase)), [
    ['Alice Johnson', 'Engineer', true],
    ['Bob Smith', 'Designer', true],
    ['Charlie Brown', 'Product Manager', true],
    ['Diana Prince', 'Data Scientist', true],
  ]);
  await send('Input.insertText', {text: 'eVE'});
  await waitFor(`${rows(showcase)}?.length === 1`);
  assert.deepEqual(await evaluate(content(showcase)), [['Eve Davis', 'QA Engineer', true]]);
  await evaluate(`${rows(showcase)}[0].click()`);
  await waitFor(`${showcase}.value === 'Eve Davis' && ${showcase}.getAttribute('aria-expanded') === 'false'`);

  assert.deepEqual(exceptions, []);
  console.log('TypeaheadItem: default and custom results, source grouping, RTL, dimming, and accessible text passed');
});
