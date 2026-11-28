import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8318'});
  const input = id => `document.getElementById('${id}')`;
  const dark = input('dark-mode-switch');
  const premium = input('premium-switch');
  const managed = input('managed-switch');
  await waitFor(`${dark}?.role === 'switch'`);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  const center = `${dark}.parentElement.querySelector('.astryx-switch-thumb').getBoundingClientRect().x`;
  const off = await evaluate(center);
  await evaluate(`${dark}.focus()`);
  await send('Input.dispatchKeyEvent', {type:'keyDown', key:' ', code:'Space', windowsVirtualKeyCode:32, text:' '});
  await send('Input.dispatchKeyEvent', {type:'keyUp', key:' ', code:'Space', windowsVirtualKeyCode:32});
  await waitFor(`${dark}.checked && ${dark}.dataset.checked === 'true'`);
  assert.ok(await evaluate(center) < off, 'RTL on thumb moves left');
  const {nodes} = await send('Accessibility.getFullAXTree');
  const darkNode = nodes.find(node => !node.ignored && node.role?.value === 'switch' && node.name?.value === 'Dark mode');
  assert.equal(darkNode?.description?.value, 'Switch to a darker color scheme.');
  assert.equal(darkNode?.properties.find(p => p.name === 'checked')?.value.value, 'true');
  await evaluate(`${premium}.focus(); ${premium}.click(); ${managed}.click()`);
  await waitFor(`!${managed}.checked`);
  assert.deepEqual(await evaluate(`[${premium}.checked, document.activeElement === ${premium}, Array.from(new FormData(document.getElementById('switch-form')))]`), [true, true, []]);
  const backup = input('backup-switch');
  const pressSpace = async () => {
    await send('Input.dispatchKeyEvent', {type:'keyDown', key:' ', code:'Space', windowsVirtualKeyCode:32, text:' '});
    await send('Input.dispatchKeyEvent', {type:'keyUp', key:' ', code:'Space', windowsVirtualKeyCode:32});
  };
  const loadingToggle = "document.getElementById('finish-switch-loading')";
  await evaluate(`${loadingToggle}.click()`);
  await waitFor(`${backup}.getAttribute('aria-busy') === 'true'`);
  await waitFor("document.querySelector('[data-astryx-live-region=polite]')?.textContent === 'Loading'");
  assert.ok(await evaluate(`${backup}.parentElement.querySelector('.astryx-switch-thumb .astryx-spinner') !== null`));
  await evaluate(`${backup}.focus(); ${backup}.click()`);
  await pressSpace();
  assert.ok(await evaluate(`${backup}.checked && ${backup}.dataset.checked === 'true' && document.activeElement === ${backup}`));
  await evaluate(`${loadingToggle}.click()`);
  await waitFor(`!${backup}.hasAttribute('aria-busy') && !${backup}.parentElement.querySelector('.astryx-spinner')`);
  await pressSpace();
  await waitFor(`!${backup}.checked && ${backup}.dataset.checked === 'false'`);
  const hover = async selector => {
    const target = `document.querySelector(${JSON.stringify(selector)})`;
    const {x, y} = await evaluate(`(() => {
      ${target}.scrollIntoView({block: 'nearest', inline: 'nearest'});
      const {left, top, width, height} = ${target}.getBoundingClientRect();
      return {x: left + width / 2, y: top + height / 2};
    })()`);
    await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x, y});
    await waitFor(`${target}.matches(':hover')`);
    return {x, y};
  };
  const trackColor = target => evaluate(`getComputedStyle(${target}.nextElementSibling).backgroundColor`);
  const expectedTint = (target, fill, percentage) => evaluate(`(() => {
    const track = ${target}.nextElementSibling;
    const sample = document.createElement('span');
    sample.style.backgroundColor = 'color-mix(in srgb, var(${fill}), var(--color-tint-hover) ${percentage}%)';
    track.append(sample);
    const color = getComputedStyle(sample).backgroundColor;
    sample.remove();
    return color;
  })()`);
  assert.ok(await evaluate("matchMedia('(hover: hover) and (forced-colors: none)').matches"));
  await hover('#switch-examples h2');
  const offColor = await trackColor(managed);
  const onColor = await trackColor(dark);
  const disabledColor = await trackColor(premium);
  await hover('label[for="managed-switch"]');
  assert.notEqual(await trackColor(managed), offColor);
  assert.equal(await trackColor(managed), await expectedTint(managed, '--color-background-gray', 5));
  await hover('label[for="dark-mode-switch"]');
  assert.equal(await trackColor(managed), offColor, 'tint clears when leaving the row');
  assert.notEqual(await trackColor(dark), onColor);
  assert.equal(await trackColor(dark), await expectedTint(dark, '--color-accent', 15));
  await hover('label[for="premium-switch"]');
  assert.equal(await trackColor(premium), disabledColor, 'disabled row has no hover tint');

  const pressOpacity = target => `[
    getComputedStyle(${target}.nextElementSibling, '::before').opacity,
    getComputedStyle(${target}.nextElementSibling.firstElementChild, '::before').opacity
  ]`;
  const mouse = (type, point) => send('Input.dispatchMouseEvent', {type, ...point, button: 'left', clickCount: 1});
  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'reduce'}]});
  const labelPoint = await hover('label[for="managed-switch"]');
  await evaluate(`${managed}.addEventListener('change', event => {
    event.target.dataset.testChanges = Number(event.target.dataset.testChanges || 0) + 1;
  })`);
  await mouse('mousePressed', labelPoint);
  assert.deepEqual(await evaluate(pressOpacity(managed)), ['1', '1'], 'press paints both the track and thumb');
  assert.ok(await evaluate(`!${managed}.checked && !${managed}.dataset.testChanges`), 'pointerdown is only feedback');
  await mouse('mouseReleased', labelPoint);
  await waitFor(`${managed}.dataset.testChanges === '1' && !${managed}.checked`);
  assert.deepEqual(await evaluate(pressOpacity(managed)), ['0', '0'], 'release clears immediately with reduced motion');

  const disabledPoint = await hover('label[for="premium-switch"]');
  await mouse('mousePressed', disabledPoint);
  assert.deepEqual(await evaluate(pressOpacity(premium)), ['0', '0'], 'disabled switches do not paint a press');
  await mouse('mouseReleased', disabledPoint);

  await send('Emulation.setEmulatedMedia', {features: [{name: 'forced-colors', value: 'active'}]});
  await waitFor("matchMedia('(forced-colors: active)').matches");
  await hover('#switch-examples h2');
  const forcedOff = await trackColor(managed);
  const forcedOn = await trackColor(dark);
  assert.notEqual(forcedOff, forcedOn, 'forced-colors tracks distinguish off from on');
  await hover('label[for="managed-switch"]');
  assert.equal(await trackColor(managed), forcedOff);
  await hover('label[for="dark-mode-switch"]');
  assert.equal(await trackColor(dark), forcedOn);

  assert.deepEqual(exceptions, []);
  console.log('Switch: native activation, controlled rollback, disabled form behavior, loading announcement, AX, RTL, hover, and press passed');
});
