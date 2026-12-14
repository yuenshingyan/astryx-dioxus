import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Functional assertions only: this suite does not establish pinned paint parity.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8241'});
  const section = `document.getElementById('imperative-dialog-examples')`;
  const surface = `${section}.querySelector('dialog')`;
  const modal = `${section}.querySelector('dialog:modal')`;
  const button = id => `document.getElementById('imperative-dialog-${id}')`;
  const click = id => evaluate(`${button(id)}.click()`);
  const escape = async () => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27});
    }
  };
  const backdrop = async () => {
    const [x, y] = await evaluate(`(() => {
      const r = ${modal}.getBoundingClientRect();
      const x = r.left > 2 ? 1 : r.right + 1;
      const y = r.top > 2 ? 1 : r.bottom + 1;
      if (x >= innerWidth || y >= innerHeight) throw new Error('No exposed backdrop in fixture');
      return [x, y];
    })()`);
    for (const type of ['mousePressed', 'mouseReleased']) {
      await send('Input.dispatchMouseEvent', {type, x, y, button: 'left', clickCount: 1});
    }
  };
  const open = async id => {
    await click(id);
    await waitFor(modal);
    await waitFor(`${modal}.getAnimations().every(a => a.playState !== 'running')`);
    assert.equal(await evaluate(`${section}.dataset.open`), 'true');
  };
  const closed = async () => {
    await waitFor(`!${modal} && ${section}.dataset.open === 'false'`);
    assert.equal(await evaluate(`${surface}.dataset.open`), 'false');
  };
  const staysOpen = async reason => {
    // A frame boundary lets native close requests and Dioxus updates settle.
    await evaluate(`new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))`);
    assert.equal(await evaluate(`!!${modal} && ${section}.dataset.open === 'true'`), true, reason);
  };

  await waitFor(section);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  assert.equal(await evaluate(`${section}.dataset.open`), 'false', 'hook starts closed');
  assert.equal(await evaluate(modal), null);
  assert.deepEqual(await evaluate(`[${surface}.dataset.variant, ${surface}.dataset.purpose]`), ['standard', 'info']);

  await open('info');
  assert.ok(await evaluate(`${modal}.querySelector('p').textContent === 'Arbitrary caller content'`));
  await escape();
  await closed();
  await open('info');
  await backdrop();
  await closed();

  await open('form');
  assert.equal(await evaluate(`${modal}.dataset.purpose`), 'form');
  await backdrop();
  await staysOpen('pinned Form also protects before editing');
  await evaluate(`${button('input')}.focus()`);
  await send('Input.insertText', {text: 'edited'});
  assert.equal(await evaluate(`${button('input')}.value`), 'edited');
  await backdrop();
  await staysOpen('Form backdrop does not discard interacted content');
  await escape();
  await closed();

  await open('required');
  assert.equal(await evaluate(`${modal}.getAttribute('role')`), 'alertdialog');
  await escape();
  await backdrop();
  await staysOpen('Required blocks both Escape and backdrop');
  await click('replace');
  await waitFor(`${modal}?.querySelector('strong')?.textContent === 'Replacement content'`);
  assert.equal(await evaluate(`${modal}.querySelector('p')`), null, 'show replaces rather than appends content');
  assert.equal(await evaluate(`${modal}.dataset.purpose`), 'required', 'omitted show options retain purpose');
  await click('hide');
  await closed();
  await open('reopen');
  assert.equal(await evaluate(`${modal}.dataset.purpose`), 'required', 'hide retains stored options');
  assert.equal(await evaluate(`${modal}.querySelector('em').textContent`), 'Reopened content');
  await escape();
  await staysOpen('reopened Required still blocks Escape');
  await click('hide');
  await closed();

  await open('fullscreen');
  assert.equal(await evaluate(`${modal}.dataset.variant`), 'fullscreen');
  assert.ok(await evaluate(`(() => {
    const r = ${modal}.getBoundingClientRect();
    return Math.abs(r.x) < 1 && Math.abs(r.y) < 1 &&
      Math.abs(r.width - innerWidth) < 1 && Math.abs(r.height - innerHeight) < 1;
  })()`), 'fullscreen occupies viewport (not a paint comparison)');
  await escape();
  await closed();
  await open('reopen');
  assert.equal(await evaluate(`${modal}.dataset.variant`), 'fullscreen', 'fullscreen option persists through hide/reopen');
  await click('hide');
  await closed();
  assert.deepEqual(exceptions, []);
  console.log('useImperativeDialog closure: lifecycle, content replacement, stored options, variants, purpose dismissal');
});
