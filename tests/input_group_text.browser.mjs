import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8158'});
  await send('Page.bringToFront');
  await waitFor(`document.hasFocus() && !!document.getElementById('input-group-text-weight')`);
  await evaluate('document.fonts.ready.then(() => true)');
  assert.deepEqual(await evaluate(`(() => {
    const [prefix, input, suffix] = document.getElementById('input-group-text-rtl').children;
    const a = getComputedStyle(prefix);
    const b = getComputedStyle(suffix);
    input.focus();
    return [a.direction, getComputedStyle(suffix.firstElementChild).direction,
      a.borderTopRightRadius, a.borderTopLeftRadius, b.borderTopRightRadius, b.borderTopLeftRadius,
      b.marginInlineStart, Math.round(input.getBoundingClientRect().right - prefix.getBoundingClientRect().left),
      prefix.tabIndex, document.activeElement === input];
  })()`), ['rtl', 'ltr', '10px', '0px', '0px', '10px', '-1px', 1, -1, true]);
  assert.deepEqual(await evaluate(`(() => {
    const row = document.getElementById('input-group-text-rtl-url');
    const [prefix, input, suffix] = row.children;
    return [getComputedStyle(row.parentElement.closest('[dir="rtl"]')).direction, getComputedStyle(input).direction,
      prefix.getBoundingClientRect().left < input.getBoundingClientRect().left,
      input.getBoundingClientRect().left < suffix.getBoundingClientRect().left,
      prefix.textContent + input.placeholder + suffix.textContent];
  })()`), ['rtl', 'ltr', true, true, 'https://example.com']);
  const protocolRow = `document.getElementById('input-group-text-rtl-protocol')`;
  const mixedRow = `document.getElementById('input-group-text-mixed')`;
  assert.deepEqual(await evaluate(`(() => {
    // DOM textContent cannot detect visual reordering of punctuation.
    function readsLeftToRight(element) {
      const text = document.createTreeWalker(element, NodeFilter.SHOW_TEXT).nextNode();
      const range = document.createRange();
      const centers = Array.from(text.data, (_, index) => {
        range.setStart(text, index);
        range.setEnd(text, index + 1);
        const {left, right} = range.getBoundingClientRect();
        return (left + right) / 2;
      });
      return centers.every((x, i) => i === 0 || x > centers[i - 1]);
    }
    const [prefix, input, suffix] = ${protocolRow}.children;
    const rich = ${mixedRow}.firstElementChild.firstElementChild;
    const isolated = rich.querySelector('bdi');
    const arabic = document.createRange();
    arabic.selectNodeContents(rich.firstChild);
    return {
      rtlRow: [prefix, input, suffix].every(cell => getComputedStyle(cell).direction === 'rtl'),
      mirrored: prefix.offsetLeft > input.offsetLeft && input.offsetLeft > suffix.offsetLeft,
      protocol: prefix.textContent === 'https://' && readsLeftToRight(prefix),
      domain: suffix.textContent === '.com' && readsLeftToRight(suffix),
      richOrder: getComputedStyle(rich).direction === 'rtl'
        && arabic.getBoundingClientRect().right > isolated.getBoundingClientRect().right
        && isolated.textContent === '+3 seats' && readsLeftToRight(isolated),
    };
  })()`), {rtlRow: true, mirrored: true, protocol: true, domain: true, richOrder: true});

  for (const row of [protocolRow, mixedRow]) {
    assert.ok(await evaluate(`(() => {
      const row = ${row};
      const cells = [...row.querySelectorAll('[data-astryx-input-group-item]')];
      const widths = cells.map(cell => cell.getBoundingClientRect().width);
      // Deliberately make the row too narrow even for the widest addon.
      row.style.inlineSize = Math.floor(Math.max(...widths) / 2) + 'px';
      try {
        return row.getBoundingClientRect().width < Math.max(...widths) &&
          cells.every((cell, index) => {
            const style = getComputedStyle(cell);
            const width = cell.getBoundingClientRect().width;
            const walker = document.createTreeWalker(cell, NodeFilter.SHOW_TEXT);
            const range = document.createRange();
            const rects = [];
            for (let text = walker.nextNode(); text; text = walker.nextNode()) {
              range.selectNodeContents(text);
              rects.push(...range.getClientRects());
            }
            // Different scripts can have different font metrics on the same line.
            const singleLine = rects.length > 0
              && Math.max(...rects.map(rect => rect.top)) < Math.min(...rects.map(rect => rect.bottom));
            return style.whiteSpace === 'nowrap' && style.flexShrink === '0'
              && Math.abs(width - widths[index]) < 0.25 && singleLine;
          });
      } finally {
        row.style.removeProperty('inline-size');
      }
    })()`), `${row}: static addons neither wrap nor shrink under width pressure`);
  }

  await evaluate(`document.querySelector('#input-group-text-rtl-url input').focus()`);
  for (const id of ['input-group-text-rtl-protocol', 'input-group-text-rtl']) {
    const tab = {key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9};
    await send('Input.dispatchKeyEvent', {type: 'rawKeyDown', ...tab});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', ...tab});
    assert.ok(await evaluate(`document.activeElement === document.querySelector('#${id} input')`),
      `Tab skips the static addons before ${id}`);
  }

  assert.deepEqual(await evaluate(`(() => {
    const row = document.getElementById('input-group-probe');
    const addon = document.getElementById('input-group-addon');
    const text = row.firstElementChild;
    return {
      actionIsDirectButton: addon instanceof HTMLButtonElement && addon.parentElement === row
        && !addon.classList.contains('astryx-input-group-text'),
      textIsStatic: text instanceof HTMLDivElement && text.matches('.astryx-input-group-text')
        && !text.hasAttribute('role') && !text.hasAttribute('tabindex') && text.tabIndex === -1
        && text.childElementCount === 1 && text.firstElementChild.matches('span[dir="ltr"]')
        && text.textContent === 'Project',
    };
  })()`), {actionIsDirectButton: true, textIsStatic: true});

  const {nodes} = await send('Accessibility.getFullAXTree');
  const byId = new Map(nodes.map(node => [node.nodeId, node]));
  const group = nodes.find(node => !node.ignored && node.role?.value === 'group'
    && node.name?.value === 'الموقع الإلكتروني');
  assert.ok(group, 'RTL protocol group is exposed to accessibility APIs');
  function textAndControl(node) {
    const role = node.role?.value;
    if (!node.ignored && (role === 'textbox' || role === 'StaticText')) {
      return [[role, node.name?.value]];
    }
    return (node.childIds ?? []).map(id => byId.get(id)).filter(Boolean).flatMap(textAndControl);
  }
  assert.deepEqual(textAndControl(group), [
    ['StaticText', 'https://'], ['textbox', 'اسم نطاق الموقع'], ['StaticText', '.com'],
  ]);
  assert.deepEqual(exceptions, []);
  console.log('InputGroupText: width pressure, RTL character positions, keyboard stops, separate action, and AX text order passed');
});
