import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Behavioral geometry assertions, not a pinned-upstream raster comparison.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8281'});
  const root = "document.getElementById('more-menu-closure')";
  await waitFor(`${root}?.querySelectorAll('[data-closure-placement]').length === 24`);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  const press = async (key, code, text) => {
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key, code: key, windowsVirtualKeyCode: code, text});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key, code: key, windowsVirtualKeyCode: code});
  };
  const panelFor = trigger => `document.getElementById((${trigger}).getAttribute('aria-controls'))`;
  const defaultTrigger = "document.querySelector('#more-menu-showcase [aria-label=\"More options\"]')";
  await evaluate(`${defaultTrigger}.scrollIntoView({block:'center'}); ${defaultTrigger}.focus()`);
  await waitFor(`${defaultTrigger}.nextElementSibling?.matches('[role=tooltip]:popover-open')`);
  assert.equal(await evaluate(`${defaultTrigger}.nextElementSibling.textContent`), 'More options');
  assert.equal(await evaluate(`${defaultTrigger}.hasAttribute('aria-describedby')`), false,
    'same-label tooltip must not duplicate the accessible name');

  const originalDirection = await evaluate('document.documentElement.getAttribute("dir")');
  for (const direction of ['ltr', 'rtl']) {
    // Exercise whole-document RTL: fixed position-area resolves logical axes
    // against its viewport containing block, not the fixture's local wrapper.
    // Mixed-direction embedding is a separate shared DropdownMenu limitation.
    await evaluate(`document.documentElement.setAttribute('dir', '${direction}')`);
    assert.equal(await evaluate('getComputedStyle(document.documentElement).direction'), direction);
    for (const placement of ['above', 'below', 'start', 'end']) {
      for (const alignment of ['start', 'center', 'end']) {
        const label = `${direction} ${placement} ${alignment}`;
        const trigger = `${root}.querySelector('[aria-label="${label}"]')`;
        const panel = panelFor(trigger);
        await evaluate(`${trigger}.scrollIntoView({block:'center'}); ${trigger}.focus()`);
        await press('Enter', 13, '\r');
        await waitFor(`${panel}.matches(':popover-open') && ${panel}.contains(document.activeElement)`);
        const geometry = await evaluate(`(() => {
          const button = ${trigger}.getBoundingClientRect(), menu = ${panel}.getBoundingClientRect();
          const box = rect => Object.fromEntries(['left','right','top','bottom','width','height'].map(key => [key, rect[key]]));
          return {button: box(button), menu: box(menu), direction: getComputedStyle(${panel}).direction};
        })()`);
        const {button, menu} = geometry;
        assert.equal(geometry.direction, direction, label);
        const isRtl = direction === 'rtl';
        if (placement === 'above') assert.ok(menu.bottom <= button.top, label);
        if (placement === 'below') assert.ok(menu.top >= button.bottom, label);
        if (placement === 'start') assert.ok(isRtl ? menu.left >= button.right : menu.right <= button.left, label);
        if (placement === 'end') assert.ok(isRtl ? menu.right <= button.left : menu.left >= button.right, label);
        let actual, expected;
        if (placement === 'above' || placement === 'below') {
          const edge = alignment === 'center' ? null : ((alignment === 'start') !== isRtl ? 'left' : 'right');
          actual = edge ? menu[edge] : (menu.left + menu.right) / 2;
          expected = edge ? button[edge] : (button.left + button.right) / 2;
        } else {
          const edge = alignment === 'center' ? null : alignment === 'start' ? 'top' : 'bottom';
          actual = edge ? menu[edge] : (menu.top + menu.bottom) / 2;
          expected = edge ? button[edge] : (button.top + button.bottom) / 2;
        }
        assert.ok(Math.abs(actual - expected) <= 1.5,
          `${label}: cross-axis anchor alignment ${actual} != ${expected}`);
        await press('Escape', 27);
        await waitFor(`!${panel}.matches(':popover-open') && document.activeElement === ${trigger}`);
      }
    }
  }

  await evaluate(originalDirection === null
    ? 'document.documentElement.removeAttribute("dir")'
    : `document.documentElement.setAttribute('dir', ${JSON.stringify(originalDirection)})`);

  const trigger = `${root}.querySelector('[data-testid=more-menu-nested]')`;
  const panel = panelFor(trigger);
  assert.equal(await evaluate(`${trigger}.getAttribute('aria-label')`), 'Nested project actions');
  assert.equal(await evaluate(`${trigger}.querySelectorAll('circle').length`), 0);
  assert.equal(await evaluate(`${trigger}.querySelector('[data-testid=more-menu-custom-icon]').textContent`), '◆');
  await evaluate(`${trigger}.scrollIntoView({block:'center'}); ${trigger}.focus()`);
  await press('Enter', 13, '\r');
  await waitFor(`${panel}.matches(':popover-open') && document.activeElement.textContent.trim() === 'Edit'`);
  assert.equal(await evaluate(`${panel}.querySelectorAll('[role=separator]').length`), 1);
  assert.equal(await evaluate(`(() => { const group = ${panel}.querySelector('[role=group]'); return document.getElementById(group.getAttribute('aria-labelledby')).textContent; })()`), 'Project');
  await press('ArrowDown', 40);
  await waitFor("document.activeElement.textContent.includes('Manage')");
  await press('ArrowRight', 39);
  await waitFor("document.activeElement.textContent.trim() === 'Archive'");
  await press('Enter', 13, '\r');
  await waitFor(`${root}.querySelector('output').textContent === 'Archive selected' && !${panel}.matches(':popover-open') && document.activeElement === ${trigger}`);
  assert.deepEqual(exceptions, []);
  console.log('MoreMenu closure: default tooltip, custom icon, nested selection, 24 logical geometry cases');
});
