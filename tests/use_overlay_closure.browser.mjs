import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Behavioral hit testing only: this suite does not assert visual parity.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Emulation.setEmulatedMedia', {
    features: [{name: 'prefers-reduced-motion', value: 'reduce'}],
  });
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8176'});
  await waitFor(`document.querySelectorAll('#overlay-examples img').length === 4 &&
    [...document.querySelectorAll('#overlay-examples img')].every(img => img.naturalWidth > 0)`);

  const root = id => `document.getElementById('overlay-${id}')`;
  const scrim = id => `${root(id)}.querySelector(':scope > .astryx-overlay-scrim')`;
  const click = async at => {
    await send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...at});
    await send('Input.dispatchMouseEvent', {type: 'mousePressed', button: 'left', clickCount: 1, ...at});
    await send('Input.dispatchMouseEvent', {type: 'mouseReleased', button: 'left', clickCount: 1, ...at});
  };
  const point = async (id, region) => evaluate(`(() => {
    const frame = ${root(id)};
    frame.scrollIntoView({block: 'center'});
    const base = frame.getBoundingClientRect();
    const cover = ${scrim(id)}.getBoundingClientRect();
    const region = ${JSON.stringify(region)};
    const y = region === 'above' ? (base.top + cover.top) / 2 :
      region === 'below' ? (cover.bottom + base.bottom) / 2 :
      (cover.top + cover.bottom) / 2;
    return {x: base.left + base.width / 2, y};
  })()`);
  const hits = id => evaluate(`${root(id)}.dataset.baseHits`);

  // Add observable base controls without altering the production scrim or CSS.
  // Absolute positioning preserves the original frame and strip dimensions;
  // insertion before the scrim preserves normal paint/hit-test ordering.
  for (const id of ['showcase', 'strip', 'controlled']) {
    await evaluate(`(() => {
      const frame = ${root(id)};
      const cover = ${scrim(id)};
      const button = document.createElement('button');
      button.type = 'button';
      button.id = 'overlay-${id}-hit-probe';
      button.textContent = 'Base action';
      button.style.cssText = 'position:absolute;inset:0;width:100%;height:100%;margin:0';
      frame.dataset.baseHits = '0';
      button.addEventListener('click', event => {
        if (event.isTrusted) frame.dataset.baseHits = String(Number(frame.dataset.baseHits) + 1);
        event.preventDefault();
        event.stopPropagation();
      });
      frame.insertBefore(button, cover);
    })()`);
  }

  // Hidden top scrim permits the base action; native clicks on an external
  // control reveal it and can still dismiss it while the scrim is visible.
  const toggle = async () => {
    const at = await evaluate(`(() => {
      const control = ${root('control')};
      control.scrollIntoView({block: 'center'});
      const rect = control.getBoundingClientRect();
      const x = rect.left + rect.width / 2, y = rect.top + rect.height / 2;
      return {x, y, reachable: document.elementFromPoint(x, y) === control,
        outside: !${root('controlled')}.contains(control)};
    })()`);
    assert.equal(at.reachable, true, 'external revealing control remains hit-testable');
    assert.equal(at.outside, true, 'use Overlay when no existing container is supplied; control is outside it');
    await click({x: at.x, y: at.y});
  };
  await waitFor(`${scrim('controlled')}.inert`);
  await click(await point('controlled', 'below'));
  assert.equal(await hits('controlled'), '1', 'hidden scrim does not block the base action');
  await toggle();
  await waitFor(`getComputedStyle(${scrim('controlled')}).visibility === 'visible'`);

  for (const [id, uncovered] of [['showcase', null], ['strip', 'above'], ['controlled', 'below']]) {
    const covered = await point(id, 'covered');
    assert.equal(await evaluate(`(() => {
      const hit = document.elementFromPoint(${covered.x}, ${covered.y});
      return ${scrim(id)}.contains(hit);
    })()`), true, `${id}: revealed scrim owns covered hit target`);
    const before = await hits(id);
    await click(covered);
    assert.equal(await hits(id), before, `${id}: native covered click cannot activate the underlying control`);

    if (uncovered) {
      const at = await point(id, uncovered);
      assert.equal(await evaluate(`document.elementFromPoint(${at.x}, ${at.y})?.id`),
        `overlay-${id}-hit-probe`, `${id}: strip leaves the base control reachable`);
      await click(at);
      assert.equal(await hits(id), String(Number(before) + 1),
        `${id}: native uncovered click activates the base control`);
    }
  }

  await toggle();
  await waitFor(`${scrim('controlled')}.inert &&
    getComputedStyle(${scrim('controlled')}).visibility === 'hidden'`);
  await click(await point('controlled', 'below'));
  assert.equal(await hits('controlled'), '3', 'external dismissal restores base interaction');
  assert.deepEqual(exceptions, []);
  console.log('useOverlay closure 09: covered interception, uncovered strip controls, external reveal/dismiss passed');
});
