import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8209'});
  const group = `document.getElementById('size-radio-group')`;
  await waitFor(`${group}?.querySelectorAll('input').length === 3`);
  assert.deepEqual(await evaluate(`['notification-radio-group','size-radio-group'].map(id => {
    const style = getComputedStyle(document.getElementById(id));
    return [style.flexDirection, style.gap];
  })`), [['column','8px'], ['row','20px']]);
  assert.deepEqual(await evaluate(`(() => {
    const section = id => document.getElementById('radio-list-' + id);
    const radios = root => [...root.querySelectorAll('input[type=radio]')];
    return [radios(document.getElementById('notification-radio-group')).map(radio => [radio.value, radio.checked]),
      radios(section('horizontal-layout')).map(radio => [radio.value, radio.checked]),
      [...section('pricing-tier').querySelectorAll('.astryx-item__end')].map(end => end.textContent.trim())];
  })()`), [
    [['email', false], ['sms', false], ['push', false]],
    [['sm', false], ['md', true], ['lg', false]],
    ['$0/mo', '$9/mo', 'Custom'],
  ]);
  const horizontal = `document.querySelector('#radio-list-horizontal-layout [role=radiogroup]')`;
  assert.deepEqual(await evaluate(`(() => {
    const group = ${horizontal};
    const radios = [...group.querySelectorAll('input[type=radio]')];
    const rows = radios.map(radio => radio.closest('.astryx-radio-list-item'));
    const boxes = rows.map(row => row.getBoundingClientRect());
    const css = getComputedStyle(group);
    return [document.querySelector('#radio-list-horizontal-layout h3').textContent,
      document.getElementById(group.getAttribute('aria-labelledby')).textContent,
      css.flexDirection, css.gap, radios.map(radio => radio.name),
      rows.map(row => row.querySelector('.astryx-item__label').textContent),
      boxes.every(box => Math.abs(box.top - boxes[0].top) < 1),
      boxes.slice(1).every((box, index) => Math.abs(box.left - boxes[index].right - 20) < 1)];
  })()`), ['RadioList — Horizontal Layout', 'Size', 'row', '20px',
    Array(3).fill(await evaluate(`${horizontal}.querySelector('input').name`)),
    ['Small', 'Medium', 'Large'], true, true], 'pinned compact-row content and actual row geometry');
  assert.ok(await evaluate(`${horizontal}.querySelector('input').name.length > 0`));
  assert.notEqual(await evaluate(`${horizontal}.querySelector('input').name`),
    await evaluate(`document.getElementById('notification-radio-group').querySelector('input').name`));
  for (const value of ['sm', 'lg', 'md']) {
    await evaluate(`${horizontal}.querySelector('input[value=${value}]').click()`);
    await waitFor(`${horizontal}.querySelector('input:checked')?.value === '${value}' && ${horizontal}.querySelector('input[value=${value}]').dataset.radioChecked === 'true'`);
    assert.equal(await evaluate(`${horizontal}.querySelectorAll('input:checked').length`), 1);
  }
  assert.deepEqual(await evaluate(`(() => {
    const form = ${group}.closest('form');
    return [...new FormData(form).entries()];
  })()`), [['radio-preview-size', 'Medium']], 'explicit htmlName submits exactly the selected native value');
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'radiogroup' && node.name?.value === 'Notification preference' && node.description?.value === 'Choose how you would like to be notified'));
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'radio' && node.name?.value === 'SMS' && node.description?.value === 'Standard messaging rates apply'));
  // Compare each named template's public content and relationships, not just a
  // global text match that could accidentally resolve a different example.
  const templateGroups = [
    `document.querySelector('#radio-list-pricing-tier [role=radiogroup]')`,
    `document.getElementById('notification-radio-group')`,
    `document.querySelector('#radio-list-with-descriptions [role=radiogroup]')`,
  ];
  const notifications = [['email', 'Email'], ['sms', 'SMS'], ['push', 'Push notification']];
  for (const [index, expression] of templateGroups.entries()) {
    assert.deepEqual(await evaluate(`(() => {
      const group = ${expression};
      const text = id => document.getElementById(id)?.textContent.trim() ?? null;
      return [text(group.getAttribute('aria-labelledby')),
        text(group.getAttribute('aria-describedby')),
        [...group.querySelectorAll('input[type=radio]')].map(input => {
          const row = input.closest('.astryx-radio-list-item');
          return [input.value, text(input.getAttribute('aria-labelledby')),
            text(input.getAttribute('aria-describedby')), input.checked, input.disabled,
            row.querySelector('.astryx-item__end')?.textContent.trim() ?? null];
        })];
    })()`), index === 0 ? ['Plan', null, [
      ['free', 'Free', null, false, false, '$0/mo'],
      ['pro', 'Pro', null, false, false, '$9/mo'],
      ['enterprise', 'Enterprise', null, false, false, 'Custom'],
    ]] : ['Notification preference', index === 2 ? 'Choose how you would like to be notified' : null,
      notifications.map(([value, label], item) => [value, label, index === 2 ? [
        'Receive notifications via email', 'Standard messaging rates apply', 'Instant alerts on your device',
      ][item] : null, false, false, null])], 'exact pinned template labels, values, helper references and row-owned end content');
    assert.equal(await evaluate(`new Set([...${expression}.querySelectorAll('input')].map(input => input.name)).size`), 1);
    assert.ok(await evaluate(`${expression}.querySelector('input').name.length > 0`));
  }
  assert.equal(new Set(await evaluate(`[${templateGroups.map(expression => `${expression}.querySelector('input').name`).join(',')}]`)).size, 3,
    'template groups have independent native names');
  for (const [index, expression] of templateGroups.entries()) {
    for (const value of index === 0 ? ['free', 'pro', 'enterprise'] : ['email', 'sms', 'push']) {
      await evaluate(`${expression}.querySelector('input[value=${value}]').click()`);
      await waitFor(`${expression}.querySelector('input:checked')?.value === '${value}' && ${expression}.querySelector('input[value=${value}]').dataset.radioChecked === 'true'`);
      assert.deepEqual(await evaluate(`(() => {
        const group = ${expression};
        return [group.querySelectorAll('input:checked').length,
          [...group.querySelectorAll('.astryx-radio-list-item')].filter(row => row.dataset.selected === 'selected').length];
      })()`), [1, 1], 'native and controlled row selection agree for every template choice');
    }
  }
  const validation = `document.querySelector('#radio-list-with-validation [role=radiogroup]')`;
  assert.deepEqual(await evaluate(`[...${validation}.querySelectorAll('input')].map(input => [input.value, input.required, input.validity.valueMissing, input.checkValidity()])`),
    notifications.map(([value]) => [value, true, true, false]), 'every required radio is invalid while the group is empty');
  assert.ok(await evaluate(`${validation}.matches('[aria-required=true][aria-invalid=true]') && ${validation}.querySelector('input:required') && !${validation}.querySelector('input:checked')`));
  assert.equal(await evaluate(`document.getElementById(${validation}.getAttribute('aria-describedby'))?.textContent.trim()`), 'Please select a notification method');
  await evaluate(`${validation}.querySelector('input[value=sms]').click()`);
  await waitFor(`!${validation}.hasAttribute('aria-invalid') && ${validation}.querySelector('input:checked')?.value === 'sms' && !${validation}.hasAttribute('aria-describedby')`);
  assert.deepEqual(await evaluate(`[...${validation}.querySelectorAll('input')].map(input => [input.required, input.validity.valueMissing, input.checkValidity()])`),
    Array(3).fill([true, false, true]), 'selection clears native invalidity without removing required');
  assert.equal(await evaluate(`document.getElementById('radio-list-with-validation').textContent.includes('Please select a notification method')`), false,
    'the error message is removed after a controlled selection');
  await evaluate(`(() => {
    const [small, medium, large] = ${group}.querySelectorAll('input');
    small.defaultChecked = false;
    medium.defaultChecked = true;
    large.defaultChecked = false;
    ${group}.querySelector('input:checked').focus();
  })()`);
  for (const type of ['keyDown', 'keyUp']) await send('Input.dispatchKeyEvent', {type, key: 'ArrowRight', code: 'ArrowRight', windowsVirtualKeyCode: 39});
  await waitFor(`${group}.querySelectorAll('input')[2].checked && document.activeElement === ${group}.querySelectorAll('input')[2]`);
  assert.equal(await evaluate(`${group}.querySelectorAll('input:checked').length`), 1);
  await waitFor(`${group}.querySelectorAll('input')[2].dataset.radioChecked === 'true'`);
  const updated = await send('Accessibility.getFullAXTree');
  assert.ok(updated.nodes.some(node => !node.ignored && node.role?.value === 'radio' && node.name?.value === 'Large' && node.description?.value === 'Extra room'));
  await evaluate(`${group}.querySelector('input:disabled').click()`);
  assert.equal(await evaluate(`${group}.querySelector('input:checked').value`), 'Large');
  assert.equal(await evaluate(`(() => {
    const group = ${group};
    const form = group.closest('form');
    group.dataset.resetChanges = '0';
    group.addEventListener('change', () => group.dataset.resetChanges++);
    form.reset();
    return new FormData(form).get('radio-preview-size');
  })()`), 'Medium', 'native reset ran before reconciliation');
  await waitFor(`${group}.querySelector('input:checked')?.value === 'Large'`);
  assert.deepEqual(await evaluate(`(() => {
    const group = ${group};
    const selected = group.querySelector('input:checked');
    return [new FormData(group.closest('form')).get('radio-preview-size'), document.activeElement === selected, group.dataset.resetChanges];
  })()`), ['Large', true, '0']);
  const reasonForm = `document.querySelector('#radio-list-disabled-reason form')`;
  const reasonToggle = `document.getElementById('radio-list-toggle-reason')`;
  const selected = `${reasonForm}.querySelector('input[value=team]')`;
  const alternate = `${reasonForm}.querySelector('input[value=business]')`;
  const unavailable = `${reasonForm}.querySelector('input[value=enterprise]')`;
  const tooltip = `${reasonForm}.querySelector('[role=tooltip]')`;
  const checkedPlan = `${reasonForm}.querySelector('input:checked')?.value`;
  const planData = `new FormData(${reasonForm}).get('workspace-plan')`;
  const key = async (key, code, windowsVirtualKeyCode) => {
    for (const type of ['keyDown', 'keyUp']) await send('Input.dispatchKeyEvent', {type, key, code, windowsVirtualKeyCode});
  };
  const point = expression => evaluate(`(() => {
    const target = ${expression};
    target.scrollIntoView({block: 'center'});
    const {x, y, width, height} = target.getBoundingClientRect();
    return {x: x + width / 2, y: y + height / 2};
  })()`);
  assert.deepEqual(await evaluate(`[${selected}.disabled, ${alternate}.getAttribute('aria-disabled'), ${unavailable}.disabled, ${planData}]`), [false, 'true', true, null]);
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...await point(alternate)});
  await waitFor(`${tooltip}?.matches(':popover-open')`);
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...await point(reasonToggle)});
  await waitFor(`!${tooltip}?.matches(':popover-open')`);
  await evaluate(`${reasonToggle}.focus()`);
  await key('Tab', 'Tab', 9);
  await waitFor(`document.activeElement === ${selected} && ${tooltip}?.matches(':popover-open')`);
  const disabledTree = await send('Accessibility.getFullAXTree');
  const business = disabledTree.nodes.find(node => !node.ignored && node.role?.value === 'radio' && node.name?.value === 'Business');
  assert.equal(business?.description?.value, 'For larger teams Only workspace owners can change this plan.');
  assert.ok(business?.properties?.some(prop => prop.name === 'disabled' && prop.value?.value === true));
  await key('ArrowDown', 'ArrowDown', 40);
  assert.equal(await evaluate(checkedPlan), 'team', 'an arrow key cannot change the disabled selection');
  await evaluate(`${alternate}.focus()`);
  await key(' ', 'Space', 32);
  await evaluate(`${alternate}.click(); ${alternate}.closest('.astryx-radio-list-item').querySelector('.astryx-item__label').click()`);
  assert.deepEqual(await evaluate(`[${checkedPlan}, ${planData}]`), ['team', null]);
  await evaluate(`${reasonToggle}.click()`);
  await waitFor(`!${tooltip} && !${alternate}.hasAttribute('aria-disabled')`);
  assert.equal(await evaluate(`document.getElementById(${alternate}.getAttribute('aria-describedby'))?.textContent`), 'For larger teams');
  assert.equal(await evaluate(planData), 'team');
  assert.equal(await evaluate(`${unavailable}.disabled`), true, 'removing group reason does not enable individually disabled items');
  await evaluate(`${alternate}.click()`);
  await waitFor(`${alternate}.dataset.radioChecked === 'true'`);
  assert.equal(await evaluate(planData), 'business');

  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'reduce'}]});
  const section = `document.getElementById('radio-list-horizontal-layout')`;
  const contrast = circle => evaluate(`(() => {
    const circle = ${circle};
    const ctx = document.createElement('canvas').getContext('2d', {willReadFrequently: true});
    const luminance = color => {
      ctx.clearRect(0, 0, 1, 1);
      ctx.fillStyle = color;
      ctx.fillRect(0, 0, 1, 1);
      const [r, g, b] = Array.from(ctx.getImageData(0, 0, 1, 1).data).slice(0, 3).map(byte => {
        const s = byte / 255;
        return s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
      });
      return 0.2126 * r + 0.7152 * g + 0.0722 * b;
    };
    const css = getComputedStyle(circle);
    const dot = circle.firstElementChild;
    const edge = luminance(dot ? css.backgroundColor : css.borderTopColor);
    const ratio = other => (Math.max(edge, other) + 0.05) / (Math.min(edge, other) + 0.05);
    const sample = document.createElement('span');
    circle.append(sample);
    const ratios = {};
    for (const surface of ['body', 'surface', 'card']) {
      sample.style.backgroundColor = 'var(--color-background-' + surface + ')';
      ratios[surface] = ratio(luminance(getComputedStyle(sample).backgroundColor));
    }
    sample.remove();
    if (dot) ratios.dot = ratio(luminance(getComputedStyle(dot).backgroundColor));
    return ratios;
  })()`);
  for (const theme of ['core', 'astryx', 'neutral']) {
    for (const scheme of ['light', 'dark']) {
      await evaluate(`${section}.classList.add('astryx-theme'); ${section}.dataset.astryxTheme = '${theme}'; ${section}.style.colorScheme = '${scheme}'`);
      for (const state of ['unchecked', 'checked']) {
        const isChecked = state === 'checked';
        const input = `${section}.querySelector('input[value=${isChecked ? 'md' : 'sm'}]')`;
        const circle = `${input}.nextElementSibling`;
        const assertContrast = async interaction => {
          for (const [against, ratio] of Object.entries(await contrast(circle))) {
            assert.ok(ratio >= 3, `${theme} ${scheme} ${state} ${interaction} against ${against}: ${ratio.toFixed(2)}:1`);
          }
        };
        const away = await point(`${section}.querySelector('h3')`);
        await send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...away});
        await assertContrast('rest');
        const xy = await point(input);
        await send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...xy});
        await waitFor(`${input}.matches(':hover')`);
        await assertContrast('hover');
        await send('Input.dispatchMouseEvent', {type: 'mousePressed', ...xy, button: 'left', clickCount: 1});
        await waitFor(`${input}.matches(':active')`);
        await assertContrast('press');
        await send('Input.dispatchMouseEvent', {type: 'mouseReleased', ...away, button: 'left', clickCount: 1});
      }
    }
  }
  assert.deepEqual(exceptions, []);
  console.log('RadioList: named examples, native navigation, form reset, disabled reasons, and computed contrast passed');
});
