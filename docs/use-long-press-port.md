# useLongPress port

Reviewed Astryx [`useLongPress.ts`](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/hooks/useLongPress.ts), its API doc and tests, `longPressDetector.ts`, `inputAge.ts`, `pressClaim.ts`, and the UIKit long-press constants at the same revision. The checklist remains open. The hook has no independent styling or tokens, and the upstream doc lists no named examples.

## Implemented

- **01–02:** A required callback receives the original client coordinates. Options default to enabled, 500 ms and 10 CSS px on either axis. Disabling also drops a pending hold.
- **03–04:** Spread `..press.attributes()` on one element. Its mount binding installs the four native touch listeners; this keeps the browser's event timestamp available without changing dependencies. Movement, a second finger, an early lift/cancel, or unmount ends a pending hold. A touch event stamped at or past a pending deadline reports the completed hold synchronously before downstream lift handling. The timer waits only for the remaining hold and yields once to queued input if late. The port covers the requested touch path, not the upstream manual pointer-driving methods or shared press-claim protocol.
- **05:** The hook does not bind pointer or keyboard events or prevent browser defaults. The example pairs it with `contextmenu`, marks the reported viewport position, and supplies a visible button that performs the same action. The already-ported ContextMenu has its own touch and pointer paths and was not changed.

## Assigned closure evidence (01–04)

For `useLongPress-closure-01`, re-read `useLongPress.ts`, its API doc and tests,
and `hooks/longPressDetector.ts` at upstream
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Reviewed the saved tree at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` and `docs/queue-recovery.md`;
the implementation and existing suites were already present. No production changes
were needed.

Added `tests/use_long_press_closure.browser.mjs`, executable with
`node --test tests/use_long_press_closure.browser.mjs`. It imports the actual
production detector, with deterministic clocks/timers and EventTarget boundaries:

- `default_deadline_preserves_start_point_and_inclusive_axis_boundaries` asserts
  a 500 ms timer, inclusive positive/negative 10 px diagonal drift, and original
  coordinates rather than the move/lift point.
- `movement_in_each_direction_early_lift_cancel_and_multitouch_cancel` asserts no
  report and no timer after movement past either axis in either direction, lift
  at 499 ms, cancel, or a second finger on/off target.
- `disabled_handlers_are_inert_and_disabling_drops_pending_hold` asserts no timer
  or callback after all four disabled handlers, then a re-enabled custom deadline.
- `delayed_start_waits_only_remaining_hold_and_reports_before_lift` asserts a
  200 ms remaining timer for a 300 ms old start, then compares callback/lift order
  to `[[24, 32], 'lift']` with processing delayed until clock time 3000.
- `completed_hold_survives_late_move_cancel_or_second_finger` asserts exactly one
  original-point report when those events arrive after the deadline.
- `late_timer_yields_to_early_stamped_lift_and_stationary_timer_fires_once` asserts
  that a late timer yields, a 300 ms lift cancels, and a timer-only hold reports once.
- `disconnect_clears_timer_and_listeners_and_detached_target_does_not_report`
  asserts timer cancellation/listener removal and no report from a detached target.
  Rust `Binding::drop` / `use_drop` wiring was inspected, not executed here.

Local verification: all seven deterministic tests passed; existing browser suite
syntax (`node --check tests/use_long_press.browser.mjs`) and `git diff --check`
passed. Cargo and Chrome were deliberately not run; the coordinator must run
`use_long_press` (Rust) and `use_long_press.browser` (real DOM). The new Node suite
models capture boundaries explicitly; it does not prove actual DOM propagation or
WASM mounting. No visual parity, physical-device, or spoken-output claim is made:
this hook has no independent appearance, and 01–04 request behavioral evidence.

## Assigned closure evidence (05)

For `useLongPress-closure-05`, reviewed the saved showcase and hook at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, recovery notes, current implementation,
and upstream `useLongPress.ts` at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
Upstream explicitly describes the missing iOS Safari `contextmenu` event. The
existing hook supplies touch detection without binding pointer/keyboard events;
the caller supplies `contextmenu` and a native visible button. No production
changes were needed.

Added `touch_supplements_contextmenu_without_synthesizing_it_or_replacing_visible_action`
to the deterministic Node suite. It asserts the original `[81,93]` touch anchor
with zero `contextmenu` events, no hold callback/timer or default prevention from
non-touch events, and independent `[140,160]` pointer and visible-button actions
while touch detection is disabled. Extended `use_long_press.browser` with a
real-DOM comparison of the touch log and zero contextmenu events, both pointer
coordinates, the independent button log, and unchanged contextmenu default.
The existing Rust `example_has_a_visible_alternative_and_starts_with_details_closed`
asserts the native visible button in showcase markup.

Local checks: `node --test tests/use_long_press_closure.browser.mjs` passed all
eight tests; `node --check tests/use_long_press.browser.mjs` and `git diff --check`
passed. Cargo and Chrome were not run, as requested. The coordinator must run
`use_long_press` (Rust), `use_long_press.browser`, and `use_long_press_closure.browser`.
These hook-boundary assertions do not demonstrate actual ContextMenu rendering,
physical iOS Safari gesture arbitration, or showcase WASM mounting. No visual
parity, manual-device, or spoken-output claim is made. Parent closure remains
with the coordinator.

## Verification only (open)

- `tests/use_long_press.rs` checks public defaults and the example's initial markup and visible alternative. `tests/use_long_press.browser.mjs` exercises the production native binding in Chrome: original coordinates, either-axis tolerance, disabled/custom options, early lift/cancel, multitouch on or off target, late input ordering, timer-only firing, no duplicate report, disconnect cleanup, and independent pointer/button events. These tests were not run in the assignment worktree.
- Verify on physical iOS Safari that a hold opens the cursor-positioned ContextMenu at the finger without needing a native `contextmenu` event, and that scrolling, a brief tap and a second finger do not open it. Check pointer/keyboard alternatives and the example's marker positioning after showcase registration. The browser fixture uses synthetic touch events and does not cover the showcase's WASM mounting path or physical gesture arbitration.

## Blocked integration

- `examples/showcase/use_long_press.rs` is implemented and imported by the Rust regression test. Registering it in the shared showcase requires `examples/showcase.rs`, outside the assigned paths.
