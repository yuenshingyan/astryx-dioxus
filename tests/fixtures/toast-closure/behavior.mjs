import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import vm from 'node:vm';
import test from 'node:test';

const gesture = readFileSync(new URL('../../../src/toast/toast_gesture.js', import.meta.url), 'utf8');
const timer = readFileSync(new URL('../../../src/toast/toast_timer.js', import.meta.url), 'utf8');

function card() {
  const listeners = new Map();
  const styles = new Map();
  let capture = false;
  return {
    listeners, styles, dataset: {duration: '5000'},
    style: {setProperty: (key, value) => styles.set(key, value), removeProperty: key => styles.delete(key)},
    addEventListener(name, fn, {signal} = {}) {
      listeners.set(name, fn);
      signal?.addEventListener('abort', () => listeners.delete(name), {once: true});
    },
    fire(name, values = {}) {
      const event = {target: this, clientX: 0, clientY: 0, timeStamp: 0, cancelable: true,
        prevented: false, preventDefault() { this.prevented = true; }, ...values};
      listeners.get(name)?.(event);
      return event;
    },
    closest: () => null, contains: () => false, matches: () => false,
    hasAttribute(name) { return name === 'data-duration' && this.dataset.duration !== undefined; },
    getBoundingClientRect: () => ({height: 100}),
    setPointerCapture() { capture = true; }, hasPointerCapture: () => capture,
    releasePointerCapture() { capture = false; },
  };
}

for (const direction of [-1, 1]) {
  for (const source of ['touch', 'pen', 'mouse']) {
    test(`edge ${direction}: ${source} claims only dominant edge intent and excludes mouse`, () => {
      const toast = card();
      let pauses = 0, resumes = 0, dismissals = 0;
      const bind = vm.runInNewContext(`${gesture}\nbindToastGesture`);
      bind(toast, 'button,a', new AbortController().signal, {
        direction: () => direction, isEnabled: () => true,
        pause: () => pauses++, resume: () => resumes++, dismiss: () => dismissals++,
      });
      const emit = (phase, x, y, extra = {}) => {
        const point = {identifier: 7, clientX: x, clientY: y};
        return source === 'touch'
          ? toast.fire(`touch${phase}`, {touches: phase === 'end' ? [] : [point], changedTouches: [point], ...extra})
          : toast.fire(`pointer${{start: 'down', move: 'move', end: 'up'}[phase]}`,
            {...point, pointerType: source, pointerId: 7, button: 0, ...extra});
      };
      emit('start', 0, 0);
      assert.equal(emit('move', 1, direction * 7).prevented, false, 'slop preserves native movement');
      assert.equal(emit('move', 20, direction * 21).prevented, false, 'non-dominant diagonal preserves native movement');
      assert.equal(emit('move', 20, direction * 60).prevented, source !== 'mouse');
      if (source !== 'mouse') assert.equal(toast.styles.get('--_toast-swipe-y'), `${direction * 60}px`);
      emit('end', 20, direction * 60, {timeStamp: 500});
      assert.equal(dismissals, source === 'mouse' ? 0 : 1);
      assert.equal(pauses, resumes);
      if (source !== 'mouse') assert.equal(toast.styles.get('--_toast-swipe-exit-y'), `${direction * 120}%`);
      for (const [x, y] of [[60, 1], [0, -60]]) {
        emit('start', 0, 0);
        assert.equal(emit('move', x, direction * y).prevented, false);
        emit('end', x, direction * y, {timeStamp: 500});
      }
      assert.equal(dismissals, source === 'mouse' ? 0 : 1, 'horizontal/opposite input cannot dismiss');
    });
  }
}

test('touch leaves noncancelable native scrolling and interactive controls alone', () => {
  const toast = card();
  let dismissed = 0;
  const bind = vm.runInNewContext(`${gesture}\nbindToastGesture`);
  bind(toast, 'button', new AbortController().signal, {
    direction: () => 1, isEnabled: () => true, pause() {}, resume() {}, dismiss: () => dismissed++,
  });
  const point = {identifier: 1, clientX: 0, clientY: 0};
  toast.fire('touchstart', {touches: [point]});
  const moved = {...point, clientY: 80};
  assert.equal(toast.fire('touchmove', {touches: [moved], changedTouches: [moved], cancelable: false}).prevented, false);
  toast.fire('touchend', {touches: [], changedTouches: [moved]});
  toast.contains = () => true;
  toast.fire('touchstart', {target: {closest: () => ({})}, touches: [point]});
  toast.fire('touchmove', {touches: [moved], changedTouches: [moved]});
  toast.fire('touchend', {touches: [], changedTouches: [moved]});
  assert.equal(dismissed, 0);
});

test('inline timer emits Auto once, swipe emits Manual, and disposal releases listeners and clocks', async () => {
  for (const mode of ['auto', 'manual', 'dispose']) {
    const toast = card(), window = card();
    const clocks = new Map(), messages = [];
    let next = 0, release;
    const disposed = new Promise(resolve => { release = resolve; });
    let receives = 0, observerDisconnected = false;
    const context = {
      AbortController, performance: {now: () => 0}, queueMicrotask,
      document: {getElementById: () => toast, hasFocus: () => true, activeElement: null}, window,
      setTimeout: fn => { clocks.set(++next, fn); return next; }, clearTimeout: id => clocks.delete(id),
      MutationObserver: class { observe() {} disconnect() { observerDisconnected = true; } },
      dioxus: {recv: () => ++receives === 1 ? Promise.resolve(['toast', 'button']) : disposed,
        send: value => messages.push(value)},
    };
    const running = vm.runInNewContext(`(async () => {${gesture}\n${timer}\n})()`, context);
    await new Promise(resolve => setImmediate(resolve));
    assert.equal(clocks.size, 1);
    if (mode === 'auto') {
      const expire = [...clocks.values()][0];
      expire(); expire();
      assert.deepEqual(messages, [true], 'Dioxus true maps to ToastDismissReason::Auto');
    } else if (mode === 'manual') {
      const point = {identifier: 1, clientX: 0, clientY: 0};
      const moved = {...point, clientY: 80};
      toast.fire('touchstart', {touches: [point]});
      assert.equal(clocks.size, 0, 'gesture holds timer');
      toast.fire('touchmove', {touches: [moved], changedTouches: [moved]});
      toast.fire('touchend', {touches: [], changedTouches: [moved], timeStamp: 500});
      assert.deepEqual(messages, [false], 'Dioxus false maps to ToastDismissReason::Manual');
    }
    release();
    await running;
    assert.equal(clocks.size, 0);
    assert.equal(toast.listeners.size, 0);
    assert.equal(window.listeners.size, 0);
    assert.equal(observerDisconnected, true);
    if (mode === 'dispose') assert.deepEqual(messages, []);
  }
});
