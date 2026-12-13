import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

async function checkForcedColorShapes(send, evaluate) {
  await send('Emulation.setEmulatedMedia', {features: [{name: 'forced-colors', value: 'active'}]});
  assert.equal(await evaluate(`matchMedia('(forced-colors: active)').matches`), true);
  for (const direction of ['ltr', 'rtl']) {
    const dots = await evaluate(`(() => {
      const row = document.getElementById('avatar-dot-shape-tiers');
      row.dir = '${direction}';
      row.scrollIntoView({block: 'center', behavior: 'instant'});
      return Array.from(row.querySelectorAll('.astryx-avatar-status-dot'), dot => {
        const {x, y, width, height} = dot.getBoundingClientRect();
        const paint = getComputedStyle(dot);
        return {x, y, width, height, variant: dot.dataset.variant, border: parseFloat(paint.borderTopWidth),
          plate: paint.backgroundColor, ink: paint.color, rim: paint.borderTopColor};
      });
    })()`);
    assert.deepEqual(dots.map(({width, height, border, variant}) => [width, height, border, variant]),
      [[10, 1], [20, 2], [32, 4]].flatMap(([size, border]) =>
        ['success', 'neutral', 'error'].map(variant => [size, size, border, variant])));
    for (let i = 0; i < dots.length; i += 3) {
      const [filled, ring, barred] = dots.slice(i, i + 3);
      assert.notEqual(filled.plate, ring.plate);
      assert.equal(barred.plate, filled.plate);
      assert.equal(barred.ink, ring.plate);
      assert.equal(ring.ink, filled.plate);
      assert.ok([filled, ring, barred].every(dot => dot.rim === ring.plate));
    }

    // Sample the real compositor output; computed SVG stroke metadata alone can't prove the marks painted.
    const {data} = await send('Page.captureScreenshot', {format: 'png'});
    const samples = await evaluate(`(async () => {
      const image = new Image();
      image.src = 'data:image/png;base64,${data}';
      await image.decode();
      const canvas = document.createElement('canvas');
      canvas.width = image.width;
      canvas.height = image.height;
      const ctx = canvas.getContext('2d', {willReadFrequently: true});
      ctx.drawImage(image, 0, 0);
      const sample = (x, y) => {
        const [r, g, b] = ctx.getImageData(Math.floor(x), Math.floor(y), 1, 1).data;
        return (r + g + b) / 3;
      };
      return ${JSON.stringify(dots)}.map(({x, y, width, height, border}) => {
        const cx = x + width / 2;
        const cy = y + height / 2;
        return {
          center: [cy - 0.5, cy, cy + 0.5].map(y => sample(cx, y)),
          top: [0, 1, 2].map(offset => sample(cx, y + border + offset)),
          plate: sample(cx, cy - (height - 2 * border) / 4),
        };
      });
    })()`);
    for (let i = 0; i < samples.length; i += 3) {
      const [filled, ring, barred] = samples.slice(i, i + 3);
      const contrast = Math.abs(filled.center[0] - ring.center[0]);
      const description = `${direction}, ${dots[i].width}px: ${JSON.stringify({filled, ring, barred})}`;
      assert.ok(contrast >= 64, description);
      const threshold = contrast / 4; // Allow partial coverage of a one-pixel stroke.
      assert.ok(filled.center.every(value => Math.abs(value - filled.plate) < threshold), description);
      assert.ok(ring.top.some(value => Math.abs(value - filled.plate) < contrast - threshold), description);
      assert.ok(Math.abs(barred.plate - filled.plate) < threshold, description);
      assert.ok(barred.center.some(value => Math.abs(value - filled.plate) > threshold), description);
    }
  }
}

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8123'});
  await waitFor('!!document.getElementById("avatar-dot-busy")');
  for (const scheme of ['light','dark']) {
    const actual = await evaluate(`(() => {
      document.getElementById('avatar-status-dot-examples').style.colorScheme = '${scheme}';
      return ['online','away','busy'].map(id => {
        const root = document.getElementById('avatar-dot-'+id);
        const style = getComputedStyle(root);
        const glyph = root.querySelector('svg');
        return [root.offsetWidth,root.offsetHeight,style.borderTopWidth,style.backgroundColor,
          glyph?.dataset.shape ?? null,glyph?.getAttribute('aria-hidden') ?? null];
      });
    })()`);
    const paint = scheme === 'light' ? ['rgb(25, 129, 0)','rgb(255, 255, 255)','rgb(201, 48, 58)'] : ['rgb(100, 175, 76)','rgb(38, 38, 38)','rgb(255, 112, 93)'];
    assert.deepEqual(actual, [[10,10,'1px',paint[0],null,null],[10,10,'1px',paint[1],'ring','true'],[10,10,'1px',paint[2],'minus','true']]);
  }
  for (const [id, names, labels] of [
    ['showcase', ['Online User', 'Away User', 'Busy User'], ['Online', 'Away', 'Busy']],
    ['variants', ['Ana Silva', 'Ben Okafor', 'Cleo Marsh'], ['Online', 'Away', 'Do not disturb']],
  ]) {
    const row = `document.getElementById('avatar-dot-${id}')`;
    // Avatar also renders a sibling tooltip host; measure the native avatar roots.
    await waitFor(`${row}.querySelectorAll(':scope > .astryx-avatar')[2]?.getAttribute('aria-label') === '${names[2]}, ${labels[2]}'`);
    const metrics = await evaluate(`(() => {
      const row = ${row};
      return {
        gap: getComputedStyle(row).columnGap,
        alignment: getComputedStyle(row).alignItems,
        avatars: Array.from(row.querySelectorAll(':scope > .astryx-avatar'), avatar => {
          const dot = avatar.querySelector('.astryx-avatar__status .astryx-avatar-status-dot');
          const glyph = dot.querySelector('svg');
          return [avatar.getAttribute('aria-label'), avatar.offsetWidth, dot.offsetWidth, dot.dataset.variant,
            glyph?.dataset.shape ?? null, glyph?.firstElementChild.getAttribute('stroke-width') ?? null];
        }),
      };
    })()`);
    assert.equal(metrics.avatars.length, 3);
    assert.equal(metrics.alignment, 'center');
    assert.equal(metrics.gap, await evaluate('getComputedStyle(document.documentElement).fontSize'));
    assert.deepEqual(metrics.avatars, [
      [`${names[0]}, ${labels[0]}`, 128, 32, 'success', null, null],
      [`${names[1]}, ${labels[1]}`, 128, 32, 'neutral', 'ring', '2'],
      [`${names[2]}, ${labels[2]}`, 128, 32, 'error', 'minus', '2'],
    ]);
  }
  const tierMetrics = await evaluate(`['small', 'medium', 'large'].map(tier => {
    const dot = document.getElementById('avatar-dot-' + tier);
    const icon = dot.querySelector('.astryx-avatar-status-dot-icon');
    return [dot.offsetWidth, dot.offsetHeight, getComputedStyle(dot).borderTopWidth,
      dot.querySelector('[data-shape]')?.dataset.shape ?? null, icon?.offsetWidth ?? null,
      icon?.offsetHeight ?? null, icon?.getAttribute('aria-hidden') ?? null];
  })`);
  assert.deepEqual(tierMetrics, [
    [10, 10, '1px', 'ring', null, null, null],
    [20, 20, '2px', null, 12, 12, 'true'],
    [32, 32, '4px', null, 18, 18, 'true'],
  ]);
  await send('Accessibility.enable');
  const {nodes} = await send('Accessibility.getFullAXTree');
  const avatarNames = ['Online User, Online', 'Away User, Away', 'Busy User, Busy',
    'Ana Silva, Online', 'Ben Okafor, Away', 'Cleo Marsh, Do not disturb'];
  for (const name of ['Online', 'Away', 'Do not disturb', ...avatarNames]) {
    assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'image' && node.name?.value === name), name);
  }
  for (const name of avatarNames) {
    const avatar = nodes.find(node => !node.ignored && node.role?.value === 'image' && node.name?.value === name);
    const descendants = new Set(avatar.childIds ?? []);
    const byId = new Map(nodes.map(node => [node.nodeId, node]));
    for (const id of descendants) {
      const node = byId.get(id);
      assert.ok(node?.ignored, `${name}: an unexpected accessible descendant`);
      for (const child of node.childIds ?? []) descendants.add(child);
    }
  }
  await checkForcedColorShapes(send, evaluate);
  assert.deepEqual(exceptions, []);
  console.log('AvatarStatusDot: standalone paint, template composition, icon tiers, accessible names, and forced-color shapes passed');
});
