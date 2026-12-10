# usePanGesture closure audit

Assignment: `usePanGesture-closure-01`. Status: **BLOCKED**; not a completed port.

## Recovery and inventory

Read `AGENTS.md`, `README.md`, `docs/queue-recovery.md`, and the existing
`docs/create-pan-gesture-port.md` dependency audit. No hook-specific port notes
existed. Reviewed saved revision `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`:
its commit changes Stack Toast verification, its tree has no pan gesture port,
and its agent-04 usePanGesture result is `worker exited with code 143`, with
no saved implementation identified there. Current `src`, `tests`, and `examples`
have no usePanGesture or shared createPanGesture implementation or focused suite.
No existing behavior was replaced.

Read upstream at `476a3153417dbf75c565f7df05b0784e94ddd59e`:

- `packages/core/src/hooks/usePanGesture.ts`
- `packages/core/src/hooks/usePanGesture.doc.mjs`
- `packages/core/src/gestures/createPanGesture.ts`
- `packages/core/src/gestures/PanGestureRecognizer.ts`
- `packages/core/src/gestures/__tests__/createPanGesture.test.tsx`

The hook belongs in hooks and delegates entirely to the gestures-owned factory.
The factory uses `PanGestureRecognizer` and document-owned `GestureHost`; the
recognizer uses `GestureRecognizer`, geometry, `VelocityTracker`, and motion
constants. A private replacement recognizer under hooks/utils would change
upstream ownership and bypass the shared host, not finish this thin adapter.

## Assigned requirement evidence and gaps

These are source-review findings, not passing local tests:

- **usePanGesture:01:** Upstream `reports nothing for a drag off its axis`
  asserts no callback; `reports a vertical drag on the y axis, with nothing
  across it` asserts every x translation and velocity is 0; `reports both axes
  without an axis` asserts positive x/y translation. No local axis assertions
  exist. Need both restricted directions and omitted-axis coverage after the
  dependency is available.
- **usePanGesture:02:** Upstream `reports what its factory reports, through the
  latest onPan` asserts began/changed/ended and final `{x: 30, y: 0}` after
  40px movement. Factory test `reports a horizontal drag as began, changed and
  ended values, and hands out no recognizer` asserts initial translation 0;
  `reports a cancelled drag as cancelled, with no velocity` asserts
  `{x: 0, y: 0}` cancellation velocity. No local phase/threshold, numerical
  px/s, release velocity, or release-after-rest comparisons exist.
- **usePanGesture:03:** Upstream `is driven by a finger, a mouse and a pen
  alike (spec:AST-107 FR1, AST-094 FR43)` asserts all three phase sequences;
  `reports nothing for a press or a long press` asserts no callbacks. The
  recognizer compares per-axis travel against the default UIKit hysteresis;
  documentation specifies 10pt and selectable-text exclusion. Local tests
  must compare subthreshold/exact-boundary input and actual selectable text
  versus user-select:none behavior, not only synthetic phase reports.
- **usePanGesture:04:** Pinned recognizer's `nativeTouchBehavior` leaves panY
  for horizontal, panX for vertical, neither for unrestricted, and defaults
  allowedScrollTypes to empty. No local native-scroll comparison exists.
  Browser tests must compare page scroll offsets and pan callback logs for
  cross-axis touches, unrestricted touches, and trackpad scroll; a touch-action
  DOM assertion alone cannot establish those behaviors.

## Exact prerequisite

Approve and allowlist the shared upstream-owned `src/gestures/` port and its
necessary module registration/dependencies (including upstream motion constants),
or provide that completed dependency before dispatching this hook closure.
Alternatively explicitly approve relocating that infrastructure into the allowed
hooks/utils paths. No such ownership-change approval is present; `AGENTS.md`
requires it. The already recorded createPanGesture blocker remains unresolved.
Do not implement an independent pan engine just to fit this assignment's paths.

No production changes or placeholder tests were added. Meaningful focused tests
require the missing API and host; source-presence assertions would not verify the
assigned input/scroll contracts.

## Verification boundary

