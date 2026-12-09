// Deterministic adapter tests: execute the shipped browser bridge, not a copy.
// No browser, layout, visual-parity, or spoken-output claim is made here.
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import vm from 'node:vm';
import {test} from 'node:test';

const source = await readFile(new URL('../src/table/plugins/infinite_scroll/surface.js', import.meta.url), 'utf8');

async function mount({axis = 'inline', hasObserver = true} = {}) {
  const observers = [];
  const mutations = [];
  const tasks = new Map();
  const sent = [];
  const listeners = new Set();
  let nextTask = 0;
  let stop;
  const stopped = new Promise(resolve => { stop = resolve; });
  const node = {isConnected: true};
  const button = {isConnected: true};
  const surface = {
    hidden: false,
    dataset: {readyEpoch: '0'},
    querySelector: selector => selector.endsWith('__sentinel') ? node : button,
    addEventListener: (_, listener) => listeners.add(listener),
    removeEventListener: (_, listener) => listeners.delete(listener),
  };
  const viewport = {
    isConnected: true,
    dataset: {axis},
    querySelector: () => surface,
    // Ancestor discovery is forbidden, even in a nested scroll container.
    closest: () => { throw new Error('must not discover ancestors'); },
    parentElement: new Proxy({}, {get() { throw new Error('must not walk ancestors'); }}),
  };
  const document = {
    activeElement: null,
    querySelector: () => viewport,
    addEventListener: (_, listener) => listeners.add(listener),
    removeEventListener: (_, listener) => listeners.delete(listener),
  };
  class Observer {
    constructor(callback, options) {
      this.callback = callback;
      this.options = options;
      this.disconnected = false;
      observers.push(this);
    }
    observe(target) { assert.equal(target, node); }
    disconnect() { this.disconnected = true; }
    emit(isIntersecting = true) { this.callback([{target: node, isIntersecting}]); }
  }
  class Mutations {
    constructor(callback) { this.callback = callback; mutations.push(this); }
    observe() {}
    disconnect() { this.disconnected = true; }
  }
  let receives = 0;
  const context = vm.createContext({
    CSS: {escape: value => value}, document,
    IntersectionObserver: hasObserver ? Observer : undefined,
    MutationObserver: Mutations,
    dioxus: {recv: () => receives++ === 0 ? Promise.resolve('table') : stopped, send: value => sent.push(value)},
    setTimeout: (callback, delay) => {
      assert.equal(delay, 0, 'lookahead task has no delay');
      tasks.set(++nextTask, callback);
      return nextTask;
    },
    clearTimeout: id => tasks.delete(id), queueMicrotask,
  });
  const running = vm.runInContext(`(async () => { ${source}\n })()`, context);
  await Promise.resolve();
  await Promise.resolve();
  return {
    observers, surface, viewport, node, button, sent, tasks,
    sync: () => mutations[0].callback(),
    runTask: () => {
      const [id, callback] = tasks.entries().next().value;
      tasks.delete(id);
      callback();
    },
    close: async () => {
      stop(false);
      await running;
      assert.equal(tasks.size, 0, 'unmount cancels queued rearm tasks');
      assert.ok(observers.every(observer => observer.disconnected));
      assert.ok(mutations.every(observer => observer.disconnected));
      assert.equal(listeners.size, 0, 'unmount releases focus listeners');
    },
  };
}

test('observer_root_is_only_the_declared_table_block_viewport_with_zero_lookahead', async () => {
  const fixture = await mount();
  assert.equal(fixture.observers[0].options.root, null);
  for (const axis of ['block', 'both', 'inline']) {
    const old = fixture.observers.at(-1);
    fixture.viewport.dataset.axis = axis;
    fixture.sync();
    const current = fixture.observers.at(-1);
    if (axis === 'both') {
      assert.equal(current, old, 'unchanged block root does not churn observation');
      assert.equal(old.disconnected, false);
    } else {
      assert.equal(old.disconnected, true, 'root replacement releases old observer');
    }
    assert.equal(current.options.root, axis === 'inline' ? null : fixture.viewport);
    assert.equal(current.options.rootMargin, '0px');
    assert.equal(current.options.threshold, 0);
  }
  await fixture.close();
});

test('visible_short_batches_reacquire_geometry_and_request_only_in_later_tasks', async () => {
  const fixture = await mount();
  for (let epoch = 0; epoch < 3; epoch++) {
    const observer = fixture.observers.at(-1);
    observer.emit();
    assert.deepEqual(fixture.sent, Array.from({length: epoch}, (_, index) => index),
      'native entries never invoke synchronously');
    assert.equal(fixture.tasks.size, 1);
    fixture.runTask();
    assert.deepEqual(fixture.sent, Array.from({length: epoch + 1}, (_, index) => index));
    delete fixture.surface.dataset.readyEpoch; // latch taken
    fixture.sync();
    assert.equal(observer.disconnected, true);
    observer.emit(); // a queued callback from the obsolete observer cannot rearm
    assert.equal(fixture.tasks.size, 0);
    fixture.surface.dataset.readyEpoch = String(epoch + 1); // post-settlement false commit
    fixture.sync();
    assert.equal(fixture.tasks.size, 0, 'fresh native geometry is required after every batch');
  }
  fixture.observers.at(-1).emit();
  fixture.surface.hidden = true; // exhausted, including caller-declared empty terminal batch
  delete fixture.surface.dataset.readyEpoch;
  fixture.sync();
  assert.equal(fixture.tasks.size, 0, 'exhaustion clears queued automatic work');
  await fixture.close();
});

test('absent_observer_leaves_manual_command_untouched', async () => {
  const fixture = await mount({hasObserver: false});
  assert.equal(fixture.observers.length, 0);
  assert.equal(fixture.tasks.size, 0);
  assert.equal(fixture.surface.hidden, false);
  assert.equal(fixture.surface.querySelector('.astryx-table-infinite-scroll__command'), fixture.button);
  // Actual Button invocation without IO is exercised by use_table_infinite_scroll.browser.
  await fixture.close();
});
