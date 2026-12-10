import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Geometry/behavior only: this suite does not claim screenshot or visual parity.
await withTarget(async ({send, evaluate, waitFor}) => {
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8223'});
  const el = id => `document.getElementById(${JSON.stringify(id)})`;
  const handle = id => `document.querySelector('[aria-controls="${id}"][role=separator]')`;
  const width = (id, value) => `${el(id)}?.getBoundingClientRect().width === ${value}`;
  const aria = (id, name, value) => `${handle(id)}?.getAttribute('aria-${name}') === ${JSON.stringify(String(value))}`;
  const click = id => evaluate(`${el(id)}.click()`);
  const key = async (id, name, code) => {
    await evaluate(`${handle(id)}.focus()`);
    const event = {key: name, code: name, windowsVirtualKeyCode: code};
    await send('Input.dispatchKeyEvent', {type: 'keyDown', ...event});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', ...event});
  };
  await waitFor(`!!${el('use-resizable-examples')}`);
  const initial = 'resizable-initial-percent';
  const floor = 'resizable-live-floor';
  const ceiling = 'resizable-live-ceiling';
  // Retain the saved contribution's actual panel geometry checks, not just DOM presence.
  await waitFor([width(initial, 480), width(floor, 480), aria(ceiling, 'valuemax', 120)].join(' && '));
  await click('resizable-basis-visibility');
  await waitFor([width(initial, 333), width(floor, 333), width(ceiling, 50)].join(' && '));
  assert.ok(await evaluate(aria(initial, 'orientation', 'vertical')));
  await click('resizable-basis-wide');
  await waitFor([width(initial, 333), width(floor, 400), aria(floor, 'valuemin', 400), aria(ceiling, 'valuemax', 100)].join(' && '));
  await key(ceiling, 'End', 35);
  await waitFor(width(ceiling, 100));
  await click('resizable-basis-visibility');
  await waitFor(`${el('resizable-content-basis')}.getClientRects().length === 0`);
  assert.ok(await evaluate(width(initial, 333)));
  assert.ok(await evaluate(width(floor, 400)));
  await click('resizable-basis-visibility');
  await evaluate(`window.originalResizeBasis = ${el('resizable-content-basis')}`);
  await click('resizable-basis-replace');
  await waitFor([`${el('resizable-content-basis')} !== window.originalResizeBasis`, width(initial, 333), aria(floor, 'valuemin', 333), width(ceiling, 75)].join(' && '));
  await click('resizable-basis-detach');
  await waitFor(`!${el('resizable-content-basis')}`);
  assert.ok(await evaluate(width(floor, 400)));
  await click('resizable-basis-detach');
  await waitFor([width(floor, 400), aria(ceiling, 'valuemax', 75)].join(' && '));
  await click('resizable-basis-ceiling');
  await waitFor([width(initial, 333), width(floor, 2000), aria(ceiling, 'valuemax', 400)].join(' && '));

  await waitFor(`${width('resizable-logical-inline-region', 20)} && ${aria('resizable-logical-inline-region', 'orientation', 'vertical')}`);
  const vertical = 'resizable-vertical-region';
  await waitFor(`${el(vertical)}.getBoundingClientRect().height === 125 && ${aria(vertical, 'orientation', 'horizontal')}`);
  await key(vertical, 'ArrowDown', 40);
  await waitFor(`${el(vertical)}.getBoundingClientRect().height === 135 && ${aria(vertical, 'valuenow', 135)}`);
  const viewport = 'resizable-viewport-region';
  await waitFor(width(viewport, 120));
  await send('Emulation.setDeviceMetricsOverride', {width: 1000, height: 1600, deviceScaleFactor: 1, mobile: false});
  await waitFor(`${aria(viewport, 'valuemax', 1000)} && ${width(viewport, 120)}`);

  // Preserve actual resize geometry checks from the saved Layout example.
  const sidebar = 'resizable-layout-sidebar';
  await waitFor(width(sidebar, 200));
  await key(sidebar, 'ArrowRight', 39);
  await waitFor(`${width(sidebar, 210)} && ${aria(sidebar, 'valuenow', 210)}`);
  console.log('useResizable closure: logical bases, fixed default, live clamps, limits and resize geometry');
});
