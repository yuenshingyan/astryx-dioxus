import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';
import {referenceBars} from './fixtures/use-theme-closure/reference.mjs';

async function compareBars(reference) {
  const actual = document.querySelector('#theme-token-values svg').cloneNode(true);
  actual.querySelector('text').remove(); // Compare chart bars without host font variance.
  const rasterize = async source => {
    const image = new Image();
    image.src = `data:image/svg+xml,${encodeURIComponent(source)}`;
    await image.decode();
    const canvas = document.createElement('canvas');
    canvas.width = image.naturalWidth;
    canvas.height = image.naturalHeight;
    const context = canvas.getContext('2d');
    context.drawImage(image, 0, 0);
    return [canvas.width, canvas.height, context.getImageData(0, 0, canvas.width, canvas.height).data];
  };
  const [width, height, pixels] = await rasterize(new XMLSerializer().serializeToString(actual));
  const [expectedWidth, expectedHeight, expectedPixels] = await rasterize(reference);
  // Feed concrete values into a canvas consumer, not a CSS cascade.
  const swatches = document.createElement('canvas');
  swatches.width = 2;
  swatches.height = 1;
  const paint = swatches.getContext('2d');
  [...actual.querySelectorAll('rect')].slice(0, 2).forEach((bar, index) => {
    paint.fillStyle = 'transparent';
    paint.fillStyle = bar.getAttribute('fill');
    paint.fillRect(index, 0, 1, 1);
  });
  const expectedAt = (x, y) => [...expectedPixels.slice(4 * (y * expectedWidth + x), 4 * (y * expectedWidth + x + 1))];
  return {
    size: [width, height], expectedSize: [expectedWidth, expectedHeight],
    differentChannels: pixels.reduce((n, channel, i) => n + Number(channel !== expectedPixels[i]), 0),
    swatches: [...paint.getImageData(0, 0, 2, 1).data],
    expectedSwatches: [...expectedAt(56, 60), ...expectedAt(150, 74)],
  };
}

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  const setPreference = value => send('Emulation.setEmulatedMedia', {
    features: [{name: 'prefers-color-scheme', value}],
  });
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await setPreference('light');
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8238'});

  const defaults = `document.querySelector('#theme-default-value')?.textContent`;
  const chartMode = `document.querySelector('#theme-chart-mode')?.textContent`;
  const expectDefault = mode => waitFor(`${defaults} === 'Outside Theme: default · ${mode}'`);
  const expectChart = mode => waitFor(`${chartMode} === 'ocean · ${mode}'`);
  await waitFor(`document.querySelector('#theme-token-values svg rect')`);
  await evaluate(`{
    const root = document.documentElement;
    root.removeAttribute('data-theme');
    root.style.colorScheme = 'light dark';
  }`);

  for (const mode of ['light', 'dark']) {
    await setPreference(mode);
    await expectDefault(mode);
    await expectChart(mode);
    const result = await evaluate(`(${compareBars})(${JSON.stringify(referenceBars(mode))})`);
    assert.deepEqual(result.size, [300, 120], `${mode} chart dimensions`);
    assert.deepEqual(result.size, result.expectedSize, `${mode} reference dimensions`);
    assert.equal(result.differentChannels, 0, `${mode} data-viz bar raster`);
    assert.deepEqual(result.swatches, result.expectedSwatches, `${mode} canvas fillStyle swatches`);
  }

  // An unscoped consumer honors a forced root mode. A provider still resolves
  // its own System mode against the root's declared schemes and preference.
  await evaluate(`document.documentElement.setAttribute('data-theme', 'light')`);
  await expectDefault('light');
  await expectChart('dark');
  await evaluate(`document.documentElement.removeAttribute('data-theme')`);
  await expectDefault('dark');
  const cssColor = `getComputedStyle(document.querySelector('#theme-chart-mode')).color`;
  const chartFill = `getComputedStyle(document.querySelector('#theme-token-values svg text')).fill`;
  const baseColor = 'rgb(255, 255, 255)';
  const localColor = 'rgb(18, 52, 86)';
  await evaluate(`{
    const style = document.createElement('style');
    style.id = 'test-theme-cascade';
    style.textContent = '#theme-chart-mode { color: var(--color-text-primary); }';
    document.head.append(style);
  }`);
  assert.equal(await evaluate(cssColor), baseColor, 'CSS text starts with the theme token');
  assert.equal(await evaluate(chartFill), baseColor, 'programmatic SVG fill starts with the same token');
  await evaluate(`document.querySelector('#test-theme-cascade').textContent +=
    '#theme-token-values .astryx-card { --color-text-primary: #123456; }'`);
  assert.equal(await evaluate(cssColor), localColor, 'CSS text follows the local stylesheet override');
  assert.equal(await evaluate(chartFill), baseColor, 'programmatic SVG fill ignores the local stylesheet override');
  await evaluate(`document.querySelector('#test-theme-cascade').remove()`);
  assert.deepEqual(exceptions, []);
  console.log('useTheme: default/provider modes, pinned data-viz bar rasters, and CSS cascade boundary passed');
});
