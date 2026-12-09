# useAnimator closure audit

## Assignment useAnimator-closure-05 — blocked source audit

Reviewed `AGENTS.md`, `README.md`, this port note, `docs/create-animator-port.md`,
`docs/queue-recovery.md`, and saved commit
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`. That commit only changes Stack Toast
verification; it provides no animator work to recover. Current `src/`, tests,
and showcase still contain no useAnimator or public animator factory. Existing
entry-animation presets do not implement this API. No production code or
placeholder tests were added.

Read the following pinned upstream sources at
`476a3153417dbf75c565f7df05b0784e94ddd59e` using raw.githubusercontent.com/meta/astryx:
`packages/core/src/hooks/useAnimator.{ts,doc.mjs}`,
`packages/core/src/animator/createAnimator.ts`,
`packages/core/src/motion/{animator,reducedMotionPlan}.ts`, and
`packages/cli/assets/templates/blocks/components/useAnimator/AnimatorPlayingCards.{tsx,doc.mjs}`.

- **useAnimator:05:** The hook delegates to the shared factory. Its `decay`
  splits x/y into `motion.decay(coast(...))` and scale/rotate/opacity into
  `motion.play(momentum(...))`; only the former retains throw momentum under
  reduced motion. `planReducedMotion` holds travel until transparent, lands,
  and fades back in for a move/scale dip. The engine selects a 200 ms cross-fade
  for a coarse primary pointer (or explicit internal touch-release transition),
  immediate landing otherwise, with no policy opt-out. These are source findings,
  not passing local assertions. Missing local assertions must sample held travel,
  transparent landing, restored opacity and final target; compare immediate
  fine-pointer completion; and compare mixed-decay x/y momentum against planned
  scale/rotate/opacity under reduced motion.
- **useAnimator:06:** The pinned example is named “useAnimator — Playing cards”.
  It sets x/y/rotate during drag, samples release velocity over the last 80 ms,
  springs home with that velocity on gentle release, and springs home on cancel.
  A horizontal release above 1,000 px/s discards with a minimum 1,600 px/s throw,
  coasting translation while fading out. The keyboard-accessible Discard button
  instead awaits `animate({x: 400, opacity: 0})`. Only after exit does it announce
  the discarded card in a polite live region and deal the next of four cards.
  A discard guard prevents duplicate deals and clears active drag state. No
  mounted local example exists to assert these interactions, announcement text
  or ordering. No spoken-output or manual-device claim is made.

**Exact prerequisite:** supply the real shared factory under `src/animator/`
with the shared engine/curve/policy owners `src/motion/animator.js`, `spring.js`,
`decay.js`, `coast.js`, `reduced_motion_plan.js`, `uikit/springs.js` and
`uikit/scroll.js`, or approve expanding this assignment's allowlist to port them.
Those owners are outside the allowed paths; moving them under the hook requires
ownership-adaptation approval. Showcase registration is allowed for this assignment,
but cannot replace the missing runtime. No dependency addition is proposed.
Pinned appearance additionally requires reproducible upstream reference captures
and an actual image-comparison test; none is available or claimed here.

Verification: source inspection and `git diff --check` only. Cargo, Chrome,
background services and browser suites were not run, as instructed. Declare
existing executable Rust suite `use_entry_animation` for coordinator regression
execution: `slide_down_is_the_default_preset` compares the default to SlideDown,
and `server_has_no_entry_style_even_with_the_scope_enabled` compares all five
styles to None and asserts visible SSR content. These adjacent assertions do
**not** cover either assigned requirement. No useAnimator executable suite exists;
focused runtime tests remain blocked on the prerequisites above. Parent closure
remains with the coordinator.

---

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
