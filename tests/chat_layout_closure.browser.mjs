// node --test tests/chat_layout_closure.browser.mjs
// Controller contract tests, not a DOM, raster, or device verification.
// Only browser/bridge boundaries are replaced; execute the production controller.
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {test} from 'node:test';

const source = await readFile(new URL('../src/chat/use_chat_stream_scroll.js', import.meta.url), 'utf8');
const AsyncFunction = Object.getPrototypeOf(async function () {}).constructor;
const execute = new AsyncFunction('dioxus', 'document', 'CSS', 'trackChatNewMessages', 'observeResize', source);

function element() {
  const properties = new Map();
  const listeners = new Map();
  return {
    isConnected: true, scrollHeight: 1000, clientHeight: 200, scrollTop: 0, offsetHeight: 64,
    jumps: 0,
    style: {
      getPropertyValue: key => properties.get(key)?.[0] ?? '',
      getPropertyPriority: key => properties.get(key)?.[1] ?? '',
      setProperty: (key, value, priority = '') => properties.set(key, [value, priority]),
      removeProperty: key => properties.delete(key),
    },
    addEventListener(type, listener) {
      if (!listeners.has(type)) listeners.set(type, new Set());
      listeners.get(type).add(listener);
    },
    removeEventListener(type, listener) { listeners.get(type)?.delete(listener); },
    emit(type) { listeners.get(type)?.forEach(listener => listener()); },
    listenerCount() { return [...listeners.values()].reduce((sum, set) => sum + set.size, 0); },
    scrollTo() { this.jumps++; this.scrollTop = this.scrollHeight - this.clientHeight; },
    contains(node) { return node !== this; },
    querySelector() { return null; },
  };
}

function fixture() {
  const parent = element();
  const page = element();
  const doc = element();
  doc.scrollingElement = page;
  doc.body = element();
  doc.defaultView = element();
  const roots = new Map();
  const ids = new Map([['parent', parent]]);
  doc.getElementById = id => ids.get(id);
  doc.querySelector = selector => roots.get(selector.match(/="(.*?)"/)[1]);
  const observers = new Map();
  const observeResize = (node, callback) => {
    if (!observers.has(node)) observers.set(node, new Set());
    observers.get(node).add(callback);
    return () => observers.get(node).delete(callback);
  };
  const resize = node => observers.get(node)?.forEach(callback => callback());
  async function mount(id, target) {
    const root = element();
    const area = element();
    const dock = element();
    root.ownerDocument = doc;
    root.querySelector = selector => selector.includes('__messages') ? area : dock;
    roots.set(id, root);
    let receiver;
    const inbox = [id];
    const reports = [];
    const dioxus = {
      recv: () => inbox.length ? Promise.resolve(inbox.shift()) : new Promise(resolve => { receiver = resolve; }),
      send: value => reports.push(value),
    };
    const done = execute(dioxus, doc, {escape: value => value},
      () => ({hasUnread: false, update() {}, dismiss() {}}), observeResize);
    const send = async value => {
      if (receiver) { const resolve = receiver; receiver = undefined; resolve(value); }
      else inbox.push(value);
      // Drain the async receive loop, without clocks or automatic retries.
      await Promise.resolve();
      await Promise.resolve();
    };
    await send(target);
    return {root, area, dock, reports, send, stop: async () => { await send(false); await done; }};
  }
  return {parent, page, doc, observers, mount, resize};
}

const anchor = node => [node.style.getPropertyValue('overflow-anchor'), node.style.getPropertyPriority('overflow-anchor')];

test('one_live_layout_owns_a_target_and_releases_it_on_disconnect', async () => {
  const f = fixture();
  f.parent.style.setProperty('overflow-anchor', 'auto', 'important');
  const first = await f.mount('first', ['ancestor', 'parent']);
  const jumps = f.parent.jumps;
  const listeners = f.parent.listenerCount();
  const second = await f.mount('second', ['ancestor', 'parent']);
  assert.deepEqual(second.reports, ['hidden']);
  assert.equal(second.root.jumps, 0, 'contending owner must not fall back to its root');
  await second.send(true);
  assert.equal(f.parent.jumps, jumps, 'contending action cannot control the shared target');
  assert.equal(f.parent.listenerCount(), listeners, 'no duplicate subscriptions');
  await first.stop();
  assert.deepEqual(anchor(f.parent), ['auto', 'important']);
  assert.equal(f.parent.listenerCount(), 0);
  assert.equal([...f.observers.values()].reduce((n, set) => n + set.size, 0), 0);
  assert.equal(first.area.style.getPropertyValue('--_chat-dock-room'), '');
  await second.send(['ancestor', 'parent']);
  assert.equal(f.parent.jumps, jumps + 1, 'released target can be acquired');
  await second.send(true);
  assert.equal(f.parent.jumps, jumps + 2);
  await second.stop();
  assert.deepEqual(anchor(f.parent), ['auto', 'important']);
});

test('root_parent_and_document_following_and_action_use_the_same_target', async () => {
  const f = fixture();
  const c = await f.mount('chat', ['root', '']);
  let previous;
  for (const [mode, id, target] of [['root', '', c.root], ['ancestor', 'parent', f.parent], ['document', '', f.page]]) {
    if (mode !== 'root') await c.send([mode, id]);
    if (previous) {
      assert.deepEqual(anchor(previous), ['', '']);
      const oldJumps = previous.jumps;
      f.resize(previous);
      assert.equal(previous.jumps, oldJumps, 'old target resize subscription removed');
    }
    assert.deepEqual(anchor(target), ['none', '']);
    const before = target.jumps;
    target.scrollHeight += 200;
    f.resize(c.area);
    assert.equal(target.jumps, before + 1, 'pinned growth follows selected target');
    target.scrollTop = 0;
    (mode === 'document' ? f.doc : target).emit('scroll');
    assert.deepEqual(anchor(target), ['', ''], 'reader scrolling up unlocks following');
    target.scrollHeight += 200;
    f.resize(c.area);
    assert.equal(target.scrollTop, 0, 'unlocked growth preserves reading position');
    await c.send(true);
    assert.equal(target.scrollTop, target.scrollHeight - target.clientHeight, 'action reaches same target end');
    assert.deepEqual(anchor(target), ['none', '']);
    assert.equal(c.area.style.getPropertyValue('--_chat-dock-room'), mode === 'root' ? '' : '64px');
    previous = target;
  }
  await c.stop();
  assert.equal(f.doc.listenerCount(), 0);
  assert.equal(f.doc.defaultView.listenerCount(), 0);
  assert.deepEqual(anchor(f.page), ['', '']);
});

test('unresolved_or_nonancestor_external_target_never_falls_back_to_root', async () => {
  const f = fixture();
  f.parent.contains = () => false;
  const c = await f.mount('chat', ['ancestor', 'missing']);
  await c.send(true);
  assert.equal(c.root.jumps, 0);
  await c.send(['ancestor', 'parent']);
  await c.send(true);
  assert.equal(c.root.jumps, 0);
  assert.equal(f.parent.jumps, 0);
  assert.equal(f.parent.listenerCount(), 0);
  assert.deepEqual(anchor(c.root), ['', '']);
  assert.deepEqual(c.reports, ['hidden', 'hidden']);
  await c.stop();
});
