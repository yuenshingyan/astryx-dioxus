import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8179'});
  const select = selector => `document.querySelector(${JSON.stringify(selector)})`;
  const preview = select('#drawer-header-preview');
  const inlineHost = select('#drawer-header-inline-host');
  await waitFor(`${preview} && ${inlineHost}`);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');

  assert.deepEqual(await evaluate(`(() => {
    const band = ${preview};
    const end = band.querySelector('.astryx-drawer-header-end-content');
    const css = getComputedStyle(end);
    return [band.querySelector('h2').textContent, band.textContent.includes('web-prod-04'),
      getComputedStyle(band).borderBlockEndWidth, end.dataset.compensation,
      css.marginInlineEnd, css.marginBlockStart, css.marginBlockEnd];
  })()`), ['Host details', true, '1px', 'all', '-8px', '-8px', '-8px']);

  // This checks the structured preview's behavior, not pinned raster parity.
  assert.deepEqual(await evaluate(`(() => {
    const band = ${preview};
    const panel = band.closest('.astryx-layout-root');
    const row = band.querySelector('.astryx-drawer-header');
    const title = row.querySelector('.astryx-drawer-header-title-block');
    const end = row.querySelector('.astryx-drawer-header-end-content');
    const body = panel.querySelector('.astryx-layout-content');
    return [row.children.length, row.firstElementChild === title,
      title.nextElementSibling === end, end.querySelectorAll('button').length,
      end.querySelectorAll('.astryx-drawer-header-close-icon').length,
      body.textContent.trim(), getComputedStyle(panel).borderRadius,
      panel.querySelectorAll('dialog').length];
  })()`), [2, true, true, 1, 1, 'Drawer body content goes here.', '0px', 0]);
  await evaluate(`${preview}.querySelector('button[aria-label="Close"]').click()`);
  assert.deepEqual(await evaluate(`(() => {
    const band = ${preview};
    return [!!band, band.querySelector('h2').textContent,
      document.querySelectorAll('#drawer-header-examples dialog[data-open="true"]').length];
  })()`), [true, 'Host details', 0], 'preview Close is a sample callback, not an overlay dismissal');

  assert.deepEqual(await evaluate(`(() => {
    const band = ${inlineHost};
    const end = band.querySelector('.astryx-drawer-header-end-content');
    return [band.querySelector('h2').textContent, band.textContent.includes('us-east-1'),
      end.querySelector('.astryx-badge').textContent.trim(), end.querySelectorAll('button').length,
      end.hasAttribute('data-compensation')];
  })()`), ['web-prod-04', true, 'Healthy', 0, false]);

  // SSR checks prop-to-attribute mapping; exercise the stylesheet's axes on a live slot.
  for (const direction of ['ltr', 'rtl']) {
    for (const mode of [null, 'inline', 'block', 'all']) {
      const inline = mode === 'inline' || mode === 'all' ? '-8px' : '0px';
      const block = mode === 'block' || mode === 'all' ? '-8px' : '0px';
      assert.deepEqual(await evaluate(`(() => {
        const band = ${inlineHost};
        const slot = band.querySelector('.astryx-drawer-header-end-content');
        band.dir = '${direction}';
        const mode = ${JSON.stringify(mode)};
        if (mode === null) slot.removeAttribute('data-compensation');
        else slot.dataset.compensation = mode;
        const css = getComputedStyle(slot);
        const margins = [css.marginLeft, css.marginRight, css.marginTop, css.marginBottom];
        band.removeAttribute('dir');
        slot.removeAttribute('data-compensation');
        return margins;
      })()`), direction === 'ltr' ? ['0px', inline, block, block] : [inline, '0px', block, block],
      `${direction}: ${mode ?? 'uncompensated'}`);
    }
  }

  for (const {triggerId, label, title, inset, focusTarget} of [
    {triggerId: 'drawer-header-close-trigger', label: 'Details', title: 'Details', inset: 16,
      focusTarget: '.astryx-drawer__content'},
    {triggerId: 'drawer-header-host-trigger', label: 'Host details: web-prod-04', title: 'web-prod-04', inset: 12,
      focusTarget: '#drawer-header-readiness'},
  ]) {
    const trigger = select(`#${triggerId}`);
    const drawer = select(`#drawer-header-examples dialog[aria-label="${label}"]`);
    await evaluate(`${trigger}.focus(); ${trigger}.click()`);
    await waitFor(`${drawer}?.matches(':modal') && !${drawer}.getAnimations().length`);
    assert.deepEqual(await evaluate(`(() => {
      const drawer = ${drawer};
      const surface = drawer.querySelector('.astryx-drawer__content');
      const band = surface.querySelector(':scope > .astryx-layout > .astryx-layout__inner > .astryx-layout-header');
      const row = band.querySelector('.astryx-drawer-header');
      const title = row.querySelector('h2');
      const body = surface.querySelector('.astryx-layout-content');
      const outer = surface.getBoundingClientRect();
      const inner = row.getBoundingClientRect();
      return [document.activeElement === drawer.querySelector('${focusTarget}'),
        title.textContent, title.hasAttribute('data-autofocus'), title.hasAttribute('tabindex'),
        drawer.hasAttribute('aria-labelledby'), drawer.querySelectorAll('button').length,
        Math.round(inner.left - outer.left), Math.round(outer.right - inner.right),
        Math.round(inner.top - outer.top), getComputedStyle(band).borderBlockEndWidth,
        getComputedStyle(body).paddingInlineStart, getComputedStyle(body).paddingBlockStart];
    })()`), [true, title, false, false, false, 1, inset, inset, inset, '0px', `${inset}px`, '0px']);

    if (triggerId === 'drawer-header-host-trigger') {
      assert.deepEqual(await evaluate(`(() => {
        const drawer = ${drawer};
        const end = drawer.querySelector('.astryx-drawer-header-end-content');
        const badge = end.querySelector('.astryx-badge');
        const close = end.querySelector('button[aria-label="Close"]');
        return [drawer.querySelector('.astryx-drawer-header-title-block .astryx-text').textContent,
          badge.textContent.trim(), badge.dataset.variant,
          !!(badge.compareDocumentPosition(close) & Node.DOCUMENT_POSITION_FOLLOWING),
          drawer.querySelector('#drawer-header-readiness').textContent];
      })()`), ['us-east-1', 'Healthy', 'success', true, 'All 6 instances are passing readiness checks.']);
      assert.deepEqual(await evaluate(`(() => {
        const drawer = ${drawer};
        const end = drawer.querySelector('.astryx-drawer-header-end-content');
        const badge = end.querySelector('.astryx-badge');
        const close = end.querySelector('button[aria-label="Close"]');
        const statusRect = badge.getBoundingClientRect();
        const closeRect = close.getBoundingClientRect();
        return [badge.checkVisibility(), close.checkVisibility(),
          statusRect.width > 0 && statusRect.height > 0,
          closeRect.width > 0 && closeRect.height > 0,
          statusRect.right <= closeRect.left,
          end.querySelectorAll('button').length === 1];
      })()`), [true, true, true, true, true, true],
      'DrawerHeader:09: visible status precedes the trailing Close in the rendered LTR row (not raster parity)');
    }

    const {nodes} = await send('Accessibility.getFullAXTree');
    for (const [role, name] of [['dialog', label], ['heading', title], ['button', 'Close']]) {
      assert.ok(nodes.some(node => !node.ignored && node.role?.value === role && node.name?.value === name),
        `Missing accessible ${role}: ${name}`);
    }
    await evaluate(`${drawer}.querySelector('button[aria-label="Close"]').focus()`);
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Enter', code: 'Enter', text: '\r', windowsVirtualKeyCode: 13});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13});
    await waitFor(`${drawer}.dataset.open === 'false' && !${drawer}.matches(':modal') && document.activeElement === ${trigger}`);

    // Reopen the same controlled example and activate its visible exit with a
    // real pointer path, independently of Escape/backdrop dismissal.
    await evaluate(`${trigger}.click()`);
    await waitFor(`${drawer}?.matches(':modal') && !${drawer}.getAnimations().length`);
    const point = await evaluate(`(() => {
      const close = ${drawer}.querySelector('button[aria-label="Close"]');
      const rect = close.getBoundingClientRect();
      const x = rect.left + rect.width / 2;
      const y = rect.top + rect.height / 2;
      return {x, y, visible: close.checkVisibility(),
        hit: close.contains(document.elementFromPoint(x, y))};
    })()`);
    assert.equal(point.visible, true, `${triggerId}: Close is visible after reopening`);
    assert.equal(point.hit, true, `${triggerId}: Close is pointer reachable`);
    await send('Input.dispatchMouseEvent', {type: 'mousePressed', x: point.x, y: point.y,
      button: 'left', clickCount: 1});
    await send('Input.dispatchMouseEvent', {type: 'mouseReleased', x: point.x, y: point.y,
      button: 'left', clickCount: 1});
    await waitFor(`${drawer}.dataset.open === 'false' && !${drawer}.matches(':modal') && document.activeElement === ${trigger}`);
    assert.equal(await evaluate(`${drawer}.dataset.open`), 'false',
      `${triggerId}: visible Close requests false through the caller's controlled state`);
  }
  assert.deepEqual(exceptions, []);
  console.log('DrawerHeader: named examples, logical compensation, single inset, Drawer name and focus, and controlled close passed');
});
