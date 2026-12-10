import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {runInNewContext} from 'node:vm';

const source = await readFile(new URL('../src/carousel/carousel_scroll.js', import.meta.url), 'utf8');
const requestSource = await readFile(new URL('../src/carousel/carousel_request.js', import.meta.url), 'utf8');

class Scroller extends EventTarget {
  clientWidth = 100;
  scrollWidth = 100;
  scrollLeft = 0;
  tabIndex = -1;
  children = [];
  direction = 'ltr';
  attributes = new Set();
  scrolls = [];
  wheelOptions = [];

  get firstElementChild() { return this.children[0] ?? null; }
  hasAttribute(name) { return this.attributes.has(name); }
  getAttribute(name) { return this.hasAttribute(name) ? '' : null; }
  toggleAttribute(name, force) {
    if (force) this.attributes.add(name);
    else this.attributes.delete(name);
  }
  addEventListener(type, listener, options) {
    if (type === 'wheel') this.wheelOptions.push(options?.passive);
    super.addEventListener(type, listener, options);
  }
  getBoundingClientRect() { return {left: 0, right: this.clientWidth}; }
  scrollBy({left, behavior}) { this.scrolls.push({left, behavior}); }
}

const scroller = new Scroller();
const root = new EventTarget();
root.querySelector = selector => selector === ':scope > .astryx-carousel__scroller' ? scroller : null;
const buttons = ['previous', 'next'].map(carouselStep => ({
  dataset: {carouselStep}, hidden: true,
}));
root.querySelectorAll = () => buttons;
let resize;
let mutate;
let receive;
let prefersReducedMotion = false;
let ready = false;
const document = {getElementById: id => id === 'carousel' ? root : null};
scroller.toggleAttribute('data-handle', true);
const run = runInNewContext(`(async () => { ${source} })()`, {
  dioxus: {recv: () => new Promise(resolve => { receive = resolve; }), send: value => { ready = value; }},
  document,
  getComputedStyle: node => ({direction: node.direction, paddingInlineStart: '8px'}),
  matchMedia: () => ({matches: prefersReducedMotion}),
  ResizeObserver: class {
    constructor(callback) { resize = callback; }
    observe() {}
    disconnect() {}
  },
  MutationObserver: class {
    constructor(callback) { mutate = callback; }
    observe() {}
    disconnect() {}
  },
});
receive('carousel');
await new Promise(setImmediate);

const wheel = ({shiftKey = true, deltaX = 0, deltaY = 25, deltaMode = 0, prevented = false} = {}) => {
  const event = Object.assign(new Event('wheel', {cancelable: true, bubbles: true}), {
    shiftKey, deltaX, deltaY, deltaMode,
  });
  if (prevented) event.preventDefault();
  event.stopPropagation = () => assert.fail('Shift+wheel must not stop propagation');
  scroller.dispatchEvent(event);
  return event.defaultPrevented;
};
const assertIgnored = (input, prevented = false) => {
  assert.equal(wheel(input), prevented);
  assert.deepEqual(scroller.scrolls.splice(0), []);
};
const assertMapped = (input, left) => {
  assert.equal(wheel(input), true);
  assert.deepEqual(scroller.scrolls.splice(0), [{left, behavior: 'auto'}]);
};

assert.deepEqual(scroller.wheelOptions, []);
assertIgnored();
scroller.scrollWidth = 300;
resize();
resize();
scroller.dispatchEvent(new Event('scroll'));
assert.deepEqual(scroller.wheelOptions, [false]);
assert.equal(scroller.tabIndex, 0);

assertIgnored({shiftKey: false});
assertIgnored({deltaX: 5, deltaY: 0, shiftKey: false});
assertIgnored({deltaX: 5});
assertIgnored({deltaY: 0});
assertIgnored({prevented: true}, true);

// Edge availability changes the fades and buttons, not wheel ownership.
assert.equal(scroller.hasAttribute('data-overflow-start'), false);
assertMapped({deltaY: -25}, -25);
assertMapped({deltaY: 3, deltaMode: 1}, 3);
scroller.scrollLeft = 200;
scroller.dispatchEvent(new Event('scroll'));
assert.equal(scroller.hasAttribute('data-overflow-end'), false);
assertMapped({deltaY: 25}, 25);
scroller.direction = 'rtl';
scroller.scrollLeft = -100;
scroller.dispatchEvent(new Event('scroll'));
assertMapped({deltaY: -25}, -25);
assertMapped({deltaY: 25}, 25);

