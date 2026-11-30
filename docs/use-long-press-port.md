# useLongPress port

Reviewed Astryx [`useLongPress.ts`](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/hooks/useLongPress.ts), its API doc and tests, `longPressDetector.ts`, `inputAge.ts`, `pressClaim.ts`, and the UIKit long-press constants at the same revision. The checklist remains open. The hook has no independent styling or tokens, and the upstream doc lists no named examples.

## Implemented

- **01–02:** A required callback receives the original client coordinates. Options default to enabled, 500 ms and 10 CSS px on either axis. Disabling also drops a pending hold.
- **03–04:** Spread `..press.attributes()` on one element. Its mount binding installs the four native touch listeners; this keeps the browser's event timestamp available without changing dependencies. Movement, a second finger, an early lift/cancel, or unmount ends a pending hold. A touch event stamped at or past a pending deadline reports the completed hold synchronously before downstream lift handling. The timer waits only for the remaining hold and yields once to queued input if late. The port covers the requested touch path, not the upstream manual pointer-driving methods or shared press-claim protocol.
- **05:** The hook does not bind pointer or keyboard events or prevent browser defaults. The example pairs it with `contextmenu`, marks the reported viewport position, and supplies a visible button that performs the same action. The already-ported ContextMenu has its own touch and pointer paths and was not changed.

## Verification only (open)

- `tests/use_long_press.rs` checks public defaults and the example's initial markup and visible alternative. `tests/use_long_press.browser.mjs` exercises the production native binding in Chrome: original coordinates, either-axis tolerance, disabled/custom options, early lift/cancel, multitouch on or off target, late input ordering, timer-only firing, no duplicate report, disconnect cleanup, and independent pointer/button events. These tests were not run in the assignment worktree.
- Verify on physical iOS Safari that a hold opens the cursor-positioned ContextMenu at the finger without needing a native `contextmenu` event, and that scrolling, a brief tap and a second finger do not open it. Check pointer/keyboard alternatives and the example's marker positioning after showcase registration. The browser fixture uses synthetic touch events and does not cover the showcase's WASM mounting path or physical gesture arbitration.

## Blocked integration

- `examples/showcase/use_long_press.rs` is implemented and imported by the Rust regression test. Registering it in the shared showcase requires `examples/showcase.rs`, outside the assigned paths.
