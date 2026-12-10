import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Behavior and layout only. Pinned reference captures are still required for
// appearance closure; these assertions are not a screenshot comparison.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Emulation.setEmulatedMedia', {
    features: [{name: 'prefers-reduced-motion', value: 'reduce'}],
  });
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8176'});
  await waitFor(`['strip', 'showcase', 'hover'].every(id => {
    const image = document.querySelector('#overlay-' + id + ' img');
    return image?.complete && image.naturalWidth > 0;
  })`);
  const root = id => `document.getElementById('overlay-${id}')`;
  const scrim = id => `${root(id)}.querySelector(':scope > .astryx-overlay-scrim')`;
  const visible = id => `getComputedStyle(${scrim(id)}).visibility`;
  const moveAway = () => send('Input.dispatchMouseEvent', {type: 'mouseMoved', x: 1, y: 1});
  const tab = async () => {
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9});
  };

  assert.deepEqual(await evaluate(`(() => {
    const frame = ${root('strip')};
    const cover = ${scrim('strip')};
    const supporting = cover.querySelector('[data-type="supporting"]');
    const bounds = cover.getBoundingClientRect();
    const base = frame.getBoundingClientRect();
    const text = supporting.getBoundingClientRect();
    return [supporting.textContent.trim(), supporting.dataset.color,
      getComputedStyle(cover).visibility, cover.dataset.position,
      bounds.height > 0 && bounds.height < base.height,
      Math.abs(bounds.bottom - base.bottom) < 1,
      text.top >= bounds.top && text.bottom <= bounds.bottom,
      cover.textContent.indexOf('Weekly product highlights') < cover.textContent.indexOf('12 updates')];
  })()`), ['12 updates across templates and tokens', 'inherit', 'visible', 'bottom', true, true, true, true],
  'OverlayBottomStrip: supporting text is contained in the visible bottom scrim');

  // The full content group is centered; the button is below its heading, not
  // itself at the vertical midpoint. Check actual boxes rather than CSS names.
  assert.deepEqual(await evaluate(`(() => {
    const frame = ${root('showcase')}.getBoundingClientRect();
    const cover = ${scrim('showcase')};
    const heading = cover.querySelector('[data-type="supporting"]');
    const group = heading.parentElement.getBoundingClientRect();
    const button = cover.querySelector('button');
    const action = button.getBoundingClientRect();
    return [heading.textContent.trim(), button.textContent.trim(), cover.dataset.reveal,
      getComputedStyle(cover).visibility,
      Math.abs((group.left + group.right - frame.left - frame.right) / 2) < 1,
      Math.abs((group.top + group.bottom - frame.top - frame.bottom) / 2) < 1,
      Math.abs((action.left + action.right - frame.left - frame.right) / 2) < 1];
  })()`), ['Design system foundations', 'Open gallery', 'open', 'visible', true, true, true],
  'OverlayShowcase: always-visible content group and action are centered');

  await moveAway();
  assert.equal(await evaluate(visible('hover')), 'hidden');
  const point = await evaluate(`(() => {
    ${root('hover')}.scrollIntoView({block: 'center'});
    const rect = ${root('hover')}.getBoundingClientRect();
    return {x: rect.left + rect.width / 2, y: rect.top + rect.height / 2};
  })()`);
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...point});
  await waitFor(`${visible('hover')} === 'visible'`);
  await moveAway();
  await waitFor(`${visible('hover')} === 'hidden'`);

  // Start before the actual production root in the document's sequential focus
  // order, then use native Tab for both entry and the revealed action.
  await evaluate(`(() => {
    const entry = document.createElement('button');
    entry.id = 'overlay-closure-entry';
    entry.textContent = 'Keyboard entry';
    ${root('hover')}.before(entry);
    entry.focus();
  })()`);
  await tab();
  await waitFor(`document.activeElement === ${root('hover')}`);
  await waitFor(`${visible('hover')} === 'visible'`);
  await tab();
  await waitFor(`document.activeElement === ${scrim('hover')}.querySelector('button')`);
  assert.equal(await evaluate('document.activeElement.textContent.trim()'), 'Quick view',
    'OverlayHoverReveal: Tab enters the surface, reveals content, then reaches Quick view');
  await tab();
  await waitFor(`${visible('hover')} === 'hidden'`);
  await evaluate(`document.getElementById('overlay-closure-entry').remove()`);
  assert.equal(await evaluate(visible('showcase')), 'visible',
    'always-visible scrim survives pointer exit and focus moving elsewhere');
  assert.deepEqual(exceptions, []);
  console.log('Overlay closure 05: bottom supporting text, centered always action, hover and native Tab reveal passed');
});