No Cargo, Chrome, background service, device, or spoken-output checks were run.
The evidence record declares existing executable Rust suite `bottom_sheet` for
coordinator regression checking only. Its
`initially_open_standalone_sheet_renders_closed_on_the_server` compares requested
open SSR with closed SSR and checks the accessible name; it does not prove any
usePanGesture requirement. No local focused browser suite exists to declare.
This values-only hook has no assigned appearance variant; no capture or visual
parity is claimed. Parent closure remains with the coordinator.

## Follow-up audit: usePanGesture-closure-05

Status: **BLOCKED**, not a completed port. Re-read the instructions, recovery
notes, this audit, and the createPanGesture dependency audit (including its
closure-05 findings). Reviewed the saved Git change and searched current
`src`, `tests`, and `examples`: no public hook, factory, or focused pan suite
exists. The saved change only adjusts Stack Toast verification. No production
code was changed and no placeholder tests were added.

Fetched and read the hook, hook documentation, factory, and factory/hook tests
from `meta/astryx` at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
The findings below are source review, not executed local evidence:

- **usePanGesture:05:** The hook's return type is `void`. Its attachment is
  keyed by node and axis; the committed handler ref updates separately.
  Teardown sets `isForwarding = false` before `gesture.destroy()`, suppressing
  the factory's cancellation callback. Upstream `reports what its factory
  reports, through the latest onPan` asserts the old handler is never called,
  phases are began/changed/ended, and final translation is `{x: 30, y: 0}`.
  The two `calls onPan from no effect` tests assert that phases remain
  began/changed after active-drag unmount or axis replacement.
  `follows the element when the ref moves to a new node` asserts no events on
  the old node and began/changed/ended on the new one. `attaches once under
  StrictMode and removes every listener at unmount` compares live listener
  count with its baseline. Local tests must additionally measure attachment
  identity/count across handler-only updates and active-drag node replacement;
  none of these assertions currently exists locally.
- **usePanGesture:06:** Pinned documentation instructs consumers to add
  translation to the position saved at began and pass ended velocity to their
  settling animation. The hook reports values only: it supplies neither an
  animation nor size/color variants. No local consumer exists to assert a
  nonzero starting offset plus translation or the release-velocity handoff.
- **usePanGesture:07:** Pinned accessibility guidance requires equivalent
  buttons, arrow keys, or a menu for keyboard and AT (WCAG 2.5.7); reduced-motion
  settle/throw must reach its destination without travel. No local consumer
  exists for keyboard activation/result equivalence, accessible-name checks,
  or reduced-motion intermediate-frame/destination comparisons. No manual
  device or spoken-output checks are claimed.
- **usePanGesture:08:** Pinned guidance prefers BottomSheet `snapPoints` and
  Carousel `hasSnap`. The non-React equivalent is
  `createPanGesture(element, options)` returning `{destroy}`. Upstream
  `reports a horizontal drag as began, changed and ended values, and hands out
  no recognizer` asserts `Object.keys(gesture)` equals `['destroy']`.
  `removes every listener it added on destroy, and a destroy mid-drag cancels
  the drag once` compares listener count to baseline, cancellation phases,
  unchanged event count after later input, and idempotent destruction. These
  are upstream assertions only, not evidence for a local equivalent API.

### Prerequisite and checks

Provide the completed shared upstream-owned gestures factory/host/recognizer
port, or approve and expand the allowlist for `src/gestures/` and its necessary
motion dependencies and module registration. Alternatively explicitly approve
relocating that ownership to hooks/utils. The existing allowlist does not grant
that ownership-change approval. A consumer and focused behavior tests depend on
that API; fabricating a private engine or tests against absent symbols would not
close these requirements.

No Cargo, Chrome, background service, device, or spoken-output checks were run.
Existing executable Rust suite `bottom_sheet` is declared for coordinator
regression checks only. Its
`initially_open_standalone_sheet_renders_closed_on_the_server` compares requested
open SSR with closed SSR and asserts the accessible name; it proves none of
05–08. No local focused browser suite exists. No pinned appearance claim is
made: any future named-example appearance closure needs reproducible pinned
reference captures and an actual rendered-output comparison, not a DOM check.
Parent closure remains with the coordinator.
