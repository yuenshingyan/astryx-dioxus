import assert from 'node:assert/strict';
import { withTarget } from './card_metrics.mjs';

await withTarget(async ({ send, evaluate, waitFor, pause, exceptions }) => {
  await send('Page.bringToFront');
  await send('Page.navigate', { url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8082' });
  // The showcase renders the fixture in its initial DOM, before mounting the hook.
  await waitFor('document.querySelector(\'main[data-astryx-theme="astryx"]\') !== null');
  assert.equal(
    await evaluate('!!document.querySelector("main #use-clickable-container-examples #ucc-project")'),
    true,
    'Missing browser fixture: render UseClickableContainerExamples in examples/showcase.rs',
  );
  await waitFor('document.getElementById("ucc-project").hasAttribute("data-pressable-container")');
  await waitFor('document[Symbol.for("astryx.dioxus.button.runtime")]?.records.has(document.getElementById("ucc-quote"))');

  const el = id => `document.getElementById(${JSON.stringify(id)})`;
  const click = id => evaluate(`${el(id)}.click(); void 0`);
  const text = id => `${el(id)}.textContent`;
  const expectText = (id, value) => waitFor(`${text(id)} === ${JSON.stringify(value)}`);
  const hash = value => waitFor(`location.hash === ${JSON.stringify(value)}`);
  const select = id => evaluate(`{
    const range = document.createRange();
    range.selectNodeContents(${el(id)});
    getSelection().removeAllRanges();
    getSelection().addRange(range);
  }`);
  const clearSelection = () => evaluate('getSelection().removeAllRanges()');
  const key = async (key, code) => {
    for (const type of ['keyDown', 'keyUp']) {
      // Chromium needs the Enter character as well as the key identity to run
      // a native button/link's default activation (not just key listeners).
      await send('Input.dispatchKeyEvent', {
        type, key, code: key, windowsVirtualKeyCode: code,
        ...(type === 'keyDown' && key === 'Enter' ? { text: '\r' } : {}),
      });
    }
  };
  const expectFocusOutline = async id => {
    const outline = await evaluate(`(() => {
      const style = getComputedStyle(${el(id)});
      return {
        width: parseFloat(style.outlineWidth),
        style: style.outlineStyle,
        expectedWidth: parseFloat(style.getPropertyValue('--focus-outline-width')),
        expectedStyle: style.getPropertyValue('--focus-outline-style').trim(),
      };
    })()`);
    assert.ok(outline.width > 0, 'keyboard focus paints a nonzero surface outline');
    assert.equal(outline.width, outline.expectedWidth, 'surface uses the shared focus width');
    assert.equal(outline.style, outline.expectedStyle, 'surface uses the shared focus style');
    assert.notEqual(outline.style, 'none');
  };

  // The clipped descendants carry the names and keyboard entry points, not the roots.
  // Establish focus explicitly rather than inheriting another showcase's autofocus.
  await evaluate('document.activeElement?.blur()');
  assert.equal(await evaluate(`${el('ucc-quote')}.matches(':focus-within')`), false);
  // Width alone is not a visibility test: the coordinator reported 3px here,
  // but an outline with style none does not paint regardless of its width.
  assert.equal(await evaluate(`getComputedStyle(${el('ucc-quote')}).outlineStyle`), 'none');
  await evaluate(`{
    const before = document.createElement('button');
    before.id = 'ucc-before';
    ${el('use-clickable-container-examples')}.before(before);
    before.focus();
  }`);
  await key('Tab', 9);
  assert.equal(await evaluate('document.activeElement.textContent'), 'Jump to the quoted message');
  await expectFocusOutline('ucc-quote');
  await key('Enter', 13);
  await expectText('ucc-jumps', 'Jumped 1×');
  await key('Tab', 9);
  assert.equal(await evaluate('document.activeElement.id'), 'ucc-agenda-link');
  await key('Tab', 9);
  assert.equal(await evaluate('document.activeElement.textContent'), 'Open the quoted message');
  await expectFocusOutline('ucc-link');
  await key('Enter', 13);
  await hash('#ucc-message-42');
  await evaluate(`${el('ucc-before')}.remove(); history.replaceState(null, '', location.pathname)`);
  await click('ucc-link');
  await hash('#ucc-message-42');

  await click('ucc-quote-copy');
  await expectText('ucc-jumps', 'Jumped 2×');
  await click('ucc-agenda-link');
  await hash('#ucc-agenda');
  await select('ucc-quote-copy');
  await click('ucc-quote-copy');
  assert.equal(await evaluate(text('ucc-jumps')), 'Jumped 2×');
  await select('ucc-agenda');
  await click('ucc-quote-copy');
  await expectText('ucc-jumps', 'Jumped 3×');
  await clearSelection();

  await click('ucc-project-copy');
  await hash('#project-design-tokens');
  await expectText('ucc-project-opens', 'Project opened 1 time');
  await click('ucc-star');
  await waitFor(`${text('ucc-star')}.trim() === "Starred"`);
  await click('ucc-owner');
  await hash('#team-design-systems');
  assert.equal(await evaluate(text('ucc-project-opens')), 'Project opened 1 time');

  await evaluate('window.uccOpens = []; window.open = (...args) => { window.uccOpens.push(args); return null; };');
  const mouseEvent = (id, type, init) => evaluate(`${el(id)}.dispatchEvent(new MouseEvent(${JSON.stringify(type)}, ${JSON.stringify({ bubbles: true, cancelable: true, ...init })}))`);
  await select('ucc-project-copy');
  await mouseEvent('ucc-project-copy', 'mouseup', { button: 1 });
  await clearSelection();
  await mouseEvent('ucc-owner', 'mouseup', { button: 1 });
  assert.deepEqual(await evaluate('window.uccOpens'), []);
  await mouseEvent('ucc-project-copy', 'mouseup', { button: 1 });
  await mouseEvent('ucc-project-copy', 'click', { ctrlKey: true });
  await mouseEvent('ucc-project-copy', 'click', { metaKey: true });
  await evaluate(`${el('ucc-more')}.open = true`);
  await click('ucc-blank');
  assert.deepEqual(await evaluate('window.uccOpens'), Array.from({ length: 4 }, () => ['#project-design-tokens', '_blank', 'noopener']));
  assert.equal(await evaluate(text('ucc-project-opens')), 'Project opened 1 time');
  await click('ucc-direct');
  await hash('#project-design-tokens');

  // Disabled destinations veto every surface navigation sink, not native child controls.
  await click('ucc-disable-navigation');
  await expectText('ucc-disable-navigation', 'Enable navigation surfaces');
  await evaluate("history.replaceState(null, '', location.pathname)");
  await click('ucc-direct');
  await click('ucc-blank');
  await mouseEvent('ucc-direct', 'mouseup', { button: 1 });
  await mouseEvent('ucc-direct', 'click', { ctrlKey: true });
  await mouseEvent('ucc-direct', 'click', { metaKey: true });
  assert.equal(await evaluate('location.hash'), '', 'disabled href cannot navigate in place');
  assert.equal(await evaluate('window.uccOpens.length'), 4, 'disabled href cannot open tabs');
  await click('ucc-disable-navigation');
  await expectText('ucc-disable-navigation', 'Disable navigation surfaces');
  await click('ucc-direct');
  await hash('#project-design-tokens');

  // Proxy a bubbling native click once, with its original modifiers; then toggle disabled.
  await evaluate(`${el('ucc-proxy-primary')}.addEventListener('click', e => { window.uccProxy = [e.ctrlKey, e.shiftKey, e.button]; })`);
  assert.equal(await mouseEvent('ucc-proxy', 'click', { ctrlKey: true, shiftKey: true }), true);
  await expectText('ucc-proxy-count', 'Primary activations: 1');
  assert.deepEqual(await evaluate('window.uccProxy'), [true, true, 0]);
  await click('ucc-disable');
  await waitFor(`${el('ucc-proxy-primary')}.disabled`);
  await click('ucc-proxy');
  await click('ucc-proxy-secondary-label');
  await expectText('ucc-secondary-count', 'Independent activations: 1');
  assert.equal(await evaluate(text('ucc-proxy-count')), 'Primary activations: 1');
  await click('ucc-disable');
  await waitFor(`!${el('ucc-proxy-primary')}.disabled`);
  await click('ucc-proxy');
  await expectText('ucc-proxy-count', 'Primary activations: 2');
  await select('ucc-proxy');
  await click('ucc-proxy');
  assert.equal(await evaluate(text('ucc-proxy-count')), 'Primary activations: 2', 'selection veto persists without press feedback');
  await clearSelection();
  assert.equal(await evaluate(`${el('ucc-proxy')}.hasAttribute('data-astryx-pressable')`), false);

  const point = id => evaluate(`(() => {
    const element = ${el(id)};
    element.scrollIntoView({ block: 'center', behavior: 'instant' });
    const rect = element.getBoundingClientRect();
    return { x: rect.x + rect.width / 2, y: rect.y + rect.height / 2 };
  })()`);
  const pressState = id => `${el(id)}.getAttribute('data-astryx-press')`;
  const quotePaint = property => evaluate(`getComputedStyle(${el('ucc-quote')}).${property}`);
  const mouse = (type, position) => send('Input.dispatchMouseEvent', {
    type, ...position, pointerType: 'mouse', button: type === 'mouseMoved' ? 'none' : 'left',
    buttons: type === 'mousePressed' ? 1 : 0, clickCount: type === 'mouseMoved' ? 0 : 1,
  });
  await send('Emulation.setTouchEmulationEnabled', { enabled: false });
  const nested = await point('ucc-agenda-link');
  await mouse('mouseMoved', nested);
  const hover = await quotePaint('backgroundColor');
  await mouse('mousePressed', nested);
  assert.equal(await evaluate(pressState('ucc-quote')), null);
  assert.notEqual(await quotePaint('backgroundColor'), hover, 'nested mouse retains the CSS active tint');
  await mouse('mouseReleased', nested);

  await send('Emulation.setTouchEmulationEnabled', { enabled: true, maxTouchPoints: 1 });
  const touch = (type, position) => send('Input.dispatchTouchEvent', {
    type, touchPoints: position ? [{ ...position, id: 1 }] : [],
  });
  const surface = await point('ucc-quote-copy');
  // Press feedback deliberately ignores touch starts in its 150 ms scroll window.
  await pause(200);
  await touch('touchStart', surface);
  await waitFor(`${pressState('ucc-quote')} === 'on'`);
  assert.notEqual(await quotePaint('backgroundImage'), 'none', 'same-element touch paint');
  // A non-primary synthetic pointer bypasses shared gesture routing, proving the
  // returned pointer binding itself clears the registered press on a nested hit.
  await evaluate(`${el('ucc-agenda-link')}.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true, pointerType: 'touch' }))`);
  assert.equal(await evaluate(pressState('ucc-quote')), null);
  await touch('touchCancel');
  await touch('touchStart', await point('ucc-agenda-link'));
  assert.equal(await evaluate(pressState('ucc-quote')), null, 'nested touch does not paint the quote');
  await touch('touchEnd');
  await hash('#ucc-agenda');
  assert.equal(await evaluate(text('ucc-jumps')), 'Jumped 3×');

  // An unregistered surface's own pressed-state implementation is untouched.
  await evaluate(`${el('ucc-proxy')}.setAttribute('data-astryx-press', 'caller-owned')`);
  await touch('touchStart', await point('ucc-proxy-secondary-label'));
  assert.equal(await evaluate(pressState('ucc-proxy')), 'caller-owned');
  await touch('touchEnd');
  await expectText('ucc-secondary-count', 'Independent activations: 2');
  assert.equal(await evaluate(text('ucc-proxy-count')), 'Primary activations: 2');
  assert.deepEqual(exceptions, []);
});
