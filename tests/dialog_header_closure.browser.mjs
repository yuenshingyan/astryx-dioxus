import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Behavioral recipe coverage only; not a pinned raster/appearance comparison.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8180'});
  await waitFor(`!!document.getElementById('dialog-header-inline-slots')`);
  await send('Page.bringToFront');

  // These are structure/behavior checks, not evidence of pinned appearance.
  for (const [name, title, subtitle, hasCard] of [
    ['basic', 'Invite teammates', 'Send invitations to join your workspace', false],
    ['showcase', 'Edit Profile', 'Update your personal information', true],
  ]) {
    const selector = '#dialog-header-template-' + name;
    assert.deepEqual(await evaluate(`(() => {
      const root = document.querySelector(${JSON.stringify(selector)});
      const dialog = root.querySelector('.astryx-dialog');
      const layout = dialog.querySelector('.astryx-layout');
      const header = layout.querySelector('.astryx-layout-header__inner');
      const title = header.querySelector('h2');
      const content = layout.querySelector('.astryx-layout__content-slot');
      const text = content.querySelector('.astryx-text');
      const card = content.querySelector('.astryx-card');
      const close = header.querySelector('button');
      return [dialog.tagName, dialog.hidden, title.textContent,
        header.querySelector('.astryx-dialog-header-title-block').textContent,
        title.tabIndex, title === document.activeElement, title.hasAttribute('data-autofocus'),
        close.getAttribute('aria-label'), close.type, text.textContent, text.dataset.color,
        card?.dataset.variant ?? null, !!(header.compareDocumentPosition(content) & Node.DOCUMENT_POSITION_FOLLOWING)];
    })()`), ['DIV', false, title, title + subtitle, -1, false, false,
      'Close', 'button', 'Dialog body content goes here.', 'secondary', hasCard ? 'muted' : null, true]);
    // The pinned templates deliberately supply no-op close callbacks.
    await evaluate(`document.querySelector(${JSON.stringify(selector + ' button')}).click()`);
    assert.equal(await evaluate(`document.querySelector(${JSON.stringify(selector + ' .astryx-dialog')}).hidden`), false);
  }

  assert.deepEqual(await evaluate(`['basic', 'close', 'link', 'slots'].map(name => {
    const root = document.getElementById('dialog-header-inline-' + name);
    const title = root.querySelector('h2');
    return [title.textContent, title.tabIndex, title.hasAttribute('data-autofocus'),
      title === document.activeElement, root.querySelectorAll('button').length];
  })`), [
    ['Delete file?', -1, false, false, 0],
    ['Settings', -1, false, false, 1],
    ['Share conversation', -1, false, false, 0],
    ['Notifications', -1, false, false, 0],
  ]);
  assert.equal(await evaluate(`document.querySelector('#dialog-header-inline-basic .astryx-dialog-header-title-block').textContent`),
    'Delete file?This action cannot be undone.');
  assert.deepEqual(await evaluate(`(() => {
    const block = document.querySelector('#dialog-header-inline-link .astryx-dialog-header-title-block');
    const link = block.querySelector('a');
    return [block.textContent, link.textContent, link.getAttribute('href')];
  })()`), ['Share conversationAnyone with the link can view it. Review the sharing policy first.',
    'sharing policy', '#sharing-policy']);
  assert.deepEqual(await evaluate(`(() => {
    const header = document.querySelector('#dialog-header-inline-slots .astryx-dialog-header');
    const icon = header.firstElementChild.querySelector('.astryx-icon');
    return [Array.from(header.children, node => node.className), icon.dataset.size,
      icon.getAttribute('aria-hidden'), icon.querySelector('svg path').getAttribute('d'),
      header.lastElementChild.querySelector('.astryx-badge').textContent,
      header.lastElementChild.hasAttribute('data-compensation')];
  })()`), [['astryx-dialog-header-start-content', 'astryx-dialog-header-title-block',
    'astryx-dialog-header-end-content'], 'sm', 'true', 'M15 6l-6 6 6 6', '3', false]);

  const button = '#dialog-header-inline-close button[aria-label="Close"]';
  assert.equal(await evaluate(`document.querySelector(${JSON.stringify(button)}).type`), 'button');
  assert.equal(await evaluate(`document.getElementById('dialog-header-close-result').dataset.count`), '0');
  // Real pointer activation, then native Enter and Space activation. Each must
  // deliver exactly one false request while leaving visibility caller-owned.
  const point = await evaluate(`(() => {
    const button = document.querySelector(${JSON.stringify(button)});
    button.scrollIntoView({block: 'center'});
    const rect = button.getBoundingClientRect();
    return {x: rect.x + rect.width / 2, y: rect.y + rect.height / 2};
  })()`);
  await send('Input.dispatchMouseEvent', {type: 'mousePressed', ...point, button: 'left', clickCount: 1});
  await send('Input.dispatchMouseEvent', {type: 'mouseReleased', ...point, button: 'left', clickCount: 1});
  await waitFor(`document.getElementById('dialog-header-close-result').dataset.count === '1'`);
  assert.equal(await evaluate(`document.getElementById('dialog-header-close-result').dataset.requestedOpen`), 'false');
  // CDP needs character text on keyDown for native activation, not just a
  // key name/virtual code. In particular Enter must include a carriage return.
  for (const [key, code, keyCode, text, count] of [['Enter', 'Enter', 13, '\r', 2], [' ', 'Space', 32, ' ', 3]]) {
    await evaluate(`document.querySelector(${JSON.stringify(button)}).focus()`);
    assert.equal(await evaluate(`document.activeElement === document.querySelector(${JSON.stringify(button)})`), true);
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key, code, windowsVirtualKeyCode: keyCode, text});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key, code, windowsVirtualKeyCode: keyCode});
    await waitFor(`document.getElementById('dialog-header-close-result').dataset.count === '${count}'`);
    assert.equal(await evaluate(`document.getElementById('dialog-header-close-result').dataset.requestedOpen`), 'false');
    assert.equal(await evaluate(`!!document.querySelector(${JSON.stringify(button)})`), true);
  }
  await evaluate(`document.querySelector('#dialog-header-inline-link a').focus()`);
  assert.equal(await evaluate(`document.activeElement === document.querySelector('#dialog-header-inline-link a')`), true);
  await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13, text: '\r'});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13});
  await waitFor(`location.hash === '#sharing-policy'`);
  assert.deepEqual(exceptions, []);
  console.log('DialogHeader inline recipes: content, slots, false close requests, and policy-link activation passed');
});
