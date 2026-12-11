import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8161'});
  await send('Page.bringToFront');
  await waitFor(`document.hasFocus() && !!document.getElementById('input-group-time-control')`);
  assert.deepEqual(await evaluate(`Array.from(document.querySelectorAll('#input-group-examples h3'), h => h.textContent)`),
    ['InputGroup — Basic', 'InputGroup', 'Button addon and status']);
  assert.deepEqual(await evaluate(`['basic', 'showcase-price', 'showcase-url'].map(name => {
    const row = document.getElementById('input-group-' + name);
    const input = row.querySelector('input');
    input.focus();
    return [Array.from(row.children, child => child === input ? child.placeholder : child.textContent.trim()),
      row.dataset.size, input.offsetHeight === row.offsetHeight, getComputedStyle(input).zIndex];
  })`), [[['$', '0.00', 'USD'], 'md', true, '2'], [['$', '0.00'], 'md', true, '2'],
    [['https://', 'example', '.com'], 'md', true, '2']]);
  // These are native-input adaptations, not proof of grouped TextInput parity.
  for (const [id, value, name] of [
    ['basic', '123.45', 'Price Amount in US dollars'],
    ['showcase-price', '67.89', 'Price Amount in US dollars'],
    ['showcase-url', 'astronomy', 'Website URL'],
  ]) {
    const row = `document.getElementById('input-group-${id}')`;
    await evaluate(`${row}.querySelector('input').focus()`);
    await send('Input.insertText', {text: value});
    assert.deepEqual(await evaluate(`(() => {
      const row = ${row};
      const input = row.querySelector('input');
      const cells = [...row.children].filter(child => child !== input);
      return [input.value, input.getAttribute('aria-label'), row.querySelectorAll('input').length,
        cells.every(cell => cell.tagName === 'DIV' && cell.hasAttribute('data-astryx-input-group-item')
          && !cell.hasAttribute('role') && !cell.hasAttribute('tabindex')),
        cells.map(cell => cell.textContent.trim())];
    })()`), [value, name, 1, true, id === 'basic' ? ['$', 'USD']
      : id === 'showcase-price' ? ['$'] : ['https://', '.com']]);
  }
  assert.deepEqual(await evaluate(`['basic', 'showcase-price', 'showcase-url'].map(id =>
    document.querySelector('#input-group-' + id + ' input').value)`), ['123.45', '67.89', 'astronomy']);

  const search = `document.getElementById('input-group-probe')`;
  const input = `${search}.querySelector('[role="combobox"]')`;
  const addon = `document.getElementById('input-group-addon')`;
  const help = `${search}.parentElement.querySelector('button[aria-label="About Search"]')`;
  const key = async (key, code, windowsVirtualKeyCode, text) => {
    const event = {key, code, windowsVirtualKeyCode};
    await send('Input.dispatchKeyEvent', text
      ? {type: 'keyDown', ...event, text}
      : {type: 'rawKeyDown', ...event});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', ...event});
  };
  const enter = () => key('Enter', 'Enter', 13, '\r');
  const focusByKeyboard = async target => {
    // Transfer keyboard focus without relying on platform Tab settings for buttons.
    assert.ok(await evaluate(`(() => {
      const start = document.getElementById('input-group-showcase-url').querySelector('input');
      start.addEventListener('keydown', event => {
        if (event.isTrusted && event.key === 'ArrowRight') {
          event.preventDefault();
          ${target}.focus();
        }
      }, {once: true});
      start.focus();
      return document.activeElement === start;
    })()`));
    await key('ArrowRight', 'ArrowRight', 39);
    assert.ok(await evaluate(`document.activeElement === ${target} && ${target}.matches(':focus-visible')`));
  };

  assert.deepEqual(await evaluate(`(() => {
    const row = ${search};
    const control = row.querySelector('.astryx-typeahead__control');
    const prefix = control.previousElementSibling;
    const button = ${addon};
    const style = getComputedStyle(control);
    const refs = row.getAttribute('aria-describedby').split(' ').map(id => document.getElementById(id));
    return [row.dataset.size, row.dataset.status, row.offsetHeight, control.offsetHeight, button.offsetHeight,
      style.borderStartStartRadius, style.borderStartEndRadius, getComputedStyle(button).borderStartStartRadius,
      getComputedStyle(row).borderBlockStartWidth, !control.hasAttribute('data-status'),
      Math.round(prefix.getBoundingClientRect().right - control.getBoundingClientRect().left),
      ...refs.map(node => node.textContent.trim()), refs[1].getBoundingClientRect().top >= row.getBoundingClientRect().bottom];
  })()`), ['sm', 'warning', 28, 28, 28, '0px', '0px', '0px', '0px', true, 1,
    'Search your workspace', 'Results may be incomplete', true]);

  await waitFor(`!!document[Symbol.for('astryx.dioxus.button.runtime')]?.records.get(${help})`);
  await focusByKeyboard(help);
  const tip = `document.getElementById(${help}.getAttribute('aria-describedby'))`;
  await waitFor(`${tip}?.matches(':popover-open')`);
  assert.equal(await evaluate(`${tip}.textContent.trim()`), 'Only workspace projects are included.');
  await key('Escape', 'Escape', 27);
  await waitFor(`!${tip}?.matches(':popover-open')`);

  await evaluate(`${input}.focus()`);
  await waitFor(`${input}.getAttribute('aria-expanded') === 'true'`);
  assert.equal(await evaluate(`getComputedStyle(${search}.querySelector('.astryx-typeahead__control')).zIndex`), '2');
  await waitFor(`${search}.querySelector('[role="option"]')?.textContent.includes('Design')`);
  await evaluate(`${search}.querySelector('[role="option"]').click()`);
  await waitFor(`${input}.getAttribute('aria-expanded') === 'false' && ${input}.value === 'Design'`);
  await focusByKeyboard(addon);
  assert.equal(await evaluate(`getComputedStyle(${addon}).zIndex`), '2');
  assert.ok(await evaluate(`(() => {
    const button = ${addon};
    const style = getComputedStyle(button);
    const neighbors = [...${search}.children].filter(node => node !== button
      && !node.matches('[popover], template, dialog'));
    return neighbors.length >= 2
      && neighbors.every(node => (Number.parseInt(getComputedStyle(node).zIndex, 10) || 0) < Number(style.zIndex))
      && style.outlineStyle !== 'none' && Number.parseFloat(style.outlineWidth) > 0
      && style.outlineColor !== 'rgba(0, 0, 0, 0)';
  })()`), 'Keyboard-focused Button is above every adjacent member and has a nontransparent outline; not a pixel-parity assertion');
  await enter();
  await waitFor(`document.querySelector('#input-group-examples p[role="status"]')?.textContent === 'Selected project: Design'`);

  assert.deepEqual(await evaluate(`(() => {
    const row = document.getElementById('input-group-time');
    const control = row.querySelector('.astryx-time-input__entry');
    const [prefix] = row.children;
    const suffix = document.createElement('span');
    suffix.className = 'astryx-input-group-text';
    suffix.textContent = 'UTC';
    const markers = [document.createElement('template'), document.createElement('dialog'), document.createElement('div')];
    markers[2].setAttribute('popover', 'manual');
    row.append(...markers);
    try {
      document.getElementById('input-group-time-control').focus();
      const style = getComputedStyle(control);
      const outerRadius = getComputedStyle(prefix).borderStartStartRadius;
      const layout = {
        groupSize: row.dataset.size,
        controlSize: control.dataset.size,
        groupHeight: row.offsetHeight,
        controlHeight: control.offsetHeight,
        prefixOverlap: Math.round(prefix.getBoundingClientRect().right - control.getBoundingClientRect().left),
        joinedStart: style.borderStartStartRadius === '0px' && style.borderEndStartRadius === '0px',
        roundedEnd: outerRadius !== '0px' && style.borderStartEndRadius === outerRadius
          && style.borderEndEndRadius === outerRadius,
        focusedLayer: style.zIndex,
      };
      // A visible follower still joins the control, even with layer markers after it.
      row.insertBefore(suffix, markers[0]);
      return {...layout, joinedEnd: style.borderStartEndRadius === '0px' && style.borderEndEndRadius === '0px'};
    } finally {
      suffix.remove();
      markers.forEach(marker => marker.remove());
    }
  })()`), {
    groupSize: 'sm', controlSize: 'lg', groupHeight: 28, controlHeight: 28, prefixOverlap: 1,
    joinedStart: true, roundedEnd: true, focusedLayer: '2', joinedEnd: true,
  });

  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'group' && node.name?.value === 'Search'
    && node.description?.value.includes('Results may be incomplete')));
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'textbox' && node.name?.value === 'Website URL'));
  assert.deepEqual(exceptions, []);
  console.log('InputGroup: named rows, independent label help, focus stacking, joined geometry, and action activation passed');
});
