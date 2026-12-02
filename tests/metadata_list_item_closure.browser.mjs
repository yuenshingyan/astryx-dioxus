import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {withTarget} from './card_metrics.mjs';

const referenceHtml = await readFile(
  new URL('./fixtures/metadata-list-item-closure/reference.html', import.meta.url), 'utf8',
);
const examples = {
  MetadataListItemBasic: 'metadata-deployment',
  MetadataListItemShowcase: 'metadata-project',
};
const padding = 16;
const height = 320;
const origin = {x: 16, y: 16};

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8134'});
  await waitFor(`!!document.querySelector('#metadata-project > dl > dd a')`);
  assert.ok(await evaluate(`(async () => {
    const regular = await document.fonts.load('400 16px Figtree');
    const medium = await document.fonts.load('500 14px Figtree');
    await document.fonts.ready;
    return regular.length > 0 && medium.length > 0;
  })()`), 'both captures must use the bundled Figtree');

  // Put both arms at the same pixel origin; the showcase arm keeps its real
  // nodes and component CSS. Only the inherited capture environment is shared.
  await evaluate(`(() => {
    document.documentElement.style.fontSize = '16px';
    const targets = Object.fromEntries(Object.entries(${JSON.stringify(examples)})
      .map(([name, id]) => [name, document.getElementById(id)]));
    const source = document.createElement('template');
    source.innerHTML = ${JSON.stringify(referenceHtml)};
    document.head.append(source.content.querySelector('style'));
    const frame = document.createElement('div');
    frame.dataset.astryxTheme = 'neutral';
    frame.dir = 'ltr';
    frame.style.cssText = [
      'position:fixed', 'z-index:2147483647', 'inset:auto',
      'left:${origin.x}px', 'top:${origin.y}px', 'height:${height}px',
      'box-sizing:border-box', 'padding:${padding}px', 'overflow:hidden', 'pointer-events:none',
      'font:400 16px/normal Figtree,sans-serif', '-webkit-font-smoothing:antialiased',
      'color:var(--capture-foreground,var(--color-text-primary))',
      'background-color:var(--capture-background,var(--color-background-card))',
    ].join(';');
    document.body.append(frame);
    window.renderMetadataCapture = async ({name, scheme, width, isReference}) => {
      frame.toggleAttribute('data-metadata-reference', isReference);
      frame.style.colorScheme = scheme;
      frame.style.width = width + 'px';
      frame.replaceChildren(isReference
        ? source.content.querySelector('#' + name).content.cloneNode(true)
        : targets[name]);
      await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
      const subject = frame.firstElementChild.getBoundingClientRect();
      const value = frame.querySelector('dd:last-child a > span');
      return {
        width: subject.width,
        height: subject.height,
        isWrapped: value ? value.offsetHeight > parseFloat(getComputedStyle(value).lineHeight) : null,
      };
    };
  })()`);

  const capture = async (name, scheme, width, isReference) => {
    const geometry = await evaluate(`renderMetadataCapture(${JSON.stringify({name, scheme, width, isReference})})`);
    assert.equal(geometry.width, width - 2 * padding, `${name}: capture content width`);
    assert.ok(geometry.height > 0 && geometry.height <= height - 2 * padding, `${name}: content fits the capture`);
    const {data} = await send('Page.captureScreenshot', {
      format: 'png', fromSurface: true, clip: {...origin, width, height, scale: 1},
    });
    const png = Buffer.from(data, 'base64');
    assert.equal(png.readUInt32BE(16), width, `${name}: PNG width`);
    assert.equal(png.readUInt32BE(20), height, `${name}: PNG height`);
    return {geometry, png};
  };

  for (const name of Object.keys(examples)) {
    for (const scheme of ['light', 'dark']) {
      for (const contentWidth of [420, 180]) {
        const testCase = `${name}, neutral ${scheme}, ${contentWidth}px`;
        const width = contentWidth + 2 * padding;
        const reference = await capture(name, scheme, width, true);
        const actual = await capture(name, scheme, width, false);
        assert.deepEqual(actual.geometry, reference.geometry, `${testCase}: record geometry`);
        if (name === 'MetadataListItemShowcase') {
          assert.equal(actual.geometry.isWrapped, contentWidth === 180, `${testCase}: repository link wrap`);
        }
        assert.ok(actual.png.equals(reference.png), `${testCase}: PNG differs from the pinned-source replay`);
      }
    }
  }
  assert.deepEqual(exceptions, []);
  console.log('MetadataListItem: both named records match the pinned-source paint replay at two widths in light and dark');
});
