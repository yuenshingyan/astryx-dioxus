import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Behavioral checks only: no claim of pinned visual or spoken-output parity.
await withTarget(async ({send, evaluate, pause, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8278'});
  await waitFor("Boolean(document.getElementById('toast-patterns'))");
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  const rows = '#toast-patterns + .astryx-toast-viewport .astryx-toast-viewport__row';
  const all = `document.querySelectorAll(${JSON.stringify(rows)})`;
  const row = text => `[...${all}].find(row => !row.hasAttribute('data-exiting') &&
    row.querySelector('.astryx-hosted-toast__body')?.textContent.trim() === ${JSON.stringify(text)})`;
  const inline = text => `[...document.querySelectorAll('#toast-patterns .astryx-toast-surface__body')]
    .find(body => body.textContent.trim() === ${JSON.stringify(text)})?.closest('.astryx-toast-surface')`;
  const button = text => `[...document.querySelectorAll('#toast-patterns button')]
    .find(button => button.textContent.trim() === ${JSON.stringify(text)})`;
  const click = target => evaluate(`(${target}).click()`);
  const id = value => `document.getElementById(${JSON.stringify(value)})`;
  const count = async () => evaluate(`${all}.length`);
  const dismiss = async text => {
    const toastId = await evaluate(`${row(text)}.dataset.toastId`);
    await click(`${row(text)}.querySelector('[aria-label=Dismiss]')`);
    await waitFor(`![...${all}].some(row => row.dataset.toastId === ${JSON.stringify(toastId)})`);
  };

  // Toast:09: both actions survive beyond the default timeout, without focus/hover holds.
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x: 0, y: 0});
  await evaluate(`${id('toast-show-next')}.focus()`);
  await pause(5300);
  for (const text of ['Item deleted', 'Your report is ready.']) {
    assert.equal(await evaluate(`Boolean(${inline(text)})`), true, text);
    assert.equal(await evaluate(`${inline(text)}.hasAttribute('data-duration')`), false);
  }
  const report = `${inline('Your report is ready.')}.querySelector('a')`;
  assert.equal(await evaluate(`${report}.textContent.trim()`), 'View report');
  await click(report);
  await waitFor("location.hash === '#toast-example-report'");
  assert.equal(await evaluate(`Boolean(${inline('Your report is ready.')})`), true);
  await click(`${inline('Item deleted')}.querySelector('button:not([aria-label=Dismiss])')`);
  await waitFor(`Boolean(${row('Undo successful')}) && !${inline('Item deleted')}`);
  await dismiss('Undo successful');

  // Toast:10: Ignore keeps one original identity; overwrite retains the DOM slot, not its ID.
  await click(button('Offline (ignore)'));
  await waitFor(`Boolean(${row('You are offline')})`);
  const offlineId = await evaluate(`${row('You are offline')}.dataset.toastId`);
  await click(button('Progress (overwrite)'));
  await waitFor(`Boolean(${row('Uploading… 17%')})`);
  await evaluate(`window.toastClosureProgress = ${row('Uploading… 17%')}`);
  let progressId = await evaluate('window.toastClosureProgress.dataset.toastId');
  for (const value of [34, 51, 68, 85, 2]) {
    await click(button('Offline (ignore)'));
    await click(button('Progress (overwrite)'));
    await waitFor(`Boolean(${row(`Uploading… ${value}%`)})`);
    assert.equal(await count(), 2);
    assert.equal(await evaluate(`${row('You are offline')}.dataset.toastId`), offlineId);
    assert.equal(await evaluate(`${row(`Uploading… ${value}%`)} === window.toastClosureProgress`), true);
    const nextId = await evaluate('window.toastClosureProgress.dataset.toastId');
    assert.notEqual(nextId, progressId);
    progressId = nextId;
  }
  await dismiss('You are offline');
  await dismiss('Uploading… 2%');
  await evaluate('delete window.toastClosureProgress');

  // Toast:11: long-lived operation, repeated cleanup, restart, and manual-then-code cleanup.
  await click(id('toast-show-upload'));
  await waitFor(`Boolean(${row('Uploading file…')})`);
  await evaluate(`${id('toast-show-upload')}.focus()`);
  await pause(5300);
  assert.equal(await evaluate(`Boolean(${row('Uploading file…')})`), true);
  assert.equal(await evaluate(`${row('Uploading file…')}.hasAttribute('data-duration')`), false);
  await click(button('Dismiss via code'));
  await waitFor(`${all}.length === 0`);
  await click(button('Dismiss via code'));
  assert.equal(await count(), 0);
  await click(id('toast-show-upload'));
  await waitFor(`Boolean(${row('Uploading file…')})`);
  await dismiss('Uploading file…');
  await click(button('Dismiss via code'));
  assert.equal(await count(), 0);
  await click(id('toast-show-upload'));
  await waitFor(`Boolean(${row('Uploading file…')})`);
  await click(button('Dismiss via code'));
  await waitFor(`${all}.length === 0`);

  // Toast:12: repeat actual mount/settle/exit/removal cycles, not just a static stack.
  await evaluate(`(() => {
    window.toastClosureExits = [];
    const viewport = document.querySelector('#toast-patterns + .astryx-toast-viewport');
    window.toastClosureObserver = new MutationObserver(records => {
      for (const record of records) {
        if (record.type === 'attributes' && record.target.hasAttribute('data-exiting')) {
          window.toastClosureExits.push(record.target.dataset.toastId);
        }
      }
    });
    window.toastClosureObserver.observe(viewport, {subtree: true, attributes: true, attributeFilter: ['data-exiting']});
  })()`);
  const messages = ['Changes saved.', 'Failed to upload file.', 'Message sent to Sarah Chen.'];
  const seen = new Set();
  for (let cycle = 0; cycle < 3; cycle++) {
    for (const message of messages) {
      await click(id('toast-show-next'));
      await waitFor(`Boolean(${row(message)}) && ${row(message)}.hasAttribute('data-settled')`);
      const toastId = await evaluate(`${row(message)}.dataset.toastId`);
      assert.equal(seen.has(toastId), false);
      seen.add(toastId);
    }
    assert.equal(await count(), 3);
    const tops = await evaluate(`[...${all}].map(row => row.getBoundingClientRect().top)`);
    assert.ok(tops[0] < tops[1] && tops[1] < tops[2]);
    assert.deepEqual(await evaluate(`[...${all}].map(row => row.querySelector('.astryx-hosted-toast__body').textContent.trim())`), messages);
    for (const message of messages) await dismiss(message);
    assert.equal(await count(), 0);
  }
  const exits = await evaluate('window.toastClosureExits');
  assert.equal(exits.length, 9);
  assert.deepEqual(new Set(exits), seen);
  await evaluate('window.toastClosureObserver.disconnect(); delete window.toastClosureObserver; delete window.toastClosureExits');
  // Toast:13: trigger the named Types previews, then observe real expiry without holds.
  for (const text of ['Changes saved successfully.', 'Failed to save changes.']) {
    assert.equal(await evaluate(`${inline(text)}.hasAttribute('data-duration')`), false);
    await click(`${inline(text)}.querySelector('button:not([aria-label=Dismiss])')`);
    await waitFor(`Boolean(${row(text)}) && ${row(text)}.hasAttribute('data-settled')`);
  }
  // Type is owned by the card; timing and queue identity are owned by its row.
  assert.equal(await evaluate(`${row('Changes saved successfully.')}.querySelector('.astryx-hosted-toast').dataset.type`), 'info');
  assert.equal(await evaluate(`${row('Changes saved successfully.')}.dataset.duration`), '5000');
  assert.equal(await evaluate(`${row('Failed to save changes.')}.querySelector('.astryx-hosted-toast').dataset.type`), 'error');
  assert.equal(await evaluate(`${row('Failed to save changes.')}.hasAttribute('data-duration')`), false);
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x: 0, y: 0});
  await evaluate(`${id('toast-settings-save')}.focus()`);
  await pause(5300);
  await waitFor(`!${row('Changes saved successfully.')}`);
  assert.equal(await evaluate(`Boolean(${row('Failed to save changes.')})`), true);
  await dismiss('Failed to save changes.');
  assert.equal(await count(), 0);

  // Toast:14: repeated unchanged Save preserves the earlier Undo target; a later
  // changed Save advances it. Success/failure overwrite the same queue slot.
  const save = id('toast-settings-save');
  const name = id('toast-settings-name');
  const fail = id('toast-settings-fail');
  const success = row('Settings saved');
  const failure = row('Could not save settings');
  const editName = async value => {
    await evaluate(`(() => {
      const input = ${name};
      input.value = ${JSON.stringify(value)};
      input.dispatchEvent(new Event('input', {bubbles: true}));
    })()`);
    await waitFor(`${name}.value === ${JSON.stringify(value)}`);
  };
  const replaceSave = async text => {
    const previousId = await evaluate(`${all}[0]?.dataset.toastId ?? null`);
    await click(save);
    await waitFor(`Boolean(${row(text)}) && ${row(text)}.dataset.toastId !== ${JSON.stringify(previousId)}`);
    assert.equal(await count(), 1);
  };
  const undoSettings = async expected => {
    await click(`${success}.querySelector('button:not([aria-label=Dismiss])')`);
    await waitFor(`${name}.value === ${JSON.stringify(expected)} && ${all}.length === 0`);
  };
  await editName('Grace Hopper');
  await replaceSave('Settings saved');
  await evaluate(`window.toastClosureSettings = ${success}`);
  for (let repeat = 0; repeat < 3; repeat++) {
    await replaceSave('Settings saved');
    assert.equal(await evaluate(`${success} === window.toastClosureSettings`), true);
  }
  await evaluate(`${save}.focus()`);
  await pause(5300);
  assert.equal(await evaluate(`Boolean(${success}) && !${success}.hasAttribute('data-duration')`), true);
  await undoSettings('Ada Lovelace');
  await editName('Grace Hopper');
  await replaceSave('Settings saved');
  await editName('Katherine Johnson');
  await replaceSave('Settings saved');
  await undoSettings('Grace Hopper');
  await editName('Unsaved name');
  await replaceSave('Settings saved');
  await evaluate(`window.toastClosureSettings = ${success}`);
  await click(fail);
  await waitFor(`${fail}.checked`);
  await editName('Rejected name');
  await replaceSave('Could not save settings');
  assert.equal(await evaluate(`${failure} === window.toastClosureSettings`), true);
  assert.equal(await evaluate(`${failure}.querySelector('.astryx-hosted-toast').dataset.type`), 'error');
  assert.equal(await evaluate(`${failure}.hasAttribute('data-duration')`), false);
  assert.equal(await evaluate(`Boolean(${success})`), false);
  assert.equal(await evaluate(`${failure}.textContent.includes('Undo')`), false);
  await replaceSave('Could not save settings');
  await evaluate(`${save}.focus()`);
  await pause(5300);
  assert.equal(await evaluate(`Boolean(${failure})`), true);
  await click(fail);
  await waitFor(`!${fail}.checked`);
  await editName('Final name');
  await replaceSave('Settings saved');
  // A failed save must not advance the saved name used by the next Undo.
  await undoSettings('Unsaved name');
  await evaluate('delete window.toastClosureSettings');
  assert.deepEqual(exceptions, []);
  console.log('Toast closure: actions, deduplication, cleanup, stack cycles, timed Types, and Settings Saved/Undo/failure passed');
});
