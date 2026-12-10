# createAnimator port status

Reviewed Astryx at `476a3153417dbf75c565f7df05b0784e94ddd59e`: `packages/core/src/animator/createAnimator.{ts,doc.mjs}`, the public animator tests, its motion engine and curve sources, and `packages/cli/assets/templates/blocks/components/createAnimator/AnimatorPlayingCardsVanilla.{tsx,doc.mjs}`. No implementation, example, or focused tests were found in the worktree, saved branches, or stashes. No runtime or checklist changes were made.

## Assignment createAnimator-closure-01 — recovery audit (BLOCKED)

Re-read `AGENTS.md`, `README.md`, and `docs/queue-recovery.md`. Saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` changes only Stack Toast verification
scripts, not animator files. Its animator note records the same missing-engine
blocker. Current `src/`, `tests/`, and `examples/` still have no public factory,
animator hook, or focused animator executable suite. `src/motion/` contains only
`theme_timing.js`, `uikit/timing.js`, and `uikit/progress_bar.js`; none supplies
`createMotionEngine`. No production code or placeholder tests were added.

Retrieved and read pinned `packages/core/src/animator/createAnimator.ts`,
`createAnimator.doc.mjs`, and `createAnimator.test.ts` (the assigned behavior
cases), plus the shared `motion/animator.ts` architecture description, directly
from `https://raw.githubusercontent.com/meta/astryx/` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`.

Assigned requirement findings (source review, **not passing port tests**):

- **createAnimator:01:** `reads every channel at rest: identity` compares
  `{x: 0, y: 0, scale: 1, rotate: 0, opacity: 1}` and zero velocities.
  `set puts values in place at once and writes them to the element` asserts
  `40px 8px`, `0.5 0.5`, `90deg`, and `0.3` styles. The factory is non-React;
  one animator per element is a documented caller rule, not a singleton check.
  Unknown width input leaves `box.style.width` empty. No local equivalent exists.
- **createAnimator:02:** `animate plays the springs.stateChange role on each
  channel` compares values/velocities to `solveSpring`; `animate starts from a
  given velocity, and otherwise from the one on screen` compares the supplied
  900 px/s trajectory and inherited velocity on retarget. The arrival test
  checks pending at 200 ms, resolved after 3,000 ms, and target values. The
  later-animate-or-decay takeover test checks settlement order and position
  continuity. All require the missing shared engine and spring role.
- **createAnimator:03:** `decay coasts x and y on the normal deceleration from
  the velocity` compares samples and resting positions to `solveDecay` and
  checks completion. Mixed x/rotate tests distinguish takeover from both
  channels stopping. The opacity-coast test asserts the lower endpoint 0;
  a local suite must additionally assert upper endpoint 1. The set-style test
  and set-takeover test check immediate values and early settlement. No local
  decay, channel takeover, or drag-following implementation exists to test.
- **createAnimator:04:** `stop halts every channel where it is on screen`
  compares a held snapshot after 2,000 ms, zero velocity and settlement.
  `destroy stops everything; the animator does nothing after it` asserts
  cancelled animations, no new animation records, resolved inert calls and
  zero velocity; `destroy removes every listener it added` compares removal
  and addition counts. The factory calls stop then dispose to retain displayed
  values. A local suite must also compare displayed styles before/after destroy.

**Exact prerequisite:** approve expanding the allowlist to the shared motion
owners listed below (and the public upstream `src/animator/` owner), or supply
those implementations in a coordinator commit. Alternatively, explicitly approve
relocating those owners under the allowed utility paths. The current allowlist
alone does not authorize changing upstream ownership boundaries. No new dependency
is requested. Focused tests are blocked by the absent runtime, not merely by the
instruction against running Cargo/Chrome. No visual parity, device check, or
spoken-output evidence is claimed; reference captures and image comparisons would
be required for a later appearance claim. Parent closure stays with the coordinator.

Declared existing executable regression suite: `use_entry_animation` (Rust).
Its `slide_down_is_the_default_preset` asserts SlideDown, and
`server_has_no_entry_style_even_with_the_scope_enabled` asserts five None styles
and visible SSR content. This adjacent suite **does not verify createAnimator**.
No animator browser suite exists. Checks for this audit: JSON parsing and
`git diff --check`; Cargo, Chrome, browser suites, and the full shared checks
were not run, as instructed.

## Verification only (source audit)

- **01 — ownership:** the public factory is framework-independent and wraps one element. One animator per element is a caller rule, not an enforced singleton. The factory should not own sizing, card paint, focus, or pointer listeners.
- **06 / 08 — example contract:** the named template owns native pointer handling and a four-card deck. It reads the last 80 ms of movement, springs home after a gentle or cancelled drag, and uses translation decay only for a horizontal flick above 1,000 px/s. The native Discard button uses a planned `animate` instead and ends an active drag. The next named card and polite announcement follow the exit fade; the template reuses the card node between deals and destroys its animator on teardown. Dioxus would only mount and unmount the example. Surface, text, radius and shadow are existing theme tokens, not animator styles.

## Blocked implementation

- **01–05 / 07 — motion foundation:** the pinned public factory delegates presentation sampling, velocity handoff, independent channel ownership, interruption, stop/dispose, merged `will-change` and reduced-motion planning to `motion/animator.ts`. The port needs a shared owner at `src/motion/animator.js` (new), with curve and policy slices at `src/motion/spring.js`, `src/motion/decay.js`, `src/motion/coast.js`, and `src/motion/reduced_motion_plan.js` (new). The state-change spring and scroll deceleration belong at `src/motion/uikit/springs.js` and `src/motion/uikit/scroll.js` (new); the cross-fade timing belongs in `src/motion/uikit/timing.js` (existing). These paths are outside the assignment. The existing timing readers and component-specific motion do not provide this engine. Moving it under `src/utils/create_animator/` would change upstream ownership and needs approval. No inert facade or independent substitute was exported.
- **05 / 06 / 08 — runnable example:** the example needs the real public factory and a mount/route entry in `examples/showcase.rs`, which is outside the assignment. Hand the focus of any card descendant to the stable Discard button before exiting. Await the exit before removing the node; destroy when releasing it, not between deals if the node is reused. No disconnected showcase or mock animator was added.

## Verification still open

No regression tests were added because no behavior changed. No browser, Rust build, or test suite was run. Once unblocked, use real DOM tests for presentation/velocity across retargets, per-channel takeover and promise settlement, opacity edge stops, freeze/destroy with retained styles, and merged `will-change` restoration 500 ms after the last motion. Cover fine-pointer instant landing and coarse-pointer transparent landing with motion reduction, including mixed decay (x/y keep coasting, other channels follow the planned transition). Exercise pointer capture/cancellation, a held release versus a flick, and keyboard Discard with focus and announcement order. Manual checks remain for touch and mouse on real devices, fade and spring continuity across engines, light/dark appearance, and screen-reader announcements and focus.
