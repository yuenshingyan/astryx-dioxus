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

## Follow-up audit: createPanGesture-closure-05

Status: **BLOCKED**. Re-read the project instructions, recovery notes, this audit,
and the saved `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` change/tree. That saved
change only adjusts Stack Toast verification. Current `src`, `tests`, and
`examples` still contain no public factory, hook, or focused pan suite. Existing
BottomSheet, Toast, and Resizable gesture code is not this public API. No
production behavior was changed and no placeholder tests were added.

Read the pinned factory source/documentation and hook source, plus these files at
`476a3153417dbf75c565f7df05b0784e94ddd59e`:

- `packages/core/src/gestures/__tests__/createPanGesture.test.tsx` (destroy assertions)
- `packages/cli/assets/templates/blocks/components/usePanGesture/PanDraggableBox.doc.mjs`
- `packages/cli/assets/templates/blocks/components/usePanGesture/PanDraggableBox.tsx`
- `packages/cli/assets/templates/blocks/components/usePanGesture/PanPlayingCard.doc.mjs`
- `packages/cli/assets/templates/blocks/components/usePanGesture/PanPlayingCard.tsx`

### Assigned findings (source review, not executed local evidence)

- **createPanGesture:05:** Upstream test `removes every listener it added on
  destroy, and a destroy mid-drag cancels the drag once` asserts phases exactly
  `began, changed, cancelled`, live listener count equals the pre-attachment count,
  subsequent input leaves event count unchanged, and repeated destroy leaves the
  listener count unchanged. It does **not** assert touch-action removal. Pinned
  factory documentation promises removal of both listeners and touch-action;
  local coverage must compare touch-action before/after teardown as well as
  cancellation and post-destroy input. No local implementation exists to test.
- **createPanGesture:06:** Factory accessibility documentation explicitly requires
  an alternative such as buttons, keys, or a menu, and reduced-motion settle/throw
  without travel; it recommends BottomSheet `snapPoints` and Carousel `hasSnap`
  instead of rebuilding their drag behavior. PanDraggableBox disables spring
  transition under reduced motion. PanPlayingCard supplies `Discard the top
  card`, announces the discarded card, disables transitions under reduced motion,
  and deals immediately in its reduced-motion branch. No local alternative,
  computed-motion assertion, keyboard interaction, or announcement assertion
  exists. No manual device or spoken-output check is claimed.
- **createPanGesture:07:** PanDraggableBox metadata explicitly lists
  `alsoExampleFor: ['createPanGesture']`. Its hook and factory render side by side
  with API labels. `nextDrag` follows translation for began/changed and returns
  to REST for ended/cancelled; factory callback-ref cleanup invokes destroy.
  Both share the same Card/stage styles and reduced-motion spring suppression.
  Local tests must compare following translation, return to zero, cleanup, and
  reduced-motion completion in both forms. There is no local example or actual
  output/reference capture comparison; no pinned appearance parity is claimed.
- **createPanGesture:08:** PanPlayingCard metadata has only
  `exampleFor: 'usePanGesture'`, not `alsoExampleFor`; this is a related hook-only
  pattern, **not** a factory template. Source throws only when ended horizontal
  speed has absolute value **greater than 1000 px/s**; otherwise it settles to
  zero. Throw distance is 160px in release direction. The Discard button shares
  discard logic, prevents double deals while throwing, and announces
  `<card name> discarded` as it deals the next card. Reduced motion deals
  immediately; the normal path waits for animations to settle. Local gentle/
  threshold/fast-release, keyboard Discard, live-region, and reduced-motion
  assertions remain absent, as do reproducible reference captures and an actual
  output image comparison.

### Prerequisites and verification boundary

The earlier ownership blocker is unchanged: provide the completed shared
upstream-owned gestures dependency, or approve and expand the allowlist for
`src/gestures/` and necessary host/recognizer/motion/module-registration work.
Alternatively explicitly approve ownership relocation into hooks/utils. The
current path allowlist alone is not approval to change upstream ownership.
The hook adapter is also required before either named hook example can run.

After that prerequisite, appearance evidence for the named examples requires
reproducible pinned-reference captures and a test comparing actual rendered
output; DOM assertions alone are not visual evidence. No captures were produced
or compared in this blocked audit. No Cargo, Chrome, background service, manual
device, or spoken-output checks were run. Existing executable Rust suite
`bottom_sheet` is declared only for coordinator regression use:
`initially_open_standalone_sheet_renders_closed_on_the_server` compares requested
open SSR to closed SSR and asserts its accessible label; it proves none of these
four requirements. No focused executable factory suite exists to extend. Parent
closure remains with the coordinator.
