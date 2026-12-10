import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Behavior and geometry assertions only, not pinned raster/appearance evidence.
await withTarget(async ({send, evaluate, waitFor}) => {
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8223'});
  const root = id => `document.getElementById(${JSON.stringify(id)})`;
  const handle = id => `${root(id)}.querySelector('[role=separator]')`;
  const key = async (id, name, code) => {
    await evaluate(`${handle(id)}.focus()`);
    for (const type of ['keyDown', 'keyUp']) {
      await send('Input.dispatchKeyEvent', {type, key: name, code: name, windowsVirtualKeyCode: code});
    }
  };
  await waitFor(`${root('resize-option-vertical-8')} !== null`);
  for (const axis of ['horizontal', 'vertical']) {
    const vertical = axis === 'vertical';
    for (let variant = 0; variant < 9; variant++) {
      const id = `resize-option-${axis}-${variant}`;
      const result = await evaluate(`(() => {
        const frame = ${root(id)}, h = ${handle(id)};
        const r = h.getBoundingClientRect(), f = frame.getBoundingClientRect();
        const grab = h.querySelector('.astryx-resize-handle-grab')?.getBoundingClientRect();
        const pill = h.querySelector('.astryx-resize-handle-pill').getBoundingClientRect();
        const center = rect => ${vertical} ? rect.y + rect.height / 2 : rect.x + rect.width / 2;
        return {position: getComputedStyle(h).position,
          line: ${vertical} ? r.height : r.width,
          contained: r.x >= f.x && r.y >= f.y && r.right <= f.right && r.bottom <= f.bottom,
          grabOffset: grab ? center(grab) - center(r) : null,
          pillOffset: center(pill) - center(r),
          visibility: getComputedStyle(h.querySelector('.astryx-resize-handle-grip')).visibility};
      })()`);
      assert.equal(result.position, variant === 7 ? 'absolute' : 'relative', id);
      if (variant !== 8) assert.equal(result.visibility, 'visible', `${id}: concrete always-visible default`);
      if (variant === 7) {
        assert.ok(result.contained, `${id}: overlay remains inside clipping frame`);
        assert.equal(result.line, 16, `${id}: divider ignored, overlay hit width retained`);
      } else {
        assert.equal(result.line, variant === 6 ? 1 : 0, `${id}: inline line thickness`);
      }
      if (variant !== 5) assert.ok(Math.abs(result.grabOffset) < 0.01, `${id}: centered grab zone`);
      if (variant === 3) assert.ok(Math.abs(result.pillOffset) < 0.01, `${id}: centered pill`);
      else if (variant === 2 || variant === 4) assert.ok(result.pillOffset > 0, `${id}: end pill`);
      else assert.ok(result.pillOffset < 0, `${id}: start pill`);
    }
    const id = variant => `resize-option-${axis}-${variant}`;
    // Normal and end/right/bottom reversal must drive opposite size changes.
    for (const [variant, value] of [[0, '110'], [4, '90'], [5, '100']]) {
      await key(id(variant), vertical ? 'ArrowDown' : 'ArrowRight', vertical ? 40 : 39);
      await waitFor(`${handle(id(variant))}.getAttribute('aria-valuenow') === '${value}'`);
    }
    // Auto flips for BOTH panel sides; explicit placements do not flip.
    for (const variant of [0, 1, 2, 3, 4]) {
      await key(id(variant), 'Enter', 13);
      await waitFor(`${handle(id(variant))}.getAttribute('aria-valuetext') !== null`);
      const side = variant === 3 ? 'center' : variant === 1 || variant === 4 ? 'start' : 'end';
      assert.equal(await evaluate(`${handle(id(variant))}.dataset.pillSide`), side, `${id(variant)}: collapsed side`);
      await key(id(variant), 'Enter', 13);
    }
    const hidden = id(8);
    await evaluate(`document.activeElement.blur(); ${root(hidden)}.scrollIntoView({block:'center'})`);
    await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x: 0, y: 0});
    await waitFor(`getComputedStyle(${handle(hidden)}.querySelector('.astryx-resize-handle-grip')).visibility === 'hidden'`);
    await evaluate(`${handle(hidden)}.focus()`);
    await waitFor(`getComputedStyle(${handle(hidden)}.querySelector('.astryx-resize-handle-grip')).visibility === 'visible'`);
    await evaluate('document.activeElement.blur()');
    const point = await evaluate(`(() => { const r = ${handle(hidden)}.querySelector('.astryx-resize-handle-grab').getBoundingClientRect(); return {x:r.x+r.width/2,y:r.y+r.height/2}; })()`);
    await send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...point});
    await waitFor(`getComputedStyle(${handle(hidden)}.querySelector('.astryx-resize-handle-grip')).visibility === 'visible'`);
  }
  console.log('ResizeHandle closure: axes, inline/overlay geometry, divider, reversal, disabled keys, hover/focus and pill-only placement');
});
