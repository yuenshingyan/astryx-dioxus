import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8324'});
  const root = "document.getElementById('file-input-closure')";
  const input = `${root}.querySelector('input[type=file]')`;
  const text = `${root}.querySelector('.astryx-file-input__text').textContent`;
  const output = name => `document.getElementById('file-input-closure-${name}').textContent`;
  // Navigation can finish before Dioxus mounts the fixture; poll without dereferencing null.
  await waitFor(`${root}?.querySelector('input[type=file]')`);
  assert.equal(await evaluate(`${input}.getAttribute('aria-label')`), 'Upload evidence');
  assert.equal(await evaluate(text), 'Choose evidence');
  assert.equal(await evaluate(`${input}.accept`), 'application/x-astryx-evidence,image/*,.proof');
  assert.ok(await evaluate(`${input}.multiple && !${input}.hasAttribute('webkitdirectory') && !${input}.hasAttribute('directory')`));
  assert.match(await evaluate(`${root}.textContent`), /Select local evidence; no network upload is performed/);
  const descriptions = `${input}.getAttribute('aria-describedby').split(' ').map(id => document.getElementById(id).textContent).join(' ')`;
  assert.match(await evaluate(descriptions), /At most two files, four bytes each/);

  const pick = files => evaluate(`{
    const data = new DataTransfer();
    for (const [name, type, size] of ${JSON.stringify(files)}) {
      data.items.add(new File([new Uint8Array(size)], name, {type}));
    }
    const field = ${input};
    field.files = data.files;
    field.dispatchEvent(new Event('change', {bubbles: true}));
  }`);
  const finish = async count => {
    await evaluate("document.getElementById('file-input-closure-complete').click()");
    await waitFor(`${output('completed')} === '${count}' && !${input}.hasAttribute('aria-busy')`);
  };

  // Reject size/type failures without starting the caller operation.
  await pick([['too-large.proof', '', 5], ['wrong.txt', 'text/plain', 1]]);
  await waitFor(`${input}.getAttribute('aria-invalid') === 'true'`);
  assert.match(await evaluate(descriptions), /too-large\.proof.*4 bytes/);
  assert.match(await evaluate(descriptions), /wrong\.txt is not an accepted file type/);
  assert.equal(await evaluate(output('actions')), '0');
  assert.equal(await evaluate(output('value')), '');

  // Open-ended exact MIME, wildcard MIME and custom extension are all accepted.
  await pick([['opaque.bin', 'application/x-astryx-evidence', 4], ['photo.bin', 'image/png', 1], ['third.proof', '', 1]]);
  await waitFor(`${input}.getAttribute('aria-busy') === 'true' && ${output('actions')} === '1'`);
  assert.equal(await evaluate(output('value')), 'opaque.bin, photo.bin');
  assert.equal(await evaluate(output('action-files')), 'opaque.bin, photo.bin');
  assert.match(await evaluate(descriptions), /Choose at most 2 files/);
  assert.ok(await evaluate(`${root}.querySelector('.astryx-spinner[aria-hidden=true]') !== null`));
  assert.ok(await evaluate(`${root}.querySelector('button[aria-label="Clear Upload evidence"]') === null`));
  assert.equal(await evaluate(`${input}.dispatchEvent(new MouseEvent('click', {bubbles:true, cancelable:true}))`), false);
  await pick([['blocked.proof', '', 1]]);
  assert.equal(await evaluate(output('actions')), '1');
  assert.equal(await evaluate(output('value')), 'opaque.bin, photo.bin');
  assert.equal(await evaluate(output('completed')), '0');
  await finish(1);

  await pick([['UPPER.PROOF', '', 4]]);
  await waitFor(`${output('actions')} === '2' && ${input}.getAttribute('aria-busy') === 'true'`);
  assert.equal(await evaluate(output('action-files')), 'UPPER.PROOF');
  assert.equal(await evaluate(text), 'UPPER.PROOF');
  assert.ok(await evaluate(`!${input}.hasAttribute('aria-invalid') && ${input}.files.length === 0`));
  await finish(2);

  // Clear is also an immediate caller action with an empty selection.
  await evaluate(`${root}.querySelector('button[aria-label="Clear Upload evidence"]').click()`);
  await waitFor(`${output('actions')} === '3' && ${input}.getAttribute('aria-busy') === 'true'`);
  assert.equal(await evaluate(output('action-files')), '');
  assert.equal(await evaluate(output('value')), '');
  assert.equal(await evaluate(text), 'Choose evidence');
  await finish(3);
  assert.deepEqual(exceptions, []);
  console.log('FileInput closure: accessible content, open accept validation, maxFiles, caller-owned async pick and clear');
});
