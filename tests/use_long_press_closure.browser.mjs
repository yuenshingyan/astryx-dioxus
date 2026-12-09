// Deterministic native-detector boundary tests; no browser/service required.
// The real DOM propagation suite remains use_long_press.browser.mjs.
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import test from 'node:test';

const source = await readFile(new URL('../src/hooks/use_long_press/long_press_detector.js', import.meta.url), 'utf8');
const {LongPressDetector} = await import(`data:text/javascript,${encodeURIComponent(source)}`);

function fixture() {
  let now = 1000;
  let nextTimer = 0;
  const timers = new Map();
  const log = [];
  const view = {
    performance: {now: () => now},
    setTimeout(run, delay) {
      timers.set(++nextTimer, {run, delay});
      return nextTimer;
    },
    clearTimeout(id) { timers.delete(id); },
  };
  const document = new EventTarget();
  document.defaultView = view;
  const target = new EventTarget();
  target.ownerDocument = document;
  target.isConnected = true;
  const detector = new LongPressDetector(target, (x, y) => log.push([x, y]));
  detector.configure(false, 500, 10);
  function touch(type, stamp, points = [[24, 32]], outside = false) {
    const changedTouches = points.map(([clientX, clientY], identifier) => ({identifier, clientX, clientY}));
    const event = new Event(type);
    Object.defineProperties(event, {
      timeStamp: {value: stamp},
      view: {value: view},
      touches: {value: /touchend|touchcancel/.test(type) ? [] : changedTouches},
      changedTouches: {value: changedTouches},
    });
    // Explicitly model the document capture boundary, not DOM propagation.
    if (type === 'touchstart') document.dispatchEvent(event);
    if (!outside) target.dispatchEvent(event);
  }
  function runTimer() {
    assert.equal(timers.size, 1, 'exactly one timer is pending');
    const [id, timer] = timers.entries().next().value;
    timers.delete(id);
    timer.run();
    return timer.delay;
  }
  return {detector, target, timers, log, touch, runTimer, setNow: value => { now = value; }};
}

test('default_deadline_preserves_start_point_and_inclusive_axis_boundaries', () => {
  for (const point of [[34, 42], [14, 22]]) {
    const f = fixture();
    f.touch('touchstart', 1000);
    assert.equal([...f.timers.values()][0].delay, 500);
    f.touch('touchmove', 1200, [point]);
    assert.deepEqual(f.log, []);
    f.touch('touchend', 1500, [[90, 91]]);
    assert.deepEqual(f.log, [[24, 32]], 'reports the start, not move or lift coordinates');
    assert.equal(f.timers.size, 0);
    f.detector.disconnect();
  }
});

test('movement_in_each_direction_early_lift_cancel_and_multitouch_cancel', () => {
  const cancellations = [
    f => f.touch('touchmove', 1200, [[35, 32]]),
    f => f.touch('touchmove', 1200, [[13, 32]]),
    f => f.touch('touchmove', 1200, [[24, 43]]),
    f => f.touch('touchmove', 1200, [[24, 21]]),
    f => f.touch('touchend', 1499),
    f => f.touch('touchcancel', 1499),
    f => f.touch('touchstart', 1200, [[24, 32], [50, 60]]),
    f => f.touch('touchstart', 1200, [[24, 32], [50, 60]], true),
  ];
  for (const cancel of cancellations) {
    const f = fixture();
    f.touch('touchstart', 1000);
    cancel(f);
    f.touch('touchend', 1800);
    assert.deepEqual(f.log, []);
    assert.equal(f.timers.size, 0, 'cancellation clears the owned timer');
    f.detector.disconnect();
  }
});

test('disabled_handlers_are_inert_and_disabling_drops_pending_hold', () => {
  const f = fixture();
  f.touch('touchstart', 1000);
  f.detector.configure(true, 500, 10);
  for (const type of ['touchstart', 'touchmove', 'touchend', 'touchcancel']) f.touch(type, 1800);
  assert.equal(f.timers.size, 0);
  assert.deepEqual(f.log, []);
  f.detector.configure(false, 200, 3);
  f.touch('touchstart', 2000);
  f.touch('touchend', 2200);
  assert.deepEqual(f.log, [[24, 32]], 're-enabled custom deadline reports once');
  f.detector.disconnect();
});

