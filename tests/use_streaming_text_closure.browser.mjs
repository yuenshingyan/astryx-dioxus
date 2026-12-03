// Runs with `node --test tests/use_streaming_text_closure.browser.mjs`; no browser required.
// Exercise the actual browser controller, replacing only its RAF clock.
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {test} from 'node:test';

const source = await readFile(new URL('../src/utils/use_streaming_text.js', import.meta.url));
const {createStreamingText} = await import(`data:text/javascript;base64,${source.toString('base64')}`);

function clock() {
  const originalRAF = globalThis.requestAnimationFrame;
  const originalCAF = globalThis.cancelAnimationFrame;
  let id = 0;
  const frames = new Map();
  globalThis.requestAnimationFrame = fn => { frames.set(++id, fn); return id; };
  globalThis.cancelAnimationFrame = id => frames.delete(id);
  const seen = [''];
  const controller = createStreamingText(text => seen.push(text));
  return {
    seen, controller,
    pending: () => frames.size,
    paint(time) {
      const queued = [...frames.values()];
      frames.clear();
      queued.forEach(fn => fn(time));
    },
    restore() {
      controller.disconnect();
      if (originalRAF === undefined) delete globalThis.requestAnimationFrame;
      else globalThis.requestAnimationFrame = originalRAF;
      if (originalCAF === undefined) delete globalThis.cancelAnimationFrame;
      else globalThis.cancelAnimationFrame = originalCAF;
    },
  };
}

test('natural_fast_and_capped_backlog_budgets_are_frame_driven', () => {
  for (const [words, isFast, expected] of [[1000, false, 2], [10, true, 4], [100, true, 6], [1000, true, 16]]) {
    const c = clock();
    try {
      c.controller.update('a '.repeat(words), isFast ? 8 : 50, isFast);
      assert.equal(c.seen.at(-1), '', 'arrival must not advance the cursor');
      assert.equal(c.pending(), 1);
      c.paint(0);
      assert.equal(c.seen.at(-1).length, expected);
      c.paint(1);
      assert.equal(c.seen.at(-1).length, expected, 'ineligible frame must not reveal');
      c.paint(10000);
      assert.equal(c.seen.at(-1).length, 2 * expected, 'late frame is one tick, not elapsed-time catch-up');
    } finally { c.restore(); }
  }
});

test('accumulated_bursts_preserve_word_and_markdown_prefixes_until_completion', () => {
  const c = clock();
  try {
    const units = ['hello ', '**bold words** ', '`code span` ', '[label](https://example.com/a(b)) ', '👩‍💻 ', 'cafe\u0301 '];
    let target = '';
    let time = 0;
    for (const unit of units) {
      const before = c.seen.at(-1);
      c.controller.update(target + unit.slice(0, -1), 50, false);
      for (let i = 0; i < 100; i++) c.paint(time += 50);
      assert.equal(c.seen.at(-1), before, 'unterminated word or syntax must remain hidden');
      target += unit;
      c.controller.update(target, 50, false);
      assert.equal(c.seen.at(-1), before, 'delimiter arrival still needs a frame');
      for (let i = 0; i < 100; i++) c.paint(time += 50);
      assert.equal(c.seen.at(-1), target);
      assert.equal(c.pending(), 0, 'drained stream must not keep an idle RAF');
    }
    let prefix = '';
    assert.deepEqual(c.seen, ['', ...units.map(unit => prefix += unit)]);
    const final = target + '**unfinished last word';
    c.controller.update(final, 50, false);
    assert.equal(c.seen.at(-1), target);
    c.controller.update(final, 0, false);
    assert.equal(c.seen.at(-1), final, 'completion bypasses incomplete syntax');
    assert.equal(c.pending(), 0);
  } finally { c.restore(); }
});

test('theme_cadence_updates_and_nonanimated_bypass_cancel_pending_frames', () => {
  // Cadences are the Rust tick_ms outputs for a 130ms token and no provider.
  // This verifies controller timing, not a live Dioxus provider or media query.
  for (const [cadence, isFast] of [[13, false], [7, true], [50, false], [8, true]]) {
    const c = clock();
    try {
      c.controller.update('a '.repeat(20), cadence, isFast);
      c.paint(0);
      const first = c.seen.at(-1);
      c.paint(cadence - 1);
      assert.equal(c.seen.at(-1), first);
      c.paint(cadence);
      assert.ok(c.seen.at(-1).length > first.length);
      c.controller.update('a '.repeat(20) + 'unclosed', 0, isFast);
      assert.equal(c.seen.at(-1), 'a '.repeat(20) + 'unclosed');
      assert.equal(c.pending(), 0, 'instant/completed/reduced-motion bridge cancels RAF');
      c.controller.update('replacement ', 50, false);
      assert.equal(c.seen.at(-1), '', 'a replaced response starts a new cursor');
      c.paint(100);
      assert.equal(c.seen.at(-1), '', 'replacement must not inherit reveal credit');
      c.controller.update('replacement ', 8, true);
      c.paint(101);
      c.paint(109);
      c.paint(117);
      assert.equal(c.seen.at(-1), 'replacement ', 'changed cadence uses fresh fast credit');
      c.controller.disconnect();
      c.controller.update('must not publish', 0, true);
      c.paint(10000);
      assert.equal(c.seen.at(-1), 'replacement ');
      assert.equal(c.pending(), 0);
    } finally { c.restore(); }
  }
});
