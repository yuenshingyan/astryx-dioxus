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
  const notification = input('notification-switch');
  const syncSwitch = input('async-switch');
  const track = target => `${target}.nextElementSibling`;
  const thumb = target => `${track(target)}.firstElementChild`;
  const dimensions = target => evaluate(`[${target}.offsetWidth, ${target}.offsetHeight]`);
  await waitFor(`${dark}?.role === 'switch'`);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  assert.deepEqual(await dimensions(track(dark)), [32, 20]);
  assert.deepEqual(await dimensions(track(notification)), [40, 24]);
  // Geometry verifies layout behavior, not pinned paint/visual parity.
  const labelLayout = target => evaluate(`(() => {
    const control = ${target}.parentElement;
    const row = control.parentElement;
    const label = row.querySelector('.astryx-switch-label');
    const c = control.getBoundingClientRect();
    const l = label.getBoundingClientRect();
    const r = row.getBoundingClientRect();
    return {controlLeft: c.left, controlRight: c.right,
      labelLeft: l.left, labelRight: l.right, rowLeft: r.left, rowRight: r.right,
      gap: parseFloat(getComputedStyle(row).columnGap)};
  })()`);
  const hug = await labelLayout(notification);
  assert.ok(Math.abs(hug.labelLeft - hug.controlRight - hug.gap) < 1,
    'default end/hug label follows the track by exactly the shared row gap');
  // Give the description enough intrinsic width so spread has free space to distribute.
  await evaluate(`${dark}.closest('.astryx-switch-field').style.width = '560px'`);
  const spread = await labelLayout(dark);
  assert.ok(Math.abs(spread.labelRight - spread.rowRight) < 1,
    'RTL start/spread label sits at the reading-start edge');
  assert.ok(Math.abs(spread.controlLeft - spread.rowLeft) < 1,
    'RTL start/spread control sits at the opposite edge');
  assert.ok(spread.labelLeft - spread.controlRight > spread.gap,
    'spread consumes the remaining row width rather than hugging');
  await evaluate(`${dark}.closest('.astryx-switch-field').style.width = '280px'`);
  const center = `${thumb(dark)}.getBoundingClientRect().x`;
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
  const reason = `document.getElementById(${premium}.dataset.astryxSwitchOwner + '-tooltip')`;
  await waitFor(`${reason}?.matches(':popover-open')`);
  assert.equal(await evaluate(`${reason}.textContent`), 'This setting requires a Premium plan.');
  await pressSpace();
  assert.ok(await evaluate(`${premium}.checked && document.activeElement === ${premium}`));
  await evaluate(`${premium}.blur()`);
  await waitFor(`!${reason}.matches(':popover-open')`);

  const asyncForm = input('switch-async-form');
  const formData = () => evaluate(`Array.from(new FormData(${asyncForm}))`);
  const accept = input('accept-switch-action');
  const decline = input('decline-switch-action');
  const pending = `${syncSwitch}.getAttribute('aria-busy') === 'true' && !${accept}.disabled`;
  await evaluate(`${input('focus-async-switch')}.click()`);
  await waitFor(`document.activeElement === ${syncSwitch} && ${asyncForm}.dataset.switchHasFocus === 'true'`);
  assert.deepEqual(await formData(), []);
  await pressSpace();
  await waitFor(pending);
  assert.ok(await evaluate(`${syncSwitch}.checked && ${thumb(syncSwitch)}.querySelector('.astryx-spinner') !== null`));
  await pressSpace();
  assert.ok(await evaluate(`${syncSwitch}.checked && document.activeElement === ${syncSwitch}`));
  await evaluate(`${decline}.click()`);
  await waitFor(`!${syncSwitch}.hasAttribute('aria-busy') && !${syncSwitch}.checked`);
  await pressSpace();
  await waitFor(pending);
  await evaluate(`${accept}.click()`);
  await waitFor(`!${syncSwitch}.hasAttribute('aria-busy') && ${syncSwitch}.checked`);
  assert.deepEqual(await formData(), [['sync', 'on']]);
  await evaluate(`${syncSwitch}.blur()`);
  await waitFor(`${asyncForm}.dataset.switchHasFocus === 'false'`);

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
    const visibleSelector = selector.startsWith('label[')
      ? `label.astryx-switch-label${selector.slice('label'.length)}`
      : selector;
    const target = `document.querySelector(${JSON.stringify(visibleSelector)})`;
    const {x, y} = await evaluate(`(() => {
      ${target}.scrollIntoView({block: 'nearest', inline: 'nearest'});
      const {left, top, width, height} = ${target}.getBoundingClientRect();
      return {x: left + width / 2, y: top + height / 2};
    })()`);
    assert.ok(await evaluate(`(() => {
      const {width, height} = ${target}.getBoundingClientRect();
      return width > 0 && height > 0;
    })()`), `hover target must have visible bounds: ${selector}`);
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
  await hover('label.astryx-switch-label[for="managed-switch"]');
  assert.notEqual(await trackColor(managed), offColor);
  assert.equal(await trackColor(managed), await expectedTint(managed, '--_switch-off-fill', 5));
  await hover('label.astryx-switch-label[for="dark-mode-switch"]');
  assert.equal(await trackColor(managed), offColor, 'tint clears when leaving the row');
  assert.notEqual(await trackColor(dark), onColor);
  assert.equal(await trackColor(dark), await expectedTint(dark, '--color-accent', 15));
  await hover('label.astryx-switch-label[for="premium-switch"]');
  assert.equal(await trackColor(premium), disabledColor, 'disabled row has no hover tint');
  await waitFor(`${reason}.matches(':popover-open')`);
  await hover('#switch-examples h2');
  await waitFor(`!${reason}.matches(':popover-open')`);

  const pressOpacity = target => `[
    getComputedStyle(${target}.nextElementSibling, '::before').opacity,
    getComputedStyle(${target}.nextElementSibling.firstElementChild, '::before').opacity
  ]`;
  let isMouseDown = false;
  const mouse = async (type, point) => {
    if (type === 'mousePressed') isMouseDown = true;
    if (type === 'mouseReleased') isMouseDown = false;
    await send('Input.dispatchMouseEvent', {
      type, ...point, button: 'left', buttons: isMouseDown ? 1 : 0, clickCount: 1,
    });
    await evaluate('new Promise(resolve => requestAnimationFrame(() => resolve(true)))');
  };
  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'reduce'}]});
  const labelPoint = await hover('label.astryx-switch-label[for="managed-switch"]');
  await evaluate(`${managed}.addEventListener('change', event => {
    event.target.dataset.testChanges = Number(event.target.dataset.testChanges || 0) + 1;
  })`);
  // Mouse down focuses the native input. Keep it visible too, so the browser's
  // focus scroll cannot move the label out from under the held pointer.
  await evaluate(`${managed}.focus({preventScroll: true})`);
  assert.ok(await evaluate(`document.elementFromPoint(${labelPoint.x}, ${labelPoint.y})?.closest('label.astryx-switch-label')?.htmlFor === 'managed-switch'`),
    'the held pointer must hit the managed switch label');
  await mouse('mousePressed', labelPoint);
  await waitFor(`${managed}.closest('.astryx-switch-field__row').dataset.astryxPress === 'on'`);
  assert.deepEqual(await evaluate(pressOpacity(managed)), ['1', '1'], 'press paints both the track and thumb');
  assert.ok(await evaluate(`!${managed}.checked && !${managed}.dataset.testChanges`), 'pointerdown is only feedback');
  await mouse('mouseReleased', labelPoint);
  await waitFor(`${managed}.dataset.testChanges === '1' && !${managed}.checked`);
  assert.deepEqual(await evaluate(pressOpacity(managed)), ['0', '0'], 'release clears immediately with reduced motion');

  const disabledPoint = await hover('label.astryx-switch-label[for="premium-switch"]');
  await mouse('mousePressed', disabledPoint);
  assert.deepEqual(await evaluate(pressOpacity(premium)), ['0', '0'], 'disabled switches do not paint a press');
  await mouse('mouseReleased', disabledPoint);

  const contrast = target => evaluate(`(() => {
    const track = ${track(target)}, thumb = ${thumb(target)};
    const canvas = document.createElement('canvas');
    const ctx = canvas.getContext('2d', {willReadFrequently: true});
    const paint = (fill, overlay) => {
      ctx.clearRect(0, 0, 1, 1);
      ctx.globalAlpha = 1;
      ctx.fillStyle = fill;
      ctx.fillRect(0, 0, 1, 1);
      if (overlay) {
        ctx.fillStyle = overlay.backgroundColor;
        ctx.globalAlpha = Number(overlay.opacity);
        ctx.fillRect(0, 0, 1, 1);
      }
      const [r, g, b] = [...ctx.getImageData(0, 0, 1, 1).data].slice(0, 3).map(n => {
        const s = n / 255;
        return s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
      });
      return 0.2126 * r + 0.7152 * g + 0.0722 * b;
    };
    const luminance = element => paint(getComputedStyle(element).backgroundColor, getComputedStyle(element, '::before'));
    const trackLum = luminance(track);
    const ratio = other => (Math.max(trackLum, other) + 0.05) / (Math.min(trackLum, other) + 0.05);
    const sample = document.createElement('span');
    track.append(sample);
    const ratios = {thumb: ratio(luminance(thumb))};
    for (const surface of ['body', 'surface', 'card']) {
      sample.style.backgroundColor = 'var(--color-background-' + surface + ')';
      ratios[surface] = ratio(paint(getComputedStyle(sample).backgroundColor));
    }
    sample.remove();
    return ratios;
  })()`);
  const assertContrast = async (target, label) => {
    for (const [against, ratio] of Object.entries(await contrast(target))) {
      assert.ok(ratio >= 3, `${label}: track against ${against} is ${ratio.toFixed(2)}:1`);
    }
  };
  const switchSection = input('switch-examples');
  for (const theme of ['core', 'astryx', 'neutral']) {
    for (const scheme of ['light', 'dark']) {
      await evaluate(`${switchSection}.classList.add('astryx-theme'); ${switchSection}.dataset.astryxTheme = '${theme}'; ${switchSection}.style.colorScheme = '${scheme}'`);
      for (const [target, id, state] of [[managed, 'managed-switch', 'off'], [dark, 'dark-mode-switch', 'on']]) {
        const prefix = `${theme} ${scheme} ${state}`;
        const away = await hover('#switch-examples h2');
        await assertContrast(target, `${prefix} at rest`);
        const point = await hover(`label.astryx-switch-label[for="${id}"]`);
        await assertContrast(target, `${prefix} on hover`);
        await mouse('mousePressed', point);
        await assertContrast(target, `${prefix} pressed while hovered`);
        await send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...away, buttons: 1});
        assert.deepEqual(await evaluate(pressOpacity(target)), ['1', '1']);
        await assertContrast(target, `${prefix} pressed without hover`);
        await mouse('mouseReleased', away);
      }
    }
  }
  await evaluate(`${switchSection}.classList.remove('astryx-theme'); delete ${switchSection}.dataset.astryxTheme; ${switchSection}.style.removeProperty('color-scheme')`);

  await send('Emulation.setEmulatedMedia', {features: [{name: 'forced-colors', value: 'active'}]});
  await waitFor("matchMedia('(forced-colors: active)').matches");
  await hover('#switch-examples h2');
  const forcedOff = await trackColor(managed);
  const forcedOn = await trackColor(dark);
  assert.notEqual(forcedOff, forcedOn, 'forced-colors tracks distinguish off from on');
  await hover('label.astryx-switch-label[for="managed-switch"]');
  assert.equal(await trackColor(managed), forcedOff);
  await hover('label.astryx-switch-label[for="dark-mode-switch"]');
  assert.equal(await trackColor(dark), forcedOn);

  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'reduce'}]});
  const notificationPoint = await hover('#notification-switch');
  await mouse('mousePressed', notificationPoint);
  await mouse('mouseReleased', notificationPoint);
  await waitFor(`!${notification}.checked && ${notification}.dataset.checked === 'false'`);
  assert.ok(await evaluate(`${track(notification)}.getAnimations({subtree: true}).length === 0`), 'reduced-motion mouse change is immediate');

  await send('Emulation.setEmulatedMedia', {features: []});
  await send('Emulation.setTouchEmulationEnabled', {enabled: true, maxTouchPoints: 1});
  await waitFor("matchMedia('(pointer: coarse)').matches");
  const pointOf = target => evaluate(`(() => {
    ${target}.scrollIntoView({block: 'center'});
    const {left, top, width, height} = ${target}.getBoundingClientRect();
    return {x: left + width / 2, y: top + height / 2};
  })()`);
  const touch = (type, point) => send('Input.dispatchTouchEvent', {type, touchPoints: point ? [{...point, id: 1}] : []});
  const origin = await pointOf(notification);
  const thumbTop = `${thumb(notification)}.getBoundingClientRect().top`;
  const atRest = await evaluate(thumbTop);
  const diameter = await dimensions(thumb(notification));
  assert.equal(diameter[0], diameter[1]);
  await touch('touchStart', origin);
  await waitFor(`${thumbTop} < ${atRest} - 1`);
  await touch('touchMove', {...origin, x: origin.x + 20});
  await waitFor(`${notification}.dataset.switchPreview === 'off'`); // Less than the 24px flip distance.
  await touch('touchMove', {...origin, x: origin.x + 28});
  await waitFor(`${notification}.dataset.switchPreview === 'on'`);
  assert.ok(await evaluate(`!${notification}.checked`), 'drag is only a preview');
  assert.deepEqual(await dimensions(thumb(notification)), diameter);
  await touch('touchEnd');
  await waitFor(`${notification}.checked && ${notification}.dataset.checked === 'true' && !${notification}.dataset.switchPreview`);
  assert.deepEqual(await dimensions(thumb(notification)), diameter);

  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'reduce'}]});
  await waitFor("matchMedia('(prefers-reduced-motion: reduce)').matches");
  // Capture fade creation and click origin without depending on frame timing.
  await evaluate(`{
    const checkbox = ${notification};
    const movingThumb = ${thumb(notification)};
    const nativeAnimate = movingThumb.animate;
    movingThumb.animate = function (...args) {
      const animation = nativeAnimate.apply(this, args);
      const effect = animation.effect;
      const opacity = effect.getKeyframes().map(frame => Number(frame.opacity)).filter(Number.isFinite);
      if (effect.target === this && !effect.pseudoElement && effect.getComputedTiming().duration > 0
          && opacity.some(value => value <= .01) && opacity.some(value => value >= .99)) {
        checkbox.dataset.testFade = 'true';
        delete this.animate;
      }
      return animation;
    };
    checkbox.addEventListener('click', event => { if (event.isTrusted) checkbox.dataset.testTrustedClick = 'true'; }, {once: true});
  }`);
  await touch('touchStart', origin);
  await touch('touchEnd');
  await waitFor(`!${notification}.checked && ${notification}.dataset.checked === 'false'`);
  await waitFor(`${notification}.dataset.testFade === 'true'`);
  assert.equal(await evaluate(`${notification}.dataset.testTrustedClick`), 'true', 'tap toggles by native click');

  await pointOf(syncSwitch);
  const syncControl = `${syncSwitch}.parentElement`;
  const inset = side => `parseFloat(${syncControl}.style.getPropertyValue('--astryx-hit-inset-${side}'))`;
  // The existing focus button is 16px below the control, so its midpoint
  // correctly caps that side at 8px. Isolate the full-44px case with more room;
  // keep both the real-layout cap and the original unconstrained assertions.
  assert.equal(await evaluate(`${input('focus-async-switch')}.getBoundingClientRect().top
    - ${syncControl}.getBoundingClientRect().bottom`), 16);
  await waitFor(`${inset('bottom')} === 8`);
  await evaluate(`${input('switch-async-target')}.style.paddingBlockEnd = '24px'`);
  await waitFor(`${inset('top')} === 10 && ${inset('bottom')} === 10 && ${inset('left')} === 2 && ${inset('right')} === 2`);
  const haloCenter = await pointOf(syncSwitch);
  const halo = {...haloCenter, y: haloCenter.y - 20};
  const hitIsLabel = point => `document.elementFromPoint(${point.x}, ${point.y})?.classList.contains('astryx-switch-hit-area')`;
  assert.ok(await evaluate(hitIsLabel(halo)), 'the invisible 44px target extends beyond the track');
  await touch('touchStart', halo);
  await touch('touchEnd');
  await waitFor(pending);
  assert.ok(await evaluate(`!${syncSwitch}.checked`));
  await evaluate(`${decline}.click()`);
  await waitFor(`!${syncSwitch}.hasAttribute('aria-busy') && ${syncSwitch}.checked`);
  await evaluate(`{
    const neighbor = document.createElement('button');
    const rect = ${syncControl}.getBoundingClientRect();
    neighbor.id = 'switch-test-neighbor';
    neighbor.style.cssText = 'position:fixed; margin:0; z-index:1;';
    Object.assign(neighbor.style, {left: rect.left + 'px', bottom: (innerHeight - rect.top + 8) + 'px', width: rect.width + 'px'});
    ${input('switch-async-target')}.append(neighbor);
  }`);
  await waitFor(`${inset('top')} === 4`);
  assert.ok(await evaluate(hitIsLabel({...haloCenter, y: haloCenter.y - 15})));
  assert.ok(!await evaluate(hitIsLabel(halo)), 'the band stops at the 8px gap midpoint');
  await evaluate(`${input('switch-test-neighbor')}.remove()`);
  await evaluate(`${input('switch-async-target')}.style.removeProperty('padding-block-end')`);
  await send('Emulation.setTouchEmulationEnabled', {enabled: false});

  const blurPoint = await hover('label.astryx-switch-label[for="managed-switch"]');
  await mouse('mousePressed', blurPoint);
  await waitFor(`${managed}.closest('.astryx-switch-field__row').dataset.astryxPress === 'on'`);
  assert.deepEqual(await evaluate(pressOpacity(managed)), ['1', '1']);
  await evaluate(`window.dispatchEvent(new Event('blur'))`);
  await waitFor(`!${managed}.closest('.astryx-switch-field__row').hasAttribute('data-astryx-press')`);
  assert.deepEqual(await evaluate(pressOpacity(managed)), ['0', '0'], 'a window-targeted blur still cancels a held press');
  await mouse('mouseReleased', blurPoint);
  await waitFor(`!${managed}.checked`);

  assert.deepEqual(exceptions, []);
  console.log('Switch: native, async, focus, form, contrast, and touch checks passed');
});
