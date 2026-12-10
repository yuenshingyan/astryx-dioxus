import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Uses the mounted public component fixtures, not a reimplementation of the hook.
await withTarget(async ({send, evaluate, waitFor, pause, exceptions}) => {
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8142'});
  await waitFor(`['block','inline','both'].every(id =>
    document.getElementById('scroll-area-' + id)?.hasAttribute('data-overflow-x'))`);
  // Real wheel input distinguishes gesture chaining from merely correct CSS.
  for (const policy of ['allow', 'contain']) {
    await waitFor(`document.getElementById('scroll-area-${policy}')?.dataset.scrollableBlock === 'true'`);
    const point = await evaluate(`(() => {
      const inner = document.getElementById('scroll-area-${policy}');
      const outer = inner.parentElement.closest('[data-astryx-scroll-viewport]');
      inner.scrollIntoView({block: 'center', inline: 'nearest', behavior: 'instant'});
      inner.scrollTop = inner.scrollHeight;
      const rect = inner.getBoundingClientRect();
      return {x: rect.left + rect.width / 2, y: rect.top + rect.height / 2,
        before: outer.scrollTop, remaining: outer.scrollHeight - outer.clientHeight - outer.scrollTop};
    })()`);
    assert.ok(point.remaining > 20, `${policy}: ancestor must have room to receive a chained gesture`);
    await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x: point.x, y: point.y});
    await send('Input.dispatchMouseEvent', {type: 'mouseWheel', x: point.x, y: point.y, deltaX: 0, deltaY: 80});
    const outer = `document.getElementById('scroll-area-${policy}').parentElement.closest('[data-astryx-scroll-viewport]')`;
    if (policy === 'allow') {
      await waitFor(`${outer}.scrollTop > ${point.before} + 1`);
    } else {
      // Allow compositor input to settle before checking that the ancestor stayed still.
      await pause(500);
      assert.equal(await evaluate(`${outer}.scrollTop`), point.before, 'contain stops wheel chaining at the inner end');
    }
    await pause(500);
  }
  for (const axis of ['block', 'inline', 'both']) {
    const selector = `document.getElementById('scroll-area-${axis}')`;
    for (const mode of ['horizontal-tb', 'vertical-rl', 'vertical-lr']) {
      for (const direction of ['ltr', 'rtl']) {
        const vertical = mode !== 'horizontal-tb';
        const x = axis === 'both' || axis === (vertical ? 'block' : 'inline');
        const y = axis === 'both' || axis === (vertical ? 'inline' : 'block');
        const context = `${axis}/${mode}/${direction}`;
        await evaluate(`(() => {
          const viewport = ${selector};
          Object.assign(viewport.style, {writingMode: '${mode}', direction: '${direction}', width: '200px', height: '150px'});
          Object.assign(viewport.querySelector('[data-scroll-content]').style, {width: '900px', height: '900px'});
        })()`);
        await waitFor(`(() => {
          const viewport = ${selector}, css = getComputedStyle(viewport);
          return css.overflowX === '${x ? 'auto' : 'hidden'}' && css.overflowY === '${y ? 'auto' : 'hidden'}';
        })()`);
        assert.deepEqual(await evaluate(`(() => {
          const viewport = ${selector};
          return [viewport.dataset.scrollableInline === 'true', viewport.dataset.scrollableBlock === 'true',
            viewport.getAttribute('role'), viewport.getAttribute('tabindex')];
        })()`), [axis !== 'block', axis !== 'inline', axis === 'both' ? 'group' : 'region', '0'], context);
        // Physical signs differ for RTL inline progression and vertical-rl block progression.
        const reverseX = vertical ? mode === 'vertical-rl' : direction === 'rtl';
        const reverseY = vertical && direction === 'rtl';
        await evaluate(`${selector}.scrollTo(${reverseX ? -9999 : 9999}, ${reverseY ? -9999 : 9999})`);
        await waitFor(`${selector}.dataset.scrollInlineEnd === 'true' && ${selector}.dataset.scrollBlockEnd === 'true'`);
        assert.deepEqual(await evaluate(`(() => {
          const viewport = ${selector};
          return [viewport.dataset.scrollInlineStart === 'true', viewport.dataset.scrollBlockStart === 'true'];
        })()`), [axis === 'block', axis === 'inline'], context);
      }
    }
  }
  assert.deepEqual(exceptions, []);
  console.log('ScrollableArea closure: native wheel chaining and 18 logical-axis/writing-mode/direction cases passed');
});
