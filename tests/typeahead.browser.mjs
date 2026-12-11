import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8272'});
  const input = "document.querySelector('#typeahead-examples input[role=combobox]')";
  const list = `document.getElementById(${input}.getAttribute('aria-controls'))`;
  const clear = `document.querySelector('#typeahead-examples button[aria-label="Clear Fruit selection"]')`;
  const requests = `document.getElementById('typeahead-clear-requests').textContent`;
  const focused = `document.activeElement === ${input}`;
  const token = `document.querySelector('#typeahead-examples button[aria-label="Fruit: Banana"]')`;
  const press = async (key, keyCode) => {
    const event = {key, code: key, windowsVirtualKeyCode: keyCode};
    await send('Input.dispatchKeyEvent', {type:'keyDown', ...event});
    await send('Input.dispatchKeyEvent', {type:'keyUp', ...event});
  };
  const selectBanana = async () => {
    await send('Input.insertText', {text:'Ban'});
    await waitFor(`${input}.getAttribute('aria-expanded') === 'true' && ${list}.querySelectorAll('[role=option]').length === 1`);
    const option = `${list}.querySelector('[role=option]')`;
    assert.equal(await evaluate(`${option}.textContent.trim()`), 'Banana');
    await evaluate(`${option}.click()`);
    await waitFor(`${input}.getAttribute('aria-expanded') === 'false' && ${input}.value === 'Banana' && ${clear} && document.activeElement === ${token}`);
    assert.equal(await evaluate(`${input}.tabIndex`), -1);
  };
  await waitFor(input);
  assert.equal(await evaluate(`${input}.labels[0].textContent.trim()`), 'Fruit');
  assert.equal(await evaluate(`document.getElementById(${input}.getAttribute('aria-describedby')).textContent`), 'Choose a fruit from the results.');
  assert.equal(await evaluate(`${input}.placeholder`), 'Search fruits...');
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  await evaluate(`${input}.focus()`);
  assert.equal(await evaluate(`${input}.getAttribute('aria-expanded')`), 'false');
  assert.equal(await evaluate(`Boolean(${clear})`), false);
  await selectBanana();

  // Activate the selected token from the keyboard, replacing its selected text.
  await press('Enter', 13);
  await waitFor(`${focused} && ${input}.selectionStart === 0 && ${input}.selectionEnd === 6`);
  await waitFor(`${input}.getAttribute('aria-expanded') === 'true'`);
  await press('Escape', 27);
  await waitFor(`${focused} && ${input}.getAttribute('aria-expanded') === 'false'`);
  await press('Escape', 27);
  await waitFor(`document.activeElement === ${token}`);
  await press('Enter', 13);
  await waitFor(`${focused} && ${input}.selectionEnd === 6`);
  // Clearing a selection also discards its in-progress search draft.
  await send('Input.insertText', {text:'Cher'});
  await waitFor(`${input}.value === 'Cher' && ${input}.getAttribute('aria-expanded') === 'true'`);
  const point = await evaluate(`(() => {
    ${clear}.scrollIntoView({block:'center'});
    const {x,y,width,height} = ${clear}.getBoundingClientRect();
    return {x:x+width/2,y:y+height/2};
  })()`);
  await send('Input.dispatchMouseEvent', {type:'mousePressed', ...point, button:'left', clickCount:1});
  assert.ok(await evaluate(focused));
  await send('Input.dispatchMouseEvent', {type:'mouseReleased', ...point, button:'left', clickCount:1});
  await waitFor(`${input}.value === '' && !${clear} && ${focused}`);
  assert.equal(await evaluate(`${input}.getAttribute('aria-expanded')`), 'false');
  assert.equal(await evaluate(requests), 'Clear requests: 1');

  // The caller can decline the same request from keyboard activation.
  await selectBanana();
  await evaluate(`document.getElementById('typeahead-keep-selection').click(); ${clear}.focus()`);
  const space = {key:' ', code:'Space', windowsVirtualKeyCode:32};
  await send('Input.dispatchKeyEvent', {type:'keyDown', ...space});
  await send('Input.dispatchKeyEvent', {type:'keyUp', ...space});
  await waitFor(`${requests} === 'Clear requests: 2' && document.activeElement === ${token}`);
  assert.ok(await evaluate(`${input}.value === 'Banana' && Boolean(${clear})`));
  const country = `document.querySelector('#typeahead-examples input[aria-label="Country"]')`;
  const menuId = field => `document.getElementById(${field}.getAttribute('aria-controls'))`;
  const rows = field => `${menuId(field)}?.querySelectorAll('[role=option]').length`;
  await evaluate(`${country}.focus()`);
  await waitFor(`${rows(country)} === 3`);
  await press('Escape', 27);
  await waitFor(`${country}.getAttribute('aria-expanded') === 'false'`);
  await evaluate(`${country}.click()`);
  await waitFor(`${rows(country)} === 3`);
  await send('Input.insertText', {text:'zzzz'});
  await waitFor(`document.querySelector('#typeahead-examples .astryx-typeahead__empty')?.textContent === 'No results found'`);
  await evaluate(`${country}.select()`);
  await press('Backspace', 8);
  await waitFor(`${rows(country)} === 3`);

  // The pinned With Validation recipe keeps caller-owned error feedback even
  // after a selection; choosing a result does not silently validate the field.
  const office = `document.querySelector('#typeahead-examples input[placeholder="Search offices..."]')`;
  const assertOfficeError = async () => {
    assert.equal(await evaluate(`${office}.labels[0].textContent.trim()`), 'Office');
    assert.equal(await evaluate(`${office}.getAttribute('aria-invalid')`), 'true');
    assert.deepEqual(await evaluate(`(() => {
      const ids = ${office}.getAttribute('aria-describedby').trim().split(/\\s+/);
      return ids.map(id => {
        const message = document.getElementById(id);
        return {text: message?.textContent.trim(), visible: Boolean(message?.getClientRects().length),
          inline: Boolean(message?.closest('.astryx-field-status'))};
      });
    })()`), [{text: 'Please select an office location', visible: true, inline: true}]);
  };
  await assertOfficeError();
  await evaluate(`${office}.focus()`);
  await send('Input.insertText', {text:'Lon'});
  await waitFor(`${rows(office)} === 1`);
  assert.equal(await evaluate(`${menuId(office)}.querySelector('[role=option]').textContent.trim()`), 'London');
  await assertOfficeError();
  await press('ArrowDown', 40);
  await press('Enter', 13);
  await waitFor(`${office}.value === 'London' && ${office}.getAttribute('aria-expanded') === 'false'`);
  await assertOfficeError();
  await evaluate(`document.querySelector('#typeahead-examples button[aria-label="Clear Office selection"]').click()`);
  await waitFor(`${office}.value === ''`);
  await assertOfficeError();

  const handoff = `document.querySelector('#typeahead-menu-example input')`;
  const launcher = `document.getElementById('typeahead-open-menu')`;
  const dialog = menuId(handoff);
  const handoffToken = `document.querySelector('#typeahead-menu-example button[aria-label="Handoff: Design"]')`;
  await evaluate(`${handoff}.focus()`);
  await waitFor(`${rows(handoff)} === 2`);
  await press('Enter', 13);
  await waitFor(`${dialog}?.getAttribute('role') === 'dialog' && document.activeElement === ${dialog}`);
  assert.equal(await evaluate(`${dialog}.getAttribute('aria-label')`), 'Handoff');
  await press('Escape', 27);
  await waitFor(`${handoff}.getAttribute('aria-expanded') === 'false' && document.activeElement === ${handoffToken}`);

  const openDialog = async () => {
    await evaluate(`${launcher}.focus(); ${launcher}.click()`);
    await waitFor(`${dialog}?.getAttribute('role') === 'dialog' && document.activeElement === ${dialog}`);
  };
  await openDialog();
  await evaluate(`${dialog}.querySelector('button').click()`);
  await waitFor(`${handoff}.getAttribute('aria-expanded') === 'false' && document.activeElement === ${launcher}`);
  await openDialog();
  const outsidePoint = await evaluate(`(() => {
    ${launcher}.scrollIntoView({block:'center'});
    const {x,y,width,height} = ${launcher}.getBoundingClientRect();
    return {x:x+width/2,y:y+height/2};
  })()`);
  // Dismiss with just the outside press so the opener's own click handler does not run.
  await send('Input.dispatchMouseEvent', {type:'mousePressed', ...outsidePoint, button:'left', clickCount:1});
  await waitFor(`${handoff}.getAttribute('aria-expanded') === 'false' && document.activeElement === ${launcher}`);
  await send('Input.dispatchMouseEvent', {type:'mouseReleased', x:0, y:0, button:'left', clickCount:1});

  assert.deepEqual(exceptions, []);
  console.log('Typeahead: selection, token editing, clearing, focus suggestions, and dialog focus return passed');
});