scroller.scrollWidth = 100;
scroller.scrollLeft = 0;
resize();
assert.equal(scroller.tabIndex, -1);
assertIgnored();
scroller.scrollWidth = 300;
mutate();
assert.deepEqual(scroller.wheelOptions, [false, false]);
assertMapped({}, 25);

// Native button activation uses the current first slide width, not a fixed viewport step.
const assertButtonStep = (side, left, behavior) => {
  const button = {parentElement: root, dataset: {carouselStep: side}};
  const click = new Event('click');
  Object.defineProperty(click, 'target', {value: {closest: () => button}});
  root.dispatchEvent(click);
  assert.deepEqual(scroller.scrolls.splice(0), [{left, behavior}]);
};
scroller.direction = 'ltr';
scroller.children = [{offsetWidth: 40}];
assertButtonStep('next', 80, 'smooth');
scroller.direction = 'rtl';
scroller.children = [{offsetWidth: 140}];
prefersReducedMotion = true;
assertButtonStep('previous', 140, 'instant');

const request = (action, index = null) => runInNewContext(`(async () => { ${requestSource} })()`, {
  dioxus: {recv: async () => ['carousel', action, index]},
  document,
  CustomEvent,
});
const assertRequested = async (action, left, index) => {
  await request(action, index);
  assert.deepEqual(scroller.scrolls.splice(0), [{left, behavior: 'instant'}]);
};
assert.equal(ready, true);
for (const [direction, sign] of [['ltr', 1], ['rtl', -1]]) {
  scroller.direction = direction;
  scroller.scrollLeft = 0;
  scroller.children = [
    {offsetWidth: 40},
    {getBoundingClientRect: () => sign === 1 ? {left: 56} : {right: 44}},
  ];
  assert.equal(await request('can-previous'), false);
  assert.equal(await request('can-next'), true);
  await assertRequested('next', 80 * sign);
  await assertRequested('to', 48 * sign, 99);

  scroller.toggleAttribute('data-loop', true);
  mutate();
  assert.equal(await request('can-previous'), true);
  await assertRequested('previous', 300 * sign);
  scroller.scrollLeft = 200 * sign;
  assert.equal(await request('can-next'), true);
  await assertRequested('next', -300 * sign);

  scroller.toggleAttribute('data-loop', false);
  assert.equal(await request('can-next'), false);
  assert.equal(await request('can-previous'), true);
  await assertRequested('previous', -80 * sign);
}

// Navigation and fade state share the same overflow gate, including both loop edges.
for (const direction of ['ltr', 'rtl']) {
  scroller.direction = direction;
  const sign = direction === 'ltr' ? 1 : -1;
  scroller.scrollWidth = 300;
  for (const hasLoop of [false, true]) {
    scroller.toggleAttribute('data-loop', hasLoop);
    for (const [position, expected] of [
      [0, [hasLoop, true]],
      [100, [true, true]],
      [200, [true, hasLoop]],
    ]) {
      scroller.scrollLeft = position * sign;
      resize();
      assert.deepEqual(buttons.map(button => !button.hidden), expected);
      assert.deepEqual(['start', 'end'].map(side =>
        scroller.hasAttribute(`data-overflow-${side}`)), expected);
      assert.equal(scroller.tabIndex, 0);
    }
    // A 1px rounding difference is not treated as actionable overflow.
    for (const width of [100, 101]) {
      scroller.scrollWidth = width;
      scroller.scrollLeft = 0;
      resize();
      assert.deepEqual(buttons.map(button => button.hidden), [true, true]);
      assert.equal(scroller.hasAttribute('data-overflow-start'), false);
      assert.equal(scroller.hasAttribute('data-overflow-end'), false);
      assert.equal(scroller.tabIndex, -1);
    }
    scroller.scrollWidth = 300;
  }
}

scroller.scrollWidth = 100;
scroller.scrollLeft = 0;
scroller.toggleAttribute('data-loop', true);
resize();
assert.equal(await request('can-next'), false);
assert.equal(await request('can-previous'), false);
await request('next');
assert.deepEqual(scroller.scrolls.splice(0), []);
assert.equal(scroller.hasAttribute('data-overflow-start'), false);
assert.equal(scroller.hasAttribute('data-overflow-end'), false);

scroller.scrollWidth = 300;
resize();
receive();
await run;
assertIgnored();
assert.equal(await request('can-next'), false);
await request('next');
assert.deepEqual(scroller.scrolls.splice(0), []);

console.log('Carousel scroll: wheel lifecycle, button steps, wrapping, and imperative requests passed');
