import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8241'});
  const byId = id => `document.getElementById(${JSON.stringify(id)})`;
  const trigger = byId('dialog-preview-trigger');
  const required = byId('required-dialog-preview-trigger');
  const modal = `document.querySelector('#dialog-examples dialog:modal')`;
  await send('Page.bringToFront');
  const key = async (key, windowsVirtualKeyCode) => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {
        type, key, code: key, windowsVirtualKeyCode,
        ...(type === 'keyDown' && key === 'Enter' ? {text: '\r'} : {}),
      });
    }
  };
  const escape = () => key('Escape', 27);
  const clickAt = async (x, y) => {
    for (const type of ['mousePressed', 'mouseReleased']) {
      await send('Input.dispatchMouseEvent', {type, x, y, button: 'left', clickCount: 1});
    }
  };
  const pointerOpen = async (element) => {
    const [x, y] = await evaluate(`(() => {
      const button = ${element};
      button.scrollIntoView({block: 'center'});
      const {x, y, width, height} = button.getBoundingClientRect();
      return [x + width / 2, y + height / 2];
    })()`);
    await clickAt(x, y);
    await waitFor(modal);
  };
  const open = async element => {
    await evaluate(`${element}.focus(); ${element}.click()`);
    await waitFor(modal);
  };
  const closeWith = async text => {
    await evaluate(`[...${modal}.querySelectorAll('button')].find(button => button.textContent.trim() === ${JSON.stringify(text)}).click()`);
    await waitFor(`!${modal}`);
  };
  const settle = () => waitFor(`${modal}?.getAnimations().every(animation => animation.playState !== 'running')`);

  await waitFor(trigger);
  const inline = `document.querySelector('#dialog-examples div.astryx-dialog')`;
  assert.ok(await evaluate(`${inline} && !${inline}.hasAttribute('aria-modal') && !${inline}.contains(document.activeElement)`));
  await evaluate(`${trigger}.focus()`);
  await key('Enter', 13);
  await waitFor(`${modal} && document.activeElement.id === 'dialog-preview-title'`);
  assert.ok(await evaluate(`document.activeElement.matches(':focus-visible')`));
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'dialog' && node.name?.value === 'Modal Title'));
  await evaluate(`${required}.focus()`);
  assert.equal(await evaluate(`document.activeElement.id`), 'dialog-preview-title', 'modal blocks focus outside');
  await escape();
  await waitFor(`!${modal} && document.activeElement === ${trigger}`);
  assert.ok(await evaluate(`document.activeElement.matches(':focus-visible')`));

  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'reduce'}]});
  await pointerOpen(trigger);
  assert.deepEqual(await evaluate(`[document.activeElement.id, document.activeElement.matches(':focus-visible'), getComputedStyle(${modal}).animationName]`),
    ['dialog-preview-title', false, 'none']);
  await clickAt(4, 4);
  await waitFor(`!${modal} && document.activeElement === ${trigger}`);
  assert.ok(await evaluate(`!document.activeElement.matches(':focus-visible')`));
  await send('Emulation.setEmulatedMedia', {features: []});

  await open(byId('dialog-form-trigger'));
  assert.ok(await evaluate(`${modal}.dataset.purpose === 'form' && document.activeElement === ${modal}.querySelector('input')`));
  await settle();
  await clickAt(4, 4);
  assert.ok(await evaluate(`${modal} !== null`), 'form purpose protects even before interaction');
  await evaluate(`${modal}.querySelector('input').focus()`);
  await send('Input.insertText', {text: ' revised'});
  await waitFor(`${modal}.querySelector('input').value.includes(' revised')`);
  await settle();
  await clickAt(4, 4);
  assert.ok(await evaluate(`${modal} !== null`), 'editing is not lost on backdrop click');
  await escape();
  await waitFor(`!${modal}`);

  const inlineForm = `document.querySelector('#dialog-examples div.astryx-dialog')`;
  const formValues = surface => `[${surface}.querySelector('input').value, ${surface}.querySelector('textarea').value]`;
  assert.deepEqual(await evaluate(formValues(inlineForm)), ['Ruby Cheung', ''], 'Escape discards the modal draft');
  const replaceField = async (surface, selector, text) => {
    await evaluate(`${surface}.querySelector(${JSON.stringify(selector)}).focus(); ${surface}.querySelector(${JSON.stringify(selector)}).select()`);
    await send('Input.insertText', {text});
    await waitFor(`${surface}.querySelector(${JSON.stringify(selector)}).value === ${JSON.stringify(text)}`);
  };
  await open(byId('dialog-form-trigger'));
  assert.deepEqual(await evaluate(formValues(modal)), ['Ruby Cheung', ''], 'reopening resets the discarded draft');
  await replaceField(modal, 'input', 'Canceled name');
  await replaceField(modal, 'textarea', 'Canceled biography');
  await closeWith('Cancel');
  assert.deepEqual(await evaluate(formValues(inlineForm)), ['Ruby Cheung', ''], 'Cancel leaves both saved fields unchanged');
  await open(byId('dialog-form-trigger'));
  assert.deepEqual(await evaluate(formValues(modal)), ['Ruby Cheung', '']);
  await replaceField(modal, 'input', 'Saved name');
  await replaceField(modal, 'textarea', 'Saved biography');
  await closeWith('Save');
  assert.deepEqual(await evaluate(formValues(inlineForm)), ['Saved name', 'Saved biography'], 'Save commits both fields to the inline editor');
  await replaceField(inlineForm, 'input', 'Inline edit');
  await open(byId('dialog-form-trigger'));
  assert.deepEqual(await evaluate(formValues(modal)), ['Inline edit', 'Saved biography'], 'inline edits seed the next modal draft');
  await closeWith('Cancel');

  await open(byId('dialog-confirmation-trigger'));
  assert.equal(await evaluate(`${modal}.dataset.purpose`), 'form');
  assert.ok(await evaluate(`${modal}.textContent.includes('This action cannot be undone')`));
  await settle();
  await clickAt(4, 4);
  assert.ok(await evaluate(`${modal} !== null`), 'backdrop cannot confirm or discard the irreversible-action prompt');
  await closeWith('Cancel');
  const deletionStatus = byId('dialog-deletion-status');
  assert.equal(await evaluate(deletionStatus), null, 'Cancel does not report deletion');
  await open(byId('dialog-confirmation-trigger'));
  await closeWith('Delete');
  await waitFor(deletionStatus);
  assert.deepEqual(await evaluate(`[${deletionStatus}.getAttribute('role'), ${deletionStatus}.textContent]`),
    ['status', 'Marketing Dashboard was deleted from this example.']);

  await open(byId('dialog-fullscreen-trigger'));
  assert.equal(await evaluate(`getComputedStyle(${modal}).animationName`), 'astryx-dialog-fade');
  await settle();
  assert.ok(await evaluate(`(() => {
    const {x, y, width, height} = ${modal}.getBoundingClientRect();
    return x === 0 && y === 0 && width === innerWidth && height === innerHeight;
  })()`));
  assert.deepEqual(await evaluate(`[...${modal}.querySelectorAll('.astryx-layout-content strong')].map(node => node.textContent)`),
    ['Getting started', 'Team members', 'Billing', 'API access', 'Data export'], 'fullscreen documentation renders all five pinned articles');
  await closeWith('Close');
  await waitFor(`document.activeElement === ${byId('dialog-fullscreen-trigger')}`);
  await open(byId('dialog-fullscreen-trigger'));
  await escape();
  await waitFor(`!${modal}`);

  await open(byId('dialog-scrollable-trigger'));
  assert.ok(await evaluate(`(() => {
    const body = ${modal}.querySelector('.astryx-layout-content');
    return body.scrollHeight > body.clientHeight && ${modal}.offsetHeight <= innerHeight * 0.5;
  })()`));
  await settle();
  const scrollBody = `${modal}.querySelector('.astryx-layout-content')`;
  assert.equal(await evaluate(`${scrollBody}.querySelectorAll('li').length`), 15);
  const chromeRects = () => evaluate(`['.astryx-layout-header', '.astryx-layout-footer'].map(selector => {
    const rect = ${modal}.querySelector(selector).getBoundingClientRect();
    return [rect.top, rect.bottom];
  })`);
  const beforeScroll = await chromeRects();
  await evaluate(`${scrollBody}.scrollTop = ${scrollBody}.scrollHeight`);
  await waitFor(`${scrollBody}.scrollTop > 0`);
  assert.deepEqual(await chromeRects(), beforeScroll, 'scrolling the long body keeps header and footer stationary');
  assert.ok(await evaluate(`(() => {
    const body = ${scrollBody};
    const last = body.querySelector('li:last-child').getBoundingClientRect();
    const region = body.getBoundingClientRect();
    return Math.abs(body.scrollHeight - body.clientHeight - body.scrollTop) <= 1 && last.bottom <= region.bottom + 1;
  })()`), 'the final term is reachable within the bounded scroll region');
  await closeWith('Accept');
  await open(byId('dialog-scrollable-trigger'));
  await closeWith('Decline');

  await open(required);
  assert.equal(await evaluate(`${modal}.getAttribute('role')`), 'alertdialog');
  await settle();
  const requiredModal = `document.querySelector('dialog[aria-labelledby="transfer-project-title"]')`;
  await evaluate(`${requiredModal}.addEventListener('keydown', event => {
    if (event.key === 'Escape') ${requiredModal}.dataset.escapePrevented = String(event.defaultPrevented);
  })`);
  // Repeated Escape requests must not reach the browser's native close watcher,
  // which can make later cancel events uncancelable after scripted openings.
  for (let press = 0; press < 3; press++) {
    await escape();
    assert.equal(await evaluate(`${requiredModal}.dataset.escapePrevented`), 'true',
      'required Escape prevents the native close-watcher default');
    assert.ok(await evaluate(`${requiredModal}.matches(':modal') && ${requiredModal}.dataset.open === 'true'`),
      `required dialog remains modal after Escape ${press + 1}`);
  }
  await clickAt(4, 4);
  assert.ok(await evaluate(`${requiredModal}.matches(':modal') && ${requiredModal}.dataset.open === 'true'`),
    'required dialog remains modal after backdrop click');
  await closeWith('Transfer');
  await waitFor(`document.activeElement === ${required}`);

  const override = byId('dialog-presentation-override');
  const adaptive = byId('dialog-adaptive-trigger');
  const standard = 'dialog.astryx-dialog[data-variant="standard"]';
  const fullscreen = 'dialog.astryx-dialog[data-variant="fullscreen"]';
  const sheet = 'dialog.astryx-bottom-sheet';
  const verifyAdaptive = async (value, selector) => {
    await evaluate(`${override}.value = ${JSON.stringify(value)}; ${override}.dispatchEvent(new Event('change', {bubbles: true}))`);
    const selection = `#dialog-adaptive-example ${selector}`;
    await waitFor(`document.querySelector(${JSON.stringify(selection)})`);
    await evaluate(`${adaptive}.click()`);
    const surface = `document.querySelector(${JSON.stringify(selection + ':modal')})`;
    await waitFor(surface);
    await escape();
    await waitFor(`!${surface}`);
  };
  await verifyAdaptive('auto', standard);
  await verifyAdaptive('fullscreen', fullscreen);
  await verifyAdaptive('bottom-sheet', sheet);
  await verifyAdaptive('dialog', standard);

  await send('Emulation.setTouchEmulationEnabled', {enabled: true, maxTouchPoints: 1});
  await waitFor(`matchMedia('(pointer: coarse) and (hover: none)').matches`);
  await verifyAdaptive('auto', standard);
  await send('Emulation.setDeviceMetricsOverride', {width: 1024, height: 800, deviceScaleFactor: 1, mobile: false});
  await verifyAdaptive('auto', sheet);
  await verifyAdaptive('dialog', standard);
  await verifyAdaptive('fullscreen', fullscreen);
  await verifyAdaptive('bottom-sheet', sheet);
  await send('Emulation.setDeviceMetricsOverride', {width: 1025, height: 800, deviceScaleFactor: 1, mobile: false});
  await verifyAdaptive('auto', standard);
  await send('Emulation.setDeviceMetricsOverride', {width: 1024, height: 800, deviceScaleFactor: 1, mobile: false});
  await send('Emulation.setTouchEmulationEnabled', {enabled: false});
  await waitFor(`!matchMedia('(pointer: coarse)').matches`);
  await verifyAdaptive('auto', standard);
  await send('Emulation.setTouchEmulationEnabled', {enabled: true, maxTouchPoints: 1});
  await waitFor(`matchMedia('(pointer: coarse) and (hover: none)').matches`);

  // The ordinary Dialog does not switch to a sheet on the same touch viewport.
  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'reduce'}]});
  await open(trigger);
  assert.deepEqual(await evaluate(`(() => {
    const style = getComputedStyle(${modal});
    return [${modal}.dataset.variant, style.animationName, style.animationDuration, style.transform];
  })()`), ['standard', 'astryx-dialog-fade', '0.2s', 'none']);
  await escape();
  await waitFor(`!${modal}`);
  // Real touch input, rather than a DOM click, must also select the fade-only
  // entrance. Inspect its keyframes: a DOM or final-style check alone would
  // miss travel/scale during the animation.
  const [touchX, touchY] = await evaluate(`(() => {
    const surface = document.querySelector('dialog[aria-labelledby="dialog-preview-title"]');
    surface.addEventListener('animationstart', () => {
      surface.getAnimations().forEach(animation => animation.pause());
    }, {once: true});
    ${trigger}.scrollIntoView({block: 'center'});
    const {x, y, width, height} = ${trigger}.getBoundingClientRect();
    return [x + width / 2, y + height / 2];
  })()`);
  await send('Input.dispatchTouchEvent', {type: 'touchStart', touchPoints: [{x: touchX, y: touchY}]});
  await send('Input.dispatchTouchEvent', {type: 'touchEnd', touchPoints: []});
  await waitFor(modal);
  assert.equal(await evaluate(`${modal}.dataset.dialogEntering`), 'touch');
  assert.equal(await evaluate(`getComputedStyle(${modal}).animationName`), 'astryx-dialog-fade');
  const frames = await evaluate(`(() => {
    const animation = ${modal}.getAnimations().find(a => a.animationName === 'astryx-dialog-fade');
    return animation?.effect.getKeyframes().map(frame => ({opacity: frame.opacity, transform: frame.transform ?? 'none'}));
  })()`);
  assert.ok(frames?.length >= 2, 'touch entrance exposes comparable animation keyframes');
  assert.equal(Number(frames[0].opacity), 0);
  assert.equal(Number(frames.at(-1).opacity), 1);
  assert.ok(frames.every(frame => frame.transform === 'none'), 'no travel or scale at any fade keyframe');
  await evaluate(`${modal}.getAnimations().forEach(animation => animation.finish())`);
  await escape();
  await waitFor(`!${modal}`);
  await send('Emulation.setTouchEmulationEnabled', {enabled: false});
  await send('Emulation.setEmulatedMedia', {features: []});
  await send('Emulation.clearDeviceMetricsOverride');
  assert.deepEqual(exceptions, []);
  console.log('Dialog: modal focus, dismissal, fullscreen sizing, scrolling and adaptive examples passed');
});
