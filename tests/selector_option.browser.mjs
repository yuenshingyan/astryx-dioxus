import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8202'});
  await waitFor(`document.querySelectorAll('#selector-option-descriptions > .astryx-selector-option').length === 3`);
  assert.deepEqual(await evaluate(`(() => {
    const [plain, stacked, inline] = document.querySelectorAll('#selector-option-descriptions > .astryx-selector-option');
    const css = getComputedStyle(inline);
    const desc = inline.querySelector('.astryx-item__description');
    const label = inline.querySelector('.astryx-item__label');
    return [css.paddingBlockStart, css.paddingInlineEnd, css.borderRadius, css.minWidth,
      inline.hasAttribute('tabindex'), stacked.offsetHeight > plain.offsetHeight,
      label.clientWidth === label.scrollWidth, desc.clientWidth < desc.scrollWidth,
      getComputedStyle(desc).textOverflow, inline.querySelector('.astryx-item__end').textContent];
  })()`), ['0px', '0px', '0px', '0px', false, true, true, true, 'ellipsis', 'Default']);
  const near = (actual, expected) => assert.ok(Math.abs(actual - expected) < 1, `${actual} vs ${expected}`);
  await waitFor(`document.querySelectorAll('#selector-visibility-layouts .astryx-rich-selector__trigger').length === 4`);
  const [plain, stacked, inline, grouped] = await evaluate(`Array.from(
    document.querySelectorAll('#selector-visibility-layouts .astryx-rich-selector__trigger'), trigger => {
      const option = trigger.querySelector('.astryx-selector-option');
      const description = option.querySelector('.astryx-item__description');
      return {
        height: trigger.getBoundingClientRect().height,
        minHeight: parseFloat(getComputedStyle(trigger).minHeight),
        layout: option.dataset.layout,
        lineHeight: description && parseFloat(getComputedStyle(description).lineHeight),
        direction: getComputedStyle(option.querySelector('.astryx-item__content')).flexDirection,
        groupHeight: trigger.closest('.astryx-input-group')?.getBoundingClientRect().height ?? null,
        hasEllipsis: description?.scrollWidth > description?.clientWidth && getComputedStyle(description).textOverflow === 'ellipsis',
      };
    }
  )`);
  near(plain.height, plain.minHeight);
  near(stacked.height - plain.height, stacked.lineHeight);
  near(inline.height, plain.height);
  near(grouped.height, grouped.groupHeight);
  assert.deepEqual([stacked.layout, inline.layout, grouped.layout], ['stacked', 'inline', 'inline']);
  assert.deepEqual([stacked.direction, inline.direction, grouped.direction], ['column', 'row', 'row']);
  assert.ok(grouped.hasEllipsis);

  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  const press = async (key, code) => {
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key, code: key, windowsVirtualKeyCode: code});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key, code: key, windowsVirtualKeyCode: code});
  };
  for (const [example, expectedRows, hasIcon] of [
    ['basic', [
      ['Admin', 'Full access to all resources'],
      ['Editor', 'Can edit and publish content'],
      ['Viewer', 'Read-only access'],
    ], false],
    ['showcase', [
      ['Admin', 'Full access to all resources'],
      ['Editor', 'Can edit and publish content'],
      ['Viewer', 'Read-only access'],
      ['Billing', 'Manage plans and payments'],
    ], true],
  ]) {
    const trigger = `document.querySelector('#selector-option-${example} [role=combobox]')`;
    const value = `${trigger}.querySelector('.astryx-rich-selector__value')`;
    const list = `document.getElementById(${trigger}.getAttribute('aria-controls'))`;
    await waitFor(`${trigger} && ${value}.textContent === 'Editor'`);
    await evaluate(`${trigger}.focus()`);
    await press('ArrowDown', 40);
    await waitFor(`${list}.closest(':popover-open') !== null`);
    const rows = await evaluate(`Array.from(${list}.querySelectorAll('[role=option]'), row => {
      const content = row.querySelector('.astryx-selector-option');
      return [content.querySelector('.astryx-item__label').textContent,
        content.querySelector('.astryx-item__description').textContent,
        Boolean(content.querySelector('.astryx-item__start .astryx-icon[data-size=sm][aria-hidden=true] svg')),
        row.getAttribute('aria-selected'), content.hasAttribute('tabindex')];
    })`);
    assert.deepEqual(rows, expectedRows.map(([label, description]) =>
      [label, description, hasIcon, String(label === 'Editor'), false]));
    await press('ArrowDown', 40);
    await waitFor(`document.getElementById(${trigger}.getAttribute('aria-activedescendant'))?.textContent.includes('Viewer')`);
    await press('Enter', 13);
    await waitFor(`${trigger}.getAttribute('aria-expanded') === 'false' && ${value}.textContent === 'Viewer'`);
    assert.ok(await evaluate(`document.activeElement === ${trigger}`));
  }
  // Disabled/selected state lives on the Selector row, never the render_option helper.
  const ownerTrigger = `document.querySelector('#selector-option-ownership [role=combobox]')`;
  const ownerValue = `${ownerTrigger}.querySelector('.astryx-rich-selector__value')`;
  const ownerList = `document.getElementById(${ownerTrigger}.getAttribute('aria-controls'))`;
  await evaluate(`${ownerTrigger}.focus()`);
  await press('ArrowDown', 40);
  await waitFor(`${ownerList}.closest(':popover-open') !== null`);
  assert.deepEqual(await evaluate(`Array.from(${ownerList}.querySelectorAll('[role=option]'), row => {
    const helper = row.querySelector('.astryx-selector-option');
    return [row.getAttribute('aria-disabled'), row.getAttribute('aria-selected'),
      helper.hasAttribute('aria-disabled'), helper.hasAttribute('aria-selected'),
      helper.hasAttribute('role'), helper.hasAttribute('tabindex')];
  })`), [
    ['true', 'false', false, false, false, false],
    [null, 'true', false, false, false, false],
    [null, 'false', false, false, false, false],
  ]);
  // Clicking the disabled helper bubbles to the owning row, which rejects selection.
  await evaluate(`${ownerList}.querySelector('[aria-disabled=true] .astryx-selector-option').click()`);
  await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
  assert.equal(await evaluate(`${ownerValue}.textContent`), 'Editor');
  assert.equal(await evaluate(`${ownerTrigger}.getAttribute('aria-expanded')`), 'true');
  await press('Home', 36);
  await waitFor(`document.getElementById(${ownerTrigger}.getAttribute('aria-activedescendant'))?.textContent.includes('Editor')`);
  assert.equal(await evaluate(`document.getElementById(${ownerTrigger}.getAttribute('aria-activedescendant')).getAttribute('aria-disabled')`), null,
    'Home must skip the disabled Admin row');
  await evaluate(`${ownerList}.querySelectorAll('[role=option]')[2].querySelector('.astryx-selector-option').click()`);
  await waitFor(`${ownerTrigger}.getAttribute('aria-expanded') === 'false' && ${ownerValue}.textContent === 'Viewer'`);
  assert.ok(await evaluate(`document.activeElement === ${ownerTrigger}`));
  assert.deepEqual(exceptions, []);
  console.log('SelectorOption: slots, trigger layouts, Basic/showcase selection and owning-row disabled interaction passed');
});
