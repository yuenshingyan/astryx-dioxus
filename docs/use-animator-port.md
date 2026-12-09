# useAnimator closure audit

Assignment: `useAnimator-closure-01`. Status: **BLOCKED**, not migrated or verified.

## Recovery and source review

Read `AGENTS.md`, `README.md`, `docs/queue-recovery.md`, and
`docs/create-animator-port.md`. The requested saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` changes only Stack Toast queue
verification scripts; it contains no animator implementation to recover.
Historical result `f5161ff6` records termination (exit 143), not a saved patch.
The current tree has no useAnimator hook, public animator factory, example, or
focused executable suite. No production changes were made.

Read upstream at `476a3153417dbf75c565f7df05b0784e94ddd59e` directly from
`https://raw.githubusercontent.com/meta/astryx/`:

- `packages/core/src/hooks/useAnimator.ts`
- `packages/core/src/hooks/useAnimator.doc.mjs`
- `packages/core/src/hooks/useAnimator.test.tsx`
- `packages/core/src/hooks/useAttachment.ts`
- `packages/core/src/animator/createAnimator.ts`

The hook constructs `createAttachableAnimator()` once, omits `destroy` from
its handle, and uses the shared attachment lifecycle after every commit.
The public factory owns channel filtering, snapshots, attachment/reset,
promise completion, and delegation to the shared motion engine. This is not
an independently implemented hook-level animation engine.

## Assigned requirements and verification gaps

- **useAnimator:01:** Upstream assertions compare handle identity across
  rerenders, render counts before/after animation, shared-ref node identity,
  replacement-node translation, and rest snapshots before mount/after removal.
  The local implementation is absent, so none of these assertions currently
  verifies the Rust port.
- **useAnimator:02:** Upstream `AnimatorChannel` is exactly x/y/scale/rotate/opacity;
  `REST` is `{x: 0, y: 0, scale: 1, rotate: 0, opacity: 1}`. Translation is px,
  rotation degrees, opacity 0–1. No local channel/snapshot assertion exists.
- **useAnimator:03:** Upstream's method-key assertion expects exactly animate,
  decay, get, getVelocity, set, stop; its render-count assertion checks no
  rerender. The factory delegates to `springs.stateChange` and momentum decay,
  and awaits completion. No local completion, velocity, stop, or spring/coast
  comparison exists. Existing entry-animation presets are not this API.
- **useAnimator:04:** Upstream documentation requires handler/effect invocation,
  release velocity for drag-following springs, equivalent keyboard controls,
  and focus transfer before exit. No local example or behavioral assertion
  demonstrates this. A disconnected showcase file would not supply evidence.

## Exact prerequisites

Provide the real shared factory under its upstream owner (`src/animator/`),
including its attachable construction, and the shared engine/curve/policy
owners (`src/motion/animator.js`, `spring.js`, `decay.js`, `coast.js`,
`reduced_motion_plan.js`, `uikit/springs.js`, and `uikit/scroll.js`). These paths
are outside this assignment's allowlist. Alternatively, explicitly approve
expanding the allowed scope to port them; relocating them under the hook
requires separate ownership-adaptation approval. The existing motion tree
contains only theme timing and UIKit progress-bar/timing slices.

After that foundation is available, register the real example in
`examples/showcase.rs` (also outside this assignment's allowlist), then add
focused lifecycle/motion and keyboard/focus/drag-velocity tests. No dependency
addition is proposed. No pinned appearance claim is made; any later appearance
claim needs reproducible reference captures and an actual image comparison.

## Checks and declared suite

Source audit and `git diff --check` only. Cargo, Chrome, background services,
and browser suites were not run, as requested. No manual device or spoken
output verification was performed. Existing executable Rust suite
`use_entry_animation` is declared as an adjacent regression suite for the
coordinator only: `slide_down_is_the_default_preset` asserts the default preset
and `server_has_no_entry_style_even_with_the_scope_enabled` asserts five None
styles and visible SSR content. Neither test covers useAnimator. There is no
existing useAnimator browser suite to declare. No placeholder runtime or
passing-but-unrelated focused test was added.
