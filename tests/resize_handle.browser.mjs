import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor}) => {
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8223'});
  const handle = label => `document.querySelector('[aria-label="${label}"][role=separator]')`;
  const width = handle('Preview width');
  const height = handle('Details height');
  const key = async (name, code, modifiers = 0) => {
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key: name, code: name, windowsVirtualKeyCode: code, modifiers});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key: name, code: name, windowsVirtualKeyCode: code, modifiers});
  };
  await waitFor(`${width}?.getAttribute('aria-valuenow') === '180'`);
  await evaluate(`${width}.focus()`);
  await key('ArrowRight', 39);
  await waitFor(`${width}.getAttribute('aria-valuenow') === '190'`);
  await key('ArrowRight', 39, 8);
  await waitFor(`${width}.getAttribute('aria-valuenow') === '240'`);
  await key('End', 35);
  await waitFor(`document.getElementById('resize-preview-pane').getBoundingClientRect().width === 280`);
  await evaluate(`${height}.focus()`);
  await key('ArrowDown', 40);
  await waitFor(`${height}.getAttribute('aria-valuenow') === '90'`);
  await key('Home', 36);
  await waitFor(`${height}.getAttribute('aria-valuenow') === '50'`);
  assert.ok(await evaluate(`document.activeElement === ${height}`));
  // The documented arbitrary-element example sizes the Card itself, in a Stack.
  const invoice = handle('Resize invoice preview');
  await waitFor(`${invoice}?.getAttribute('aria-valuenow') === '320'`);
  const invoiceStructure = await evaluate(`(() => {
    const card = document.getElementById('resize-invoice-preview');
    return {card: card.classList.contains('astryx-card'),
      stack: card.parentElement.classList.contains('astryx-stack'),
      adjacent: card.nextElementSibling === ${invoice},
      shrink: getComputedStyle(card).flexShrink,
      controls: ${invoice}.getAttribute('aria-controls'),
      orientation: ${invoice}.getAttribute('aria-orientation')};
  })()`);
  assert.deepEqual(invoiceStructure, {card: true, stack: true, adjacent: true,
    shrink: '0', controls: 'resize-invoice-preview', orientation: 'vertical'});
  await evaluate(`${invoice}.focus()`);
  for (const [name, code, size] of [['Home', 36, 240], ['End', 35, 480], ['ArrowLeft', 37, 470]]) {
    await key(name, code);
    await waitFor(`${invoice}.getAttribute('aria-valuenow') === '${size}' &&
      document.getElementById('resize-invoice-preview').getBoundingClientRect().width === ${size}`);
  }
  assert.equal(await evaluate(`${invoice}.getAttribute('aria-valuemin')`), '240');
  assert.equal(await evaluate(`${invoice}.getAttribute('aria-valuemax')`), '480');

  const checkBound = async (label, basisId, attribute, basis, bound, size) => {
    const h = handle(label);
    // Override the demo's viewport cap to exercise both sides of its pixel limit.
    await evaluate(`Object.assign(document.getElementById('${basisId}').style,
      {maxInlineSize: 'none', inlineSize: '${basis}px'})`);
    await waitFor(`${h}.getAttribute('${attribute}') === '${bound}' &&
      ${h}.getAttribute('aria-valuenow') === '${size}' &&
      Math.abs(document.getElementById('${basisId}-pane').getBoundingClientRect().width - ${size}) < 0.01`);
    assert.equal(await evaluate(`document.getElementById('${basisId}').getBoundingClientRect().width`), basis);
  };
  const floor = handle('Live percentage floor');
  await waitFor(`${floor}?.getAttribute('aria-valuemin') === '333' && ${floor}.getAttribute('aria-valuenow') === '333'`);
  await checkBound('Live percentage floor', 'resize-floor-basis', 'aria-valuemin', 1000, 400, 400);
  await checkBound('Live percentage floor', 'resize-floor-basis', 'aria-valuemin', 2000, 800, 800);
  await checkBound('Live percentage floor', 'resize-floor-basis', 'aria-valuemin', 500, 333, 800);
  await evaluate(`${floor}.focus()`);
  await key('Home', 36);
  await waitFor(`${floor}.getAttribute('aria-valuenow') === '333' &&
    document.getElementById('resize-floor-basis-pane').getBoundingClientRect().width === 333`);

  const ceiling = handle('Live percentage ceiling');
  await waitFor(`${ceiling}?.getAttribute('aria-valuemax') === '52' && ${ceiling}.getAttribute('aria-valuenow') === '52'`);
  await checkBound('Live percentage ceiling', 'resize-ceiling-basis', 'aria-valuemax', 5000, 400, 52);
  await evaluate(`${ceiling}.focus()`);
  await key('End', 35);
  await waitFor(`${ceiling}.getAttribute('aria-valuenow') === '400'`);
  await checkBound('Live percentage ceiling', 'resize-ceiling-basis', 'aria-valuemax', 1000, 100, 100);
  await checkBound('Live percentage ceiling', 'resize-ceiling-basis', 'aria-valuemax', 5000, 400, 100);
  await key('End', 35);
  await waitFor(`${ceiling}.getAttribute('aria-valuenow') === '400' &&
    document.getElementById('resize-ceiling-basis-pane').getBoundingClientRect().width === 400`);

  // Source horizontal-divider pattern: the existing preview owns a bounded region.
  assert.equal(await evaluate(`${width}.getAttribute('aria-orientation')`), 'vertical');
  assert.ok(await evaluate(`${width}.hasAttribute('data-divider')`));
  assert.equal(await evaluate(`${width}.getBoundingClientRect().width`), 1);
  assert.ok(await evaluate(`document.getElementById('resize-preview-pane').nextElementSibling === ${width}`));
  console.log('ResizeHandle: keyboard bounds, Card-in-Stack sizing, live percentage floor/ceiling, and horizontal divider geometry passed');
});
