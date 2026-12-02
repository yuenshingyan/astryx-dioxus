import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {withTarget} from './card_metrics.mjs';

const [referenceCss, portTokens, bridge] = await Promise.all([
  './fixtures/use-entry-animation-closure/reference.css',
  '../assets/styles/theme/tokens.css',
  '../src/hooks/use_entry_animation/entry_animation.js',
].map(path => readFile(new URL(path, import.meta.url), 'utf8')));
const moduleUrl = `data:text/javascript;base64,${Buffer.from(bridge).toString('base64')}`;
const tileWidth = 112;
const tilePitch = 128;
const clip = {x: 16, y: 16, width: tileWidth + tilePitch, height: 64, scale: 1};

async function compareTiles(png, width, pitch, height) {
  const bitmap = await createImageBitmap(await (await fetch(`data:image/png;base64,${png}`)).blob());
  if (bitmap.width !== width + pitch || bitmap.height !== height) {
    throw new Error(`Unexpected screenshot size: ${bitmap.width}×${bitmap.height}`);
  }
  const context = new OffscreenCanvas(bitmap.width, bitmap.height).getContext('2d');
  context.drawImage(bitmap, 0, 0);
  bitmap.close();
  const reference = context.getImageData(0, 0, width, height).data;
  const actual = context.getImageData(pitch, 0, width, height).data;
  let painted = 0;
  let totalDifference = 0;
  for (let i = 0; i < reference.length; i += 4) {
    if (reference[i] !== 255 || reference[i + 1] !== 255 || reference[i + 2] !== 255) painted++;
    for (let channel = 0; channel < 3; channel++) {
      totalDifference += Math.abs(reference[i + channel] - actual[i + channel]);
    }
  }
  return {painted, meanRgbDifference: totalDifference / (width * height * 3)};
}

await withTarget(async ({send, evaluate, exceptions}) => {
  await send('Emulation.setEmulatedMedia', {
    features: [{name: 'prefers-reduced-motion', value: 'no-preference'}],
  });
  const {frameTree} = await send('Page.getFrameTree');
  await send('Page.setDocumentContent', {
    frameId: frameTree.frame.id,
    html: `<!doctype html><meta charset="utf-8"><style>
      ${portTokens}
      ${referenceCss}
      html { font-size: 16px; background: #fff; }
      .tile { position: absolute; top: 16px; width: ${tileWidth}px; height: ${clip.height}px; }
      #expected { left: ${clip.x}px; }
      #actual { left: ${clip.x + tilePitch}px; }
      .swatch {
        position: absolute; left: 16px; top: 20px; width: 72px; height: 24px;
        background: linear-gradient(90deg, #214a76 19px, #9b361d 19px);
        opacity: 0.8; transform: translateX(5px);
      }
    </style><div id="expected" class="tile"></div><div id="actual" class="tile"></div>`,
  });
  await evaluate(`(async () => {
    const {playEntryAnimation} = await import(${JSON.stringify(moduleUrl)});
    window.preparePreset = async preset => {
      const put = (id, className) => {
        const swatch = document.createElement('div');
        swatch.className = className;
        document.getElementById(id).replaceChildren(swatch);
        return swatch;
      };
      const expected = put('expected', 'swatch reference ' + preset);
      const actual = put('actual', 'swatch');
      playEntryAnimation(actual, preset);
      const referenceAnimations = expected.getAnimations();
      const portAnimations = actual.getAnimations();
      window.effects = [...referenceAnimations, ...portAnimations];
      for (const effect of effects) effect.pause();
      await Promise.all(effects.map(effect => effect.ready));
      return [referenceAnimations.length, portAnimations.length];
    };
  })()`);

  for (const preset of ['slideDown', 'slideUp', 'fadeIn', 'scaleIn']) {
    assert.deepEqual(await evaluate(`preparePreset(${JSON.stringify(preset)})`), [1, 1], preset);
    for (const ms of [-1, 0, 18, 52, 115, 210, 231]) {
      await evaluate(`(async () => {
        for (const effect of effects) effect.currentTime = ${ms};
        await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
      })()`);
      const {data} = await send('Page.captureScreenshot', {format: 'png', fromSurface: true, clip});
      const {painted, meanRgbDifference} = await evaluate(
        `(${compareTiles})(${JSON.stringify(data)}, ${tileWidth}, ${tilePitch}, ${clip.height})`,
      );
      const label = `${preset} at ${ms}ms`;
      if (ms <= 0) {
        assert.equal(painted, 0, `${label}: fully transparent at entry`);
        assert.equal(meanRgbDifference, 0, `${label}: port also starts fully transparent`);
      } else {
        assert.ok(painted > 1000, `${label}: reference swatch is visible`);
        // Allow subpixel raster differences between CSS animation and WAAPI,
        // but not a change in the slide, scale, fade curve, or resting position.
        assert.ok(meanRgbDifference <= 0.25, `${label}: mean RGB delta ${meanRgbDifference}`);
      }
    }
  }
  assert.deepEqual(exceptions, []);
});
