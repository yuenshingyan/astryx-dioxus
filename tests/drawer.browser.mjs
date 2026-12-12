import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8243'});
  const trigger = "document.getElementById('drawer-preview-trigger')";
  const editTrigger = "document.getElementById('drawer-preview-edit-trigger')";
  const drawer = "document.querySelector('#drawer-examples dialog:modal')";
  await waitFor(trigger);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  await evaluate(`${trigger}.focus(); ${trigger}.click()`);
  await waitFor(`${drawer} && document.activeElement === ${drawer}.querySelector('.astryx-drawer__content')`);
  // Focus enters before the slide finishes; measure the RTL edge at rest.
  await waitFor(`${drawer} && !${drawer}.getAnimations().some(animation => animation.transitionProperty === 'transform')`);
  assert.deepEqual(await evaluate(`(() => { const rect = ${drawer}.getBoundingClientRect(); return [rect.left, rect.top, rect.width, rect.height === innerHeight]; })()`), [0, 0, 360, true]);
  await evaluate("document.getElementById('drawer-examples').dir = 'ltr'");
  assert.deepEqual(await evaluate(`(() => {
    const rect = ${drawer}.getBoundingClientRect();
    return [rect.right, rect.top, rect.height];
  })()`), [await evaluate('innerWidth'), 0, await evaluate('innerHeight')], 'default end is right in LTR and full height');
  await evaluate("document.getElementById('drawer-examples').dir = 'rtl'");
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'dialog' && node.name?.value === 'Details'));
  const press = async (key, windowsVirtualKeyCode) => {
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {
        type, key, code: key, windowsVirtualKeyCode,
        // Chromium needs the Enter character event to activate a native button.
        ...(type === 'keyDown' && key === 'Enter' ? {text: '\r'} : {}),
      });
    }
  };
  const escape = () => press('Escape', 27);
  const frames = () => evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
  const mouse = (type, point) => send('Input.dispatchMouseEvent', {
    type, ...point, ...(type !== 'mouseMoved' && {button: 'left', clickCount: 1}),
  });
  const clickAt = async point => {
    await mouse('mousePressed', point);
    await mouse('mouseReleased', point);
  };
  const pointOf = expression => evaluate(`(() => {
    const {x, y, width, height} = ${expression}.getBoundingClientRect();
    return {x: Math.round(x + width / 2), y: Math.round(y + height / 2)};
  })()`);
  const launch = async expression => evaluate(`${expression}.focus(); ${expression}.click()`);
  const button = (label, scope = 'document') =>
    `[...${scope}.querySelectorAll('button')].find(button => button.textContent.trim() === ${JSON.stringify(label)})`;
  const surface = label => `document.querySelector('dialog.astryx-drawer[aria-label="${label}"]')`;
  const content = surface => `${surface}.querySelector('.astryx-drawer__content')`;
  const closeButton = surface => `${surface}.querySelector('button[aria-label="Close"]')`;
  const motion = surface => `${surface}.getAnimations().find(a => a.transitionProperty === 'transform')`;
  const settled = surface => waitFor(`${surface} && !${motion(surface)}`);
  const viewport = (width, height) => send('Emulation.setDeviceMetricsOverride', {
    width, height, deviceScaleFactor: 1, mobile: false,
  });
  await escape();
  await waitFor(`!${drawer} && document.activeElement === ${trigger}`);
  await evaluate(`${editTrigger}.focus(); ${editTrigger}.click()`);
  await waitFor(`${drawer} && document.activeElement === ${drawer}.querySelector('#drawer-workspace-name')`);
  await evaluate(`${drawer}.querySelector('button[aria-label="Close"]').click()`);
  await waitFor(`!${drawer} && document.activeElement === ${editTrigger}`);

  await launch(trigger);
  await settled(drawer);
  const rtlScrim = {x: 1100, y: 140};
  const rtlPanel = {x: 250, y: 140};
  for (const [from, to] of [[rtlScrim, rtlPanel], [rtlPanel, rtlScrim]]) {
    await mouse('mousePressed', from);
    await mouse('mouseReleased', to);
    await frames();
    assert.equal(await evaluate(`${drawer}.dataset.open`), 'true', 'crossing the edge is not a scrim press');
  }
  await clickAt(rtlScrim);
  await waitFor(`!${drawer} && document.activeElement === ${trigger}`);

  // Basic's visible consumer exit shares the same controlled/focus contract.
  await launch(trigger);
  await settled(drawer);
  assert.equal(await evaluate(`${drawer}.querySelectorAll('.astryx-layout .astryx-drawer-header button[aria-label="Close"]').length`), 1);
  await clickAt(await pointOf(closeButton(drawer)));
  await waitFor(`!${drawer} && document.activeElement === ${trigger}`);

  // Basic's launcher and consumer exit also work through native keyboard activation.
  await evaluate(`${trigger}.focus()`);
  await press('Enter', 13);
  await waitFor(`${drawer} && document.activeElement === ${content(drawer)}`);
  await settled(drawer);
  assert.equal(await evaluate(`${drawer}.dataset.open`), 'true', 'Enter on Basic trigger updates controlled state');
  await evaluate(`${closeButton(drawer)}.focus()`);
  await press('Enter', 13);
  await waitFor(`!${drawer} && document.activeElement === ${trigger}`);

  const start = surface('Navigation');
  await launch(button('Open start drawer'));
  await waitFor(`${start}.matches(':modal')`);
  await settled(start);
  assert.equal(await evaluate(`${start}.getBoundingClientRect().left`), 0);
  assert.equal(await evaluate(`${start}.offsetWidth`), 400);
  // Both finite sides follow the effective DOM direction, never the block axis.
  // Changing dir here exercises inherited direction without adding showcase state.
  for (const direction of ['ltr', 'rtl']) {
    await evaluate(`${start}.parentElement.setAttribute('dir', '${direction}')`);
    assert.deepEqual(await evaluate(`(() => {
      const rect = ${start}.getBoundingClientRect();
      return [rect.left, rect.top, rect.height];
    })()`), [direction === 'rtl' ? await evaluate('innerWidth - 400') : 0, 0, await evaluate('innerHeight')]);
  }
  await evaluate(`${start}.parentElement.removeAttribute('dir')`);
  await clickAt(await pointOf(closeButton(start)));
  await waitFor(`!${start}.open && document.activeElement === ${button('Open start drawer')}`);
  assert.equal(await evaluate(`${start}.dataset.open`), 'false', 'start header Close updates controlled state');

  // Verify the slide, not only the final logical anchoring. Hold each real
  // transition at its start so machine speed cannot skip the offscreen state.
  await evaluate(`window.startMotionProbe = document.createElement('style');
    startMotionProbe.textContent = 'dialog.astryx-drawer[aria-label="Navigation"] { transition-duration: 60s !important; }';
    document.head.append(startMotionProbe)`);
  for (const [direction, sign, destination] of [['ltr', -1, '#drawer-examples'], ['rtl', 1, '#drawer-width-example']]) {
    await evaluate(`${start}.parentElement.setAttribute('dir', '${direction}')`);
    await launch(button('Open start drawer'));
    await waitFor(motion(start));
    const entry = await evaluate(`(() => {
      const panel = ${start}, animation = ${motion(start)};
      animation.pause(); animation.currentTime = 0;
      const offset = new DOMMatrixReadOnly(getComputedStyle(panel).transform).m41;
      const width = panel.getBoundingClientRect().width;
      animation.finish();
      return [Math.round(offset), width];
    })()`);
    assert.equal(entry[0], sign * entry[1], `${direction} start slide begins one panel width offscreen`);
    await settled(start);
    assert.equal(await evaluate(`new DOMMatrixReadOnly(getComputedStyle(${start}).transform).m41`), 0, 'entry finishes at the logical edge');
    const navLink = `${start}.querySelector('nav[aria-label="Drawer examples"] a[href="${destination}"]')`;
    await clickAt(await pointOf(navLink));
    await waitFor(`${start}.dataset.open === 'false' && ${motion(start)}`);
    const exit = await evaluate(`(() => {
      const panel = ${start}, animation = ${motion(start)};
      animation.pause(); animation.currentTime = animation.effect.getTiming().duration;
      const offset = new DOMMatrixReadOnly(getComputedStyle(panel).transform).m41;
      const width = panel.getBoundingClientRect().width;
      animation.finish();
      return [Math.round(offset), width];
    })()`);
    assert.equal(exit[0], sign * exit[1], `${direction} navigation exits toward the same start edge`);
    await waitFor(`!${start}.open && document.activeElement === ${button('Open start drawer')}`);
    assert.equal(await evaluate('location.hash'), destination, 'navigation follows the selected destination');
  }
  await evaluate(`${start}.parentElement.removeAttribute('dir'); startMotionProbe.remove()`);

  const form = surface('Edit host');
  const formLauncher = button('Edit host');
  await launch(formLauncher);
  await waitFor(`${form}.matches(':modal')`);
  await settled(form);
  await clickAt({x: 20, y: 140});
  await frames();
  assert.equal(await evaluate(`${form}.dataset.open`), 'true', 'form ignores the scrim');
  assert.equal(await evaluate(`getComputedStyle(document.documentElement).overflowY`), 'hidden');
  const pageAction = button('Use page action');
  assert.equal(await evaluate(`${pageAction}.focus(); ${form}.contains(document.activeElement)`), true);
  // Traverse past every focusable control in both directions, not just .focus().
  const formControls = await evaluate(`${form}.querySelectorAll('button, input, a[href], select, textarea').length`);
  for (const modifiers of [0, 8]) {
    for (let index = 0; index < formControls + 2; index++) {
      for (const type of ['keyDown', 'keyUp']) {
        await send('Input.dispatchKeyEvent', {type, key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9, modifiers});
      }
      assert.equal(await evaluate(`${form}.contains(document.activeElement) || document.activeElement === document.body`), true, 'modal Tab cannot reach background controls (body may represent browser chrome focus)');
    }
  }
  const body = `${form}.querySelector('.astryx-layout-content')`;
  const footer = `${form}.querySelector('.astryx-layout-footer')`;
  assert.deepEqual(await evaluate(`[
    getComputedStyle(${content(form)}).paddingInlineStart, getComputedStyle(${body}).paddingInlineStart,
    getComputedStyle(${footer}.firstElementChild).paddingInlineStart
  ]`), ['16px', '16px', '16px']);
  assert.equal(await evaluate(`(() => {
    const filler = document.createElement('div');
    filler.style.height = '250vh';
    ${body}.append(filler);
    const footerY = ${footer}.getBoundingClientRect().top;
    ${body}.scrollTop = 150;
    return ${body}.scrollTop === 150 && ${content(form)}.scrollTop === 0 &&
      ${footer}.getBoundingClientRect().top === footerY && ${footer}.getBoundingClientRect().bottom <= innerHeight;
  })()`), true, 'scrolls the body without moving the footer');
  await escape();
  await waitFor(`!${form}.open && document.activeElement === ${formLauncher}`);

  // The real recipe's Cancel discards edits; Save publishes both fields.
  const summary = "document.querySelector('#drawer-form-example > p').textContent";
  const originalSummary = await evaluate(summary);
  const fillForm = async (name, owner) => evaluate(`(() => {
    const values = ${JSON.stringify([name, owner])};
    [...${form}.querySelectorAll('input')].forEach((input, index) => {
      input.value = values[index];
      input.dispatchEvent(new Event('input', {bubbles: true}));
    });
  })()`);
  for (const action of ['Cancel', 'Save']) {
    await launch(formLauncher);
    await settled(form);
    assert.deepEqual(await evaluate(`[...${form}.querySelectorAll('input')].map(input => input.value)`), ['web-prod-04', 'Platform team'], 'opening resets the draft to saved values');
    await fillForm('api-prod-09', 'Infrastructure');
    await waitFor(`[...${form}.querySelectorAll('input')].map(input => input.value).join('|') === 'api-prod-09|Infrastructure'`);
    const actionButton = button(action, footer);
    assert.equal(await evaluate(`(() => {
      const rect = ${actionButton}.getBoundingClientRect();
      return rect.width > 0 && rect.height > 0 && rect.top >= 0 && rect.bottom <= innerHeight;
    })()`), true, `${action} is visible in the pinned footer`);
    await clickAt(await pointOf(actionButton));
    await waitFor(`!${form}.open && document.activeElement === ${formLauncher}`);
    assert.equal(await evaluate(summary), action === 'Cancel' ? originalSummary : 'api-prod-09 — Infrastructure', `${action} owns the saved summary`);
  }
  await launch(formLauncher);
  await settled(form);
  assert.deepEqual(await evaluate(`[...${form}.querySelectorAll('input')].map(input => input.value)`), ['api-prod-09', 'Infrastructure'], 'Save survives reopening');
  await escape();
  await waitFor(`!${form}.open && document.activeElement === ${formLauncher}`);

  const inspector = surface('Inspector');
  const inspectorLauncher = button('Open non-modal drawer');
  await launch(inspectorLauncher);
  await waitFor(`${inspector}.matches('[popover="manual"]:popover-open')`);
  await settled(inspector);
  assert.equal(await evaluate(`${inspector}.hasAttribute('aria-modal')`), false);
  assert.notEqual(await evaluate('getComputedStyle(document.documentElement).overflowY'), 'hidden');
  await evaluate(`${pageAction}.scrollIntoView({block: 'center'}); ${pageAction}.focus()`);
  assert.equal(await evaluate(`document.activeElement === ${pageAction}`), true);
  await clickAt(await pointOf(pageAction));
  const pageActions = `document.querySelector('#drawer-scrim-example > p').textContent.trim()`;
  await waitFor(`${pageActions} === 'Page actions: 1' && ${inspector}.matches(':popover-open')`);
  await escape();
  await waitFor(`!${inspector}.matches(':popover-open') && document.activeElement === ${inspectorLauncher}`);

  // SSR tests cover purpose prop lowering. Exercise each resulting controller
  // input on the same real non-modal host, without a duplicate app fixture.
  for (const purpose of ['form', 'required', 'info']) {
    await evaluate(`${inspector}.dataset.purpose = '${purpose}'`);
    await launch(inspectorLauncher);
    await waitFor(`${inspector}.matches('[popover="manual"]:popover-open')`);
    await settled(inspector);
    assert.equal(await evaluate(`${inspector}.matches(':modal')`), false);
    assert.equal(await evaluate(`${inspector}.getAttribute('role')`), null);
    assert.notEqual(await evaluate('getComputedStyle(document.documentElement).overflowY'), 'hidden');
    await evaluate(`window.drawerTabExit = document.createElement('button');
      drawerTabExit.textContent = 'Background focus probe';
      ${inspector}.after(drawerTabExit);
      [...${inspector}.querySelectorAll('button, input, a[href], select, textarea')].at(-1).focus()`);
    await press('Tab', 9);
    assert.equal(await evaluate('document.activeElement === drawerTabExit'), true, 'non-modal Tab reaches the background');
    await evaluate('drawerTabExit.remove()');
    await evaluate(`window.drawerEscapePrevented = null;
      window.drawerEscapeProbe = event => {
        if (event.key === 'Escape') window.drawerEscapePrevented = event.defaultPrevented;
      };
      window.addEventListener('keydown', window.drawerEscapeProbe)`);
    await escape();
    assert.equal(await evaluate('window.drawerEscapePrevented'), true, 'every purpose consumes Escape');
    await evaluate(`window.removeEventListener('keydown', window.drawerEscapeProbe)`);
    if (purpose === 'required') {
      await frames();
      assert.equal(await evaluate(`${inspector}.dataset.open`), 'true', 'required non-modal ignores Escape');
      const exit = closeButton(inspector);
      assert.equal(await evaluate(`(() => {
        const rect = ${exit}.getBoundingClientRect();
        return rect.width > 0 && rect.height > 0 && getComputedStyle(${exit}).visibility === 'visible';
      })()`), true, 'consumer supplies a visible exit');
      await launch(exit);
    }
    await waitFor(`${inspector}.dataset.open === 'false' && !${inspector}.matches(':popover-open')`);
  }
  await evaluate(`${inspector}.dataset.purpose = 'info'`);

  const modal = surface('Edit details');
  const modalLauncher = button('Open modal drawer');
  const required = surface('Confirm details');
  const requiredLauncher = button('Open required drawer', modal);
  // Compare the actual hasScrim recipes, including their visible Close exits.
  for (const [panel, launcher, isModal] of [[modal, modalLauncher, true], [inspector, inspectorLauncher, false]]) {
    await launch(launcher);
    await waitFor(`${panel}.dataset.open === 'true'`);
    await settled(panel);
    assert.equal(await evaluate(`${panel}.matches(':modal')`), isModal);
    await evaluate(`${pageAction}.focus()`);
    assert.equal(await evaluate(`document.activeElement === ${pageAction}`), !isModal, 'only the modal traps page focus');
    await clickAt(await pointOf(closeButton(panel)));
    await waitFor(`${panel}.dataset.open === 'false' && !${panel}.matches(':modal, :popover-open') && document.activeElement === ${launcher}`);
  }
  await launch(modalLauncher);
  await settled(modal);
  await clickAt({x: 20, y: 140});
  await waitFor(`!${modal}.open && document.activeElement === ${modalLauncher}`);
  assert.equal(await evaluate(`${modal}.dataset.open`), 'false', 'the modal hasScrim recipe dismisses from a scrim press');

  // Stretch transitions so presses can be delivered deterministically while exiting/entering.
  await evaluate(`window.slowDrawer = document.createElement('style');
    slowDrawer.textContent = '@media (prefers-reduced-motion: no-preference) { dialog.astryx-drawer { transition-duration: 60s !important; } }';
    document.head.append(slowDrawer)`);
  const finish = async surface => {
    await waitFor(motion(surface));
    await evaluate(`${motion(surface)}.finish()`);
  };
  await launch(modalLauncher);
  await finish(modal);
  await launch(requiredLauncher);
  await finish(required);
  const alertTree = await send('Accessibility.getFullAXTree');
  assert.ok(alertTree.nodes.some(node => !node.ignored && node.role?.value === 'alertdialog' && node.name?.value === 'Confirm details'));
  await escape();
  await clickAt({x: 20, y: 140});
  await frames();
  assert.equal(await evaluate(`${required}.dataset.open === 'true' && ${modal}.dataset.open === 'true'`), true);
  const retained = `${required}.querySelector('.astryx-layout-content').textContent`;
  const selectedContent = await evaluate(retained);
  await evaluate(`window.drawerRetainedBody = ${required}.querySelector('.astryx-layout-content')`);
  assert.equal(await evaluate(`${modal}.contains(${required}) || ${required}.contains(${modal})`), false, 'stacked Drawers are siblings, not nested');
  await launch(closeButton(required));
  await waitFor(`${required}.dataset.open === 'false' && ${required}.matches(':modal')`);
  assert.equal(await evaluate(retained), selectedContent, 'selected content remains mounted in the exit');
  assert.equal(await evaluate(`drawerRetainedBody.isConnected && drawerRetainedBody === ${required}.querySelector('.astryx-layout-content')`), true, 'the selected body node is retained, not recreated, during exit');
  await evaluate('delete window.drawerRetainedBody');
  await escape();
  await frames();
  assert.equal(await evaluate(`${modal}.dataset.open`), 'true', 'Escape cannot fall through an exiting drawer');
  await finish(required);
  await waitFor(`!${required}.open && document.activeElement === ${requiredLauncher}`);
  await escape();
  await finish(modal);
  await waitFor(`!${modal}.open && document.activeElement === ${modalLauncher}`);

  // Reversing an exit under a newer sibling renews both paint and dismissal order.
  await launch(modalLauncher);
  await finish(modal);
  await escape();
  await waitFor(`${modal}.dataset.open === 'false' && ${motion(modal)}`);
  await evaluate(`${motion(modal)}.pause(); ${motion(modal)}.currentTime = 30000`);
  await launch(requiredLauncher);
  await finish(required);
  await evaluate(`${modalLauncher}.click()`);
  await waitFor(`${modal}.dataset.open === 'true' && ${modal}.contains(document.activeElement)`);
  await finish(modal);
  assert.equal(await evaluate(`${modal}.contains(document.elementFromPoint(innerWidth - 20, 140))`), true);
  await escape();
  await finish(modal);
  await waitFor(`!${modal}.open && ${required}.open`);
  await launch(closeButton(required));
  await finish(required);
  await waitFor(`!${required}.open`);

  await viewport(420, 800);
  await send('Emulation.setTouchEmulationEnabled', {enabled: true, maxTouchPoints: 1});
  await waitFor("matchMedia('(pointer: coarse)').matches");
  const touch = (type, point) => send('Input.dispatchTouchEvent', {
    type, touchPoints: point ? [{...point, id: 1}] : [],
  });
  const tap = async point => {
    await touch('touchStart', point);
    await touch('touchEnd');
  };
  await evaluate(`${inspectorLauncher}.scrollIntoView({block: 'center'});
    window.testPageAction = document.createElement('button');
    testPageAction.textContent = 'Page tap probe';
    testPageAction.style = 'position: fixed; left: 2px; top: 80px; width: 48px; z-index: 1000;';
    testPageAction.onclick = () => window.pageTaps = (window.pageTaps || 0) + 1;
    document.body.append(testPageAction)`);
  await launch(inspectorLauncher);
  await waitFor(`${inspector}.hasAttribute('data-drawer-hold')`);
  await evaluate(`${motion(inspector)}.pause(); ${motion(inspector)}.currentTime = 59000`);
  const inspectorClose = closeButton(inspector);
  const inspectorBody = `${inspector}.querySelector('.astryx-layout-content')`;
  await evaluate(`(() => {
    const filler = document.createElement('div');
    filler.style.height = '250vh';
    ${inspectorBody}.append(filler);
  })()`);
  const panelPoint = {x: 180, y: 410};
  await touch('touchStart', panelPoint);
  await touch('touchMove', {...panelPoint, y: 250});
  await touch('touchEnd');
  assert.equal(await evaluate(`${inspectorBody}.scrollTop`), 0);
  await tap(await pointOf('testPageAction'));
  await waitFor('window.pageTaps === 1');
  const closePoint = await pointOf(inspectorClose);
  await touch('touchStart', closePoint);
  await finish(inspector);
  await waitFor(`!${inspector}.hasAttribute('data-drawer-hold')`);
  await touch('touchEnd');
  await frames();
  assert.equal(await evaluate(`${inspector}.dataset.open`), 'true', 'lifting after entrance does not activate the held press');
  await tap(await pointOf(inspectorClose));
  await finish(inspector);
  await waitFor(`!${inspector}.matches(':popover-open')`);
  await evaluate('testPageAction.remove()');

  await launch(inspectorLauncher);
  await waitFor(`${inspector}.hasAttribute('data-drawer-hold')`);
  await evaluate(`${motion(inspector)}.pause(); ${motion(inspector)}.currentTime = 59000`);
  const mouseClose = await pointOf(inspectorClose);
  // A compatibility MouseEvent does not carry the pointer id. It still
  // belongs to the swallowed press, unlike an AT/keyboard click (detail 0).
  assert.equal(await evaluate(`(() => {
    const target = ${inspectorClose};
    const pointer = {pointerId: 23, pointerType: 'touch', isPrimary: true, bubbles: true, cancelable: true};
    target.dispatchEvent(new PointerEvent('pointerdown', pointer));
    target.dispatchEvent(new PointerEvent('pointerup', pointer));
    return target.dispatchEvent(new MouseEvent('click', {detail: 1, bubbles: true, cancelable: true}));
  })()`), false);
  await clickAt(mouseClose);
  await frames();
  assert.equal(await evaluate(`${inspector}.dataset.open`), 'true', 'no button-free mouse movement since the last touch');
  await mouse('mouseMoved', {...mouseClose, x: mouseClose.x - 2});
  await clickAt(mouseClose);
  await waitFor(`${inspector}.dataset.open === 'false'`);
  await finish(inspector);
  await waitFor(`!${inspector}.matches(':popover-open')`);

  await launch(inspectorLauncher);
  await waitFor(`${inspector}.hasAttribute('data-drawer-hold')`);
  // Reverse near the end of entry so the exit lasts long enough to finish explicitly.
  await evaluate(`${motion(inspector)}.pause(); ${motion(inspector)}.currentTime = 59000;
    ${inspectorClose}.focus({preventScroll: true})`);
  assert.equal(await evaluate(`document.activeElement === ${inspectorClose} &&
    ${inspector}.hasAttribute('data-drawer-hold')`), true, 'Close remains focusable during the input hold');
  await press('Enter', 13);
  await waitFor(`${inspector}.dataset.open === 'false'`);
  await finish(inspector);
  await waitFor(`!${inspector}.matches(':popover-open')`);
  // A detail-zero activation is the DOM contract used by keys/AT; this is
  // synthetic activation evidence, not a claim about spoken output.
  await launch(inspectorLauncher);
  await waitFor(`${inspector}.hasAttribute('data-drawer-hold')`);
  await evaluate(`(() => {
    ${motion(inspector)}.pause(); ${motion(inspector)}.currentTime = 59000;
    const target = ${inspectorClose};
    const pointer = {pointerId: 24, pointerType: 'touch', isPrimary: true, bubbles: true, cancelable: true};
    target.dispatchEvent(new PointerEvent('pointerdown', pointer));
    target.dispatchEvent(new PointerEvent('pointerup', pointer));
    target.dispatchEvent(new MouseEvent('click', {detail: 0, bubbles: true, cancelable: true}));
  })()`);
  await waitFor(`${inspector}.dataset.open === 'false'`);
  await finish(inspector);
  await waitFor(`!${inspector}.matches(':popover-open')`);

  // Once mouse is the last pointer, another press requires no fresh move.
  await launch(inspectorLauncher);
  await waitFor(`${inspector}.hasAttribute('data-drawer-hold')`);
  await evaluate(`${motion(inspector)}.pause(); ${motion(inspector)}.currentTime = 59000`);
  const retainedMousePoint = await pointOf(inspectorClose);
  await mouse('mouseMoved', retainedMousePoint);
  await clickAt(retainedMousePoint);
  await waitFor(`${inspector}.dataset.open === 'false'`);
  await finish(inspector);
  await waitFor(`!${inspector}.matches(':popover-open')`);
  await launch(inspectorLauncher);
  await waitFor(`${inspector}.hasAttribute('data-drawer-hold')`);
  await evaluate(`${motion(inspector)}.pause(); ${motion(inspector)}.currentTime = 59000`);
  await clickAt(await pointOf(inspectorClose));
  await waitFor(`${inspector}.dataset.open === 'false'`);
  await finish(inspector);
  await waitFor(`!${inspector}.matches(':popover-open')`);
  await send('Emulation.setTouchEmulationEnabled', {enabled: false});

  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'reduce'}]});
  // Reduced motion removes both entrance and exit slide (including scrim).
  await launch(modalLauncher);
  await waitFor(`${modal}.matches(':modal')`);
  assert.deepEqual(await evaluate(`[
    getComputedStyle(${modal}).transitionDuration,
    getComputedStyle(${modal}, '::backdrop').transitionDuration,
    ${modal}.getAnimations().length,
    ${modal}.hasAttribute('data-drawer-hold')
  ]`), ['0s', '0s', 0, false], 'reduced-motion entry has no slide, scrim transition or input hold');
  await launch(closeButton(modal));
  await waitFor(`!${modal}.open && document.activeElement === ${modalLauncher}`);
  assert.equal(await evaluate(`${modal}.getAnimations().length`), 0, 'reduced-motion exit has no running slide');
  const widths = surface('Width budget');
  for (const [width, budget, expected] of [
    [1200, '320px', '320'], [1200, '32rem', '32 * parseFloat(getComputedStyle(document.documentElement).fontSize)'],
    [1200, '50%', 'innerWidth / 2'], [420, '32rem', 'innerWidth - 56'], [420, '320px', '320'],
    [420, '50%', 'innerWidth / 2'],
    [640, '32rem', 'Math.min(32 * parseFloat(getComputedStyle(document.documentElement).fontSize), innerWidth - 56)'],
    [641, '32rem', 'Math.min(32 * parseFloat(getComputedStyle(document.documentElement).fontSize), innerWidth)'],
    [320, '320px', 'innerWidth - 56'], [320, '32rem', 'innerWidth - 56'],
    [320, '50%', 'innerWidth / 2'], [420, 'Full-width on mobile (experimental)', 'innerWidth'],
    [640, 'Full-width on mobile (experimental)', 'innerWidth'], [641, 'Full-width on mobile (experimental)', '320'],
  ]) {
    await viewport(width, 800);
    await launch(button(budget));
    await waitFor(`${widths}.open`);
    assert.equal(await evaluate(`${widths}.offsetWidth === ${expected} && !${motion(widths)}`), true, `${width}px, ${budget}`);
    if (budget !== 'Full-width on mobile (experimental)') {
      assert.equal(await evaluate(`${widths}.style.getPropertyValue('--_drawer-width')`), budget, 'selected control lowers its exact width budget');
      assert.equal(await evaluate(`${widths}.querySelector('.astryx-layout-content').textContent.startsWith('Width: ${budget}.')`), true, 'body reflects the selected width rather than stale state');
    }
    await escape();
    await waitFor(`!${widths}.open && document.activeElement === ${button(budget)}`);
  }
  await evaluate('slowDrawer.remove()');

  // Default budget, including both sides of the inclusive pinned breakpoint.
  for (const [width, expected] of [[1200, 400], [640, 400], [420, 364], [320, 264]]) {
    await viewport(width, 800);
    await launch(button('Open start drawer'));
    await waitFor(`${start}.open`);
    assert.equal(await evaluate(`${start}.offsetWidth`), expected, `default budget at ${width}px`);
    await escape();
    await waitFor(`!${start}.open`);
  }

  await viewport(1200, 800);
  await launch(formLauncher);
  await waitFor(`${form}.open`);
  // SSR independently verifies prop-to-token lowering. These overrides exercise
  // the resulting CSS inputs on the real Drawer and its real Layout regions.
  for (const [token, pixels] of [
    ['0', 0], ['0-5', 2], ['1', 4], ['1-5', 6], ['2', 8], ['3', 12],
    ['4', 16], ['5', 20], ['6', 24], ['8', 32], ['10', 40],
  ]) {
    await evaluate(`${form}.style.setProperty('--_drawer-padding', 'var(--spacing-${token})')`);
    assert.deepEqual(await evaluate(`[
      ${form}.querySelector('.astryx-layout-header__inner'), ${body}, ${footer}.firstElementChild
    ].map(node => parseFloat(getComputedStyle(node).paddingInlineStart))`), [pixels, pixels, pixels], `Layout redistributes step ${token}`);
    assert.equal(await evaluate(`(() => {
      const c = ${content(form)};
      const row = ${form}.querySelector('.astryx-drawer-header');
      return Math.abs(row.getBoundingClientRect().left - c.getBoundingClientRect().left - ${pixels}) < 0.1;
    })()`), true, `header is inset once at step ${token}`);
  }
  await evaluate(`${form}.style.removeProperty('--_drawer-padding');
    ${form}.style.setProperty('--astryx-drawer-padding', '12px')`);
  assert.equal(await evaluate(`getComputedStyle(${content(form)}).paddingInlineStart`), '12px', 'omitted prop uses theme padding');
  await evaluate(`${form}.style.removeProperty('--astryx-drawer-padding')`);
  assert.equal(await evaluate(`getComputedStyle(${content(form)}).paddingInlineStart`), '16px', 'unset theme uses spacing 4');

  // Preserve the actual Dioxus nodes; temporary children isolate each bleed
  // contract without introducing production showcase fixtures.
  await evaluate(`window.drawerSavedChildren = document.createDocumentFragment();
    drawerSavedChildren.append(...${content(form)}.childNodes)`);
  for (const safeBottom of [0, 24]) {
    // Requires Chromium's safe-area emulation, not a fake custom-property inset.
    await send('Emulation.setSafeAreaInsetsOverride', {insets: {bottom: safeBottom}});
    for (const pixels of [0, 2, 4, 6, 8, 12, 16, 20, 24, 32, 40]) {
      await evaluate(`${form}.style.setProperty('--_drawer-padding', '${pixels}px')`);
      assert.equal(await evaluate(`parseFloat(getComputedStyle(${content(form)}).paddingBlockEnd)`), pixels + safeBottom, `safe area added at padding ${pixels}, inset ${safeBottom}`);
      assert.equal(await evaluate(`parseFloat(getComputedStyle(${content(form)}).getPropertyValue('--container-padding-block-end'))`), pixels, 'published bleed inset excludes safe area');
      for (const [className, attributes, blockBleed] of [
        ['astryx-section-wrapper', '', true],
        ['astryx-table-scroll-wrapper', '', false],
        ['astryx-divider astryx-divider--full-bleed', 'data-orientation="horizontal"', false],
      ]) {
        const metrics = await evaluate(`(() => {
          const c = ${content(form)};
          c.innerHTML = '<div class="${className}" ${attributes} style="height:20px"></div>';
          const child = c.firstElementChild;
          const rect = child.getBoundingClientRect(), parent = c.getBoundingClientRect();
          const style = getComputedStyle(child);
          return [Math.abs(rect.left - parent.left) < 0.1, Math.abs(rect.right - parent.right) < 0.1,
            parseFloat(style.marginTop), parseFloat(style.marginBottom), parseFloat(getComputedStyle(c).paddingBottom)];
        })()`);
        assert.deepEqual(metrics.slice(0, 2), [true, true], `${className} escapes inline inset ${pixels}`);
        if (blockBleed) {
          // CSS serializes zero margins as 0px, not JavaScript's -0.
          const expectedMargin = 0 - pixels;
          assert.equal(metrics[2], expectedMargin, 'lone Section escapes top');
          assert.equal(metrics[3], expectedMargin, 'lone Section subtracts only container inset at bottom');
          assert.equal(metrics[4] + metrics[3], safeBottom, 'safe area survives Section bleed');
        }
      }
    }
  }
  await send('Emulation.setSafeAreaInsetsOverride', {insets: {}});
  await evaluate(`${content(form)}.replaceChildren(drawerSavedChildren);
    delete window.drawerSavedChildren; ${form}.style.removeProperty('--_drawer-padding')`);
  await escape();
  await waitFor(`!${form}.open && document.activeElement === ${formLauncher}`);
  assert.deepEqual(exceptions, []);
  console.log('Drawer: placement, sizing, focus, scrim, sibling ordering, footer pinning, touch/hybrid input, and reduced motion passed');
});
