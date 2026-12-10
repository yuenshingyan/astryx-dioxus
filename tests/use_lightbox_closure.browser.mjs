import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// One returned element is mounted alongside both default and indexed triggers.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8254'});
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  const single = "document.querySelector('#use-lightbox-default-trigger img')";
  const indexed = "document.querySelector('#lightbox-hook-grid img[alt=Headphones]')";
  const panel = "document.querySelector('#lightbox-examples dialog:modal')";
  const counter = `${panel}?.querySelector('.astryx-lightbox__navigation > [role="status"]')`;
  const press = async (key, code, windowsVirtualKeyCode) => {
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key, code, windowsVirtualKeyCode});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key, code, windowsVirtualKeyCode});
  };
  const select = async (alt, position) => {
    await waitFor(`${panel}?.querySelector('img')?.alt === ${JSON.stringify(alt)} &&
      ${counter}?.textContent === ${JSON.stringify(position)}`);
    assert.equal(await evaluate("document.querySelectorAll('#lightbox-examples dialog:modal').length"), 1,
      'one prewired viewer opens, not a viewer per thumbnail');
    assert.equal(await evaluate(`${panel}.querySelectorAll('img').length`), 1);
  };
  await waitFor(single);
  for (const trigger of [indexed, single]) {
    assert.deepEqual(await evaluate(`[${trigger}.getAttribute('role'), ${trigger}.tabIndex,
      ${trigger}.getAttribute('aria-haspopup')]`), ['button', 0, 'dialog']);
    for (const activation of ['click', 'Enter', ' ']) {
      await evaluate(`${trigger}.scrollIntoView({block:'center'}); ${trigger}.focus()`);
      if (activation === 'click') {
        const point = await evaluate(`(() => { const r = ${trigger}.getBoundingClientRect();
          return {x:r.x+r.width/2, y:r.y+r.height/2}; })()`);
        await send('Input.dispatchMouseEvent', {type:'mousePressed', ...point, button:'left', buttons:1, clickCount:1});
        await send('Input.dispatchMouseEvent', {type:'mouseReleased', ...point, button:'left', buttons:0, clickCount:1});
      } else {
        await press(activation, activation === ' ' ? 'Space' : 'Enter', activation === ' ' ? 32 : 13);
      }
      await select(trigger === single ? 'Backpack' : 'Headphones', trigger === single ? '1 / 6' : '3 / 6');
      await waitFor(`document.activeElement === ${panel}?.querySelector('button')`);
      await evaluate(`${panel}.querySelector('.astryx-lightbox__navigation button:last-child').click()`);
      await select(trigger === single ? 'Blanket' : 'Tumbler', trigger === single ? '2 / 6' : '4 / 6');
      assert.equal(await evaluate(`document.querySelector('#lightbox-hook-grid img[alt="${trigger === single ? 'Blanket' : 'Tumbler'}"]').getAttribute('aria-expanded')`), 'true',
        'viewer next writes back to hook index');
      await evaluate(`${panel}.querySelector('.astryx-lightbox__navigation button:first-child').click()`);
      await select(trigger === single ? 'Backpack' : 'Headphones', trigger === single ? '1 / 6' : '3 / 6');
      if (activation === 'Enter') {
        await evaluate(`${panel}.querySelector('button').click()`);
      } else {
        await press('Escape', 'Escape', 27);
      }
      await waitFor(`!${panel} && document.activeElement === ${trigger}`);
      assert.equal(await evaluate(`${trigger}.getAttribute('aria-expanded')`), 'false',
        'viewer dismissal writes back to hook visibility and restores the originating trigger');
    }
  }
  assert.deepEqual(exceptions, []);
});
console.log('useLightbox default/indexed triggers, activation, navigation, dismissal and focus passed');
