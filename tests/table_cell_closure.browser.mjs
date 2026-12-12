import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

const clip = {x: 0, y: 0, width: 272, height: 128, scale: 1};

// Meta Astryx 476a3153417dbf75c565f7df05b0784e94ddd59e:
// packages/themes/neutral/src/{neutralTheme.ts,neutralPaletteRefs.generated.ts}.
const palette = {
  light: {surface: '#ffffff', ink: '#000000', border: '#00000014'},
  dark: {surface: '#262626', ink: '#ffffff', border: '#ffffff1a'},
};
// TableCell.tsx densityStyles resolved against tokens.stylex.ts at a 16px root.
const padding = {compact: '4px 8px', balanced: '8px 12px', spacious: '12px 16px'};

function reference(density, dividers, {border}) {
  if (density === null) return '<table style="border-spacing:0"><tbody><tr><td>8</td></tr></tbody></table>';

  // Independent replay of the pinned children-mode BaseTable and TableCell
  // styles, without a container inset, glide, or context menu. The sample
  // copy and the numeric alignment are from the port's quarterly fixture.
  const rows = [['Revenue', '$1.2M'], ['Users', '12,400']];
  const rule = `1px solid ${border}`;
  const body = rows.map((row, i) => '<tr>' + row.map((value, j) => {
    const styles = [
      `padding:${padding[density]}`, 'font-size:14px', 'box-sizing:border-box',
      'vertical-align:middle', 'max-width:0', 'overflow:hidden',
      'overflow-wrap:break-word', 'word-break:break-word',
    ];
    if (i === 0 && ['rows', 'grid'].includes(dividers)) styles.push(`border-bottom:${rule}`);
    if (j === 0 && ['columns', 'grid'].includes(dividers)) styles.push(`border-inline-end:${rule}`);
    if (j === 1) styles.push('text-align:end');
    return `<td style="${styles.join(';')}">${value}</td>`;
  }).join('') + '</tr>').join('');
  return `<table style="width:100%;border-collapse:collapse;border-spacing:0;table-layout:auto"><tbody>${body}</tbody></table>`;
}

function mountCapture(clip, scheme, {surface, ink}, density, dividers, markup) {
  const host = document.createElement('div');
  host.id = 'table-cell-capture';
  // Same caller typeface and inherited line-height in both captures. The
  // larger inherited size makes losing the cell's own body-size rule visible.
  host.style.cssText = `position:fixed;inset:0 auto auto 0;z-index:2147483647;` +
    `box-sizing:border-box;width:${clip.width}px;height:${clip.height}px;padding:8px;` +
    `background:${surface};color:${ink};color-scheme:${scheme};direction:ltr;` +
    `font:400 18px/1.4286 Figtree;`;
  if (markup !== null) {
    host.innerHTML = markup;
  } else if (density === null) {
    host.innerHTML = '<table style="border-spacing:0"><tbody><tr></tr></tbody></table>';
    const cell = document.getElementById('project-hours-cell').cloneNode(true);
    cell.removeAttribute('id');
    host.querySelector('tr').append(cell);
  } else {
    host.dataset.astryxTheme = 'neutral';
    const table = document.getElementById('quarterly-table').cloneNode(true);
    table.removeAttribute('id');
    table.removeAttribute('style'); // Remove the showcase's caller-supplied minimum width.
    table.tHead.remove(); // Header paint belongs to TableHeaderCell, not TableCell.
    const body = table.tBodies[0];
    [...body.rows].slice(2).forEach(row => row.remove());
    for (const row of body.rows) [...row.cells].slice(2).forEach(cell => cell.remove());
    table.dataset.density = density;
    table.dataset.dividers = dividers;
    host.append(table);
  }
  document.getElementById(host.id)?.remove();
  document.body.append(host);
  const {left, top, right, bottom, width, height} = host.querySelector('table').getBoundingClientRect();
  return width > 0 && height > 0 && left >= 8 && top >= 8 && right <= clip.width - 8 && bottom <= clip.height - 8;
}

async function comparePngs(reference, output, {width, height}) {
  async function decode(png) {
    const image = new Image();
    image.src = `data:image/png;base64,${png}`;
    await image.decode();
    if (image.width !== width || image.height !== height) throw new Error('Capture size mismatch');
    const ctx = new OffscreenCanvas(width, height).getContext('2d');
    ctx.drawImage(image, 0, 0);
    return ctx.getImageData(0, 0, width, height).data;
  }
  const [expected, actual] = await Promise.all([decode(reference), decode(output)]);
  const rgba = (pixels, i) => Array.from(pixels.subarray(i, i + 4));
  let hasInk = false;
  for (let i = 0; i < expected.length; i += 4) {
    if (expected[i] !== expected[0]) hasInk = true;
    if (expected.subarray(i, i + 4).some((value, channel) => value !== actual[i + channel])) {
      return {x: (i / 4) % width, y: Math.floor(i / 4 / width), expected: rgba(expected, i), actual: rgba(actual, i)};
    }
  }
  return hasInk ? null : {error: 'blank reference'};
}

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8171'});
  await waitFor('!!document.querySelector("#quarterly-table tbody td") && !!document.getElementById("project-hours-cell")');
  assert.equal(await evaluate(`document.fonts.load('400 14px Figtree').then(faces =>
    faces.some(face => face.status === 'loaded'))`), true, 'use the local Figtree face, never a fallback');

  const cases = [[null, null], ...Object.keys(padding).flatMap(density =>
    ['rows', 'columns', 'grid', 'none'].map(dividers => [density, dividers]))];
  for (const [scheme, colors] of Object.entries(palette)) {
    const referenceCaptures = new Set();
    for (const [density, dividers] of cases) {
      const label = `${scheme}/${density ?? 'standalone'}/${dividers ?? 'native'}`;
      const capture = async markup => {
        const args = [clip, scheme, colors, density, dividers, markup].map(value => JSON.stringify(value));
        assert.equal(await evaluate(`(${mountCapture})(${args.join(',')})`), true, `${label}: table fits the clip`);
        await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
        const {data} = await send('Page.captureScreenshot', {format: 'png', clip});
        return data;
      };
      const expected = await capture(reference(density, dividers, colors));
      assert.ok(!referenceCaptures.has(expected), `${label}: distinct reference capture`);
      referenceCaptures.add(expected);
      const actual = await capture(null);
      const mismatch = await evaluate(`(${comparePngs})(${JSON.stringify(expected)},${JSON.stringify(actual)},${JSON.stringify(clip)})`);
      assert.equal(mismatch, null, `${label}: ${JSON.stringify(mismatch)}`);
    }
  }
  assert.deepEqual(exceptions, []);
  console.log('TableCell closure: standalone and all parent density/divider combinations match the pinned light/dark raster replay');
});
