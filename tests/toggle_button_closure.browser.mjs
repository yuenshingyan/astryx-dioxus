import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Computed solid paints, including alpha overlays, not a screenshot/parity test.
function contrastEvidence() {
  const rgba = value => {
    const match = value.match(/^rgba?\(([^)]+)\)$/);
    if (!match) throw new Error(`Unsupported paint: ${value}`);
    const parts = match[1].split(/[, /]+/).map(Number);
    return [...parts.slice(0, 3), parts[3] ?? 1];
  };
  const over = (ink, base) => [
    ...ink.slice(0, 3).map((channel, i) => channel * ink[3] + base[i] * (1 - ink[3])), 1,
  ];
  const background = element => {
    if (!element) return [255, 255, 255, 1]; // Default opaque browser canvas.
    const style = getComputedStyle(element);
    if (Number(style.opacity) !== 1) throw new Error('Unexpected ancestor opacity');
    let paint = over(rgba(style.backgroundColor), background(element.parentElement));
    if (style.backgroundImage !== 'none') {
      const colors = style.backgroundImage.match(/rgba?\([^)]+\)/g);
      if (!style.backgroundImage.startsWith('linear-gradient(') || !colors ||
          colors.length !== 2 || colors[0] !== colors[1]) {
        throw new Error(`Non-solid background requires raster sampling: ${style.backgroundImage}`);
      }
      paint = over(rgba(colors[0]), paint);
    }
    return paint;
  };
  const luminance = color => color.slice(0, 3).map(channel => {
    const value = channel / 255;
    return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
  }).reduce((sum, value, i) => sum + value * [0.2126, 0.7152, 0.0722][i], 0);
  const ratio = (ink, base) => {
    const a = luminance(over(rgba(ink), base));
    const b = luminance(base);
    return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
  };
  return [...document.querySelectorAll('#toggle-button-examples .astryx-toggle-button')]
    .filter(button => button.getClientRects().length && button.getAttribute('aria-disabled') !== 'true')
    .map(button => {
      const style = getComputedStyle(button);
      const base = background(button);
      const checks = [];
      const label = button.querySelector('.astryx-toggle-button__visible');
      const spinner = button.querySelector('.astryx-spinner__arc');
      if (button.dataset.loading === 'true') {
        if (!spinner) throw new Error('Missing loading arc');
        checks.push(['spinner', ratio(getComputedStyle(spinner).stroke, base), 3]);
      } else if (label) {
        checks.push(['label', ratio(getComputedStyle(label).color, base), 4.5]);
      } else {
        const glyph = button.querySelector('svg path');
        if (!glyph) throw new Error('Missing essential artwork');
        const glyphStyle = getComputedStyle(glyph);
        checks.push(['icon', ratio(glyphStyle.stroke, base), 3]);
      }
      const cue = getComputedStyle(button, '::after');
      if (button.dataset.isPressed === 'true' &&
          (button.dataset.iconOnly === 'true' || button.dataset.loading === 'true')) {
        if (cue.borderTopStyle !== 'solid' || parseFloat(cue.borderTopWidth) < 2) {
          throw new Error('Missing essential selected boundary');
        }
        checks.push(['selected boundary / fill', ratio(cue.borderTopColor, base), 3]);
        checks.push(['selected boundary / surround', ratio(cue.borderTopColor, background(button.parentElement)), 3]);
      }
      if (button.matches(':focus-visible')) {
        if (style.outlineStyle === 'none' || parseFloat(style.outlineWidth) <= 0) {
          throw new Error('Missing focus outline');
        }
        checks.push(['focus outline', ratio(style.outlineColor, background(button.parentElement)), 3]);
      }
      return {name: button.getAttribute('aria-label'), pressed: button.getAttribute('aria-pressed'), checks};
    });
}

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8155'});
  await waitFor(`document.getElementById('toggle-width-probe')`);
  await send('DOM.enable');
  await send('CSS.enable');
  const {root} = await send('DOM.getDocument');
  const {nodeIds} = await send('DOM.querySelectorAll', {
    nodeId: root.nodeId, selector: '#toggle-button-examples .astryx-toggle-button',
  });
  const observed = new Set();
  for (const state of [[], ['hover'], ['hover', 'active'], ['focus-visible']]) {
    for (const nodeId of nodeIds) {
      await send('CSS.forcePseudoState', {nodeId, forcedPseudoClasses: state});
    }
    // Let authored color transitions finish before measuring their final paint.
    await new Promise(resolve => setTimeout(resolve, 400));
    const rows = await evaluate(`(${contrastEvidence.toString()})()`);
    assert.ok(rows.length >= 25, 'the complete visible enabled showcase matrix is mounted');
    for (const row of rows) {
      for (const [part, actual, minimum] of row.checks) {
        observed.add(part);
        assert.ok(actual >= minimum,
          `${row.name} pressed=${row.pressed} ${state}: ${part} ${actual.toFixed(3)} < ${minimum}`);
      }
    }
  }
  for (const part of ['label', 'icon', 'spinner', 'selected boundary / fill', 'selected boundary / surround', 'focus outline']) {
    assert.ok(observed.has(part), `must measure ${part}`);
  }
  assert.deepEqual(exceptions, []);
  console.log('ToggleButton closure: final computed label/icon/spinner/selection/focus contrast passed');
});
