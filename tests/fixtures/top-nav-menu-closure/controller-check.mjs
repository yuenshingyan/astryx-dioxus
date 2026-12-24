import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {fileURLToPath} from 'node:url';

const controller = readFileSync(new URL('../../../src/top_nav/top_nav_menu_focus.js', import.meta.url), 'utf8');

// Use the production controller with a deterministic clock, separately from
// the browser replay (where event-loop delays can only give lower bounds).
export async function checkTopNavMenuController() {
  const menu = new EventTarget();
  menu.dataset = {open: 'false'};
  menu.matches = selector => selector === ':popover-open' && menu.dataset.open === 'true';
  const row = {closest: () => menu, matches: () => false};
  menu.contains = target => target === row;
  menu.closest = () => row;
  const trigger = new EventTarget();
  trigger.closest = () => null;
  trigger.isConnected = true;
  const Node = {ELEMENT_NODE: 1, TEXT_NODE: 3, COMMENT_NODE: 8};
  const svgAttributes = new Set();
  const svg = {nodeType: Node.ELEMENT_NODE, namespaceURI: 'http://www.w3.org/2000/svg',
    localName: 'svg', hasAttribute: name => svgAttributes.has(name)};
  const glyph = {childNodes: [svg, {nodeType: Node.COMMENT_NODE}, {nodeType: Node.TEXT_NODE, textContent: ' '}]};
  const chevronAttributes = new Set();
  const chevron = {
    querySelector: () => glyph,
    toggleAttribute(name, isSet) { if (isSet) chevronAttributes.add(name); else chevronAttributes.delete(name); },
    removeAttribute: name => chevronAttributes.delete(name),
  };
  trigger.querySelector = () => chevron;
  const observers = [];
  class MutationObserver {
    constructor(callback) { this.callback = callback; this.isDisconnected = false; observers.push(this); }
    observe(target, options) { assert.equal(target, trigger); assert.equal(options.characterData, true); }
    disconnect() { this.isDisconnected = true; }
  }
  let focusRestores = 0;
  trigger.focus = () => focusRestores++;
  class MouseEvent extends Event {
    detail = 0;
  }
  const doc = new EventTarget();
  doc.getElementById = id => id === 'menu' ? menu : trigger;
  const view = new EventTarget();
  const timeouts = new Map();
  let now = 10;
  let nextId = 0;
  const requests = [];
  let stop;
  let recvCount = 0;
  const dioxus = {
    recv: () => recvCount++ === 0 ? Promise.resolve('menu') : new Promise(resolve => { stop = resolve; }),
    send: isOpen => requests.push([now, isOpen]),
  };
  const schedule = (callback, delay) => {
    timeouts.set(++nextId, {callback, expires: now + delay});
    return nextId;
  };
  const advanceTo = time => {
    for (const [id, {callback, expires}] of timeouts) {
      if (expires > time) continue;
      now = expires;
      timeouts.delete(id);
      callback();
    }
    now = time;
  };
  const pointer = (target, type) => target.dispatchEvent(Object.assign(new Event(type), {pointerType: 'mouse'}));
  const AsyncFunction = Object.getPrototypeOf(async () => {}).constructor;
  const run = new AsyncFunction('dioxus', 'document', 'window', 'performance', 'MouseEvent', 'setTimeout', 'clearTimeout', 'Node', 'MutationObserver', controller);
  const running = run(dioxus, doc, view, {now: () => now}, MouseEvent, schedule, id => timeouts.delete(id), Node, MutationObserver);
  // The controller's first await resolves before this continuation.
  await Promise.resolve();
  try {
    assert.equal(chevronAttributes.has('data-plain-svg'), true, 'comments and whitespace are not compound artwork');
    const text = {nodeType: Node.TEXT_NODE, textContent: 'visible artwork'};
    glyph.childNodes.push(text); observers[0].callback();
    assert.equal(chevronAttributes.has('data-plain-svg'), false, 'visible text uses whole-artwork rotation');
    text.textContent = ' '; observers[0].callback();
    assert.equal(chevronAttributes.has('data-plain-svg'), true);
    glyph.childNodes.pop();
    for (const attribute of ['style', 'class']) {
      svgAttributes.add(attribute); observers[0].callback();
      assert.equal(chevronAttributes.has('data-plain-svg'), false);
      svgAttributes.delete(attribute); observers[0].callback();
      assert.equal(chevronAttributes.has('data-plain-svg'), true);
    }
    pointer(trigger, 'pointerenter');
    advanceTo(159);
    assert.deepEqual(requests, []);
    advanceTo(160);
    assert.deepEqual(requests, [[160, true]], 'hover opens exactly 150 ms from entry');
    menu.dataset.open = 'true';
    pointer(trigger, 'pointerleave');
    advanceTo(170);
    pointer(menu, 'pointerenter');
    advanceTo(370);
    assert.deepEqual(requests, [[160, true]], 'entering the popup cancels the pending hide');
    pointer(menu, 'pointerleave');
    advanceTo(569);
    assert.deepEqual(requests, [[160, true]]);
    advanceTo(570);
    assert.deepEqual(requests, [[160, true], [570, false]], 'hover hides exactly 200 ms from exit');

    requests.length = 0;
    for (const [pointerType, expectedClosures] of [['mouse', 0], ['touch', 1], ['pen', 2]]) {
      const press = {pointerType, pointerId: 1, isPrimary: true, button: 0};
      menu.dispatchEvent(Object.assign(new Event('pointerdown'), press));
      // Match the shared row controller's order: the synthetic click runs in
      // pointerup capture before the real pointerup reaches the menu.
      menu.dispatchEvent(new MouseEvent('click'));
      menu.dispatchEvent(Object.assign(new Event('pointerup'), press));
      view.dispatchEvent(Object.assign(new Event('pointerup'), press));
      advanceTo(now + 1);
      assert.deepEqual(requests.map(([, isOpen]) => isOpen), Array(expectedClosures).fill(false), pointerType);
      assert.equal(focusRestores, expectedClosures, pointerType);
    }

    requests.length = 0;
    const tab = Object.assign(new Event('keydown', {cancelable: true}), {key: 'Tab'});
    // Replay a row-originated keydown at the document listener.
    Object.defineProperty(tab, 'target', {value: row});
    assert.equal(doc.dispatchEvent(tab), true, 'leave native Tab navigation uncanceled');
    assert.deepEqual(requests, [[now, false]], 'Tab requests dismissal, not reopening');
    assert.equal(focusRestores, 3, 'Tab resumes navigation from the trigger');
  } finally {
    stop();
    await running;
  }
  assert.equal(observers[0].isDisconnected, true);
  assert.equal(chevronAttributes.has('data-plain-svg'), false);
  assert.equal(trigger.__astryxTopNavGlyphOwner, undefined);

  let stopReplacement, replacementRecv = 0;
  const replacementDioxus = {
    recv: () => replacementRecv++ === 0 ? Promise.resolve('menu') : new Promise(resolve => { stopReplacement = resolve; }),
    send() {},
  };
  const replacementRun = run(replacementDioxus, doc, view, {now: () => now}, MouseEvent, schedule,
    id => timeouts.delete(id), Node, MutationObserver);
  await Promise.resolve();
  const newerOwner = {};
  trigger.__astryxTopNavGlyphOwner = newerOwner;
  glyph.childNodes.push({nodeType: Node.TEXT_NODE, textContent: 'new owner content'});
  observers[1].callback();
  assert.equal(chevronAttributes.has('data-plain-svg'), true, 'stale observer cannot change the replacement owner');
  stopReplacement();
  await replacementRun;
  assert.equal(observers[1].isDisconnected, true);
  assert.equal(trigger.__astryxTopNavGlyphOwner, newerOwner, 'stale cleanup cannot erase the replacement owner');
  assert.equal(chevronAttributes.has('data-plain-svg'), true);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) await checkTopNavMenuController();
