# createPanGesture closure audit

Status: **BLOCKED**, not a completed port.

## Recovery and source inspection

Assignment: `createPanGesture-closure-01`.
Read `AGENTS.md`, `README.md`, and `docs/queue-recovery.md`. No prior component
port notes existed in this worktree. Inspected saved revision
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`: its change concerns Stack Toast
queue verification, and its tree has no createPanGesture implementation, port
notes, or focused suite. Current `src`, `tests`, and `examples` likewise have no
createPanGesture implementation to verify or extend. Toast's embedded upstream
fixture references PanGestureRecognizer; that is not a public factory port.

Read these upstream files at `476a3153417dbf75c565f7df05b0784e94ddd59e`:

- `packages/core/src/gestures/createPanGesture.ts`
- `packages/core/src/gestures/createPanGesture.doc.mjs`
- `packages/core/src/gestures/__tests__/createPanGesture.test.tsx`

The factory belongs to **gestures**, not hooks or utils. It delegates to
`createPan`, `PanGestureRecognizer`, and the document-owned `GestureHost`.
The public record deliberately excludes internal totalTranslation and input.
The documented hook is a separate adapter, not the factory's owner.

## Requirement findings

- **01:** No local assertions. Upstream `reports nothing for a drag off its
  axis` asserts no callback; `reports a vertical drag on the y axis, with
  nothing across it` asserts zero x translation/velocity; `reports both axes
  without an axis` asserts positive x/y translation. These upstream tests
  do not establish local page-scroll or trackpad behavior.
- **02:** No local assertions. Upstream `reports a horizontal drag as began,
  changed and ended values, and hands out no recognizer` checks phase order,
  exact public keys, initial translation 0 and final translation 30 after
  40px travel. `reports a cancelled drag as cancelled, with no velocity`
  checks cancelled phase and `{x: 0, y: 0}` velocity. Local px/s and
  release-after-rest comparisons remain missing.
- **03:** No local assertions. Upstream `is driven by a finger, a mouse and
  a pen alike` checks all three phase sequences; `reports nothing for a press
  or a long press` checks no callback. Selectable-text behavior and the exact
  claim boundary still require local executable coverage.
- **04:** No local assertions or caller example. Upstream documentation says
  only touch-action is written and instructs callers to add translation to
  the initial position and pass ended velocity to their settling animation.
  A local style-mutation comparison and caller integration test remain missing.

## Exact prerequisite

Approve adding the upstream-owned `src/gestures/` module and its shared
recognizer/host dependencies, and expand this assignment's file allowlist to
include that module and its registration. Alternatively explicitly approve
relocating that ownership to the allowed hooks/utils paths. `AGENTS.md` requires
approval before changing upstream ownership boundaries; none was supplied.
No replacement recognizer or placeholder implementation was added.

## Verification boundary

No Cargo, Chrome, service, device, or spoken-output checks were run.
`bottom_sheet` is an existing executable Rust regression suite declared in the
closure record for coordinator use; its accessible-name and server-closed
assertions are **not** evidence for this factory. No existing local focused
factory suite exists. Parent closure remains with the coordinator. This
values-only factory has no pinned appearance variant; no visual parity is claimed.
