import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

const url = process.env.USE_INPUT_CONTAINER_SHOWCASE_URL
  ?? process.env.SHOWCASE_URL
  ?? 'http://127.0.0.1:8080';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  const {errorText} = await send('Page.navigate', {url});
  assert.equal(errorText, undefined, `Could not load showcase at ${url}: ${errorText}`);
  try {
    await waitFor("Boolean(document.getElementById('use-input-container-examples'))");
  } catch (cause) {
    throw new Error(
      `useInputContainer fixture did not mount at ${url}. Check that examples/showcase.rs renders UseInputContainerExamples.`,
      {cause},
    );
  }
  await evaluate(`
    window.uic = suffix => document.getElementById('uic-' + suffix);
    window.active = () => document.activeElement.id;
    window.counts = {};
    for (const name of ['search', 'notes', 'quantity', 'subscribe', 'delivery', 'attachment', 'date']) {
      counts[name] = 0;
      uic(name + '-input').addEventListener('click', event => {
        ++counts[name];
        if (name === 'attachment') event.preventDefault(); // Leave the native picker to manual testing.
      });
    }
  `);
  const dispatch = (target, type = 'click', button = 0) => evaluate(`
    uic(${JSON.stringify(target)}).dispatchEvent(new MouseEvent(${JSON.stringify(type)},
      {bubbles: true, cancelable: true, button: ${button}}))
  `);
  const pointerClick = async (id, selector = null) => {
    const {x, y} = await evaluate(`(() => {
      const root = uic(${JSON.stringify(id)});
      const target = ${selector ? `root.querySelector(${JSON.stringify(selector)})` : 'root'};
      target.scrollIntoView({block: 'center'});
      const rect = target.getBoundingClientRect();
      return {x: rect.x + rect.width / 2, y: rect.y + rect.height / 2};
    })()`);
    for (const type of ['mousePressed', 'mouseReleased']) {
      await send('Input.dispatchMouseEvent', {type, x, y, button: 'left', clickCount: 1});
    }
  };

  for (const surface of ['search-icon', 'search-wrapper', 'search-status']) {
    await evaluate("uic('clear').focus()");
    await dispatch(surface);
    assert.equal(await evaluate('active()'), 'uic-search-input', surface);
  }
  assert.equal(await evaluate('counts.search'), 0);
  // Exercise the complete pinned focus table, not just the search example.
  for (const type of ['text', 'password', 'email', 'number', 'search', 'tel', 'url',
    'date', 'datetime-local', 'month', 'time', 'week']) {
    await evaluate(`uic('search-input').type = ${JSON.stringify(type)}; uic('clear').focus()`);
    await dispatch('search-icon');
    assert.equal(await evaluate('active()'), 'uic-search-input', `${type} delegates focus`);
    assert.equal(await evaluate('counts.search'), 0, `${type} must not receive click`);
  }
  await evaluate("uic('search-input').type = 'search'");
  for (const name of ['notes', 'quantity']) {
    await dispatch(`${name}-chrome`);
    assert.equal(await evaluate('active()'), `uic-${name}-input`);
    assert.equal(await evaluate(`counts.${name}`), 0);
  }

  await pointerClick('clear', 'span');
  await waitFor("uic('search-input').value === ''");
  assert.equal(await evaluate('active()'), 'uic-clear');
  await pointerClick('help', 'span');
  await waitFor("location.hash === '#uic-search-help'");
  assert.notEqual(await evaluate('active()'), 'uic-search-input');
  assert.equal(await evaluate('counts.search'), 0);

  await pointerClick('disable');
  await waitFor("uic('search-wrapper').hasAttribute('data-delegation-disabled')");
  await dispatch('search-status');
  assert.equal(await evaluate('active()'), 'uic-disable');
  await pointerClick('search-input');
  assert.equal(await evaluate('active()'), 'uic-search-input', 'Direct input remains enabled');
  await send('Input.insertText', {text: 'Disabled wrapper still has nested actions'});
  await waitFor("uic('search-input').value !== ''");
  await pointerClick('clear', 'span');
  await waitFor("uic('search-input').value === ''");
  assert.equal(await evaluate('active()'), 'uic-clear', 'Disabled delegation preserves nested clear');
  await pointerClick('disable');
  await waitFor("!uic('search-wrapper').hasAttribute('data-delegation-disabled')");
  await dispatch('search-status');
  assert.equal(await evaluate('active()'), 'uic-search-input', 'Re-enables delegation');

  await evaluate("uic('clear').focus()");
  await dispatch('search-icon', 'mouseup');
  await dispatch('search-icon', 'mouseup', 1);
  assert.equal(await evaluate('active()'), 'uic-clear', 'Mouse release does not delegate');
  await evaluate(`uic('search-status').addEventListener('click', event => event.preventDefault(), {once: true})`);
  await dispatch('search-status');
  assert.equal(await evaluate('active()'), 'uic-clear', 'Canceled clicks do not delegate');
  await evaluate(`getSelection().selectAllChildren(uic('search-status'))`);
  await dispatch('search-status');
  assert.equal(await evaluate('active()'), 'uic-clear', 'Selected wrapper text does not delegate');
  await evaluate('getSelection().removeAllRanges()');

  // Real pointer input on wrapper padding, outside both adornment and control.
  const padding = await evaluate(`(() => {
    const wrapper = uic('notes-wrapper');
    wrapper.scrollIntoView({block: 'center'});
    const rect = wrapper.getBoundingClientRect();
    return {x: rect.left + 2, y: rect.top + 2};
  })()`);
  await evaluate("uic('clear').focus({preventScroll: true})");
  for (const type of ['mousePressed', 'mouseReleased']) {
    await send('Input.dispatchMouseEvent', {type, ...padding, button: 'left', clickCount: 1});
  }
  assert.equal(await evaluate('active()'), 'uic-notes-input', 'Wrapper padding focuses textarea');
  assert.equal(await evaluate('counts.notes'), 0, 'Textarea is focused without click');

  await pointerClick('subscribe-chrome');
  assert.deepEqual(await evaluate("[counts.subscribe, uic('subscribe-input').checked]"), [1, true]);
  await pointerClick('subscribe-input');
  assert.deepEqual(await evaluate("[counts.subscribe, uic('subscribe-input').checked]"), [2, false]);
  await pointerClick('delivery-chrome');
  assert.deepEqual(await evaluate("[counts.delivery, uic('delivery-input').checked]"), [1, true]);
  await pointerClick('attachment-chrome');
  assert.equal(await evaluate('counts.attachment'), 1);

  await pointerClick('calendar-toggle', 'span');
  await waitFor("!uic('date-picker').hidden");
  assert.equal(await evaluate('active()'), 'uic-calendar-toggle');
  assert.equal(await evaluate('counts.date'), 0);
  await pointerClick('calendar-toggle', 'span');
  await waitFor("uic('date-picker').hidden");
  await pointerClick('date-chrome');
  await waitFor("!uic('date-picker').hidden");
  assert.equal(await evaluate('counts.date'), 1, 'Popup triggers are clicked');
  assert.notEqual(await evaluate('active()'), 'uic-date-input');

  assert.deepEqual(exceptions, []);
  console.log('useInputContainer: wrapper focus, single activation, disabled option, and nested actions');
});
