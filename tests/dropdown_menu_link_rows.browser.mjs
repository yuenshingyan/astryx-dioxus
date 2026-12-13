import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8287'});
  const region = "document.getElementById('dropdown-menu-link-rows')";
  const trigger = `${region}?.querySelector('button')`;
  const menu = `${region}.querySelector('[data-menu-list]')`;
  const rows = `${menu}.querySelectorAll('[role=menuitem]')`;
  const isOpen = `${menu}.matches(':popover-open')`;
  const link = `${rows}[0]`;
  const disabled = `${rows}[1]`;
  const output = "document.querySelector('#dropdown-menu-examples output')";
  await waitFor(trigger);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  const open = async () => {
    await evaluate(`${trigger}.scrollIntoView({block: 'center'}); ${trigger}.focus(); ${trigger}.click()`);
    await waitFor(`${isOpen} && document.activeElement === ${link}`);
  };
  await open();
  await waitFor(`${link}.dataset.mounted === 'true'`);
  assert.deepEqual(await evaluate(`Array.from(${rows}, row => [row.tagName, row.tabIndex,
    row.getAttribute('href'), row.getAttribute('aria-disabled'), row.getAttribute('target'), row.dataset.linkAdapter ?? null])`), [
    ['A', -1, '#calendar-examples', null, '_self', 'example'],
    ['A', -1, null, 'true', null, null],
    ['A', -1, null, 'true', null, null],
    ['A', -1, '#carousel-examples', null, '_blank', 'example'],
  ]);
  assert.deepEqual(await evaluate(`[${link}.id, ${link}.classList.contains('calendar-destination'),
    ${link}.style.fontWeight, ${link}.dataset.rowPurpose, ${link}.getAttribute('aria-current'),
    ${link}.querySelector('.astryx-item__end').textContent]`),
  ['dropdown-menu-calendar-link', true, '600', 'examples', 'false', 'On this page']);
  assert.ok(await evaluate(`!${link}.querySelector('button,a,input,[tabindex],[contenteditable]')`));
  assert.deepEqual(await evaluate(`[...${rows}[3].relList]`), ['external', 'noopener', 'noreferrer']);

  const key = async (key, windowsVirtualKeyCode) => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key, code: key, windowsVirtualKeyCode});
    }
  };
  await key('ArrowDown', 40);
  await waitFor(`document.activeElement === ${disabled}`);
  await key('Enter', 13);
  await key(' ', 32);
  assert.equal(await evaluate(`${disabled}.dispatchEvent(new MouseEvent('click', {
    button: 0, bubbles: true, cancelable: true,
  }))`), false, 'disabled row must cancel a primary click');
  assert.equal(await evaluate(`${disabled}.dispatchEvent(new PointerEvent('auxclick', {
    button: 1, bubbles: true, cancelable: true,
  }))`), false, 'disabled row must cancel an auxiliary click');
  assert.ok(await evaluate(`${isOpen} && !location.hash && ${output}.textContent === 'No action selected'`));

  // Platform-appropriate modified and middle clicks should open browser tabs,
  // not just dispatch events with defaultPrevented=false.
  const click = async (button, modifiers) => {
    const point = await evaluate(`(() => {
      const {left, top, width, height} = ${link}.getBoundingClientRect();
      return {x: left + width / 2, y: top + height / 2};
    })()`);
    for (const type of ['mousePressed', 'mouseReleased']) {
      await send('Input.dispatchMouseEvent', {type, ...point, button, clickCount: 1, modifiers});
    }
  };
  await key('Escape', 27);
  await waitFor(`!${isOpen}`);
  const modifier = await evaluate(`navigator.platform.startsWith('Mac') ? 4 : 2`);
  for (const [button, modifiers] of [['left', modifier], ['middle', 0]]) {
    await send('Page.bringToFront');
    await open();
    const destination = await evaluate(`${link}.href`);
    const {targetInfos} = await send('Target.getTargets');
    const seen = new Set(targetInfos.map(info => info.targetId));
    let popup;
    try {
      await click(button, modifiers);
      for (let i = 0; i < 100 && !popup; i++) {
        const {targetInfos: targets} = await send('Target.getTargets');
        popup = targets.find(info => !seen.has(info.targetId) && info.url === destination);
        if (!popup) await new Promise(resolve => setTimeout(resolve, 50));
      }
      assert.ok(popup, `${button} click should open the destination in another tab`);
      await waitFor(`!${isOpen} && !location.hash && ${output}.textContent === 'No action selected'`);
    } finally {
      if (popup) await send('Target.closeTarget', {targetId: popup.targetId});
    }
  }
  await send('Page.bringToFront');
  await open();
  await key('Enter', 13);
  await waitFor(`!${isOpen} && location.hash === '#calendar-examples' &&
    ${output}.textContent === 'Opened calendar' && ${output}.dataset.selectionBeforeNavigation === 'true'`);
  assert.deepEqual(exceptions, []);
  console.log('DropdownMenuItem links: provider root, mount and host props, disabled activation, native new tabs, and callback-before-navigation');
});
