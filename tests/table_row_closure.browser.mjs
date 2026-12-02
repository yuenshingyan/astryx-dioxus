import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';
import {neutral, referenceTable} from './fixtures/table-row-closure/reference.mjs';

const clip = {x: 0, y: 0, width: 280, height: 180, scale: 1};

function mountCapture({width, height}, scheme, {surface, ink}, settings, markup) {
  const host = document.createElement('div');
  host.id = 'table-row-capture';
  host.style.cssText = `position:fixed;inset:0 auto auto 0;z-index:2147483647;` +
    `box-sizing:border-box;width:${width}px;height:${height}px;padding:8px;direction:ltr;` +
    `background:${surface};color:${ink};color-scheme:${scheme};font:400 18px/1.4286 Figtree;`;
  if (markup !== null) {
    host.innerHTML = markup;
  } else if (settings === null) {
    host.innerHTML = '<table style="border-spacing:0;text-align:start"><tbody></tbody></table>';
    host.querySelector('tbody').append(document.getElementById('project-hours-row').cloneNode(true));
  } else {
    host.dataset.astryxTheme = 'neutral';
    const table = document.getElementById('quarterly-table').cloneNode(true);
    table.removeAttribute('id');
    table.removeAttribute('style'); // Remove the showcase's caller-supplied minimum width.
    const body = table.tBodies[0];
    [...body.rows].slice(3).forEach(row => row.remove());
    for (const row of table.rows) [...row.cells].slice(2).forEach(cell => cell.remove());
    table.append(document.getElementById('project-table-footer').cloneNode(true));
    table.dataset.dividers = settings.dividers;
    table.toggleAttribute('data-striped', settings.isStriped);
    table.toggleAttribute('data-hover', settings.hasHover);
    host.append(table);
  }
  // Keep the source nodes addressable by their showcase IDs across captures.
  host.querySelectorAll('[id]').forEach(element => element.removeAttribute('id'));
  document.getElementById(host.id)?.remove();
  document.body.append(host);
  const {left, top, right, bottom, width: tableWidth, height: tableHeight} = host.querySelector('table').getBoundingClientRect();
  return tableWidth > 0 && tableHeight > 0 && left >= 8 && top >= 8 && right <= width - 8 && bottom <= height - 8;
}

async function firstPixelMismatch(reference, output, {width, height}) {
  async function decode(png) {
    const image = new Image();
    image.src = `data:image/png;base64,${png}`;
    await image.decode();
    if (image.width !== width || image.height !== height) throw new Error('Unexpected capture size');
    const canvas = new OffscreenCanvas(width, height).getContext('2d');
    canvas.drawImage(image, 0, 0);
    return canvas.getImageData(0, 0, width, height).data;
  }
  const [expected, actual] = await Promise.all([decode(reference), decode(output)]);
  const rgba = (pixels, i) => Array.from(pixels.subarray(i, i + 4));
  let hasPaint = false;
  for (let i = 0; i < expected.length; i += 4) {
    for (let c = 0; c < 4; c++) {
      hasPaint ||= expected[i + c] !== expected[c];
      if (expected[i + c] !== actual[i + c]) {
        return {x: (i / 4) % width, y: Math.floor(i / 4 / width), expected: rgba(expected, i), actual: rgba(actual, i)};
      }
    }
  }
  return hasPaint ? null : {error: 'blank reference'};
}

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8173'});
  await waitFor(`['project-hours-row', 'project-table-footer', 'quarterly-table'].every(id => document.getElementById(id))`);
  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'reduce'}]});
  assert.equal(await evaluate(`matchMedia('(hover: hover)').matches`), true, 'desktop hover media query');
  for (const weight of [400, 600, 700]) {
    assert.equal(await evaluate(`document.fonts.load('${weight} 14px Figtree').then(faces =>
      faces.some(face => face.status === 'loaded'))`), true, `local Figtree weight ${weight} loaded`);
  }

  const captureRoot = `document.getElementById('table-row-capture')`;
  const capture = async (scheme, colors, settings, markup, states, label) => {
    const args = [clip, scheme, colors, settings, markup].map(value => JSON.stringify(value));
    assert.equal(await evaluate(`(${mountCapture})(${args.join(',')})`), true, `${label}: full table fits the clip`);
    const images = [];
    for (const index of states) {
      const row = `${captureRoot}.querySelector('tbody').rows[${index}]`;
      const point = index === null ? {x: 2, y: 2} : await evaluate(`(() => {
        const {left, width, top, height} = ${row}.getBoundingClientRect();
        return {x: left + width / 2, y: top + height / 2};
      })()`);
      await send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...point});
      await waitFor(index === null ? `!${captureRoot}.querySelector('tr:hover')` : `${row}.matches(':hover')`);
      await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
      const {data} = await send('Page.captureScreenshot', {format: 'png', clip});
      images.push(data);
    }
    return images;
  };

  const toggles = [false, true];
  const cases = [null, ...['rows', 'columns', 'grid', 'none'].flatMap(dividers =>
    toggles.flatMap(isStriped => toggles.map(hasHover => ({dividers, isStriped, hasHover}))))];
  for (const [scheme, colors] of Object.entries(neutral)) {
    for (const settings of cases) {
      const label = settings === null ? `${scheme}/standalone` :
        `${scheme}/${settings.dividers}/striped=${settings.isStriped}/hover=${settings.hasHover}`;
      const states = [null, settings === null ? 0 : 1];
      if (settings?.hasHover && settings.isStriped) states.push(0);
      const expected = await capture(scheme, colors, settings, referenceTable(settings, colors), states, label);
      if (settings?.hasHover) {
        assert.notEqual(expected[0], expected.at(-1), `${label}: reference must show hover on an unstriped row`);
      }
      const actual = await capture(scheme, colors, settings, null, states, label);
      for (const [i, state] of states.entries()) {
        const args = [expected[i], actual[i], clip].map(value => JSON.stringify(value));
        const mismatch = await evaluate(`(${firstPixelMismatch})(${args.join(',')})`);
        assert.equal(mismatch, null, `${label}/${state === null ? 'idle' : `body row ${state + 1} hovered`}: ${JSON.stringify(mismatch)}`);
      }
    }
  }
  assert.deepEqual(exceptions, []);
  console.log('TableRow: standalone and inherited stripe, hover, and divider captures match the pinned Neutral source replay');
});
