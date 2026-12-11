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
  const photo = example('Photo');
  await waitFor(`[...${photo}.querySelectorAll('img')].every(img => img.complete && img.naturalWidth > 0)`);
  const photoSizes = await evaluate(`[...${photo}.querySelectorAll('.astryx-avatar--public')].map(face => [
    face.getAttribute('aria-label'), face.dataset.size, face.offsetWidth, face.offsetHeight,
    face.querySelector('img').alt, face.querySelector('img').naturalWidth > 0,
  ])`);
  assert.deepEqual(photoSizes, [
    ['Ami Pena', 'xsm', 20, 20, '', true],
    ['Ana Thomas', 'md', 36, 36, '', true],
    ['Daniela Gimenez', 'lg', 48, 48, '', true],
    ['Gabriela Fernandez', 'xl', 128, 128, '', true],
  ]);
  await waitFor(`document.querySelector('#avatar-photo-failure .astryx-avatar-fallback')`);
  const failure = await evaluate(`(() => {
    const face = document.getElementById('avatar-photo-failure');
    return [face.getAttribute('aria-label'), face.offsetWidth, !!face.querySelector('img, svg'),
      getComputedStyle(face.querySelector('.astryx-avatar-fallback'), '::before').content.split(' / ')[0]];
  })()`);
  assert.deepEqual(failure, ['Ami Pena', 24, false, '"AP"']);

  for (const [title, expected] of [
    ['User Card', [
      ['Itai Jordaan, Online', 48, 'success', ['Itai Jordaan', 'Engineering Lead']],
      ['Margot Schroder, Offline', 48, 'neutral', ['Margot Schroder', 'Product Designer']],
      ['Daniela Gimenez, Busy', 48, 'error', ['Daniela Gimenez', 'Engineering Manager']],
    ]],
    ['Status Dot', [
      ['Itai Jordaan, Online', 128, 'success', []],
      ['Margot Schroder, Offline', 128, 'neutral', []],
      ['Pablo Morales, Busy', 128, 'error', []],
    ]],
  ]) {
    const section = example(title);
    await waitFor(`[...${section}.querySelectorAll('img')].every(img => img.complete && img.naturalWidth > 0)`);
    await waitFor(`${section}.querySelector('.astryx-avatar--public')?.getAttribute('aria-label') === 'Itai Jordaan, Online'`);
    const rows = await evaluate(`(() => [...${section}.querySelectorAll('.astryx-avatar--public')].map(face => [
      face.getAttribute('aria-label'), face.offsetWidth,
      face.querySelector('.astryx-avatar-status-dot').dataset.variant,
      ${JSON.stringify(title)} === 'User Card'
        ? [...face.parentElement.querySelectorAll('.astryx-text')].map(text => text.textContent) : [],
    ]))()`);
    assert.deepEqual(rows, expected);
    assert.equal(await evaluate(`[...${section}.querySelectorAll('img')].every(img => img.alt === '')`), true);
    if (title === 'User Card') {
      const layouts = await evaluate(`[...${section}.children].map(row => {
        const face = row.querySelector('.astryx-avatar--public').getBoundingClientRect();
        const texts = [...row.querySelectorAll('.astryx-text')];
        const name = texts[0].getBoundingClientRect();
        const role = texts[1].getBoundingClientRect();
        return [face.right <= name.left, name.bottom <= role.top,
          getComputedStyle(texts[0]).fontWeight, texts[1].dataset.type, texts[1].dataset.color];
      })`);
      assert.deepEqual(layouts, Array(3).fill([true, true, '700', 'supporting', 'secondary']));
    }
  }
  assert.deepEqual(exceptions, []);
  console.log('Avatar closure recipes: facepiles, initials, photo sizes/failure, user-card rows and availability passed');
});
