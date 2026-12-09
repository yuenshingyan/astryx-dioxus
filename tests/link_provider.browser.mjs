import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  const link = `document.querySelector('#link-provider-examples > a')`;
  const result = `document.getElementById('link-provider-result')`;
  const openExample = async () => {
    const previousPage = await evaluate('performance.timeOrigin');
    await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8212'});
    await waitFor(`performance.timeOrigin !== ${previousPage} && ${link}?.getAttribute('href') === '/dashboard'`);
    return await evaluate('location.href');
  };
  const initialUrl = await openExample();
  const keyboardTimeOrigin = await evaluate('performance.timeOrigin');
  assert.equal(await evaluate(`document.querySelector('#link-provider-examples > h3').textContent`),
    'Link Provider — Custom Link Component');

  // Keep the test in one tab while observing whether the router canceled a
  // modified click. The window listener runs after the app's delegated handler.
  assert.deepEqual(await evaluate(`(() => {
    const anchor = ${link};
    return ['ctrlKey', 'metaKey'].map(modifier => {
      let wasCanceled;
      window.addEventListener('click', event => {
        wasCanceled = event.defaultPrevented;
        event.preventDefault();
      }, {once: true});
      anchor.dispatchEvent(new MouseEvent('click', {
        button: 0, bubbles: true, cancelable: true, [modifier]: true,
      }));
      return wasCanceled;
    });
  })()`), [false, false]);
  assert.equal(await evaluate(`${result}.textContent.trim()`), '');
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'link' && node.name?.value === 'Go to dashboard'));
  await evaluate(`${link}.focus()`);
  await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13, text: '\r'});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13});
  await waitFor(`${result}.textContent.includes('/dashboard')`);
  assert.equal(await evaluate('location.href'), initialUrl);
  assert.equal(await evaluate('performance.timeOrigin'), keyboardTimeOrigin,
    'Enter must not reload the document, even at the same URL');
  assert.ok(await evaluate(`document.activeElement === ${link}`));

  const pointerUrl = await openExample();
  const pointerTimeOrigin = await evaluate('performance.timeOrigin');
  const point = await evaluate(`(() => {
    const anchor = ${link};
    anchor.scrollIntoView({block: 'center', behavior: 'instant'});
    const rect = anchor.getBoundingClientRect();
    return {x: rect.x + rect.width / 2, y: rect.y + rect.height / 2};
  })()`);
  await send('Input.dispatchMouseEvent', {type: 'mousePressed', ...point, button: 'left', clickCount: 1});
  await send('Input.dispatchMouseEvent', {type: 'mouseReleased', ...point, button: 'left', clickCount: 1});
  await waitFor(`${result}.textContent.includes('/dashboard')`);
  assert.equal(await evaluate('location.href'), pointerUrl);
  assert.equal(await evaluate('performance.timeOrigin'), pointerTimeOrigin,
    'primary click must not reload the document, even at the same URL');
  assert.deepEqual(exceptions, []);
  console.log('LinkProvider: primary and Enter interception, modified click defaults, link semantics, and retained focus passed');
});
