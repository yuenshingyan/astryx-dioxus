import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// These are live geometry/interaction assertions, not pinned raster or iOS evidence.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8216'});
  await waitFor(`document.getElementById('project-filter')?.parentElement.querySelector('.astryx-input-clear-button')`);
  await evaluate('document.fonts.ready');
  await evaluate(`document.getElementById('text-input-toggle-loading').click()`);
  await waitFor(`document.getElementById('project-loading-filter').getAttribute('aria-busy') === 'true'`);

  // Include the pinned Search host, a busy TextInput and a different input owner.
  for (const selector of [
    '#project-filter', '#project-loading-filter', '#number-input-clearable input',
  ]) {
    for (const direction of ['ltr', 'rtl']) {
      for (const width of [300, 96]) {
        const geometry = await evaluate(`(() => {
          const input = document.querySelector(${JSON.stringify(selector)});
          const button = input.parentElement.querySelector('.astryx-input-clear-button');
          if (!button) throw new Error('Missing clear host: ${selector}');
          const host = button.parentElement;
          const savedStyle = host.getAttribute('style');
          const savedDir = host.getAttribute('dir');
          host.style.width = '${width}px'; host.style.flex = 'none'; host.dir = '${direction}';
          try {
            const glyph = button.querySelector('.astryx-input-clear-icon');
            const probe = document.createElement('span');
            probe.style.color = 'var(--color-icon-secondary)'; host.append(probe);
            const box = button.getBoundingClientRect();
            const iconBox = glyph.getBoundingClientRect();
            const result = [box.width, box.height, getComputedStyle(button).flexShrink,
              iconBox.width, iconBox.height, getComputedStyle(glyph).color === getComputedStyle(probe).color];
            probe.remove();
            return result;
          } finally {
            if (savedStyle === null) host.removeAttribute('style'); else host.setAttribute('style', savedStyle);
            if (savedDir === null) host.removeAttribute('dir'); else host.setAttribute('dir', savedDir);
          }
        })()`);
        assert.deepEqual(geometry, [20, 20, '0', 16, 16, true], `${selector}, ${direction}, ${width}px`);
      }
    }
  }

  await evaluate(`document.getElementById('text-input-toggle-loading').click()`);
  await waitFor(`!document.getElementById('project-loading-filter').hasAttribute('aria-busy')`);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'reduce'}]});
  await evaluate(`(() => {
    window.fieldClearFocusCalls = [];
    window.fieldClearClickCount = 0;
    window.fieldClearNativeFocus = HTMLElement.prototype.focus;
    document.addEventListener('click', event => {
      if (event.target.closest?.('.astryx-input-clear-button')) {
        window.fieldClearClick = event;
        window.fieldClearClickCount++;
      }
    }, true);
    HTMLElement.prototype.focus = function(options) {
      const result = window.fieldClearNativeFocus.call(this, options);
      if (this.id === 'project-filter') window.fieldClearFocusCalls.push({
        duringClick: !!window.fieldClearClick?.eventPhase,
        preventScroll: options?.preventScroll === true,
        focused: document.activeElement === this,
      });
      return result;
    };
  })()`);
  try {
    const point = await evaluate(`(() => {
      const input = document.getElementById('project-filter');
      input.scrollIntoView({block: 'center'});
      document.activeElement?.blur();
      const box = input.parentElement.querySelector('.astryx-input-clear-button').getBoundingClientRect();
      window.fieldClearScroll = [scrollX, scrollY];
      return {x: box.x + box.width / 2, y: box.y + box.height / 2};
    })()`);
    await send('Input.dispatchMouseEvent', {type: 'mousePressed', ...point, button: 'left', clickCount: 1});
    assert.deepEqual(await evaluate(`(() => {
      const button = document.querySelector('#project-filter ~ .astryx-input-clear-button');
      const style = getComputedStyle(button);
      return [matchMedia('(prefers-reduced-motion: reduce)').matches,
        button.matches(':active'), style.transform, style.transitionDuration];
    })()`), [true, true, 'none', '0s'], 'reduced-motion mouse press has no scale or transition');
    await send('Input.dispatchMouseEvent', {type: 'mouseReleased', ...point, button: 'left', clickCount: 1});
    await waitFor(`document.getElementById('project-filter').value === '' && !document.querySelector('#project-filter ~ .astryx-input-clear-button')`);
    assert.deepEqual(await evaluate('[scrollX, scrollY]'), await evaluate('window.fieldClearScroll'), 'pointer clear does not jump page scroll');
    assert.equal(await evaluate('window.fieldClearClickCount'), 1);
    assert.ok(await evaluate(`window.fieldClearFocusCalls.some(call => call.duringClick && call.preventScroll && call.focused)`), 'focus is synchronous inside click with preventScroll');
    assert.equal(await evaluate('document.activeElement.id'), 'project-filter');

    await send('Input.insertText', {text: 'Retyped filter'});
    await waitFor(`document.getElementById('project-filter').value === 'Retyped filter' && document.querySelector('#project-filter ~ .astryx-input-clear-button')`);
    // detail=0 is also used by the shared touch band's programmatic click. This
    // tests that path's synchronous focus, not a physical touch or keyboard.
    assert.ok(await evaluate(`(() => {
      const input = document.getElementById('project-filter');
      input.blur();
      input.parentElement.querySelector('.astryx-input-clear-button').click();
      return document.activeElement === input;
    })()`), 'detail-zero click returns focus before click() returns');
    await waitFor(`document.getElementById('project-filter').value === ''`);
    assert.equal(await evaluate('window.fieldClearClickCount'), 2);
  } finally {
    await evaluate('HTMLElement.prototype.focus = window.fieldClearNativeFocus');
    await send('Emulation.setEmulatedMedia', {features: []});
  }
  assert.deepEqual(exceptions, []);
  console.log('Field clear: cross-host geometry/ink, reduced-motion mouse press, synchronous preventScroll focus and retyping passed');
});
