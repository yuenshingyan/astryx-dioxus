import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8260'});
  await waitFor('document.querySelector("#stepper-closure-states ol")');
  const list = label => `document.querySelector('#stepper-closure-states ol[aria-label="${label}"]')`;
  for (const variant of ['controls', 'label', 'hidden']) {
    for (const navigable of [false, true]) {
      const root = list(`Closure ${variant} ${navigable}`);
      // Custom threshold: three steps * 100px, equality remains expanded.
      await waitFor(`${root}.clientWidth === 300 && !${root}.hasAttribute('data-collapsed')`);
      assert.equal(await evaluate(`${root}.querySelectorAll('button').length`), navigable ? 3 : 0);
      await evaluate(`${root}.parentElement.parentElement.style.width = '299px'`);
      await waitFor(`${root}.hasAttribute('data-collapsed')`);
      assert.equal(await evaluate(`${root}.querySelectorAll('button').length`), 0);
      const summary = `${root}.parentElement.querySelector('.astryx-stepper-summary')`;
      assert.equal(await evaluate(`!!${summary}`), variant !== 'hidden');
      if (variant !== 'hidden') {
        assert.match(await evaluate(`${summary}.textContent`), /Profile.*Your details/);
        assert.equal(await evaluate(`${summary}.querySelectorAll('button').length`),
          variant === 'controls' && navigable ? 2 : 0);
      }
      assert.deepEqual(await evaluate(`Array.from(${root}.children, e => e.dataset.progress)`),
        ['completed', 'current', 'upcoming']);
      if (variant === 'controls' && navigable) {
        await evaluate(`${summary}.querySelector('button[aria-label="Next step"]').click()`);
        await waitFor(`document.querySelector('#stepper-closure-request').textContent === 'Requested step: 2'`);
        // Callback emits a zero-based request; Stepper must not take ownership.
        assert.equal(await evaluate(`${root}.querySelector('[aria-current="step"]').textContent.includes('Profile')`), true);
      }
      await evaluate(`${root}.parentElement.parentElement.style.width = '300px'`);
      await waitFor(`!${root}.hasAttribute('data-collapsed')`);
    }
  }
  for (const [density, padding] of [['compact', 4], ['balanced', 8], ['spacious', 12]]) {
    for (const orientation of ['Horizontal', 'Vertical']) {
      const root = list(`Closure ${density} ${orientation}`);
      assert.equal(await evaluate(`${root}.hasAttribute('data-collapsed')`), false);
      assert.equal(await evaluate(`getComputedStyle(${root}).flexDirection`), orientation === 'Horizontal' ? 'row' : 'column');
      assert.equal(await evaluate(`getComputedStyle(${root}).gap`), '0px');
      const step = `${root}.querySelector('li')`;
      assert.equal(await evaluate(`parseFloat(getComputedStyle(${step}).paddingBottom)`), padding);
      // The consumed fallback, not an unset custom-property string, proves 0px.
      assert.equal(await evaluate(`getComputedStyle(${step}.querySelector('.astryx-step__connector')).clipPath`),
        orientation === 'Horizontal' ? 'inset(0px 8px)' : 'inset(8px 0px)');
      if (orientation === 'Vertical') {
        await evaluate(`${root}.parentElement.style.width = '100px'`);
        assert.equal(await evaluate(`${root}.hasAttribute('data-collapsed')`), false);
      }
    }
  }
  assert.deepEqual(exceptions, []);
  console.log('Stepper closure: collapse variants, controlled requests, density/orientation, zero connector gap');
});
