// Node-executable checks of the production browser Date adapter, not a Wasm/DOM test.
// Run under TZ=UTC and TZ=America/Los_Angeles to cover local fields across DST.
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import test from 'node:test';

const source = await readFile(new URL('../src/utils/use_calendar_constraints.js', import.meta.url), 'utf8');
const {calendarConstraintDate} = await import(`data:text/javascript;base64,${Buffer.from(source).toString('base64')}`);

test('adapter_returns_native_dates_with_local_civil_fields', () => {
  for (const [year, month, day, weekday] of [
    [2026, 2, 1, 0],
    [2024, 2, 29, 4],
    [2026, 3, 8, 0], // US spring transition.
    [2026, 3, 9, 1],
    [2026, 11, 1, 0], // US autumn transition.
    [2026, 11, 2, 1],
    [42, 1, 1, 3], // Date's constructor must not remap this to 1942.
  ]) {
    const date = calendarConstraintDate(year, month, day);
    assert.ok(date instanceof Date);
    assert.deepEqual(
      [date.getFullYear(), date.getMonth(), date.getDate(), date.getDay()],
      [year, month - 1, day, weekday],
    );
  }
});

test('adapter_allocates_independent_mutable_dates_for_each_predicate', () => {
  const first = calendarConstraintDate(2026, 6, 15);
  const second = calendarConstraintDate(2026, 6, 15);
  assert.notEqual(first, second);
  first.setFullYear(2000, 0, 1);
  assert.deepEqual([second.getFullYear(), second.getMonth(), second.getDate()], [2026, 5, 15]);
  const nextCell = calendarConstraintDate(2026, 6, 16);
  assert.deepEqual([nextCell.getFullYear(), nextCell.getMonth(), nextCell.getDate()], [2026, 5, 16]);
});
