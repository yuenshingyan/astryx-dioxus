import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Geometry assertions are behavioral checks, not pinned-appearance evidence.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8201'});
  await waitFor(`!!document.getElementById('item-align-tall')`);
  await evaluate('document.fonts.ready.then(() => true)');

  const alignment = await evaluate(`(() => {
    const metrics = id => {
      const row = document.getElementById(id);
      const label = row.querySelector('.astryx-item__label');
      const content = row.querySelector('.astryx-item__content').getBoundingClientRect();
      const line = label.getBoundingClientRect();
      const marks = [...row.querySelectorAll('[data-item-mark]')].map(mark => {
        const rect = mark.getBoundingClientRect();
        return {top: rect.top, center: (rect.top + rect.bottom) / 2};
      });
      return {marks, contentCenter: (content.top + content.bottom) / 2,
        labelTop: line.top, lineCenter: line.top + parseFloat(getComputedStyle(label).lineHeight) / 2,
        inset: line.top - row.getBoundingClientRect().top - parseFloat(getComputedStyle(row).paddingTop)};
    };
    return Object.fromEntries(['center', 'start', 'first-line', 'tall'].map(name =>
      [name, metrics('item-align-' + name)]));
  })()`);
  const near = (actual, expected, message) => assert.ok(Math.abs(actual - expected) <= 1,
    `${message}: ${actual} vs ${expected}`);
  for (const mark of alignment.center.marks) {
    near(mark.center, alignment.center.contentCenter, 'center slots center on the full text block');
  }
  for (const mark of alignment.start.marks) {
    near(mark.top, alignment.start.labelTop, 'start slots share the label top');
  }
  for (const mark of alignment['first-line'].marks) {
    near(mark.center, alignment['first-line'].lineCenter, 'small slots center on the first label line');
  }
  near(alignment.tall.marks[0].center, alignment.tall.lineCenter, 'tall slot centers on the first label line');
  assert.ok(alignment.tall.inset > alignment['first-line'].inset + 10,
    'a tall slot must push text down rather than overflow above the row');

  assert.deepEqual(await evaluate(`['default', 'compact', 'spacious'].map(name => {
    const style = getComputedStyle(document.getElementById('item-density-' + name));
    return [style.paddingBlockStart, style.paddingBlockEnd, style.paddingInlineStart, style.paddingInlineEnd];
  })`), [
    ['8px', '8px', '8px', '8px'],
    ['4px', '4px', '8px', '8px'],
    ['12px', '12px', '12px', '12px'],
  ]);

  assert.deepEqual(await evaluate(`(() => {
    const row = document.getElementById('item-inline-preview');
    const label = row.querySelector('.astryx-item__label');
    const description = row.querySelector('.astryx-item__description');
    const labelRect = label.getBoundingClientRect();
    const descriptionRect = description.getBoundingClientRect();
    const stacked = document.querySelector('#item-align-center .astryx-item__description');
    return [label.scrollWidth <= label.clientWidth, description.scrollWidth > description.clientWidth,
      getComputedStyle(description).textOverflow,
      Math.abs((labelRect.top + labelRect.bottom) / 2 - (descriptionRect.top + descriptionRect.bottom) / 2) <= 1,
      stacked.getBoundingClientRect().top >= document.querySelector('#item-align-center .astryx-item__label').getBoundingClientRect().bottom];
  })()`), [true, true, 'ellipsis', true, true]);

  assert.deepEqual(await evaluate(`['item-density-default', 'item-root-li', 'item-root-span'].map(id => {
    const row = document.getElementById(id);
    return [row.tagName, row.hasAttribute('tabindex')];
  })`), [['DIV', false], ['LI', false], ['SPAN', false]]);
  // These assertions establish behavior, not pinned raster parity.
  assert.deepEqual(await evaluate(`['default', 'highlighted', 'selected', 'disabled'].map(name => {
    const row = document.getElementById('item-state-' + name);
    return ['highlighted', 'selected', 'disabled'].map(state => row.hasAttribute('data-' + state));
  })`), [[false, false, false], [true, false, false], [false, true, false], [false, false, true]]);

  assert.deepEqual(await evaluate(`[7, 19].map(count => {
    const row = document.getElementById('item-lines-' + count);
    return ['label', 'description'].map(slot => getComputedStyle(row.querySelector('.astryx-item__' + slot)).webkitLineClamp);
  })`), [['7', '8'], ['19', '20']]);
  assert.deepEqual(await evaluate(`(() => {
    const label = document.querySelector('#item-plain-truncate .astryx-item__label');
    return [getComputedStyle(label).textOverflow, getComputedStyle(label).whiteSpace, label.scrollWidth > label.clientWidth];
  })()`), ['ellipsis', 'nowrap', true]);
  assert.deepEqual(await evaluate(`(() => {
    const row = document.getElementById('item-rich-slots');
    return [[...row.children].map(node => node.getAttribute('data-item-slot') || node.className),
      row.querySelector('.astryx-item__label strong').textContent,
      row.querySelector('.astryx-item__description em').textContent,
      row.querySelector('.astryx-item__label').hasAttribute('data-clamp'),
      !!row.querySelector('.astryx-item__start [role="img"]'),
      row.querySelector('.astryx-item__start img').alt,
      row.querySelector('.astryx-item__start input').type,
      row.querySelector('.astryx-item__end time').getAttribute('datetime'),
      row.querySelector('.astryx-item__end').textContent];
  })()`), [['marker', 'astryx-item__start', 'astryx-item__content', 'astryx-item__end'],
    'Rich title', 'Rich details', false, true, 'Person avatar', 'checkbox', '2026-01-01', 'DraftYesterdayMetadataRow action']);

  assert.equal(await evaluate(`(() => {
    const checkbox = document.querySelector('#item-rich-slots input');
    checkbox.click();
    return checkbox.checked;
  })()`), true, 'a checkbox supplied in a static leading slot retains native activation');

  const key = async (key, code, virtualKey) => {
    // Native Enter activation needs the character payload, not only a key code.
    await send('Input.dispatchKeyEvent', {
      type: 'keyDown', key, code, windowsVirtualKeyCode: virtualKey,
      text: key === 'Enter' ? '\r' : key === ' ' ? ' ' : undefined,
    });
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key, code, windowsVirtualKeyCode: virtualKey});
  };
  await evaluate(`document.getElementById('item-before-disabled').focus()`);
  await key('Tab', 'Tab', 9);
  assert.equal(await evaluate(`document.activeElement === document.querySelector('#item-disabled-action button')`), true,
    'disabled action remains in sequential keyboard navigation');
  await key('Enter', 'Enter', 13);
  await key(' ', 'Space', 32);
  await evaluate(`document.activeElement.click()`);
  assert.equal(await evaluate(`document.getElementById('item-activation-count').textContent`), '0',
    'disabled native button suppresses Enter, Space, and synthetic click');
  await key('Tab', 'Tab', 9);
  assert.equal(await evaluate(`document.activeElement === document.querySelector('#item-disabled-link a')`), true,
    'disabled native link remains the next tab stop');
  assert.deepEqual(await evaluate(`(() => {
    const a = document.activeElement;
    return [a.getAttribute('role'), a.getAttribute('aria-disabled'), a.hasAttribute('href'), a.hasAttribute('target'), a.hasAttribute('rel')];
  })()`), ['link', 'true', false, false, false]);
  const hash = await evaluate('location.hash');
  await key('Enter', 'Enter', 13);
  await key(' ', 'Space', 32);
  await evaluate('document.activeElement.click()');
  assert.equal(await evaluate('location.hash'), hash, 'disabled link cannot navigate');
  await key('Tab', 'Tab', 9);
  assert.equal(await evaluate('document.activeElement.id'), 'item-after-disabled');

  // Exercise a real pointer on the disabled native button, not just element.click().
  const point = await evaluate(`(() => {
    const button = document.querySelector('#item-disabled-action button');
    button.scrollIntoView({block: 'center'});
    const rect = button.getBoundingClientRect();
    return {x: rect.left + rect.width / 2, y: rect.top + rect.height / 2};
  })()`);
  await send('Input.dispatchMouseEvent', {type: 'mousePressed', button: 'left', clickCount: 1, ...point});
  await send('Input.dispatchMouseEvent', {type: 'mouseReleased', button: 'left', clickCount: 1, ...point});
  assert.equal(await evaluate(`document.getElementById('item-activation-count').textContent`), '0');
  await evaluate(`document.getElementById('item-toggle-disabled').click()`);
  await waitFor(`!document.querySelector('#item-disabled-action button').hasAttribute('aria-disabled')`);
  await evaluate(`document.querySelector('#item-disabled-action button').focus()`);
  await key('Enter', 'Enter', 13);
  await waitFor(`document.getElementById('item-activation-count').textContent === '1'`);
  await key(' ', 'Space', 32);
  await waitFor(`document.getElementById('item-activation-count').textContent === '2'`);

  const paddingPoint = await evaluate(`(() => {
    const row = document.getElementById('item-enabled-action');
    row.scrollIntoView({block: 'center'});
    const rect = row.getBoundingClientRect();
    return {x: rect.left + 2, y: rect.top + rect.height / 2};
  })()`);
  await send('Input.dispatchMouseEvent', {type: 'mousePressed', button: 'left', clickCount: 1, ...paddingPoint});
  await send('Input.dispatchMouseEvent', {type: 'mouseReleased', button: 'left', clickCount: 1, ...paddingPoint});
  await waitFor(`document.getElementById('item-activation-count').textContent === '3'`);

  assert.deepEqual(await evaluate(`['item-enabled-action', 'item-enabled-link'].map(id => {
    const row = document.getElementById(id);
    return [row.querySelector('.astryx-item__content').tagName, row.querySelectorAll('button, a').length, row.hasAttribute('tabindex')];
  })`), [['BUTTON', 1, false], ['A', 1, false]]);
  assert.deepEqual(await evaluate(`(() => {
    const a = document.querySelector('#item-blank-link a');
    return [a.getAttribute('target'), a.getAttribute('rel').split(/\\s+/)];
  })()`), ['_blank', ['nofollow', 'NOOPENER', 'noopener', 'noreferrer']]);
  assert.equal(await evaluate(`document.querySelector('#item-enabled-link a').getAttribute('target')`), '_self');
  await evaluate(`document.querySelector('#item-enabled-link a').focus()`);
  await key('Enter', 'Enter', 13);
  await waitFor(`location.hash === '#item-enabled-destination'`);
  // Item:09: the nested input is the sole primary action and keyboard stop.
  assert.deepEqual(await evaluate(`(() => {
    const row = document.getElementById('item-delegate');
    return [row.querySelectorAll('input').length, row.querySelectorAll('button').length,
      row.querySelectorAll('a').length, row.hasAttribute('tabindex'),
      row.querySelector('.astryx-item__content').tagName];
  })()`), [1, 1, 0, false, 'SPAN'], 'delegation adds no invisible action or root tab stop');
  await evaluate(`document.getElementById('item-before-delegate').focus()`);
  await key('Tab', 'Tab', 9);
  assert.equal(await evaluate('document.activeElement.id'), 'item-delegate-control');
  await key(' ', 'Space', 32);
  await waitFor(`document.getElementById('item-delegate-count').textContent === '1'`);
  await key('Tab', 'Tab', 9);
  assert.equal(await evaluate('document.activeElement.id'), 'item-delegate-independent');
  await key('Tab', 'Tab', 9);
  assert.equal(await evaluate('document.activeElement.id'), 'item-after-delegate');
  const delegateHash = await evaluate('location.hash');
  const delegatePoint = await evaluate(`(() => {
    const row = document.getElementById('item-delegate');
    row.scrollIntoView({block: 'center'});
    const r = row.getBoundingClientRect();
    return {x: r.left + 2, y: r.top + r.height / 2};
  })()`);
  const clickDelegateSurface = async () => {
    await send('Input.dispatchMouseEvent', {type: 'mousePressed', button: 'left', clickCount: 1, ...delegatePoint});
    await send('Input.dispatchMouseEvent', {type: 'mouseReleased', button: 'left', clickCount: 1, ...delegatePoint});
  };
  await clickDelegateSurface();
  await waitFor(`document.getElementById('item-delegate-count').textContent === '2'`);
  await evaluate(`document.getElementById('item-delegate-control').click()`);
  await waitFor(`document.getElementById('item-delegate-count').textContent === '3'`);
  await evaluate(`document.getElementById('item-delegate-independent').click()`);
  await waitFor(`document.getElementById('item-independent-count').textContent === '1'`);
  assert.equal(await evaluate(`document.getElementById('item-delegate-count').textContent`), '3',
    'direct control activates once; independent control is not delegated');
  assert.equal(await evaluate(`document.getElementById('item-ignored-count').textContent`), '0',
    'onclick is ignored in delegation mode');
  assert.equal(await evaluate('location.hash'), delegateHash, 'href is ignored in delegation mode');
  await evaluate(`document.getElementById('item-toggle-delegate').click()`);
  await waitFor(`document.getElementById('item-delegate').getAttribute('aria-disabled') === 'true'`);
  await clickDelegateSurface();
  assert.equal(await evaluate(`document.getElementById('item-delegate-count').textContent`), '3',
    'disabled delegation does not activate the nested control');
  assert.deepEqual(exceptions, []);
  console.log('Item closure: layout, states, arbitrary clamps, content slots, native actions, disabled keyboard/pointer inertness, and safe rel passed');
});
