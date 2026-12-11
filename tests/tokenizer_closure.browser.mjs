import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Behavior/layout checks, not a pinned-upstream screenshot comparison.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8317'});
  await send('Page.bringToFront');
  await waitFor('document.hasFocus() && document.getElementById("tokenizer-controlled")');
  const input = 'document.getElementById("tokenizer-controlled")';
  const form = 'document.getElementById("tokenizer-controlled-form")';
  const values = `new FormData(${form}).getAll('chosen')`;
  const text = id => `document.getElementById(${JSON.stringify(id)}).textContent`;
  const press = async (key, code, modifiers = 0) => {
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key, windowsVirtualKeyCode: code, modifiers});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key, windowsVirtualKeyCode: code, modifiers});
  };
  const pick = async query => {
    await evaluate(`${input}.focus()`);
    await send('Input.insertText', {text: query});
    await waitFor(`${input}.getAttribute('aria-expanded') === 'true' && document.getElementById(${input}.getAttribute('aria-controls'))?.querySelector('[role=option]')`);
    await press('ArrowDown', 40);
    await press('Enter', 13);
  };
  const expectChange = async (count, metadata, proposed, selected) => {
    await waitFor(`${text('tokenizer-calls')} === '${count}'`);
    assert.equal(await evaluate(text('tokenizer-edit')), metadata);
    assert.equal(await evaluate(text('tokenizer-proposed')), proposed);
    assert.deepEqual(await evaluate(values), selected);
    assert.equal(await evaluate(`${form}.querySelectorAll('input[type=hidden]').length`), selected.length);
  };

  assert.deepEqual(await evaluate(values), ['1', '2']);
  await pick('Gamma');
  await expectChange(1, 'add|3|Gamma', '1,2,3', ['1', '2']);
  // Rejecting the proposal must leave both selected tokens and submitted values caller-owned.
  assert.deepEqual(await evaluate(`[...${form}.querySelectorAll('.astryx-tokenizer__token')].map(node => node.textContent.trim())`), ['Alpha', 'Beta']);
  await evaluate('document.getElementById("tokenizer-accept").click()');
  await waitFor(`${text('tokenizer-accept')} === 'Accepting edits'`);
  await pick('Gamma');
  await expectChange(2, 'add|3|Gamma', '1,2,3', ['1', '2', '3']);
  await pick('Delta');
  await expectChange(3, 'create|Delta|Delta', '1,2,3,Delta', ['1', '2', '3', 'Delta']);
  await evaluate(`${form}.querySelector('[aria-label="Remove Delta"]').click()`);
  await expectChange(4, 'remove|Delta|Delta', '1,2,3', ['1', '2', '3']);
  await evaluate(`${form}.querySelector('[aria-label="Remove Gamma"]').focus()`);
  await press('ArrowLeft', 37, 1); // CDP Alt modifier.
  await expectChange(5, 'reorder|3|Gamma', '1,3,2', ['1', '3', '2']);

  for (const variant of ['attached', 'detached']) {
    assert.equal(await evaluate(`document.querySelector('#tokenizer-status-${variant} .astryx-field-status').dataset.variant`), variant);
  }
  const tip = `document.querySelector('#tokenizer-status-tooltip button.astryx-info-tip')`;
  assert.equal(await evaluate(`${tip}.getAttribute('aria-label')`), 'Validation message');
  await evaluate(`${tip}.focus()`);
  await waitFor(`(() => { const node = document.getElementById(${tip}.getAttribute('aria-describedby')); return node && node.getBoundingClientRect().height > 0 && getComputedStyle(node).visibility === 'visible' && getComputedStyle(node).display !== 'none'; })()`);
  assert.equal(await evaluate(`document.getElementById(${tip}.getAttribute('aria-describedby')).textContent`), 'Review these tokens');

  for (const mode of ['none', 'inline', 'layer']) {
    const scope = `document.getElementById('tokenizer-layout-${mode}')`;
    const entry = `${scope}.querySelector('.astryx-tokenizer__entry')`;
    const marker = `${scope}.querySelector('[data-layout-marker]')`;
    const indicator = `${scope}.querySelector('.astryx-tokenizer__overflow')`;
    const markerY = `${marker}.getBoundingClientRect().top + scrollY`;
    await evaluate(`${marker}.focus()`);
    if (mode !== 'none') {
      await waitFor(`${indicator} && !${indicator}.hidden && /^\\+ [1-5] more$/.test(${indicator}.textContent)`);
      await waitFor(`${scope}.querySelector('[data-overflow-hidden]') && getComputedStyle(${scope}.querySelector('[data-overflow-hidden]')).display === 'none'`);
    }
    const rest = await evaluate(`({height: ${entry}.getBoundingClientRect().height, y: ${markerY}})`);
    await evaluate(`${scope}.querySelector('[role=combobox]').focus()`);
    if (mode === 'none') {
      assert.equal(await evaluate(`${indicator}`), null);
      assert.equal(await evaluate(`getComputedStyle(${scope}.querySelector('.astryx-tokenizer__values')).flexWrap`), 'wrap');
      assert.equal(await evaluate(`[...${scope}.querySelectorAll('.astryx-tokenizer__token')].filter(node => getComputedStyle(node).display !== 'none').length`), 5);
      assert.equal(await evaluate(`${entry}.getBoundingClientRect().height`), rest.height);
    } else {
      await waitFor(`${entry}.getBoundingClientRect().height > ${rest.height} + 10`);
      assert.equal(await evaluate(`getComputedStyle(${indicator}).display`), 'none');
      assert.equal(await evaluate(`[...${scope}.querySelectorAll('.astryx-tokenizer__token')].filter(node => getComputedStyle(node).display !== 'none').length`), 5);
      if (mode === 'inline') {
        assert.ok(await evaluate(`${markerY} > ${rest.y} + 10`), 'inline focus expansion moves the following control');
      } else {
        assert.equal(await evaluate(`getComputedStyle(${entry}).position`), 'absolute');
        assert.ok(Math.abs(await evaluate(markerY) - rest.y) < 1, 'layer focus expansion preserves the following control position');
      }
    }
    await evaluate(`${marker}.focus()`);
    await waitFor(`Math.abs(${entry}.getBoundingClientRect().height - ${rest.height}) < 1`);
    assert.ok(Math.abs(await evaluate(markerY) - rest.y) < 1, 'blur restores the original layout');
  }

  // Adaptive policy requires BOTH a compact viewport and a coarse primary pointer.
  const adaptive = 'document.getElementById("tokenizer-tags")';
  await send('Emulation.setTouchEmulationEnabled', {enabled: false});
  await send('Emulation.setDeviceMetricsOverride', {width: 390, height: 844, deviceScaleFactor: 1, mobile: false});
  await waitFor(`${adaptive}.tagName === 'INPUT'`);
  await send('Emulation.setTouchEmulationEnabled', {enabled: true});
  await waitFor(`${adaptive}.tagName === 'BUTTON'`);
  assert.equal(await evaluate(`${input}.tagName`), 'INPUT', 'fixed popover ignores compact touch');
  await send('Emulation.setDeviceMetricsOverride', {width: 1280, height: 900, deviceScaleFactor: 1, mobile: false});
  await waitFor(`${adaptive}.tagName === 'INPUT'`);
  assert.equal(await evaluate('document.getElementById("tokenizer-clear-sheet").tagName'), 'BUTTON', 'fixed sheet ignores wide viewport');
  await send('Emulation.setTouchEmulationEnabled', {enabled: false});
  await send('Emulation.clearDeviceMetricsOverride');
  assert.deepEqual(exceptions, []);
  console.log('Tokenizer closure: controlled metadata, hidden IDs, status info-tip, overflow geometry, and presentation policy passed');
});
