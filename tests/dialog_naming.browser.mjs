import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Mounted DOM/AX contracts only: not speech, upstream paint, hydration, or
// deterministic ID allocation across independent rendering roots.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Accessibility.enable');
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8241'});
  const el = id => `document.getElementById(${JSON.stringify(id)})`;
  const surface = el('dialog-naming-surface');
  const primary = `${el('dialog-naming-primary')}?.querySelector('h2')`;
  const second = `${el('dialog-naming-second')}?.querySelector('h2')`;
  const inline = el('dialog-naming-inline');
  const frames = () => evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
  const ready = async () => {
    await evaluate('document.fonts.ready');
    await waitFor('document.hasFocus()');
    await waitFor(`${el('dialog-naming-example')}.getAnimations({subtree:true}).every(a => a.playState !== 'running')`);
    await frames();
  };
  const key = async (key, code, value) => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key, code, windowsVirtualKeyCode: value,
        ...(type === 'keyDown' && key === 'Enter' ? {text:'\r'} : {})});
    }
    await frames();
  };
  const click = async id => {
    await evaluate(`${el(id)}.scrollIntoView({block:'center', inline:'center'})`);
    await ready();
    // Hit-test after scrolling and again after the pointer move. No synthetic
    // click fallback or coordinate reuse across different actions.
    const point = async () => evaluate(`(() => {
      const e = ${el(id)}, r = e.getBoundingClientRect();
      const x = r.x + r.width / 2, y = r.y + r.height / 2;
      if (!r.width || !r.height || !e.contains(document.elementFromPoint(x,y)))
        throw new Error('Unhittable target: ${id}');
      return {x,y};
    })()`);
    let p = await point();
    await send('Input.dispatchMouseEvent', {type:'mouseMoved', ...p});
    p = await point();
    for (const type of ['mousePressed', 'mouseReleased']) {
      await send('Input.dispatchMouseEvent', {type, ...p, button:'left', clickCount:1});
    }
    await frames();
  };
  const axName = async (selector = '#dialog-naming-surface') => {
    const {root} = await send('DOM.getDocument');
    const {nodeId} = await send('DOM.querySelector', {nodeId:root.nodeId, selector});
    assert.ok(nodeId, 'targeted native root exists');
    const {node} = await send('DOM.describeNode', {nodeId});
    const {nodes} = await send('Accessibility.getPartialAXTree', {backendNodeId:node.backendNodeId, fetchRelatives:false});
    const target = nodes.find(n => n.backendDOMNodeId === node.backendNodeId);
    assert.ok(target && !target.ignored, 'target root exposed in AX');
    assert.equal(target.role.value, 'dialog');
    return target.name?.value ?? '';
  };
  const contract = async (name, reference, label = null) => {
    await waitFor(`${surface}.getAttribute('aria-labelledby') === ${JSON.stringify(reference)}`);
    await frames();
    assert.equal(await evaluate(`${surface}.getAttribute('aria-label')`), label);
    assert.equal(await axName(), name);
    assert.equal(await evaluate(`${surface}.matches(':modal')`), true);
  };
  const focused = async () => assert.equal(await evaluate('document.activeElement.id'), 'dialog-naming-input');
  const change = async character => {
    await key(character, /[0-9]/.test(character) ? `Digit${character}` : `Key${character.toUpperCase()}`, character.toUpperCase().charCodeAt(0));
    await focused();
  };
  const uniqueIds = async () => {
    const ids = await evaluate(`Array.from(${el('dialog-naming-example')}.querySelectorAll('h2')).map(e => e.id)`);
    assert.ok(ids.length >= 3);
    assert.ok(ids.every(Boolean), 'all contextual headings have IDs');
    assert.equal(new Set(ids).size, ids.length, 'mounted sibling/nested IDs are unique');
  };
  const open = async () => {
    await click('dialog-naming-open');
    await waitFor(`${surface}.matches(':modal')`);
    await ready();
  };

  await waitFor(el('dialog-naming-example'));
  await send('Page.bringToFront');
  await ready();
  await evaluate(`(() => {
    window.namingNative = [];
    window.namingCancels = 0;
    window.namingUnmountTrusted = [];
    for (const method of ['showModal', 'close']) {
      const original = HTMLDialogElement.prototype[method];
      HTMLDialogElement.prototype[method] = function(...args) {
        if (this.id === 'dialog-naming-surface') window.namingNative.push(method);
        return original.apply(this,args);
      };
    }
    document.addEventListener('cancel', e => {
      if (e.target.id === 'dialog-naming-surface') window.namingCancels++;
    }, true);
    document.addEventListener('click', e => {
      if (e.target.id === 'dialog-naming-unmount') window.namingUnmountTrusted.push(e.isTrusted);
    }, true);
  })()`);
  assert.deepEqual(await evaluate(`[${surface}.getAttribute('aria-label'), ${surface}.getAttribute('aria-labelledby')]`), [null,null],
    JSON.stringify(await evaluate(`({mode:${surface}.dataset.dialogNameMode,owner:${surface}.dataset.astryxDialogOwner,inlineTitle:${inline}.querySelector('h2').id})`)));
  const previewId = await evaluate(`${inline}.querySelector('h2').id`);
  assert.ok(previewId);
  assert.deepEqual(await evaluate(`[
    ${inline}.tagName, ${inline}.hidden, ${inline}.getAttribute('role'),
    ${inline}.getAttribute('aria-modal'), ${inline}.getAttribute('aria-labelledby'),
    ${inline}.querySelector('h2').getAttribute('data-autofocus'),
    ${inline}.querySelector('[autofocus]'), ${inline}.matches(':modal')
  ]`), ['DIV',false,null,null,null,null,null,false]);

  await open();
  const generatedId = await evaluate(`${primary}.id`);
  assert.ok(generatedId);
  await contract('Workspace details', generatedId);
  assert.equal(await evaluate('document.activeElement.id'), generatedId, 'modal title receives initial focus, not inline/nested title');
  await uniqueIds();
  await click('dialog-naming-input');
  await focused();
  for (const [character, name, ref, label] of [
    ['2','Explicit workspace',null,'Explicit workspace'],
    ['3','Dialog',null,'Dialog'],
    ['4','',null,''],
    ['5','Reference name','dialog-naming-reference',null],
    ['6','Reference name','dialog-naming-reference','Ignored label'],
    ['7','Reference fallback','','Reference fallback'],
    ['1','Workspace details',generatedId,null],
  ]) {
    await change(character);
    await contract(name,ref,label);
    assert.equal(await evaluate(`${primary}.id`), generatedId, 'reactive policy changes retain generated title ID');
  }
  await change('r');
  await contract('Workspace revised',generatedId);
  await change('s');
  const secondId = await evaluate(`${second}.id`);
  assert.ok(secondId && secondId !== generatedId);
  await uniqueIds();
  await contract('Workspace revised',generatedId);
  await change('c');
  await contract('Workspace revised','dialog-naming-custom');
  assert.equal(await evaluate(`${primary}.id`), 'dialog-naming-custom');
  await change('c');
  await contract('Workspace revised',generatedId);
  assert.equal(await evaluate(`${second}.id`), secondId);

  // Mutate only the ID on the actual heading, never renderer-owned nodes.
  await evaluate(`${primary}.removeAttribute('id')`);
  await contract('Secondary workspace',secondId);
  await focused();
  await evaluate(`(() => {const heading = ${primary}; heading.id = ${JSON.stringify(generatedId)};})()`);
  await contract('Workspace revised',generatedId);
  await focused();
  await change('h');
  await contract('Secondary workspace',secondId);
  assert.equal(await evaluate(`Boolean(${primary})`), false, 'removed primary Header has no heading node');
  await change('s');
  await contract('',null);
  assert.ok(await evaluate(`${el('dialog-naming-nested')}.querySelector('h2').id`));
  assert.deepEqual(await evaluate(`(() => {
    const preview = ${el('dialog-naming-inline-nested')}, title = preview.querySelector('h2');
    return [preview.tagName,preview.getAttribute('aria-labelledby'),title.getAttribute('data-autofocus'),Boolean(title.id)];
  })()`), ['DIV',null,null,true], 'nested inline title cannot supply parent naming or autofocus');
  assert.equal(await evaluate(`${el('dialog-naming-nested')}.open`), false);
  await change('h');
  const readdedId = await evaluate(`${primary}.id`);
  assert.ok(readdedId);
  await contract('Workspace revised',readdedId);
  await change('c');
  await contract('Workspace revised','dialog-naming-custom');
  await change('h');
  await contract('',null);
  await change('h');
  await contract('Workspace revised','dialog-naming-custom');
  await change('c');
  const finalId = await evaluate(`${primary}.id`);
  await contract('Workspace revised',finalId);
  await change('r');
  await contract('Workspace details',finalId);
  await uniqueIds();
  assert.equal(await evaluate(`${inline}.querySelector('h2').id`), previewId);

  await click('dialog-naming-hide');
  await waitFor(`!${surface}.open && ${surface}.dataset.open === 'false'`);
  await open();
  const reopenedId = await evaluate(`${primary}.id`);
  await contract('Workspace details',reopenedId);
  await key('Escape','Escape',27);
  await waitFor(`!${surface}.open && ${surface}.dataset.open === 'false'`);
  assert.equal(await evaluate('window.namingCancels'), 1, 'exactly one native close request');
  await open();
  // Reach the real caller-owned unmount button through native tab navigation.
  // This is bounded traversal, not retrying a failed activation.
  for (let i = 0; i < 24 && await evaluate('document.activeElement.id') !== 'dialog-naming-unmount'; i++) {
    await key('Tab','Tab',9);
  }
  assert.equal(await evaluate('document.activeElement.id'), 'dialog-naming-unmount');
  await key('Enter','Enter',13);
  await waitFor(`!${surface} && ${el('dialog-naming-example')}.dataset.mounted === 'false'`);
  await waitFor('window.namingNative.length === 6');
  assert.deepEqual(await evaluate('window.namingUnmountTrusted'), [true]);
  assert.equal(await evaluate("document.querySelectorAll('dialog:modal').length"), 0);
  await click('dialog-naming-mount');
  await waitFor(surface);
  assert.deepEqual(await evaluate(`[${surface}.getAttribute('aria-label'), ${surface}.getAttribute('aria-labelledby')]`), [null,null]);
  await open();
  const remountedId = await evaluate(`${primary}.id`);
  assert.ok(remountedId);
  await contract('Workspace details',remountedId);
  await uniqueIds();
  await click('dialog-naming-hide');
  await waitFor(`!${surface}.open`);
  assert.deepEqual(await evaluate('window.namingNative'), ['showModal','close','showModal','close','showModal','close','showModal','close']);
  assert.equal(await evaluate('window.namingCancels'), 1);
  const transition = el('dialog-naming-transition');
  assert.deepEqual(await evaluate(`[${transition}.tagName,${transition}.querySelector('h2').getAttribute('data-autofocus')]`),
    ['DIV',null], 'transition fixture starts inline without title autofocus');
  await click('dialog-naming-transition-open');
  await waitFor(`${transition}.matches(':modal')`);
  await waitFor(`${transition}.getAttribute('aria-labelledby') === ${transition}.querySelector('h2').id`);
  assert.equal(await axName('#dialog-naming-transition'), 'Transition workspace');
  assert.equal(await evaluate('document.activeElement.id'), await evaluate(`${transition}.querySelector('h2').id`));
  assert.equal(await evaluate(`${transition}.querySelector('h2').getAttribute('data-autofocus')`), 'dialog-title');
  await click('dialog-naming-transition-inline');
  await waitFor(`${transition}.tagName === 'DIV' && !document.querySelector('dialog:modal')`);
  await frames();
  assert.deepEqual(await evaluate(`[${transition}.getAttribute('aria-labelledby'),${transition}.querySelector('h2').getAttribute('data-autofocus')]`),
    [null,null], 'live inline mode clears native naming and suppresses title autofocus');
  assert.equal(await evaluate('document.activeElement.id'), 'dialog-naming-transition-open');
  await click('dialog-naming-transition-modal');
  await waitFor(`${transition}.matches(':modal')`);
  await waitFor(`${transition}.getAttribute('aria-labelledby') === ${transition}.querySelector('h2').id`);
  assert.equal(await axName('#dialog-naming-transition'), 'Transition workspace');
  assert.equal(await evaluate('document.activeElement.id'), await evaluate(`${transition}.querySelector('h2').id`));
  await click('dialog-naming-transition-hide');
  await waitFor(`!${transition}.open`);
  assert.deepEqual(exceptions, []);
  console.log('Dialog naming: trusted input, targeted AX names, policies, Header IDs, owner lifetime, nested inline isolation and live presentation changes');
});
