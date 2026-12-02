// The queue verifier serves showcase; TEXT_URL also supports the standalone text_patterns preview.
import assert from 'node:assert/strict';
import {openTextPage} from './internal/text_cdp.mjs';

const page = await openTextPage();
const {send, evaluate, waitFor} = page;
const node = id => `document.getElementById(${JSON.stringify(id)})`;
const tip = id => `document.querySelector('[role="tooltip"][data-tooltip-anchor="${id}"]')`;
const key = async (name, windowsVirtualKeyCode) => {
  for (const type of ['keyDown', 'keyUp']) {
    await send('Input.dispatchKeyEvent', {type, key: name, code: name, windowsVirtualKeyCode});
  }
};
const status = node('tx-status');
const statusButton = node('tx-status-next');
const changeStatus = () => evaluate(`${statusButton}.click()`);
const expandButton = node('tx-status-expand');
const toggleExpanded = () => evaluate(`${expandButton}.click()`);
const observesStatus = `document[Symbol.for('astryx.dioxus.sharedResizeObserver')]?.callbacks.has(${status})`;
const url = process.env.SHOWCASE_URL ?? process.env.TEXT_URL ?? 'http://127.0.0.1:8085';

try {
  await send('Page.bringToFront');
  await send('Emulation.setDeviceMetricsOverride', {width: 1200, height: 1000, deviceScaleFactor: 1, mobile: false});
  await send('Page.navigate', {url});
  await waitFor(`!!${node('tx-hook')}`);
  assert.equal(await evaluate(`!!(${status} && ${statusButton} && ${expandButton})`), true,
    'The Text showcase must render TruncationStatusExample in examples/showcase/text.rs');
  await evaluate('document.fonts.ready.then(() => true)');

  for (const [id, lines] of [['tx-hook-build', 1], ['tx-hook-bundle', 2]]) {
    const anchor = node(id);
    const tooltip = tip(id);
    await waitFor(`${anchor}.getAttribute('aria-describedby') === ${tooltip}?.id`);
    assert.deepEqual(await evaluate(`[${anchor}.getAttribute('tabindex'), ${anchor}.hasAttribute('title'),
      ${tooltip}.textContent === ${anchor}.textContent, ${tooltip}.dataset.placement]`), ['0', false, true, 'above']);
    assert.deepEqual(await evaluate(`(() => {
      const el = ${anchor};
      const style = getComputedStyle(el);
      if (${lines} === 1) {
        return [style.whiteSpace, style.overflow, style.textOverflow, el.scrollWidth > el.offsetWidth];
      }
      const range = document.createRange();
      range.selectNodeContents(el);
      return [style.webkitLineClamp, style.webkitBoxOrient, style.overflow,
        range.getBoundingClientRect().height > el.offsetHeight];
    })()`), lines === 1 ? ['nowrap', 'hidden', 'ellipsis', true] : ['2', 'vertical', 'hidden', true],
    `${id} applies the matching clamp and actually overflows it`);
  }
  const readme = node('tx-hook-readme');
  assert.deepEqual(await evaluate(`[${readme}.textContent, ${readme}.getAttribute('tabindex'),
    ${readme}.getAttribute('aria-describedby'), !!${tip('tx-hook-readme')},
    ${readme}.scrollWidth <= ${readme}.offsetWidth]`), ['README.md', null, null, false, true]);

  const statusTip = tip('tx-status');
  assert.deepEqual(await evaluate(`[${status}.textContent, ${status}.getAttribute('role'),
    ${status}.getAttribute('tabindex'), !!${statusTip}]`), ['Ready', 'status', null, false],
    'fitting status keeps its live-region role without composing a Tooltip or adding a tab stop');
  assert.equal(await evaluate(`${expandButton}.getAttribute('aria-expanded')`), 'false');
  const bounds = () => evaluate(`[${status}.offsetWidth, ${status}.offsetHeight]`);
  const initialBounds = await bounds();
  await evaluate(`window.statusAnchor = ${status}`);
  await changeStatus();
  await waitFor(`${status}.getAttribute('aria-describedby') === ${statusTip}?.id`);
  await evaluate(`${statusButton}.focus()`);
  await key('Tab', 9);
  await waitFor(`document.activeElement === ${status} && ${statusTip}?.matches(':popover-open')`);
  assert.equal(await evaluate(`${statusTip}.textContent`), 'Uploading all release artifacts to the build archive');
  assert.deepEqual(await bounds(), initialBounds);

  await changeStatus();
  await waitFor(`${statusTip}?.matches(':popover-open') &&
    ${statusTip}.textContent === 'Retrying the upload after the build archive connection timed out'`);
  assert.equal(await evaluate(`${status} === window.statusAnchor && document.activeElement === ${status}`), true,
    'replacing text does not remount or unfocus the measured anchor');
  assert.deepEqual(await bounds(), initialBounds);

  await toggleExpanded();
  await waitFor(`${expandButton}.getAttribute('aria-expanded') === 'true' && !(${observesStatus})`);
  const statusStyle = () => evaluate(`(() => {
    const style = getComputedStyle(${status});
    return [style.whiteSpace, style.overflow, style.textOverflow];
  })()`);
  assert.deepEqual(await statusStyle(), ['normal', 'visible', 'clip'],
    'expansion overrides the inline single-line clamp on the mounted span');
  assert.deepEqual(await evaluate(`[
    ${status}.scrollWidth === ${status}.offsetWidth, ${status}.scrollHeight === ${status}.offsetHeight,
    ${status}.offsetHeight > ${initialBounds[1]}
  ]`), [true, true, true], 'the full text wraps and fits in a taller box');
  assert.deepEqual(await evaluate(`[
    ${status} === window.statusAnchor, ${status}.dataset.hookState,
    ${statusTip}?.textContent === ${status}.textContent
  ]`), [true, 'true', true], 'the same anchor retains the clamped answer and measured full text');
  await toggleExpanded();
  await waitFor(`${expandButton}.getAttribute('aria-expanded') === 'false' && (${observesStatus})`);
  assert.deepEqual(await statusStyle(), ['nowrap', 'hidden', 'ellipsis'], 'collapse restores the inline clamp');
  assert.deepEqual(await bounds(), initialBounds);

  await changeStatus();
  await waitFor(`${status}.textContent === 'Ready' && !${statusTip} && !${status}.hasAttribute('aria-describedby')`);
  assert.equal(await evaluate(`${status}.hasAttribute('tabindex')`), false, 'returning to fitting text removes the tab stop');
  assert.deepEqual(await bounds(), initialBounds);

  // Change the measured DOM without changing the caller's Rust text prop. A
  // Tooltip built from that prop would pass the status swaps but fail here.
  const build = node('tx-hook-build');
  const buildTip = tip('tx-hook-build');
  const originalPath = await evaluate(`${build}.textContent`);
  const suffix = '?source=measured';
  await evaluate(`window.pathSuffix = ${build}.appendChild(document.createTextNode(${JSON.stringify(suffix)})); true`);
  await waitFor(`${buildTip}?.textContent === ${JSON.stringify(originalPath + suffix)}`);
  await evaluate('window.pathSuffix.remove(); delete window.pathSuffix');
  await waitFor(`${buildTip}?.textContent === ${JSON.stringify(originalPath)}`);
  assert.deepEqual(page.errors, []);
} finally {
  await page.close();
}
