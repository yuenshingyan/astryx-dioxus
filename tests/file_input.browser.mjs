import assert from 'node:assert/strict';
import {fileURLToPath} from 'node:url';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8324'});
  const selector = '#file-input-examples input[name=attachment]';
  const input = `document.querySelector('${selector}')`;
  await waitFor(input);
  assert.equal(await evaluate(`${input}.labels[0].textContent.trim()`), 'Upload file ∙ Required');
  assert.ok(await evaluate(`${input}.validity.valueMissing && ${input}.accept === '.txt'`));
  const descriptions = field => `${field}.getAttribute('aria-describedby').split(' ').map(id => document.getElementById(id).textContent.trim())`;
  assert.deepEqual(await evaluate(descriptions(input)), ['Choose a local file. This demo does not upload it.', 'Required']);
  const {root} = await send('DOM.getDocument');
  const {nodeId} = await send('DOM.querySelector', {nodeId: root.nodeId, selector});
  await send('DOM.setFileInputFiles', {nodeId, files: [fileURLToPath(new URL('./fixtures/file-input/sample.txt', import.meta.url))]});
  const count = "document.getElementById('file-input-count').textContent";
  await waitFor(`${count} === '1 selected'`);
  assert.ok(await evaluate(`${input}.validity.valid && new FormData(${input}.form).get('attachment').name === 'sample.txt'`));
  assert.ok(await evaluate(`${input}.form.elements.attachments.multiple && !new FormData(${input}.form).has('unavailable')`));
  const attachments = `${input}.form.elements.attachments`;
  assert.ok(await evaluate(`${attachments}.validity.valid && ${attachments}.getAttribute('aria-invalid') === 'true'`));
  assert.deepEqual(await evaluate(descriptions(attachments)), ['Use the project’s current documents.', 'The previous attachments are out of date.']);
  assert.equal(await evaluate(`document.getElementById('attachment-status').dataset.variant`), 'detached');
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.name?.value === 'Attachments' && node.description?.value.includes('The previous attachments are out of date.')));
  const toggle = "document.getElementById('file-input-toggle-loading')";
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  await evaluate(`${input}.focus(); ${toggle}.click()`);
  await waitFor(`${input}.getAttribute('aria-busy') === 'true'`);
  assert.ok(await evaluate(`${input}.parentElement.querySelector('.astryx-spinner[aria-hidden=true]') && document.activeElement === ${input}`));
  assert.deepEqual(await evaluate(`[new MouseEvent('click', {bubbles:true,cancelable:true}), new DragEvent('drop', {bubbles:true,cancelable:true,dataTransfer:new DataTransfer()})].map(event => ${input}.dispatchEvent(event))`), [false, false]);
  const keydownResults = `['Enter', ' ', 'Tab'].map(key => ${input}.dispatchEvent(new KeyboardEvent('keydown', {key, bubbles:true, cancelable:true})))`;
  assert.deepEqual(await evaluate(keydownResults), [false, false, true]);
  assert.ok(await evaluate(`${input}.validity.valid && new FormData(${input}.form).get('attachment').name === 'sample.txt'`));
  await evaluate(`${toggle}.click()`);
  await waitFor(`!${input}.hasAttribute('aria-busy') && !${input}.parentElement.querySelector('.astryx-spinner')`);
  assert.deepEqual(await evaluate(keydownResults), [true, true, true]);
  await evaluate(`${input}.form.reset()`);
  assert.ok(await evaluate(`${input}.files.length === 0 && ${input}.validity.valueMissing`));

  const unavailable = "document.querySelector('#file-input-examples input[name=unavailable]')";
  // Exercise hover separately from focus: :focus-within must not mask a broken hover rule.
  await evaluate(`document.activeElement.blur(); ${unavailable}.scrollIntoView({block:'center'})`);
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x: 0, y: 0});
  const reason = `${unavailable}.parentElement.querySelector('[role=tooltip]')`;
  await waitFor(`getComputedStyle(${reason}).visibility === 'hidden'`);
  const hoverPoint = await evaluate(`(() => {
    const rect = ${unavailable}.parentElement.getBoundingClientRect();
    return {x: rect.x + rect.width / 2, y: rect.y + rect.height / 2};
  })()`);
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...hoverPoint});
  await waitFor(`getComputedStyle(${reason}).visibility === 'visible'`);
  assert.notEqual(await evaluate('document.activeElement === ' + unavailable), true);
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x: 0, y: 0});
  await waitFor(`getComputedStyle(${reason}).visibility === 'hidden'`);
  await evaluate(`${unavailable}.focus()`);
  assert.ok(await evaluate(`document.activeElement === ${unavailable} && !${unavailable}.disabled && !${unavailable}.form`));
  assert.equal(await evaluate(`${unavailable}.getAttribute('aria-disabled')`), 'true');
  assert.deepEqual(await evaluate(descriptions(unavailable)), ['Uploads are unavailable in this example.']);
  assert.equal(await evaluate(`getComputedStyle(${unavailable}.parentElement.querySelector('[role=tooltip]')).visibility`), 'visible');
  assert.equal(await evaluate(`${unavailable}.dispatchEvent(new MouseEvent('click', {bubbles:true, cancelable:true}))`), false);
  assert.deepEqual(await evaluate(`['Enter', ' ', 'Tab'].map(key => ${unavailable}.dispatchEvent(new KeyboardEvent('keydown', {key, bubbles:true, cancelable:true})))`), [false, false, true]);
  assert.equal(await evaluate(`${unavailable}.dispatchEvent(new DragEvent('drop', {bubbles:true, cancelable:true, dataTransfer:new DataTransfer()}))`), false);
  assert.ok(await evaluate(`${unavailable}.tabIndex >= 0 && ${unavailable}.files.length === 0`));

  const basic = "document.querySelector('#file-input-basic input')";
  const basicField = "document.getElementById('file-input-basic')";
  const basicText = `${basic}.parentElement.querySelector('.astryx-file-input__text').textContent`;
  const pickBasic = (name, size) => evaluate(`{
    const field = ${basic};
    const data = new DataTransfer();
    data.items.add(new File([new Uint8Array(${size})], '${name}'));
    field.files = data.files;
    field.dispatchEvent(new Event('change', {bubbles: true}));
  }`);
  assert.equal(await evaluate(`${basicField}.querySelector('h3').textContent`), 'FileInput — Basic');
  assert.equal(await evaluate(`${basic}.accept`), '.pdf,.docx');
  assert.equal(await evaluate(`${basic}.multiple`), false);
  // Geometry verifies whole-field sizing, not pinned paint parity.
  const basicGeometry = await evaluate(`(() => {
    const field = ${basic}.closest('.astryx-field');
    const control = ${basic}.parentElement;
    const label = field.querySelector('label');
    const outer = field.getBoundingClientRect();
    return {width: outer.width, inlineWidth: field.style.width, controlInlineWidth: control.style.width,
      inputInlineWidth: ${basic}.style.width, controlWidth: control.getBoundingClientRect().width,
      labelWithinField: label.getBoundingClientRect().left >= outer.left && label.getBoundingClientRect().right <= outer.right};
  })()`);
  assert.equal(basicGeometry.width, 350);
  assert.equal(basicGeometry.inlineWidth, '350px');
  assert.equal(basicGeometry.controlInlineWidth, '');
  assert.equal(basicGeometry.inputInlineWidth, '');
  assert.equal(basicGeometry.controlWidth, 350);
  assert.equal(basicGeometry.labelWithinField, true);
  assert.deepEqual(await evaluate(descriptions(basic)), ['PDF or Word document, up to 5 MB']);
  assert.equal(await evaluate(basicText), 'Choose file');
  await pickBasic('large.pdf', 5 * 1024 * 1024 + 1);
  await waitFor(`${basic}.getAttribute('aria-invalid') === 'true'`);
  assert.match((await evaluate(descriptions(basic)))[1], /large\.pdf.*5 MB/);
  await pickBasic('small.txt', 1);
  await waitFor(`${basicField}.textContent.includes('small.txt is not an accepted file type.')`);
  for (let attempt = 0; attempt < 2; attempt++) {
    await pickBasic('resume.pdf', 1);
    await waitFor(`${basicText} === 'resume.pdf' && !${basic}.hasAttribute('aria-invalid')`);
    assert.equal(await evaluate(`${basic}.files.length`), 0);
    assert.match(await evaluate(`${basic}.getAttribute('aria-label')`), /Resume.*resume\.pdf/);
    await evaluate(`${basicField}.querySelector('button[aria-label="Clear Resume"]').click()`);
    await waitFor(`${basicText} === 'Choose file'`);
    assert.ok(await evaluate(`document.activeElement === ${basic}`));
  }
  await pickBasic('boundary.docx', 5 * 1024 * 1024);
  await waitFor(`${basicText} === 'boundary.docx' && !${basic}.hasAttribute('aria-invalid')`);
  assert.equal(await evaluate(`${basic}.files.length`), 0);
  const showcase = "document.querySelector('#file-input-showcase .astryx-file-input__entry')";
  assert.equal(await evaluate(`${showcase}.dataset.mode`), 'input');
  assert.match(await evaluate(`${showcase}.textContent`), /Drag files here or click to browse/);
  assert.equal(await evaluate("document.querySelector('#file-input-showcase h3').textContent"), 'FileInput');
  assert.equal(await evaluate(`${showcase}.querySelector('input').multiple`), false);
  assert.equal(await evaluate(`${showcase}.querySelector('input').accept`), '');
  await evaluate(`{
    const field = ${showcase}.querySelector('input');
    const data = new DataTransfer();
    data.items.add(new File(['local'], 'showcase.txt'));
    field.files = data.files;
    field.dispatchEvent(new Event('change', {bubbles:true}));
  }`);
  await waitFor(`${showcase}.querySelector('.astryx-file-input__text').textContent === 'showcase.txt'`);
  assert.equal(await evaluate(`${showcase}.querySelector('input').files.length`), 0);
  await evaluate(`${showcase}.querySelector('button[aria-label="Clear Upload file"]').click()`);
  await waitFor(`${showcase}.querySelector('.astryx-file-input__text').textContent === 'Drag files here or click to browse'`);
  assert.deepEqual(exceptions, []);
  console.log('FileInput: native form behavior, busy and disabled guards, and controlled validation and clear passed');
});
