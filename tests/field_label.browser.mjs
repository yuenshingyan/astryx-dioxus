import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8146'});
  await send('Page.bringToFront');
  // Keep native keyboard input on the showcase target.
  await waitFor(`document.hasFocus() && !!document.getElementById('field-label-phone-description')`);
  assert.deepEqual(await evaluate(`['basic', 'showcase'].map(name => {
    const stack = document.getElementById('field-label-' + name);
    return [stack.children.length, stack.querySelectorAll('input').length,
      getComputedStyle(stack).flexDirection,
      getComputedStyle(stack).rowGap === getComputedStyle(stack).getPropertyValue('--spacing-4').trim()
        || getComputedStyle(stack).rowGap === '16px'];
  })`), [[2, 0, 'column', true], [4, 0, 'column', true]]);
  assert.deepEqual(await evaluate(`[
    ...document.querySelectorAll('#field-label-examples h3')
  ].map(heading => heading.textContent)`), ['FieldLabel — Basic', 'FieldLabel', 'Connected controls']);
  assert.deepEqual(await evaluate(`(() => {
    const disabled = document.querySelector('label[for="field-label-disabled"]');
    const enabled = document.querySelector('label[for="field-label-showcase-email"]');
    const probe = document.createElement('span');
    probe.style.color = 'var(--color-text-disabled)';
    disabled.append(probe);
    const color = getComputedStyle(probe).color;
    probe.remove();
    return [getComputedStyle(disabled).cursor, getComputedStyle(enabled).cursor,
      getComputedStyle(disabled).color === color, getComputedStyle(enabled).color !== color];
  })()`), ['default', 'pointer', true, true]);
  await evaluate(`document.getElementById('field-label-phone-description').click()`);
  assert.equal(await evaluate(`document.activeElement.id`), 'field-label-phone');
  await evaluate(`document.querySelector('#field-label-digest-description a').click()`);
  assert.equal(await evaluate(`document.getElementById('field-label-digest').checked`), false);
  await evaluate(`document.getElementById('field-label-digest-description').click()`);
  assert.equal(await evaluate(`document.getElementById('field-label-digest').checked`), true);
  await evaluate(`document.getElementById('field-label-group-description').click()`);
  assert.equal(await evaluate(`document.getElementById('field-label-digest').checked`), true);
  const toggleDescription = `document.getElementById('field-label-toggle-description').click()`;
  const digestDescription = `document.getElementById('field-label-digest-description')`;
  await evaluate(toggleDescription);
  await waitFor(`!${digestDescription}`);
  await evaluate(toggleDescription);
  await waitFor(`!!${digestDescription}`);
  await evaluate(`${digestDescription}.click()`);
  assert.equal(await evaluate(`document.getElementById('field-label-digest').checked`), false);
  assert.deepEqual(await evaluate(`(() => {
    const label = document.querySelector('label[for="field-label-search"]');
    const group = document.getElementById('field-label-notifications');
    const description = document.getElementById('field-label-search-description');
    return [getComputedStyle(description.parentElement).display, getComputedStyle(label.parentElement).display,
      getComputedStyle(label).position, getComputedStyle(description).position,
      label.control.id, label.textContent.trim(), group.tagName, group.textContent.includes('Optional')];
  })()`), ['contents', 'contents', 'absolute', 'absolute', 'field-label-search', 'Search', 'SPAN', true]);
  const helpFor = id => `document.querySelector('label[for="field-label-${id}"] + button')`;
  const phoneHelp = helpFor('phone');
  const digestHelp = helpFor('digest');
  const hiddenHelp = helpFor('search');
  for (const [trigger, name] of [[helpFor('api-key'), 'API key'], [phoneHelp, 'Phone number'],
    [digestHelp, 'Digest'], [hiddenHelp, 'Search']]) {
    await waitFor(`!!document[Symbol.for('astryx.dioxus.button.runtime')]?.records.get(${trigger})`);
    assert.equal(await evaluate(`${trigger}.getAttribute('aria-label')`), `About ${name}`);
  }
  const {nodes: helpNodes} = await send('Accessibility.getFullAXTree');
  for (const name of ['API key', 'Phone number', 'Digest', 'Search']) {
    assert.ok(helpNodes.some(node => !node.ignored && node.role?.value === 'button'
      && node.name?.value === `About ${name}`), `exposed help button About ${name}`);
  }
  const search = `document.getElementById('field-label-search')`;
  const hiddenStack = `document.getElementById('field-label-hidden-stack')`;
  assert.ok(await evaluate(`(() => {
    const stack = ${hiddenStack}.getBoundingClientRect();
    const input = ${search}.getBoundingClientRect();
    return stack.height === input.height && stack.top === input.top
      && [${search}.labels[0], document.getElementById('field-label-search-description'), ${hiddenHelp}]
        .every(el => getComputedStyle(el).clip === 'rect(0px, 0px, 0px, 0px)');
  })()`), 'the hidden label, description and resting help take no slot in the gapped stack');

  // Track transient focus and activation, not just the final focused element and checked state.
  await evaluate(`(() => {
    document.activeElement.blur();
    window.fieldLabelControlEvents = [];
    for (const id of ['field-label-phone', 'field-label-digest', 'field-label-search']) {
      const control = document.getElementById(id);
      for (const type of ['focus', 'click', 'input', 'change']) {
        control.addEventListener(type, () => window.fieldLabelControlEvents.push(id + ':' + type));
      }
    }
  })()`);
  const assertControlsUntouched = async () => {
    assert.deepEqual(await evaluate('window.fieldLabelControlEvents'), []);
    assert.equal(await evaluate(`document.getElementById('field-label-digest').checked`), false);
  };
  const tooltip = trigger => `document.getElementById(${trigger}.getAttribute('aria-describedby'))`;
  const isOpen = trigger => `!!${tooltip(trigger)}?.matches(':popover-open')`;
  const expanded = trigger => `${trigger}.getAttribute('aria-expanded') === 'true'`;
  const controlsTip = trigger => `${trigger}.getAttribute('aria-controls') === ${tooltip(trigger)}?.id`;
  const preview = trigger => waitFor(`${isOpen(trigger)} && !(${expanded(trigger)}) && ${controlsTip(trigger)}`);
  const pinned = trigger => waitFor(`${isOpen(trigger)} && ${expanded(trigger)} && ${controlsTip(trigger)}`);
  const closed = trigger => waitFor(`!(${isOpen(trigger)}) && !(${expanded(trigger)}) && !${trigger}.hasAttribute('aria-controls')`);
  const point = target => evaluate(`(() => {
    const el = ${target};
    el.scrollIntoView({block: 'center'});
    const r = el.getBoundingClientRect();
    return {x: r.x + r.width / 2, y: r.y + r.height / 2};
  })()`);
  const key = async (key, code, windowsVirtualKeyCode) => {
    const text = key === 'Enter' ? '\r' : key === ' ' ? ' ' : undefined;
    const event = {key, code, windowsVirtualKeyCode};
    await send('Input.dispatchKeyEvent', text
      ? {type: 'keyDown', ...event, text}
      : {type: 'rawKeyDown', ...event});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', ...event});
  };
  const focusByKeyboard = async trigger => {
    // Sequential Tab can skip buttons depending on platform keyboard settings.
    // Transfer focus from a scratch text input on a real key event, preserving
    // :focus-visible without changing the help button or focusing its control.
    assert.ok(await evaluate(`(() => {
      const start = document.createElement('input');
      start.style.cssText = 'position:fixed;top:0;left:0;opacity:0';
      start.addEventListener('keydown', event => {
        if (!event.isTrusted || event.key !== 'ArrowRight') return;
        event.preventDefault();
        ${trigger}.focus();
        start.remove();
      });
      document.body.append(start);
      start.focus({preventScroll: true});
      return document.hasFocus() && document.activeElement === start;
    })()`), 'the keyboard start has focus');
    await key('ArrowRight', 'ArrowRight', 39);
    assert.ok(await evaluate(`document.activeElement === ${trigger}
      && ${trigger}.tabIndex === 0 && ${trigger}.matches(':focus-visible')`),
    'the help button receives keyboard-visible focus and has its native tab stop');
  };
  const p = await point(phoneHelp);
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...p});
  await preview(phoneHelp);
  assert.equal(await evaluate(`${tooltip(phoneHelp)}.textContent`), 'Use a number where we can reach you');
  await assertControlsUntouched();
  for (const type of ['mousePressed', 'mouseReleased']) {
    await send('Input.dispatchMouseEvent', {type, ...p, button: 'left', buttons: type === 'mousePressed' ? 1 : 0, clickCount: 1});
  }
  await pinned(phoneHelp);
  await assertControlsUntouched();
  await key('Escape', 'Escape', 27);
  await closed(phoneHelp);

  await focusByKeyboard(digestHelp);
  await preview(digestHelp);
  assert.equal(await evaluate(`${tooltip(digestHelp)}.textContent`), 'One email a week');
  await assertControlsUntouched();
  await key('Enter', 'Enter', 13);
  await pinned(digestHelp);
  await assertControlsUntouched();
  await key('Escape', 'Escape', 27);
  await closed(digestHelp);
  await key(' ', 'Space', 32);
  await pinned(digestHelp);
  await assertControlsUntouched();
  await key(' ', 'Space', 32);
  await closed(digestHelp);
  await assertControlsUntouched();

  await send('Emulation.setTouchEmulationEnabled', {enabled: true, maxTouchPoints: 1});
  const touchPoint = await point(digestHelp);
  await send('Input.dispatchTouchEvent', {type: 'touchStart', touchPoints: [{...touchPoint, id: 1}]});
  await send('Input.dispatchTouchEvent', {type: 'touchEnd', touchPoints: []});
  await pinned(digestHelp);
  await assertControlsUntouched();
  await send('Emulation.setTouchEmulationEnabled', {enabled: false});
  await key('Escape', 'Escape', 27);
  await closed(digestHelp);

  await focusByKeyboard(hiddenHelp);
  await preview(hiddenHelp);
  assert.ok(await evaluate(`(() => {
    const style = getComputedStyle(${hiddenHelp});
    const box = ${hiddenHelp}.getBoundingClientRect();
    return style.position === 'relative' && style.clip === 'auto' && box.height > 0
      && box.bottom < ${search}.getBoundingClientRect().top;
  })()`), 'keyboard focus reveals the help in flow above the input');
  await assertControlsUntouched();
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.name?.value === 'Search' && node.description?.value === 'Search the catalog'));
  assert.ok(nodes.some(node => !node.ignored && node.name?.value.startsWith('Phone number')
    && !node.name.value.includes('Include country code') && node.description?.value === 'Include country code for international numbers'));
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'group' && node.name?.value.includes('Notifications')));
  assert.deepEqual(exceptions, []);
  console.log('FieldLabel: native association, hidden name and description, optionality, safe description activation, and independent help passed');
});
