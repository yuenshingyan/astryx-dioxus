import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Named template contracts at 476a3153417dbf75c565f7df05b0784e94ddd59e.
// These are interaction/DOM assertions, not evidence of raster parity.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8321'});
  await waitFor("document.querySelector('#text-input-examples #project-search')");
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  await evaluate(`window.textInputPattern = name => {
    const heading = [...document.querySelectorAll('#text-input-examples h3')]
      .find(node => node.textContent === 'TextInput — ' + name);
    if (!heading) throw new Error('Missing TextInput pattern: ' + name);
    return heading.nextElementSibling;
  }`);
  const controls = name => `window.textInputPattern(${JSON.stringify(name)}).querySelectorAll('input')`;
  const control = (name, index) => `${controls(name)}[${index}]`;
  const edit = async (expression, text) => {
    await evaluate(`${expression}.focus(); ${expression}.select()`);
    await send('Input.insertText', {text});
    await waitFor(`${expression}.value === ${JSON.stringify(text)}`);
    assert.ok(await evaluate(`document.activeElement === ${expression}`));
  };
  const values = name => evaluate(`[...${controls(name)}].map(input =>
    [input.labels[0].textContent, input.type, input.value, input.placeholder])`);

  assert.deepEqual(await values('Icon'), [
    ['Full name', 'text', '', 'Sarah Chen'],
    ['Email', 'email', '', 'sarah@company.com'],
    ['Password', 'password', '', 'Enter your password'],
  ]);
  const iconPaths = await evaluate(`[...${controls('Icon')}].map(input => {
    const icon = input.parentElement.querySelector('.astryx-text-input__icon');
    if (icon?.getAttribute('aria-hidden') !== 'true') return null;
    if (!(icon.compareDocumentPosition(input) & Node.DOCUMENT_POSITION_FOLLOWING)) return null;
    return icon.querySelector('svg path')?.getAttribute('d');
  })`);
  assert.ok(iconPaths.every(path => typeof path === 'string' && path.length > 0));
  assert.equal(new Set(iconPaths).size, 3, 'user/mail/lock hints have distinct artwork');
  for (const [index, text] of ['Ada Lovelace', 'ada@example.com', 'private-password'].entries()) {
    await edit(control('Icon', index), text);
  }
  assert.deepEqual(await evaluate(`[...${controls('Icon')}].map(input => input.value)`),
    ['Ada Lovelace', 'ada@example.com', 'private-password']);

  // The pinned Search TSX omits both type and isLabelHidden, despite its metadata.
  assert.deepEqual(await values('Search'), [
    ['Search field', 'text', '', 'Search projects…'],
    ['Search field with value', 'text', 'design systems', 'Filter…'],
  ]);
  for (let index = 0; index < 2; index++) {
    const input = control('Search', index);
    assert.ok(await evaluate(`(() => {
      const input = ${input}, label = input.labels[0], style = getComputedStyle(label);
      return !input.closest('[data-label-hidden]') && style.display !== 'none' &&
        style.visibility === 'visible' && label.getBoundingClientRect().height > 0 &&
        Boolean(input.parentElement.querySelector('.astryx-text-input__icon[aria-hidden="true"] svg'));
    })()`));
    const clear = `${input}.parentElement.querySelector('.astryx-input-clear-button')`;
    assert.equal(await evaluate(`Boolean(${clear})`), index === 1);
    if (index === 0) await edit(input, 'release notes');
    assert.equal(await evaluate(`${clear}.getAttribute('aria-label')`),
      index === 0 ? 'Clear Search field' : 'Clear Search field with value');
    // Chromium needs the carriage-return text to perform native Enter activation,
    // as in the shared InputClearButton suite; key/code alone only dispatches keydown.
    await evaluate(`${clear}.focus()`);
    assert.ok(await evaluate(`document.activeElement === ${clear}`));
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13, text: '\r'});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13});
    await waitFor(`${input}.value === '' && !${clear} && document.activeElement === ${input}`);
  }

  assert.deepEqual(await values('Sizes'), [
    ['Small', 'text', '', 'Enter a value'],
    ['Medium', 'text', '', 'Enter a value'],
    ['Large', 'text', '', 'Enter a value'],
  ]);
  assert.deepEqual(await evaluate(`[...${controls('Sizes')}].map(input => input.parentElement.dataset.size)`),
    ['sm', 'md', 'lg']);
  const heights = await evaluate(`[...${controls('Sizes')}].map(input => input.parentElement.getBoundingClientRect().height)`);
  assert.ok(heights[0] > 0 && heights[0] < heights[1] && heights[1] < heights[2],
    'sm/md/lg render at increasing control heights (not a visual comparison)');
  for (let index = 0; index < 3; index++) await edit(control('Sizes', index), `Size ${index}`);
  assert.deepEqual(await evaluate(`[...${controls('Sizes')}].map(input => input.value)`),
    ['Size 0', 'Size 1', 'Size 2']);

  assert.deepEqual(await values('States'), [
    ['Error message', 'text', 'sarah@', 'Enter a value'],
    ['Warning message', 'text', 'sarah_chen', 'Enter a value'],
    ['Success message', 'text', 'https://sarahchen.dev', 'Enter a value'],
    ['Status without message', 'text', 'test', 'Enter a value'],
    ['Disabled field', 'text', '', 'Enter a value'],
    ['Loading field', 'text', 'sarahc', ''],
  ]);
  for (const [index, severity, message] of [
    [0, 'error', 'Please enter a valid email address.'],
    [1, 'warning', 'This username is already taken — try adding a number.'],
    [2, 'success', 'URL is valid and reachable.'],
    [3, 'error', null],
  ]) {
    const input = control('States', index);
    assert.deepEqual(await evaluate(`(() => {
      const input = ${input}, wrapper = input.parentElement;
      const id = input.getAttribute('aria-describedby');
      return [wrapper.dataset.status, input.getAttribute('aria-invalid'),
        id ? document.getElementById(id)?.textContent : null,
        Boolean(wrapper.querySelector('.astryx-text-input__status-icon[aria-hidden="true"]'))];
    })()`), [severity, severity === 'error' ? 'true' : null, message, true]);
    await edit(input, `Edited ${severity} ${index}`);
  }
  assert.deepEqual(await evaluate(`[...${controls('States')}].slice(0, 4).map(input => input.value)`),
    ['Edited error 0', 'Edited warning 1', 'Edited success 2', 'Edited error 3']);
  const disabled = control('States', 4);
  await evaluate(`${disabled}.focus()`);
  await send('Input.insertText', {text: 'blocked'});
  assert.deepEqual(await evaluate(`[${disabled}.value, ${disabled}.readOnly, ${disabled}.disabled,
    ${disabled}.getAttribute('aria-disabled')]`), ['', true, false, 'true']);
  const loading = control('States', 5);
  assert.equal(await evaluate(`${loading}.getAttribute('aria-busy')`), 'true');
  assert.ok(await evaluate(`${loading}.parentElement.querySelector('.astryx-spinner[aria-hidden="true"]') !== null`));
  assert.deepEqual(exceptions, []);
  console.log('TextInput closure: Icon, Search, Sizes and States template contracts passed');
});
