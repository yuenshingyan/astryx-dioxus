import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8200'});
  await waitFor(`document.querySelectorAll('#steps-list > li').length === 3`);
  assert.deepEqual(await evaluate(`(() => {
    const steps = document.getElementById('steps-list');
    const settings = document.getElementById('settings-list');
    const native = document.getElementById('native-rows-list');
    return [steps.tagName, steps.start, steps.hasAttribute('start'), steps.dataset.density,
      native.start, native.dataset.density, settings.tagName, settings.dataset.density,
      getComputedStyle(settings).rowGap, getComputedStyle(settings).overflowX];
  })()`), ['OL', 1, false, 'balanced', 3, 'compact', 'UL', 'balanced', '2px', 'clip']);
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'list' && node.name?.value === 'Setup resources'));
  assert.deepEqual(await evaluate(`(() => {
    const examples = document.getElementById('list-examples');
    const basic = examples.querySelector('#list-basic');
    const bullets = examples.querySelector('#list-bulleted-features');
    const messages = examples.querySelector('#list-messages');
    return {
      titles: [...examples.querySelectorAll('h2, h3')].slice(0, 5).map(title => title.textContent),
      basic: [...basic.children].map(row => [
        row.tagName,
        row.querySelector('.astryx-item__label').textContent,
        row.querySelector('.astryx-item__description').textContent,
        row.querySelectorAll('a, button, [tabindex]').length,
      ]),
      bullets: [...bullets.children].map(row => {
        const marker = row.querySelector('[data-kind]');
        const paint = getComputedStyle(marker, '::before');
        return [row.querySelector('.astryx-item__label').textContent,
          marker.dataset.kind, marker.getAttribute('aria-hidden'),
          paint.width, paint.height, paint.borderRadius,
          paint.backgroundColor === getComputedStyle(marker).color];
      }),
      messages: [...messages.children].map(row => {
        const avatar = row.querySelector('.astryx-avatar');
        const rect = avatar.getBoundingClientRect();
        return {
          label: row.querySelector('.astryx-item__label').textContent,
          preview: row.querySelector('.astryx-item__description').textContent,
          avatar: [avatar.getAttribute('aria-label'), rect.width, rect.height],
          unread: row.querySelector('.astryx-badge')?.textContent ?? null,
          anatomy: [...row.children].map(part => part.className),
          divider: getComputedStyle(row).borderBlockEndWidth,
        };
      }),
    };
  })()`), {
    titles: ['List', 'List — Basic', 'List — Bulleted Features', 'List — Message List', 'List — Ordered Steps'],
    basic: [
      ['LI', 'Notifications', 'Manage your alerts', 0],
      ['LI', 'Privacy', 'Control your data', 0],
      ['LI', 'Security', 'Password and 2FA', 0],
    ],
    bullets: ['Accessible by default', 'Themeable with StyleX', 'Composable and extensible']
      .map(label => [label, 'disc', 'true', '6px', '6px', '50%', true]),
    messages: [
      ['Alex Johnson', 'Hey, are we still on for lunch tomorrow?', '2'],
      ['Sam Rivera', 'I pushed the latest changes to the repo', null],
      ['Jordan Lee', 'Can you review the design spec when you get a chance?', '5'],
    ].map(([label, preview, unread], index) => ({
      label, preview, avatar: [label, 40, 40], unread,
      anatomy: ['astryx-item__start', 'astryx-item__content',
        ...(unread === null ? [] : ['astryx-item__end'])],
      divider: index === 2 ? '0px' : '1px',
    })),
  });
  assert.equal(await evaluate(`(() => {
    const rows = [...document.querySelectorAll('#native-rows-list > li')];
    if (rows.length !== 2) return false;
    const [first, second] = rows.map(row => row.getBoundingClientRect());
    return first.width > 0 && first.bottom <= second.top && first.width === second.width;
  })()`), true, 'native rows should stack instead of occupying adjacent marker tracks');
  await evaluate(`document.querySelector('#native-rows-list > li:first-child > a').focus()`);
  await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9});
  await waitFor(`document.activeElement?.matches('#native-rows-list > li:last-child > a')`);
  const metrics = await evaluate(`(() => {
    const host = document.createElement('div');
    host.className = 'astryx-card';
    host.style.cssText = '--_card-padding-inline-start:24px;--_card-padding-inline-end:12px;--_card-padding-block-start:4px;--_card-padding-block-end:6px;--_card-radius:20px';
    const list = document.getElementById('settings-list').cloneNode(true);
    list.removeAttribute('id');
    const [first, , last] = list.children;
    const heading = document.createElement('div');
    heading.textContent = 'Settings';
    const edges = edge => {
      list.dataset.edge = edge;
      list.toggleAttribute('data-container-corner', edge === 'bleed');
      for (const row of list.children) {
        row.className = 'astryx-item astryx-list-item astryx-list-item--' + edge;
      }
    };
    const measure = () => [
      Math.round(first.getBoundingClientRect().left - host.getBoundingClientRect().left),
      Math.round(host.getBoundingClientRect().right - first.getBoundingClientRect().right),
      Math.round(first.querySelector('.astryx-item__label').getBoundingClientRect().left - host.getBoundingClientRect().left),
      parseFloat(getComputedStyle(first).borderStartStartRadius),
      parseFloat(getComputedStyle(last).borderEndEndRadius),
    ];
    host.append(list);
    document.getElementById('list-examples').append(host);
    try {
      edges('bleed');
      const bleed = measure();
      const wrapper = document.createElement('div');
      wrapper.className = 'astryx-list__wrapper';
      wrapper.setAttribute('data-container-corner', '');
      list.removeAttribute('data-container-corner');
      host.append(wrapper);
      wrapper.append(heading, list);
      const withHeader = measure();
      wrapper.remove();
      host.append(list);
      edges('outset');
      const outset = measure();
      edges('flush');
      const flush = measure();
      list.style.setProperty('--astryx-item-padding-inline', '5px');
      const themedFlush = measure();
      edges('outset');
      const themedOutset = measure();
      list.style.setProperty('--astryx-item-padding-inline', '30px');
      edges('bleed');
      const themedBleed = measure();
      list.style.removeProperty('--astryx-item-padding-inline');
      const region = document.createElement('div');
      region.className = 'astryx-layout-content';
      host.append(region);
      region.append(list);
      edges('bleed');
      const automaticLayout = getComputedStyle(list).marginInlineStart;
      const automaticRadius = getComputedStyle(first).borderStartStartRadius;
      region.style.setProperty('--_layout-content-padding', '12px');
      const explicitLayout = getComputedStyle(list).marginInlineStart;
      const explicitRadius = getComputedStyle(first).borderStartStartRadius;
      return {bleed, withHeader, outset, flush, themedFlush, themedOutset, themedBleed,
        automaticLayout, automaticRadius, explicitLayout, explicitRadius};
    } finally {
      host.remove();
    }
  })()`);
  assert.deepEqual(metrics.bleed, [0, 0, 24, 16, 14]);
  assert.deepEqual(metrics.withHeader, [0, 0, 24, 0, 14]);
  assert.deepEqual(metrics.outset.slice(0, 3), [16, 4, 24]);
  assert.deepEqual(metrics.flush.slice(0, 3), [24, 12, 24]);
  assert.deepEqual(metrics.themedFlush.slice(0, 3), [24, 12, 29]);
  assert.deepEqual(metrics.themedOutset.slice(0, 3), [19, 7, 24]);
  assert.deepEqual(metrics.themedBleed.slice(0, 3), [0, 0, 30]);
  assert.equal(metrics.automaticLayout, '0px');
  assert.ok(parseFloat(metrics.automaticRadius) > 0, 'automatic Layout falls back to padded');
  assert.equal(metrics.explicitLayout, '-12px');
  assert.equal(metrics.explicitRadius, '0px');
  assert.deepEqual(exceptions, []);
  console.log('List: examples, native semantics, ordered row placement, Tab order and edge geometry passed');
});
