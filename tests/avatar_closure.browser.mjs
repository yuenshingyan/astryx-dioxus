import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Behavioral recipe checks only. No DOM or geometry result is raster parity.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8139'});
  await send('Page.bringToFront');
  await waitFor(`document.querySelector('#avatar-action')`);
  const example = title => `([...document.querySelectorAll('#avatar-examples h3')]
    .find(node => node.textContent === ${JSON.stringify(title)}).nextElementSibling)`;
  const group = example('Group');
  await waitFor(`[...${group}.querySelectorAll('img')].every(img => img.complete && img.naturalWidth > 0)`);
  for (const direction of ['ltr', 'rtl']) {
    const rows = await evaluate(`(() => {
      const section = ${group};
      section.dir = '${direction}';
      return [...section.querySelectorAll('[role="group"]')].map(row => {
        const faces = [...row.querySelectorAll('.astryx-avatar--public')];
        const overflow = row.querySelector('.astryx-avatar-group-overflow');
        const boxes = [...faces, overflow].map(node => node.getBoundingClientRect());
        return {
          label: row.getAttribute('aria-label'),
          names: faces.map(face => face.getAttribute('aria-label')),
          sizes: faces.map(face => [face.dataset.size, face.querySelector('img').alt,
            face.querySelector('img').naturalWidth > 0]),
          count: [overflow.textContent, overflow.getAttribute('aria-label')],
          overlaps: boxes.slice(1).map((box, i) => '${direction}' === 'ltr'
            ? boxes[i].right - box.left : box.right - boxes[i].left),
          heights: boxes.map(box => box.height),
          tabStops: row.querySelectorAll('a, button, [tabindex="0"]').length,
        };
      });
    })()`);
    assert.equal(rows.length, 2);
    const names = ['Ami Pena', 'Drew Young', 'Gabriela Fernandez', 'Jihoo Song', 'Nam Tran'];
    for (const [index, row] of rows.entries()) {
      assert.equal(row.label, ['Team members', 'Larger group'][index]);
      assert.deepEqual(row.names, index === 0 ? names : names.slice(0, 3));
      assert.deepEqual(row.count, index === 0 ? ['+3', '3 more'] : ['+8', '8 more']);
      assert.ok(row.sizes.every(size => size[0] === 'lg' && size[1] === '' && size[2]));
      assert.ok(row.overlaps.every(overlap => Math.abs(overlap - 12) < 0.1), JSON.stringify(row));
      assert.ok(row.heights.every(height => height === 52), JSON.stringify(row));
      assert.equal(row.tabStops, 0);
    }
  }
  await evaluate(`${group}.removeAttribute('dir')`);

  const initials = await evaluate(`(() => {
    return [...${example('Initials')}.children].map(row => {
      const face = row.querySelector('.astryx-avatar--public');
      const fallback = face.querySelector('.astryx-avatar-fallback');
      return [face.getAttribute('aria-label'), face.offsetWidth,
        getComputedStyle(fallback, '::before').content.split(' / ')[0],
        face.querySelector('.astryx-avatar__content').getAttribute('aria-hidden'),
        !!face.querySelector('img, svg'), row.querySelector('.astryx-text').textContent];
    });
  })()`);
  assert.deepEqual(initials, [
    ['John Doe', 48, '"JD"', 'true', false, 'First + last'],
    ['Alice', 48, '"A"', 'true', false, 'Single name'],
    ['Bob Smith Johnson', 48, '"BJ"', 'true', false, 'Multi-word'],
    ['Dr. Sarah Connor', 48, '"DC"', 'true', false, 'Prefixed'],
  ]);

  const showcase = example('Showcase');
  await waitFor(`${showcase}.querySelector('.astryx-avatar--public')?.getAttribute('aria-label') === 'Ana Thomas, Online'`);
  await waitFor(`[...${showcase}.querySelectorAll('img')].every(img => img.complete && img.naturalWidth > 0)`);
  const faces = await evaluate(`(() => [...${showcase}.querySelectorAll('.astryx-avatar--public')].map(face => [
    face.getAttribute('aria-label'), face.offsetWidth, !!face.querySelector('img'),
    face.querySelector('.astryx-avatar-status-dot')?.dataset.variant ?? null,
  ]))()`);
  assert.deepEqual(faces, [
    ['Ana Thomas, Online', 128, true, 'success'],
    ['Drew Young', 128, true, null],
    ['Jihoo Song', 128, true, null],
    ['Nam Tran, Busy', 128, true, 'error'],
    ['John Doe', 36, false, null],
  ]);
  assert.deepEqual(exceptions, []);
  console.log('Avatar closure recipes: participant facepiles in LTR/RTL, initials, photos, sizes and mounted statuses passed');
});
