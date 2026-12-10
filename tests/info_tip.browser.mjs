import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  // Programmatic focus needs an active page to dispatch the focusin that previews help.
  await send('Page.bringToFront');
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8196'});
  const section = `document.querySelector('#info-tip-examples')`;
  const button = `${section}.querySelector('button[data-testid="rolling-average-info-tip"]')`;
  const tip = `document.getElementById(${button}.getAttribute('aria-describedby'))`;
  await waitFor(`document.hasFocus() && !!${section} && !!${button} && !!document[Symbol.for('astryx.dioxus.button.runtime')]?.records.get(${button}) && !!${tip}`);
  assert.deepEqual(await evaluate(`[...${section}.querySelectorAll('h2, h3')].map(node => node.textContent)`), [
    'InfoTip', 'InfoTip — Metric Definitions', 'InfoTip — Permission Notes',
  ]);
  assert.deepEqual(await evaluate(`[...${section}.querySelectorAll('button')].map(button => [
    button.previousElementSibling?.textContent,
    button.parentElement.nextElementSibling?.textContent,
    button.getAttribute('aria-label'),
    document.getElementById(button.getAttribute('aria-describedby'))?.textContent,
  ])`), [
    ['Rolling average', '1,284', 'About this metric', '30-day rolling average, recomputed nightly.'],
    ['Active users', '48,210', 'About active users', 'People who opened the app at least once in the last 28 days.'],
    ['Retention', '62%', 'About retention', 'Share of last month’s active users who returned this month.'],
    ['Median session', '6m 40s', 'About median session', 'Half of all sessions this week were shorter than this.'],
    ['Owner', 'Design Systems', 'Who can change owner', 'Only admins can change the owner.'],
    ['Visibility', 'Everyone in the workspace', 'Who can change visibility', 'Editors can change this field; viewers cannot.'],
  ]);
  assert.ok(await evaluate(`(() => {
    const glyph = ${button}.querySelector('svg').getBoundingClientRect();
    const rem = parseFloat(getComputedStyle(document.documentElement).fontSize);
    return glyph.width === rem && glyph.height === rem;
  })()`), 'the default icon is one rem square');

  const isOpen = `${tip}.matches(':popover-open')`;
  const isExpanded = `${button}.getAttribute('aria-expanded') === 'true'`;
  const controlsTip = `${button}.getAttribute('aria-controls') === ${tip}.id`;
  const preview = () => waitFor(`${isOpen} && !(${isExpanded}) && ${controlsTip}`);
  const pinned = () => waitFor(`${isOpen} && ${isExpanded} && ${controlsTip}`);
  const closed = () => waitFor(`!${isOpen} && ${button}.getAttribute('aria-expanded') === 'false' && !${button}.hasAttribute('aria-controls')`);
  const press = async (key, code, text) => {
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key, windowsVirtualKeyCode: code, ...(text && {text})});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key, windowsVirtualKeyCode: code});
  };
  const center = selector => evaluate(`(() => {
    const box = ${selector}.getBoundingClientRect();
    return {x: box.x + box.width / 2, y: box.y + box.height / 2};
  })()`);
  const move = point => send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...point});
  const mousePress = point => send('Input.dispatchMouseEvent', {type: 'mousePressed', button: 'left', buttons: 1, clickCount: 1, ...point});
  const mouseRelease = point => send('Input.dispatchMouseEvent', {type: 'mouseReleased', button: 'left', buttons: 0, clickCount: 1, ...point});
  const tap = async point => {
    await send('Input.dispatchTouchEvent', {type: 'touchStart', touchPoints: [{...point, id: 1}]});
    await send('Input.dispatchTouchEvent', {type: 'touchEnd', touchPoints: []});
  };

  // Each content pattern must expose its own help, not only a hidden description.
  assert.equal(await evaluate(`${section}.querySelectorAll('input, select, textarea, [contenteditable="true"]').length`), 0,
    'permission examples present read-only values rather than editing controls');
  const patternLabels = [
    'About this metric', 'About active users', 'About retention', 'About median session',
    'Who can change owner', 'Who can change visibility',
  ];
  for (const label of patternLabels) {
    const trigger = `${section}.querySelector('button[aria-label=${JSON.stringify(label)}]')`;
    const surface = `document.getElementById(${trigger}.getAttribute('aria-describedby'))`;
    await waitFor(`!!document[Symbol.for('astryx.dioxus.button.runtime')]?.records.get(${trigger})`);
    await evaluate(`${trigger}.focus()`);
    assert.equal(await evaluate(`document.hasFocus() && document.activeElement === ${trigger}`), true,
      `${label} receives focus in the active page before preview`);
    await waitFor(`${surface}.matches(':popover-open')`);
    await press('Enter', 13, '\r');
    await waitFor(`${surface}.matches(':popover-open') && ${trigger}.getAttribute('aria-expanded') === 'true'`);
    assert.equal(await evaluate(`${trigger}.getAttribute('aria-controls') === ${surface}.id`), true,
      `${label} pins its own definition or permission note`);
    assert.ok(await evaluate(`${surface}.getBoundingClientRect().width > 0 && ${surface}.getBoundingClientRect().height > 0`),
      `${label} help has a rendered surface (not a visual parity assertion)`);
    await press('Escape', 27);
    await waitFor(`!${surface}.matches(':popover-open') && ${trigger}.getAttribute('aria-expanded') === 'false'`);
  }
  await evaluate('document.activeElement.blur()');

  await closed();
  await evaluate(`(() => {
    ${button}.scrollIntoView({block: 'center'});
    const outside = document.createElement('div');
    outside.style.cssText = 'position:fixed;inset:8px auto auto 8px;width:32px;height:32px;z-index:2147483647';
    // Dismissal here must not depend on blur.
    outside.addEventListener('pointerdown', event => event.preventDefault());
    document.body.append(outside);
    window.infoTipOutside = outside;
    window.infoTipAnnouncements = [];
    const channel = '[data-astryx-live-region="polite"]';
    const help = ${tip}.textContent;
    new MutationObserver(records => {
      for (const record of records) {
        if (!record.target.matches?.(channel)) continue;
        for (const node of record.addedNodes) {
          if (node.textContent.includes(help)) window.infoTipAnnouncements.push(node.textContent);
        }
      }
    }).observe(document.body, {childList: true, subtree: true});
    window.infoTipTransitions = [];
    ${tip}.addEventListener('beforetoggle', event => window.infoTipTransitions.push(event.newState));
  })()`);
  const point = await center(button);
  const outside = await center('window.infoTipOutside');
  await move(point);
  await preview();
  assert.deepEqual(await evaluate('window.infoTipAnnouncements'), []);
  await mousePress(point);
  await preview();
  await mouseRelease(point);
  await pinned();
  await waitFor('window.infoTipAnnouncements.length > 0');
  await move(outside);
  assert.deepEqual(await evaluate('window.infoTipTransitions'), ['open'], 'pin keeps the preview surface open');
  assert.deepEqual(await evaluate('window.infoTipAnnouncements'), ['30-day rolling average, recomputed nightly.']);
  assert.ok(await evaluate(`document.activeElement === ${button}`));
  await move(point);
  await mousePress(point);
  await mouseRelease(point);
  await closed();
  await mousePress(point);
  await mouseRelease(point);
  await pinned();
  await waitFor('window.infoTipAnnouncements.length === 2');
  await move(outside);
  await mousePress(outside);
  await closed();
  assert.ok(await evaluate(`document.activeElement === ${button}`));
  await mouseRelease(outside);

  await evaluate(`(() => {
    const before = document.createElement('button');
    ${button}.before(before);
    before.focus();
  })()`);
  await press('Tab', 9);
  await preview();
  assert.ok(await evaluate(`document.activeElement === ${button}`));
  assert.equal(await evaluate('window.infoTipAnnouncements.length'), 2, 'focus preview is silent');
  await press('Enter', 13, '\r');
  await pinned();
  await waitFor('window.infoTipAnnouncements.length === 3');
  await press('Enter', 13, '\r');
  await closed();
  assert.equal(await evaluate('window.infoTipAnnouncements.length'), 3, 'second Enter dismisses without announcing');
  await press('Enter', 13, '\r');
  await pinned();
  await press('Escape', 27);
  await closed();
  assert.ok(await evaluate(`document.activeElement === ${button}`));
  await press(' ', 32, ' ');
  await pinned();
  await press(' ', 32, ' ');
  await closed();
  await press('Enter', 13, '\r');
  await pinned();
  await press('Tab', 9);
  await closed();
  assert.ok(await evaluate(`document.activeElement !== ${button}`));

  await send('Emulation.setTouchEmulationEnabled', {enabled: true, maxTouchPoints: 1});
  await evaluate(`${button}.scrollIntoView({block: 'center'})`);
  const touchPoint = await center(button);
  await tap(touchPoint);
  await pinned();
  await tap(touchPoint);
  await closed();
  await tap(touchPoint);
  await pinned();
  await tap(outside);
  await closed();

  assert.deepEqual(exceptions, []);
  console.log('InfoTip: named examples, preview, pin, announcement DOM write and dismissal passed');
});
