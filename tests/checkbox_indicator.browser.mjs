import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8122'});
  await waitFor('!!document.getElementById("ci-star-pending")');
  const actual = await evaluate(`['unchecked','checked','mixed','disabled','replacement'].map(id => {
    const root = document.getElementById('ci-'+id), css = getComputedStyle(root);
    const marks = [...root.children].filter(mark => getComputedStyle(mark).display !== 'none');
    return [css.width, css.height, css.opacity, root.getAttribute('aria-hidden'), marks.map(mark => {
      const box = mark.getBoundingClientRect(); return [box.width,box.height];
    })];
  })`);
  assert.deepEqual(actual, [
    ['24px','24px','1','true',[]], ['24px','24px','1','true',[[14,14]]],
    ['20px','20px','1','true',[[10,2]]], ['24px','24px','0.5','true',[]], ['24px','24px','1','true',[]],
  ]);
  assert.equal(await evaluate('document.getElementById("ci-replacement").textContent.trim()'), '…');
  assert.deepEqual(await evaluate(`['ci-pending', 'ci-star-pending'].map(id => {
    const root = document.getElementById(id);
    return [root.getAttribute('aria-hidden'), root.querySelectorAll('.astryx-checkbox-indicator-check, .astryx-checkbox-indicator-dash').length,
      root.querySelector('.astryx-spinner[data-shade="inherit"]') !== null, root.textContent.includes('★')];
  })`), [['true', 0, true, false], ['true', 0, true, false]]);
  assert.equal(await evaluate('document.getElementById("ci-star").textContent.trim()'), '★');

  await waitFor(`!![...document.styleSheets].some(sheet => [...sheet.cssRules].some(rule => rule.selectorText === '[data-astryx-theme="ci-brand"] .astryx-checkbox-indicator'))`);
  await evaluate('document.getElementById("ci-brand-checked").scrollIntoView({block:"center"})');
  await waitFor(`getComputedStyle(document.getElementById('ci-brand-checked')).backgroundColor !== 'rgba(0, 0, 0, 0)'`);
  const brand = await evaluate(`['unchecked', 'checked', 'disabled'].map(state => {
    const css = getComputedStyle(document.getElementById('ci-brand-' + state));
    return {width: css.borderTopWidth, radius: css.borderTopLeftRadius, fill: css.backgroundColor};
  })`);
  for (const mark of brand) {
    assert.equal(mark.width, '2px');
    assert.ok(parseFloat(mark.radius) >= 12);
  }
  assert.notEqual(brand[1].fill, brand[0].fill);
  assert.notEqual(brand[1].fill, brand[2].fill);
  const hostedCheckboxes = await evaluate(`['ci-brand-owner', 'ci-brand-disabled-owner'].map(id => {
    const css = getComputedStyle(document.getElementById(id).nextElementSibling);
    return {width: css.borderTopWidth, radius: css.borderTopLeftRadius, fill: css.backgroundColor};
  })`);
  assert.deepEqual(hostedCheckboxes, brand.slice(1));
  assert.deepEqual(await evaluate(`(() => {
    const group = document.getElementById('ci-brand-radio');
    return [...group.querySelectorAll('.astryx-radio-indicator')].map(box => {
      const dot = box.querySelector('.astryx-radio-indicator-dot');
      return [getComputedStyle(box).borderTopWidth, dot ? getComputedStyle(dot).borderTopLeftRadius : null];
    });
  })()`), [['2px', '2px'], ['2px', null]]);

  const owner = `document.getElementById('ci-native-owner')`;
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  await evaluate(`${owner}.focus()`);
  assert.equal(await evaluate(`${owner} === document.activeElement && ${owner}.labels[0].textContent.trim() === 'Show completed tasks'`), true);
  assert.equal(await evaluate(`getComputedStyle(${owner}.nextElementSibling).outlineStyle`), 'solid');
  // Exercise the host's CSS contract independently of theme installation.
  assert.deepEqual(await evaluate(`(() => {
    const builtin = ${owner}.nextElementSibling;
    const replacement = document.getElementById('ci-star').cloneNode(true);
    replacement.removeAttribute('id');
    replacement.style.borderRadius = '50%';
    builtin.replaceWith(replacement);
    try {
      const css = getComputedStyle(replacement);
      return [css.outlineStyle, css.borderTopLeftRadius, css.pointerEvents,
        getComputedStyle(replacement.firstElementChild).outlineStyle,
        getComputedStyle(${owner}.parentElement).outlineStyle,
        replacement.getAttribute('aria-hidden'), ${owner} === document.activeElement];
    } finally {
      replacement.replaceWith(builtin);
    }
  })()`), ['solid', '50%', 'none', 'none', 'none', 'true', true]);
  for (const type of ['keyDown', 'keyUp']) {
    await send('Input.dispatchKeyEvent', {type, key: ' ', code: 'Space', windowsVirtualKeyCode: 32});
  }
  await waitFor(`${owner}.checked && ${owner}.nextElementSibling.dataset.checked === 'checked'`);
  await send('Emulation.setEmulatedMedia', {features: [{name:'prefers-reduced-motion', value:'reduce'}]});
  const paint = id => evaluate(`getComputedStyle(document.getElementById('${id}')).backgroundColor`);
  assert.equal(await evaluate(`getComputedStyle(document.getElementById('ci-checked')).transitionDuration`), '0s');

  const control = `${owner}.parentElement`;
  const ownerPaint = `getComputedStyle(${owner}.nextElementSibling).backgroundColor`;
  const pressPaint = `getComputedStyle(${control}, '::after').content`;
  const ownerBaseline = await evaluate(ownerPaint);
  assert.equal(await evaluate(`${control}.parentElement.hasAttribute('data-astryx-indicator-scope')`), true);
  assert.equal(await evaluate(`document.getElementById('ci-brand-disabled-owner').parentElement.parentElement.hasAttribute('data-astryx-indicator-scope')`), false);
  assert.equal(await evaluate('matchMedia("(pointer: fine)").matches'), true);
  const labelPoint = await evaluate(`(() => {
    const label = ${owner}.labels[0];
    label.scrollIntoView({block: 'center'});
    const rect = label.getBoundingClientRect();
    return {x: rect.left + rect.width / 2, y: rect.top + rect.height / 2};
  })()`);
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...labelPoint});
  await waitFor(`${ownerPaint} !== ${JSON.stringify(ownerBaseline)}`);
  assert.equal(await evaluate(pressPaint), 'none');
  await send('Input.dispatchMouseEvent', {type: 'mousePressed', button: 'left', buttons: 1, clickCount: 1, ...labelPoint});
  assert.equal(await evaluate(pressPaint), '""');
  assert.notEqual(await evaluate(`getComputedStyle(${control}, '::after').backgroundColor`), 'rgba(0, 0, 0, 0)');
  await send('Input.dispatchMouseEvent', {type: 'mouseReleased', button: 'left', buttons: 0, clickCount: 1, ...labelPoint});
  await waitFor(`!${owner}.checked && !${owner}.nextElementSibling.hasAttribute('data-checked')`);
  assert.equal(await evaluate(pressPaint), 'none');
  await evaluate(`${owner}.blur()`);
  assert.equal(await evaluate(`getComputedStyle(${owner}.nextElementSibling).outlineStyle`), 'none');

  const baseline = await paint('ci-checked');
  assert.equal(await evaluate('matchMedia("(hover:hover)").matches'), true);
  const point = await evaluate(`(() => {const item=document.getElementById('ci-checked');item.scrollIntoView({block:'center'});const r=item.getBoundingClientRect();return {x:r.x+10,y:r.y+10};})()`);
  await send('Input.dispatchMouseEvent', {type:'mouseMoved', ...point});
  await waitFor(`getComputedStyle(document.getElementById('ci-checked')).backgroundColor !== ${JSON.stringify(baseline)}`);
  await evaluate(`document.getElementById('checkbox-indicator-scope').removeAttribute('data-astryx-indicator-scope')`);
  assert.equal(await paint('ci-checked'), baseline);
  await send('Emulation.setEmulatedMedia', {features: [{name:'forced-colors', value:'active'}]});
  for (const [id, selector, property] of [['ci-checked','svg','color'],['ci-mixed','.astryx-checkbox-indicator-dash','backgroundColor']]) {
    assert.equal(await evaluate(`(() => {const box=document.getElementById('${id}');return getComputedStyle(box).backgroundColor !== getComputedStyle(box.querySelector('${selector}')).${property};})()`), true, id);
  }
  console.log('CheckboxIndicator: state geometry, cross-host restyle, native focus/activation, replacement-root outline, hover/press, reduced motion and forced colors passed');
});
