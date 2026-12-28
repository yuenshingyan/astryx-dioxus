// Theme.tsx root-attribute lifecycle at 476a3153417dbf75c565f7df05b0784e94ddd59e.
// Public motion knobs remain system-only. This is not full Theme or visual acceptance.
import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

assert.ok(process.env.THEME_ROOT_URL, 'Set THEME_ROOT_URL to the compiled Rust example');
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Page.bringToFront');
  await send('Page.navigate', {url: process.env.THEME_ROOT_URL});
  await waitFor(`Boolean(document.getElementById('toggle-root'))`);
  const click = id => evaluate(`document.getElementById(${JSON.stringify(id)}).click()`);
  const read = () => evaluate(`(() => {
    const root = document.documentElement;
    return {name: root.getAttribute('data-astryx-theme'), mode: root.getAttribute('data-theme'),
      marked: root.hasAttribute('data-astryx-reduced-motion'),
      reduction: root.style.getPropertyValue('--_astryx-reduced-motion'),
      unrelated: root.getAttribute('data-application-state'),
      custom: root.style.getPropertyValue('--application-keep')};
  })()`);
  const expected = (name, mode, marked = false, reduction = '') => ({
    name, mode, marked, reduction, unrelated: 'untouched', custom: '7px',
  });
  const rootReady = (name, mode) => waitFor(`document.documentElement.getAttribute('data-astryx-theme') === ${JSON.stringify(name)}
    && document.documentElement.getAttribute('data-theme') === ${JSON.stringify(mode)}`);

  // An unmounted Theme must leave the host/SSR values alone.
  await evaluate(`(() => {
    const root = document.documentElement;
    root.setAttribute('data-astryx-theme', 'ssr-host'); root.setAttribute('data-theme', 'dark');
    root.setAttribute('data-astryx-reduced-motion', '');
    root.style.setProperty('--_astryx-reduced-motion', '1');
    root.setAttribute('data-application-state', 'untouched');
    root.style.setProperty('--application-keep', '7px');
  })()`);
  await waitFor(`document.getElementById('outside-theme-name').textContent === 'ssr-host'`);
  assert.deepEqual(await read(), expected('ssr-host', 'dark', true, '1'));

  await click('toggle-root');
  await rootReady('core', null);
  assert.deepEqual(await read(), expected('core', null), 'mount clears stale marks and the system mode attribute');
  await waitFor(`document.getElementById('outside-theme-name').textContent === 'core'`);
  assert.equal(await evaluate(`document.querySelector('#root-region > .astryx-theme > .astryx-theme').getAttribute('data-theme')`), 'dark');

  for (const [id, mode] of [['root-light', 'light'], ['root-dark', 'dark'], ['root-system', null]]) {
    await click(id); await rootReady('core', mode);
    assert.deepEqual(await read(), expected('core', mode), 'root mode updates retain root identity');
  }
  await click('root-neutral'); await rootReady('neutral', null);
  await waitFor(`document.getElementById('outside-theme-name').textContent === 'neutral'`);
  await click('root-dark'); await rootReady('neutral', 'dark');

  for (const [id, attribute, value] of [
    ['nested-light', 'data-theme', 'light'], ['nested-core', 'data-astryx-theme', 'core'],
    ['nested-dark', 'data-theme', 'dark'], ['nested-neutral', 'data-astryx-theme', 'neutral'],
  ]) {
    await click(id);
    await waitFor(`document.querySelector('#root-region > .astryx-theme > .astryx-theme').getAttribute(${JSON.stringify(attribute)}) === ${JSON.stringify(value)}`);
    assert.deepEqual(await read(), expected('neutral', 'dark'), 'nested updates cannot claim html');
  }
  await click('toggle-nested'); await waitFor(`!document.getElementById('nested-content')`);
  assert.deepEqual(await read(), expected('neutral', 'dark'), 'nested cleanup cannot remove root attributes');
  await click('toggle-nested'); await waitFor(`Boolean(document.getElementById('nested-content'))`);
  assert.deepEqual(await read(), expected('neutral', 'dark'));

  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'reduce'}]});
  await click('root-core'); await rootReady('core', 'dark');
  assert.deepEqual(await read(), expected('core', 'dark'), 'OS reduction does not invent an always-reduce theme mark');

  // Upstream cleans its attributes rather than restoring a saved host snapshot.
  // It also removes later host writes on cleanup; do not invent ownership arbitration.
  await evaluate(`(() => {
    const root = document.documentElement;
    root.setAttribute('data-astryx-theme', 'later-host'); root.setAttribute('data-theme', 'light');
    root.setAttribute('data-astryx-reduced-motion', ''); root.style.setProperty('--_astryx-reduced-motion', '1');
  })()`);
  await click('toggle-root'); await rootReady(null, null);
  await waitFor(`document.getElementById('outside-theme-name').textContent === ''`);
  assert.deepEqual(await read(), expected(null, null), 'unmount removes synchronized attributes and motion style');
  await click('root-neutral');
  await waitFor(`!document.querySelector('#root-region .astryx-theme')`);
  assert.deepEqual(await read(), expected(null, null), 'prop changes cannot reactivate a removed provider');
  await click('toggle-root'); await rootReady('neutral', 'dark');
  assert.deepEqual(await read(), expected('neutral', 'dark'), 'remount reacquires the root lifecycle');
  await click('toggle-root'); await rootReady(null, null);
  assert.deepEqual(await read(), expected(null, null));
  assert.deepEqual(exceptions, []);
  console.log('Theme root lifecycle: mount, mode/name updates, nested isolation, system-only motion, cleanup, and remount passed.');
});
