import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8278'});
  await waitFor('Boolean(document.getElementById("use-toast-sync"))');
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');

  const byId = id => `document.getElementById(${JSON.stringify(id)})`;
  const click = target => evaluate(`(${target}).click()`);
  const top = '.astryx-toast-viewport[aria-label="Sync notifications"]';
  const bottom = '#toast-patterns + .astryx-toast-viewport';
  const row = (selector, text) => `Array.from(document.querySelectorAll(${JSON.stringify(
    `${selector} .astryx-toast-viewport__row:not([data-exiting])`,
  )})).find(row => row.textContent.includes(${JSON.stringify(text)}))`;
  const error = row(top, 'Could not sync files');
  const success = row(top, 'Files synced');
  const standard = row(top, 'Report ready');
  const offline = row(bottom, 'You are offline');
  const card = item => `(${item}).querySelector('.astryx-toast.astryx-hosted-toast')`;
  const lastDismissal = `${byId('use-toast-dismissal')}.textContent`;
  const errorTrigger = byId('use-toast-sync-error');
  const closeError = `(${error}).querySelector('button')`;

  await click(errorTrigger);
  await click(byId('use-toast-standard'));
  await waitFor(`Boolean(${error}) && Boolean(${standard})`);
  assert.equal(await evaluate(`${card(error)}.dataset.type`), 'error');
  assert.equal(await evaluate(`(${error}).hasAttribute('data-duration')`), false);
  assert.equal(await evaluate(`${card(error)}.querySelector('.astryx-badge').textContent`), 'Offline');
  assert.deepEqual(await evaluate(`Array.from((${error}).querySelectorAll('button'), b => b.textContent)`), ['Dismiss sync notice']);
  assert.equal(await evaluate(`Boolean((${standard}).querySelector('.astryx-hosted-toast__inner button[aria-label=Dismiss]'))`), true);
  await click(closeError);
  await waitFor(`!(${error}) && ${lastDismissal}.endsWith('Manual')`);
  assert.equal(await evaluate(`Boolean(${standard})`), true);
  // Stress the existing standard layout without adding a production-only test trigger.
  // This checks containment, not pinned appearance or a hardware safe area.
  await send('Emulation.setDeviceMetricsOverride', {width: 240, height: 850, deviceScaleFactor: 1, mobile: false});
  await evaluate(`(${standard}).querySelector('.astryx-hosted-toast__body').textContent = 'Report ready ' + 'LongStatusToken'.repeat(40)`);
  await waitFor(`(${standard})?.hasAttribute('data-settled')`);
  assert.equal(await evaluate(`(() => {
    const row = ${standard};
    const body = row.querySelector('.astryx-hosted-toast__body');
    const close = row.querySelector('[aria-label=Dismiss]');
    const rect = row.getBoundingClientRect();
    const button = close.getBoundingClientRect();
    const style = getComputedStyle(row.closest('.astryx-toast-viewport'));
    return rect.left > 0 && rect.right < innerWidth
      && parseFloat(style.paddingInlineStart) > 0 && parseFloat(style.paddingInlineEnd) > 0
      && parseFloat(style.paddingBlockStart) > 0 && parseFloat(style.paddingBlockEnd) > 0
      && body.scrollWidth === body.clientWidth && body.getBoundingClientRect().height > 40
      && button.width > 0 && button.left >= rect.left && button.right <= rect.right;
  })()`), true, 'long unbroken messages wrap inside viewport gutters and retain the close control');
  await click(`(${standard}).querySelector('[aria-label=Dismiss]')`);
  await send('Emulation.setDeviceMetricsOverride', {width: 1200, height: 1600, deviceScaleFactor: 1, mobile: false});

  // Keep the cursor away from the top-end card so hover cannot pause it.
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x: 1, y: 1});
  await click(byId('use-toast-sync'));
  await waitFor(`Boolean(${success})`);
  assert.equal(await evaluate(`(${success}).dataset.duration`), '1500');
  await waitFor(`!(${success}) && ${lastDismissal}.endsWith('Automatic')`);
  assert.match(await evaluate(`${byId('use-toast-sync-status')}.textContent`), /Files synced/);

  // A native modal makes the page inert. The viewport writes to a live region
  // inside the active dialog and doesn't turn the card into a live region.
  await evaluate(`(() => {
    const dialog = document.createElement('dialog');
    dialog.id = 'use-toast-test-modal';
    const button = document.createElement('button');
    button.textContent = 'Close modal';
    dialog.append(button);
    document.body.append(dialog);
    dialog.showModal();
  })()`);
  await click(errorTrigger);
  await waitFor(`document.querySelector('#use-toast-test-modal [data-astryx-modal-live-region=assertive]')
    ?.textContent.includes('Could not sync files')`);
  // The custom close Button has its own empty loading status, unrelated to toast announcements.
  assert.equal(await evaluate(`(() => {
    const row = ${error};
    const live = ':is([role=alert],[role=status],[aria-live]):not(button > .astryx-button__status:empty)';
    return row.matches(live) || Boolean(row.querySelector(live));
  })()`), false, 'the hosted toast must leave announcements to the viewport');
  await evaluate(`${byId('use-toast-test-modal')}.close(); ${byId('use-toast-test-modal')}.remove()`);

  // Explicitly inspect cancelability and position while driving the real DOM
  // listeners. A second contact targets the body, not the card; the card only
  // discovers it in the active touches on move or end.
  const gesture = (item, direction, scenario) => evaluate(`(() => {
    const card = ${card(item)};
    const direction = ${direction};
    const scenario = ${JSON.stringify(scenario)};
    const {left, top} = card.getBoundingClientRect();
    const x = left + 24, y = top + 24;
    const contact = (dx, dy, identifier = 1, target = card) => new Touch({
      target, identifier, clientX: x + dx, clientY: y + dy,
    });
    const first = contact(0, 0), second = contact(30, 0, 2, document.body);
    const dispatch = (name, touches, changedTouches) => !card.dispatchEvent(new TouchEvent(name, {
      bubbles: true, cancelable: true, touches, changedTouches,
    }));
    if (scenario === 'mouse') {
      for (const [name, dy] of [['pointerdown', 0], ['pointermove', 70], ['pointerup', 70]]) {
        card.dispatchEvent(new PointerEvent(name, {bubbles: true, cancelable: true,
          pointerType: 'mouse', pointerId: 1, button: 0, clientX: x, clientY: y + dy * direction}));
      }
      return card.style.getPropertyValue('--_toast-swipe-exit-y');
    }
    dispatch('touchstart', [first], [first]);
    const slop = contact(0, 5 * direction);
    const slopCanceled = dispatch('touchmove', [slop], [slop]);
    const moved = scenario === 'horizontal' ? contact(70, 10 * direction)
      : contact(0, (scenario === 'opposite' ? -70 : 70) * direction);
    const moveCanceled = dispatch('touchmove', [moved], [moved]);
    let multiCanceled = false;
    if (scenario === 'multitouch-move') {
      multiCanceled = dispatch('touchmove', [moved, second], [moved]);
    }
    const offset = card.style.getPropertyValue('--_toast-swipe-y');
    dispatch('touchend', scenario === 'multitouch-end' ? [second] : [], [moved]);
    return {slopCanceled, moveCanceled, multiCanceled, offset,
      exit: card.style.getPropertyValue('--_toast-swipe-exit-y')};
  })()`);

  await waitFor(`(${error})?.hasAttribute('data-settled')`);
  for (const scenario of ['horizontal', 'opposite']) {
    assert.deepEqual(await gesture(error, -1, scenario), {
      slopCanceled: false, moveCanceled: false, multiCanceled: false, offset: '', exit: '',
    });
  }
  assert.equal(await gesture(error, -1, 'mouse'), '');
  for (const scenario of ['multitouch-move', 'multitouch-end']) {
    assert.deepEqual(await gesture(error, -1, scenario), {
      slopCanceled: false, moveCanceled: true, multiCanceled: false,
      offset: scenario === 'multitouch-end' ? '-70px' : '', exit: '',
    });
  }
  assert.equal(await evaluate(`Boolean(${error})`), true);
  // Trusted CDP pen input exercises native pointer capture (synthetic pointer
  // IDs cannot acquire capture). Observe cancellation after the real listener.
  const pen = async (item, dx, dy) => {
    const point = await evaluate(`(() => {
      const card = ${card(item)};
      const rect = card.getBoundingClientRect();
      window.__toastPenCanceled = [];
      card.addEventListener('pointermove', event => {
        if (event.pointerType === 'pen') window.__toastPenCanceled.push(event.defaultPrevented);
      }, {signal: (window.__toastPenAudit = new AbortController()).signal});
      // Start in padding, not on the custom layout's interactive close button.
      return {x: rect.left + 8, y: ${dy} > 0 ? rect.top + 8 : rect.bottom - 8};
    })()`);
    const dispatch = (type, x, y) => send('Input.dispatchMouseEvent', {
      type, x, y, pointerType: 'pen', button: 'left', buttons: type === 'mouseReleased' ? 0 : 1,
      clickCount: type === 'mouseMoved' ? 0 : 1,
    });
    await dispatch('mousePressed', point.x, point.y);
    await dispatch('mouseMoved', point.x, point.y - 5);
    await dispatch('mouseMoved', point.x + dx, point.y + dy);
    const canceled = await evaluate('window.__toastPenCanceled');
    await dispatch('mouseReleased', point.x + dx, point.y + dy);
    await evaluate('window.__toastPenAudit.abort()');
    return canceled;
  };
  for (const [dx, dy] of [[70, -10], [0, 70]]) {
    assert.deepEqual(await pen(error, dx, dy), [false, false], 'pen horizontal/opposite intent stays native');
    assert.equal(await evaluate(`Boolean(${error})`), true);
  }
  assert.deepEqual(await pen(error, 0, -70), [false, true], 'pen cancels only after dominant upward intent');
  await waitFor(`!(${error}) && ${lastDismissal}.endsWith('Manual')`);
  await click(errorTrigger);
  await waitFor(`(${error})?.hasAttribute('data-settled')`);
  assert.deepEqual(await gesture(error, -1, 'swipe'), {
    slopCanceled: false, moveCanceled: true, multiCanceled: false, offset: '-70px', exit: '-120%',
  });
  await waitFor(`!(${error}) && ${lastDismissal}.endsWith('Manual')`);

  await click(`Array.from(document.querySelectorAll('#toast-patterns button'))
    .find(button => button.textContent.trim() === 'Offline (ignore)')`);
  await waitFor(`(${offline})?.hasAttribute('data-settled')`);
  assert.deepEqual(await gesture(offline, 1, 'swipe'), {
    slopCanceled: false, moveCanceled: true, multiCanceled: false, offset: '70px', exit: '120%',
  });
  await waitFor(`!(${offline})`);

  // The same pen intent follows the bottom edge, not a fixed upward direction.
  await click(errorTrigger);
  await waitFor(`(${error})?.hasAttribute('data-settled')`);
  // Reuse the callback-bearing custom row with bottom placement for this
  // isolated adapter check; restore the showcase placement immediately after.
  await evaluate(`document.querySelector(${JSON.stringify(top)}).dataset.position = 'bottom-end'`);
  assert.deepEqual(await pen(error, 0, -70), [false, false], 'bottom pen rejects upward intent');
  assert.deepEqual(await pen(error, 0, 70), [false, true], 'bottom pen claims downward intent');
  await waitFor(`!(${error}) && ${lastDismissal}.endsWith('Manual')`);
  await evaluate(`document.querySelector(${JSON.stringify(top)}).dataset.position = 'top-end'`);
  assert.deepEqual(exceptions, []);
  console.log('useToast: shared/custom and standard layout, dismissal reasons, modal routing, and touch intent');
});