test('delayed_start_waits_only_remaining_hold_and_reports_before_lift', () => {
  const f = fixture();
  f.setNow(1300);
  f.touch('touchstart', 1000);
  assert.equal([...f.timers.values()][0].delay, 200, '300 ms input age leaves 200 ms');
  f.target.addEventListener('touchend', () => f.log.push('lift'));
  f.setNow(3000); // No timer ran while the page was busy.
  f.touch('touchend', 1800);
  assert.deepEqual(f.log, [[24, 32], 'lift']);
  assert.equal(f.timers.size, 0, 'lift clears the delayed timer, preventing duplicate reports');
  f.detector.disconnect();
});

test('completed_hold_survives_late_move_cancel_or_second_finger', () => {
  for (const finish of [
    f => f.touch('touchmove', 1600, [[90, 91]]),
    f => f.touch('touchcancel', 1600),
    f => f.touch('touchstart', 1600, [[24, 32], [50, 60]], true),
  ]) {
    const f = fixture();
    f.touch('touchstart', 1000);
    finish(f);
    f.touch('touchend', 1800);
    assert.deepEqual(f.log, [[24, 32]], 'the completed deadline reports exactly once');
    assert.equal(f.timers.size, 0);
    f.detector.disconnect();
  }
});

test('late_timer_yields_to_early_stamped_lift_and_stationary_timer_fires_once', () => {
  const f = fixture();
  f.setNow(2000);
  f.touch('touchstart', 1000);
  assert.equal(f.runTimer(), 0);
  assert.deepEqual(f.log, [], 'late timer yields once to queued input');
  f.touch('touchend', 1300);
  assert.equal(f.timers.size, 0);
  assert.deepEqual(f.log, [], 'an early stamped lift stays a tap despite late handling');
  f.touch('touchstart', 2000);
  f.setNow(2500);
  assert.equal(f.runTimer(), 500);
  f.touch('touchend', 2600);
  assert.deepEqual(f.log, [[24, 32]]);
  f.detector.disconnect();
});

test('disconnect_clears_timer_and_listeners_and_detached_target_does_not_report', () => {
  const f = fixture();
  f.touch('touchstart', 1000);
  f.detector.disconnect(); // Rust Binding::drop calls this on owner unmount.
  assert.equal(f.timers.size, 0);
  f.touch('touchstart', 1000);
  f.touch('touchend', 1600);
  assert.deepEqual(f.log, []);
  assert.equal(f.timers.size, 0, 'disconnect removes start listener');
  const detached = fixture();
  detached.touch('touchstart', 1000);
  detached.target.isConnected = false;
  detached.setNow(1500);
  detached.runTimer();
  assert.deepEqual(detached.log, [], 'detached DOM target cannot report');
  detached.detector.disconnect();
});

test('touch_supplements_contextmenu_without_synthesizing_it_or_replacing_visible_action', () => {
  const f = fixture();
  const opened = [];
  let contextMenus = 0;
  const button = new EventTarget();
  // The caller owns both alternatives, just as in UseLongPressExamples.
  f.target.addEventListener('contextmenu', event => {
    contextMenus++;
    opened.push([event.clientX, event.clientY]);
  });
  button.addEventListener('click', () => opened.push('visible action'));

  f.touch('touchstart', 1000, [[81, 93]]);
  f.touch('touchend', 1500, [[85, 97]]);
  assert.deepEqual(f.log, [[81, 93]], 'touch reports the original viewport anchor without contextmenu');
  assert.equal(contextMenus, 0, 'no native contextmenu is required or synthesized');

  for (const type of ['pointerdown', 'pointerup', 'mousedown', 'mouseup', 'keydown', 'keyup', 'click']) {
    const event = new Event(type, {cancelable: true});
    assert.equal(f.target.dispatchEvent(event), true, `${type} default is not prevented`);
  }
  assert.deepEqual(f.log, [[81, 93]], 'non-touch input never invokes the long-press callback');
  assert.equal(f.timers.size, 0, 'non-touch input does not arm a hold');

  f.detector.configure(true, 500, 10);
  const contextMenu = new Event('contextmenu', {cancelable: true});
  Object.defineProperties(contextMenu, {clientX: {value: 140}, clientY: {value: 160}});
  assert.equal(f.target.dispatchEvent(contextMenu), true, 'hook leaves contextmenu defaults to caller');
  button.dispatchEvent(new Event('click'));
  assert.deepEqual(opened, [[140, 160], 'visible action'], 'pointer anchor and visible action remain available with touch disabled');
  assert.deepEqual(f.log, [[81, 93]], 'alternatives do not invoke the touch callback');
  f.detector.disconnect();
});
